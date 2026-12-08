fn script_src_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    reflected_url_attribute_getter_function(scope, args.this(), "src", rv);
}

fn script_src_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        return;
    };
    let Some(value) = trusted_script_url_sink_string(scope, runtime_ptr, args.get(0)) else {
        return;
    };
    set_reflected_attribute(scope, runtime_ptr, handle, "src", &value);
    rv.set_undefined();
}

fn script_dom_string_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    name: &str,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    attribute_property_getter_from_object_or_detached(scope, args.this(), name, rv);
}

fn script_dom_string_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    name: &str,
    property: &'static str,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) {
    set_dom_string_attribute_property_on_object(
        scope,
        args.this(),
        name,
        args.get(0),
        "HTMLScriptElement",
        property,
    );
    rv.set_undefined();
}

fn script_type_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    script_dom_string_getter_function(scope, args, "type", rv);
}

fn script_type_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    script_dom_string_setter_function(scope, args, "type", "type", &mut rv);
}

fn svg_script_type_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    set_dom_string_attribute_property_on_object(
        scope,
        args.this(),
        "type",
        args.get(0),
        "SVGScriptElement",
        "type",
    );
    rv.set_undefined();
}

fn svg_fetch_priority_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    interface: &'static str,
    local_name: &'static str,
    setter: bool,
) -> Option<(*mut JsContextHost, DomHandle)> {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, receiver)
    else {
        if setter {
            throw_incompatible_setter_receiver(scope, interface, "fetchPriority");
        } else {
            throw_incompatible_getter_receiver(scope, interface, "fetchPriority");
        }
        return None;
    };
    let is_expected_element = unsafe { &*runtime_ptr }
        .dom_host()
        .node(handle)
        .and_then(crate::dom::native::Node::as_element)
        .is_some_and(|element| element.is_svg_element(local_name));
    if !is_expected_element {
        if setter {
            throw_incompatible_setter_receiver(scope, interface, "fetchPriority");
        } else {
            throw_incompatible_getter_receiver(scope, interface, "fetchPriority");
        }
        return None;
    }
    Some((runtime_ptr, handle))
}

fn svg_fetch_priority_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    interface: &'static str,
    local_name: &'static str,
) {
    let Some((runtime_ptr, handle)) =
        svg_fetch_priority_receiver(scope, args.this(), interface, local_name, false)
    else {
        return;
    };
    let raw = unsafe { &*runtime_ptr }
        .dom_host()
        .get_attribute(handle, "fetchpriority")
        .unwrap_or_default();
    let Some(value) = v8_string(scope, canonical_fetch_priority_value(&raw)) else {
        rv.set_empty_string();
        return;
    };
    rv.set(value.into());
}

fn svg_fetch_priority_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    interface: &'static str,
    local_name: &'static str,
) {
    let Some((runtime_ptr, handle)) =
        svg_fetch_priority_receiver(scope, args.this(), interface, local_name, true)
    else {
        return;
    };
    let Some(value) = property_dom_string_value(scope, args.get(0), interface, "fetchPriority")
    else {
        return;
    };
    set_reflected_attribute(scope, runtime_ptr, handle, "fetchpriority", &value);
    rv.set_undefined();
}

fn svg_image_fetch_priority_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    svg_fetch_priority_getter_function(scope, args, rv, "SVGImageElement", "image");
}

fn svg_image_fetch_priority_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_fetch_priority_setter_function(scope, args, rv, "SVGImageElement", "image");
}

fn svg_script_fetch_priority_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    svg_fetch_priority_getter_function(scope, args, rv, "SVGScriptElement", "script");
}

fn svg_script_fetch_priority_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    svg_fetch_priority_setter_function(scope, args, rv, "SVGScriptElement", "script");
}

pub(super) fn node_nonce_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        rv.set_null();
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let value = runtime
        .dom_host()
        .node(handle)
        .and_then(crate::dom::native::Node::as_element)
        .and_then(crate::dom::native::Element::cryptographic_nonce)
        .map(str::to_owned)
        .or_else(|| runtime.dom_host().get_attribute(handle, "nonce"))
        .unwrap_or_default();
    let Some(value) = v8_string(scope, &value) else {
        rv.set_null();
        return;
    };
    rv.set(value.into());
}

