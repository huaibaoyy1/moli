#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLScriptElement, enumerable, receiver)]
pub(super) struct HtmlScriptElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = script_src_getter_function, setter = script_src_setter_function)]
    src: (),
    #[webapi(accessor_property = "type", getter = script_type_getter_function, setter = script_type_setter_function)]
    r#type: (),
    #[webapi(accessor_property, getter = script_no_module_getter_function, setter = script_no_module_setter_function)]
    no_module: (),
    #[webapi(accessor_property, getter = html_charset_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::ScriptCharset)]
    charset: (),
    #[webapi(accessor_property = "async", getter = script_async_getter_function, setter = script_async_setter_function)]
    r#async: (),
    #[webapi(accessor_property, getter = script_defer_getter_function, setter = script_defer_setter_function)]
    defer: (),
    #[webapi(accessor_property = "crossOrigin", getter = html_cross_origin_getter_function, setter = html_cross_origin_setter_function, setter_data = CrossOriginReflection::Script)]
    cross_origin: (),
    #[webapi(accessor_property, getter = script_text_getter_function, setter = script_text_setter_function)]
    text: (),
    #[webapi(accessor_property, getter = html_referrer_policy_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::ScriptReferrerPolicy)]
    referrer_policy: (),
    #[webapi(accessor_property = "fetchPriority", getter = html_fetch_priority_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::ScriptFetchPriority)]
    fetch_priority: (),
    #[webapi(accessor_property, getter = script_event_getter_function, setter = script_event_setter_function)]
    event: (),
    #[webapi(accessor_property, getter = script_html_for_getter_function, setter = script_html_for_setter_function)]
    html_for: (),
    #[webapi(accessor_property, getter = script_integrity_getter_function, setter = script_integrity_setter_function)]
    integrity: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLScriptElement.blocking"))]
    blocking: (),
    #[webapi(accessor_property = "textContent", getter = script_text_content_getter_function, setter = script_text_content_setter_function)]
    text_content: (),
    #[webapi(accessor_property = "innerText", getter = script_inner_text_getter_function, setter = script_inner_text_setter_function)]
    inner_text: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLScriptElement.attributionSrc"))]
    attribution_src: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGScriptElement)]
pub(super) struct SvgScriptElementPrototypeDeclaration {
    /// Chrome 156 没有该成员，只在测试构建里安装；Chrome 正式提供后去掉条件。
    #[cfg(any(test, feature = "test-support"))]
    #[webapi(
        accessor_property = "fetchPriority",
        getter = svg_script_fetch_priority_getter_function,
        setter = svg_script_fetch_priority_setter_function
    )]
    fetch_priority: (),
    #[webapi(enumerable, 
        accessor_property = "type",
        getter = script_type_getter_function,
        setter = svg_script_type_setter_function
    )]
    r#type: (),
    #[webapi(enumerable, accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SVGScriptElement"))]
    href: (),
    #[webapi(enumerable, 
        accessor_property = "async",
        getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback,
        setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback,
        data = crate::util::v8str(scope, "SVGScriptElement"),
        setter_data = crate::util::v8str(scope, "SVGScriptElement")
    )]
    r#async: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGImageElement, receiver)]
pub(super) struct SvgImageElementPrototypeDeclaration {
    #[webapi(accessor_property, enumerable, getter = crate::context_bootstrap::svg_box_animated_length_getter, data = callback_data_index_value(scope, 0))]
    x: (),
    #[webapi(accessor_property, enumerable, getter = crate::context_bootstrap::svg_box_animated_length_getter, data = callback_data_index_value(scope, 1))]
    y: (),
    #[webapi(accessor_property, enumerable, getter = crate::context_bootstrap::svg_box_animated_length_getter, data = callback_data_index_value(scope, 2))]
    width: (),
    #[webapi(accessor_property, enumerable, getter = crate::context_bootstrap::svg_box_animated_length_getter, data = callback_data_index_value(scope, 3))]
    height: (),
    #[webapi(accessor_property = "preserveAspectRatio", enumerable, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "SVGImageElement"))]
    preserve_aspect_ratio: (),
    #[webapi(accessor_property, enumerable, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = v8str(scope, "SVGImageElement"))]
    decoding: (),
    #[webapi(accessor_property = "crossOrigin", enumerable, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "SVGImageElement.crossOrigin"))]
    cross_origin: (),
    #[webapi(accessor_property, enumerable, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "SVGImageElement"))]
    href: (),
    #[webapi(method, enumerable, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "SVGImageElement"), returns_promise)]
    decode: (),
    /// Chrome 156 没有该成员，只在测试构建里安装；Chrome 正式提供后去掉条件。
    #[cfg(any(test, feature = "test-support"))]
    #[webapi(accessor_property = "fetchPriority", getter = svg_image_fetch_priority_getter_function, setter = svg_image_fetch_priority_setter_function)]
    fetch_priority: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLAnchorElement, enumerable)]
pub(super) struct HtmlAnchorElementUrlPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = anchor_href_getter_function,
        setter = anchor_href_setter_function
    )]
    href: (),
    #[webapi(
        accessor_property,
        getter = anchor_host_getter_function,
        setter = anchor_host_setter_function
    )]
    host: (),
    #[webapi(
        accessor_property,
        getter = anchor_hostname_getter_function,
        setter = anchor_hostname_setter_function
    )]
    hostname: (),
    #[webapi(
        accessor_property,
        getter = anchor_port_getter_function,
        setter = anchor_port_setter_function
    )]
    port: (),
    #[webapi(
        accessor_property,
        getter = anchor_pathname_getter_function,
        setter = anchor_pathname_setter_function
    )]
    pathname: (),
    #[webapi(
        accessor_property,
        getter = anchor_search_getter_function,
        setter = anchor_search_setter_function
    )]
    search: (),
    #[webapi(
        accessor_property,
        getter = anchor_hash_getter_function,
        setter = anchor_hash_setter_function
    )]
    hash: (),
    #[webapi(accessor_property, getter = anchor_origin_getter_function)]
    origin: (),
    #[webapi(
        accessor_property,
        getter = anchor_protocol_getter_function,
        setter = anchor_protocol_setter_function
    )]
    protocol: (),
    #[webapi(
        accessor_property,
        getter = anchor_username_getter_function,
        setter = anchor_username_setter_function
    )]
    username: (),
    #[webapi(
        accessor_property,
        getter = anchor_password_getter_function,
        setter = anchor_password_setter_function
    )]
    password: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLAreaElement, enumerable)]
