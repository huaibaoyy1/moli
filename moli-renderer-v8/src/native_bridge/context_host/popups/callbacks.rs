pub(crate) fn lightweight_popup_id_from_window<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) -> Option<u64> {
    let value = get_private_value(scope, window, LIGHTWEIGHT_POPUP_ID_SLOT)?;
    lightweight_popup_id_from_value(scope, value)
}

/// 返回当前 Realm 正在代表的轻量弹窗编号；不是弹窗或 Realm 已脱离时返回 `None`。
/// 注意事项：读取已脱离全局对象会留下 V8 访问检查异常，这里丢弃，不影响调用方的返回值。
pub(crate) fn active_lightweight_popup_id(scope: &mut v8::PinScope<'_, '_>) -> Option<u64> {
    v8::tc_scope!(let scope, scope);
    let global = scope.get_current_context().global(scope);
    let value = get_private_value(scope, global, ACTIVE_LIGHTWEIGHT_POPUP_ID_SLOT)?;
    lightweight_popup_id_from_value(scope, value)
}

pub(crate) fn enter_active_lightweight_popup_scope<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    popup_id: u64,
) -> v8::Local<'s, v8::Value> {
    enter_lightweight_popup_event_dispatch(scope, popup_id)
}

pub(crate) fn restore_active_lightweight_popup_scope<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    previous: v8::Local<'s, v8::Value>,
) {
    restore_lightweight_popup_event_dispatch(scope, previous);
}

pub(crate) fn enter_top_level_lightweight_popup_scope<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Value> {
    let global = scope.get_current_context().global(scope);
    let previous = get_private_value(scope, global, ACTIVE_LIGHTWEIGHT_POPUP_ID_SLOT)
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(
        scope,
        global,
        ACTIVE_LIGHTWEIGHT_POPUP_ID_SLOT,
        v8::undefined(scope).into(),
    );
    previous
}

pub(crate) fn defer_active_lightweight_popup_restore<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    previous: v8::Local<'s, v8::Value>,
) {
    let previous_popup_id = lightweight_popup_id_from_value(scope, previous);
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        restore_lightweight_popup_event_dispatch(scope, previous);
        return;
    };
    unsafe { &mut *host_ptr }
        .defer_active_lightweight_popup_restore_after_microtasks(previous_popup_id);
}

pub(crate) fn restore_deferred_active_lightweight_popup_scope_if_present(
    scope: &mut v8::PinScope<'_, '_>,
    host: &mut JsContextHost,
) -> bool {
    let Some(previous) = host.take_deferred_active_lightweight_popup_restore() else {
        return false;
    };
    restore_active_lightweight_popup_scope_to_id(scope, previous);
    true
}

fn restore_active_lightweight_popup_scope_to_id(
    scope: &mut v8::PinScope<'_, '_>,
    popup_id: Option<u64>,
) {
    let value = popup_id
        .map(|popup_id| v8::BigInt::new_from_u64(scope, popup_id).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    let global = scope.get_current_context().global(scope);
    set_private_value(scope, global, ACTIVE_LIGHTWEIGHT_POPUP_ID_SLOT, value);
}

fn enter_lightweight_popup_event_dispatch<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    popup_id: u64,
) -> v8::Local<'s, v8::Value> {
    let global = scope.get_current_context().global(scope);
    let previous = get_private_value(scope, global, ACTIVE_LIGHTWEIGHT_POPUP_ID_SLOT)
        .unwrap_or_else(|| v8::undefined(scope).into());
    let value = v8::BigInt::new_from_u64(scope, popup_id);
    set_private_value(
        scope,
        global,
        ACTIVE_LIGHTWEIGHT_POPUP_ID_SLOT,
        value.into(),
    );
    previous
}

fn restore_lightweight_popup_event_dispatch<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    previous: v8::Local<'s, v8::Value>,
) {
    let global = scope.get_current_context().global(scope);
    set_private_value(scope, global, ACTIVE_LIGHTWEIGHT_POPUP_ID_SLOT, previous);
}

fn install_lightweight_popup_indexed_db_factory<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    storage_scope: &LightweightPopupStorageScope,
    execution_context: super::WindowExecutionContextIdentity,
) -> bool {
    let storage_key = storage_scope.storage_key().serialized_storage_key();
    let Some(factory) = scoped_indexed_db_factory(scope, &storage_key) else {
        return false;
    };
    if !crate::context_bootstrap::bind_indexed_db_factory_to_window_execution_context(
        scope,
        factory,
        execution_context,
    ) {
        return false;
    }
    let factory_value: v8::Local<'s, v8::Value> = factory.into();
    set_object_slot(scope, window, "indexedDB", factory_value);
    true
}

