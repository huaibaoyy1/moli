use std::{
    collections::{HashMap, VecDeque},
    sync::atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;

use crate::{MessagePortId, MessagePortTask, MessagePortWake};

/// 一次锁内观察后取出的端口队列项，返回时不再持有锁。
#[derive(Debug, Eq, PartialEq)]
pub enum MessagePortPoll<P> {
    Removed,
    Idle,
    Message(P),
    Close,
}

/// 已移除的端口和仍待宿主回收的资源，持有它不占 registry 锁。
#[derive(Debug)]
pub struct DiscardedMessagePort<P, O> {
    pub port_id: MessagePortId,
    pub owner: Option<O>,
    pub pending_messages: VecDeque<P>,
}

#[derive(Debug, Default)]
struct MessagePortState<P, O> {
    peer_id: Option<MessagePortId>,
    owner: Option<O>,
    pending_messages: VecDeque<P>,
    pending_close: bool,
    close_after_delivery: bool,
    active_delivery_depth: usize,
    attachment: u64,
    delivered: u64,
}

impl<P, O: Clone> MessagePortState<P, O> {
    /// 取当前所有者与消息上界；缺少待交付项或所有者时返回空。
    fn wake(&self, port_id: MessagePortId) -> Option<MessagePortWake<O>> {
        if self.pending_messages.is_empty() && !self.pending_close { return None; }
        Some(MessagePortWake {
            port_id,
            owner: self.owner.clone()?,
            delivered: self.delivered,
            task: MessagePortTask {
                attachment: self.attachment,
                through_message: self.delivered + self.pending_messages.len() as u64,
                includes_close: self.pending_close,
            },
        })
    }

    /// 检查任务还覆盖一条现存消息或关闭事件，转移前的任务不再有效。
    fn can_deliver(&self, task: MessagePortTask) -> bool {
        self.owner.is_some() && self.attachment == task.attachment
            && ((!self.pending_messages.is_empty() && self.delivered < task.through_message)
                || (task.includes_close && self.pending_close))
    }
}

/// Registry for MessagePort endpoint state.
#[derive(Debug)]
pub struct MessagePortRegistry<P, O> {
    ports: Mutex<HashMap<MessagePortId, MessagePortState<P, O>>>,
    next_port_id: AtomicU64,
}

impl<P, O> Default for MessagePortRegistry<P, O> {
    fn default() -> Self {
        Self {
            ports: Mutex::default(),
            next_port_id: AtomicU64::new(1),
        }
    }
}

impl<P, O> MessagePortRegistry<P, O>
where
    O: Clone,
{
    fn next_message_port_id(&self) -> MessagePortId {
        self.next_port_id.fetch_add(1, Ordering::Relaxed).max(1)
    }

    /// Register a single unentangled MessagePort endpoint.
    pub fn create_message_port(&self, owner: O) -> MessagePortId {
        let port_id = self.next_message_port_id();
        self.ports.lock().insert(
            port_id,
            MessagePortState {
                peer_id: None,
                owner: Some(owner),
                pending_messages: VecDeque::new(),
                pending_close: false,
                close_after_delivery: false,
                active_delivery_depth: 0,
                attachment: 1,
                delivered: 0,
            },
        );
        port_id
    }

    /// Register an entangled pair of MessagePort endpoints.
    pub fn create_entangled_message_port_pair(&self, owner: O) -> (MessagePortId, MessagePortId) {
        let port1 = self.next_message_port_id();
        let port2 = self.next_message_port_id();
        let mut ports = self.ports.lock();
        ports.insert(
            port1,
            MessagePortState {
                peer_id: Some(port2),
                owner: Some(owner.clone()),
                pending_messages: VecDeque::new(),
                pending_close: false,
                close_after_delivery: false,
                active_delivery_depth: 0,
                attachment: 1,
                delivered: 0,
            },
        );
        ports.insert(
            port2,
            MessagePortState {
                peer_id: Some(port1),
                owner: Some(owner),
                pending_messages: VecDeque::new(),
                pending_close: false,
                close_after_delivery: false,
                active_delivery_depth: 0,
                attachment: 1,
                delivered: 0,
            },
        );
        (port1, port2)
    }

    /// Attach an embedding owner after a port is transferred or materialized.
    ///
    /// Returns a wake target when the port already has queued messages or a
    /// pending close event.
    pub fn attach_message_port_owner(
        &self,
        port_id: MessagePortId,
        owner: O,
    ) -> Option<MessagePortWake<O>> {
        let mut ports = self.ports.lock();
        let state = ports.get_mut(&port_id)?;
        state.owner = Some(owner);
        state.attachment += 1;
        state.wake(port_id)
    }

    /// Detach owner state before transferring a port to another context.
    pub fn detach_message_port_owner_for_transfer(&self, port_id: MessagePortId) {
        if let Some(state) = self.ports.lock().get_mut(&port_id) {
            state.owner = None;
        }
    }

    /// Clear a stale owner after the embedding layer failed to schedule it.
    pub fn clear_message_port_task_owner(&self, port_id: MessagePortId, task: MessagePortTask) {
        if let Some(state) = self.ports.lock().get_mut(&port_id)
            && state.attachment == task.attachment
        {
            state.owner = None;
        }
    }

    /// Return the owner that should be woken for already queued work.
    pub fn wake_message_port_if_pending(
        &self,
        port_id: MessagePortId,
    ) -> Option<MessagePortWake<O>> {
        self.ports.lock().get(&port_id)?.wake(port_id)
    }

    /// 获取任务当前所有者，用于延续该任务仍未消费的部分。
    pub fn message_port_task_owner(&self, port_id: MessagePortId, task: MessagePortTask) -> Option<O> {
        let ports = self.ports.lock();
        let state = ports.get(&port_id)?;
        state.can_deliver(task).then(|| state.owner.clone()).flatten()
    }

    /// Capture the destination before an embedding runs author code.
    pub fn message_port_peer_id(&self, port_id: MessagePortId) -> Option<MessagePortId> {
        self.ports.lock().get(&port_id)?.peer_id
    }

    /// Enqueue to a previously captured destination, even if its source has
    /// since been disentangled. Port ids survive transfer to another owner.
    pub fn enqueue_message_to_endpoint(&self, port_id: MessagePortId, payload: P) -> bool {
        self.try_enqueue_message_to_endpoint(port_id, payload).is_ok()
    }

    /// 将 `payload` 排入 `port_id`，不存在时原样退回，供宿主在锁外回收附件。
    pub fn try_enqueue_message_to_endpoint(&self, port_id: MessagePortId, payload: P) -> Result<(), P> {
        let mut ports = self.ports.lock();
        let Some(state) = ports.get_mut(&port_id) else {
            return Err(payload);
        };
        if state.close_after_delivery { return Err(payload); }
        state.pending_messages.push_back(payload);
        Ok(())
    }

    /// Enqueue a message to the peer endpoint and return the target peer id.
    pub fn enqueue_message_to_message_port(
        &self,
        port_id: MessagePortId,
        payload: P,
    ) -> Option<MessagePortId> {
        self.try_enqueue_message_to_message_port(port_id, payload).ok()
    }

    /// 从 `port_id` 向当前 peer 写入 `payload`。无目标时退回附件，成功返回 peer ID。
    pub fn try_enqueue_message_to_message_port(&self, port_id: MessagePortId, payload: P) -> Result<MessagePortId, P> {
        let mut ports = self.ports.lock();
        let Some(peer_id) = ports.get(&port_id).and_then(|state| state.peer_id) else { return Err(payload); };
        let Some(peer_state) = ports.get_mut(&peer_id) else { return Err(payload); };
        peer_state.pending_messages.push_back(payload);
        Ok(peer_id)
    }

    /// 观察 `port_id` 并最多取出一项。`started` 只启用普通消息；peer close 始终可取，已启动队列优先交付消息。
    /// 端口缺失返回 `Removed`，空闲返回 `Idle`。调用方在锁外进行反序列化和回调。
    pub fn poll_message_port(&self, port_id: MessagePortId, started: bool) -> MessagePortPoll<P> {
        self.poll_message_port_inner(port_id, started, None).unwrap_or(MessagePortPoll::Idle)
    }

    /// 只消费 Worker 已选任务覆盖的一项。返回 None 表示等待 start()。
    pub fn poll_message_port_task(&self, port_id: MessagePortId, started: bool, task: MessagePortTask) -> Option<MessagePortPoll<P>> {
        self.poll_message_port_inner(port_id, started, Some(task))
    }

    /// 把任务授权与出队合为一次锁内操作，换所有者后旧任务不读取新队列。
    fn poll_message_port_inner(&self, port_id: MessagePortId, started: bool, task: Option<MessagePortTask>) -> Option<MessagePortPoll<P>> {
        let mut ports = self.ports.lock();
        let Some(state) = ports.get_mut(&port_id) else { return Some(MessagePortPoll::Removed); };
        if task.is_some_and(|task| !state.can_deliver(task)) { return Some(MessagePortPoll::Idle); }
        if started && task.is_none_or(|task| state.delivered < task.through_message)
            && let Some(payload) = state.pending_messages.pop_front()
        {
            state.delivered += 1;
            return Some(MessagePortPoll::Message(payload));
        }
        if task.is_none_or(|task| task.includes_close) && std::mem::take(&mut state.pending_close) {
            return Some(MessagePortPoll::Close);
        }
        if task.is_some() && !started { None } else { Some(MessagePortPoll::Idle) }
    }

    /// Pop one pending message for a port.
    pub fn take_pending_message_port_message(&self, port_id: MessagePortId) -> Option<P> {
        let mut ports = self.ports.lock();
        let state = ports.get_mut(&port_id)?;
        let message = state.pending_messages.pop_front()?;
        state.delivered += 1;
        Some(message)
    }

    /// Whether the endpoint still has registry state.
    ///
    /// A close performed from inside a message callback retains the closed
    /// endpoint until every message accepted before that callback has been
    /// delivered. Embedders use this to keep the detached wrapper alive for
    /// those already-queued delivery tasks without keeping ordinary closed
    /// wrappers alive indefinitely.
    pub fn contains_message_port(&self, port_id: MessagePortId) -> bool {
        self.ports.lock().contains_key(&port_id)
    }

    /// Number of live endpoint records retained by the registry.
    ///
    /// Embedders use this for lifecycle diagnostics and to prove that transfer
    /// failure or an unclaimed transfer entry did not orphan either endpoint.
    pub fn endpoint_count(&self) -> usize {
        self.ports.lock().len()
    }

    /// Discard an entire entangled channel without publishing a peer close
    /// event.
    ///
    /// This is a transaction-rollback operation for internal channels that
    /// were never handed to author code. Ordinary `MessagePort.close()` must
    /// use [`Self::close_message_port`] so the peer can observe its normal
    /// close lifecycle.
    pub fn discard_message_port_channel(&self, port_id: MessagePortId) -> Vec<MessagePortId> {
        self.discard_message_port_channel_with_pending(port_id).into_iter().map(|port| port.port_id).collect()
    }

    /// 回滚 `port_id` 的整个私有通道，返回已移除端口的 owner 和待交付附件。不存在返回空，调用方在锁外清理。
    pub fn discard_message_port_channel_with_pending(&self, port_id: MessagePortId) -> Vec<DiscardedMessagePort<P, O>> {
        let mut ports = self.ports.lock();
        let Some(state) = ports.remove(&port_id) else {
            return Vec::new();
        };
        let peer = state.peer_id.and_then(|id| ports.remove(&id).map(|state| (id, state)));
        drop(ports);
        let mut discarded = vec![DiscardedMessagePort { port_id, owner: state.owner, pending_messages: state.pending_messages }];
        if let Some((port_id, state)) = peer {
            discarded.push(DiscardedMessagePort { port_id, owner: state.owner, pending_messages: state.pending_messages });
        }
        discarded
    }

    /// Mark the start of message callback delivery for close cleanup ordering.
    pub fn begin_message_port_message_delivery(&self, port_id: MessagePortId) {
        if let Some(state) = self.ports.lock().get_mut(&port_id) {
            state.active_delivery_depth = state.active_delivery_depth.saturating_add(1);
        }
    }

    /// Mark the end of message callback delivery and remove deferred closed
    /// endpoints when they no longer have queued work.
    pub fn finish_message_port_message_delivery(&self, port_id: MessagePortId) {
        let mut ports = self.ports.lock();
        let remove = {
            let Some(state) = ports.get_mut(&port_id) else {
                return;
            };
            state.active_delivery_depth = state.active_delivery_depth.saturating_sub(1);
            state.close_after_delivery
                && state.active_delivery_depth == 0
                && state.pending_messages.is_empty()
                && !state.pending_close
        };
        if remove {
            ports.remove(&port_id);
        }
    }

    /// Take a pending close event for a port.
    pub fn take_pending_message_port_close(&self, port_id: MessagePortId) -> bool {
        let mut ports = self.ports.lock();
        let Some(state) = ports.get_mut(&port_id) else {
            return false;
        };
        if !state.pending_close {
            return false;
        }
        state.pending_close = false;
        true
    }

    /// Close a port endpoint and queue a close event for its peer.
    pub fn close_message_port(&self, port_id: MessagePortId) -> Option<MessagePortWake<O>> {
        self.close_message_port_with_pending(port_id).0
    }

    /// 关闭 `port_id` 并返回 peer 唤醒与被取消的队列。回调中关闭仍保留已有 backlog 供后续交付。
    pub fn close_message_port_with_pending(&self, port_id: MessagePortId) -> (Option<MessagePortWake<O>>, VecDeque<P>) {
        let mut ports = self.ports.lock();
        let (peer_id, remove_closed_side) = {
            let Some(state) = ports.get_mut(&port_id) else { return (None, VecDeque::new()); };
            let peer_id = state.peer_id.take();
            let remove_closed_side =
                state.active_delivery_depth == 0 || state.pending_messages.is_empty();
            if !remove_closed_side {
                state.close_after_delivery = true;
            }
            (peer_id, remove_closed_side)
        };
        let removed = remove_closed_side.then(|| ports.remove(&port_id)).flatten();
        let wake = peer_id.and_then(|peer_id| {
            let peer = ports.get_mut(&peer_id)?;
            peer.peer_id = None;
            peer.pending_close = true;
            peer.wake(peer_id)
        });
        drop(ports);
        (wake, removed.map_or_else(VecDeque::new, |state| state.pending_messages))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worker_wake_cannot_consume_newer_work_or_a_new_attachment() {
        let registry = MessagePortRegistry::<u8, u8>::default();
        let (sender, receiver) = registry.create_entangled_message_port_pair(1);
        registry.try_enqueue_message_to_message_port(sender, 1).unwrap();
        let first = registry.wake_message_port_if_pending(receiver).unwrap().task();
        assert_eq!(registry.poll_message_port_task(receiver, false, first), None);
        registry.try_enqueue_message_to_message_port(sender, 2).unwrap();
        assert_eq!(registry.poll_message_port_task(receiver, true, first), Some(MessagePortPoll::Message(1)));
        assert_eq!(registry.poll_message_port_task(receiver, true, first), Some(MessagePortPoll::Idle));
        let old = registry.wake_message_port_if_pending(receiver).unwrap().task();
        registry.detach_message_port_owner_for_transfer(receiver);
        let current = registry.attach_message_port_owner(receiver, 2).unwrap().task();
        registry.clear_message_port_task_owner(receiver, old);
        assert_eq!(registry.poll_message_port_task(receiver, true, old), Some(MessagePortPoll::Idle));
        assert_eq!(registry.poll_message_port_task(receiver, true, current), Some(MessagePortPoll::Message(2)));
    }

    #[test]
    fn poll_preserves_local_start_and_close_ordering() {
        let registry = MessagePortRegistry::<u8, u8>::default();
        for started in [false, true] {
            let (sender, receiver) = registry.create_entangled_message_port_pair(7);
            assert_eq!(registry.poll_message_port(receiver, started), MessagePortPoll::Idle);
            registry.enqueue_message_to_message_port(sender, 1).unwrap();
            registry.enqueue_message_to_message_port(sender, 2).unwrap();
            assert_eq!(registry.poll_message_port(receiver, false), MessagePortPoll::Idle);
            registry.close_message_port(sender);
            assert_eq!(registry.poll_message_port(sender, started), MessagePortPoll::Removed);
            if !started {
                assert_eq!(registry.poll_message_port(receiver, false), MessagePortPoll::Close);
            }
            assert_eq!(registry.poll_message_port(receiver, true), MessagePortPoll::Message(1));
            assert_eq!(registry.poll_message_port(receiver, true), MessagePortPoll::Message(2));
            if started {
                assert_eq!(registry.poll_message_port(receiver, true), MessagePortPoll::Close);
            }
            assert_eq!(registry.poll_message_port(receiver, true), MessagePortPoll::Idle);
        }
    }

    #[test]
    fn close_message_port_drops_closed_side_and_wakes_peer() {
        let registry = MessagePortRegistry::<Vec<u8>, u8>::default();
        let (closed_port, peer_port) = registry.create_entangled_message_port_pair(7);

        assert_eq!(
            registry.enqueue_message_to_message_port(peer_port, Vec::new()),
            Some(closed_port)
        );

        let wake = registry
            .close_message_port(closed_port)
            .expect("peer should be woken");
        assert_eq!(wake.port_id, peer_port);
        assert_eq!(wake.owner, 7);

        assert!(
            registry
                .take_pending_message_port_message(closed_port)
                .is_none()
        );
        assert!(registry.take_pending_message_port_close(peer_port));
        assert!(!registry.take_pending_message_port_close(peer_port));

        registry.close_message_port(peer_port);
        assert_eq!(registry.endpoint_count(), 0);
        assert!(
            registry
                .take_pending_message_port_message(peer_port)
                .is_none()
        );
    }

    #[test]
    fn discard_message_port_channel_removes_both_endpoints_without_a_close_wake() {
        let registry = MessagePortRegistry::<Vec<u8>, u8>::default();
        let (first, second) = registry.create_entangled_message_port_pair(7);
        assert_eq!(
            registry.enqueue_message_to_message_port(first, b"queued".to_vec()),
            Some(second)
        );

        let mut discarded = registry.discard_message_port_channel(second);
        discarded.sort_unstable();
        let mut expected = vec![first, second];
        expected.sort_unstable();
        assert_eq!(discarded, expected);
        assert_eq!(registry.endpoint_count(), 0);
        assert!(registry.wake_message_port_if_pending(first).is_none());
        assert!(registry.wake_message_port_if_pending(second).is_none());
    }

    #[test]
    fn attach_owner_returns_wake_for_pending_message() {
        let registry = MessagePortRegistry::<Vec<u8>, u8>::default();
        let (source, target) = registry.create_entangled_message_port_pair(1);
        registry.detach_message_port_owner_for_transfer(target);

        assert_eq!(
            registry.enqueue_message_to_message_port(source, b"hello".to_vec()),
            Some(target)
        );
        assert!(
            registry.wake_message_port_if_pending(target).is_none(),
            "detached ports have no owner to wake"
        );

        let wake = registry
            .attach_message_port_owner(target, 2)
            .expect("reattached owner should be woken");
        assert_eq!(wake.port_id, target);
        assert_eq!(wake.owner, 2);
        assert_eq!(
            registry.take_pending_message_port_message(target),
            Some(b"hello".to_vec())
        );
    }

    #[test]
    fn attach_owner_returns_wake_for_pending_close() {
        let registry = MessagePortRegistry::<Vec<u8>, u8>::default();
        let (source, target) = registry.create_entangled_message_port_pair(1);
        registry.detach_message_port_owner_for_transfer(target);

        assert!(
            registry.close_message_port(source).is_none(),
            "detached target has no owner to wake for close"
        );
        assert!(
            registry.wake_message_port_if_pending(target).is_none(),
            "detached target still has no owner before reattach"
        );

        let wake = registry
            .attach_message_port_owner(target, 2)
            .expect("reattached owner should be woken for close");
        assert_eq!(wake.port_id, target);
        assert_eq!(wake.owner, 2);
        assert!(registry.take_pending_message_port_close(target));
        assert!(!registry.take_pending_message_port_close(target));
    }

    #[test]
    fn close_during_delivery_retains_endpoint_until_queued_messages_are_consumed() {
        let registry = MessagePortRegistry::<Vec<u8>, u8>::default();
        let (closed_port, peer_port) = registry.create_entangled_message_port_pair(1);
        registry.enqueue_message_to_message_port(peer_port, b"first".to_vec());
        registry.enqueue_message_to_message_port(peer_port, b"second".to_vec());

        assert_eq!(
            registry.take_pending_message_port_message(closed_port),
            Some(b"first".to_vec())
        );
        registry.begin_message_port_message_delivery(closed_port);
        registry.close_message_port(closed_port);
        registry.finish_message_port_message_delivery(closed_port);

        assert!(registry.contains_message_port(closed_port));
        assert_eq!(
            registry.take_pending_message_port_message(closed_port),
            Some(b"second".to_vec())
        );
        registry.begin_message_port_message_delivery(closed_port);
        registry.finish_message_port_message_delivery(closed_port);
        assert!(!registry.contains_message_port(closed_port));
    }
}
