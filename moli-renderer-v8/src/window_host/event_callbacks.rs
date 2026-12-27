
pub(super) fn event_target_add_event_listener_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    if simple_event_target_slot_name(scope, args.this()).is_some() {
        simple_event_target_add_event_listener_callback(scope, args, rv);
        return;
    }
    if crate::context_bootstrap::is_indexed_db_event_target(scope, args.this()) {
        crate::context_bootstrap::idb_event_target_add_event_listener_callback(scope, args, rv);
        return;
    }
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    let host = unsafe { &mut *host_ptr };
    let parsed = parse_listener_args::<AddEventListenerArgs>(scope, &args, "addEventListener");
    let Some(call) = parsed else {
        return;
    };
    let Some(listener) = call.listener else {
        return;
    };
    let options = call.options.options;
    let capture = options.capture;
    let once = options.once;
    let signal = call.options.signal.map(|signal| signal.value());
    if let Some(signal) = signal
        && host.abort_signal_aborted(scope, signal)
    {
        return;
    }
    let child_window_target = child_window_handle(scope, args.this());
    let target = if let Some(handle) = child_window_target {
        let Some(target) = host.current_child_window_event_target(handle) else {
            // Detachment clears the Window's listeners and execution context,
            // but retained references still have a valid EventTarget receiver.
            return;
        };
        Some(EventTargetHandle::ChildWindow(target))
    } else {
        event_target_handle_from_this(scope, &args, host_ptr, host)
    };
    let Some(target) = target else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let passive = options
        .passive
        .unwrap_or_else(|| default_passive_value(host, target, &call.event_type));
    let callback = v8::Local::<v8::Object>::try_from(listener.value(scope))
        .expect("converted EventListener must remain an object");
    let callback_relevant_context = listener.relevant_context(scope);
    let incumbent_context = listener.incumbent_context(scope);
    let Some(callback_id) = host.register_target_event_listener(
        scope,
        target,
        &call.event_type,
        callback,
        callback_relevant_context,
        incumbent_context,
        capture,
        once,
        passive,
    ) else {
        return;
    };
    if call.event_type == "selectionchange"
        && target == EventTargetHandle::Node(host.document_handle())
    {
        define_non_enumerable_static_bool_property(
            scope,
            args.this(),
            DOCUMENT_SELECTION_CHANGE_LISTENER_SLOT,
            true,
        );
    }
    if let Some(signal) = signal {
        host.register_abort_target_listener(
            scope,
            signal,
            target,
            &call.event_type,
            callback_id,
            capture,
        );
    }
    if child_window_target.is_none() && call.event_type == "animationstart" {
        queue_animation_start_for_listener_target(scope, host_ptr, target);
    }
}

fn default_passive_value(
    host: &JsContextHost,
    target: EventTargetHandle,
    event_type: &str,
) -> bool {
    if !matches!(
        event_type,
        "touchstart" | "touchmove" | "wheel" | "mousewheel"
    ) {
        return false;
    }
    match target {
        EventTargetHandle::Window | EventTargetHandle::ChildWindow(_) => true,
        EventTargetHandle::Node(handle) => {
            let dom_host = host.dom_host();
            if dom_host
                .node(handle)
                .is_some_and(moli_dom::native::Node::is_document)
            {
                return true;
            }
            let Some(document) = dom_host.owner_document_handle(handle) else {
                return false;
            };
            dom_host
                .dom()
                .document_element_handle_for_document(document)
                == Some(handle)
                || dom_host.document_body_handle_for_document(document) == Some(handle)
        }
    }
}

pub(super) fn event_target_remove_event_listener_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    if simple_event_target_slot_name(scope, args.this()).is_some() {
        simple_event_target_remove_event_listener_callback(scope, args, rv);
        return;
    }
    if crate::context_bootstrap::is_indexed_db_event_target(scope, args.this()) {
        crate::context_bootstrap::idb_event_target_remove_event_listener_callback(scope, args, rv);
        return;
    }
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    let host = unsafe { &mut *host_ptr };
    let Some(call) =
        parse_listener_args::<RemoveEventListenerArgs>(scope, &args, "removeEventListener")
    else {
        return;
    };
    let Some(listener) = call.listener else {
        return;
    };
    let capture = call.options.capture;
    let target = if let Some(handle) = child_window_handle(scope, args.this()) {
        let Some(target) = host.current_child_window_event_target(handle) else {
            // The listeners were already removed when this Window detached.
            return;
        };
        Some(EventTargetHandle::ChildWindow(target))
    } else {
        event_target_handle_from_this(scope, &args, host_ptr, host)
    };
    let Some(target) = target else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let callback = v8::Local::<v8::Object>::try_from(listener.value(scope))
        .expect("converted EventListener must remain an object");
    host.remove_registered_event_listener(scope, target, &call.event_type, callback, capture);
}

