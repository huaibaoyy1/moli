//! `Sanitizer` 的配置规整、读回与修改；结果与 Chrome 156 逐项对照过。

use super::*;
use serde_json::{Map, Value, json};

const CONFIG: &str = "Sanitizer::config";
/// Chrome 154 中 `new Sanitizer().get()` 的结果。
const DEFAULT_CONFIG: &str = include_str!("sanitizer_default.json");
/// `removeUnsafe()` 移除的元素与事件属性，取自 Chrome 156。
const UNSAFE: &str = include_str!("sanitizer_unsafe.json");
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
    // 没有全局允许列表时，单个元素不能同时给出允许与禁止列表。
    let conflicting = |item: &Value| item.get("attributes").is_some() && item.get("removeAttributes").is_some();
    if !has("attributes") && input.get("elements").and_then(Value::as_array).is_some_and(|list| list.iter().any(conflicting)) { return Err("Invalid Sanitizer configuration.".into()); }
    if has("attributes") { insert("attributes", None)?; }
    if has("elements") { insert("elements", Some(HTML_NAMESPACE))?; }
    if !has("attributes") { insert("removeAttributes", None)?; }
    if !has("elements") { insert("removeElements", Some(HTML_NAMESPACE))?; }
    if input.get("replaceWithChildrenElements").and_then(Value::as_array).is_some_and(|list| !list.is_empty()) { insert("replaceWithChildrenElements", Some(HTML_NAMESPACE))?; }
    output.insert("comments".into(), json!(input.get("comments").and_then(Value::as_bool).unwrap_or(true)));
    if has("attributes") { output.insert("dataAttributes".into(), json!(input.get("dataAttributes").and_then(Value::as_bool).unwrap_or(true))); }
    let instructions = if has("processingInstructions") { "processingInstructions" } else { "removeProcessingInstructions" };
    let targets = input.get(instructions).and_then(Value::as_array).into_iter().flatten().map(|item| json!({ "target": text(item.get("target").unwrap_or(item)) })).collect();
    output.insert(instructions.into(), Value::Array(targets));
    Ok(Value::Object(output))
}

/// 读取名称条目：字符串原样返回，对象按字典读取已给出的成员；转换抛错时返回 `None`。
///
/// `instruction` 表示处理指令条目（成员为 `target`），`nested` 表示元素条目可带属性列表。
fn read_item<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, instruction: bool, nested: bool) -> Option<Value> {
    if value.is_null_or_undefined() { return Some(json!({})); }
    let Ok(object) = v8::Local::<v8::Object>::try_from(value) else { return Some(Value::String(value.to_string(scope)?.to_rust_string_lossy(scope))) };
    let mut item = Map::new();
    let names: &[&'static str] = if instruction { &["target"] } else { &["name", "namespace"] };
    for &name in names {
        let value = object.get(scope, v8str(scope, name).into())?;
        if value.is_undefined() { continue; }
        let value = if name == "namespace" && value.is_null() { Value::Null } else { Value::String(value.to_string(scope)?.to_rust_string_lossy(scope)) };
        item.insert(name.to_owned(), value);
    }
    if nested {
        for name in ["attributes", "removeAttributes"] { read_list(scope, object, name, &mut item, false, false)?; }
    }
    Some(Value::Object(item))
}

/// 读取字典里的条目列表并写入 `output`；成员省略时不写。
fn read_list<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, name: &'static str, output: &mut Map<String, Value>, instruction: bool, nested: bool) -> Option<()> {
    let list = object.get(scope, v8str(scope, name).into())?;
    if list.is_undefined() { return Some(()); }
    let items = convert_iterable(scope, list, "The provided value cannot be converted to a sequence.", |scope, item| read_item(scope, item, instruction, nested))?;
    output.insert(name.to_owned(), Value::Array(items));
    Some(())
}

/// 按成员名顺序读取 `SanitizerConfig`。
fn read_config<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> Option<Map<String, Value>> {
    let mut config = Map::new();
    for name in ["attributes", "comments", "dataAttributes", "elements", "processingInstructions", "removeAttributes", "removeElements", "removeProcessingInstructions", "replaceWithChildrenElements"] {
        if matches!(name, "comments" | "dataAttributes") {
            let value = object.get(scope, v8str(scope, name).into())?;
            if !value.is_undefined() { config.insert(name.to_owned(), Value::Bool(value.boolean_value(scope))); }
        } else {
            read_list(scope, object, name, &mut config, name.ends_with("Instructions"), name == "elements")?;
        }
    }
    Some(config)
}

