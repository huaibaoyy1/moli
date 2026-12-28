//! `MediaKeys` 与 `MediaKeySession`：Clear Key 会话的状态、消息与密钥状态和 Chrome 一致。
//!
//! shortcut: 不解密媒体；其他密钥系统的会话不产生许可证请求，Clear Key 不解析 `cenc` 初始化数据; 页面要播放加密视频时接入 CDM。

use super::*;
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};

type Object<'s> = v8::Local<'s, v8::Object>;
type Any<'s> = v8::Local<'s, v8::Value>;

const CLEAR_KEY: &str = "MediaKeys::clearKey";
const PHASE: &str = "MediaKeySession::phase";
const CLOSED: &str = "MediaKeySession::closedResolver";
const STATUSES: &str = "MediaKeySession::keyStatuses";
const BUFFER_MESSAGE: &str = "The provided value is not of type '(ArrayBuffer or ArrayBufferView)'.";

/// `MediaKeySystemAccess.createMediaKeys()`。
pub(super) fn create<'s>(scope: &mut v8::PinScope<'s, '_>, access: Object<'s>) -> Option<Any<'s>> {
    let keys = new_interface_object(scope, "MediaKeys")?;
    let clear_key = bulk_value(scope, access, "MediaKeySystemAccess::keySystem").is_some_and(|name| name.to_rust_string_lossy(scope) == "org.w3.clearkey");
    let clear_key = v8::Boolean::new(scope, clear_key).into();
    set_bulk_value(scope, keys, CLEAR_KEY, clear_key);
    Some(keys.into())
}

/// `MediaKeys` 的方法；出错时异常已抛出并返回 `None`。
pub(super) fn call_keys<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<Any<'s>> {
    let this = args.this();
    let clear_key = bulk_value(scope, this, CLEAR_KEY).is_some_and(|value| value.is_true());
    match method {
        "createSession" => {
            let kind = if args.get(0).is_undefined() { "temporary".to_owned() } else { platform::enum_text(scope, args.get(0), "MediaKeySessionType", &["temporary", "persistent-license"])? };
            if kind != "temporary" { throw_dom_exception_value(scope, "Unsupported session type.", "NotSupportedError"); return None; }
            create_session(scope, clear_key).map(Into::into)
        }
        "setServerCertificate" => {
            if !require_arguments(scope, args, 1) { return None; }
            if bytes_of(scope, args.get(0))?.is_empty() { throw_type_error(scope, "The serverCertificate parameter is empty."); return None; }
            // Clear Key 不支持服务器证书。
            Some(v8::Boolean::new(scope, !clear_key).into())
        }
        "getStatusForPolicy" => {
            let version = match dictionary_object(scope, args.get(0), "MediaKeysPolicy")? { Some(policy) => read_member(scope, policy, "MediaKeysPolicy", "minHdcpVersion", Kind::Text)?, None => None };
            let version = version.map(|version| version.to_rust_string_lossy(scope)).unwrap_or_default();
            if !matches!(version.as_str(), "" | "1.0" | "1.1" | "1.2" | "1.3" | "1.4" | "2.0" | "2.1" | "2.2" | "2.3") { throw_type_error(scope, "Invalid HDCP version"); return None; }
            Some(v8str(scope, "usable").into())
        }
        _ => None,
    }
}

fn create_session<'s>(scope: &mut v8::PinScope<'s, '_>, clear_key: bool) -> Option<Object<'s>> {
    let session = new_instance(scope, "MediaKeySession")?;
    let statuses = crate::context_bootstrap::readonly_maplike::new_maplike(scope, "MediaKeyStatusMap", &[])?;
    let resolver = v8::PromiseResolver::new(scope)?;
    let (id, expiration, clear_key) = (v8::String::empty(scope).into(), v8::Number::new(scope, f64::NAN).into(), v8::Boolean::new(scope, clear_key).into());
    let promise = resolver.get_promise(scope).into();
    for (key, value) in [("MediaKeySession::sessionId", id), ("MediaKeySession::expiration", expiration), ("MediaKeySession::closed", promise), (STATUSES, statuses.into()), (CLOSED, resolver.into()), (CLEAR_KEY, clear_key)] {
        set_bulk_value(scope, session, key, value);
    }
    set_phase(scope, session, "new");
    Some(session)
}

fn set_phase<'s>(scope: &mut v8::PinScope<'s, '_>, session: Object<'s>, phase: &str) {
    let phase = text_value(scope, phase);
    set_bulk_value(scope, session, PHASE, phase);
}

/// 复制缓冲区参数；类型不符时抛 `TypeError`。
fn bytes_of<'s>(scope: &mut v8::PinScope<'s, '_>, value: Any<'s>) -> Option<Vec<u8>> {
    if signatures::buffer_length(value).is_none() { throw_type_error(scope, BUFFER_MESSAGE); return None; }
    crate::blob::buffer_source_bytes_from_value(scope, value)
}

