use crate::web_api_interfaces;
use crate::{
    custom_elements,
    dom::native::{DocumentTitleSetterTarget, Node},
    native_bridge::abort::dom_exception_value,
};

use super::super::{
    document_runtime::DomHandle,
    util::{
        call_global_bridge_method, call_global_bridge_method_as, context_host_ptr_from_global_bridge, get_private_value,
        global_bridge_object, global_constructor_prototype, set_private_value, throw_type_error,
        v8_string, v8str,
    },
};
use super::node::{
    node_is_document, node_runtime_and_handle_from_object,
    node_runtime_and_handle_from_object_or_detached,
};
use super::{
    JsContextHost, callback_arg_namespace, callback_arg_string, collections,
    identity::{CollectionKind, LiveCollectionQueryKind},
    runtime_ptr_from_object, set_wrapped_handle_or_null_for_receiver, throw_dom_exception,
    validate_attribute_name, validate_element_name, validate_qualified_element_name_and_namespace,
    validate_qualified_name_and_namespace,
};
use moli_webapi_declare::WebApiFunctionTemplate;

mod attributes;
mod construction;
mod cookies;
mod css_state;
mod custom_element_options;
mod detached_install;
mod detached_objects;
mod detached_surface;
mod hit_test;
mod lifecycle;
mod live_collections;
mod named_properties;
mod queries;
mod state;
mod structure;

include!("document/prototype.rs");

pub(crate) use attributes::install_named_node_map_template_bindings;
pub(in crate::native_bridge) use named_properties::install_document_named_property_handler;
#[cfg(feature = "devtools-protocol")]
pub(crate) use queries::evaluate_live_xpath_search_node_handles;

pub(crate) const DETACHED_STATE_SLOT: &str = "__moliDetachedState";
pub(crate) const DETACHED_LIVE_DELEGATE_SLOT: &str = "__moliLiveDelegate";
pub(crate) const DETACHED_NATIVE_HANDLE_SLOT: &str = "__moliDetachedNativeHandle";
pub(crate) const DETACHED_NATIVE_NODE_LIST_HANDLES_SLOT: &str =
    "__moliDetachedNativeNodeListHandles";
const DOCUMENT_ASSOCIATED_WINDOW_SLOT: &str = "__moliDocumentAssociatedWindow";

pub(crate) fn node_document_design_mode_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    if !node_is_document(runtime, handle) {
        return;
    }
    let value = if runtime.document_design_mode_enabled(handle) {
        "on"
    } else {
        "off"
    };
    if let Some(value) = v8_string(scope, value) {
        rv.set(value.into());
    }
}

pub(crate) fn node_document_design_mode_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(value) = args.get(0).to_string(scope) else {
        return;
    };
    let value = value.to_rust_string_lossy(scope);
    let enabled = if value.eq_ignore_ascii_case("on") {
        true
    } else if value.eq_ignore_ascii_case("off") {
        false
    } else {
        return;
    };
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        return;
    };
    let runtime = unsafe { &mut *runtime_ptr };
    if node_is_document(runtime, handle) {
        runtime.set_document_design_mode_enabled(handle, enabled);
    }
}

