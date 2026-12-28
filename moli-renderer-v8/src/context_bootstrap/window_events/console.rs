use super::*;
use crate::util::{get_private_value, v8str};

/// 构建Window console；参数为当前Realm，返回标准顺序的命名空间；绑定失败传播，方法不要求console实例receiver。
pub(in crate::context_bootstrap) fn build_window_console_object<'s>(scope: &mut v8::PinScope<'s, '_>) -> anyhow::Result<v8::Local<'s, v8::Object>> {
    crate::context_bootstrap::shared::build_console_object(scope, console_method_callback, true)
}

/// 执行console原生转发；参数为当前作用域、命令索引及原始参数，返回原生结果；转换/原生异常保留，日志快照与Error堆栈隔离沿用原处理。
fn console_method_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(name) = crate::context_bootstrap::shared::console_method_name(scope, &args) else { return; };
    if name == "assert" && args.get(0).boolean_value(scope) { rv.set_undefined(); return; }
    if matches!(name, "debug" | "error" | "info" | "log" | "warn" | "dir" | "dirxml" | "table" | "trace" | "group" | "groupCollapsed" | "assert") { append_console_message(scope, &args, name); }
    if let Some(value) = call_original_console_method(scope, &args, name) {
        rv.set(value);
        #[cfg(not(feature = "devtools-protocol"))]
        crate::context_bootstrap::observe_console_arguments(scope, &args, name);
    }
}

/// 调用启动时保存的V8 console；参数为作用域、原始参数和固定方法名，返回原生值或None；异常保持pending，调用Error栈时禁止运行页面prepareStackTrace钩子。
fn call_original_console_method<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, name: &'static str) -> Option<v8::Local<'s, v8::Value>> {
    let global = scope.get_current_context().global(scope);
    let original = get_private_value(scope, global, WINDOW_ORIGINAL_CONSOLE_SLOT).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())?;
    let method = original.get(scope, v8str(scope, name).into()).and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())?;
    let values: Vec<_> = (0..args.length()).map(|index| args.get(index)).collect();
    let suppress = values.iter().any(|value| value.is_native_error()) && error_prepare_stack_trace_has_page_hook(scope);
    if suppress { scope.set_prepare_stack_trace_callback(inspector_console_stack_without_page_hook); }
    let result = method.call(scope, original.into(), &values);
    if suppress { scope.clear_prepare_stack_trace_callback(); }
    result
}

/// 网页是否设置了 `Error.prepareStackTrace`；只看描述符，不触发访问器或代理。
pub(crate) fn error_prepare_stack_trace_has_page_hook(scope: &mut v8::PinScope<'_, '_>) -> bool {
    let global = scope.get_current_context().global(scope);
    let Some(descriptor) = own_property_descriptor(scope, global, "Error") else {
        return false;
    };
    // Inspect descriptor data, never the property itself. Looking for a page
    // hook must not invoke an Error/prepareStackTrace accessor or Proxy trap.
    if own_descriptor_value(scope, descriptor, "get").is_some_and(|v| v.is_function()) {
        return true;
    }
    let Some(error) = own_descriptor_value(scope, descriptor, "value")
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    else {
        return false;
    };
    if error.is_proxy() {
        return true;
    }
    let Some(descriptor) = own_property_descriptor(scope, error, "prepareStackTrace") else {
        return false;
    };
    ["value", "get"].into_iter().any(|key| {
        own_descriptor_value(scope, descriptor, key).is_some_and(|value| value.is_function())
    })
}

fn own_property_descriptor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &'static str,
) -> Option<v8::Local<'s, v8::Object>> {
    object
        .get_own_property_descriptor(scope, v8str(scope, name).into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

fn own_descriptor_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    descriptor: v8::Local<'s, v8::Object>,
    name: &'static str,
) -> Option<v8::Local<'s, v8::Value>> {
    let key = v8str(scope, name);
    if descriptor.has_own_property(scope, key.into()) != Some(true) {
        return None;
    }
    descriptor.get(scope, key.into())
}

fn inspector_console_stack_without_page_hook<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _error: v8::Local<'s, v8::Value>,
    _sites: v8::Local<'s, v8::Array>,
) -> v8::Local<'s, v8::Value> {
    v8::String::empty(scope).into()
}
