use super::*;

#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FormLookupWork {
    pub traversals: u64,
    pub enumerations: u64,
    pub inspected_nodes: u64,
}

#[cfg(test)]
std::thread_local! {
    static FORM_LOOKUP_WORK: std::cell::Cell<FormLookupWork> = const { std::cell::Cell::new(FormLookupWork { traversals: 0, enumerations: 0, inspected_nodes: 0 }) };
}

/// 读取并清空表单查询的测试计数。
///
/// 参数：无。
/// 返回值：本线程累计的遍历、枚举和节点检查次数。
/// 错误：无。
/// 注意事项：仅在测试构建中可用，计数按线程隔离。
#[cfg(test)]
pub(crate) fn take_form_lookup_work_for_test() -> FormLookupWork {
    FORM_LOOKUP_WORK.with(|work| work.replace(FormLookupWork::default()))
}

/// 记录一次表单控件遍历。
///
/// 参数：无。
/// 返回值：无。
/// 错误：无。
/// 注意事项：仅用于测试诊断，不参与正式构建。
#[cfg(test)]
pub(crate) fn record_form_lookup_traversal_for_test() {
    FORM_LOOKUP_WORK.with(|work| {
        let mut current = work.get();
        current.traversals += 1;
        work.set(current);
    });
}

/// 记录一次表单控件集合枚举。
///
/// 参数：无。
/// 返回值：无。
/// 错误：无。
/// 注意事项：仅用于测试诊断，不参与正式构建。
#[cfg(test)]
pub(crate) fn record_form_lookup_enumeration_for_test() {
    FORM_LOOKUP_WORK.with(|work| {
        let mut current = work.get();
        current.enumerations += 1;
        work.set(current);
    });
}

/// 记录一次表单控件节点检查。
///
/// 参数：无。
/// 返回值：无。
/// 错误：无。
/// 注意事项：仅用于测试诊断，不参与正式构建。
#[cfg(test)]
pub(crate) fn record_form_lookup_node_for_test() {
    FORM_LOOKUP_WORK.with(|work| {
        let mut current = work.get();
        current.inspected_nodes += 1;
        work.set(current);
    });
}

#[derive(WebApiFunctionTemplate)]
#[webapi(name = "Object", enumerable)]
pub(super) struct HtmlFormOwnerPrototypeDeclaration {
    #[webapi(accessor_property, getter = form_associated_form_getter_function)]
    form: (),
}

pub(super) const HTML_FORM_OWNER_REFLECTION_INTERFACES: &[ElementReflectionInterface] = &[
    ElementReflectionInterface::HtmlFieldSetElement,
    ElementReflectionInterface::HtmlObjectElement,
];

#[derive(WebApiFunctionTemplate)]
#[webapi(name = "LabelableElement", enumerable)]
pub(super) struct LabelableElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = control_labels_getter_function)]
    labels: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLDataListElement, enumerable)]
pub(super) struct HtmlDataListElementPrototypeDeclaration {
    #[webapi(accessor_property, getter = datalist_options_getter_function)]
    options: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLButtonElement, enumerable)]
