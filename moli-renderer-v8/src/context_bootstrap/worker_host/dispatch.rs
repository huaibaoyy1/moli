use std::pin::pin;


use super::{WORKER_LISTENERS_SLOT, WORKER_ONERROR_SLOT};
use crate::context_bootstrap::{
    dispatch_simple_event_target_event,
    events::{clear_event_dispatch_fields, construct_worker_load_error_event, set_event_dispatch_fields},
    invoke_simple_event_listener, simple_object_event_listeners_snapshot,
};
use crate::structured_clone::V8StructuredClonePayload;
use crate::util::v8str;
use crate::worker::{WorkerParentErrorEventKind, WorkerToParentMessage};



pub(crate) fn dispatch_worker_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
    message: &WorkerToParentMessage,
) -> bool {
    match message {
        WorkerToParentMessage::Post(payload) => {
            dispatch_onmessage(scope, worker, payload);
            true
        }
        WorkerToParentMessage::NativeResult { candidate, filename, notification } => {
            let message = WorkerToParentMessage::materialize_native_result(scope, candidate.as_deref(), filename.clone());
            let normal = matches!(&message, WorkerToParentMessage::Post(_));
            let delivered = dispatch_worker_event(scope, worker, &message);
            if normal && let Some(notification) = notification { notification.clone().deliver(); }
            delivered
        }
        WorkerToParentMessage::Error {
            message,
            filename,
            lineno,
            colno,
            event_kind,
            ..
        } => {
            let error = v8::null(scope).into();
            dispatch_worker_error_event_with_kind(
                scope,
                worker,
                message,
                filename,
                *lineno,
                *colno,
                error,
                *event_kind,
            )
        }
        WorkerToParentMessage::SubresourceNetwork(_)
        | WorkerToParentMessage::PendingSubresourceFetch(_)
        | WorkerToParentMessage::PendingSubresourceFetchCanceled { .. }
        | WorkerToParentMessage::SubresourceContinue(_)
        | WorkerToParentMessage::WebSocketSubresource(_)
        | WorkerToParentMessage::WebSocketLifecycle(_)
        | WorkerToParentMessage::WebSocketFrame(_)
        | WorkerToParentMessage::Console(_)
        | WorkerToParentMessage::ServiceWorkerLifecycleCompleted(_)
        | WorkerToParentMessage::ServiceWorkerFetchCompleted(_)
        | WorkerToParentMessage::ServiceWorkerFetchStreamStarted(_)
        | WorkerToParentMessage::ServiceWorkerFetchStreamChunk(_)
        | WorkerToParentMessage::ServiceWorkerMessageCompleted(_)
        | WorkerToParentMessage::ServiceWorkerNotificationCompleted(_)
        | WorkerToParentMessage::ServiceWorkerPushCompleted(_)
        | WorkerToParentMessage::ServiceWorkerPushSubscribe(_)
        | WorkerToParentMessage::ServiceWorkerPushGetSubscription(_)
        | WorkerToParentMessage::ServiceWorkerPushUnsubscribe(_)
        | WorkerToParentMessage::ServiceWorkerSyncCompleted(_)
        | WorkerToParentMessage::ServiceWorkerPeriodicSyncCompleted(_)
        | WorkerToParentMessage::ServiceWorkerShowNotification(_)
        | WorkerToParentMessage::ServiceWorkerGetNotifications(_)
        | WorkerToParentMessage::ServiceWorkerSyncRegistration(_)
        | WorkerToParentMessage::ServiceWorkerSyncGetTags(_)
        | WorkerToParentMessage::ServiceWorkerPeriodicSyncRegistration(_)
        | WorkerToParentMessage::ServiceWorkerPeriodicSyncGetTags(_)
        | WorkerToParentMessage::ServiceWorkerPeriodicSyncUnregistration(_)
        | WorkerToParentMessage::ServiceWorkerCloseNotification(_)
        | WorkerToParentMessage::ServiceWorkerClientMessage(_)
        | WorkerToParentMessage::ServiceWorkerWorkerMessage(_)
        | WorkerToParentMessage::ServiceWorkerClientQuery(_)
        | WorkerToParentMessage::ServiceWorkerClientNavigate(_)
        | WorkerToParentMessage::ServiceWorkerClientFocus(_)
        | WorkerToParentMessage::ServiceWorkerClientsOpenWindow(_)
        | WorkerToParentMessage::ServiceWorkerSkipWaiting { .. }
        | WorkerToParentMessage::ServiceWorkerClientsClaim { .. }
        | WorkerToParentMessage::ServiceWorkerImportedScriptLoaded { .. }
        | WorkerToParentMessage::SharedWorkerClosed => false,
        #[cfg(feature = "devtools-protocol")]
        WorkerToParentMessage::RuntimeInspectorMessages(_)
        | WorkerToParentMessage::RuntimeInspectorResponse(_) => false,
    }
}

#[cfg(test)]
pub(crate) fn dispatch_worker_messages<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
) -> bool {
    let Some(handle_ptr) = super::constructor::get_worker_handle(scope, worker) else {
        return false;
    };
    let handle = unsafe { &mut *handle_ptr };
    let mut dispatched = false;
    while let Ok(message) = handle.try_recv() {
        if dispatch_worker_event(scope, worker, &message) {
            dispatched = true;
        }
    }
    dispatched
}

/// 线程对象属于 AudioWorklet 时返回其音频上下文。
fn audio_context<'s>(scope: &mut v8::PinScope<'s, '_>, worker: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    crate::util::get_private_value(scope, worker, super::WORKER_AUDIO_CONTEXT_SLOT).and_then(|context| v8::Local::<v8::Object>::try_from(context).ok())
}

