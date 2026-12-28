use super::*;
use crate::{
    context_bootstrap::{
        CHILD_BROWSING_CONTEXT_HANDLE_SLOT, clear_event_composed_path, error_event_handler_arguments,
        mark_event_trusted, set_event_composed_path,
    },
    dom_parser::DOM_PARSER_FOREIGN_NODE_SLOT,
    util::{get_private_object, get_private_value, serialize_v8_iter_array},
};
use moli_webapi_declare::WebApiObject;
use std::collections::HashSet;

#[derive(WebApiObject)]
#[webapi(dictionary, data_properties, enumerable)]
struct HostErrorEventInitDeclaration<'scope> {
    cancelable: bool,
    bubbles: bool,
    message: v8::Local<'scope, v8::String>,
    filename: v8::Local<'scope, v8::String>,
    lineno: f64,
    colno: f64,
    error: v8::Local<'scope, v8::Value>,
}

#[derive(WebApiObject)]
#[webapi(dictionary, data_properties, enumerable)]
struct HostEventInitDeclaration {
    bubbles: bool,
    cancelable: bool,
}

#[derive(Clone)]
struct EventListenerEntry {
    id: u64,
    callback_id: crate::native_bridge::EventCallbackId,
    #[cfg(debug_assertions)]
    function_name: String,
    #[cfg(debug_assertions)]
    script_id: i32,
    #[cfg(debug_assertions)]
    script_url: Option<String>,
    #[cfg(debug_assertions)]
    line_number: Option<u32>,
    #[cfg(debug_assertions)]
    column_number: Option<u32>,
    capture: bool,
    once: bool,
    passive: bool,
    removed: bool,
}

pub(crate) struct EventListenerRegistration {
    callback_id: crate::native_bridge::EventCallbackId,
    #[cfg(debug_assertions)]
    function_name: String,
    #[cfg(debug_assertions)]
    script_id: i32,
    #[cfg(debug_assertions)]
    script_url: Option<String>,
    #[cfg(debug_assertions)]
    line_number: Option<u32>,
    #[cfg(debug_assertions)]
    column_number: Option<u32>,
    capture: bool,
    once: bool,
    passive: bool,
}

#[derive(Clone, Debug)]
#[cfg(feature = "devtools-protocol")]
pub(crate) struct EventListenerInspectorSnapshot {
    pub(crate) registration_id: u64,
    pub(crate) event_type: String,
    pub(crate) callback_id: crate::native_bridge::EventCallbackId,
    pub(crate) capture: bool,
    pub(crate) once: bool,
    pub(crate) passive: bool,
}

impl EventListenerRegistration {
    pub(crate) fn new<'s>(
        _scope: &mut v8::PinScope<'s, '_>,
        callback_id: crate::native_bridge::EventCallbackId,
        _callback: v8::Local<'s, v8::Object>,
        capture: bool,
        once: bool,
        passive: bool,
    ) -> Self {
        #[cfg(debug_assertions)]
        let (function_name, script_id, script_url, line_number, column_number) =
            v8::Local::<v8::Function>::try_from(_callback)
                .map(|listener| HostEventTargetRegistry::describe_listener(_scope, listener))
                .unwrap_or_else(|_| ("handleEvent".to_owned(), -1, None, None, None));
        Self {
            callback_id,
            #[cfg(debug_assertions)]
            function_name,
            #[cfg(debug_assertions)]
            script_id,
            #[cfg(debug_assertions)]
            script_url,
            #[cfg(debug_assertions)]
            line_number,
            #[cfg(debug_assertions)]
            column_number,
            capture,
            once,
            passive,
        }
    }
}

#[derive(Clone, Copy)]
enum EventHandlerPropertyEntry {
    Callback {
        callback_id: crate::native_bridge::EventCallbackId,
        registration_id: u64,
    },
    /// 写了 `on*` 内容属性但还没编译；只占住调用次序。
    Attribute { registration_id: u64 },
    Null,
}

impl EventHandlerPropertyEntry {
    fn registration_id(&self) -> Option<u64> {
        match self {
            Self::Callback { registration_id, .. } | Self::Attribute { registration_id } => Some(*registration_id),
            Self::Null => None,
        }
    }
}

enum EventHandlerPropertyValue {
    Callback(crate::native_bridge::EventCallbackId),
    Null,
}

pub(crate) struct HostEventTargetRegistry {
    listeners: HashMap<EventTargetHandle, HashMap<String, Vec<EventListenerEntry>>>,
    handler_properties: HashMap<EventTargetHandle, HashMap<String, EventHandlerPropertyEntry>>,
    /// 窗口各事件最近一次由哪个 body 或 frameset 的内容属性设置；该元素不必已接入文档。
    window_handler_bodies: HashMap<String, crate::document_runtime::DomHandle>,
    #[cfg(feature = "devtools-protocol")]
    event_type_registration_ids: HashMap<EventTargetHandle, HashMap<String, u64>>,
    next_listener_id: u64,
}

