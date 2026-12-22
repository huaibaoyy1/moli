//! 可写的 `StylePropertyMap`：元素的 `attributeStyleMap` 与样式规则的 `styleMap`。
//!
//! 读取成员由 `StylePropertyMapReadOnly` 原型提供，写入复用 `CSSStyleDeclaration` 的原生回调。

use super::{map::{STYLE_PROPERTY_MAP_STYLE_SLOT, canonical_map_property_name, style_property_text}, *};
use crate::{context_bootstrap::css_runtime::css_supports_property_value, detached_css_style, web_api_interfaces};

const STYLE_MAP_SLOT: &str = "__moliMutableStyleMap";

/// 值是可重复列表、允许 `append` 的属性。
const APPENDABLE_PROPERTIES: &[&str] = &[
    "animation-composition",
    "animation-delay",
    "animation-direction",
    "animation-duration",
    "animation-fill-mode",
    "animation-iteration-count",
    "animation-name",
    "animation-play-state",
    "animation-range-end",
    "animation-range-start",
    "animation-timeline",
    "animation-timing-function",
    "animation-trigger",
    "background-attachment",
    "background-blend-mode",
    "background-clip",
    "background-image",
    "background-origin",
    "background-size",
    "content",
    "grid-auto-columns",
    "grid-auto-rows",
    "overflow-clip-margin",
    "scroll-timeline-axis",
    "scroll-timeline-name",
    "timeline-scope",
    "timeline-trigger-activation-range-end",
    "timeline-trigger-activation-range-start",
    "timeline-trigger-active-range-end",
    "timeline-trigger-active-range-start",
    "timeline-trigger-name",
    "timeline-trigger-source",
    "transition-behavior",
    "transition-delay",
    "transition-duration",
    "transition-timing-function",
    "view-timeline-axis",
    "view-timeline-inset",
    "view-timeline-name",
];

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::StylePropertyMap)]
struct MutableStylePropertyMapDeclaration<'s> {
    #[webapi(slot = STYLE_PROPERTY_MAP_STYLE_SLOT)]
    style: v8::Local<'s, v8::Object>,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::StylePropertyMap, enumerable, receiver)]
pub(super) struct StylePropertyMapPrototypeDeclaration {
    #[webapi(method, length = 1, callback = append_callback)]
    append: (),
    #[webapi(method, length = 0, callback = clear_callback)]
    clear: (),
    #[webapi(method, length = 1, callback = delete_callback)]
    delete: (),
    #[webapi(method, length = 1, callback = set_callback)]
    set: (),
}

/// 返回 `owner`（元素或样式规则）的可写样式映射，读写都落在 `style` 声明上；同一 `owner` 始终返回同一对象。
pub(crate) fn mutable_style_map<'s>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>, style: v8::Local<'s, v8::Object>) -> v8::Local<'s, v8::Object> {
    if let Some(map) = get_private_object(scope, owner, STYLE_MAP_SLOT) { return map; }
    let map = MutableStylePropertyMapDeclaration::new(style).bind(scope).expect("StylePropertyMap declaration should bind");
    set_private_value(scope, owner, STYLE_MAP_SLOT, map.into());
    map
}

/// `HTMLElement`、`SVGElement`、`MathMLElement` 的 `attributeStyleMap`；接收者不是元素时抛 `Illegal invocation`。
pub(crate) fn attribute_style_map_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let style = native_bridge::node_runtime_and_handle_from_object_or_detached(scope, args.this()).ok()
        .and_then(|(runtime_ptr, handle)| native_bridge::element::style_for_element_handle(scope, runtime_ptr, handle));
    let Some(style) = style else { throw_type_error(scope, "Illegal invocation"); return };
    rv.set(mutable_style_map(scope, args.this(), style).into());
}

/// 以 `style` 为接收者调用原生样式声明回调，返回其结果；页面改写同名方法不影响这里。
fn call_declaration<'s>(scope: &mut v8::PinScope<'s, '_>, style: v8::Local<'s, v8::Object>, callback: impl v8::MapFnTo<v8::FunctionCallback>, args: &[&str]) -> Option<v8::Local<'s, v8::Value>> {
    let function = v8::Function::builder(callback).build(scope)?;
    let args = args.iter().map(|text| v8_string(scope, text).map(Into::into)).collect::<Option<Vec<v8::Local<v8::Value>>>>()?;
    function.call(scope, style.into(), &args)
}

