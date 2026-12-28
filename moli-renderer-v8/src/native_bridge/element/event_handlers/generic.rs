use crate::{
    document_runtime::EventTargetHandle,
    util::{
        context_host_ptr_from_global_bridge, node_wrapper_from_handle, throw_type_error, v8_string,
        v8str,
    },
};

use super::super::super::node::{
    node_is_document, node_is_element, node_runtime_and_handle_from_object_or_detached,
};
use super::super::forms::form_associated_form_owner;
use super::super::{element_attribute, queue_text_track_load_if_needed};
use super::shared::compile_event_attribute_handler;

pub(crate) const GENERIC_EVENT_HANDLER_PROPERTIES: &[&str] = &[
    "onclick",
    "onauxclick",
    "onload",
    "onerror",
    "onfocus",
    "onblur",
    "onkeydown",
    "onkeyup",
    "onkeypress",
    "onmousedown",
    "onmouseup",
    "onmousemove",
    "onmouseover",
    "onmouseout",
    "onmouseenter",
    "onmouseleave",
    "ondblclick",
    "onpointerdown",
    "onpointerup",
    "onpointermove",
    "onpointerrawupdate",
    "onpointerover",
    "onpointerout",
    "onpointerenter",
    "onpointerleave",
    "onpointercancel",
    "ongotpointercapture",
    "onlostpointercapture",
    "ontouchstart",
    "ontouchend",
    "ontouchmove",
    "ontouchcancel",
    "onsubmit",
    "onreset",
    "onchange",
    "oninput",
    "oninvalid",
    "ondrag",
    "ondragstart",
    "ondragend",
    "ondragenter",
    "ondragleave",
    "ondragover",
    "ondrop",
    "oncopy",
    "oncut",
    "onpaste",
    "onscroll",
    "onscrollend",
    "onslotchange",
    "onresize",
    "onstorage",
    "onanimationstart",
    "onanimationend",
    "onanimationiteration",
    "onanimationcancel",
    "ontransitionstart",
    "ontransitionend",
    "ontransitionrun",
    "ontransitioncancel",
    "onwheel",
    "onbeforetoggle",
    "ontoggle",
    "oncontextmenu",
    "onselect",
    "onselectionchange",
    "onabort",
    "oncancel",
    "onclose",
    "onplay",
    "onpause",
    "onplaying",
    "onended",
    "onvolumechange",
    "onwaiting",
    "onseeking",
    "onseeked",
    "ontimeupdate",
    "onloadstart",
    "onprogress",
    "onstalled",
    "onsuspend",
    "oncanplay",
    "oncanplaythrough",
    "ondurationchange",
    "onemptied",
    "onloadeddata",
    "onloadedmetadata",
    "onratechange",
];

const SVG_ELEMENT_EVENT_HANDLER_PROPERTIES: &[&str] = &[
    "onabort", "onbeforeinput", "onbeforematch", "onbeforetoggle", "onblur",
    "oncancel", "oncanplay", "oncanplaythrough", "onchange", "onclick", "onclose",
    "oncommand", "oncontentvisibilityautostatechange", "oncontextlost", "oncontextmenu",
    "oncontextrestored", "oncuechange", "ondblclick", "ondrag", "ondragend", "ondragenter",
    "ondragleave", "ondragover", "ondragstart", "ondrop", "ondurationchange", "onemptied",
    "onended", "onerror", "onfocus", "onformdata", "oninput", "oninvalid", "onkeydown",
    "onkeypress", "onkeyup", "onload", "onloadeddata", "onloadedmetadata", "onloadstart",
    "onmousedown", "onmouseenter", "onmouseleave", "onmousemove", "onmouseout",
    "onmouseover", "onmouseup", "onmousewheel", "onpause", "onplay", "onplaying",
    "onprogress", "onratechange", "onreset", "onresize", "onscroll", "onscrollend",
    "onsecuritypolicyviolation",
    "onseeked", "onseeking", "onselect", "onslotchange", "onstalled", "onsubmit",
    "onsuspend", "ontimeupdate", "ontoggle", "onvolumechange", "onwaiting",
    "onwebkitanimationend", "onwebkitanimationiteration", "onwebkitanimationstart",
    "onwebkittransitionend", "onwheel", "onauxclick", "ongotpointercapture",
    "onlostpointercapture", "onpointerdown", "onpointermove", "onpointerup",
    "onpointercancel", "onpointerover", "onpointerout", "onpointerenter",
    "onpointerleave", "onselectstart", "onselectionchange", "onanimationcancel",
    "onanimationend", "onanimationiteration", "onanimationstart", "ontransitionrun",
    "ontransitionstart", "ontransitionend", "ontransitioncancel", "onbeforexrselect",
    "oncopy", "oncut", "onpaste",
];

