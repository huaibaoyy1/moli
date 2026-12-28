use super::*;
use crate::{
    callback_invocation::{CallbackInvocation, CallbackInvocationOutcome, CallbackInvoker},
    context_bootstrap::events::{
        EVENT_PASSIVE_SLOT, EVENT_STOP_IMMEDIATE_PROPAGATION_SLOT, error_event_handler_arguments,
        event_internal_bool_flag, set_event_default_prevented, set_event_internal_flag,
    },
    exception_reporting::CallbackExceptionLogLevel,
    host::report_event_callback_exception,
    util::context_host_ptr_from_global_bridge,
};

fn event_stop_immediate_propagation<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Object>,
) -> bool {
    event_internal_bool_flag(scope, event, EVENT_STOP_IMMEDIATE_PROPAGATION_SLOT)
}

pub(in crate::context_bootstrap::media_queries::events::simple_event_target) fn simple_object_event_target_dispatch<
    's,
>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    slot_name: &str,
    rv: &mut v8::ReturnValue<'s, v8::Value>,
) {
    let Some((event, event_type)) =
        crate::context_bootstrap::event_target_dispatch::prepare_script_dispatch(
            scope,
            args.get(0),
        )
    else {
        rv.set_bool(false);
        return;
    };

    let target = args.this();
    let dispatch_result = if crate::context_bootstrap::indexed_db::is_indexed_db_event_target(scope, target) {
        crate::context_bootstrap::indexed_db::dispatch_script_idb_event(scope, target, &event_type, event)
    } else {
        dispatch_simple_event_target_event(scope, target, slot_name, &event_type, event)
    };
    rv.set(v8::Boolean::new(scope, dispatch_result).into());
}

pub(crate) fn dispatch_simple_event_target_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    slot_name: &str,
    event_type: &str,
    event: v8::Local<'s, v8::Object>,
) -> bool {
    dispatch_simple_event_target_event_collecting_errors(
        scope, target, slot_name, event_type, event, None,
    )
    .uncanceled
}

pub(crate) struct SimpleEventDispatchResult {
    pub(crate) uncanceled: bool,
    pub(crate) dispatched: bool,
}

pub(crate) fn dispatch_simple_event_target_event_collecting_errors<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    slot_name: &str,
    event_type: &str,
    event: v8::Local<'s, v8::Object>,
    mut callback_errors: Option<&mut Vec<crate::exception_reporting::V8ExceptionReport>>,
) -> SimpleEventDispatchResult {
    let mut dispatched = false;
    let can_invoke =
        crate::context_bootstrap::event_target_dispatch::begin_dispatch(scope, target, event);

    let error_arguments = if event_type == "error"
        && (crate::web_api_interfaces::WorkerGlobalScope::is_instance(scope, target)
            || crate::web_api_interfaces::Window::is_instance(scope, target))
    {
        error_event_handler_arguments(scope, event)
    } else {
        None
    };
    if can_invoke {
        // DOM clones the listener list for each invocation phase. A listener
        // added during capture can participate in the subsequent bubble phase.
        for capture in [true, false] {
            dispatched |= invoke_target_listeners(
                scope,
                target,
                slot_name,
                event_type,
                event,
                capture,
                error_arguments.as_ref(),
                callback_errors.as_deref_mut(),
            )
            .dispatched;
            if event_propagation_stopped(scope, event) {
                break;
            }
        }
    }

    crate::context_bootstrap::event_target_dispatch::finish_dispatch(scope, event);
    let default_prevented =
        crate::context_bootstrap::event_bool_attribute(scope, event, "defaultPrevented");
    SimpleEventDispatchResult {
        uncanceled: !default_prevented,
        dispatched,
    }
}

/// 事件是否已被停止传播（含立即停止）。
pub(crate) fn event_propagation_stopped<'s>(scope: &mut v8::PinScope<'s, '_>, event: v8::Local<'s, v8::Object>) -> bool {
    event_internal_bool_flag(scope, event, crate::context_bootstrap::EVENT_STOP_PROPAGATION_SLOT) || event_stop_immediate_propagation(scope, event)
}

/// 一个目标在一个阶段里的调用结果。
#[derive(Default)]
pub(crate) struct ListenerPhaseResult {
    /// 至少调用了一个回调。
    pub(crate) dispatched: bool,
    /// 有回调抛出异常；异常已照常上报。
    pub(crate) threw: bool,
}

/// 按登记先后调用一个目标上某阶段的监听器；`onxxx` 处理函数在首次设置时占位，属于非捕获阶段。
#[allow(clippy::too_many_arguments)]
pub(crate) fn invoke_target_listeners<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    slot_name: &str,
    event_type: &str,
    event: v8::Local<'s, v8::Object>,
    capture: bool,
    error_arguments: Option<&[v8::Local<'s, v8::Value>; 5]>,
    mut callback_errors: Option<&mut Vec<crate::exception_reporting::V8ExceptionReport>>,
) -> ListenerPhaseResult {
    let mut result = ListenerPhaseResult::default();
    let listeners = simple_object_event_listeners_snapshot(scope, target, slot_name, event_type);
    for listener in listeners.iter().filter(|listener| listener.capture == capture) {
        let Some(listener) = listener.prepare_for_invocation(scope, target, slot_name, event_type) else {
            continue;
        };
        set_event_internal_flag(scope, event, EVENT_PASSIVE_SLOT, listener.passive);
        let callback_target = crate::context_bootstrap::shared_event_targets::target_in_realm(scope, target, listener.relevant_context());
        let Some(callback_event) = crate::context_bootstrap::navigation_event_worlds::event_in_realm(scope, target, event, listener.relevant_context()) else {
            continue;
        };
        let event_argument = [callback_event.into()];
        let is_handler = listener.handler_slot.is_some();
        let arguments: &[v8::Local<'s, v8::Value>] = match error_arguments {
            Some(values) if is_handler => values,
            _ => &event_argument,
        };
        let outcome = invoke_simple_event_listener_collecting_errors(
            scope,
            event_type,
            &format!("simple event target {event_type} listener"),
            &listener,
            callback_target.into(),
            arguments,
            callback_event,
            callback_errors.as_deref_mut(),
        );
        result.dispatched |= outcome.invoked;
        result.threw |= outcome.invoked && outcome.value.is_none();
        if is_handler && let Some(returned) = outcome.value {
            let returned = v8::Local::new(scope, &returned);
            apply_handler_return_value(scope, event, returned, error_arguments.is_some());
        }
        set_event_internal_flag(scope, event, EVENT_PASSIVE_SLOT, false);
        if event_stop_immediate_propagation(scope, event) {
            break;
        }
    }
    result
}

