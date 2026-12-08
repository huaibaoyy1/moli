
fn install_cross_origin_window_index_slots<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    count: usize,
    parent: v8::Local<'s, v8::Object>,
    top: v8::Local<'s, v8::Object>,
) {
    for index in 0..count.min(u32::MAX as usize) {
        let index_name = index.to_string();
        let Some(key) = v8_string(scope, &index_name) else {
            continue;
        };
        if window.has_own_property(scope, key.into()).unwrap_or(false) {
            continue;
        }
        let child = build_detached_cross_origin_window_index_proxy(scope, parent, top);
        let _ = window.define_own_property(
            scope,
            key.into(),
            child.into(),
            cross_origin_index_property_attributes(),
        );
    }
}

fn install_cross_origin_window_named_slots<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    named_indices: &[(usize, String)],
    parent: v8::Local<'s, v8::Object>,
    top: v8::Local<'s, v8::Object>,
) {
    let current_names = named_indices
        .iter()
        .filter_map(|(_, name)| {
            is_cross_origin_named_child_slot_name(name).then_some(name.as_str())
        })
        .collect::<std::collections::HashSet<_>>();
    remove_stale_cross_origin_window_named_slots(scope, window, &current_names);

    for (index, name) in named_indices {
        if !is_cross_origin_named_child_slot_name(name) {
            continue;
        }
        let Some(key) = v8_string(scope, name) else {
            continue;
        };
        if window.has_own_property(scope, key.into()).unwrap_or(false) {
            continue;
        }
        let value = window.get_index(scope, *index as u32).unwrap_or_else(|| {
            build_detached_cross_origin_window_index_proxy(scope, parent, top).into()
        });
        let _ = window.define_own_property(
            scope,
            key.into(),
            value,
            cross_origin_named_property_attributes(),
        );
    }
    set_cross_origin_window_named_slot_registry(scope, window, &current_names);
}

fn is_cross_origin_named_child_slot_name(name: &str) -> bool {
    !name.is_empty()
        && name.parse::<u32>().is_err()
        && !CROSS_ORIGIN_DENIED_WINDOW_PROPERTIES.contains(&name)
        && !CROSS_ORIGIN_WINDOW_NOOP_METHODS.contains(&name)
        && !matches!(
            name,
            "window"
                | "self"
                | "globalThis"
                | "top"
                | "parent"
                | "frames"
                | "location"
                | "closed"
                | "opener"
                | "then"
        )
}

fn remove_stale_cross_origin_window_named_slots<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    current_names: &std::collections::HashSet<&str>,
) {
    let Some(previous_names) = cross_origin_window_named_slot_registry(scope, window) else {
        return;
    };
    for name in previous_names {
        if current_names.contains(name.as_str()) {
            continue;
        }
        let Some(key) = v8_string(scope, &name) else {
            continue;
        };
        let _ = window.delete(scope, key.into());
    }
}

fn cross_origin_window_named_slot_registry<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) -> Option<Vec<String>> {
    let value = get_private_value(scope, window, CROSS_ORIGIN_WINDOW_NAMED_CHILD_SLOTS)?;
    let array = v8::Local::<v8::Array>::try_from(value).ok()?;
    let mut names = Vec::new();
    for index in 0..array.length() {
        if let Some(name) = array
            .get_index(scope, index)
            .and_then(|value| value.to_string(scope))
        {
            names.push(name.to_rust_string_lossy(scope));
        }
    }
    Some(names)
}

fn set_cross_origin_window_named_slot_registry<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    names: &std::collections::HashSet<&str>,
) {
    let names = names.iter().copied().collect::<Vec<_>>();
    let array =
        serialize_v8_array(scope, names.as_slice()).unwrap_or_else(|| v8::Array::new(scope, 0));
    set_private_value(
        scope,
        window,
        CROSS_ORIGIN_WINDOW_NAMED_CHILD_SLOTS,
        array.into(),
    );
}

