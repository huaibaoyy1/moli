use super::*;
use crate::native_bridge::document::{NewNodeKind, new_document_node};
use crate::webidl;

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Text")]
struct TextConstructorArgs {
    #[webidl(default = "")]
    data: String,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Comment")]
struct CommentConstructorArgs {
    #[webidl(default = "")]
    data: String,
}

pub(in crate::context_bootstrap) fn document_constructor_callback(
    scope: &mut v8::PinScope<'_, '_>,
    args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "Document") { return; }
    match call_global_bridge_method(scope, "__createDetachedDocument", &[]) {
        Some(value) => rv.set(value),
        None => rv.set_undefined(),
    }
}

pub(in crate::context_bootstrap) fn document_fragment_constructor_callback(
    scope: &mut v8::PinScope<'_, '_>,
    args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "DocumentFragment") { return; }
    if let Some(value) = new_document_node(scope, NewNodeKind::Fragment) {
        rv.set(value);
        return;
    }
    match call_global_bridge_method(scope, "__createDetachedDocumentFragment", &[]) {
        Some(value) => rv.set(value),
        None => rv.set_undefined(),
    }
}

pub(in crate::context_bootstrap) fn text_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "Text") { return; }
    let Some(parsed) = webidl::parse_args::<TextConstructorArgs>(scope, &args) else {
        rv.set_undefined();
        return;
    };
    let Some(data) = v8_string(scope, &parsed.data).map(Into::into) else {
        rv.set_undefined();
        return;
    };
    if let Some(value) = new_document_node(scope, NewNodeKind::Text(&parsed.data)) {
        rv.set(value);
        return;
    }
    match call_global_bridge_method(scope, "__createDetachedText", &[data]) {
        Some(value) => rv.set(value),
        None => rv.set_undefined(),
    }
}

pub(in crate::context_bootstrap) fn comment_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "Comment") { return; }
    let Some(parsed) = webidl::parse_args::<CommentConstructorArgs>(scope, &args) else {
        rv.set_undefined();
        return;
    };
    let Some(data) = v8_string(scope, &parsed.data).map(Into::into) else {
        rv.set_undefined();
        return;
    };
    if let Some(value) = new_document_node(scope, NewNodeKind::Comment(&parsed.data)) {
        rv.set(value);
        return;
    }
    match call_global_bridge_method(scope, "__createDetachedComment", &[data]) {
        Some(value) => rv.set(value),
        None => rv.set_undefined(),
    }
}