pub(super) struct HtmlButtonElementPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = button_disabled_getter_function,
        setter = button_disabled_setter_function
    )]
    disabled: (),
    #[webapi(accessor_property, getter = form_associated_form_getter_function)]
    form: (),
    #[webapi(
        accessor_property,
        getter = button_form_action_getter_function,
        setter = button_form_action_setter_function
    )]
    form_action: (),
    #[webapi(
        accessor_property,
        getter = button_form_enctype_getter_function,
        setter = button_form_enctype_setter_function
    )]
    form_enctype: (),
    #[webapi(
        accessor_property,
        getter = button_form_method_getter_function,
        setter = button_form_method_setter_function
    )]
    form_method: (),
    #[webapi(
        accessor_property,
        getter = button_form_no_validate_getter_function,
        setter = button_form_no_validate_setter_function
    )]
    form_no_validate: (),
    #[webapi(
        accessor_property,
        getter = button_form_target_getter_function,
        setter = button_form_target_setter_function
    )]
    form_target: (),
    #[webapi(
        accessor_property,
        getter = html_name_getter_function,
        setter = html_name_setter_function,
        setter_data = ElementReflectionInterface::HtmlButtonElement
    )]
    name: (),
    #[webapi(
        accessor_property = "type",
        getter = button_type_getter_function,
        setter = button_type_setter_function
    )]
    type_: (),
    #[webapi(
        accessor_property,
        getter = button_value_getter_function,
        setter = button_value_setter_function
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
    #[webapi(
        accessor_property,
        getter = button_popover_target_element_getter_function,
        setter = button_popover_target_element_setter_function
    )]
    popover_target_element: (),
    #[webapi(
        accessor_property,
        getter = button_popover_target_action_getter_function,
        setter = button_popover_target_action_setter_function
    )]
    popover_target_action: (),
    #[webapi(
        accessor_property,
        getter = button_command_for_element_getter_function,
        setter = button_command_for_element_setter_function
    )]
    command_for_element: (),
    #[webapi(
        accessor_property,
        getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback,
        setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback,
        data = crate::util::v8str(scope, "HTMLButtonElement")
    )]
    command: (),
    #[webapi(
        accessor_property,
        getter = button_interest_for_element_getter_function,
        setter = button_interest_for_element_setter_function
    )]
    interest_for_element: (),
    #[webapi(method, length = 0, callback = control_check_validity_callback)]
    check_validity: (),
    #[webapi(method, length = 0, callback = control_report_validity_callback)]
    report_validity: (),
    #[webapi(method, length = 1, callback = control_set_custom_validity_callback)]
    set_custom_validity: (),
}

