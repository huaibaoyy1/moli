
fn child_window_cross_origin_access_surface<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    holder: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    child_window_cross_origin_handler_data(scope, holder).map(|(surface, _)| surface)
}

fn child_window_cross_origin_proxy_self<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    holder: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Object> {
    child_window_cross_origin_handler_data(scope, holder)
        .map(|(_, window_proxy)| window_proxy)
        .unwrap_or(holder)
}

fn child_window_cross_origin_handler_data<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    holder: v8::Local<'s, v8::Object>,
) -> Option<(v8::Local<'s, v8::Object>, v8::Local<'s, v8::Object>)> {
    let holder_context = holder.get_creation_context(scope)?;
    let host_ptr = crate::util::context_host_ptr_from_context_slot(holder_context)?;
    let host = unsafe { &*host_ptr };
    if holder_context
        .get_slot::<crate::util::MainDefaultWindowContext>()
        .is_some()
        && host.browsing_context_is_closed()
    {
        return Some((
            main_page::access_surface(scope, holder_context),
            holder_context.global(scope),
        ));
    }
    if let Some(identity) = host.window_execution_context_identity_for_access_check(holder_context)
        && host.window_execution_context_identity_is_current(identity)
    {
        if !host.window_execution_context_identity_is_default_world(identity) {
            return None;
        }
        if identity.dispatch_scope() == super::super::OwnerDispatchScope::Top {
            let window = holder_context.global(scope);
            return Some((main_page::access_surface(scope, holder_context), window));
        }
        let super::super::OwnerDispatchScope::Child(handle) = identity.dispatch_scope() else {
            return None;
        };
        return host
            .child_window_proxy_records
            .cross_origin_handler_data(scope, handle);
    }

    // A WindowProxy belongs to the browsing context, not to one LocalWindow
    // generation. A parked facade context keeps the stable proxy attached
    // while the previous realm is retired and the replacement is pending.
    let handle = holder_context
        .get_slot::<ChildWindowProxyFacadeContextHandle>()?
        .0;
    if !host.child_browsing_context_is_live(handle) {
        return None;
    }
    host.child_window_proxy_records
        .cross_origin_handler_data(scope, handle)
}

fn child_window_cross_origin_identity_name(
    scope: &mut v8::PinScope<'_, '_>,
    key: v8::Local<'_, v8::Name>,
) -> bool {
    v8::Local::<v8::String>::try_from(key)
        .ok()
        .map(|key| key.to_rust_string_lossy(scope))
        .is_some_and(|key| matches!(key.as_str(), "self" | "window" | "globalThis" | "frames"))
}

fn child_window_cross_origin_named_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Name>,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) -> v8::Intercepted {
    let holder = args.holder();
    if child_window_cross_origin_identity_name(scope, key) {
        rv.set(child_window_cross_origin_proxy_self(scope, holder).into());
        return v8::Intercepted::kYes;
    }
    let Some(surface) = child_window_cross_origin_access_surface(scope, holder) else {
        return v8::Intercepted::kNo;
    };
    if surface.has_own_property(scope, key).unwrap_or(false)
        && let Some(value) = cross_origin_surface_get(scope, holder, surface, key.into())
    {
        rv.set(value);
        return v8::Intercepted::kYes;
    }
    v8::Intercepted::kNo
}

fn cross_origin_surface_get<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    holder: v8::Local<'s, v8::Object>,
    surface: v8::Local<'s, v8::Object>,
    key: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Value>> {
    // Main-page accessors resolve the call receiver. Property lookup must pass
    // the WindowProxy through; otherwise `this` is the internal surface.
    if main_page::is_main_surface(scope, surface) {
        let window = child_window_cross_origin_proxy_self(scope, holder);
        return surface.get_with_receiver(scope, key, window);
    }
    surface.get(scope, key)
}

fn child_window_cross_origin_named_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Name>,
    value: v8::Local<'s, v8::Value>,
    args: v8::PropertyCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Boolean>,
) -> v8::Intercepted {
    let Some(surface) = child_window_cross_origin_access_surface(scope, args.holder()) else {
        return v8::Intercepted::kNo;
    };
    let is_location = v8::Local::<v8::String>::try_from(key)
        .ok()
        .map(|key| key.to_rust_string_lossy(scope))
        .as_deref()
        == Some("location");
    if is_location {
        if main_page::is_main_surface(scope, surface) {
            let window = child_window_cross_origin_proxy_self(scope, args.holder());
            let _ = surface.set_with_receiver(scope, key.into(), value, window);
        } else {
            let _ = surface.set(scope, key.into(), value);
        }
        return v8::Intercepted::kYes;
    }
    v8::Intercepted::kNo
}

