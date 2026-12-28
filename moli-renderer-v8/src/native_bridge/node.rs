use crate::web_api_interfaces;
use crate::{
    context_bootstrap,
    dom::native::{DocumentType, Node, NodeType},
    webidl,
};
use anyhow::{Context, bail};
use moli_webapi_declare::WebApiFunctionTemplate;

use super::super::{
    document_runtime::DomHandle,
    util::{
        call_global_bridge_method, context_host_ptr_from_global_bridge, get_private_value,
        throw_type_error, v8_string, v8str,
    },
};
use super::{
    CollectionKind, JsContextHost, LiveCollectionQueryKind, callback_arg_string,
    runtime_ptr_from_object, set_wrapped_handle_or_null, set_wrapped_handle_or_null_for_receiver,
    throw_dom_exception, wrapped_handle_value_for_receiver,
};

mod arguments;
mod bridge_callbacks;
mod character_data;
mod errors;
mod foreign;
mod metadata;
mod mutation;
mod tree;

pub(super) use self::arguments::*;
pub(super) use self::bridge_callbacks::*;
pub(crate) use self::character_data::install_character_data_template_bindings;
pub(super) use self::character_data::*;
pub(crate) use self::errors::throw_hierarchy_error;
pub(super) use self::errors::*;
pub(crate) use self::foreign::node_or_foreign_arg_handle_allow_detached;
pub(super) use self::foreign::*;
use self::metadata::*;
pub(crate) use self::mutation::validate_pre_insert_handles;
pub(super) use self::mutation::*;
pub(super) use self::tree::*;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Node, enumerable)]
struct NodePrototypeDeclaration {
    #[webapi(accessor_property = "nodeType", getter = node_node_type_getter_function)]
    node_type: (),
    #[webapi(accessor_property = "nodeName", getter = node_node_name_getter_function)]
    node_name: (),
    #[webapi(accessor_property = "baseURI", getter = node_base_uri_getter_function)]
    base_uri: (),
    #[webapi(accessor_property = "isConnected", getter = node_is_connected_getter_function)]
    is_connected: (),
    #[webapi(
        accessor_property = "ownerDocument",
        getter = node_owner_document_getter_function
    )]
    owner_document: (),
    #[webapi(accessor_property, getter = node_parent_node_getter_function)]
    parent_node: (),
    #[webapi(accessor_property, getter = node_parent_element_getter_function)]
    parent_element: (),
    #[webapi(accessor_property, getter = node_child_nodes_getter_function)]
    child_nodes: (),
    #[webapi(accessor_property, getter = node_first_child_getter_function)]
    first_child: (),
    #[webapi(accessor_property, getter = node_last_child_getter_function)]
    last_child: (),
    #[webapi(accessor_property, getter = node_previous_sibling_getter_function)]
    previous_sibling: (),
    #[webapi(accessor_property, getter = node_next_sibling_getter_function)]
    next_sibling: (),
    #[webapi(
        accessor_property = "nodeValue",
        getter = node_node_value_getter_function,
        setter = node_node_value_setter_function
    )]
    node_value: (),
    #[webapi(
        accessor_property,
        getter = node_text_content_getter_function,
        setter = node_text_content_setter_function
    )]
    text_content: (),
    #[webapi(constant = "ELEMENT_NODE", value = 1u32, dont_delete)]
    _element_node: (),
    #[webapi(constant = "ATTRIBUTE_NODE", value = 2u32, dont_delete)]
    _attribute_node: (),
    #[webapi(constant = "TEXT_NODE", value = 3u32, dont_delete)]
    _text_node: (),
    #[webapi(constant = "CDATA_SECTION_NODE", value = 4u32, dont_delete)]
    _cdata_section_node: (),
    #[webapi(constant = "ENTITY_REFERENCE_NODE", value = 5u32, dont_delete)]
    _entity_reference_node: (),
    #[webapi(constant = "ENTITY_NODE", value = 6u32, dont_delete)]
    _entity_node: (),
    #[webapi(constant = "PROCESSING_INSTRUCTION_NODE", value = 7u32, dont_delete)]
    _processing_instruction_node: (),
    #[webapi(constant = "COMMENT_NODE", value = 8u32, dont_delete)]
    _comment_node: (),
    #[webapi(constant = "DOCUMENT_NODE", value = 9u32, dont_delete)]
    _document_node: (),
    #[webapi(constant = "DOCUMENT_TYPE_NODE", value = 10u32, dont_delete)]
    _document_type_node: (),
    #[webapi(constant = "DOCUMENT_FRAGMENT_NODE", value = 11u32, dont_delete)]
    _document_fragment_node: (),
    #[webapi(constant = "NOTATION_NODE", value = 12u32, dont_delete)]
    _notation_node: (),
    #[webapi(constant = "DOCUMENT_POSITION_DISCONNECTED", value = 0x01u32, dont_delete)]
    _document_position_disconnected: (),
    #[webapi(constant = "DOCUMENT_POSITION_PRECEDING", value = 0x02u32, dont_delete)]
    _document_position_preceding: (),
    #[webapi(constant = "DOCUMENT_POSITION_FOLLOWING", value = 0x04u32, dont_delete)]
    _document_position_following: (),
    #[webapi(constant = "DOCUMENT_POSITION_CONTAINS", value = 0x08u32, dont_delete)]
    _document_position_contains: (),
    #[webapi(constant = "DOCUMENT_POSITION_CONTAINED_BY", value = 0x10u32, dont_delete)]
    _document_position_contained_by: (),
    #[webapi(constant = "DOCUMENT_POSITION_IMPLEMENTATION_SPECIFIC", value = 0x20u32, dont_delete)]
    _document_position_implementation_specific: (),
    #[webapi(method, length = 1, callback = node_append_child_prototype_callback)]
    append_child: (),
    #[webapi(method, length = 0, callback = node_clone_node_callback)]
    clone_node: (),
    #[webapi(method, length = 1, callback = node_compare_document_position_callback, receiver = web_api_interfaces::Node::is_instance)]
    compare_document_position: (),
    #[webapi(method, length = 1, callback = node_contains_callback, receiver = web_api_interfaces::Node::is_instance)]
    contains: (),
    #[webapi(method, length = 0, callback = node_get_root_node_callback)]
    get_root_node: (),
    #[webapi(method, length = 0, callback = node_has_child_nodes_callback)]
    has_child_nodes: (),
    #[webapi(method, length = 2, callback = node_insert_before_prototype_callback)]
    insert_before: (),
    #[webapi(method, length = 1, callback = node_is_default_namespace_callback)]
    is_default_namespace: (),
    #[webapi(method, length = 1, callback = node_is_equal_node_callback, receiver = web_api_interfaces::Node::is_instance)]
    is_equal_node: (),
    #[webapi(method, length = 1, callback = node_is_same_node_callback, receiver = web_api_interfaces::Node::is_instance)]
    is_same_node: (),
    #[webapi(method = "lookupNamespaceURI", length = 1, callback = node_lookup_namespace_uri_callback)]
    lookup_namespace_uri: (),
    #[webapi(method, length = 1, callback = node_lookup_prefix_callback)]
    lookup_prefix: (),
    #[webapi(method, length = 0, callback = node_normalize_callback)]
    normalize: (),
    #[webapi(method, length = 1, callback = node_remove_child_prototype_callback, receiver = web_api_interfaces::Node::is_instance)]
    remove_child: (),
    #[webapi(method, length = 2, callback = node_replace_child_prototype_callback)]
    replace_child: (),
}