fn install_live_cross_origin_child_window_surface<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    handle: DomHandle,
    parent: v8::Local<'s, v8::Object>,
    top: v8::Local<'s, v8::Object>,
    indexed_parent: v8::Local<'s, v8::Object>,
    child_frame_count: usize,
    named_indices: &[(usize, String)],
) {
    install_cross_origin_window_identity_slots(scope, window, handle, parent, top);
    install_cross_origin_window_index_slots(scope, window, child_frame_count, indexed_parent, top);
    install_cross_origin_symbol_slots(scope, window, "Window");
    set_cross_origin_object_slot(
        scope,
        window,
        "closed",
        v8::Boolean::new(scope, false).into(),
    );
    let location = build_cross_origin_location_proxy(scope, handle);
    set_private_value(
        scope,
        window,
        CROSS_ORIGIN_WINDOW_LOCATION_SLOT,
        location.into(),
    );
    CrossOriginWindowLiveAccessorsDeclaration::default()
        .initialize(scope, window)
        .expect("cross-origin Window accessors declaration should initialize");
    set_cross_origin_object_slot(scope, window, "opener", v8::null(scope).into());
    set_cross_origin_object_slot(scope, window, "then", v8::undefined(scope).into());
    install_cross_origin_window_methods(scope, window);
    install_cross_origin_denied_accessors(scope, window, CROSS_ORIGIN_DENIED_WINDOW_PROPERTIES);
    install_cross_origin_window_named_slots(scope, window, named_indices, indexed_parent, top);
}

fn build_detached_cross_origin_window_index_proxy<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    parent: v8::Local<'s, v8::Object>,
    top: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Object> {
    let window = new_null_prototype_object(scope);
    set_private_value(
        scope,
        window,
        DETACHED_CROSS_ORIGIN_WINDOW_PROXY_SLOT,
        v8::Boolean::new(scope, true).into(),
    );
    set_cross_origin_object_slot(scope, window, "parent", parent.into());
    set_cross_origin_object_slot(scope, window, "top", top.into());
    set_cross_origin_object_slot(
        scope,
        window,
        "closed",
        v8::Boolean::new(scope, false).into(),
    );
    set_cross_origin_object_slot(scope, window, "opener", v8::null(scope).into());
    set_cross_origin_object_slot(scope, window, "then", v8::undefined(scope).into());
    set_cross_origin_object_slot(scope, window, "length", v8::Number::new(scope, 0.0).into());
    let location = build_detached_cross_origin_location_proxy(scope);
    set_private_value(
        scope,
        window,
        CROSS_ORIGIN_WINDOW_LOCATION_SLOT,
        location.into(),
    );
    CrossOriginWindowLocationAccessorDeclaration::default()
        .initialize(scope, window)
        .expect("cross-origin Window location accessor declaration should initialize");
    install_cross_origin_window_methods(scope, window);
    install_cross_origin_denied_accessors(scope, window, CROSS_ORIGIN_DENIED_WINDOW_PROPERTIES);
    install_cross_origin_symbol_slots(scope, window, "Window");
    let Some(proxy) = wrap_cross_origin_window_with_has_trap(scope, window) else {
        return window;
    };
    set_cross_origin_object_slot(scope, window, "self", proxy.into());
    set_cross_origin_object_slot(scope, window, "window", proxy.into());
    set_cross_origin_object_slot(scope, window, "globalThis", proxy.into());
    set_cross_origin_object_slot(scope, window, "frames", proxy.into());
    proxy
}

fn build_cross_origin_top_window_proxy<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    build_cross_origin_top_level_window_proxy(scope, PendingWindowMessageEndpoint::TopWindow)
}

fn build_cross_origin_popup_window_proxy<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    popup_id: u64,
) -> v8::Local<'s, v8::Object> {
    build_cross_origin_top_level_window_proxy(
        scope,
        PendingWindowMessageEndpoint::LightweightPopup(popup_id),
    )
}

