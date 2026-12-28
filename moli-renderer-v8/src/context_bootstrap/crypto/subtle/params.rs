use super::*;
use crate::web_api_interfaces;

pub(crate) fn subtle_crypto_receiver_is_valid<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) -> bool {
    if web_api_interfaces::SubtleCrypto::is_instance(scope, args.this()) {
        true
    } else {
        set_rejected_webcrypto_promise(scope, rv, WebCryptoRejection::Type);
        false
    }
}

/// 按已规范化的名称查找密钥算法；`method` 为当前方法名，用于说明已登记但不支持的算法。
///
/// Chrome 156 没有启用 Ed448 与 X448，按未登记处理。
pub(crate) fn key_algorithm(name: &str, method: &'static str) -> Result<WebCryptoKeyAlgorithm, WebCryptoRejection> {
    match name.parse::<WebCryptoKeyAlgorithm>() {
        Ok(WebCryptoKeyAlgorithm::Ed448 | WebCryptoKeyAlgorithm::X448) => Err(WebCryptoRejection::UnknownName),
        Ok(algorithm) => Ok(algorithm),
        Err(_) => Err(match name.parse::<WebCryptoHashAlgorithm>() {
            Ok(hash) => WebCryptoRejection::unsupported(hash_display_name(hash), method),
            Err(_) => WebCryptoRejection::UnknownName,
        }),
    }
}

/// 按已规范化的名称查找摘要算法。
pub(crate) fn digest_algorithm(name: &str) -> Result<WebCryptoHashAlgorithm, WebCryptoRejection> {
    name.parse::<WebCryptoHashAlgorithm>().map_err(|_| match key_algorithm(name, "digest") {
        Ok(algorithm) => WebCryptoRejection::unsupported(webcrypto_algorithm_display_name(algorithm), "digest"),
        Err(rejection) => rejection,
    })
}

fn hash_display_name(hash: WebCryptoHashAlgorithm) -> &'static str {
    match hash {
        WebCryptoHashAlgorithm::Sha1 => "SHA-1",
        WebCryptoHashAlgorithm::Sha256 => "SHA-256",
        WebCryptoHashAlgorithm::Sha384 => "SHA-384",
        WebCryptoHashAlgorithm::Sha512 => "SHA-512",
    }
}

/// 抛出未知密钥格式的错误，正文带页面传入的原值。
pub(crate) fn throw_invalid_key_format(scope: &mut v8::PinScope<'_, '_>, format: &str) {
    webidl::throw_error(scope, &webidl::WebIdlError::custom(format!("Invalid keyFormat argument: {format}")));
}

/// 参数无误但运算无法进行时，密钥不匹配的说明优先于参数取值的说明。
pub(crate) fn symmetric_operation_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Object>,
    algorithm: WebCryptoKeyAlgorithm,
    usage: &str,
    rejection: WebCryptoRejection,
) -> WebCryptoRejection {
    if rejection.is_operation_error() && !crypto_key_can_run_symmetric_operation(scope, key, algorithm, usage) {
        key_mismatch_rejection(scope, key, algorithm)
    } else {
        rejection
    }
}

pub(crate) fn subtle_crypto_key_arg<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
) -> Result<v8::Local<'s, v8::Object>, ()> {
    subtle_crypto_key_value(scope, args.get(index))
}

pub(crate) fn subtle_crypto_key_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Result<v8::Local<'s, v8::Object>, ()> {
    let key = v8::Local::<v8::Object>::try_from(value).map_err(|_| ())?;
    if is_crypto_key_object(scope, key) {
        Ok(key)
    } else {
        Err(())
    }
}

pub(crate) fn crypto_key_can_run_symmetric_operation<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Object>,
    algorithm: WebCryptoKeyAlgorithm,
    usage: &str,
) -> bool {
    crypto_key_kind(scope, key).as_deref() == Some("secret")
        && crypto_key_algorithm_name(scope, key).as_deref()
            == Some(crypto_algorithm_name_for_match(algorithm))
        && crypto_key_has_usage(scope, key, usage)
}

pub(crate) fn snapshot_key_material_for_wrap_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Object>,
    format: &str,
) -> Result<ExportKeySnapshot, WebCryptoRejection> {
    let format = SubtleKeyFormat::parse(format).ok_or(WebCryptoRejection::Type)?;
    match crypto_key_algorithm_name(scope, key).as_deref() {
        Some("hkdf") => return Err(WebCryptoRejection::NotSupported.text("HKDF: Unsupported operation: exportKey")),
        Some("pbkdf2") => return Err(WebCryptoRejection::NotSupported.text("PBKDF2: Unsupported operation: exportKey")),
        _ => {}
    }
    if !crypto_key_extractable(scope, key).unwrap_or(false) {
        return Err(WebCryptoRejection::InvalidAccess.text("key is not extractable"));
    }
    let key_type = crypto_key_kind(scope, key).ok_or(WebCryptoRejection::Type)?;
    let Some(algorithm) = crypto_key_algorithm_name(scope, key)
        .and_then(|name| name.parse::<WebCryptoKeyAlgorithm>().ok())
    else {
        return Err(WebCryptoRejection::NotSupported);
    };
    if let Some(rejection) = key_export_format_error(format, algorithm, &key_type) {
        return Err(rejection);
    }
    export_key_snapshot_from_crypto_key(scope, key, format, algorithm, key_type)
}

