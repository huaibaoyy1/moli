fn legacy_unforgeable_window_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = legacy_unforgeable_window_slot_value(scope, args.this(), WINDOW_SELF_SLOT) {
        rv.set(value);
    }
}

fn legacy_unforgeable_window_slot_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Option<v8::Local<'s, v8::Value>> {
    if let Some(value) = get_private_value(scope, receiver, slot) {
        return Some(value);
    }
    super::window_receiver::require_window_receiver(scope, receiver)
        .then(|| scope.get_current_context().global(scope).into())
}

/// `document.fullscreenEnabled` 与 `webkitFullscreenEnabled`：文档有浏览上下文且权限策略允许时为 `true`。
///
/// # 参数
/// - `scope`、`args`、`rv`：V8 getter 回调上下文、参数和返回槽。
///
/// # 返回
/// 合法 Document receiver 写入布尔值。
///
/// # 错误
/// 非 Document receiver 抛出 TypeError。
///
/// # 调用注意事项
/// 由 Document 原型模板调用。
pub(crate) fn document_fullscreen_enabled_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let document = native_bridge::node_runtime_and_handle_from_object_or_detached(scope, args.this())
        .ok()
        // SAFETY: 运行时指针属于 receiver 的文档，在本次回调内有效且只读。
        .map(|(runtime_ptr, handle)| (unsafe { &*runtime_ptr }, handle))
        .filter(|(runtime, handle)| runtime.dom_host().node(*handle).is_some_and(crate::dom::native::Node::is_document));
    let Some((runtime, handle)) = document else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    // 没有浏览上下文的文档（如 `new Document()`）不能全屏；其余取决于权限策略。
    let enabled = runtime.document_has_browsing_context(handle)
        && context_host_ptr_from_global_bridge(scope)
            .and_then(|host| unsafe { &*host }.document_permissions_policy_for_document_handle(handle))
            .is_none_or(|policy| policy.fullscreen_enabled());
    rv.set_bool(enabled);
}

/// 接受 `fullscreenEnabled` 的宽容 setter 调用且不改变只读能力值。
///
/// # 参数
/// - `_scope`、`_args`、`_rv`：V8 setter 回调上下文、参数和未使用返回槽。
///
/// # 返回
/// 无返回值。
///
/// # 错误
/// 不抛出错误。
///
/// # 调用注意事项
/// 保持既有模板 setter 行为。
pub(crate) fn document_fullscreen_enabled_lenient_setter<'s>(
    _scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
}

pub(in crate::context_bootstrap) fn define_replaceable_window_property(
    scope: &mut v8::PinScope<'_, '_>,
    receiver: v8::Local<'_, v8::Object>,
    name: &'static str,
    value: v8::Local<'_, v8::Value>,
) {
    if !super::window_receiver::require_window_receiver(scope, receiver) {
        return;
    }
    match receiver.define_own_property(
        scope,
        v8str(scope, name).into(),
        value,
        v8::PropertyAttribute::NONE,
    ) {
        Some(true) => {}
        Some(false) => throw_type_error(
            scope,
            &format!("Failed to replace non-configurable Window.{name} property."),
        ),
        None => {}
    }
}

fn window_origin_replaceable_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !super::window_receiver::require_window_receiver(scope, args.this()) {
        return;
    }
    let value = get_private_value(scope, args.this(), WINDOW_ORIGIN_RUNTIME_SLOT)
        .or_else(|| {
            let global = scope.get_current_context().global(scope);
            get_private_value(scope, global, WINDOW_ORIGIN_RUNTIME_SLOT)
        })
        .unwrap_or_else(|| v8str(scope, "null").into());
    rv.set(value);
}

fn window_scroll_x_replaceable_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !super::window_receiver::require_window_receiver(scope, args.this()) {
        return;
    }
    let value = get_private_value(scope, args.this(), WINDOW_SCROLL_X_SLOT)
        .or_else(|| {
            let global = scope.get_current_context().global(scope);
            get_private_value(scope, global, WINDOW_SCROLL_X_SLOT)
        })
        .and_then(|value| value.number_value(scope))
        .unwrap_or(0.0);
    rv.set(v8::Number::new(scope, value).into());
}