pub(super) struct HtmlAreaElementUrlPrototypeDeclaration {
    #[webapi(method = "toString", length = 0, callback = area_to_string_callback)]
    to_string: (),
    #[webapi(
        accessor_property,
        getter = anchor_href_getter_function,
        setter = area_href_setter_function
    )]
    href: (),
    #[webapi(
        accessor_property,
        getter = anchor_host_getter_function,
        setter = anchor_host_setter_function
    )]
    host: (),
    #[webapi(
        accessor_property,
        getter = anchor_hostname_getter_function,
        setter = anchor_hostname_setter_function
    )]
    hostname: (),
    #[webapi(
        accessor_property,
        getter = anchor_port_getter_function,
        setter = anchor_port_setter_function
    )]
    port: (),
    #[webapi(
        accessor_property,
        getter = anchor_pathname_getter_function,
        setter = anchor_pathname_setter_function
    )]
    pathname: (),
    #[webapi(
        accessor_property,
        getter = anchor_search_getter_function,
        setter = anchor_search_setter_function
    )]
    search: (),
    #[webapi(
        accessor_property,
        getter = anchor_hash_getter_function,
        setter = anchor_hash_setter_function
    )]
    hash: (),
    #[webapi(accessor_property, getter = anchor_origin_getter_function)]
    origin: (),
    #[webapi(
        accessor_property,
        getter = anchor_protocol_getter_function,
        setter = anchor_protocol_setter_function
    )]
    protocol: (),
    #[webapi(
        accessor_property,
        getter = anchor_username_getter_function,
        setter = anchor_username_setter_function
    )]
    username: (),
    #[webapi(
        accessor_property,
        getter = anchor_password_getter_function,
        setter = anchor_password_setter_function
    )]
    password: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLImageElement, enumerable)]
pub(super) struct HtmlImageElementUrlPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = image_width_getter_function,
        setter = image_width_setter_function
    )]
    width: (),
    #[webapi(
        accessor_property,
        getter = image_height_getter_function,
        setter = image_height_setter_function
    )]
    height: (),
    #[webapi(accessor_property = "naturalWidth", getter = image_natural_width_getter_function)]
    natural_width: (),
    #[webapi(accessor_property = "naturalHeight", getter = image_natural_height_getter_function)]
    natural_height: (),
    #[webapi(accessor_property, getter = image_x_getter_function)]
    x: (),
    #[webapi(accessor_property, getter = image_y_getter_function)]
    y: (),
    #[webapi(
        accessor_property = "isMap",
        getter = image_is_map_getter_function,
        setter = image_is_map_setter_function
    )]
    is_map: (),
    #[webapi(accessor_property, getter = image_complete_getter_function)]
    complete: (),
    #[webapi(accessor_property = "currentSrc", getter = image_current_src_getter_function)]
    current_src: (),
    #[webapi(
        accessor_property,
        getter = html_sizes_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::ImageSizes
    )]
    sizes: (),
    #[webapi(
        accessor_property = "crossOrigin",
        getter = html_cross_origin_getter_function,
        setter = html_cross_origin_setter_function,
        setter_data = CrossOriginReflection::Image
    )]
    cross_origin: (),
    #[webapi(
        accessor_property,
        getter = html_alt_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::ImageAlt
    )]
    alt: (),
    #[webapi(
        accessor_property,
        getter = image_src_getter_function,
        setter = image_src_setter_function
    )]
    src: (),
    #[webapi(
        accessor_property,
        getter = image_srcset_getter_function,
        setter = image_srcset_setter_function
    )]
    srcset: (),
    #[webapi(
        accessor_property = "fetchPriority",
        getter = html_fetch_priority_getter_function,
        setter = dom_string_reflection_setter_function,
        data = DomStringReflection::ImageFetchPriority
    )]
    fetch_priority: (),
    #[webapi(
        accessor_property = "useMap",
        getter = html_use_map_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::ImageUseMap
    )]
    use_map: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = image_loading_setter_function, data = html_reflection::data(scope, "HTMLImageElement.loading"))]
    loading: (),
    #[webapi(
        accessor_property = "referrerPolicy",
        getter = html_referrer_policy_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::ImageReferrerPolicy
    )]
    referrer_policy: (),
    #[webapi(
        accessor_property = "longDesc",
        getter = html_long_desc_getter_function,
        setter = image_long_desc_setter_function
    )]
    long_desc: (),
    #[webapi(
        accessor_property,
        getter = html_lowsrc_getter_function,
        setter = image_lowsrc_setter_function
    )]
    lowsrc: (),
    #[webapi(
        accessor_property,
        getter = html_decoding_getter_function,
        setter = image_decoding_setter_function
    )]
    decoding: (),
    #[webapi(
        accessor_property,
        getter = html_border_getter_function,
        setter = null_to_empty_dom_string_reflection_setter_function,
        setter_data = NullToEmptyDomStringReflection::ImageBorder
    )]
    border: (),
    #[webapi(
        accessor_property,
        getter = html_hspace_getter_function,
        setter = unsigned_long_reflection_setter_function,
        setter_data = UnsignedLongReflection::ImageHspace
    )]
    hspace: (),
    #[webapi(
        accessor_property,
        getter = html_vspace_getter_function,
        setter = unsigned_long_reflection_setter_function,
        setter_data = UnsignedLongReflection::ImageVspace
    )]
    vspace: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLImageElement, enumerable)]
