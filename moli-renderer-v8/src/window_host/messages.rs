
pub(crate) fn run_current_window_message_task(
    scope: &mut v8::PinScope<'_, '_>,
    task_id: crate::page_task_queue::RendererPageWindowMessageTaskId,
    expected_target: WindowTaskTarget,
) -> WindowMessageTaskRunResult {
    let Some(host) = context_host_from_global_bridge(scope) else {
        return WindowMessageTaskRunResult::Idle;
    };
    if !host.has_pending_window_message_task(task_id) {
        return WindowMessageTaskRunResult::Idle;
    }
    if !host.window_message_target_is_materialized(expected_target) {
        return WindowMessageTaskRunResult::Blocked;
    }
    let message = host
        .take_pending_window_message_task(task_id)
        .expect("materialized Window.postMessage task must retain its local payload");
    assert_eq!(
        message.target, expected_target,
        "stable Window.postMessage task target diverged from its local payload"
    );
    dispatch_current_window_message(scope, host, message)
}

fn dispatch_current_window_message(
    scope: &mut v8::PinScope<'_, '_>,
    host: &mut JsContextHost,
    message: PendingWindowMessage,
) -> WindowMessageTaskRunResult {
    let host_ptr = host as *mut JsContextHost;
    let dispatch_scope = message.target.dispatch_scope();
    let (realm_token, target_context) = host
        .window_execution_context(scope, message.target.owner(), dispatch_scope)
        .expect("authorized Window.postMessage target must retain a materialized context");
    let scope = &mut v8::ContextScope::new(scope, target_context);
    assert_eq!(
        crate::native_bridge::current_runtime_observable_context_token(scope),
        Some(realm_token),
        "materialized Window.postMessage binding diverged from its V8 context token"
    );
    let previous_dispatch_scope = dispatch_scope.enter(scope);
    let previous_message_source = host.enter_window_message_source_scope(
        PendingWindowMessageEndpoint::from_dispatch_scope(message.target.dispatch_scope()),
    );
    let outcome = dispatch_window_message_in_current_target_context(scope, host_ptr, host, message);
    host.restore_window_message_source_scope(previous_message_source);
    if outcome == WindowMessageDispatchOutcome::Dispatched {
        // Promise reactions created by a message listener belong to the
        // target Window. Keep that owner scope active through the task's
        // microtask checkpoint, then restore the interrupted scope.
        dispatch_scope.defer_restore(scope, previous_dispatch_scope);
    } else {
        dispatch_scope.restore(scope, previous_dispatch_scope);
    }
    WindowMessageTaskRunResult::Completed
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WindowMessageDispatchOutcome {
    Consumed,
    Dispatched,
}

fn dispatch_window_message_in_current_target_context(
    scope: &mut v8::PinScope<'_, '_>,
    host_ptr: *mut JsContextHost,
    host: &mut JsContextHost,
    message: PendingWindowMessage,
) -> WindowMessageDispatchOutcome {
    let target_endpoint =
        PendingWindowMessageEndpoint::from_dispatch_scope(message.target.dispatch_scope());
    let source_endpoint = message.source.endpoint();
    let source_window = message
        .source_window
        .as_ref()
        .map(|window| v8::Local::new(scope, window));
    let target_origin = window_message_endpoint_origin(host, target_endpoint);
    if !target_origin.as_deref().is_some_and(|target_origin| {
        target_origin_matches(message.intended_target_origin.as_deref(), target_origin)
    }) {
        if moli_trace::window_message_trace_enabled() {
            tracing::info!(
                target: "moli_window_message_trace",
                target = ?message.target,
                source = ?message.source,
                source_origin = %message.origin,
                target_origin = ?target_origin,
                intended_target_origin = ?message.intended_target_origin,
                stage = "post_message_target_origin_rejected_at_dispatch",
            );
        }
        host.retire_transferred_window_message_ports(&message);
        return WindowMessageDispatchOutcome::Consumed;
    }

    if window_message_requires_messageerror(&message, target_origin.as_deref()) {
        if moli_trace::window_message_trace_enabled() {
            tracing::info!(
                target: "moli_window_message_trace",
                target = ?message.target,
                source = ?message.source,
                origin = %message.origin,
                target_origin = ?target_origin,
                event = "messageerror",
                stage = "post_message_dispatch",
            );
        }
        dispatch_window_message_event(
            scope,
            host_ptr,
            host,
            target_endpoint,
            source_endpoint,
            source_window,
            "messageerror",
            v8::null(scope).into(),
            &message.origin,
            v8::Array::new(scope, 0),
        );
        host.retire_transferred_window_message_ports(&message);
        return WindowMessageDispatchOutcome::Dispatched;
    }
    if let Some((handle, violation)) = window_message_wasm_eval_csp_violation(host, &message) {
        if moli_trace::window_message_trace_enabled() {
            tracing::info!(
                target: "moli_window_message_trace",
                target = ?message.target,
                source = ?message.source,
                origin = %message.origin,
                child_handle = ?handle,
                blocked_uri = violation.blocked_uri.as_str(),
                stage = "post_message_wasm_eval_csp_blocked",
            );
        }
        host.dispatch_child_content_security_policy_violation_event_best_effort(
            scope, handle, None, &violation,
        );
        host.retire_transferred_window_message_ports(&message);
        return WindowMessageDispatchOutcome::Consumed;
    }
    let deserialized = crate::context_bootstrap::structured_deserialize_value_for_message_event(
        scope,
        &message.data,
    );
    let Some((data, ports)) = deserialized else {
        if moli_trace::window_message_trace_enabled() {
            tracing::info!(
                target: "moli_window_message_trace",
                target = ?message.target,
                source = ?message.source,
                origin = %message.origin,
                event = "messageerror",
                stage = "post_message_deserialize_failed",
            );
        }
        dispatch_window_message_event(
            scope,
            host_ptr,
            host,
            target_endpoint,
            source_endpoint,
            source_window,
            "messageerror",
            v8::null(scope).into(),
            &message.origin,
            v8::Array::new(scope, 0),
        );
        host.retire_transferred_window_message_ports(&message);
        return WindowMessageDispatchOutcome::Dispatched;
    };
    if moli_trace::window_message_trace_enabled() {
        tracing::info!(
            target: "moli_window_message_trace",
            target = ?message.target,
            source = ?message.source,
            origin = %message.origin,
            target_origin = ?target_origin,
            event = "message",
            stage = "post_message_dispatch",
        );
    }
    dispatch_window_message_event(
        scope,
        host_ptr,
        host,
        target_endpoint,
        source_endpoint,
        source_window,
        "message",
        data,
        &message.origin,
        ports,
    );
    WindowMessageDispatchOutcome::Dispatched
}

fn window_message_endpoint_origin(
    host: &JsContextHost,
    endpoint: PendingWindowMessageEndpoint,
) -> Option<String> {
    match endpoint {
        PendingWindowMessageEndpoint::TopWindow => Some(
            host.current_main_document_resource_loader()
                .map(|loader| loader.fetch_context().origin().to_owned())
                .unwrap_or_else(|| moli_url::origin_ascii_serialization(host.document_url())),
        ),
        PendingWindowMessageEndpoint::ChildWindow(handle) => {
            host.child_browsing_context_target_origin(handle)
        }
        PendingWindowMessageEndpoint::LightweightPopup(popup_id) => {
            host.lightweight_popup_origin(popup_id)
        }
    }
}

fn window_message_requires_messageerror(
    message: &PendingWindowMessage,
    target_origin: Option<&str>,
) -> bool {
    let Some(target_origin) = target_origin else {
        return false;
    };
    !crate::context_bootstrap::wasm_module_message_allowed_for_target_origin(
        &message.data,
        Some(target_origin),
    )
}

fn window_message_wasm_eval_csp_violation(
    host: &JsContextHost,
    message: &PendingWindowMessage,
) -> Option<(DomHandle, DocumentContentSecurityPolicyViolation)> {
    if !message.data.metadata.contains_wasm_module {
        return None;
    }
    let PendingWindowMessageEndpoint::ChildWindow(handle) =
        PendingWindowMessageEndpoint::from_dispatch_scope(message.target.dispatch_scope())
    else {
        return None;
    };
    host.child_wasm_eval_csp_violation(handle)
        .map(|violation| (handle, violation))
}

fn dispatch_window_message_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    host: &mut JsContextHost,
    target: PendingWindowMessageEndpoint,
    source_endpoint: PendingWindowMessageEndpoint,
    source_window: Option<v8::Local<'s, v8::Object>>,
    event_type: &str,
    data: v8::Local<'s, v8::Value>,
    origin: &str,
    ports: v8::Local<'s, v8::Array>,
) {
    let global = scope.get_current_context().global(scope);
    let source: v8::Local<'_, v8::Value> =
        source_window
            .map(Into::into)
            .unwrap_or_else(|| match source_endpoint {
                PendingWindowMessageEndpoint::TopWindow => {
                    top_window_message_source_for_target(scope, host, target)
                        .unwrap_or_else(|| global.into())
                }
                PendingWindowMessageEndpoint::ChildWindow(handle) => {
                    child_window_message_source(scope, host, handle)
                        .map(Into::into)
                        .unwrap_or_else(|| v8::null(scope).into())
                }
                PendingWindowMessageEndpoint::LightweightPopup(popup_id) => host
                    .lightweight_popup_window(scope, popup_id)
                    .map(Into::into)
                    .unwrap_or_else(|| v8::null(scope).into()),
            });
    let event_name = event_type;
    let Some(event) = crate::context_bootstrap::construct_original_message_event(
        scope,
        event_type,
        data,
        origin,
        &[],
        source,
        ports,
    ) else {
        return;
    };
    mark_event_trusted(scope, event);

    match target {
        PendingWindowMessageEndpoint::TopWindow => {
            let _previous_active_child = enter_active_child_window_scope(scope, None);
            let _previous_active_popup = enter_top_level_lightweight_popup_scope(scope);
            let _ = host.dispatch_public_event_best_effort(
                scope,
                host_ptr,
                EventTargetHandle::Window,
                event,
                "window message event",
            );
        }
        PendingWindowMessageEndpoint::ChildWindow(handle) => {
            host.dispatch_child_window_event(scope, handle, event_name, event);
        }
        PendingWindowMessageEndpoint::LightweightPopup(popup_id) => {
            host.dispatch_lightweight_popup_window_event(scope, popup_id, event_name, event);
        }
    }
}

fn top_window_message_source_for_target<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host: &JsContextHost,
    target: PendingWindowMessageEndpoint,
) -> Option<v8::Local<'s, v8::Value>> {
    let PendingWindowMessageEndpoint::ChildWindow(handle) = target else {
        return None;
    };
    let top = host.child_browsing_context_top_window_for_current_realm(scope, handle);
    if moli_trace::window_message_trace_enabled() {
        tracing::info!(
            target: "moli_window_message_trace",
            handle = handle.index(),
            relation_found = top.is_some(),
            top_is_target_global = top.is_some_and(|top| {
                top.strict_equals(scope.get_current_context().global(scope).into())
            }),
            stage = "top_window_message_source_resolved",
        );
    }
    top.map(Into::into)
}

fn child_window_message_source<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host: &mut JsContextHost,
    handle: crate::document_runtime::DomHandle,
) -> Option<v8::Local<'s, v8::Object>> {
    host.child_browsing_context_window_proxy_for_top(scope, handle)
}