fn install_lightweight_popup_viewport_surface_from_opener<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    opener: v8::Local<'s, v8::Object>,
    window: v8::Local<'s, v8::Object>,
) {
    for property in LIGHTWEIGHT_POPUP_VIEWPORT_SURFACE_PROPERTIES {
        let Some(value) = opener.get(scope, v8str(scope, property).into()) else {
            continue;
        };
        if value.is_number() {
            set_object_slot(scope, window, property, value);
        }
    }
}

fn lightweight_popup_window_name_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let window = args.this();
    if lightweight_popup_id_from_window(scope, window).is_none() {
        throw_type_error(scope, "Window.name getter called on incompatible receiver.");
        return;
    }
    rv.set(v8::String::empty(scope).into());
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope)
        && let Some(popup_id) = lightweight_popup_id_from_window(scope, window)
        && let Some(record) = unsafe { &*host_ptr }.lightweight_popup_record(popup_id)
        && record.is_open()
    {
        rv.set(v8::String::new(scope, &record.name.get()).unwrap().into());
    }
}

fn lightweight_popup_window_name_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let window = args.this();
    let Some(popup_id) = lightweight_popup_id_from_window(scope, window) else {
        throw_type_error(scope, "Window.name setter called on incompatible receiver.");
        return;
    };
    let Some(next) = args.get(0).to_string(scope) else {
        return;
    };
    let next_string = next.to_rust_string_lossy(scope);
    set_private_value(scope, window, WINDOW_NAME_SLOT, next.into());
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        unsafe { &mut *host_ptr }.set_lightweight_popup_window_name(popup_id, &next_string);
    }
}

fn lightweight_popup_opener_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let open = lightweight_popup_id_from_window(scope, args.this())
        .and_then(|id| {
            context_host_ptr_from_global_bridge(scope)
                .map(|host| unsafe { &*host }.lightweight_popup_is_open(id))
        })
        .unwrap_or(false);
    if open
        && let Some(opener) = get_private_value(scope, args.this(), LIGHTWEIGHT_POPUP_OPENER_SLOT)
    {
        rv.set(opener);
        return;
    }
    rv.set_null();
}

fn lightweight_popup_opener_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    set_private_value(
        scope,
        args.this(),
        LIGHTWEIGHT_POPUP_OPENER_SLOT,
        args.get(0),
    );
    if args.get(0).is_null()
        && let Some(popup_id) = lightweight_popup_id_from_window(scope, args.this())
        && let Some(host) = context_host_ptr_from_global_bridge(scope)
        && let Some(record) = unsafe { &mut *host }.lightweight_popup_record_mut(popup_id)
    {
        record.opener = None;
    }
}

fn lightweight_popup_closed_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let closed = lightweight_popup_id_from_window(scope, args.this())
        .and_then(|id| {
            context_host_ptr_from_global_bridge(scope)
                .and_then(|host| unsafe { &*host }.lightweight_popup_record(id))
        })
        .is_none_or(|record| !record.is_open());
    rv.set(v8::Boolean::new(scope, closed).into());
}

fn lightweight_popup_close_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let window = args.this();
    let Some(popup_id) = lightweight_popup_id_from_window(scope, window) else {
        return;
    };
    let Some(host_ptr) = crate::util::context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    let host = unsafe { &mut *host_ptr };
    let Some(transition) = host.close_lightweight_popup_browsing_context(popup_id) else {
        return;
    };
    let window_handle = host
        .lightweight_popup_record(popup_id)
        .unwrap()
        .auxiliary_window
        .clone();
    host.request_auxiliary_window_close(window_handle);

    host.unregister_service_worker_popup_client(popup_id);
    host.cancel_lightweight_popup_document_loads(popup_id);
    host.cancel_lightweight_popup_classic_script_loads(popup_id);
    clear_lightweight_popup_window_document_event_state(scope, window);
    if let Some(document_handle) = transition.retired_document_handle {
        host.retire_lightweight_popup_document_handle(popup_id, document_handle);
        host.clear_custom_element_registry_associations_for_document(document_handle);
    }
    host.retire_lightweight_popup_document_owner(transition.retired_owner);
    host.retire_lightweight_popup_local_window(popup_id, transition.retired_local_window_id);
}