pub(crate) fn key_export_format_error(
    format: SubtleKeyFormat,
    algorithm: WebCryptoKeyAlgorithm,
    key_type: &str,
) -> Option<WebCryptoRejection> {
    let supported = matches!(
        (format, algorithm, key_type),
        (
            SubtleKeyFormat::Raw | SubtleKeyFormat::RawSecret | SubtleKeyFormat::Jwk,
            WebCryptoKeyAlgorithm::AesCbc
                | WebCryptoKeyAlgorithm::AesCtr
                | WebCryptoKeyAlgorithm::AesGcm
                | WebCryptoKeyAlgorithm::AesKw
                | WebCryptoKeyAlgorithm::Hmac,
            "secret"
        ) | (
            SubtleKeyFormat::RawSecret | SubtleKeyFormat::Jwk,
            WebCryptoKeyAlgorithm::Chacha20Poly1305,
            "secret"
        ) | (
            SubtleKeyFormat::Raw
                | SubtleKeyFormat::RawPublic
                | SubtleKeyFormat::Spki
                | SubtleKeyFormat::Jwk,
            WebCryptoKeyAlgorithm::X25519
                | WebCryptoKeyAlgorithm::X448
                | WebCryptoKeyAlgorithm::Ed25519
                | WebCryptoKeyAlgorithm::Ed448
                | WebCryptoKeyAlgorithm::Ecdh
                | WebCryptoKeyAlgorithm::Ecdsa,
            "public"
        ) | (
            SubtleKeyFormat::Spki | SubtleKeyFormat::Jwk,
            WebCryptoKeyAlgorithm::RsaOaep
                | WebCryptoKeyAlgorithm::RsaPss
                | WebCryptoKeyAlgorithm::RsassaPkcs1V15,
            "public"
        ) | (
            SubtleKeyFormat::Pkcs8 | SubtleKeyFormat::Jwk,
            WebCryptoKeyAlgorithm::X25519
                | WebCryptoKeyAlgorithm::X448
                | WebCryptoKeyAlgorithm::Ed25519
                | WebCryptoKeyAlgorithm::Ed448
                | WebCryptoKeyAlgorithm::Ecdh
                | WebCryptoKeyAlgorithm::Ecdsa
                | WebCryptoKeyAlgorithm::RsaOaep
                | WebCryptoKeyAlgorithm::RsaPss
                | WebCryptoKeyAlgorithm::RsassaPkcs1V15,
            "private"
        )
    );
    if supported {
        return None;
    }
    Some(match (format, algorithm, key_type) {
        // Asymmetric keys implement these formats only for one side of the
        // pair. Chromium reports key-type mismatches as InvalidAccessError;
        // genuinely unsupported format/algorithm pairs remain NotSupportedError.
        (
            SubtleKeyFormat::Raw | SubtleKeyFormat::RawPublic,
            WebCryptoKeyAlgorithm::X25519
            | WebCryptoKeyAlgorithm::X448
            | WebCryptoKeyAlgorithm::Ed25519
            | WebCryptoKeyAlgorithm::Ed448
            | WebCryptoKeyAlgorithm::Ecdh
            | WebCryptoKeyAlgorithm::Ecdsa,
            "private",
        )
        | (
            SubtleKeyFormat::Spki,
            WebCryptoKeyAlgorithm::X25519
            | WebCryptoKeyAlgorithm::X448
            | WebCryptoKeyAlgorithm::Ed25519
            | WebCryptoKeyAlgorithm::Ed448
            | WebCryptoKeyAlgorithm::Ecdh
            | WebCryptoKeyAlgorithm::Ecdsa
            | WebCryptoKeyAlgorithm::RsaOaep
            | WebCryptoKeyAlgorithm::RsaPss
            | WebCryptoKeyAlgorithm::RsassaPkcs1V15,
            "private",
        )
        | (
            SubtleKeyFormat::Pkcs8,
            WebCryptoKeyAlgorithm::X25519
            | WebCryptoKeyAlgorithm::X448
            | WebCryptoKeyAlgorithm::Ed25519
            | WebCryptoKeyAlgorithm::Ed448
            | WebCryptoKeyAlgorithm::Ecdh
            | WebCryptoKeyAlgorithm::Ecdsa
            | WebCryptoKeyAlgorithm::RsaOaep
            | WebCryptoKeyAlgorithm::RsaPss
            | WebCryptoKeyAlgorithm::RsassaPkcs1V15,
            "public",
        ) => WebCryptoRejection::InvalidAccess.text("The key is not of the expected type"),
        _ => WebCryptoRejection::NotSupported.text("Unsupported export key format for algorithm"),
    })
}

pub(crate) struct NormalizedCipherAlgorithm {
    pub(crate) algorithm: WebCryptoKeyAlgorithm,
    pub(crate) params: NormalizedCipherOperationParams,
}

pub(crate) enum NormalizedCipherOperationParams {
    Cbc {
        iv: Vec<u8>,
    },
    Ctr {
        counter: Vec<u8>,
        length_bits: u8,
    },
    Gcm {
        iv: Vec<u8>,
        additional_data: Vec<u8>,
        tag_length_bits: usize,
    },
    Chacha20Poly1305 {
        iv: Vec<u8>,
        additional_data: Vec<u8>,
        tag_length_bits: usize,
    },
    Kw,
}

pub(crate) fn validate_symmetric_wrapping_algorithm_rejection(
    algorithm: WebCryptoKeyAlgorithm,
    method: &'static str,
) -> Result<WebCryptoKeyAlgorithm, WebCryptoRejection> {
    match algorithm {
        WebCryptoKeyAlgorithm::AesCbc
        | WebCryptoKeyAlgorithm::AesCtr
        | WebCryptoKeyAlgorithm::AesGcm
        | WebCryptoKeyAlgorithm::AesKw
        | WebCryptoKeyAlgorithm::Chacha20Poly1305 => Ok(algorithm),
        _ => Err(WebCryptoRejection::unsupported(webcrypto_algorithm_display_name(algorithm), method)),
    }
}

pub(crate) fn normalize_symmetric_wrapping_params_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_value: v8::Local<'s, v8::Value>,
    algorithm: WebCryptoKeyAlgorithm,
) -> Result<NormalizedCipherOperationParams, WebCryptoRejection> {
    match algorithm {
        WebCryptoKeyAlgorithm::AesCbc
        | WebCryptoKeyAlgorithm::AesCtr
        | WebCryptoKeyAlgorithm::AesGcm
        | WebCryptoKeyAlgorithm::Chacha20Poly1305 => {
            normalize_symmetric_operation_params_rejection(scope, algorithm_value, algorithm)
        }
        WebCryptoKeyAlgorithm::AesKw => Ok(NormalizedCipherOperationParams::Kw),
        _ => Err(WebCryptoRejection::NotSupported),
    }
}

