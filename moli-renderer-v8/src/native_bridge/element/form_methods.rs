use super::*;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLFormElement, enumerable)]
pub(super) struct HtmlFormElementPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = form_accept_charset_getter_function,
        setter = form_accept_charset_setter_function
    )]
    accept_charset: (),
    #[webapi(
        accessor_property,
        getter = form_action_getter_function,
        setter = form_action_setter_function
    )]
    action: (),
    #[webapi(
        accessor_property,
        getter = form_autocomplete_getter_function,
        setter = form_autocomplete_setter_function
    )]
    autocomplete: (),
    #[webapi(
        accessor_property,
        getter = form_enctype_getter_function,
        setter = form_enctype_setter_function
    )]
    enctype: (),
    #[webapi(
        accessor_property,
        getter = form_encoding_getter_function,
        setter = form_encoding_setter_function
    )]
    encoding: (),
    #[webapi(
        accessor_property,
        getter = form_method_getter_function,
        setter = form_method_setter_function
    )]
    method: (),
    #[webapi(
        accessor_property,
        getter = form_name_getter_function,
        setter = form_name_setter_function
    )]
    name: (),
    #[webapi(
        accessor_property,
        getter = form_no_validate_getter_function,
        setter = form_no_validate_setter_function
    )]
    no_validate: (),
    #[webapi(
        accessor_property,
        getter = form_target_getter_function,
        setter = form_target_setter_function
    )]
    target: (),
    #[webapi(
        accessor_property,
        getter = html_rel_getter_function,
        setter = html_rel_setter_function,
        setter_data = ElementReflectionInterface::HtmlFormElement
    )]
    rel: (),
    #[webapi(
        accessor_property,
        getter = html_rel_list_getter_function,
        setter = html_rel_list_setter_function,
        setter_data = ElementReflectionInterface::HtmlFormElement
    )]
    rel_list: (),
    #[webapi(accessor_property, getter = form_elements_getter_function)]
    elements: (),
    #[webapi(accessor_property, getter = form_length_getter_function)]
    length: (),
    #[webapi(method = "checkValidity", length = 0, callback = form_check_validity_callback)]
    check_validity: (),
    #[webapi(method = "reportValidity", length = 0, callback = form_report_validity_callback)]
    report_validity: (),
    #[webapi(method = "requestSubmit", length = 0, callback = form_request_submit_callback)]
    request_submit: (),
    #[webapi(method, length = 0, callback = form_reset_callback)]
    reset: (),
    #[webapi(method, length = 0, callback = form_submit_callback)]
    submit: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLMediaElement, enumerable)]
pub(super) struct HtmlMediaElementPrototypeMethodsDeclaration {
    #[webapi(method, length = 0, callback = media_play_callback, returns_promise)]
    play: (),
    #[webapi(method, length = 0, callback = media_pause_callback)]
    pause: (),
    #[webapi(method, length = 0, callback = media_load_callback)]
    load: (),
    #[webapi(method, length = 1, callback = media_can_play_type_callback)]
    can_play_type: (),
    #[webapi(method, length = 1, callback = media_add_text_track_callback)]
    add_text_track: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLImageElement, enumerable)]
pub(super) struct HtmlImageElementPrototypeMethodsDeclaration {
    #[webapi(method, length = 0, callback = image_decode_callback, returns_promise)]
    decode: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLTextAreaElement, enumerable)]
pub(super) struct HtmlTextAreaElementPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = textarea_autocomplete_getter_function,
        setter = textarea_autocomplete_setter_function
    )]
    autocomplete: (),
}

/// `select.type`：多选为 `select-multiple`，否则为 `select-one`；接收者不是 select 时抛 TypeError。
fn select_type_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((runtime_ptr, handle)) = html_element_getter_receiver(scope, args.this(), "HTMLSelectElement", "type", "select") else { return };
    let multiple = unsafe { &*runtime_ptr }.dom_host().get_attribute_ns(handle, None, "multiple").is_some();
    rv.set(v8str(scope, if multiple { "select-multiple" } else { "select-one" }).into());
}

