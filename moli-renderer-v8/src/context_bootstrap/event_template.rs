use super::events::{event_value_attribute_getter, mouse_event_coordinate_getter, mouse_event_movement_getter};
use super::{
    event_legacy::{
        composition_event_init_callback, custom_event_init_callback, event_init_event_callback,
        keyboard_event_get_modifier_state_callback, keyboard_event_init_callback,
        mouse_event_init_callback, storage_event_init_callback, text_event_init_callback,
        ui_event_init_callback,
    },
    events::{
        close_event_code_getter_function, close_event_reason_getter_function,
        close_event_was_clean_getter_function, event_bubbles_getter_function,
        event_cancel_bubble_getter_function, event_cancel_bubble_setter_function,
        event_cancelable_getter_function, event_composed_getter_function,
        event_composed_path_callback, event_current_target_getter_function,
        event_default_prevented_getter_function, event_event_phase_getter_function,
        event_prevent_default_callback, event_return_value_getter_function,
        event_return_value_setter_function, event_src_element_getter_function,
        event_stop_immediate_propagation_callback, event_stop_propagation_callback,
        event_target_getter_function, event_time_stamp_getter_function, event_type_getter_function,
        focus_event_related_target_getter_function, form_data_event_form_data_getter_function,
        message_event_init_callback, mouse_event_related_target_getter_function,
        pointer_event_get_predicted_events_callback, submit_event_submitter_getter_function,
        track_event_track_getter_function, ui_event_pseudo_target_getter_function,
    },
    specs::ConstructorSpec,
};
#[cfg(any(test, feature = "test-support"))]
use super::events::{submit_event_agent_invoked_getter_function, submit_event_respond_with_callback};
use crate::web_api_interfaces;
use crate::window_host;
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiFunctionTemplateDeclaration};

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Event, enumerable, receiver)]
struct EventBaseTemplateMethodsDeclaration {
    #[webapi(accessor_property = "type", getter = event_type_getter_function)]
    event_type: (),

    #[webapi(accessor_property = "target", getter = event_target_getter_function)]
    target: (),

    #[webapi(
        accessor_property = "currentTarget",
        getter = event_current_target_getter_function
    )]
    current_target: (),

    #[webapi(
        accessor_property = "eventPhase",
        getter = event_event_phase_getter_function
    )]
    event_phase: (),

    #[webapi(accessor_property = "bubbles", getter = event_bubbles_getter_function)]
    bubbles: (),

    #[webapi(
        accessor_property = "cancelable",
        getter = event_cancelable_getter_function
    )]
    cancelable: (),

    #[webapi(
        accessor_property = "defaultPrevented",
        getter = event_default_prevented_getter_function
    )]
    default_prevented: (),

    #[webapi(accessor_property = "composed", getter = event_composed_getter_function)]
    composed: (),

    #[webapi(accessor_property = "timeStamp", getter = event_time_stamp_getter_function)]
    time_stamp: (),

    #[webapi(
        accessor_property = "srcElement",
        getter = event_src_element_getter_function
    )]
    src_element: (),

    #[webapi(
        accessor_property = "returnValue",
        getter = event_return_value_getter_function,
        setter = event_return_value_setter_function
    )]
    return_value: (),

    #[webapi(
        accessor_property = "cancelBubble",
        getter = event_cancel_bubble_getter_function,
        setter = event_cancel_bubble_setter_function
    )]
    cancel_bubble: (),

    #[webapi(constant = "NONE", value = 0u32)]
    none: (),

    #[webapi(constant = "CAPTURING_PHASE", value = 1u32)]
    capturing_phase: (),

    #[webapi(constant = "AT_TARGET", value = 2u32)]
    at_target: (),

    #[webapi(constant = "BUBBLING_PHASE", value = 3u32)]
    bubbling_phase: (),

    #[webapi(method = "composedPath", length = 0, callback = event_composed_path_callback)]
    composed_path: (),

    #[webapi(method = "initEvent", length = 1, callback = event_init_event_callback)]
    init_event: (),

    #[webapi(method = "preventDefault", length = 0, callback = event_prevent_default_callback)]
    prevent_default: (),

    #[webapi(
        method = "stopImmediatePropagation",
        length = 0,
        callback = event_stop_immediate_propagation_callback
    )]
    stop_immediate_propagation: (),

    #[webapi(method = "stopPropagation", length = 0, callback = event_stop_propagation_callback)]
    stop_propagation: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CloseEvent, enumerable, receiver)]