macro_rules! declare_parent_node_prototype {
    ($declaration:ident, $($binding:tt)*) => {
        #[derive(WebApiFunctionTemplate)]
        #[webapi($($binding)*)]
        struct $declaration {
            #[webapi(accessor_property, getter = parent_node_children_getter_function)]
            children: (),
            #[webapi(accessor_property, getter = parent_node_first_element_child_getter_function)]
            first_element_child: (),
            #[webapi(accessor_property, getter = parent_node_last_element_child_getter_function)]
            last_element_child: (),
            #[webapi(accessor_property, getter = parent_node_child_element_count_getter_function)]
            child_element_count: (),
            #[webapi(method, length = 0, callback = node_prepend_callback)]
            prepend: (),
            #[webapi(method, length = 0, callback = node_append_callback)]
            append: (),
            #[webapi(method, length = 0, callback = node_replace_children_callback)]
            replace_children: (),
            #[webapi(method = "moveBefore", length = 2, callback = node_move_before_callback)]
            move_before: (),
            #[webapi(method, length = 1, enumerable, callback = super::element::node_query_selector_callback)]
            query_selector: (),
            #[webapi(method, length = 1, enumerable, callback = super::element::node_query_selector_all_callback)]
            query_selector_all: (),
        }
    };
}

declare_parent_node_prototype!(
    ParentNodePrototypeDeclaration,
    name = "ParentNode",
    enumerable
);
#[derive(WebApiFunctionTemplate)]
#[webapi(name = "ChildNode", enumerable)]
struct ChildNodePrototypeDeclaration {
    #[webapi(method, length = 0, callback = node_before_callback)]
    before: (),
    #[webapi(method, length = 0, callback = node_after_callback)]
    after: (),
    #[webapi(method, length = 0, callback = node_replace_with_callback)]
    replace_with: (),
    #[webapi(method, length = 0, callback = node_remove_callback)]
    remove: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(name = "NonDocumentTypeChildNode", enumerable)]
struct NonDocumentTypeChildNodePrototypeDeclaration {
    #[webapi(accessor_property, getter = non_document_type_child_node_previous_element_sibling_getter_function)]
    previous_element_sibling: (),
    #[webapi(accessor_property, getter = non_document_type_child_node_next_element_sibling_getter_function)]
    next_element_sibling: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DocumentType, enumerable)]
struct DocumentTypePrototypeDeclaration {
    #[webapi(accessor_property, getter = document_type_name_getter_function)]
    name: (),
    #[webapi(accessor_property = "publicId", getter = document_type_public_id_getter_function)]
    public_id: (),
    #[webapi(accessor_property = "systemId", getter = document_type_system_id_getter_function)]
    system_id: (),
    #[webapi(method, length = 0, callback = node_after_callback)]
    after: (),
    #[webapi(method, length = 0, callback = node_before_callback)]
    before: (),
    #[webapi(method, length = 0, callback = node_remove_callback)]
    remove: (),
    #[webapi(method, length = 0, callback = node_replace_with_callback)]
    replace_with: (),
}

fn set_document_type_string_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: Option<String>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(value) = value else {
        rv.set_undefined();
        return;
    };
    let Some(value) = v8_string(scope, &value) else {
        rv.set_null();
        return;
    };
    rv.set(value.into());
}

fn detached_bridge_value_for_this<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    method: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    get_private_value(scope, receiver, super::document::DETACHED_STATE_SLOT)?;
    call_global_bridge_method(scope, method, &[receiver.into()])
}

pub(super) fn receiver_has_detached_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    get_private_value(scope, receiver, super::document::DETACHED_STATE_SLOT).is_some()
}

/// 抛出 DOM getter 的非法 receiver 异常。
///
/// 参数：`scope` 是当前 V8 作用域；`interface` 与 `member` 仅用于调用方定位。
/// 返回值：无。
/// 异常：统一抛出 `TypeError("Illegal invocation")`，与浏览器的 Web IDL receiver 检查一致。
/// 注意事项：不要把 Rust 内部的接口名或 getter 名拼进用户可见异常文本。
pub(super) fn throw_incompatible_getter_receiver(
    scope: &mut v8::PinScope<'_, '_>,
    _interface: &str,
    _member: &str,
) {
    webidl::throw_type_error(scope, "Illegal invocation");
}

/// 抛出 DOM setter 的非法 receiver 异常。
///
/// 参数：`scope` 是当前 V8 作用域；`interface` 与 `member` 仅用于调用方定位。
/// 返回值：无。
/// 异常：统一抛出 `TypeError("Illegal invocation")`。
/// 注意事项：setter 失败时不得静默吞掉 receiver 错误。
pub(super) fn throw_incompatible_setter_receiver(
    scope: &mut v8::PinScope<'_, '_>,
    _interface: &str,
    _member: &str,
) {
    webidl::throw_type_error(scope, "Illegal invocation");
}

/// 抛出 DOM method 的非法 receiver 异常。
///
/// 参数：`scope` 是当前 V8 作用域；`interface` 与 `method` 仅用于调用方定位。
/// 返回值：无。
/// 异常：统一抛出 `TypeError("Illegal invocation")`。
/// 注意事项：保持与浏览器对 prototype 直接调用和错误 receiver 调用的可观察结果一致。
pub(super) fn throw_incompatible_method_receiver(
    scope: &mut v8::PinScope<'_, '_>,
    _interface: &str,
    _method: &str,
) {
    webidl::throw_type_error(scope, "Illegal invocation");
}

