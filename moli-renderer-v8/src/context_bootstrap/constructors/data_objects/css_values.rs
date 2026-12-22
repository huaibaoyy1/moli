//! `CSSUnparsedValue` 与 `CSSVariableReferenceValue`。

use super::*;

/// `new CSSUnparsedValue(members)`：成员是字符串或变量引用。
pub(super) fn construct_unparsed<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    let mut members = Vec::new();
    for value in iterable_values(scope, args.get(0), "")? {
        let reference = v8::Local::<v8::Object>::try_from(value).is_ok_and(|object| web_api_interfaces::CSSVariableReferenceValue::is_instance(scope, object));
        members.push(if reference { value } else { value.to_string(scope)?.into() });
    }
    let this = args.this();
    initialize_instance(scope, this, "CSSUnparsedValue");
    for (index, value) in members.iter().enumerate() { this.create_data_property(scope, v8::Integer::new_from_unsigned(scope, index as u32).to_string(scope)?.into(), *value)?; }
    let length = v8::Integer::new_from_unsigned(scope, members.len() as u32);
    set_bulk_value(scope, this, "CSSUnparsedValue::length", length.into());
    Some(())
}

/// 校验自定义属性名（`--` 开头且不止两个字符）；非法抛 TypeError。
pub(super) fn variable_name<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<v8::Local<'s, v8::String>> {
    let text = value.to_string(scope)?;
    let raw = text.to_rust_string_lossy(scope);
    if raw.len() > 2 && raw.starts_with("--") { return Some(text); }
    throw_type_error(scope, "Invalid custom property name");
    None
}

/// `new CSSVariableReferenceValue(variable, fallback)`。
pub(super) fn construct_variable_reference<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    let fallback = args.get(1);
    let fallback = if fallback.is_null_or_undefined() { v8::null(scope).into() } else {
        if !v8::Local::<v8::Object>::try_from(fallback).is_ok_and(|object| web_api_interfaces::CSSUnparsedValue::is_instance(scope, object)) {
            throw_type_error(scope, "parameter 2 is not of type 'CSSUnparsedValue'.");
            return None;
        }
        fallback
    };
    let variable = variable_name(scope, args.get(0))?;
    let this = args.this();
    initialize_instance(scope, this, "CSSVariableReferenceValue");
    set_bulk_value(scope, this, "CSSVariableReferenceValue::variable", variable.into());
    set_bulk_value(scope, this, "CSSVariableReferenceValue::fallback", fallback);
    Some(())
}

/// 序列化 `CSSUnparsedValue`，相邻片段之间用空注释隔开；不是该接口返回 `None`。
pub(in crate::context_bootstrap) fn unparsed_value_text<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Object>) -> Option<String> {
    let mut parts = Vec::new();
    let mut index = 0;
    bulk_value(scope, value, "CSSUnparsedValue::length")?;
    while value.has_own_property(scope, v8::Integer::new_from_unsigned(scope, index).to_string(scope)?.into())? {
        let part = value.get_index(scope, index)?;
        index += 1;
        let Some(reference) = v8::Local::<v8::Object>::try_from(part).ok() else { parts.push(part.to_rust_string_lossy(scope)); continue };
        let variable = bulk_value(scope, reference, "CSSVariableReferenceValue::variable")?.to_rust_string_lossy(scope);
        let fallback = bulk_value(scope, reference, "CSSVariableReferenceValue::fallback").and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()).and_then(|fallback| unparsed_value_text(scope, fallback));
        parts.push(match fallback { Some(fallback) => format!("var({variable},{fallback})"), None => format!("var({variable})") });
    }
    Some(parts.join("/**/"))
}