pub(in crate::native_bridge) use attributes::{attr_owner_element, attrs_are_equal, is_attr_node_value};
pub(super) use attributes::{
    build_named_node_map_wrapper_template, clear_live_attr_cache_entry,
    clear_live_attr_cache_entry_ns, live_get_attribute_node_ns_object,
};
use attributes::{
    detached_create_attribute_method_callback, detached_create_attribute_ns_method_callback,
};
pub(in crate::native_bridge) use attributes::{
    detached_get_attribute_node_method_callback, detached_get_attribute_node_ns_method_callback,
    detached_remove_attribute_node_method_callback, detached_set_attribute_node_method_callback,
};
use attributes::{live_attr_cache_object, namespace_attr_cache_key, set_attr_cache_entry};
pub(crate) use attributes::{
    live_get_attribute_node_object, live_named_node_map_wrapper, new_attr_object,
};
pub(crate) use construction::{NewNodeKind, new_document_node, new_html_element};
pub(super) use construction::{
    bridge_create_comment_callback, bridge_create_element_callback,
    bridge_create_element_ns_callback, bridge_create_processing_instruction_callback,
    bridge_create_text_node_callback, node_adopt_node_callback, node_create_attribute_callback,
    node_create_attribute_ns_callback, node_create_cdata_section_callback,
    node_create_comment_callback, node_create_document_fragment_callback,
    node_create_element_callback, node_create_element_ns_callback,
    node_create_processing_instruction_callback, node_create_text_node_callback,
    node_import_node_callback,
};
pub(crate) use cookies::{document_cookie_for_receiver, set_document_cookie_for_receiver};
#[cfg(test)]
pub(crate) use css_state::take_owner_font_face_projection_count_for_test;
pub(in crate::native_bridge) use css_state::{
    AdoptedStyleSheetsArrayOwner, adopted_style_sheets_array, adopted_style_sheets_from_assignment, adopted_style_sheets_proxy, replace_adopted_style_sheets,
};
pub(crate) use css_state::{
    apply_stylesheet_owner_css_projections, apply_stylesheet_source_css_projection,
    clear_adopted_stylesheet_font_face_wrappers, sync_document_fonts_for_handle,
};
use css_state::{detached_document_fonts_getter, document_fonts_getter_function};
pub(crate) use css_state::{
    node_document_adopted_style_sheets_getter_function,
    node_document_adopted_style_sheets_setter_function, node_document_style_sheets_getter_function,
};
pub(in crate::native_bridge::document) use custom_element_options::parse_import_node_options;
pub(in crate::native_bridge) use custom_element_options::validate_registry_association_for_document;
pub(crate) use detached_install::detached_iframe_current_content_document_handle;
pub(super) use detached_install::install_detached_bridge_methods;
pub(in crate::native_bridge) use detached_install::{
    clear_detached_iframe_cached_context, clear_detached_iframe_cached_context_for_handle,
    detached_form_owner_object, detached_iframe_content_document, detached_iframe_content_window,
    detached_label_control_object, detached_shadow_root_for_host, set_detached_node_text_content,
    set_detached_text_replacement_value,
};
use detached_install::{
    install_detached_character_data_instance_properties,
    install_detached_document_instance_properties,
    install_detached_document_type_instance_properties,
    install_detached_element_instance_properties, install_detached_node_core_instance_properties,
    install_detached_processing_instruction_instance_properties,
};
pub(in crate::native_bridge::document) use detached_objects::*;
pub(crate) use detached_objects::{
    build_detached_cdata_section_object, build_detached_document_object_from_dom_host,
    build_detached_document_object_from_dom_host_with_content_type, detached_node_is_connected,
    detached_record_native_tree_mutations, is_valid_pi_target,
    preserve_detached_element_bridge_for_custom_prototype, read_detached_native_attribute,
    read_detached_native_attribute_names, read_detached_native_attribute_snapshot,
    read_detached_native_has_attribute,
    remove_detached_native_attribute_appending_to_current_reaction_queue,
    remove_detached_native_attribute_ns_appending_to_current_reaction_queue,
    write_detached_native_attribute_appending_to_current_reaction_queue,
    write_detached_native_attribute_ns_appending_to_current_reaction_queue,
};
pub(in crate::native_bridge) use detached_objects::{
    define_detached_native_handle, detached_append_child_method_callback,
    detached_clone_node_method_callback, detached_doctype_name, detached_doctype_public_id,
    detached_doctype_system_id, detached_insert_before_method_callback,
    detached_parent_node_object, detached_processing_instruction_target,
    detached_record_tree_mutation, detached_remove_child_method_callback,
    detached_replace_child_method_callback, detached_set_owner_document,
};
pub(in crate::native_bridge) use detached_objects::{
    detached_attach_shadow_method_callback, detached_blur_method_callback,
    detached_click_method_callback, detached_focus_method_callback,
};
pub(in crate::native_bridge) use detached_objects::{
    detached_get_attribute_method_callback, detached_get_attribute_names_method_callback,
    detached_get_attribute_ns_method_callback, detached_get_elements_by_class_name_method_callback,
    detached_get_elements_by_name_method_callback,
    detached_get_elements_by_tag_name_method_callback,
    detached_get_elements_by_tag_name_ns_method_callback, detached_has_attribute_method_callback,
    detached_has_attribute_ns_method_callback, detached_matches_method_callback,
    detached_remove_attribute_method_callback, detached_remove_attribute_ns_method_callback,
    detached_set_attribute_method_callback, detached_set_attribute_ns_method_callback,
};
pub(crate) use detached_objects::{
    detached_native_handle_for_runtime, detached_native_object_for_handle,
    paired_detached_native_object_for_handle,
};
pub(in crate::native_bridge) use detached_objects::{
    detached_query_selector_all_method_callback, detached_query_selector_method_callback,
};
pub(in crate::native_bridge) use detached_objects::{
    detached_shadow_root_active_element_value, detached_shadow_root_selection_value,
};
pub(in crate::native_bridge::document) use detached_surface::set_detached_document_content_type;
pub(super) use detached_surface::{
    bridge_adopt_node_into_document_callback, bridge_clone_node_into_document_callback,
    bridge_create_cdata_section_not_supported_callback, bridge_create_detached_comment_callback,
    bridge_create_detached_document_callback, bridge_create_detached_document_fragment_callback,
    bridge_create_detached_document_type_callback, bridge_create_detached_html_document_callback,
    bridge_create_detached_text_callback, bridge_create_detached_xml_document_callback,
    bridge_detached_after_callback, bridge_detached_append_callback,
    bridge_detached_append_child_callback, bridge_detached_before_callback,
    bridge_detached_character_data_getter_callback, bridge_detached_character_data_setter_callback,
    bridge_detached_child_element_count_callback, bridge_detached_child_nodes_callback,
    bridge_detached_children_callback, bridge_detached_clone_node_callback,
    bridge_detached_create_cdata_section_callback, bridge_detached_create_comment_callback,
    bridge_detached_create_document_fragment_callback, bridge_detached_create_element_callback,
    bridge_detached_create_processing_instruction_callback, bridge_detached_create_text_callback,
    bridge_detached_doctype_name_callback, bridge_detached_doctype_public_id_callback,
    bridge_detached_doctype_system_id_callback, bridge_detached_document_base_uri_callback,
    bridge_detached_document_body_callback, bridge_detached_document_body_setter_callback,
    bridge_detached_document_character_set_callback, bridge_detached_document_compat_mode_callback,
    bridge_detached_document_content_type_callback, bridge_detached_document_doctype_callback,
    bridge_detached_document_domain_callback, bridge_detached_document_element_callback,
    bridge_detached_document_head_callback, bridge_detached_document_ready_state_callback,
    bridge_detached_document_referrer_callback, bridge_detached_document_title_getter_callback,
    bridge_detached_document_title_setter_callback, bridge_detached_document_uri_callback,
    bridge_detached_document_url_callback, bridge_detached_element_local_name_callback,
    bridge_detached_element_namespace_uri_callback, bridge_detached_element_prefix_callback,
    bridge_detached_element_tag_name_callback, bridge_detached_first_child_callback,
    bridge_detached_first_element_child_callback, bridge_detached_get_attribute_callback,
    bridge_detached_get_attribute_names_callback, bridge_detached_get_attribute_ns_callback,
    bridge_detached_has_attribute_callback, bridge_detached_has_attribute_ns_callback,
    bridge_detached_has_child_nodes_callback, bridge_detached_insert_before_callback,
    bridge_detached_is_connected_callback, bridge_detached_last_child_callback,
    bridge_detached_last_element_child_callback, bridge_detached_move_before_callback,
    bridge_detached_next_element_sibling_callback, bridge_detached_next_sibling_callback,
    bridge_detached_node_name_callback, bridge_detached_node_type_callback,
    bridge_detached_node_value_getter_callback, bridge_detached_node_value_setter_callback,
    bridge_detached_owner_document_callback, bridge_detached_parent_element_callback,
    bridge_detached_parent_node_callback, bridge_detached_prepend_callback,
    bridge_detached_previous_element_sibling_callback, bridge_detached_previous_sibling_callback,
    bridge_detached_processing_instruction_target_callback,
    bridge_detached_remove_attribute_callback, bridge_detached_remove_attribute_ns_callback,
    bridge_detached_remove_child_callback, bridge_detached_replace_child_callback,
    bridge_detached_replace_children_callback, bridge_detached_replace_with_callback,
    bridge_detached_set_attribute_callback, bridge_detached_set_attribute_ns_callback,
    bridge_detached_text_content_callback, bridge_set_detached_document_domain_callback,
    detached_character_data_append_data_callback, detached_character_data_delete_data_callback,
    detached_character_data_insert_data_callback, detached_character_data_length,
    detached_character_data_replace_data_callback, detached_character_data_substring_data_callback,
    detached_character_data_value, detached_text_split_text_callback,
    detached_text_whole_text_value, set_detached_character_data_value,
};
pub(in crate::native_bridge) use detached_surface::{
    detached_element_local_name, detached_element_namespace_uri, detached_element_prefix,
};
pub(crate) use hit_test::install_caret_position_template_bindings;
pub(super) use hit_test::{
    node_document_caret_position_from_point_callback, node_document_caret_range_from_point_callback, node_document_element_from_point_callback,
    node_document_elements_from_point_callback, node_shadow_root_element_from_point_callback,
    node_shadow_root_elements_from_point_callback,
};
pub(in crate::native_bridge) use lifecycle::{
    append_detached_html_document_body_html, set_detached_html_document_body_html,
};
pub(super) use lifecycle::{
    node_document_close_callback, node_document_exec_command_callback, node_document_open_callback,
    node_document_query_command_enabled_callback, node_document_query_command_indeterm_callback,
    node_document_query_command_state_callback, node_document_query_command_supported_callback,
    node_document_query_command_value_callback, node_document_write_callback,
    node_document_writeln_callback,
};
pub(crate) use live_collections::document_all_value_for_receiver;
pub(crate) use queries::install_xpath_template_bindings;
pub(super) use queries::{
    bridge_detached_document_evaluate_callback, bridge_detached_get_element_by_id_callback,
    bridge_detached_get_elements_by_class_name_callback,
    bridge_detached_get_elements_by_name_callback,
    bridge_detached_get_elements_by_tag_name_callback,
    bridge_detached_get_elements_by_tag_name_ns_callback, bridge_detached_matches_callback,
    bridge_detached_query_selector_all_callback, bridge_detached_query_selector_callback,
    bridge_document_getter, bridge_get_element_by_id_callback, node_create_node_iterator_callback,
    node_create_tree_walker_callback, node_document_create_expression_callback,
    node_document_create_ns_resolver_callback, node_document_evaluate_callback,
};
pub(crate) use queries::node_get_element_by_id_callback;
pub(super) use state::{
    node_document_active_element_getter_function, throw_document_domain_security_error,
};
pub(in crate::native_bridge::document) use structure::set_document_body_for_native_handle_appending_to_current_reaction_queue;

