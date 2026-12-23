use super::*;
use crate::webidl;
use moli_fetch::{FetchPriorityHint, RequestCredentialsMode, RequestMode, RequestRedirectMode};
use std::str::FromStr;

/// 执行 `fetch()` 的参数转换，失败时返回用于拒绝 Promise 的异常值。
///
/// `interface` 为报错中的接口名（`Window` 或 `WorkerGlobalScope`），`convert` 做转换与校验。
/// 页面 getter 抛出的异常（含原始值）原样返回；本运行时产生的错误在这里补上调用前缀，
/// 因为异常被转成拒绝后不会再经过传播回调。必须在消耗正文或发出请求之前调用。
pub(crate) fn convert_fetch_arguments<'s, T>(
    scope: &mut v8::PinScope<'s, '_>,
    interface: &str,
    convert: impl FnOnce(&mut v8::PinScope<'s, '_>) -> Result<T, webidl::WebIdlError>,
) -> Result<T, v8::Local<'s, v8::Value>> {
    let result = {
        let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
        let mut conversion_scope = try_catch.init();
        let result = convert(&mut conversion_scope);
        if !conversion_scope.has_caught() && let Err(error) = &result { webidl::throw_error(&mut conversion_scope, error); }
        let exception = conversion_scope.has_caught().then(|| conversion_scope.exception()).flatten();
        conversion_scope.reset();
        match (result, exception) {
            (Ok(value), None) => return Ok(value),
            (_, exception) => exception,
        }
    };
    let Some(exception) = result else { return Err(v8::undefined(scope).into()) };
    if let Ok(object) = v8::Local::<v8::Object>::try_from(exception) {
        moli_v8_util::apply_exception_context(scope, object, interface, "fetch", 2);
    }
    Err(exception)
}

#[derive(Clone, Copy, webidl::WebIdlEnum)]
#[webidl(name = "RequestCredentials", parse_with = parse_request_credentials_mode_webidl)]
pub(super) struct RequestCredentialsModeWebIdl(pub(super) RequestCredentialsMode);

#[derive(Clone, Copy, webidl::WebIdlEnum)]
#[webidl(name = "RequestMode", parse_with = parse_request_mode_webidl)]
pub(super) struct RequestModeWebIdl(pub(super) RequestMode);

#[derive(Clone, Copy, webidl::WebIdlEnum)]
#[webidl(name = "RequestRedirect", parse_with = parse_request_redirect_mode_webidl)]
pub(super) struct RequestRedirectModeWebIdl(pub(super) RequestRedirectMode);

#[derive(Clone, Copy, webidl::WebIdlEnum)]
#[webidl(name = "FetchPriority", parse_with = parse_request_priority_webidl)]
pub(super) struct RequestPriorityWebIdl(pub(super) FetchPriorityHint);

/// 声明取值固定、只需保留原文的字符串枚举。
macro_rules! token_enum {
    ($type:ident, $parse:ident, $name:literal, [$($token:literal),+]) => {
        #[derive(Clone, Copy, webidl::WebIdlEnum)]
        #[webidl(name = $name, parse_with = $parse)]
        pub(super) struct $type(pub(super) &'static str);

        /// 解析枚举原文；区分大小写，未知值返回 `None`。
        fn $parse(value: &str) -> Option<$type> {
            [$($token),+].into_iter().find(|token| *token == value).map($type)
        }
    };
}

token_enum!(RequestCacheWebIdl, parse_request_cache, "RequestCache", ["default", "no-store", "reload", "no-cache", "force-cache", "only-if-cached"]);
token_enum!(RequestDuplexWebIdl, parse_request_duplex, "RequestDuplex", ["half"]);
token_enum!(ReferrerPolicyWebIdl, parse_referrer_policy, "ReferrerPolicy", ["", "no-referrer", "no-referrer-when-downgrade", "same-origin", "origin", "strict-origin", "origin-when-cross-origin", "strict-origin-when-cross-origin", "unsafe-url"]);
token_enum!(AddressSpaceWebIdl, parse_address_space, "IPAddressSpace", ["local", "private", "public", "loopback", "unknown"]);

/// `fetch()` 与 `new Request()` 共用的 `RequestInit`；字段按属性名排序，与浏览器读取顺序一致。
#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "RequestInit")]
pub(super) struct RequestInitMembers<'s> {
    #[webidl(with = ad_auction_headers_member)]
    _ad_auction_headers: Option<bool>,
    #[webidl(converter = "raw")]
    pub(super) body: Option<v8::Local<'s, v8::Value>>,
    #[webidl(converter = "enum")]
    pub(super) cache: Option<RequestCacheWebIdl>,
    #[webidl(converter = "enum")]
    pub(super) credentials: Option<RequestCredentialsModeWebIdl>,
    #[webidl(converter = "enum")]
    pub(super) duplex: Option<RequestDuplexWebIdl>,
    #[webidl(with = headers_member)]
    pub(super) headers: Option<Vec<(String, String)>>,
    pub(super) integrity: Option<String>,
    pub(super) keepalive: Option<bool>,
    pub(super) method: Option<String>,
    #[webidl(converter = "enum")]
    pub(super) mode: Option<RequestModeWebIdl>,
    #[webidl(converter = "enum")]
    pub(super) priority: Option<RequestPriorityWebIdl>,
    #[webidl(with = private_token_member)]
    _private_token: Option<()>,
    #[webidl(converter = "enum")]
    pub(super) redirect: Option<RequestRedirectModeWebIdl>,
    pub(super) referrer: Option<String>,
    #[webidl(converter = "enum")]
    pub(super) referrer_policy: Option<ReferrerPolicyWebIdl>,
    #[webidl(with = signal_member)]
    pub(super) signal: Option<RequestSignal>,
    #[webidl(converter = "enum")]
    _target_address_space: Option<AddressSpaceWebIdl>,
}

