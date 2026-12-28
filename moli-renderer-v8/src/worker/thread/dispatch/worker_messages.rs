pub(super) fn dispatch_worker_exception<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    report: V8ExceptionReport,
    exception: Option<v8::Local<'s, v8::Value>>,
    parent_event_kind: WorkerParentErrorEventKind,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) -> bool {
    dispatch_worker_exception_with_phase(
        scope,
        global,
        report,
        exception,
        parent_event_kind,
        WorkerErrorPhase::Runtime,
        parent_tx,
        script_url,
    )
}

pub(crate) fn dispatch_current_worker_callback_exception(
    scope: &mut v8::PinScope<'_, '_>,
    report: V8ExceptionReport,
) -> bool {
    let Some((parent_tx, script_url)) = worker_exception_report_target(scope) else {
        return false;
    };
    let global = scope.get_current_context().global(scope);
    let exception = report
        .exception
        .as_ref()
        .map(|exception| v8::Local::new(scope, exception));
    dispatch_worker_exception(
        scope,
        global,
        report,
        exception,
        WorkerParentErrorEventKind::ErrorEvent,
        &parent_tx,
        &script_url,
    )
}

pub(super) fn dispatch_worker_exception_with_phase<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    report: V8ExceptionReport,
    exception: Option<v8::Local<'s, v8::Value>>,
    parent_event_kind: WorkerParentErrorEventKind,
    parent_phase: WorkerErrorPhase,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) -> bool {
    dispatch_worker_exception_with_phase_and_source(
        scope,
        global,
        report,
        exception,
        parent_event_kind,
        parent_phase,
        WorkerErrorSource::Runtime,
        parent_tx,
        script_url,
    )
}

pub(super) fn dispatch_worker_exception_with_phase_and_source<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    mut report: V8ExceptionReport,
    exception: Option<v8::Local<'s, v8::Value>>,
    parent_event_kind: WorkerParentErrorEventKind,
    parent_phase: WorkerErrorPhase,
    source: WorkerErrorSource,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) -> bool {
    // 终止中断的 V8 执行不属于作者脚本异常，避免进入 JS 错误回调。
    if crate::worker::worker_termination_requested(scope) {
        return false;
    }
    apply_worker_exception_location_overrides(scope, &mut report, exception);
    let handled = dispatch_worker_error_event(scope, global, &report, exception, script_url);
    if !handled && !crate::worker::worker_termination_requested(scope) {
        report_exception_to_parent_with_phase_and_source(
            &report,
            script_url,
            parent_event_kind,
            parent_phase,
            source,
            parent_tx,
        );
    }
    handled
}

fn dispatch_worker_global_message_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    event_type: &str,
    data: v8::Local<'s, v8::Value>,
    ports: v8::Local<'s, v8::Array>,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let event = new_worker_message_event(scope, event_type, data, None, ports);
    set_event_dispatch_fields(scope, global, event);

    let listeners = simple_object_event_listeners_snapshot(
        scope,
        global,
        WORKER_GLOBAL_LISTENERS_SLOT,
        event_type,
    );
    for listener in &listeners {
        if let Err(error) = invoke_worker_listener(
            scope,
            listener,
            global,
            event,
            event_type,
            "WorkerGlobalScope message listener",
        ) {
            let (report, exception) = *error;
            let exception = exception.as_ref().map(|value| v8::Local::new(scope, value));
            dispatch_worker_exception(
                scope,
                global,
                report,
                exception,
                WorkerParentErrorEventKind::ErrorEvent,
                parent_tx,
                script_url,
            );
        }
    }

    clear_event_dispatch_fields(scope, event);
}

/// Dispatch a parent `postMessage()` delivery into the worker global.
pub(super) fn dispatch_message_event(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    payload: &V8StructuredClonePayload,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);

    {
        let try_catch = pin!(v8::TryCatch::new(scope));
        let mut scope = try_catch.init();
        let global = ctx.global(&scope);

        if let Some((data, ports)) =
            structured_deserialize_value_for_message_event(&mut scope, payload)
        {
            if crate::worker::global_scope::audio_worklet::is_audio_worklet(&mut scope) {
                crate::worker::global_scope::audio_worklet::handle_message(&mut scope, data, ports);
            } else {
                dispatch_worker_global_message_event(
                    &mut scope, global, "message", data, ports, parent_tx, script_url,
                );
            }
        } else {
            // `postMessage` delivery failures are reported to the receiver as a
            // `messageerror` event. This matters for secure-context-only host
            // objects such as CryptoKey: an insecure worker cannot deserialize
            // the object, but the failure must not be hidden as a normal
            // message with `undefined` data.
            if scope.has_caught() {
                scope.reset();
            }
            let data = v8::null(&scope).into();
            let ports = v8::Array::new(&scope, 0);
            dispatch_worker_global_message_event(
                &mut scope,
                global,
                "messageerror",
                data,
                ports,
                parent_tx,
                script_url,
            );
        }
    }

    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
}

