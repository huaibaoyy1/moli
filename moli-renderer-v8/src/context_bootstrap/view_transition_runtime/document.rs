use super::{
    lifecycle::{
        active_view_transition, new_view_transition, reject_view_transition,
        set_active_view_transition, skip_view_transition,
    },
    *,
};
use crate::{
    dom::native::Node, native_bridge::node_runtime_and_handle_from_object_or_detached, webidl,
};

struct StartViewTransitionOptions {
    callback: Option<webidl::WebIdlCallbackFunction>,
    types: Vec<String>,
}

pub(crate) fn document_start_view_transition_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    let document = node_runtime_and_handle_from_object_or_detached(scope, args.this())
        .ok()
        .filter(|(host_ptr, handle)| unsafe { &**host_ptr }.dom_host().node(*handle).is_some_and(Node::is_document));
    let Some((host_ptr, document_handle)) = document else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    start_view_transition(scope, args, rv, host_ptr, document_handle, true);
}

/// `element.startViewTransition()`：以元素为范围，和所属文档的过渡互不打断。
pub(crate) fn element_start_view_transition_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    let element = node_runtime_and_handle_from_object_or_detached(scope, args.this())
        .ok()
        .filter(|(host_ptr, handle)| unsafe { &**host_ptr }.dom_host().node(*handle).is_some_and(Node::is_element));
    let Some((host_ptr, handle)) = element else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let host = unsafe { &*host_ptr }.dom_host();
    let Some(document_handle) = host.owner_document_handle(handle) else { return };
    start_view_transition(scope, args, rv, host_ptr, document_handle, host.is_connected(handle));
}

/// 文档与元素共用的启动流程；`connected` 为假时过渡直接跳过，更新回调仍会执行。
fn start_view_transition<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    host_ptr: *mut crate::native_bridge::JsContextHost,
    document_handle: crate::document_runtime::DomHandle,
    connected: bool,
) {
    let Some(options) = parse_start_view_transition_options(scope, &args) else {
        return;
    };
    if let Some(active) = active_view_transition(scope, args.this()) {
        skip_view_transition(scope, active, "Transition was skipped. New ViewTransition started");
    }

    let Some(transition) = new_view_transition(scope, args.this(), &options.types) else {
        return;
    };
    let has_live_document = unsafe { &*host_ptr }
        .owner_dispatch_scope_for_node(document_handle)
        .is_some();
    if has_live_document && connected {
        set_active_view_transition(scope, args.this(), transition.into());
    } else {
        skip_view_transition(scope, transition, "Transition was skipped");
    }

    if !unsafe { &mut *host_ptr }.queue_view_transition_update_callback(
        scope,
        document_handle,
        transition,
        options.callback,
    ) {
        let error = new_dom_exception_value(
            scope,
            "The view transition update callback could not be scheduled.",
            "InvalidStateError",
        );
        reject_view_transition(scope, transition, error);
    }
    rv.set(transition.into());
}

fn parse_start_view_transition_options<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<StartViewTransitionOptions> {
    if args.length() == 0 || args.get(0).is_null_or_undefined() {
        return Some(StartViewTransitionOptions {
            callback: None,
            types: Vec::new(),
        });
    }

    let value = args.get(0);
    if let Ok(callback) = v8::Local::<v8::Object>::try_from(value)
        && callback.is_callable()
    {
        let callback = match webidl::convert::<webidl::WebIdlCallbackFunction>(
            scope,
            value,
            webidl::Context::argument("Document.startViewTransition", 1),
        ) {
            Ok(callback) => callback,
            Err(error) => {
                webidl::throw_error(scope, &error);
                return None;
            }
        };
        return Some(StartViewTransitionOptions {
            callback: Some(callback),
            types: Vec::new(),
        });
    }
    let Ok(options) = v8::Local::<v8::Object>::try_from(value) else {
        throw_type_error(
            scope,
            "Overload resolution failed.",
        );
        return None;
    };

    let types = options.get(scope, v8str(scope, "types").into())?;
    let types = if types.is_null_or_undefined() {
        Vec::new()
    } else {
        match webidl::convert::<webidl::Sequence<webidl::DomString>>(
            scope,
            types,
            webidl::Context::member("ViewTransitionOptions", "types"),
        ) {
            Ok(types) => types.0.into_iter().map(|value| value.0).collect(),
            Err(error) => {
                webidl::throw_error(scope, &error);
                return None;
            }
        }
    };

    let update = options.get(scope, v8str(scope, "update").into())?;
    let callback = if update.is_null_or_undefined() {
        None
    } else {
        match webidl::convert::<webidl::WebIdlCallbackFunction>(
            scope,
            update,
            webidl::Context::member("ViewTransitionOptions", "update"),
        ) {
            Ok(callback) => Some(callback),
            Err(error) => {
                webidl::throw_error(scope, &error);
                return None;
            }
        }
    };
    Some(StartViewTransitionOptions { callback, types })
}

pub(crate) fn document_active_view_transition_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        throw_type_error(
            scope,
            "Illegal invocation",
        );
        return;
    };
    if !unsafe { &*runtime_ptr }
        .dom_host()
        .node(handle)
        .is_some_and(Node::is_document)
    {
        throw_type_error(
            scope,
            "Illegal invocation",
        );
        return;
    }
    rv.set(
        active_view_transition(scope, args.this())
            .map(v8::Local::<v8::Value>::from)
            .unwrap_or_else(|| v8::null(scope).into()),
    );
}