const SVG_ELEMENT_LATE_EVENT_HANDLER_PROPERTIES: &[&str] =
    &["onscrollsnapchange", "onscrollsnapchanging"];
const SVG_ELEMENT_FINAL_EVENT_HANDLER_PROPERTIES: &[&str] = &["onpointerrawupdate"];

const DOCUMENT_EVENT_HANDLER_PROPERTIES: &[&str] = &[
    "onreadystatechange",
    "onpointerlockchange",
    "onpointerlockerror",
    "onbeforecopy",
    "onbeforecut",
    "onbeforepaste",
    "onfreeze",
    "onprerenderingchange",
    "onresume",
    "onsearch",
    "onvisibilitychange",
    "onfullscreenchange",
    "onfullscreenerror",
    "onwebkitfullscreenchange",
    "onwebkitfullscreenerror",
    "onabort",
    "onbeforeinput",
    "onbeforematch",
    "onbeforetoggle",
    "onblur",
    "oncancel",
    "oncanplay",
    "oncanplaythrough",
    "onchange",
    "onclick",
    "onclose",
    "oncommand",
    "oncontentvisibilityautostatechange",
    "oncontextlost",
    "oncontextmenu",
    "oncontextrestored",
    "oncuechange",
    "ondblclick",
    "ondrag",
    "ondragend",
    "ondragenter",
    "ondragleave",
    "ondragover",
    "ondragstart",
    "ondrop",
    "ondurationchange",
    "onemptied",
    "onended",
    "onerror",
    "onfocus",
    "onformdata",
    "oninput",
    "oninvalid",
    "onkeydown",
    "onkeypress",
    "onkeyup",
    "onload",
    "onloadeddata",
    "onloadedmetadata",
    "onloadstart",
    "onmousedown",
    "onmouseenter",
    "onmouseleave",
    "onmousemove",
    "onmouseout",
    "onmouseover",
    "onmouseup",
    "onmousewheel",
    "onpause",
    "onplay",
    "onplaying",
    "onprogress",
    "onratechange",
    "onreset",
    "onresize",
    "onscroll",
    "onscrollend",
    "onsecuritypolicyviolation",
    "onseeked",
    "onseeking",
    "onselect",
    "onslotchange",
    "onstalled",
    "onsubmit",
    "onsuspend",
    "ontimeupdate",
    "ontoggle",
    "onvolumechange",
    "onwaiting",
    "onwebkitanimationend",
    "onwebkitanimationiteration",
    "onwebkitanimationstart",
    "onwebkittransitionend",
    "onwheel",
    "onauxclick",
    "ongotpointercapture",
    "onlostpointercapture",
    "onpointerdown",
    "onpointermove",
    "onpointerup",
    "onpointercancel",
    "onpointerover",
    "onpointerout",
    "onpointerenter",
    "onpointerleave",
    "onselectstart",
    "onselectionchange",
    "onanimationcancel",
    "onanimationend",
    "onanimationiteration",
    "onanimationstart",
    "ontransitionrun",
    "ontransitionstart",
    "ontransitionend",
    "ontransitioncancel",
    "onbeforexrselect",
    "oncopy",
    "oncut",
    "onpaste",
    "onpointerrawupdate",
    "onscrollsnapchange",
    "onscrollsnapchanging",
];

#[derive(Clone, Copy)]
pub(crate) enum GlobalEventHandlerOwner {
    Document,
    Element,
}

pub(crate) fn install_global_event_handler_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    owner: GlobalEventHandlerOwner,
) {
    if matches!(owner, GlobalEventHandlerOwner::Element) {
        install_event_handler_properties(
            scope,
            template,
            owner,
            GENERIC_EVENT_HANDLER_PROPERTIES,
            &[],
        );
    }
}

