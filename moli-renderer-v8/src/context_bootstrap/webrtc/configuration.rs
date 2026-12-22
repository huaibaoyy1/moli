//! `RTCConfiguration` 的转换、校验与规范化。

use super::*;
use crate::webidl;

/// 转换失败：`Pending` 表示页面代码已抛出异常，其余携带异常名与正文。
enum Failure { Pending, Named(&'static str, String) }

impl From<webidl::WebIdlError> for Failure {
    /// 只在值不可迭代时产生，页面抛出的异常保持原样。
    fn from(error: webidl::WebIdlError) -> Self {
        if error.is_pending_exception() { Self::Pending } else { type_failure("The provided value cannot be converted to a sequence.") }
    }
}

fn type_failure(message: impl Into<String>) -> Failure { Failure::Named("TypeError", message.into()) }

/// 给成员转换错误补上 `Failed to read the '成员' property` 前缀。
fn member_failure(name: &str, failure: Failure) -> Failure {
    match failure { Failure::Named("TypeError", message) if !message.starts_with("Malformed") => type_failure(format!("Failed to read the '{name}' property from 'RTCConfiguration': {message}")), other => other }
}

/// 解析构造参数并返回规范化配置的 JSON；键按字母序，与 Chrome 的 `getConfiguration()` 相同。
///
/// 参数不合法时抛出 Chrome 同文的 TypeError 或 DOMException 并返回 None。
pub(super) fn parse<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<String> {
    match normalize(scope, value) {
        Ok(json) => Some(json.to_string()),
        Err(Failure::Pending) => None,
        Err(Failure::Named(name, message)) => {
            let message = format!("Failed to construct 'RTCPeerConnection': {message}");
            if name == "TypeError" { throw_type_error(scope, &message); } else {
                let error = new_dom_exception_value(scope, &message, name);
                scope.throw_exception(error);
            }
            None
        }
    }
}

fn normalize<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Result<serde_json::Value, Failure> {
    let dictionary = if value.is_null_or_undefined() { None } else {
        Some(v8::Local::<v8::Object>::try_from(value).map_err(|_| type_failure("The provided value is not of type 'RTCConfiguration'."))?)
    };
    let bundle = enumeration(scope, dictionary, "bundlePolicy", "RTCBundlePolicy", &["balanced", "max-compat", "max-bundle"])?;
    let certificates = member(scope, dictionary, "certificates")?;
    if !certificates.is_undefined() {
        for item in sequence(scope, certificates).map_err(|failure| member_failure("certificates", failure))? {
            // shortcut: 自备证书只做类型校验，不写入指纹；页面核对自备证书指纹时再接入。
            if !v8::Local::<v8::Object>::try_from(item).is_ok_and(|item| web_api_interfaces::RTCCertificate::is_instance(scope, item)) { return Err(member_failure("certificates", type_failure("Failed to convert value to 'RTCCertificate'."))); }
        }
    }
    let pool = member(scope, dictionary, "iceCandidatePoolSize")?;
    let pool = if pool.is_undefined() { 0.0 } else { pool.number_value(scope).ok_or(Failure::Pending)?.trunc() };
    if !(0.0..=255.0).contains(&pool) { return Err(member_failure("iceCandidatePoolSize", type_failure("Value is outside the 'octet' value range."))); }
    let servers = member(scope, dictionary, "iceServers")?;
    let mut ice_servers = Vec::new();
    if !servers.is_undefined() {
        for item in sequence(scope, servers).map_err(|failure| member_failure("iceServers", failure))? {
            let server = v8::Local::<v8::Object>::try_from(item).map_err(|_| member_failure("iceServers", type_failure("The provided value is not of type 'RTCIceServer'.")))?;
            ice_servers.push(ServerInit::read(scope, server).map_err(|failure| member_failure("iceServers", failure))?);
        }
    }
    let transport = enumeration(scope, dictionary, "iceTransportPolicy", "RTCIceTransportPolicy", &["all", "relay"])?;
    let mux = enumeration(scope, dictionary, "rtcpMuxPolicy", "RTCRtcpMuxPolicy", &["require", "negotiate"])?;
    let ice_servers = ice_servers.into_iter().map(ServerInit::validate).collect::<Result<Vec<_>, _>>()?;
    Ok(serde_json::json!({
        "alwaysNegotiateDataChannels": false, "bundlePolicy": bundle, "certificates": [], "encodedInsertableStreams": false,
        "iceCandidatePoolSize": pool as u8, "iceServers": ice_servers, "iceTransportPolicy": transport, "rtcpMuxPolicy": mux,
    }))
}

/// 读取字典成员；没有字典时视为 undefined。
fn member<'s>(scope: &mut v8::PinScope<'s, '_>, dictionary: Option<v8::Local<'s, v8::Object>>, name: &'static str) -> Result<v8::Local<'s, v8::Value>, Failure> {
    let Some(dictionary) = dictionary else { return Ok(v8::undefined(scope).into()); };
    let key = v8str(scope, name);
    dictionary.get(scope, key.into()).ok_or(Failure::Pending)
}

/// 按 WebIDL 序列协议展开任意可迭代对象；字符串等非对象值不可转换。
fn sequence<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Result<Vec<v8::Local<'s, v8::Value>>, Failure> {
    let items = webidl::convert::<webidl::Sequence<v8::Local<'s, v8::Value>>>(scope, value, webidl::Context::member("RTCConfiguration", "iceServers"))?;
    Ok(items.0)
}

/// 读取枚举成员；缺省取第一个值。
fn enumeration<'s>(scope: &mut v8::PinScope<'s, '_>, dictionary: Option<v8::Local<'s, v8::Object>>, name: &'static str, kind: &str, values: &[&'static str]) -> Result<&'static str, Failure> {
    let value = member(scope, dictionary, name)?;
    if value.is_undefined() { return Ok(values[0]); }
    let text = value.to_string(scope).ok_or(Failure::Pending)?.to_rust_string_lossy(scope);
    values.iter().copied().find(|item| *item == text).ok_or_else(|| member_failure(name, type_failure(format!("The provided value '{text}' is not a valid enum value of type {kind}."))))
}

