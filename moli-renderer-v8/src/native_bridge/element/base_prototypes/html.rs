#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLElement, enumerable, receiver)]
pub(super) struct HtmlElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = node_title_getter_function, setter = node_title_setter_function)]
    title: (),
    #[webapi(accessor_property, getter = node_lang_getter_function, setter = node_lang_setter_function)]
    lang: (),
    #[webapi(accessor_property, getter = node_translate_getter_function, setter = node_translate_setter_function)]
    translate: (),
    #[webapi(accessor_property, getter = node_dir_getter_function, setter = node_dir_setter_function)]
    dir: (),
    #[webapi(accessor_property, getter = node_hidden_getter_function, setter = node_hidden_setter_function)]
    hidden: (),
    #[webapi(accessor_property, getter = node_inert_getter_function, setter = node_inert_setter_function)]
    inert: (),
    #[webapi(accessor_property = "accessKey", getter = node_access_key_getter_function, setter = node_access_key_setter_function)]
    access_key: (),
    #[webapi(accessor_property, getter = node_draggable_getter_function, setter = node_draggable_setter_function)]
    draggable: (),
    #[webapi(accessor_property, getter = node_spellcheck_getter_function, setter = node_spellcheck_setter_function)]
    spellcheck: (),
    #[webapi(accessor_property, getter = node_autocapitalize_getter_function, setter = node_autocapitalize_setter_function)]
    autocapitalize: (),
    #[webapi(accessor_property = "editContext", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = v8str(scope, "HTMLElement"))]
    edit_context: (),
    #[webapi(accessor_property = "contentEditable", getter = node_content_editable_getter_function, setter = node_content_editable_setter_function)]
    content_editable: (),
    #[webapi(accessor_property = "enterKeyHint", getter = node_enter_key_hint_getter_function, setter = node_enter_key_hint_setter_function)]
    enter_key_hint: (),
    #[webapi(accessor_property = "isContentEditable", getter = node_is_content_editable_getter_function)]
    is_content_editable: (),
    #[webapi(accessor_property = "inputMode", getter = node_input_mode_getter_function, setter = node_input_mode_setter_function)]
    input_mode: (),
    #[webapi(accessor_property = "virtualKeyboardPolicy", getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLElement.virtualKeyboardPolicy"))]
    virtual_keyboard_policy: (),
    #[webapi(accessor_property = "offsetParent", getter = node_offset_parent_getter_function)]
    offset_parent: (),
    #[webapi(accessor_property = "offsetTop", getter = node_offset_top_getter_function)]
    offset_top: (),
    #[webapi(accessor_property = "offsetLeft", getter = node_offset_left_getter_function)]
    offset_left: (),
    #[webapi(accessor_property = "offsetWidth", receiver = web_api_interfaces::HTMLElement::is_instance, getter = node_offset_width_getter_function)]
    offset_width: (),
    #[webapi(accessor_property = "offsetHeight", receiver = web_api_interfaces::HTMLElement::is_instance, getter = node_offset_height_getter_function)]
    offset_height: (),
    #[webapi(accessor_property, getter = node_popover_getter_function, setter = node_popover_setter_function)]
    popover: (),
    #[webapi(accessor_property = "innerText", getter = node_inner_text_getter_function, setter = node_inner_text_setter_function)]
    inner_text: (),
    #[webapi(accessor_property = "outerText", getter = node_outer_text_getter_function, setter = node_outer_text_setter_function)]
    outer_text: (),
    #[webapi(accessor_property = "writingSuggestions", getter = node_writing_suggestions_getter_function, setter = node_writing_suggestions_setter_function)]
    writing_suggestions: (),
    #[webapi(accessor_property = "onabort", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onabort"))]
    onabort: (),
    #[webapi(accessor_property = "onbeforeinput", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onbeforeinput"))]
    onbeforeinput: (),
    #[webapi(accessor_property = "onbeforematch", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onbeforematch"))]
    onbeforematch: (),
    #[webapi(accessor_property = "onbeforetoggle", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onbeforetoggle"))]
    onbeforetoggle: (),
    #[webapi(accessor_property = "onblur", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onblur"))]
    onblur: (),
    #[webapi(accessor_property = "oncancel", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncancel"))]
    oncancel: (),
    #[webapi(accessor_property = "oncanplay", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncanplay"))]
    oncanplay: (),
    #[webapi(accessor_property = "oncanplaythrough", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncanplaythrough"))]
    oncanplaythrough: (),
    #[webapi(accessor_property = "onchange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onchange"))]
    onchange: (),
    #[webapi(accessor_property = "onclick", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onclick"))]
    onclick: (),
    #[webapi(accessor_property = "onclose", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onclose"))]
    onclose: (),
    #[webapi(accessor_property = "oncommand", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncommand"))]
    oncommand: (),
    #[webapi(accessor_property = "oncontentvisibilityautostatechange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncontentvisibilityautostatechange"))]
    oncontentvisibilityautostatechange: (),
    #[webapi(accessor_property = "oncontextlost", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncontextlost"))]
    oncontextlost: (),
    #[webapi(accessor_property = "oncontextmenu", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncontextmenu"))]
    oncontextmenu: (),
    #[webapi(accessor_property = "oncontextrestored", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncontextrestored"))]
    oncontextrestored: (),
    #[webapi(accessor_property = "oncuechange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncuechange"))]
    oncuechange: (),
    #[webapi(accessor_property = "ondblclick", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondblclick"))]
    ondblclick: (),
    #[webapi(accessor_property = "ondrag", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondrag"))]
    ondrag: (),
    #[webapi(accessor_property = "ondragend", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondragend"))]
    ondragend: (),
    #[webapi(accessor_property = "ondragenter", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondragenter"))]
    ondragenter: (),
    #[webapi(accessor_property = "ondragleave", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondragleave"))]
    ondragleave: (),
    #[webapi(accessor_property = "ondragover", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondragover"))]
    ondragover: (),
    #[webapi(accessor_property = "ondragstart", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondragstart"))]
    ondragstart: (),
    #[webapi(accessor_property = "ondrop", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondrop"))]
    ondrop: (),
    #[webapi(accessor_property = "ondurationchange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondurationchange"))]
    ondurationchange: (),
    #[webapi(accessor_property = "onemptied", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onemptied"))]
    onemptied: (),
    #[webapi(accessor_property = "onended", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onended"))]
    onended: (),
    #[webapi(accessor_property = "onerror", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onerror"))]
    onerror: (),
    #[webapi(accessor_property = "onfocus", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onfocus"))]
    onfocus: (),
    #[webapi(accessor_property = "onformdata", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onformdata"))]
    onformdata: (),
    #[webapi(accessor_property = "oninput", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oninput"))]
    oninput: (),
    #[webapi(accessor_property = "oninvalid", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oninvalid"))]
    oninvalid: (),
    #[webapi(accessor_property = "onkeydown", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onkeydown"))]
    onkeydown: (),
    #[webapi(accessor_property = "onkeypress", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onkeypress"))]
    onkeypress: (),
    #[webapi(accessor_property = "onkeyup", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onkeyup"))]
    onkeyup: (),
    #[webapi(accessor_property = "onload", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onload"))]
    onload: (),
    #[webapi(accessor_property = "onloadeddata", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onloadeddata"))]
    onloadeddata: (),
    #[webapi(accessor_property = "onloadedmetadata", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onloadedmetadata"))]
    onloadedmetadata: (),
    #[webapi(accessor_property = "onloadstart", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onloadstart"))]
    onloadstart: (),
    #[webapi(accessor_property = "onmousedown", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onmousedown"))]
    onmousedown: (),
    #[webapi(accessor_property = "onmouseenter", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onmouseenter"), receiver = crate::native_bridge::element::legacy_event_handler_receiver)]
    onmouseenter: (),
    #[webapi(accessor_property = "onmouseleave", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onmouseleave"), receiver = crate::native_bridge::element::legacy_event_handler_receiver)]
    onmouseleave: (),
    #[webapi(accessor_property = "onmousemove", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onmousemove"))]
    onmousemove: (),
    #[webapi(accessor_property = "onmouseout", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onmouseout"))]
    onmouseout: (),
    #[webapi(accessor_property = "onmouseover", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onmouseover"))]
    onmouseover: (),
    #[webapi(accessor_property = "onmouseup", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onmouseup"))]
    onmouseup: (),
    #[webapi(accessor_property = "onmousewheel", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onmousewheel"))]
    onmousewheel: (),
    #[webapi(accessor_property = "onpause", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpause"))]
    onpause: (),
    #[webapi(accessor_property = "onplay", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onplay"))]
    onplay: (),
    #[webapi(accessor_property = "onplaying", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onplaying"))]
    onplaying: (),
    #[webapi(accessor_property = "onprogress", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onprogress"))]
    onprogress: (),
    #[webapi(accessor_property = "onratechange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onratechange"))]
    onratechange: (),
    #[webapi(accessor_property = "onreset", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onreset"))]
    onreset: (),
    #[webapi(accessor_property = "onresize", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onresize"))]
    onresize: (),
    #[webapi(accessor_property = "onscroll", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onscroll"))]
    onscroll: (),
    #[webapi(accessor_property = "onscrollend", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onscrollend"))]
    onscrollend: (),
    #[webapi(accessor_property = "onsecuritypolicyviolation", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onsecuritypolicyviolation"))]
    onsecuritypolicyviolation: (),
    #[webapi(accessor_property = "onseeked", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onseeked"))]
    onseeked: (),
    #[webapi(accessor_property = "onseeking", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onseeking"))]
    onseeking: (),
    #[webapi(accessor_property = "onselect", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onselect"))]
    onselect: (),
    #[webapi(accessor_property = "onslotchange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onslotchange"))]
    onslotchange: (),
    #[webapi(accessor_property = "onstalled", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onstalled"))]
    onstalled: (),
    #[webapi(accessor_property = "onsubmit", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onsubmit"))]
    onsubmit: (),
    #[webapi(accessor_property = "onsuspend", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onsuspend"))]
    onsuspend: (),
    #[webapi(accessor_property = "ontimeupdate", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ontimeupdate"))]
    ontimeupdate: (),
    #[webapi(accessor_property = "ontoggle", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ontoggle"))]
    ontoggle: (),
    #[webapi(accessor_property = "onvolumechange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onvolumechange"))]
    onvolumechange: (),
    #[webapi(accessor_property = "onwaiting", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onwaiting"))]
    onwaiting: (),
    #[webapi(accessor_property = "onwebkitanimationend", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onwebkitanimationend"))]
    onwebkitanimationend: (),
    #[webapi(accessor_property = "onwebkitanimationiteration", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onwebkitanimationiteration"))]
    onwebkitanimationiteration: (),
    #[webapi(accessor_property = "onwebkitanimationstart", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onwebkitanimationstart"))]
    onwebkitanimationstart: (),
    #[webapi(accessor_property = "onwebkittransitionend", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onwebkittransitionend"))]
    onwebkittransitionend: (),
    #[webapi(accessor_property = "onwheel", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onwheel"))]
    onwheel: (),
    #[webapi(accessor_property = "onauxclick", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onauxclick"))]
    onauxclick: (),
    #[webapi(accessor_property = "ongotpointercapture", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ongotpointercapture"))]
    ongotpointercapture: (),
    #[webapi(accessor_property = "onlostpointercapture", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onlostpointercapture"))]
    onlostpointercapture: (),
    #[webapi(accessor_property = "onpointerdown", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointerdown"))]
    onpointerdown: (),
    #[webapi(accessor_property = "onpointermove", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointermove"))]
    onpointermove: (),
    #[webapi(accessor_property = "onpointerup", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointerup"))]
    onpointerup: (),
    #[webapi(accessor_property = "onpointercancel", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointercancel"))]
    onpointercancel: (),
    #[webapi(accessor_property = "onpointerover", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointerover"))]
    onpointerover: (),
    #[webapi(accessor_property = "onpointerout", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointerout"))]
    onpointerout: (),
    #[webapi(accessor_property = "onpointerenter", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointerenter"))]
    onpointerenter: (),
    #[webapi(accessor_property = "onpointerleave", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointerleave"))]
    onpointerleave: (),
    #[webapi(accessor_property = "onselectstart", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onselectstart"))]
    onselectstart: (),
    #[webapi(accessor_property = "onselectionchange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onselectionchange"))]
    onselectionchange: (),
    #[webapi(accessor_property = "onanimationcancel", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onanimationcancel"))]
    onanimationcancel: (),
    #[webapi(accessor_property = "onanimationend", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onanimationend"))]
    onanimationend: (),
    #[webapi(accessor_property = "onanimationiteration", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onanimationiteration"))]
    onanimationiteration: (),
    #[webapi(accessor_property = "onanimationstart", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onanimationstart"))]
    onanimationstart: (),
    #[webapi(accessor_property = "ontransitionrun", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ontransitionrun"))]
    ontransitionrun: (),
    #[webapi(accessor_property = "ontransitionstart", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ontransitionstart"))]
    ontransitionstart: (),
    #[webapi(accessor_property = "ontransitionend", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ontransitionend"))]
    ontransitionend: (),
    #[webapi(accessor_property = "ontransitioncancel", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ontransitioncancel"))]
    ontransitioncancel: (),
    #[webapi(accessor_property = "onbeforexrselect", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onbeforexrselect"))]
    onbeforexrselect: (),
    #[webapi(accessor_property = "oncopy", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncopy"))]
    oncopy: (),
    #[webapi(accessor_property = "oncut", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncut"))]
    oncut: (),
    #[webapi(accessor_property = "onpaste", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpaste"))]
    onpaste: (),
    #[webapi(accessor_property, getter = node_dataset_getter_function)]
    dataset: (),
    #[webapi(accessor_property, getter = node_nonce_getter_function, setter = node_nonce_setter_function)]
    nonce: (),
    #[webapi(accessor_property, getter = node_autofocus_getter_function, setter = node_autofocus_setter_function)]
    autofocus: (),
    #[webapi(accessor_property = "tabIndex", getter = node_tab_index_getter_function, setter = node_tab_index_setter_function)]
    tab_index: (),
    #[webapi(accessor_property, getter = node_style_getter_function, setter = node_style_setter_function)]
    style: (),
    #[webapi(accessor_property = "attributeStyleMap", getter = crate::context_bootstrap::attribute_style_map_getter)]
    attribute_style_map: (),
    #[webapi(method = "attachInternals", length = 0, callback = element_attach_internals_callback)]
    attach_internals: (),
    #[webapi(method, length = 0, callback = node_blur_callback)]
    blur: (),
    #[webapi(method, length = 0, callback = node_click_callback)]
    click: (),
    #[webapi(method, length = 0, callback = node_focus_callback)]
    focus: (),
    #[webapi(method, length = 0, callback = node_hide_popover_callback)]
    hide_popover: (),
    #[webapi(method, length = 0, callback = node_show_popover_callback)]
    show_popover: (),
    #[webapi(method, length = 0, callback = node_toggle_popover_callback)]
    toggle_popover: (),
    #[webapi(accessor_property, getter = node_autocorrect_getter_function, setter = node_autocorrect_setter_function)]
    autocorrect: (),
    #[webapi(accessor_property = "onscrollsnapchange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onscrollsnapchange"))]
    onscrollsnapchange: (),
    #[webapi(accessor_property = "onscrollsnapchanging", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onscrollsnapchanging"))]
    onscrollsnapchanging: (),
    #[webapi(accessor_property = "focusGroup", getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLElement.focusGroup"))]
    focus_group: (),
    #[webapi(accessor_property = "focusGroupStart", getter = node_focus_group_start_getter_function, setter = node_focus_group_start_setter_function)]
    focus_group_start: (),
    #[webapi(accessor_property = "onpointerrawupdate", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointerrawupdate"))]
    onpointerrawupdate: (),
}