fn node_type_for_handle(runtime: &JsContextHost, handle: DomHandle) -> Option<NodeType> {
    runtime.dom_host().node(handle).map(Node::node_type)
}

fn is_parent_node_receiver(runtime: &JsContextHost, handle: DomHandle) -> bool {
    node_type_for_handle(runtime, handle).is_some_and(|node_type| {
        matches!(
            node_type,
            NodeType::Document | NodeType::DocumentFragment | NodeType::Element
        )
    })
}

fn is_child_node_receiver(runtime: &JsContextHost, handle: DomHandle) -> bool {
    node_type_for_handle(runtime, handle).is_some_and(|node_type| {
        matches!(
            node_type,
            NodeType::DocumentType
                | NodeType::Element
                | NodeType::Text
                | NodeType::CDataSection
                | NodeType::Comment
                | NodeType::ProcessingInstruction
        )
    })
}

fn is_non_document_type_child_node_receiver(runtime: &JsContextHost, handle: DomHandle) -> bool {
    node_type_for_handle(runtime, handle).is_some_and(|node_type| {
        matches!(
            node_type,
            NodeType::Element
                | NodeType::Text
                | NodeType::CDataSection
                | NodeType::Comment
                | NodeType::ProcessingInstruction
        )
    })
}

pub(super) fn require_parent_node_receiver(
    scope: &mut v8::PinScope<'_, '_>,
    runtime: &JsContextHost,
    handle: DomHandle,
    member: &str,
    is_method: bool,
) -> bool {
    if is_parent_node_receiver(runtime, handle) {
        return true;
    }
    if is_method {
        throw_incompatible_method_receiver(scope, "ParentNode", member);
    } else {
        throw_incompatible_getter_receiver(scope, "ParentNode", member);
    }
    false
}

pub(super) fn require_child_node_receiver(
    scope: &mut v8::PinScope<'_, '_>,
    runtime: &JsContextHost,
    handle: DomHandle,
    member: &str,
) -> bool {
    if is_child_node_receiver(runtime, handle) {
        return true;
    }
    throw_incompatible_method_receiver(scope, "ChildNode", member);
    false
}

pub(super) fn require_non_document_type_child_node_receiver(
    scope: &mut v8::PinScope<'_, '_>,
    runtime: &JsContextHost,
    handle: DomHandle,
    member: &str,
) -> bool {
    if is_non_document_type_child_node_receiver(runtime, handle) {
        return true;
    }
    throw_incompatible_getter_receiver(scope, "NonDocumentTypeChildNode", member);
    false
}

pub(super) fn require_element_getter_receiver(
    scope: &mut v8::PinScope<'_, '_>,
    runtime: &JsContextHost,
    handle: DomHandle,
    member: &str,
) -> bool {
    if node_is_element(runtime, handle) {
        return true;
    }
    throw_incompatible_getter_receiver(scope, "Element", member);
    false
}

pub(super) fn require_element_setter_receiver(
    scope: &mut v8::PinScope<'_, '_>,
    runtime: &JsContextHost,
    handle: DomHandle,
    member: &str,
) -> bool {
    if node_is_element(runtime, handle) {
        return true;
    }
    throw_incompatible_setter_receiver(scope, "Element", member);
    false
}

pub(super) fn require_element_method_receiver(
    scope: &mut v8::PinScope<'_, '_>,
    runtime: &JsContextHost,
    handle: DomHandle,
    method: &str,
) -> bool {
    if node_is_element(runtime, handle) {
        return true;
    }
    throw_incompatible_method_receiver(scope, "Element", method);
    false
}

fn live_document_type_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    value: for<'a> fn(&'a DocumentType) -> &'a str,
) -> std::result::Result<String, ()> {
    let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_args(scope, args) else {
        webidl::throw_type_error(
            scope,
            "Illegal invocation",
        );
        return Err(());
    };
    let Some(value) = (unsafe { &*runtime_ptr })
        .dom_host()
        .node(handle)
        .and_then(Node::as_document_type)
        .map(value)
        .map(str::to_owned)
    else {
        webidl::throw_type_error(
            scope,
            "Illegal invocation",
        );
        return Err(());
    };
    Ok(value)
}

fn document_type_name_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    let value = super::document::detached_doctype_name(scope, args.this())
        .or_else(|| live_document_type_value(scope, &args, DocumentType::name).ok());
    set_document_type_string_value(scope, value, rv);
}

fn document_type_public_id_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    let value = super::document::detached_doctype_public_id(scope, args.this()).or_else(|| {
        live_document_type_value(scope, &args, DocumentType::public_id).ok()
    });
    set_document_type_string_value(scope, value, rv);
}

fn document_type_system_id_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    let value = super::document::detached_doctype_system_id(scope, args.this()).or_else(|| {
        live_document_type_value(scope, &args, DocumentType::system_id).ok()
    });
    set_document_type_string_value(scope, value, rv);
}

fn node_node_type_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = super::document::attr_property_value(scope, args.this(), "nodeType") { rv.set(value); return; }
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        if let Some(value) =
            detached_bridge_value_for_this(scope, args.this(), "__detachedNodeType")
        {
            rv.set(value);
            return;
        }
        throw_incompatible_getter_receiver(scope, "Node", "nodeType");
        rv.set_null();
        return;
    };
    let Some(node) = unsafe { &*runtime_ptr }.dom_host().node(handle) else {
        rv.set_null();
        return;
    };
    rv.set(v8::Integer::new(scope, i32::from(node.node_type() as u8)).into());
}

fn node_node_name_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = super::document::attr_property_value(scope, args.this(), "nodeName") { rv.set(value); return; }
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        if let Some(value) =
            detached_bridge_value_for_this(scope, args.this(), "__detachedNodeName")
        {
            rv.set(value);
            return;
        }
        throw_incompatible_getter_receiver(scope, "Node", "nodeName");
        rv.set_null();
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let Some(node) = runtime.dom_host().node(handle) else {
        rv.set_null();
        return;
    };
    let name = element_name_for_owner_document(runtime, handle).unwrap_or_else(|| node.node_name());
    let Some(value) = v8_string(scope, &name) else {
        rv.set_null();
        return;
    };
    rv.set(value.into());
}