impl Default for HostEventTargetRegistry {
    fn default() -> Self {
        Self {
            listeners: HashMap::new(),
            handler_properties: HashMap::new(),
            window_handler_bodies: HashMap::new(),
            #[cfg(feature = "devtools-protocol")]
            event_type_registration_ids: HashMap::new(),
            next_listener_id: 1,
        }
    }
}

impl fmt::Debug for HostEventTargetRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HostEventTargetRegistry")
            .field("target_count", &self.listeners.len())
            .field(
                "handler_property_target_count",
                &self.handler_properties.len(),
            )
            .finish()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DispatchStatus {
    Continue,
    StopPropagation,
    StopImmediate,
}

pub(crate) fn invoke_prepared_event_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    invocation_target_in_shadow_tree: bool,
    event_type: &str,
    callback_name: &str,
    callback: crate::native_bridge::PreparedEventCallback,
    target: EventTargetHandle,
    event: v8::Local<'s, v8::Object>,
    arguments: &[v8::Local<'s, v8::Value>],
) -> Option<v8::Global<v8::Value>> {
    let receiver = event_target_receiver(scope, host_ptr, target, event);
    #[cfg(feature = "devtools-protocol")]
    let _dom_debugger_pause = unsafe { &*host_ptr }
        .schedule_dom_debugger_event_listener_pause_for_target(event_type, target);
    invoke_prepared_event_callback_with_receiver(
        scope,
        host_ptr,
        event_type,
        callback_name,
        callback,
        receiver,
        (!invocation_target_in_shadow_tree).then_some(event),
        arguments,
    )
}

#[allow(clippy::too_many_arguments)]
fn invoke_prepared_event_callback_with_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    event_type: &str,
    callback_name: &str,
    callback: crate::native_bridge::PreparedEventCallback,
    receiver: v8::Local<'s, v8::Value>,
    current_event: Option<v8::Local<'s, v8::Object>>,
    arguments: &[v8::Local<'s, v8::Value>],
) -> Option<v8::Global<v8::Value>> {
    let relevant_identity = callback.relevant_identity();
    let invocation = CallbackInvocation::new(
        callback.callback(scope),
        receiver,
        callback.relevant_context(scope),
        callback.incumbent_context(scope),
        callback.is_callable(),
        "handleEvent",
        arguments,
        current_event,
    )
    .with_execution_context_currentness(host_ptr, relevant_identity);
    match CallbackInvoker::invoke(
        scope,
        "event listener",
        "host event listener threw",
        crate::exception_reporting::CallbackExceptionLogLevel::Debug,
        callback_name,
        invocation,
    ) {
        CallbackInvocationOutcome::Returned(value) => Some(value),
        CallbackInvocationOutcome::Threw(report) => {
            report_event_callback_exception(
                scope,
                host_ptr,
                event_type,
                relevant_identity,
                None,
                &report,
            );
            None
        }
        CallbackInvocationOutcome::Retired => None,
    }
}

