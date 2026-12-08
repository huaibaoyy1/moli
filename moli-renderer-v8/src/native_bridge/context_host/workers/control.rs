use super::{WorkerExecutionState, super::JsContextHost};

impl JsContextHost {
    /// 校验本Page的精确Worker并发送控制；参数为作用域、包装对象、操作和ID，返回纯Rust响应接收端或错误；同ID的其他Page对象、过期owner及加载中Worker一律拒绝，不返回V8/控制器指针。
    pub(crate) fn control_worker_timers<'s>(&self, scope: &mut v8::PinScope<'s, '_>, worker: v8::Local<'s, v8::Object>, worker_id: crate::types::DedicatedWorkerId, action: crate::worker::WorkerTimerAction, id: Option<u32>) -> Result<tokio::sync::oneshot::Receiver<Result<serde_json::Value, String>>, String> {
        let state = self.workers.get(&worker_id).ok_or("Worker is no longer available")?;
        if !v8::Local::new(scope, &state.wrapper).strict_equals(worker.into()) || self.current_dedicated_worker_client_event_identity(worker_id).is_none() { return Err("Worker does not belong to this live Page".into()); }
        match &state.execution { WorkerExecutionState::Running { handle } => handle.control_timers(action, id), WorkerExecutionState::Loading { .. } => Err("Worker script is still loading".into()) }
    }
}