fn build_cross_origin_top_level_window_proxy<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    endpoint: PendingWindowMessageEndpoint,
) -> v8::Local<'s, v8::Object> {
    let window = new_null_prototype_object(scope);
    match endpoint {
        PendingWindowMessageEndpoint::TopWindow => set_private_value(
            scope,
            window,
            window_host::TOP_WINDOW_MESSAGE_ENDPOINT_SLOT,
            v8::Boolean::new(scope, true).into(),
        ),
        PendingWindowMessageEndpoint::LightweightPopup(popup_id) => set_private_value(
            scope,
            window,
            CROSS_ORIGIN_LIGHTWEIGHT_POPUP_ID_SLOT,
            v8::BigInt::new_from_u64(scope, popup_id).into(),
        ),
        PendingWindowMessageEndpoint::ChildWindow(_) => {
            unreachable!("top-level Window projection cannot target a child frame")
        }
    }
    set_private_value(
        scope,
        window,
        DETACHED_CROSS_ORIGIN_WINDOW_PROXY_SLOT,
        v8::Boolean::new(scope, true).into(),
    );
    set_private_value(
        scope,
        window,
        CROSS_ORIGIN_TOP_WINDOW_PROXY_SLOT,
        v8::Boolean::new(scope, true).into(),
    );
    set_cross_origin_object_slot(
        scope,
        window,
        "closed",
        v8::Boolean::new(scope, false).into(),
    );
    set_cross_origin_object_slot(scope, window, "then", v8::undefined(scope).into());
    let location = build_detached_cross_origin_location_proxy(scope);
    set_private_value(
        scope,
        window,
        CROSS_ORIGIN_WINDOW_LOCATION_SLOT,
        location.into(),
    );
    CrossOriginWindowLiveAccessorsDeclaration::default()
        .initialize(scope, window)
        .expect("cross-origin top Window accessors declaration should initialize");
    install_cross_origin_window_methods(scope, window);
    install_cross_origin_denied_accessors(scope, window, CROSS_ORIGIN_DENIED_WINDOW_PROPERTIES);
    install_cross_origin_symbol_slots(scope, window, "Window");
    let Some(proxy) = wrap_cross_origin_window_with_has_trap(scope, window) else {
        return window;
    };
    set_cross_origin_window_self_identity_slots(scope, window, proxy);
    proxy
}

fn is_cross_origin_window_proxy<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> bool {
    get_cross_origin_proxy_private_value(scope, object, CROSS_ORIGIN_WINDOW_LOCATION_SLOT).is_some()
        || get_cross_origin_proxy_private_value(
            scope,
            object,
            DETACHED_CROSS_ORIGIN_WINDOW_PROXY_SLOT,
        )
        .is_some()
        || get_cross_origin_proxy_private_value(scope, object, CROSS_ORIGIN_TOP_WINDOW_PROXY_SLOT)
            .is_some()
}

fn cross_origin_proxy_storage_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Object> {
    let value: v8::Local<'s, v8::Value> = object.into();
    let Ok(proxy) = v8::Local::<v8::Proxy>::try_from(value) else {
        return object;
    };
    let Ok(target) = v8::Local::<v8::Object>::try_from(proxy.get_target(scope)) else {
        return object;
    };
    let is_moli_cross_origin_proxy =
        get_private_value(scope, target, CROSS_ORIGIN_LOCATION_PROXY_SLOT).is_some()
            || get_private_value(scope, target, DETACHED_CROSS_ORIGIN_WINDOW_PROXY_SLOT).is_some()
            || get_private_value(scope, target, CROSS_ORIGIN_TOP_WINDOW_PROXY_SLOT).is_some();
    if is_moli_cross_origin_proxy {
        target
    } else {
        object
    }
}

fn get_cross_origin_proxy_private_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let storage = cross_origin_proxy_storage_object(scope, object);
    get_private_value(scope, storage, slot)
}