fn node_node_value_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = super::document::attr_property_value(scope, args.this(), "nodeValue") { rv.set(value); return; }
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        if let Some(value) =
            detached_bridge_value_for_this(scope, args.this(), "__detachedNodeValue")
        {
            rv.set(value);
            return;
        }
        throw_incompatible_getter_receiver(scope, "Node", "nodeValue");
        rv.set_null();
        return;
    };
    let Some(node) = unsafe { &*runtime_ptr }.dom_host().node(handle) else {
        rv.set_null();
        return;
    };
    match node.node_value() {
        Some(value) => {
            let value = v8_string(scope, value).unwrap_or_else(|| v8::String::empty(scope));
            rv.set(value.into());
        }
        None => rv.set_null(),
    }
}

fn node_node_value_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let raw_value = args.get(0);
    if super::document::is_attr_node_value(scope, args.this().into()) {
        let value = if raw_value.is_null_or_undefined() { v8::String::empty(scope).into() } else { raw_value };
        super::document::set_attr_value(scope, args.this(), value);
        return;
    }
    let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_args(scope, &args) else {
        if !receiver_has_detached_state(scope, args.this()) {
            throw_incompatible_setter_receiver(scope, "Node", "nodeValue");
            return;
        }
        let node = args.this();
        let _ =
            call_global_bridge_method(scope, "__setDetachedNodeValue", &[node.into(), raw_value]);
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let Some(node) = runtime.dom_host().node(handle) else {
        return;
    };
    // 文档、元素等没有节点值的类型也要先转换参数，转换异常照样抛出。
    let has_value = node.node_value().is_some();
    let value = if raw_value.is_null_or_undefined() {
        String::new()
    } else {
        match webidl::convert::<webidl::DomString>(
            scope,
            raw_value,
            webidl::Context::member("Node", "nodeValue"),
        ) {
            Ok(value) => value.0,
            Err(error) => {
                webidl::throw_error(scope, &error);
                return;
            }
        }
    };
    if !has_value { return; }
    let runtime = unsafe { &mut *runtime_ptr };
    let removed_count = runtime
        .character_data_utf16_units(handle)
        .map(|units| units.len() as u32);
    let inserted_count = value.encode_utf16().count() as u32;
    let _ = runtime.set_text_content(scope, runtime_ptr, handle, &value);
    if let Some(removed_count) = removed_count {
        context_bootstrap::live_ranges_character_data_reset(
            scope,
            handle,
            removed_count,
            inserted_count,
        );
    }
}

fn node_is_connected_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = super::document::attr_property_value(scope, args.this(), "isConnected") { rv.set(value); return; }
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        if let Some(value) =
            detached_bridge_value_for_this(scope, args.this(), "__detachedIsConnected")
        {
            rv.set(value);
            return;
        }
        throw_incompatible_getter_receiver(scope, "Node", "isConnected");
        rv.set_bool(false);
        return;
    };
    let connected = unsafe { &*runtime_ptr }.node_is_connected_for_web_api(handle);
    rv.set(v8::Boolean::new(scope, connected).into());
}

fn node_owner_document_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = super::document::attr_property_value(scope, args.this(), "ownerDocument") { rv.set(value); return; }
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        if let Some(value) =
            detached_bridge_value_for_this(scope, args.this(), "__detachedOwnerDocument")
        {
            rv.set(value);
            return;
        }
        throw_incompatible_getter_receiver(scope, "Node", "ownerDocument");
        rv.set_null();
        return;
    };
    let owner = unsafe { &*runtime_ptr }
        .dom_host()
        .node(handle)
        .and_then(Node::owner_document);
    set_wrapped_handle_or_null_for_receiver(scope, &mut rv, runtime_ptr, args.this(), owner);
}

fn node_base_uri_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = super::document::attr_property_value(scope, args.this(), "baseURI") { rv.set(value); return; }
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        throw_incompatible_getter_receiver(scope, "Node", "baseURI");
        rv.set_undefined();
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let document_handle = if node_is_document(runtime, handle) {
        Some(handle)
    } else {
        runtime
            .dom_host()
            .node(handle)
            .and_then(Node::owner_document)
    };
    let Some(document_handle) = document_handle else {
        rv.set_undefined();
        return;
    };
    if document_handle == handle
        && document_handle != runtime.dom_host().document_handle()
        && let Some(base) = get_private_value(scope, args.this(), crate::native_bridge::context_host::LIGHTWEIGHT_POPUP_DOCUMENT_BASE_SLOT)
    {
        rv.set(base);
        return;
    }
    let url = if document_handle == runtime.dom_host().document_handle() {
        runtime
            .dom_host()
            .document_base_url()
            .unwrap_or_else(|| runtime.host_document().url().clone())
    } else if let Some(child_handle) =
        runtime.child_browsing_context_host_for_document_handle(document_handle)
        && let Some(base_url) = runtime.child_browsing_context_base_url(child_handle)
    {
        base_url
    } else {
        runtime
            .dom_host()
            .node(document_handle)
            .and_then(Node::as_document)
            .map(|document| document.base_url().clone())
            .unwrap_or_else(|| runtime.host_document().url().clone())
    };
    let Some(value) = v8_string(scope, url.as_str()) else {
        rv.set_null();
        return;
    };
    rv.set(value.into());
}

/// 节点在树中的一个相邻关系。
#[derive(Clone, Copy)]
pub(crate) enum NodeTreeRelation {
    ParentNode,
    ParentElement,
    FirstChild,
    LastChild,
    PreviousSibling,
    NextSibling,
}

fn node_tree_relation_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    relation: NodeTreeRelation,
) {
    match node_tree_relation_value(scope, args.this(), relation) {
        Some(value) => rv.set(value),
        None => {
            throw_incompatible_getter_receiver(scope, "Node", "");
            rv.set_null();
        }
    }
}

/// 相邻节点的包装对象，没有时为 null；`receiver` 不是节点时返回 `None`。
fn node_tree_relation_value<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>, relation: NodeTreeRelation) -> Option<v8::Local<'s, v8::Value>> {
    let (property, detached_slot) = match relation {
        NodeTreeRelation::ParentNode => ("parentNode", "__detachedParentNode"),
        NodeTreeRelation::ParentElement => ("parentElement", "__detachedParentElement"),
        NodeTreeRelation::FirstChild => ("firstChild", "__detachedFirstChild"),
        NodeTreeRelation::LastChild => ("lastChild", "__detachedLastChild"),
        NodeTreeRelation::PreviousSibling => ("previousSibling", "__detachedPreviousSibling"),
        NodeTreeRelation::NextSibling => ("nextSibling", "__detachedNextSibling"),
    };
    if let Some(value) = super::document::attr_property_value(scope, receiver, property) { return Some(value); }
    let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object_or_detached(scope, receiver) else {
        return detached_bridge_value_for_this(scope, receiver, detached_slot);
    };
    let runtime = unsafe { &*runtime_ptr };
    let related = runtime
        .dom_host()
        .node(handle)
        .and_then(|node| match relation {
            NodeTreeRelation::ParentNode => node.parent_node(),
            NodeTreeRelation::ParentElement => node
                .parent_node()
                .filter(|parent| node_is_element(runtime, *parent)),
            NodeTreeRelation::FirstChild => node.first_child(),
            NodeTreeRelation::LastChild => node.last_child(),
            NodeTreeRelation::PreviousSibling => node.prev_sibling(),
            NodeTreeRelation::NextSibling => node.next_sibling(),
        });
    Some(related.and_then(|related| wrapped_handle_value_for_receiver(scope, runtime_ptr, receiver, related)).unwrap_or_else(|| v8::null(scope).into()))
}

