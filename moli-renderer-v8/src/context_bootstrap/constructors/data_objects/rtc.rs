//! `RTCPeerConnection` 的静态方法与 `RTCCertificate`。
//!
//! shortcut: 证书只有指纹与有效期、没有真实密钥，因为连接本身不做 DTLS; 需要真实握手时改为生成真密钥。

use super::*;

/// Chrome 默认证书有效期为 30 天。
const CERTIFICATE_LIFETIME_MILLIS: f64 = 2_592_000_000.0;
/// 本 Realm 正在进行的诊断日志会话。
const DIAGNOSTIC_SESSION_SLOT: &str = "__moliRtcDiagnosticLogging";

/// 执行方法；抛错时返回 `None`。
pub(super) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    match (interface, method) {
        ("RTCPeerConnection", "generateCertificate") => generate_certificate(scope, args),
        ("RTCPeerConnection", _) => diagnostic_logging(scope, args, method),
        ("RTCCertificate", "getFingerprints") => {
            let value = bulk_value(scope, args.this(), "RTCCertificate::fingerprint")?;
            let fingerprint = v8::Object::new(scope);
            fingerprint.create_data_property(scope, v8str(scope, "algorithm").into(), v8str(scope, "sha-256").into());
            fingerprint.create_data_property(scope, v8str(scope, "value").into(), value);
            Some(v8::Array::new_with_elements(scope, &[fingerprint.into()]).into())
        }
        _ => Some(v8::undefined(scope).into()),
    }
}

fn generate_certificate<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<v8::Local<'s, v8::Value>> {
    if !require_arguments(scope, args, 1) { return None; }
    let algorithm = args.get(0);
    let options = v8::Local::<v8::Object>::try_from(algorithm).ok();
    let name = match options {
        Some(options) => match member(scope, options, "name")? { Some(name) => name.to_string(scope)?, None => { throw_type_error(scope, "Algorithm: name: Missing or not a string"); return None; } },
        None => algorithm.to_string(scope)?,
    };
    let name = name.to_rust_string_lossy(scope);
    let not_supported = |scope: &mut v8::PinScope<'s, '_>, reason: &str| throw_dom_exception_value(scope, &format!("Failed to execute 'generateCertificate' on 'RTCPeerConnection': {reason}"), "NotSupportedError");
    let canonical = ["RSASSA-PKCS1-v1_5", "ECDSA", "RSA-PSS", "RSA-OAEP", "ECDH", "HMAC", "AES-CBC", "AES-CTR", "AES-GCM", "AES-KW", "Ed25519", "X25519", "SHA-1", "SHA-256", "SHA-384", "SHA-512", "HKDF", "PBKDF2"].into_iter().find(|known| known.eq_ignore_ascii_case(&name));
    let Some(canonical) = canonical else { not_supported(scope, "Algorithm: Unrecognized name"); return None };
    if matches!(canonical, "SHA-1" | "SHA-256" | "SHA-384" | "SHA-512" | "HKDF" | "PBKDF2") { not_supported(scope, &format!("{canonical}: Unsupported operation: generateKey")); return None; }
    if !matches!(canonical, "RSASSA-PKCS1-v1_5" | "ECDSA") { not_supported(scope, "The 1st argument provided is an AlgorithmIdentifier with a supported algorithm name, but the parameters are not supported."); return None; }
    let requested = match options { Some(options) => member(scope, options, "expires")?, None => None };
    let lifetime = match requested { Some(value) => value.number_value(scope)?.clamp(0.0, 31_536_000_000.0), None => CERTIFICATE_LIFETIME_MILLIS };
    let certificate = new_interface_object(scope, "RTCCertificate")?;
    let now = moli_v8_platform::current_clock().map_or_else(moli_time::unix_epoch_millis, |clock| clock.now_epoch_millis());
    let expires = v8::Number::new(scope, (now + lifetime).floor()).into();
    set_bulk_value(scope, certificate, "RTCCertificate::expires", expires);
    // 两个随机 UUID 的 32 个字节写成 `AA:BB:…` 形式，与真实 SHA-256 指纹外形一致。
    let digits = format!("{}{}", crate::context_bootstrap::crypto::random_uuid().ok()?, crate::context_bootstrap::crypto::random_uuid().ok()?).replace('-', "").to_uppercase();
    let fingerprint = digits.as_bytes().chunks(2).map(|pair| String::from_utf8_lossy(pair).into_owned()).collect::<Vec<_>>().join(":");
    let fingerprint = text_value(scope, &fingerprint);
    set_bulk_value(scope, certificate, "RTCCertificate::fingerprint", fingerprint);
    Some(certificate.into())
}

/// 诊断日志会话的开始、停止与取消；同一 Realm 只能有一个会话，`start` 返回会话编号。
fn diagnostic_logging<'s>(scope: &mut v8::PinScope<'s, '_>, _args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let global = scope.get_current_context().global(scope);
    let active = get_private_value(scope, global, DIAGNOSTIC_SESSION_SLOT).is_some_and(|value| value.is_true());
    let starting = method == "startDiagnosticLogging";
    if active == starting {
        let reason = if starting { "A diagnostic logging session is already active." } else { "No active diagnostic logging session." };
        throw_dom_exception_value(scope, &format!("Failed to execute '{method}' on 'RTCPeerConnection': {reason}"), "InvalidStateError");
        return None;
    }
    let state = v8::Boolean::new(scope, starting).into();
    set_private_value(scope, global, DIAGNOSTIC_SESSION_SLOT, state);
    if starting { let session = crate::context_bootstrap::crypto::random_uuid().ok()?; return Some(text_value(scope, &session)); }
    Some(v8::undefined(scope).into())
}