pub(crate) fn normalize_symmetric_operation_params_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_value: v8::Local<'s, v8::Value>,
    algorithm: WebCryptoKeyAlgorithm,
) -> Result<NormalizedCipherOperationParams, WebCryptoRejection> {
    let Some(algorithm_object) = algorithm_parameters(scope, algorithm_value) else {
        return Err(WebCryptoRejection::Type);
    };
    match algorithm {
        WebCryptoKeyAlgorithm::AesCbc => {
            let iv = required_buffer_source_member_with_max_rejection(
                scope,
                algorithm_object,
                "AesCbcParams", "iv",
                MAX_AES_OPERATION_BYTES,
            )?;
            if iv.len() == 16 {
                Ok(NormalizedCipherOperationParams::Cbc { iv })
            } else {
                Err(WebCryptoRejection::Operation.text("The \"iv\" has an unexpected length -- must be 16 bytes"))
            }
        }
        WebCryptoKeyAlgorithm::AesCtr => {
            let counter = required_buffer_source_member_with_max_rejection(
                scope,
                algorithm_object,
                "AesCtrParams", "counter",
                MAX_AES_OPERATION_BYTES,
            )?;
            let length =
                required_numeric_member(scope, algorithm_object, "AesCtrParams", "length", u8::MAX.into())?;
            if counter.len() != 16 {
                return Err(WebCryptoRejection::Operation.text("The \"counter\" has an unexpected length -- must be 16 bytes"));
            }
            if (1..=128).contains(&length) {
                Ok(NormalizedCipherOperationParams::Ctr {
                    counter,
                    length_bits: length as u8,
                })
            } else {
                Err(WebCryptoRejection::Operation.text("The \"length\" member must be >= 1 and <= 128"))
            }
        }
        WebCryptoKeyAlgorithm::AesGcm => {
            let iv = required_buffer_source_member_with_max_rejection(
                scope,
                algorithm_object,
                "AeadParams", "iv",
                MAX_AES_OPERATION_BYTES,
            )?;
            let additional_data = optional_buffer_source_member_with_max_rejection(
                scope,
                algorithm_object,
                "AeadParams", "additionalData",
                MAX_AES_OPERATION_BYTES,
            )?
            .unwrap_or_default();
            let tag_length = optional_numeric_member(scope, algorithm_object, "AeadParams", "tagLength", u8::MAX.into())?
            .unwrap_or(128);
            if matches!(tag_length, 32 | 64 | 96 | 104 | 112 | 120 | 128) {
                Ok(NormalizedCipherOperationParams::Gcm {
                    iv,
                    additional_data,
                    tag_length_bits: tag_length as usize,
                })
            } else {
                Err(WebCryptoRejection::Operation.text("The tag length is invalid: Must be 32, 64, 96, 104, 112, 120, or 128 bits"))
            }
        }
        WebCryptoKeyAlgorithm::Chacha20Poly1305 => {
            let iv = required_buffer_source_member_with_max_rejection(
                scope,
                algorithm_object,
                "AeadParams", "iv",
                MAX_AES_OPERATION_BYTES,
            )?;
            let additional_data = optional_buffer_source_member_with_max_rejection(
                scope,
                algorithm_object,
                "AeadParams", "additionalData",
                MAX_AES_OPERATION_BYTES,
            )?
            .unwrap_or_default();
            let tag_length = optional_numeric_member(scope, algorithm_object, "AeadParams", "tagLength", u8::MAX.into())?
            .unwrap_or(128);
            // Chrome 对 ChaCha20-Poly1305 的 12 字节要求沿用了 “16 bytes” 的说明。
            if iv.len() != 12 {
                return Err(WebCryptoRejection::Operation.text("The \"iv\" has an unexpected length -- must be 16 bytes"));
            }
            if tag_length != 128 {
                return Err(WebCryptoRejection::Operation.text("The tag length is invalid: Must be 128 bits"));
            }
            Ok(NormalizedCipherOperationParams::Chacha20Poly1305 {
                iv,
                additional_data,
                tag_length_bits: tag_length as usize,
            })
        }
        _ => Err(WebCryptoRejection::NotSupported),
    }
}

pub(crate) fn run_symmetric_cipher_operation(
    operation: &str,
    params: &NormalizedCipherOperationParams,
    key: &[u8],
    data: &[u8],
) -> Result<Vec<u8>, WebCryptoError> {
    match (operation, params) {
        ("encrypt", NormalizedCipherOperationParams::Cbc { iv }) => aes_cbc_encrypt(key, iv, data),
        ("decrypt", NormalizedCipherOperationParams::Cbc { iv }) => aes_cbc_decrypt(key, iv, data),
        (
            "encrypt" | "decrypt",
            NormalizedCipherOperationParams::Ctr {
                counter,
                length_bits,
            },
        ) => aes_ctr_crypt(key, counter, *length_bits, data),
        (
            "encrypt",
            NormalizedCipherOperationParams::Gcm {
                iv,
                additional_data,
                tag_length_bits,
            },
        ) => aes_gcm_encrypt(key, iv, additional_data, *tag_length_bits, data),
        (
            "decrypt",
            NormalizedCipherOperationParams::Gcm {
                iv,
                additional_data,
                tag_length_bits,
            },
        ) => aes_gcm_decrypt(key, iv, additional_data, *tag_length_bits, data),
        (
            "encrypt",
            NormalizedCipherOperationParams::Chacha20Poly1305 {
                iv,
                additional_data,
                tag_length_bits,
            },
        ) => chacha20_poly1305_encrypt(key, iv, additional_data, *tag_length_bits, data),
        (
            "decrypt",
            NormalizedCipherOperationParams::Chacha20Poly1305 {
                iv,
                additional_data,
                tag_length_bits,
            },
        ) => chacha20_poly1305_decrypt(key, iv, additional_data, *tag_length_bits, data),
        ("wrapKey", NormalizedCipherOperationParams::Kw) => aes_kw_wrap(key, data),
        ("unwrapKey", NormalizedCipherOperationParams::Kw) => aes_kw_unwrap(key, data),
        ("wrapKey", params) => run_symmetric_cipher_operation("encrypt", params, key, data),
        ("unwrapKey", params) => run_symmetric_cipher_operation("decrypt", params, key, data),
        _ => Err(WebCryptoError::Operation),
    }
}

pub(crate) fn crypto_key_hmac_hash_algorithm<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Object>,
) -> Option<WebCryptoHashAlgorithm> {
    let algorithm = crypto_key_algorithm_object(scope, key)?;
    let hash = algorithm
        .get(scope, v8str(scope, "hash").into())
        .and_then(|value| crypto_algorithm_name(scope, value).ok())?;
    hash.parse::<WebCryptoHashAlgorithm>().ok()
}

pub(crate) fn crypto_key_rsa_hash_algorithm<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Object>,
) -> Option<WebCryptoHashAlgorithm> {
    let algorithm = crypto_key_algorithm_object(scope, key)?;
    let hash = algorithm
        .get(scope, v8str(scope, "hash").into())
        .and_then(|value| crypto_algorithm_name(scope, value).ok())?;
    hash.parse::<WebCryptoHashAlgorithm>().ok()
}

