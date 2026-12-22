use super::super::init::{RequestInitMembers, request_credentials_mode_label};
use super::super::input::{
    normalize_request_method, normalize_request_referrer, request_body_already_used_error,
    request_body_stream_locked, request_headers_guard_for_mode, request_input_snapshot,
    request_method_allows_body,
};
use super::super::*;
use crate::{web_api_interfaces, webidl};
use moli_fetch::{RequestMode, RequestRedirectMode};

/// `fetch()` 与 `new Request()` 转换、校验完成后的请求。
pub(crate) struct RequestConstructionState {
    pub(crate) url: String,
    pub(crate) method: String,
    pub(crate) mode: String,
    pub(crate) cache: String,
    pub(crate) credentials: String,
    pub(crate) redirect_mode: RequestRedirectMode,
    pub(crate) referrer: String,
    pub(crate) referrer_policy: String,
    pub(crate) integrity: String,
    pub(crate) keepalive: bool,
    pub(crate) priority: moli_fetch::FetchPriorityHint,
    pub(crate) duplex: String,
    pub(crate) body: Option<Vec<u8>>,
    /// 正文来自输入的 `Request`（未被 init 覆盖）；`fetch()` 据此把原对象标记为已读。
    pub(crate) body_from_input: bool,
    /// 页面提供的流式正文；此时 `body` 为空，内容只能从流中读取。
    pub(crate) body_stream: Option<v8::Global<v8::Object>>,
    pub(crate) headers: Vec<(String, String)>,
    pub(crate) signal: Option<v8::Global<v8::Object>>,
}

impl RequestConstructionState {
    /// 请求模式；保存的文本均来自枚举，无法识别时按 `cors` 处理。
    pub(crate) fn request_mode(&self) -> RequestMode {
        self.mode.parse().unwrap_or(RequestMode::Cors)
    }

    /// 凭据模式；保存的文本均来自枚举，无法识别时按 `same-origin` 处理。
    pub(crate) fn credentials_mode(&self) -> moli_fetch::RequestCredentialsMode {
        self.credentials.parse().unwrap_or(moli_fetch::RequestCredentialsMode::SameOrigin)
    }

    /// 页面指定的优先级；`auto` 等同于未指定，返回 `None`。
    pub(crate) fn priority_hint(&self) -> Option<moli_fetch::FetchPriorityHint> {
        (self.priority != moli_fetch::FetchPriorityHint::Auto).then_some(self.priority)
    }
}

/// 解析 `fetch()` 的地址；`base` 为所属环境的基准地址，`input` 为原文，非法或含凭据时返回错误。
pub(crate) fn resolve_fetch_url(base: &url::Url, input: &str) -> Result<url::Url, webidl::WebIdlError> {
    let url = resolve_context_url(base, input, None).map_err(|_| webidl::WebIdlError::custom(format!("Failed to parse URL from {input}")))?;
    super::reject_url_credentials(url.as_str()).map_err(webidl::WebIdlError::custom)?;
    Ok(url)
}

