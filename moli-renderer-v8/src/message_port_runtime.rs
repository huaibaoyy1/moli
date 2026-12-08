use std::{collections::VecDeque, sync::Arc};

pub(crate) use moli_message_port::{MessagePortPoll, MessagePortTask};
use moli_message_port::{MessagePortRegistry as CoreMessagePortRegistry, MessagePortWake};
use tokio::sync::mpsc;

use crate::{
    page_task_queue::RendererPageMessagePortDeliveryProducer,
    structured_clone::V8StructuredClonePayload, types::MessagePortId, worker::WorkerMessage,
};

#[derive(Clone, Debug)]
pub(crate) enum MessagePortOwner {
    Page(RendererPageMessagePortDeliveryProducer),
    Worker(mpsc::UnboundedSender<WorkerMessage>),
}

type CoreRegistry = CoreMessagePortRegistry<V8StructuredClonePayload, MessagePortOwner>;

#[derive(Debug, Default)]
pub(crate) struct RendererMessagePortRegistry {
    inner: CoreRegistry,
}

pub(crate) type SharedMessagePortRegistry = Arc<RendererMessagePortRegistry>;

pub(crate) fn new_message_port_registry() -> SharedMessagePortRegistry {
    Arc::new(RendererMessagePortRegistry::default())
}

fn wake_owner(owner: &MessagePortOwner, port_id: MessagePortId, task: MessagePortTask) -> bool {
    match owner {
        MessagePortOwner::Page(producer) => producer.send(port_id).is_ok(),
        MessagePortOwner::Worker(sender) => {
            sender.send(WorkerMessage::MessagePortWake(port_id, task)).is_ok()
        }
    }
}

impl RendererMessagePortRegistry {
    fn wake_port_if_owned(&self, wake: Option<MessagePortWake<MessagePortOwner>>) {
        let Some(wake) = wake else {
            return;
        };
        if wake_owner(&wake.owner, wake.port_id, wake.task()) {
            return;
        }
        self.inner.clear_message_port_task_owner(wake.port_id, wake.task());
    }

    pub(crate) fn create_entangled_message_port_pair(
        &self,
        owner: MessagePortOwner,
    ) -> (MessagePortId, MessagePortId) {
        self.inner.create_entangled_message_port_pair(owner)
    }

    pub(crate) fn attach_message_port_owner(
        &self,
        port_id: MessagePortId,
        owner: MessagePortOwner,
    ) {
        // Materializing a transferred MessagePort only binds its new owner.
        // Like Blink's Entangle(), it does not enable the port's message
        // queue. `start()` or installing `onmessage` publishes the first task
        // for payloads retained during transfer.
        let _ = self.inner.attach_message_port_owner(port_id, owner);
    }

    pub(crate) fn detach_message_port_owner_for_transfer(&self, port_id: MessagePortId) {
        self.inner.detach_message_port_owner_for_transfer(port_id);
    }

    pub(crate) fn wake_message_port_if_pending(&self, port_id: MessagePortId) {
        self.wake_port_if_owned(self.inner.wake_message_port_if_pending(port_id));
    }

    /// 启用端口时，Worker 按已积压的消息依次投递，Window 沿用自身仲裁器。
    pub(crate) fn wake_started_message_port(&self, port_id: MessagePortId) {
        let Some(wake) = self.inner.wake_message_port_if_pending(port_id) else { return; };
        match &wake.owner {
            MessagePortOwner::Page(_) => self.wake_port_if_owned(Some(wake)),
            MessagePortOwner::Worker(_) => {
                for task in wake.tasks() {
                    if !wake_owner(&wake.owner, port_id, task) {
                        self.inner.clear_message_port_task_owner(port_id, task);
                        return;
                    }
                }
            }
        }
    }

    /// 当前回合结束后只续投同一所有者、同一上界内尚未交付的事件。
    pub(crate) fn continue_worker_message_port_task(&self, port_id: MessagePortId, task: MessagePortTask) {
        if let Some(owner) = self.inner.message_port_task_owner(port_id, task)
            && !wake_owner(&owner, port_id, task)
        {
            self.inner.clear_message_port_task_owner(port_id, task);
        }
    }

    pub(crate) fn enqueue_message_to_message_port(
        &self,
        port_id: MessagePortId,
        payload: V8StructuredClonePayload,
    ) -> Option<MessagePortId> {
        match self.inner.try_enqueue_message_to_message_port(port_id, payload) {
            Ok(peer_id) => Some(peer_id),
            Err(payload) => { self.discard_message(payload); None }
        }
    }

