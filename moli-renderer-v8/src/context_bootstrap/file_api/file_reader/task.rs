use super::*;
use crate::page_task_queue::RendererPageFileReadingTaskKind;

/// 执行 `args` 捕获的 reader 当前代 phase；旧 read 被 abort 或替换后直接结束。
/// 事件回调可能重入，下一项只由相同 read 代重新提交。结果通过事件交付。
fn run_phase<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let data = v8::Local::<v8::Array>::try_from(args.data()).expect("FileReader task data");
    let reader = data
        .get_index(scope, 0)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .expect("FileReader task receiver");
    let read_id = data
        .get_index(scope, 1)
        .and_then(|value| value.number_value(scope))
        .expect("FileReader task id");
    if file_reader_read_id(scope, reader) != read_id {
        return;
    }
    set_file_reader_scheduled(scope, reader, false);
    let phase = file_reader_task_phase(scope, reader);
    if phase < 3.0 && file_reader_ready_state(scope, reader) != 1.0 {
        return;
    }
    match phase as u32 {
        0 => {
            let total = file_reader_pending_total(scope, reader);
            dispatch_file_reader_event(scope, reader, "loadstart", 0.0, total);
            queue_file_reader_phase(scope, reader, read_id, 1.0);
        }
        1 => {
            let total = file_reader_pending_total(scope, reader);
            if total > 0.0 {
                dispatch_file_reader_event(scope, reader, "progress", total, total);
            }
            queue_file_reader_phase(scope, reader, read_id, 2.0);
        }
        2 => {
            let total = file_reader_pending_total(scope, reader);
            let pending =
                file_reader_pending_result(scope, reader).unwrap_or_else(|| v8::null(scope).into());
            set_file_reader_pending_result(scope, reader, v8::null(scope).into());
            set_file_reader_result(scope, reader, pending);
            set_file_reader_ready_state(scope, reader, 2.0);
            dispatch_file_reader_event(scope, reader, "load", total, total);
            queue_file_reader_phase(scope, reader, read_id, 3.0);
        }
        3 => {
            let total = file_reader_pending_total(scope, reader);
            dispatch_file_reader_event(scope, reader, "loadend", total, total);
        }
        _ => {}
    }
}

/// 按 `reader` 所属 Realm 调度 `read_id` 的 `phase`。
/// 入队失败时，仍在加载的操作通过 `error` 和 `loadend` 结清。
pub(in crate::context_bootstrap::file_api::file_reader) fn queue_file_reader_phase<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    reader: v8::Local<'s, v8::Object>,
    read_id: f64,
    phase: f64,
) {
    if file_reader_read_id(scope, reader) != read_id || file_reader_scheduled(scope, reader) {
        return;
    }
    let Some(owner) = reader.get_creation_context(scope) else {
        return;
    };
    let scope = &mut v8::ContextScope::new(scope, owner);
    set_file_reader_task_phase(scope, reader, phase);
    let id = v8::Number::new(scope, read_id);
    let data = v8::Array::new_with_elements(scope, &[reader.into(), id.into()]);
    if let Some(callback) = v8::Function::builder(run_phase)
        .data(data.into())
        .build(scope)
        && queue_file_reading_task(
            scope,
            RendererPageFileReadingTaskKind::FileReaderPhase,
            callback,
        )
    {
        set_file_reader_scheduled(scope, reader, true);
    } else if file_reader_ready_state(scope, reader) == 1.0
        && !scope.is_execution_terminating()
        && !crate::worker::worker_global_is_closed(scope)
        && !crate::worker::worker_termination_requested(scope)
    {
        let error = new_dom_exception_value(
            scope,
            "FileReader has no live execution owner",
            "NotReadableError",
        );
        let null = v8::null(scope).into();
        set_file_reader_pending_result(scope, reader, null);
        set_file_reader_error(scope, reader, error);
        set_file_reader_ready_state(scope, reader, 2.0);
        dispatch_file_reader_event(scope, reader, "error", 0.0, 0.0);
        if file_reader_ready_state(scope, reader) != 1.0 {
            dispatch_file_reader_event(scope, reader, "loadend", 0.0, 0.0);
        }
    }
}