/// `RequestInit.signal` 的有效值：`None` 表示显式传入 `null`。
pub(super) struct RequestSignal(pub(super) Option<v8::Global<v8::Object>>);

/// 读取 `RequestInit` 的一个成员；参数为作用域、字典与成员名，缺省返回 `None`，getter 抛出的异常原样传播。
fn member<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, key: &'static str) -> Result<Option<v8::Local<'s, v8::Value>>, webidl::WebIdlError> {
    Ok(webidl::property_result(scope, object, key, webidl::Context::member("RequestInit", key))?.filter(|value| !value.is_undefined()))
}

/// 按浏览器文案生成成员读取失败；`key` 为成员名，`reason` 为不带位置的原因。
fn member_error(key: &str, reason: &str) -> webidl::WebIdlError {
    webidl::WebIdlError::custom(format!("Failed to read the '{key}' property from 'RequestInit': {reason}"))
}

/// `adAuctionHeaders` 只在窗口中存在，Worker 不读取；值不影响请求，仅保留可观察的读取。
fn ad_auction_headers_member<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, _key: &str) -> Result<Option<bool>, webidl::WebIdlError> {
    if context_host_ptr_from_global_bridge(scope).is_none() { return Ok(None); }
    Ok(member(scope, object, "adAuctionHeaders")?.map(|value| value.boolean_value(scope)))
}

/// 转换 `headers`；类型与编码错误带成员前缀，名称或值本身非法时保持 `Invalid name`、`Invalid value`。
fn headers_member<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, _key: &str) -> Result<Option<Vec<(String, String)>>, webidl::WebIdlError> {
    let Some(headers) = member(scope, object, "headers")? else { return Ok(None) };
    headers_entries_from_init(scope, headers).map(Some).map_err(|error| {
        let detail = error.detail();
        if error.is_pending_exception() || detail.starts_with("Invalid ") { error } else { member_error("headers", &detail) }
    })
}

/// 校验 `privateToken` 的形状；本运行时不签发令牌，合法字典只读取不生效。
fn private_token_member<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, _key: &str) -> Result<Option<()>, webidl::WebIdlError> {
    let Some(value) = member(scope, object, "privateToken")? else { return Ok(None) };
    let Ok(token) = v8::Local::<v8::Object>::try_from(value) else { return Err(member_error("privateToken", "The provided value is not of type 'PrivateToken'.")) };
    let operation = webidl::property_result(scope, token, "operation", webidl::Context::member("RequestInit", "privateToken"))?;
    if operation.is_none_or(|value| value.is_undefined()) {
        return Err(member_error("privateToken", "Failed to read the 'operation' property from 'PrivateToken': Required member is undefined."));
    }
    Ok(Some(()))
}

/// 转换 `signal`；`null` 表示不继承信号，其他非 `AbortSignal` 值报错。
fn signal_member<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, _key: &str) -> Result<Option<RequestSignal>, webidl::WebIdlError> {
    let Some(value) = member(scope, object, "signal")? else { return Ok(None) };
    if value.is_null() { return Ok(Some(RequestSignal(None))); }
    match v8::Local::<v8::Object>::try_from(value) {
        Ok(signal) if crate::web_api_interfaces::AbortSignal::is_instance(scope, signal) => Ok(Some(RequestSignal(Some(v8::Global::new(scope, signal))))),
        _ => Err(member_error("signal", "Failed to convert value to 'AbortSignal'.")),
    }
}

pub(in crate::network_host) fn request_credentials_mode_label(
    mode: RequestCredentialsMode,
) -> &'static str {
    mode.into()
}

pub(crate) fn request_redirect_mode_label(mode: RequestRedirectMode) -> &'static str {
    mode.into()
}

pub(crate) fn parse_request_redirect_mode_label(value: &str) -> Option<RequestRedirectMode> {
    RequestRedirectMode::from_str(value).ok()
}

fn parse_request_credentials_mode_webidl(value: &str) -> Option<RequestCredentialsModeWebIdl> {
    RequestCredentialsMode::from_str(value)
        .ok()
        .map(RequestCredentialsModeWebIdl)
}

fn parse_request_mode_webidl(value: &str) -> Option<RequestModeWebIdl> {
    RequestMode::from_str(value).ok().map(RequestModeWebIdl)
}

fn parse_request_redirect_mode_webidl(value: &str) -> Option<RequestRedirectModeWebIdl> {
    RequestRedirectMode::from_str(value)
        .ok()
        .map(RequestRedirectModeWebIdl)
}

fn parse_request_priority_webidl(value: &str) -> Option<RequestPriorityWebIdl> {
    FetchPriorityHint::from_str(value)
        .ok()
        .map(RequestPriorityWebIdl)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_priority_webidl_enum_is_case_sensitive() {
        assert!(<RequestPriorityWebIdl as webidl::WebIdlEnum>::parse_token("high").is_some());
        assert!(<RequestPriorityWebIdl as webidl::WebIdlEnum>::parse_token("HIGH").is_none());
    }
}