/// 在原 DOM owner 归并 MathMLElement 的完整成员顺序，保留事件与属性回调及剩余占位语义。
#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MathMLElement, enumerable)]
pub(super) struct MathMLElementCompositePrototypeDeclaration {
    #[webapi(accessor_property = "onabort", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onabort"))]
    onabort: (),
    #[webapi(accessor_property, name = "onbeforeinput", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onbeforeinput"), enumerable)]
    member_0: (),
    #[webapi(accessor_property, name = "onbeforematch", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onbeforematch"), enumerable)]
    member_1: (),
    #[webapi(accessor_property = "onbeforetoggle", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onbeforetoggle"))]
    onbeforetoggle: (),
    #[webapi(accessor_property = "onblur", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onblur"))]
    onblur: (),
    #[webapi(accessor_property = "oncancel", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncancel"))]
    oncancel: (),
    #[webapi(accessor_property = "oncanplay", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncanplay"))]
    oncanplay: (),
    #[webapi(accessor_property = "oncanplaythrough", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncanplaythrough"))]
    oncanplaythrough: (),
    #[webapi(accessor_property = "onchange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onchange"))]
    onchange: (),
    #[webapi(accessor_property = "onclick", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onclick"))]
    onclick: (),
    #[webapi(accessor_property = "onclose", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onclose"))]
    onclose: (),
    #[webapi(accessor_property, name = "oncommand", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncommand"), enumerable)]
    member_2: (),
    #[webapi(accessor_property, name = "oncontentvisibilityautostatechange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncontentvisibilityautostatechange"), enumerable)]
    member_3: (),
    #[webapi(accessor_property, name = "oncontextlost", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncontextlost"), enumerable)]
    member_4: (),
    #[webapi(accessor_property = "oncontextmenu", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncontextmenu"))]
    oncontextmenu: (),
    #[webapi(accessor_property, name = "oncontextrestored", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncontextrestored"), enumerable)]
    member_5: (),
    #[webapi(accessor_property, name = "oncuechange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncuechange"), enumerable)]
    member_6: (),
    #[webapi(accessor_property = "ondblclick", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondblclick"))]
    ondblclick: (),
    #[webapi(accessor_property = "ondrag", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondrag"))]
    ondrag: (),
    #[webapi(accessor_property = "ondragend", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondragend"))]
    ondragend: (),
    #[webapi(accessor_property = "ondragenter", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondragenter"))]
    ondragenter: (),
    #[webapi(accessor_property = "ondragleave", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondragleave"))]
    ondragleave: (),
    #[webapi(accessor_property = "ondragover", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondragover"))]
    ondragover: (),
    #[webapi(accessor_property = "ondragstart", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondragstart"))]
    ondragstart: (),
    #[webapi(accessor_property = "ondrop", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondrop"))]
    ondrop: (),
    #[webapi(accessor_property = "ondurationchange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ondurationchange"))]
    ondurationchange: (),
    #[webapi(accessor_property = "onemptied", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onemptied"))]
    onemptied: (),
    #[webapi(accessor_property = "onended", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onended"))]
    onended: (),
    #[webapi(accessor_property = "onerror", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onerror"))]
    onerror: (),
    #[webapi(accessor_property = "onfocus", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onfocus"))]
    onfocus: (),
    #[webapi(accessor_property, name = "onformdata", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onformdata"), enumerable)]
    member_7: (),
    #[webapi(accessor_property = "oninput", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oninput"))]
    oninput: (),
    #[webapi(accessor_property = "oninvalid", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oninvalid"))]
    oninvalid: (),
    #[webapi(accessor_property = "onkeydown", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onkeydown"))]
    onkeydown: (),
    #[webapi(accessor_property = "onkeypress", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onkeypress"))]
    onkeypress: (),
    #[webapi(accessor_property = "onkeyup", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onkeyup"))]
    onkeyup: (),
    #[webapi(accessor_property = "onload", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onload"))]
    onload: (),
    #[webapi(accessor_property = "onloadeddata", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onloadeddata"))]
    onloadeddata: (),
    #[webapi(accessor_property = "onloadedmetadata", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onloadedmetadata"))]
    onloadedmetadata: (),
    #[webapi(accessor_property = "onloadstart", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onloadstart"))]
    onloadstart: (),
    #[webapi(accessor_property = "onmousedown", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onmousedown"))]
    onmousedown: (),
    #[webapi(accessor_property = "onmouseenter", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onmouseenter"), receiver = crate::native_bridge::element::legacy_event_handler_receiver)]
    onmouseenter: (),
    #[webapi(accessor_property = "onmouseleave", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onmouseleave"), receiver = crate::native_bridge::element::legacy_event_handler_receiver)]
    onmouseleave: (),
    #[webapi(accessor_property = "onmousemove", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onmousemove"))]
    onmousemove: (),
    #[webapi(accessor_property = "onmouseout", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onmouseout"))]
    onmouseout: (),
    #[webapi(accessor_property = "onmouseover", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onmouseover"))]
    onmouseover: (),
    #[webapi(accessor_property = "onmouseup", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onmouseup"))]
    onmouseup: (),
    #[webapi(accessor_property, name = "onmousewheel", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onmousewheel"), enumerable)]
    member_8: (),
    #[webapi(accessor_property = "onpause", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpause"))]
    onpause: (),
    #[webapi(accessor_property = "onplay", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onplay"))]
    onplay: (),
    #[webapi(accessor_property = "onplaying", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onplaying"))]
    onplaying: (),
    #[webapi(accessor_property = "onprogress", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onprogress"))]
    onprogress: (),
    #[webapi(accessor_property = "onratechange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onratechange"))]
    onratechange: (),
    #[webapi(accessor_property = "onreset", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onreset"))]
    onreset: (),
    #[webapi(accessor_property = "onresize", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onresize"))]
    onresize: (),
    #[webapi(accessor_property = "onscroll", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onscroll"))]
    onscroll: (),
    #[webapi(accessor_property = "onscrollend", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onscrollend"))]
    onscrollend: (),
    #[webapi(accessor_property, name = "onsecuritypolicyviolation", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onsecuritypolicyviolation"), enumerable)]
    member_9: (),
    #[webapi(accessor_property = "onseeked", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onseeked"))]
    onseeked: (),
    #[webapi(accessor_property = "onseeking", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onseeking"))]
    onseeking: (),
    #[webapi(accessor_property = "onselect", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onselect"))]
    onselect: (),
    #[webapi(accessor_property = "onslotchange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onslotchange"))]
    onslotchange: (),
    #[webapi(accessor_property = "onstalled", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onstalled"))]
    onstalled: (),
    #[webapi(accessor_property = "onsubmit", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onsubmit"))]
    onsubmit: (),
    #[webapi(accessor_property = "onsuspend", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onsuspend"))]
    onsuspend: (),
    #[webapi(accessor_property = "ontimeupdate", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ontimeupdate"))]
    ontimeupdate: (),
    #[webapi(accessor_property = "ontoggle", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ontoggle"))]
    ontoggle: (),
    #[webapi(accessor_property = "onvolumechange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onvolumechange"))]
    onvolumechange: (),
    #[webapi(accessor_property = "onwaiting", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onwaiting"))]
    onwaiting: (),
    #[webapi(accessor_property, name = "onwebkitanimationend", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onwebkitanimationend"), enumerable)]
    member_10: (),
    #[webapi(accessor_property, name = "onwebkitanimationiteration", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onwebkitanimationiteration"), enumerable)]
    member_11: (),
    #[webapi(accessor_property, name = "onwebkitanimationstart", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onwebkitanimationstart"), enumerable)]
    member_12: (),
    #[webapi(accessor_property, name = "onwebkittransitionend", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onwebkittransitionend"), enumerable)]
    member_13: (),
    #[webapi(accessor_property = "onwheel", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onwheel"))]
    onwheel: (),
    #[webapi(accessor_property = "onauxclick", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onauxclick"))]
    onauxclick: (),
    #[webapi(accessor_property = "ongotpointercapture", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ongotpointercapture"))]
    ongotpointercapture: (),
    #[webapi(accessor_property = "onlostpointercapture", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onlostpointercapture"))]
    onlostpointercapture: (),
    #[webapi(accessor_property = "onpointerdown", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointerdown"))]
    onpointerdown: (),
    #[webapi(accessor_property = "onpointermove", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointermove"))]
    onpointermove: (),
    #[webapi(accessor_property = "onpointerup", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointerup"))]
    onpointerup: (),
    #[webapi(accessor_property = "onpointercancel", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointercancel"))]
    onpointercancel: (),
    #[webapi(accessor_property = "onpointerover", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointerover"))]
    onpointerover: (),
    #[webapi(accessor_property = "onpointerout", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointerout"))]
    onpointerout: (),
    #[webapi(accessor_property = "onpointerenter", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointerenter"))]
    onpointerenter: (),
    #[webapi(accessor_property = "onpointerleave", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointerleave"))]
    onpointerleave: (),
    #[webapi(accessor_property, name = "onselectstart", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onselectstart"), enumerable)]
    member_14: (),
    #[webapi(accessor_property = "onselectionchange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onselectionchange"))]
    onselectionchange: (),
    #[webapi(accessor_property = "onanimationcancel", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onanimationcancel"))]
    onanimationcancel: (),
    #[webapi(accessor_property = "onanimationend", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onanimationend"))]
    onanimationend: (),
    #[webapi(accessor_property = "onanimationiteration", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onanimationiteration"))]
    onanimationiteration: (),
    #[webapi(accessor_property = "onanimationstart", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onanimationstart"))]
    onanimationstart: (),
    #[webapi(accessor_property = "ontransitionrun", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ontransitionrun"))]
    ontransitionrun: (),
    #[webapi(accessor_property = "ontransitionstart", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ontransitionstart"))]
    ontransitionstart: (),
    #[webapi(accessor_property = "ontransitionend", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ontransitionend"))]
    ontransitionend: (),
    #[webapi(accessor_property = "ontransitioncancel", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "ontransitioncancel"))]
    ontransitioncancel: (),
    #[webapi(accessor_property, name = "onbeforexrselect", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onbeforexrselect"), enumerable)]
    member_15: (),
    #[webapi(accessor_property = "oncopy", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncopy"))]
    oncopy: (),
    #[webapi(accessor_property = "oncut", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "oncut"))]
    oncut: (),
    #[webapi(accessor_property = "onpaste", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpaste"))]
    onpaste: (),
    #[webapi(accessor_property = "dataset", enumerable, getter = node_dataset_getter_function)]
    dataset: (),
    #[webapi(accessor_property = "nonce", enumerable, getter = node_nonce_getter_function, setter = node_nonce_setter_function)]
    nonce: (),
    #[webapi(accessor_property = "autofocus", enumerable, getter = node_autofocus_getter_function, setter = node_autofocus_setter_function)]
    autofocus: (),
    #[webapi(accessor_property = "tabIndex", enumerable, getter = node_tab_index_getter_function, setter = node_tab_index_setter_function)]
    tab_index: (),
    #[webapi(accessor_property, getter = node_style_getter_function, setter = node_style_setter_function)]
    style: (),
    #[webapi(accessor_property, name = "attributeStyleMap", getter = crate::context_bootstrap::attribute_style_map_getter, enumerable)]
    member_16: (),
    #[webapi(method, name = "blur", length = 0, callback = crate::context_bootstrap::remaining_surface::remaining_surface_method, data = crate::util::v8str(scope, "MathMLElement"), enumerable)]
    member_17: (),
    #[webapi(method, name = "focus", length = 0, callback = crate::context_bootstrap::remaining_surface::remaining_surface_method, data = crate::util::v8str(scope, "MathMLElement"), enumerable)]
    member_18: (),
    #[webapi(accessor_property, name = "onscrollsnapchange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onscrollsnapchange"), enumerable)]
    member_19: (),
    #[webapi(accessor_property, name = "onscrollsnapchanging", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onscrollsnapchanging"), enumerable)]
    member_20: (),
    #[webapi(accessor_property = "focusGroup", enumerable, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "MathMLElement.focusGroup"))]
    focus_group: (),
    #[webapi(accessor_property = "focusGroupStart", enumerable, getter = node_focus_group_start_getter_function, setter = node_focus_group_start_setter_function)]
    focus_group_start: (),
    #[webapi(accessor_property = "onpointerrawupdate", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onpointerrawupdate"))]
    onpointerrawupdate: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(name = "SVGElementGlobalAttributes", receiver = web_api_interfaces::SVGElement::is_instance)]
