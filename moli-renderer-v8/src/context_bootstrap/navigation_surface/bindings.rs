use super::*;
use super::accessors::{
    history_length_getter_function, history_scroll_restoration_getter_function,
    history_scroll_restoration_setter_function, history_state_getter_function,
    navigation_activation_getter_function, navigation_can_go_back_getter_function,
    navigation_can_go_forward_getter_function, navigation_current_entry_getter_function,
    navigation_transition_getter_function,
};
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::History, enumerable)]
struct HistoryTemplateDeclaration {
    #[webapi(accessor_property, getter = history_length_getter_function)]
    length: (),

    #[webapi(
        accessor_property = "scrollRestoration",
        getter = history_scroll_restoration_getter_function,
        setter = history_scroll_restoration_setter_function
    )]
    scroll_restoration: (),

    #[webapi(accessor_property, getter = history_state_getter_function)]
    state: (),

    #[webapi(method, length = 0, callback = history_back_callback)]
    back: (),

    #[webapi(method, length = 0, callback = history_forward_callback)]
    forward: (),

    #[webapi(method, length = 0, callback = history_go_callback)]
    go: (),

    #[webapi(method, length = 2, callback = history_push_state_callback)]
    push_state: (),

    #[webapi(method, length = 2, callback = history_replace_state_callback)]
    replace_state: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Navigation, enumerable)]
struct NavigationTemplateDeclaration {
    #[webapi(accessor_property = "currentEntry", getter = navigation_current_entry_getter_function)]
    current_entry: (),

    #[webapi(accessor_property, getter = navigation_transition_getter_function)]
    transition: (),

    #[webapi(accessor_property, getter = navigation_activation_getter_function)]
    activation: (),

    #[webapi(accessor_property = "canGoBack", getter = navigation_can_go_back_getter_function)]
    can_go_back: (),

    #[webapi(accessor_property = "canGoForward", getter = navigation_can_go_forward_getter_function)]
    can_go_forward: (),

    #[webapi(accessor_property = "onnavigate", getter = super::super::shared_event_targets::handler_getter, setter = super::super::shared_event_targets::handler_setter, data = crate::util::callback_data_index_value(scope, 0))]
    on_navigate: (),

    #[webapi(accessor_property = "onnavigatesuccess", getter = super::super::shared_event_targets::handler_getter, setter = super::super::shared_event_targets::handler_setter, data = crate::util::callback_data_index_value(scope, 1))]
    on_navigate_success: (),

    #[webapi(accessor_property = "onnavigateerror", getter = super::super::shared_event_targets::handler_getter, setter = super::super::shared_event_targets::handler_setter, data = crate::util::callback_data_index_value(scope, 2))]
    on_navigate_error: (),

    #[webapi(accessor_property = "oncurrententrychange", getter = super::super::shared_event_targets::handler_getter, setter = super::super::shared_event_targets::handler_setter, data = crate::util::callback_data_index_value(scope, 3))]
    on_current_entry_change: (),

    #[webapi(method, length = 0, callback = navigation_back_callback)]
    back: (),

    #[webapi(method, length = 0, callback = navigation_entries_callback)]
    entries: (),

    #[webapi(method, length = 0, callback = navigation_forward_callback)]
    forward: (),

    #[webapi(method, length = 2, callback = navigation_navigate_callback)]
    navigate: (),

    #[webapi(method, length = 0, callback = navigation_reload_callback)]
    reload: (),

    #[webapi(method, length = 1, callback = navigation_traverse_to_callback)]
    traverse_to: (),

    #[webapi(method, length = 1, callback = navigation_update_current_entry_callback)]
    update_current_entry: (),
}

/// 将 History 原型成员按规范顺序写入构造器模板。
///
/// 参数：`scope` 为当前 V8 作用域，`template` 为 History 构造器模板。
/// 返回值：无。
/// 错误：不产生 Rust 错误；模板字段由 derive 在初始化时绑定。
/// 注意事项：成员顺序必须与 History 原生 surface 保持一致。
pub(in crate::context_bootstrap) fn install_history_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    HistoryTemplateDeclaration::initialize_prototype_template(scope, prototype);
}

/// 将 Navigation 原型成员按规范顺序写入构造器模板。
///
/// 参数：`scope` 为当前 V8 作用域，`template` 为 Navigation 构造器模板。
/// 返回值：无。
/// 错误：不产生 Rust 错误；模板字段由 derive 在初始化时绑定。
/// 注意事项：事件处理器访问器复用共享回调，实例监听状态仍由运行时绑定。
pub(in crate::context_bootstrap) fn install_navigation_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    NavigationTemplateDeclaration::initialize_prototype_template(scope, prototype);
}