/// 引擎内部取相邻节点；与原型访问器同源，但不经过网页可改写的属性。
pub(crate) fn related_node<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, relation: NodeTreeRelation) -> Option<v8::Local<'s, v8::Object>> {
    v8::Local::<v8::Object>::try_from(node_tree_relation_value(scope, node, relation)?).ok()
}

/// 影子根的宿主元素；`node` 不是影子根时返回 `None`。
pub(crate) fn shadow_host_object<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    let (runtime_ptr, handle) = node_runtime_and_handle_from_object_or_detached(scope, node).ok()?;
    let host = unsafe { &*runtime_ptr }.dom_host().shadow_root_host(handle)?;
    v8::Local::<v8::Object>::try_from(wrapped_handle_value_for_receiver(scope, runtime_ptr, node, host)?).ok()
}

/// `nodeType` 的数值；`receiver` 不是节点时返回 `None`。
pub(crate) fn node_type_number<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>) -> Option<u32> {
    if let Some(value) = super::document::attr_property_value(scope, receiver, "nodeType") { return value.uint32_value(scope); }
    if let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object_or_detached(scope, receiver) {
        return unsafe { &*runtime_ptr }.dom_host().node(handle).map(|node| u32::from(node.node_type() as u8));
    }
    detached_bridge_value_for_this(scope, receiver, "__detachedNodeType")?.uint32_value(scope)
}

/// 节点所属的文档；文档节点自身没有所属文档，返回 `None`。
pub(crate) fn node_owner_document<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    let value = if let Some(value) = super::document::attr_property_value(scope, receiver, "ownerDocument") {
        value
    } else if let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object_or_detached(scope, receiver) {
        let owner = unsafe { &*runtime_ptr }.dom_host().node(handle).and_then(Node::owner_document)?;
        wrapped_handle_value_for_receiver(scope, runtime_ptr, receiver, owner)?
    } else {
        detached_bridge_value_for_this(scope, receiver, "__detachedOwnerDocument")?
    };
    v8::Local::<v8::Object>::try_from(value).ok()
}

/// 字符数据节点的正文；其他节点返回 `None`。
pub(crate) fn character_data_text<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>) -> Option<String> {
    let (runtime_ptr, handle) = node_runtime_and_handle_from_object_or_detached(scope, node).ok()?;
    let node = unsafe { &*runtime_ptr }.dom_host().node(handle)?;
    matches!(node.node_type() as u8, 3 | 4 | 7 | 8).then(|| node.node_value().unwrap_or_default().to_owned())
}

/// 元素的内容属性值；没有该属性或 `node` 不是元素时返回 `None`。
pub(crate) fn node_attribute_text<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, name: &str) -> Option<String> {
    let (runtime_ptr, handle) = node_runtime_and_handle_from_object_or_detached(scope, node).ok()?;
    // SAFETY: 句柄刚由同一宿主解析，本次调用期间有效。
    unsafe { &*runtime_ptr }.dom_host().get_attribute(handle, name)
}

/// `nodeName` 的文本；`node` 不是节点时返回空串。
pub(crate) fn node_name_text<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>) -> String {
    let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object_or_detached(scope, node) else {
        return super::document::attr_property_value(scope, node, "nodeName").map(|name| name.to_rust_string_lossy(scope)).unwrap_or_default();
    };
    let runtime = unsafe { &*runtime_ptr };
    element_name_for_owner_document(runtime, handle).or_else(|| runtime.dom_host().node(handle).map(|node| node.node_name())).unwrap_or_default()
}

fn node_parent_node_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    node_tree_relation_getter(scope, args, rv, NodeTreeRelation::ParentNode);
}

fn node_parent_element_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    node_tree_relation_getter(scope, args, rv, NodeTreeRelation::ParentElement);
}

fn node_child_nodes_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = super::document::attr_property_value(scope, args.this(), "childNodes") { rv.set(value); return; }
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        if let Some(value) =
            detached_bridge_value_for_this(scope, args.this(), "__detachedChildNodes")
        {
            rv.set(value);
            return;
        }
        throw_incompatible_getter_receiver(scope, "Node", "childNodes");
        rv.set_null();
        return;
    };
    let Some(context) = args.this().get_creation_context(scope) else {
        rv.set_null();
        return;
    };
    let scope = &mut v8::ContextScope::new(scope, context);
    let collection = super::collections::build_live_collection_for_node(
        scope,
        runtime_ptr,
        handle,
        CollectionKind::NodeList,
        LiveCollectionQueryKind::ChildNodes,
        None,
        false,
    );
    rv.set(collection.into());
}

fn node_first_child_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    node_tree_relation_getter(scope, args, rv, NodeTreeRelation::FirstChild);
}

fn node_last_child_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    node_tree_relation_getter(scope, args, rv, NodeTreeRelation::LastChild);
}

fn node_previous_sibling_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    node_tree_relation_getter(scope, args, rv, NodeTreeRelation::PreviousSibling);
}

fn node_next_sibling_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    node_tree_relation_getter(scope, args, rv, NodeTreeRelation::NextSibling);
}

pub(in crate::native_bridge) fn node_text_content_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = super::document::attr_property_value(scope, args.this(), "textContent") { rv.set(value); return; }
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        if let Some(value) =
            detached_bridge_value_for_this(scope, args.this(), "__detachedTextContent")
        {
            rv.set(value);
            return;
        }
        throw_incompatible_getter_receiver(scope, "Node", "textContent");
        rv.set_null();
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let Some(node) = runtime.dom_host().node(handle) else {
        rv.set_null();
        return;
    };
    if node.is_document() || node.as_document_type().is_some() {
        rv.set_null();
        return;
    }
    let Some(value) = runtime
        .dom_host()
        .node(handle)
        .map(|node| node.text_content(runtime.dom_host().dom()))
    else {
        rv.set_null();
        return;
    };
    let Some(value) = v8_string(scope, &value) else {
        rv.set_null();
        return;
    };
    rv.set(value.into());
}