fn window_screen_position_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !super::window_receiver::require_window_receiver(scope, args.this()) {
        return;
    }
    let Some(name) = callback_data_item(
        scope,
        &args,
        WINDOW_SURFACE_REPLACEABLE_NAMES,
        "Window positions",
    ) else {
        return;
    };
    let receiver = callback_this_object(scope, &args);
    let vertical = matches!(name, "screenY" | "screenTop");
    let configured = crate::fingerprint_profile::for_object(scope, receiver)
        .and_then(|profile| profile.section("screen")?.get(if vertical { "screenY" } else { "screenX" })?.as_i64())
        .and_then(|value| i32::try_from(value).ok());
    if let Some(position) = configured { rv.set_int32(position); return; }
    let position = super::window_accessors::window_host_ptr(scope, receiver)
        .and_then(|host| unsafe { &*host }.viewport_surface())
        .map(|surface| {
            if matches!(name, "screenX" | "screenLeft") {
                surface.window_x
            } else {
                surface.window_y
            }
        })
        .unwrap_or(crate::protocol_types::ViewportSurface::default().window_x);
    rv.set_int32(position);
}

fn define_legacy_unforgeable_window_property<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Result<()> {
    let getter = v8::Function::builder(legacy_unforgeable_window_getter)
        .constructor_behavior(v8::ConstructorBehavior::Throw)
        .build(scope)
        .ok_or_else(|| anyhow!("failed to build window getter"))?;
    getter.set_name(v8str(scope, "get window"));
    define_get_set_property(
        scope,
        object,
        v8str(scope, "window").into(),
        getter.into(),
        v8::undefined(scope).into(),
        v8::PropertyAttribute::DONT_DELETE,
        "window",
    )
}

fn legacy_unforgeable_self_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = legacy_unforgeable_window_slot_value(scope, args.this(), WINDOW_SELF_SLOT) {
        rv.set(value);
    }
}

fn replaceable_window_alias_set<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    name: &'static str,
) {
    define_replaceable_window_property(scope, args.this(), name, args.get(0));
}

fn replaceable_self_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    replaceable_window_alias_set(scope, args, "self");
}

fn legacy_unforgeable_parent_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = legacy_unforgeable_window_slot_value(scope, args.this(), WINDOW_PARENT_SLOT) {
        rv.set(value);
    }
}

fn replaceable_parent_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    replaceable_window_alias_set(scope, args, "parent");
}

fn legacy_unforgeable_top_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = legacy_unforgeable_window_slot_value(scope, args.this(), WINDOW_TOP_SLOT) {
        rv.set(value);
    }
}

fn legacy_unforgeable_frames_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = legacy_unforgeable_window_slot_value(scope, args.this(), WINDOW_FRAMES_SLOT) {
        rv.set(value);
    }
}

fn replaceable_frames_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    replaceable_window_alias_set(scope, args, "frames");
}

fn callback_this_object<'s>(
    _scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> v8::Local<'s, v8::Object> {
    args.this()
}

fn hidden_slot_value_for_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Option<v8::Local<'s, v8::Value>> {
    if let Some(value) =
        get_private_value(scope, receiver, slot).filter(|value| !value.is_undefined())
    {
        return Some(value);
    }
    if window_surface_slot_uses_legacy_hidden_fallback(slot)
        && let Some(value) =
            object_hidden_value(scope, receiver, slot).filter(|value| !value.is_undefined())
    {
        return Some(value);
    }
    let global = scope.get_current_context().global(scope);
    if let Some(value) =
        get_private_value(scope, global, slot).filter(|value| !value.is_undefined())
    {
        return Some(value);
    }
    if window_surface_slot_uses_legacy_hidden_fallback(slot) {
        return global_hidden_value(scope, slot).filter(|value| !value.is_undefined());
    }
    None
}

fn window_surface_slot_uses_legacy_hidden_fallback(slot: &str) -> bool {
    matches!(slot, WINDOW_CUSTOM_ELEMENTS_SLOT | WINDOW_PERFORMANCE_SLOT)
}