fn set_cross_origin_window_self_identity_slots(
    scope: &mut v8::PinScope<'_, '_>,
    window: v8::Local<'_, v8::Object>,
    identity: v8::Local<'_, v8::Object>,
) {
    set_cross_origin_object_slot(scope, window, "self", identity.into());
    set_cross_origin_object_slot(scope, window, "window", identity.into());
    set_cross_origin_object_slot(scope, window, "globalThis", identity.into());
    set_cross_origin_object_slot(scope, window, "parent", identity.into());
    set_cross_origin_object_slot(scope, window, "top", identity.into());
    set_cross_origin_object_slot(scope, window, "frames", identity.into());
}

fn wrap_cross_origin_window_with_has_trap<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    let handler = CrossOriginWindowProxyHandlerDeclaration {
        has: (),
        delete_property: (),
        define_property: (),
    }
    .bind(scope)
    .ok()?;
    let proxy = v8::Proxy::new(scope, target, handler)?;
    let proxy: v8::Local<'s, v8::Value> = proxy.into();
    v8::Local::<v8::Object>::try_from(proxy).ok()
}

fn install_cross_origin_window_methods<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) {
    CrossOriginWindowMethodsDeclaration::default()
        .initialize(scope, object)
        .expect("cross-origin Window methods declaration should initialize");
}

fn install_cross_origin_window_identity_slots(
    scope: &mut v8::PinScope<'_, '_>,
    window: v8::Local<'_, v8::Object>,
    handle: DomHandle,
    parent: v8::Local<'_, v8::Object>,
    top: v8::Local<'_, v8::Object>,
) {
    let handle_value = v8::Number::new(scope, handle.index() as f64);
    set_private_value(
        scope,
        window,
        CHILD_BROWSING_CONTEXT_HANDLE_SLOT,
        handle_value.into(),
    );
    set_cross_origin_object_slot(scope, window, "self", window.into());
    set_cross_origin_object_slot(scope, window, "window", window.into());
    set_cross_origin_object_slot(scope, window, "globalThis", window.into());
    set_cross_origin_object_slot(scope, window, "parent", parent.into());
    set_cross_origin_object_slot(scope, window, "top", top.into());
    set_cross_origin_object_slot(scope, window, "frames", window.into());
}

pub(in crate::native_bridge::context_host::child_frame_runtime) fn install_child_window_identity_slots<
    's,
>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    handle: DomHandle,
    parent: v8::Local<'s, v8::Object>,
    top: v8::Local<'s, v8::Object>,
) {
    let handle_value = v8::Number::new(scope, handle.index() as f64);
    set_private_value(
        scope,
        window,
        CHILD_BROWSING_CONTEXT_HANDLE_SLOT,
        handle_value.into(),
    );
    set_private_value(scope, window, "__moliWindowSelf", window.into());
    set_private_value(scope, window, "__moliWindowParent", parent.into());
    set_private_value(scope, window, "__moliWindowTop", top.into());
    set_private_value(scope, window, "__moliWindowFrames", window.into());
}

fn install_cross_origin_denied_accessors(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    names: &[&'static str],
) {
    for name in names {
        let _ = define_function_accessor_property(
            scope,
            object,
            name,
            cross_origin_window_denied_callback,
            None,
            cross_origin_window_denied_callback,
            None,
            cross_origin_property_attributes(),
        );
    }
}

fn set_cross_origin_object_slot(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    name: &'static str,
    value: v8::Local<'_, v8::Value>,
) {
    let _ = object.define_own_property(
        scope,
        v8str(scope, name).into(),
        value,
        cross_origin_property_attributes(),
    );
}

pub(super) fn build_cross_origin_location_proxy<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    handle: DomHandle,
) -> v8::Local<'s, v8::Object> {
    let target = new_cross_origin_location_proxy_target(scope);
    set_private_value(
        scope,
        target,
        CROSS_ORIGIN_LOCATION_PROXY_SLOT,
        v8::Boolean::new(scope, true).into(),
    );
    set_private_value(
        scope,
        target,
        CHILD_BROWSING_CONTEXT_HANDLE_SLOT,
        v8::Number::new(scope, handle.index() as f64).into(),
    );
    install_cross_origin_symbol_slots(scope, target, "Location");
    for name in CROSS_ORIGIN_LOCATION_DENIED_PROPERTIES {
        let _ = define_function_accessor_property(
            scope,
            target,
            name,
            cross_origin_window_denied_callback,
            None,
            cross_origin_window_denied_callback,
            None,
            cross_origin_property_attributes(),
        );
    }
    install_cross_origin_location_href(scope, target);
    install_cross_origin_location_methods(scope, target);
    set_cross_origin_object_slot(scope, target, "then", v8::undefined(scope).into());
    let location = wrap_cross_origin_location_proxy(scope, target).unwrap_or(target);
    set_private_value(
        scope,
        target,
        CROSS_ORIGIN_LOCATION_PROXY_SELF_SLOT,
        location.into(),
    );
    location
}

