//! Browser session state on top of the frame codec.
use crate::{
    Command, Event, FrameOpcode,
    commands::{
        CommandReceiver, MAX_QUEUED_BYTES, MAX_QUEUED_MESSAGES, QueuedCommand, Reservation,
    },
    events::{EventResult, EventSender, send_event},
    frames::{
        FrameWriter, MAX_SEND_FRAME_BYTES, Opcode, OutgoingFrame, Received, close_payload,
    },
    transport::Connection,
};
use std::{collections::VecDeque, future::Future, pin::Pin};
use tokio::time::{Duration, Instant};

type Delivery = Pin<Box<dyn Future<Output = EventResult> + Send>>;
// 写端随发送移入移出，同一时刻只可能有一帧在写。
type Sending = Pin<Box<dyn Future<Output = (FrameWriter, Result<Flight, String>)> + Send>>;
const CLOSE_TIMEOUT: Duration = Duration::from_secs(5);
const SHUTDOWN_TIMEOUT: Duration = Duration::from_millis(100);
// Browser delivery budget, independent of transport buffering.
const MAX_PENDING_INCOMING_MESSAGES: usize = 9;

#[cfg(test)]
mod pong_tests;
#[cfg(test)]
mod tests;

struct Outgoing {
    data: Vec<u8>,
    opcode: FrameOpcode,
    offset: usize,
    _reservation: Reservation,
}

#[derive(Clone, Copy)]
enum Flight {
    Data { count: usize, last: bool },
    Pong,
    Close,
}

#[derive(Default)]
struct Closing {
    requested: Option<Vec<u8>>,
    sent: bool,
    received: Option<(u16, String)>,
    deadline: Option<Instant>,
}

enum Activity {
    Sent((FrameWriter, Result<Flight, String>)),
    Delivered(EventResult),
    Command(Option<QueuedCommand>),
    Received(Result<Option<Received>, String>),
    OwnerClosed,
    CloseTimeout,
}

struct Session {
    socket_id: u64,
    outbox: VecDeque<Event>,
    outgoing: VecDeque<Outgoing>,
    pending_pong: Option<Vec<u8>>,
    closing: Closing,
    terminal: bool,
}

