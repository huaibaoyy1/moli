//! RFC 6455 帧编解码、消息拼装与浏览器侧的长度限制。
use moli_fetch::WebSocketIo;
use tokio::io::{AsyncReadExt, AsyncWriteExt, ReadHalf, WriteHalf};

const MAX_FRAME_BYTES: u64 = 16 * 1024 * 1024;
const MAX_MESSAGE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_CONTROL_BYTES: u64 = 125;
const READ_BYTES: usize = 16 * 1024;

/// 更长的消息由会话拆成多帧，使控制帧不必等整条消息写完。
pub(super) const MAX_SEND_FRAME_BYTES: usize = 64 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Opcode {
    Continuation = 0,
    Text = 1,
    Binary = 2,
    Close = 8,
    Ping = 9,
    Pong = 10,
}

impl Opcode {
    fn parse(bits: u8) -> Option<Self> {
        [
            Self::Continuation,
            Self::Text,
            Self::Binary,
            Self::Close,
            Self::Ping,
            Self::Pong,
        ]
        .into_iter()
        .find(|opcode| *opcode as u8 == bits)
    }

    fn is_control(self) -> bool {
        self as u8 >= 8
    }
}

/// 一个待发送的帧，内容尚未加掩码。
#[derive(Debug)]
pub(super) struct OutgoingFrame {
    pub opcode: Opcode,
    /// 是否为消息的最后一帧。
    pub fin: bool,
    pub data: Vec<u8>,
}

impl OutgoingFrame {
    pub fn control(opcode: Opcode, data: Vec<u8>) -> Self {
        Self {
            opcode,
            fin: true,
            data,
        }
    }

    fn encode(&self, mask: [u8; 4]) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.data.len() + 14);
        out.push(u8::from(self.fin) << 7 | self.opcode as u8);
        match self.data.len() {
            len @ 0..=125 => out.push(0x80 | len as u8),
            len @ 126..=0xffff => {
                out.push(0x80 | 126);
                out.extend_from_slice(&(len as u16).to_be_bytes());
            }
            len => {
                out.push(0x80 | 127);
                out.extend_from_slice(&(len as u64).to_be_bytes());
            }
        }
        out.extend_from_slice(&mask);
        out.extend(
            self.data
                .iter()
                .zip(mask.iter().cycle())
                .map(|(byte, mask)| byte ^ mask),
        );
        out
    }
}

pub(super) struct FrameWriter(pub WriteHalf<WebSocketIo>);

impl FrameWriter {
    /// 写出一帧并刷新。须等返回后才能写下一帧，中途放弃会留下半帧，此后不得再写。
    pub async fn send(&mut self, frame: OutgoingFrame) -> Result<(), String> {
        let mut mask = [0; 4];
        moli_crypto::fill_secure_random(&mut mask).map_err(|error| error.to_string())?;
        let bytes = frame.encode(mask);
        let written = async {
            self.0.write_all(&bytes).await?;
            self.0.flush().await
        };
        written
            .await
            .map_err(|error| format!("WebSocket send failed: {error}"))
    }

    /// 尽力告知对端写方向结束；失败不影响关闭结果。
    pub async fn shutdown(&mut self) {
        let _ = self.0.shutdown().await;
    }
}

pub(super) struct FrameReader {
    io: ReadHalf<WebSocketIo>,
    input: Vec<u8>,
    decoder: Decoder,
}

impl FrameReader {
    pub fn new(io: ReadHalf<WebSocketIo>) -> Self {
        Self {
            io,
            input: Vec::new(),
            decoder: Decoder::default(),
        }
    }

    /// 读到下一条完整消息或控制帧；对端断开返回 `None`。可随时放弃等待，已读内容不会丢失。
    pub async fn recv(&mut self) -> Result<Option<Received>, String> {
        loop {
            if let Some(received) = self.decoder.next(&mut self.input)? {
                return Ok(Some(received));
            }
            self.input.reserve(READ_BYTES);
            match self.io.read_buf(&mut self.input).await {
                Ok(0) => return Ok(None),
                Ok(_) => {}
                Err(error) => return Err(format!("WebSocket receive failed: {error}")),
            }
        }
    }
}

#[derive(Debug, PartialEq)]
pub(super) enum Received {
    Text(String),
    Binary(Vec<u8>),
    Ping(Vec<u8>),
    Pong,
    Close {
        code: u16,
        reason: String,
        payload: Vec<u8>,
    },
}

struct Frame {
    opcode: Opcode,
    fin: bool,
    remaining: u64,
}

/// 增量解码：内容边到边拼，长度限制在收到帧头时就检查，不先缓存整帧。
#[derive(Default)]
struct Decoder {
    /// 输入中已经消费的字节数。
    consumed: usize,
    frame: Option<Frame>,
    /// 未完成的数据消息的类型。
    kind: Option<Opcode>,
    message: Vec<u8>,
    control: Vec<u8>,
}