pub(super) fn node_nonce_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(value) = property_dom_string_value(scope, args.get(0), "Element", "nonce") else {
        return;
    };
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        return;
    };
    let _ = unsafe { &mut *runtime_ptr }
        .dom_host_mut()
        .set_cryptographic_nonce(handle, Some(value));
    rv.set_undefined();
}

fn script_async_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        rv.set_bool(false);
        return;
    };
    let value = unsafe { &*runtime_ptr }
        .dom_host()
        .node(handle)
        .and_then(crate::dom::native::Node::as_element)
        .is_some_and(crate::dom::native::Element::script_async);
    rv.set_bool(value);
}

fn script_async_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        return;
    };
    let value = args.get(0).boolean_value(scope);
    let runtime = unsafe { &mut *runtime_ptr };
    let _ = runtime.set_script_async(scope, runtime_ptr, handle, value);
    rv.set_undefined();
}

fn script_text_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        rv.set_null();
        return;
    };
    let value = node_direct_text_content(unsafe { &*runtime_ptr }, handle).unwrap_or_default();
    let Some(value) = v8_string(scope, &value) else {
        rv.set_null();
        return;
    };
    rv.set(value.into());
}

fn script_source_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    sink: TrustedScriptElementSink,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((runtime_ptr, handle)) = html_element_setter_receiver(
        scope,
        args.this(),
        "HTMLScriptElement",
        sink.api_name(),
        "script",
    ) else {
        return;
    };
    let Some(text) = trusted_script_element_sink_string(scope, runtime_ptr, args.get(0), sink)
    else {
        return;
    };
    let _ = unsafe { &mut *runtime_ptr }
        .dom_host_mut()
        .set_script_text_internal_slot(handle, &text);
    let _ = set_text_content_in_reaction_scope(scope, runtime_ptr, handle, &text);
    rv.set_undefined();
}

fn script_text_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    script_source_setter_function(scope, args, TrustedScriptElementSink::Text, rv);
}

fn script_inner_text_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    if html_element_getter_receiver(
        scope,
        args.this(),
        "HTMLScriptElement",
        "innerText",
        "script",
    )
    .is_none()
    {
        return;
    }
    node_inner_text_getter_function(scope, args, rv);
}

fn script_inner_text_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    script_source_setter_function(scope, args, TrustedScriptElementSink::InnerText, rv);
}

fn script_text_content_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    if html_element_getter_receiver(
        scope,
        args.this(),
        "HTMLScriptElement",
        "textContent",
        "script",
    )
    .is_none()
    {
        return;
    }
    node_text_content_getter_function(scope, args, rv);
}

fn script_text_content_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    script_source_setter_function(scope, args, TrustedScriptElementSink::TextContent, rv);
}

fn script_boolean_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    name: &str,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    boolean_attribute_property_getter_from_object_or_detached(scope, args.this(), name, rv);
}

fn script_boolean_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    name: &str,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        return;
    };
    set_reflected_boolean_attribute(
        scope,
        runtime_ptr,
        handle,
        name,
        args.get(0).boolean_value(scope),
    );
    rv.set_undefined();
}

fn script_defer_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    script_boolean_getter_function(scope, args, "defer", rv);
}

fn script_defer_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    script_boolean_setter_function(scope, args, "defer", &mut rv);
}

fn script_no_module_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    script_boolean_getter_function(scope, args, "nomodule", rv);
}

fn script_no_module_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    script_boolean_setter_function(scope, args, "nomodule", &mut rv);
}

fn script_integrity_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    script_dom_string_getter_function(scope, args, "integrity", rv);
}

fn script_integrity_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    script_dom_string_setter_function(scope, args, "integrity", "integrity", &mut rv);
}

fn script_event_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    script_dom_string_getter_function(scope, args, "event", rv);
}

fn script_event_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    script_dom_string_setter_function(scope, args, "event", "event", &mut rv);
}

fn script_html_for_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    script_dom_string_getter_function(scope, args, "for", rv);
}

fn script_html_for_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    script_dom_string_setter_function(scope, args, "for", "htmlFor", &mut rv);
}