pub(super) async fn run_open_session(
    socket_id: u64,
    connection: Connection,
    mut commands: CommandReceiver,
    event_tx: EventSender,
) -> EventResult {
    let Connection {
        mut reader,
        writer,
        mut shutdown,
    } = connection;
    let mut writer = Some(writer);
    let mut session = Session {
        socket_id,
        outbox: VecDeque::new(),
        outgoing: VecDeque::new(),
        pending_pong: None,
        closing: Closing::default(),
        terminal: false,
    };
    let mut delivery: Option<Delivery> = None;
    let mut sending: Option<Sending> = None;
    while !session.terminal {
        if delivery.is_none()
            && let Some(event) = session.outbox.pop_front()
        {
            let sink = event_tx.clone();
            delivery = Some(Box::pin(async move { send_event(&sink, event).await }));
        }
        if sending.is_none()
            && let Some((frame, next_flight)) = session.next_frame()
        {
            let mut writer = writer.take().expect("writer is idle when nothing is sending");
            sending = Some(Box::pin(async move {
                // A socket that never blocks would otherwise starve reads until the
                // whole backlog is written, delaying a peer Close or Ping.
                tokio::task::yield_now().await;
                let result = writer.send(frame).await.map(|()| next_flight);
                (writer, result)
            }));
        }
        // Pause reads at the source while application delivery is backpressured.
        // Nothing may follow a peer Close, so only our reply remains after it.
        let should_read = session.closing.received.is_none()
            && ((delivery.is_none() && session.outbox.is_empty())
                || session.closing.requested.is_some());
        let deadline = session
            .closing
            .deadline
            .unwrap_or_else(|| Instant::now() + CLOSE_TIMEOUT);
        let activity = tokio::select! {
            // Already completed writes precede newly observed incoming messages.
            // Other sources remain fair; completed message residence is bounded.
            biased;
            result = async { sending.as_mut().expect("send exists").await }, if sending.is_some() => Activity::Sent(result),
            activity = async {
                tokio::select! {
                    result = async { delivery.as_mut().expect("delivery exists").await }, if delivery.is_some() => Activity::Delivered(result),
                    command = commands.recv() => Activity::Command(command),
                    received = reader.recv(), if should_read => Activity::Received(received),
                    () = shutdown.wait() => Activity::OwnerClosed,
                    _ = tokio::time::sleep_until(deadline), if session.closing.deadline.is_some() => Activity::CloseTimeout,
                }
            } => activity,
        };
        // A write can finish between the select's send poll and its receive poll,
        // so recheck completion before turning input into browser events.
        if matches!(activity, Activity::Received(_))
            && let Some(pending) = sending.as_mut()
        {
            let completion =
                std::future::poll_fn(|cx| std::task::Poll::Ready(pending.as_mut().poll(cx))).await;
            if let std::task::Poll::Ready((idle, result)) = completion {
                sending = None;
                writer = Some(idle);
                match result {
                    Ok(completed) => session.sent(completed),
                    Err(error) => session.fail(error),
                }
                if session.terminal {
                    continue;
                }
            }
        }
        match activity {
            Activity::Sent((idle, result)) => {
                sending = None;
                writer = Some(idle);
                match result {
                    Ok(completed) => session.sent(completed),
                    Err(error) => session.fail(error),
                }
            }
            Activity::Delivered(result) => {
                delivery = None;
                result?;
            }
            Activity::Command(Some(command)) => session.command(command),
            Activity::Command(None) => return Ok(()),
            Activity::Received(Ok(Some(received))) => session.received(received),
            Activity::Received(Ok(None)) => session.fail(
                "WebSocket closed without completing the closing handshake".to_owned(),
            ),
            Activity::Received(Err(error)) => session.fail(error),
            Activity::OwnerClosed => session.fail("WebSocket runtime stopped".to_owned()),
            Activity::CloseTimeout => {
                session.fail("WebSocket closing handshake timed out".to_owned())
            }
        }
    }

    // Network termination ends admission immediately, even when the browser's
    // last events remain backpressured. Only delivery and the outbox survive.
    let outbox = std::mem::take(&mut session.outbox);
    drop(commands);
    if let Some(mut writer) = writer {
        let _ = tokio::time::timeout(SHUTDOWN_TIMEOUT, writer.shutdown()).await;
    }
    drop(reader);
    drop(sending);
    drop(session);
    if let Some(delivery) = delivery {
        delivery.await?;
    }
    for event in outbox {
        send_event(&event_tx, event).await?;
    }
    Ok(())
}

impl Session {
    fn command(&mut self, queued: QueuedCommand) {
        let QueuedCommand {
            command,
            reservation,
        } = queued;
        match command {
            Command::SendText(text) if self.closing.requested.is_none() => {
                self.outgoing.push_back(Outgoing {
                    data: text.into_bytes(),
                    opcode: FrameOpcode::Text,
                    offset: 0,
                    _reservation: reservation,
                })
            }
            Command::SendBinary(data) if self.closing.requested.is_none() => {
                self.outgoing.push_back(Outgoing {
                    data,
                    opcode: FrameOpcode::Binary,
                    offset: 0,
                    _reservation: reservation,
                })
            }
            Command::Close { code, reason } if self.closing.requested.is_none() => {
                match close_payload(code, reason) {
                    Ok(payload) => self.begin_close(payload, true),
                    Err(error) => self.fail(error),
                }
            }
            Command::Fail(message) => self.fail(message),
            _ => {}
        }
    }

    fn begin_close(&mut self, payload: Vec<u8>, publish_closing: bool) {
        if self.closing.requested.is_none() {
            self.closing.requested = Some(payload);
            if publish_closing {
                self.outbox.push_back(Event::Closing {
                    socket_id: self.socket_id,
                });
            }
        }
    }

