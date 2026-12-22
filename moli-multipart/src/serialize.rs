use crate::parse::find_bytes;
use crate::types::{MultipartFormDataPart, MultipartFormDataPartValue};

/// 序列化表单数据；参数 `parts` 为各字段，返回请求体与带边界的 `Content-Type`，无错误。
/// 每次调用生成新的随机边界，因此同一 FormData 的两个请求边界不同。
pub fn serialize_multipart_form_data(parts: &[MultipartFormDataPart]) -> (Vec<u8>, String) {
    let boundary = multipart_boundary_with_candidate(parts, |_| random_multipart_boundary());
    let body = serialize_multipart_form_data_body(parts, &boundary);
    (body, format!("multipart/form-data; boundary={boundary}"))
}

pub(crate) fn serialize_multipart_form_data_body(
    parts: &[MultipartFormDataPart],
    boundary: &str,
) -> Vec<u8> {
    let mut body = Vec::new();
    for part in parts {
        body.extend_from_slice(b"--");
        body.extend_from_slice(boundary.as_bytes());
        body.extend_from_slice(b"\r\nContent-Disposition: form-data; name=\"");
        body.extend_from_slice(escape_multipart_name(&part.name).as_bytes());
        body.push(b'"');
        match &part.value {
            MultipartFormDataPartValue::Text(value) => {
                body.extend_from_slice(b"\r\n\r\n");
                body.extend_from_slice(value.as_bytes());
            }
            MultipartFormDataPartValue::Blob {
                filename,
                content_type,
                body: value,
            } => {
                body.extend_from_slice(b"; filename=\"");
                body.extend_from_slice(escape_multipart_name(filename).as_bytes());
                body.push(b'"');
                let content_type = if content_type.is_empty() {
                    super::types::DEFAULT_MULTIPART_BLOB_CONTENT_TYPE
                } else {
                    content_type
                };
                body.extend_from_slice(b"\r\nContent-Type: ");
                body.extend_from_slice(content_type.as_bytes());
                body.extend_from_slice(b"\r\n\r\n");
                body.extend_from_slice(value);
            }
        }
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(b"--");
    body.extend_from_slice(boundary.as_bytes());
    body.extend_from_slice(b"--\r\n");
    body
}

pub(crate) fn multipart_boundary_with_candidate(
    parts: &[MultipartFormDataPart],
    mut candidate: impl FnMut(u64) -> String,
) -> String {
    let mut salt = 0u64;
    loop {
        let boundary = candidate(salt);
        if !multipart_boundary_collides(parts, &boundary) {
            return boundary;
        }
        salt = salt.wrapping_add(1);
    }
}

/// 生成与 Chrome 同形的边界：`----WebKitFormBoundary` 加 16 个随机字母数字，无参数、无错误。
fn random_multipart_boundary() -> String {
    // Blink 的 64 项字符表：62 个字母数字，末尾重复 A、B 以便每 6 位取一个字符。
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789AB";
    // 标准库哈希种子来自系统随机源，无需为 12 字节随机数引入依赖。
    let random = || std::hash::BuildHasher::hash_one(&std::hash::RandomState::new(), 0u8);
    let suffix = [random(), random()]
        .into_iter()
        .flat_map(|bits| (0..8).map(move |index| char::from(ALPHABET[(bits >> (index * 6)) as usize & 63])));
    "----WebKitFormBoundary".chars().chain(suffix).collect()
}

pub(crate) fn multipart_boundary_collides(parts: &[MultipartFormDataPart], boundary: &str) -> bool {
    parts.iter().any(|part| {
        part.name.contains(boundary)
            || match &part.value {
                MultipartFormDataPartValue::Text(value) => value.contains(boundary),
                MultipartFormDataPartValue::Blob {
                    filename,
                    content_type,
                    body,
                } => {
                    filename.contains(boundary)
                        || content_type.contains(boundary)
                        || find_bytes(body, boundary.as_bytes()).is_some()
                }
            }
    })
}

pub(crate) fn escape_multipart_name(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\n' => escaped.push_str("%0A"),
            '\r' => escaped.push_str("%0D"),
            '"' => escaped.push_str("%22"),
            _ => escaped.push(ch),
        }
    }
    escaped
}