fn lightweight_popup_initiator_endpoint<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    opener: Option<v8::Local<'s, v8::Object>>,
    opener_child_handle: Option<DomHandle>,
) -> Option<super::PendingWindowMessageEndpoint> {
    let opener = opener?;
    Some(
        opener_child_handle
            .map(super::PendingWindowMessageEndpoint::ChildWindow)
            .or_else(|| {
                lightweight_popup_id_from_window(scope, opener)
                    .map(super::PendingWindowMessageEndpoint::LightweightPopup)
            })
            .unwrap_or(super::PendingWindowMessageEndpoint::TopWindow),
    )
}

fn trackable_lightweight_popup_window_name(target_name: &str) -> Option<String> {
    if target_name.is_empty() || SpecialBrowsingContextTarget::parse(target_name).is_some() {
        return None;
    }
    Some(target_name.to_owned())
}

fn web_storage_key_for_child_about_blank_popup(
    opener_scope: &LightweightPopupStorageScope,
) -> MoliStorageKey {
    let popup_top_level_site = format!(
        "popup:{}",
        sha256_hex(
            opener_scope
                .storage_key()
                .serialized_storage_key()
                .as_bytes()
        )
    );
    MoliStorageKey::new(
        opener_scope.origin().to_owned(),
        popup_top_level_site,
        None,
        StoragePartitionRelation::ThirdParty,
    )
}

fn lightweight_popup_initial_base_url(target_url: &Url, creator_base_url: Url) -> Url {
    if moli_url::is_about_blank(target_url) {
        creator_base_url
    } else {
        target_url.clone()
    }
}

fn lightweight_popup_parsed_document_base_url<'s>(
    runtime_ptr: *mut JsContextHost,
    scope: &mut v8::PinScope<'s, '_>,
    document: v8::Local<'s, v8::Object>,
    fallback: &Url,
) -> Url {
    crate::native_bridge::document::detached_native_handle_for_runtime(scope, runtime_ptr, document)
        .and_then(|document_handle| {
            let runtime = unsafe { &*runtime_ptr };
            runtime
                .dom_host()
                .node(document_handle)
                .and_then(|node| node.as_document())
                .map(|document| document.base_url().clone())
        })
        .unwrap_or_else(|| fallback.clone())
}

fn sync_lightweight_popup_document_window_slots<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    document: v8::Local<'s, v8::Object>,
    window: v8::Local<'s, v8::Object>,
    base_url: &Url,
    referrer: &str,
) {
    sync_document_location_runtime_state_from_window(scope, document, window);
    if let Some(href) = window
        .get(scope, v8str(scope, "location").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .and_then(|location| location.get(scope, v8str(scope, "href").into()))
    {
        set_object_slot(scope, document, "URL", href);
        set_object_slot(scope, document, "documentURI", href);
    }
    if let Some(base_uri) = v8_string(scope, base_url.as_str()) {
        set_object_slot(scope, document, "baseURI", base_uri.into());
    }
    if let Some(referrer) = v8_string(scope, referrer) {
        set_object_slot(scope, document, "referrer", referrer.into());
    }
    set_document_associated_window(scope, document, window);
    install_lightweight_popup_document_stream_methods(scope, document, window);
}

fn install_lightweight_popup_document_stream_methods<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    document: v8::Local<'s, v8::Object>,
    window: v8::Local<'s, v8::Object>,
) {
    let Some(popup_id) = lightweight_popup_id_from_window(scope, window) else {
        return;
    };
    let data = v8::BigInt::new_from_u64(scope, popup_id);
    let _ = LightweightPopupDocumentStreamMethodsDeclaration::new(data).initialize(scope, document);
}

fn install_lightweight_popup_get_computed_style<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    document: DomHandle,
) {
    let document = v8::BigInt::new_from_u64(scope, document.index() as u64);
    let _ = LightweightPopupComputedStyleMethodDeclaration::new(document).initialize(scope, window);
}