/// `new Sanitizer(configOrPreset)`。
pub(super) fn construct<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    let value = args.get(0);
    let config = if value.is_undefined() { DEFAULT_CONFIG.to_owned() } else if value.is_object() || value.is_null() {
        let input = if value.is_null() { Map::new() } else {
            read_config(scope, v8::Local::<v8::Object>::try_from(value).ok()?)?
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

/// 按 Chrome 返回字典的次序重排成员：顶层按字母序，元素与属性条目以 `name`、`namespace` 开头。
fn ordered_config(config: Map<String, Value>) -> Value {
    let entry = |value: Value| match value {
        Value::Object(mut entry) => {
            let head = ["name", "namespace"].into_iter().filter_map(|key| Some((key.to_owned(), entry.get(key)?.clone()))).collect::<Vec<_>>();
            head.iter().for_each(|(key, _)| { entry.remove(key); });
            let rest = entry.into_iter().collect::<std::collections::BTreeMap<_, _>>();
            Value::Object(head.into_iter().chain(rest).collect())
        }
        other => other,
    };
    let members = config.into_iter().map(|(key, value)| match value {
        Value::Array(list) => (key, Value::Array(list.into_iter().map(entry).collect())),
        other => (key, other),
    });
    Value::Object(members.collect::<std::collections::BTreeMap<_, _>>().into_iter().collect())
}

/// 执行实例方法：`get()` 返回配置的新副本，其余方法改写配置；参数转换失败时已抛出异常并返回 None。
pub(super) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let this = args.this();
    let config = bulk_value(scope, this, CONFIG)?.to_string(scope)?;
    if method == "get" {
        let config = ordered_config(serde_json::from_str(&config.to_rust_string_lossy(scope)).ok()?).to_string();
        let config = v8::String::new(scope, &config)?;
        return v8::json::parse(scope, config);
    }
    if method != "removeUnsafe" && !require_arguments(scope, args, 1) { return None; }
    let mut config = serde_json::from_str::<Map<String, Value>>(&config.to_rust_string_lossy(scope)).ok()?;
    let changed = match method {
        "setComments" | "setDataAttributes" => {
            let value = args.get(0).boolean_value(scope);
            if method == "setComments" { config.insert("comments".into(), json!(value)); } else { set_data_attributes(&mut config, value); }
            None
        }
        "removeUnsafe" => { remove_unsafe(&mut config); None }
        _ => {
            let item = item_argument(scope, args.get(0), method)?;
            Some(match method {
                "allowElement" => allow_element(&mut config, item),
                "removeElement" => remove_element(&mut config, item),
                "replaceElementWithChildren" => replace_element(&mut config, item),
                "allowAttribute" => allow_attribute(&mut config, item),
                "removeAttribute" => remove_attribute(&mut config, item),
                "allowProcessingInstruction" => edit_pair(&mut config, "processingInstructions", "removeProcessingInstructions", item, true),
                "removeProcessingInstruction" => edit_pair(&mut config, "processingInstructions", "removeProcessingInstructions", item, false),
                _ => return None,
            })
        }
    };
    let config = text_value(scope, &Value::Object(config).to_string());
    set_bulk_value(scope, this, CONFIG, config);
    Some(match changed { Some(changed) => v8::Boolean::new(scope, changed).into(), None => v8::undefined(scope).into() })
}

/// 把方法参数规整成配置里的条目；字典缺少必填成员时抛 TypeError。
fn item_argument<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, method: &str) -> Option<Value> {
    let instruction = method.ends_with("Instruction");
    let (key, dictionary) = if instruction { ("target", "SanitizerProcessingInstruction") } else if method.ends_with("Attribute") { ("name", "SanitizerAttributeNamespace") } else { ("name", "SanitizerElementNamespace") };
    if value.is_null_or_undefined() {
        let dictionary = if method == "allowElement" { "SanitizerElementNamespaceWithAttributes" } else { dictionary };
        throw_type_error(scope, &format!("The provided value is not of type '{dictionary}'."));
        return None;
    }
    let input = read_item(scope, value, instruction, method == "allowElement")?;
    if input.as_object().is_some_and(|input| !input.contains_key(key)) {
        throw_type_error(scope, &format!("Failed to read the '{key}' property from '{dictionary}': Required member is undefined."));
        return None;
    }
    if instruction { return Some(json!({ "target": text(input.get("target").unwrap_or(&input)) })); }
    let namespace = if method.ends_with("Attribute") { None } else { Some(HTML_NAMESPACE) };
    let mut entry = Map::new();
    entry.insert("name".into(), Value::String(text(input.get("name").unwrap_or(&input))));
    entry.insert("namespace".into(), input.get("namespace").cloned().unwrap_or_else(|| namespace.map_or(Value::Null, Value::from)));
    if method == "allowElement" {
        // 重复的属性名在修改方法里只保留一份，不算非法。
        for list in ["attributes", "removeAttributes"] {
            let Some(items) = input.get(list).and_then(Value::as_array) else { continue };
            let mut unique: Vec<Value> = Vec::new();
            for item in items {
                let item = json!({ "name": text(item.get("name").unwrap_or(item)), "namespace": item.get("namespace").cloned().unwrap_or(Value::Null) });
                if !contains(&unique, &item) { unique.push(item); }
            }
            sort(&mut unique);
            entry.insert(list.into(), Value::Array(unique));
        }
        if !entry.contains_key("attributes") && !entry.contains_key("removeAttributes") { entry.insert("removeAttributes".into(), json!([])); }
    }
    Some(Value::Object(entry))
}