    pub(crate) fn message_port_peer_id(&self, port_id: MessagePortId) -> Option<MessagePortId> {
        self.inner.message_port_peer_id(port_id)
    }

    pub(crate) fn enqueue_message_to_endpoint(
        &self,
        port_id: MessagePortId,
        payload: V8StructuredClonePayload,
    ) -> bool {
        match self.inner.try_enqueue_message_to_endpoint(port_id, payload) {
            Ok(()) => true,
            Err(payload) => { self.discard_message(payload); false }
        }
    }

    /// 按 `started` 原子读取 `port_id` 的下一项，端口缺失和无事件分别返回。
    pub(crate) fn poll_message_port(&self, port_id: MessagePortId, started: bool) -> MessagePortPoll<V8StructuredClonePayload> {
        self.inner.poll_message_port(port_id, started)
    }

    /// 只读取 Worker 当前任务的消息；None 表示该端口尚未启动。
    pub(crate) fn poll_worker_message_port_task(&self, port_id: MessagePortId, started: bool, task: MessagePortTask) -> Option<MessagePortPoll<V8StructuredClonePayload>> {
        self.inner.poll_message_port_task(port_id, started, task)
    }

    #[cfg(test)]
    pub(crate) fn take_pending_message_port_message(
        &self,
        port_id: MessagePortId,
    ) -> Option<V8StructuredClonePayload> {
        self.inner.take_pending_message_port_message(port_id)
    }

    pub(crate) fn contains_message_port(&self, port_id: MessagePortId) -> bool {
        self.inner.contains_message_port(port_id)
    }

    pub(crate) fn discard_message_port_channel(
        &self,
        port_id: MessagePortId,
    ) -> Vec<MessagePortId> {
        let mut queue = VecDeque::new();
        let port_ids = self.discard_channel(port_id, &mut queue);
        self.discard_messages(queue);
        port_ids
    }

    #[cfg(test)]
    pub(crate) fn endpoint_count(&self) -> usize {
        self.inner.endpoint_count()
    }

    pub(crate) fn begin_message_port_message_delivery(&self, port_id: MessagePortId) {
        self.inner.begin_message_port_message_delivery(port_id);
    }

    pub(crate) fn finish_message_port_message_delivery(&self, port_id: MessagePortId) {
        self.inner.finish_message_port_message_delivery(port_id);
    }

    #[cfg(test)]
    pub(crate) fn take_pending_message_port_close(&self, port_id: MessagePortId) -> bool {
        self.inner.take_pending_message_port_close(port_id)
    }

    pub(crate) fn close_message_port(&self, port_id: MessagePortId) {
        let (wake, queue) = self.inner.close_message_port_with_pending(port_id);
        self.wake_port_if_owned(wake);
        self.discard_messages(queue);
    }

    /// 回收未交付 `payload` 中的端口与私有流通道。只通过所属线程发出唤醒，无 V8 调用。
    pub(crate) fn discard_message(&self, payload: V8StructuredClonePayload) {
        self.discard_messages(VecDeque::from([payload]));
    }

    /// 在 registry 锁外迭代回收 `queue`，附件引出的积压继续排队，避免递归释放。
    fn discard_messages(&self, mut queue: VecDeque<V8StructuredClonePayload>) {
        while let Some(payload) = queue.pop_front() {
            for &port_id in payload.transferred_message_ports() {
                let (wake, pending) = self.inner.close_message_port_with_pending(port_id);
                self.wake_port_if_owned(wake);
                queue.extend(pending);
            }
            for port_id in payload.transferred_stream_port_ids() {
                self.discard_channel(port_id, &mut queue);
            }
        }
    }