pub(crate) const XHTML_NS: &str = "http://www.w3.org/1999/xhtml";
pub(crate) const SVG_NS: &str = "http://www.w3.org/2000/svg";
pub(crate) const MATHML_NS: &str = "http://www.w3.org/1998/Math/MathML";

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Document, enumerable)]
struct DocumentLegacyStaticMethodsDeclaration {
    #[webapi(static_method = "parseHTML", length = 1, callback = crate::context_bootstrap::document_parse_html_callback)]
    parse_html: (),
}

fn document_receiver_runtime_and_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> Option<(*mut JsContextHost, DomHandle)> {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, receiver)
    else {
        return None;
    };
    if !node_is_document(unsafe { &*runtime_ptr }, handle) {
        return None;
    }
    Some((runtime_ptr, handle))
}

fn document_obsolete_noop_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if document_receiver_runtime_and_handle(scope, args.this()).is_none() {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set_undefined();
}

fn set_document_string_return_value(
    scope: &mut v8::PinScope<'_, '_>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    value: &str,
) {
    if let Some(value) = v8_string(scope, value) {
        rv.set(value.into());
    } else {
        rv.set_empty_string();
    }
}

fn set_document_node_return_value_for_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    rv: &mut v8::ReturnValue<'s, v8::Value>,
    runtime_ptr: *mut JsContextHost,
    receiver: v8::Local<'s, v8::Object>,
    handle: Option<DomHandle>,
) {
    let Some(handle) = handle else {
        rv.set_null();
        return;
    };
    if detached_native_handle_for_runtime(scope, runtime_ptr, receiver).is_some() {
        match detached_native_object_for_handle(scope, runtime_ptr, handle) {
            Some(node) => rv.set(node.into()),
            None => rv.set_null(),
        }
    } else {
        set_wrapped_handle_or_null_for_receiver(scope, rv, runtime_ptr, receiver, Some(handle));
    }
}