fn image_src_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    reflected_url_attribute_getter_function(scope, args.this(), "src", rv);
}

fn image_src_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        return;
    };
    let Some(value) = property_usv_string_value(scope, args.get(0), "HTMLImageElement", "src")
    else {
        return;
    };
    set_reflected_attribute(scope, runtime_ptr, handle, "src", &value);
    rv.set_undefined();
}

fn generic_src_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    reflected_url_attribute_getter_function(scope, args.this(), "src", rv);
}

fn source_src_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    generic_src_setter_function(scope, args, "HTMLSourceElement", &mut rv);
}

fn embed_src_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    generic_src_setter_function(scope, args, "HTMLEmbedElement", &mut rv);
}

fn frame_src_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    generic_src_setter_function(scope, args, "HTMLFrameElement", &mut rv);
}

fn generic_src_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    owner: &'static str,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        return;
    };
    let Some(value) = property_usv_string_value(scope, args.get(0), owner, "src") else {
        return;
    };
    set_reflected_attribute(scope, runtime_ptr, handle, "src", &value);
    rv.set_undefined();
}

fn image_srcset_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    attribute_property_getter_from_object_or_detached(scope, args.this(), "srcset", rv);
}

fn image_srcset_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    set_dom_string_attribute_property_on_object(
        scope,
        args.this(),
        "srcset",
        args.get(0),
        "HTMLImageElement",
        "srcset",
    );
    rv.set_undefined();
}

fn source_srcset_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    attribute_property_getter_from_object_or_detached(scope, args.this(), "srcset", rv);
}

fn source_srcset_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    set_dom_string_attribute_property_on_object(
        scope,
        args.this(),
        "srcset",
        args.get(0),
        "HTMLSourceElement",
        "srcset",
    );
    rv.set_undefined();
}

fn iframe_src_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    reflected_url_attribute_getter_function(scope, args.this(), "src", rv);
}

fn iframe_src_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let receiver = args.this();
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, receiver)
    else {
        return;
    };
    let Some(value) = property_usv_string_value(scope, args.get(0), "HTMLIFrameElement", "src")
    else {
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    if iframe_uses_detached_content_cache(runtime, handle)
        || !runtime.dom_host().is_connected(handle)
    {
        set_reflected_attribute(scope, runtime_ptr, handle, "src", &value);
        clear_detached_iframe_cached_context(scope, receiver);
    } else {
        update_iframe_snapshot_navigation(scope, runtime_ptr, handle, &value);
    }
    rv.set_undefined();
}

fn iframe_srcdoc_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        rv.set_null();
        return;
    };
    let value = element_attribute(unsafe { &*runtime_ptr }, handle, "srcdoc").unwrap_or_default();
    match v8_string(scope, &value) {
        Some(value) => rv.set(value.into()),
        None => rv.set_null(),
    }
}

fn iframe_srcdoc_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let receiver = args.this();
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, receiver)
    else {
        return;
    };
    let Some(value) = property_dom_string_value(scope, args.get(0), "HTMLIFrameElement", "srcdoc")
    else {
        return;
    };
    set_reflected_attribute(scope, runtime_ptr, handle, "srcdoc", &value);
    let runtime = unsafe { &*runtime_ptr };
    if iframe_uses_detached_content_cache(runtime, handle)
        || !runtime.dom_host().is_connected(handle)
    {
        clear_detached_iframe_cached_context(scope, receiver);
    }
    rv.set_undefined();
}

pub(super) fn frame_owner_content_document_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    match frame_owner_content_document(scope, args.this()) {
        Some(document) => rv.set(document.into()),
        None => rv.set_null(),
    }
}

pub(super) fn frame_owner_get_svg_document_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let document = frame_owner_content_document(scope, args.this()).filter(|document| {
        node_runtime_and_handle_from_object_or_detached(scope, *document).is_ok_and(
            |(runtime_ptr, handle)| {
                unsafe { &*runtime_ptr }
                    .dom_host()
                    .document_content_type_for_handle(handle)
                    == Some("image/svg+xml")
            },
        )
    });
    match document {
        Some(document) => rv.set(document.into()),
        None => rv.set_null(),
    }
}

