/// 按浏览器完整成员序列声明 Document；复用真实回调与私有状态，未实现接口沿用原占位行为，避免多个安装器再次覆盖 receiver 或 Promise 策略。

fn document_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<v8::Local<'s, v8::Object>> {
    if document_receiver_runtime_and_handle(scope, args.this()).is_none() {
        throw_type_error(scope, "Illegal invocation");
        return None;
    }
    Some(args.this())
}

/// 读取 Document 的字符串 backing 值；参数为当前 V8 作用域、回调参数和返回槽，返回保存的字符串或空字符串；非法 receiver 抛 TypeError，调用方必须通过 callback data 提供 slot 名称。
fn document_string_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(receiver) = document_receiver(scope, &args) else {
        return;
    };
    let key = args.data().to_rust_string_lossy(scope);
    let value = get_private_value(scope, receiver, &key)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_default();
    rv.set(
        v8_string(scope, &value)
            .unwrap_or_else(|| v8::String::empty(scope))
            .into(),
    );
}

/// 保存 Document 的字符串 backing 值；参数为当前作用域、回调参数和返回槽，无返回值；字符串转换失败直接结束，非法 receiver 抛 TypeError。
fn document_string_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(receiver) = document_receiver(scope, &args) else {
        return;
    };
    let Some(value) = args.get(0).to_string(scope) else {
        return;
    };
    let key = args.data().to_rust_string_lossy(scope);
    set_private_value(scope, receiver, &key, value.into());
}

/// `fgColor`、`bgColor` 等旧属性：读写 `<body>` 上对应的内容属性，`data` 为内容属性名；没有 body 时读为空串、写入无效。
fn document_body_color_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, args.this()) else { throw_type_error(scope, "Illegal invocation"); return };
    let name = args.data().to_rust_string_lossy(scope);
    let runtime = unsafe { &*runtime_ptr };
    let value = runtime.dom_host().document_body_handle_for_document(handle).and_then(|body| runtime.dom_host().get_attribute_ns(body, None, &name).map(|value| value.to_string())).unwrap_or_default();
    rv.set(v8_string(scope, &value).unwrap_or_else(|| v8::String::empty(scope)).into());
}

fn document_body_color_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, args.this()) else { throw_type_error(scope, "Illegal invocation"); return };
    // `[LegacyNullToEmptyString]`。
    let value = if args.get(0).is_null() { String::new() } else { let Some(value) = args.get(0).to_string(scope) else { return }; value.to_rust_string_lossy(scope) };
    let name = args.data().to_rust_string_lossy(scope);
    if let Some(body) = unsafe { &*runtime_ptr }.dom_host().document_body_handle_for_document(handle) { crate::native_bridge::element::set_reflected_attribute(scope, runtime_ptr, body, &name, &value); }
}

/// 没有窗口的文档不能用画中画；其余按画像配置，默认可用。
fn document_picture_in_picture_enabled_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, args.this()) else { throw_type_error(scope, "Illegal invocation"); return };
    if !unsafe { &*runtime_ptr }.document_has_browsing_context(handle) { rv.set_bool(false); return; }
    match crate::fingerprint_profile::field(scope, "document", "pictureInPictureEnabled") { Some(value) => rv.set(value), None => rv.set_bool(true) }
}

/// 网页改写过的 XML 版本。
const DOCUMENT_XML_VERSION_SLOT: &str = "__moliDocumentXmlVersion";

/// `xmlVersion`：HTML 文档为 null，XML 文档默认 `1.0`。
fn document_xml_version_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, args.this()) else { throw_type_error(scope, "Illegal invocation"); return };
    if crate::native_bridge::document::is_html_document(unsafe { &*runtime_ptr }, handle) { rv.set_null(); return; }
    let value = get_private_value(scope, args.this(), DOCUMENT_XML_VERSION_SLOT).unwrap_or_else(|| crate::util::v8str(scope, "1.0").into());
    rv.set(value);
}

fn document_xml_version_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((runtime_ptr, handle)) = document_receiver_runtime_and_handle(scope, args.this()) else { throw_type_error(scope, "Illegal invocation"); return };
    // 可为空的字符串：null 与 undefined 按空串处理。
    let value = if args.get(0).is_null_or_undefined() { v8::String::empty(scope) } else { let Some(value) = args.get(0).to_string(scope) else { return }; value };
    let text = value.to_rust_string_lossy(scope);
    let reason = if text != "1.0" || crate::native_bridge::document::is_html_document(unsafe { &*runtime_ptr }, handle) { format!("This document does not support the XML version '{text}'.") }
        else { set_private_value(scope, args.this(), DOCUMENT_XML_VERSION_SLOT, value.into()); return };
    crate::context_bootstrap::throw_dom_exception_value(scope, &format!("Failed to set the 'xmlVersion' property on 'Document': {reason}"), "NotSupportedError");
}

