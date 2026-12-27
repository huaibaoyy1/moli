//! `Sanitizer` 的配置规整与读回。
//!
//! shortcut: 修改类方法只有 `setComments`、`setDataAttributes` 生效; 页面需要用其余方法改写配置时补全。

use super::*;
use serde_json::{Map, Value, json};

const CONFIG: &str = "Sanitizer::config";
/// Chrome 154 中 `new Sanitizer().get()` 的结果。
const DEFAULT_CONFIG: &str = include_str!("sanitizer_default.json");
const HTML_NAMESPACE: &str = "http://www.w3.org/1999/xhtml";

/// 配置不合法的原因，内容即 Chrome 的报错文字。
type Invalid = String;

/// 规整一组名称：补命名空间、按名称排序；重名视为非法配置。
fn canonical_names(list: &Value, member: &str, namespace: Option<&str>) -> Result<Vec<Value>, Invalid> {
    let mut names = Vec::new();
    for item in list.as_array().map(Vec::as_slice).unwrap_or_default() {
        let mut entry = Map::new();
        let default_namespace = namespace.map_or(Value::Null, Value::from);
        let (name, namespace) = match item {
            Value::Object(item) => {
                let dictionary = if member.ends_with("ttributes") { "SanitizerAttributeNamespace" } else { "SanitizerElementNamespace" };
                let name = item.get("name").ok_or_else(|| format!("Failed to read the '{member}' property from 'SanitizerConfig': Failed to read the 'name' property from '{dictionary}': Required member is undefined."))?;
                (text(name), item.get("namespace").cloned().unwrap_or(default_namespace))
            }
            other => (text(other), default_namespace),
        };
        if member == "elements" && let Some(allowed) = item.get("attributes") { entry.insert("attributes".into(), Value::Array(canonical_names(allowed, "attributes", None)?)); }
        entry.insert("name".into(), Value::String(name));
        entry.insert("namespace".into(), namespace);
        if member == "elements" && (item.get("removeAttributes").is_some() || !entry.contains_key("attributes")) {
            entry.insert("removeAttributes".into(), Value::Array(canonical_names(item.get("removeAttributes").unwrap_or(&Value::Null), "removeAttributes", None)?));
        }
        names.push(Value::Object(entry));
    }
    names.sort_by(|left, right| (left["namespace"].as_str(), left["name"].as_str()).cmp(&(right["namespace"].as_str(), right["name"].as_str())));
    if names.windows(2).any(|pair| pair[0]["name"] == pair[1]["name"] && pair[0]["namespace"] == pair[1]["namespace"]) { return Err("Invalid Sanitizer configuration.".into()); }
    Ok(names)
}

fn text(value: &Value) -> String {
    value.as_str().map_or_else(|| value.to_string(), str::to_owned)
}

/// 把页面传入的配置规整成 `get()` 的返回形态；互斥成员同时出现时返回错误。
fn canonical_config(input: &Map<String, Value>) -> Result<Value, Invalid> {
    let has = |name: &str| input.contains_key(name);
    if (has("elements") && has("removeElements")) || (has("attributes") && has("removeAttributes")) || (has("processingInstructions") && has("removeProcessingInstructions")) { return Err("Invalid Sanitizer configuration.".into()); }
    let mut output = Map::new();
    let mut insert = |name: &str, namespace: Option<&str>| -> Result<(), Invalid> {
        output.insert(name.to_owned(), Value::Array(canonical_names(input.get(name).unwrap_or(&Value::Null), name, namespace)?));
        Ok(())
    };
    if has("attributes") { insert("attributes", None)?; }
    if has("elements") { insert("elements", Some(HTML_NAMESPACE))?; }
    if !has("attributes") { insert("removeAttributes", None)?; }
    if !has("elements") { insert("removeElements", Some(HTML_NAMESPACE))?; }
    if input.get("replaceElementsWithChildren").and_then(Value::as_array).is_some_and(|list| !list.is_empty()) { insert("replaceElementsWithChildren", Some(HTML_NAMESPACE))?; }
    output.insert("comments".into(), json!(input.get("comments").and_then(Value::as_bool).unwrap_or(true)));
    if has("attributes") { output.insert("dataAttributes".into(), json!(input.get("dataAttributes").and_then(Value::as_bool).unwrap_or(true))); }
    let instructions = if has("processingInstructions") { "processingInstructions" } else { "removeProcessingInstructions" };
    let targets = input.get(instructions).and_then(Value::as_array).into_iter().flatten().map(|item| json!({ "target": text(item.get("target").unwrap_or(item)) })).collect();
    output.insert(instructions.into(), Value::Array(targets));
    Ok(Value::Object(output))
}