pub(crate) fn install_document_event_handler_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    install_event_handler_properties(
        scope,
        template,
        GlobalEventHandlerOwner::Document,
        DOCUMENT_EVENT_HANDLER_PROPERTIES,
        &[],
    );
}

pub(crate) fn install_svg_element_event_handler_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    install_event_handler_properties(
        scope,
        template,
        GlobalEventHandlerOwner::Element,
        SVG_ELEMENT_EVENT_HANDLER_PROPERTIES,
        &[],
    );
}

pub(crate) fn install_svg_element_late_event_handler_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    install_event_handler_properties(
        scope,
        template,
        GlobalEventHandlerOwner::Element,
        SVG_ELEMENT_LATE_EVENT_HANDLER_PROPERTIES,
        &[],
    );
}

pub(crate) fn install_svg_element_final_event_handler_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    install_event_handler_properties(
        scope,
        template,
        GlobalEventHandlerOwner::Element,
        SVG_ELEMENT_FINAL_EVENT_HANDLER_PROPERTIES,
        &[],
    );
}

fn install_event_handler_properties<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    owner: GlobalEventHandlerOwner,
    properties: &'static [&'static str],
    owner_properties: &'static [&'static str],
) {
    let prototype = template.prototype_template(scope);
    for name in properties
        .iter()
        .chain(owner_properties)
    {
        // Document does not include WindowEventHandlers, which owns `onstorage`.
        if matches!(owner, GlobalEventHandlerOwner::Document) && *name == "onstorage" {
            continue;
        }
        let data = v8str(scope, name).into();
        let (getter, setter) = match owner {
            GlobalEventHandlerOwner::Document => (
                v8::FunctionTemplate::builder(document_event_handler_getter_function)
                    .data(data)
                    .length(0)
                    .build(scope),
                v8::FunctionTemplate::builder(document_event_handler_setter_function)
                    .data(data)
                    .length(1)
                    .build(scope),
            ),
            GlobalEventHandlerOwner::Element => (
                v8::FunctionTemplate::builder(node_event_handler_getter_function)
                    .data(data)
                    .length(0)
                    .build(scope),
                v8::FunctionTemplate::builder(node_event_handler_setter_function)
                    .data(data)
                    .length(1)
                    .build(scope),
            ),
        };
        if let Some(function_name) = v8_string(scope, &format!("get {name}")) {
            getter.set_class_name(function_name);
        }
        if let Some(function_name) = v8_string(scope, &format!("set {name}")) {
            setter.set_class_name(function_name);
        }
        // 访问器函数在 Chrome 里没有自己的 `prototype`。
        getter.remove_prototype();
        setter.remove_prototype();
        prototype.set_accessor_property(
            v8str(scope, name).into(),
            Some(getter),
            Some(setter),
            v8::PropertyAttribute::NONE,
        );
    }
}

pub(in crate::native_bridge::element) fn event_handler_property_value_for_target<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut super::super::super::JsContextHost,
    target: EventTargetHandle,
    data: v8::Local<'s, v8::Value>,
) -> v8::Local<'s, v8::Value> {
    let Some(handler_name) = event_handler_name_from_data(scope, data) else {
        return v8::null(scope).into();
    };
    let Some(event_type) = handler_event_type(&handler_name) else {
        return v8::null(scope).into();
    };
    unsafe { &*runtime_ptr }
        .registered_event_handler_property_value(scope, target, event_type)
        .unwrap_or_else(|| v8::null(scope).into())
}

pub(in crate::native_bridge::element) fn set_event_handler_property_for_target<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut super::super::super::JsContextHost,
    target: EventTargetHandle,
    data: v8::Local<'s, v8::Value>,
    value: v8::Local<'s, v8::Value>,
) {
    let Some(handler_name) = event_handler_name_from_data(scope, data) else {
        return;
    };
    let Some(event_type) = handler_event_type(&handler_name) else {
        return;
    };
    let handler = v8::Local::<v8::Object>::try_from(value).ok();
    unsafe { &mut *runtime_ptr }
        .set_registered_event_handler_property(scope, target, event_type, handler);
}