/// 读取 Document 的布尔 backing 值；参数为当前作用域、回调参数和返回槽，返回布尔值；非法 receiver 抛 TypeError。
fn document_bool_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(receiver) = document_receiver(scope, &args) else {
        return;
    };
    let key = args.data().to_rust_string_lossy(scope);
    rv.set_bool(
        get_private_value(scope, receiver, &key).is_some_and(|value| value.boolean_value(scope)),
    );
}

/// 保存 Document 的布尔 backing 值；参数为当前作用域、回调参数和返回槽，无返回值；非法 receiver 抛 TypeError。
fn document_bool_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(receiver) = document_receiver(scope, &args) else {
        return;
    };
    let key = args.data().to_rust_string_lossy(scope);
    set_private_value(
        scope,
        receiver,
        &key,
        v8::Boolean::new(scope, args.get(0).boolean_value(scope)).into(),
    );
}

/// 读取 Document 的对象 backing 值；参数为当前作用域、回调参数和返回槽，缺省返回 null；非法 receiver 抛 TypeError。
fn document_value_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(receiver) = document_receiver(scope, &args) else {
        return;
    };
    let key = args.data().to_rust_string_lossy(scope);
    rv.set(get_private_value(scope, receiver, &key).unwrap_or_else(|| v8::null(scope).into()));
}

/// 保存 Document 的对象 backing 值；参数为当前作用域、回调参数和返回槽，无返回值；非法 receiver 抛 TypeError。
fn document_value_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(receiver) = document_receiver(scope, &args) else {
        return;
    };
    let key = args.data().to_rust_string_lossy(scope);
    set_private_value(scope, receiver, &key, args.get(0));
}

/// 把 `handle` 所在文档的来源记到功能策略对象 `policy` 上，供白名单查询使用。
fn bind_feature_policy_origin<'s>(scope: &mut v8::PinScope<'s, '_>, policy: v8::Local<'s, v8::Object>, runtime: *const JsContextHost, handle: DomHandle) {
    let origin = moli_url::origin_ascii_serialization(&unsafe { &*runtime }.document_url_for_handle(handle));
    if let Some(origin) = v8_string(scope, &origin) {
        set_private_value(scope, policy, crate::context_bootstrap::feature_policy_profile::ORIGIN_SLOT, origin.into());
    }
}

/// `iframe.featurePolicy`：与所在文档相同来源的功能策略对象，同一元素始终返回同一对象；接收者的品牌由声明层校验。
pub(in crate::native_bridge) fn iframe_feature_policy_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    const SLOT: &str = "__moliIframeFeaturePolicy";
    let this = args.this();
    if let Some(policy) = crate::util::get_private_value(scope, this, SLOT) { return rv.set(policy); }
    let Ok((runtime, handle)) = node_runtime_and_handle_from_object_or_detached(scope, this) else { return };
    let policy = v8::Object::new(scope);
    if let Some(prototype) = global_constructor_prototype(scope, "PermissionsPolicy") { let _ = policy.set_prototype(scope, prototype.into()); }
    if let Err(error) = web_api_interfaces::initialize(scope, policy, "PermissionsPolicy") { return throw_type_error(scope, &format!("Failed to create FeaturePolicy: {error}")); }
    let document = unsafe { &*runtime }.dom_host().node(handle).and_then(crate::dom::native::Node::owner_document).unwrap_or(handle);
    bind_feature_policy_origin(scope, policy, runtime, document);
    set_private_value(scope, this, SLOT, policy.into());
    rv.set(policy.into());
}

/// 懒创建 Document 的对象型属性并缓存到当前 Document；参数为作用域、回调参数和返回槽，返回带对应原型的对象；非法 receiver 或未知属性抛 TypeError。
fn document_object_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(receiver) = document_receiver(scope, &args) else {
        return;
    };
    let key = args.data().to_rust_string_lossy(scope);
    if let Some(value) = document_object(scope, receiver, &key) {
        rv.set(value);
    }
}

