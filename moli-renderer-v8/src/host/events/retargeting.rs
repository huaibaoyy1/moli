fn set_event_current_target(
    scope: &mut v8::PinScope<'_, '_>,
    event: v8::Local<'_, v8::Object>,
    value: v8::Local<'_, v8::Value>,
) {
    let key = v8str(scope, "currentTarget");
    let _ = crate::context_bootstrap::event_backing(scope, event).set(scope, key.into(), value);
}

fn set_event_target(
    scope: &mut v8::PinScope<'_, '_>,
    event: v8::Local<'_, v8::Object>,
    value: v8::Local<'_, v8::Value>,
) {
    let key = v8str(scope, "target");
    let _ = crate::context_bootstrap::event_backing(scope, event).set(scope, key.into(), value);
    let src_element_key = v8str(scope, "srcElement");
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        src_element_key.into(),
        value,
    );
}

fn set_event_phase(scope: &mut v8::PinScope<'_, '_>, event: v8::Local<'_, v8::Object>, phase: u32) {
    let key = v8str(scope, "eventPhase");
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        key.into(),
        v8::Integer::new_from_unsigned(scope, phase).into(),
    );
}

fn set_event_internal_flag(
    scope: &mut v8::PinScope<'_, '_>,
    event: v8::Local<'_, v8::Object>,
    key: &str,
    value: bool,
) {
    crate::context_bootstrap::set_event_private_value(
        scope,
        event,
        key,
        v8::Boolean::new(scope, value).into(),
    );
}

fn event_internal_bool_flag<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Object>,
    key: &str,
) -> bool {
    crate::context_bootstrap::event_private_value(scope, event, key)
        .is_some_and(|value| value.boolean_value(scope))
}

pub(crate) fn event_dispatch_status<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Object>,
) -> DispatchStatus {
    if event_internal_bool_flag(scope, event, EVENT_STOP_IMMEDIATE_SLOT) {
        DispatchStatus::StopImmediate
    } else if event_internal_bool_flag(scope, event, EVENT_STOP_PROPAGATION_SLOT) {
        DispatchStatus::StopPropagation
    } else {
        DispatchStatus::Continue
    }
}

/// Per-spec `(bubbles, cancelable)` defaults for host-dispatched events.
pub(crate) fn host_event_defaults(event_type: &str) -> (bool, bool) {
    match event_type {
        // Events that bubble per spec
        "DOMContentLoaded" => (true, false),
        "readystatechange" => (false, false),
        "scroll" => (true, false),
        "scrollend" => (true, false),
        "visibilitychange" => (true, false),
        // Non-bubbling events (default)
        "load" | "error" | "abort" | "unload" | "beforeunload" => (false, false),
        _ => (false, false),
    }
}

pub(crate) fn create_host_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_type: &str,
    current_target: v8::Local<'s, v8::Value>,
    target: v8::Local<'s, v8::Value>,
    bubbles: bool,
    cancelable: bool,
) -> std::result::Result<v8::Local<'s, v8::Object>, String> {
    // The intrinsic constructor owns the complete Event initialization and
    // prototype surface. Host dispatch only adds browser-controlled trust and
    // target state; installing methods or accessors here would incorrectly
    // turn prototype members into per-event own properties.
    let event = construct_event_instance(scope, event_type, bubbles, cancelable)?;
    mark_event_trusted(scope, event);
    set_event_target(scope, event, target);
    set_event_current_target(scope, event, current_target);
    clear_event_composed_path(scope, event);

    Ok(event)
}

fn construct_event_instance<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event_type: &str,
    bubbles: bool,
    cancelable: bool,
) -> std::result::Result<v8::Local<'s, v8::Object>, String> {
    let constructor =
        crate::context_bootstrap::ensure_intrinsic_interface_constructor(scope, "Event")
            .map_err(|error| format!("failed to resolve intrinsic Event constructor: {error}"))?;
    let init = HostEventInitDeclaration::new(bubbles, cancelable)
        .bind(scope)
        .map_err(|error| format!("failed to build EventInit dictionary: {error}"))?;
    let event_type = v8_string(scope, event_type)
        .ok_or_else(|| format!("failed to allocate event type `{event_type}`"))?;
    let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
    let scope = try_catch.init();
    constructor
        .new_instance(&scope, &[event_type.into(), init.into()])
        .ok_or_else(|| "intrinsic Event constructor failed for a host event".to_owned())
}