pub(crate) fn document_event_handler_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(handler_name) = event_handler_name_from_data(scope, args.data()) else {
        rv.set_undefined();
        return;
    };
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        handle_invalid_event_handler_receiver(scope, &mut rv, &handler_name);
        return;
    };
    if !node_is_document(unsafe { &*runtime_ptr }, handle) {
        handle_invalid_event_handler_receiver(scope, &mut rv, &handler_name);
        return;
    }
    rv.set(event_handler_property_value_for_target(
        scope,
        runtime_ptr,
        EventTargetHandle::Node(handle),
        args.data(),
    ));
}

pub(crate) fn document_event_handler_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(handler_name) = event_handler_name_from_data(scope, args.data()) else {
        rv.set_undefined();
        return;
    };
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        handle_invalid_event_handler_receiver(scope, &mut rv, &handler_name);
        return;
    };
    if !node_is_document(unsafe { &*runtime_ptr }, handle) {
        handle_invalid_event_handler_receiver(scope, &mut rv, &handler_name);
        return;
    }
    set_event_handler_property_for_target(
        scope,
        runtime_ptr,
        EventTargetHandle::Node(handle),
        args.data(),
        args.get(0),
    );
    rv.set_undefined();
}

pub(crate) fn node_event_handler_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(handler_name) = event_handler_name_from_data(scope, args.data()) else {
        rv.set_null();
        return;
    };
    let object = args.this();
    let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object_or_detached(scope, object)
    else {
        handle_invalid_event_handler_receiver(scope, &mut rv, &handler_name);
        return;
    };
    if !node_is_element(unsafe { &*runtime_ptr }, handle) {
        handle_invalid_event_handler_receiver(scope, &mut rv, &handler_name);
        return;
    }
    if let Some(event_type) = handler_event_type(&handler_name) {
        use super::body_window::BodyWindow;
        let value = match super::body_window::body_window(unsafe { &*runtime_ptr }, handle, event_type, true) {
            BodyWindow::Element => None,
            BodyWindow::Top => Some(super::body_window::window_reflecting_handler_value(scope, runtime_ptr, event_type)),
            BodyWindow::Child(child) => Some(unsafe { &mut *runtime_ptr }.child_window_handler_value(scope, child, &handler_name)),
            BodyWindow::Detached => Some(None),
        };
        if let Some(value) = value {
            rv.set(value.unwrap_or_else(|| v8::null(scope).into()));
            return;
        }
    }
    let value = node_event_handler_value(scope, runtime_ptr, handle, object, &handler_name);
    rv.set(value.unwrap_or_else(|| v8::null(scope).into()));
}

/// 元素自己的事件处理函数；只写了内容属性时在元素所属 Realm 编译并登记。
///
/// 访问器与事件派发共用，派发时不必读取网页可改写的 `on*` 属性。`object` 是该元素的包装对象。
pub(crate) fn node_event_handler_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut crate::native_bridge::JsContextHost,
    handle: crate::document_runtime::DomHandle,
    object: v8::Local<'s, v8::Object>,
    handler_name: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    if let Some(event_type) = handler_event_type(handler_name)
        && let Some(host_ptr) = context_host_ptr_from_global_bridge(scope)
        && let Some(current) = unsafe { &*host_ptr }.registered_event_handler_property_value(
            scope,
            EventTargetHandle::Node(handle),
            event_type,
        )
    {
        return Some(current);
    }
    if !handler_name.starts_with("on") {
        return None;
    }
    let source = element_attribute(unsafe { &*runtime_ptr }, handle, handler_name).filter(|source| !source.is_empty())?;
    let target_context = node_event_handler_target_context(scope, runtime_ptr, handle)?;
    let handler = if target_context == scope.get_current_context() {
        compile_node_event_attribute_handler(
            scope,
            runtime_ptr,
            handle,
            object,
            handler_name,
            &source,
        )
        .map(|handler| v8::Global::new(scope, handler))
    } else {
        let object = v8::Global::new(scope, object);
        let target_scope = &mut v8::ContextScope::new(scope, target_context);
        let object = v8::Local::new(target_scope, &object);
        compile_node_event_attribute_handler(
            target_scope,
            runtime_ptr,
            handle,
            object,
            handler_name,
            &source,
        )
        .map(|handler| v8::Global::new(target_scope, handler))
    };
    handler.map(|handler| v8::Local::new(scope, &handler).into())
}