fn node_text_content_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let raw_value = args.get(0);
    if super::document::is_attr_node_value(scope, args.this().into()) {
        let value = if raw_value.is_null_or_undefined() { v8::String::empty(scope).into() } else { raw_value };
        super::document::set_attr_value(scope, args.this(), value);
        return;
    }
    let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_args(scope, &args) else {
        if !receiver_has_detached_state(scope, args.this()) {
            throw_incompatible_setter_receiver(scope, "Node", "textContent");
            return;
        }
        super::document::set_detached_node_text_content(scope, args.this(), raw_value);
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let Some(node) = runtime.dom_host().node(handle) else {
        return;
    };
    let has_content = !node.is_document() && node.as_document_type().is_none();
    let value = if raw_value.is_null_or_undefined() {
        String::new()
    } else {
        let Some(value) = raw_value.to_string(scope) else {
            return;
        };
        value.to_rust_string_lossy(scope)
    };
    if !has_content { return; }
    let removed_count = runtime
        .character_data_utf16_units(handle)
        .map(|units| units.len() as u32);
    let inserted_count = value.encode_utf16().count() as u32;
    let _ = set_text_content_in_reaction_scope(scope, runtime_ptr, handle, &value);
    if let Some(removed_count) = removed_count {
        context_bootstrap::live_ranges_character_data_reset(
            scope,
            handle,
            removed_count,
            inserted_count,
        );
    }
}

pub(super) fn element_name_for_owner_document(
    runtime: &JsContextHost,
    handle: DomHandle,
) -> Option<String> {
    let dom_host = runtime.dom_host();
    let node = dom_host.node(handle)?;
    let element = node.as_element()?;
    let owner_document = node.owner_document()?;
    let owner_is_html = dom_host
        .node(owner_document)
        .and_then(Node::as_document)
        .is_some_and(|document| document.is_html_document());
    (!owner_is_html).then(|| element.qualified_name())
}

pub(in crate::native_bridge) fn parent_node_children_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        if let Some(value) =
            detached_bridge_value_for_this(scope, args.this(), "__detachedChildren")
        {
            rv.set(value);
            return;
        }
        throw_incompatible_getter_receiver(scope, "ParentNode", "children");
        rv.set_null();
        return;
    };
    if !require_parent_node_receiver(scope, unsafe { &*runtime_ptr }, handle, "children", false) {
        rv.set_null();
        return;
    }
    let Some(context) = args.this().get_creation_context(scope) else {
        rv.set_null();
        return;
    };
    let scope = &mut v8::ContextScope::new(scope, context);
    let collection = super::collections::build_live_collection_for_node(
        scope,
        runtime_ptr,
        handle,
        CollectionKind::HtmlCollection,
        LiveCollectionQueryKind::Children,
        None,
        false,
    );
    rv.set(collection.into());
}

pub(in crate::native_bridge) fn parent_node_first_element_child_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        if let Some(value) =
            detached_bridge_value_for_this(scope, args.this(), "__detachedFirstElementChild")
        {
            rv.set(value);
            return;
        }
        throw_incompatible_getter_receiver(scope, "ParentNode", "firstElementChild");
        rv.set_null();
        return;
    };
    if !require_parent_node_receiver(
        scope,
        unsafe { &*runtime_ptr },
        handle,
        "firstElementChild",
        false,
    ) {
        rv.set_null();
        return;
    }
    let child = unsafe { &*runtime_ptr }
        .dom_host()
        .node(handle)
        .and_then(|node| node.first_element_child(unsafe { &*runtime_ptr }.dom_host().dom()));
    set_wrapped_handle_or_null_for_receiver(scope, &mut rv, runtime_ptr, args.this(), child);
}

pub(in crate::native_bridge) fn parent_node_last_element_child_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        if let Some(value) =
            detached_bridge_value_for_this(scope, args.this(), "__detachedLastElementChild")
        {
            rv.set(value);
            return;
        }
        throw_incompatible_getter_receiver(scope, "ParentNode", "lastElementChild");
        rv.set_null();
        return;
    };
    if !require_parent_node_receiver(
        scope,
        unsafe { &*runtime_ptr },
        handle,
        "lastElementChild",
        false,
    ) {
        rv.set_null();
        return;
    }
    let child = unsafe { &*runtime_ptr }
        .dom_host()
        .node(handle)
        .and_then(|node| node.last_element_child(unsafe { &*runtime_ptr }.dom_host().dom()));
    set_wrapped_handle_or_null_for_receiver(scope, &mut rv, runtime_ptr, args.this(), child);
}

pub(in crate::native_bridge) fn parent_node_child_element_count_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        if let Some(value) =
            detached_bridge_value_for_this(scope, args.this(), "__detachedChildElementCount")
        {
            rv.set(value);
            return;
        }
        throw_incompatible_getter_receiver(scope, "ParentNode", "childElementCount");
        rv.set(v8::Integer::new(scope, 0).into());
        return;
    };
    if !require_parent_node_receiver(
        scope,
        unsafe { &*runtime_ptr },
        handle,
        "childElementCount",
        false,
    ) {
        rv.set(v8::Integer::new(scope, 0).into());
        return;
    }
    let count = unsafe { &*runtime_ptr }
        .dom_host()
        .node(handle)
        .map(|node| node.child_element_count(unsafe { &*runtime_ptr }.dom_host().dom()))
        .unwrap_or(0);
    rv.set(v8::Integer::new(scope, count as i32).into());
}

pub(in crate::native_bridge) fn non_document_type_child_node_previous_element_sibling_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        if let Some(value) =
            detached_bridge_value_for_this(scope, args.this(), "__detachedPreviousElementSibling")
        {
            rv.set(value);
            return;
        }
        throw_incompatible_getter_receiver(
            scope,
            "NonDocumentTypeChildNode",
            "previousElementSibling",
        );
        rv.set_null();
        return;
    };
    if !require_non_document_type_child_node_receiver(
        scope,
        unsafe { &*runtime_ptr },
        handle,
        "previousElementSibling",
    ) {
        rv.set_null();
        return;
    }
    let sibling = unsafe { &*runtime_ptr }
        .dom_host()
        .node(handle)
        .and_then(|node| node.previous_element_sibling(unsafe { &*runtime_ptr }.dom_host().dom()));
    set_wrapped_handle_or_null_for_receiver(scope, &mut rv, runtime_ptr, args.this(), sibling);
}