/// 调用目标上的 `on*` 处理函数。
///
/// 函数取自宿主登记表；元素或 body 只写了内容属性时在此编译并登记，不读取网页可见的 `on*` 属性。
/// 子窗口的处理函数由子窗口登记表派发，不经过这里。
fn invoke_event_handler_property<'s>(
    registry: &mut HostEventTargetRegistry,
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    target: EventTargetHandle,
    invocation_target_in_shadow_tree: bool,
    event_type: &str,
    event: v8::Local<'s, v8::Object>,
) {
    let Some(handler_name) = crate::native_bridge::element::handler_name_for_event(event_type) else {
        return;
    };
    let callback_id = match registry.event_handler_property_value(target, event_type) {
        Some(EventHandlerPropertyValue::Callback(callback_id)) => callback_id,
        Some(EventHandlerPropertyValue::Null) => return,
        None => {
            match target {
                EventTargetHandle::Node(handle) if crate::native_bridge::element::element_may_have_event_attribute(unsafe { &*host_ptr }, handle, &handler_name) => {
                    let Ok(object) = event_target_object(scope, host_ptr, target) else { return };
                    let _ = crate::native_bridge::element::node_event_handler_value(scope, host_ptr, handle, object, &handler_name);
                }
                EventTargetHandle::Window => {
                    let _ = crate::native_bridge::element::window_reflecting_handler_value(scope, host_ptr, event_type);
                }
                EventTargetHandle::Node(_) | EventTargetHandle::ChildWindow(_) => return,
            }
            let Some(EventHandlerPropertyValue::Callback(callback_id)) = registry.event_handler_property_value(target, event_type) else {
                return;
            };
            callback_id
        }
    };
    // 处理函数属性可以存任意对象，但只有函数会被调用。
    let Some(prepared) = unsafe { &*host_ptr }.prepare_event_callback(scope, callback_id).filter(|prepared| prepared.is_callable()) else {
        return;
    };

    let timing_started = moli_trace::cdp_nav_timing_enabled().then(Instant::now);
    let error_arguments = (target == EventTargetHandle::Window && event_type == "error").then(|| error_event_handler_arguments(scope, event)).flatten();
    let event_argument = [event.into()];
    let passive = crate::window_host::default_passive_value(unsafe { &*host_ptr }, target, event_type);
    set_event_internal_flag(scope, event, EVENT_PASSIVE_SLOT, passive);
    let returned = invoke_prepared_event_callback(
        scope,
        host_ptr,
        invocation_target_in_shadow_tree,
        event_type,
        &handler_name,
        prepared,
        target,
        event,
        error_arguments.as_ref().map_or(event_argument.as_slice(), |values| values.as_slice()),
    );
    set_event_internal_flag(scope, event, EVENT_PASSIVE_SLOT, false);
    if let Some(returned) = returned {
        let returned = v8::Local::new(scope, returned);
        // `window.onerror` 只有返回严格的 true 才取消，其余处理函数是返回严格的 false。
        let cancels = if error_arguments.is_some() { returned.is_true() } else { returned.is_false() };
        if cancels && !passive && crate::context_bootstrap::event_bool_attribute(scope, event, "cancelable") {
            let _ = crate::context_bootstrap::event_backing(scope, event).set(
                scope,
                v8str(scope, "defaultPrevented").into(),
                v8::Boolean::new(scope, true).into(),
            );
        }
    }
    if let Some(timing_started) = timing_started {
        tracing::info!(
            target: "moli_cdp_nav_timing",
            stage = "event_handler_property_invoked",
            event_type,
            handler_name,
            ?target,
            elapsed_ms = timing_started.elapsed().as_millis(),
        );
    }
}

/// 冒泡阶段：`on*` 处理函数与监听器按登记先后调用。
///
/// 处理函数第一次设为非空时占位，之后换成别的函数不改变位置。
fn call_bubble_listeners_with_handler<'s>(
    registry: &mut HostEventTargetRegistry,
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    target: EventTargetHandle,
    invocation_target_in_shadow_tree: bool,
    event_type: &str,
    event: v8::Local<'s, v8::Object>,
    at_target: bool,
) -> std::result::Result<DispatchStatus, String> {
    // 派发期间新登记的监听器不参与本次派发。
    let end = registry.next_listener_id;
    let position = registry.event_handler_position(target, event_type);
    if position > 0 {
        let status = registry.call_listeners_filtered(scope, host_ptr, target, invocation_target_in_shadow_tree, event_type, event, false, at_target, 0..position)?;
        if status == DispatchStatus::StopImmediate {
            return Ok(status);
        }
    }
    invoke_event_handler_property(registry, scope, host_ptr, target, invocation_target_in_shadow_tree, event_type, event);
    if event_internal_bool_flag(scope, event, EVENT_STOP_IMMEDIATE_SLOT) {
        return Ok(DispatchStatus::StopImmediate);
    }
    let status = registry.call_listeners_filtered(scope, host_ptr, target, invocation_target_in_shadow_tree, event_type, event, false, at_target, position..end)?;
    // 后半段没有监听器时上面直接返回 Continue，前面留下的停止传播标记要在这里认。
    if status == DispatchStatus::Continue && event_internal_bool_flag(scope, event, EVENT_STOP_PROPAGATION_SLOT) {
        return Ok(DispatchStatus::StopPropagation);
    }
    Ok(status)
}

fn call_event_target_listeners_filtered<'s>(
    registry: &mut HostEventTargetRegistry,
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    target: EventTargetHandle,
    invocation_target_in_shadow_tree: bool,
    event_type: &str,
    event: v8::Local<'s, v8::Object>,
    capture_only: bool,
    at_target: bool,
) -> std::result::Result<DispatchStatus, String> {
    if let EventTargetHandle::ChildWindow(target) = target {
        return Ok(
            unsafe { &mut *host_ptr }.call_child_window_event_path_listeners(
                scope,
                target,
                event_type,
                event,
                capture_only,
                at_target,
            ),
        );
    }
    if !capture_only {
        return call_bubble_listeners_with_handler(registry, scope, host_ptr, target, invocation_target_in_shadow_tree, event_type, event, at_target);
    }
    registry.call_listeners_filtered(
        scope,
        host_ptr,
        target,
        invocation_target_in_shadow_tree,
        event_type,
        event,
        capture_only,
        at_target,
        0..u64::MAX,
    )
}