fn child_window_cross_origin_named_query<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Name>,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Integer>,
) -> v8::Intercepted {
    if child_window_cross_origin_identity_name(scope, key) {
        rv.set_int32(cross_origin_property_attributes().as_u32() as i32);
        return v8::Intercepted::kYes;
    }
    let Some(surface) = child_window_cross_origin_access_surface(scope, args.holder()) else {
        return v8::Intercepted::kNo;
    };
    if surface.has_own_property(scope, key).unwrap_or(false) {
        rv.set_int32(cross_origin_property_attributes().as_u32() as i32);
        return v8::Intercepted::kYes;
    }
    v8::Intercepted::kNo
}

fn child_window_cross_origin_named_enumerator<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    callback_args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Array>,
) {
    let mut property_names = v8::GetPropertyNamesArgsBuilder::new();
    property_names.mode(v8::KeyCollectionMode::OwnOnly);
    property_names.property_filter(v8::PropertyFilter::ALL_PROPERTIES);
    property_names.index_filter(v8::IndexFilter::SkipIndices);
    property_names.key_conversion(v8::KeyConversionMode::ConvertToString);
    let names = child_window_cross_origin_access_surface(scope, callback_args.holder())
        .and_then(|surface| surface.get_property_names(scope, property_names.build()))
        .unwrap_or_else(|| v8::Array::new(scope, 0));
    rv.set(names);
}

fn child_window_cross_origin_named_descriptor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Name>,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) -> v8::Intercepted {
    if child_window_cross_origin_identity_name(scope, key) {
        let value = child_window_cross_origin_proxy_self(scope, args.holder()).into();
        let Ok(descriptor) =
            CrossOriginPropertyDescriptorDeclaration::new(value, false, false, false).bind(scope)
        else {
            return v8::Intercepted::kNo;
        };
        rv.set(descriptor.into());
        return v8::Intercepted::kYes;
    }
    let Some(surface) = child_window_cross_origin_access_surface(scope, args.holder()) else {
        return v8::Intercepted::kNo;
    };
    let Some(descriptor) = surface.get_own_property_descriptor(scope, key) else {
        return v8::Intercepted::kNo;
    };
    rv.set(descriptor);
    v8::Intercepted::kYes
}

fn child_window_cross_origin_indexed_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    index: u32,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) -> v8::Intercepted {
    let Some(surface) = child_window_cross_origin_access_surface(scope, args.holder()) else {
        rv.set_undefined();
        return v8::Intercepted::kYes;
    };
    if main_page::is_main_surface(scope, surface)
        && !surface
            .has_own_property(scope, v8_string(scope, &index.to_string()).unwrap().into())
            .unwrap_or(false)
    {
        return v8::Intercepted::kNo;
    }
    match surface.get_index(scope, index) {
        Some(value) => rv.set(value),
        None => rv.set_undefined(),
    }
    v8::Intercepted::kYes
}

fn child_window_cross_origin_indexed_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _index: u32,
    _value: v8::Local<'s, v8::Value>,
    _args: v8::PropertyCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Boolean>,
) -> v8::Intercepted {
    let _ = scope;
    v8::Intercepted::kNo
}

fn child_window_cross_origin_indexed_query<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    index: u32,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Integer>,
) -> v8::Intercepted {
    let Some(surface) = child_window_cross_origin_access_surface(scope, args.holder()) else {
        return v8::Intercepted::kNo;
    };
    let Some(key) = v8_string(scope, &index.to_string()) else {
        return v8::Intercepted::kNo;
    };
    if !surface.has_own_property(scope, key.into()).unwrap_or(false) {
        return v8::Intercepted::kNo;
    }
    rv.set_int32(cross_origin_index_property_attributes().as_u32() as i32);
    v8::Intercepted::kYes
}

fn child_window_cross_origin_indexed_enumerator<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Array>,
) {
    let holder = args.holder();
    let count = child_window_cross_origin_access_surface(scope, holder)
        .and_then(|surface| {
            cross_origin_surface_get(scope, holder, surface, v8str(scope, "length").into())
        })
        .and_then(|length| length.uint32_value(scope))
        .unwrap_or(0);
    let array =
        serialize_v8_iter_array(scope, 0..count).unwrap_or_else(|| v8::Array::new(scope, 0));
    rv.set(array);
}