pub(crate) fn invoke_simple_event_listener<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_type: &str,
    callback_name: &str,
    listener: &SimpleObjectEventListenerSnapshot<'s>,
    callback_this: v8::Local<'s, v8::Value>,
    arguments: &[v8::Local<'s, v8::Value>],
    current_event: v8::Local<'s, v8::Object>,
) -> Option<v8::Global<v8::Value>> {
    invoke_simple_event_listener_collecting_errors(
        scope,
        event_type,
        callback_name,
        listener,
        callback_this,
        arguments,
        current_event,
        None,
    )
    .value
}

struct SimpleEventCallbackResult {
    invoked: bool,
    value: Option<v8::Global<v8::Value>>,
}

#[allow(clippy::too_many_arguments)]
fn invoke_simple_event_listener_collecting_errors<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_type: &str,
    callback_name: &str,
    listener: &SimpleObjectEventListenerSnapshot<'s>,
    callback_this: v8::Local<'s, v8::Value>,
    arguments: &[v8::Local<'s, v8::Value>],
    current_event: v8::Local<'s, v8::Object>,
    callback_errors: Option<&mut Vec<crate::exception_reporting::V8ExceptionReport>>,
) -> SimpleEventCallbackResult {
    let invocation = listener.invocation(callback_this, arguments, Some(current_event));
    invoke_simple_event_callback_with_invocation(
        scope,
        event_type,
        callback_name,
        callback_this,
        listener.relevant_context(),
        invocation,
        callback_errors,
    )
}

#[cfg(feature = "devtools-protocol")]
fn simple_event_target_interface_name<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Value>,
) -> String {
    let constructor_name = v8::Local::<v8::Object>::try_from(target)
        .map(|target| target.get_constructor_name().to_rust_string_lossy(scope))
        .unwrap_or_default();
    if constructor_name == "EventTarget" {
        // Blink constructs the abstract EventTarget interface as an
        // EventTargetImpl and exposes that implementation name to DOMDebugger.
        "EventTargetImpl".to_owned()
    } else {
        constructor_name
    }
}

#[allow(clippy::too_many_arguments)]
fn invoke_simple_event_callback_with_invocation<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_type: &str,
    callback_name: &str,
    _callback_target: v8::Local<'s, v8::Value>,
    relevant_context: v8::Local<'s, v8::Context>,
    mut invocation: CallbackInvocation<'s, '_>,
    callback_errors: Option<&mut Vec<crate::exception_reporting::V8ExceptionReport>>,
) -> SimpleEventCallbackResult {
    let host_ptr = context_host_ptr_from_global_bridge(scope);
    let relevant_identity = host_ptr.and_then(|host_ptr| {
        unsafe { &*host_ptr }
            .window_execution_context_identity_for_v8_context(scope, relevant_context)
    });
    if let Some(host_ptr) = host_ptr {
        invocation = invocation.with_execution_context_currentness(host_ptr, relevant_identity);
    }
    #[cfg(feature = "devtools-protocol")]
    let _dom_debugger_pause = host_ptr.and_then(|host_ptr| {
        let host = unsafe { &*host_ptr };
        if !host.has_dom_debugger_event_listener_breakpoints() {
            return None;
        }
        let target_name = simple_event_target_interface_name(scope, _callback_target);
        host.schedule_dom_debugger_event_listener_pause_for_interface(event_type, &target_name)
    });
    match CallbackInvoker::invoke(
        scope,
        "event listener",
        "simple event listener threw",
        CallbackExceptionLogLevel::Debug,
        callback_name,
        invocation,
    ) {
        CallbackInvocationOutcome::Returned(value) => SimpleEventCallbackResult {
            invoked: true,
            value: Some(value),
        },
        CallbackInvocationOutcome::Threw(report) => {
            if let Some(errors) = callback_errors {
                errors.push(*report);
            } else if let Some(host_ptr) = host_ptr {
                report_event_callback_exception(
                    scope,
                    host_ptr,
                    event_type,
                    relevant_identity,
                    None,
                    &report,
                );
            } else {
                let _ = crate::worker::dispatch_current_worker_callback_exception(scope, *report);
            }
            SimpleEventCallbackResult {
                invoked: true,
                value: None,
            }
        }
        CallbackInvocationOutcome::Retired => SimpleEventCallbackResult {
            invoked: false,
            value: None,
        },
    }
}

fn apply_handler_return_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Object>,
    returned: v8::Local<'s, v8::Value>,
    error_handler: bool,
) {
    if (if error_handler {
        returned.is_true()
    } else {
        returned.is_false()
    }) && crate::context_bootstrap::event_bool_attribute(scope, event, "cancelable")
        && !event_internal_bool_flag(scope, event, EVENT_PASSIVE_SLOT)
    {
        set_event_default_prevented(scope, event);
    }
}
