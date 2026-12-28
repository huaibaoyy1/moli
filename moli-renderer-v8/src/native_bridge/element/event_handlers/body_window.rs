//! body 与 frameset 上转给窗口的事件处理函数。
//!
//! 主文档的存在宿主事件登记表的窗口目标下；子框架的存在子窗口登记表里。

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
        "blur" | "error" | "focus" | "load" | "resize" | "scroll" | "afterprint" | "beforeprint" | "beforeunload" | "hashchange" | "languagechange" | "message" | "messageerror"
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
    let reflects = is_window_reflecting_body_event(event_type) || (property && matches!(event_type, "unhandledrejection" | "rejectionhandled"));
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

/// 解析器插入 body 或 frameset 时登记它写着的内容属性，与监听器的先后从这里算起。
pub(crate) fn initialize_parser_inserted_body_window_event_handlers(scope: &mut v8::PinScope<'_, '_>, host_ptr: *mut JsContextHost, handle: DomHandle) {
    let runtime = unsafe { &mut *host_ptr };
    if !super::is_body_or_frameset_element(runtime, handle) {
        return;
    }
    if let BodyWindow::Child(child) = body_window(runtime, handle, "load", false) {
        // 子框架的 Realm 已经建立时马上登记。
        for name in element_attribute_names(runtime, handle) {
            if let Some(event_type) = name.strip_prefix("on") {
                runtime.install_child_body_attribute_handler(scope, child, event_type);
            }
        }
        return;
    }
    mark_parser_inserted_attributes(runtime, handle);
}

/// 登记主文档 body 写着的内容属性，等用到时再编译。
fn mark_parser_inserted_attributes(runtime: &mut JsContextHost, handle: DomHandle) {
    for name in element_attribute_names(runtime, handle) {
        if let Some(event_type) = name.strip_prefix("on").filter(|event_type| reflects_to_window(runtime, handle, event_type))
            && let Some(callback_id) = runtime.mark_window_handler_body(handle, event_type)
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
    let runtime = unsafe { &mut *host_ptr };
    let body = runtime.window_handler_body(event_type).or_else(|| runtime.dom_host().document_body_or_frameset_handle())?;
    let source = element_attribute(runtime, body, &format!("on{event_type}")).filter(|source| !source.is_empty())?;
    // 编译出错会派发 error 事件，可能再次取这个处理函数；先记为空，避免重复编译。
    let position = runtime.begin_event_handler_compilation(EventTargetHandle::Window, event_type);
    let handler = compile_body_window_event_handler(scope, host_ptr, body, event_type, &source)?;
    unsafe { &mut *host_ptr }.restore_event_handler_position(EventTargetHandle::Window, event_type, position);
    unsafe { &mut *host_ptr }.set_registered_event_handler_property(scope, EventTargetHandle::Window, event_type, Some(handler.into()));
    Some(handler.into())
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