/// `MediaKeySession` 的方法；全部返回 Promise，由声明层把结果与异常包装。
pub(super) fn call_session<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<Any<'s>> {
    let session = args.this();
    let phase = bulk_value(scope, session, PHASE)?.to_rust_string_lossy(scope);
    let undefined = v8::undefined(scope).into();
    let invalid_state = match (method, phase.as_str()) {
        ("close", "closed") => return Some(undefined),
        ("generateRequest" | "load" | "update" | "remove", "closed") => Some("The session is already closed."),
        ("generateRequest" | "load", "opening" | "open") => Some("The session is already initialized."),
        ("update" | "remove" | "close", "new" | "opening") => Some("The session is not callable."),
        _ => None,
    };
    let required = match method { "generateRequest" => 2, "load" | "update" => 1, _ => 0 };
    if !require_arguments(scope, args, required) { return None; }
    let text = if matches!(method, "generateRequest" | "load") { args.get(0).to_string(scope)?.to_rust_string_lossy(scope) } else { String::new() };
    let data = match method { "generateRequest" => bytes_of(scope, args.get(1))?, "update" => bytes_of(scope, args.get(0))?, _ => Vec::new() };
    if let Some(message) = invalid_state { throw_dom_exception_value(scope, message, "InvalidStateError"); return None; }
    let invalid = match method {
        "generateRequest" if text.is_empty() => Some("The initDataType parameter is empty."),
        "generateRequest" if data.is_empty() => Some("The initData parameter is empty."),
        "load" if text.is_empty() => Some("The sessionId parameter is empty."),
        "update" if data.is_empty() => Some("The response parameter is empty."),
        _ => None,
    };
    if let Some(message) = invalid { throw_type_error(scope, message); return None; }
    match method {
        "generateRequest" => generate_request(scope, session, &text, &data)?,
        "load" => { set_phase(scope, session, "opening"); throw_type_error(scope, "The session type is not persistent."); return None; }
        "update" => {
            let keys = match response_keys(&data) { Ok(keys) => keys, Err(message) => { throw_type_error(scope, message); return None; } };
            queue_statuses(scope, session, &keys, "usable");
        }
        "remove" => {
            let statuses = v8::Local::<v8::Object>::try_from(bulk_value(scope, session, STATUSES)?).ok()?;
            let keys = crate::context_bootstrap::readonly_maplike::buffer_keys(scope, statuses);
            if !keys.is_empty() { queue_statuses(scope, session, &keys, "released"); }
        }
        "close" => {
            set_phase(scope, session, "closed");
            let resolver = v8::Local::<v8::Object>::try_from(bulk_value(scope, session, CLOSED)?).ok()?;
            // SAFETY: 该私有槽只在创建会话时写入 PromiseResolver。
            let resolver = unsafe { v8::Local::<v8::PromiseResolver>::cast_unchecked(resolver) };
            let reason = v8str(scope, "closed-by-application").into();
            let _ = resolver.resolve(scope, reason);
            queue_statuses(scope, session, &[], "");
        }
        _ => return None,
    }
    Some(undefined)
}

/// 创建会话编号并排队发出许可证请求。
fn generate_request<'s>(scope: &mut v8::PinScope<'s, '_>, session: Object<'s>, kind: &str, data: &[u8]) -> Option<()> {
    if !matches!(kind, "cenc" | "keyids" | "webm") {
        throw_dom_exception_value(scope, &format!("The initialization data type '{kind}' is not supported."), "NotSupportedError");
        return None;
    }
    set_phase(scope, session, "opening");
    let clear_key = bulk_value(scope, session, CLEAR_KEY).is_some_and(|value| value.is_true());
    let request = if clear_key {
        match requested_keys(kind, data) { Ok(kids) => Some(serde_json::json!({ "kids": kids, "type": "temporary" }).to_string()), Err(message) => { throw_type_error(scope, &message); return None; } }
    } else { None };
    let id = crate::context_bootstrap::crypto::random_uuid().ok()?.replace('-', "")[..16].to_ascii_uppercase();
    let id = text_value(scope, &id);
    set_bulk_value(scope, session, "MediaKeySession::sessionId", id);
    set_phase(scope, session, "open");
    if let Some(request) = request {
        let store = v8::ArrayBuffer::new_backing_store_from_vec(request.into_bytes()).make_shared();
        let message = v8::ArrayBuffer::with_backing_store(scope, &store).into();
        queue(scope, session, message);
    }
    Some(())
}