pub(super) struct SvgElementGlobalAttributesPrototypeDeclaration {
    #[webapi(accessor_property = "dataset", enumerable, getter = node_dataset_getter_function)]
    dataset: (),
    #[webapi(accessor_property = "nonce", enumerable, getter = node_nonce_getter_function, setter = node_nonce_setter_function)]
    nonce: (),
    #[webapi(accessor_property = "autofocus", enumerable, getter = node_autofocus_getter_function, setter = node_autofocus_setter_function)]
    autofocus: (),
    #[webapi(accessor_property = "tabIndex", enumerable, getter = node_tab_index_getter_function, setter = node_tab_index_setter_function)]
    tab_index: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(name = "SVGElementTrailingGlobalAttributes", receiver = web_api_interfaces::SVGElement::is_instance)]
pub(super) struct SvgElementTrailingGlobalAttributesPrototypeDeclaration {
    #[webapi(accessor_property = "focusGroup", enumerable, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "SVGElement.focusGroup"))]
    focus_group: (),
    #[webapi(accessor_property = "focusGroupStart", enumerable, getter = node_focus_group_start_getter_function, setter = node_focus_group_start_setter_function)]
    focus_group_start: (),
}

pub(super) fn install_html_align_template_binding<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
    interface: ElementReflectionInterface,
) {
    let getter = v8::FunctionTemplate::builder(html_align_getter_function)
        .length(0)
        .build(scope);
    getter.set_class_name(v8str(scope, "get align"));
    let setter_data = interface
        .to_v8_template_value(scope)
        .expect("Element reflection interface must convert to V8 template data");
    let setter = v8::FunctionTemplate::builder(html_align_setter_function)
        .data(setter_data)
        .length(1)
        .build(scope);
    setter.set_class_name(v8str(scope, "set align"));
    getter.remove_prototype();
    setter.remove_prototype();
    prototype.set_accessor_property(
        v8str(scope, "align").into(),
        Some(getter),
        Some(setter),
        v8::PropertyAttribute::NONE,
    );
}

