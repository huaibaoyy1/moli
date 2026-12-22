use super::*;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ShadowRoot, receiver)]
pub(super) struct ShadowRootPrototypeReflectionDeclaration {
    #[webapi(accessor_property, enumerable, getter = shadow_root_mode_getter_function)]
    mode: (),
    #[webapi(accessor_property, enumerable, getter = shadow_root_host_getter_function)]
    host: (),
    #[webapi(accessor_property, enumerable, getter = shadow_root_onslotchange_getter, setter = shadow_root_onslotchange_setter, data = v8str(scope, "onslotchange"))]
    onslotchange: (),
    #[webapi(
        accessor_property = "innerHTML",
        enumerable,
        getter = node_inner_html_getter_function,
        setter = node_inner_html_setter_function
    )]
    inner_html: (),
    #[webapi(
        accessor_property = "delegatesFocus",
        enumerable,
        getter = shadow_root_delegates_focus_getter_function
    )]
    delegates_focus: (),
    #[webapi(
        accessor_property = "slotAssignment",
        enumerable,
        getter = shadow_root_slot_assignment_getter_function
    )]
    slot_assignment: (),
    #[webapi(
        accessor_property,
        enumerable,
        getter = shadow_root_serializable_getter_function
    )]
    serializable: (),
    #[webapi(accessor_property, enumerable, getter = shadow_root_clonable_getter_function)]
    clonable: (),
    #[webapi(
        accessor_property = "activeElement",
        enumerable,
        getter = shadow_root_active_element_getter_function
    )]
    active_element: (),
    #[webapi(
        accessor_property = "styleSheets",
        enumerable,
        getter = shadow_root_style_sheets_getter_function
    )]
    style_sheets: (),
    #[webapi(
        accessor_property = "pointerLockElement",
        enumerable,
        getter = shadow_root_pointer_lock_element_getter
    )]
    pointer_lock_element: (),
    #[webapi(
        accessor_property = "fullscreenElement",
        enumerable,
        getter = shadow_root_fullscreen_element_getter,
        setter = shadow_root_fullscreen_element_setter
    )]
    fullscreen_element: (),
    #[webapi(
        accessor_property = "adoptedStyleSheets",
        enumerable,
        getter = shadow_root_adopted_style_sheets_getter_function,
        setter = shadow_root_adopted_style_sheets_setter_function
    )]
    adopted_style_sheets: (),
    #[webapi(
        accessor_property = "pictureInPictureElement",
        enumerable,
        getter = shadow_root_picture_in_picture_element_getter
    )]
    picture_in_picture_element: (),
    #[webapi(
        accessor_property = "customElementRegistry",
        enumerable,
        getter = element_custom_element_registry_getter_function
    )]
    custom_element_registry: (),
    #[webapi(
        method = "elementFromPoint",
        enumerable,
        length = 2,
        callback = node_shadow_root_element_from_point_callback
    )]
    element_from_point: (),
    #[webapi(
        method = "elementsFromPoint",
        enumerable,
        length = 2,
        callback = node_shadow_root_elements_from_point_callback
    )]
    elements_from_point: (),
    #[webapi(method, enumerable, callback = shadow_root_get_animations_callback)]
    get_animations: (),
    #[webapi(method = "getHTML", enumerable, callback = node_get_html_callback)]
    get_html: (),
    #[webapi(method = "getSelection", enumerable, callback = shadow_root_get_selection_callback)]
    get_selection: (),
    #[webapi(method = "setHTMLUnsafe", enumerable, length = 1, callback = node_set_html_unsafe_callback)]
    set_html_unsafe: (),
    #[webapi(method = "setHTML", enumerable, length = 1, callback = shadow_root_set_html_callback)]
    set_html: (),
    #[webapi(
        accessor_property = "referenceTarget",
        enumerable,
        getter = shadow_root_reference_target_getter_function,
        setter = shadow_root_reference_target_setter_function
    )]
    reference_target: (),
}