fn window_surface_slot_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some((slot, detached_fallback)) = super::window_receiver::bound_callback_data_item(
        scope,
        &args,
        WINDOW_SURFACE_SLOTS,
        "Window surface slots",
    ) else {
        rv.set_undefined();
        return;
    };
    let receiver = callback_this_object(scope, &args);
    if slot == WINDOW_INDEXED_DB_SURFACE_SLOT {
        if let Some(value) = detached_fallback {
            rv.set(value);
            return;
        }
        match ensure_indexed_db_runtime_state(scope).map(Into::into) {
            Some(value) => rv.set(value),
            None => rv.set_undefined(),
        }
        return;
    }
    // Lightweight popup shells share their opener's V8 realm but have their
    // own associated objects. Do not materialize the opener's lazy surface.
    if matches!(slot, WINDOW_NAVIGATOR_SLOT | WINDOW_EXTERNAL_SLOT)
        && crate::native_bridge::lightweight_popup_id_from_window(scope, receiver).is_some()
    {
        rv.set(
            get_private_value(scope, receiver, slot)
                .or(detached_fallback)
                .unwrap_or_else(|| v8::undefined(scope).into()),
        );
        return;
    }
    match super::window_lazy_surface::ensure_window_lazy_surface_value(scope, receiver, slot) {
        Ok(Some(value)) => {
            rv.set(value);
            return;
        }
        Ok(None) => {}
        Err(error) => {
            throw_error(
                scope,
                &format!("Failed to materialize Window surface: {error}"),
            );
            return;
        }
    }
    match hidden_slot_value_for_receiver(scope, receiver, slot).or(detached_fallback) {
        Some(value) => rv.set(value),
        None => rv.set_undefined(),
    }
}

pub(in crate::context_bootstrap) fn window_surface_replaceable_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(name) = callback_data_item(
        scope,
        &args,
        WINDOW_SURFACE_REPLACEABLE_NAMES,
        "Window surface replaceable names",
    ) else {
        return;
    };
    let receiver = callback_this_object(scope, &args);
    define_replaceable_window_property(scope, receiver, name, args.get(0));
}

fn window_name_runtime_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !super::window_receiver::require_window_receiver(scope, args.this()) {
        return;
    }
    let receiver = callback_this_object(scope, &args);
    if child_context_handle_from_owner(scope, receiver).is_none()
        && let Some(host_ptr) = context_host_ptr_from_global_bridge(scope)
    {
        let host = unsafe { &*host_ptr };
        let name = if host.browsing_context_is_closed() {
            String::new()
        } else {
            host.browsing_context_name().get()
        };
        rv.set(v8::String::new(scope, &name).unwrap().into());
        return;
    }
    let value = get_private_value(scope, receiver, WINDOW_NAME_SLOT)
        .unwrap_or_else(|| v8::String::empty(scope).into());
    rv.set(value);
}

fn window_name_runtime_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !super::window_receiver::require_window_receiver(scope, args.this()) {
        return;
    }
    let receiver = callback_this_object(scope, &args);
    let next = args
        .get(0)
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_default();
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        let host = unsafe { &mut *host_ptr };
        if let Some(handle) = child_context_handle_from_owner(scope, receiver) {
            host.set_child_browsing_context_name(handle, next.clone());
        } else {
            if host.browsing_context_is_closed() {
                return;
            }
            host.browsing_context_name().set(next.clone());
        }
    }
    if let Some(value) = v8::String::new(scope, &next) {
        set_private_value(scope, receiver, WINDOW_NAME_SLOT, value.into());
    }
}

fn window_status_runtime_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let receiver = callback_this_object(scope, &args);
    if !super::window_receiver::require_window_receiver(scope, receiver) {
        return;
    }
    rv.set(
        get_private_value(scope, receiver, WINDOW_STATUS_RUNTIME_SLOT)
            .unwrap_or_else(|| v8::String::empty(scope).into()),
    );
}

fn window_status_runtime_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let receiver = callback_this_object(scope, &args);
    if !super::window_receiver::require_window_receiver(scope, receiver) {
        return;
    }
    let Some(next) = args.get(0).to_string(scope) else {
        return;
    };
    set_private_value(scope, receiver, WINDOW_STATUS_RUNTIME_SLOT, next.into());
}

