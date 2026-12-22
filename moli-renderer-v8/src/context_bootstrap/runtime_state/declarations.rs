#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "HTMLScriptElement.supports")]
struct HtmlScriptElementSupportsArgs {
    #[webidl(required, name = "type")]
    script_type: String,
}

#[derive(Default, WebApiObject)]
#[webapi(plain, error_context = "Window")]
struct WindowComputedStyleMethodDeclaration {
    #[webapi(
        method,
        enumerable,
        length = 1,
        callback = window_host::window_get_computed_style_callback
    )]
    get_computed_style: (),
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct WindowLegacySurfaceAccessorsDeclaration<'scope> {
    navigator_slot: v8::Local<'scope, v8::Value>,
    external_slot: v8::Local<'scope, v8::Value>,
    #[webapi(
        accessor_property = "clientInformation",
        enumerable,
        getter = window_surface_slot_getter,
        setter = window_surface_replaceable_setter,
        data = self.navigator_slot,
        setter_data = callback_data_index_value(scope, window_surface_replaceable_name_index("clientInformation").unwrap())
    )]
    client_information: (),
    #[webapi(
        accessor_property,
        enumerable,
        getter = window_surface_slot_getter,
        setter = window_surface_replaceable_setter,
        data = self.external_slot,
        setter_data = callback_data_index_value(scope, window_surface_replaceable_name_index("external").unwrap())
    )]
    external: (),
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct WindowPublicSurfaceAccessorsDeclaration<'scope> {
    history_slot: v8::Local<'scope, v8::Value>,
    navigation_slot: v8::Local<'scope, v8::Value>,
    navigator_slot: v8::Local<'scope, v8::Value>,
    screen_slot: v8::Local<'scope, v8::Value>,
    speech_synthesis_slot: v8::Local<'scope, v8::Value>,
    custom_elements_slot: v8::Local<'scope, v8::Value>,
    crypto_slot: v8::Local<'scope, v8::Value>,
    performance_slot: v8::Local<'scope, v8::Value>,
    visual_viewport_slot: v8::Local<'scope, v8::Value>,
    indexed_db_slot: v8::Local<'scope, v8::Value>,
    navigation_name: v8::Local<'scope, v8::Value>,
    screen_name: v8::Local<'scope, v8::Value>,
    performance_name: v8::Local<'scope, v8::Value>,
    visual_viewport_name: v8::Local<'scope, v8::Value>,

    #[webapi(
        accessor_property,
        enumerable,
        getter = window_surface_slot_getter,
        data = self.history_slot
    )]
    history: (),
    #[webapi(
        accessor_property,
        enumerable,
        getter = window_surface_slot_getter,
        setter = window_surface_replaceable_setter,
        data = self.navigation_slot,
        setter_data = self.navigation_name
    )]
    navigation: (),
    #[webapi(
        accessor_property,
        enumerable,
        getter = window_surface_slot_getter,
        data = self.navigator_slot
    )]
    navigator: (),
    #[webapi(
        accessor_property,
        enumerable,
        getter = window_surface_slot_getter,
        setter = window_surface_replaceable_setter,
        data = self.screen_slot,
        setter_data = self.screen_name
    )]
    screen: (),
    #[webapi(
        accessor_property = "speechSynthesis",
        enumerable,
        getter = window_surface_slot_getter,
        data = self.speech_synthesis_slot
    )]
    speech_synthesis: (),
    #[webapi(
        accessor_property = "customElements",
        enumerable,
        getter = window_surface_slot_getter,
        data = self.custom_elements_slot
    )]
    custom_elements: (),
    #[webapi(
        accessor_property,
        enumerable,
        getter = window_surface_slot_getter,
        data = self.crypto_slot
    )]
    crypto: (),
    #[webapi(
        accessor_property,
        enumerable,
        getter = window_surface_slot_getter,
        setter = window_surface_replaceable_setter,
        data = self.performance_slot,
        setter_data = self.performance_name
    )]
    performance: (),
    #[webapi(
        accessor_property = "visualViewport",
        enumerable,
        getter = window_surface_slot_getter,
        setter = window_surface_replaceable_setter,
        data = self.visual_viewport_slot,
        setter_data = self.visual_viewport_name
    )]
    visual_viewport: (),
    #[webapi(
        accessor_property = "localStorage",
        enumerable,
        getter = window_local_storage_getter
    )]
    local_storage: (),
    #[webapi(
        accessor_property = "sessionStorage",
        enumerable,
        getter = window_session_storage_getter
    )]
    session_storage: (),
    #[webapi(
        accessor_property = "indexedDB",
        enumerable,
        getter = window_surface_slot_getter,
        data = self.indexed_db_slot
    )]
    indexed_db: (),
    #[webapi(
        accessor_property,
        enumerable,
        getter = window_name_runtime_getter,
        setter = window_name_runtime_setter
    )]
    name: (),
    #[webapi(
        accessor_property,
        enumerable,
        getter = window_status_runtime_getter,
        setter = window_status_runtime_setter
    )]
    status: (),
}

