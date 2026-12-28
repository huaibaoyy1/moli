//! `ProcessingInstruction` 的属性方法：把 `data` 当作 XML 属性列表读写。
//!
//! 与 Chrome 的已知区别：Chrome 按内部哈希表的次序列出属性，这里按书写次序。

use super::*;
use crate::native_bridge::{document, node::node_runtime_and_handle_from_object_or_detached};
use crate::util::v8_string;

/// 上次写入得到的属性，`[data, 名称, 值, …]`；`data` 被别处改过即作废。
const ATTRIBUTES_SLOT: &str = "__moliProcessingInstructionAttributes";

type Attributes = Vec<(String, String)>;

fn is_name_start(character: char) -> bool {
    matches!(character, ':' | '_' | 'A'..='Z' | 'a'..='z' | '\u{C0}'..='\u{D6}' | '\u{D8}'..='\u{F6}' | '\u{F8}'..='\u{2FF}' | '\u{370}'..='\u{37D}'
        | '\u{37F}'..='\u{1FFF}' | '\u{200C}'..='\u{200D}' | '\u{2070}'..='\u{218F}' | '\u{2C00}'..='\u{2FEF}' | '\u{3001}'..='\u{D7FF}'
        | '\u{F900}'..='\u{FDCF}' | '\u{FDF0}'..='\u{FFFD}' | '\u{10000}'..='\u{EFFFF}')
}

fn is_name_character(character: char) -> bool {
    is_name_start(character) || matches!(character, '-' | '.' | '0'..='9' | '\u{B7}' | '\u{300}'..='\u{36F}' | '\u{203F}'..='\u{2040}')
}

fn is_xml_space(character: char) -> bool { matches!(character, ' ' | '\t' | '\r' | '\n') }

/// 解析一个实体引用（不含 `&` 与 `;`）。
fn entity(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => {
            let number = name.strip_prefix('#')?;
            let code = match number.strip_prefix('x') { Some(hex) => u32::from_str_radix(hex, 16), None => number.parse() }.ok()?;
            char::from_u32(code).filter(|character| *character >= ' ' || is_xml_space(*character))
        }
    }
}

/// 按 XML 规则解析属性列表；有任何语法错误或重名时返回空列表，与 Chrome 相同。
fn parse(text: &str) -> Attributes { parse_strict(text).unwrap_or_default() }

fn parse_strict(text: &str) -> Option<Attributes> {
    let mut attributes = Attributes::new();
    let mut rest = text;
    loop {
        let trimmed = rest.trim_start_matches(is_xml_space);
        if trimmed.is_empty() { return Some(attributes); }
        if !attributes.is_empty() && trimmed.len() == rest.len() { return None; }
        if !trimmed.starts_with(is_name_start) { return None; }
        let (name, after) = trimmed.split_at(trimmed.find(|character| !is_name_character(character))?);
        let after = after.trim_start_matches(is_xml_space).strip_prefix('=')?.trim_start_matches(is_xml_space);
        let quote = after.chars().next().filter(|quote| matches!(quote, '"' | '\''))?;
        let (raw, after) = after[1..].split_once(quote)?;
        if raw.contains('<') || attributes.iter().any(|(existing, _)| existing == name) { return None; }
        let mut value = String::with_capacity(raw.len());
        let mut parts = raw.split('&');
        let plain = |part: &str| part.replace("\r\n", " ").replace(is_xml_space, " ");
        value.push_str(&plain(parts.next().unwrap_or_default()));
        for part in parts {
            let (reference, tail) = part.split_once(';')?;
            value.push(entity(reference)?);
            value.push_str(&plain(tail));
        }
        attributes.push((name.to_owned(), value));
        rest = after;
    }
}

fn serialize(attributes: &[(String, String)]) -> String {
    let mut text = String::new();
    for (name, value) in attributes {
        if !text.is_empty() { text.push(' '); }
        text.push_str(name);
        text.push_str("=\"");
        for character in value.chars() {
            match character {
                '&' => text.push_str("&amp;"),
                '<' => text.push_str("&lt;"),
                '>' => text.push_str("&gt;"),
                '"' => text.push_str("&quot;"),
                '\t' | '\n' | '\r' => text.push_str(&format!("&#{};", u32::from(character))),
                _ => text.push(character),
            }
        }
        text.push('"');
    }
    text
}

fn current_data<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>) -> String {
    match node_runtime_and_handle_from_object_or_detached(scope, node) {
        Ok((runtime_ptr, handle)) => unsafe { &*runtime_ptr }.character_data_utf16_units(handle).map(|units| String::from_utf16_lossy(&units)).unwrap_or_default(),
        Err(_) => document::detached_character_data_value(scope, node),
    }
}

