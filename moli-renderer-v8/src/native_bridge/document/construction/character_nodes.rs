use super::*;
use crate::native_bridge::document::{
    bridge_create_cdata_section_not_supported_callback,
    detached_create_cdata_section_html_method_callback,
    detached_create_cdata_section_method_callback,
};
use crate::native_bridge::set_wrapped_handle_or_null_for_receiver;

pub(in crate::native_bridge) fn node_create_text_node_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if detached_document_receiver_kind(scope, &args).is_some() {
        detached_create_text_node_method_callback(scope, args, rv);
        return;
    }
    let Ok((runtime_ptr, document_handle)) = node_runtime_and_handle_from_args(scope, &args) else {
        rv.set_null();
        return;
    };
    let Some(parsed) = webidl::parse_args::<DocumentCreateTextNodeArgs>(scope, &args) else {
        return;
    };
    let runtime = unsafe { &mut *runtime_ptr };
    let handle = runtime.create_text_node_for_document(document_handle, &parsed.data);
    #[cfg(feature = "devtools-protocol")]
    runtime.capture_node_creation_stack_trace(scope, handle);
    set_wrapped_handle_or_null_for_receiver(scope, &mut rv, runtime_ptr, args.this(), Some(handle));
}

pub(in crate::native_bridge) fn node_create_comment_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if detached_document_receiver_kind(scope, &args).is_some() {
        detached_create_comment_method_callback(scope, args, rv);
        return;
    }
    let Ok((runtime_ptr, document_handle)) = node_runtime_and_handle_from_args(scope, &args) else {
        rv.set_null();
        return;
    };
    let Some(parsed) = webidl::parse_args::<DocumentCreateCommentArgs>(scope, &args) else {
        return;
    };
    let runtime = unsafe { &mut *runtime_ptr };
    let handle = runtime.create_comment_for_document(document_handle, &parsed.data);
    #[cfg(feature = "devtools-protocol")]
    runtime.capture_node_creation_stack_trace(scope, handle);
    set_wrapped_handle_or_null_for_receiver(scope, &mut rv, runtime_ptr, args.this(), Some(handle));
}

pub(in crate::native_bridge) fn node_create_document_fragment_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if detached_document_receiver_kind(scope, &args).is_some() {
        detached_create_document_fragment_method_callback(scope, args, rv);
        return;
    }
    let Ok((runtime_ptr, document_handle)) = node_runtime_and_handle_from_args(scope, &args) else {
        rv.set_null();
        return;
    };
    let runtime = unsafe { &mut *runtime_ptr };
    let handle = runtime.create_document_fragment_for_document(document_handle);
    #[cfg(feature = "devtools-protocol")]
    runtime.capture_node_creation_stack_trace(scope, handle);
    set_wrapped_handle_or_null_for_receiver(scope, &mut rv, runtime_ptr, args.this(), Some(handle));
}

pub(in crate::native_bridge) fn node_create_processing_instruction_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if detached_document_receiver_kind(scope, &args).is_some() {
        detached_create_processing_instruction_method_callback(scope, args, rv);
        return;
    }
    let Ok((runtime_ptr, document_handle)) = node_runtime_and_handle_from_args(scope, &args) else {
        rv.set_null();
        return;
    };
    let Some(parsed) = webidl::parse_args::<DocumentCreateProcessingInstructionArgs>(scope, &args)
    else {
        return;
    };
    if !is_valid_pi_target(&parsed.target) {
        throw_dom_exception(
            scope,
            "InvalidCharacterError",
            5,
            format!("The target provided ('{}') is not a valid name.", parsed.target),
        );
        return;
    }
    if parsed.data.contains("?>") {
        throw_dom_exception(
            scope,
            "InvalidCharacterError",
            5,
            format!("The data provided ('{}') contains '?>'.", parsed.data),
        );
        return;
    }
    let runtime = unsafe { &mut *runtime_ptr };
    let handle = runtime.create_processing_instruction_for_document(
        document_handle,
        &parsed.target,
        &parsed.data,
    );
    #[cfg(feature = "devtools-protocol")]
    runtime.capture_node_creation_stack_trace(scope, handle);
    set_wrapped_handle_or_null_for_receiver(scope, &mut rv, runtime_ptr, args.this(), Some(handle));
}

pub(in crate::native_bridge) fn node_create_cdata_section_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    if let Some(kind) = detached_document_receiver_kind(scope, &args) {
        match kind {
            DetachedDocumentReceiverKind::Html => {
                detached_create_cdata_section_html_method_callback(scope, args, rv)
            }
            DetachedDocumentReceiverKind::Xml => {
                detached_create_cdata_section_method_callback(scope, args, rv)
            }
        }
        return;
    }
    bridge_create_cdata_section_not_supported_callback(scope, args, rv);
}

/// 字符数据与片段构造器的节点种类。
pub(crate) enum NewNodeKind<'a> {
    Fragment,
    Text(&'a str),
    Comment(&'a str),
}

/// `new Text()`、`new Comment()`、`new DocumentFragment()` 用：在当前窗口的文档里建节点；没有活动文档时返回 `None`。
pub(crate) fn new_document_node<'s>(scope: &mut v8::PinScope<'s, '_>, kind: NewNodeKind<'_>) -> Option<v8::Local<'s, v8::Value>> {
    let (document, runtime_ptr, document_handle) = super::elements::current_document(scope)?;
    // SAFETY: 句柄来自活动文档的包装对象，宿主在本次回调期间有效。
    let runtime = unsafe { &mut *runtime_ptr };
    let handle = match kind {
        NewNodeKind::Fragment => runtime.create_document_fragment_for_document(document_handle),
        NewNodeKind::Text(data) => runtime.create_text_node_for_document(document_handle, data),
        NewNodeKind::Comment(data) => runtime.create_comment_for_document(document_handle, data),
    };
    #[cfg(feature = "devtools-protocol")]
    runtime.capture_node_creation_stack_trace(scope, handle);
    crate::native_bridge::wrapped_handle_value_for_receiver(scope, runtime_ptr, document, handle)
}
