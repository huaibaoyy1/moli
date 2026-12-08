use crate::{
    page_task_queue::RendererPageFileReadingTaskKind, util::context_host_ptr_from_global_bridge,
};

/// 从 owner `scope` 提交类别为 `kind` 的原生读取 `callback`。
/// 没有活动 Document 或 Worker 时返回 false，由调用方结清本地操作。
pub(crate) fn queue_file_reading_task<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    kind: RendererPageFileReadingTaskKind,
    callback: v8::Local<'s, v8::Function>,
) -> bool {
    if let Some(host) = context_host_ptr_from_global_bridge(scope) {
        unsafe { &mut *host }.queue_native_file_reading_task(scope, kind, callback)
    } else {
        crate::worker::queue_worker_file_reading_task(scope, callback)
    }
}

/// 从 `scope` 的 Worker FIFO 执行一项；无任务时返回 false。
/// Worker 驱动在每个已选任务之后执行微任务检查点。
pub(crate) fn flush_one_pending_file_reader(scope: &mut v8::PinScope<'_, '_>) -> bool {
    let Some(callback) = crate::worker::take_worker_file_reading_task(scope) else {
        return false;
    };
    let receiver = v8::undefined(scope).into();
    let _ = callback.call(scope, receiver, &[]);
    true
}