fn child_window_cross_origin_indexed_descriptor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    index: u32,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) -> v8::Intercepted {
    let Some(surface) = child_window_cross_origin_access_surface(scope, args.holder()) else {
        return v8::Intercepted::kNo;
    };
    let Some(key) = v8_string(scope, &index.to_string()) else {
        return v8::Intercepted::kNo;
    };
    let Some(value) = surface.get(scope, key.into()) else {
        return v8::Intercepted::kNo;
    };
    let Ok(descriptor) =
        CrossOriginPropertyDescriptorDeclaration::new(value, false, true, false).bind(scope)
    else {
        return v8::Intercepted::kNo;
    };
    rv.set(descriptor.into());
    v8::Intercepted::kYes
}

fn cross_origin_window_denied_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    throw_cross_origin_location_security_error(scope);
}

fn cross_origin_window_proxy_has_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok(target) = v8::Local::<v8::Object>::try_from(args.get(0)) else {
        throw_cross_origin_location_security_error(scope);
        return;
    };
    if target.has(scope, args.get(1)).unwrap_or(false) {
        rv.set(v8::Boolean::new(scope, true).into());
        return;
    }
    throw_cross_origin_location_security_error(scope);
}

pub(crate) fn is_cross_origin_location_proxy<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> bool {
    get_cross_origin_proxy_private_value(scope, object, CROSS_ORIGIN_LOCATION_PROXY_SLOT).is_some()
}

pub(crate) fn is_cross_origin_top_window_proxy<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> bool {
    get_cross_origin_proxy_private_value(scope, object, CROSS_ORIGIN_TOP_WINDOW_PROXY_SLOT)
        .is_some_and(|value| value.boolean_value(scope))
}

pub(crate) fn cross_origin_lightweight_popup_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<u64> {
    let value = get_cross_origin_proxy_private_value(
        scope,
        object,
        CROSS_ORIGIN_LIGHTWEIGHT_POPUP_ID_SLOT,
    )?;
    let value = v8::Local::<v8::BigInt>::try_from(value).ok()?;
    let (popup_id, lossless) = value.u64_value();
    lossless.then_some(popup_id)
}

fn cross_origin_accessing_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Context> {
    // Proxy traps may execute in the target context; their initiating script
    // settings object determines the realm of exposed functions and errors.
    scope
        .get_incumbent_context()
        .unwrap_or_else(|| scope.get_current_context())
}

pub(crate) fn throw_cross_origin_location_security_error(scope: &mut v8::PinScope<'_, '_>) {
    let accessing_context = {
        let context = cross_origin_accessing_context(scope);
        v8::Global::new(scope, context)
    };
    let accessing_context = v8::Local::new(scope, &accessing_context);
    if accessing_context == scope.get_current_context() {
        throw_dom_exception(scope, "SecurityError", 18, CROSS_ORIGIN_ACCESS_ERROR);
        return;
    }
    let accessing_scope = &mut v8::ContextScope::new(scope, accessing_context);
    throw_dom_exception(
        accessing_scope,
        "SecurityError",
        18,
        CROSS_ORIGIN_ACCESS_ERROR,
    );
}

fn is_cross_origin_location_href_key_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Value>,
) -> bool {
    let Ok(key) = v8::Local::<v8::String>::try_from(key) else {
        return false;
    };
    key.to_rust_string_lossy(scope) == "href"
}

fn cross_origin_location_proxy_get_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if is_cross_origin_location_href_key_value(scope, args.get(1)) {
        throw_cross_origin_location_security_error(scope);
        return;
    }
    let Ok(target) = v8::Local::<v8::Object>::try_from(args.get(0)) else {
        rv.set_undefined();
        return;
    };
    let receiver = v8::Local::<v8::Object>::try_from(args.get(2)).unwrap_or(target);
    let surface = main_page::location_access_surface(scope, target).unwrap_or(target);
    let accessing_context = cross_origin_accessing_context(scope);
    let scope = &mut v8::ContextScope::new(scope, accessing_context);
    match surface.get_with_receiver(scope, args.get(1), receiver) {
        Some(value) => rv.set(value),
        None => rv.set_undefined(),
    }
}