fn install_public_window_surface_accessors<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) -> Result<()> {
    super::window_accessors::install_window_bar_props(scope, global)?;
    let history_slot = window_surface_callback_data(scope, global, WINDOW_HISTORY_SLOT);
    let navigation_slot = window_surface_callback_data(scope, global, WINDOW_NAVIGATION_SLOT);
    let navigator_slot = window_surface_callback_data(scope, global, WINDOW_NAVIGATOR_SLOT);
    let external_slot = window_surface_callback_data(scope, global, WINDOW_EXTERNAL_SLOT);
    let screen_slot = window_surface_callback_data(scope, global, WINDOW_SCREEN_SLOT);
    let speech_synthesis_slot =
        window_surface_callback_data(scope, global, WINDOW_SPEECH_SYNTHESIS_SLOT);
    let custom_elements_slot =
        window_surface_callback_data(scope, global, WINDOW_CUSTOM_ELEMENTS_SLOT);
    let crypto_slot = window_surface_callback_data(scope, global, WINDOW_CRYPTO_SLOT);
    let performance_slot = window_surface_callback_data(scope, global, WINDOW_PERFORMANCE_SLOT);
    let visual_viewport_slot =
        window_surface_callback_data(scope, global, WINDOW_VISUAL_VIEWPORT_SLOT);
    let indexed_db_slot =
        window_surface_callback_data(scope, global, WINDOW_INDEXED_DB_SURFACE_SLOT);
    let callback_data_registry = v8::Array::new_with_elements(
        scope,
        &[
            history_slot,
            navigation_slot,
            navigator_slot,
            screen_slot,
            speech_synthesis_slot,
            custom_elements_slot,
            crypto_slot,
            performance_slot,
            visual_viewport_slot,
            indexed_db_slot,
            external_slot,
        ],
    );
    set_private_value(
        scope,
        global,
        WINDOW_SURFACE_CALLBACK_DATA_REGISTRY_SLOT,
        callback_data_registry.into(),
    );
    let navigation_name = callback_data_index_value(
        scope,
        window_surface_replaceable_name_index("navigation").unwrap(),
    );
    let screen_name = callback_data_index_value(
        scope,
        window_surface_replaceable_name_index("screen").unwrap(),
    );
    let performance_name = callback_data_index_value(
        scope,
        window_surface_replaceable_name_index("performance").unwrap(),
    );
    let visual_viewport_name = callback_data_index_value(
        scope,
        window_surface_replaceable_name_index("visualViewport").unwrap(),
    );
    let origin_name = callback_data_index_value(
        scope,
        window_surface_replaceable_name_index("origin").unwrap(),
    );
    let inner_width_name = callback_data_index_value(
        scope,
        window_surface_replaceable_name_index("innerWidth").unwrap(),
    );
    let length_name = callback_data_index_value(
        scope,
        window_surface_replaceable_name_index("length").unwrap(),
    );
    let event_name = callback_data_index_value(
        scope,
        window_surface_replaceable_name_index("event").unwrap(),
    );
    let outer_height_name = callback_data_index_value(
        scope,
        window_surface_replaceable_name_index("outerHeight").unwrap(),
    );
    let scroll_x_name = callback_data_index_value(
        scope,
        window_surface_replaceable_name_index("scrollX").unwrap(),
    );
    let screen_left_name = callback_data_index_value(
        scope,
        window_surface_replaceable_name_index("screenLeft").unwrap(),
    );
    let screen_top_name = callback_data_index_value(
        scope,
        window_surface_replaceable_name_index("screenTop").unwrap(),
    );
    let screen_x_name = callback_data_index_value(
        scope,
        window_surface_replaceable_name_index("screenX").unwrap(),
    );
    let screen_y_name = callback_data_index_value(
        scope,
        window_surface_replaceable_name_index("screenY").unwrap(),
    );

    WindowPublicSurfaceAccessorsDeclaration {
        history_slot,
        navigation_slot,
        navigator_slot,
        screen_slot,
        speech_synthesis_slot,
        custom_elements_slot,
        crypto_slot,
        performance_slot,
        visual_viewport_slot,
        indexed_db_slot,
        navigation_name,
        screen_name,
        performance_name,
        visual_viewport_name,
        history: (),
        navigation: (),
        navigator: (),
        screen: (),
        speech_synthesis: (),
        custom_elements: (),
        crypto: (),
        performance: (),
        visual_viewport: (),
        local_storage: (),
        session_storage: (),
        indexed_db: (),
        name: (),
        status: (),
    }
    .initialize(scope, global)?;
    WindowLegacySurfaceAccessorsDeclaration {
        navigator_slot,
        external_slot,
        client_information: (),
        external: (),
    }
    .initialize(scope, global)?;
    WindowAdditionalReplaceableAccessorsDeclaration {
        origin_name,
        inner_width_name,
        length_name,
        event_name,
        outer_height_name,
        scroll_x_name,
        screen_left_name,
        screen_top_name,
        screen_x_name,
        screen_y_name,
        origin: (),
        inner_width: (),
        length: (),
        event: (),
        outer_height: (),
        scroll_x: (),
        screen_left: (),
        screen_top: (),
        screen_x: (),
        screen_y: (),
    }
    .initialize(scope, global)?;
    Ok(())
}