pub(super) fn event_target_dispatch_event_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if simple_event_target_slot_name(scope, args.this()).is_some() {
        simple_event_target_dispatch_event_callback(scope, args, rv);
        return;
    }
    if crate::context_bootstrap::is_indexed_db_event_target(scope, args.this()) {
        crate::context_bootstrap::idb_event_target_dispatch_event_callback(scope, args, rv);
        return;
    }
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set_bool(false);
        return;
    };
    let host = unsafe { &mut *host_ptr };
    let child_window_target = child_window_handle(scope, args.this());
    let target = if child_window_target.is_none() {
        event_target_handle_from_this(scope, &args, host_ptr, host)
    } else {
        None
    };
    if child_window_target.is_none() && target.is_none() {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let event_value = args.get(0);
    if !event_value.is_object() || event_value.is_function() {
        throw_type_error(
            scope,
            if args.length() == 0 { "1 argument required, but only 0 present." } else { "parameter 1 is not of type 'Event'." },
        );
        return;
    }
    let Ok(event) = v8::Local::<v8::Object>::try_from(event_value) else {
        throw_type_error(
            scope,
            if args.length() == 0 { "1 argument required, but only 0 present." } else { "parameter 1 is not of type 'Event'." },
        );
        return;
    };

    let event = v8::Global::new(scope, event);
    let event = v8::Local::new(scope, &event);
    match event_initialized(scope, event) {
        Some(true) => {}
        Some(false) => {
            throw_dom_exception(
                scope,
                "InvalidStateError",
                11,
                "Failed to execute 'dispatchEvent': event is not initialized.",
            );
            return;
        }
        None => {
            throw_type_error(
                scope,
                if args.length() == 0 { "1 argument required, but only 0 present." } else { "parameter 1 is not of type 'Event'." },
            );
            return;
        }
    }
    if event_is_dispatching(scope, event) {
        throw_dom_exception(
            scope,
            "InvalidStateError",
            11,
            "Failed to execute 'dispatchEvent': event is already being dispatched.",
        );
        return;
    }

    let event_type = event_type_string(scope, event);
    if let Some(handle) = child_window_target {
        let event_type = event_type.as_deref().unwrap_or_default();
        host.dispatch_child_window_event(scope, handle, event_type, event);
        rv.set_bool(!crate::context_bootstrap::event_bool_attribute(
            scope,
            event,
            "defaultPrevented",
        ));
        return;
    }
    let Some(target) = target else {
        rv.set_bool(false);
        return;
    };
    let click_activation_target = if event_type.as_deref() == Some("click")
        && event_is_mouse_event(scope, event)
        && let EventTargetHandle::Node(handle) = target
    {
        dispatched_click_activation_target(
            host,
            handle,
            crate::context_bootstrap::event_bool_attribute(scope, event, "bubbles"),
            crate::context_bootstrap::event_bool_attribute(scope, event, "composed"),
        )
    } else {
        None
    };
    let legacy_click_activation = click_activation_target
        .and_then(|handle| prepare_legacy_activation_for_dispatched_click(scope, host_ptr, handle));
    match host.dispatch_public_event(scope, host_ptr, target, event) {
        Ok(dispatch) => {
            let return_value = dispatch.dispatch_event_return_value();
            if let Some(event_type) = event_type.as_deref() {
                increment_performance_event_count(scope, event_type);
            }
            if let Some(activation) = legacy_click_activation {
                finish_legacy_activation_for_dispatched_click(
                    scope,
                    host_ptr,
                    activation,
                    return_value,
                );
            }
            if return_value && let Some(handle) = click_activation_target {
                perform_click_default_action_for_dispatched_event(scope, host_ptr, handle, event);
            }
            rv.set_bool(return_value);
        }
        Err(message) => throw_type_error(scope, &message),
    }
}

/// 仅供huaibao扩展派发；receiver/event为原生目标和事件，返回是否未取消；校验失败保留异常，不改标准dispatchEvent入口。
pub(crate) fn dispatch_trusted_event_value<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>, event_value: v8::Local<'s, v8::Value>) -> Option<bool> {
    if let Some(slot) = simple_event_target_slot_name(scope, receiver) {
        let (event, event_type) = trusted_dispatch_event(scope, event_value)?;
        crate::context_bootstrap::mark_event_trusted(scope, event);
        return Some(crate::context_bootstrap::dispatch_simple_event_target_event(scope, receiver, &slot, &event_type, event));
    }
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else { throw_type_error(scope, "huaibao.events.dispatch requires an EventTarget"); return None; };
    let host = unsafe { &mut *host_ptr };
    if let Some(handle) = child_window_handle(scope, receiver) {
        let (event, event_type) = trusted_dispatch_event(scope, event_value)?;
        crate::context_bootstrap::mark_event_trusted(scope, event);
        host.dispatch_child_window_event(scope, handle, &event_type, event);
        return Some(!crate::context_bootstrap::event_bool_attribute(scope, event, "defaultPrevented"));
    }
    let Some(target) = event_target_handle_from_object(scope, receiver, host_ptr, host) else { throw_type_error(scope, "huaibao.events.dispatch requires an EventTarget"); return None; };
    let (event, _) = trusted_dispatch_event(scope, event_value)?;
    crate::context_bootstrap::mark_event_trusted(scope, event);
    match host.dispatch_public_event(scope, host_ptr, target, event) {
        Ok(result) => Some(result.dispatch_event_return_value()),
        Err(message) => { throw_type_error(scope, &message); None }
    }
}

/// 只验证扩展派发的Event内部状态；scope/value为所属作用域和输入，返回事件及类型；伪造、未初始化或重入时抛错，不改变原trusted标志。
fn trusted_dispatch_event<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<(v8::Local<'s, v8::Object>, String)> {
    let Some(event) = v8::Local::<v8::Object>::try_from(value).ok().filter(|event| event_initialized(scope, *event).is_some()) else { throw_type_error(scope, "huaibao.events.dispatch requires an Event"); return None; };
    if event_initialized(scope, event) != Some(true) || event_is_dispatching(scope, event) {
        throw_dom_exception(scope, "InvalidStateError", 11, "The event is uninitialized or already being dispatched.");
        return None;
    }
    Some((event, event_type_string(scope, event)?))
}

fn event_type_string(
    scope: &mut v8::PinScope<'_, '_>,
    event: v8::Local<'_, v8::Object>,
) -> Option<String> {
    crate::context_bootstrap::event_backing(scope, event)
        .get(scope, v8str(scope, "type").into())
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
}