fn cross_origin_location_proxy_descriptor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok(target) = v8::Local::<v8::Object>::try_from(args.get(0)) else {
        return;
    };
    let Ok(key) = v8::Local::<v8::Name>::try_from(args.get(1)) else {
        return;
    };
    let main_surface = main_page::location_access_surface(scope, target);
    let surface = main_surface.unwrap_or(target);
    let accessing_context = cross_origin_accessing_context(scope);
    let scope = &mut v8::ContextScope::new(scope, accessing_context);
    let Some(descriptor) = surface.get_own_property_descriptor(scope, key) else {
        return;
    };
    if main_surface.is_some()
        && let Ok(descriptor) = v8::Local::<v8::Object>::try_from(descriptor)
    {
        // Main Location's target holds placeholders. Its descriptors are
        // projected into each accessor realm and must remain configurable.
        let _ = descriptor.set(
            scope,
            v8str(scope, "configurable").into(),
            v8::Boolean::new(scope, true).into(),
        );
    }
    rv.set(descriptor);
}

fn cross_origin_location_proxy_set_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    receiver: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Object>> {
    if let Some(expected) = get_private_value(scope, target, CROSS_ORIGIN_LOCATION_PROXY_SELF_SLOT)
        && receiver.strict_equals(expected)
    {
        return Some(target);
    }
    let receiver = v8::Local::<v8::Object>::try_from(receiver).ok()?;
    is_cross_origin_location_proxy(scope, receiver).then_some(receiver)
}

fn cross_origin_location_proxy_set_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok(target) = v8::Local::<v8::Object>::try_from(args.get(0)) else {
        rv.set(v8::Boolean::new(scope, false).into());
        return;
    };
    if !is_cross_origin_location_href_key_value(scope, args.get(1)) {
        let receiver = v8::Local::<v8::Object>::try_from(args.get(3)).unwrap_or(target);
        rv.set(
            v8::Boolean::new(
                scope,
                target
                    .set_with_receiver(scope, args.get(1), args.get(2), receiver)
                    .unwrap_or(false),
            )
            .into(),
        );
        return;
    }
    let Some(receiver) = cross_origin_location_proxy_set_receiver(scope, target, args.get(3))
    else {
        throw_cross_origin_illegal_invocation(scope);
        rv.set(v8::Boolean::new(scope, false).into());
        return;
    };
    let navigated = cross_origin_location_navigate(scope, receiver, args.get(2));
    rv.set(v8::Boolean::new(scope, navigated).into());
}

fn cross_origin_window_noop_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if child_handle_from_object(scope, args.this()).is_none()
        && get_cross_origin_proxy_private_value(
            scope,
            args.this(),
            DETACHED_CROSS_ORIGIN_WINDOW_PROXY_SLOT,
        )
        .is_none()
    {
        throw_cross_origin_illegal_invocation(scope);
    }
}

fn cross_origin_window_length_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set_int32(0);
        return;
    };
    if get_cross_origin_proxy_private_value(scope, args.this(), CROSS_ORIGIN_TOP_WINDOW_PROXY_SLOT)
        .is_some()
    {
        let count = crate::native_bridge::entered_child_window_handle(scope)
            .map(|handle| unsafe { &mut *host_ptr }.child_browsing_context_child_frame_count(handle))
            .unwrap_or_else(|| unsafe { &*host_ptr }.child_browsing_context_count());
        rv.set_uint32(count as u32);
        return;
    }
    let Some(handle) = child_handle_from_object(scope, args.this()) else {
        throw_cross_origin_illegal_invocation(scope);
        return;
    };
    let count = unsafe { &mut *host_ptr }.child_browsing_context_child_frame_count(handle);
    rv.set_uint32(count as u32);
}

fn cross_origin_window_location_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if let Some(location) =
        get_cross_origin_proxy_private_value(scope, args.this(), CROSS_ORIGIN_WINDOW_LOCATION_SLOT)
    {
        rv.set(location);
    } else {
        throw_cross_origin_illegal_invocation(scope);
    }
}

fn cross_origin_location_navigate_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if crate::context_bootstrap::navigate_borrowed_location(
        scope,
        args.this(),
        args.get(0),
        crate::context_bootstrap::LocationNavigationKind::Assign,
    ) {
        return;
    }
    let _ = cross_origin_location_navigate(scope, args.this(), args.get(0));
}

