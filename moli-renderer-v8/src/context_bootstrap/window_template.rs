use super::{
    canvas::window_create_image_bitmap_callback,
    ensure_intrinsic_interface_prototype,
    indexed_db::window_indexed_db_getter,
    location_runtime::{window_location_setter, window_navigation_setter},
    media_queries::window_match_media_callback,
    navigation_callbacks::{
        window_history_getter, window_location_getter, window_navigation_getter,
    },
    selection_surface::window_get_selection_callback,
    web_storage::{window_local_storage_getter, window_session_storage_getter},
    window_accessors::*,
    window_events::*,
    runtime_state::{window_surface_replaceable_data, window_surface_replaceable_setter},
    window_runtime::*,
};
use crate::web_api_interfaces;
use crate::{
    network_host,
    queue_microtask::window_queue_microtask_callback,
    util::{global_constructor_object, v8str},
    window_host,
};
use anyhow::{Result, anyhow};
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Window, enumerable, selectable)]
struct WindowEarlyTemplateMethodsDeclaration {
    #[webapi(method, length = 1, callback = window_host::window_set_timeout_callback)]
    set_timeout: (),

    #[webapi(method, length = 1, callback = window_host::window_set_interval_callback)]
    set_interval: (),

    #[webapi(method, length = 0, callback = window_host::window_clear_timer_callback)]
    clear_timeout: (),

    #[webapi(method, length = 0, callback = window_host::window_clear_timer_callback)]
    clear_interval: (),

    #[webapi(method, length = 1, callback = window_host::window_post_message_callback)]
    post_message: (),

    #[webapi(
        method,
        length = 1,
        callback = window_queue_microtask_callback
    )]
    queue_microtask: (),

    #[webapi(
        method,
        length = 1,
        callback = window_host::window_get_computed_style_callback
    )]
    get_computed_style: (),

    #[webapi(method, length = 1, callback = window_structured_clone_callback)]
    structured_clone: (),

    #[webapi(method, length = 0, callback = window_stop_callback)]
    stop: (),

    #[webapi(method, length = 0, callback = window_noop_callback)]
    print: (),

    #[webapi(method, length = 0, callback = window_open_callback)]
    open: (),

    #[webapi(method, length = 0, callback = window_close_callback)]
    close: (),

    #[webapi(method, length = 0, callback = window_noop_callback)]
    focus: (),

    #[webapi(method, length = 0, callback = window_noop_callback)]
    blur: (),

    #[webapi(method, length = 0, callback = window_const_false_callback)]
    find: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Window, enumerable, selectable)]
struct WindowObsoleteTemplateMethodsDeclaration {
    #[webapi(method, length = 0, callback = window_obsolete_noop_callback)]
    capture_events: (),

    #[webapi(method, length = 0, callback = window_obsolete_noop_callback)]
    release_events: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Window, enumerable, selectable)]
struct WindowPostNetworkTemplateMethodsDeclaration {
    #[webapi(
        method = "createImageBitmap",
        length = 1,
        returns_promise,
        callback = window_create_image_bitmap_callback
    )]
    create_image_bitmap: (),

    #[webapi(method, length = 0, callback = window_alert_callback)]
    alert: (),

    #[webapi(method, length = 0, callback = window_confirm_callback)]
    confirm: (),

    #[webapi(method, length = 1, callback = window_report_error_callback)]
    report_error: (),

    #[webapi(method, length = 0, returns_promise, callback = window_host::window_scroll_to_callback)]
    scroll_to: (),

    #[webapi(method, length = 0, returns_promise, callback = window_host::window_scroll_to_callback)]
    scroll: (),

    #[webapi(method, length = 0, returns_promise, callback = window_host::window_scroll_by_callback)]
    scroll_by: (),

    #[webapi(
        method,
        length = 1,
        callback = window_host::window_request_animation_frame_callback
    )]
    request_animation_frame: (),

    #[webapi(
        method,
        length = 1,
        callback = window_host::window_cancel_animation_frame_callback
    )]
    cancel_animation_frame: (),

    #[webapi(
        method,
        length = 1,
        callback = window_host::window_request_idle_callback
    )]
    request_idle_callback: (),

    #[webapi(
        method,
        length = 1,
        callback = window_host::window_cancel_idle_callback
    )]
    cancel_idle_callback: (),

    #[webapi(method, length = 1, callback = window_btoa_callback)]
    btoa: (),

    #[webapi(method, length = 1, callback = window_atob_callback)]
    atob: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Window, enumerable, selectable)]