fn normalize_public_event_record<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    event: v8::Local<'s, v8::Object>,
    default_target: v8::Local<'s, v8::Value>,
) -> std::result::Result<String, String> {
    let type_key = v8str(scope, "type");
    let target_key = v8str(scope, "target");
    let current_target_key = v8str(scope, "currentTarget");

    let event_type_value = crate::context_bootstrap::event_backing(scope, event)
        .get(scope, type_key.into())
        .ok_or_else(|| "Failed to execute 'dispatchEvent': event type is required.".to_owned())?;
    if event_type_value.is_null_or_undefined() {
        return Err("Failed to execute 'dispatchEvent': event type is required.".to_owned());
    }
    let event_type = event_type_value
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_default();

    let target_value =
        crate::context_bootstrap::event_backing(scope, event).get(scope, target_key.into());
    if target_value.is_none() || target_value.is_some_and(|value| value.is_null_or_undefined()) {
        let _ = crate::context_bootstrap::event_backing(scope, event).set(
            scope,
            target_key.into(),
            default_target,
        );
        let _ = crate::context_bootstrap::event_backing(scope, event).set(
            scope,
            v8str(scope, "srcElement").into(),
            default_target,
        );
    }
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        current_target_key.into(),
        default_target,
    );
    // `dispatchEvent()` brand-checks the initialized Event private slot before
    // reaching this function. Its methods and legacy accessors therefore come
    // from the intrinsic Event prototype and must not be shadowed here.
    clear_event_composed_path(scope, event);

    Ok(event_type)
}

fn event_default_prevented(
    scope: &mut v8::PinScope<'_, '_>,
    event: v8::Local<'_, v8::Object>,
) -> bool {
    let default_prevented_key = v8str(scope, "defaultPrevented");
    crate::context_bootstrap::event_backing(scope, event)
        .get(scope, default_prevented_key.into())
        .is_some_and(|value| value.boolean_value(scope))
}

fn event_target_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    target: EventTargetHandle,
) -> std::result::Result<v8::Local<'s, v8::Object>, String> {
    match target {
        EventTargetHandle::Window => Ok(scope.get_current_context().global(scope)),
        EventTargetHandle::ChildWindow(target) => unsafe { &mut *host_ptr }
            .child_window_event_target_wrapper(scope, target)
            .ok_or_else(|| format!("stale child Window event target `{target:?}`")),
        EventTargetHandle::Node(handle) => {
            let wrapper = unsafe { &mut *host_ptr }
                .native_bridge_mut()
                .wrap_handle(scope, host_ptr, handle)
                .ok_or_else(|| format!("failed to resolve event target wrapper `{handle:?}`"))?;
            Ok(get_private_object(scope, wrapper, DOM_PARSER_FOREIGN_NODE_SLOT).unwrap_or(wrapper))
        }
    }
}

pub(crate) fn event_target_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    target: EventTargetHandle,
) -> std::result::Result<v8::Local<'s, v8::Value>, String> {
    Ok(match target {
        EventTargetHandle::Window => scope.get_current_context().global(scope).into(),
        EventTargetHandle::ChildWindow(target) => {
            event_target_object(scope, host_ptr, EventTargetHandle::ChildWindow(target))?.into()
        }
        EventTargetHandle::Node(handle) => {
            event_target_object(scope, host_ptr, EventTargetHandle::Node(handle))?.into()
        }
    })
}

fn event_target_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    target: EventTargetHandle,
    event: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Value> {
    match target {
        EventTargetHandle::Window => scope.get_current_context().global(scope).into(),
        EventTargetHandle::ChildWindow(target) => unsafe { &mut *host_ptr }
            .child_window_event_target_wrapper(scope, target)
            .map(Into::into)
            .unwrap_or_else(|| v8::undefined(scope).into()),
        EventTargetHandle::Node(_) => {
            let key = v8str(scope, "currentTarget");
            crate::context_bootstrap::event_backing(scope, event)
                .get(scope, key.into())
                .unwrap_or_else(|| v8::undefined(scope).into())
        }
    }
}

