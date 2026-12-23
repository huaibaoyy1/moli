use super::*;
use crate::{util::context_host_ptr_from_window_object, webidl};

pub(crate) fn ensure_indexed_db_runtime_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Object>> {
    indexed_db_runtime_factory(scope)
}

pub(crate) fn window_indexed_db_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if context_host_ptr_from_window_object(scope, args.this()).is_none() {
        webidl::throw_type_error(
            scope,
            "Window.indexedDB getter called on incompatible receiver.",
        );
        return;
    }
    match ensure_indexed_db_runtime_state(scope) {
        Some(factory) => rv.set(factory.into()),
        None => rv.set(v8::undefined(scope).into()),
    }
}