struct WindowSelectionTemplateMethodsDeclaration {
    #[webapi(method, length = 0, callback = window_get_selection_callback)]
    get_selection: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Window, enumerable, selectable)]
struct WindowMediaTemplateMethodsDeclaration {
    #[webapi(method, length = 1, callback = window_match_media_callback)]
    match_media: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Window, enumerable, selectable)]
struct WindowIdentityAccessorsDeclaration {
    #[webapi(accessor_property, getter = window_closed_getter)]
    closed: (),
    #[webapi(accessor_property, getter = window_window_getter)]
    window: (),

    #[webapi(accessor_property = "self", getter = window_self_getter)]
    self_: (),

    #[webapi(accessor_property, getter = window_top_getter)]
    top: (),

    #[webapi(accessor_property, getter = window_parent_getter)]
    parent: (),

    #[webapi(accessor_property, getter = window_frames_getter)]
    frames: (),

    #[webapi(accessor_property, getter = window_frame_element_getter)]
    frame_element: (),

    #[webapi(
        accessor_property,
        dont_delete,
        getter = window_location_getter,
        setter = window_location_setter
    )]
    location: (),

    #[webapi(accessor_property, getter = window_console_getter)]
    console: (),

    #[webapi(
        accessor_property,
        getter = window_event_getter,
        setter = window_event_setter
    )]
    event: (),

    #[webapi(
        accessor_property,
        getter = window_onerror_getter_function,
        setter = window_onerror_setter_function
    )]
    onerror: (),

    #[webapi(
        accessor_property,
        getter = window_onunhandledrejection_getter_function,
        setter = window_onunhandledrejection_setter_function
    )]
    onunhandledrejection: (),

    #[webapi(
        accessor_property,
        getter = window_onrejectionhandled_getter_function,
        setter = window_onrejectionhandled_setter_function
    )]
    onrejectionhandled: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Window, enumerable, selectable)]
struct WindowPostRuntimeAccessorsDeclaration {
    #[webapi(accessor_property, getter = window_opener_getter, setter = window_opener_setter)]
    opener: (),

    #[webapi(accessor_property, getter = window_inner_width_getter)]
    inner_width: (),

    #[webapi(accessor_property, getter = window_inner_height_getter, setter = window_surface_replaceable_setter, setter_data = window_surface_replaceable_data(scope, "innerHeight"))]
    inner_height: (),

    #[webapi(accessor_property, getter = window_outer_width_getter, setter = window_surface_replaceable_setter, setter_data = window_surface_replaceable_data(scope, "outerWidth"))]
    outer_width: (),

    #[webapi(accessor_property, getter = window_outer_height_getter)]
    outer_height: (),

    #[webapi(accessor_property, getter = window_device_pixel_ratio_getter, setter = window_surface_replaceable_setter, setter_data = window_surface_replaceable_data(scope, "devicePixelRatio"))]
    device_pixel_ratio: (),

    #[webapi(accessor_property, getter = window_credentialless_getter)]
    credentialless: (),

    #[webapi(accessor_property, getter = window_is_secure_context_getter)]
    is_secure_context: (),

    #[webapi(
        accessor_property = "crossOriginIsolated",
        getter = window_cross_origin_isolated_getter
    )]
    cross_origin_isolated: (),

    #[webapi(accessor_property, getter = window_navigator_getter)]
    navigator: (),

    #[webapi(accessor_property, getter = window_history_getter)]
    history: (),

    #[webapi(
        accessor_property,
        getter = window_navigation_getter,
        setter = window_navigation_setter
    )]
    navigation: (),

    #[webapi(accessor_property, getter = window_screen_getter)]
    screen: (),

    #[webapi(
        accessor_property = "speechSynthesis",
        getter = window_speech_synthesis_getter
    )]
    speech_synthesis: (),

    #[webapi(accessor_property, getter = window_performance_getter)]
    performance: (),

    #[webapi(accessor_property, getter = window_visual_viewport_getter)]
    visual_viewport: (),

    #[webapi(accessor_property, getter = window_scroll_x_getter)]
    scroll_x: (),

    #[webapi(accessor_property, getter = window_scroll_y_getter, setter = window_surface_replaceable_setter, setter_data = window_surface_replaceable_data(scope, "scrollY"))]
    scroll_y: (),

    #[webapi(accessor_property, getter = window_scroll_x_getter, setter = window_surface_replaceable_setter, setter_data = window_surface_replaceable_data(scope, "pageXOffset"))]
    page_x_offset: (),

    #[webapi(accessor_property, getter = window_scroll_y_getter, setter = window_surface_replaceable_setter, setter_data = window_surface_replaceable_data(scope, "pageYOffset"))]
    page_y_offset: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Window, enumerable, selectable)]
