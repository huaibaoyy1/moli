//! body 与 frameset 上转给窗口的事件处理函数。
//!
//! 主文档的 `onload`、`onerror` 另见 `body_onload.rs`；子框架的全部存在宿主的子窗口登记表里。

use crate::{
    document_runtime::{DomHandle, EventTargetHandle},
    native_bridge::{JsContextHost, OwnerDispatchScope},
    util::v8_string,
};

use super::super::{element_attribute, element_attribute_names};
use super::shared::compile_event_attribute_handler;

/// 该事件的 `on*` 处理函数写在 body 上时是否实际属于窗口。
pub(crate) fn is_window_reflecting_body_event(event_type: &str) -> bool {
    matches!(
        event_type,
        "blur" | "focus" | "resize" | "scroll" | "afterprint" | "beforeprint" | "beforeunload" | "hashchange" | "languagechange" | "message" | "messageerror"
            | "offline" | "online" | "pagehide" | "pageshow" | "popstate" | "storage" | "unload"
    )
}

/// 节点是主文档里的 body 或 frameset，且该事件转给窗口。
pub(super) fn reflects_to_window(runtime: &JsContextHost, handle: DomHandle, event_type: &str) -> bool {
    is_window_reflecting_body_event(event_type)
        && super::is_body_or_frameset_element(runtime, handle)
        && runtime.dom_host().owner_document_handle(handle) == Some(runtime.document_handle())
}

/// body 或 frameset 的处理函数属于哪个窗口。
pub(super) enum BodyWindow {
    /// 不是 body 的这类事件，按普通元素处理。
    Element,
    Top,
    Child(DomHandle),
    /// 文档没有窗口：读为 null，写入无效。
    Detached,
}

/// `property` 为真时还包括只能用脚本属性转发、内容属性不生效的事件。
pub(super) fn body_window(runtime: &JsContextHost, handle: DomHandle, event_type: &str, property: bool) -> BodyWindow {
    let reflects = is_window_reflecting_body_event(event_type) || matches!(event_type, "load" | "error") || (property && matches!(event_type, "unhandledrejection" | "rejectionhandled"));
    if !reflects || !super::is_body_or_frameset_element(runtime, handle) {
        return BodyWindow::Element;
    }
    match runtime.owner_dispatch_scope_for_node(handle) {
        Some(OwnerDispatchScope::Top) => BodyWindow::Top,
        Some(OwnerDispatchScope::Child(child)) => BodyWindow::Child(child),
        Some(OwnerDispatchScope::LightweightPopup(_)) => BodyWindow::Element,
        None => BodyWindow::Detached,
    }
}

/// 解析器插入 body 时登记它写着的内容属性，等用到时再编译。
pub(super) fn mark_parser_inserted_attributes(runtime: &mut JsContextHost, handle: DomHandle) {
    for name in element_attribute_names(runtime, handle) {
        // `onerror` 由 body 访问器编译，但先后同样从这里算起。
        let reflects = |event_type: &&str| event_type.eq_ignore_ascii_case("error") && matches!(body_window(runtime, handle, "error", false), BodyWindow::Top) || reflects_to_window(runtime, handle, event_type);
        if let Some(event_type) = name.strip_prefix("on").filter(reflects)
            && let Some(callback_id) = runtime.mark_event_handler_attribute(EventTargetHandle::Window, event_type)
        {
            runtime.release_event_callback(callback_id);
        }
    }
}

/// 窗口当前的处理函数；只写了 body 内容属性时在此编译并登记。
pub(crate) fn window_reflecting_handler_value<'s>(scope: &mut v8::PinScope<'s, '_>, host_ptr: *mut JsContextHost, event_type: &str) -> Option<v8::Local<'s, v8::Value>> {
    if let Some(value) = unsafe { &*host_ptr }.registered_event_handler_property_value(scope, EventTargetHandle::Window, event_type) {
        return Some(value);
    }
    if !is_window_reflecting_body_event(event_type) {
        return None;
    }
    let handler = compile_window_body_event_attribute(scope, host_ptr, event_type)?;
    unsafe { &mut *host_ptr }.set_registered_event_handler_property(scope, EventTargetHandle::Window, event_type, Some(handler.into()));
    Some(handler.into())
}

/// 编译当前文档 body 或 frameset 上的 `on*` 内容属性。
pub(crate) fn compile_window_body_event_attribute<'s>(scope: &mut v8::PinScope<'s, '_>, host_ptr: *mut JsContextHost, event_type: &str) -> Option<v8::Local<'s, v8::Function>> {
    let runtime = unsafe { &*host_ptr };
    let body = runtime.dom_host().document_body_or_frameset_handle()?;
    let source = element_attribute(runtime, body, &format!("on{event_type}")).filter(|source| !source.is_empty())?;
    compile_body_window_event_handler(scope, host_ptr, body, event_type, &source)
}

/// 在当前 Realm 把 body 上的处理函数源码编译成函数；`onerror` 有五个参数。
pub(crate) fn compile_body_window_event_handler<'s>(scope: &mut v8::PinScope<'s, '_>, host_ptr: *mut JsContextHost, body: DomHandle, event_type: &str, source: &str) -> Option<v8::Local<'s, v8::Function>> {
    let names: &[&str] = if event_type == "error" { &["event", "source", "lineno", "colno", "error"] } else { &["event"] };
    let arguments = names.iter().map(|name| v8_string(scope, name)).collect::<Option<Vec<_>>>()?;
    let handler = compile_event_attribute_handler(scope, host_ptr, body, source, &arguments, &[])?;
    if let Some(name) = v8_string(scope, &format!("on{event_type}")) {
        handler.set_name(name);
    }
    Some(handler)
}
