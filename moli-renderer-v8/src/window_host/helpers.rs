
fn collect_timer_extra_args(
    scope: &mut v8::PinScope<'_, '_>,
    args: &v8::FunctionCallbackArguments<'_>,
) -> Vec<v8::Global<v8::Value>> {
    (2..args.length())
        .map(|i| v8::Global::new(scope, args.get(i)))
        .collect()
}

fn parse_scroll_coordinates(
    scope: &mut v8::PinScope<'_, '_>,
    args: &v8::FunctionCallbackArguments<'_>,
    fallback_x: f64,
    fallback_y: f64,
) -> (f64, f64) {
    if args.length() > 0
        && args.get(0).is_object()
        && !args.get(0).is_function()
        && let Some(options) = args.get(0).to_object(scope)
    {
        let x = options
            .get(scope, v8str(scope, "left").into())
            .or_else(|| options.get(scope, v8str(scope, "x").into()))
            .and_then(|value| value.number_value(scope))
            .unwrap_or(fallback_x);
        let y = options
            .get(scope, v8str(scope, "top").into())
            .or_else(|| options.get(scope, v8str(scope, "y").into()))
            .and_then(|value| value.number_value(scope))
            .unwrap_or(fallback_y);
        return (x, y);
    }

    let x = args.get(0).number_value(scope).unwrap_or(fallback_x);
    let y = args.get(1).number_value(scope).unwrap_or(fallback_y);
    (x, y)
}

fn scroll_x<'s>(scope: &mut v8::PinScope<'s, '_>, global: v8::Local<'s, v8::Object>) -> f64 {
    get_private_value(scope, global, WINDOW_SCROLL_X_SLOT)
        .and_then(|value| value.number_value(scope))
        .unwrap_or(0.0)
}

fn scroll_y<'s>(scope: &mut v8::PinScope<'s, '_>, global: v8::Local<'s, v8::Object>) -> f64 {
    get_private_value(scope, global, WINDOW_SCROLL_Y_SLOT)
        .and_then(|value| value.number_value(scope))
        .unwrap_or(0.0)
}

fn set_scroll_position<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    x: f64,
    y: f64,
) -> bool {
    let x = x.max(0.0);
    let y = y.max(0.0);
    if scroll_x(scope, global) == x && scroll_y(scope, global) == y {
        return false;
    }
    let scroll_x = v8::Number::new(scope, x);
    set_private_value(scope, global, WINDOW_SCROLL_X_SLOT, scroll_x.into());
    let scroll_y = v8::Number::new(scope, y);
    set_private_value(scope, global, WINDOW_SCROLL_Y_SLOT, scroll_y.into());
    true
}

pub(crate) fn dispatch_document_event_for_handle(
    scope: &mut v8::PinScope<'_, '_>,
    host_ptr: *mut JsContextHost,
    document_handle: DomHandle,
    event_type: &str,
) -> bool {
    let runtime = unsafe { &mut *host_ptr };
    let Some(event_ctor) = crate::context_bootstrap::native_interface_constructor(scope, "Event")
    else {
        return false;
    };
    let Some(event_type_str) = v8_string(scope, event_type) else {
        return false;
    };
    let (bubbles, cancelable) = super::host::host_event_defaults(event_type);
    let init = WindowDocumentEventInitDeclaration::new(bubbles, cancelable)
        .bind(scope)
        .expect("window document event init declaration should bind");
    let Some(event) = event_ctor.new_instance(scope, &[event_type_str.into(), init.into()]) else {
        return false;
    };
    // A listener exception is reported by the public-dispatch boundary, but
    // does not mean that the Document or event target disappeared. The
    // rendering update must still continue its pending event list and finish
    // the host-task checkpoint.
    let _ = runtime.dispatch_public_event_best_effort(
        scope,
        host_ptr,
        EventTargetHandle::Node(document_handle),
        event,
        "rendering-update document event",
    );
    true
}

fn parse_timer_delay_ms<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    prefix: &'static str,
) -> u32 {
    webidl::timer_milliseconds_arg(scope, args, 1, prefix)
}

fn parse_idle_callback_timeout_ms(
    scope: &mut v8::PinScope<'_, '_>,
    options: Option<v8::Local<'_, v8::Value>>,
) -> Option<u32> {
    let Ok(options) = v8::Local::<v8::Object>::try_from(options?) else {
        return None;
    };
    let timeout = options.get(scope, v8str(scope, "timeout").into())?;
    if timeout.is_null_or_undefined() {
        return None;
    }
    let raw = timeout.number_value(scope).unwrap_or(0.0);
    if !raw.is_finite() || raw <= 0.0 {
        return Some(0);
    }
    Some(raw.min(u32::MAX as f64) as u32)
}