fn set_event_target_for_current_target<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    event: v8::Local<'s, v8::Object>,
    original_target: EventTargetHandle,
    current_target: EventTargetHandle,
) -> std::result::Result<(), String> {
    let target = retarget_event_target(host_ptr, original_target, current_target);
    let target_value = event_target_value(scope, host_ptr, target)?;
    set_event_target(scope, event, target_value);
    Ok(())
}

fn set_event_related_target_for_current_target<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    event: v8::Local<'s, v8::Object>,
    original_related_target: Option<EventTargetHandle>,
    current_target: EventTargetHandle,
) -> std::result::Result<(), String> {
    let Some(original_related_target) = original_related_target else {
        return Ok(());
    };
    let related_target = retarget_event_target(host_ptr, original_related_target, current_target);
    let related_value = event_target_value(scope, host_ptr, related_target)?;
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        v8str(scope, "relatedTarget").into(),
        related_value,
    );
    Ok(())
}

fn set_event_source_for_current_target<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    event: v8::Local<'s, v8::Object>,
    original_source_target: Option<EventTargetHandle>,
    current_target: EventTargetHandle,
) -> std::result::Result<(), String> {
    let Some(original_source_target) = original_source_target else {
        return Ok(());
    };
    let source = retarget_event_target(host_ptr, original_source_target, current_target);
    let source_value = event_target_value(scope, host_ptr, source)?;
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        v8str(scope, "source").into(),
        source_value,
    );
    Ok(())
}

fn set_event_composed_path_for_current_target<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    event: v8::Local<'s, v8::Object>,
    propagation_path: &[EventTargetHandle],
    current_target: EventTargetHandle,
) -> std::result::Result<(), String> {
    let visible_path = visible_event_path(host_ptr, propagation_path, current_target);
    let path = visible_path
        .into_iter()
        .map(|handle| match handle {
            EventTargetHandle::Window => Ok(event_window_value_for_path(
                scope,
                host_ptr,
                propagation_path,
            )),
            EventTargetHandle::ChildWindow(_) => event_target_value(scope, host_ptr, handle),
            _ => event_target_value(scope, host_ptr, handle),
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let path = serialize_v8_iter_array(scope, path).unwrap_or_else(|| v8::Array::new(scope, 0));
    set_event_composed_path(scope, event, path);
    Ok(())
}

fn event_window_value_for_path<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    propagation_path: &[EventTargetHandle],
) -> v8::Local<'s, v8::Value> {
    let document_handle = {
        let runtime = unsafe { &*host_ptr };
        propagation_path.iter().find_map(|entry| {
            let EventTargetHandle::Node(handle) = entry else {
                return None;
            };
            runtime
                .dom_host()
                .node(*handle)
                .is_some_and(moli_dom::native::Node::is_document)
                .then_some(*handle)
        })
    };
    if let Some(document_handle) = document_handle {
        let runtime = unsafe { &mut *host_ptr };
        if let Some(child_handle) =
            runtime.child_browsing_context_handle_by_document_handle(scope, document_handle)
            && let Some(window) = runtime.child_browsing_context_window_wrapper(scope, child_handle)
        {
            return window.into();
        }
    }
    scope.get_current_context().global(scope).into()
}

fn event_phase_for_current_target(
    host_ptr: *mut JsContextHost,
    original_target: EventTargetHandle,
    current_target: EventTargetHandle,
    ancestor_phase: u32,
) -> u32 {
    if retarget_event_target(host_ptr, original_target, current_target) == current_target {
        2
    } else {
        ancestor_phase
    }
}

fn set_event_post_dispatch_targets<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    event: v8::Local<'s, v8::Object>,
    post_dispatch_target: Option<EventTargetHandle>,
    post_dispatch_related_target: Option<Option<EventTargetHandle>>,
) -> std::result::Result<(), String> {
    let target_value = match post_dispatch_target {
        Some(target) => event_target_value(scope, host_ptr, target)?,
        None => v8::null(scope).into(),
    };
    set_event_target(scope, event, target_value);

    if let Some(related_target) = post_dispatch_related_target {
        let related_value = match related_target {
            Some(related_target) => event_target_value(scope, host_ptr, related_target)?,
            None => v8::null(scope).into(),
        };
        let _ = crate::context_bootstrap::event_backing(scope, event).set(
            scope,
            v8str(scope, "relatedTarget").into(),
            related_value,
        );
    }

    Ok(())
}