fn lightweight_popup_get_computed_style_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if args.length() == 0 {
        throw_type_error(
            scope,
            "Failed to execute 'getComputedStyle' on 'Window': 1 argument required, but only 0 present.",
        );
        return;
    }
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set_null();
        return;
    };
    let Some(document) = child_window_handle_from_marker_data(scope, args.data()) else {
        rv.set_null();
        return;
    };
    let Some(target) = crate::native_bridge::node::current_or_live_delegate_node_arg_handle(
        scope,
        host_ptr,
        args.get(0),
    ) else {
        rv.set_null();
        return;
    };
    let target_document = unsafe { &*host_ptr }
        .dom_host()
        .node(target)
        .and_then(crate::dom::native::Node::owner_document);
    if target_document != Some(document) {
        rv.set_null();
        return;
    }

    unsafe { &*host_ptr }
        .drain_pending_style_invalidations_for_computed_style_read_for_document(document);
    let crate::window_host::ComputedStylePseudoArgument {
        forced_empty,
        pseudo_element,
        pseudo_key,
    } = crate::window_host::computed_style_pseudo_argument_from_function_args(scope, &args);
    let descriptor =
        ComputedStyleDescriptor::new(pseudo_key, ComputedStyleTargetKey::PopupDocument(document));
    let host = unsafe { &mut *host_ptr };
    let Some(style) = host
        .native_bridge_mut()
        .wrap_computed_style(scope, host_ptr, target, descriptor)
    else {
        rv.set_null();
        return;
    };
    set_private_value(
        scope,
        style,
        STYLE_DECLARATION_FORCED_EMPTY_COMPUTED_SLOT,
        v8::Boolean::new(scope, forced_empty).into(),
    );
    set_private_value(
        scope,
        style,
        STYLE_DECLARATION_TARGET_EMPTY_COMPUTED_SLOT,
        v8::Boolean::new(scope, false).into(),
    );
    set_private_value(
        scope,
        style,
        STYLE_DECLARATION_TARGET_CONTEXT_EPOCH_SLOT,
        v8::undefined(scope).into(),
    );
    set_private_value(
        scope,
        style,
        STYLE_DECLARATION_READ_DOCUMENT_SLOT,
        v8::Integer::new_from_unsigned(scope, document.index_u32()).into(),
    );
    let pseudo_value = pseudo_element
        .as_deref()
        .and_then(|pseudo_element| v8_string(scope, pseudo_element).map(Into::into))
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(
        scope,
        style,
        STYLE_DECLARATION_PSEUDO_ELEMENT_SLOT,
        pseudo_value,
    );
    let viewport = host.style_viewport();
    let width = viewport
        .width
        .map(|width| v8::Number::new(scope, width).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(scope, style, STYLE_DECLARATION_VIEWPORT_WIDTH_SLOT, width);
    let height = viewport
        .height
        .map(|height| v8::Number::new(scope, height).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(scope, style, STYLE_DECLARATION_VIEWPORT_HEIGHT_SLOT, height);
    let screen_width = viewport
        .screen_width
        .map(|width| v8::Number::new(scope, width).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(
        scope,
        style,
        STYLE_DECLARATION_SCREEN_WIDTH_SLOT,
        screen_width,
    );
    let screen_height = viewport
        .screen_height
        .map(|height| v8::Number::new(scope, height).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(
        scope,
        style,
        STYLE_DECLARATION_SCREEN_HEIGHT_SLOT,
        screen_height,
    );
    rv.set(style.into());
}

fn popup_document_final_url_with_request_fragment(mut final_url: Url, request_url: &Url) -> Url {
    if final_url.fragment().is_none()
        && let Some(fragment) = request_url.fragment()
    {
        final_url.set_fragment(Some(fragment));
    }
    final_url
}

fn enter_active_lightweight_popup_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(popup_id) = lightweight_popup_id_from_value(scope, args.data()) else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    let previous = enter_lightweight_popup_event_dispatch(scope, popup_id);
    rv.set(previous);
}

fn restore_active_lightweight_popup_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    restore_lightweight_popup_event_dispatch(scope, args.get(0));
}

fn lightweight_popup_id_from_value(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> Option<u64> {
    u64_from_value(scope, value).filter(|id| *id != 0)
}

fn u64_from_value(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> Option<u64> {
    if let Ok(big) = v8::Local::<v8::BigInt>::try_from(value) {
        let (id, lossless) = big.u64_value();
        return lossless.then_some(id);
    }
    value
        .number_value(scope)
        .filter(|value| value.is_finite() && *value >= 0.0 && value.fract() == 0.0)
        .map(|value| value as u64)
}

fn about_blank_url() -> Url {
    Url::parse("about:blank").expect("about:blank should parse")
}

fn urls_refer_to_same_document_except_fragment(current: Option<&Url>, target: &Url) -> bool {
    let Some(current) = current else {
        return false;
    };
    let mut current_without_fragment = current.clone();
    current_without_fragment.set_fragment(None);
    let mut target_without_fragment = target.clone();
    target_without_fragment.set_fragment(None);
    current_without_fragment == target_without_fragment
}

fn lightweight_popup_should_dispatch_hash_change(old_url: &str, new_url: &str) -> bool {
    if old_url == new_url {
        return false;
    }
    let Ok(old) = Url::parse(old_url) else {
        return false;
    };
    let Ok(new) = Url::parse(new_url) else {
        return false;
    };
    urls_refer_to_same_document_except_fragment(Some(&old), &new)
        && old.fragment() != new.fragment()
}

fn sync_lightweight_popup_window_location<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    href: &str,
    base_url: &Url,
    referrer: &str,
) {
    sync_window_location_runtime_state(scope, window, href);
    if let Some(document) = window
        .get(scope, v8str(scope, "document").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        sync_lightweight_popup_document_window_slots(scope, document, window, base_url, referrer);
    }
}

fn clear_lightweight_popup_window_document_event_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) {
    let undefined = v8::undefined(scope);
    set_private_value(
        scope,
        window,
        LIGHTWEIGHT_POPUP_EVENT_LISTENERS_SLOT,
        undefined.into(),
    );
    let null = v8::null(scope).into();
    for name in WINDOW_EVENT_HANDLER_PROPERTIES {
        let _ = window.set(scope, v8str(scope, name).into(), null);
    }
}

fn lightweight_popup_effective_navigation_kind(
    current_url: Option<&Url>,
    kind: crate::context_bootstrap::LocationNavigationKind,
) -> crate::context_bootstrap::LocationNavigationKind {
    if matches!(
        kind,
        crate::context_bootstrap::LocationNavigationKind::Assign
    ) && current_url.is_some_and(moli_url::is_about_blank)
    {
        return crate::context_bootstrap::LocationNavigationKind::Replace;
    }
    kind
}

fn lightweight_popup_location_href<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) -> Option<Url> {
    let location = window
        .get(scope, v8str(scope, "location").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())?;
    let href = location
        .get(scope, v8str(scope, "href").into())
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))?;
    Url::parse(&href).ok()
}