pub(super) struct HtmlImageElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = html_alt_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::ImageAlt)]
    alt: (),
    #[webapi(accessor_property, getter = image_src_getter_function, setter = image_src_setter_function)]
    src: (),
    #[webapi(accessor_property, getter = image_srcset_getter_function, setter = image_srcset_setter_function)]
    srcset: (),
    #[webapi(accessor_property, getter = html_sizes_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::ImageSizes)]
    sizes: (),
    #[webapi(accessor_property = "crossOrigin", getter = html_cross_origin_getter_function, setter = html_cross_origin_setter_function, setter_data = CrossOriginReflection::Image)]
    cross_origin: (),
    #[webapi(accessor_property = "useMap", getter = html_use_map_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::ImageUseMap)]
    use_map: (),
    #[webapi(accessor_property = "isMap", getter = image_is_map_getter_function, setter = image_is_map_setter_function)]
    is_map: (),
    #[webapi(accessor_property, getter = image_width_getter_function, setter = image_width_setter_function)]
    width: (),
    #[webapi(accessor_property, getter = image_height_getter_function, setter = image_height_setter_function)]
    height: (),
    #[webapi(accessor_property = "naturalWidth", getter = image_natural_width_getter_function)]
    natural_width: (),
    #[webapi(accessor_property = "naturalHeight", getter = image_natural_height_getter_function)]
    natural_height: (),
    #[webapi(accessor_property, getter = image_complete_getter_function)]
    complete: (),
    #[webapi(accessor_property = "currentSrc", getter = image_current_src_getter_function)]
    current_src: (),
    #[webapi(accessor_property = "referrerPolicy", getter = html_referrer_policy_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::ImageReferrerPolicy)]
    referrer_policy: (),
    #[webapi(accessor_property, getter = html_decoding_getter_function, setter = image_decoding_setter_function)]
    decoding: (),
    #[webapi(accessor_property = "fetchPriority", getter = html_fetch_priority_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::ImageFetchPriority)]
    fetch_priority: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = image_loading_setter_function, data = html_reflection::data(scope, "HTMLImageElement.loading"))]
    loading: (),
    #[webapi(accessor_property, getter = html_name_getter_function, setter = html_name_setter_function, data = ElementReflectionInterface::HtmlImageElement)]
    name: (),
    #[webapi(accessor_property, getter = html_lowsrc_getter_function, setter = image_lowsrc_setter_function)]
    lowsrc: (),
    #[webapi(accessor_property, getter = html_align_getter_function, setter = html_align_setter_function, data = ElementReflectionInterface::HtmlImageElement)]
    align: (),
    #[webapi(accessor_property, getter = html_hspace_getter_function, setter = unsigned_long_reflection_setter_function, setter_data = UnsignedLongReflection::ImageHspace)]
    hspace: (),
    #[webapi(accessor_property, getter = html_vspace_getter_function, setter = unsigned_long_reflection_setter_function, setter_data = UnsignedLongReflection::ImageVspace)]
    vspace: (),
    #[webapi(accessor_property = "longDesc", getter = html_long_desc_getter_function, setter = image_long_desc_setter_function)]
    long_desc: (),
    #[webapi(accessor_property, getter = html_border_getter_function, setter = null_to_empty_dom_string_reflection_setter_function, setter_data = NullToEmptyDomStringReflection::ImageBorder)]
    border: (),
    #[webapi(accessor_property, getter = image_x_getter_function)]
    x: (),
    #[webapi(accessor_property, getter = image_y_getter_function)]
    y: (),
    #[webapi(method, length = 0, callback = image_decode_callback, returns_promise)]
    decode: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLImageElement.browsingTopics"))]
    browsing_topics: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLImageElement.attributionSrc"))]
    attribution_src: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLIFrameElement, enumerable)]
pub(super) struct HtmlIFrameElementPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = iframe_src_getter_function,
        setter = iframe_src_setter_function
    )]
    src: (),
    #[webapi(
        accessor_property,
        getter = iframe_srcdoc_getter_function,
        setter = iframe_srcdoc_setter_function
    )]
    srcdoc: (),
    #[webapi(
        accessor_property,
        getter = dom_string_reflection_getter_function,
        setter = dom_string_reflection_setter_function,
        data = DomStringReflection::IframeAllow
    )]
    allow: (),
    #[webapi(
        accessor_property,
        getter = dom_string_reflection_getter_function,
        setter = dom_string_reflection_setter_function,
        data = DomStringReflection::IframeCsp
    )]
    csp: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLIFrameElement.loading"))]
    loading: (),
    #[webapi(
        accessor_property,
        getter = html_referrer_policy_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::IframeReferrerPolicy
    )]
    referrer_policy: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLIFrameElement.sandbox"))]
    sandbox: (),
    #[webapi(
        accessor_property = "allowFullscreen",
        getter = node_allow_fullscreen_getter_function,
        setter = node_allow_fullscreen_setter_function
    )]
    allow_fullscreen: (),
    #[webapi(
        accessor_property,
        getter = node_credentialless_getter_function,
        setter = node_credentialless_setter_function
    )]
    credentialless: (),
    #[webapi(
        accessor_property,
        getter = html_scrolling_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::IframeScrolling
    )]
    scrolling: (),
    #[webapi(
        accessor_property,
        getter = html_width_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::IframeWidth
    )]
    width: (),
    #[webapi(
        accessor_property,
        getter = html_height_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::IframeHeight
    )]
    height: (),
    #[webapi(
        accessor_property = "frameBorder",
        getter = html_frame_border_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::IframeFrameBorder
    )]
    frame_border: (),
    #[webapi(
        accessor_property = "longDesc",
        getter = html_long_desc_getter_function,
        setter = usv_string_reflection_setter_function,
        setter_data = UsvStringReflection::IframeLongDesc
    )]
    long_desc: (),
    #[webapi(
        accessor_property = "marginHeight",
        getter = html_margin_height_getter_function,
        setter = null_to_empty_dom_string_reflection_setter_function,
        setter_data = NullToEmptyDomStringReflection::IframeMarginHeight
    )]
    margin_height: (),
    #[webapi(
        accessor_property = "marginWidth",
        getter = html_margin_width_getter_function,
        setter = null_to_empty_dom_string_reflection_setter_function,
        setter_data = NullToEmptyDomStringReflection::IframeMarginWidth
    )]
    margin_width: (),
    #[webapi(
        accessor_property,
        getter = frame_owner_content_document_getter_function,
        receiver = web_api_interfaces::HTMLIFrameElement::is_instance
    )]
    content_document: (),
    #[webapi(
        accessor_property,
        getter = frame_owner_content_window_getter_function,
        receiver = web_api_interfaces::HTMLIFrameElement::is_instance
    )]
    content_window: (),
    #[webapi(
        method = "getSVGDocument",
        length = 0,
        callback = frame_owner_get_svg_document_function,
        receiver = web_api_interfaces::HTMLIFrameElement::is_instance
    )]
    get_svg_document: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLIFrameElement, enumerable)]