#[derive(Default, WebApiObject)]
#[webapi(plain, enumerable)]
struct WindowLegacyAliasAccessorsDeclaration {
    #[webapi(
        accessor_property,
        getter = legacy_unforgeable_self_getter,
        setter = replaceable_self_setter
    )]
    self_: (),
    #[webapi(
        accessor_property,
        getter = legacy_unforgeable_parent_getter,
        setter = replaceable_parent_setter
    )]
    parent: (),
    #[webapi(accessor_property, dont_delete, getter = legacy_unforgeable_top_getter)]
    top: (),
    #[webapi(
        accessor_property,
        getter = legacy_unforgeable_frames_getter,
        setter = replaceable_frames_setter
    )]
    frames: (),
}

#[derive(WebApiObject)]
#[webapi(fragment, prototype = "Window", enumerable)]
struct WindowAdditionalReplaceableAccessorsDeclaration<'scope> {
    origin_name: v8::Local<'scope, v8::Value>,
    inner_width_name: v8::Local<'scope, v8::Value>,
    length_name: v8::Local<'scope, v8::Value>,
    event_name: v8::Local<'scope, v8::Value>,
    outer_height_name: v8::Local<'scope, v8::Value>,
    scroll_x_name: v8::Local<'scope, v8::Value>,
    screen_left_name: v8::Local<'scope, v8::Value>,
    screen_top_name: v8::Local<'scope, v8::Value>,
    screen_x_name: v8::Local<'scope, v8::Value>,
    screen_y_name: v8::Local<'scope, v8::Value>,
    #[webapi(
        accessor_property,
        getter = window_origin_replaceable_getter,
        setter = window_surface_replaceable_setter,
        setter_data = self.origin_name
    )]
    origin: (),
    #[webapi(
        accessor_property = "innerWidth",
        getter = window_inner_width_getter,
        setter = window_surface_replaceable_setter,
        setter_data = self.inner_width_name
    )]
    inner_width: (),
    #[webapi(
        accessor_property,
        getter = window_length_getter,
        setter = window_surface_replaceable_setter,
        setter_data = self.length_name
    )]
    length: (),
    #[webapi(
        accessor_property,
        getter = window_event_getter,
        setter = window_surface_replaceable_setter,
        setter_data = self.event_name
    )]
    event: (),
    #[webapi(
        accessor_property = "outerHeight",
        getter = window_outer_height_getter,
        setter = window_surface_replaceable_setter,
        setter_data = self.outer_height_name
    )]
    outer_height: (),
    #[webapi(
        accessor_property = "scrollX",
        getter = window_scroll_x_replaceable_getter,
        setter = window_surface_replaceable_setter,
        setter_data = self.scroll_x_name
    )]
    scroll_x: (),
    #[webapi(
        accessor_property = "screenLeft",
        getter = window_screen_position_getter,
        data = self.screen_left_name,
        setter = window_surface_replaceable_setter,
        setter_data = self.screen_left_name
    )]
    screen_left: (),
    #[webapi(
        accessor_property = "screenTop",
        getter = window_screen_position_getter,
        data = self.screen_top_name,
        setter = window_surface_replaceable_setter,
        setter_data = self.screen_top_name
    )]
    screen_top: (),
    #[webapi(
        accessor_property = "screenX",
        getter = window_screen_position_getter,
        data = self.screen_x_name,
        setter = window_surface_replaceable_setter,
        setter_data = self.screen_x_name
    )]
    screen_x: (),
    #[webapi(
        accessor_property = "screenY",
        getter = window_screen_position_getter,
        data = self.screen_y_name,
        setter = window_surface_replaceable_setter,
        setter_data = self.screen_y_name
    )]
    screen_y: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::Window, prototype = "Object")]
