mod body_window;
mod generic;
mod shared;

pub(crate) use body_window::{compile_body_window_event_handler, initialize_parser_inserted_body_window_event_handlers, is_window_reflecting_body_event, window_reflecting_handler_value};
pub(crate) use generic::{
    GlobalEventHandlerOwner, install_document_event_handler_template_bindings,
    install_global_event_handler_template_bindings, node_event_handler_getter_function,
    node_event_handler_setter_function, install_svg_element_event_handler_template_bindings,
    install_svg_element_late_event_handler_template_bindings,
    install_svg_element_final_event_handler_template_bindings,
};

fn is_body_or_frameset_element(
    runtime: &super::super::JsContextHost,
    handle: crate::document_runtime::DomHandle,
) -> bool {
    runtime.dom_host().node(handle).is_some_and(|node| {
        node.is_html_element_named("body") || node.is_html_element_named("frameset")
    })
}

pub(crate) fn invalidate_event_handler_content_attribute(
    runtime_ptr: *mut super::super::JsContextHost,
    handle: crate::document_runtime::DomHandle,
    name: &str,
) {
    let runtime = unsafe { &mut *runtime_ptr };
    generic::invalidate_node_event_attribute_handler(runtime, handle, name);
}

pub(in crate::native_bridge::element) use generic::{event_handler_property_value_for_target, set_event_handler_property_for_target};
pub(crate) use generic::{document_event_handler_getter_function, document_event_handler_setter_function};

pub(crate) use generic::{element_may_have_event_attribute, handler_event_type, handler_name_for_event, legacy_event_handler_receiver, node_event_handler_value};