pub(crate) fn crypto_key_ec_named_curve<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Object>,
) -> Option<WebCryptoEcNamedCurve> {
    let algorithm = crypto_key_algorithm_object(scope, key)?;
    let named_curve = algorithm
        .get(scope, v8str(scope, "namedCurve").into())
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))?;
    parse_ec_named_curve(&named_curve)
}

pub(crate) fn rsa_key_gen_params<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_object: v8::Local<'s, v8::Object>,
) -> Result<(usize, Vec<u8>, WebCryptoHashAlgorithm), WebCryptoRejection> {
    const OWNER: &str = "RsaHashedKeyGenParams";
    let modulus_length_bits = required_numeric_member(scope, algorithm_object, OWNER, "modulusLength", u32::MAX)? as usize;
    let public_exponent = algorithm_object.get(scope, v8str(scope, "publicExponent").into()).ok_or(WebCryptoRejection::Thrown)?;
    let missing = WebCryptoRejection::Type.member(OWNER, "publicExponent", "Missing or not a Uint8Array");
    if !public_exponent.is_uint8_array() {
        return Err(missing);
    }
    let public_exponent = subtle_buffer_source_value_after_preflight(
        scope,
        public_exponent,
        webidl::Context::member(OWNER, "publicExponent"),
        buffer_source_value_can_be_detached_to_empty(public_exponent),
    )
    .map_err(|_| missing)?;
    let hash = required_hash_algorithm(scope, algorithm_object, OWNER)?;
    if !(MIN_RSA_MODULUS_LENGTH_BITS..=MAX_RSA_MODULUS_LENGTH_BITS).contains(&modulus_length_bits) {
        return Err(WebCryptoRejection::Operation.text("The modulus length must be a multiple of 8 bits and >= 256 and <= 8192"));
    }
    if public_exponent.is_empty() || public_exponent.len() > MAX_RSA_PUBLIC_EXPONENT_BYTES {
        return Err(WebCryptoRejection::Operation.text("The \"publicExponent\" must be either 3 or 65537"));
    }
    let public_exponent_without_leading_zeroes: Vec<_> = public_exponent
        .iter()
        .copied()
        .skip_while(|byte| *byte == 0)
        .collect();
    if !matches!(
        public_exponent_without_leading_zeroes.as_slice(),
        [3] | [1, 0, 1]
    ) {
        return Err(WebCryptoRejection::Operation.text("The \"publicExponent\" must be either 3 or 65537"));
    }
    Ok((modulus_length_bits, public_exponent, hash))
}

pub(crate) fn rsa_import_hash_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_value: v8::Local<'s, v8::Value>,
) -> Result<WebCryptoHashAlgorithm, WebCryptoRejection> {
    let Some(algorithm_object) = algorithm_parameters(scope, algorithm_value) else {
        return Err(WebCryptoRejection::Type);
    };
    required_hash_algorithm(scope, algorithm_object, "RsaHashedImportParams")
}

pub(crate) fn rsa_pss_salt_length_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_value: v8::Local<'s, v8::Value>,
) -> Result<usize, WebCryptoRejection> {
    let Some(algorithm_object) = algorithm_parameters(scope, algorithm_value) else {
        return Err(WebCryptoRejection::Type);
    };
    required_numeric_member(scope, algorithm_object, "RsaPssParams", "saltLength", u32::MAX).map(|length| length as usize)
}

pub(crate) fn rsa_oaep_operation_label_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_value: v8::Local<'s, v8::Value>,
) -> Result<Vec<u8>, WebCryptoRejection> {
    let Some(algorithm_object) = algorithm_parameters(scope, algorithm_value) else {
        return Err(WebCryptoRejection::Type);
    };
    optional_buffer_source_member_with_max_rejection(
        scope,
        algorithm_object,
        "RsaOaepParams", "label",
        MAX_RSA_OAEP_LABEL_BYTES,
    )
    .map(|label| label.unwrap_or_default())
}

pub(crate) fn ecdsa_operation_hash_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_value: v8::Local<'s, v8::Value>,
) -> Result<WebCryptoHashAlgorithm, WebCryptoRejection> {
    let Some(algorithm_object) = algorithm_parameters(scope, algorithm_value) else {
        return Err(WebCryptoRejection::Type);
    };
    required_hash_algorithm(scope, algorithm_object, "EcdsaParams")
}

/// 读取必填的 `namedCurve`；`owner` 为参数字典名。
pub(crate) fn ec_named_curve_param<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_object: v8::Local<'s, v8::Object>,
    owner: &'static str,
) -> Result<WebCryptoEcNamedCurve, WebCryptoRejection> {
    let curve = algorithm_object.get(scope, v8str(scope, "namedCurve").into()).ok_or(WebCryptoRejection::Thrown)?;
    if curve.is_undefined() {
        return Err(WebCryptoRejection::Type.member(owner, "namedCurve", "Missing or not a string"));
    }
    let curve = curve.to_string(scope).ok_or(WebCryptoRejection::Thrown)?.to_rust_string_lossy(scope);
    parse_ec_named_curve(&curve).ok_or(WebCryptoRejection::NotSupported.argument(if owner == "EcKeyGenParams" {
        "EcKeyGenParams: Unrecognized namedCurve"
    } else {
        "EcKeyImportParams: Unrecognized namedCurve"
    }))
}

pub(crate) fn parse_ec_named_curve(value: &str) -> Option<WebCryptoEcNamedCurve> {
    match value {
        "P-256" => Some(WebCryptoEcNamedCurve::P256),
        "P-384" => Some(WebCryptoEcNamedCurve::P384),
        "P-521" => Some(WebCryptoEcNamedCurve::P521),
        _ => None,
    }
}

pub(crate) fn okp_curve_for_algorithm(
    algorithm: WebCryptoKeyAlgorithm,
) -> Option<WebCryptoOkpCurve> {
    match algorithm {
        WebCryptoKeyAlgorithm::Ed25519 => Some(WebCryptoOkpCurve::Ed25519),
        WebCryptoKeyAlgorithm::Ed448 => Some(WebCryptoOkpCurve::Ed448),
        WebCryptoKeyAlgorithm::X448 => Some(WebCryptoOkpCurve::X448),
        _ => None,
    }
}