pub(super) const HTML_ALIGN_REFLECTION_INTERFACES: &[ElementReflectionInterface] = &[
    ElementReflectionInterface::HtmlDivElement,
    ElementReflectionInterface::HtmlHeadingElement,
    ElementReflectionInterface::HtmlParagraphElement,
    ElementReflectionInterface::HtmlTableCaptionElement,
];

/// `compact` 由四个列表元素接口共用一份声明，因此接受其中任意一种元素。
fn is_compact_list_element<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>) -> bool {
    web_api_interfaces::HTMLUListElement::is_instance(scope, receiver)
        || web_api_interfaces::HTMLMenuElement::is_instance(scope, receiver)
        || web_api_interfaces::HTMLDListElement::is_instance(scope, receiver)
        || web_api_interfaces::HTMLDirectoryElement::is_instance(scope, receiver)
}

#[derive(WebApiFunctionTemplate)]
#[webapi(name = "Object", enumerable, receiver = is_compact_list_element)]
pub(super) struct HtmlCompactPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = html_compact_getter_function,
        setter = html_compact_setter_function
    )]
    compact: (),
}

pub(super) const HTML_COMPACT_REFLECTION_INTERFACES: &[&str] = &[
    "HTMLDirectoryElement",
    "HTMLDListElement",
    "HTMLMenuElement",
    "HTMLUListElement",
];

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLLIElement, enumerable)]
pub(super) struct HtmlLiElementValuePrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = li_value_getter_function,
        setter = li_value_setter_function
    )]
    value: (),
    #[webapi(
        accessor_property,
        getter = html_type_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::LiType
    )]
    r#type: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLUListElement, enumerable)]