struct CloseEventTemplateAccessorsDeclaration {
    #[webapi(accessor_property = "wasClean", getter = close_event_was_clean_getter_function)]
    was_clean: (),

    #[webapi(accessor_property, getter = close_event_code_getter_function)]
    code: (),

    #[webapi(accessor_property, getter = close_event_reason_getter_function)]
    reason: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TrackEvent, enumerable, receiver)]
struct TrackEventTemplateAccessorsDeclaration {
    #[webapi(accessor_property, getter = track_event_track_getter_function)]
    track: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SubmitEvent, receiver)]
struct SubmitEventTemplateAccessorsDeclaration {
    #[webapi(enumerable, accessor_property, getter = submit_event_submitter_getter_function)]
    submitter: (),
    /// Chrome 156 没有该成员，只在测试构建里安装；Chrome 正式提供后去掉条件。
    #[cfg(any(test, feature = "test-support"))]
    #[webapi(enumerable, accessor_property = "agentInvoked", getter = submit_event_agent_invoked_getter_function)]
    agent_invoked: (),
    /// Chrome 156 没有该成员，只在测试构建里安装；Chrome 正式提供后去掉条件。
    #[cfg(any(test, feature = "test-support"))]
    #[webapi(enumerable, method = "respondWith", length = 1, callback = submit_event_respond_with_callback)]
    respond_with: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::FormDataEvent, enumerable, receiver)]
struct FormDataEventTemplateAccessorsDeclaration {
    #[webapi(accessor_property = "formData", getter = form_data_event_form_data_getter_function)]
    form_data: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::UIEvent, enumerable, receiver)]
struct UiEventTemplateMethodsDeclaration {
    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "view"))]
    view: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "detail"))]
    detail: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "sourceCapabilities"))]
    source_capabilities: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "which"))]
    which: (),

    #[webapi(method = "initUIEvent", length = 1, callback = ui_event_init_callback)]
    init_ui_event: (),

    #[webapi(
        accessor_property = "pseudoTarget",
        getter = ui_event_pseudo_target_getter_function
    )]
    pseudo_target: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::FocusEvent, enumerable, receiver)]
struct FocusEventTemplateAccessorsDeclaration {
    #[webapi(
        accessor_property = "relatedTarget",
        getter = focus_event_related_target_getter_function
    )]
    related_target: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TextEvent, enumerable, receiver)]
struct TextEventTemplateMethodsDeclaration {
    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "data"))]
    data: (),

    #[webapi(method = "initTextEvent", length = 1, callback = text_event_init_callback)]
    init_text_event: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CompositionEvent, enumerable, receiver)]
struct CompositionEventTemplateMethodsDeclaration {
    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "data"))]
    data: (),

    #[webapi(
        method = "initCompositionEvent",
        length = 1,
        callback = composition_event_init_callback
    )]
    init_composition_event: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CustomEvent, enumerable, receiver)]
struct CustomEventTemplateMethodsDeclaration {
    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "detail"))]
    detail: (),

    #[webapi(method = "initCustomEvent", length = 1, callback = custom_event_init_callback)]
    init_custom_event: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::StorageEvent, enumerable, receiver)]
struct StorageEventTemplateMethodsDeclaration {
    #[webapi(accessor_property, getter = super::events::storage_event_key_getter)]
    key: (),
    #[webapi(accessor_property = "oldValue", getter = super::events::storage_event_old_value_getter)]
    old_value: (),
    #[webapi(accessor_property = "newValue", getter = super::events::storage_event_new_value_getter)]
    new_value: (),
    #[webapi(accessor_property, getter = super::events::storage_event_url_getter)]
    url: (),
    #[webapi(accessor_property = "storageArea", getter = super::events::storage_event_storage_area_getter)]
    storage_area: (),
    #[webapi(
        method = "initStorageEvent",
        length = 1,
        callback = storage_event_init_callback
    )]
    init_storage_event: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::KeyboardEvent, enumerable, receiver)]