/// 两个条目是否指同一个名称；处理指令按 `target`，其余按名称与命名空间。
fn same(left: &Value, right: &Value) -> bool {
    ["name", "namespace", "target"].into_iter().all(|key| left.get(key).unwrap_or(&Value::Null) == right.get(key).unwrap_or(&Value::Null))
}

fn contains(list: &[Value], item: &Value) -> bool { list.iter().any(|entry| same(entry, item)) }

fn sort(list: &mut [Value]) {
    let key = |item: &Value| (item["namespace"].as_str().map(str::to_owned), item["name"].as_str().or(item["target"].as_str()).map(str::to_owned));
    list.sort_by_cached_key(key);
}

fn list<'a>(config: &'a mut Map<String, Value>, name: &str) -> Option<&'a mut Vec<Value>> { config.get_mut(name)?.as_array_mut() }

fn remove(config: &mut Map<String, Value>, name: &str, item: &Value) -> bool {
    let Some(entries) = list(config, name) else { return false };
    let before = entries.len();
    entries.retain(|entry| !same(entry, item));
    entries.len() != before
}

fn insert(config: &mut Map<String, Value>, name: &str, item: Value) {
    if let Some(entries) = config.entry(name).or_insert_with(|| json!([])).as_array_mut() { entries.push(item); sort(entries); }
}

/// 从替换列表移除；列表空了就不再出现在配置里。
fn remove_replacement(config: &mut Map<String, Value>, item: &Value) -> bool {
    const NAME: &str = "replaceWithChildrenElements";
    let changed = remove(config, NAME, item);
    if list(config, NAME).is_some_and(|entries| entries.is_empty()) { config.remove(NAME); }
    changed
}

fn is_data_attribute(item: &Value) -> bool { item["namespace"].is_null() && item["name"].as_str().is_some_and(|name| name.starts_with("data-")) }

/// 允许列表与禁止列表成对出现：有允许列表时增删它，否则增删禁止列表。
fn edit_pair(config: &mut Map<String, Value>, allowed: &str, removed: &str, item: Value, allow: bool) -> bool {
    let (target, add) = if config.contains_key(allowed) { (allowed, allow) } else { (removed, !allow) };
    if !add { return remove(config, target, &item); }
    if list(config, target).is_some_and(|entries| contains(entries, &item)) { return false; }
    insert(config, target, item);
    true
}