/// `new Sanitizer(configOrPreset)`。
pub(super) fn construct<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    let value = args.get(0);
    let config = if value.is_undefined() { DEFAULT_CONFIG.to_owned() } else if value.is_object() || value.is_null() {
        let input = if value.is_null() { Map::new() } else {
            let json = v8::json::stringify(scope, value)?.to_rust_string_lossy(scope);
            serde_json::from_str::<Value>(&json).ok().and_then(|value| value.as_object().cloned()).unwrap_or_default()
        };
        match canonical_config(&input) {
            Ok(config) => config.to_string(),
            Err(message) => { throw_type_error(scope, &message); return None }
        }
    } else {
        let preset = value.to_string(scope)?.to_rust_string_lossy(scope);
        if preset != "default" { throw_type_error(scope, &format!("The provided value '{preset}' is not a valid enum value of type SanitizerPresets.")); return None; }
        DEFAULT_CONFIG.to_owned()
    };
    let this = args.this();
    initialize_instance(scope, this, "Sanitizer");
    let config = text_value(scope, &config);
    set_bulk_value(scope, this, CONFIG, config);
    Some(())
}

/// `get()` 返回当前配置的新副本；`setComments`、`setDataAttributes` 改写配置并返回是否有变化。
pub(super) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let this = args.this();
    let config = bulk_value(scope, this, CONFIG)?.to_string(scope)?;
    if method == "get" { return v8::json::parse(scope, config); }
    if method != "removeUnsafe" && !require_arguments(scope, args, 1) { return None; }
    let name = match method { "setComments" => "comments", "setDataAttributes" => "dataAttributes", _ => return Some(v8::Boolean::new(scope, false).into()) };
    let mut config = serde_json::from_str::<Map<String, Value>>(&config.to_rust_string_lossy(scope)).ok()?;
    let value = args.get(0).boolean_value(scope);
    let changed = config.insert(name.to_owned(), json!(value)) != Some(json!(value));
    let config = text_value(scope, &Value::Object(config).to_string());
    set_bulk_value(scope, this, CONFIG, config);
    Some(v8::Boolean::new(scope, changed).into())
}

/// 读取 `setHTML(html, {sanitizer})` 的配置；省略时用默认配置。转换失败时已抛出异常，返回 None。
pub(crate) fn from_options<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Value>) -> Option<crate::html_sanitizer::HtmlSanitizer> {
    let sanitizer = if options.is_null_or_undefined() { options } else {
        let Ok(options) = v8::Local::<v8::Object>::try_from(options) else {
            throw_type_error(scope, "The provided value is not of type 'SetHTMLOptions'.");
            return None;
        };
        options.get(scope, crate::util::v8str(scope, "sanitizer").into())?
    };
    let config = if sanitizer.is_undefined() || options.is_null_or_undefined() { DEFAULT_CONFIG.to_owned() } else if let Ok(object) = v8::Local::<v8::Object>::try_from(sanitizer) {
        if let Some(config) = bulk_value(scope, object, CONFIG) { config.to_rust_string_lossy(scope) } else {
            let json = v8::json::stringify(scope, object.into())?.to_rust_string_lossy(scope);
            let input = serde_json::from_str::<Value>(&json).ok().and_then(|value| value.as_object().cloned()).unwrap_or_default();
            match canonical_config(&input) {
                Ok(config) => config.to_string(),
                Err(message) => { throw_type_error(scope, &message); return None }
            }
        }
    } else {
        let preset = sanitizer.to_string(scope)?.to_rust_string_lossy(scope);
        if preset != "default" { throw_type_error(scope, &format!("Failed to read the 'sanitizer' property from 'SetHTMLOptions': The provided value '{preset}' is not a valid enum value of type SanitizerPresets.")); return None; }
        DEFAULT_CONFIG.to_owned()
    };
    Some(crate::html_sanitizer::HtmlSanitizer::new(&serde_json::from_str(&config).unwrap_or_default()))
}

#[cfg(test)]
mod tests {
    use super::canonical_config;
    use serde_json::{Value, json};

    fn canonical(input: Value) -> Result<Value, String> {
        canonical_config(input.as_object().expect("测试输入是对象"))
    }

    #[test]
    fn configurations_match_chrome() {
        assert_eq!(canonical(json!({})), Ok(json!({"comments":true,"removeAttributes":[],"removeElements":[],"removeProcessingInstructions":[]})));
        assert_eq!(canonical(json!({"elements":["b"]})), Ok(json!({"comments":true,"elements":[{"name":"b","namespace":"http://www.w3.org/1999/xhtml","removeAttributes":[]}],"removeAttributes":[],"removeProcessingInstructions":[]})));
        assert_eq!(canonical(json!({"attributes":["id"]})), Ok(json!({"attributes":[{"name":"id","namespace":null}],"comments":true,"dataAttributes":true,"removeElements":[],"removeProcessingInstructions":[]})));
        assert_eq!(canonical(json!({"comments":false,"processingInstructions":["x"]})), Ok(json!({"comments":false,"processingInstructions":[{"target":"x"}],"removeAttributes":[],"removeElements":[]})));
        assert!(canonical(json!({"elements":["b"],"removeElements":["i"]})).is_err());
        assert!(canonical(json!({"elements":["b","a","b"]})).is_err());
        assert!(canonical(json!({"elements":[{}]})).is_err_and(|message| message.contains("'SanitizerElementNamespace'")));
    }
}