pub(super) struct HtmlUListElementPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = html_type_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::UlType
    )]
    r#type: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLBodyElement, enumerable, receiver)]
pub(super) struct HtmlBodyElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = body_text_getter_function, setter = body_text_setter_function)]
    text: (),
    #[webapi(accessor_property, getter = body_link_getter_function, setter = body_link_setter_function)]
    link: (),
    #[webapi(accessor_property = "vLink", getter = body_v_link_getter_function, setter = body_v_link_setter_function)]
    v_link: (),
    #[webapi(accessor_property = "aLink", getter = body_a_link_getter_function, setter = body_a_link_setter_function)]
    a_link: (),
    #[webapi(accessor_property = "bgColor", getter = html_bg_color_getter_function, setter = null_to_empty_dom_string_reflection_setter_function, setter_data = NullToEmptyDomStringReflection::BodyBgColor)]
    bg_color: (),
    #[webapi(accessor_property, getter = body_background_getter_function, setter = body_background_setter_function)]
    background: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onblur"))]
    onblur: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onerror"))]
    onerror: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onfocus"))]
    onfocus: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onload"))]
    onload: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onresize"))]
    onresize: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onscroll"))]
    onscroll: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onafterprint"))]
    onafterprint: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onbeforeprint"))]
    onbeforeprint: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onbeforeunload"))]
    onbeforeunload: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onhashchange"))]
    onhashchange: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onlanguagechange"))]
    onlanguagechange: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onmessage"))]
    onmessage: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onmessageerror"))]
    onmessageerror: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onoffline"))]
    onoffline: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "ononline"))]
    ononline: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onpagehide"))]
    onpagehide: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onpageshow"))]
    onpageshow: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onpopstate"))]
    onpopstate: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onrejectionhandled"))]
    onrejectionhandled: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onstorage"))]
    onstorage: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onunhandledrejection"))]
    onunhandledrejection: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onunload"))]
    onunload: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "ongamepadconnected"))]
    ongamepadconnected: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "ongamepaddisconnected"))]
    ongamepaddisconnected: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLFrameSetElement, enumerable, receiver)]