struct WindowStorageAccessorsDeclaration {
    #[webapi(accessor_property, getter = window_local_storage_getter)]
    local_storage: (),

    #[webapi(accessor_property, getter = window_session_storage_getter)]
    session_storage: (),

    #[webapi(
        accessor_property = "indexedDB",
        getter = window_indexed_db_getter
    )]
    indexed_db: (),

    #[webapi(accessor_property, getter = window_custom_elements_getter)]
    custom_elements: (),

    #[webapi(accessor_property, getter = window_length_getter)]
    length: (),
}

/// 按 Chrome 的枚举顺序把 Window 自有成员装到 `window_template`。
///
/// `reserve_realm_members` 为 `true` 时，建页阶段才安装的成员先放一个 `undefined` 占住次序，
/// 之后必须由 `finish_context_bootstrap` 全部覆盖或删除；不走该流程的合成 Window 传 `false`。
pub(crate) fn install_window_own_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    window_template: v8::Local<'s, v8::ObjectTemplate>,
    reserve_realm_members: bool,
) {
    window_template.set_indexed_property_handler(
        v8::IndexedPropertyHandlerConfiguration::new()
            .getter(window_indexed_property_getter)
            .query(window_indexed_property_query)
            .enumerator(window_indexed_property_enumerator)
            .descriptor(window_indexed_property_descriptor),
    );
    // Window is a [Global] WebIDL interface. Blink installs its members on the
    // concrete global template; Window.prototype only carries constructor
    // metadata. Installing on this aggregate template also gives accessor
    // functions the actual WindowProxy as `this`.
    let mut reserve = reserve_realm_members;
    for name in WINDOW_MEMBER_ORDER.lines() {
        // 从这里起的成员在 Chrome 中排在一部分接口之后，由 `install_late_window_globals` 排位。
        reserve &= name != FIRST_LATE_WINDOW_MEMBER;
        let installed = install_window_template_member(scope, window_template, name);
        // V8 重新定义已有属性时保留原来的次序，所以建页时才安装的成员先占位。
        if !installed && reserve {
            window_template.set(v8str(scope, name).into(), v8::undefined(scope).into());
        }
    }
    WindowIdentityAccessorsDeclaration::initialize_prototype_template_member(scope, window_template, "console");
}

/// 正式版 Chrome 154 的 `Object.keys(window)`，每行一个；决定 Window 成员的枚举顺序。
pub(super) const WINDOW_MEMBER_ORDER: &str = include_str!("window_member_order.txt");
const FIRST_LATE_WINDOW_MEMBER: &str = "fetchLater";

/// 安装一个由模板实现的 Window 成员；`name` 不由模板实现时返回 `false`。
fn install_window_template_member<'s>(scope: &mut v8::PinScope<'s, '_, ()>, template: v8::Local<'s, v8::ObjectTemplate>, name: &str) -> bool {
    match name {
        // Synthetic Window wrappers need the same protected getter as globals.
        // Their Document is resolved by the callback rather than a global cache.
        "document" => {
            let getter = window_document_getter_template(scope, None);
            template.set_accessor_property(v8str(scope, "document").into(), Some(getter), None, v8::PropertyAttribute::NONE);
            true
        }
        "fetch" => { network_host::install_window_network_bindings(scope, template); true }
        "prompt" => { install_prompt_template(scope, template); true }
        _ => WindowIdentityAccessorsDeclaration::initialize_prototype_template_member(scope, template, name)
            || WindowEarlyTemplateMethodsDeclaration::initialize_prototype_template_member(scope, template, name)
            || WindowObsoleteTemplateMethodsDeclaration::initialize_prototype_template_member(scope, template, name)
            || WindowPostNetworkTemplateMethodsDeclaration::initialize_prototype_template_member(scope, template, name)
            || WindowPostRuntimeAccessorsDeclaration::initialize_prototype_template_member(scope, template, name)
            || WindowSelectionTemplateMethodsDeclaration::initialize_prototype_template_member(scope, template, name)
            || WindowStorageAccessorsDeclaration::initialize_prototype_template_member(scope, template, name)
            || WindowMediaTemplateMethodsDeclaration::initialize_prototype_template_member(scope, template, name),
    }
}