fn node_event_handler_target_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut crate::native_bridge::JsContextHost,
    handle: crate::document_runtime::DomHandle,
) -> Option<v8::Local<'s, v8::Context>> {
    let runtime = unsafe { &*runtime_ptr };
    let owner_document = runtime.dom_host().owner_document_handle(handle)?;
    let dispatch_scope = if owner_document == runtime.dom_host().document_handle() {
        crate::native_bridge::OwnerDispatchScope::Top
    } else {
        crate::native_bridge::OwnerDispatchScope::Child(
            runtime.child_browsing_context_host_for_document_handle(owner_document)?,
        )
    };
    let owner = runtime.current_window_execution_context_owner(dispatch_scope)?;
    runtime
        .window_execution_context(scope, owner, dispatch_scope)
        .map(|(_, context)| context)
}

fn compile_node_event_attribute_handler<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut crate::native_bridge::JsContextHost,
    handle: crate::document_runtime::DomHandle,
    object: v8::Local<'s, v8::Object>,
    handler_name: &str,
    source: &str,
) -> Option<v8::Local<'s, v8::Function>> {
    let event_argument = v8_string(scope, "event")?;
    let global = scope.get_current_context().global(scope);
    let mut context_extensions = Vec::with_capacity(3);
    if let Some(document) = global
        .get(scope, v8str(scope, "document").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        context_extensions.push(document);
    }
    if let Some(form_owner) = form_associated_form_owner(unsafe { &*runtime_ptr }, handle)
        .and_then(|form_owner| node_wrapper_from_handle(scope, form_owner))
    {
        context_extensions.push(form_owner);
    }
    context_extensions.push(object);

    let handler = compile_event_attribute_handler(
        scope,
        runtime_ptr,
        handle,
        source,
        &[event_argument],
        &context_extensions,
    );
    if let Some(handler) = handler {
        if let Some(name) = v8_string(scope, handler_name) {
            handler.set_name(name);
        }
        if let Some(event_type) = handler_event_type(handler_name)
            && let Some(host_ptr) = context_host_ptr_from_global_bridge(scope)
        {
            let target_context = scope.get_current_context();
            unsafe { &mut *host_ptr }.set_registered_content_attribute_event_handler_property(
                scope,
                EventTargetHandle::Node(handle),
                event_type,
                Some(handler.into()),
                target_context,
            );
        }
        Some(handler)
    } else {
        if let Some(event_type) = handler_event_type(handler_name)
            && let Some(host_ptr) = context_host_ptr_from_global_bridge(scope)
        {
            let target_context = scope.get_current_context();
            unsafe { &mut *host_ptr }.set_registered_content_attribute_event_handler_property(
                scope,
                EventTargetHandle::Node(handle),
                event_type,
                None,
                target_context,
            );
        }
        None
    }
}

pub(crate) fn node_event_handler_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(handler_name) = event_handler_name_from_data(scope, args.data()) else {
        rv.set_undefined();
        return;
    };
    let object = args.this();
    let value = args.get(0);
    let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object_or_detached(scope, object)
    else {
        handle_invalid_event_handler_receiver(scope, &mut rv, &handler_name);
        return;
    };
    if !node_is_element(unsafe { &*runtime_ptr }, handle) {
        handle_invalid_event_handler_receiver(scope, &mut rv, &handler_name);
        return;
    }
    if let Some(event_type) = handler_event_type(&handler_name) {
        use super::body_window::BodyWindow;
        let handler = v8::Local::<v8::Object>::try_from(value).ok();
        match super::body_window::body_window(unsafe { &*runtime_ptr }, handle, event_type, true) {
            BodyWindow::Element => {}
            BodyWindow::Top => return unsafe { &mut *runtime_ptr }.set_registered_event_handler_property(scope, EventTargetHandle::Window, event_type, handler),
            BodyWindow::Child(child) => {
                let context = handler.and_then(|handler| handler.get_creation_context(scope)).unwrap_or_else(|| scope.get_current_context());
                return unsafe { &mut *runtime_ptr }.set_child_window_event_handler_property(scope, child, &handler_name, handler, context);
            }
            BodyWindow::Detached => return,
        }
        if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
            unsafe { &mut *host_ptr }.set_registered_event_handler_property(
                scope,
                EventTargetHandle::Node(handle),
                event_type,
                handler,
            );
        }
    }
    if matches!(handler_name.as_str(), "onload" | "onerror")
        && unsafe { &*runtime_ptr }
            .dom_host()
            .is_html_element_named(handle, "track")
    {
        queue_text_track_load_if_needed(scope, runtime_ptr, handle);
    }
    rv.set_undefined();
}