/// 读取 `style` 声明中 `property` 的文本，未声明时为空串。
pub(super) fn declared_value<'s>(scope: &mut v8::PinScope<'s, '_>, style: v8::Local<'s, v8::Object>, property: &str) -> Option<String> {
    call_declaration(scope, style, detached_css_style::style_get_property_value_callback, &[property]).map(|text| text.to_rust_string_lossy(scope))
}

/// 按声明顺序返回 `style` 中的属性名。
pub(super) fn declared_names<'s>(scope: &mut v8::PinScope<'s, '_>, style: v8::Local<'s, v8::Object>) -> Vec<String> {
    let length = call_declaration(scope, style, detached_css_style::style_length_getter_callback, &[]).and_then(|length| length.uint32_value(scope)).unwrap_or(0);
    (0..length).filter_map(|index| call_declaration(scope, style, detached_css_style::style_item_callback, &[&index.to_string()]).map(|name| name.to_rust_string_lossy(scope))).collect()
}

/// 取出接收者的样式声明与规范化后的属性名；缺参数或属性名无效时抛 TypeError，`invalid` 是该方法的错误文案前半段。
fn style_and_property<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, invalid: &str) -> Option<(v8::Local<'s, v8::Object>, String)> {
    if args.length() == 0 { throw_type_error(scope, "1 argument required, but only 0 present."); return None; }
    let style = get_private_object(scope, args.this(), STYLE_PROPERTY_MAP_STYLE_SLOT)?;
    let raw = args.get(0).to_string(scope)?.to_rust_string_lossy(scope);
    let Some(property) = canonical_map_property_name(&raw) else { throw_type_error(scope, &format!("{invalid}: {raw}")); return None };
    Some((style, property))
}

/// 把第二个参数起的值转成文本；没有值、值不适用于 `property` 时抛 TypeError。
fn value_text<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, property: &str) -> Option<String> {
    let mut texts = Vec::new();
    for index in 1..args.length() {
        let value = args.get(index);
        let typed = v8::Local::<v8::Object>::try_from(value).is_ok_and(|value| web_api_interfaces::CSSStyleValue::is_instance(scope, value) && !web_api_interfaces::CSSUnparsedValue::is_instance(scope, value));
        let text = value.to_string(scope)?.to_rust_string_lossy(scope);
        if (typed && property.starts_with("--")) || !css_supports_property_value(property, &text) { texts.clear(); break; }
        texts.push(text);
    }
    if texts.is_empty() || (texts.len() > 1 && !APPENDABLE_PROPERTIES.contains(&property)) { throw_type_error(scope, "Invalid type for property"); return None; }
    Some(texts.join(", "))
}

fn set_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((style, property)) = style_and_property(scope, &args, "Invalid propertyName") else { return };
    let Some(text) = value_text(scope, &args, &property) else { return };
    let _ = call_declaration(scope, style, detached_css_style::style_set_property_callback, &[&property, &text]);
}

fn append_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((style, property)) = style_and_property(scope, &args, "Invalid propertyName") else { return };
    if args.length() == 1 { return; }
    if property.starts_with("--") { return throw_type_error(scope, "Appending to custom properties is not supported"); }
    if !APPENDABLE_PROPERTIES.contains(&property.as_str()) { return throw_type_error(scope, "Property does not support multiple values"); }
    let Some(text) = value_text(scope, &args, &property) else { return };
    let text = match style_property_text(scope, style, &property) { Some(current) => format!("{current}, {text}"), None => text };
    let _ = call_declaration(scope, style, detached_css_style::style_set_property_callback, &[&property, &text]);
}

fn delete_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some((style, property)) = style_and_property(scope, &args, "Invalid property name") else { return };
    let _ = call_declaration(scope, style, detached_css_style::style_remove_property_callback, &[&property]);
}

fn clear_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(style) = get_private_object(scope, args.this(), STYLE_PROPERTY_MAP_STYLE_SLOT) else { return };
    for property in declared_names(scope, style) { let _ = call_declaration(scope, style, detached_css_style::style_remove_property_callback, &[&property]); }
}