pub(super) struct HtmlIFrameElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = iframe_src_getter_function, setter = iframe_src_setter_function)]
    src: (),
    #[webapi(accessor_property, getter = iframe_srcdoc_getter_function, setter = iframe_srcdoc_setter_function)]
    srcdoc: (),
    #[webapi(accessor_property, getter = html_name_getter_function, setter = html_name_setter_function, data = ElementReflectionInterface::HtmlIFrameElement)]
    name: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLIFrameElement.sandbox"))]
    sandbox: (),
    #[webapi(accessor_property = "allowFullscreen", getter = node_allow_fullscreen_getter_function, setter = node_allow_fullscreen_setter_function)]
    allow_fullscreen: (),
    #[webapi(accessor_property, getter = html_width_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::IframeWidth)]
    width: (),
    #[webapi(accessor_property, getter = html_height_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::IframeHeight)]
    height: (),
    #[webapi(accessor_property, getter = frame_owner_content_document_getter_function, receiver = web_api_interfaces::HTMLIFrameElement::is_instance)]
    content_document: (),
    #[webapi(accessor_property, getter = frame_owner_content_window_getter_function, receiver = web_api_interfaces::HTMLIFrameElement::is_instance)]
    content_window: (),
    #[webapi(accessor_property = "referrerPolicy", getter = html_referrer_policy_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::IframeReferrerPolicy)]
    referrer_policy: (),
    #[webapi(accessor_property, getter = dom_string_reflection_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::IframeCsp)]
    csp: (),
    #[webapi(accessor_property, getter = dom_string_reflection_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::IframeAllow)]
    allow: (),
    #[webapi(accessor_property, getter = crate::native_bridge::document::iframe_feature_policy_getter)]
    feature_policy: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLIFrameElement.loading"))]
    loading: (),
    #[webapi(accessor_property, getter = html_align_getter_function, setter = html_align_setter_function, data = ElementReflectionInterface::HtmlIFrameElement)]
    align: (),
    #[webapi(accessor_property, getter = html_scrolling_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::IframeScrolling)]
    scrolling: (),
    #[webapi(accessor_property = "frameBorder", getter = html_frame_border_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::IframeFrameBorder)]
    frame_border: (),
    #[webapi(accessor_property = "longDesc", getter = html_long_desc_getter_function, setter = usv_string_reflection_setter_function, setter_data = UsvStringReflection::IframeLongDesc)]
    long_desc: (),
    #[webapi(accessor_property = "marginHeight", getter = html_margin_height_getter_function, setter = null_to_empty_dom_string_reflection_setter_function, setter_data = NullToEmptyDomStringReflection::IframeMarginHeight)]
    margin_height: (),
    #[webapi(accessor_property = "marginWidth", getter = html_margin_width_getter_function, setter = null_to_empty_dom_string_reflection_setter_function, setter_data = NullToEmptyDomStringReflection::IframeMarginWidth)]
    margin_width: (),
    #[webapi(method = "getSVGDocument", length = 0, callback = frame_owner_get_svg_document_function, receiver = web_api_interfaces::HTMLIFrameElement::is_instance)]
    get_svg_document: (),
    #[webapi(accessor_property, getter = node_credentialless_getter_function, setter = node_credentialless_setter_function)]
    credentialless: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLIFrameElement.allowPaymentRequest"))]
    allow_payment_request: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLIFrameElement.privateToken"))]
    private_token: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLIFrameElement.browsingTopics"))]
    browsing_topics: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLIFrameElement.adAuctionHeaders"))]
    ad_auction_headers: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLBaseElement, enumerable)]
pub(super) struct HtmlBaseElementUrlPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = anchor_href_getter_function,
        setter = base_href_setter_function
    )]
    href: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLLinkElement, enumerable)]
pub(super) struct HtmlLinkElementUrlPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = link_disabled_getter_function,
        setter = link_disabled_setter_function
    )]
    disabled: (),
    #[webapi(
        accessor_property = "crossOrigin",
        getter = html_cross_origin_getter_function,
        setter = html_cross_origin_setter_function,
        setter_data = CrossOriginReflection::Link
    )]
    cross_origin: (),
    #[webapi(
        accessor_property,
        getter = anchor_href_getter_function,
        setter = link_href_setter_function
    )]
    href: (),
    #[webapi(
        accessor_property = "fetchPriority",
        getter = html_fetch_priority_getter_function,
        setter = dom_string_reflection_setter_function,
        data = DomStringReflection::LinkFetchPriority
    )]
    fetch_priority: (),
    #[webapi(
        accessor_property = "referrerPolicy",
        getter = html_referrer_policy_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::LinkReferrerPolicy
    )]
    referrer_policy: (),
    #[webapi(
        accessor_property,
        getter = html_as_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::LinkAs
    )]
    r#as: (),
    #[webapi(
        accessor_property,
        getter = html_hreflang_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::LinkHreflang
    )]
    hreflang: (),
    #[webapi(
        accessor_property,
        getter = html_charset_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::LinkCharset
    )]
    charset: (),
    #[webapi(
        accessor_property,
        getter = html_media_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::LinkMedia
    )]
    media: (),
    #[webapi(
        accessor_property,
        getter = dom_string_reflection_getter_function,
        setter = dom_string_reflection_setter_function,
        data = DomStringReflection::LinkIntegrity
    )]
    integrity: (),
    #[webapi(
        accessor_property,
        getter = dom_string_reflection_getter_function,
        setter = dom_string_reflection_setter_function,
        data = DomStringReflection::LinkRev
    )]
    rev: (),
    #[webapi(
        accessor_property,
        getter = dom_string_reflection_getter_function,
        setter = dom_string_reflection_setter_function,
        data = DomStringReflection::LinkType
    )]
    r#type: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLLinkElement, enumerable)]