pub(in crate::native_bridge) fn non_document_type_child_node_next_element_sibling_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        if let Some(value) =
            detached_bridge_value_for_this(scope, args.this(), "__detachedNextElementSibling")
        {
            rv.set(value);
            return;
        }
        throw_incompatible_getter_receiver(scope, "NonDocumentTypeChildNode", "nextElementSibling");
        rv.set_null();
        return;
    };
    if !require_non_document_type_child_node_receiver(
        scope,
        unsafe { &*runtime_ptr },
        handle,
        "nextElementSibling",
    ) {
        rv.set_null();
        return;
    }
    let sibling = unsafe { &*runtime_ptr }
        .dom_host()
        .node(handle)
        .and_then(|node| node.next_element_sibling(unsafe { &*runtime_ptr }.dom_host().dom()));
    set_wrapped_handle_or_null_for_receiver(scope, &mut rv, runtime_ptr, args.this(), sibling);
}

/// 要求位置参数 `index` 是 `Node`，否则抛 TypeError 并返回 `false`；`nullable` 为真时放行 null 与 undefined。
pub(in crate::native_bridge) fn require_node_argument<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, index: i32, nullable: bool) -> bool {
    let value = args.get(index);
    let valid = nullable && value.is_null_or_undefined() || v8::Local::<v8::Object>::try_from(value).is_ok_and(|node| node_type_number(scope, node).is_some());
    if !valid { throw_type_error(scope, &format!("parameter {} is not of type 'Node'.", index + 1)); }
    valid
}

fn node_append_child_prototype_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    if node_runtime_and_handle_from_args(scope, &args).is_ok() {
        node_append_child_callback(scope, args, rv);
    } else if receiver_has_detached_state(scope, args.this()) {
        if !require_argument_count(scope, &args, "Node", "appendChild", 1) || !require_node_argument(scope, &args, 0, false) { return; }
        super::document::detached_append_child_method_callback(scope, args, rv);
    } else if super::document::is_attr_node_value(scope, args.this().into()) {
        reject_attr_parent_mutation(scope, &args, "appendChild");
    } else {
        throw_incompatible_method_receiver(scope, "Node", "appendChild");
    }
}

/// `Attr` 也是 `Node`，但不能有子节点：先按 WebIDL 检查实参，再抛与 Chrome 相同的层级错误。
///
/// `member` 为被调用的方法名；`removeChild` 抛 `NotFoundError`，其余抛 `HierarchyRequestError`。
fn reject_attr_parent_mutation<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, member: &'static str) {
    let required = if matches!(member, "appendChild" | "removeChild") { 1 } else { 2 };
    if !require_argument_count(scope, args, "Node", member, required) { return; }
    if !v8::Local::<v8::Object>::try_from(args.get(0)).is_ok_and(|node| web_api_interfaces::Node::is_instance(scope, node)) {
        throw_type_error(scope, "parameter 1 is not of type 'Node'.");
        return;
    }
    let (name, code) = if member == "removeChild" { ("NotFoundError", 8) } else { ("HierarchyRequestError", 3) };
    throw_dom_exception(scope, name, code, "This node type does not support this method.");
}

fn node_insert_before_prototype_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    if node_runtime_and_handle_from_args(scope, &args).is_ok() {
        node_insert_before_callback(scope, args, rv);
    } else if receiver_has_detached_state(scope, args.this()) {
        if !require_argument_count(scope, &args, "Node", "insertBefore", 2) || !require_node_argument(scope, &args, 0, false) || !require_node_argument(scope, &args, 1, true) { return; }
        super::document::detached_insert_before_method_callback(scope, args, rv);
    } else if super::document::is_attr_node_value(scope, args.this().into()) {
        reject_attr_parent_mutation(scope, &args, "insertBefore");
    } else {
        throw_incompatible_method_receiver(scope, "Node", "insertBefore");
    }
}

fn node_remove_child_prototype_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    if node_runtime_and_handle_from_args(scope, &args).is_ok() {
        node_remove_child_callback(scope, args, rv);
    } else if receiver_has_detached_state(scope, args.this()) {
        super::document::detached_remove_child_method_callback(scope, args, rv);
    } else if super::document::is_attr_node_value(scope, args.this().into()) {
        reject_attr_parent_mutation(scope, &args, "removeChild");
    } else {
        throw_incompatible_method_receiver(scope, "Node", "removeChild");
    }
}

fn node_replace_child_prototype_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    if node_runtime_and_handle_from_args(scope, &args).is_ok() {
        node_replace_child_callback(scope, args, rv);
    } else if receiver_has_detached_state(scope, args.this()) {
        if !require_argument_count(scope, &args, "Node", "replaceChild", 2) || !require_node_argument(scope, &args, 0, false) || !require_node_argument(scope, &args, 1, false) { return; }
        super::document::detached_replace_child_method_callback(scope, args, rv);
    } else if super::document::is_attr_node_value(scope, args.this().into()) {
        reject_attr_parent_mutation(scope, &args, "replaceChild");
    } else {
        throw_incompatible_method_receiver(scope, "Node", "replaceChild");
    }
}

/// 按源码声明顺序安装 Node 与相关 mixin，避免 Realm 初始化后再重排。
///
/// 参数：`scope` 为当前 V8 作用域，`template` 为待实例化接口模板，`interface_name` 为接口名。
/// 返回：无；Node 同一份声明安装构造器常量及原型，DocumentType 合并自己的 ChildNode 成员。
/// 错误：沿用 derive 的模板绑定错误处理，不吞掉 V8 异常。
/// 注意：Element/CharacterData 仍使用原 mixin 路径；不得重复安装 DocumentType 的 ChildNode 成员。
pub(crate) fn install_node_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    let prototype = template.prototype_template(scope);
    if interface_name == "Node" {
        NodePrototypeDeclaration::initialize_template(scope, template);
        NodePrototypeDeclaration::initialize_prototype_template(scope, prototype);
    }
    if matches!(interface_name, "DocumentFragment" | "Element") {
        ParentNodePrototypeDeclaration::initialize_prototype_template(scope, prototype);
    }
    if matches!(interface_name, "Element" | "CharacterData") {
        ChildNodePrototypeDeclaration::initialize_prototype_template(scope, prototype);
    }
    if matches!(interface_name, "Element" | "CharacterData") {
        NonDocumentTypeChildNodePrototypeDeclaration::initialize_prototype_template(
            scope, prototype,
        );
    }
    if interface_name == "DocumentType" {
        DocumentTypePrototypeDeclaration::initialize_prototype_template(scope, prototype);
    }
}

