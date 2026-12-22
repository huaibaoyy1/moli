use super::{
    construct_original_event, dispatch_simple_event_target_event,
    install_simple_event_target_ordered_handlers, mark_simple_event_target_slot,
    simple_object_event_set_ordered_handler,
};
use crate::util::{get_private_value, set_private_value};

const LISTENERS_SLOT: &str = "__moliAbortSignalListeners";
const ONABORT_SLOT: &str = "__moliAbortSignalOnabort";
const ONPRIORITYCHANGE_SLOT: &str = "__moliTaskSignalOnprioritychange";

// Abort state and algorithms remain in their Window/worker owner. The signal's
// EventTarget state uses the same registry for inherited methods and native abort.
pub(crate) fn initialize<'s>(scope: &mut v8::PinScope<'s, '_>, signal: v8::Local<'s, v8::Object>) {
    mark_simple_event_target_slot(scope, signal, LISTENERS_SLOT);
    install_simple_event_target_ordered_handlers(scope, signal);
    set_private_value(scope, signal, ONABORT_SLOT, v8::null(scope).into());
}

pub(crate) fn dispatch_abort<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    signal: v8::Local<'s, v8::Object>,
) {
    let context = signal
        .get_creation_context(scope)
        .unwrap_or_else(|| scope.get_current_context());
    let scope = &mut v8::ContextScope::new(scope, context);
    if let Some(event) = construct_original_event(scope, "abort") {
        super::mark_event_trusted(scope, event);
        dispatch_simple_event_target_event(scope, signal, LISTENERS_SLOT, "abort", event);
    }
}

pub(crate) fn onabort_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(
        get_private_value(scope, args.this(), ONABORT_SLOT)
            .unwrap_or_else(|| v8::null(scope).into()),
    );
}

pub(crate) fn onabort_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    set_handler(scope, args.this(), args.get(0), "abort", ONABORT_SLOT);
}

/// 写入信号的事件处理器；非对象值视为清除。
fn set_handler<'s>(scope: &mut v8::PinScope<'s, '_>, signal: v8::Local<'s, v8::Object>, value: v8::Local<'s, v8::Value>, event_type: &str, slot: &'static str) {
    let active = value.is_object();
    let value = if active { value } else { v8::null(scope).into() };
    set_private_value(scope, signal, slot, value);
    simple_object_event_set_ordered_handler(scope, signal, LISTENERS_SLOT, event_type, slot, active);
}

/// 在 TaskSignal 上同步派发 `prioritychange`；事件标记为浏览器产生。
pub(crate) fn dispatch_priority_change<'s>(scope: &mut v8::PinScope<'s, '_>, signal: v8::Local<'s, v8::Object>, event: v8::Local<'s, v8::Object>) {
    super::mark_event_trusted(scope, event);
    dispatch_simple_event_target_event(scope, signal, LISTENERS_SLOT, "prioritychange", event);
}

/// `TaskSignal.onprioritychange` 读取；接收者不是 TaskSignal 时抛 TypeError。
pub(crate) fn onprioritychange_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !crate::web_api_interfaces::TaskSignal::is_instance(scope, args.this()) { crate::util::throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(get_private_value(scope, args.this(), ONPRIORITYCHANGE_SLOT).unwrap_or_else(|| v8::null(scope).into()));
}

/// `TaskSignal.onprioritychange` 写入；接收者不是 TaskSignal 时抛 TypeError。
pub(crate) fn onprioritychange_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if !crate::web_api_interfaces::TaskSignal::is_instance(scope, args.this()) { crate::util::throw_type_error(scope, "Illegal invocation"); return; }
    set_handler(scope, args.this(), args.get(0), "prioritychange", ONPRIORITYCHANGE_SLOT);
}
