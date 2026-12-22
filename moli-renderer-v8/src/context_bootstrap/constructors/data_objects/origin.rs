//! `Origin`：没有保存序列化来源的实例即不透明来源，只与自身同源。

use super::*;

const SERIALIZED: &str = "Origin::serialized";

/// 用序列化来源创建实例，`"null"` 表示不透明。
fn initialize_origin<'s>(scope: &mut v8::PinScope<'s, '_>, origin: v8::Local<'s, v8::Object>, serialized: &str) {
    if serialized == "null" { return; }
    let serialized = text_value(scope, serialized);
    set_bulk_value(scope, origin, SERIALIZED, serialized);
    let opaque = v8::Boolean::new(scope, false);
    set_bulk_value(scope, origin, "Origin::opaque", opaque.into());
}

/// `Origin.from(value)`：接受地址字符串、`Origin`、`URL`、`Window` 与超链接元素。
pub(in crate::context_bootstrap) fn origin_from_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !require_arguments(scope, &args, 1) { return; }
    let value = args.get(0);
    let serialized = if value.is_string() {
        match url::Url::parse(&value.to_rust_string_lossy(scope)) {
            Ok(url) => moli_url::origin_ascii_serialization(&url),
            Err(_) => { throw_type_error(scope, "The string provided cannot be parsed as a serialized URL."); return }
        }
    } else {
        let source = v8::Local::<v8::Object>::try_from(value).ok();
        let source = source.filter(|source| web_api_interfaces::Origin::is_instance(scope, *source) || web_api_interfaces::URL::is_instance(scope, *source) || web_api_interfaces::Window::is_instance(scope, *source) || web_api_interfaces::HTMLAnchorElement::is_instance(scope, *source) || web_api_interfaces::HTMLAreaElement::is_instance(scope, *source));
        let Some(source) = source else { throw_type_error(scope, "An origin cannot be extracted from the given parameter."); return };
        if web_api_interfaces::Origin::is_instance(scope, source) { rv.set(source.into()); return; }
        let Some(origin) = source.get(scope, v8str(scope, "origin").into()) else { return };
        origin.to_rust_string_lossy(scope)
    };
    let Some(origin) = new_interface_object(scope, "Origin") else { return };
    initialize_origin(scope, origin, &serialized);
    rv.set(origin.into());
}

/// `isSameOrigin` 与 `isSameSite`。
pub(super) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    if !require_arguments(scope, args, 1) { return None; }
    let other = v8::Local::<v8::Object>::try_from(args.get(0)).ok().filter(|other| web_api_interfaces::Origin::is_instance(scope, *other));
    let Some(other) = other else { throw_type_error(scope, "parameter 1 is not of type 'Origin'."); return None };
    let this = args.this();
    let left = bulk_value(scope, this, SERIALIZED).map(|value| value.to_rust_string_lossy(scope));
    let right = bulk_value(scope, other, SERIALIZED).map(|value| value.to_rust_string_lossy(scope));
    let same = match (left, right) {
        (Some(left), Some(right)) => left == right || (method == "isSameSite" && url::Url::parse(&left).ok().zip(url::Url::parse(&right).ok()).is_some_and(|(left, right)| moli_site::same_site_urls(&left, &right, true))),
        (None, None) => this.strict_equals(other.into()),
        _ => false,
    };
    Some(v8::Boolean::new(scope, same).into())
}