impl Decoder {
    /// 从输入中取出下一项；不足一项时返回 `None`，并清掉已消费的输入。
    fn next(&mut self, input: &mut Vec<u8>) -> Result<Option<Received>, String> {
        loop {
            if self.frame.is_none() {
                let Some((frame, size)) = parse_header(&input[self.consumed..])? else {
                    break;
                };
                self.admit(&frame)?;
                self.consumed += size;
                self.frame = Some(frame);
            }
            let frame = self.frame.as_mut().expect("frame was just parsed");
            let available = &input[self.consumed..];
            let size = frame.remaining.min(available.len() as u64) as usize;
            let payload = if frame.opcode.is_control() {
                &mut self.control
            } else {
                &mut self.message
            };
            payload.extend_from_slice(&available[..size]);
            self.consumed += size;
            frame.remaining -= size as u64;
            if frame.remaining != 0 {
                break;
            }
            let (opcode, fin) = (frame.opcode, frame.fin);
            self.frame = None;
            if opcode.is_control() {
                return self.finish_control(opcode).map(Some);
            }
            if fin {
                return self.finish_message().map(Some);
            }
        }
        input.drain(..self.consumed);
        self.consumed = 0;
        Ok(None)
    }

    /// 校验分片先后与长度限制，并记下新消息的类型。
    fn admit(&mut self, frame: &Frame) -> Result<(), String> {
        if !frame.opcode.is_control() {
            match (frame.opcode, self.kind) {
                (Opcode::Continuation, None) => {
                    return Err(invalid("continuation frame without a message"));
                }
                (Opcode::Continuation, Some(_)) => {}
                (_, Some(_)) => return Err(invalid("new message before the previous one ended")),
                (opcode, None) => self.kind = Some(opcode),
            }
        }
        if frame.remaining > MAX_FRAME_BYTES {
            return Err("WebSocket frame exceeds size limit".to_owned());
        }
        if !frame.opcode.is_control()
            && self.message.len() as u64 + frame.remaining > MAX_MESSAGE_BYTES
        {
            return Err("WebSocket message exceeds size limit".to_owned());
        }
        Ok(())
    }

    fn finish_control(&mut self, opcode: Opcode) -> Result<Received, String> {
        let payload = std::mem::take(&mut self.control);
        Ok(match opcode {
            Opcode::Ping => Received::Ping(payload),
            Opcode::Pong => Received::Pong,
            _ => {
                let (code, reason) = parse_close(&payload)?;
                Received::Close {
                    code,
                    reason,
                    payload,
                }
            }
        })
    }

    fn finish_message(&mut self) -> Result<Received, String> {
        let message = std::mem::take(&mut self.message);
        Ok(if self.kind.take() == Some(Opcode::Text) {
            Received::Text(
                String::from_utf8(message).map_err(|_| "WebSocket text is not valid UTF-8")?,
            )
        } else {
            Received::Binary(message)
        })
    }
}

fn invalid(reason: &str) -> String {
    format!("WebSocket receive failed: {reason}")
}

/// 解析帧头，返回帧与帧头字节数；字节不足时返回 `None`。服务器帧不得带掩码，长度须用最短写法。
fn parse_header(input: &[u8]) -> Result<Option<(Frame, usize)>, String> {
    let [first, second, rest @ ..] = input else {
        return Ok(None);
    };
    let fin = first & 0x80 != 0;
    if first & 0x70 != 0 {
        return Err(invalid("reserved bits are set"));
    }
    let opcode = Opcode::parse(first & 0x0f).ok_or_else(|| invalid("unknown opcode"))?;
    if second & 0x80 != 0 {
        return Err(invalid("server frame is masked"));
    }
    let (remaining, size) = match second & 0x7f {
        126 => match rest.first_chunk() {
            Some(len) => (u64::from(u16::from_be_bytes(*len)), 4),
            None => return Ok(None),
        },
        127 => match rest.first_chunk() {
            Some(len) => (u64::from_be_bytes(*len), 10),
            None => return Ok(None),
        },
        len => (u64::from(len), 2),
    };
    if size == 4 && remaining < 126 || size == 10 && (remaining <= 0xffff || remaining >> 63 != 0) {
        return Err(invalid("invalid payload length encoding"));
    }
    if opcode.is_control() && (!fin || remaining > MAX_CONTROL_BYTES) {
        return Err(invalid("fragmented or oversized control frame"));
    }
    Ok(Some((
        Frame {
            opcode,
            fin,
            remaining,
        },
        size,
    )))
}