/// 校验 ShadowRoot receiver，供占位成员复用统一的非法调用行为。
/// 参数：`scope` 为 V8 作用域，`receiver` 为 this 对象，`member` 为成员名。
/// 返回：合法 ShadowRoot 返回运行时指针和 DOM 句柄，否则返回 `None`。
/// 异常：receiver 不属于 ShadowRoot 时抛出 WebIDL TypeError。
fn shadow_root_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    member: &str,
) -> Option<(*mut crate::native_bridge::JsContextHost, crate::document_runtime::DomHandle)> {
    let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object_or_detached(scope, receiver) else {
        throw_incompatible_getter_receiver(scope, "ShadowRoot", member);
        return None;
    };
    if !unsafe { &*runtime_ptr }.dom_host().is_shadow_root(handle) {
        throw_incompatible_getter_receiver(scope, "ShadowRoot", member);
        return None;
    }
    Some((runtime_ptr, handle))
}

/// 读取 `ShadowRoot.onslotchange`；未设置时返回 null，非法 receiver 抛 TypeError。
fn shadow_root_onslotchange_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((runtime_ptr, handle)) = shadow_root_receiver(scope, args.this(), "onslotchange") else { return };
    rv.set(event_handler_property_value_for_target(scope, runtime_ptr, crate::document_runtime::EventTargetHandle::Node(handle), args.data()));
}

/// 设置 `ShadowRoot.onslotchange`，与 `addEventListener` 按登记顺序一起触发；非法 receiver 抛 TypeError。
fn shadow_root_onslotchange_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((runtime_ptr, handle)) = shadow_root_receiver(scope, args.this(), "onslotchange") else { return };
    set_event_handler_property_for_target(scope, runtime_ptr, crate::document_runtime::EventTargetHandle::Node(handle), args.data(), args.get(0));
}

/// 为 ShadowRoot 的 pointerLockElement 提供 receiver-safe 空 getter。
/// 参数：`scope`、`args` 和 `rv` 分别为 V8 作用域、回调参数和返回槽。
/// 返回：合法 receiver 返回 `null`。
/// 异常：非法 receiver 抛出 WebIDL TypeError。
fn shadow_root_pointer_lock_element_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if shadow_root_receiver(scope, args.this(), "pointerLockElement").is_some() {
        rv.set_null();
    }
}

/// 为 ShadowRoot 的 fullscreenElement 提供 receiver-safe 空 getter。
/// 参数：`scope`、`args` 和 `rv` 分别为 V8 作用域、回调参数和返回槽。
/// 返回：合法 receiver 返回 `null`。
/// 异常：非法 receiver 抛出 WebIDL TypeError。
fn shadow_root_fullscreen_element_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if shadow_root_receiver(scope, args.this(), "fullscreenElement").is_some() {
        rv.set_null();
    }
}

/// 为 ShadowRoot 的 fullscreenElement 提供 receiver-safe 空 setter。
/// 参数：`scope`、`args` 和 `rv` 分别为 V8 作用域、回调参数和返回槽。
/// 返回：合法 receiver 不产生返回值。
/// 异常：非法 receiver 抛出 WebIDL TypeError。
fn shadow_root_fullscreen_element_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let _ = shadow_root_receiver(scope, args.this(), "fullscreenElement");
}

/// 为 ShadowRoot 的 pictureInPictureElement 提供 receiver-safe 空 getter。
/// 参数：`scope`、`args` 和 `rv` 分别为 V8 作用域、回调参数和返回槽。
/// 返回：合法 receiver 返回 `null`。
/// 异常：非法 receiver 抛出 WebIDL TypeError。
fn shadow_root_picture_in_picture_element_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if shadow_root_receiver(scope, args.this(), "pictureInPictureElement").is_some() {
        rv.set_null();
    }
}

/// 为 ShadowRoot 的 setHTML 提供 receiver-safe 占位 method。
/// 参数：`scope`、`args` 和 `rv` 分别为 V8 作用域、回调参数和返回槽。
/// 返回：合法 receiver 返回 `undefined`，当前不修改 DOM。
/// 异常：非法 receiver 抛出 WebIDL TypeError。
fn shadow_root_set_html_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if shadow_root_receiver(scope, args.this(), "setHTML").is_some() {
        rv.set_undefined();
    }
}

