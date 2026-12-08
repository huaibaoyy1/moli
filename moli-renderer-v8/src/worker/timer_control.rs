use crate::host::{NativeTimerController, TimerControlAction};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, strum::EnumString)]
#[strum(serialize_all = "camelCase")]
pub(crate) enum WorkerTimerAction { List, Pause, Resume, Clear, PauseAll, ResumeAll, ClearAll }

impl WorkerTimerAction {
    /// 判断操作是否要求单个timer ID；无参数，返回bool，无错误；供宿主和Worker共同校验消息边界。
    pub(crate) fn needs_id(self) -> bool { matches!(self, Self::Pause | Self::Resume | Self::Clear) }
}

/// 在Worker所属线程控制用户timer；参数为作用域、操作及可选ID，返回纯JSON或错误；不执行JS、不跨线程传控制器，不改变Page时钟模式或内部timer。
pub(super) fn execute(scope: &mut v8::PinScope<'_, '_>, action: WorkerTimerAction, id: Option<u32>) -> Result<Value, String> {
    if action.needs_id() != id.is_some() || id == Some(0) { return Err("invalid Worker timer control arguments".into()); }
    let controller = scope.get_slot::<NativeTimerController>().cloned().ok_or("Worker timer controller is unavailable")?;
    if matches!(action, WorkerTimerAction::List) {
        return Ok(Value::Array((controller.list)().into_iter().map(|timer| json!({"id":timer.id,"interval":timer.interval,"paused":timer.paused,"remainingMs":timer.remaining_ms})).collect()));
    }
    let kind = match action { WorkerTimerAction::Pause | WorkerTimerAction::PauseAll => TimerControlAction::Pause, WorkerTimerAction::Resume | WorkerTimerAction::ResumeAll => TimerControlAction::Resume, WorkerTimerAction::Clear | WorkerTimerAction::ClearAll => TimerControlAction::Clear, WorkerTimerAction::List => unreachable!() };
    let count = (controller.control)(id, kind);
    Ok(if id.is_some() { json!(count != 0) } else { json!(count) })
}
