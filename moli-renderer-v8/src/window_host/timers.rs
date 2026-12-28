
pub(super) fn window_set_timeout_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if args.length() == 0 {
        throw_type_error(scope, "1 argument required, but only 0 present.");
        return;
    }
    rv.set_uint32(0);
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    if crate::native_bridge::reject_cross_origin_window_receiver(scope, args.this(), unsafe { &*host_ptr }) { return; }
    let Some(handler) = prepare_window_timer_handler(scope, host_ptr, args.get(0), "setTimeout")
    else {
        return;
    };
    let delay_ms = parse_timer_delay_ms(scope, &args, "Window.setTimeout");
    let runtime = unsafe { &mut *host_ptr };
    let timeout_id = match handler {
        WindowTimerHandler::Function(callback) => {
            let extra_args = collect_timer_extra_args(scope, &args);
            runtime.queue_window_timer_callback(
                scope,
                callback,
                args.this(),
                delay_ms,
                crate::host::HostTimerOwner::Window,
                extra_args,
            )
        }
        WindowTimerHandler::Source(source) => {
            let provenance = window_timer_provenance(scope, host_ptr, args.this());
            let context = scope.get_current_context();
            runtime.queue_source_timeout_with_receiver(
                scope,
                context,
                args.this(),
                source,
                provenance,
                delay_ms,
                crate::host::HostTimerOwner::Window,
                Vec::new(),
            )
        }
    };
    rv.set_uint32(timeout_id);
}

pub(super) fn window_set_interval_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if args.length() == 0 {
        throw_type_error(scope, "1 argument required, but only 0 present.");
        return;
    }
    rv.set_uint32(0);
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    if crate::native_bridge::reject_cross_origin_window_receiver(scope, args.this(), unsafe { &*host_ptr }) { return; }
    let Some(handler) = prepare_window_timer_handler(scope, host_ptr, args.get(0), "setInterval")
    else {
        return;
    };
    let delay_ms = parse_timer_delay_ms(scope, &args, "Window.setInterval");
    let runtime = unsafe { &mut *host_ptr };
    let interval_id = match handler {
        WindowTimerHandler::Function(callback) => {
            let extra_args = collect_timer_extra_args(scope, &args);
            runtime.queue_window_timer_callback_interval(
                scope,
                callback,
                args.this(),
                delay_ms,
                crate::host::HostTimerOwner::Window,
                extra_args,
            )
        }
        WindowTimerHandler::Source(source) => {
            let provenance = window_timer_provenance(scope, host_ptr, args.this());
            let context = scope.get_current_context();
            runtime.queue_source_interval_with_receiver(
                scope,
                context,
                args.this(),
                source,
                provenance,
                delay_ms,
                crate::host::HostTimerOwner::Window,
                Vec::new(),
            )
        }
    };
    rv.set_uint32(interval_id);
}

enum WindowTimerHandler {
    Function(webidl::WebIdlCallbackFunction),
    Source(String),
}

fn prepare_window_timer_handler<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    value: v8::Local<'s, v8::Value>,
    timer_name: &'static str,
) -> Option<WindowTimerHandler> {
    if let Ok(callback) = v8::Local::<v8::Object>::try_from(value)
        && callback.is_callable()
    {
        let current_context = scope.get_current_context();
        let relevant_context = callback
            .get_creation_context(scope)
            .unwrap_or(current_context);
        let incumbent_context = scope.get_incumbent_context().unwrap_or(current_context);
        let callback = webidl::WebIdlCallbackFunction::try_new(
            scope,
            callback,
            relevant_context,
            incumbent_context,
        )
        .expect("a callable timer handler must convert to a callback function");
        return Some(WindowTimerHandler::Function(callback));
    }
    let requirements = unsafe { &*host_ptr }.trusted_types_for_script_requirements(scope);
    let (sink, error_prefix) = match timer_name {
        "setInterval" => ("Window setInterval", "Failed to execute 'setInterval' on 'Window'"),
        _ => ("Window setTimeout", "Failed to execute 'setTimeout' on 'Window'"),
    };
    let source = trusted_script_string_or_type_error(scope, value, requirements, sink, error_prefix)?;
    let host = unsafe { &mut *host_ptr };
    let allow_trusted_types_eval =
        requirements.is_enforced() && host.allows_trusted_types_eval(scope);
    host.check_eval_code_generation_by_csp(scope, allow_trusted_types_eval, Some(source.as_str())).is_ok()
        .then_some(WindowTimerHandler::Source(source))
}