pub(super) struct HtmlLinkElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = link_disabled_getter_function, setter = link_disabled_setter_function)]
    disabled: (),
    #[webapi(accessor_property, getter = anchor_href_getter_function, setter = link_href_setter_function)]
    href: (),
    #[webapi(accessor_property = "crossOrigin", getter = html_cross_origin_getter_function, setter = html_cross_origin_setter_function, setter_data = CrossOriginReflection::Link)]
    cross_origin: (),
    #[webapi(accessor_property, getter = html_rel_getter_function, setter = html_rel_setter_function, data = ElementReflectionInterface::HtmlLinkElement)]
    rel: (),
    #[webapi(accessor_property, getter = html_rel_list_getter_function, setter = html_rel_list_setter_function, data = ElementReflectionInterface::HtmlLinkElement)]
    rel_list: (),
    #[webapi(accessor_property, getter = html_media_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::LinkMedia)]
    media: (),
    #[webapi(accessor_property, getter = html_hreflang_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::LinkHreflang)]
    hreflang: (),
    #[webapi(accessor_property, getter = dom_string_reflection_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::LinkType)]
    r#type: (),
    #[webapi(accessor_property, getter = html_as_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::LinkAs)]
    r#as: (),
    #[webapi(accessor_property = "referrerPolicy", getter = html_referrer_policy_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::LinkReferrerPolicy)]
    referrer_policy: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLLinkElement.sizes"))]
    sizes: (),
    #[webapi(accessor_property = "fetchPriority", getter = html_fetch_priority_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::LinkFetchPriority)]
    fetch_priority: (),
    #[webapi(accessor_property = "imageSrcset", getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLLinkElement.imageSrcset"))]
    image_srcset: (),
    #[webapi(accessor_property = "imageSizes", getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLLinkElement.imageSizes"))]
    image_sizes: (),
    #[webapi(accessor_property, getter = html_charset_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::LinkCharset)]
    charset: (),
    #[webapi(accessor_property, getter = dom_string_reflection_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::LinkRev)]
    rev: (),
    #[webapi(accessor_property, getter = link_target_getter_function, setter = link_target_setter_function)]
    target: (),
    #[webapi(accessor_property, getter = bulk_getter_callback, data = crate::util::v8str(scope, "HTMLLinkElement"))]
    sheet: (),
    #[webapi(accessor_property, getter = dom_string_reflection_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::LinkIntegrity)]
    integrity: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLLinkElement.blocking"))]
    blocking: (),
}

const SVG_STYLE_DOM_STRING_ATTRIBUTES: &[&str] = &["media", "title", "type"];

fn is_svg_style_element(runtime: &JsContextHost, handle: DomHandle) -> bool {
    runtime
        .dom_host()
        .node(handle)
        .and_then(crate::dom::native::Node::as_element)
        .is_some_and(|element| {
            element.namespace() == "http://www.w3.org/2000/svg" && element.local_name() == "style"
        })
}

fn svg_style_element_getter_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    member: &'static str,
) -> Option<(*mut JsContextHost, DomHandle)> {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, receiver)
    else {
        throw_incompatible_getter_receiver(scope, "SVGStyleElement", member);
        return None;
    };
    if !is_svg_style_element(unsafe { &*runtime_ptr }, handle) {
        throw_incompatible_getter_receiver(scope, "SVGStyleElement", member);
        return None;
    }
    Some((runtime_ptr, handle))
}

fn svg_style_element_setter_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    member: &'static str,
) -> Option<(*mut JsContextHost, DomHandle)> {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, receiver)
    else {
        throw_incompatible_setter_receiver(scope, "SVGStyleElement", member);
        return None;
    };
    if !is_svg_style_element(unsafe { &*runtime_ptr }, handle) {
        throw_incompatible_setter_receiver(scope, "SVGStyleElement", member);
        return None;
    }
    Some((runtime_ptr, handle))
}

fn svg_style_dom_string_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(attribute) = callback_data_item(
        scope,
        &args,
        SVG_STYLE_DOM_STRING_ATTRIBUTES,
        "SVGStyleElement DOMString attributes",
    ) else {
        return;
    };
    let Some((runtime_ptr, handle)) =
        svg_style_element_getter_receiver(scope, args.this(), attribute)
    else {
        return;
    };
    let value = element_attribute(unsafe { &*runtime_ptr }, handle, attribute).unwrap_or_default();
    set_element_string_return_value(scope, &mut rv, &value);
}

fn svg_style_dom_string_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(attribute) = callback_data_item(
        scope,
        &args,
        SVG_STYLE_DOM_STRING_ATTRIBUTES,
        "SVGStyleElement DOMString attributes",
    ) else {
        rv.set_undefined();
        return;
    };
    let Some((runtime_ptr, handle)) =
        svg_style_element_setter_receiver(scope, args.this(), attribute)
    else {
        return;
    };
    let Some(value) = property_dom_string_value(scope, args.get(0), "SVGStyleElement", attribute)
    else {
        return;
    };
    set_reflected_attribute(scope, runtime_ptr, handle, attribute, &value);
    rv.set_undefined();
}

fn svg_style_disabled_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    if svg_style_element_getter_receiver(scope, args.this(), "disabled").is_none() {
        return;
    }
    style_disabled_getter_function(scope, args, rv);
}

