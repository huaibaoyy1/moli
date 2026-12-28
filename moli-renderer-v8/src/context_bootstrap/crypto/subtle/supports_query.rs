//! `SubtleCrypto.supports(operation, algorithm[, lengthOrAdditionalAlgorithm])`。
//!
//! 结果按桌面 Chrome 156 实测的操作 × 算法矩阵给出，只检查参数，不执行运算。

use super::*;

/// 静态方法入口；参数不足时抛 TypeError，算法不受支持或参数非法都返回 `false`。
pub(crate) fn crypto_subtle_supports_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if args.length() < 2 { moli_webapi_declare::__private::throw_missing_arguments(scope, 2, args.length()); return; }
    let Some(operation) = args.get(0).to_string(scope).map(|value| value.to_rust_string_lossy(scope)) else { return };
    let algorithm = args.get(1);
    if algorithm.is_symbol() { throw_type_error(scope, "Cannot convert a Symbol value to a string"); return; }
    // 读取算法字典时页面 getter 抛出的异常视为“不支持”。
    let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
    let scope = &mut try_catch.init();
    rv.set_bool(is_supported(scope, &operation, algorithm, args.get(2)).unwrap_or(false));
}

fn member<'s>(scope: &mut v8::PinScope<'s, '_>, algorithm: v8::Local<'s, v8::Value>, name: &'static str) -> Option<v8::Local<'s, v8::Value>> {
    v8::Local::<v8::Object>::try_from(algorithm).ok()?.get(scope, v8str(scope, name).into()).filter(|value| !value.is_undefined())
}

fn number<'s>(scope: &mut v8::PinScope<'s, '_>, algorithm: v8::Local<'s, v8::Value>, name: &'static str) -> Option<f64> {
    member(scope, algorithm, name)?.number_value(scope).filter(|value| value.is_finite()).map(f64::trunc)
}

fn buffer_length<'s>(scope: &mut v8::PinScope<'s, '_>, algorithm: v8::Local<'s, v8::Value>, name: &'static str) -> Option<usize> {
    member(scope, algorithm, name).and_then(buffer_source_value_byte_length)
}

fn is_digest(name: &str) -> bool { matches!(name, "sha-1" | "sha-256" | "sha-384" | "sha-512") }

fn has_hash<'s>(scope: &mut v8::PinScope<'s, '_>, algorithm: v8::Local<'s, v8::Value>) -> bool {
    member(scope, algorithm, "hash").and_then(|hash| crypto_algorithm_name(scope, hash).ok()).is_some_and(|hash| is_digest(&hash))
}

fn has_curve<'s>(scope: &mut v8::PinScope<'s, '_>, algorithm: v8::Local<'s, v8::Value>) -> bool {
    member(scope, algorithm, "namedCurve").and_then(|curve| curve.to_string(scope)).is_some_and(|curve| matches!(curve.to_rust_string_lossy(scope).as_str(), "P-256" | "P-384" | "P-521"))
}

fn has_aes_key_length<'s>(scope: &mut v8::PinScope<'s, '_>, algorithm: v8::Local<'s, v8::Value>) -> bool {
    number(scope, algorithm, "length").is_some_and(|length| length == 128.0 || length == 256.0)
}

/// 公钥指数只接受 3 与 65537。
fn has_common_exponent<'s>(scope: &mut v8::PinScope<'s, '_>, algorithm: v8::Local<'s, v8::Value>) -> bool {
    let Some(exponent) = member(scope, algorithm, "publicExponent").and_then(|value| v8::Local::<v8::Uint8Array>::try_from(value).ok()) else { return false };
    let mut bytes = vec![0; exponent.byte_length()];
    exponent.copy_contents(&mut bytes);
    let start = bytes.iter().position(|byte| *byte != 0).unwrap_or(bytes.len());
    matches!(&bytes[start..], [3] | [1, 0, 1])
}