fn document_title_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, args.this())
    else {
        rv.set_empty_string();
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let title = runtime.dom_host().dom().document_title_for_document(handle);
    set_document_string_return_value(scope, &mut rv, &title);
}

pub(in crate::native_bridge) fn set_document_title_for_handle_appending_to_current_reaction_queue(
    scope: &mut v8::PinScope<'_, '_>,
    runtime_ptr: *mut JsContextHost,
    handle: DomHandle,
    title_text: &str,
) {
    let runtime = unsafe { &mut *runtime_ptr };
    if !node_is_document(runtime, handle) {
        return;
    }
    let Some(target) = runtime
        .dom_host()
        .dom()
        .document_title_setter_target_for_document(handle)
    else {
        return;
    };
    let title_handle = match target {
        DocumentTitleSetterTarget::ExistingTitle(title) => title,
        DocumentTitleSetterTarget::AppendToHtmlHead(head) => {
            let title = runtime.create_element("title");
            if runtime.dom_host().owner_document_handle(title) != Some(handle)
                && runtime
                    .initialize_new_native_node_owner_document(handle, title)
                    .is_none()
            {
                return;
            }
            if !runtime.append_child_appending_to_current_reaction_queue(
                scope,
                runtime_ptr,
                head,
                title,
            ) {
                return;
            }
            title
        }
        DocumentTitleSetterTarget::PrependToSvgRoot(root) => {
            let Some(title) = runtime.create_element_ns(Some(SVG_NS), "title") else {
                return;
            };
            if runtime.dom_host().owner_document_handle(title) != Some(handle)
                && runtime
                    .initialize_new_native_node_owner_document(handle, title)
                    .is_none()
            {
                return;
            }
            let first_child = runtime.dom_host().first_child(root);
            if !runtime.insert_before_appending_to_current_reaction_queue(
                scope,
                runtime_ptr,
                root,
                title,
                first_child,
            ) {
                return;
            }
            title
        }
    };

    let _ = runtime.set_text_content_appending_to_current_reaction_queue(
        scope,
        runtime_ptr,
        title_handle,
        title_text,
    );
}

fn document_title_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, args.this())
    else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let Some(value) = args.get(0).to_string(scope) else {
        rv.set_undefined();
        return;
    };
    let title_text = value.to_rust_string_lossy(scope);

    custom_elements::with_custom_element_reaction_scope(scope, runtime_ptr, |scope| {
        set_document_title_for_handle_appending_to_current_reaction_queue(
            scope,
            runtime_ptr,
            handle,
            &title_text,
        );
    });
    rv.set_undefined();
}

fn document_document_element_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let receiver = args.this();
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, receiver) else {
        rv.set_null();
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let dom = runtime.dom_host().dom();
    let element = dom
        .node(handle)
        .and_then(Node::as_document)
        .and_then(|document| document.document_element_handle(dom, handle));
    set_document_node_return_value_for_receiver(scope, &mut rv, runtime_ptr, receiver, element);
}

fn document_doctype_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let receiver = args.this();
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, receiver) else {
        rv.set_null();
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let doctype = runtime.dom_host().child_nodes(handle).and_then(|children| {
        children.into_iter().find(|child| {
            runtime
                .dom_host()
                .node(*child)
                .and_then(Node::as_document_type)
                .is_some()
        })
    });
    set_document_node_return_value_for_receiver(scope, &mut rv, runtime_ptr, receiver, doctype);
}

fn document_head_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let receiver = args.this();
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, receiver) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let dom = runtime.dom_host().dom();
    let head = dom
        .node(handle)
        .and_then(Node::as_document)
        .and_then(|document| document.head_handle(dom, handle));
    set_document_node_return_value_for_receiver(scope, &mut rv, runtime_ptr, receiver, head);
}

fn document_body_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let receiver = args.this();
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, receiver) else {
        rv.set_null();
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let dom = runtime.dom_host().dom();
    let body = dom
        .node(handle)
        .and_then(Node::as_document)
        .and_then(|document| document.body_or_frameset_handle(dom, handle));
    set_document_node_return_value_for_receiver(scope, &mut rv, runtime_ptr, receiver, body);
}