struct KeyboardEventTemplateMethodsDeclaration {
    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "key"))]
    key: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "code"))]
    code: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "location"))]
    location: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "ctrlKey"))]
    ctrl_key: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "shiftKey"))]
    shift_key: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "altKey"))]
    alt_key: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "metaKey"))]
    meta_key: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "repeat"))]
    repeat: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "isComposing"))]
    is_composing: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "charCode"))]
    char_code: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "keyCode"))]
    key_code: (),

    #[webapi(constant = "DOM_KEY_LOCATION_STANDARD", value = 0u32)]
    dom_key_location_standard: (),

    #[webapi(constant = "DOM_KEY_LOCATION_LEFT", value = 1u32)]
    dom_key_location_left: (),

    #[webapi(constant = "DOM_KEY_LOCATION_RIGHT", value = 2u32)]
    dom_key_location_right: (),

    #[webapi(constant = "DOM_KEY_LOCATION_NUMPAD", value = 3u32)]
    dom_key_location_numpad: (),

    #[webapi(
        method = "getModifierState",
        length = 1,
        callback = keyboard_event_get_modifier_state_callback
    )]
    get_modifier_state: (),

    #[webapi(method = "initKeyboardEvent", length = 1, callback = keyboard_event_init_callback)]
    init_keyboard_event: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MouseEvent, enumerable, receiver)]
struct MouseEventTemplateMethodsDeclaration {
    #[webapi(accessor_property, getter = mouse_event_coordinate_getter, data = crate::util::v8str(scope, "screenX"))]
    screen_x: (),

    #[webapi(accessor_property, getter = mouse_event_coordinate_getter, data = crate::util::v8str(scope, "screenY"))]
    screen_y: (),

    #[webapi(accessor_property, getter = mouse_event_coordinate_getter, data = crate::util::v8str(scope, "clientX"))]
    client_x: (),

    #[webapi(accessor_property, getter = mouse_event_coordinate_getter, data = crate::util::v8str(scope, "clientY"))]
    client_y: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "ctrlKey"))]
    ctrl_key: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "shiftKey"))]
    shift_key: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "altKey"))]
    alt_key: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "metaKey"))]
    meta_key: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "button"))]
    button: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "buttons"))]
    buttons: (),

    #[webapi(
        accessor_property = "relatedTarget",
        getter = mouse_event_related_target_getter_function
    )]
    related_target: (),


    #[webapi(accessor_property = "pageX", getter = window_host::mouse_event_page_x_getter)]
    page_x: (),

    #[webapi(accessor_property = "pageY", getter = window_host::mouse_event_page_y_getter)]
    page_y: (),

    #[webapi(accessor_property, getter = mouse_event_coordinate_getter, data = crate::util::v8str(scope, "x"))]
    x: (),

    #[webapi(accessor_property, getter = mouse_event_coordinate_getter, data = crate::util::v8str(scope, "y"))]
    y: (),

    #[webapi(accessor_property = "offsetX", getter = window_host::mouse_event_offset_x_getter)]
    offset_x: (),

    #[webapi(accessor_property = "offsetY", getter = window_host::mouse_event_offset_y_getter)]
    offset_y: (),

    #[webapi(accessor_property, getter = mouse_event_movement_getter, data = crate::util::v8str(scope, "movementX"))]
    movement_x: (),

    #[webapi(accessor_property, getter = mouse_event_movement_getter, data = crate::util::v8str(scope, "movementY"))]
    movement_y: (),

    #[webapi(accessor_property, getter = crate::context_bootstrap::events::mouse_event_legacy_target_getter, data = crate::util::v8str(scope, "fromElement"))]
    from_element: (),

    #[webapi(accessor_property, getter = crate::context_bootstrap::events::mouse_event_legacy_target_getter, data = crate::util::v8str(scope, "toElement"))]
    to_element: (),

    #[webapi(accessor_property, getter = window_host::mouse_event_layer_x_getter)]
    layer_x: (),

    #[webapi(accessor_property, getter = window_host::mouse_event_layer_y_getter)]
    layer_y: (),

    #[webapi(method = "getModifierState", length = 1, callback = crate::context_bootstrap::event_legacy::mouse_event_get_modifier_state_callback)]
    get_modifier_state: (),

    #[webapi(method = "initMouseEvent", length = 1, callback = mouse_event_init_callback)]
    init_mouse_event: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WheelEvent, enumerable, receiver)]