/// 从初始化数据取出密钥编号（base64url 文本）。
fn requested_keys(kind: &str, data: &[u8]) -> Result<Vec<String>, String> {
    if kind == "webm" { return Ok(vec![URL_SAFE_NO_PAD.encode(data)]); }
    if kind == "cenc" { return Err("Initialization data for CENC is incorrect.".to_owned()); }
    let text = String::from_utf8_lossy(data);
    let parsed = serde_json::from_str::<serde_json::Value>(&text).map_err(|_| format!("Not valid JSON: {}", serde_json::Value::from(text.as_ref()).to_string().trim_matches('"')))?;
    let kids = parsed.get("kids").and_then(|kids| kids.as_array()).ok_or("Missing 'kids' parameter or not a list")?;
    kids.iter().enumerate().map(|(index, kid)| {
        let kid = kid.as_str().ok_or_else(|| format!("'kids'[{index}] is not string."))?;
        URL_SAFE_NO_PAD.decode(kid).map_err(|_| format!("'kids'[{index}] is not valid base64url encoded. Value: {kid}"))?;
        Ok(kid.to_owned())
    }).collect()
}

/// 解析 JWK 集合形式的许可证，返回按字节排序的密钥编号。
fn response_keys(data: &[u8]) -> Result<Vec<Vec<u8>>, &'static str> {
    const INVALID: &str = "Invalid response.";
    let parsed = serde_json::from_slice::<serde_json::Value>(data).map_err(|_| INVALID)?;
    let keys = parsed.get("keys").and_then(|keys| keys.as_array()).filter(|keys| !keys.is_empty()).ok_or(INVALID)?;
    let mut result = Vec::with_capacity(keys.len());
    for key in keys {
        let field = |name: &str| key.get(name).and_then(|value| value.as_str());
        if field("kty") != Some("oct") { return Err(INVALID); }
        let decode = |name: &str| field(name).and_then(|value| URL_SAFE_NO_PAD.decode(value).ok()).ok_or(INVALID);
        let (id, secret) = (decode("kid")?, decode("k")?);
        if secret.len() != 16 { return Err("Invalid key length."); }
        result.push(id);
    }
    result.sort();
    result.dedup();
    Ok(result)
}

/// 排队更新密钥状态；状态在派发 `keystatuseschange` 之前才生效。
fn queue_statuses<'s>(scope: &mut v8::PinScope<'s, '_>, session: Object<'s>, keys: &[Vec<u8>], status: &str) {
    let mut values = Vec::with_capacity(keys.len() + 1);
    values.push(text_value(scope, status));
    for key in keys {
        let store = v8::ArrayBuffer::new_backing_store_from_vec(key.clone()).make_shared();
        values.push(v8::ArrayBuffer::with_backing_store(scope, &store).into());
    }
    let payload = v8::Array::new_with_elements(scope, &values).into();
    queue(scope, session, payload);
}

fn queue<'s>(scope: &mut v8::PinScope<'s, '_>, session: Object<'s>, payload: Any<'s>) {
    let data = v8::Array::new_with_elements(scope, &[session.into(), payload]);
    if let Some(callback) = v8::Function::builder(run_task).data(data.into()).build(scope) { crate::context_bootstrap::window_members::scheduler::queue_task(scope, callback, 0); }
}

/// 派发一个会话事件：数据是缓冲区时为 `message`，是状态列表时为 `keystatuseschange`。
fn run_task<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    let Ok(data) = v8::Local::<v8::Array>::try_from(args.data()) else { return };
    let (Some(session), Some(payload)) = (data.get_index(scope, 0).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()), data.get_index(scope, 1)) else { return };
    let (event_type, event) = if payload.is_array_buffer() {
        let Some(event) = new_interface_object(scope, "MediaKeyMessageEvent") else { return };
        crate::context_bootstrap::events::initialize_event_object(scope, event, "message", false, false);
        crate::context_bootstrap::events::mark_event_trusted(scope, event);
        let kind = v8str(scope, "license-request").into();
        set_bulk_value(scope, event, "MediaKeyMessageEvent::messageType", kind);
        set_bulk_value(scope, event, "MediaKeyMessageEvent::message", payload);
        ("message", event)
    } else {
        apply_statuses(scope, session, payload);
        let Some(event) = simple_event(scope, "keystatuseschange", false) else { return };
        ("keystatuseschange", event)
    };
    crate::context_bootstrap::media_queries::dispatch_simple_event_target_event(scope, session, LISTENERS_SLOT, event_type, event);
}

fn apply_statuses<'s>(scope: &mut v8::PinScope<'s, '_>, session: Object<'s>, payload: Any<'s>) {
    let Ok(list) = v8::Local::<v8::Array>::try_from(payload) else { return };
    let status = list.get_index(scope, 0).map(|status| status.to_rust_string_lossy(scope)).unwrap_or_default();
    // 只读映射把字符串值当作 JSON 文本保存。
    let status = text_value(scope, &format!("\"{status}\""));
    let items = (1..list.length()).filter_map(|index| list.get_index(scope, index)).map(|key| (key, status)).collect::<Vec<_>>();
    if let Some(statuses) = bulk_value(scope, session, STATUSES).and_then(|statuses| v8::Local::<v8::Object>::try_from(statuses).ok()) {
        crate::context_bootstrap::readonly_maplike::replace_entries(scope, statuses, "MediaKeyStatusMap", &items);
    }
}