/// 为 ShadowRoot 的 getAnimations 提供 receiver-safe 空结果。
/// 参数：`scope`、`args` 和 `rv` 分别为 V8 作用域、回调参数和返回槽。
/// 返回：合法 receiver 返回空数组。
/// 异常：非法 receiver 抛出 WebIDL TypeError。
fn shadow_root_get_animations_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if shadow_root_receiver(scope, args.this(), "getAnimations").is_some() {
        rv.set(v8::Array::new(scope, 0).into());
    }
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Text)]
pub(super) struct TextPrototypeReflectionDeclaration {
    #[webapi(accessor_property = "assignedSlot", enumerable, getter = slot_assigned_slot_getter_function)]
    assigned_slot: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLSlotElement)]
pub(super) struct HtmlSlotElementPrototypeDeclaration {
    #[webapi(
        accessor_property,
        enumerable,
        getter = slot_name_getter_function,
        setter = slot_name_setter_function
    )]
    name: (),
    #[webapi(method, enumerable, callback = slot_assign_callback)]
    assign: (),
    #[webapi(method = "assignedElements", enumerable, callback = slot_assigned_elements_callback)]
    assigned_elements: (),
    #[webapi(method = "assignedNodes", enumerable, callback = slot_assigned_nodes_callback)]
    assigned_nodes: (),
}

/// 为 HTMLTemplateElement 尚未实现业务语义的 htmlFor 提供 receiver-safe 空实现。
/// 参数：scope、args 和 rv 分别为 V8 作用域、回调参数和返回槽。
/// 返回：合法 receiver 的 getter 返回 undefined，setter 不产生返回值。
/// 异常：receiver 不是 HTMLTemplateElement 时由 receiver helper 抛出 TypeError。
fn template_html_for_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if super::html_element_getter_receiver(scope, args.this(), "HTMLTemplateElement", "htmlFor", "template").is_some() {
        rv.set_undefined();
    }
}

fn template_html_for_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let _ = super::html_element_setter_receiver(scope, args.this(), "HTMLTemplateElement", "htmlFor", "template");
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLTemplateElement, receiver)]
pub(super) struct HtmlTemplateElementPrototypeDeclaration {
    #[webapi(accessor_property, enumerable, getter = template_content_getter_function)]
    content: (),

    #[webapi(
        accessor_property = "shadowRootMode",
        enumerable,
        getter = template_shadow_root_mode_getter_function,
        setter = template_shadow_root_mode_setter_function
    )]
    shadow_root_mode: (),
    #[webapi(
        accessor_property = "shadowRootDelegatesFocus",
        enumerable,
        getter = template_shadow_root_delegates_focus_getter_function,
        setter = template_shadow_root_delegates_focus_setter_function
    )]
    shadow_root_delegates_focus: (),
    #[webapi(
        accessor_property = "shadowRootClonable",
        enumerable,
        getter = template_shadow_root_clonable_getter_function,
        setter = template_shadow_root_clonable_setter_function
    )]
    shadow_root_clonable: (),
    #[webapi(
        accessor_property = "shadowRootSerializable",
        enumerable,
        getter = template_shadow_root_serializable_getter_function,
        setter = template_shadow_root_serializable_setter_function
    )]
    shadow_root_serializable: (),
    #[webapi(
        accessor_property = "shadowRootCustomElementRegistry",
        enumerable,
        getter = template_shadow_root_custom_element_registry_getter_function,
        setter = template_shadow_root_custom_element_registry_setter_function
    )]
    shadow_root_custom_element_registry: (),
    #[webapi(
        accessor_property = "shadowRootSlotAssignment",
        enumerable,
        getter = template_shadow_root_slot_assignment_getter_function,
        setter = template_shadow_root_slot_assignment_setter_function
    )]
    shadow_root_slot_assignment: (),
    #[webapi(accessor_property = "htmlFor", enumerable, getter = template_html_for_getter, setter = template_html_for_setter)]
    html_for: (),
    #[webapi(accessor_property = "shadowRootReferenceTarget", enumerable, getter = shadow_root_reference_target_getter_function, setter = shadow_root_reference_target_setter_function)]
    shadow_root_reference_target: (),
}
