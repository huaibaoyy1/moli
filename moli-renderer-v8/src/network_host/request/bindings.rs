mod init;

pub(crate) use self::init::{RequestConstructionState, convert_request_arguments, resolve_fetch_url};
use super::input::{mark_request_input_body_used_for_fetch, request_headers_guard_for_mode, try_resolve_request_constructor_url_for_scope};
use super::*;
use crate::web_api_interfaces;
use crate::webidl;
use moli_webapi_declare::WebApiObject;

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::Request)]
struct RequestInstanceDeclaration<'scope> {
    #[webapi(slot = REQUEST_METHOD_SLOT)]
    method: String,
    #[webapi(slot = REQUEST_URL_SLOT)]
    url: String,
    #[webapi(slot = REQUEST_HEADERS_SLOT)]
    headers: v8::Local<'scope, v8::Object>,
    #[webapi(slot = REQUEST_DESTINATION_SLOT, init = "")]
    destination: (),
    #[webapi(slot = REQUEST_REFERRER_SLOT)]
    referrer: String,
    #[webapi(slot = REQUEST_REFERRER_POLICY_SLOT)]
    referrer_policy: String,
    #[webapi(slot = REQUEST_MODE_SLOT)]
    mode: String,
    #[webapi(slot = REQUEST_CREDENTIALS_SLOT)]
    credentials: String,
    #[webapi(slot = REQUEST_CACHE_SLOT)]
    cache: String,
    #[webapi(slot = REQUEST_REDIRECT_SLOT)]
    redirect: String,
    #[webapi(slot = REQUEST_INTEGRITY_SLOT)]
    integrity: String,
    #[webapi(slot = REQUEST_KEEPALIVE_SLOT)]
    keepalive: bool,
    #[webapi(slot = REQUEST_PRIORITY_SLOT)]
    priority: String,
    #[webapi(slot = REQUEST_SIGNAL_SLOT)]
    signal: v8::Local<'scope, v8::Value>,
    #[webapi(slot = REQUEST_DUPLEX_SLOT)]
    duplex: String,
    #[webapi(slot = REQUEST_IS_HISTORY_NAVIGATION_SLOT, init = false)]
    is_history_navigation: (),
    #[webapi(slot = REQUEST_IS_RELOAD_NAVIGATION_SLOT, init = false)]
    is_reload_navigation: (),
    #[webapi(slot = REQUEST_BODY_SLOT)]
    body: v8::Local<'scope, v8::Value>,
    #[webapi(slot = REQUEST_BODY_USED_SLOT, init = false)]
    body_used: (),
}

pub(crate) fn request_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "Request") { return; }

    let obj = args.this();
    let data = args.data();
    let child_handle = callback_child_handle(scope, data);
    let base_url = callback_base_url(scope, data);
    let mut state = match convert_request_arguments(scope, &args, "Request", |scope, input| {
        let url = try_resolve_request_constructor_url_for_scope(scope, &input, child_handle, base_url)
            .map_err(|_| webidl::WebIdlError::custom(format!("Failed to parse URL from {input}")))?;
        reject_url_credentials(&url).map_err(webidl::WebIdlError::custom)?;
        Ok(url)
    }) {
        Ok(state) => state,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };

    let body_buffer = state
        .body
        .take()
        .and_then(|body| set_network_body_owned_bytes(scope, obj, body));

    let headers_obj = build_headers_object_with_state(
        scope,
        &state.headers,
        request_headers_guard_for_mode(&state.mode),
        false,
    );

    let body_value = match &state.body_stream {
        Some(stream) => v8::Local::new(scope, stream).into(),
        None => body_buffer
            .and_then(|buffer| new_readable_stream_from_array_buffer(scope, buffer, buffer.byte_length()))
            .map_or_else(|| v8::null(scope).into(), Into::into),
    };
    // Chrome 即使用 init.body 换掉正文，也把输入请求标为已使用。
    if let Ok(input) = v8::Local::<v8::Object>::try_from(args.get(0)) {
        mark_request_input_body_used_for_fetch(scope, input);
    }
    let signal_source = state
        .signal
        .as_ref()
        .map(|signal| v8::Local::new(scope, signal));
    let signal = match new_abort_signal_for_request_with_source(scope, signal_source) {
        Some(signal) => signal,
        None if state.signal.is_some() => return,
        None => v8::undefined(scope).into(),
    };
    RequestInstanceDeclaration::new(
        state.method,
        state.url,
        headers_obj,
        state.referrer,
        state.referrer_policy,
        state.mode,
        state.credentials,
        state.cache,
        request_redirect_mode_label(state.redirect_mode).to_owned(),
        state.integrity,
        state.keepalive,
        state.priority.as_ref().to_owned(),
        signal,
        state.duplex,
        body_value,
    )
    .initialize(scope, obj)
    .expect("Request instance declaration should initialize");
    mark_request_object(scope, obj);

    rv.set(obj.into());
}

/// 拒绝带用户名或密码的请求地址；`url` 为已解析的地址，合法时返回空，否则返回不带调用前缀的报错正文。
pub(crate) fn reject_url_credentials(url: &str) -> Result<(), String> {
    let has_credentials = url::Url::parse(url).is_ok_and(|url| !url.username().is_empty() || url.password().is_some());
    if has_credentials { Err(format!("Request cannot be constructed from a URL that includes credentials: {url}")) } else { Ok(()) }
}

fn callback_base_url(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> Option<url::Url> {
    if !value.is_string() {
        return None;
    }
    value
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
        .and_then(|value| url::Url::parse(&value).ok())
}

fn callback_child_handle(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> Option<crate::document_runtime::DomHandle> {
    if let Ok(big) = v8::Local::<v8::BigInt>::try_from(value) {
        let (index, lossless) = big.u64_value();
        return lossless
            .then_some(index)
            .and_then(|index| usize::try_from(index).ok())
            .map(crate::document_runtime::DomHandle::new);
    }
    value
        .integer_value(scope)
        .filter(|index| *index >= 0)
        .and_then(|index| usize::try_from(index).ok())
        .map(crate::document_runtime::DomHandle::new)
}