pub(crate) fn required_okp_curve_for_algorithm_rejection(
    algorithm: WebCryptoKeyAlgorithm,
) -> Result<WebCryptoOkpCurve, WebCryptoRejection> {
    okp_curve_for_algorithm(algorithm).ok_or(WebCryptoRejection::NotSupported)
}

pub(crate) fn signing_rsa_key_material<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Object>,
    algorithm: WebCryptoKeyAlgorithm,
) -> Result<(Vec<u8>, WebCryptoHashAlgorithm), WebCryptoRejection> {
    if crypto_key_kind(scope, key).as_deref() != Some("private")
        || crypto_key_algorithm_name(scope, key).as_deref()
            != Some(crypto_algorithm_name_for_match(algorithm))
        || !crypto_key_has_usage(scope, key, "sign")
    {
        return Err(key_mismatch_rejection(scope, key, algorithm));
    }
    let hash = crypto_key_rsa_hash_algorithm(scope, key).ok_or(WebCryptoRejection::Type)?;
    let bytes = crypto_key_bytes(scope, key).ok_or(WebCryptoRejection::Type)?;
    Ok((bytes, hash))
}

pub(crate) fn verifying_rsa_key_material<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Object>,
    algorithm: WebCryptoKeyAlgorithm,
) -> Result<(Vec<u8>, WebCryptoHashAlgorithm), WebCryptoRejection> {
    if crypto_key_kind(scope, key).as_deref() != Some("public")
        || crypto_key_algorithm_name(scope, key).as_deref()
            != Some(crypto_algorithm_name_for_match(algorithm))
        || !crypto_key_has_usage(scope, key, "verify")
    {
        return Err(key_mismatch_rejection(scope, key, algorithm));
    }
    let hash = crypto_key_rsa_hash_algorithm(scope, key).ok_or(WebCryptoRejection::Type)?;
    let bytes = crypto_key_bytes(scope, key).ok_or(WebCryptoRejection::Type)?;
    Ok((bytes, hash))
}

pub(crate) fn rsa_oaep_key_material_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Object>,
    usage: &str,
) -> Result<(Vec<u8>, WebCryptoHashAlgorithm), WebCryptoRejection> {
    let expected_type = match usage {
        "encrypt" | "wrapKey" => "public",
        "decrypt" | "unwrapKey" => "private",
        _ => return Err(WebCryptoRejection::InvalidAccess),
    };
    if crypto_key_kind(scope, key).as_deref() != Some(expected_type)
        || crypto_key_algorithm_name(scope, key).as_deref() != Some("rsa-oaep")
        || !crypto_key_has_usage(scope, key, usage)
    {
        return Err(key_mismatch_rejection(scope, key, WebCryptoKeyAlgorithm::RsaOaep));
    }
    let hash = crypto_key_rsa_hash_algorithm(scope, key).ok_or(WebCryptoRejection::Type)?;
    let bytes = crypto_key_bytes(scope, key).ok_or(WebCryptoRejection::Type)?;
    Ok((bytes, hash))
}

pub(crate) fn signing_ec_key_material<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Object>,
) -> Result<(Vec<u8>, WebCryptoEcNamedCurve), WebCryptoRejection> {
    if crypto_key_kind(scope, key).as_deref() != Some("private")
        || crypto_key_algorithm_name(scope, key).as_deref() != Some("ecdsa")
        || !crypto_key_has_usage(scope, key, "sign")
    {
        return Err(key_mismatch_rejection(scope, key, WebCryptoKeyAlgorithm::Ecdsa));
    }
    let curve = crypto_key_ec_named_curve(scope, key).ok_or(WebCryptoRejection::Type)?;
    let bytes = crypto_key_bytes(scope, key).ok_or(WebCryptoRejection::Type)?;
    Ok((bytes, curve))
}

pub(crate) fn verifying_ec_key_material<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Object>,
) -> Result<(Vec<u8>, WebCryptoEcNamedCurve), WebCryptoRejection> {
    if crypto_key_kind(scope, key).as_deref() != Some("public")
        || crypto_key_algorithm_name(scope, key).as_deref() != Some("ecdsa")
        || !crypto_key_has_usage(scope, key, "verify")
    {
        return Err(key_mismatch_rejection(scope, key, WebCryptoKeyAlgorithm::Ecdsa));
    }
    let curve = crypto_key_ec_named_curve(scope, key).ok_or(WebCryptoRejection::Type)?;
    let bytes = crypto_key_bytes(scope, key).ok_or(WebCryptoRejection::Type)?;
    Ok((bytes, curve))
}

pub(crate) fn signing_okp_key_material<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Object>,
    algorithm: WebCryptoKeyAlgorithm,
) -> Result<Vec<u8>, WebCryptoRejection> {
    if crypto_key_kind(scope, key).as_deref() != Some("private")
        || crypto_key_algorithm_name(scope, key).as_deref()
            != Some(crypto_algorithm_name_for_match(algorithm))
        || !crypto_key_has_usage(scope, key, "sign")
    {
        return Err(key_mismatch_rejection(scope, key, algorithm));
    }
    crypto_key_bytes(scope, key).ok_or(WebCryptoRejection::Type)
}

pub(crate) fn verifying_okp_key_material<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Object>,
    algorithm: WebCryptoKeyAlgorithm,
) -> Result<Vec<u8>, WebCryptoRejection> {
    if crypto_key_kind(scope, key).as_deref() != Some("public")
        || crypto_key_algorithm_name(scope, key).as_deref()
            != Some(crypto_algorithm_name_for_match(algorithm))
        || !crypto_key_has_usage(scope, key, "verify")
    {
        return Err(key_mismatch_rejection(scope, key, algorithm));
    }
    crypto_key_bytes(scope, key).ok_or(WebCryptoRejection::Type)
}

pub(crate) fn crypto_key_algorithm_name<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Object>,
) -> Option<String> {
    let algorithm = crypto_key_algorithm_object(scope, key)?;
    crypto_algorithm_name(scope, algorithm.into()).ok()
}

pub(crate) fn key_usages_are_valid(
    algorithm: WebCryptoKeyAlgorithm,
    key_type: &str,
    usages: &[String],
) -> bool {
    if key_type == "public" {
        // Public asymmetric keys are allowed to carry no usages. This is common
        // for ECDH/X* public keys, but RSA/ECDSA/EdDSA public imports also use
        // the same WebCrypto key-creation rule.
        return !key_usages_contain_invalid(algorithm, key_type, usages);
    }
    !usages.is_empty() && !key_usages_contain_invalid(algorithm, key_type, usages)
}