pub(super) fn install_html_button_element_prototype_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
) {
    HtmlButtonElementPrototypeDeclaration::initialize_prototype_template(scope, prototype);
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLInputElement, enumerable)]
pub(super) struct HtmlInputElementValuePrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = input_accept_getter_function,
        setter = input_accept_setter_function
    )]
    accept: (),
    #[webapi(
        accessor_property,
        getter = input_alt_getter_function,
        setter = input_alt_setter_function
    )]
    alt: (),
    #[webapi(
        accessor_property,
        getter = input_default_checked_getter_function,
        setter = input_default_checked_setter_function
    )]
    default_checked: (),
    #[webapi(
        accessor_property,
        getter = input_default_value_getter_function,
        setter = input_default_value_setter_function
    )]
    default_value: (),
    #[webapi(
        accessor_property,
        getter = input_disabled_getter_function,
        setter = input_disabled_setter_function
    )]
    disabled: (),
    #[webapi(
        accessor_property,
        getter = input_dir_name_getter_function,
        setter = input_dir_name_setter_function
    )]
    dir_name: (),
    #[webapi(
        accessor_property,
        getter = input_files_getter_function,
        setter = input_files_setter_function
    )]
    files: (),
    #[webapi(
        accessor_property,
        getter = input_form_action_getter_function,
        setter = input_form_action_setter_function
    )]
    form_action: (),
    #[webapi(
        accessor_property,
        getter = input_form_enctype_getter_function,
        setter = input_form_enctype_setter_function
    )]
    form_enctype: (),
    #[webapi(
        accessor_property,
        getter = input_form_method_getter_function,
        setter = input_form_method_setter_function
    )]
    form_method: (),
    #[webapi(
        accessor_property,
        getter = input_form_no_validate_getter_function,
        setter = input_form_no_validate_setter_function
    )]
    form_no_validate: (),
    #[webapi(
        accessor_property,
        getter = input_form_target_getter_function,
        setter = input_form_target_setter_function
    )]
    form_target: (),
    #[webapi(
        accessor_property,
        getter = input_height_getter_function,
        setter = input_height_setter_function
    )]
    height: (),
    #[webapi(accessor_property, getter = input_list_getter_function)]
    list: (),
    #[webapi(
        accessor_property,
        getter = input_max_length_getter_function,
        setter = input_max_length_setter_function
    )]
    max_length: (),
    #[webapi(
        accessor_property,
        getter = input_max_getter_function,
        setter = input_max_setter_function
    )]
    max: (),
    #[webapi(
        accessor_property,
        getter = input_min_length_getter_function,
        setter = input_min_length_setter_function
    )]
    min_length: (),
    #[webapi(
        accessor_property,
        getter = input_min_getter_function,
        setter = input_min_setter_function
    )]
    min: (),
    #[webapi(
        accessor_property,
        getter = input_multiple_getter_function,
        setter = input_multiple_setter_function
    )]
    multiple: (),
    #[webapi(
        accessor_property,
        getter = input_pattern_getter_function,
        setter = input_pattern_setter_function
    )]
    pattern: (),
    #[webapi(
        accessor_property,
        getter = input_placeholder_getter_function,
        setter = input_placeholder_setter_function
    )]
    placeholder: (),
    #[webapi(
        accessor_property,
        getter = input_read_only_getter_function,
        setter = input_read_only_setter_function
    )]
    read_only: (),
    #[webapi(
        accessor_property,
        getter = input_required_getter_function,
        setter = input_required_setter_function
    )]
    required: (),
    #[webapi(
        accessor_property,
        getter = input_size_getter_function,
        setter = input_size_setter_function
    )]
    size: (),
    #[webapi(
        accessor_property,
        getter = input_src_getter_function,
        setter = input_src_setter_function
    )]
    src: (),
    #[webapi(
        accessor_property = "useMap",
        getter = html_use_map_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::InputUseMap
    )]
    use_map: (),
    #[webapi(
        accessor_property,
        getter = input_step_getter_function,
        setter = input_step_setter_function
    )]
    step: (),
    #[webapi(
        accessor_property = "type",
        getter = input_type_getter_function,
        setter = input_type_setter_function
    )]
    type_: (),
    #[webapi(
        accessor_property,
        getter = input_value_as_date_getter_function,
        setter = input_value_as_date_setter_function
    )]
    value_as_date: (),
    #[webapi(
        accessor_property,
        getter = input_value_as_number_getter_function,
        setter = input_value_as_number_setter_function
    )]
    value_as_number: (),
    #[webapi(
        accessor_property,
        getter = input_value_getter_function,
        setter = input_value_setter_function
    )]
    value: (),
    #[webapi(
        accessor_property,
        getter = input_width_getter_function,
        setter = input_width_setter_function
    )]
    width: (),
    #[webapi(
        accessor_property,
        getter = input_checked_getter_function,
        setter = input_checked_setter_function
    )]
    checked: (),
    #[webapi(
        accessor_property,
        getter = input_indeterminate_getter_function,
        setter = input_indeterminate_setter_function
    )]
    indeterminate: (),
}

/// 为 HTMLInputElement 尚未实现业务语义的扩展成员提供 receiver-safe 空实现。
/// 参数：scope、args 和 rv 分别为 V8 作用域、回调参数和返回槽。
/// 返回：合法 receiver 的 getter/method 返回 undefined，setter 不产生返回值。
/// 异常：receiver 不是 HTMLInputElement 时由 receiver helper 抛出 TypeError。
fn input_stub_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if html_element_getter_receiver(scope, args.this(), "HTMLInputElement", "stub", "input").is_some() {
        rv.set_undefined();
    }
}

fn input_stub_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let _ = html_element_setter_receiver(scope, args.this(), "HTMLInputElement", "stub", "input");
}

