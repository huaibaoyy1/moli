use super::shared::append_console_message;
use super::*;
use crate::{document_runtime::EventTargetHandle, native_bridge::JsContextHost};

mod accessors;
mod console;
mod error;
mod install;
mod promise;

pub(crate) use install::{clear_standalone_window_event_handlers, install_standalone_window_event_handlers};

/// `name` 是否为窗口的 `on*` 属性。
pub(crate) fn is_window_event_handler_property(name: &str) -> bool { WINDOW_EVENT_HANDLER_PROPERTIES.contains(&name) }

pub(crate) const WINDOW_EVENT_HANDLER_PROPERTIES: &[&str] = &[
    "onabort",
    "onafterprint",
    "onbeforeprint",
    "onbeforeunload",
    "onblur",
    "oncancel",
    "oncanplay",
    "oncanplaythrough",
    "onchange",
    "onclick",
    "onclose",
    "oncontextmenu",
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
    "onhashchange",
    "oninput",
    "oninvalid",
    "onkeydown",
    "onkeypress",
    "onkeyup",
    "onload",
    "onloadeddata",
    "onloadedmetadata",
    "onloadstart",
    "onmessage",
    "onmousedown",
    "onmousemove",
    "onmouseout",
    "onmouseover",
    "onmouseup",
    "onmousewheel",
    "onoffline",
    "ononline",
    "onpagehide",
    "onpageshow",
    "onpause",
    "onplay",
    "onplaying",
    "onpopstate",
    "onprogress",
    "onratechange",
    "onreset",
    "onresize",
    "onscroll",
    "onseeked",
    "onseeking",
    "onselect",
    "onstalled",
    "onstorage",
    "onsubmit",
    "onsuspend",
    "ontimeupdate",
    "onunhandledrejection",
    "onunload",
    "onvolumechange",
    "onwaiting",
    "onrejectionhandled",
];

pub(super) use accessors::{
    window_console_getter, window_event_getter, window_event_handler_getter_function,
    window_event_handler_setter_function, window_event_setter,
};
pub(super) use console::build_window_console_object;
pub(crate) use console::error_prepare_stack_trace_has_page_hook;
pub(super) use error::window_report_error_callback;
pub(crate) use error::{
    dispatch_window_error_event_with_details, dispatch_window_report_error_message,
};
pub(super) use install::install_window_global_accessors;
pub(crate) use promise::dispatch_window_promise_rejection_event;