struct WheelEventTemplateAccessorsDeclaration {
    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "deltaX"))]
    delta_x: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "deltaY"))]
    delta_y: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "deltaZ"))]
    delta_z: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "deltaMode"))]
    delta_mode: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "wheelDeltaX"))]
    wheel_delta_x: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "wheelDeltaY"))]
    wheel_delta_y: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "wheelDelta"))]
    wheel_delta: (),

    #[webapi(constant = "DOM_DELTA_PIXEL", value = 0u32)]
    dom_delta_pixel: (),

    #[webapi(constant = "DOM_DELTA_LINE", value = 1u32)]
    dom_delta_line: (),

    #[webapi(constant = "DOM_DELTA_PAGE", value = 2u32)]
    dom_delta_page: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "momentum"))]
    momentum: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PointerEvent, enumerable, receiver)]
struct PointerEventTemplateMethodsDeclaration {
    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "pointerId"))]
    pointer_id: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "width"))]
    width: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "height"))]
    height: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "pressure"))]
    pressure: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "tiltX"))]
    tilt_x: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "tiltY"))]
    tilt_y: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "azimuthAngle"))]
    azimuth_angle: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "altitudeAngle"))]
    altitude_angle: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "tangentialPressure"))]
    tangential_pressure: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "twist"))]
    twist: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "pointerType"))]
    pointer_type: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "isPrimary"))]
    is_primary: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "persistentDeviceId"))]
    persistent_device_id: (),

    #[webapi(
        method = "getPredictedEvents",
        length = 0,
        callback = pointer_event_get_predicted_events_callback
    )]
    get_predicted_events: (),

}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::EventTarget, enumerable, receiver)]
struct EventTargetTemplateMethodsDeclaration {
    #[webapi(
        method = "addEventListener",
        length = 2,
        callback = window_host::event_target_add_event_listener_callback
    )]
    add_event_listener: (),

    #[webapi(
        method = "dispatchEvent",
        length = 1,
        callback = window_host::event_target_dispatch_event_callback
    )]
    dispatch_event: (),

    #[webapi(
        method = "removeEventListener",
        length = 2,
        callback = window_host::event_target_remove_event_listener_callback
    )]
    remove_event_listener: (),

    #[webapi(
        method = "when",
        length = 1,
        callback = crate::context_bootstrap::bulk_surface::bulk_method_callback,
        data = crate::util::v8str(scope, "EventTarget")
    )]
    when: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SecurityPolicyViolationEvent, receiver)]
struct SecurityPolicyViolationEventTemplateAccessorsDeclaration {
    #[webapi(enumerable, accessor_property = "documentURI", getter = event_value_attribute_getter, data = crate::util::v8str(scope, "documentURI"))]
    document_uri: (),
    #[webapi(enumerable, accessor_property = "referrer", getter = event_value_attribute_getter, data = crate::util::v8str(scope, "referrer"))]
    referrer: (),
    #[webapi(enumerable, accessor_property = "blockedURI", getter = event_value_attribute_getter, data = crate::util::v8str(scope, "blockedURI"))]
    blocked_uri: (),
    #[webapi(enumerable, accessor_property = "violatedDirective", getter = event_value_attribute_getter, data = crate::util::v8str(scope, "violatedDirective"))]
    violated_directive: (),
    #[webapi(enumerable, accessor_property = "effectiveDirective", getter = event_value_attribute_getter, data = crate::util::v8str(scope, "effectiveDirective"))]
    effective_directive: (),
    #[webapi(enumerable, accessor_property = "originalPolicy", getter = event_value_attribute_getter, data = crate::util::v8str(scope, "originalPolicy"))]
    original_policy: (),
    #[webapi(enumerable, accessor_property = "disposition", getter = event_value_attribute_getter, data = crate::util::v8str(scope, "disposition"))]
    disposition: (),
    #[webapi(enumerable, accessor_property = "sourceFile", getter = event_value_attribute_getter, data = crate::util::v8str(scope, "sourceFile"))]
    source_file: (),
    #[webapi(enumerable, accessor_property = "statusCode", getter = event_value_attribute_getter, data = crate::util::v8str(scope, "statusCode"))]
    status_code: (),
    #[webapi(enumerable, accessor_property = "lineNumber", getter = event_value_attribute_getter, data = crate::util::v8str(scope, "lineNumber"))]
    line_number: (),
    #[webapi(enumerable, accessor_property = "columnNumber", getter = event_value_attribute_getter, data = crate::util::v8str(scope, "columnNumber"))]
    column_number: (),
    #[webapi(enumerable, accessor_property = "sample", getter = event_value_attribute_getter, data = crate::util::v8str(scope, "sample"))]
    sample: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MessageEvent, enumerable, receiver)]