fn input_stub_method<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if html_element_getter_receiver(scope, args.this(), "HTMLInputElement", "stub", "input").is_some() {
        rv.set_undefined();
    }
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLInputElement, enumerable, receiver)]
pub(super) struct HtmlInputElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = input_accept_getter_function, setter = input_accept_setter_function)]
    accept: (),
    #[webapi(accessor_property, getter = input_alt_getter_function, setter = input_alt_setter_function)]
    alt: (),
    #[webapi(accessor_property, getter = input_autocomplete_getter_function, setter = input_autocomplete_setter_function)]
    autocomplete: (),
    #[webapi(accessor_property, getter = input_default_checked_getter_function, setter = input_default_checked_setter_function)]
    default_checked: (),
    #[webapi(accessor_property, getter = input_checked_getter_function, setter = input_checked_setter_function)]
    checked: (),
    #[webapi(accessor_property, getter = input_dir_name_getter_function, setter = input_dir_name_setter_function)]
    dir_name: (),
    #[webapi(accessor_property, getter = input_disabled_getter_function, setter = input_disabled_setter_function)]
    disabled: (),
    #[webapi(accessor_property, getter = form_associated_form_getter_function)]
    form: (),
    #[webapi(accessor_property, getter = input_files_getter_function, setter = input_files_setter_function)]
    files: (),
    #[webapi(accessor_property, getter = input_form_action_getter_function, setter = input_form_action_setter_function)]
    form_action: (),
    #[webapi(accessor_property, getter = input_form_enctype_getter_function, setter = input_form_enctype_setter_function)]
    form_enctype: (),
    #[webapi(accessor_property, getter = input_form_method_getter_function, setter = input_form_method_setter_function)]
    form_method: (),
    #[webapi(accessor_property, getter = input_form_no_validate_getter_function, setter = input_form_no_validate_setter_function)]
    form_no_validate: (),
    #[webapi(accessor_property, getter = input_form_target_getter_function, setter = input_form_target_setter_function)]
    form_target: (),
    #[webapi(accessor_property, getter = input_height_getter_function, setter = input_height_setter_function)]
    height: (),
    #[webapi(accessor_property, getter = input_indeterminate_getter_function, setter = input_indeterminate_setter_function)]
    indeterminate: (),
    #[webapi(accessor_property, getter = input_list_getter_function)]
    list: (),
    #[webapi(accessor_property, getter = input_max_getter_function, setter = input_max_setter_function)]
    max: (),
    #[webapi(accessor_property, getter = input_max_length_getter_function, setter = input_max_length_setter_function)]
    max_length: (),
    #[webapi(accessor_property, getter = input_min_getter_function, setter = input_min_setter_function)]
    min: (),
    #[webapi(accessor_property, getter = input_min_length_getter_function, setter = input_min_length_setter_function)]
    min_length: (),
    #[webapi(accessor_property, getter = input_multiple_getter_function, setter = input_multiple_setter_function)]
    multiple: (),
    #[webapi(accessor_property, getter = html_name_getter_function, setter = html_name_setter_function, data = ElementReflectionInterface::HtmlInputElement)]
    name: (),
    #[webapi(accessor_property, getter = input_pattern_getter_function, setter = input_pattern_setter_function)]
    pattern: (),
    #[webapi(accessor_property, getter = input_placeholder_getter_function, setter = input_placeholder_setter_function)]
    placeholder: (),
    #[webapi(accessor_property, getter = input_read_only_getter_function, setter = input_read_only_setter_function)]
    read_only: (),
    #[webapi(accessor_property, getter = input_required_getter_function, setter = input_required_setter_function)]
    required: (),
    #[webapi(accessor_property, getter = input_size_getter_function, setter = input_size_setter_function)]
    size: (),
    #[webapi(accessor_property, getter = input_src_getter_function, setter = input_src_setter_function)]
    src: (),
    #[webapi(accessor_property, getter = input_step_getter_function, setter = input_step_setter_function)]
    step: (),
    #[webapi(accessor_property, getter = input_type_getter_function, setter = input_type_setter_function)]
    type_: (),
    #[webapi(accessor_property, getter = input_default_value_getter_function, setter = input_default_value_setter_function)]
    default_value: (),
    #[webapi(accessor_property, getter = input_value_getter_function, setter = input_value_setter_function)]
    value: (),
    #[webapi(accessor_property, getter = input_value_as_date_getter_function, setter = input_value_as_date_setter_function)]
    value_as_date: (),
    #[webapi(accessor_property, getter = input_value_as_number_getter_function, setter = input_value_as_number_setter_function)]
    value_as_number: (),
    #[webapi(accessor_property, getter = input_width_getter_function, setter = input_width_setter_function)]
    width: (),
    #[webapi(accessor_property, getter = control_will_validate_getter_function)]
    will_validate: (),
    #[webapi(accessor_property, getter = control_validity_getter_function)]
    validity: (),
    #[webapi(accessor_property, getter = control_validation_message_getter_function)]
    validation_message: (),
    #[webapi(accessor_property, getter = control_labels_getter_function)]
    labels: (),
    #[webapi(accessor_property, getter = text_control_selection_start_getter_function, setter = text_control_selection_start_setter_function)]
    selection_start: (),
    #[webapi(accessor_property, getter = text_control_selection_end_getter_function, setter = text_control_selection_end_setter_function)]
    selection_end: (),
    #[webapi(accessor_property, getter = text_control_selection_direction_getter_function, setter = text_control_selection_direction_setter_function)]
    selection_direction: (),
    #[webapi(accessor_property, getter = html_align_getter_function, setter = html_align_setter_function, data = ElementReflectionInterface::HtmlInputElement)]
    align: (),
    #[webapi(accessor_property = "useMap", getter = html_use_map_getter_function, setter = dom_string_reflection_setter_function, setter_data = DomStringReflection::InputUseMap)]
    use_map: (),
    #[webapi(accessor_property, getter = input_stub_getter, setter = input_stub_setter)]
    webkitdirectory: (),
    #[webapi(accessor_property, getter = input_stub_getter, setter = input_stub_setter)]
    incremental: (),
    #[webapi(accessor_property, getter = input_stub_getter, setter = input_stub_setter)]
    popover_target_element: (),
    #[webapi(accessor_property = "popoverTargetAction", getter = input_stub_getter, setter = input_stub_setter)]
    popover_target_action: (),
    #[webapi(method, length = 0, callback = control_check_validity_callback)]
    check_validity: (),
    #[webapi(method, length = 0, callback = control_report_validity_callback)]
    report_validity: (),
    #[webapi(method, length = 0, callback = text_control_select_callback)]
    select: (),
    #[webapi(method, length = 1, callback = control_set_custom_validity_callback)]
    set_custom_validity: (),
    #[webapi(method, length = 1, callback = text_control_set_range_text_callback)]
    set_range_text: (),
    #[webapi(method, length = 2, callback = text_control_set_selection_range_callback)]
    set_selection_range: (),
    #[webapi(method = "showPicker", length = 0, callback = input_show_picker_callback)]
    show_picker: (),
    #[webapi(method = "stepDown", length = 0, callback = input_step_down_callback)]
    step_down: (),
    #[webapi(method = "stepUp", length = 0, callback = input_step_up_callback)]
    step_up: (),
    #[webapi(accessor_property, getter = input_stub_getter)]
    webkit_entries: (),
    #[webapi(method = "createValueRange", length = 2, callback = input_stub_method)]
    create_value_range: (),
}