fn read<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>) -> Attributes {
    let data = current_data(scope, node);
    let cached = crate::util::get_private_value(scope, node, ATTRIBUTES_SLOT).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok());
    if let Some(cached) = cached {
        let cells = (0..cached.length()).filter_map(|index| cached.get_index(scope, index)).map(|cell| cell.to_rust_string_lossy(scope)).collect::<Vec<_>>();
        if cells.first() == Some(&data) { return cells[1..].chunks_exact(2).map(|pair| (pair[0].clone(), pair[1].clone())).collect(); }
    }
    parse(&data)
}

fn write<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, attributes: &[(String, String)]) {
    let data = serialize(attributes);
    let mut cells = Vec::with_capacity(attributes.len() * 2 + 1);
    for text in std::iter::once(&data).chain(attributes.iter().flat_map(|(name, value)| [name, value])) {
        let Some(text) = v8_string(scope, text) else { return };
        cells.push(text.into());
    }
    let cache = v8::Array::new_with_elements(scope, &cells);
    crate::util::set_private_value(scope, node, ATTRIBUTES_SLOT, cache.into());
    let units = data.encode_utf16().collect::<Vec<_>>();
    super::prototype::replace_character_data(scope, node, &units);
}

/// 七个属性方法共用的入口；函数 `data` 为方法名。
pub(super) fn processing_instruction_attribute_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let method = args.data().to_rust_string_lossy(scope);
    let node = args.this();
    if method == "getAttributeNames" {
        let names = read(scope, node).into_iter().filter_map(|(name, _)| v8_string(scope, &name).map(Into::into)).collect::<Vec<v8::Local<'_, v8::Value>>>();
        rv.set(v8::Array::new_with_elements(scope, &names).into());
        return;
    }
    if method == "hasAttributes" {
        rv.set_bool(!read(scope, node).is_empty());
        return;
    }
    let required = if method == "setAttribute" { 2 } else { 1 };
    if !require_argument_count(scope, &args, "ProcessingInstruction", &method, required) { return; }
    let Some(name) = args.get(0).to_string(scope) else { return };
    let name = name.to_rust_string_lossy(scope);
    let value = if required == 2 {
        let Some(value) = args.get(1).to_string(scope) else { return };
        value.to_rust_string_lossy(scope)
    } else { String::new() };
    if matches!(method.as_str(), "setAttribute" | "toggleAttribute") && (name.is_empty() || name.contains(|character: char| character.is_ascii_whitespace() || matches!(character, '\0' | '/' | '=' | '>'))) {
        crate::context_bootstrap::throw_dom_exception_value(scope, &format!("Invalid attribute name: {name}"), "InvalidCharacterError");
        return;
    }
    let mut attributes = read(scope, node);
    let found = attributes.iter().position(|(existing, _)| *existing == name);
    match method.as_str() {
        "getAttribute" => match found.and_then(|index| v8_string(scope, &attributes[index].1)) {
            Some(value) => rv.set(value.into()),
            None => rv.set_null(),
        },
        "hasAttribute" => rv.set_bool(found.is_some()),
        "setAttribute" => {
            match found { Some(index) => attributes[index].1 = value, None => attributes.push((name, value)) }
            write(scope, node, &attributes);
        }
        _ => {
            // `toggleAttribute` 在 Chrome 里没有返回值。
            let force = (method == "toggleAttribute" && !args.get(1).is_undefined()).then(|| args.get(1).boolean_value(scope));
            match found {
                Some(index) if force != Some(true) => { attributes.remove(index); }
                None if method == "toggleAttribute" && force != Some(false) => attributes.push((name, value)),
                _ => return,
            }
            write(scope, node, &attributes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{parse, serialize};

    fn names(text: &str) -> String { parse(text).into_iter().map(|(name, value)| format!("{name}={value}")).collect::<Vec<_>>().join("|") }

    /// 期望结果来自 Chrome 156。
    #[test]
    fn attribute_list_follows_xml_rules() {
        for (text, expected) in [("", ""), ("a=\"1\"", "a=1"), ("a='1' b=\"2\"", "a=1|b=2"), ("a=1", ""), ("a", ""), ("a=\"1\"b=\"2\"", ""), ("a = \"1\"", "a=1"),
            ("  a=\"1\"  b=\"2\"  ", "a=1|b=2"), ("a=\"1\" a=\"2\"", ""), ("a=\"&amp;&lt;&quot;\"", "a=&<\""), ("a=\"x&y\"", ""), ("a=\"1\" junk", ""), ("a=\"1", ""),
            ("a=\"<\"", ""), ("x:a=\"1\"", "x:a=1"), ("1a=\"1\"", ""), ("a='\"'", "a=\""), ("a=\"&#65;\"", "a=A"), ("a=\"&bogus;\"", ""), ("a=\"1\"\n\tb=\"2\"", "a=1|b=2"), ("a>=\"1\"", "")] {
            assert_eq!(names(text), expected, "{text}");
        }
        assert_eq!(serialize(&[("a".into(), "<&>\"'\n\t".into()), ("b".into(), String::new())]), "a=\"&lt;&amp;&gt;&quot;'&#10;&#9;\" b=\"\"");
    }
}
