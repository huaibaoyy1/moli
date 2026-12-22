use crate::util::{get_private_value, set_private_value, throw_type_error};
use moli_webapi_declare::{bulk_receiver_ok, v8};

mod shell_declarations;

/// 按声明安装占位成员，`scope` 与 `template` 属于当前 Isolate，不改写现有对象。
pub(super) fn install_bulk_surface_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface: &str,
) {
    shell_declarations::install(scope, template, interface);
}

fn callback_key(scope: &mut v8::PinScope<'_, '_>, args: &v8::FunctionCallbackArguments<'_>) -> String {
    args.data().to_rust_string_lossy(scope)
}

fn bulk_value_slot(key: &str) -> String {
    format!("__moliBulkValue:{key}")
}

fn bulk_default<'s>(scope: &mut v8::PinScope<'s, '_>, key: &str) -> v8::Local<'s, v8::Value> {
    // 同时支持配置覆盖的两项：`document.pictureInPictureEnabled` 与 `navigator.cpuPerformance`。
    if key == "Document::pictureInPictureEnabled" {
        return crate::fingerprint_profile::field(scope, "document", "pictureInPictureEnabled").unwrap_or_else(|| v8::Boolean::new(scope, true).into());
    }
    if key == "Navigator::cpuPerformance" {
        return crate::fingerprint_profile::field(scope, "navigator", "cpuPerformance").unwrap_or_else(|| v8::Integer::new(scope, 2).into());
    }
    if key.ends_with("::label") || key == "PerformanceServerTiming::description" {
        v8::String::empty(scope).into()
    } else {
        v8::null(scope).into()
    }
}

/// 合法占位调用返回 undefined，有实际行为的 SVG 成员除外；无效 receiver 抛 TypeError。
pub(crate) fn bulk_method_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s>) {
    if !bulk_receiver_ok(scope, &args) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let key = callback_key(scope, &args);
    if super::svg_runtime::call_reflected(scope, &args, &mut rv, &key) { return; }
    rv.set(v8::undefined(scope).into());
}

/// 读取挂在合法 receiver 的占位值或默认值，无效 receiver 抛 TypeError。
pub(crate) fn bulk_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s>) {
    if !bulk_receiver_ok(scope, &args) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let key = callback_key(scope, &args);
    let value = get_private_value(scope, args.this(), &bulk_value_slot(&key)).or_else(|| super::svg_runtime::get_reflected(scope, args.this(), &key)).unwrap_or_else(|| bulk_default(scope, &key));
    rv.set(value);
}

/// 把首个参数保存在合法 receiver 的占位槽，无返回值，无效 receiver 抛 TypeError。
pub(crate) fn bulk_setter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s>) {
    if !bulk_receiver_ok(scope, &args) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let key = callback_key(scope, &args);
    if super::svg_runtime::set_reflected(scope, args.this(), &key, args.get(0)) { return; }
    set_private_value(scope, args.this(), &bulk_value_slot(&key), args.get(0));
}
