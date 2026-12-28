use crate::{
    context_bootstrap::{
        set_window_body_onerror_handler_compiled, set_window_onerror_handler_value,
        window_body_onerror_handler_is_compiled,
    },
    util::{get_private_value, set_private_value, v8_string, v8str},
};

use super::super::super::node::node_runtime_and_handle_from_object_or_detached;
use super::super::element_attribute;
use super::body_window::BodyWindow;
use super::shared::compile_event_attribute_handler;

const BODY_ONLOAD_COMPILED_SLOT: &str = "__moliBodyOnloadCompiled";

fn body_window_event_handler_is_compiled(
    scope: &mut v8::PinScope<'_, '_>,
    handler_name: &str,
) -> Option<bool> {
    match handler_name {
        "onload" => {
            let global = scope.get_current_context().global(scope);
            Some(
                get_private_value(scope, global, BODY_ONLOAD_COMPILED_SLOT)
                    .is_some_and(|value| value.boolean_value(scope)),
            )
        }
        "onerror" => Some(window_body_onerror_handler_is_compiled(scope)),
        _ => None,
    }
}

fn set_body_window_event_handler_compiled(
    scope: &mut v8::PinScope<'_, '_>,
    handler_name: &str,
    compiled: bool,
) -> bool {
    match handler_name {
        "onload" => {
            let global = scope.get_current_context().global(scope);
            let compiled = v8::Boolean::new(scope, compiled);
            set_private_value(scope, global, BODY_ONLOAD_COMPILED_SLOT, compiled.into());
            true
        }
        "onerror" => {
            set_window_body_onerror_handler_compiled(scope, compiled);
            true
        }
        _ => false,
    }
}

pub(in crate::native_bridge) fn body_onload_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    body_window_event_handler_getter(scope, args, rv, "onload", &["event"]);
}

pub(in crate::native_bridge) fn body_onerror_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    body_window_event_handler_getter(
        scope,
        args,
        rv,
        "onerror",
        &["event", "source", "lineno", "colno", "error"],
    );
}

fn body_window_event_handler_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    handler_name: &'static str,
    argument_names: &[&str],
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        rv.set_null();
        return;
    };
    let runtime = unsafe { &mut *runtime_ptr };
    if !super::is_body_or_frameset_element(runtime, handle) {
        rv.set_null();
        return;
    }
    match super::body_window::body_window(runtime, handle, &handler_name[2..], false) {
        BodyWindow::Child(child) => {
            let value = runtime.child_window_handler_value(scope, child, handler_name).unwrap_or_else(|| v8::null(scope).into());
            rv.set(value);
            return;
        }
        BodyWindow::Detached => { rv.set_null(); return; }
        BodyWindow::Top | BodyWindow::Element => {}
    }

    if let Some(value) = body_window_event_handler(scope, handler_name)
        && value.is_object()
    {
        rv.set(value);
        return;
    }

    let Some(compiled) = body_window_event_handler_is_compiled(scope, handler_name) else {
        rv.set(v8::null(scope).into());
        return;
    };
    if compiled {
        rv.set(v8::null(scope).into());
        return;
    }

    let Some(source) = element_attribute(runtime, handle, handler_name) else {
        rv.set(v8::null(scope).into());
        return;
    };
    if source.is_empty() {
        rv.set(v8::null(scope).into());
        return;
    }
    let _ = set_body_window_event_handler_compiled(scope, handler_name, true);
    body_window_event_handler_set(scope, handler_name, v8::null(scope).into());
    let arguments = argument_names
        .iter()
        .filter_map(|name| v8_string(scope, name))
        .collect::<Vec<_>>();
    if arguments.len() != argument_names.len() {
        rv.set(v8::null(scope).into());
        return;
    }
    if let Some(handler) =
        compile_event_attribute_handler(scope, runtime_ptr, handle, &source, &arguments, &[])
    {
        handler.set_name(v8str(scope, handler_name));
        body_window_event_handler_set(scope, handler_name, handler.into());
        rv.set(handler.into());
        return;
    }
    body_window_event_handler_set(scope, handler_name, v8::null(scope).into());
    rv.set(v8::null(scope).into());
}

