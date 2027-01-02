use crate::{
    fingerprint_profile,
    native_bridge::node_runtime_and_handle_from_object_or_detached,
    permissions_policy::DocumentPermissionsPolicy,
    util::{get_private_value, throw_type_error, v8_string},
    web_api_interfaces,
};
use serde_json::Value;

/// 功能策略对象所属的文档或 iframe 元素；每次查询都按它当前的策略计算。
pub(crate) const OWNER_SLOT: &str = "__moliFeaturePolicyOwner";

/// Chrome 154 顶层同源文档的功能名，顺序与浏览器一致；没有 `featurePolicy` 配置时两个列表都使用它。
const DEFAULT_FEATURES: &[&str] = &["geolocation", "ch-ua-full-version-list", "cross-origin-isolated", "screen-wake-lock", "on-device-speech-recognition", "translator", "publickey-credentials-get", "ch-ua-arch", "compute-pressure", "ch-prefers-reduced-transparency", "deferred-fetch", "usb", "ch-save-data", "publickey-credentials-create", "deferred-fetch-minimal", "ch-downlink", "ch-ua-form-factors", "otp-credentials", "payment", "ch-ua", "ch-ua-model", "ch-ect", "autoplay", "camera", "language-detector", "private-state-token-issuance", "digital-credentials-get", "accelerometer", "ch-ua-platform-version", "idle-detection", "language-model", "interest-cohort", "ch-viewport-height", "captured-surface-control", "local-fonts", "ch-ua-platform", "midi", "ch-ua-full-version", "xr-spatial-tracking", "clipboard-read", "gamepad", "display-capture", "keyboard-map", "aria-notify", "local-network", "ch-ua-high-entropy-values", "ch-width", "ch-prefers-reduced-motion", "browsing-topics", "encrypted-media", "local-network-access", "gyroscope", "serial", "ch-rtt", "ch-ua-mobile", "window-management", "unload", "ch-dpr", "ch-prefers-color-scheme", "ch-ua-wow64", "fullscreen", "identity-credentials-get", "private-state-token-redemption", "hid", "summarizer", "ch-ua-bitness", "storage-access", "sync-xhr", "ch-device-memory", "ch-viewport-width", "picture-in-picture", "loopback-network", "magnetometer", "clipboard-write", "microphone"];

/// 读取 Huaibao 的功能列表；参数为当前作用域、原生 receiver 和字段名，返回字符串数组，缺失时为空；不得把 JSON 字段名当成功能名。
fn features(
    scope: &mut v8::PinScope<'_, '_>,
    receiver: v8::Local<'_, v8::Object>,
    field: &str,
) -> Vec<String> {
    let profile = fingerprint_profile::for_object(scope, receiver);
    let Some(policy) = profile.as_ref().and_then(|profile| profile.section("featurePolicy")) else {
        return DEFAULT_FEATURES.iter().map(|name| (*name).to_owned()).collect();
    };
    match policy.get(field) {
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

/// 对象所属文档或元素的策略，以及代表“自己”的来源；所属对象已失效时按默认策略处理。
fn policy<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> (DocumentPermissionsPolicy, url::Origin) {
    get_private_value(scope, receiver, OWNER_SLOT)
        .and_then(|owner| v8::Local::<v8::Object>::try_from(owner).ok())
        .and_then(|owner| node_runtime_and_handle_from_object_or_detached(scope, owner).ok())
        // SAFETY: 运行时指针属于 owner 的文档，在本次回调内有效且只读。
        .map(|(runtime, handle)| unsafe { &*runtime }.permissions_policy_for_feature_policy_owner(handle))
        .unwrap_or_else(|| (DocumentPermissionsPolicy::default(), url::Origin::new_opaque()))
}

/// 校验 PermissionsPolicy（别名 `FeaturePolicy`）的原生实例；参数为作用域和 receiver，返回合法性，非法时抛 TypeError；公开原型和作者伪造对象没有权限。
fn receiver<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> bool {
    if web_api_interfaces::PermissionsPolicy::is_instance(scope, object) {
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
    let mut items = features(scope, args.this(), field);
    if field == "allowedFeatures" {
        let (policy, _) = policy(scope, args.this());
        items.retain(|feature| policy.allows(feature));
    }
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
        throw_type_error(scope, "1 argument required, but only 0 present.");
        return None;
    }
    args.get(0)
        .to_string(scope)
        .map(|name| name.to_rust_string_lossy(scope))
}

/// 按 Huaibao 源码读取 allowlist；参数为回调输入/返回槽，无 Rust 返回值；非法调用抛错，未知功能返回空数组，名单按所属文档或元素当前的策略计算。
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
    let (policy, own) = policy(scope, args.this());
    let items: Vec<v8::Local<'s, v8::Value>> = policy
        .allowlist(&name, &own)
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
    let origin = args.get(1);
    let origin = if origin.is_undefined() {
        None
    } else {
        let Some(origin) = origin.to_string(scope) else {
            return;
        };
        let origin = origin.to_rust_string_lossy(scope);
        Some(url::Url::parse(&origin).map_or_else(|_| url::Origin::new_opaque(), |url| url.origin()))
    };
    // 问别的来源时只看功能是否存在，当前文档自己不能用也可能给了对方。
    let field = if origin.is_some() { "features" } else { "allowedFeatures" };
    let known = features(scope, args.this(), field)
        .iter()
        .any(|feature| feature == &name);
    let (policy, own) = policy(scope, args.this());
    rv.set_bool(
        known
            && match origin {
                Some(origin) => policy.allows_origin(&name, &origin, &own),
                None => policy.allows(&name),
            },
    );
}