pub(super) fn parse_close(payload: &[u8]) -> Result<(u16, String), String> {
    if payload.is_empty() {
        return Ok((1005, String::new()));
    }
    if payload.len() < 2 || payload.len() > 125 {
        return Err("WebSocket close payload has invalid length".to_owned());
    }
    let code = u16::from_be_bytes([payload[0], payload[1]]);
    if !matches!(code, 1000..=1003 | 1007..=1014 | 3000..=4999) {
        return Err(format!("WebSocket received invalid close code {code}"));
    }
    let reason = std::str::from_utf8(&payload[2..])
        .map_err(|_| "WebSocket close reason is not valid UTF-8")?
        .to_owned();
    Ok((code, reason))
}

pub(super) fn close_payload(code: Option<u16>, reason: String) -> Result<Vec<u8>, String> {
    let Some(code) = code else {
        return Ok(Vec::new());
    };
    let mut payload = code.to_be_bytes().to_vec();
    payload.extend_from_slice(reason.as_bytes());
    parse_close(&payload)?;
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 按给定块大小喂入，收集全部结果，直到出错或输入耗尽。
    fn decode(bytes: &[u8], chunk: usize) -> Result<Vec<Received>, String> {
        let (mut decoder, mut input, mut out) = (Decoder::default(), Vec::new(), Vec::new());
        for part in bytes.chunks(chunk) {
            input.extend_from_slice(part);
            while let Some(received) = decoder.next(&mut input)? {
                out.push(received);
            }
        }
        Ok(out)
    }

    /// 分块方式不影响结果；控制帧可以插在分片消息中间。
    #[test]
    fn decoding_is_independent_of_read_boundaries() {
        let long = vec![b'x'; 300];
        let mut bytes = vec![
            0x01, 2, b'a', b'b', 0x89, 1, 7, 0x00, 0, 0x8a, 0, 0x80, 1, b'c',
        ];
        bytes.extend([0x82, 126, 1, 44]);
        bytes.extend(&long);
        bytes.extend([0x88, 4, 0x03, 0xe8, b'o', b'k']);
        for chunk in [1, 2, 3, 7, bytes.len()] {
            assert_eq!(
                decode(&bytes, chunk).unwrap(),
                [
                    Received::Ping(vec![7]),
                    Received::Pong,
                    Received::Text("abc".to_owned()),
                    Received::Binary(long.clone()),
                    Received::Close {
                        code: 1000,
                        reason: "ok".to_owned(),
                        payload: vec![0x03, 0xe8, b'o', b'k'],
                    },
                ],
                "chunk {chunk}"
            );
        }
    }

    #[test]
    fn malformed_frame_headers_are_rejected() {
        for bytes in [
            vec![0xc1, 0],                              // RSV1，未协商压缩
            vec![0x83, 0],                              // 未定义的 opcode
            vec![0x81, 0x80, 0, 0, 0, 0],               // 服务器帧带掩码
            vec![0x80, 0],                              // 没有开头的延续帧
            vec![0x01, 0, 0x81, 0],                     // 上一条消息未结束
            vec![0x09, 0],                              // 控制帧分片
            vec![0x89, 126, 0, 126],                    // 控制帧过长
            vec![0x82, 126, 0, 125],                    // 长度未用最短写法
            vec![0x82, 127, 0, 0, 0, 0, 0, 0, 0xff, 0xff],
            vec![0x82, 127, 0x80, 0, 0, 0, 0, 0, 0, 0], // 最高位必须为 0
        ] {
            let error = decode(&bytes, 1).unwrap_err();
            assert!(error.starts_with("WebSocket receive failed:"), "{bytes:02x?}: {error}");
        }
    }

    /// 各长度档的帧头与掩码。
    #[test]
    fn outgoing_frames_are_masked_with_the_shortest_length() {
        for (len, header) in [
            (0, vec![0x82, 0x80]),
            (125, vec![0x82, 0x80 | 125]),
            (126, vec![0x82, 0x80 | 126, 0, 126]),
            (65_535, vec![0x82, 0x80 | 126, 0xff, 0xff]),
            (65_536, vec![0x82, 0x80 | 127, 0, 0, 0, 0, 0, 1, 0, 0]),
        ] {
            let data: Vec<u8> = (0..len).map(|index| index as u8).collect();
            let mask = [1, 2, 3, 4];
            let frame = OutgoingFrame {
                opcode: Opcode::Binary,
                fin: true,
                data: data.clone(),
            };
            let bytes = frame.encode(mask);
            assert_eq!(bytes[..header.len()], header, "{len}");
            assert_eq!(bytes[header.len()..header.len() + 4], mask, "{len}");
            let unmasked: Vec<u8> = bytes[header.len() + 4..]
                .iter()
                .enumerate()
                .map(|(index, byte)| byte ^ mask[index % 4])
                .collect();
            assert_eq!(unmasked, data, "{len}");
        }
    }
}