/// 转换并校验 `(RequestInfo input, optional RequestInit init)`，供 `fetch()` 与 `new Request()` 共用。
///
/// `operation` 为 `fetch` 或 `Request`，只用于缺参报错；`resolve_url` 在字典转换之后解析字符串地址，
/// 窗口 `fetch()` 须等 receiver 所属文档确定后再解析，因此传入原样返回的闭包。
/// 返回规范化后的请求；任一参数非法时返回错误，此时没有任何网络或正文副作用。
pub(crate) fn convert_request_arguments<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    operation: &'static str,
    resolve_url: impl FnOnce(&mut v8::PinScope<'s, '_>, String) -> Result<String, webidl::WebIdlError>,
) -> Result<RequestConstructionState, webidl::WebIdlError> {
    if args.length() < 1 {
        return Err(webidl::WebIdlError::missing_required(webidl::Context::argument(operation, 1)));
    }
    let inherited = request_input_snapshot(scope, args.get(0))?;
    let input_url = match &inherited {
        Some(_) => None,
        None => Some(webidl::convert::<webidl::UsvString>(scope, args.get(0), webidl::Context::argument(operation, 1))?.into()),
    };
    let init_arg = args.get(1);
    let init = if init_arg.is_null_or_undefined() {
        None
    } else {
        let object = v8::Local::<v8::Object>::try_from(init_arg)
            .map_err(|_| webidl::WebIdlError::new(webidl::Context::argument(operation, 2), webidl::WebIdlErrorKind::NotDictionary("RequestInit")))?;
        Some(webidl::parse_dictionary_object::<RequestInitMembers<'s>>(scope, object)?)
    };
    let (mut state, input_body_unusable) = match inherited {
        Some(input) => {
            let state = RequestConstructionState {
                url: input.url,
                method: input.method,
                mode: input.mode,
                cache: input.cache,
                credentials: input.credentials,
                redirect_mode: parse_request_redirect_mode_label(&input.redirect).unwrap_or(RequestRedirectMode::Follow),
                referrer: input.referrer,
                referrer_policy: input.referrer_policy,
                integrity: input.integrity,
                keepalive: input.keepalive,
                priority: input.priority,
                duplex: input.duplex,
                body_from_input: input.body.is_some() || input.body_stream.is_some(),
                body: input.body,
                body_stream: input.body_stream,
                headers: input.headers,
                signal: input.signal,
            };
            (state, input.body_unusable)
        }
        None => {
            let url = resolve_url(scope, input_url.expect("string request input"))?;
            let state = RequestConstructionState {
                url,
                method: "GET".to_owned(),
                mode: "cors".to_owned(),
                cache: "default".to_owned(),
                credentials: "same-origin".to_owned(),
                redirect_mode: RequestRedirectMode::Follow,
                referrer: "about:client".to_owned(),
                referrer_policy: String::new(),
                integrity: String::new(),
                keepalive: false,
                priority: Default::default(),
                duplex: "half".to_owned(),
                body: None,
                body_from_input: false,
                body_stream: None,
                headers: Vec::new(),
                signal: None,
            };
            (state, false)
        }
    };
    let mut body_replaced = false;
    if let Some(init) = init {
        body_replaced = apply_request_init(scope, init, &mut state)?;
    }
    if input_body_unusable && !body_replaced {
        return Err(request_body_already_used_error());
    }
    Ok(state)
}

/// 把已转换的 `RequestInit` 写入 `state` 并检查成员间约束，检查顺序与浏览器一致；返回 init 是否提供了正文。
fn apply_request_init<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    init: RequestInitMembers<'s>,
    state: &mut RequestConstructionState,
) -> Result<bool, webidl::WebIdlError> {
    if let Some(referrer) = init.referrer {
        state.referrer = normalize_request_referrer(scope, &referrer)?;
    }
    if let Some(policy) = init.referrer_policy {
        state.referrer_policy = policy.0.to_owned();
    }
    if let Some(mode) = init.mode.map(|mode| mode.0) {
        if mode == RequestMode::Navigate {
            return Err(webidl::WebIdlError::custom_message(
                "Cannot construct a Request with a RequestInit whose mode member is set as 'navigate'.",
            ));
        }
        state.mode = mode.as_ref().to_owned();
    }
    if let Some(credentials) = init.credentials {
        state.credentials = request_credentials_mode_label(credentials.0).to_owned();
    }
    if let Some(cache) = init.cache {
        state.cache = cache.0.to_owned();
    }
    if state.cache == "only-if-cached" && state.mode != "same-origin" {
        return Err(webidl::WebIdlError::custom_message("'only-if-cached' can be set only with 'same-origin' mode"));
    }
    if let Some(redirect) = init.redirect {
        state.redirect_mode = redirect.0;
    }
    if let Some(integrity) = init.integrity {
        state.integrity = integrity;
    }
    if let Some(priority) = init.priority {
        state.priority = priority.0;
    }
    if let Some(keepalive) = init.keepalive {
        state.keepalive = keepalive;
    }
    if let Some(method) = init.method {
        state.method = normalize_request_method(&method)?;
    }
    if let Some(signal) = init.signal {
        state.signal = signal.0;
    }
    if state.mode == "no-cors" && !moli_fetch::is_cors_safelisted_method(&state.method) {
        return Err(webidl::WebIdlError::custom(format!("'{}' is unsupported in no-cors mode.", state.method)));
    }
    if let Some(headers) = init.headers {
        state.headers = headers;
    }
    state.headers = filter_headers_for_guard(&state.headers, request_headers_guard_for_mode(&state.mode));
    // null 正文等同于没有传，输入 Request 的正文仍然有效。
    let body = init.body.filter(|body| !body.is_null_or_undefined());
    if (body.is_some() || state.body_from_input) && !request_method_allows_body(&state.method) {
        return Err(webidl::WebIdlError::custom_message("Request with GET/HEAD method cannot have body."));
    }
    let Some(body) = body else { return Ok(false) };
    let stream = v8::Local::<v8::Object>::try_from(body).ok().filter(|body| web_api_interfaces::ReadableStream::is_instance(scope, *body));
    state.body_from_input = false;
    if let Some(stream) = stream {
        if init.duplex.is_none() {
            return Err(webidl::WebIdlError::custom_message("The `duplex` member must be specified for a request with a streaming body"));
        }
        if state.keepalive {
            return Err(webidl::WebIdlError::custom_message("Keepalive request cannot have a ReadableStream body."));
        }
        if !matches!(state.mode.as_str(), "same-origin" | "cors") {
            // 浏览器原文在 be 与引号之间没有空格。
            return Err(webidl::WebIdlError::custom_message("If request is made from ReadableStream, mode should be\"same-origin\" or \"cors\""));
        }
        if request_body_stream_locked(scope, body) {
            return Err(webidl::WebIdlError::custom_message("The provided ReadableStream is locked"));
        }
        state.body = None;
        state.body_stream = Some(v8::Global::new(scope, stream));
        return Ok(true);
    }
    if let Some(body) = body_init(scope, body, webidl::Context::member("RequestInit", "body"))? {
        state.body = Some(body.bytes);
        state.body_stream = None;
        append_default_body_content_type(&mut state.headers, body.content_type.as_deref());
    }
    Ok(true)
}
