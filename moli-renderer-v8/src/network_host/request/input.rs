use super::super::headers::HeadersGuard;
use super::*;
use crate::native_bridge::WindowEnvironmentSettings;
use crate::web_api_interfaces;
use crate::webidl;
use moli_url::WebOrigin;
use url::Url;

pub(in crate::network_host) fn normalize_request_method(
    method: &str,
) -> Result<String, webidl::WebIdlError> {
    if method.is_empty() || !method.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte)) {
        return Err(webidl::WebIdlError::custom(format!("'{method}' is not a valid HTTP method.")));
    }
    let normalized = method.to_ascii_uppercase();
    if matches!(normalized.as_str(), "CONNECT" | "TRACE" | "TRACK") {
        return Err(webidl::WebIdlError::custom(format!("'{method}' HTTP method is unsupported.")));
    }
    if matches!(
        normalized.as_str(),
        "DELETE" | "GET" | "HEAD" | "OPTIONS" | "POST" | "PUT"
    ) {
        Ok(normalized)
    } else {
        Ok(method.to_owned())
    }
}

pub(super) fn request_method_allows_body(method: &str) -> bool {
    !matches!(method, "GET" | "HEAD")
}

pub(super) fn request_headers_guard_for_mode(mode: &str) -> HeadersGuard {
    if mode == "no-cors" {
        HeadersGuard::RequestNoCors
    } else {
        HeadersGuard::Request
    }
}

pub(crate) struct RequestInputSnapshot {
    pub(crate) url: String,
    pub(crate) method: String,
    pub(crate) mode: String,
    pub(crate) cache: String,
    pub(crate) credentials: String,
    pub(crate) redirect: String,
    pub(crate) referrer: String,
    pub(crate) referrer_policy: String,
    pub(crate) integrity: String,
    pub(crate) keepalive: bool,
    pub(crate) priority: moli_fetch::FetchPriorityHint,
    pub(crate) duplex: String,
    pub(crate) body: Option<Vec<u8>>,
    /// 由页面流构造的正文；此时 `body` 为空。
    pub(crate) body_stream: Option<v8::Global<v8::Object>>,
    pub(crate) body_unusable: bool,
    pub(crate) headers: Vec<(String, String)>,
    pub(crate) signal: Option<v8::Global<v8::Object>>,
}

pub(crate) fn mark_request_input_body_used_for_fetch<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) {
    if !is_branded_request_object(scope, object) {
        return;
    }
    let has_body = request_slot_value(scope, object, REQUEST_BODY_SLOT)
        .is_some_and(|body| !body.is_null_or_undefined());
    if has_body {
        set_request_slot_bool(scope, object, REQUEST_BODY_USED_SLOT, true);
    }
}

/// 读取作为输入的 `Request`；参数为作用域和第一个实参，普通对象与其他值返回 `None`，由调用方按字符串地址处理。
/// 正文已读或被锁时标记为不可用，由调用方在确认 init 没有替换正文后报错。
pub(super) fn request_input_snapshot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Result<Option<RequestInputSnapshot>, webidl::WebIdlError> {
    match v8::Local::<v8::Object>::try_from(value) {
        Ok(object) if is_branded_request_object(scope, object) => request_input_snapshot_from_private_slots(scope, object).map(Some),
        _ => Ok(None),
    }
}

fn request_input_snapshot_from_private_slots<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Result<RequestInputSnapshot, webidl::WebIdlError> {
    let url = request_slot_string(scope, object, REQUEST_URL_SLOT).unwrap_or_default();
    let method = request_slot_string(scope, object, REQUEST_METHOD_SLOT)
        .map(|value| normalize_request_method(&value))
        .transpose()?
        .unwrap_or_else(|| "GET".to_owned());
    let mode =
        request_slot_string(scope, object, REQUEST_MODE_SLOT).unwrap_or_else(|| "cors".to_owned());
    let cache = request_slot_string(scope, object, REQUEST_CACHE_SLOT)
        .unwrap_or_else(|| "default".to_owned());
    let credentials = request_slot_string(scope, object, REQUEST_CREDENTIALS_SLOT)
        .unwrap_or_else(|| "same-origin".to_owned());
    let redirect = request_slot_string(scope, object, REQUEST_REDIRECT_SLOT)
        .unwrap_or_else(|| "follow".to_owned());
    let referrer = request_slot_string(scope, object, REQUEST_REFERRER_SLOT)
        .unwrap_or_else(|| "about:client".to_owned());
    let referrer_policy =
        request_slot_string(scope, object, REQUEST_REFERRER_POLICY_SLOT).unwrap_or_default();
    let integrity = request_slot_string(scope, object, REQUEST_INTEGRITY_SLOT).unwrap_or_default();
    let keepalive = request_slot_bool(scope, object, REQUEST_KEEPALIVE_SLOT);
    let priority = request_slot_string(scope, object, REQUEST_PRIORITY_SLOT)
        .and_then(|value| value.parse().ok())
        .unwrap_or_default();
    let duplex = request_slot_string(scope, object, REQUEST_DUPLEX_SLOT)
        .unwrap_or_else(|| "half".to_owned());
    let body_unusable = request_body_unusable(scope, object);
    let body = if body_unusable {
        None
    } else {
        try_network_body_bytes_from_object(scope, object).map_err(|_| {
            webidl::WebIdlError::custom_message("Failed to materialize request body")
        })?
    };
    let body_stream = request_slot_value(scope, object, REQUEST_BODY_SLOT)
        .filter(|_| body.is_none() && !body_unusable)
        .and_then(|stream| v8::Local::<v8::Object>::try_from(stream).ok())
        .map(|stream| v8::Global::new(scope, stream));
    // Inherited headers are an internal list copy, unlike an explicit
    // RequestInit.headers value, which undergoes WebIDL iterable conversion.
    let headers = request_headers_entries(scope, object);
    let signal = request_slot_value(scope, object, REQUEST_SIGNAL_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .map(|signal| v8::Global::new(scope, signal));
    Ok(RequestInputSnapshot {
        url,
        method,
        mode,
        cache,
        credentials,
        redirect,
        referrer,
        referrer_policy,
        integrity,
        keepalive,
        priority,
        duplex,
        body,
        body_stream,
        body_unusable,
        headers,
        signal,
    })
}

pub(super) fn request_body_already_used_error() -> webidl::WebIdlError {
    webidl::WebIdlError::custom_message(
        "Cannot construct a Request with a Request object that has already been used.",
    )
}

fn request_body_unusable<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> bool {
    let Some(body) = request_slot_value(scope, object, REQUEST_BODY_SLOT) else {
        return false;
    };
    if body.is_null_or_undefined() {
        return false;
    }
    request_slot_bool(scope, object, REQUEST_BODY_USED_SLOT)
        || request_body_stream_locked(scope, body)
}

pub(super) fn request_body_stream_locked<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    body: v8::Local<'s, v8::Value>,
) -> bool {
    let Ok(stream) = v8::Local::<v8::Object>::try_from(body) else {
        return false;
    };
    if !web_api_interfaces::ReadableStream::is_instance(scope, stream) {
        return false;
    }
    stream
        .get(scope, v8str(scope, "locked").into())
        .map(|value| value.boolean_value(scope))
        .unwrap_or(false)
}