fn lightweight_popup_document_handle_for_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    document: v8::Local<'s, v8::Object>,
) -> Option<(*mut JsContextHost, DomHandle)> {
    let host_ptr = context_host_ptr_from_global_bridge(scope)?;
    let handle = crate::native_bridge::document::detached_native_handle_for_runtime(
        scope, host_ptr, document,
    )?;
    Some((host_ptr, handle))
}

fn lightweight_popup_document_write_session_active<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    document: v8::Local<'s, v8::Object>,
) -> bool {
    get_private_value(
        scope,
        document,
        LIGHTWEIGHT_POPUP_DOCUMENT_WRITE_SESSION_SLOT,
    )
    .is_some_and(|value| value.boolean_value(scope))
}

fn set_lightweight_popup_document_write_session<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    document: v8::Local<'s, v8::Object>,
    active: bool,
) {
    let value = v8::Boolean::new(scope, active);
    set_private_value(
        scope,
        document,
        LIGHTWEIGHT_POPUP_DOCUMENT_WRITE_SESSION_SLOT,
        value.into(),
    );
}

fn lightweight_popup_document_open_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let document = args.this();
    if let Some((host_ptr, document_handle)) =
        lightweight_popup_document_handle_for_callback(scope, document)
    {
        crate::native_bridge::document::set_detached_html_document_body_html(
            scope,
            host_ptr,
            document_handle,
            "",
        );
        set_lightweight_popup_document_write_session(scope, document, true);
    }
    rv.set(document.into());
}

fn lightweight_popup_document_write_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    lightweight_popup_document_write_or_writeln_callback(scope, args, rv, false);
}

fn lightweight_popup_document_writeln_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    lightweight_popup_document_write_or_writeln_callback(scope, args, rv, true);
}

