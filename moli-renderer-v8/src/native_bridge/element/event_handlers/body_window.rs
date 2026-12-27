//! body 与 frameset 上转给窗口的事件处理函数。
//!
//! `onload`、`onerror` 另见 `body_onload.rs`。
//! shortcut: 只处理主文档, 子框架的 body 仍只转 `onload` 与 `onstorage`; 页面在 iframe 里依赖其余属性时补齐。

use crate::{
    document_runtime::{DomHandle, EventTargetHandle},
    native_bridge::JsContextHost,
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

/// 解析器插入 body 时登记它写着的内容属性，等用到时再编译。
pub(super) fn mark_parser_inserted_attributes(runtime: &mut JsContextHost, handle: DomHandle) {
    for name in element_attribute_names(runtime, handle) {
        if let Some(event_type) = name.strip_prefix("on").filter(|event_type| reflects_to_window(runtime, handle, event_type))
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
    unsafe { &mut *host_ptr }.set_registered_event_handler_property(scope, EventTargetHandle::Window, event_type, Some(handler));
    Some(handler.into())
}

/// 编译当前文档 body 或 frameset 上的 `on*` 内容属性。
pub(crate) fn compile_window_body_event_attribute<'s>(scope: &mut v8::PinScope<'s, '_>, host_ptr: *mut JsContextHost, event_type: &str) -> Option<v8::Local<'s, v8::Function>> {
    let runtime = unsafe { &*host_ptr };
    let body = runtime.dom_host().document_body_or_frameset_handle()?;
    let name = format!("on{event_type}");
    let source = element_attribute(runtime, body, &name).filter(|source| !source.is_empty())?;
    let event_argument = v8_string(scope, "event")?;
    let handler = compile_event_attribute_handler(scope, host_ptr, body, &source, &[event_argument], &[])?;
    if let Some(name) = v8_string(scope, &name) {
        handler.set_name(name);
    }
    Some(handler)
}