    fn next_frame(&mut self) -> Option<(OutgoingFrame, Flight)> {
        if let Some(data) = self.pending_pong.take() {
            return Some((OutgoingFrame::control(Opcode::Pong, data), Flight::Pong));
        }
        if let Some(message) = self.outgoing.front() {
            // Write completion releases the data reservation, but its browser
            // notifications can still be blocked. Bound that separate residence
            // at message boundaries so a fragmented message always finishes.
            if message.offset == 0
                && self
                    .outbox
                    .iter()
                    .filter(|event| matches!(event, Event::SendCompleted { .. }))
                    .count()
                    >= MAX_QUEUED_MESSAGES
            {
                return None;
            }
            let end = (message.offset + MAX_SEND_FRAME_BYTES).min(message.data.len());
            let last = end == message.data.len();
            let opcode = match message.opcode {
                _ if message.offset != 0 => Opcode::Continuation,
                FrameOpcode::Text => Opcode::Text,
                FrameOpcode::Binary => Opcode::Binary,
            };
            let data = message.data[message.offset..end].to_vec();
            return Some((
                OutgoingFrame {
                    opcode,
                    fin: last,
                    data,
                },
                Flight::Data {
                    count: end - message.offset,
                    last,
                },
            ));
        }
        if !self.closing.sent
            && let Some(data) = self.closing.requested.clone()
        {
            // Local close waits for previously accepted data. Only submitting
            // Close starts its handshake deadline, not draining that data.
            self.closing
                .deadline
                .get_or_insert_with(|| Instant::now() + CLOSE_TIMEOUT);
            return Some((OutgoingFrame::control(Opcode::Close, data), Flight::Close));
        }
        None
    }

    fn received(&mut self, received: Received) {
        let socket_id = self.socket_id;
        match received {
            Received::Text(data) => self.queue_message(Event::TextMessage { socket_id, data }),
            Received::Binary(data) => self.queue_message(Event::BinaryMessage { socket_id, data }),
            Received::Ping(data) if !self.closing.sent => {
                // RFC 6455 permits replying only to the latest pending Ping.
                // A Pong already being written owns its payload.
                self.pending_pong = Some(data);
            }
            Received::Close {
                code,
                reason,
                payload,
            } => {
                self.closing.received = Some((code, reason));
                // A peer Close already starts the handshake, even if a data
                // frame is still in flight. Do not extend an existing deadline.
                self.closing
                    .deadline
                    .get_or_insert_with(|| Instant::now() + CLOSE_TIMEOUT);
                self.outgoing.clear();
                self.pending_pong = None;
                self.begin_close(payload, false);
                self.finish_close();
            }
            _ => {}
        }
    }

    fn queue_message(&mut self, event: Event) {
        fn message_size(event: &Event) -> Option<usize> {
            match event {
                Event::TextMessage { data, .. } => Some(data.len()),
                Event::BinaryMessage { data, .. } => Some(data.len()),
                _ => None,
            }
        }
        // Preserve chunks already decoded when reads paused. Closing
        // also keeps reading control frames; its message backlog stays bounded.
        let (count, bytes) = self
            .outbox
            .iter()
            .filter_map(message_size)
            .fold((0, 0usize), |(count, bytes), len| (count + 1, bytes + len));
        let size = message_size(&event).expect("only message events use this queue");
        if count >= MAX_PENDING_INCOMING_MESSAGES || bytes.saturating_add(size) > MAX_QUEUED_BYTES {
            self.fail("WebSocket delivery queue capacity exceeded".to_owned());
        } else {
            self.outbox.push_back(event);
        }
    }

    fn sent(&mut self, flight: Flight) {
        match flight {
            Flight::Data { count, last } => {
                // A remote Close may have discarded the rest of this message.
                if let Some(message) = self.outgoing.front_mut() {
                    message.offset += count;
                    if last {
                        let message = self
                            .outgoing
                            .pop_front()
                            .expect("completed message is resident");
                        self.outbox.push_back(Event::SendCompleted {
                            socket_id: self.socket_id,
                            opcode: message.opcode,
                            payload_length: message.data.len(),
                        });
                        // The admission reservation drops only at write completion.
                    }
                }
            }
            Flight::Close => {
                self.closing.sent = true;
                self.finish_close();
            }
            Flight::Pong => {}
        }
    }

    fn finish_close(&mut self) {
        if self.closing.sent
            && let Some((code, reason)) = self.closing.received.take()
        {
            self.terminal = true;
            self.outbox.push_back(Event::Close {
                socket_id: self.socket_id,
                code,
                reason,
                was_clean: true,
            });
        }
    }

    fn fail(&mut self, message: String) {
        if self.terminal {
            return;
        }
        self.terminal = true;
        self.outbox.push_back(Event::Error {
            socket_id: self.socket_id,
            message,
        });
        self.outbox.push_back(Event::Close {
            socket_id: self.socket_id,
            code: 1006,
            reason: String::new(),
            was_clean: false,
        });
    }
}