fn document_body_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, args.this())
    else {
        throw_type_error(
            scope,
            "Failed to set 'body' on 'Document': Illegal invocation.",
        );
        return;
    };
    custom_elements::with_custom_element_reaction_scope(scope, runtime_ptr, |scope| {
        let _ = set_document_body_for_native_handle_appending_to_current_reaction_queue(
            scope,
            runtime_ptr,
            handle,
            args.get(0),
        );
    });
    rv.set_undefined();
}

fn document_url_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let receiver = args.this();
    // 弹窗文档也是游离文档，但地址随片段导航变化，以窗口同步过来的为准。
    if let Some(url) = crate::util::get_private_value(scope, receiver, crate::native_bridge::context_host::LIGHTWEIGHT_POPUP_DOCUMENT_URL_SLOT) {
        rv.set(url);
        return;
    }
    if let Some(url) = detached_state_string(scope, receiver, "url") {
        set_document_string_return_value(scope, &mut rv, &url);
        return;
    }
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, receiver) else {
        rv.set_undefined();
        return;
    };
    let url = unsafe { &*runtime_ptr }
        .document_url_for_handle(handle)
        .to_string();
    set_document_string_return_value(scope, &mut rv, &url);
}

fn document_uri_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let receiver = args.this();
    // 弹窗文档也是游离文档，但地址随片段导航变化，以窗口同步过来的为准。
    if let Some(url) = crate::util::get_private_value(scope, receiver, crate::native_bridge::context_host::LIGHTWEIGHT_POPUP_DOCUMENT_URL_SLOT) {
        rv.set(url);
        return;
    }
    if let Some(url) = detached_state_string(scope, receiver, "documentURI") {
        set_document_string_return_value(scope, &mut rv, &url);
        return;
    }
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, receiver) else {
        rv.set_undefined();
        return;
    };
    let url = unsafe { &*runtime_ptr }
        .document_url_for_handle(handle)
        .to_string();
    set_document_string_return_value(scope, &mut rv, &url);
}

fn document_ready_state_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let receiver = args.this();
    if let Some(ready_state) = detached_state_string(scope, receiver, "readyState") {
        set_document_string_return_value(scope, &mut rv, &ready_state);
        return;
    }
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, receiver) else {
        rv.set_undefined();
        return;
    };
    let ready_state = unsafe { &*runtime_ptr }.document_ready_state_for_handle(handle);
    set_document_string_return_value(scope, &mut rv, &ready_state);
}

fn document_content_type_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let receiver = args.this();
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, receiver) else {
        rv.set_undefined();
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let Some(content_type) = runtime.dom_host().document_content_type_for_handle(handle) else {
        rv.set_undefined();
        return;
    };
    set_document_string_return_value(scope, &mut rv, content_type);
}

fn document_character_set_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let receiver = args.this();
    if detached_state_object(scope, receiver).is_some() {
        let character_set = detached_state_string(scope, receiver, "characterSet")
            .unwrap_or_else(|| "UTF-8".into());
        set_document_string_return_value(scope, &mut rv, &character_set);
        return;
    }
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, receiver) else {
        rv.set_undefined();
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let character_set = runtime
        .child_browsing_context_character_set_for_document_handle(handle)
        .unwrap_or_else(|| runtime.document_character_set())
        .to_owned();
    set_document_string_return_value(scope, &mut rv, &character_set);
}

fn document_compat_mode_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, args.this())
    else {
        rv.set_undefined();
        return;
    };
    let compat_mode = unsafe { &*runtime_ptr }
        .dom_host()
        .document_quirks_mode_for_handle(handle)
        .map(|mode| match mode {
            selectors::matching::QuirksMode::Quirks => "BackCompat",
            selectors::matching::QuirksMode::LimitedQuirks
            | selectors::matching::QuirksMode::NoQuirks => "CSS1Compat",
        })
        .unwrap_or("CSS1Compat");
    set_document_string_return_value(scope, &mut rv, compat_mode);
}

fn document_last_modified_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, args.this())
    else {
        rv.set_undefined();
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    // 按本 Page 的时区格式化；没有时区覆盖时沿用 ICU 进程默认时区。
    let zone = crate::context_bootstrap::date_locale_runtime::realm_timezone(scope);
    let format = |timestamp| {
        let offset = match zone.as_deref() {
            Some(zone) => moli_time::time_zone_offset_seconds(timestamp, zone)?,
            None => v8::icu::default_time_zone_offset_seconds(timestamp)?,
        };
        moli_time::format_document_last_modified_value(timestamp, offset)
    };
    let value = runtime
        .dom_host()
        .document_source_last_modified_for_handle(handle)
        .and_then(format)
        .or_else(|| format(moli_time::unix_epoch_millis()))
        .unwrap_or_else(|| "01/01/1970 00:00:00".to_owned());
    set_document_string_return_value(scope, &mut rv, &value);
}

fn document_referrer_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let referrer = runtime
        .child_browsing_context_referrer_for_document_handle(handle)
        .or_else(|| runtime.lightweight_popup_referrer_for_document_handle(handle))
        .or_else(|| {
            (handle == runtime.document_handle()).then(|| {
                runtime
                    .document_policy_container()
                    .document_referrer
                    .as_str()
            })
        })
        .unwrap_or("");
    set_document_string_return_value(scope, &mut rv, referrer);
}

