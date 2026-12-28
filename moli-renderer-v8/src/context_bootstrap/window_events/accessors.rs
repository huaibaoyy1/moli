use super::super::window_accessors::window_child_context_handle;
use super::*;
use crate::{
    document_runtime::EventTargetHandle,
    util::{context_host_ptr_from_global_bridge, context_host_ptr_from_window_object},
    webidl,
};

fn require_window_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> bool {
    if context_host_ptr_from_window_object(scope, args.this()).is_some() {
        return true;
    }
    webidl::throw_type_error(
        scope,
        "Illegal invocation",
    );
    false
}

fn window_event_handler_name_from_data<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    data: v8::Local<'s, v8::Value>,
) -> Option<String> {
    v8::Local::<v8::String>::try_from(data)
        .ok()
        .map(|name| name.to_rust_string_lossy(scope))
}

/// 所属 iframe 已移除的窗口；它的 `on*` 只能存取，不再参与派发。
fn window_is_detached_child<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>) -> bool {
    let Some(context) = receiver.get_creation_context(scope) else {
        return false;
    };
    let Some(host_ptr) = crate::util::context_host_ptr_from_context_slot(context) else {
        return false;
    };
    let host = unsafe { &*host_ptr };
    host.window_execution_context_identity_for_access_check(context)
        .is_some_and(|identity| identity.dispatch_scope().child_window().is_some() && !host.window_execution_context_identity_is_current(identity))
}

fn detached_child_handler_slot(property_name: &str) -> String {
    format!("__moliDetachedWindowHandler:{property_name}")
}

/// 只属于窗口的事件处理属性；iframe 移除后 Chrome 读取它们恒为 `null`。
fn is_window_only_event_handler(property_name: &str) -> bool {
    matches!(
        property_name,
        "onafterprint" | "onbeforeprint" | "onbeforeunload" | "onhashchange" | "onlanguagechange" | "onmessage" | "onmessageerror" | "onoffline"
            | "ononline" | "onpagehide" | "onpageshow" | "onpopstate" | "onrejectionhandled" | "onstorage" | "onunhandledrejection" | "onunload"
    )
}

fn window_event_handler_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    property_name: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let host_ptr = context_host_ptr_from_window_object(scope, receiver)
        .or_else(|| context_host_ptr_from_global_bridge(scope))?;
    let host = unsafe { &mut *host_ptr };
    match window_child_context_handle(scope, receiver) {
        Some(handle) => {
            host.child_window_handler_value(scope, handle, property_name)
        }
        None if window_is_detached_child(scope, receiver) => get_private_value(scope, receiver, &detached_child_handler_slot(property_name)),
        None => crate::native_bridge::element::window_reflecting_handler_value(scope, host_ptr, crate::native_bridge::element::handler_event_type(property_name).unwrap_or(property_name)),
    }
}

fn set_window_event_handler_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    property_name: &str,
    value: v8::Local<'s, v8::Value>,
) {
    let Some(host_ptr) = context_host_ptr_from_window_object(scope, receiver)
        .or_else(|| context_host_ptr_from_global_bridge(scope))
    else {
        return;
    };
    // `[LegacyTreatNonObjectAsNull]`：任何对象都原样保存，不是函数时只是不会被调用。
    let handler = v8::Local::<v8::Object>::try_from(value).ok();
    let host = unsafe { &mut *host_ptr };
    match window_child_context_handle(scope, receiver) {
        Some(handle) => {
            let relevant_context = handler
                .and_then(|handler| handler.get_creation_context(scope))
                .unwrap_or_else(|| scope.get_current_context());
            host.set_child_window_event_handler_property(
                scope,
                handle,
                property_name,
                handler,
                relevant_context,
            );
        }
        None if window_is_detached_child(scope, receiver) => {
            if !is_window_only_event_handler(property_name) {
                let stored = handler.map_or_else(|| v8::null(scope).into(), Into::into);
                crate::util::set_private_value(scope, receiver, &detached_child_handler_slot(property_name), stored);
            }
        }
        None => host.set_registered_event_handler_property(
            scope,
            EventTargetHandle::Window,
            crate::native_bridge::element::handler_event_type(property_name).unwrap_or(property_name),
            handler,
        ),
    }
}

pub(in crate::context_bootstrap) fn window_event_handler_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_window_receiver(scope, &args) {
        return;
    }
    let Some(property_name) = window_event_handler_name_from_data(scope, args.data()) else {
        rv.set_null();
        return;
    };
    rv.set(
        window_event_handler_value(scope, args.this(), &property_name)
            .unwrap_or_else(|| v8::null(scope).into()),
    );
}

pub(in crate::context_bootstrap) fn window_event_handler_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_window_receiver(scope, &args) {
        return;
    }
    if let Some(property_name) = window_event_handler_name_from_data(scope, args.data()) {
        set_window_event_handler_value(scope, args.this(), &property_name, args.get(0));
    }
    rv.set_undefined();
}

pub(in crate::context_bootstrap) fn window_console_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_window_receiver(scope, &args) {
        return;
    }
    let global = scope.get_current_context().global(scope);
    match get_private_value(scope, global, WINDOW_CONSOLE_SLOT)
        .filter(|value| !value.is_undefined())
    {
        Some(value) => rv.set(value),
        None => rv.set_null(),
    }
}

pub(in crate::context_bootstrap) fn window_event_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_window_receiver(scope, &args) {
        return;
    }
    match window_event_value_for_receiver(scope, args.this()) {
        Some(value) => rv.set(value),
        None => rv.set(v8::undefined(scope).into()),
    }
}

fn window_event_value_for_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Value>> {
    // Real globals keep the current event in their concrete callback realm.
    // Resolving only the Document owner would read the default world's slot
    // even when this receiver is an isolated world's Window.
    if let Some(context) = receiver.get_creation_context(scope)
        && receiver.strict_equals(context.global(scope).into())
    {
        return get_private_value(scope, receiver, WINDOW_EVENT_SLOT);
    }
    let target_event = context_host_ptr_from_window_object(scope, receiver)
        .or_else(|| context_host_ptr_from_global_bridge(scope))
        .and_then(|host_ptr| {
            let dispatch_scope = if let Some(popup_id) =
                crate::native_bridge::lightweight_popup_id_from_window(scope, receiver)
            {
                crate::native_bridge::OwnerDispatchScope::LightweightPopup(popup_id)
            } else if let Some(handle) = window_child_context_handle(scope, receiver) {
                crate::native_bridge::OwnerDispatchScope::Child(handle)
            } else {
                crate::native_bridge::OwnerDispatchScope::Top
            };
            let host = unsafe { &*host_ptr };
            let owner = host.current_window_execution_context_owner(dispatch_scope)?;
            let (_, context) = host.window_execution_context(scope, owner, dispatch_scope)?;
            let global = context.global(scope);
            // An empty target Window current event is still authoritative;
            // do not fall back to the caller Window's active event.
            Some(
                get_private_value(scope, global, WINDOW_EVENT_SLOT)
                    .unwrap_or_else(|| v8::undefined(scope).into()),
            )
        });
    target_event.or_else(|| {
        let global = scope.get_current_context().global(scope);
        get_private_value(scope, global, WINDOW_EVENT_SLOT)
    })
}

pub(in crate::context_bootstrap) fn window_event_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_window_receiver(scope, &args) {
        return;
    }
    super::super::runtime_state::define_replaceable_window_property(
        scope,
        args.this(),
        "event",
        args.get(0),
    );
    rv.set_undefined();
}