fn cross_origin_location_navigate<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    value: v8::Local<'s, v8::Value>,
) -> bool {
    if main_page::is_main_location(scope, receiver) {
        return main_page::navigate(
            scope,
            receiver,
            value,
            crate::context_bootstrap::LocationNavigationKind::Assign,
        );
    }
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return false;
    };
    let Some(handle) = child_handle_from_object(scope, receiver) else {
        throw_cross_origin_illegal_invocation(scope);
        return false;
    };
    let raw = match webidl::convert::<webidl::UsvString>(
        scope,
        value,
        webidl::Context::member("Location", "href"),
    ) {
        Ok(value) => value.0,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return false;
        }
    };
    let host = unsafe { &mut *host_ptr };
    let target = host.resolve_child_browsing_context_url(handle, &raw);
    if cross_origin_location_target_is_same_document(host, handle, &target)
        && let Some(window) = host.existing_child_browsing_context_window_wrapper(scope, handle)
        && !dispatch_cross_document_navigation_navigate_event_for_window(
            scope,
            window,
            target.as_str(),
            None,
            false,
            None,
        )
    {
        return false;
    }
    let _ = host.navigate_child_browsing_context_to_url(scope, handle, target.as_str());
    true
}

fn cross_origin_location_target_is_same_document(
    host: &JsContextHost,
    handle: DomHandle,
    target: &url::Url,
) -> bool {
    host.child_browsing_context_current_url(handle)
        .is_some_and(|current| {
            let mut current = current;
            current.set_fragment(None);
            let mut target = target.clone();
            target.set_fragment(None);
            current == target
        })
}

fn cross_origin_location_replace_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if crate::context_bootstrap::is_native_location(scope, args.this()) {
        let Some(parsed) = webidl::parse_args::<CrossOriginLocationReplaceArgs>(scope, &args)
        else {
            return;
        };
        let Some(value) = v8_string(scope, &parsed.url) else {
            return;
        };
        crate::context_bootstrap::navigate_borrowed_location(
            scope,
            args.this(),
            value.into(),
            crate::context_bootstrap::LocationNavigationKind::Replace,
        );
        return;
    }
    if main_page::is_main_location(scope, args.this()) {
        let Some(parsed) = webidl::parse_args::<CrossOriginLocationReplaceArgs>(scope, &args)
        else {
            return;
        };
        let Some(value) = v8_string(scope, &parsed.url) else {
            return;
        };
        main_page::navigate(
            scope,
            args.this(),
            value.into(),
            crate::context_bootstrap::LocationNavigationKind::Replace,
        );
        return;
    }
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    let Some(handle) = child_handle_from_object(scope, args.this()) else {
        throw_cross_origin_illegal_invocation(scope);
        return;
    };
    let Some(parsed) = webidl::parse_args::<CrossOriginLocationReplaceArgs>(scope, &args) else {
        return;
    };
    let host = unsafe { &mut *host_ptr };
    let target = host.resolve_child_browsing_context_url(handle, &parsed.url);
    let _ = host.queue_child_browsing_context_navigation_from_existing_seed(
        handle,
        target.as_str(),
        true,
    );
}

fn child_handle_from_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<DomHandle> {
    get_cross_origin_proxy_private_value(scope, object, CHILD_BROWSING_CONTEXT_HANDLE_SLOT)
        .and_then(|value| value.number_value(scope))
        .filter(|value| value.is_finite() && *value >= 0.0 && value.fract() == 0.0)
        .map(|value| DomHandle::new(value as usize))
}

pub(crate) fn throw_cross_origin_type_error(scope: &mut v8::PinScope<'_, '_>, message: &str) {
    let accessing_context = {
        let context = cross_origin_accessing_context(scope);
        v8::Global::new(scope, context)
    };
    let accessing_context = v8::Local::new(scope, &accessing_context);
    if accessing_context == scope.get_current_context() {
        throw_type_error(scope, message);
        return;
    }
    let accessing_scope = &mut v8::ContextScope::new(scope, accessing_context);
    throw_type_error(accessing_scope, message);
}

fn throw_cross_origin_illegal_invocation(scope: &mut v8::PinScope<'_, '_>) {
    throw_cross_origin_type_error(
        scope,
        "Failed to execute cross-origin Window operation: Illegal invocation.",
    );
}

fn cross_origin_property_attributes() -> v8::PropertyAttribute {
    v8::PropertyAttribute::DONT_ENUM
        | v8::PropertyAttribute::DONT_DELETE
        | v8::PropertyAttribute::READ_ONLY
}

fn cross_origin_index_property_attributes() -> v8::PropertyAttribute {
    v8::PropertyAttribute::DONT_DELETE | v8::PropertyAttribute::READ_ONLY
}

fn cross_origin_named_property_attributes() -> v8::PropertyAttribute {
    v8::PropertyAttribute::DONT_ENUM | v8::PropertyAttribute::READ_ONLY
}