fn document_domain_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, args.this())
    else {
        rv.set_undefined();
        return;
    };
    let value = unsafe { &*runtime_ptr }.document_domain_value_for_document_handle(handle);
    set_document_string_return_value(scope, &mut rv, &value);
}

fn document_domain_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, args.this())
    else {
        rv.set_undefined();
        return;
    };
    let Some(value) = args.get(0).to_string(scope) else {
        rv.set_undefined();
        return;
    };
    let value = value.to_rust_string_lossy(scope);
    let runtime = unsafe { &mut *runtime_ptr };
    if runtime.set_document_domain_for_document_handle(handle, &value) {
        let updated_context_count =
            runtime.refresh_security_tokens_after_document_domain_mutation(scope, handle);
        tracing::debug!(
            ?handle,
            updated_context_count,
            "refreshed Window security tokens after document.domain mutation"
        );
        rv.set_undefined();
        return;
    }
    let current = unsafe { &*runtime_ptr }.document_domain_value_for_document_handle(handle);
    throw_document_domain_security_error(scope, &value, Some(&current));
    rv.set_undefined();
}

fn document_current_script_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let receiver = args.this();
    if let Some(script) = crate::util::get_private_value(scope, receiver, crate::native_bridge::context_host::LIGHTWEIGHT_POPUP_CURRENT_SCRIPT_SLOT) {
        rv.set(script);
        return;
    }
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, receiver) else {
        rv.set_null();
        return;
    };
    if detached_native_handle_for_runtime(scope, runtime_ptr, receiver).is_some() {
        rv.set_null();
        return;
    }
    let runtime = unsafe { &mut *runtime_ptr };
    if !node_is_document(runtime, handle) {
        rv.set_null();
        return;
    }
    let current_script = current_script_handle_for_document(runtime, handle);
    set_wrapped_handle_or_null_for_receiver(
        scope,
        &mut rv,
        runtime_ptr,
        args.this(),
        current_script,
    );
}

fn current_script_handle_for_document(
    runtime: &JsContextHost,
    document_handle: DomHandle,
) -> Option<DomHandle> {
    if runtime
        .child_browsing_context_host_for_document_handle(document_handle)
        .is_some()
    {
        // This stack belongs to the execution Document. A script can change
        // its node document or tree while its currentScript value stays set.
        return runtime.child_current_script_handle_for_document(document_handle);
    }
    if let Some(script) = runtime.current_inline_script_handle()
        && current_script_belongs_to_document(runtime, script, document_handle)
    {
        return current_script_is_visible_for_document(runtime, script, document_handle)
            .then_some(script);
    }
    runtime
        .current_script_handle()
        .filter(|script| current_script_is_visible_for_document(runtime, *script, document_handle))
}

fn current_script_is_visible_for_document(
    runtime: &JsContextHost,
    script: DomHandle,
    document_handle: DomHandle,
) -> bool {
    let dom = runtime.dom_host();
    current_script_belongs_to_document(runtime, script, document_handle)
        && (!dom.is_connected(script) || dom.containing_shadow_root(script).is_none())
}

fn current_script_belongs_to_document(
    runtime: &JsContextHost,
    script: DomHandle,
    document_handle: DomHandle,
) -> bool {
    let dom = runtime.dom_host();
    dom.node(script)
        .and_then(Node::owner_document)
        .is_some_and(|owner_document| owner_document == document_handle)
}

fn document_hidden_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, args.this())
    else {
        rv.set_undefined();
        return;
    };
    let visible = unsafe { &*runtime_ptr }.document_activity().visible
        && unsafe { &*runtime_ptr }.document_has_browsing_context(handle);
    rv.set_bool(!visible);
}

fn document_visibility_state_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, args.this())
    else {
        rv.set_undefined();
        return;
    };
    let state = if unsafe { &*runtime_ptr }.document_activity().visible
        && unsafe { &*runtime_ptr }.document_has_browsing_context(handle)
    {
        "visible"
    } else {
        "hidden"
    };
    set_document_string_return_value(scope, &mut rv, state);
}

fn document_prerendering_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if document_receiver_runtime_and_handle(scope, args.this()).is_none() {
        rv.set_undefined();
        return;
    }
    rv.set_bool(false);
}

fn document_was_discarded_getter_function<'s>(
    _scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    rv.set_bool(false);
}

pub(crate) fn document_scrolling_element_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let receiver = args.this();
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, receiver) else {
        rv.set_null();
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let dom = runtime.dom_host().dom();
    let element = dom
        .node(handle)
        .and_then(Node::as_document)
        .and_then(|document| document.document_element_handle(dom, handle));
    set_document_node_return_value_for_receiver(scope, &mut rv, runtime_ptr, receiver, element);
}

fn document_forms_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    document_html_collection_getter(scope, args, rv, LiveCollectionQueryKind::Forms);
}

fn document_images_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    document_html_collection_getter(scope, args, rv, LiveCollectionQueryKind::Images);
}

fn document_scripts_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    document_html_collection_getter(scope, args, rv, LiveCollectionQueryKind::Scripts);
}

fn document_links_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    document_html_collection_getter(scope, args, rv, LiveCollectionQueryKind::Links);
}