fn lightweight_popup_document_write_or_writeln_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    append_newline: bool,
) {
    let document = args.this();
    let Some((host_ptr, document_handle)) =
        lightweight_popup_document_handle_for_callback(scope, document)
    else {
        rv.set_undefined();
        return;
    };
    let popup_id = lightweight_popup_id_from_value(scope, args.data());
    let writing_during_load = popup_id.is_some_and(|popup_id| {
        active_lightweight_popup_id(scope) == Some(popup_id)
            && !lightweight_popup_document_write_session_active(scope, document)
    });
    if writing_during_load {
        crate::native_bridge::document::set_detached_html_document_body_html(
            scope,
            host_ptr,
            document_handle,
            "",
        );
        set_lightweight_popup_document_write_session(scope, document, true);
    }
    let mut texts = Vec::with_capacity(args.length() as usize);
    for index in 0..args.length() {
        let Some(value) = args.get(index).to_string(scope) else {
            return;
        };
        texts.push(value.to_rust_string_lossy(scope));
    }
    let requirements = unsafe { &*host_ptr }.trusted_types_for_script_requirements(scope);
    let Some(trusted) = crate::context_bootstrap::trusted_document_write_text(scope, &args, &texts, requirements, append_newline) else {
        return;
    };
    let mut html = trusted.unwrap_or_else(|| texts.concat());
    if append_newline {
        html.push('\n');
    }
    crate::native_bridge::document::append_detached_html_document_body_html(
        scope,
        host_ptr,
        document_handle,
        &html,
    );
    rv.set_undefined();
}

fn lightweight_popup_document_close_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    set_lightweight_popup_document_write_session(scope, args.this(), false);
    rv.set_undefined();
}

fn lightweight_popup_javascript_url_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok(data) = v8::Local::<v8::Object>::try_from(args.data()) else {
        return;
    };
    let Some(popup_id) = data
        .get(
            scope,
            v8str(scope, LIGHTWEIGHT_POPUP_JAVASCRIPT_POPUP_ID_SLOT).into(),
        )
        .and_then(|value| lightweight_popup_id_from_value(scope, value))
    else {
        return;
    };
    let Some(document_id) = data
        .get(
            scope,
            v8str(scope, LIGHTWEIGHT_POPUP_JAVASCRIPT_DOCUMENT_ID_SLOT).into(),
        )
        .and_then(|value| u64_from_value(scope, value))
        .map(LightweightPopupDocumentId::new)
    else {
        return;
    };
    let Some(navigation_id) = data
        .get(
            scope,
            v8str(scope, LIGHTWEIGHT_POPUP_JAVASCRIPT_NAVIGATION_ID_SLOT).into(),
        )
        .and_then(|value| u64_from_value(scope, value))
    else {
        return;
    };
    let Some(source) = data
        .get(
            scope,
            v8str(scope, LIGHTWEIGHT_POPUP_JAVASCRIPT_SOURCE_SLOT).into(),
        )
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
    else {
        return;
    };
    let Some(host_ptr) = crate::util::context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    let host = unsafe { &mut *host_ptr };
    let task = LightweightPopupNavigationTaskToken::from_parts(
        LightweightPopupDocumentOwner::new(popup_id, document_id),
        LightweightPopupNavigationId::new(navigation_id),
    );
    if !host.lightweight_popup_committed_navigation_task_is_current(task) {
        return;
    }
    if let Err(error) =
        host.execute_lightweight_popup_window_javascript_url_source(scope, task, &source)
    {
        tracing::debug!(
            popup_id,
            navigation_id,
            error = %error,
            "lightweight popup javascript URL execution failed"
        );
    }
}

fn popup_document_response_should_ignore_navigation(
    status: u16,
    headers: &[(String, Vec<u8>)],
) -> bool {
    matches!(status, 204 | 205)
        || moli_web_mime::response_headers_indicate_attachment_download(headers)
}

/// 在 popup 自身 Realm 创建原生可信事件；scope/window/event_type 为作用域、目标 Window 和类型，返回完整 Event 或创建失败的 None；不读取页面可替换构造器。
fn lightweight_popup_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    event_type: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    let context = window.get_creation_context(scope)?;
    let scope = &mut v8::ContextScope::new(scope, context);
    crate::context_bootstrap::construct_original_event(scope, event_type)
}

/// 从原生初始化字典构造 popup popstate；scope/window/state 为作用域、目标和原状态，返回正确 backing/原型的可信 PopStateEvent，失败返回 None；保持 owner/task 派发边界。
fn lightweight_popup_pop_state_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    state: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Object>> {
    let context = window.get_creation_context(scope)?;
    let scope = &mut v8::ContextScope::new(scope, context);
    let constructor = crate::context_bootstrap::ensure_intrinsic_interface_constructor(scope, "PopStateEvent").ok()?;
    let init = LightweightPopupPopStateInitDeclaration::new(state).bind(scope).ok()?;
    let event_type = v8str(scope, "popstate");
    let event = {
        let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
        let scope = try_catch.init();
        constructor.new_instance(&scope, &[event_type.into(), init.into()])
    }?;
    crate::context_bootstrap::mark_event_trusted(scope, event);
    Some(event)
}