/// 为 HTMLOutputElement 尚未实现业务语义的 htmlFor 提供 receiver-safe 空实现。
/// 参数：scope、args 和 rv 分别为 V8 作用域、回调参数和返回槽。
/// 返回：合法 receiver 的 getter 返回 undefined，setter 不产生返回值。
/// 异常：receiver 不是 HTMLOutputElement 时由 receiver helper 抛出 TypeError。
fn output_html_for_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if html_element_getter_receiver(scope, args.this(), "HTMLOutputElement", "htmlFor", "output").is_some() {
        rv.set_undefined();
    }
}

fn output_html_for_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let _ = html_element_setter_receiver(scope, args.this(), "HTMLOutputElement", "htmlFor", "output");
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLOutputElement, enumerable, receiver)]
pub(super) struct HtmlOutputElementCompositePrototypeDeclaration {
    #[webapi(accessor_property = "htmlFor", getter = output_html_for_getter, setter = output_html_for_setter)]
    html_for: (),
    #[webapi(accessor_property, getter = form_associated_form_getter_function)]
    form: (),
    #[webapi(accessor_property, getter = html_name_getter_function, setter = html_name_setter_function, data = ElementReflectionInterface::HtmlOutputElement)]
    name: (),
    #[webapi(accessor_property = "type", getter = output_type_getter_function)]
    type_: (),
    #[webapi(
        accessor_property,
        getter = output_default_value_getter_function,
        setter = output_default_value_setter_function
    )]
    default_value: (),
    #[webapi(
        accessor_property,
        getter = output_value_getter_function,
        setter = output_value_setter_function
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
    #[webapi(method, length = 0, callback = control_check_validity_callback)]
    check_validity: (),
    #[webapi(method, length = 0, callback = control_report_validity_callback)]
    report_validity: (),
    #[webapi(method, length = 1, callback = control_set_custom_validity_callback)]
    set_custom_validity: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLTextAreaElement, enumerable)]
pub(super) struct HtmlTextAreaElementValuePrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = textarea_disabled_getter_function,
        setter = textarea_disabled_setter_function
    )]
    disabled: (),
    #[webapi(
        accessor_property,
        getter = textarea_dir_name_getter_function,
        setter = textarea_dir_name_setter_function
    )]
    dir_name: (),
    #[webapi(
        accessor_property,
        getter = textarea_max_length_getter_function,
        setter = textarea_max_length_setter_function
    )]
    max_length: (),
    #[webapi(
        accessor_property,
        getter = textarea_min_length_getter_function,
        setter = textarea_min_length_setter_function
    )]
    min_length: (),
    #[webapi(
        accessor_property,
        getter = textarea_required_getter_function,
        setter = textarea_required_setter_function
    )]
    required: (),
    #[webapi(accessor_property, getter = textarea_text_length_getter_function)]
    text_length: (),
    #[webapi(accessor_property = "type", getter = textarea_type_getter_function)]
    type_: (),
    #[webapi(
        accessor_property,
        getter = textarea_cols_getter_function,
        setter = textarea_cols_setter_function
    )]
    cols: (),
    #[webapi(
        accessor_property,
        getter = textarea_rows_getter_function,
        setter = textarea_rows_setter_function
    )]
    rows: (),
    #[webapi(
        accessor_property,
        getter = textarea_wrap_getter_function,
        setter = textarea_wrap_setter_function
    )]
    wrap: (),
    #[webapi(
        accessor_property,
        getter = textarea_placeholder_getter_function,
        setter = textarea_placeholder_setter_function
    )]
    placeholder: (),
    #[webapi(
        accessor_property,
        getter = textarea_read_only_getter_function,
        setter = textarea_read_only_setter_function
    )]
    read_only: (),
    #[webapi(
        accessor_property,
        getter = textarea_default_value_getter_function,
        setter = textarea_default_value_setter_function
    )]
    default_value: (),
    #[webapi(
        accessor_property,
        getter = textarea_value_getter_function,
        setter = textarea_value_setter_function
    )]
    value: (),
}