/// 下一帧的时间；同一帧内多次请求得到同一个值，动画更新与 `requestAnimationFrame` 因此落在同一帧。
pub(crate) fn next_animation_frame_time(scope: &mut v8::PinScope<'_, '_>, now: f64) -> f64 {
    let global = scope.get_current_context().global(scope);
    if let Some(timestamp) = get_private_value(scope, global, WINDOW_PENDING_ANIMATION_FRAME_TIMESTAMP_SLOT)
        .and_then(|value| value.number_value(scope))
        .filter(|timestamp| *timestamp > now)
    {
        return timestamp;
    }
    let timestamp = now + ANIMATION_FRAME_INTERVAL_MS;
    let value = v8::Number::new(scope, timestamp);
    set_private_value(scope, global, WINDOW_PENDING_ANIMATION_FRAME_TIMESTAMP_SLOT, value.into());
    timestamp
}

pub(crate) fn finish_animation_frame_callback_batch(
    scope: &mut v8::PinScope<'_, '_>,
    timestamp: f64,
) {
    crate::context_bootstrap::remember_animation_frame_time(scope, timestamp);
    let global = scope.get_current_context().global(scope);
    let pending_timestamp =
        get_private_value(scope, global, WINDOW_PENDING_ANIMATION_FRAME_TIMESTAMP_SLOT)
            .and_then(|value| value.number_value(scope));
    if pending_timestamp == Some(timestamp) {
        set_private_value(
            scope,
            global,
            WINDOW_PENDING_ANIMATION_FRAME_TIMESTAMP_SLOT,
            v8::undefined(scope).into(),
        );
    }
    crate::context_bootstrap::update_animations_for_frame(scope, timestamp);
}

const IDLE_DEADLINE_MONOTONIC_SLOT: &str = "__moliIdleDeadlineMonotonic";

pub(crate) fn build_window_idle_deadline<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    did_timeout: bool,
) -> Option<v8::Local<'s, v8::Object>> {
    let now_ms = current_time_ms();
    let deadline_ms = if did_timeout {
        now_ms
    } else {
        now_ms + IDLE_CALLBACK_BUDGET_MS
    };
    let time_origin_ms = current_performance_time_origin(scope);
    let deadline = IdleDeadlineDeclaration::new(deadline_ms, time_origin_ms, did_timeout)
        .bind(scope)
        .ok()?;
    let now = moli_v8_platform::current_clock().map_or_else(moli_time::monotonic_clock_micros, |clock| clock.now_monotonic_micros());
    let at = now.saturating_add(if did_timeout { 0 } else { (IDLE_CALLBACK_BUDGET_MS * 1000.0) as i64 });
    let at = v8::BigInt::new_from_i64(scope, at);
    set_private_value(scope, deadline, IDLE_DEADLINE_MONOTONIC_SLOT, at.into());
    crate::context_bootstrap::cache_performance_isolated_capability(scope, deadline);
    Some(deadline)
}

pub(crate) fn install_idle_deadline_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    IdleDeadlinePrototypeDeclaration::initialize_prototype_template(
        scope,
        template.prototype_template(scope),
    );
}

fn idle_deadline_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    if web_api_interfaces::IdleDeadline::is_instance(scope, receiver) {
        return Some(receiver);
    }
    throw_type_error(scope, "Illegal invocation");
    None
}

fn window_idle_deadline_did_timeout_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(deadline) = idle_deadline_receiver(scope, args.this()) else {
        return;
    };
    let did_timeout = get_private_value(scope, deadline, IDLE_DEADLINE_DID_TIMEOUT_SLOT)
        .is_some_and(|value| value.boolean_value(scope));
    rv.set_bool(did_timeout);
}

fn window_idle_deadline_time_remaining_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(deadline) = idle_deadline_receiver(scope, args.this()) else {
        return;
    };
    let remaining_ms = get_private_value(scope, deadline, IDLE_DEADLINE_MONOTONIC_SLOT)
        .and_then(|value| v8::Local::<v8::BigInt>::try_from(value).ok())
        .map_or(0.0, |value| crate::context_bootstrap::dom_time_remaining_millis(scope, deadline, value.i64_value().0));
    rv.set(v8::Number::new(scope, remaining_ms).into());
}

pub(crate) fn current_time_ms() -> f64 {
    moli_v8_platform::current_clock().map_or_else(moli_time::unix_epoch_millis, |clock| clock.now_epoch_millis())
}