fn set_event_post_dispatch_source<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    event: v8::Local<'s, v8::Object>,
    post_dispatch_source: Option<EventTargetHandle>,
) -> std::result::Result<(), String> {
    let Some(source_target) = post_dispatch_source else {
        return Ok(());
    };
    let source_value = event_target_value(scope, host_ptr, source_target)?;
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        v8str(scope, "source").into(),
        source_value,
    );
    Ok(())
}

fn post_dispatch_retargeted_target(
    host_ptr: *mut JsContextHost,
    original_target: EventTargetHandle,
    propagation_path: &[EventTargetHandle],
) -> Option<EventTargetHandle> {
    let current_target = *propagation_path.last()?;
    let runtime = unsafe { &*host_ptr };
    if matches!(
        current_target,
        EventTargetHandle::Node(handle) if runtime.dom_host().is_shadow_root(handle)
    ) {
        return None;
    }
    Some(retarget_event_target(
        host_ptr,
        original_target,
        current_target,
    ))
}

fn invocation_target_is_in_shadow_tree(
    host_ptr: *mut JsContextHost,
    target: EventTargetHandle,
) -> bool {
    let EventTargetHandle::Node(handle) = target else {
        return false;
    };
    let runtime = unsafe { &*host_ptr };
    runtime.dom_host().is_shadow_root(handle)
        || runtime.dom_host().containing_shadow_root(handle).is_some()
}

fn event_related_target_handle(
    scope: &mut v8::PinScope<'_, '_>,
    host_ptr: *mut JsContextHost,
    event: v8::Local<'_, v8::Object>,
) -> Option<EventTargetHandle> {
    let value = crate::context_bootstrap::event_backing(scope, event)
        .get(scope, v8str(scope, "relatedTarget").into())?;
    if value.is_null_or_undefined() || !value.is_object() {
        return None;
    }
    let object = v8::Local::<v8::Object>::try_from(value).ok()?;
    if let Ok((runtime_ptr, handle)) =
        crate::native_bridge::node_runtime_and_handle_from_object(scope, object)
        && runtime_ptr == host_ptr
    {
        return Some(EventTargetHandle::Node(handle));
    }
    crate::native_bridge::document::detached_native_handle_for_runtime(scope, host_ptr, object)
        .map(EventTargetHandle::Node)
}

fn event_source_target_handle(
    scope: &mut v8::PinScope<'_, '_>,
    host_ptr: *mut JsContextHost,
    event: v8::Local<'_, v8::Object>,
) -> Option<EventTargetHandle> {
    let value = crate::context_bootstrap::event_backing(scope, event)
        .get(scope, v8str(scope, "source").into())?;
    if value.is_null_or_undefined() || !value.is_object() {
        return None;
    }
    let object = v8::Local::<v8::Object>::try_from(value).ok()?;
    let (runtime_ptr, handle) =
        crate::native_bridge::node_runtime_and_handle_from_object(scope, object).ok()?;
    (runtime_ptr == host_ptr).then_some(EventTargetHandle::Node(handle))
}

fn propagation_path_for_related_target(
    host_ptr: *mut JsContextHost,
    original_target: EventTargetHandle,
    original_related_target: EventTargetHandle,
    propagation_path: &[EventTargetHandle],
) -> Vec<EventTargetHandle> {
    let mut path = Vec::new();
    for &current_target in propagation_path {
        let target = retarget_event_target(host_ptr, original_target, current_target);
        let related_target =
            retarget_event_target(host_ptr, original_related_target, current_target);
        if target == related_target
            && retargets_are_hidden_by_shadow_boundary(
                host_ptr,
                original_target,
                original_related_target,
                current_target,
            )
        {
            continue;
        }
        path.push(current_target);
    }
    path
}