pub(crate) fn install_lightweight_popup_legacy_objects<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    navigator: v8::Local<'s, v8::Object>,
) -> Result<()> {
    super::window_accessors::install_window_bar_props(scope, window)?;
    let external = super::external::build_external_object(scope)?;
    set_private_value(scope, window, WINDOW_NAVIGATOR_SLOT, navigator.into());
    set_private_value(scope, window, WINDOW_EXTERNAL_SLOT, external.into());
    let navigator_slot = window_surface_callback_data(scope, window, WINDOW_NAVIGATOR_SLOT);
    let external_slot = window_surface_callback_data(scope, window, WINDOW_EXTERNAL_SLOT);
    WindowLegacySurfaceAccessorsDeclaration {
        navigator_slot,
        external_slot,
        client_information: (),
        external: (),
    }
    .initialize(scope, window)?;
    let constructor = super::ensure_intrinsic_interface_constructor(scope, "External")?;
    crate::util::define_non_enumerable_static_property(
        scope,
        window,
        "External",
        constructor.into(),
    );
    Ok(())
}

fn window_surface_callback_data<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> v8::Local<'s, v8::Value> {
    let index = window_surface_slot_index(slot).expect("Window surface slot should be registered");
    let fallback = hidden_slot_value_for_receiver(scope, global, slot)
        .unwrap_or_else(|| v8::undefined(scope).into());
    super::window_receiver::bound_callback_data(scope, index, global, fallback)
}

pub(super) fn update_window_surface_detached_fallback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    slot: &'static str,
    value: v8::Local<'s, v8::Value>,
) {
    let index = window_surface_slot_index(slot)
        .unwrap_or_else(|| panic!("Window surface slot `{slot}` is not registered"));
    let data = get_private_value(scope, receiver, WINDOW_SURFACE_CALLBACK_DATA_REGISTRY_SLOT)
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
        .and_then(|registry| registry.get_index(scope, index as u32))
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
        .unwrap_or_else(|| panic!("missing Window callback data for `{slot}`"));
    assert_eq!(
        data.set_index(scope, 2, value),
        Some(true),
        "failed to update detached Window fallback for `{slot}`"
    );
}

fn window_surface_slot_index(slot: &str) -> Option<usize> {
    WINDOW_SURFACE_SLOTS
        .iter()
        .position(|candidate| *candidate == slot)
}

/// 生成 `window_surface_replaceable_setter` 的回调数据；`name` 必须已登记在 `WINDOW_SURFACE_REPLACEABLE_NAMES`。
pub(in crate::context_bootstrap) fn window_surface_replaceable_data<'s>(scope: &mut v8::PinScope<'s, '_, ()>, name: &str) -> v8::Local<'s, v8::Value> {
    callback_data_index_value(scope, window_surface_replaceable_name_index(name).expect("Window replaceable name should be registered"))
}

fn window_surface_replaceable_name_index(name: &str) -> Option<usize> {
    WINDOW_SURFACE_REPLACEABLE_NAMES
        .iter()
        .position(|candidate| *candidate == name)
}

const WINDOW_SURFACE_SLOTS: &[&str] = &[
    WINDOW_HISTORY_SLOT,
    WINDOW_NAVIGATION_SLOT,
    WINDOW_NAVIGATOR_SLOT,
    WINDOW_SCREEN_SLOT,
    WINDOW_SPEECH_SYNTHESIS_SLOT,
    WINDOW_CUSTOM_ELEMENTS_SLOT,
    WINDOW_CRYPTO_SLOT,
    WINDOW_PERFORMANCE_SLOT,
    WINDOW_VISUAL_VIEWPORT_SLOT,
    WINDOW_INDEXED_DB_SURFACE_SLOT,
    WINDOW_EXTERNAL_SLOT,
];

const WINDOW_SURFACE_CALLBACK_DATA_REGISTRY_SLOT: &str = "__moliWindowSurfaceCallbackDataRegistry";