/// 为 HTMLTextAreaElement 尚未实现业务语义的 createValueRange 提供 receiver-safe 空实现。
/// 参数：scope、args 和 rv 分别为 V8 作用域、回调参数和返回槽。
/// 返回：合法 receiver 返回 undefined。
/// 异常：receiver 不是 HTMLTextAreaElement 时由 receiver helper 抛出 TypeError。
fn textarea_stub_method<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if html_element_getter_receiver(scope, args.this(), "HTMLTextAreaElement", "createValueRange", "textarea").is_some() {
        rv.set_undefined();
    }
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLTextAreaElement, enumerable, receiver)]
pub(super) struct HtmlTextAreaElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = textarea_autocomplete_getter_function, setter = textarea_autocomplete_setter_function)]
    autocomplete: (),
    #[webapi(accessor_property, getter = textarea_cols_getter_function, setter = textarea_cols_setter_function)]
    cols: (),
    #[webapi(accessor_property, getter = textarea_dir_name_getter_function, setter = textarea_dir_name_setter_function)]
    dir_name: (),
    #[webapi(accessor_property, getter = textarea_disabled_getter_function, setter = textarea_disabled_setter_function)]
    disabled: (),
    #[webapi(accessor_property, getter = form_associated_form_getter_function)]
    form: (),
    #[webapi(accessor_property, getter = textarea_max_length_getter_function, setter = textarea_max_length_setter_function)]
    max_length: (),
    #[webapi(accessor_property, getter = textarea_min_length_getter_function, setter = textarea_min_length_setter_function)]
    min_length: (),
    #[webapi(accessor_property, getter = html_name_getter_function, setter = html_name_setter_function, data = ElementReflectionInterface::HtmlTextAreaElement)]
    name: (),
    #[webapi(accessor_property, getter = textarea_placeholder_getter_function, setter = textarea_placeholder_setter_function)]
    placeholder: (),
    #[webapi(accessor_property, getter = textarea_read_only_getter_function, setter = textarea_read_only_setter_function)]
    read_only: (),
    #[webapi(accessor_property, getter = textarea_required_getter_function, setter = textarea_required_setter_function)]
    required: (),
    #[webapi(accessor_property, getter = textarea_rows_getter_function, setter = textarea_rows_setter_function)]
    rows: (),
    #[webapi(accessor_property, getter = textarea_wrap_getter_function, setter = textarea_wrap_setter_function)]
    wrap: (),
    #[webapi(accessor_property = "type", getter = textarea_type_getter_function)]
    type_: (),
    #[webapi(accessor_property, getter = textarea_default_value_getter_function, setter = textarea_default_value_setter_function)]
    default_value: (),
    #[webapi(accessor_property, getter = textarea_value_getter_function, setter = textarea_value_setter_function)]
    value: (),
    #[webapi(accessor_property, getter = textarea_text_length_getter_function)]
    text_length: (),
    #[webapi(accessor_property, getter = control_will_validate_getter_function)]
    will_validate: (),
    #[webapi(accessor_property, getter = control_validity_getter_function)]
    validity: (),
    #[webapi(accessor_property, getter = control_validation_message_getter_function)]
    validation_message: (),
    #[webapi(accessor_property, getter = control_labels_getter_function)]
    labels: (),
    #[webapi(accessor_property, getter = text_control_selection_start_getter_function, setter = text_control_selection_start_setter_function)]
    selection_start: (),
    #[webapi(accessor_property, getter = text_control_selection_end_getter_function, setter = text_control_selection_end_setter_function)]
    selection_end: (),
    #[webapi(accessor_property, getter = text_control_selection_direction_getter_function, setter = text_control_selection_direction_setter_function)]
    selection_direction: (),
    #[webapi(method, length = 0, callback = control_check_validity_callback)]
    check_validity: (),
    #[webapi(method, length = 0, callback = control_report_validity_callback)]
    report_validity: (),
    #[webapi(method, length = 0, callback = text_control_select_callback)]
    select: (),
    #[webapi(method, length = 1, callback = control_set_custom_validity_callback)]
    set_custom_validity: (),
    #[webapi(method, length = 1, callback = text_control_set_range_text_callback)]
    set_range_text: (),
    #[webapi(method, length = 2, callback = text_control_set_selection_range_callback)]
    set_selection_range: (),
    #[webapi(method = "createValueRange", length = 2, callback = textarea_stub_method)]
    create_value_range: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLOptGroupElement, enumerable)]
pub(super) struct HtmlOptGroupElementDisabledPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = optgroup_disabled_getter_function,
        setter = optgroup_disabled_setter_function
    )]
    disabled: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLOptGroupElement, enumerable)]
pub(super) struct HtmlOptGroupElementLabelPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = html_label_getter_function,
        setter = dom_string_reflection_setter_function,
        setter_data = DomStringReflection::OptgroupLabel
    )]
    label: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLFieldSetElement, enumerable, receiver)]
