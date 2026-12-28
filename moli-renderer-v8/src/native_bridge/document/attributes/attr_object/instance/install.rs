use super::value::{attr_owner_document_object, attr_owner_element_object};
use super::*;

pub(crate) fn attr_clone_node_callback<'a>(
    scope: &mut v8::PinScope<'a, '_>,
    args: v8::FunctionCallbackArguments<'a>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(state) = attr_state_object(scope, args.this()) else {
        rv.set_null();
        return;
    };
    let Some(name) = object_string_property(scope, state, "name") else {
        rv.set_null();
        return;
    };
    let value = attr_current_value(scope, args.this());
    let namespace_uri = nullable_attr_state_string(scope, state, "namespaceURI");
    let prefix = nullable_attr_state_string(scope, state, "prefix");
    let owner_document = attr_owner_document_object(scope, args.this());
    let local_name = object_string_property(scope, state, "localName")
        .filter(|local_name| !local_name.is_empty())
        .or_else(|| name.rsplit_once(':').map(|(_, local)| local.to_owned()))
        .unwrap_or_else(|| name.clone());
    match new_attr_object(
        scope,
        &name,
        &value,
        None,
        owner_document,
        namespace_uri.as_deref(),
        prefix.as_deref(),
        &local_name,
    ) {
        Some(attr) => rv.set(attr.into()),
        None => rv.set_null(),
    }
}

pub(crate) fn attr_lookup_namespace_uri_callback<'a>(
    scope: &mut v8::PinScope<'a, '_>,
    args: v8::FunctionCallbackArguments<'a>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(owner) = attr_owner_element_object(scope, args.this()) else {
        if args.get(0).is_null_or_undefined() || args.get(0).to_string(scope).is_some() { rv.set_null(); }
        return;
    };
    let Some(value) = crate::util::call_native_callback(scope, crate::native_bridge::node::node_lookup_namespace_uri_callback, owner, &[args.get(0)]) else {
        rv.set_null();
        return;
    };
    rv.set(value);
}

fn nullable_attr_state_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    state: v8::Local<'s, v8::Object>,
    property: &str,
) -> Option<String> {
    let key = v8_string(scope, property)?;
    let value = state.get(scope, key.into())?;
    if value.is_null_or_undefined() {
        return None;
    }
    value
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
        .filter(|value| !value.is_empty())
}