struct MessageEventTemplateMethodsDeclaration {
    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "data"))]
    data: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "origin"))]
    origin: (),

    #[webapi(accessor_property = "lastEventId", getter = event_value_attribute_getter, data = crate::util::v8str(scope, "lastEventId"))]
    last_event_id: (),

    #[webapi(accessor_property, getter = super::events::event_projected_attribute_getter, data = crate::util::v8str(scope, "source"))]
    source: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "ports"))]
    ports: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "userActivation"))]
    user_activation: (),

    #[webapi(method = "initMessageEvent", length = 1, callback = message_event_init_callback)]
    init_message_event: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PopStateEvent, enumerable, receiver)]
struct PopStateEventTemplateAccessorsDeclaration {
    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "state"))]
    state: (),
    #[webapi(accessor_property = "hasUAVisualTransition", getter = event_value_attribute_getter, data = crate::util::v8str(scope, "hasUAVisualTransition"))]
    has_ua_visual_transition: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PromiseRejectionEvent, enumerable, receiver)]
struct PromiseRejectionEventTemplateAccessorsDeclaration {
    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "promise"))]
    promise: (),
    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "reason"))]
    reason: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ErrorEvent, enumerable, receiver)]
struct ErrorEventTemplateAccessorsDeclaration {
    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "message"))]
    message: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "filename"))]
    filename: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "lineno"))]
    lineno: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "colno"))]
    colno: (),

    #[webapi(accessor_property, getter = event_value_attribute_getter, data = crate::util::v8str(scope, "error"))]
    error: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::NavigationCurrentEntryChangeEvent, enumerable, receiver)]
struct NavigationCurrentEntryChangeEventPrototypeDeclaration {
    #[webapi(accessor_property, name = "navigationType", getter = super::events::event_value_attribute_getter, data = crate::util::v8str(scope, "navigationType"), enumerable)]
    navigation_type: (),
    #[webapi(accessor_property, getter = super::events::event_projected_attribute_getter, data = crate::util::v8str(scope, "from"), enumerable)]
    from: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::InputEvent, enumerable, receiver)]
struct InputEventPrototypeDeclaration {
    #[webapi(accessor_property, getter = super::events::event_value_attribute_getter, data = crate::util::v8str(scope, "data"), enumerable)]
    data: (),
    #[webapi(accessor_property, name = "isComposing", getter = super::events::event_value_attribute_getter, data = crate::util::v8str(scope, "isComposing"), enumerable)]
    is_composing: (),
    #[webapi(accessor_property, name = "inputType", getter = super::events::event_value_attribute_getter, data = crate::util::v8str(scope, "inputType"), enumerable)]
    input_type: (),
    #[webapi(accessor_property, name = "dataTransfer", getter = super::events::event_projected_attribute_getter, data = crate::util::v8str(scope, "dataTransfer"), enumerable)]
    data_transfer: (),
    #[webapi(method, name = "getTargetRanges", length = 0, callback = super::remaining_surface::remaining_surface_method, data = crate::util::v8str(scope, "InputEvent"), enumerable)]
    get_target_ranges: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DragEvent, enumerable, receiver)]
struct DragEventPrototypeDeclaration {
    #[webapi(accessor_property, name = "dataTransfer", getter = super::events::event_projected_attribute_getter, data = crate::util::v8str(scope, "dataTransfer"), enumerable)]
    data_transfer: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ClipboardEvent, enumerable, receiver)]
struct ClipboardEventPrototypeDeclaration {
    #[webapi(accessor_property, name = "clipboardData", getter = super::events::event_projected_attribute_getter, data = crate::util::v8str(scope, "clipboardData"), enumerable)]
    clipboard_data: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CapturedMouseEvent, enumerable, receiver)]