    /// 移除 `port_id` 的私有通道并把遗留消息并入 `queue`。返回已移除的直接端点 ID，唤醒 owner 释放 wrapper。
    fn discard_channel(&self, port_id: MessagePortId, queue: &mut VecDeque<V8StructuredClonePayload>) -> Vec<MessagePortId> {
        let removed = self.inner.discard_message_port_channel_with_pending(port_id);
        let mut ids = Vec::with_capacity(removed.len());
        for endpoint in removed {
            ids.push(endpoint.port_id);
            queue.extend(endpoint.pending_messages);
            if let Some(owner) = endpoint.owner {
                let _ = wake_owner(&owner, endpoint.port_id, MessagePortTask::DISCARDED);
            }
        }
        ids
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn worker_owner() -> (MessagePortOwner, mpsc::UnboundedReceiver<WorkerMessage>) {
        let (sender, receiver) = mpsc::unbounded_channel();
        (MessagePortOwner::Worker(sender), receiver)
    }

    fn take_message_port_wake(
        receiver: &mut mpsc::UnboundedReceiver<WorkerMessage>,
    ) -> MessagePortId {
        match receiver.try_recv() {
            Ok(WorkerMessage::MessagePortWake(port_id, _)) => port_id,
            Ok(other) => panic!("expected MessagePort wake, got {other:?}"),
            Err(error) => panic!("expected MessagePort wake, got {error:?}"),
        }
    }

    #[test]
    fn close_receiver_releases_nested_transfers_but_retains_peer_notifications() {
        let (owner, mut wakes) = worker_owner();
        let registry = new_message_port_registry();
        let (root, peer) = registry.create_entangled_message_port_pair(owner.clone());
        let mut peers = vec![peer];
        let mut receiver = root;
        for _ in 0..256 {
            let (nested, peer) = registry.create_entangled_message_port_pair(owner.clone());
            registry.detach_message_port_owner_for_transfer(nested);
            let mut payload = V8StructuredClonePayload::default();
            payload.base.transferred_message_ports.push(nested);
            assert!(registry.enqueue_message_to_endpoint(receiver, payload));
            receiver = nested;
            peers.push(peer);
        }
        registry.close_message_port(root);
        assert_eq!(registry.endpoint_count(), peers.len());
        for peer in peers {
            assert_eq!(take_message_port_wake(&mut wakes), peer);
            assert!(matches!(registry.poll_message_port(peer, true), MessagePortPoll::Close));
            registry.close_message_port(peer);
        }
        assert_eq!(registry.endpoint_count(), 0);
    }

    #[test]
    fn close_message_port_drops_closed_side_and_wakes_peer() {
        let (owner, mut wake_rx) = worker_owner();
        let registry = new_message_port_registry();
        let (closed_port, peer_port) = registry.create_entangled_message_port_pair(owner);

        assert_eq!(
            registry
                .enqueue_message_to_message_port(peer_port, V8StructuredClonePayload::default()),
            Some(closed_port)
        );

        registry.close_message_port(closed_port);

        assert!(
            registry
                .take_pending_message_port_message(closed_port)
                .is_none()
        );
        assert!(registry.take_pending_message_port_close(peer_port));
        assert!(!registry.take_pending_message_port_close(peer_port));

        assert_eq!(take_message_port_wake(&mut wake_rx), peer_port);

        registry.close_message_port(peer_port);
        assert!(
            registry
                .take_pending_message_port_message(peer_port)
                .is_none()
        );
    }

    #[test]
    fn separate_registries_do_not_share_port_state() {
        let (left_owner, mut left_wake_rx) = worker_owner();
        let (right_owner, mut right_wake_rx) = worker_owner();
        let left = new_message_port_registry();
        let right = new_message_port_registry();
        let (left_source, left_target) = left.create_entangled_message_port_pair(left_owner);
        let (right_source, right_target) = right.create_entangled_message_port_pair(right_owner);

        assert_eq!(left_source, right_source);
        assert_eq!(left_target, right_target);

        left.enqueue_message_to_message_port(left_source, V8StructuredClonePayload::default());
        left.wake_message_port_if_pending(left_target);

        assert!(
            left.take_pending_message_port_message(left_target)
                .is_some()
        );
        assert!(
            right
                .take_pending_message_port_message(right_target)
                .is_none()
        );
        assert_eq!(take_message_port_wake(&mut left_wake_rx), left_target);
        assert!(matches!(
            right_wake_rx.try_recv(),
            Err(mpsc::error::TryRecvError::Empty)
        ));
    }

    #[test]
    fn transferred_message_waits_for_activation_after_owner_reattach() {
        let (stale_owner, stale_wake_rx) = worker_owner();
        let registry = new_message_port_registry();
        let (source, target) = registry.create_entangled_message_port_pair(stale_owner);
        drop(stale_wake_rx);

        assert_eq!(
            registry.enqueue_message_to_message_port(source, V8StructuredClonePayload::default()),
            Some(target)
        );
        registry.wake_message_port_if_pending(target);

        let (fresh_owner, mut fresh_wake_rx) = worker_owner();
        registry.attach_message_port_owner(target, fresh_owner);
        assert!(matches!(
            fresh_wake_rx.try_recv(),
            Err(mpsc::error::TryRecvError::Empty)
        ));
        registry.wake_message_port_if_pending(target);
        assert_eq!(take_message_port_wake(&mut fresh_wake_rx), target);
        assert!(
            registry.take_pending_message_port_message(target).is_some(),
            "pending message should survive stale owner wake failure"
        );
    }
}