fn svg_style_disabled_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    if svg_style_element_setter_receiver(scope, args.this(), "disabled").is_none() {
        return;
    }
    style_disabled_setter_function(scope, args, rv);
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLDialogElement, enumerable)]
pub(super) struct HtmlDialogElementPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = dialog_open_getter_function,
        setter = dialog_open_setter_function
    )]
    open: (),
    #[webapi(
        accessor_property,
        getter = dialog_return_value_getter_function,
        setter = dialog_return_value_setter_function
    )]
    return_value: (),
    #[webapi(accessor_property = "closedBy", getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLDialogElement.closedBy"))]
    closed_by: (),
    #[webapi(method, length = 0, name = "close", callback = dialog_close_callback)]
    close: (),
    #[webapi(
        method,
        length = 0,
        name = "requestClose",
        callback = crate::context_bootstrap::bulk_surface::bulk_method_callback,
        data = crate::util::v8str(scope, "HTMLDialogElement")
    )]
    request_close: (),
    #[webapi(method, length = 0, callback = dialog_show_callback)]
    show: (),
    #[webapi(method, length = 0, callback = dialog_show_modal_callback)]
    show_modal: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLAnchorElement, enumerable)]
pub(super) struct HtmlAnchorElementTargetPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = anchor_target_getter_function,
        setter = anchor_target_setter_function
    )]
    target: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLAnchorElement, enumerable)]
pub(super) struct HtmlAnchorElementCompositePrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = html_download_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::AnchorDownload
    )]
    download: (),
    #[webapi(
        accessor_property,
        getter = html_ping_getter_function,
        setter = usv_string_reflection_setter_function,
        setter_data = UsvStringReflection::AnchorPing
    )]
    ping: (),
    #[webapi(accessor_property, getter = html_rel_getter_function, setter = html_rel_setter_function, data = ElementReflectionInterface::HtmlAnchorElement)]
    rel: (),
    #[webapi(accessor_property, getter = html_rel_list_getter_function, setter = html_rel_list_setter_function, data = ElementReflectionInterface::HtmlAnchorElement)]
    rel_list: (),
    #[webapi(accessor_property = "referrerPolicy", getter = html_referrer_policy_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::AnchorReferrerPolicy)]
    referrer_policy: (),
    #[webapi(accessor_property, getter = anchor_text_getter_function, setter = anchor_text_setter_function)]
    text: (),
    #[webapi(accessor_property, getter = html_coords_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::AnchorCoords)]
    coords: (),
    #[webapi(accessor_property, getter = html_charset_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::AnchorCharset)]
    charset: (),
    #[webapi(accessor_property, getter = html_name_getter_function, setter = html_name_setter_function, data = ElementReflectionInterface::HtmlAnchorElement)]
    name: (),
    #[webapi(accessor_property, getter = dom_string_reflection_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::AnchorRev)]
    rev: (),
    #[webapi(accessor_property, getter = html_shape_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::AnchorShape)]
    shape: (),
    #[webapi(accessor_property, getter = anchor_target_getter_function, setter = anchor_target_setter_function)]
    target: (),
    #[webapi(accessor_property, getter = anchor_href_getter_function, setter = anchor_href_setter_function)]
    href: (),
    #[webapi(accessor_property, getter = anchor_origin_getter_function)]
    origin: (),
    #[webapi(accessor_property, getter = anchor_protocol_getter_function, setter = anchor_protocol_setter_function)]
    protocol: (),
    #[webapi(accessor_property, getter = anchor_username_getter_function, setter = anchor_username_setter_function)]
    username: (),
    #[webapi(accessor_property, getter = anchor_password_getter_function, setter = anchor_password_setter_function)]
    password: (),
    #[webapi(accessor_property, getter = anchor_host_getter_function, setter = anchor_host_setter_function)]
    host: (),
    #[webapi(accessor_property, getter = anchor_hostname_getter_function, setter = anchor_hostname_setter_function)]
    hostname: (),
    #[webapi(accessor_property, getter = anchor_port_getter_function, setter = anchor_port_setter_function)]
    port: (),
    #[webapi(accessor_property, getter = anchor_pathname_getter_function, setter = anchor_pathname_setter_function)]
    pathname: (),
    #[webapi(accessor_property, getter = anchor_search_getter_function, setter = anchor_search_setter_function)]
    search: (),
    #[webapi(accessor_property, getter = anchor_hash_getter_function, setter = anchor_hash_setter_function)]
    hash: (),
    #[webapi(accessor_property, getter = html_hreflang_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::AnchorHreflang)]
    hreflang: (),
    #[webapi(accessor_property, getter = anchor_type_getter_function, setter = anchor_type_setter_function)]
    r#type: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLAnchorElement.interestForElement"))]
    interest_for_element: (),
    #[webapi(method = "toString", length = 0, callback = anchor_to_string_callback)]
    to_string: (),
    #[webapi(accessor_property = "hrefTranslate", getter = dom_string_reflection_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::AnchorHrefTranslate)]
    href_translate: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLAnchorElement.attributionSrc"))]
    attribution_src: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLAreaElement, enumerable)]
pub(super) struct HtmlAreaElementTargetPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = area_target_getter_function,
        setter = area_target_setter_function
    )]
    target: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLAreaElement, enumerable)]
pub(super) struct HtmlAreaElementReferrerPolicyPrototypeDeclaration {
    #[webapi(
        accessor_property = "referrerPolicy",
        getter = html_referrer_policy_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::AreaReferrerPolicy
    )]
    referrer_policy: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLAreaElement, enumerable)]
pub(super) struct HtmlAreaElementPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = html_alt_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::AreaAlt
    )]
    alt: (),
    #[webapi(
        accessor_property,
        getter = html_coords_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::AreaCoords
    )]
    coords: (),
    #[webapi(
        accessor_property,
        getter = html_download_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::AreaDownload
    )]
    download: (),
    #[webapi(
        accessor_property,
        getter = html_shape_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::AreaShape
    )]
    shape: (),
    #[webapi(
        accessor_property,
        getter = html_ping_getter_function,
        setter = usv_string_reflection_setter_function,
        setter_data = UsvStringReflection::AreaPing
    )]
    ping: (),
    #[webapi(
        accessor_property = "noHref",
        getter = html_no_href_getter_function,
        setter = area_no_href_setter_function
    )]
    no_href: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLAreaElement, enumerable)]