pub(super) struct HtmlFrameSetElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = dom_string_reflection_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::FrameSetCols)]
    cols: (),
    #[webapi(accessor_property, getter = dom_string_reflection_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::FrameSetRows)]
    rows: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onblur"))]
    onblur: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onerror"))]
    onerror: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onfocus"))]
    onfocus: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onload"))]
    onload: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onresize"))]
    onresize: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onscroll"))]
    onscroll: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onafterprint"))]
    onafterprint: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onbeforeprint"))]
    onbeforeprint: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onbeforeunload"))]
    onbeforeunload: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onhashchange"))]
    onhashchange: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onlanguagechange"))]
    onlanguagechange: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onmessage"))]
    onmessage: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onmessageerror"))]
    onmessageerror: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onoffline"))]
    onoffline: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "ononline"))]
    ononline: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onpagehide"))]
    onpagehide: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onpageshow"))]
    onpageshow: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onpopstate"))]
    onpopstate: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onrejectionhandled"))]
    onrejectionhandled: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onstorage"))]
    onstorage: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onunhandledrejection"))]
    onunhandledrejection: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "onunload"))]
    onunload: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "ongamepadconnected"))]
    ongamepadconnected: (),
    #[webapi(accessor_property, getter = event_handlers::node_event_handler_getter_function, setter = event_handlers::node_event_handler_setter_function, data = crate::util::v8str(scope, "ongamepaddisconnected"))]
    ongamepaddisconnected: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLFontElement, enumerable)]
pub(super) struct HtmlFontElementLegacyPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = html_color_getter_function,
        setter = null_to_empty_dom_string_reflection_setter_function,
        setter_data = NullToEmptyDomStringReflection::FontColor
    )]
    color: (),
    #[webapi(
        accessor_property,
        getter = dom_string_reflection_getter_function,
        setter = dom_string_reflection_setter_function,
        data = DomStringReflection::FontFace
    )]
    face: (),
    #[webapi(
        accessor_property,
        getter = html_size_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::FontSize
    )]
    size: (),
}

/// `start`/`stop` 的占位实现：参数为作用域、回调参数和返回槽，合法接收者返回 undefined，否则抛 TypeError。
fn marquee_stub_method<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if html_element_getter_receiver(scope, args.this(), "HTMLMarqueeElement", "stub", "marquee").is_some() {
        rv.set_undefined();
    }
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLMarqueeElement, enumerable, receiver)]
pub(super) struct HtmlMarqueeElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLMarqueeElement.behavior"))]
    behavior: (),
    #[webapi(accessor_property, getter = html_bg_color_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::MarqueeBgColor)]
    bg_color: (),
    #[webapi(accessor_property, getter = html_reflection::getter, setter = html_reflection::setter, data = html_reflection::data(scope, "HTMLMarqueeElement.direction"))]
    direction: (),
    #[webapi(accessor_property, getter = html_height_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::MarqueeHeight)]
    height: (),
    #[webapi(accessor_property, getter = html_hspace_getter_function, setter = unsigned_long_reflection_setter_function, setter_data = UnsignedLongReflection::MarqueeHspace)]
    hspace: (),
    #[webapi(accessor_property = "loop", getter = marquee_loop_getter_function, setter = marquee_loop_setter_function)]
    loop_: (),
    #[webapi(accessor_property = "scrollAmount", getter = marquee_scroll_amount_getter_function, setter = marquee_scroll_amount_setter_function)]
    scroll_amount: (),
    #[webapi(accessor_property = "scrollDelay", getter = marquee_scroll_delay_getter_function, setter = marquee_scroll_delay_setter_function)]
    scroll_delay: (),
    #[webapi(
        accessor_property = "trueSpeed",
        getter = html_true_speed_getter_function,
        setter = html_true_speed_setter_function
    )]
    true_speed: (),
    #[webapi(accessor_property, getter = html_vspace_getter_function, setter = unsigned_long_reflection_setter_function, setter_data = UnsignedLongReflection::MarqueeVspace)]
    vspace: (),
    #[webapi(
        accessor_property,
        getter = html_width_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::MarqueeWidth
    )]
    width: (),
    #[webapi(
        method,
        length = 0,
        callback = marquee_stub_method
    )]
    start: (),
    #[webapi(
        method,
        length = 0,
        callback = marquee_stub_method
    )]
    stop: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLTableElement, enumerable, receiver)]