pub(crate) fn key_usages_contain_invalid(
    algorithm: WebCryptoKeyAlgorithm,
    key_type: &str,
    usages: &[String],
) -> bool {
    usages
        .iter()
        .any(|usage| !key_usage_is_valid(algorithm, key_type, usage))
}

pub(crate) fn key_pair_usages_contain_invalid(
    algorithm: WebCryptoKeyAlgorithm,
    usages: &[String],
) -> bool {
    usages.iter().any(|usage| {
        !key_usage_is_valid(algorithm, "private", usage)
            && !key_usage_is_valid(algorithm, "public", usage)
    })
}

pub(crate) fn key_pair_usages_for_key_type(
    algorithm: WebCryptoKeyAlgorithm,
    key_type: &str,
    usages: &[String],
) -> Vec<String> {
    usages
        .iter()
        .filter(|usage| key_usage_is_valid(algorithm, key_type, usage))
        .cloned()
        .collect()
}

pub(crate) fn key_usages_contain_unrecognized(usages: &[String]) -> bool {
    usages.iter().any(|usage| !key_usage_is_recognized(usage))
}

pub(crate) fn key_usage_is_recognized(usage: &str) -> bool {
    matches!(
        usage,
        "encrypt"
            | "decrypt"
            | "sign"
            | "verify"
            | "deriveKey"
            | "deriveBits"
            | "wrapKey"
            | "unwrapKey"
            | "encapsulateKey"
            | "encapsulateBits"
            | "decapsulateKey"
            | "decapsulateBits"
    )
}

pub(crate) fn key_usage_is_valid(
    algorithm: WebCryptoKeyAlgorithm,
    key_type: &str,
    usage: &str,
) -> bool {
    matches!(
        (algorithm, key_type, usage),
        (
            WebCryptoKeyAlgorithm::AesCbc
                | WebCryptoKeyAlgorithm::AesCtr
                | WebCryptoKeyAlgorithm::AesGcm
                | WebCryptoKeyAlgorithm::Chacha20Poly1305,
            "secret",
            "encrypt" | "decrypt" | "wrapKey" | "unwrapKey"
        ) | (
            WebCryptoKeyAlgorithm::AesKw,
            "secret",
            "wrapKey" | "unwrapKey"
        ) | (
            WebCryptoKeyAlgorithm::Hkdf | WebCryptoKeyAlgorithm::Pbkdf2,
            "secret",
            "deriveBits" | "deriveKey"
        ) | (WebCryptoKeyAlgorithm::Hmac, "secret", "sign" | "verify")
            | (
                WebCryptoKeyAlgorithm::RsaOaep,
                "public",
                "encrypt" | "wrapKey"
            )
            | (
                WebCryptoKeyAlgorithm::RsaOaep,
                "private",
                "decrypt" | "unwrapKey"
            )
            | (
                WebCryptoKeyAlgorithm::RsaPss | WebCryptoKeyAlgorithm::RsassaPkcs1V15,
                "private",
                "sign"
            )
            | (
                WebCryptoKeyAlgorithm::RsaPss | WebCryptoKeyAlgorithm::RsassaPkcs1V15,
                "public",
                "verify"
            )
            | (WebCryptoKeyAlgorithm::Ecdsa, "private", "sign")
            | (WebCryptoKeyAlgorithm::Ecdsa, "public", "verify")
            | (
                WebCryptoKeyAlgorithm::Ecdh,
                "private",
                "deriveBits" | "deriveKey"
            )
            | (
                WebCryptoKeyAlgorithm::Ed25519 | WebCryptoKeyAlgorithm::Ed448,
                "private",
                "sign"
            )
            | (
                WebCryptoKeyAlgorithm::Ed25519 | WebCryptoKeyAlgorithm::Ed448,
                "public",
                "verify"
            )
            | (
                WebCryptoKeyAlgorithm::X25519,
                "private",
                "deriveBits" | "deriveKey"
            )
            | (
                WebCryptoKeyAlgorithm::X448,
                "private",
                "deriveBits" | "deriveKey"
            )
    )
}

pub(crate) fn webcrypto_algorithm_display_name(algorithm: WebCryptoKeyAlgorithm) -> &'static str {
    match algorithm {
        WebCryptoKeyAlgorithm::AesCbc => "AES-CBC",
        WebCryptoKeyAlgorithm::AesCtr => "AES-CTR",
        WebCryptoKeyAlgorithm::AesGcm => "AES-GCM",
        WebCryptoKeyAlgorithm::AesKw => "AES-KW",
        WebCryptoKeyAlgorithm::Chacha20Poly1305 => "ChaCha20-Poly1305",
        WebCryptoKeyAlgorithm::Hkdf => "HKDF",
        WebCryptoKeyAlgorithm::Hmac => "HMAC",
        WebCryptoKeyAlgorithm::Pbkdf2 => "PBKDF2",
        WebCryptoKeyAlgorithm::RsaOaep => "RSA-OAEP",
        WebCryptoKeyAlgorithm::RsaPss => "RSA-PSS",
        WebCryptoKeyAlgorithm::RsassaPkcs1V15 => "RSASSA-PKCS1-v1_5",
        WebCryptoKeyAlgorithm::Ecdh => "ECDH",
        WebCryptoKeyAlgorithm::Ecdsa => "ECDSA",
        WebCryptoKeyAlgorithm::Ed25519 => "Ed25519",
        WebCryptoKeyAlgorithm::Ed448 => "Ed448",
        WebCryptoKeyAlgorithm::X25519 => "X25519",
        WebCryptoKeyAlgorithm::X448 => "X448",
    }
}

pub(crate) fn subtle_buffer_source_arg_with_max_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
    prefix: &'static str,
    max_bytes: usize,
    detached_empty_if_preflighted: bool,
) -> Result<Vec<u8>, WebCryptoRejection> {
    subtle_buffer_source_value_with_max_rejection(
        scope,
        args.get(index),
        webidl::Context::argument(prefix, (index + 1) as usize),
        max_bytes,
        detached_empty_if_preflighted,
    )
}

