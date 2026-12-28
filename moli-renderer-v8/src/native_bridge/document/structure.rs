use crate::dom::native::Node;
use crate::native_bridge::node::node_or_foreign_arg_handle_allow_detached;
use crate::native_bridge::throw_dom_exception;
use crate::util::throw_type_error;

/// `rejected` 为传入元素的节点名；传入空值时为 `None`。
fn throw_document_body_hierarchy_request_error(scope: &mut v8::PinScope<'_, '_>, rejected: Option<String>) {
    let message = match rejected {
        Some(name) => format!("The new body element is of type '{name}'. It must be either a 'BODY' or 'FRAMESET' element."),
        None => "The 1st argument provided is either null, or an invalid HTMLElement object.".to_owned(),
    };
    throw_dom_exception(
        scope,
        "HierarchyRequestError",
        3,
        message,
    );
}

fn throw_document_body_type_error(scope: &mut v8::PinScope<'_, '_>) {
    throw_type_error(
        scope,
        "Failed to convert value to 'HTMLElement'.",
    );
}

pub(in crate::native_bridge::document) fn set_document_body_for_native_handle_appending_to_current_reaction_queue(
    scope: &mut v8::PinScope<'_, '_>,
    runtime_ptr: *mut super::JsContextHost,
    document_handle: super::DomHandle,
    value: v8::Local<'_, v8::Value>,
) -> bool {
    let Some(new_body) =
        node_or_foreign_arg_handle_allow_detached(scope, runtime_ptr, Some(document_handle), value)
    else {
        if value.is_null_or_undefined() {
            throw_document_body_hierarchy_request_error(scope, None);
        } else {
            throw_document_body_type_error(scope);
        }
        return false;
    };

    let runtime = unsafe { &mut *runtime_ptr };
    let Some(new_body_node) = runtime.dom_host().node(new_body) else {
        throw_document_body_type_error(scope);
        return false;
    };
    let Some(new_body_element) = new_body_node.as_element() else {
        throw_document_body_type_error(scope);
        return false;
    };
    if new_body_element.namespace() != super::XHTML_NS {
        throw_document_body_type_error(scope);
        return false;
    }
    if !new_body_element.is_html_element("body") && !new_body_element.is_html_element("frameset") {
        let name = new_body_element.node_name();
        throw_document_body_hierarchy_request_error(scope, Some(name));
        return false;
    }

    let dom = runtime.dom_host().dom();
    let Some(document_element) = dom
        .node(document_handle)
        .and_then(Node::as_document)
        .and_then(|document| document.document_element_handle(dom, document_handle))
    else {
        throw_dom_exception(
            scope,
            "HierarchyRequestError",
            3,
            "No document element exists.",
        );
        return false;
    };
    let current_body = dom
        .node(document_handle)
        .and_then(Node::as_document)
        .and_then(|document| document.body_or_frameset_handle(dom, document_handle));
    if current_body == Some(new_body) {
        return true;
    }
    if let Some(current_body) = current_body {
        let parent = runtime
            .dom_host()
            .node(current_body)
            .and_then(Node::parent_node)
            .unwrap_or(document_element);
        runtime.replace_child_appending_to_current_reaction_queue(
            scope,
            runtime_ptr,
            parent,
            new_body,
            current_body,
        )
    } else {
        runtime.append_child_appending_to_current_reaction_queue(
            scope,
            runtime_ptr,
            document_element,
            new_body,
        )
    }
}
