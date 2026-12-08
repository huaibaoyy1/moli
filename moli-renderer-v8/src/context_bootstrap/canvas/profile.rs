use v8;

/// 读取当前 Realm 已选 cap 的单个 Canvas 指纹字段。
///
/// 参数为当前 V8 作用域、分区名和字段名；返回转换后的字段，缺失或转换失败时返回 `None`。本函数不执行 I/O，也不抛错误；调用方收到 `None` 时须保留原行为。
pub(super) fn field<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    section: &str,
    field: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let profile = crate::fingerprint_profile::profile(scope)?;
    crate::fingerprint_profile::value(scope, profile.cap_value(section, field)?)
}

/// 按 JavaScript `encodeURIComponent` 规则编码 Canvas profile key 片段。
///
/// 参数为 UTF-8 文本，返回百分号编码后的片段。本函数不会失败；调用方只编码文本部分，数值参数应按原样追加。
pub(super) fn encode_component(value: &str) -> String {
    value.bytes().fold(String::new(), |mut output, byte| {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            output.push(byte as char);
        } else {
            output.push('%');
            output.push_str(&format!("{byte:02X}"));
        }
        output
    })
}

#[cfg(test)]
mod tests {
    use super::encode_component;

    #[test]
    fn encodes_canvas_key_components_like_javascript() {
        assert_eq!(encode_component("😎"), "%F0%9F%98%8E");
        assert_eq!(encode_component("a b"), "a%20b");
    }
}