fn window_timer_provenance<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    receiver: v8::Local<'s, v8::Object>,
) -> CompiledStringProvenance {
    let source_url = window_timer_source_url(scope, host_ptr, receiver);
    let module_base_url = window_timer_script_base_url(scope).unwrap_or_else(|| source_url.clone());
    CompiledStringProvenance::new(source_url, module_base_url)
}

fn window_timer_source_url<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    receiver: v8::Local<'s, v8::Object>,
) -> Url {
    let host = unsafe { &*host_ptr };
    if let Some(endpoint) = window_message_endpoint_from_receiver(scope, receiver) {
        let owner_url = match endpoint {
            PendingWindowMessageEndpoint::TopWindow => Some(host.document_url().clone()),
            PendingWindowMessageEndpoint::ChildWindow(handle) => {
                host.child_browsing_context_current_url(handle)
            }
            PendingWindowMessageEndpoint::LightweightPopup(popup_id) => {
                host.lightweight_popup_document_url(popup_id)
            }
        };
        if let Some(owner_url) = owner_url {
            return owner_url;
        }
    }
    scope
        .get_current_context()
        .global(scope)
        .get(scope, v8str(scope, "location").into())
        .and_then(|location| v8::Local::<v8::Object>::try_from(location).ok())
        .and_then(|location| location.get(scope, v8str(scope, "href").into()))
        .and_then(|href| href.to_string(scope))
        .map(|href| href.to_rust_string_lossy(scope))
        .filter(|href| !href.is_empty())
        .and_then(|href| Url::parse(&href).ok())
        .unwrap_or_else(|| host.document_url().clone())
}

fn window_timer_script_base_url(scope: &mut v8::PinScope<'_, '_>) -> Option<Url> {
    if let Some(options) = scope.get_current_host_defined_options()
        && let Some(base_url) = script_base_url_from_host_defined_options(scope, options)
    {
        return Some(base_url);
    }
    script_base_url_from_continuation_data(scope)
}

pub(super) fn window_clear_timer_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let id_val = args.get(0);
    let id = id_val.number_value(scope).unwrap_or(0.0) as u32;
    cancel_window_timer_for_receiver(scope, args.this(), id);
}

pub(super) fn window_cancel_animation_frame_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !crate::context_bootstrap::is_window_receiver(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(parsed) = webidl::parse_args::<WindowCancelAnimationFrameArgs>(scope, &args) else {
        return;
    };
    cancel_window_timer_for_receiver(scope, args.this(), parsed.handle);
}

pub(super) fn window_cancel_idle_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !crate::context_bootstrap::is_window_receiver(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(parsed) = webidl::parse_args::<WindowCancelIdleCallbackArgs>(scope, &args) else {
        return;
    };
    cancel_window_timer_for_receiver(scope, args.this(), parsed.handle);
}

fn cancel_window_timer_for_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    id: u32,
) {
    if id == 0 {
        return;
    }
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    let runtime = unsafe { &mut *host_ptr };
    let _ = runtime.cancel_window_timer_for_receiver(scope, receiver, id);
}

pub(super) fn window_request_animation_frame_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set_uint32(0);
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    let Some(parsed) = webidl::parse_args::<WindowRequestAnimationFrameArgs>(scope, &args) else {
        return;
    };

    let global = scope.get_current_context().global(scope);
    let now = current_animation_frame_time_ms(scope);
    let target_timestamp =
        get_private_value(scope, global, WINDOW_PENDING_ANIMATION_FRAME_TIMESTAMP_SLOT)
            .and_then(|value| value.number_value(scope))
            .filter(|timestamp| *timestamp > now)
            .unwrap_or_else(|| {
                let timestamp = now + WINDOW_REQUEST_ANIMATION_FRAME_DELAY_MS as f64;
                set_private_value(
                    scope,
                    global,
                    WINDOW_PENDING_ANIMATION_FRAME_TIMESTAMP_SLOT,
                    v8::Number::new(scope, timestamp).into(),
                );
                timestamp
            });
    let delay_ms = (target_timestamp - now).ceil().clamp(0.0, u32::MAX as f64) as u32;
    let runtime = unsafe { &mut *host_ptr };
    let timeout_id = runtime.queue_window_animation_frame_callback(
        scope,
        parsed.callback,
        args.this(),
        target_timestamp,
        delay_ms,
        crate::host::HostTimerOwner::Window,
    );
    rv.set_uint32(timeout_id);
}