fn dispatch_onmessage<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
    payload: &V8StructuredClonePayload,
) {
    let try_catch = pin!(v8::TryCatch::new(scope));
    let mut scope = try_catch.init();
    if let Some((data, ports)) =
        crate::context_bootstrap::structured_deserialize_value_for_message_event(
            &mut scope, payload,
        )
    {
        if let Some(context) = audio_context(&mut scope, worker) {
            crate::context_bootstrap::web_audio_runtime::handle_audio_worklet_message(&mut scope, context, data);
            scope.perform_microtask_checkpoint();
            return;
        }
        dispatch_worker_message_event(&mut scope, worker, "message", data, ports);
        return;
    }

    // Structured clone decoding can fail at the receiver when the target
    // context does not expose a host object type, for example CryptoKey in a
    // non-secure context. Web Messaging reports that delivery failure as
    // `messageerror`; dispatching a normal `message` with `undefined` would
    // make callers observe a successful but corrupted delivery.
    if scope.has_caught() {
        scope.reset();
    }
    let data = v8::null(&scope).into();
    let ports = v8::Array::new(&scope, 0);
    dispatch_worker_message_event(&mut scope, worker, "messageerror", data, ports);
}

fn dispatch_worker_message_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
    event_type: &str,
    data: v8::Local<'s, v8::Value>,
    ports: v8::Local<'s, v8::Array>,
) {
    let event = new_message_event(scope, event_type, data, ports);
    crate::context_bootstrap::mark_event_trusted(scope, event);
    let _ =
        dispatch_simple_event_target_event(scope, worker, WORKER_LISTENERS_SLOT, event_type, event);
}

pub(crate) fn worker_has_message_listener<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
) -> bool {
    !simple_object_event_listeners_snapshot(scope, worker, WORKER_LISTENERS_SLOT, "message")
        .is_empty()
}

pub(crate) fn worker_has_message_delivery_listener<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
) -> bool {
    audio_context(scope, worker).is_some()
        || worker_has_message_listener(scope, worker)
        || !simple_object_event_listeners_snapshot(
            scope,
            worker,
            WORKER_LISTENERS_SLOT,
            "messageerror",
        )
        .is_empty()
}

pub(crate) fn flush_pending_worker_messages_for_listener<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
) {
    let _ = (scope, worker);
}

pub(crate) fn dispatch_worker_error_event_with_kind<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
    message: &str,
    filename: &str,
    lineno: u32,
    colno: u32,
    error: v8::Local<'s, v8::Value>,
    event_kind: WorkerParentErrorEventKind,
) -> bool {
    if let Some(context) = audio_context(scope, worker) {
        // 只有启动失败才报给页面；处理器脚本的运行期错误与页面的 error 事件无关。
        if event_kind == WorkerParentErrorEventKind::Event {
            crate::context_bootstrap::web_audio_runtime::handle_audio_worklet_error(scope, context, message);
            scope.perform_microtask_checkpoint();
        }
        return false;
    }
    let event = match event_kind {
        WorkerParentErrorEventKind::Event => construct_worker_load_error_event(scope),
        WorkerParentErrorEventKind::ErrorEvent => Some(new_error_event(
            scope, message, filename, lineno, colno, error,
        )),
    };
    let Some(event) = event else { return false };
    crate::context_bootstrap::mark_event_trusted(scope, event);
    set_event_dispatch_fields(scope, worker, event);

    let listeners =
        simple_object_event_listeners_snapshot(scope, worker, WORKER_LISTENERS_SLOT, "error");
    for listener in listeners {
        let Some(listener) =
            listener.prepare_for_invocation(scope, worker, WORKER_LISTENERS_SLOT, "error")
        else {
            continue;
        };
        let callback_result = invoke_simple_event_listener(
            scope,
            "error",
            "simple event target error listener",
            &listener,
            worker.into(),
            &[event.into()],
            event,
        );
        if event_kind == WorkerParentErrorEventKind::ErrorEvent
            && listener.handler_slot.as_deref() == Some(WORKER_ONERROR_SLOT)
            && let Some(returned) = callback_result
            && v8::Local::new(scope, &returned).boolean_value(scope)
        {
            let _ = crate::context_bootstrap::event_backing(scope, event).set(
                scope,
                v8str(scope, "defaultPrevented").into(),
                v8::Boolean::new(scope, true).into(),
            );
        }
    }

    // Blink runs the microtasks queued by Worker error listeners before it
    // observes the dispatch result and propagates an uncanceled error to the
    // owning context. This matters when an error listener resolves a Promise
    // and the reaction calls preventDefault() on the same event.
    scope.perform_microtask_checkpoint();
    crate::context_bootstrap::run_end_of_microtask_checkpoint_tasks(scope);

    clear_event_dispatch_fields(scope, event);
    let default_prevented = crate::context_bootstrap::event_backing(scope, event)
        .get(scope, v8str(scope, "defaultPrevented").into())
        .is_some_and(|value| value.boolean_value(scope));
    !default_prevented
}

fn new_message_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_type: &str,
    data: v8::Local<'s, v8::Value>,
    ports: v8::Local<'s, v8::Array>,
) -> v8::Local<'s, v8::Object> {
    let source = v8::null(scope).into();
    crate::context_bootstrap::construct_original_message_event(
        scope,
        event_type,
        data,
        "",
        &[],
        source,
        ports,
    )
    .expect("worker host MessageEvent should initialize")
}

fn new_error_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    message: &str,
    filename: &str,
    lineno: u32,
    colno: u32,
    error: v8::Local<'s, v8::Value>,
) -> v8::Local<'s, v8::Object> {
    crate::context_bootstrap::construct_original_error_event(scope, message, filename, lineno, colno, error).expect("native worker ErrorEvent should initialize")
}