fn retargets_are_hidden_by_shadow_boundary(
    host_ptr: *mut JsContextHost,
    original_target: EventTargetHandle,
    original_related_target: EventTargetHandle,
    current_target: EventTargetHandle,
) -> bool {
    [original_target, original_related_target]
        .into_iter()
        .any(|target| target_has_inaccessible_shadow_root(host_ptr, target, current_target))
}

fn target_has_inaccessible_shadow_root(
    host_ptr: *mut JsContextHost,
    target: EventTargetHandle,
    current_target: EventTargetHandle,
) -> bool {
    let EventTargetHandle::Node(handle) = target else {
        return false;
    };
    let runtime = unsafe { &*host_ptr };
    let mut current = handle;
    loop {
        let Some(root) = runtime.dom_host().containing_shadow_root(current) else {
            return false;
        };
        if !current_target_can_access_shadow_root(host_ptr, current_target, root) {
            return true;
        }
        let Some(host) = runtime.dom_host().shadow_root_host(root) else {
            return false;
        };
        current = host;
    }
}

fn retarget_event_target(
    host_ptr: *mut JsContextHost,
    original_target: EventTargetHandle,
    current_target: EventTargetHandle,
) -> EventTargetHandle {
    let EventTargetHandle::Node(mut candidate) = original_target else {
        return original_target;
    };
    let runtime = unsafe { &*host_ptr };
    loop {
        let Some(shadow_root) = runtime.dom_host().containing_shadow_root(candidate) else {
            return EventTargetHandle::Node(candidate);
        };
        if current_target_can_access_shadow_root(host_ptr, current_target, shadow_root) {
            return EventTargetHandle::Node(candidate);
        }
        let Some(host) = runtime.dom_host().shadow_root_host(shadow_root) else {
            return EventTargetHandle::Node(candidate);
        };
        candidate = host;
    }
}

fn visible_event_path(
    host_ptr: *mut JsContextHost,
    propagation_path: &[EventTargetHandle],
    current_target: EventTargetHandle,
) -> Vec<EventTargetHandle> {
    let runtime = unsafe { &*host_ptr };
    let inaccessible_closed_roots = propagation_path
        .iter()
        .filter_map(|entry| {
            let EventTargetHandle::Node(handle) = entry else {
                return None;
            };
            (runtime.dom_host().is_shadow_root(*handle)
                && runtime.dom_host().shadow_root_mode(*handle).as_deref() == Some("closed")
                && !current_target_can_access_shadow_root(host_ptr, current_target, *handle))
            .then_some(*handle)
        })
        .collect::<Vec<_>>();

    propagation_path
        .iter()
        .copied()
        .filter(|entry| {
            let EventTargetHandle::Node(handle) = entry else {
                return true;
            };
            !inaccessible_closed_roots.iter().any(|closed_root| {
                shadow_including_tree_contains(runtime.dom_host(), *closed_root, *handle)
            })
        })
        .collect()
}

fn current_target_can_access_shadow_root(
    host_ptr: *mut JsContextHost,
    current_target: EventTargetHandle,
    shadow_root: NativeNodeId,
) -> bool {
    let runtime = unsafe { &*host_ptr };
    match current_target {
        EventTargetHandle::Window | EventTargetHandle::ChildWindow(_) => false,
        EventTargetHandle::Node(handle) => {
            shadow_including_tree_contains(runtime.dom_host(), shadow_root, handle)
        }
    }
}

fn shadow_including_tree_contains(
    dom_host: &moli_dom::native::DomHost,
    root: NativeNodeId,
    handle: NativeNodeId,
) -> bool {
    let mut current = handle;
    loop {
        if current == root {
            return true;
        }
        if let Some(parent) = dom_host
            .node(current)
            .and_then(moli_dom::native::Node::parent_node)
        {
            current = parent;
            continue;
        }
        if dom_host.is_shadow_root(current)
            && let Some(host) = dom_host.shadow_root_host(current)
        {
            current = host;
            continue;
        }
        return false;
    }
}

fn event_bool_property(
    scope: &mut v8::PinScope<'_, '_>,
    event: v8::Local<'_, v8::Object>,
    key: &str,
) -> bool {
    let Some(key) = v8_string(scope, key) else {
        return false;
    };
    crate::context_bootstrap::event_backing(scope, event)
        .get(scope, key.into())
        .is_some_and(|value| value.boolean_value(scope))
}