fn build_detached_cross_origin_location_proxy<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    let target = new_cross_origin_location_proxy_target(scope);
    set_private_value(
        scope,
        target,
        CROSS_ORIGIN_LOCATION_PROXY_SLOT,
        v8::Boolean::new(scope, true).into(),
    );
    install_cross_origin_symbol_slots(scope, target, "Location");
    for name in CROSS_ORIGIN_LOCATION_DENIED_PROPERTIES {
        let _ = define_function_accessor_property(
            scope,
            target,
            name,
            cross_origin_window_denied_callback,
            None,
            cross_origin_window_denied_callback,
            None,
            cross_origin_property_attributes(),
        );
    }
    install_cross_origin_location_href(scope, target);
    install_cross_origin_location_methods(scope, target);
    set_cross_origin_object_slot(scope, target, "then", v8::undefined(scope).into());
    let location = wrap_cross_origin_location_proxy(scope, target).unwrap_or(target);
    set_private_value(
        scope,
        target,
        CROSS_ORIGIN_LOCATION_PROXY_SELF_SLOT,
        location.into(),
    );
    location
}

fn new_cross_origin_location_proxy_target<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Object> {
    new_null_prototype_object(scope)
}

fn wrap_cross_origin_location_proxy<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    let handler = CrossOriginLocationProxyHandlerDeclaration {
        get: (),
        set: (),
        get_own_property_descriptor: (),
        delete_property: (),
        define_property: (),
    }
    .bind(scope)
    .ok()?;
    let proxy = v8::Proxy::new(scope, target, handler)?;
    let proxy: v8::Local<'s, v8::Value> = proxy.into();
    v8::Local::<v8::Object>::try_from(proxy).ok()
}

fn install_cross_origin_location_href<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    location: v8::Local<'s, v8::Object>,
) {
    let Some(setter) = v8::Function::builder(cross_origin_location_navigate_setter_callback)
        .length(1)
        .build(scope)
    else {
        return;
    };
    if let Some(setter_name) = v8_string(scope, "set href") {
        setter.set_name(setter_name);
    }
    let _ = define_get_set_property(
        scope,
        location,
        v8str(scope, "href").into(),
        v8::undefined(scope).into(),
        setter.into(),
        cross_origin_property_attributes(),
        "href",
    );
}

fn install_cross_origin_location_methods<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    location: v8::Local<'s, v8::Object>,
) {
    CrossOriginLocationMethodsDeclaration::default()
        .initialize(scope, location)
        .expect("cross-origin Location methods declaration should initialize");
}

fn install_cross_origin_symbol_slots(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    to_string_tag: &'static str,
) {
    let tag_value = v8str(scope, to_string_tag).into();
    let _ = object.define_own_property(
        scope,
        v8::Symbol::get_to_string_tag(scope).into(),
        tag_value,
        cross_origin_property_attributes(),
    );
    let undefined = v8::undefined(scope).into();
    for symbol in [
        v8::Symbol::get_has_instance(scope),
        v8::Symbol::get_is_concat_spreadable(scope),
    ] {
        let _ = object.define_own_property(
            scope,
            symbol.into(),
            undefined,
            cross_origin_property_attributes(),
        );
    }
}