fn event_handler_name_from_data<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    data: v8::Local<'s, v8::Value>,
) -> Option<String> {
    v8::Local::<v8::String>::try_from(data)
        .ok()
        .map(|name| name.to_rust_string_lossy(scope))
}

/// 元素是否带有非空的事件处理内容属性，例如 `onload="…"`；只查 DOM，不执行网页代码。body 上转给窗口的不算。
pub(crate) fn element_may_have_event_attribute(runtime: &super::super::super::JsContextHost, handle: crate::document_runtime::DomHandle, handler_name: &str) -> bool {
    element_attribute(runtime, handle, handler_name).is_some_and(|source| !source.is_empty())
        && !handler_event_type(handler_name).is_some_and(|event_type| !matches!(super::body_window::body_window(runtime, handle, event_type, false), super::body_window::BodyWindow::Element))
}

/// `on*` 属性对应的事件类型；四个旧式前缀事件的类型含大写字母。
pub(crate) fn handler_event_type(name: &str) -> Option<&str> {
    match name {
        "onwebkitanimationstart" => Some("webkitAnimationStart"),
        "onwebkitanimationiteration" => Some("webkitAnimationIteration"),
        "onwebkitanimationend" => Some("webkitAnimationEnd"),
        "onwebkittransitionend" => Some("webkitTransitionEnd"),
        _ => name.strip_prefix("on").filter(|event_type| !event_type.is_empty()),
    }
}

/// 某类事件对应的 `on*` 属性名；事件类型区分大小写，`Click` 之类没有对应属性。
pub(crate) fn handler_name_for_event(event_type: &str) -> Option<String> {
    let name = format!("on{}", event_type.to_ascii_lowercase());
    (handler_event_type(&name) == Some(event_type)).then_some(name)
}

fn legacy_lenient_this_event_handler(name: &str) -> bool {
    matches!(name, "onmouseenter" | "onmouseleave" | "onreadystatechange")
}

fn handle_invalid_event_handler_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    rv: &mut v8::ReturnValue<'s, v8::Value>,
    handler_name: &str,
) {
    if legacy_lenient_this_event_handler(handler_name) {
        rv.set_undefined();
    } else {
        throw_type_error(scope, "Illegal invocation");
    }
}

pub(super) fn invalidate_node_event_attribute_handler(
    runtime: &mut super::super::super::JsContextHost,
    handle: crate::document_runtime::DomHandle,
    name: &str,
) {
    let normalized_name = name.to_ascii_lowercase();
    let Some(event_type) = handler_event_type(&normalized_name) else {
        return;
    };
    if let super::body_window::BodyWindow::Child(child) = super::body_window::body_window(runtime, handle, event_type, false) {
        runtime.reset_child_body_attribute_handler(child, event_type);
        return;
    }
    let target = EventTargetHandle::Node(handle);
    let retired = if element_may_have_event_attribute(runtime, handle, &normalized_name) {
        runtime.mark_event_handler_attribute(target, event_type)
    } else {
        runtime.clear_event_handler_property(target, event_type)
    };
    if let Some(callback_id) = retired {
        runtime.release_event_callback(callback_id);
    }
}

/// 参数scope/receiver交由真实事件handler校验；返回true，让LegacyLenientThis由原回调处理，无额外错误；仅三个遗留事件属性使用。
pub(crate) fn legacy_event_handler_receiver(_scope: &mut v8::PinScope<'_, '_>, _receiver: v8::Local<'_, v8::Object>) -> bool { true }