pub(super) fn dispatch_shared_worker_connect_event(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    port_id: MessagePortId,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    let global = ctx.global(scope);

    let mut source = None;
    let ports = if let Some(port) = ensure_message_port_wrapper_for_id(scope, port_id) {
        register_shared_worker_connection_port(scope, port_id);
        source = Some(port.into());
        serialize_v8_array(scope, [port]).unwrap_or_else(|| v8::Array::new(scope, 1))
    } else {
        v8::Array::new(scope, 1)
    };
    let _ = ports.set_integrity_level(scope, v8::IntegrityLevel::Frozen);
    let data = v8str(scope, "").into();
    let event = new_worker_message_event(scope, "connect", data, source, ports);
    set_event_dispatch_fields(scope, global, event);

    let listeners = simple_object_event_listeners_snapshot(
        scope,
        global,
        WORKER_GLOBAL_LISTENERS_SLOT,
        "connect",
    );
    for listener in &listeners {
        if let Err(error) = invoke_worker_listener(
            scope,
            listener,
            global,
            event,
            "connect",
            "SharedWorkerGlobalScope connect listener",
        ) {
            let (report, exception) = *error;
            let exception = exception.as_ref().map(|value| v8::Local::new(scope, value));
            dispatch_worker_exception(
                scope,
                global,
                report,
                exception,
                WorkerParentErrorEventKind::ErrorEvent,
                parent_tx,
                script_url,
            );
        }
    }

    clear_event_dispatch_fields(scope, event);
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
}

/// 执行一个选中的 Worker 端口任务，在继续交付前完成该消息的微任务和异常报告。
pub(super) fn dispatch_message_port_event(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    port_id: MessagePortId,
    task: crate::message_port_runtime::MessagePortTask,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) -> bool {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    if crate::worker::worker_termination_requested(scope) {
        return true;
    }
    let mut callback_errors = Vec::new();
    let delivery = dispatch_message_port_event_for_task(
        scope,
        port_id,
        Some(task),
        Some(&mut callback_errors),
    );
    if scope.is_execution_terminating() || crate::worker::worker_termination_requested(scope) {
        return true;
    }
    match delivery {
        None => {
            crate::worker::park_worker_message_port_task(scope, port_id, task);
            return false;
        }
        Some(MessagePortDeliveryRunResult::Idle) => return false,
        Some(MessagePortDeliveryRunResult::Consumed { .. }) => {
            perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
        }
    }
    if scope.is_execution_terminating() || crate::worker::worker_termination_requested(scope) {
        return true;
    }
    let report_errors = !callback_errors.is_empty();
    let global = ctx.global(scope);
    for mut report in callback_errors {
        let exception_global = report.exception.take();
        let exception = exception_global
            .as_ref()
            .map(|exception| v8::Local::new(scope, exception));
        dispatch_worker_exception(
            scope,
            global,
            report,
            exception,
            WorkerParentErrorEventKind::ErrorEvent,
            parent_tx,
            script_url,
        );
        if scope.is_execution_terminating() || crate::worker::worker_termination_requested(scope) {
            return true;
        }
    }
    if report_errors {
        perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    }
    if !scope.is_execution_terminating()
        && !crate::worker::worker_termination_requested(scope)
        && !crate::worker::worker_global_is_closed(scope)
        && let Some(registry) = crate::worker::worker_message_port_registry(scope)
    {
        registry.continue_worker_message_port_task(port_id, task);
    }
    scope.is_execution_terminating() || crate::worker::worker_termination_requested(scope)
}

pub(super) fn dispatch_broadcast_channel_event(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    channel_id: BroadcastChannelId,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    if crate::context_bootstrap::dispatch_broadcast_channel_events_for_channel(scope, channel_id) {
        perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    }
}

/// Fire a timer callback.
pub(super) fn fire_timer_callback(
    isolate: &mut v8::OwnedIsolate,
    timer: &ActiveTimer,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
    script_url: &str,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = timer.callback.target_context(scope);
    let scope = &mut v8::ContextScope::new(scope, ctx);

    let global = ctx.global(scope);

    let callback_error = crate::html_timer::with_html_timer_task(scope, timer.html_timer, |scope| {
        match timer.callback.invoke(scope, &timer.extra_args) {
            WorkerTimerCallbackOutcome::Returned => None,
            WorkerTimerCallbackOutcome::Threw(report) => {
                trace!(
                    timer_id = timer.id,
                    message = report.summary.as_str(),
                    "timer callback error"
                );
                Some(report)
            }
        }
    });
    if let Some(report) = callback_error {
        let exception = report
            .exception
            .as_ref()
            .map(|value| v8::Local::new(scope, value));
        dispatch_worker_exception(
            scope,
            global,
            *report,
            exception,
            WorkerParentErrorEventKind::ErrorEvent,
            parent_tx,
            script_url,
        );
    }
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    crate::html_timer::finish_html_timer_checkpoint(scope);
}

/// Create a V8 ScriptOrigin for error reporting.
pub(super) fn create_script_origin<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    url: &str,
) -> v8::ScriptOrigin<'s> {
    create_script_origin_with_kind(scope, url, false)
}

pub(super) fn create_script_origin_with_kind<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    url: &str,
    is_module: bool,
) -> v8::ScriptOrigin<'s> {
    let name = v8::String::new(scope, url).unwrap();
    v8::ScriptOrigin::new(
        scope,
        name.into(),
        0,
        0,
        false,
        -1,
        None,
        false,
        false,
        is_module,
        None,
    )
}