/// 已转换但未校验的服务器项；先转换全部字典再校验 URL，与 Blink 的先后一致。
struct ServerInit { credential: Option<String>, urls: Option<Vec<String>>, username: Option<String> }

impl ServerInit {
    /// 按键名顺序读取成员；`urls` 与旧式 `url` 都接受。
    fn read<'s>(scope: &mut v8::PinScope<'s, '_>, server: v8::Local<'s, v8::Object>) -> Result<Self, Failure> {
        let credential = optional_text(scope, server, "credential")?;
        let legacy = optional_text(scope, server, "url")?;
        let value = member(scope, Some(server), "urls")?;
        let urls = if value.is_undefined() { legacy.map(|url| vec![url]) } else if value.is_object() {
            let mut urls = Vec::new();
            for item in sequence(scope, value)? { urls.push(item.to_string(scope).ok_or(Failure::Pending)?.to_rust_string_lossy(scope)); }
            Some(urls)
        } else { Some(vec![value.to_string(scope).ok_or(Failure::Pending)?.to_rust_string_lossy(scope)]) };
        Ok(Self { credential, urls, username: optional_text(scope, server, "username")? })
    }

    /// 校验 URL 与凭据，返回 `getConfiguration()` 中的形态。
    fn validate(self) -> Result<serde_json::Value, Failure> {
        let urls = self.urls.ok_or_else(|| type_failure("Malformed RTCIceServer"))?;
        let syntax = |message: String| Err(Failure::Named("SyntaxError", message));
        if urls.is_empty() { return syntax("ICE server parsing failed: Empty uri.".to_owned()); }
        for text in &urls {
            let Ok(url) = url::Url::parse(text) else { return syntax(format!("'{text}' is not a valid URL.")); };
            let turn = matches!(url.scheme(), "turn" | "turns") && matches!(url.query(), None | Some("transport=udp" | "transport=tcp"));
            if !turn && !(matches!(url.scheme(), "stun" | "stuns") && url.query().is_none()) { return syntax(format!("'{text}' is not a valid stun or turn URL.")); }
            if turn && (self.username.is_none() || self.credential.is_none()) { return Err(Failure::Named("InvalidAccessError", "Both username and credential are required when the URL scheme is \"turn\" or \"turns\".".to_owned())); }
            let host = text.split_once(':').map_or("", |(_, rest)| rest.split('?').next().unwrap_or_default());
            if host.is_empty() { return syntax("ICE server parsing failed: Invalid transport parameter in ICE URI".to_owned()); }
            if host.contains('/') { return syntax("ICE server parsing failed: Invalid hostname format".to_owned()); }
        }
        Ok(serde_json::json!({ "credential": self.credential.unwrap_or_default(), "urls": urls, "username": self.username.unwrap_or_default() }))
    }
}

fn optional_text<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, name: &'static str) -> Result<Option<String>, Failure> {
    let value = member(scope, Some(object), name)?;
    if value.is_undefined() { return Ok(None); }
    Ok(Some(value.to_string(scope).ok_or(Failure::Pending)?.to_rust_string_lossy(scope)))
}

#[cfg(test)]
mod tests {
    use super::{Failure, ServerInit};

    /// 每种 URL 问题对应的异常名与文字取自真 Chrome 154。
    #[test]
    fn server_errors_match_chrome() {
        let check = |url: &str, username: Option<&str>| match (ServerInit { credential: None, urls: Some(vec![url.to_owned()]), username: username.map(str::to_owned) }).validate() {
            Err(Failure::Named(name, message)) => format!("{name}: {message}"),
            Err(Failure::Pending) => "pending".to_owned(),
            Ok(value) => value.to_string(),
        };
        assert_eq!(check("bad", None), "SyntaxError: 'bad' is not a valid URL.");
        assert_eq!(check("http://a", None), "SyntaxError: 'http://a' is not a valid stun or turn URL.");
        assert_eq!(check("stun:a?x=1", None), "SyntaxError: 'stun:a?x=1' is not a valid stun or turn URL.");
        assert_eq!(check("stun://a", None), "SyntaxError: ICE server parsing failed: Invalid hostname format");
        assert!(check("turn:a", Some("u")).starts_with("InvalidAccessError: Both username and credential"));
        assert_eq!(check("stuns:a:5349", None), r#"{"credential":"","urls":["stuns:a:5349"],"username":""}"#);
    }
}