pub(in crate::native_bridge) fn body_onload_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    body_window_event_handler_setter(scope, args, rv, "onload");
}

pub(in crate::native_bridge) fn body_onerror_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    body_window_event_handler_setter(scope, args, rv, "onerror");
}

fn body_window_event_handler_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    handler_name: &'static str,
) {
    let value = args.get(0);
    if let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object_or_detached(scope, args.this()) {
        let runtime = unsafe { &mut *runtime_ptr };
        match super::body_window::body_window(runtime, handle, &handler_name[2..], false) {
            BodyWindow::Child(child) => {
                let handler = v8::Local::<v8::Object>::try_from(value).ok();
                let context = handler.and_then(|handler| handler.get_creation_context(scope)).unwrap_or_else(|| scope.get_current_context());
                return runtime.set_child_window_event_handler_property(scope, child, handler_name, handler, context);
            }
            BodyWindow::Detached => return,
            BodyWindow::Top | BodyWindow::Element => {}
        }
    }
    let _ = set_body_window_event_handler_compiled(scope, handler_name, true);
    if value.is_object() {
        body_window_event_handler_set(scope, handler_name, value);
    } else {
        body_window_event_handler_set(scope, handler_name, v8::null(scope).into());
    }
    rv.set_undefined();
}

fn body_window_event_handler<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    handler_name: &'static str,
) -> Option<v8::Local<'s, v8::Value>> {
    let global = scope.get_current_context().global(scope);
    global.get(scope, v8str(scope, handler_name).into())
}

fn body_window_event_handler_set<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    handler_name: &'static str,
    value: v8::Local<'s, v8::Value>,
) {
    if handler_name == "onerror" {
        set_window_onerror_handler_value(scope, value);
        return;
    }
    let global = scope.get_current_context().global(scope);
    let _ = global.set(scope, v8str(scope, handler_name).into(), value);
}

pub(crate) fn initialize_parser_inserted_body_window_event_handlers(
    scope: &mut v8::PinScope<'_, '_>,
    runtime_ptr: *mut crate::native_bridge::JsContextHost,
    handle: crate::document_runtime::DomHandle,
) {
    let runtime = unsafe { &mut *runtime_ptr };
    if !super::is_body_or_frameset_element(runtime, handle) {
        return;
    }
    if let BodyWindow::Child(child) = super::body_window::body_window(runtime, handle, "load", false) {
        // 子框架的 Realm 已经建立时马上登记，与监听器的先后从 body 开始算起。
        for name in super::super::element_attribute_names(runtime, handle) {
            if let Some(event_type) = name.strip_prefix("on") { runtime.install_child_body_attribute_handler(scope, child, event_type); }
        }
        return;
    }
    for name in ["onload", "onerror"] {
        if runtime.dom_host().get_attribute(handle, name).is_some() {
            invalidate_body_window_event_attribute_handler(scope, runtime, handle, name);
        }
    }
    super::body_window::mark_parser_inserted_attributes(runtime, handle);
}

pub(super) fn invalidate_body_window_event_attribute_handler(
    scope: &mut v8::PinScope<'_, '_>,
    runtime: &mut crate::native_bridge::JsContextHost,
    handle: crate::document_runtime::DomHandle,
    name: &str,
) {
    if !super::is_body_or_frameset_element(runtime, handle) {
        return;
    }
    if !matches!(super::body_window::body_window(runtime, handle, "load", false), BodyWindow::Top) {
        return;
    }
    let normalized_name = name.to_ascii_lowercase();
    let handler_name = match normalized_name.as_str() {
        "onload" => "onload",
        "onerror" => "onerror",
        _ => return,
    };
    let _ = set_body_window_event_handler_compiled(scope, handler_name, false);
    body_window_event_handler_set(scope, handler_name, v8::null(scope).into());
    if handler_name == "onerror"
        && element_attribute(runtime, handle, handler_name).is_some_and(|source| !source.is_empty())
        && let Some(callback_id) = runtime.mark_event_handler_attribute(crate::document_runtime::EventTargetHandle::Window, "error")
    {
        runtime.release_event_callback(callback_id);
    }
}