fn allow_element(config: &mut Map<String, Value>, mut element: Value) -> bool {
    if !config.contains_key("elements") {
        if element.get("attributes").is_some() || element["removeAttributes"].as_array().is_some_and(|list| !list.is_empty()) { return false; }
        let modified = remove_replacement(config, &element);
        return remove(config, "removeElements", &element) || modified;
    }
    let modified = remove_replacement(config, &element);
    let data = config.get("dataAttributes") == Some(&json!(true));
    let global = config.get("attributes").and_then(Value::as_array).cloned();
    let blocked = config.get("removeAttributes").and_then(Value::as_array).cloned().unwrap_or_default();
    let own_removed = element.get("removeAttributes").and_then(Value::as_array).cloned().unwrap_or_default();
    match global {
        // 单个元素的列表不与全局列表重复。
        Some(global) => {
            if let Some(list) = element.get_mut("attributes").and_then(Value::as_array_mut) { list.retain(|item| !contains(&global, item) && !(data && is_data_attribute(item))); }
            if let Some(list) = element.get_mut("removeAttributes").and_then(Value::as_array_mut) { list.retain(|item| contains(&global, item) || (data && is_data_attribute(item))); }
        }
        None if element.get("attributes").is_some() => {
            if let Some(list) = element.get_mut("attributes").and_then(Value::as_array_mut) { list.retain(|item| !contains(&own_removed, item) && !contains(&blocked, item)); }
            if let Some(element) = element.as_object_mut() { element.remove("removeAttributes"); }
        }
        None => if let Some(list) = element.get_mut("removeAttributes").and_then(Value::as_array_mut) { list.retain(|item| !contains(&blocked, item)); },
    }
    if list(config, "elements").is_some_and(|entries| entries.contains(&element)) { return modified; }
    remove(config, "elements", &element);
    insert(config, "elements", element);
    true
}

fn remove_element(config: &mut Map<String, Value>, element: Value) -> bool {
    let modified = remove_replacement(config, &element);
    edit_pair(config, "elements", "removeElements", element, false) || modified
}

fn replace_element(config: &mut Map<String, Value>, element: Value) -> bool {
    const NAME: &str = "replaceWithChildrenElements";
    if element["namespace"] == HTML_NAMESPACE && element["name"] == "html" { return false; }
    if list(config, NAME).is_some_and(|entries| contains(entries, &element)) { return false; }
    remove(config, "removeElements", &element);
    remove(config, "elements", &element);
    insert(config, NAME, element);
    true
}

/// 从每个允许元素自己的列表里去掉该属性；返回允许列表里是否有过。
fn strip_from_elements(config: &mut Map<String, Value>, attribute: &Value) -> bool {
    let mut allowed = false;
    for element in list(config, "elements").into_iter().flatten().filter_map(Value::as_object_mut) {
        allowed |= remove(element, "attributes", attribute);
        remove(element, "removeAttributes", attribute);
    }
    allowed
}

fn allow_attribute(config: &mut Map<String, Value>, attribute: Value) -> bool {
    if !config.contains_key("attributes") { return remove(config, "removeAttributes", &attribute); }
    if config.get("dataAttributes") == Some(&json!(true)) && is_data_attribute(&attribute) { return false; }
    if list(config, "attributes").is_some_and(|entries| contains(entries, &attribute)) { return false; }
    for element in list(config, "elements").into_iter().flatten().filter_map(Value::as_object_mut) { remove(element, "attributes", &attribute); }
    insert(config, "attributes", attribute);
    true
}

fn remove_attribute(config: &mut Map<String, Value>, attribute: Value) -> bool {
    if config.contains_key("attributes") {
        let modified = remove(config, "attributes", &attribute);
        return strip_from_elements(config, &attribute) || modified;
    }
    if list(config, "removeAttributes").is_some_and(|entries| contains(entries, &attribute)) { return false; }
    strip_from_elements(config, &attribute);
    insert(config, "removeAttributes", attribute);
    true
}

/// 全局允许 `data-*` 后，各处单独列出的 `data-*` 不再需要。
fn set_data_attributes(config: &mut Map<String, Value>, allow: bool) {
    config.insert("dataAttributes".into(), json!(allow));
    if !allow { return; }
    if let Some(entries) = list(config, "attributes") { entries.retain(|item| !is_data_attribute(item)); }
    for element in list(config, "elements").into_iter().flatten().filter_map(Value::as_object_mut) {
        if let Some(entries) = list(element, "attributes") { entries.retain(|item| !is_data_attribute(item)); }
    }
}

fn remove_unsafe(config: &mut Map<String, Value>) {
    let unsafe_items = serde_json::from_str::<Value>(UNSAFE).expect("内置列表是合法 JSON");
    for element in unsafe_items["elements"].as_array().into_iter().flatten() { remove_element(config, element.clone()); }
    for name in unsafe_items["attributes"].as_array().into_iter().flatten() { remove_attribute(config, json!({ "name": name, "namespace": null })); }
}

/// 读取 `setHTML(html, {sanitizer})` 的配置；省略时用默认配置。转换失败时已抛出异常，返回 None。
pub(crate) fn from_options<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Value>) -> Option<crate::html_sanitizer::HtmlSanitizer> {
    read_options(scope, options, "SetHTMLOptions", true)
}

