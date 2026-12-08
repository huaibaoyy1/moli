use std::sync::atomic::Ordering;

use super::get_worker_state;

/// 在 `scope` 所属 Worker 的 FIFO 保留 `callback`，已关闭或无 owner 时返回 false。
pub(crate) fn queue_worker_file_reading_task<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    callback: v8::Local<'s, v8::Function>,
) -> bool {
    let Some(state) = get_worker_state(scope) else {
        return false;
    };
    let mut state = state.borrow_mut();
    if state.closed || state.termination_requested.load(Ordering::Acquire) {
        return false;
    }
    state
        .file_reading_tasks
        .push_back(v8::Global::new(scope, callback));
    true
}

/// 取出 `scope` 所属 Worker 当前首个任务。空队列或关闭时返回 None。
pub(crate) fn take_worker_file_reading_task<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Function>> {
    let state = get_worker_state(scope)?;
    let mut state = state.borrow_mut();
    if state.closed || state.termination_requested.load(Ordering::Acquire) {
        return None;
    }
    let callback = state.file_reading_tasks.pop_front()?;
    Some(v8::Local::new(scope, callback))
}