fn frame_owner_content_document<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    let (runtime_ptr, handle) =
        node_runtime_and_handle_from_object_or_detached(scope, receiver).ok()?;
    if iframe_is_inside_its_own_child_context_document(scope, runtime_ptr, handle)
        || iframe_has_inactive_child_context(unsafe { &*runtime_ptr }, handle)
        || iframe_is_in_own_child_document(unsafe { &*runtime_ptr }, handle)
    {
        return None;
    }
    let runtime = unsafe { &*runtime_ptr };
    if iframe_uses_detached_content_cache(runtime, handle)
        || !runtime.dom_host().is_connected(handle)
    {
        return if iframe_uses_detached_content_cache(runtime, handle)
            || disconnected_iframe_can_materialize_detached_content(runtime, handle)
        {
            detached_iframe_content_document(scope, receiver)
        } else {
            None
        };
    }
    let runtime = unsafe { &mut *runtime_ptr };
    runtime.refresh_child_browsing_context(scope, handle);
    if !runtime.child_browsing_context_is_same_origin_with_top(handle) {
        return None;
    }
    if let Some(window) = runtime.child_browsing_context_window_wrapper(scope, handle) {
        runtime.set_cached_detached_iframe_content_window(scope, handle, window);
        if let Some(document) = window
            .get(scope, v8str(scope, "document").into())
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        {
            runtime.set_cached_detached_iframe_content_document(scope, handle, document);
            return Some(document);
        }
    }
    let document = runtime.child_browsing_context_document_wrapper(scope, handle)?;
    runtime.set_cached_detached_iframe_content_document(scope, handle, document);
    Some(document)
}

pub(super) fn frame_owner_content_window_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let receiver = args.this();
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, receiver)
    else {
        return;
    };
    if iframe_is_inside_its_own_child_context_document(scope, runtime_ptr, handle) {
        rv.set_null();
        return;
    }
    if iframe_has_inactive_child_context(unsafe { &*runtime_ptr }, handle) {
        rv.set_null();
        return;
    }
    if iframe_is_in_own_child_document(unsafe { &*runtime_ptr }, handle) {
        rv.set_null();
        return;
    }
    let runtime = unsafe { &*runtime_ptr };
    if iframe_uses_detached_content_cache(runtime, handle)
        || !runtime.dom_host().is_connected(handle)
    {
        if iframe_uses_detached_content_cache(runtime, handle)
            || disconnected_iframe_can_materialize_detached_content(runtime, handle)
        {
            match detached_iframe_content_window(scope, receiver) {
                Some(window) => rv.set(window.into()),
                None => rv.set_null(),
            }
        } else {
            rv.set_null();
        }
        return;
    }
    let runtime = unsafe { &mut *runtime_ptr };
    runtime.refresh_child_browsing_context(scope, handle);
    let exposes_same_origin_wrapper =
        runtime.child_browsing_context_is_same_origin_with_top(handle);
    let window = runtime.child_browsing_context_window_proxy_for_top(scope, handle);
    if window.is_some() {
        runtime.mark_child_browsing_context_window_wrapper_exposed_to_top(handle);
    }
    if exposes_same_origin_wrapper && window.is_some() {
        runtime.request_child_frame_realm_materialization(handle);
    }
    match window {
        Some(window) => {
            if runtime.child_browsing_context_is_same_origin_with_top(handle) {
                runtime.set_cached_detached_iframe_content_window(scope, handle, window);
            }
            rv.set(window.into());
        }
        None => rv.set_null(),
    }
}

/// 为 HTMLScriptElement 尚未实现业务语义的成员提供 receiver-safe 空实现。
/// 参数：scope、args 和 rv 分别为 V8 作用域、回调参数和返回槽。
/// 返回：合法 receiver 的 getter 返回 undefined，setter 不产生返回值。
/// 异常：receiver 不是 HTMLScriptElement 时由 receiver helper 抛出 TypeError。
fn script_stub_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if html_element_getter_receiver(scope, args.this(), "HTMLScriptElement", "stub", "script").is_some() {
        rv.set_undefined();
    }
}

fn script_stub_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let _ = html_element_setter_receiver(scope, args.this(), "HTMLScriptElement", "stub", "script");
}