const WINDOW_SURFACE_REPLACEABLE_NAMES: &[&str] = &[
    "clientInformation",
    "external",
    "navigation",
    "screen",
    "performance",
    "visualViewport",
    "origin",
    "innerWidth",
    "length",
    "event",
    "outerHeight",
    "scrollX",
    "innerHeight",
    "outerWidth",
    "devicePixelRatio",
    "scrollY",
    "pageXOffset",
    "pageYOffset",
    "screenLeft",
    "screenTop",
    "screenX",
    "screenY",
];

fn child_context_handle_from_owner<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner: v8::Local<'s, v8::Object>,
) -> Option<DomHandle> {
    private_child_context_handle_from_object(scope, owner)
}

fn private_child_context_handle_from_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<DomHandle> {
    let value = get_private_value(scope, object, CHILD_BROWSING_CONTEXT_HANDLE_SLOT)?;
    dom_handle_from_value(scope, value)
}

fn dom_handle_from_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<DomHandle> {
    let n = value.number_value(scope)?;
    if n.is_finite() && n >= 0.0 && n.fract() == 0.0 {
        Some(DomHandle::new(n as usize))
    } else {
        None
    }
}

fn child_window_eval_base_url<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) -> Option<url::Url> {
    // Child frames do not eagerly get their own native V8 Context in the
    // normal page lifecycle yet. The child Window shell still carries the
    // location state we need for eval/module resolution, including after the
    // iframe has been detached and author script only holds contentWindow.
    let location = object_own_hidden_value(scope, window, WINDOW_LOCATION_SLOT)
        .filter(|value| !value.is_undefined())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())?;
    location_href_slot(scope, location).and_then(|href| url::Url::parse(&href).ok())
}

fn run_child_window_eval_expression<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    handle: DomHandle,
    expression: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let base_url = child_window_eval_base_url(scope, window);
    // This intentionally runs the saved child Window object directly instead
    // of resolving `handle` through the live child-frame registry. Blink keeps
    // an initialized detached WindowProxy usable by author-held references; in
    // our current single-context model, the closest owner boundary is the
    // retained child Window shell.
    //
    // Passing the expression as an eval argument is also deliberate: V8 parses
    // the author source, so dynamic import goes through the normal V8
    // HostImportModuleDynamically callback. Avoid source-string prefix checks
    // such as "import(" here.
    let source = v8_string(
        scope,
        r#"(function(window, __expr) {
    const document = window.document;
    return (function(window, document, globalThis) {
        with (window) {
            return eval(__expr);
        }
    }).call(window, window, document, window);
})"#,
    )?;
    let origin = base_url.as_ref().map(|base_url| {
        create_script_origin_with_base_url(scope, base_url.as_str(), 0, Some(base_url))
    });
    let function = v8::Script::compile(scope, source, origin.as_ref())
        .and_then(|script| crate::script_execution::execute_compiled_script(scope, script))
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())?;
    let expression = v8_string(scope, expression)?;

    let previous_active_child = native_bridge::enter_active_child_window_scope(scope, Some(handle));
    let previous_active_child = v8::Global::new(scope, previous_active_child);
    let previous_continuation_data = scope.get_continuation_preserved_embedder_data();
    // The active child marker and continuation data are the bridge between the
    // child Window shell and module/network machinery that still runs in the
    // main native context. Restore both immediately after the eval call.
    if let Some(base_url) = base_url.as_ref()
        && let Some(value) = script_base_url_continuation_data(scope, base_url)
    {
        scope.set_continuation_preserved_embedder_data(value);
    }
    let result = crate::util::call_script_visible_function(
        scope,
        function,
        window.into(),
        &[window.into(), expression.into()],
        "child Window eval",
    );
    scope.set_continuation_preserved_embedder_data(previous_continuation_data);
    let previous_active_child = v8::Local::new(scope, &previous_active_child);
    native_bridge::restore_active_child_window_scope(scope, previous_active_child);

    result.map(|value| mark_detached_child_eval_promise_handled(scope, handle, value))
}