pub(super) fn window_request_idle_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set_uint32(0);
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    let Some(parsed) = webidl::parse_args::<WindowRequestIdleCallbackArgs>(scope, &args) else {
        return;
    };

    let timeout_deadline_ms = parse_idle_callback_timeout_ms(scope, parsed.options)
        .map(|timeout_ms| current_time_ms() + timeout_ms as f64)
        .unwrap_or(-1.0);
    let runtime = unsafe { &mut *host_ptr };
    let timeout_id = runtime.queue_window_idle_callback(
        scope,
        parsed.callback,
        args.this(),
        timeout_deadline_ms,
        IDLE_OPPORTUNITY_DELAY_MS,
        crate::host::HostTimerOwner::Window,
    );
    rv.set_uint32(timeout_id);
}

pub(crate) fn window_post_message_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(host_ptr) = args
        .this()
        .get_creation_context(scope)
        .and_then(crate::util::context_host_ptr_from_context_slot)
        .or_else(|| context_host_ptr_from_global_bridge(scope))
    else {
        rv.set_undefined();
        return;
    };
    let host = unsafe { &mut *host_ptr };
    let Some(target_endpoint) = window_message_endpoint_from_receiver(scope, args.this()) else {
        crate::native_bridge::throw_cross_origin_type_error(
            scope,
            "Failed to execute 'postMessage' on 'Window': Illegal invocation.",
        );
        return;
    };
    if args.length() == 0 {
        throw_type_error(
            scope,
            "Failed to execute 'postMessage' on 'Window': 1 argument required, but only 0 present.",
        );
        return;
    }
    // Blink captures the incumbent DOMWindow at API acceptance. Lightweight
    // popups still share the top-level V8 context, so their active execution
    // scope is the one necessary override; the ambient source marker is only
    // a fallback for legacy execution paths that do not expose an incumbent
    // context.
    let related_source = incumbent_related_page_message_source(scope, host_ptr);
    let source_identity = related_source
        .as_ref()
        .map(|(identity, _, _)| *identity)
        .or_else(|| {
            active_lightweight_popup_id(scope)
                .map(PendingWindowMessageEndpoint::LightweightPopup)
                .and_then(|endpoint| current_window_message_source_identity(scope, host, endpoint))
                .or_else(|| incumbent_window_message_source_identity(scope, host))
                .or_else(|| {
                    host.current_window_message_source().and_then(|endpoint| {
                        current_window_message_source_identity(scope, host, endpoint)
                    })
                })
                .or_else(|| {
                    let endpoint = active_child_window_handle(scope)
                        .or_else(|| {
                            child_window_handle(scope, scope.get_current_context().global(scope))
                        })
                        .map(PendingWindowMessageEndpoint::ChildWindow)
                        .unwrap_or(PendingWindowMessageEndpoint::TopWindow);
                    current_window_message_source_identity(scope, host, endpoint)
                })
        });
    let Some((source_endpoint, source_owner, source_realm_token)) = source_identity else {
        rv.set_undefined();
        return;
    };
    let source = PendingWindowMessageSource::new(source_endpoint, source_owner, source_realm_token);

    let target_dispatch_scope = target_endpoint.dispatch_scope();
    let Some(target_owner) = host.current_window_execution_context_owner(target_dispatch_scope)
    else {
        rv.set_undefined();
        return;
    };
    let target = WindowTaskTarget::new(target_dispatch_scope, target_owner);
    if let PendingWindowMessageEndpoint::LightweightPopup(popup_id) = target_endpoint
        && !host.ensure_lightweight_popup_execution_context(scope, popup_id)
    {
        rv.set_undefined();
        return;
    }
    let Some(source_origin) = related_source
        .as_ref()
        .map(|(_, origin, _)| origin.clone())
        .or_else(|| window_message_endpoint_origin(host, source_endpoint))
    else {
        rv.set_undefined();
        return;
    };
    let source_security =
        crate::context_bootstrap::RuntimeMessageSourceSecurity::window(source_origin.clone());

    let target_origin_value = args.get(1);
    let options = (target_origin_value.is_object() && !target_origin_value.is_null_or_undefined())
        .then(|| v8::Local::<v8::Object>::try_from(target_origin_value).ok())
        .flatten();
    let normalized_target_origin = if let Some(options) = options {
        options
            .get(scope, v8str(scope, "targetOrigin").into())
            .and_then(|value| {
                if value.is_undefined() {
                    None
                } else {
                    value
                        .to_string(scope)
                        .map(|s| s.to_rust_string_lossy(scope))
                }
            })
            .unwrap_or_else(|| "/".to_owned())
    } else if target_origin_value.is_undefined() {
        "/".to_owned()
    } else {
        target_origin_value
            .to_string(scope)
            .map(|s| s.to_rust_string_lossy(scope))
            .unwrap_or_else(|| "*".to_owned())
    };

    let Some(target_origin) = window_message_endpoint_origin(host, target_endpoint) else {
        rv.set_undefined();
        return;
    };
    let Some(target_origin_match) = normalized_window_post_message_target_origin(
        scope,
        &normalized_target_origin,
        &source_origin,
    ) else {
        if moli_trace::window_message_trace_enabled() {
            tracing::info!(
                target: "moli_window_message_trace",
                ?source,
                ?target,
                source_origin = %source_origin,
                target_origin = %target_origin,
                requested_target_origin = %normalized_target_origin,
                stage = "post_message_invalid_target_origin",
            );
        }
        return;
    };
    let data = if options.is_some() {
        crate::context_bootstrap::structured_serialize_value_for_window_post_message_options(
            scope,
            args.get(0),
            target_origin_value,
            source_security,
        )
    } else {
        crate::context_bootstrap::structured_serialize_value_for_window_post_message(
            scope,
            args.get(0),
            (args.length() > 2).then(|| args.get(2)),
            source_security,
        )
    };
    let Some(data) = data else {
        return;
    };

    if moli_trace::window_message_trace_enabled() {
        tracing::info!(
            target: "moli_window_message_trace",
            ?source,
            ?target,
            source_owner = ?source.owner(),
            source_realm = ?source.realm_token(),
            target_owner = ?target.owner(),
            source_origin = %source_origin,
            target_origin = %target_origin,
            requested_target_origin = %normalized_target_origin,
            stage = "post_message_queued",
        );
    }
    let task_id = host.queue_window_message(PendingWindowMessage {
        target,
        source,
        source_window: related_source.map(|(_, _, window)| window),
        data,
        origin: source_origin,
        intended_target_origin: target_origin_match,
    });
    let sender = host.page_window_message_sender().clone();
    if sender.send(target, task_id).is_err() {
        let discarded = host.discard_pending_window_message_task(task_id);
        assert!(
            discarded,
            "closed Window.postMessage route lost its local payload"
        );
    }
    rv.set_undefined();
}