pub(super) struct HtmlFieldSetElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = fieldset_disabled_getter_function, setter = fieldset_disabled_setter_function)]
    disabled: (),
    #[webapi(accessor_property, getter = form_associated_form_getter_function)]
    form: (),
    #[webapi(accessor_property = "name", getter = html_name_getter_function, setter = html_name_setter_function, setter_data = ElementReflectionInterface::HtmlFieldSetElement)]
    name: (),
    #[webapi(accessor_property = "type", getter = fieldset_type_getter_function)]
    type_: (),
    #[webapi(accessor_property, getter = fieldset_elements_getter_function)]
    elements: (),
    #[webapi(accessor_property, getter = control_will_validate_getter_function)]
    will_validate: (),
    #[webapi(accessor_property, getter = control_validity_getter_function)]
    validity: (),
    #[webapi(accessor_property, getter = control_validation_message_getter_function)]
    validation_message: (),
    #[webapi(method, length = 0, callback = control_check_validity_callback)]
    check_validity: (),
    #[webapi(method, length = 0, callback = control_report_validity_callback)]
    report_validity: (),
    #[webapi(method, length = 1, callback = control_set_custom_validity_callback)]
    set_custom_validity: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLMeterElement, enumerable, receiver)]
pub(super) struct HtmlMeterElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = meter_value_getter_function, setter = meter_value_setter_function)]
    value: (),
    #[webapi(accessor_property, getter = meter_min_getter_function, setter = meter_min_setter_function)]
    min: (),
    #[webapi(accessor_property, getter = meter_max_getter_function, setter = meter_max_setter_function)]
    max: (),
    #[webapi(accessor_property, getter = meter_low_getter_function, setter = meter_low_setter_function)]
    low: (),
    #[webapi(accessor_property, getter = meter_high_getter_function, setter = meter_high_setter_function)]
    high: (),
    #[webapi(accessor_property, getter = meter_optimum_getter_function, setter = meter_optimum_setter_function)]
    optimum: (),
    #[webapi(accessor_property, getter = control_labels_getter_function)]
    labels: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLProgressElement, enumerable, receiver)]
pub(super) struct HtmlProgressElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = progress_value_getter_function, setter = progress_value_setter_function)]
    value: (),
    #[webapi(accessor_property, getter = progress_max_getter_function, setter = progress_max_setter_function)]
    max: (),
    #[webapi(accessor_property, getter = progress_position_getter_function)]
    position: (),
    #[webapi(accessor_property, getter = control_labels_getter_function)]
    labels: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLLegendElement, enumerable, receiver)]
pub(super) struct HtmlLegendElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = legend_form_getter_function)]
    form: (),
    #[webapi(accessor_property = "align", getter = html_align_getter_function, setter = html_align_setter_function, setter_data = ElementReflectionInterface::HtmlLegendElement)]
    align: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLOptionElement, enumerable, receiver)]
pub(super) struct HtmlOptionElementCompositePrototypeDeclaration {
    #[webapi(accessor_property, getter = option_disabled_getter_function, setter = option_disabled_setter_function)]
    disabled: (),
    #[webapi(accessor_property, getter = option_form_getter_function)]
    form: (),
    #[webapi(accessor_property, getter = option_label_getter_function, setter = option_label_setter_function)]
    label: (),
    #[webapi(accessor_property, getter = option_default_selected_getter_function, setter = option_default_selected_setter_function)]
    default_selected: (),
    #[webapi(accessor_property, getter = option_selected_getter_function, setter = option_selected_setter_function)]
    selected: (),
    #[webapi(accessor_property, getter = option_value_getter_function, setter = option_value_setter_function)]
    value: (),
    #[webapi(accessor_property, getter = option_text_getter_function, setter = option_text_setter_function)]
    text: (),
    #[webapi(accessor_property, getter = option_index_getter_function)]
    index: (),
}