pub(crate) fn node_runtime_and_handle_from_object(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
) -> anyhow::Result<(*mut JsContextHost, DomHandle)> {
    let (runtime_ptr, handle) = super::bridge_handle_from_object(scope, object)
        .context("failed to resolve Node wrapper")?;
    match handle {
        super::BridgeHandle::Node(handle) => Ok((runtime_ptr, handle)),
        super::BridgeHandle::Window
        | super::BridgeHandle::ClassList(_, _)
        | super::BridgeHandle::Dataset(_)
        | super::BridgeHandle::Style(_)
        | super::BridgeHandle::ComputedStyle(_, _) => {
            bail!("wrapper did not contain a Node identity")
        }
    }
}

pub(crate) fn object_is_node_wrapper_or_detached<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> bool {
    node_runtime_and_handle_from_object(scope, object).is_ok()
        || receiver_has_detached_state(scope, object)
}

pub(crate) fn node_runtime_and_handle_from_object_or_detached<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> anyhow::Result<(*mut JsContextHost, DomHandle)> {
    if let Ok(node) = node_runtime_and_handle_from_object(scope, object) {
        return Ok(node);
    }
    let runtime_ptr = context_host_ptr_from_global_bridge(scope)
        .context("current context has no JsContextHost")?;
    let handle = super::document::detached_native_handle_for_runtime(scope, runtime_ptr, object)
        .context("object is neither a Node wrapper nor a detached node")?;
    Ok((runtime_ptr, handle))
}

/// Resolve a DOM interface argument using native identity, without consulting
/// author properties. Only registered native proxies can expose a backing node.
pub(crate) fn branded_node_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    interface: moli_webapi_declare::WebApiInterfaceDescriptor,
) -> Option<DomHandle> {
    let object = v8::Local::<v8::Object>::try_from(value).ok()?;
    if !interface.is_instance(scope, object) {
        return None;
    }
    let target = moli_webapi_declare::web_api_object_target(scope, object)?;
    node_runtime_and_handle_from_object_or_detached(scope, target)
        .ok()
        .map(|(_, handle)| handle)
}

pub(crate) fn current_or_live_delegate_node_arg_handle(
    scope: &mut v8::PinScope<'_, '_>,
    runtime_ptr: *mut JsContextHost,
    value: v8::Local<'_, v8::Value>,
) -> Option<DomHandle> {
    let object = v8::Local::<v8::Object>::try_from(value).ok()?;
    node_or_existing_detached_arg_handle(scope, runtime_ptr, value).or_else(|| {
        let object = v8::Global::new(scope, object);
        let object = v8::Local::new(scope, object);
        live_delegate_arg_handle(scope, runtime_ptr, object)
    })
}

pub(super) fn node_runtime_and_handle_from_args(
    scope: &mut v8::PinScope<'_, '_>,
    args: &v8::FunctionCallbackArguments<'_>,
) -> anyhow::Result<(*mut JsContextHost, DomHandle)> {
    node_runtime_and_handle_from_object(scope, args.this())
}

pub(super) fn node_runtime_and_handle_from_args_or_detached(
    scope: &mut v8::PinScope<'_, '_>,
    args: &v8::FunctionCallbackArguments<'_>,
) -> anyhow::Result<(*mut JsContextHost, DomHandle)> {
    let this = v8::Global::new(scope, args.this());
    let this = v8::Local::new(scope, this);
    node_runtime_and_handle_from_object_or_detached(scope, this)
}

pub(super) fn node_owner_document_relevant_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    handle: DomHandle,
) -> Option<v8::Local<'s, v8::Context>> {
    let document_handle = unsafe { &*runtime_ptr }
        .dom_host()
        .owner_document_handle(handle)?;
    if let Some(child_handle) =
        unsafe { &*runtime_ptr }.child_browsing_context_host_for_document_handle(document_handle)
        && let Some(context) =
            unsafe { &*runtime_ptr }.child_browsing_context_relevant_context(scope, child_handle)
    {
        return Some(context);
    }
    let document = unsafe { &mut *runtime_ptr }
        .native_bridge_mut()
        .wrap_handle(scope, runtime_ptr, document_handle)?;
    document.get_creation_context(scope)
}

pub(crate) fn node_relevant_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Context>> {
    // Wrappers are created in their owning realm. In particular an isolated
    // world's Document must not resolve back to the frame's default context.
    object.get_creation_context(scope).or_else(|| {
        node_runtime_and_handle_from_object(scope, object)
            .ok()
            .and_then(|(runtime_ptr, handle)| {
                node_owner_document_relevant_context(scope, runtime_ptr, handle)
            })
    })
}

pub(super) fn node_arg_handle(
    scope: &mut v8::PinScope<'_, '_>,
    runtime_ptr: *mut JsContextHost,
    value: v8::Local<'_, v8::Value>,
) -> Option<DomHandle> {
    if value.is_null_or_undefined() {
        return None;
    }
    let object = v8::Local::<v8::Object>::try_from(value).ok()?;
    let (object_runtime_ptr, handle) = node_runtime_and_handle_from_object(scope, object).ok()?;
    if object_runtime_ptr != runtime_ptr {
        return None;
    }
    Some(handle)
}

pub(super) fn insertion_document_handle(
    runtime: &JsContextHost,
    parent: DomHandle,
) -> Option<DomHandle> {
    if node_is_document(runtime, parent) {
        Some(parent)
    } else {
        runtime
            .dom_host()
            .node(parent)
            .and_then(Node::owner_document)
    }
}

pub(super) fn node_is_document(runtime: &JsContextHost, handle: DomHandle) -> bool {
    runtime
        .dom_host()
        .node(handle)
        .is_some_and(Node::is_document)
}

pub(super) fn node_is_element(runtime: &JsContextHost, handle: DomHandle) -> bool {
    runtime
        .dom_host()
        .node(handle)
        .is_some_and(Node::is_element)
}

pub(super) fn set_wrapped_node_or_null(
    scope: &mut v8::PinScope<'_, '_>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    runtime_ptr: *mut JsContextHost,
    handle: Option<DomHandle>,
) {
    set_wrapped_handle_or_null(scope, rv, runtime_ptr, handle);
}