pub(super) struct HtmlAreaElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = html_alt_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::AreaAlt)]
    alt: (),
    #[webapi(accessor_property, getter = html_coords_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::AreaCoords)]
    coords: (),
    #[webapi(accessor_property, getter = html_download_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::AreaDownload)]
    download: (),
    #[webapi(accessor_property, getter = html_shape_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::AreaShape)]
    shape: (),
    #[webapi(accessor_property, getter = html_ping_getter_function, setter = usv_string_reflection_setter_function, setter_data = UsvStringReflection::AreaPing)]
    ping: (),
    #[webapi(accessor_property, getter = html_rel_getter_function, setter = html_rel_setter_function, data = ElementReflectionInterface::HtmlAreaElement)]
    rel: (),
    #[webapi(accessor_property, getter = html_rel_list_getter_function, setter = html_rel_list_setter_function, data = ElementReflectionInterface::HtmlAreaElement)]
    rel_list: (),
    #[webapi(accessor_property = "referrerPolicy", getter = html_referrer_policy_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::AreaReferrerPolicy)]
    referrer_policy: (),
    #[webapi(accessor_property, getter = anchor_origin_getter_function)]
    origin: (),
    #[webapi(accessor_property, getter = anchor_protocol_getter_function, setter = anchor_protocol_setter_function)]
    protocol: (),
    #[webapi(accessor_property, getter = anchor_username_getter_function, setter = anchor_username_setter_function)]
    username: (),
    #[webapi(accessor_property, getter = anchor_password_getter_function, setter = anchor_password_setter_function)]
    password: (),
    #[webapi(accessor_property, getter = anchor_host_getter_function, setter = anchor_host_setter_function)]
    host: (),
    #[webapi(accessor_property, getter = anchor_hostname_getter_function, setter = anchor_hostname_setter_function)]
    hostname: (),
    #[webapi(accessor_property, getter = anchor_port_getter_function, setter = anchor_port_setter_function)]
    port: (),
    #[webapi(accessor_property, getter = anchor_pathname_getter_function, setter = anchor_pathname_setter_function)]
    pathname: (),
    #[webapi(accessor_property, getter = anchor_search_getter_function, setter = anchor_search_setter_function)]
    search: (),
    #[webapi(accessor_property, getter = anchor_hash_getter_function, setter = anchor_hash_setter_function)]
    hash: (),
    #[webapi(accessor_property = "noHref", getter = html_no_href_getter_function, setter = area_no_href_setter_function)]
    no_href: (),
    #[webapi(accessor_property, getter = area_target_getter_function, setter = area_target_setter_function)]
    target: (),
    #[webapi(accessor_property, getter = anchor_href_getter_function, setter = area_href_setter_function)]
    href: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLAreaElement.interestForElement"))]
    interest_for_element: (),
    #[webapi(method = "toString", length = 0, callback = area_to_string_callback)]
    to_string: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLAreaElement.attributionSrc"))]
    attribution_src: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLBaseElement, enumerable)]
pub(super) struct HtmlBaseElementTargetPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = base_target_getter_function,
        setter = base_target_setter_function
    )]
    target: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLLinkElement, enumerable)]
pub(super) struct HtmlLinkElementTargetPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = link_target_getter_function,
        setter = link_target_setter_function
    )]
    target: (),
}

pub(super) fn install_html_rel_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
    interface: ElementReflectionInterface,
) {
    let getter = v8::FunctionTemplate::builder(html_rel_getter_function)
        .length(0)
        .build(scope);
    getter.set_class_name(v8str(scope, "get rel"));
    let setter_data = interface
        .to_v8_template_value(scope)
        .expect("Element reflection interface must convert to V8 template data");
    let setter = v8::FunctionTemplate::builder(html_rel_setter_function)
        .data(setter_data)
        .length(1)
        .build(scope);
    setter.set_class_name(v8str(scope, "set rel"));
    getter.remove_prototype();
    setter.remove_prototype();
    prototype.set_accessor_property(
        v8str(scope, "rel").into(),
        Some(getter),
        Some(setter),
        v8::PropertyAttribute::NONE,
    );

    let getter = v8::FunctionTemplate::builder(html_rel_list_getter_function)
        .length(0)
        .build(scope);
    getter.set_class_name(v8str(scope, "get relList"));
    let setter_data = interface
        .to_v8_template_value(scope)
        .expect("Element reflection interface must convert to V8 template data");
    let setter = v8::FunctionTemplate::builder(html_rel_list_setter_function)
        .data(setter_data)
        .length(1)
        .build(scope);
    setter.set_class_name(v8str(scope, "set relList"));
    getter.remove_prototype();
    setter.remove_prototype();
    prototype.set_accessor_property(
        v8str(scope, "relList").into(),
        Some(getter),
        Some(setter),
        v8::PropertyAttribute::NONE,
    );
}

pub(super) fn install_html_name_template_binding<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
    interface: ElementReflectionInterface,
) {
    let getter = v8::FunctionTemplate::builder(html_name_getter_function)
        .length(0)
        .build(scope);
    getter.set_class_name(v8str(scope, "get name"));
    let setter_data = interface
        .to_v8_template_value(scope)
        .expect("Element reflection interface must convert to V8 template data");
    let setter = v8::FunctionTemplate::builder(html_name_setter_function)
        .data(setter_data)
        .length(1)
        .build(scope);
    setter.set_class_name(v8str(scope, "set name"));
    getter.remove_prototype();
    setter.remove_prototype();
    prototype.set_accessor_property(
        v8str(scope, "name").into(),
        Some(getter),
        Some(setter),
        v8::PropertyAttribute::NONE,
    );
}