pub(crate) fn subtle_buffer_source_value_after_preflight<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    context: webidl::Context,
    detached_empty_if_preflighted: bool,
) -> Result<Vec<u8>, webidl::WebIdlError> {
    if !detached_empty_if_preflighted && let Some(message) = webidl::fixed_buffer_error(value, "ArrayBufferView") {
        return Err(webidl::WebIdlError::custom(message));
    }
    match webidl::convert::<webidl::BufferSource>(scope, value, context) {
        Ok(value) => Ok(value.into_bytes()),
        Err(_) if detached_empty_if_preflighted || buffer_source_value_is_detached_view(value) => {
            Ok(Vec::new())
        }
        Err(error) => Err(error),
    }
}

pub(crate) fn subtle_buffer_source_value_with_max_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    context: webidl::Context,
    max_bytes: usize,
    detached_empty_if_preflighted: bool,
) -> Result<Vec<u8>, WebCryptoRejection> {
    if !detached_empty_if_preflighted && let Some(message) = webidl::fixed_buffer_error(value, "ArrayBufferView") {
        return Err(WebCryptoRejection::fixed_buffer(&message));
    }
    let byte_length = match buffer_source_value_byte_length(value) {
        Some(byte_length) => byte_length,
        None if detached_empty_if_preflighted => 0,
        None => return Err(WebCryptoRejection::BufferArgument),
    };
    if byte_length > max_bytes {
        return Err(WebCryptoRejection::Operation);
    }
    match webidl::convert::<webidl::BufferSource>(scope, value, context) {
        Ok(value) => Ok(value.into_bytes()),
        Err(_) if detached_empty_if_preflighted || buffer_source_value_is_detached_view(value) => {
            Ok(Vec::new())
        }
        Err(_) => Err(WebCryptoRejection::BufferArgument),
    }
}

pub(crate) fn buffer_source_value_is_acceptable(value: v8::Local<'_, v8::Value>) -> bool {
    buffer_source_value_can_be_detached_to_empty(value)
}

pub(crate) fn buffer_source_value_can_be_detached_to_empty(
    value: v8::Local<'_, v8::Value>,
) -> bool {
    !buffer_source_value_is_shared(value)
        && (v8::Local::<v8::ArrayBufferView>::try_from(value).is_ok()
            || v8::Local::<v8::ArrayBuffer>::try_from(value).is_ok()
            || buffer_source_value_has_array_buffer_view_tag(value))
}

pub(crate) fn buffer_source_value_byte_length(value: v8::Local<'_, v8::Value>) -> Option<usize> {
    if let Ok(view) = v8::Local::<v8::ArrayBufferView>::try_from(value) {
        return Some(view.byte_length());
    }
    if buffer_source_value_has_array_buffer_view_tag(value) {
        return Some(0);
    }
    v8::Local::<v8::ArrayBuffer>::try_from(value)
        .ok()
        .map(|buffer| buffer.byte_length())
}

pub(crate) fn buffer_source_value_is_detached_view(value: v8::Local<'_, v8::Value>) -> bool {
    buffer_source_value_has_array_buffer_view_tag(value)
        && v8::Local::<v8::ArrayBufferView>::try_from(value).is_err()
}

pub(crate) fn buffer_source_value_has_array_buffer_view_tag(
    value: v8::Local<'_, v8::Value>,
) -> bool {
    value.is_int8_array()
        || value.is_uint8_array()
        || value.is_uint8_clamped_array()
        || value.is_int16_array()
        || value.is_uint16_array()
        || value.is_int32_array()
        || value.is_uint32_array()
        || value.is_big_int64_array()
        || value.is_big_uint64_array()
        || value.is_float32_array()
        || value.is_float64_array()
        || value.is_data_view()
}

pub(crate) fn buffer_source_value_is_shared(value: v8::Local<'_, v8::Value>) -> bool {
    if value.is_shared_array_buffer() {
        return true;
    }
    v8::Local::<v8::ArrayBufferView>::try_from(value)
        .ok()
        .and_then(|view| view.get_backing_store())
        .is_some_and(|backing_store| backing_store.is_shared())
}

pub(crate) fn subtle_required_arg<'s, T>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
    prefix: &'static str,
) -> Result<T, webidl::WebIdlError>
where
    T: webidl::WebIdlConverter<'s>,
{
    let context = webidl::Context::argument(prefix, (index + 1) as usize);
    if args.length() <= index {
        return Err(webidl::WebIdlError::missing_required(context));
    }
    webidl::argument::<T>(scope, args, index, context)
}

pub(crate) fn subtle_key_usages_arg<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
    prefix: &'static str,
) -> Result<Vec<String>, webidl::WebIdlError> {
    let usages =
        subtle_required_arg::<webidl::Sequence<webidl::DomString>>(scope, args, index, prefix)?;
    let usages: Vec<_> = usages.0.into_iter().map(|value| value.0).collect();
    if key_usages_contain_unrecognized(&usages) {
        return Err(webidl::WebIdlError::custom_message("Invalid keyUsages argument"));
    }
    Ok(usages)
}

/// 读取必填的 `hash` 成员；`owner` 为报错中显示的参数字典名。
pub(crate) fn required_hash_algorithm<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_object: v8::Local<'s, v8::Object>,
    owner: &'static str,
) -> Result<WebCryptoHashAlgorithm, WebCryptoRejection> {
    let hash = algorithm_object.get(scope, v8str(scope, "hash").into()).ok_or(WebCryptoRejection::Thrown)?;
    if hash.is_undefined() {
        return Err(WebCryptoRejection::Type.member(owner, "hash", "Missing or not an AlgorithmIdentifier"));
    }
    // 字符串形式会再读一次成员，与 Chrome 的读取次数一致。
    let hash = if hash.is_object() { hash } else {
        algorithm_object.get(scope, v8str(scope, "hash").into()).ok_or(WebCryptoRejection::Thrown)?
    };
    let name = crypto_algorithm_name(scope, hash).map_err(|rejection| {
        if rejection == WebCryptoRejection::MissingName {
            rejection.member(owner, "hash", "Algorithm: name: Missing or not a string")
        } else {
            rejection
        }
    })?;
    name.parse::<WebCryptoHashAlgorithm>().map_err(|_| match key_algorithm(&name, "digest") {
        Ok(algorithm) => WebCryptoRejection::hash_unsupported(owner, webcrypto_algorithm_display_name(algorithm)),
        Err(_) => WebCryptoRejection::NotSupported.member(owner, "hash", "Algorithm: Unrecognized name"),
    })
}