pub(crate) fn signal_pending_window_message_reconsideration(host: &JsContextHost) {
    let has_pending = host.has_pending_window_messages();
    if has_pending {
        host.signal_pending_window_message_reconsideration();
    }
    if moli_trace::window_message_trace_enabled() {
        tracing::info!(
            target: "moli_window_message_trace",
            has_pending,
            stage = "post_message_task_reconsideration",
        );
    }
}

pub(crate) fn normalized_window_post_message_target_origin(
    scope: &mut v8::PinScope<'_, '_>,
    target_origin: &str,
    source_origin: &str,
) -> Option<Option<String>> {
    if target_origin == "*" {
        return Some(None);
    }
    if target_origin == "/" {
        return Some(Some(source_origin.to_owned()));
    }
    let Ok(url) = Url::parse(target_origin) else {
        throw_dom_exception(
            scope,
            "SyntaxError",
            12,
            format!("Failed to execute 'postMessage' on 'Window': Invalid target origin '{target_origin}' in a call to 'postMessage'."),
        );
        return None;
    };
    Some(Some(moli_url::origin_ascii_serialization(&url)))
}

pub(crate) fn target_origin_matches(
    normalized_target_origin: Option<&str>,
    target_origin: &str,
) -> bool {
    normalized_target_origin
        .map(|origin| origin == target_origin)
        .unwrap_or(true)
}
