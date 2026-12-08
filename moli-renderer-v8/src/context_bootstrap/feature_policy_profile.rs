use crate::{
    fingerprint_profile,
    util::{get_private_value, throw_type_error, v8_string},
    web_api_interfaces,
};
use serde_json::Value;

pub(crate) const ORIGIN_SLOT: &str = "__moliFeaturePolicyOrigin";

/// 读取 Huaibao 的功能列表；参数为当前作用域、原生 receiver 和字段名，返回字符串数组，缺失时为空；不得把 JSON 字段名当成功能名。
fn features(
    scope: &mut v8::PinScope<'_, '_>,
    receiver: v8::Local<'_, v8::Object>,
    field: &str,
) -> Vec<String> {
    let Some(profile) = fingerprint_profile::for_object(scope, receiver) else {
        return Vec::new();
    };
    match profile
        .section("featurePolicy")
        .and_then(|policy| policy.get(field))
    {
        Some(Value::String(list)) => list
            .split(',')
            .filter(|item| !item.is_empty())
            .map(str::to_owned)
            .collect(),
        Some(Value::Array(list)) => list
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        _ => Vec::new(),
    }
}

/// 校验 FeaturePolicy 的原生实例；参数为作用域和 receiver，返回合法性，非法时抛 TypeError；公开原型和作者伪造对象没有权限。
fn receiver<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> bool {
    if web_api_interfaces::FeaturePolicy::is_instance(scope, object) {
        true
    } else {
        throw_type_error(scope, "Illegal invocation");
        false
    }
}

/// 返回单个方法对应的列表；参数为作用域、调用参数、返回槽及列表字段，无 Rust 返回值；非法实例抛 TypeError，缺失列表返回空数组。
fn list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    field: &str,
) {
    if !receiver(scope, args.this()) {
        return;
    }
    let items = features(scope, args.this(), field);
    let items: Vec<v8::Local<'s, v8::Value>> = items
        .iter()
        .filter_map(|item| v8_string(scope, item).map(Into::into))
        .collect();
    rv.set(v8::Array::new_with_elements(scope, &items).into());
}

/// 读取已允许功能；参数为 V8 回调输入/返回槽，无 Rust 返回值；非法 receiver 抛错，每次返回独立数组。
pub(crate) fn allowed_features<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    list(scope, args, rv, "allowedFeatures");
}

/// 读取全部功能；参数为 V8 回调输入/返回槽，无 Rust 返回值；非法 receiver 抛错，每次返回独立数组。
pub(crate) fn all_features<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    list(scope, args, rv, "features");
}

/// 转换必需功能名；参数为作用域和调用输入，返回名称或 None；缺参/字符串转换失败保留 JS 异常，调用方先校验 receiver。
fn feature_name(
    scope: &mut v8::PinScope<'_, '_>,
    args: &v8::FunctionCallbackArguments<'_>,
) -> Option<String> {
    if args.length() == 0 {
        throw_type_error(scope, "1 argument required");
        return None;
    }
    args.get(0)
        .to_string(scope)
        .map(|name| name.to_rust_string_lossy(scope))
}

/// 按 Huaibao 源码读取 allowlist；参数为回调输入/返回槽，无 Rust 返回值；非法调用抛错，未知功能返回空数组，origin 来自创建时文档而非当前调用 Realm。
pub(crate) fn get_allowlist<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !receiver(scope, args.this()) {
        return;
    }
    let Some(name) = feature_name(scope, &args) else {
        return;
    };
    if !features(scope, args.this(), "features")
        .iter()
        .any(|feature| feature == &name)
    {
        rv.set(v8::Array::new(scope, 0).into());
        return;
    }
    let origin = if wildcard(&name) {
        Some("*".to_owned())
    } else {
        get_private_value(scope, args.this(), ORIGIN_SLOT)
            .and_then(|value| value.to_string(scope))
            .map(|value| value.to_rust_string_lossy(scope))
    };
    let items: Vec<v8::Local<'s, v8::Value>> = origin
        .iter()
        .filter_map(|item| v8_string(scope, item).map(Into::into))
        .collect();
    rv.set(v8::Array::new_with_elements(scope, &items).into());
}

/// 返回功能是否允许；参数为功能名及可选 origin 的回调输入，返回布尔值到槽；非法 receiver/缺参抛错，不改变文档权限状态。
pub(crate) fn allows_feature<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !receiver(scope, args.this()) {
        return;
    }
    let Some(name) = feature_name(scope, &args) else {
        return;
    };
    let mut allowed = features(scope, args.this(), "allowedFeatures")
        .iter()
        .any(|feature| feature == &name);
    if allowed && args.length() > 1 {
        let Some(origin) = args
            .get(1)
            .to_string(scope)
            .map(|value| value.to_rust_string_lossy(scope))
        else {
            return;
        };
        let own_origin = get_private_value(scope, args.this(), ORIGIN_SLOT)
            .and_then(|value| value.to_string(scope))
            .map(|value| value.to_rust_string_lossy(scope));
        allowed = wildcard(&name) || own_origin.as_deref() == Some(origin.as_str());
    }
    rv.set_bool(allowed);
}

/// 判断源码中默认通配的功能；参数为功能名称，返回布尔值，无错误；与 Huaibao getAllowlistForFeature 保持相同集合。
fn wildcard(name: &str) -> bool {
    [
        "storage-access",
        "gamepad",
        "browsing-topics",
        "picture-in-picture",
        "join-ad-interest-group",
        "ch-save-data",
        "shared-storage",
        "sync-xhr",
        "unload",
        "ch-ua-platform",
        "shared-storage-select-url",
        "interest-cohort",
        "ch-ua-mobile",
        "ch-ua",
        "run-ad-auction",
        "private-aggregation",
        "attribution-reporting",
    ]
    .contains(&name)
}
