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
    if args.is_construct_call() { moli_v8_util::throw_type_error_with_detail(scope, MESSAGE, MESSAGE); } else if let Some(message) = v8_string(scope, MESSAGE) {
        // Chrome 对所有经绑定层抛出的 TypeError 都把 message 写成可枚举属性。
        let error = moli_v8_util::type_error(scope, message);
        if let Ok(object) = v8::Local::<v8::Object>::try_from(error) { let _ = object.define_own_property(scope, v8str(scope, "message").into(), message.into(), v8::PropertyAttribute::NONE); }
        scope.throw_exception(error);
    }
}

/// 数据类与音频节点接口的构造入口：误用时按 Chrome 报错，由 `data_objects` 构造；仍未实现的抛 NotSupportedError；函数 data 必须是接口名。
pub(in crate::context_bootstrap) fn unsupported_constructor_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let interface = args.data().to_rust_string_lossy(scope);
    // 这三个是 HTML 元素构造器：不能 new 出实例，但直接调用时按可构造接口报错。
    if !args.is_construct_call() && matches!(interface.as_str(), "HTMLFencedFrameElement" | "HTMLGeolocationElement" | "HTMLSelectedContentElement") {
        moli_webapi_declare::throw_constructor_misuse(scope, &args, &interface);
        return;
    }
    if moli_webapi_declare::required_constructor_arguments(&interface).is_none() { return illegal_constructor_callback(scope, args, rv); }
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, &interface) { return; }
    if super::data_objects::construct(scope, &args, &mut rv, &interface) { return; }
    crate::context_bootstrap::throw_dom_exception_value(scope, "This constructor is not implemented yet.", "NotSupportedError");
}