fn event_target_is_current(host_ptr: *mut JsContextHost, target: EventTargetHandle) -> bool {
    match target {
        EventTargetHandle::ChildWindow(target) => {
            unsafe { &*host_ptr }.child_window_event_target_is_current(target)
        }
        EventTargetHandle::Window | EventTargetHandle::Node(_) => true,
    }
}

pub(crate) fn report_event_listener_exception<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    event_type: &str,
    handler: v8::Local<'s, v8::Function>,
    report: &V8ExceptionReport,
) {
    let relevant_identity = handler.get_creation_context(scope).and_then(|context| {
        unsafe { &*host_ptr }.window_execution_context_identity_for_v8_context(scope, context)
    });
    let child_handle = callback_error_window_handle(scope, handler);
    report_event_callback_exception(
        scope,
        host_ptr,
        event_type,
        relevant_identity,
        child_handle,
        report,
    );
}

pub(crate) fn report_event_callback_exception<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    event_type: &str,
    relevant_identity: Option<crate::native_bridge::WindowExecutionContextIdentity>,
    child_handle: Option<DomHandle>,
    report: &V8ExceptionReport,
) {
    if event_type == "error" {
        return;
    }

    let child_handle = child_handle.or_else(|| {
        relevant_identity.and_then(|identity| match identity.dispatch_scope() {
            crate::native_bridge::OwnerDispatchScope::Child(handle) => Some(handle),
            crate::native_bridge::OwnerDispatchScope::Top
            | crate::native_bridge::OwnerDispatchScope::LightweightPopup(_) => None,
        })
    });
    if let Some(handle) = child_handle {
        let event = {
            let host = unsafe { &mut *host_ptr };
            host.child_browsing_context_window_wrapper(scope, handle)
                .and_then(|window| event_listener_error_event_from_report(scope, window, report))
        };
        if let Some(event) = event {
            unsafe { &mut *host_ptr }.dispatch_child_window_event(scope, handle, "error", event);
            return;
        }
    }

    let error_value = report
        .exception
        .as_ref()
        .map(|exception| v8::Local::new(scope, exception));
    let _ = dispatch_window_error_event_with_details(
        scope,
        host_ptr,
        &report.summary,
        report.source.as_deref().unwrap_or(""),
        report.line.unwrap_or(0) as u32,
        report.column.unwrap_or(0) as u32,
        error_value,
    );
}

fn callback_error_window_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    callback: v8::Local<'s, v8::Function>,
) -> Option<DomHandle> {
    if let Some(handle) =
        get_private_value(scope, callback.into(), CALLBACK_ERROR_WINDOW_HANDLE_SLOT)
            .and_then(|value| dom_handle_from_value(scope, value))
    {
        return Some(handle);
    }
    let context = callback.get_creation_context(scope)?;
    let global = context.global(scope);
    if let Some(handle) = get_private_value(scope, global, CHILD_BROWSING_CONTEXT_HANDLE_SLOT)
        .and_then(|value| dom_handle_from_value(scope, value))
    {
        return Some(handle);
    }
    None
}

fn dom_handle_from_value(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> Option<DomHandle> {
    if let Ok(big) = v8::Local::<v8::BigInt>::try_from(value) {
        let (index, lossless) = big.u64_value();
        return lossless.then(|| DomHandle::new(index as usize));
    }
    let handle = value.number_value(scope)?;
    (handle.is_finite() && handle >= 0.0 && handle.fract() == 0.0)
        .then(|| DomHandle::new(handle as usize))
}

fn event_listener_error_event_from_report<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    report: &V8ExceptionReport,
) -> Option<v8::Local<'s, v8::Object>> {
    let error_value = report
        .exception
        .as_ref()
        .map(|exception| v8::Local::new(scope, exception))
        .unwrap_or_else(|| v8::null(scope).into());

    let message = v8_string(scope, &report.summary).unwrap_or_else(|| v8str(scope, ""));
    let filename = v8_string(scope, report.source.as_deref().unwrap_or(""))
        .unwrap_or_else(|| v8str(scope, ""));
    let init = HostErrorEventInitDeclaration::new(
        true,
        false,
        message,
        filename,
        report.line.unwrap_or(0) as f64,
        report.column.unwrap_or(0) as f64,
        error_value,
    )
    .bind(scope)
    .ok()?;

    crate::context_bootstrap::native_interface_constructor(scope, "ErrorEvent")
        .and_then(|constructor| {
            constructor.new_instance(scope, &[v8str(scope, "error").into(), init.into()])
        })
}