fn document_anchors_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    document_html_collection_getter(scope, args, rv, LiveCollectionQueryKind::Anchors);
}

fn document_embeds_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    document_html_collection_getter(scope, args, rv, LiveCollectionQueryKind::Embeds);
}

fn document_plugins_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    document_html_collection_getter(scope, args, rv, LiveCollectionQueryKind::Embeds);
}

fn document_applets_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    document_html_collection_getter(scope, args, rv, LiveCollectionQueryKind::Applets);
}

fn document_html_collection_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    kind: LiveCollectionQueryKind,
) {
    let receiver = args.this();
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, receiver) else {
        throw_type_error(
            scope,
            "Illegal invocation",
        );
        return;
    };
    // A child Document wrapper can precede its Window realm. Follow the
    // associated Window once available, including through a borrowed getter.
    let context = document_associated_window_for_object(scope, runtime_ptr, handle, receiver)
        .and_then(|window| window.get_creation_context(scope))
        .or_else(|| receiver.get_creation_context(scope))
        .expect("Document must have a creation context");
    let scope = &mut v8::ContextScope::new(scope, context);
    let collection = collections::build_live_collection_for_node(
        scope,
        runtime_ptr,
        handle,
        CollectionKind::HtmlCollection,
        kind,
        None,
        false,
    );
    rv.set(collection.into());
}

fn document_default_view_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    match document_window(scope, args.this()) {
        Some(window) => rv.set(window.into()),
        None => rv.set_null(),
    }
}

/// 文档所属的窗口，与 `document.defaultView` 相同但不查找网页可改写的属性；没有窗口时返回 `None`。
pub(crate) fn document_window<'s>(scope: &mut v8::PinScope<'s, '_>, document: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    let (runtime_ptr, handle) = node_runtime_and_handle_from_object_or_detached(scope, document).ok()?;
    document_associated_window_for_object(scope, runtime_ptr, handle, document)
}

fn document_associated_window_for_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    handle: DomHandle,
    document: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    let runtime = unsafe { &*runtime_ptr };
    if !node_is_document(runtime, handle) {
        return None;
    }
    if let Some(window) = get_private_value(scope, document, DOCUMENT_ASSOCIATED_WINDOW_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        return Some(window);
    }
    if runtime.dom_host().document_handle() != handle {
        return None;
    }
    document
        .get_creation_context(scope)
        .map(|context| context.global(scope))
}

pub(crate) fn document_associated_window_for_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    handle: DomHandle,
) -> Option<v8::Local<'s, v8::Object>> {
    if !node_is_document(unsafe { &*runtime_ptr }, handle) {
        return None;
    }
    let document = unsafe { &mut *runtime_ptr }
        .native_bridge_mut()
        .wrap_handle(scope, runtime_ptr, handle)?;
    document_associated_window_for_object(scope, runtime_ptr, handle, document)
}

pub(in crate::native_bridge) fn set_document_associated_window<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    document: v8::Local<'s, v8::Object>,
    window: v8::Local<'s, v8::Object>,
) {
    set_private_value(
        scope,
        document,
        DOCUMENT_ASSOCIATED_WINDOW_SLOT,
        window.into(),
    );
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DocumentFragment, receiver)]
struct DocumentFragmentCollectionQueryPrototypeDeclaration {
    #[webapi(method, length = 1, callback = crate::native_bridge::document::node_get_element_by_id_callback)]
    get_element_by_id: (),
}

/// 参数为接口名、作用域与模板；返回无值，不抛异常；ShadowRoot 从 DocumentFragment 继承 getElementById，不重复安装。
pub(crate) fn install_document_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    let prototype = template.prototype_template(scope);
    if interface_name == "Document" {
        DocumentLegacyStaticMethodsDeclaration::initialize_template(scope, template);
        DocumentCompositePrototypeDeclaration::initialize_prototype_template(scope, prototype);
    }
    if interface_name == "DocumentFragment" {
        DocumentFragmentCollectionQueryPrototypeDeclaration::initialize_prototype_template(
            scope, prototype,
        );
    }
}

pub(in crate::native_bridge) fn node_document_has_storage_access_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((resolver, runtime_ptr)) =
        document_storage_access_resolver(scope, &args, &mut rv, "hasStorageAccess")
    else {
        return;
    };
    // SAFETY: document_storage_access_resolver returns a live JsContextHost
    // pointer from this isolate's native bridge wrapper.
    let has_access = document_storage_access_has_secure_context(scope, unsafe { &*runtime_ptr });
    let _ = resolver.resolve(scope, v8::Boolean::new(scope, has_access).into());
}

pub(in crate::native_bridge) fn node_document_request_storage_access_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    // 参数检查先于文档是否仍在使用的检查。
    let is_document = node_runtime_and_handle_from_object_or_detached(scope, args.this()).is_ok_and(|(runtime, handle)| node_is_document(unsafe { &*runtime }, handle));
    if is_document && args.length() > 0 && let Err(error) = crate::context_bootstrap::check_storage_access_types(scope, &args) {
        if let Some(resolver) = v8::PromiseResolver::new(scope) {
            let _ = resolver.reject(scope, error);
            rv.set(resolver.get_promise(scope).into());
        }
        return;
    }
    let Some((resolver, runtime_ptr)) =
        document_storage_access_resolver(scope, &args, &mut rv, "requestStorageAccess")
    else {
        return;
    };
    // SAFETY: document_storage_access_resolver returns a live JsContextHost
    // pointer from this isolate's native bridge wrapper.
    if !document_storage_access_has_secure_context(scope, unsafe { &*runtime_ptr }) {
        reject_document_storage_access_dom_exception(
            scope,
            resolver,
            "document.requestStorageAccess() is not allowed in an insecure context.",
            "NotAllowedError",
        );
        return;
    }
    if args.length() > 0 {
        crate::context_bootstrap::request_storage_access_with_types(scope, resolver);
        return;
    }
    let _ = resolver.resolve(scope, v8::undefined(scope).into());
}