/// 读取 `setHTMLUnsafe(html, {sanitizer})` 的配置；没有给出配置时返回 `Some(None)`，表示不清洗。
pub(crate) fn from_unsafe_options<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Value>) -> Option<Option<crate::html_sanitizer::HtmlSanitizer>> {
    if options.is_null_or_undefined() { return Some(None); }
    let Ok(object) = v8::Local::<v8::Object>::try_from(options) else {
        throw_type_error(scope, "Overload resolution failed.");
        return None;
    };
    let sanitizer = object.get(scope, crate::util::v8str(scope, "sanitizer").into())?;
    if sanitizer.is_undefined() { return Some(None); }
    let options = moli_v8_util::new_null_prototype_object(scope);
    let _ = options.create_data_property(scope, crate::util::v8str(scope, "sanitizer").into(), sanitizer);
    read_options(scope, options.into(), "SetHTMLUnsafeOptions", false).map(Some)
}

fn read_options<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Value>, dictionary: &str, safe: bool) -> Option<crate::html_sanitizer::HtmlSanitizer> {
    let sanitizer = if options.is_null_or_undefined() { options } else {
        let Ok(options) = v8::Local::<v8::Object>::try_from(options) else {
            throw_type_error(scope, &format!("The provided value is not of type '{dictionary}'."));
            return None;
        };
        options.get(scope, crate::util::v8str(scope, "sanitizer").into())?
    };
    let config = if sanitizer.is_undefined() || options.is_null_or_undefined() { DEFAULT_CONFIG.to_owned() } else if let Ok(object) = v8::Local::<v8::Object>::try_from(sanitizer) {
        if let Some(config) = bulk_value(scope, object, CONFIG) { config.to_rust_string_lossy(scope) } else {
            let input = read_config(scope, object)?;
            match canonical_config(&input) {
                Ok(config) => config.to_string(),
                Err(message) => { throw_type_error(scope, &message); return None }
            }
        }
    } else {
        let preset = sanitizer.to_string(scope)?.to_rust_string_lossy(scope);
        if preset != "default" { throw_type_error(scope, &format!("Failed to read the 'sanitizer' property from '{dictionary}': The provided value '{preset}' is not a valid enum value of type SanitizerPresets.")); return None; }
        DEFAULT_CONFIG.to_owned()
    };
    Some(crate::html_sanitizer::HtmlSanitizer::new(&serde_json::from_str(&config).unwrap_or_default(), safe))
}

#[cfg(test)]
mod tests {
    use super::canonical_config;
    use serde_json::{Map, Value, json};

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
        assert!(canonical(json!({"elements":[{"name":"p","attributes":["a"],"removeAttributes":["b"]}],"removeAttributes":["c"]})).is_err());
        assert!(canonical(json!({"elements":[{}]})).is_err_and(|message| message.contains("'SanitizerElementNamespace'")));
    }

    /// 期望值取自 Chrome 156。
    #[test]
    fn edits_match_chrome() {
        let element = |name: &str| json!({"name":name,"namespace":super::HTML_NAMESPACE});
        let attribute = |name: &str| json!({"name":name,"namespace":null});
        let edit = |input: Value, run: &dyn Fn(&mut Map<String, Value>) -> bool| { let mut config = canonical(input).unwrap().as_object().unwrap().clone(); let changed = run(&mut config); (changed, Value::Object(config)) };
        let (changed, config) = edit(json!({"elements":["b"],"replaceWithChildrenElements":["i"]}), &|config| super::remove_element(config, element("i")));
        assert!(changed && config.get("replaceWithChildrenElements").is_none());
        let (changed, config) = edit(json!({"elements":[{"name":"p","attributes":["id"]}],"attributes":["class"]}), &|config| super::allow_attribute(config, attribute("id")));
        assert!(changed); assert_eq!(config["elements"][0]["attributes"], json!([])); assert_eq!(config["attributes"], json!([attribute("class"), attribute("id")]));
        assert!(!edit(json!({}), &|config| super::allow_attribute(config, attribute("id"))).0);
        assert!(!edit(json!({"attributes":[]}), &|config| super::allow_attribute(config, attribute("data-x"))).0);
        assert!(!edit(json!({}), &|config| super::replace_element(config, element("html"))).0);
        let (_, config) = edit(json!({}), &|config| { super::remove_unsafe(config); true });
        assert_eq!(config["removeElements"].as_array().map(Vec::len), Some(8));
    }
}
