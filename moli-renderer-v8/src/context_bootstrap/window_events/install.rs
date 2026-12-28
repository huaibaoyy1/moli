use super::WINDOW_EVENT_HANDLER_PROPERTIES;
use super::accessors::{window_event_handler_getter_function, window_event_handler_setter_function};
use crate::definitions::define_function_accessor_property;
use crate::util::{get_private_value, set_private_value, v8str};
use moli_webapi_declare::WebApiObject;

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "Window")]
struct WindowGlobalEventHandlerAccessorsDeclaration {
    #[webapi(
        accessor_property,
        getter = window_event_handler_getter_function,
        setter = window_event_handler_setter_function,
        data = v8str(scope, "onmessageerror"),
        enumerable
    )]
    onmessageerror: (),

    #[webapi(
        accessor_property,
        getter = window_event_handler_getter_function,
        setter = window_event_handler_setter_function,
        data = v8str(scope, "onerror"),
        enumerable
    )]
    onerror: (),

    #[webapi(
        accessor_property,
        getter = window_event_handler_getter_function,
        setter = window_event_handler_setter_function,
        data = v8str(scope, "onunhandledrejection"),
        enumerable
    )]
    onunhandledrejection: (),

    #[webapi(
        accessor_property,
        getter = window_event_handler_getter_function,
        setter = window_event_handler_setter_function,
        data = v8str(scope, "onrejectionhandled"),
        enumerable
    )]
    onrejectionhandled: (),
}

pub(in crate::context_bootstrap) fn install_window_global_accessors<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) {
    WindowGlobalEventHandlerAccessorsDeclaration::default()
        .initialize(scope, global)
        .expect("Window global event handler accessors declaration should initialize");
    for name in WINDOW_EVENT_HANDLER_PROPERTIES {
        if matches!(
            *name,
            "onerror" | "onunhandledrejection" | "onrejectionhandled"
        ) {
            continue;
        }
        let data = v8str(scope, name).into();
        define_function_accessor_property(
            scope,
            global,
            name,
            window_event_handler_getter_function,
            Some(data),
            window_event_handler_setter_function,
            Some(data),
            v8::PropertyAttribute::NONE,
        )
        .expect("Window event handler accessor should initialize");
    }
}

/// 自行维护监听列表的窗口（弹窗、未接入文档的 iframe）的 `on*` 私有槽。
fn standalone_window_handler_slot(name: &str) -> String {
    format!("__moliStandaloneWindowHandler:{name}")
}

/// 给自行维护监听列表的窗口安装 `on*` 访问器；`window` 须已登记监听列表槽。
pub(crate) fn install_standalone_window_event_handlers<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) {
    for name in WINDOW_EVENT_HANDLER_PROPERTIES {
        let data = v8str(scope, name).into();
        if let Err(error) = define_function_accessor_property(
            scope,
            window,
            name,
            standalone_window_handler_getter,
            Some(data),
            standalone_window_handler_setter,
            Some(data),
            v8::PropertyAttribute::NONE,
        ) {
            tracing::warn!(%error, name, "failed to install standalone Window event handler");
        }
    }
}

/// 文档被替换时清空该窗口的全部 `on*` 处理函数。
pub(crate) fn clear_standalone_window_event_handlers<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) {
    let null = v8::null(scope).into();
    for name in WINDOW_EVENT_HANDLER_PROPERTIES {
        set_private_value(scope, window, &standalone_window_handler_slot(name), null);
    }
}

fn standalone_window_handler_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !crate::web_api_interfaces::Window::is_instance(scope, args.this()) {
        crate::webidl::throw_type_error(scope, "Illegal invocation");
        return;
    }
    let slot = standalone_window_handler_slot(&args.data().to_rust_string_lossy(scope));
    rv.set(get_private_value(scope, args.this(), &slot).unwrap_or_else(|| v8::null(scope).into()));
}

fn standalone_window_handler_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !crate::web_api_interfaces::Window::is_instance(scope, args.this()) {
        crate::webidl::throw_type_error(scope, "Illegal invocation");
        return;
    }
    let name = args.data().to_rust_string_lossy(scope);
    let event_type = crate::native_bridge::element::handler_event_type(&name).unwrap_or(&name);
    let slot = standalone_window_handler_slot(&name);
    crate::context_bootstrap::set_event_handler_attribute(scope, args.this(), &slot, event_type, args.get(0));
}