pub(super) struct HtmlTableElementCompositePrototypeDeclaration {
    #[webapi(
        accessor_property,
        enumerable,
        getter = table_caption_getter_function,
        setter = table_caption_setter_function
    )]
    caption: (),
    #[webapi(
        accessor_property = "tHead",
        enumerable,
        getter = table_t_head_getter_function,
        setter = table_t_head_setter_function
    )]
    t_head: (),
    #[webapi(
        accessor_property = "tFoot",
        enumerable,
        getter = table_t_foot_getter_function,
        setter = table_t_foot_setter_function
    )]
    t_foot: (),
    #[webapi(accessor_property = "tBodies", enumerable, getter = table_t_bodies_getter_function)]
    t_bodies: (),
    #[webapi(accessor_property, enumerable, getter = table_rows_getter_function)]
    rows: (),
    #[webapi(accessor_property, enumerable, getter = html_align_getter_function, setter = html_align_setter_function, data = ElementReflectionInterface::HtmlTableElement)]
    align: (),
    #[webapi(accessor_property, enumerable, getter = dom_string_reflection_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::TableBorder)]
    border: (),
    #[webapi(accessor_property, enumerable, getter = dom_string_reflection_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::TableFrame)]
    frame: (),
    #[webapi(accessor_property, enumerable, getter = dom_string_reflection_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::TableRules)]
    rules: (),
    #[webapi(accessor_property, enumerable, getter = dom_string_reflection_getter_function, setter = dom_string_reflection_setter_function, data = DomStringReflection::TableSummary)]
    summary: (),
    #[webapi(accessor_property, enumerable, getter = html_width_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::TableWidth)]
    width: (),
    #[webapi(accessor_property = "bgColor", enumerable, getter = html_bg_color_getter_function, setter = null_to_empty_dom_string_reflection_setter_function, setter_data = NullToEmptyDomStringReflection::TableBgColor)]
    bg_color: (),
    #[webapi(accessor_property = "cellPadding", enumerable, getter = dom_string_reflection_getter_function, setter = null_to_empty_dom_string_reflection_setter_function, data = DomStringReflection::TableCellPadding, setter_data = NullToEmptyDomStringReflection::TableCellPadding)]
    cell_padding: (),
    #[webapi(accessor_property = "cellSpacing", enumerable, getter = dom_string_reflection_getter_function, setter = null_to_empty_dom_string_reflection_setter_function, data = DomStringReflection::TableCellSpacing, setter_data = NullToEmptyDomStringReflection::TableCellSpacing)]
    cell_spacing: (),
    #[webapi(method = "createCaption", enumerable, callback = table_create_caption_callback)]
    create_caption: (),
    #[webapi(method = "createTBody", enumerable, callback = table_create_t_body_callback)]
    create_t_body: (),
    #[webapi(method = "createTFoot", enumerable, callback = table_create_t_foot_callback)]
    create_t_foot: (),
    #[webapi(method = "createTHead", enumerable, callback = table_create_t_head_callback)]
    create_t_head: (),
    #[webapi(method = "deleteCaption", enumerable, callback = table_delete_caption_callback)]
    delete_caption: (),
    #[webapi(method = "deleteRow", enumerable, length = 1, callback = table_delete_row_callback)]
    delete_row: (),
    #[webapi(method = "deleteTFoot", enumerable, callback = table_delete_t_foot_callback)]
    delete_t_foot: (),
    #[webapi(method = "deleteTHead", enumerable, callback = table_delete_t_head_callback)]
    delete_t_head: (),
    #[webapi(method = "insertRow", enumerable, length = 0, callback = table_insert_row_callback)]
    insert_row: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLHRElement, enumerable, receiver)]
pub(super) struct HtmlHrElementCompositePrototypeDeclaration {
    #[webapi(accessor_property = "align", getter = html_align_getter_function, setter = html_align_setter_function, setter_data = ElementReflectionInterface::HtmlHrElement)]
    align: (),
    #[webapi(accessor_property, getter = html_color_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::HrColor)]
    color: (),
    #[webapi(accessor_property = "noShade", getter = html_no_shade_getter_function, setter = html_no_shade_setter_function)]
    no_shade: (),
    #[webapi(accessor_property, getter = html_size_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::HrSize)]
    size: (),
    #[webapi(accessor_property, getter = html_width_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::HrWidth)]
    width: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLOListElement, enumerable, receiver)]
pub(super) struct HtmlOListElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = ol_reversed_getter_function, setter = ol_reversed_setter_function)]
    reversed: (),
    #[webapi(accessor_property, getter = ol_start_getter_function, setter = ol_start_setter_function)]
    start: (),
    #[webapi(accessor_property, getter = ol_type_getter_function, setter = ol_type_setter_function)]
    r#type: (),
    #[webapi(accessor_property, getter = html_compact_getter_function, setter = html_compact_setter_function)]
    compact: (),
}