fn mark_detached_child_eval_promise_handled<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    handle: DomHandle,
    value: v8::Local<'s, v8::Value>,
) -> v8::Local<'s, v8::Value> {
    // Detached child eval can still return the promise created by V8 for
    // import(). If the child browsing context is no longer live, treat that
    // promise as owned by the inactive context so a later rejected dynamic
    // import does not become a top-level unhandled rejection in the parent WPT
    // harness. Keep this limited to real V8 promises and detached children.
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return value;
    };
    if unsafe { &*host_ptr }.child_browsing_context_is_live(handle) {
        return value;
    }
    let Ok(promise) = v8::Local::<v8::Promise>::try_from(value) else {
        return value;
    };
    let promise_value: v8::Local<'s, v8::Value> = promise.into();
    let Ok(promise_object) = v8::Local::<v8::Object>::try_from(promise_value) else {
        return value;
    };
    let Some(catch) = promise_object
        .get(scope, v8str(scope, "catch").into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
    else {
        return value;
    };
    let Some(noop) = v8::Function::builder(window_noop_callback).build(scope) else {
        return value;
    };
    let _ = catch.call(scope, promise_object.into(), &[noop.into()]);
    value
}

fn evaluate_child_window_expression<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    handle: DomHandle,
    expression: &str,
) -> Result<v8::Local<'s, v8::Value>> {
    let eval_key = v8str(scope, "eval");
    let own_eval = window
        .get(scope, eval_key.into())
        .ok_or_else(|| anyhow!("failed to capture child Window eval"))?;
    let intrinsic_eval = get_private_value(scope, window, WINDOW_INTRINSIC_EVAL_SLOT)
        .ok_or_else(|| anyhow!("missing child Window intrinsic eval"))?;
    if !window
        .define_own_property(
            scope,
            eval_key.into(),
            intrinsic_eval,
            v8::PropertyAttribute::DONT_ENUM,
        )
        .unwrap_or(false)
    {
        bail!("failed to expose child Window intrinsic eval");
    }

    let result = {
        let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
        let mut scope = try_catch.init();
        run_child_window_eval_expression(&mut scope, window, handle, expression)
            .map(|value| v8::Global::new(&scope, value))
            .ok_or_else(|| {
                let message = scope
                    .message()
                    .map(|message| message.get(&scope).to_rust_string_lossy(&scope))
                    .or_else(|| {
                        scope
                            .exception()
                            .and_then(|value| value.to_string(&scope))
                            .map(|value| value.to_rust_string_lossy(&scope))
                    })
                    .unwrap_or_else(|| "failed to run child window eval source".to_owned());
                anyhow!(message)
            })
    };

    if !window
        .define_own_property(
            scope,
            eval_key.into(),
            own_eval,
            v8::PropertyAttribute::DONT_ENUM,
        )
        .unwrap_or(false)
    {
        bail!("failed to restore child Window eval");
    }

    result.map(|value| v8::Local::new(scope, &value))
}

fn child_window_eval_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if args.length() < 1 {
        rv.set_undefined();
        return;
    }

    let argument = args.get(0);
    if !argument.is_string() {
        rv.set(argument);
        return;
    }

    let receiver = callback_this_object(scope, &args);
    let Some(handle) = child_context_handle_from_owner(scope, receiver) else {
        rv.set(argument);
        return;
    };
    let Some(expression) = argument
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
    else {
        rv.set(argument);
        return;
    };

    match evaluate_child_window_expression(scope, receiver, handle, &expression) {
        Ok(value) => rv.set(value),
        Err(error) => {
            let exception = v8::Exception::error(
                scope,
                v8_string(scope, &error.to_string())
                    .unwrap_or_else(|| v8str(scope, "child window eval failed")),
            );
            scope.throw_exception(exception);
        }
    }
}

pub(crate) fn install_child_window_eval_runtime_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) -> Result<()> {
    let inherited_or_intrinsic_eval = get_private_value(scope, window, WINDOW_INTRINSIC_EVAL_SLOT)
        .filter(|value| value.is_function())
        .or_else(|| {
            window
                .get(scope, v8str(scope, "eval").into())
                .filter(|value| value.is_function())
        })
        .or_else(|| {
            let global = scope.get_current_context().global(scope);
            get_private_value(scope, global, WINDOW_INTRINSIC_EVAL_SLOT)
        })
        .ok_or_else(|| anyhow!("failed to resolve child Window intrinsic eval"))?;
    set_private_value(
        scope,
        window,
        WINDOW_INTRINSIC_EVAL_SLOT,
        inherited_or_intrinsic_eval,
    );
    let eval = v8::Function::builder(child_window_eval_callback)
        .build(scope)
        .ok_or_else(|| anyhow!("failed to create child window eval callback"))?;
    let _ = window.define_own_property(
        scope,
        v8str(scope, "eval").into(),
        eval.into(),
        v8::PropertyAttribute::DONT_ENUM,
    );
    Ok(())
}

