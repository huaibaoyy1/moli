use super::*;
use moli_web_mime::data_url_body_and_mime_type;
use std::fmt;

#[derive(Debug)]
pub(crate) enum LocalUrlError {
    BlobMethod { method: String },
    BlobUnavailable { url: url::Url },
    InvalidData { url: url::Url },
    /// 内容与 `fetch()` 指定的 `integrity` 不符。
    IntegrityMismatch { url: url::Url },
}

impl fmt::Display for LocalUrlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BlobMethod { method } => write!(f, "blob URL fetch requires GET, got `{method}`"),
            Self::BlobUnavailable { url } => write!(f, "blob URL `{url}` is unavailable"),
            Self::InvalidData { url } => write!(f, "data URL `{url}` is invalid"),
            Self::IntegrityMismatch { url } => write!(f, "request `{url}` failed its integrity check"),
        }
    }
}

impl std::error::Error for LocalUrlError {}

/// 响应暴露给页面的 `statusText`（Fetch Response 与 XHR 共用）。
///
/// 实际协商到 HTTP/2、HTTP/3 时为空串：这两个协议没有 reason phrase，Chrome 也返回 ""（上游 `cfc97efe51`）；
/// 其余情况返回状态码的标准短语，未知状态码为空串。
///
/// shortcut: HTTP/1 服务器自定义的 reason phrase 没有透传，仍用标准短语；缓存命中时没有协议版本，H2 响应从缓存读出
/// 也回落到标准短语。需要时按上游把原始 status text 存进 ResponseHead 和缓存元数据（会改缓存持久化格式）。
pub(in crate::network_host) fn http_status_text(head: &moli_fetch::ResponseHead) -> &'static str {
    if matches!(
        head.negotiated_http_version,
        Some(moli_fetch::NegotiatedHttpVersion::Http2 | moli_fetch::NegotiatedHttpVersion::Http3)
    ) {
        return "";
    }
    StatusCode::from_u16(head.status)
        .ok()
        .and_then(|status| status.canonical_reason())
        .unwrap_or("")
}

pub(crate) fn blob_url_response(url: &url::Url) -> Option<Response> {
    let (body_bytes, mime_type) = blob::object_url_bytes_and_type(url.as_str())?;
    let headers = moli_fetch::headers_from_byte_strings(&[
        ("Content-Length".to_owned(), body_bytes.len().to_string()),
        ("Content-Type".to_owned(), mime_type),
    ])
    .expect("Blob response headers contain ByteStrings");
    Some(Response::from_head_and_lossy_body_bytes(
        moli_fetch::ResponseHead {
            final_url: url.clone(),
            status: 200,
            headers,
            request_cookie_report: None,
            cookie_set_reports: Vec::new(),
            redirected: false,
            redirect_chain: Vec::new(),
            from_cache: false,
            negotiated_http_version: None,
        },
        body_bytes,
    ))
}

pub(crate) fn data_url_response(url: &url::Url) -> Option<Response> {
    let (body_bytes, mime_type) = data_url_body_and_mime_type(url.as_str())?;
    Some(Response::from_head_and_lossy_body_bytes(
        moli_fetch::ResponseHead {
            final_url: url.clone(),
            status: 200,
            headers: vec![(
                "Content-Type".to_owned(),
                moli_fetch::header_value_from_byte_string(&mime_type)
                    .expect("serialized MIME types contain ByteStrings"),
            )],
            request_cookie_report: None,
            cookie_set_reports: Vec::new(),
            redirected: false,
            redirect_chain: Vec::new(),
            from_cache: false,
            negotiated_http_version: None,
        },
        body_bytes,
    ))
}

/// Reads a local resource for consumers whose requests always use GET.
pub(crate) fn local_url_response(url: &url::Url) -> Option<Response> {
    local_url_response_result(url, "GET").and_then(Result::ok)
}

/// Resolves renderer-owned URL schemes without falling through to the network
/// transport when the local resource is malformed, revoked, or unavailable.
///
/// `None` means that the URL is not owned by this resolver. `Some(Err(..))`
/// means that it is a local URL and therefore must fail locally instead of
/// being handed to the transport.
/// `method` is the request's already normalized method.
pub(crate) fn local_url_response_result(
    url: &url::Url,
    method: &str,
) -> Option<Result<Response, LocalUrlError>> {
    match url.scheme() {
        "blob" if method != "GET" => Some(Err(LocalUrlError::BlobMethod {
            method: method.to_owned(),
        })),
        "blob" => Some(
            blob_url_response(url)
                .ok_or_else(|| LocalUrlError::BlobUnavailable { url: url.clone() }),
        ),
        "data" => Some(
            data_url_response(url).ok_or_else(|| LocalUrlError::InvalidData { url: url.clone() }),
        ),
        _ => None,
    }
}

/// 同 [`local_url_response_result`]，并按 `integrity`（空文本表示不校验）检查内容，不符时返回 `IntegrityMismatch`。
pub(crate) fn local_url_response_with_integrity(url: &url::Url, method: &str, integrity: &str) -> Option<Result<Response, LocalUrlError>> {
    Some(local_url_response_result(url, method)?.and_then(|response| {
        let matches = crate::subresource_integrity::response_matches_subresource_integrity_metadata(response.body_bytes(), Some(integrity), true);
        if matches { Ok(response) } else { Err(LocalUrlError::IntegrityMismatch { url: url.clone() }) }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_url_response_decodes_plain_and_base64_payloads() {
        let plain = url::Url::parse("data:,BB-8").unwrap();
        let (_, body) = data_url_response(&plain).unwrap().into_body();
        let (text, _) = body.try_into_lossy_materialized_text().unwrap();
        assert_eq!(text, "BB-8");

        let base64 = url::Url::parse("data:text/plain;base64,Sy0yU08=").unwrap();
        let (_, body) = data_url_response(&base64).unwrap().into_body();
        let (text, _) = body.try_into_lossy_materialized_text().unwrap();
        assert_eq!(text, "K-2SO");
    }

    #[test]
    fn data_url_response_preserves_supplied_charset_parameter() {
        let url = url::Url::parse("data:text/html;charset=iso-2022-jp,hello").unwrap();
        let response = data_url_response(&url).unwrap();

        assert_eq!(
            response
                .head()
                .headers
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case("content-type"))
                .map(|(_, value)| value.as_slice()),
            Some(b"text/html;charset=iso-2022-jp".as_slice())
        );
    }

    #[test]
    fn unavailable_blob_url_is_a_local_failure() {
        let url = url::Url::parse("blob:https://example.test/not-registered").unwrap();

        let error = local_url_response_result(&url, "GET")
            .expect("blob URL must be owned by the local resolver")
            .expect_err("an unregistered blob URL must fail locally");

        assert_eq!(
            error.to_string(),
            "blob URL `blob:https://example.test/not-registered` is unavailable"
        );
    }
}