fn dom_handle_from_marker_value(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> Option<crate::document_runtime::DomHandle> {
    if let Ok(big) = v8::Local::<v8::BigInt>::try_from(value) {
        let (index, lossless) = big.u64_value();
        return lossless.then(|| crate::document_runtime::DomHandle::new(index as usize));
    }
    value
        .number_value(scope)
        .filter(|value| value.is_finite() && *value >= 0.0 && value.fract() == 0.0)
        .map(|value| crate::document_runtime::DomHandle::new(value as usize))
}

fn event_target_handle_from_this<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    host_ptr: *mut JsContextHost,
    host: &JsContextHost,
) -> Option<EventTargetHandle> {
    event_target_handle_from_object(scope, args.this(), host_ptr, host)
}

/// 解析原生派发目标；参数为scope/receiver和所属host，返回内部目标或None；不调用页面属性，跨owner对象不接受。
fn event_target_handle_from_object<'s>(scope: &mut v8::PinScope<'s, '_>, this: v8::Local<'s, v8::Object>, host_ptr: *mut JsContextHost, host: &JsContextHost) -> Option<EventTargetHandle> {
    let global = scope.get_current_context().global(scope);
    if this.strict_equals(global.into()) {
        return Some(EventTargetHandle::Window);
    }
    if context_host_ptr_from_window_object(scope, this) == Some(host_ptr) {
        return Some(EventTargetHandle::Window);
    }

    if let Some(handle) =
        crate::native_bridge::document::detached_native_handle_for_runtime(scope, host_ptr, this)
    {
        return Some(EventTargetHandle::Node(handle));
    }
    if let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object(scope, this)
        && runtime_ptr == host_ptr
        && host.dom_host().node(handle).is_some()
    {
        return Some(EventTargetHandle::Node(handle));
    }

    None
}

fn child_window_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<crate::document_runtime::DomHandle> {
    // A borrowed method can receive another realm's global Window as well as a
    // bridge wrapper. Check its native brand, independent of the callee realm.
    if !crate::web_api_interfaces::Window::is_instance(scope, object) {
        return None;
    }
    object_child_window_handle(scope, object)
}

fn object_child_window_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<crate::document_runtime::DomHandle> {
    get_private_value(scope, object, WINDOW_CHILD_CONTEXT_HANDLE_SLOT)
        .and_then(|value| dom_handle_from_marker_value(scope, value))
}

fn window_message_endpoint_from_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<PendingWindowMessageEndpoint> {
    let global = scope.get_current_context().global(scope);
    if object.strict_equals(global.into()) {
        return Some(
            object_child_window_handle(scope, object)
                .map(PendingWindowMessageEndpoint::ChildWindow)
                .unwrap_or(PendingWindowMessageEndpoint::TopWindow),
        );
    }
    if let Some(context) = object.get_creation_context(scope)
        && object.strict_equals(context.global(scope).into())
        && let Some(host) = crate::util::context_host_ptr_from_context_slot(context)
        && let Some(identity) =
            unsafe { &*host }.window_execution_context_identity_for_access_check(context)
    {
        return Some(PendingWindowMessageEndpoint::from_dispatch_scope(
            identity.dispatch_scope(),
        ));
    }

    if let Some(popup_id) = crate::native_bridge::lightweight_popup_id_from_window(scope, object) {
        return Some(PendingWindowMessageEndpoint::LightweightPopup(popup_id));
    }

    if let Some(popup_id) = crate::native_bridge::cross_origin_lightweight_popup_id(scope, object) {
        return Some(PendingWindowMessageEndpoint::LightweightPopup(popup_id));
    }

    if get_private_value(scope, object, TOP_WINDOW_MESSAGE_ENDPOINT_SLOT)
        .is_some_and(|value| value.boolean_value(scope))
        || crate::native_bridge::is_cross_origin_top_window_proxy(scope, object)
    {
        return Some(PendingWindowMessageEndpoint::TopWindow);
    }

    if let Some(child_handle) = object_child_window_handle(scope, object) {
        return Some(PendingWindowMessageEndpoint::ChildWindow(child_handle));
    }

    None
}

fn current_window_message_source_identity(
    scope: &mut v8::PinScope<'_, '_>,
    host: &JsContextHost,
    endpoint: PendingWindowMessageEndpoint,
) -> Option<(
    PendingWindowMessageEndpoint,
    WindowExecutionContextOwner,
    RuntimeObservableContextToken,
)> {
    let dispatch_scope = endpoint.dispatch_scope();
    let owner = host.current_window_execution_context_owner(dispatch_scope)?;
    let (realm_token, _) = host.window_execution_context(scope, owner, dispatch_scope)?;
    Some((endpoint, owner, realm_token))
}