pub(crate) fn set_interface_prototype_constructor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    prototype: v8::Local<'s, v8::Object>,
    public_constructor: v8::Local<'s, v8::Value>,
) -> Result<()> {
    if prototype.define_own_property(
        scope,
        v8str(scope, "constructor").into(),
        public_constructor,
        v8::PropertyAttribute::DONT_ENUM,
    ) != Some(true)
    {
        return Err(anyhow!("failed to set intrinsic prototype constructor"));
    }
    Ok(())
}

pub(crate) fn window_realm_secure_context_available<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) -> bool {
    get_private_value(scope, window, WINDOW_SECURE_CONTEXT_AVAILABLE_SLOT)
        .is_some_and(|value| value.is_true())
}

fn install_window_runtime_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    runtime: &DocumentRuntime,
    secure_context_url: &url::Url,
) -> Result<()> {
    let secure_context_available = moli_url::is_potentially_trustworthy_url(secure_context_url);
    set_private_value(
        scope,
        global,
        WINDOW_SECURE_CONTEXT_AVAILABLE_SLOT,
        v8::Boolean::new(scope, secure_context_available).into(),
    );
    install_webassembly_runtime_state(scope, global)?;
    install_webidl_collection_iterator_intrinsics(scope, global)?;

    install_window_location_history_navigation_runtime_state(
        scope,
        global,
        runtime.document_url().as_str(),
    )?;
    let origin = if runtime.document_sandbox_policy().forces_opaque_origin {
        "null".into()
    } else {
        moli_url::origin_ascii_serialization(runtime.document_url())
    };
    set_window_origin_runtime_state(scope, global, &origin)?;

    let console = build_window_console_object(scope)?;
    WindowBootstrapGlobalSlotsDeclaration::new(
        console,
        global,
        global,
        global,
        global,
        secure_context_available,
        "",
        console,
    )
    .initialize(scope, global)
    .map_err(|error| anyhow!("failed to initialize Window bootstrap slots: {error}"))?;
    define_legacy_unforgeable_window_property(scope, global)?;
    define_legacy_unforgeable_document_property(scope, global)?;
    // Blink exposes `self`, `parent`, and `frames` as [Replaceable], while
    // `top` stays [LegacyUnforgeable]. We mirror that split so top-level
    // classic-script declarations like `var parent = ...` work, without letting
    // DOM named items shadow the builtins.
    WindowLegacyAliasAccessorsDeclaration::default().initialize(scope, global)?;
    // Read the existing V8 intrinsic without compiling a script or invoking
    // Window's DOM named-property interceptors during bootstrap.
    let intrinsic_eval = global
        .get_real_named_property(scope, v8str(scope, "eval").into())
        .filter(|value| value.is_function())
        .ok_or_else(|| anyhow!("failed to resolve intrinsic eval"))?;
    set_private_value(scope, global, WINDOW_INTRINSIC_EVAL_SLOT, intrinsic_eval);
    WindowEvalGlobalDeclaration::new(intrinsic_eval)
        .initialize(scope, global)
        .map_err(|error| anyhow!("failed to initialize Window intrinsic eval: {error}"))?;
    // Window is a [Global] WebIDL interface. Its members are own properties of
    // the global object, not duplicate properties on Window.prototype.
    WindowComputedStyleMethodDeclaration::default()
        .initialize(scope, global)
        .map_err(|error| anyhow!(error.to_string()))?;
    sync_document_runtime_state(scope, global);
    install_navigator_runtime_state(scope, global, secure_context_available)?;
    let document_loader = runtime
        .current_document_resource_loader()
        .expect("Window bootstrap requires the committed Document resource authority");
    bind_window_navigator_identity_seed(
        scope,
        global,
        document_loader.request_client().browser_identity(),
    )?;
    super::exposed_interfaces::filter_window_exposed_interfaces(
        scope,
        global,
        secure_context_available,
    )?;
    install_trusted_types_runtime_state(scope, global)?;
    install_window_crypto_runtime_state(scope, global, secure_context_available)?;
    install_css_runtime_state(scope, global)?;
    install_default_window_performance_seed(scope, global)?;
    install_chrome_runtime_state(scope, global)?;
    install_storage_runtime_state(scope, global)?;
    network_host::initialize_fetch_realm_helpers(scope)?;
    install_public_window_surface_accessors(scope, global)?;

    Ok(())
}