pub(crate) fn try_resolve_request_constructor_url(
    scope: &mut v8::PinScope<'_, '_>,
    input: &str,
) -> Result<String, RequestUrlError> {
    try_resolve_request_constructor_url_for_scope(scope, input, None, None)
}

pub(crate) fn try_resolve_request_constructor_url_for_child(
    scope: &mut v8::PinScope<'_, '_>,
    input: &str,
    child_handle: Option<crate::document_runtime::DomHandle>,
) -> Result<String, RequestUrlError> {
    try_resolve_request_constructor_url_for_scope(scope, input, child_handle, None)
}

pub(crate) fn try_resolve_request_constructor_url_for_base(
    scope: &mut v8::PinScope<'_, '_>,
    input: &str,
    base_url: Option<url::Url>,
) -> Result<String, RequestUrlError> {
    try_resolve_request_constructor_url_for_scope(scope, input, None, base_url)
}

pub(crate) fn try_resolve_request_constructor_url_for_scope(
    scope: &mut v8::PinScope<'_, '_>,
    input: &str,
    child_handle: Option<crate::document_runtime::DomHandle>,
    base_url: Option<url::Url>,
) -> Result<String, RequestUrlError> {
    if let Ok(url) = url::Url::parse(input) {
        return Ok(url.into());
    }
    if let Some(base_url) = base_url {
        return resolve_context_url(&base_url, input, None)
            .map(|url| url.to_string())
            .map_err(RequestUrlError::from);
    }
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        let host = unsafe { &*host_ptr };
        let api_base_url =
            if let Some(settings) = WindowEnvironmentSettings::for_current_realm(scope) {
                settings
                    .api_base_url(host)
                    .ok_or(RequestUrlError::AssociatedDocumentUnavailable)?
            } else {
                child_handle
                    .and_then(|handle| host.child_browsing_context_base_url(handle))
                    .unwrap_or_else(|| {
                        let owner = effective_subresource_request_owner(scope, host);
                        subresource_api_base_url(scope, host, owner)
                            .unwrap_or_else(|| host.document_url().clone())
                    })
            };
        resolve_context_url(&api_base_url, input, None)
            .map(|url| url.to_string())
            .map_err(RequestUrlError::from)
    } else if let Some(worker_url) = crate::context_bootstrap::current_worker_script_url(scope) {
        if worker_url.scheme() == "blob" {
            return Err(RequestUrlError::OpaqueWorkerBase {
                input: input.to_owned(),
            });
        }
        resolve_context_url(&worker_url, input, None)
            .map(|url| url.to_string())
            .map_err(RequestUrlError::from)
    } else {
        Ok(input.to_owned())
    }
}

/// 规范化 `RequestInit.referrer`；`input` 为原文，跨源地址按规范回退为 `about:client`，无法解析时报错。
pub(super) fn normalize_request_referrer(scope: &mut v8::PinScope<'_, '_>, input: &str) -> Result<String, webidl::WebIdlError> {
    if input.is_empty() || input == "about:client" {
        return Ok(input.to_owned());
    }
    let resolved = try_resolve_request_constructor_url(scope, input)
        .ok()
        .and_then(|resolved| Url::parse(&resolved).ok())
        .ok_or_else(|| webidl::WebIdlError::custom(format!("Referrer '{input}' is not a valid URL.")))?;
    let same_origin = current_request_context_origin(scope).is_none_or(|origin| WebOrigin::from_url(&resolved).same_origin(&origin));
    Ok(if same_origin { resolved.to_string() } else { "about:client".to_owned() })
}

fn current_request_context_origin(scope: &mut v8::PinScope<'_, '_>) -> Option<WebOrigin> {
    if let Some(settings) = WindowEnvironmentSettings::for_current_realm(scope) {
        return Some(settings.origin().clone());
    }
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        let host = unsafe { &*host_ptr };
        let owner = effective_subresource_request_owner(scope, host);
        let loader = host.document_resource_loader_for_dispatch_scope(owner)?;
        Some(loader.fetch_context().request_origin())
    } else {
        crate::worker::worker_global_origin(scope)
    }
}
