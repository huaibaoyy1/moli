use super::super::media_queries::install_simple_event_target_methods;
use super::*;

pub(in crate::context_bootstrap) fn event_target_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let target = args.this();
    install_simple_event_target_methods(scope, target, "__moliEventTargetListeners", false);
    rv.set(target.into());
}

pub(in crate::context_bootstrap) fn xpath_evaluator_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    rv.set(args.this().into());
}

/// 不可构造接口的共用入口：`new X()` 由传播回调补上接口名前缀，直接调用 `X()` 没有前缀，与 Chrome 一致。
pub(in crate::context_bootstrap) fn illegal_constructor_callback(scope: &mut v8::PinScope<'_, '_>, args: v8::FunctionCallbackArguments<'_>, _rv: v8::ReturnValue<'_, v8::Value>) {
    const MESSAGE: &str = "Illegal constructor";
    if args.is_construct_call() { moli_v8_util::throw_type_error_with_detail(scope, MESSAGE, MESSAGE); } else { throw_type_error(scope, MESSAGE); }
}

/// 尚未实现构造行为的接口：误用时按 Chrome 报错，用法正确时抛 NotSupportedError；函数 data 必须是接口名。
pub(in crate::context_bootstrap) fn unsupported_constructor_callback(scope: &mut v8::PinScope<'_, '_>, args: v8::FunctionCallbackArguments<'_>, rv: v8::ReturnValue<'_, v8::Value>) {
    let interface = args.data().to_rust_string_lossy(scope);
    if moli_webapi_declare::required_constructor_arguments(&interface).is_none() { return illegal_constructor_callback(scope, args, rv); }
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, &interface) { return; }
    crate::context_bootstrap::throw_dom_exception_value(scope, "This constructor is not implemented yet.", "NotSupportedError");
}
