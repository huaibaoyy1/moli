use crate::MessagePortId;

/// 同一所有者的一段已接受交付，避免旧唤醒消费转移后或后来入队的消息。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MessagePortTask {
    pub(crate) attachment: u64,
    pub(crate) through_message: u64,
    pub(crate) includes_close: bool,
}

impl MessagePortTask {
    /// 只唤醒宿主清理已移除端点的旧包装，不读取消息。
    pub const DISCARDED: Self = Self { attachment: 0, through_message: 0, includes_close: false };
}

/// Owner wake target for a port with pending work.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessagePortWake<O> {
    /// Port whose owner should be scheduled.
    pub port_id: MessagePortId,
    /// Embedding-owned wake handle.
    pub owner: O,
    pub(crate) delivered: u64,
    pub(crate) task: MessagePortTask,
}

impl<O> MessagePortWake<O> {
    /// 返回此次唤醒覆盖的消息上界；不修改队列。
    pub fn task(&self) -> MessagePortTask { self.task }

    /// 为启动前积压的消息生成逐条任务，避免这一批占用一个 Worker 回合。
    pub fn tasks(&self) -> impl Iterator<Item = MessagePortTask> + '_ {
        (self.delivered + 1..=self.task.through_message)
            .map(|through_message| MessagePortTask { through_message, includes_close: false, ..self.task })
            .chain(self.task.includes_close.then_some(self.task))
    }
}