fn incumbent_related_page_message_source(
    scope: &mut v8::PinScope<'_, '_>,
    target_host: *mut JsContextHost,
) -> Option<(
    (
        PendingWindowMessageEndpoint,
        WindowExecutionContextOwner,
        RuntimeObservableContextToken,
    ),
    String,
    v8::Global<v8::Object>,
)> {
    let context = scope.get_incumbent_context()?;
    let source_host = crate::util::context_host_ptr_from_context_slot(context)?;
    if source_host == target_host {
        return None;
    }
    let host = unsafe { &*source_host };
    let identity = host.window_execution_context_identity_for_access_check(context)?;
    if !host.window_execution_context_identity_is_current(identity) {
        return None;
    }
    let endpoint = PendingWindowMessageEndpoint::from_dispatch_scope(identity.dispatch_scope());
    let origin = window_message_endpoint_origin(host, endpoint)?;
    // MessageEvent.source is the default-world WindowProxy even when the
    // incumbent script executes in an isolated world of that Window.
    let (_, context) =
        host.window_execution_context(scope, identity.owner(), identity.dispatch_scope())?;
    let window = context.global(scope);
    Some((
        (endpoint, identity.owner(), identity.realm_token()),
        origin,
        v8::Global::new(scope, window),
    ))
}

fn incumbent_window_message_source_identity(
    scope: &mut v8::PinScope<'_, '_>,
    host: &JsContextHost,
) -> Option<(
    PendingWindowMessageEndpoint,
    WindowExecutionContextOwner,
    RuntimeObservableContextToken,
)> {
    let incumbent_context = scope.get_incumbent_context()?;
    let incumbent_global = incumbent_context.global(scope);
    let endpoint = if let Some(popup_id) =
        crate::native_bridge::lightweight_popup_id_from_window(scope, incumbent_global)
    {
        PendingWindowMessageEndpoint::LightweightPopup(popup_id)
    } else {
        object_child_window_handle(scope, incumbent_global)
            .map(PendingWindowMessageEndpoint::ChildWindow)
            .unwrap_or(PendingWindowMessageEndpoint::TopWindow)
    };
    let incumbent_scope = &mut v8::ContextScope::new(scope, incumbent_context);
    let identity = host.current_runtime_window_execution_context_identity(incumbent_scope)?;
    (identity.dispatch_scope() == endpoint.dispatch_scope()).then_some((
        endpoint,
        identity.owner(),
        identity.realm_token(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_bridge::element::iframe_width_attribute_viewport_width;
    use crate::structured_clone::{
        RuntimeMessageAgentCluster, StructuredCloneMetadata, V8StructuredClonePayload,
    };

    #[test]
    fn iframe_width_attribute_uses_html_dimension_rules() {
        assert_eq!(iframe_width_attribute_viewport_width("640"), Some(640.0));
        assert_eq!(iframe_width_attribute_viewport_width("1.5"), Some(1.0));
        assert_eq!(iframe_width_attribute_viewport_width("  +24px"), Some(24.0));
        assert_eq!(iframe_width_attribute_viewport_width("0"), None);
        assert_eq!(iframe_width_attribute_viewport_width("abc"), None);
        assert_eq!(
            iframe_width_attribute_viewport_width("50%"),
            Some(moli_browser_profile::DEFAULT_WINDOW_SURFACE_PROFILE.inner_width / 2.0)
        );
    }

    #[test]
    fn wasm_module_window_message_requires_same_origin_delivery() {
        let owner = crate::native_bridge::WindowExecutionContextOwner::Frame(
            crate::frame_owner_model::LocalWindowId(1),
        );
        let endpoint = PendingWindowMessageEndpoint::TopWindow;
        let mut data = V8StructuredClonePayload::default();
        data.metadata = StructuredCloneMetadata {
            contains_wasm_module: true,
            origin_check_required: true,
            locked_to_sender_agent_cluster: true,
            sender_agent_cluster: Some(RuntimeMessageAgentCluster::WindowOrDedicatedWorker),
            sender_origin: Some("https://sender.test".to_owned()),
        };
        let message = PendingWindowMessage {
            target: WindowTaskTarget::new(endpoint.dispatch_scope(), owner),
            source_window: None,
            source: PendingWindowMessageSource::new(
                endpoint,
                owner,
                crate::native_bridge::RuntimeObservableContextToken::from_raw(1),
            ),
            data,
            origin: "https://sender.test".to_owned(),
            intended_target_origin: None,
        };

        assert!(!window_message_requires_messageerror(
            &message,
            Some("https://sender.test"),
        ));
        assert!(window_message_requires_messageerror(
            &message,
            Some("https://receiver.test"),
        ));
        assert!(!window_message_requires_messageerror(&message, None));

        let non_wasm = PendingWindowMessage {
            data: V8StructuredClonePayload::default(),
            ..message
        };
        assert!(!window_message_requires_messageerror(
            &non_wasm,
            Some("https://receiver.test"),
        ));
    }
}
