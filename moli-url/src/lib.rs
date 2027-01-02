pub mod components;
mod invalid;
pub mod origin;
pub mod search_params;

pub use invalid::invalid_url_display;
pub use origin::{
    WebOrigin, is_about_blank, is_opaque_origin, is_potentially_trustworthy_url,
    origin_ascii_serialization, origin_ascii_serialization_with_about_blank_inheritance,
    origin_unicode_serialization, parsed_same_origin, same_origin, tuple_origin_url,
};

/// 解码地址中用户名或密码的 `%XX`；不完整的转义原样保留，非 UTF-8 字节替换为 U+FFFD。
pub fn percent_decode_userinfo(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && let (Some(high), Some(low)) = (bytes.get(index + 1), bytes.get(index + 2))
            && let (Some(high), Some(low)) = (
                char::from(*high).to_digit(16),
                char::from(*low).to_digit(16),
            )
        {
            out.push((high * 16 + low) as u8);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