struct CapturedMouseEventPrototypeDeclaration {
    #[webapi(accessor_property = "surfaceX", getter = event_value_attribute_getter, data = crate::util::v8str(scope, "surfaceX"))]
    surface_x: (),
    #[webapi(accessor_property = "surfaceY", getter = event_value_attribute_getter, data = crate::util::v8str(scope, "surfaceY"))]
    surface_y: (),
}

/// 按唯一原型声明安装事件成员；scope/template/spec 为 Realm、模板和规格，无返回值或新增异常，必须在模板实例化前调用。
pub(super) fn install_event_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    spec: ConstructorSpec,
) {
    super::events::install_value_event_template_bindings(scope, template, spec.interface.name());
    super::events::install_device_event_template_bindings(scope, template, spec.interface.name());
    if super::events::install_event_data_template_bindings(scope, template, spec.interface.name()) { return; }
    match spec.interface.name() {
        "NavigationCurrentEntryChangeEvent" => install_declaration::<NavigationCurrentEntryChangeEventPrototypeDeclaration>(scope, template),
        "InputEvent" => install_declaration::<InputEventPrototypeDeclaration>(scope, template),
        "DragEvent" => install_declaration::<DragEventPrototypeDeclaration>(scope, template),
        "ClipboardEvent" => install_declaration::<ClipboardEventPrototypeDeclaration>(scope, template),
        "CapturedMouseEvent" => install_declaration::<CapturedMouseEventPrototypeDeclaration>(scope, template),
        "Event" => install_declaration::<EventBaseTemplateMethodsDeclaration>(scope, template),
        "EventTarget" => install_declaration::<EventTargetTemplateMethodsDeclaration>(scope, template),
        "UIEvent" => install_declaration::<UiEventTemplateMethodsDeclaration>(scope, template),
        "KeyboardEvent" => install_declaration::<KeyboardEventTemplateMethodsDeclaration>(scope, template),
        "MouseEvent" => install_declaration::<MouseEventTemplateMethodsDeclaration>(scope, template),
        "PointerEvent" => install_declaration::<PointerEventTemplateMethodsDeclaration>(scope, template),
        "WheelEvent" => install_declaration::<WheelEventTemplateAccessorsDeclaration>(scope, template),
        "MessageEvent" => install_declaration::<MessageEventTemplateMethodsDeclaration>(scope, template),
        "FocusEvent" => install_declaration::<FocusEventTemplateAccessorsDeclaration>(scope, template),
        "TextEvent" => install_declaration::<TextEventTemplateMethodsDeclaration>(scope, template),
        "CompositionEvent" => install_declaration::<CompositionEventTemplateMethodsDeclaration>(scope, template),
        "CustomEvent" => install_declaration::<CustomEventTemplateMethodsDeclaration>(scope, template),
        "StorageEvent" => install_declaration::<StorageEventTemplateMethodsDeclaration>(scope, template),
        "CloseEvent" => install_declaration::<CloseEventTemplateAccessorsDeclaration>(scope, template),
        "TrackEvent" => install_declaration::<TrackEventTemplateAccessorsDeclaration>(scope, template),
        "SubmitEvent" => install_declaration::<SubmitEventTemplateAccessorsDeclaration>(scope, template),
        "FormDataEvent" => install_declaration::<FormDataEventTemplateAccessorsDeclaration>(scope, template),
        "PopStateEvent" => install_declaration::<PopStateEventTemplateAccessorsDeclaration>(scope, template),
        "PromiseRejectionEvent" => install_declaration::<PromiseRejectionEventTemplateAccessorsDeclaration>(scope, template),
        "ErrorEvent" => install_declaration::<ErrorEventTemplateAccessorsDeclaration>(scope, template),
        "SecurityPolicyViolationEvent" => install_declaration::<SecurityPolicyViolationEventTemplateAccessorsDeclaration>(scope, template),
        _ => {}
    }
}

/// 以声明同时安装静态常量及原型成员；参数为当前模板，返回空，无新增错误，实例状态不参与公开属性安装。
fn install_declaration<'s, D: WebApiFunctionTemplateDeclaration>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    D::initialize_template(scope, template);
    let prototype = template.prototype_template(scope);
    D::initialize_prototype_template(scope, prototype);
}