/// 读取算法参数的成员；对象及其原型链上都没有时为 `None`，显式的 `undefined` 仍算提供了值。
pub(crate) fn algorithm_member<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    member: &'static str,
) -> Result<Option<v8::Local<'s, v8::Value>>, WebCryptoRejection> {
    let key = v8str(scope, member);
    if !object.has(scope, key.into()).ok_or(WebCryptoRejection::Thrown)? {
        return Ok(None);
    }
    object.get(scope, key.into()).map(Some).ok_or(WebCryptoRejection::Thrown)
}

/// 转换数值成员，向零取整；转换失败（含 `valueOf` 抛出）一律报告为不是数字，超过 `max` 与超出范围同样处理。
pub(crate) fn numeric_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    owner: &'static str,
    member: &'static str,
    max: u32,
) -> Result<u32, WebCryptoRejection> {
    let number = {
        v8::tc_scope!(let scope, scope);
        value.number_value(scope).unwrap_or(f64::NAN).trunc()
    };
    if number.is_nan() {
        return Err(WebCryptoRejection::Type.member(owner, member, "Is not a number"));
    }
    if number < 0.0 || number > f64::from(max) {
        return Err(WebCryptoRejection::Type.member(owner, member, "Outside of numeric range"));
    }
    Ok(number as u32)
}

/// 读取必填的数值成员。
pub(crate) fn required_numeric_member<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    owner: &'static str,
    member: &'static str,
    max: u32,
) -> Result<u32, WebCryptoRejection> {
    let value = algorithm_member(scope, object, member)?
        .ok_or(WebCryptoRejection::Type.member(owner, member, "Missing required property"))?;
    numeric_value(scope, value, owner, member, max)
}

/// 读取可选的数值成员。
pub(crate) fn optional_numeric_member<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    owner: &'static str,
    member: &'static str,
    max: u32,
) -> Result<Option<u32>, WebCryptoRejection> {
    match algorithm_member(scope, object, member)? {
        Some(value) => numeric_value(scope, value, owner, member, max).map(Some),
        None => Ok(None),
    }
}

/// 检查导入的 AES 密钥长度。Chrome 不支持 192 位密钥，且与长度非法的说明不同。
pub(crate) fn imported_aes_key_length_bits(key_bytes: &[u8]) -> Result<usize, WebCryptoRejection> {
    match validate_aes_key_bytes(key_bytes)? {
        192 => Err(WebCryptoRejection::Aes192),
        length_bits => Ok(length_bits),
    }
}

/// 说明密钥为何不能用于该运算：先比算法，再比用途。
pub(crate) fn key_mismatch_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: v8::Local<'s, v8::Object>,
    algorithm: WebCryptoKeyAlgorithm,
) -> WebCryptoRejection {
    WebCryptoRejection::InvalidAccess.text(
        if crypto_key_algorithm_name(scope, key).as_deref() == Some(crypto_algorithm_name_for_match(algorithm)) {
            "key.usages does not permit this operation"
        } else {
            "key.algorithm does not match that of operation"
        },
    )
}

/// 说明密钥用途为何无效：含该算法不允许的用途，或私钥与对称密钥没有任何用途。
pub(crate) fn usages_rejection(algorithm: WebCryptoKeyAlgorithm, key_type: &str, usages: &[String]) -> WebCryptoRejection {
    if key_usages_contain_invalid(algorithm, key_type, usages) { WebCryptoRejection::InvalidUsages } else { WebCryptoRejection::EmptyUsages }
}

pub(crate) fn optional_hmac_length_bits<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_object: v8::Local<'s, v8::Object>,
    context: &'static str,
) -> Result<Option<usize>, WebCryptoRejection> {
    optional_numeric_member(scope, algorithm_object, context, "length", u32::MAX).map(|length| length.map(|length| length as usize))
}

pub(crate) fn hmac_generate_key_length_bits<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_object: v8::Local<'s, v8::Object>,
    hash: WebCryptoHashAlgorithm,
) -> Result<usize, WebCryptoRejection> {
    let Some(length_bits) = optional_hmac_length_bits(scope, algorithm_object, "HmacKeyGenParams")?
    else {
        return Ok(hash.default_hmac_key_len_bytes() * 8);
    };
    if length_bits == 0 || length_bits > MAX_HMAC_KEY_LENGTH_BITS {
        return Err(WebCryptoRejection::Operation.text(if length_bits == 0 { "HMAC key length must not be zero" } else { "" }));
    }
    Ok(length_bits)
}

pub(crate) fn hmac_derived_key_length_bits<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_object: v8::Local<'s, v8::Object>,
    hash: WebCryptoHashAlgorithm,
) -> Result<usize, WebCryptoRejection> {
    let Some(length_bits) = optional_hmac_length_bits(scope, algorithm_object, "HmacImportParams")?
    else {
        return Ok(hash.default_hmac_key_len_bytes() * 8);
    };
    if length_bits == 0 {
        return Err(WebCryptoRejection::Type.text("HMAC key length must not be zero"));
    }
    if length_bits > MAX_HMAC_KEY_LENGTH_BITS {
        return Err(WebCryptoRejection::Operation);
    }
    // Chromium's HMAC GetKeyLength accepts non-byte-aligned lengths. The
    // source algorithm decides whether it can derive that many bits.
    Ok(length_bits)
}

pub(crate) struct HmacImportParams {
    pub(crate) hash: WebCryptoHashAlgorithm,
    pub(crate) length_bits: Option<usize>,
}

pub(crate) fn hmac_import_params_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm: v8::Local<'s, v8::Value>,
) -> Result<HmacImportParams, WebCryptoRejection> {
    let Some(algorithm_object) = algorithm_parameters(scope, algorithm) else {
        return Err(WebCryptoRejection::Type);
    };
    let hash = required_hash_algorithm(scope, algorithm_object, "HmacImportParams")?;
    let length_bits = optional_hmac_length_bits(scope, algorithm_object, "HmacImportParams")?;
    Ok(HmacImportParams { hash, length_bits })
}

pub(crate) fn aes_key_length_bits<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_object: v8::Local<'s, v8::Object>,
    context: &'static str,
) -> Result<usize, WebCryptoRejection> {
    match required_numeric_member(scope, algorithm_object, context, "length", u16::MAX.into())? {
        192 => Err(WebCryptoRejection::Aes192),
        length_bits @ (128 | 256) => Ok(length_bits as usize),
        _ => Err(WebCryptoRejection::Operation.text("AES key length must be 128 or 256 bits")),
    }
}