fn document_storage_access_resolver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    method: &'static str,
) -> Option<(v8::Local<'s, v8::PromiseResolver>, *mut JsContextHost)> {
    let resolver = v8::PromiseResolver::new(scope)?;
    rv.set(resolver.get_promise(scope).into());
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        reject_document_storage_access_receiver(scope, resolver, method);
        return None;
    };
    // SAFETY: node_runtime_and_handle_from_object only returns a non-null
    // JsContextHost pointer stored on a native bridge wrapper for this isolate.
    if !node_is_document(unsafe { &*runtime_ptr }, handle) {
        reject_document_storage_access_receiver(scope, resolver, method);
        return None;
    }
    // SAFETY: node_runtime_and_handle_from_object_or_detached only returns a
    // non-null JsContextHost pointer from this isolate's native bridge state.
    if !unsafe { &*runtime_ptr }.dom_host().is_connected(handle) {
        reject_document_storage_access_dom_exception(
            scope,
            resolver,
            &format!("{method}: Cannot be used unless the document is fully active."),
            "InvalidStateError",
        );
        return None;
    }
    Some((resolver, runtime_ptr))
}

fn document_storage_access_has_secure_context(
    scope: &mut v8::PinScope<'_, '_>,
    runtime: &JsContextHost,
) -> bool {
    let secure_context_url = runtime
        .current_runtime_window_execution_context_identity(scope)
        .and_then(|identity| {
            runtime.secure_context_url_for_window_execution_context_identity(identity)
        });
    secure_context_url
        .as_ref()
        .is_some_and(moli_url::is_potentially_trustworthy_url)
}

fn reject_document_storage_access_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    method: &'static str,
) {
    let message = format!("Failed to execute '{method}' on 'Document': Illegal invocation.");
    let error = v8_string(scope, &message)
        .map(|message| moli_v8_util::type_error(scope, message))
        .unwrap_or_else(|| v8::undefined(scope).into());
    let _ = resolver.reject(scope, error);
}

fn reject_document_storage_access_dom_exception<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    message: &str,
    name: &str,
) {
    let error = dom_exception_value(scope, message, name);
    let _ = resolver.reject(scope, error);
}
pub(super) fn normalize_namespace(namespace: Option<String>) -> Option<String> {
    match namespace.as_deref() {
        None | Some("") => None,
        Some(_) => namespace,
    }
}

fn detached_method_forward<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    helper_name: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let mut forwarded = Vec::with_capacity(args.length() as usize + 1);
    forwarded.push(args.this().into());
    for index in 0..args.length() {
        forwarded.push(args.get(index));
    }
    let (interface, member) = public_member_for_bridge_helper(scope, args.this(), helper_name);
    call_global_bridge_method_as(scope, interface, &member, helper_name, &forwarded)
}

/// 由内部桥接方法名推出页面可见的接口与成员名，仅用于错误文本。
///
/// `receiver` 决定混入成员（`append`、`querySelector` 等）归属的接口；未知方法按 `Document` 处理。
fn public_member_for_bridge_helper<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>, helper: &str) -> (&'static str, String) {
    let name = helper.trim_start_matches("__").trim_start_matches("detached").trim_end_matches("ForLiveElement");
    let member = match name {
        "CreateText" => "createTextNode".to_owned(),
        "cloneNodeIntoDocument" => "importNode".to_owned(),
        "adoptNodeIntoDocument" => "adoptNode".to_owned(),
        name => name[..1].to_ascii_lowercase() + &name[1..],
    };
    let mixin = match detached_node_type(scope, receiver) { Some(9) => "Document", Some(11) => "DocumentFragment", Some(1) => "Element", Some(10) => "DocumentType", _ => "CharacterData" };
    let interface = match member.as_str() {
        "appendChild" | "insertBefore" | "removeChild" | "replaceChild" | "hasChildNodes" | "cloneNode" => "Node",
        "append" | "prepend" | "replaceChildren" | "moveBefore" | "querySelector" | "querySelectorAll" | "before" | "after" | "replaceWith" | "getElementsByTagName" | "getElementsByTagNameNS" | "getElementsByClassName" => mixin,
        "matches" => "Element",
        member if member.contains("Attribute") => "Element",
        _ => "Document",
    };
    (interface, member)
}

pub(super) fn is_html_document(runtime: &JsContextHost, handle: DomHandle) -> bool {
    runtime
        .dom_host()
        .node(handle)
        .and_then(Node::as_document)
        .is_some_and(|document| document.is_html_document())
}

pub(crate) use attributes::{attr_attribute_getter, attr_attribute_setter, attr_property_value, set_attr_value, attr_clone_node_callback, attr_lookup_namespace_uri_callback};
