use super::*;

#[derive(WebApiFunctionTemplate)]
#[webapi(name = "Object")]
struct HtmlSelectElementIndexedPropertiesDeclaration {
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoValues, symbol = "iterator")]
    iterator: (),
}

/// 参数为当前作用域与 select 模板；返回无值，不抛异常；仅补齐原生 indexed collection 的迭代器。
pub(crate) fn install_html_select_element_prototype_bindings(scope: &mut v8::PinScope<'_, '_, ()>, template: v8::Local<'_, v8::FunctionTemplate>) {
    HtmlSelectElementIndexedPropertiesDeclaration::initialize_prototype_template(scope, template.prototype_template(scope));
}

/// 参数为当前作用域与 input 模板；返回无值，不抛异常；沿用已有索引属性绑定入口。
pub(crate) fn install_html_input_element_prototype_bindings(scope: &mut v8::PinScope<'_, '_, ()>, template: v8::Local<'_, v8::FunctionTemplate>) {
    HtmlSelectElementIndexedPropertiesDeclaration::initialize_prototype_template(scope, template.prototype_template(scope));
}

pub(in crate::native_bridge) const BODY_LEGACY_PROTOTYPE_ACCESSORS: &[&str] = &["onload", "onmessageerror", "text", "link", "vLink", "aLink", "background"];

/// 参数为运行时、节点句柄与 CSS 属性名；返回当前计算值，不抛异常；复用现有读取路径保留样式同步行为。
pub(crate) fn computed_style_property_for_handle(runtime: &JsContextHost, handle: DomHandle, property: &str) -> String {
    styles::ComputedStyleRead::new(runtime, handle).property(property)
}