/// 安装 Window 的 `prompt`；参数为模板作用域与 Window 模板，无返回值。它与其他 WebIDL 方法一样不可构造、没有自有 `prototype`。
fn install_prompt_template<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    window_template: v8::Local<'s, v8::ObjectTemplate>,
) {
    let prompt = v8::FunctionTemplate::builder(window_prompt_callback)
        .length(0)
        .constructor_behavior(v8::ConstructorBehavior::Throw)
        .build(scope);
    window_template.set_with_attr(
        v8str(scope, "prompt").into(),
        prompt.into(),
        v8::PropertyAttribute::NONE,
    );
}

/// 将 Window 的 named properties interceptor 放在 Window 与 EventTarget 之间。
///
/// # 参数
/// - `scope`：当前 Window Realm 的 V8 作用域。
/// # 返回
/// 成功链接 Window、匿名 named-properties 对象与 EventTarget 原型时返回 `Ok(())`。
/// # 错误
/// 缺少所需原型或 V8 拒绝链接时返回错误，阻止发布错误的 Window 原型链。
/// # 调用注意事项
/// 必须在 Window 与 EventTarget 已 materialize 后调用；接口成员顺序由各自的源码模板声明，
/// 此处只建立 Window named-properties 原型链。
pub(super) fn install_window_named_properties_object(
    scope: &mut v8::PinScope<'_, '_>,
) -> Result<()> {
    let window_prototype = ensure_intrinsic_interface_prototype(scope, "Window")?;
    let event_target_prototype = ensure_intrinsic_interface_prototype(scope, "EventTarget")?;

    // Blink installs Window's named getter on an otherwise anonymous
    // WindowProperties object between Window.prototype and
    // EventTarget.prototype. Keeping the interceptor off the global instance
    // means ordinary Window properties (especially the hot `document` getter)
    // resolve before named DOM access is considered.
    let named_properties_template = v8::ObjectTemplate::new(scope);
    named_properties_template.set_with_attr(
        v8::Symbol::get_to_string_tag(scope).into(),
        v8str(scope, "WindowProperties").into(),
        v8::PropertyAttribute::DONT_ENUM | v8::PropertyAttribute::READ_ONLY,
    );
    named_properties_template.set_named_property_handler(
        v8::NamedPropertyHandlerConfiguration::new()
            .getter(window_named_property_getter)
            .query(window_named_property_query)
            .flags(
                // Window named properties must not mask real own/prototype
                // properties. Let V8 skip the interceptor for non-string keys and
                // perform the ordinary lookup before calling us for id/name misses.
                v8::PropertyHandlerFlags::NON_MASKING
                    | v8::PropertyHandlerFlags::ONLY_INTERCEPT_STRINGS,
            ),
    );
    let named_properties = named_properties_template
        .new_instance(scope)
        .ok_or_else(|| anyhow!("failed to create Window named properties object"))?;
    if !named_properties
        .set_prototype(scope, event_target_prototype.into())
        .unwrap_or(false)
    {
        return Err(anyhow!(
            "failed to link Window named properties object to EventTarget.prototype"
        ));
    }
    if !window_prototype
        .set_prototype(scope, named_properties.into())
        .unwrap_or(false)
    {
        return Err(anyhow!(
            "failed to link Window.prototype to named properties object"
        ));
    }
    if let Some(constructor) = global_constructor_object(scope, "Window")
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
    {
        link_window_constructor(scope, constructor);
    }
    Ok(())
}

/// 参数scope与constructor表示当前Realm接口；连接Window到EventTarget构造器，无返回值；无法取得父构造器时保留原继承，不能移除必要Window原型链。
pub(super) fn link_window_constructor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    constructor: v8::Local<'s, v8::Function>,
) {
    let global = scope.get_current_context().global(scope);
    let Some(event_target_constructor) = v8::String::new(scope, "EventTarget")
        .and_then(|key| global.get(scope, key.into()))
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
    else {
        return;
    };
    let _ = constructor.set_prototype(scope, event_target_constructor.into());
}