pub(super) const HTML_NAME_REFLECTION_INTERFACES: &[ElementReflectionInterface] = &[
    ElementReflectionInterface::HtmlAnchorElement,
    ElementReflectionInterface::HtmlButtonElement,
    ElementReflectionInterface::HtmlMapElement,
    ElementReflectionInterface::HtmlParamElement,
];

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLMetaElement, enumerable, receiver)]
pub(super) struct HtmlMetaElementCompositePrototypeDeclaration {
    #[webapi(accessor_property = "name", getter = html_name_getter_function, setter = html_name_setter_function, setter_data = ElementReflectionInterface::HtmlMetaElement)]
    name: (),
    #[webapi(accessor_property = "httpEquiv", getter = meta_http_equiv_getter_function, setter = meta_http_equiv_setter_function)]
    http_equiv: (),
    #[webapi(accessor_property, getter = meta_content_getter_function, setter = meta_content_setter_function)]
    content: (),
    #[webapi(accessor_property, getter = html_media_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::MetaMedia)]
    media: (),
    #[webapi(accessor_property, getter = dom_string_reflection_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::MetaScheme)]
    scheme: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLFrameElement, enumerable, receiver)]
pub(super) struct HtmlFrameElementCompositePrototypeDeclaration {
    #[webapi(accessor_property = "name", getter = html_name_getter_function, setter = html_name_setter_function, setter_data = ElementReflectionInterface::HtmlFrameElement)]
    name: (),
    #[webapi(accessor_property, getter = html_scrolling_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::FrameScrolling)]
    scrolling: (),
    #[webapi(accessor_property, getter = generic_src_getter_function, setter = frame_src_setter_function)]
    src: (),
    #[webapi(accessor_property = "frameBorder", getter = html_frame_border_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::FrameFrameBorder)]
    frame_border: (),
    #[webapi(accessor_property = "longDesc", getter = html_long_desc_getter_function, setter = usv_string_reflection_setter_function, setter_data = UsvStringReflection::FrameLongDesc)]
    long_desc: (),
    #[webapi(accessor_property = "noResize", getter = html_no_resize_getter_function, setter = html_no_resize_setter_function)]
    no_resize: (),
    #[webapi(accessor_property, getter = frame_owner_content_document_getter_function, receiver = web_api_interfaces::HTMLFrameElement::is_instance)]
    content_document: (),
    #[webapi(accessor_property, getter = frame_owner_content_window_getter_function, receiver = web_api_interfaces::HTMLFrameElement::is_instance)]
    content_window: (),
    #[webapi(accessor_property = "marginHeight", getter = html_margin_height_getter_function, setter = null_to_empty_dom_string_reflection_setter_function, setter_data = NullToEmptyDomStringReflection::FrameMarginHeight)]
    margin_height: (),
    #[webapi(accessor_property = "marginWidth", getter = html_margin_width_getter_function, setter = null_to_empty_dom_string_reflection_setter_function, setter_data = NullToEmptyDomStringReflection::FrameMarginWidth)]
    margin_width: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLEmbedElement, enumerable, receiver)]
pub(super) struct HtmlEmbedElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = generic_src_getter_function, setter = embed_src_setter_function)]
    src: (),
    #[webapi(accessor_property, getter = html_type_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::EmbedType)]
    r#type: (),
    #[webapi(accessor_property, getter = html_width_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::EmbedWidth)]
    width: (),
    #[webapi(accessor_property, getter = html_height_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::EmbedHeight)]
    height: (),
    #[webapi(accessor_property = "align", getter = html_align_getter_function, setter = html_align_setter_function, setter_data = ElementReflectionInterface::HtmlEmbedElement)]
    align: (),
    #[webapi(accessor_property = "name", getter = html_name_getter_function, setter = html_name_setter_function, setter_data = ElementReflectionInterface::HtmlEmbedElement)]
    name: (),
    #[webapi(method = "getSVGDocument", length = 0, callback = frame_owner_get_svg_document_function, receiver = web_api_interfaces::HTMLEmbedElement::is_instance)]
    get_svg_document: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLDetailsElement, enumerable, receiver)]
pub(super) struct HtmlDetailsElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = details_open_getter_function, setter = details_open_setter_function)]
    open: (),
    #[webapi(accessor_property = "name", getter = html_name_getter_function, setter = html_name_setter_function, setter_data = ElementReflectionInterface::HtmlDetailsElement)]
    name: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLSourceElement, enumerable, receiver)]
pub(super) struct HtmlSourceElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = generic_src_getter_function, setter = source_src_setter_function)]
    src: (),
    #[webapi(accessor_property, getter = html_type_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::SourceType)]
    r#type: (),
    #[webapi(accessor_property, getter = source_srcset_getter_function, setter = source_srcset_setter_function)]
    srcset: (),
    #[webapi(accessor_property, getter = html_sizes_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::SourceSizes)]
    sizes: (),
    #[webapi(accessor_property, getter = html_media_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::SourceMedia)]
    media: (),
    #[webapi(accessor_property, getter = source_width_getter_function, setter = source_width_setter_function)]
    width: (),
    #[webapi(accessor_property, getter = source_height_getter_function, setter = source_height_setter_function)]
    height: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLStyleElement, enumerable, receiver)]
pub(super) struct HtmlStyleElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = style_disabled_getter_function, setter = style_disabled_setter_function)]
    disabled: (),
    #[webapi(accessor_property, getter = html_media_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::StyleMedia)]
    media: (),
    #[webapi(accessor_property, getter = dom_string_reflection_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::StyleType)]
    r#type: (),
    #[webapi(accessor_property, getter = crate::native_bridge::element::style_sheet_getter_function)]
    sheet: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLStyleElement.blocking"))]
    blocking: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SVGStyleElement, enumerable, receiver)]
pub(super) struct SvgStyleElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = svg_style_dom_string_getter_function, setter = svg_style_dom_string_setter_function, data = callback_data_index_value(scope, 2))]
    r#type: (),
    #[webapi(accessor_property, getter = svg_style_dom_string_getter_function, setter = svg_style_dom_string_setter_function, data = callback_data_index_value(scope, 0))]
    media: (),
    #[webapi(accessor_property, getter = svg_style_dom_string_getter_function, setter = svg_style_dom_string_setter_function, data = callback_data_index_value(scope, 1))]
    title: (),
    #[webapi(accessor_property, getter = crate::native_bridge::element::style_sheet_getter_function)]
    sheet: (),
    #[webapi(accessor_property, getter = svg_style_disabled_getter_function, setter = svg_style_disabled_setter_function)]
    disabled: (),
}