#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Element, enumerable, receiver)]
pub(super) struct ElementCompositePrototypeDeclaration {
    #[webapi(accessor_property = "namespaceURI", getter = crate::native_bridge::element::element_namespace_uri_getter_function)]
    namespace_uri: (),
    #[webapi(accessor_property, getter = crate::native_bridge::element::element_prefix_getter_function)]
    prefix: (),
    #[webapi(accessor_property = "localName", getter = crate::native_bridge::element::element_local_name_getter_function)]
    local_name: (),
    #[webapi(accessor_property = "tagName", getter = crate::native_bridge::element::element_tag_name_getter_function)]
    tag_name: (),
    #[webapi(accessor_property, getter = crate::native_bridge::element::element_id_getter_function, setter = crate::native_bridge::element::element_id_setter_function)]
    id: (),
    #[webapi(accessor_property = "className", getter = crate::native_bridge::element::element_class_name_getter_function, setter = crate::native_bridge::element::element_class_name_setter_function)]
    class_name: (),
    #[webapi(accessor_property = "classList", getter = crate::native_bridge::element::element_class_list_getter_function, setter = crate::native_bridge::element::element_class_list_setter_function)]
    class_list: (),
    #[webapi(accessor_property, getter = crate::native_bridge::element::node_slot_getter_function, setter = crate::native_bridge::element::node_slot_setter_function)]
    slot: (),
    #[webapi(accessor_property, getter = crate::native_bridge::element::element_attributes_getter_function)]
    attributes: (),
    #[webapi(accessor_property = "shadowRoot", getter = crate::native_bridge::element::element_shadow_root_getter_function)]
    shadow_root: (),
    #[webapi(accessor_property, getter = crate::native_bridge::element::element_part_getter_function, setter = crate::native_bridge::element::element_part_setter_function)]
    part: (),
    #[webapi(accessor_property = "assignedSlot", getter = crate::native_bridge::element::slot_assigned_slot_getter_function)]
    assigned_slot: (),
    #[webapi(accessor_property = "innerHTML", getter = crate::native_bridge::element::node_inner_html_getter_function, setter = crate::native_bridge::element::node_inner_html_setter_function)]
    inner_html: (),
    #[webapi(accessor_property = "outerHTML", getter = crate::native_bridge::element::node_outer_html_getter_function, setter = crate::native_bridge::element::node_outer_html_setter_function)]
    outer_html: (),
    #[webapi(accessor_property = "scrollTop", getter = crate::native_bridge::element::node_scroll_top_getter_function, setter = crate::native_bridge::element::node_scroll_top_setter_function)]
    scroll_top: (),
    #[webapi(accessor_property = "scrollLeft", getter = crate::native_bridge::element::node_scroll_left_getter_function, setter = crate::native_bridge::element::node_scroll_left_setter_function)]
    scroll_left: (),
    #[webapi(accessor_property = "scrollWidth", getter = crate::native_bridge::element::node_scroll_width_getter_function)]
    scroll_width: (),
    #[webapi(accessor_property = "scrollHeight", getter = crate::native_bridge::element::node_scroll_height_getter_function)]
    scroll_height: (),
    #[webapi(accessor_property = "clientTop", getter = crate::native_bridge::element::node_client_top_getter_function)]
    client_top: (),
    #[webapi(accessor_property = "clientLeft", getter = crate::native_bridge::element::node_client_left_getter_function)]
    client_left: (),
    #[webapi(accessor_property = "clientWidth", getter = crate::native_bridge::element::node_client_width_getter_function)]
    client_width: (),
    #[webapi(accessor_property = "clientHeight", getter = crate::native_bridge::element::node_client_height_getter_function)]
    client_height: (),
    #[webapi(accessor_property = "onbeforecopy", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onbeforecopy"))]
    onbeforecopy: (),
    #[webapi(accessor_property = "onbeforecut", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onbeforecut"))]
    onbeforecut: (),
    #[webapi(accessor_property = "onbeforepaste", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onbeforepaste"))]
    onbeforepaste: (),
    #[webapi(accessor_property = "onsearch", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onsearch"))]
    onsearch: (),
    #[webapi(accessor_property = "elementTiming", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = v8str(scope, "Element"))]
    element_timing: (),
    #[webapi(accessor_property = "customElementRegistry", getter = crate::native_bridge::element::element_custom_element_registry_getter_function)]
    custom_element_registry: (),
    #[webapi(accessor_property = "onfullscreenchange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onfullscreenchange"))]
    onfullscreenchange: (),
    #[webapi(accessor_property = "onfullscreenerror", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onfullscreenerror"))]
    onfullscreenerror: (),
    #[webapi(accessor_property = "onwebkitfullscreenchange", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onwebkitfullscreenchange"))]
    onwebkitfullscreenchange: (),
    #[webapi(accessor_property = "onwebkitfullscreenerror", getter = crate::native_bridge::element::event_handlers::node_event_handler_getter_function, setter = crate::native_bridge::element::event_handlers::node_event_handler_setter_function, data = v8str(scope, "onwebkitfullscreenerror"))]
    onwebkitfullscreenerror: (),
    #[webapi(accessor_property = "activeViewTransition", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "Element"))]
    active_view_transition: (),
    #[webapi(accessor_property, getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "role"))]
    role: (),
    #[webapi(accessor_property = "ariaAtomic", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-atomic"))]
    aria_atomic: (),
    #[webapi(accessor_property = "ariaAutoComplete", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-autocomplete"))]
    aria_auto_complete: (),
    #[webapi(accessor_property = "ariaBusy", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-busy"))]
    aria_busy: (),
    #[webapi(accessor_property = "ariaBrailleLabel", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-braillelabel"))]
    aria_braille_label: (),
    #[webapi(accessor_property = "ariaBrailleRoleDescription", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-brailleroledescription"))]
    aria_braille_role_description: (),
    #[webapi(accessor_property = "ariaChecked", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-checked"))]
    aria_checked: (),
    #[webapi(accessor_property = "ariaColCount", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-colcount"))]
    aria_col_count: (),
    #[webapi(accessor_property = "ariaColIndex", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-colindex"))]
    aria_col_index: (),
    #[webapi(accessor_property = "ariaColSpan", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-colspan"))]
    aria_col_span: (),
    #[webapi(accessor_property = "ariaCurrent", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-current"))]
    aria_current: (),
    #[webapi(accessor_property = "ariaDescription", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-description"))]
    aria_description: (),
    #[webapi(accessor_property = "ariaDisabled", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-disabled"))]
    aria_disabled: (),
    #[webapi(accessor_property = "ariaExpanded", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-expanded"))]
    aria_expanded: (),
    #[webapi(accessor_property = "ariaHasPopup", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-haspopup"))]
    aria_has_popup: (),
    #[webapi(accessor_property = "ariaHidden", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-hidden"))]
    aria_hidden: (),
    #[webapi(accessor_property = "ariaInvalid", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-invalid"))]
    aria_invalid: (),
    #[webapi(accessor_property = "ariaKeyShortcuts", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-keyshortcuts"))]
    aria_key_shortcuts: (),
    #[webapi(accessor_property = "ariaLabel", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-label"))]
    aria_label: (),
    #[webapi(accessor_property = "ariaLevel", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-level"))]
    aria_level: (),
    #[webapi(accessor_property = "ariaLive", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-live"))]
    aria_live: (),
    #[webapi(accessor_property = "ariaModal", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-modal"))]
    aria_modal: (),
    #[webapi(accessor_property = "ariaMultiLine", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-multiline"))]
    aria_multi_line: (),
    #[webapi(accessor_property = "ariaMultiSelectable", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-multiselectable"))]
    aria_multi_selectable: (),
    #[webapi(accessor_property = "ariaOrientation", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-orientation"))]
    aria_orientation: (),
    #[webapi(accessor_property = "ariaPlaceholder", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-placeholder"))]
    aria_placeholder: (),
    #[webapi(accessor_property = "ariaPosInSet", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-posinset"))]
    aria_pos_in_set: (),
    #[webapi(accessor_property = "ariaPressed", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-pressed"))]
    aria_pressed: (),
    #[webapi(accessor_property = "ariaReadOnly", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-readonly"))]
    aria_read_only: (),
    #[webapi(accessor_property = "ariaRelevant", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-relevant"))]
    aria_relevant: (),
    #[webapi(accessor_property = "ariaRequired", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-required"))]
    aria_required: (),
    #[webapi(accessor_property = "ariaRoleDescription", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-roledescription"))]
    aria_role_description: (),
    #[webapi(accessor_property = "ariaRowCount", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-rowcount"))]
    aria_row_count: (),
    #[webapi(accessor_property = "ariaRowIndex", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-rowindex"))]
    aria_row_index: (),
    #[webapi(accessor_property = "ariaRowSpan", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-rowspan"))]
    aria_row_span: (),
    #[webapi(accessor_property = "ariaSelected", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-selected"))]
    aria_selected: (),
    #[webapi(accessor_property = "ariaSetSize", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-setsize"))]
    aria_set_size: (),
    #[webapi(accessor_property = "ariaSort", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-sort"))]
    aria_sort: (),
    #[webapi(accessor_property = "ariaValueMax", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-valuemax"))]
    aria_value_max: (),
    #[webapi(accessor_property = "ariaValueMin", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-valuemin"))]
    aria_value_min: (),
    #[webapi(accessor_property = "ariaValueNow", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-valuenow"))]
    aria_value_now: (),
    #[webapi(accessor_property = "ariaValueText", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-valuetext"))]
    aria_value_text: (),
    #[webapi(accessor_property = "children", getter = crate::native_bridge::node::parent_node_children_getter_function)]
    children: (),
    #[webapi(accessor_property = "firstElementChild", getter = crate::native_bridge::node::parent_node_first_element_child_getter_function)]
    first_element_child: (),
    #[webapi(accessor_property = "lastElementChild", getter = crate::native_bridge::node::parent_node_last_element_child_getter_function)]
    last_element_child: (),
    #[webapi(accessor_property = "childElementCount", getter = crate::native_bridge::node::parent_node_child_element_count_getter_function)]
    child_element_count: (),
    #[webapi(accessor_property = "previousElementSibling", getter = crate::native_bridge::node::non_document_type_child_node_previous_element_sibling_getter_function)]
    previous_element_sibling: (),
    #[webapi(accessor_property = "nextElementSibling", getter = crate::native_bridge::node::non_document_type_child_node_next_element_sibling_getter_function)]
    next_element_sibling: (),
    #[webapi(method = "after", length = 0, callback = crate::native_bridge::node::node_after_callback)]
    after: (),
    #[webapi(method, length = 1, callback = crate::context_bootstrap::element_animate_callback)]
    animate: (),
    #[webapi(method = "append", length = 0, callback = crate::native_bridge::node::node_append_callback)]
    append: (),
    #[webapi(method = "attachShadow", length = 1, callback = crate::native_bridge::element::element_attach_shadow_callback)]
    attach_shadow: (),
    #[webapi(method = "before", length = 0, callback = crate::native_bridge::node::node_before_callback)]
    before: (),
    #[webapi(method = "checkVisibility", length = 0, callback = crate::native_bridge::element::node_check_visibility_callback)]
    check_visibility: (),
    #[webapi(method, length = 1, callback = crate::native_bridge::element::node_closest_callback)]
    closest: (),
    #[webapi(method = "computedStyleMap", length = 0, callback = crate::context_bootstrap::element_computed_style_map_callback)]
    computed_style_map: (),
    #[webapi(method = "getAnimations", length = 0, callback = crate::context_bootstrap::element_get_animations_callback)]
    get_animations: (),
    #[webapi(method, length = 1, callback = crate::native_bridge::element::node_get_attribute_callback)]
    get_attribute: (),
    #[webapi(method = "getAttributeNS", length = 2, callback = crate::native_bridge::element::node_get_attribute_ns_callback)]
    get_attribute_ns: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::element::node_get_attribute_names_callback)]
    get_attribute_names: (),
    #[webapi(method, length = 1, callback = crate::native_bridge::element::node_get_attribute_node_callback)]
    get_attribute_node: (),
    #[webapi(method = "getAttributeNodeNS", length = 2, callback = crate::native_bridge::element::node_get_attribute_node_ns_callback)]
    get_attribute_node_ns: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::element::node_get_bounding_client_rect_callback)]
    get_bounding_client_rect: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::element::node_get_client_rects_callback)]
    get_client_rects: (),
    #[webapi(method, length = 1, callback = crate::native_bridge::element::node_get_elements_by_class_name_callback)]
    get_elements_by_class_name: (),
    #[webapi(method, length = 1, callback = crate::native_bridge::element::node_get_elements_by_tag_name_callback)]
    get_elements_by_tag_name: (),
    #[webapi(method = "getElementsByTagNameNS", length = 2, callback = crate::native_bridge::element::node_get_elements_by_tag_name_ns_callback)]
    get_elements_by_tag_name_ns: (),
    #[webapi(method = "getHTML", callback = crate::native_bridge::element::node_get_html_callback)]
    get_html: (),
    #[webapi(method, length = 1, callback = crate::native_bridge::element::node_has_attribute_callback)]
    has_attribute: (),
    #[webapi(method = "hasAttributeNS", length = 2, callback = crate::native_bridge::element::node_has_attribute_ns_callback)]
    has_attribute_ns: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::element::node_has_attributes_callback)]
    has_attributes: (),
    #[webapi(method = "hasPointerCapture", length = 1, receiver = web_api_interfaces::Element::is_instance, callback = crate::native_bridge::element::node_has_pointer_capture_callback)]
    has_pointer_capture: (),
    #[webapi(method, length = 2, callback = crate::native_bridge::element::node_insert_adjacent_element_callback)]
    insert_adjacent_element: (),
    #[webapi(method = "insertAdjacentHTML", length = 2, callback = crate::native_bridge::element::node_insert_adjacent_html_callback)]
    insert_adjacent_html: (),
    #[webapi(method, length = 2, callback = crate::native_bridge::element::node_insert_adjacent_text_callback)]
    insert_adjacent_text: (),
    #[webapi(method, length = 1, callback = crate::native_bridge::element::node_matches_callback)]
    matches: (),
    #[webapi(method = "moveBefore", length = 2, callback = crate::native_bridge::node::node_move_before_callback)]
    move_before: (),
    #[webapi(method = "prepend", length = 0, callback = crate::native_bridge::node::node_prepend_callback)]
    prepend: (),
    #[webapi(method = "querySelector", length = 1, callback = crate::native_bridge::element::node_query_selector_callback)]
    query_selector: (),
    #[webapi(method = "querySelectorAll", length = 1, callback = crate::native_bridge::element::node_query_selector_all_callback)]
    query_selector_all: (),
    #[webapi(method = "releasePointerCapture", length = 1, receiver = web_api_interfaces::Element::is_instance, callback = crate::native_bridge::element::node_release_pointer_capture_callback)]
    release_pointer_capture: (),
    #[webapi(method = "remove", length = 0, callback = crate::native_bridge::node::node_remove_callback)]
    remove: (),
    #[webapi(method, length = 1, callback = crate::native_bridge::element::node_remove_attribute_callback)]
    remove_attribute: (),
    #[webapi(method = "removeAttributeNS", length = 2, callback = crate::native_bridge::element::node_remove_attribute_ns_callback)]
    remove_attribute_ns: (),
    #[webapi(method, length = 1, callback = crate::native_bridge::element::node_remove_attribute_node_callback)]
    remove_attribute_node: (),
    #[webapi(method = "replaceChildren", length = 0, callback = crate::native_bridge::node::node_replace_children_callback)]
    replace_children: (),
    #[webapi(method = "replaceWith", length = 0, callback = crate::native_bridge::node::node_replace_with_callback)]
    replace_with: (),
    #[webapi(method = "requestFullscreen", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "Element"))]
    request_fullscreen: (),
    #[webapi(method = "requestPointerLock", length = 0, returns_promise, callback = crate::native_bridge::pointer_lock::element_request_pointer_lock_callback)]
    request_pointer_lock: (),
    #[webapi(method, returns_promise, callback = crate::native_bridge::element::node_scroll_to_callback)]
    scroll: (),
    #[webapi(method = "scrollBy", returns_promise, callback = crate::native_bridge::element::node_scroll_by_callback)]
    scroll_by: (),
    #[webapi(method = "scrollIntoView", returns_promise, callback = crate::native_bridge::element::node_scroll_into_view_callback)]
    scroll_into_view: (),
    #[webapi(method, length = 0, callback = crate::native_bridge::element::node_scroll_into_view_if_needed_callback)]
    scroll_into_view_if_needed: (),
    #[webapi(method = "scrollTo", returns_promise, callback = crate::native_bridge::element::node_scroll_to_callback)]
    scroll_to: (),
    #[webapi(method, length = 2, callback = crate::native_bridge::element::node_set_attribute_callback)]
    set_attribute: (),
    #[webapi(method = "setAttributeNS", length = 3, callback = crate::native_bridge::element::node_set_attribute_ns_callback)]
    set_attribute_ns: (),
    #[webapi(method, length = 1, callback = crate::native_bridge::element::node_set_attribute_node_callback)]
    set_attribute_node: (),
    #[webapi(method = "setAttributeNodeNS", length = 1, callback = crate::native_bridge::element::node_set_attribute_node_callback)]
    set_attribute_node_ns: (),
    #[webapi(method = "setHTMLUnsafe", length = 1, callback = crate::native_bridge::element::node_set_html_unsafe_callback)]
    set_html_unsafe: (),
    #[webapi(method = "setPointerCapture", length = 1, receiver = web_api_interfaces::Element::is_instance, callback = crate::native_bridge::element::node_set_pointer_capture_callback)]
    set_pointer_capture: (),
    #[webapi(method = "startViewTransition", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "Element"))]
    start_view_transition: (),
    #[webapi(method, length = 1, callback = crate::native_bridge::element::node_toggle_attribute_callback)]
    toggle_attribute: (),
    #[webapi(method = "webkitMatchesSelector", length = 1, callback = crate::native_bridge::element::node_matches_callback)]
    webkit_matches_selector: (),
    #[webapi(method = "webkitRequestFullScreen", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "Element"))]
    webkit_request_full_screen: (),
    #[webapi(method = "webkitRequestFullscreen", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "Element"))]
    webkit_request_fullscreen: (),
    #[webapi(accessor_property = "currentCSSZoom", getter = crate::native_bridge::element::node_current_css_zoom_getter_function)]
    current_css_zoom: (),
    #[webapi(accessor_property = "ariaColIndexText", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-colindextext"))]
    aria_col_index_text: (),
    #[webapi(accessor_property = "ariaRowIndexText", getter = crate::native_bridge::element::aria_attribute_getter_callback, setter = crate::native_bridge::element::aria_string_attribute_setter_callback, data = v8str(scope, "aria-rowindextext"))]
    aria_row_index_text: (),
    #[webapi(accessor_property = "ariaActionsElements", getter = crate::native_bridge::element::aria_element_reference_attribute_getter_callback, setter = crate::native_bridge::element::aria_element_reference_attribute_setter_callback, data = v8str(scope, "aria-actions"))]
    aria_actions_elements: (),
    #[webapi(accessor_property = "ariaActiveDescendantElement", getter = crate::native_bridge::element::aria_element_reference_attribute_getter_callback, setter = crate::native_bridge::element::aria_element_reference_attribute_setter_callback, data = v8str(scope, "aria-activedescendant"))]
    aria_active_descendant_element: (),
    #[webapi(accessor_property = "ariaControlsElements", getter = crate::native_bridge::element::aria_element_reference_attribute_getter_callback, setter = crate::native_bridge::element::aria_element_reference_attribute_setter_callback, data = v8str(scope, "aria-controls"))]
    aria_controls_elements: (),
    #[webapi(accessor_property = "ariaDescribedByElements", getter = crate::native_bridge::element::aria_element_reference_attribute_getter_callback, setter = crate::native_bridge::element::aria_element_reference_attribute_setter_callback, data = v8str(scope, "aria-describedby"))]
    aria_described_by_elements: (),
    #[webapi(accessor_property = "ariaDetailsElements", getter = crate::native_bridge::element::aria_element_reference_attribute_getter_callback, setter = crate::native_bridge::element::aria_element_reference_attribute_setter_callback, data = v8str(scope, "aria-details"))]
    aria_details_elements: (),
    #[webapi(accessor_property = "ariaErrorMessageElements", getter = crate::native_bridge::element::aria_element_reference_attribute_getter_callback, setter = crate::native_bridge::element::aria_element_reference_attribute_setter_callback, data = v8str(scope, "aria-errormessage"))]
    aria_error_message_elements: (),
    #[webapi(accessor_property = "ariaFlowToElements", getter = crate::native_bridge::element::aria_element_reference_attribute_getter_callback, setter = crate::native_bridge::element::aria_element_reference_attribute_setter_callback, data = v8str(scope, "aria-flowto"))]
    aria_flow_to_elements: (),
    #[webapi(accessor_property = "ariaLabelledByElements", getter = crate::native_bridge::element::aria_element_reference_attribute_getter_callback, setter = crate::native_bridge::element::aria_element_reference_attribute_setter_callback, data = v8str(scope, "aria-labelledby"))]
    aria_labelled_by_elements: (),
    #[webapi(method = "ariaNotify", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "Element"))]
    aria_notify: (),
    #[webapi(method = "pseudo", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "Element"))]
    pseudo: (),
    #[webapi(method = "setHTML", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "Element"))]
    set_h_t_m_l: (),
}