struct WindowBootstrapGlobalSlotsDeclaration<'scope> {
    #[webapi(slot = WINDOW_CONSOLE_SLOT)]
    console: v8::Local<'scope, v8::Object>,
    #[webapi(slot = WINDOW_EVENT_SLOT, init = "undefined")]
    event: (),
    #[webapi(slot = WINDOW_ONERROR_SLOT, init = "null")]
    on_error: (),
    #[webapi(slot = WINDOW_ONUNHANDLEDREJECTION_SLOT, init = "null")]
    on_unhandled_rejection: (),
    #[webapi(slot = WINDOW_ONREJECTIONHANDLED_SLOT, init = "null")]
    on_rejection_handled: (),
    #[webapi(slot = WINDOW_SELF_SLOT)]
    self_value: v8::Local<'scope, v8::Object>,
    #[webapi(slot = WINDOW_PARENT_SLOT)]
    parent: v8::Local<'scope, v8::Object>,
    #[webapi(slot = WINDOW_TOP_SLOT)]
    top: v8::Local<'scope, v8::Object>,
    #[webapi(slot = WINDOW_FRAMES_SLOT)]
    frames: v8::Local<'scope, v8::Object>,
    #[webapi(data_property = "isSecureContext", readonly)]
    is_secure_context: bool,
    #[webapi(data_property = "TEMPORARY")]
    temporary: u32,
    #[webapi(data_property = "PERSISTENT")]
    persistent: u32,
    #[webapi(data_property = "webkitStorageInfo")]
    webkit_storage_info: v8::Local<'scope, v8::Object>,
    #[webapi(slot = WINDOW_NAME_SLOT)]
    window_name: &'static str,
    #[webapi(data_property = "console")]
    public_console: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct WindowEvalGlobalDeclaration<'scope> {
    #[webapi(data_property = "eval")]
    intrinsic_eval: v8::Local<'scope, v8::Value>,
}

#[derive(Default, WebApiObject)]
#[webapi(plain)]
struct WebAssemblyNamespaceDeclaration {
    #[webapi(method, length = 1, callback = webassembly_namespace_instance_callback)]
    namespace_instance: (),
}

#[cfg(feature = "wpt-extensions")]
#[derive(WebApiObject)]
#[webapi(plain, prototype = "WebDriver", require_prototype)]
struct WebDriverObjectDeclaration {}

#[cfg(feature = "wpt-extensions")]
#[derive(WebApiObject)]
#[webapi(plain)]
struct WebDriverPrototypeDeclaration {
    #[webapi(method, length = 0, callback = webdriver_delete_all_cookies_callback)]
    delete_all_cookies: (),
}

#[cfg(feature = "wpt-extensions")]
#[derive(WebApiObject)]
#[webapi(plain)]
struct WebDriverPrototypeMetadataDeclaration<'scope> {
    #[webapi(data_property = "constructor")]
    constructor: v8::Local<'scope, v8::Function>,

    #[webapi(to_string_tag, readonly, init = string("WebDriver"))]
    to_string_tag: (),
}