/// 取不到算法名时返回 `None`。
fn is_supported<'s>(scope: &mut v8::PinScope<'s, '_>, operation: &str, algorithm: v8::Local<'s, v8::Value>, extra: v8::Local<'s, v8::Value>) -> Option<bool> {
    let name = crypto_algorithm_name(scope, algorithm).ok()?;
    let name = name.as_str();
    let signature = matches!(name, "ml-dsa-44" | "ml-dsa-65" | "ml-dsa-87");
    let encapsulation = matches!(name, "ml-kem-768" | "ml-kem-1024");
    let aes = matches!(name, "aes-cbc" | "aes-ctr" | "aes-gcm" | "aes-kw");
    let rsa = matches!(name, "rsassa-pkcs1-v1_5" | "rsa-pss" | "rsa-oaep");
    let elliptic = matches!(name, "ecdsa" | "ecdh");
    let fixed_curve = matches!(name, "ed25519" | "x25519");
    Some(match operation {
        "digest" => is_digest(name),
        "encrypt" | "decrypt" | "wrapKey" | "unwrapKey" => {
            let wrapping = operation.ends_with("Key");
            match name {
                "aes-cbc" => buffer_length(scope, algorithm, "iv") == Some(16),
                "aes-ctr" => buffer_length(scope, algorithm, "counter") == Some(16) && number(scope, algorithm, "length").is_some_and(|length| (1.0..=128.0).contains(&length)),
                "aes-gcm" => {
                    // 包装密钥时 Chrome 不检查标签长度。
                    buffer_length(scope, algorithm, "iv").is_some()
                        && (wrapping || member(scope, algorithm, "tagLength").is_none() || number(scope, algorithm, "tagLength").is_some_and(|length| [32.0, 64.0, 96.0, 104.0, 112.0, 120.0, 128.0].contains(&length)))
                }
                "chacha20-poly1305" => buffer_length(scope, algorithm, "iv") == Some(12),
                "rsa-oaep" => true,
                "aes-kw" => wrapping,
                _ => false,
            }
        }
        "sign" | "verify" => match name {
            "rsa-pss" => number(scope, algorithm, "saltLength").is_some(),
            "ecdsa" => has_hash(scope, algorithm),
            _ => signature || matches!(name, "hmac" | "rsassa-pkcs1-v1_5" | "ed25519"),
        },
        "generateKey" => match name {
            _ if aes => has_aes_key_length(scope, algorithm),
            "hmac" => has_hash(scope, algorithm) && (member(scope, algorithm, "length").is_none() || number(scope, algorithm, "length").is_some_and(|length| length > 0.0)),
            _ if rsa => {
                number(scope, algorithm, "modulusLength").is_some_and(|length| (256.0..=16384.0).contains(&length) && length % 8.0 == 0.0)
                    && has_hash(scope, algorithm)
                    && has_common_exponent(scope, algorithm)
            }
            _ if elliptic => has_curve(scope, algorithm),
            _ => fixed_curve || signature || encapsulation || name == "chacha20-poly1305",
        },
        "importKey" => match name {
            "hmac" => has_hash(scope, algorithm),
            _ if rsa => has_hash(scope, algorithm),
            _ if elliptic => has_curve(scope, algorithm),
            _ => aes || fixed_curve || signature || encapsulation || matches!(name, "chacha20-poly1305" | "hkdf" | "pbkdf2"),
        },
        "deriveBits" | "deriveKey" => {
            let parameters = match name {
                "hkdf" => has_hash(scope, algorithm) && buffer_length(scope, algorithm, "salt").is_some() && buffer_length(scope, algorithm, "info").is_some(),
                "pbkdf2" => has_hash(scope, algorithm) && buffer_length(scope, algorithm, "salt").is_some() && number(scope, algorithm, "iterations").is_some(),
                "ecdh" | "x25519" => member(scope, algorithm, "public").and_then(|key| v8::Local::<v8::Object>::try_from(key).ok()).is_some_and(|key| is_crypto_key_object(scope, key)),
                _ => false,
            };
            parameters && derived_length_is_valid(scope, operation, name, extra)
        }
        "encapsulateBits" | "encapsulateKey" | "decapsulateBits" | "decapsulateKey" => encapsulation,
        "getPublicKey" => rsa || elliptic || fixed_curve || signature || encapsulation,
        // Chrome 对 exportKey 一律返回 false。
        _ => false,
    })
}

/// 第三个参数：派生位数须是 8 的倍数；`deriveKey` 还可以给派生密钥的算法。
fn derived_length_is_valid<'s>(scope: &mut v8::PinScope<'s, '_>, operation: &str, name: &str, extra: v8::Local<'s, v8::Value>) -> bool {
    if extra.is_number() { return extra.number_value(scope).is_some_and(|length| length >= 0.0 && length % 8.0 == 0.0); }
    if operation == "deriveBits" { return extra.is_null_or_undefined() && matches!(name, "ecdh" | "x25519"); }
    if !extra.is_object() { return false; }
    match crypto_algorithm_name(scope, extra).as_deref().ok() {
        Some("aes-cbc" | "aes-ctr" | "aes-gcm" | "aes-kw") => has_aes_key_length(scope, extra),
        Some("hmac") => has_hash(scope, extra),
        Some("chacha20-poly1305") => true,
        _ => false,
    }
}