/// `showPicker` 的占位实现：参数为作用域、回调参数和返回槽，合法接收者返回 undefined，否则抛 TypeError。
fn select_stub_method<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if html_element_getter_receiver(scope, args.this(), "HTMLSelectElement", "stub", "select").is_some() {
        rv.set_undefined();
    }
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLSelectElement, enumerable, receiver)]
pub(super) struct HtmlSelectElementCompositePrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = select_autocomplete_getter_function,
        setter = select_autocomplete_setter_function
    )]
    autocomplete: (),
    #[webapi(accessor_property, getter = select_disabled_getter_function, setter = select_disabled_setter_function)]
    disabled: (),
    #[webapi(accessor_property, getter = form_associated_form_getter_function)]
    form: (),
    #[webapi(accessor_property, getter = select_multiple_getter_function, setter = select_multiple_setter_function)]
    multiple: (),
    #[webapi(accessor_property, getter = html_name_getter_function, setter = html_name_setter_function, data = ElementReflectionInterface::HtmlSelectElement)]
    name: (),
    #[webapi(accessor_property, getter = select_required_getter_function, setter = select_required_setter_function)]
    required: (),
    #[webapi(accessor_property, getter = select_size_getter_function, setter = select_size_setter_function)]
    size: (),
    #[webapi(accessor_property, getter = select_type_getter)]
    type_: (),
    #[webapi(accessor_property, getter = select_options_getter_function)]
    options: (),
    #[webapi(
        accessor_property,
        getter = select_length_getter_function,
        setter = select_length_setter_function
    )]
    length: (),
    #[webapi(accessor_property, getter = select_selected_options_getter_function)]
    selected_options: (),
    #[webapi(
        accessor_property,
        getter = select_selected_index_getter_function,
        setter = select_selected_index_setter_function
    )]
    selected_index: (),
    #[webapi(
        accessor_property,
        getter = select_value_getter_function,
        setter = select_value_setter_function
    )]
    value: (),
    #[webapi(accessor_property, getter = control_will_validate_getter_function)]
    will_validate: (),
    #[webapi(accessor_property, getter = control_validity_getter_function)]
    validity: (),
    #[webapi(accessor_property, getter = control_validation_message_getter_function)]
    validation_message: (),
    #[webapi(accessor_property, getter = control_labels_getter_function)]
    labels: (),
    #[webapi(method, length = 1, callback = select_add_callback)]
    add: (),
    #[webapi(method, length = 0, callback = control_check_validity_callback)]
    check_validity: (),
    #[webapi(method, length = 1, callback = select_item_callback)]
    item: (),
    #[webapi(method, length = 1, callback = select_named_item_callback)]
    named_item: (),
    #[webapi(method, length = 0, callback = select_remove_callback)]
    remove: (),
    #[webapi(method, length = 0, callback = control_report_validity_callback)]
    report_validity: (),
    #[webapi(method, length = 1, callback = control_set_custom_validity_callback)]
    set_custom_validity: (),
    #[webapi(method = "showPicker", length = 0, callback = select_stub_method)]
    show_picker: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(name = "FormControlValidation", enumerable)]
pub(super) struct FormControlValidationPrototypeMethodsDeclaration {
    #[webapi(method, length = 0, callback = control_check_validity_callback)]
    check_validity: (),
    #[webapi(method, length = 0, callback = control_report_validity_callback)]
    report_validity: (),
    #[webapi(method, length = 1, callback = control_set_custom_validity_callback)]
    set_custom_validity: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(name = "FormControlValidationState", enumerable)]
pub(super) struct FormControlValidationPrototypeAccessorsDeclaration {
    #[webapi(accessor_property, getter = control_validity_getter_function)]
    validity: (),
    #[webapi(accessor_property, getter = control_validation_message_getter_function)]
    validation_message: (),
    #[webapi(accessor_property, getter = control_will_validate_getter_function)]
    will_validate: (),
}

pub(super) fn install_html_form_element_prototype_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
) {
    HtmlFormElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
}