/// 文档持有的单例对象（`timeline`、`featurePolicy`、`fragmentDirective`），首次读取时创建；失败时已抛出异常。
pub(crate) fn document_object<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>, key: &str) -> Option<v8::Local<'s, v8::Value>> {
    if let Some(value) = get_private_value(scope, receiver, key) {
        return Some(value);
    }
    let interface = match key {
        "featurePolicy" => "PermissionsPolicy",
        "timeline" => "DocumentTimeline",
        "fragmentDirective" => "FragmentDirective",
        _ => {
            throw_type_error(scope, "Unknown Document object property");
            return None;
        }
    };
    let object = v8::Object::new(scope);
    if let Some(prototype) = global_constructor_prototype(scope, interface) {
        let _ = object.set_prototype(scope, prototype.into());
    }
    if let Err(error) = web_api_interfaces::initialize(scope, object, interface) {
        throw_type_error(scope, &format!("Failed to create {interface}: {error}"));
        return None;
    }
    if key == "featurePolicy" && let Some((runtime, handle)) = document_receiver_runtime_and_handle(scope, receiver) {
        bind_feature_policy_origin(scope, object, runtime, handle);
    }
    set_private_value(scope, receiver, key, object.into());
    Some(object.into())
}
#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Document, enumerable, receiver)]
struct DocumentCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::native_bridge::document::detached_document_implementation_getter)]
    implementation: (),
    #[webapi(accessor_property = "URL", getter = crate::native_bridge::document::document_url_getter_function)]
    url: (),
    #[webapi(accessor_property = "documentURI", getter = crate::native_bridge::document::document_uri_getter_function)]
    document_uri: (),
    #[webapi(accessor_property = "compatMode", getter = crate::native_bridge::document::document_compat_mode_getter_function)]
    compat_mode: (),
    #[webapi(accessor_property = "characterSet", getter = crate::native_bridge::document::document_character_set_getter_function)]
    character_set: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_character_set_getter_function)]
    charset: (),
    #[webapi(accessor_property = "inputEncoding", getter = crate::native_bridge::document::document_character_set_getter_function)]
    input_encoding: (),
    #[webapi(accessor_property = "contentType", getter = crate::native_bridge::document::document_content_type_getter_function)]
    content_type: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_doctype_getter_function)]
    doctype: (),
    #[webapi(accessor_property = "documentElement", getter = crate::native_bridge::document::document_document_element_getter_function)]
    document_element: (),
    #[webapi(accessor_property = "xmlEncoding", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Document"))]
    xml_encoding: (),
    #[webapi(accessor_property = "xmlVersion", getter = document_xml_version_getter, setter = document_xml_version_setter)]
    xml_version: (),
    #[webapi(accessor_property = "xmlStandalone", getter = document_bool_getter, setter = document_bool_setter, data = crate::util::v8str(scope, "xmlStandalone"))]
    xml_standalone: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_domain_getter_function, setter = crate::native_bridge::document::document_domain_setter_function)]
    domain: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_referrer_getter_function)]
    referrer: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::document_cookie_runtime_getter, setter = crate::context_bootstrap::document_cookie_runtime_setter)]
    cookie: (),
    #[webapi(accessor_property = "lastModified", getter = crate::native_bridge::document::document_last_modified_getter_function)]
    last_modified: (),
    #[webapi(accessor_property = "readyState", getter = crate::native_bridge::document::document_ready_state_getter_function)]
    ready_state: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_title_getter_function, setter = crate::native_bridge::document::document_title_setter_function)]
    title: (),
    #[webapi(accessor_property, getter = document_string_getter, setter = document_string_setter, data = crate::util::v8str(scope, "dir"))]
    dir: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_body_getter_function, setter = crate::native_bridge::document::document_body_setter_function)]
    body: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_head_getter_function)]
    head: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_images_getter_function)]
    images: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_embeds_getter_function)]
    embeds: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_plugins_getter_function)]
    plugins: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_links_getter_function)]
    links: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_forms_getter_function)]
    forms: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_scripts_getter_function)]
    scripts: (),
    #[webapi(accessor_property = "currentScript", getter = crate::native_bridge::document::document_current_script_getter_function)]
    current_script: (),
    #[webapi(accessor_property = "defaultView", getter = crate::native_bridge::document::document_default_view_getter_function)]
    default_view: (),
    #[webapi(accessor_property = "designMode", getter = crate::native_bridge::document::node_document_design_mode_getter_function, setter = crate::native_bridge::document::node_document_design_mode_setter_function)]
    design_mode: (),
    #[webapi(accessor_property = "onreadystatechange", receiver = crate::native_bridge::element::legacy_event_handler_receiver, getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onreadystatechange"))]
    onreadystatechange: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_anchors_getter_function)]
    anchors: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_applets_getter_function)]
    applets: (),
    #[webapi(accessor_property, getter = document_body_color_getter, setter = document_body_color_setter, data = crate::util::v8str(scope, "text"))]
    fg_color: (),
    #[webapi(accessor_property = "linkColor", getter = document_body_color_getter, setter = document_body_color_setter, data = crate::util::v8str(scope, "link"))]
    link_color: (),
    #[webapi(accessor_property = "vlinkColor", getter = document_body_color_getter, setter = document_body_color_setter, data = crate::util::v8str(scope, "vlink"))]
    vlink_color: (),
    #[webapi(accessor_property = "alinkColor", getter = document_body_color_getter, setter = document_body_color_setter, data = crate::util::v8str(scope, "alink"))]
    alink_color: (),
    #[webapi(accessor_property = "bgColor", getter = document_body_color_getter, setter = document_body_color_setter, data = crate::util::v8str(scope, "bgcolor"))]
    bg_color: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::document_all_runtime_getter)]
    all: (),
    #[webapi(accessor_property = "scrollingElement", getter = crate::native_bridge::document::document_scrolling_element_getter_function)]
    scrolling_element: (),
    #[webapi(accessor_property = "onpointerlockchange", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onpointerlockchange"))]
    onpointerlockchange: (),
    #[webapi(accessor_property = "onpointerlockerror", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onpointerlockerror"))]
    onpointerlockerror: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_hidden_getter_function)]
    hidden: (),
    #[webapi(accessor_property = "visibilityState", getter = crate::native_bridge::document::document_visibility_state_getter_function)]
    visibility_state: (),
    #[webapi(accessor_property = "wasDiscarded", getter = crate::native_bridge::document::document_was_discarded_getter_function)]
    was_discarded: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_prerendering_getter_function)]
    prerendering: (),
    #[webapi(accessor_property, getter = document_object_getter, data = crate::util::v8str(scope, "featurePolicy"))]
    feature_policy: (),
    #[webapi(accessor_property = "webkitVisibilityState", getter = crate::native_bridge::document::document_visibility_state_getter_function)]
    webkit_visibility_state: (),
    #[webapi(accessor_property = "webkitHidden", getter = crate::native_bridge::document::document_hidden_getter_function)]
    webkit_hidden: (),
    #[webapi(accessor_property = "onbeforecopy", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onbeforecopy"))]
    onbeforecopy: (),
    #[webapi(accessor_property = "onbeforecut", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onbeforecut"))]
    onbeforecut: (),
    #[webapi(accessor_property = "onbeforepaste", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onbeforepaste"))]
    onbeforepaste: (),
    #[webapi(accessor_property = "onfreeze", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onfreeze"))]
    onfreeze: (),
    #[webapi(accessor_property = "onprerenderingchange", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onprerenderingchange"))]
    onprerenderingchange: (),
    #[webapi(accessor_property = "onresume", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onresume"))]
    onresume: (),
    #[webapi(accessor_property = "onsearch", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onsearch"))]
    onsearch: (),
    #[webapi(accessor_property = "onvisibilitychange", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onvisibilitychange"))]
    onvisibilitychange: (),
    #[webapi(accessor_property, getter = document_object_getter, data = crate::util::v8str(scope, "timeline"))]
    timeline: (),
    #[webapi(accessor_property = "fullscreenEnabled", getter = crate::context_bootstrap::document_fullscreen_enabled_getter, setter = crate::context_bootstrap::document_fullscreen_enabled_lenient_setter)]
    fullscreen_enabled: (),
    #[webapi(accessor_property, getter = document_bool_getter, setter = document_bool_setter, data = crate::util::v8str(scope, "fullscreen"))]
    fullscreen: (),
    #[webapi(accessor_property = "onfullscreenchange", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onfullscreenchange"))]
    onfullscreenchange: (),
    #[webapi(accessor_property = "onfullscreenerror", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onfullscreenerror"))]
    onfullscreenerror: (),
    #[webapi(accessor_property = "webkitIsFullScreen", getter = document_bool_getter, data = crate::util::v8str(scope, "webkitIsFullScreen"))]
    webkit_is_full_screen: (),
    #[webapi(accessor_property = "webkitCurrentFullScreenElement", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "Document"))]
    webkit_current_full_screen_element: (),
    #[webapi(accessor_property = "webkitFullscreenEnabled", getter = crate::context_bootstrap::document_fullscreen_enabled_getter)]
    webkit_fullscreen_enabled: (),
    #[webapi(accessor_property = "webkitFullscreenElement", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "Document"))]
    webkit_fullscreen_element: (),
    #[webapi(accessor_property = "onwebkitfullscreenchange", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onwebkitfullscreenchange"))]
    onwebkitfullscreenchange: (),
    #[webapi(accessor_property = "onwebkitfullscreenerror", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onwebkitfullscreenerror"))]
    onwebkitfullscreenerror: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Document"))]
    root_element: (),
    #[webapi(accessor_property = "activeViewTransition", getter = crate::context_bootstrap::document_active_view_transition_getter)]
    active_view_transition: (),
    #[webapi(accessor_property, getter = document_picture_in_picture_enabled_getter)]
    picture_in_picture_enabled: (),
    #[webapi(accessor_property = "onabort", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onabort"))]
    onabort: (),
    #[webapi(accessor_property = "onbeforeinput", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onbeforeinput"))]
    onbeforeinput: (),
    #[webapi(accessor_property = "onbeforematch", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onbeforematch"))]
    onbeforematch: (),
    #[webapi(accessor_property = "onbeforetoggle", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onbeforetoggle"))]
    onbeforetoggle: (),
    #[webapi(accessor_property = "onblur", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onblur"))]
    onblur: (),
    #[webapi(accessor_property = "oncancel", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "oncancel"))]
    oncancel: (),
    #[webapi(accessor_property = "oncanplay", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "oncanplay"))]
    oncanplay: (),
    #[webapi(accessor_property = "oncanplaythrough", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "oncanplaythrough"))]
    oncanplaythrough: (),
    #[webapi(accessor_property = "onchange", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onchange"))]
    onchange: (),
    #[webapi(accessor_property = "onclick", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onclick"))]
    onclick: (),
    #[webapi(accessor_property = "onclose", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onclose"))]
    onclose: (),
    #[webapi(accessor_property = "oncommand", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "oncommand"))]
    oncommand: (),
    #[webapi(accessor_property = "oncontentvisibilityautostatechange", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "oncontentvisibilityautostatechange"))]
    oncontentvisibilityautostatechange: (),
    #[webapi(accessor_property = "oncontextlost", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "oncontextlost"))]
    oncontextlost: (),
    #[webapi(accessor_property = "oncontextmenu", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "oncontextmenu"))]
    oncontextmenu: (),
    #[webapi(accessor_property = "oncontextrestored", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "oncontextrestored"))]
    oncontextrestored: (),
    #[webapi(accessor_property = "oncuechange", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "oncuechange"))]
    oncuechange: (),
    #[webapi(accessor_property = "ondblclick", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "ondblclick"))]
    ondblclick: (),
    #[webapi(accessor_property = "ondrag", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "ondrag"))]
    ondrag: (),
    #[webapi(accessor_property = "ondragend", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "ondragend"))]
    ondragend: (),
    #[webapi(accessor_property = "ondragenter", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "ondragenter"))]
    ondragenter: (),
    #[webapi(accessor_property = "ondragleave", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "ondragleave"))]
    ondragleave: (),
    #[webapi(accessor_property = "ondragover", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "ondragover"))]
    ondragover: (),
    #[webapi(accessor_property = "ondragstart", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "ondragstart"))]
    ondragstart: (),
    #[webapi(accessor_property = "ondrop", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "ondrop"))]
    ondrop: (),
    #[webapi(accessor_property = "ondurationchange", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "ondurationchange"))]
    ondurationchange: (),
    #[webapi(accessor_property = "onemptied", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onemptied"))]
    onemptied: (),
    #[webapi(accessor_property = "onended", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onended"))]
    onended: (),
    #[webapi(accessor_property = "onerror", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onerror"))]
    onerror: (),
    #[webapi(accessor_property = "onfocus", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onfocus"))]
    onfocus: (),
    #[webapi(accessor_property = "onformdata", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onformdata"))]
    onformdata: (),
    #[webapi(accessor_property = "oninput", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "oninput"))]
    oninput: (),
    #[webapi(accessor_property = "oninvalid", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "oninvalid"))]
    oninvalid: (),
    #[webapi(accessor_property = "onkeydown", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onkeydown"))]
    onkeydown: (),
    #[webapi(accessor_property = "onkeypress", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onkeypress"))]
    onkeypress: (),
    #[webapi(accessor_property = "onkeyup", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onkeyup"))]
    onkeyup: (),
    #[webapi(accessor_property = "onload", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onload"))]
    onload: (),
    #[webapi(accessor_property = "onloadeddata", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onloadeddata"))]
    onloadeddata: (),
    #[webapi(accessor_property = "onloadedmetadata", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onloadedmetadata"))]
    onloadedmetadata: (),
    #[webapi(accessor_property = "onloadstart", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onloadstart"))]
    onloadstart: (),
    #[webapi(accessor_property = "onmousedown", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onmousedown"))]
    onmousedown: (),
    #[webapi(accessor_property = "onmouseenter", receiver = crate::native_bridge::element::legacy_event_handler_receiver, getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onmouseenter"))]
    onmouseenter: (),
    #[webapi(accessor_property = "onmouseleave", receiver = crate::native_bridge::element::legacy_event_handler_receiver, getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onmouseleave"))]
    onmouseleave: (),
    #[webapi(accessor_property = "onmousemove", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onmousemove"))]
    onmousemove: (),
    #[webapi(accessor_property = "onmouseout", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onmouseout"))]
    onmouseout: (),
    #[webapi(accessor_property = "onmouseover", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onmouseover"))]
    onmouseover: (),
    #[webapi(accessor_property = "onmouseup", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onmouseup"))]
    onmouseup: (),
    #[webapi(accessor_property = "onmousewheel", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onmousewheel"))]
    onmousewheel: (),
    #[webapi(accessor_property = "onpause", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onpause"))]
    onpause: (),
    #[webapi(accessor_property = "onplay", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onplay"))]
    onplay: (),
    #[webapi(accessor_property = "onplaying", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onplaying"))]
    onplaying: (),
    #[webapi(accessor_property = "onprogress", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onprogress"))]
    onprogress: (),
    #[webapi(accessor_property = "onratechange", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onratechange"))]
    onratechange: (),
    #[webapi(accessor_property = "onreset", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onreset"))]
    onreset: (),
    #[webapi(accessor_property = "onresize", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onresize"))]
    onresize: (),
    #[webapi(accessor_property = "onscroll", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onscroll"))]
    onscroll: (),
    #[webapi(accessor_property = "onscrollend", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onscrollend"))]
    onscrollend: (),
    #[webapi(accessor_property = "onsecuritypolicyviolation", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onsecuritypolicyviolation"))]
    onsecuritypolicyviolation: (),
    #[webapi(accessor_property = "onseeked", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onseeked"))]
    onseeked: (),
    #[webapi(accessor_property = "onseeking", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onseeking"))]
    onseeking: (),
    #[webapi(accessor_property = "onselect", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onselect"))]
    onselect: (),
    #[webapi(accessor_property = "onslotchange", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onslotchange"))]
    onslotchange: (),
    #[webapi(accessor_property = "onstalled", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onstalled"))]
    onstalled: (),
    #[webapi(accessor_property = "onsubmit", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onsubmit"))]
    onsubmit: (),
    #[webapi(accessor_property = "onsuspend", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onsuspend"))]
    onsuspend: (),
    #[webapi(accessor_property = "ontimeupdate", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "ontimeupdate"))]
    ontimeupdate: (),
    #[webapi(accessor_property = "ontoggle", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "ontoggle"))]
    ontoggle: (),
    #[webapi(accessor_property = "onvolumechange", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onvolumechange"))]
    onvolumechange: (),
    #[webapi(accessor_property = "onwaiting", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onwaiting"))]
    onwaiting: (),
    #[webapi(accessor_property = "onwebkitanimationend", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onwebkitanimationend"))]
    onwebkitanimationend: (),
    #[webapi(accessor_property = "onwebkitanimationiteration", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onwebkitanimationiteration"))]
    onwebkitanimationiteration: (),
    #[webapi(accessor_property = "onwebkitanimationstart", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onwebkitanimationstart"))]
    onwebkitanimationstart: (),
    #[webapi(accessor_property = "onwebkittransitionend", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onwebkittransitionend"))]
    onwebkittransitionend: (),
    #[webapi(accessor_property = "onwheel", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onwheel"))]
    onwheel: (),
    #[webapi(accessor_property = "onauxclick", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onauxclick"))]
    onauxclick: (),
    #[webapi(accessor_property = "ongotpointercapture", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "ongotpointercapture"))]
    ongotpointercapture: (),
    #[webapi(accessor_property = "onlostpointercapture", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onlostpointercapture"))]
    onlostpointercapture: (),
    #[webapi(accessor_property = "onpointerdown", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onpointerdown"))]
    onpointerdown: (),
    #[webapi(accessor_property = "onpointermove", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onpointermove"))]
    onpointermove: (),
    #[webapi(accessor_property = "onpointerup", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onpointerup"))]
    onpointerup: (),
    #[webapi(accessor_property = "onpointercancel", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onpointercancel"))]
    onpointercancel: (),
    #[webapi(accessor_property = "onpointerover", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onpointerover"))]
    onpointerover: (),
    #[webapi(accessor_property = "onpointerout", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onpointerout"))]
    onpointerout: (),
    #[webapi(accessor_property = "onpointerenter", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onpointerenter"))]
    onpointerenter: (),
    #[webapi(accessor_property = "onpointerleave", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onpointerleave"))]
    onpointerleave: (),
    #[webapi(accessor_property = "onselectstart", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onselectstart"))]
    onselectstart: (),
    #[webapi(accessor_property = "onselectionchange", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onselectionchange"))]
    onselectionchange: (),
    #[webapi(accessor_property = "onanimationcancel", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onanimationcancel"))]
    onanimationcancel: (),
    #[webapi(accessor_property = "onanimationend", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onanimationend"))]
    onanimationend: (),
    #[webapi(accessor_property = "onanimationiteration", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onanimationiteration"))]
    onanimationiteration: (),
    #[webapi(accessor_property = "onanimationstart", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onanimationstart"))]
    onanimationstart: (),
    #[webapi(accessor_property = "ontransitionrun", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "ontransitionrun"))]
    ontransitionrun: (),
    #[webapi(accessor_property = "ontransitionstart", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "ontransitionstart"))]
    ontransitionstart: (),
    #[webapi(accessor_property = "ontransitionend", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "ontransitionend"))]
    ontransitionend: (),
    #[webapi(accessor_property = "ontransitioncancel", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "ontransitioncancel"))]
    ontransitioncancel: (),
    #[webapi(accessor_property = "onbeforexrselect", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onbeforexrselect"))]
    onbeforexrselect: (),
    #[webapi(accessor_property = "oncopy", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "oncopy"))]
    oncopy: (),
    #[webapi(accessor_property = "oncut", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "oncut"))]
    oncut: (),
    #[webapi(accessor_property = "onpaste", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onpaste"))]
    onpaste: (),
    #[webapi(accessor_property, getter = crate::native_bridge::node::parent_node_children_getter_function)]
    children: (),
    #[webapi(accessor_property, getter = crate::native_bridge::node::parent_node_first_element_child_getter_function)]
    first_element_child: (),
    #[webapi(accessor_property, getter = crate::native_bridge::node::parent_node_last_element_child_getter_function)]
    last_element_child: (),
    #[webapi(accessor_property, getter = crate::native_bridge::node::parent_node_child_element_count_getter_function)]
    child_element_count: (),
    #[webapi(accessor_property = "activeElement", getter = crate::native_bridge::document::node_document_active_element_getter_function)]
    active_element: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::node_document_style_sheets_getter_function)]
    style_sheets: (),
    #[webapi(accessor_property = "pointerLockElement", getter = crate::native_bridge::pointer_lock::document_pointer_lock_element_getter)]
    pointer_lock_element: (),
    #[webapi(accessor_property = "fullscreenElement", getter = document_value_getter, setter = document_value_setter, data = crate::util::v8str(scope, "fullscreenElement"))]
    fullscreen_element: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::node_document_adopted_style_sheets_getter_function, setter = crate::native_bridge::document::node_document_adopted_style_sheets_setter_function)]
    adopted_style_sheets: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Document"))]
    picture_in_picture_element: (),
    #[webapi(accessor_property = "customElementRegistry", getter = crate::native_bridge::element::element_custom_element_registry_getter_function)]
    custom_element_registry: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::document_fonts_getter_function)]
    fonts: (),
    #[webapi(method = "adoptNode", length = 1, callback = crate::native_bridge::document::node_adopt_node_callback)]
    adopt_node: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::node::node_append_callback)]
    append: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::document::document_obsolete_noop_callback)]
    capture_events: (),
    #[webapi(method = "caretPositionFromPoint", length = 2, callback = crate::native_bridge::document::node_document_caret_position_from_point_callback)]
    caret_position_from_point: (),
    #[webapi(method = "caretRangeFromPoint", length = 0, callback = crate::native_bridge::document::node_document_caret_range_from_point_callback)]
    caret_range_from_point: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::document::document_obsolete_noop_callback)]
    clear: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::document::node_document_close_callback)]
    close: (),
    #[webapi(method = "createAttribute", length = 1, callback = crate::native_bridge::document::node_create_attribute_callback)]
    create_attribute: (),
    #[webapi(method = "createAttributeNS", length = 2, callback = crate::native_bridge::document::node_create_attribute_ns_callback)]
    create_attribute_ns: (),
    #[webapi(method = "createCDATASection", length = 1, callback = crate::native_bridge::document::node_create_cdata_section_callback)]
    create_cdata_section: (),
    #[webapi(method = "createComment", length = 1, callback = crate::native_bridge::document::node_create_comment_callback)]
    create_comment: (),
    #[webapi(method = "createDocumentFragment", length = 0, callback = crate::native_bridge::document::node_create_document_fragment_callback)]
    create_document_fragment: (),
    #[webapi(method = "createElement", length = 1, callback = crate::native_bridge::document::node_create_element_callback)]
    create_element: (),
    #[webapi(method = "createElementNS", length = 2, callback = crate::native_bridge::document::node_create_element_ns_callback)]
    create_element_ns: (),
    #[webapi(method = "createEvent", length = 1, callback = crate::context_bootstrap::document_create_event_callback)]
    create_event: (),
    #[webapi(method = "createExpression", length = 1, callback = crate::native_bridge::document::node_document_create_expression_callback)]
    create_expression: (),
    #[webapi(method = "createNSResolver", length = 1, callback = crate::native_bridge::document::node_document_create_ns_resolver_callback)]
    create_ns_resolver: (),
    #[webapi(method = "createNodeIterator", length = 1, callback = crate::native_bridge::document::node_create_node_iterator_callback)]
    create_node_iterator: (),
    #[webapi(method = "createProcessingInstruction", length = 2, callback = crate::native_bridge::document::node_create_processing_instruction_callback)]
    create_processing_instruction: (),
    #[webapi(method, length = 0, callback = crate::context_bootstrap::document_create_range_callback)]
    create_range: (),
    #[webapi(method = "createTextNode", length = 1, callback = crate::native_bridge::document::node_create_text_node_callback)]
    create_text_node: (),
    #[webapi(method = "createTreeWalker", length = 1, callback = crate::native_bridge::document::node_create_tree_walker_callback)]
    create_tree_walker: (),
    #[webapi(method = "elementFromPoint", length = 2, callback = crate::native_bridge::document::node_document_element_from_point_callback)]
    element_from_point: (),
    #[webapi(method = "elementsFromPoint", length = 2, callback = crate::native_bridge::document::node_document_elements_from_point_callback)]
    elements_from_point: (),
    #[webapi(method, length = 2, callback = crate::native_bridge::document::node_document_evaluate_callback)]
    evaluate: (),
    #[webapi(method = "execCommand", length = 1, callback = crate::native_bridge::document::node_document_exec_command_callback)]
    exec_command: (),
    #[webapi(method, length = 0, returns_promise, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Document::exitFullscreen"))]
    exit_fullscreen: (),
    #[webapi(method = "exitPictureInPicture", length = 0, returns_promise, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Document::exitPictureInPicture"))]
    exit_picture_in_picture: (),
    #[webapi(method = "exitPointerLock", length = 0, callback = crate::native_bridge::pointer_lock::document_exit_pointer_lock_callback)]
    exit_pointer_lock: (),
    #[webapi(method, length = 0, callback = document_get_animations_callback)]
    get_animations: (),
    #[webapi(method = "getElementById", length = 1, callback = crate::native_bridge::document::node_get_element_by_id_callback)]
    get_element_by_id: (),
    #[webapi(method, length = 1, callback = crate::native_bridge::element::node_get_elements_by_class_name_callback)]
    get_elements_by_class_name: (),
    #[webapi(method, length = 1, callback = crate::native_bridge::element::node_get_elements_by_name_callback)]
    get_elements_by_name: (),
    #[webapi(method, length = 1, callback = crate::native_bridge::element::node_get_elements_by_tag_name_callback)]
    get_elements_by_tag_name: (),
    #[webapi(method = "getElementsByTagNameNS", length = 2, callback = crate::native_bridge::element::node_get_elements_by_tag_name_ns_callback)]
    get_elements_by_tag_name_ns: (),
    #[webapi(method = "getSelection", length = 0, callback = crate::context_bootstrap::document_get_selection_callback)]
    get_selection: (),
    #[webapi(method = "hasFocus", length = 0, callback = crate::context_bootstrap::document_has_focus_callback)]
    has_focus: (),
    #[webapi(method = "hasStorageAccess", length = 0, returns_promise, callback = crate::native_bridge::document::node_document_has_storage_access_callback)]
    has_storage_access: (),
    #[webapi(method = "hasUnpartitionedCookieAccess", length = 0, returns_promise, callback = crate::native_bridge::document::node_document_has_storage_access_callback)]
    has_unpartitioned_cookie_access: (),
    #[webapi(method = "importNode", length = 1, callback = crate::native_bridge::document::node_import_node_callback)]
    import_node: (),
    #[webapi(method = "moveBefore", length = 2, callback = crate::native_bridge::node::node_move_before_callback)]
    move_before: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::document::node_document_open_callback)]
    open: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::node::node_prepend_callback)]
    prepend: (),
    #[webapi(method = "queryCommandEnabled", length = 1, callback = crate::native_bridge::document::node_document_query_command_enabled_callback)]
    query_command_enabled: (),
    #[webapi(method = "queryCommandIndeterm", length = 1, callback = crate::native_bridge::document::node_document_query_command_indeterm_callback)]
    query_command_indeterm: (),
    #[webapi(method = "queryCommandState", length = 1, callback = crate::native_bridge::document::node_document_query_command_state_callback)]
    query_command_state: (),
    #[webapi(method = "queryCommandSupported", length = 1, callback = crate::native_bridge::document::node_document_query_command_supported_callback)]
    query_command_supported: (),
    #[webapi(method = "queryCommandValue", length = 1, callback = crate::native_bridge::document::node_document_query_command_value_callback)]
    query_command_value: (),
    #[webapi(method, length = 1, callback = crate::native_bridge::element::node_query_selector_callback)]
    query_selector: (),
    #[webapi(method, length = 1, callback = crate::native_bridge::element::node_query_selector_all_callback)]
    query_selector_all: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::document::document_obsolete_noop_callback)]
    release_events: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::node::node_replace_children_callback)]
    replace_children: (),
    #[webapi(method = "requestStorageAccess", length = 0, returns_promise, callback = crate::native_bridge::document::node_document_request_storage_access_callback)]
    request_storage_access: (),
    #[webapi(method = "startViewTransition", length = 0, callback = crate::context_bootstrap::document_start_view_transition_callback)]
    start_view_transition: (),
    #[webapi(method = "webkitCancelFullScreen", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Document"))]
    webkit_cancel_full_screen: (),
    #[webapi(method = "webkitExitFullscreen", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Document"))]
    webkit_exit_fullscreen: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::document::node_document_write_callback)]
    write: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::document::node_document_writeln_callback)]
    writeln: (),
    #[webapi(accessor_property, getter = document_object_getter, data = crate::util::v8str(scope, "fragmentDirective"))]
    fragment_directive: (),
    /// Chrome 156 没有该成员，只在测试构建里安装；Chrome 正式提供后去掉条件。
    #[cfg(any(test, feature = "test-support"))]
    #[webapi(accessor_property = "modelContext", getter = crate::context_bootstrap::document_model_context_getter)]
    model_context: (),
    #[webapi(accessor_property = "onpointerrawupdate", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onpointerrawupdate"))]
    onpointerrawupdate: (),
    #[webapi(method, length = 0, returns_promise, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Document"))]
    browsing_topics: (),
    #[webapi(method, length = 1, returns_promise, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Document"))]
    has_private_token: (),
    #[webapi(method, length = 1, returns_promise, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Document"))]
    has_redemption_record: (),
    #[webapi(accessor_property = "onscrollsnapchange", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onscrollsnapchange"))]
    onscrollsnapchange: (),
    #[webapi(accessor_property = "onscrollsnapchanging", getter = crate::native_bridge::element::document_event_handler_getter_function, setter = crate::native_bridge::element::document_event_handler_setter_function, data = v8str(scope, "onscrollsnapchanging"))]
    onscrollsnapchanging: (),
    #[webapi(method, length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Document"))]
    aria_notify: (),
}

/// `Document.getAnimations()`：文档内有效的脚本动画，按创建先后。
fn document_get_animations_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some((_, document)) = document_receiver_runtime_and_handle(scope, args.this()) else { throw_type_error(scope, "Illegal invocation"); return };
    rv.set(crate::context_bootstrap::animations_in_root(scope, document).into());
}
