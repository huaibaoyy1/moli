use super::*;

pub(crate) fn x25519_derive_material<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_value: v8::Local<'s, v8::Value>,
    base_key: v8::Local<'s, v8::Object>,
    required_usage: &str,
) -> Result<([u8; 32], [u8; 32]), WebCryptoRejection> {
    let public_key = derive_public_key_parameter(scope, algorithm_value)?;
    check_agreement_keys(scope, base_key, public_key, WebCryptoKeyAlgorithm::X25519, required_usage)?;
    let Some(private_bytes) = crypto_key_bytes(scope, base_key) else {
        return Err(WebCryptoRejection::Type);
    };
    let Some(public_bytes) = crypto_key_bytes(scope, public_key) else {
        return Err(WebCryptoRejection::Type);
    };
    let Ok(private_bytes) = <[u8; 32]>::try_from(private_bytes.as_slice()) else {
        return Err(WebCryptoRejection::Type);
    };
    let Ok(public_bytes) = <[u8; 32]>::try_from(public_bytes.as_slice()) else {
        return Err(WebCryptoRejection::Type);
    };
    Ok((private_bytes, public_bytes))
}

/// 读取密钥协商的 `public` 成员；`algorithm` 为已确认的协商算法。
pub(crate) fn derive_public_key_parameter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_value: v8::Local<'s, v8::Value>,
) -> Result<v8::Local<'s, v8::Object>, WebCryptoRejection> {
    const OWNER: &str = "EcdhKeyDeriveParams";
    let algorithm_object = algorithm_parameters(scope, algorithm_value).ok_or(WebCryptoRejection::Type)?;
    let public_key = algorithm_member(scope, algorithm_object, "public")?
        .ok_or(WebCryptoRejection::Type.member(OWNER, "public", "Missing required property"))?;
    subtle_crypto_key_value(scope, public_key).map_err(|_| WebCryptoRejection::Type.member(OWNER, "public", "Must be a CryptoKey"))
}

/// 检查协商双方的密钥：先查己方私钥，再查对方公钥。
fn check_agreement_keys<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    base_key: v8::Local<'s, v8::Object>,
    public_key: v8::Local<'s, v8::Object>,
    algorithm: WebCryptoKeyAlgorithm,
    required_usage: &str,
) -> Result<(), WebCryptoRejection> {
    let name = crypto_algorithm_name_for_match(algorithm);
    if crypto_key_kind(scope, base_key).as_deref() != Some("private")
        || crypto_key_algorithm_name(scope, base_key).as_deref() != Some(name)
        || !crypto_key_has_usage(scope, base_key, required_usage)
    {
        return Err(key_mismatch_rejection(scope, base_key, algorithm));
    }
    let [not_public, other_algorithm] = match algorithm {
        WebCryptoKeyAlgorithm::Ecdh => [
            "The public parameter for ECDH key derivation is not a public EC key",
            "The public parameter for ECDH key derivation must be for ECDH",
        ],
        WebCryptoKeyAlgorithm::X25519 => [
            "The public parameter for X25519 key derivation is not a public key",
            "The public parameter for X25519 key derivation must be for X25519",
        ],
        _ => ["", ""],
    };
    if crypto_key_kind(scope, public_key).as_deref() != Some("public") {
        return Err(WebCryptoRejection::InvalidAccess.text(not_public));
    }
    if crypto_key_algorithm_name(scope, public_key).as_deref() != Some(name) {
        return Err(WebCryptoRejection::InvalidAccess.text(other_algorithm));
    }
    Ok(())
}

pub(crate) fn x448_derive_material<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_value: v8::Local<'s, v8::Value>,
    base_key: v8::Local<'s, v8::Object>,
    required_usage: &str,
) -> Result<(Vec<u8>, Vec<u8>), WebCryptoRejection> {
    let public_key = derive_public_key_parameter(scope, algorithm_value)?;
    check_agreement_keys(scope, base_key, public_key, WebCryptoKeyAlgorithm::X448, required_usage)?;
    let private_bytes = crypto_key_bytes(scope, base_key).ok_or(WebCryptoRejection::Type)?;
    let public_bytes = crypto_key_bytes(scope, public_key).ok_or(WebCryptoRejection::Type)?;
    if private_bytes.len() != 56 || public_bytes.len() != 56 {
        return Err(WebCryptoRejection::Type);
    }
    Ok((private_bytes, public_bytes))
}

pub(crate) fn ecdh_derive_material<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_value: v8::Local<'s, v8::Value>,
    base_key: v8::Local<'s, v8::Object>,
    required_usage: &str,
) -> Result<(Vec<u8>, Vec<u8>, WebCryptoEcNamedCurve), WebCryptoRejection> {
    let public_key = derive_public_key_parameter(scope, algorithm_value)?;
    check_agreement_keys(scope, base_key, public_key, WebCryptoKeyAlgorithm::Ecdh, required_usage)?;
    let base_curve = crypto_key_ec_named_curve(scope, base_key).ok_or(WebCryptoRejection::Type)?;
    let public_curve =
        crypto_key_ec_named_curve(scope, public_key).ok_or(WebCryptoRejection::Type)?;
    if base_curve != public_curve {
        return Err(WebCryptoRejection::InvalidAccess.text("The public parameter for ECDH key derivation is for a different named curve"));
    }
    let private_bytes = crypto_key_bytes(scope, base_key).ok_or(WebCryptoRejection::Type)?;
    let public_bytes = crypto_key_bytes(scope, public_key).ok_or(WebCryptoRejection::Type)?;
    Ok((private_bytes, public_bytes, base_curve))
}

pub(crate) struct KdfDeriveParams {
    pub(crate) hash: WebCryptoHashAlgorithm,
    pub(crate) salt: Vec<u8>,
    pub(crate) info: Vec<u8>,
    pub(crate) iterations: u32,
}

pub(crate) fn kdf_base_key_bytes<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    base_key: v8::Local<'s, v8::Object>,
    algorithm: WebCryptoKeyAlgorithm,
    required_usage: &str,
) -> Result<Vec<u8>, WebCryptoRejection> {
    let Some(base_key_kind) = crypto_key_kind(scope, base_key) else {
        return Err(WebCryptoRejection::Type);
    };
    let Some(base_key_algorithm) = crypto_key_algorithm_name(scope, base_key) else {
        return Err(WebCryptoRejection::Type);
    };
    if base_key_kind != "secret"
        || base_key_algorithm != crypto_algorithm_name_for_match(algorithm)
        || !crypto_key_has_usage(scope, base_key, required_usage)
    {
        return Err(key_mismatch_rejection(scope, base_key, algorithm));
    }
    crypto_key_bytes(scope, base_key).ok_or(WebCryptoRejection::Type)
}

pub(crate) fn crypto_algorithm_name_for_match(algorithm: WebCryptoKeyAlgorithm) -> &'static str {
    match algorithm {
        WebCryptoKeyAlgorithm::AesCbc => "aes-cbc",
        WebCryptoKeyAlgorithm::AesCtr => "aes-ctr",
        WebCryptoKeyAlgorithm::AesGcm => "aes-gcm",
        WebCryptoKeyAlgorithm::AesKw => "aes-kw",
        WebCryptoKeyAlgorithm::Chacha20Poly1305 => "chacha20-poly1305",
        WebCryptoKeyAlgorithm::Hkdf => "hkdf",
        WebCryptoKeyAlgorithm::Hmac => "hmac",
        WebCryptoKeyAlgorithm::Pbkdf2 => "pbkdf2",
        WebCryptoKeyAlgorithm::RsaOaep => "rsa-oaep",
        WebCryptoKeyAlgorithm::RsaPss => "rsa-pss",
        WebCryptoKeyAlgorithm::RsassaPkcs1V15 => "rsassa-pkcs1-v1_5",
        WebCryptoKeyAlgorithm::Ecdh => "ecdh",
        WebCryptoKeyAlgorithm::Ecdsa => "ecdsa",
        WebCryptoKeyAlgorithm::Ed25519 => "ed25519",
        WebCryptoKeyAlgorithm::Ed448 => "ed448",
        WebCryptoKeyAlgorithm::X25519 => "x25519",
        WebCryptoKeyAlgorithm::X448 => "x448",
    }
}

pub(crate) fn kdf_derive_params<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_object: v8::Local<'s, v8::Object>,
    algorithm: WebCryptoKeyAlgorithm,
) -> Result<KdfDeriveParams, WebCryptoRejection> {
    match algorithm {
        WebCryptoKeyAlgorithm::Hkdf => {
            // Blink's HKDF dictionary parser reads members in WebCrypto order:
            // hash, salt, then info. Keep the observable getter/error order in
            // sync with NormalizeAlgorithm().
            let hash = required_hash_algorithm(scope, algorithm_object, "HkdfParams")?;
            let salt = required_buffer_source_member_with_max_rejection(
                scope,
                algorithm_object,
                "HkdfParams", "salt",
                MAX_KDF_PARAMETER_BYTES,
            )?;
            let info = required_buffer_source_member_with_max_rejection(
                scope,
                algorithm_object,
                "HkdfParams", "info",
                MAX_KDF_PARAMETER_BYTES,
            )?;
            Ok(KdfDeriveParams {
                hash,
                salt,
                info,
                iterations: 0,
            })
        }
        WebCryptoKeyAlgorithm::Pbkdf2 => {
            // Blink's PBKDF2 parser reads salt and iterations before hash. An
            // invalid hash must not hide a missing salt or bad iteration value.
            let salt = required_buffer_source_member_with_max_rejection(
                scope,
                algorithm_object,
                "Pbkdf2Params", "salt",
                MAX_KDF_PARAMETER_BYTES,
            )?;
            let iterations = required_pbkdf2_iterations(scope, algorithm_object)?;
            let hash = required_hash_algorithm(scope, algorithm_object, "Pbkdf2Params")?;
            Ok(KdfDeriveParams {
                hash,
                salt,
                info: Vec::new(),
                iterations: checked_pbkdf2_iterations(iterations)?,
            })
        }
        _ => Err(WebCryptoRejection::NotSupported),
    }
}

pub(crate) fn required_pbkdf2_iterations<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    algorithm_object: v8::Local<'s, v8::Object>,
) -> Result<u32, WebCryptoRejection> {
    required_numeric_member(scope, algorithm_object, "Pbkdf2Params", "iterations", u32::MAX)
}

/// 检查 PBKDF2 的迭代次数；在全部参数读完之后进行。
fn checked_pbkdf2_iterations(iterations: u32) -> Result<u32, WebCryptoRejection> {
    if iterations == 0 {
        return Err(WebCryptoRejection::Operation.text("PBKDF2 requires iterations > 0"));
    }
    if iterations > MAX_PBKDF2_ITERATIONS {
        return Err(WebCryptoRejection::Operation);
    }
    Ok(iterations)
}

/// 读取必填的缓冲区成员。
pub(crate) fn required_buffer_source_member_with_max_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    owner: &'static str,
    member: &'static str,
    max_bytes: usize,
) -> Result<Vec<u8>, WebCryptoRejection> {
    optional_buffer_source_member_with_max_rejection(scope, object, owner, member, max_bytes)?
        .ok_or(WebCryptoRejection::Type.member(owner, member, "Missing required property"))
}

/// 读取可选的缓冲区成员。
pub(crate) fn optional_buffer_source_member_with_max_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    owner: &'static str,
    member: &'static str,
    max_bytes: usize,
) -> Result<Option<Vec<u8>>, WebCryptoRejection> {
    let Some(value) = algorithm_member(scope, object, member)? else {
        return Ok(None);
    };
    subtle_buffer_source_value_with_max_rejection(scope, value, webidl::Context::member(owner, member), max_bytes, false)
        .map(Some)
        .map_err(|rejection| buffer_member_rejection(rejection, owner, member))
}

/// 把缓冲区参数的错误改写成字典成员的错误，超长等其他原因不变。
fn buffer_member_rejection(rejection: WebCryptoRejection, owner: &'static str, member: &'static str) -> WebCryptoRejection {
    if rejection == WebCryptoRejection::BufferArgument { WebCryptoRejection::Type.member(owner, member, "Not a BufferSource") } else { rejection }
}

/// 检查 KDF 的输出位数：必须指定、按字节对齐，HKDF 还不得超过 255 个摘要长度。
pub(crate) fn kdf_length_bits(
    algorithm: WebCryptoKeyAlgorithm,
    length_bits: Option<usize>,
    hash: WebCryptoHashAlgorithm,
) -> Result<usize, WebCryptoRejection> {
    let hkdf = algorithm == WebCryptoKeyAlgorithm::Hkdf;
    let operation = WebCryptoRejection::Operation;
    let length_bits = length_bits.ok_or(operation.text(if hkdf {
        "No length was specified for the HKDF Derive Bits operation."
    } else {
        "No length was specified for the PBKDF2 Derive Bits operation."
    }))?;
    if !length_bits.is_multiple_of(8) {
        return Err(operation.text(if hkdf {
            "The length provided for HKDF is not a multiple of 8 bits."
        } else {
            "Length for PBKDF2 key derivation must be a multiple of 8 bits."
        }));
    }
    let digest_bytes = match hash {
        WebCryptoHashAlgorithm::Sha1 => 20,
        WebCryptoHashAlgorithm::Sha256 => 32,
        WebCryptoHashAlgorithm::Sha384 => 48,
        WebCryptoHashAlgorithm::Sha512 => 64,
    };
    if hkdf && length_bits / 8 > 255 * digest_bytes {
        return Err(operation.text("The length provided for HKDF is too large."));
    }
    Ok(length_bits)
}

pub(crate) fn derive_kdf_bytes(
    algorithm: WebCryptoKeyAlgorithm,
    params: KdfDeriveParams,
    base_key: &[u8],
    length_bits: usize,
) -> Result<Vec<u8>, moli_webcrypto::WebCryptoError> {
    match algorithm {
        WebCryptoKeyAlgorithm::Hkdf => derive_hkdf_bits(
            params.hash,
            base_key,
            &params.salt,
            &params.info,
            length_bits,
        ),
        WebCryptoKeyAlgorithm::Pbkdf2 => derive_pbkdf2_bits(
            params.hash,
            base_key,
            &params.salt,
            params.iterations,
            length_bits,
        ),
        _ => Err(moli_webcrypto::WebCryptoError::Operation),
    }
}

pub(crate) fn optional_derive_bits_length<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Result<Option<usize>, WebCryptoRejection> {
    if args.length() <= 2 || args.get(2).is_null_or_undefined() {
        return Ok(None);
    }
    let length = webidl::convert::<webidl::UnsignedLong>(
        scope,
        args.get(2),
        webidl::Context::argument("SubtleCrypto.deriveBits", 3),
    )
    .map_err(WebCryptoRejection::from)?;
    Ok(Some(length.0 as usize))
}

pub(crate) fn crypto_subtle_derive_bits_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !subtle_crypto_receiver_is_valid(scope, &args, &mut rv) {
        return;
    }
    // Chromium's generated WebIDL binding converts baseKey to CryptoKey before
    // the implementation normalizes algorithm.name. Preserve that observable
    // ordering so invalid base keys cannot trigger algorithm getter effects.
    let Ok(base_key) = subtle_crypto_key_arg(scope, &args, 1) else {
        set_rejected_webcrypto_promise(scope, &mut rv, WebCryptoRejection::key_argument(1));
        return;
    };
    // The nullable length is a WebIDL argument, so Chromium converts it before
    // SubtleCrypto::deriveBits enters NormalizeAlgorithm. This matters when a
    // length valueOf/toString hook and algorithm.name getter both have side
    // effects.
    let length_bits = match optional_derive_bits_length(scope, &args) {
        Ok(length_bits) => length_bits,
        Err(rejection) => {
            set_rejected_webcrypto_promise(scope, &mut rv, rejection);
            return;
        }
    };
    let Some(promise) = PendingCryptoPromise::new(scope, &mut rv) else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    let name = match crypto_algorithm_name(scope, args.get(0)) {
        Ok(name) => name,
        Err(rejection) => {
            promise.reject_webcrypto(scope, rejection);
        return;
        }
    };
    let algorithm = match key_algorithm(&name, "deriveBits") {
        Ok(algorithm) => algorithm,
        Err(rejection) => {
            promise.reject_webcrypto(scope, rejection);
            return;
        }
    };

    match algorithm {
        WebCryptoKeyAlgorithm::X25519 => {
            let length_bits = length_bits.unwrap_or(256);
            let (private_bytes, public_bytes) =
                match x25519_derive_material(scope, args.get(0), base_key, "deriveBits") {
                    Ok(material) => material,
                    Err(rejection) => {
                        promise.reject_webcrypto(scope, rejection);
                        return;
                    }
                };
            if length_bits > 256 {
                promise.reject_webcrypto(scope, WebCryptoRejection::Operation.text("The length provided for X25519 is too large."));
                return;
            }
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                spawn_webcrypto_bytes_task(handle, completion_tx, move || {
                    derive_x25519_bits(&private_bytes, public_bytes, length_bits)
                });
                return;
            }
            let bytes = match derive_x25519_bits(&private_bytes, public_bytes, length_bits) {
                Ok(bytes) => bytes,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            };
            resolve_derived_bits(scope, &promise, bytes);
        }
        WebCryptoKeyAlgorithm::X448 => {
            let length_bits = length_bits.unwrap_or(448);
            let (private_bytes, public_bytes) =
                match x448_derive_material(scope, args.get(0), base_key, "deriveBits") {
                    Ok(material) => material,
                    Err(rejection) => {
                        promise.reject_webcrypto(scope, rejection);
                        return;
                    }
                };
            if length_bits > 448 {
                promise.reject_webcrypto(scope, WebCryptoRejection::derive_length("X448", 448));
                return;
            }
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                spawn_webcrypto_bytes_task(handle, completion_tx, move || {
                    derive_x448_bits(&private_bytes, &public_bytes, length_bits)
                });
                return;
            }
            let bytes = match derive_x448_bits(&private_bytes, &public_bytes, length_bits) {
                Ok(bytes) => bytes,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            };
            resolve_derived_bits(scope, &promise, bytes);
        }
        WebCryptoKeyAlgorithm::Ecdh => {
            let (private_bytes, public_bytes, curve) =
                match ecdh_derive_material(scope, args.get(0), base_key, "deriveBits") {
                    Ok(material) => material,
                    Err(rejection) => {
                        promise.reject_webcrypto(scope, rejection);
                        return;
                    }
                };
            let max_bits = curve.coordinate_len_bytes() * 8;
            let length_bits = length_bits.unwrap_or(max_bits);
            if length_bits > max_bits {
                promise.reject_webcrypto(scope, WebCryptoRejection::derive_length("ECDH", max_bits));
                return;
            }
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                spawn_webcrypto_bytes_task(handle, completion_tx, move || {
                    derive_ecdh_bits(&private_bytes, &public_bytes, curve, length_bits)
                });
                return;
            }
            let bytes = match derive_ecdh_bits(&private_bytes, &public_bytes, curve, length_bits) {
                Ok(bytes) => bytes,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            };
            resolve_derived_bits(scope, &promise, bytes);
        }
        WebCryptoKeyAlgorithm::Hkdf | WebCryptoKeyAlgorithm::Pbkdf2 => {
            let Some(algorithm_object) = algorithm_parameters(scope, args.get(0)) else {
                promise.reject_webcrypto(scope, WebCryptoRejection::Type);
                return;
            };
            let params = match kdf_derive_params(scope, algorithm_object, algorithm) {
                Ok(params) => params,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            let base_key = match kdf_base_key_bytes(scope, base_key, algorithm, "deriveBits") {
                Ok(bytes) => bytes,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            let length_bits = match kdf_length_bits(algorithm, length_bits, params.hash) {
                Ok(length_bits) => length_bits,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            if length_bits > MAX_KDF_DERIVED_BITS {
                promise.reject_webcrypto(scope, WebCryptoRejection::Operation);
                return;
            }
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                spawn_webcrypto_bytes_task(handle, completion_tx, move || {
                    derive_kdf_bytes(algorithm, params, &base_key, length_bits)
                });
                return;
            }
            let bytes = match derive_kdf_bytes(algorithm, params, &base_key, length_bits) {
                Ok(bytes) => bytes,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            };
            resolve_derived_bits(scope, &promise, bytes);
        }
        _ => promise.reject_webcrypto(scope, WebCryptoRejection::unsupported(webcrypto_algorithm_display_name(algorithm), "deriveBits")),
    }
}

pub(crate) fn resolve_derived_bits<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    promise: &PendingCryptoPromise<'s>,
    bytes: Vec<u8>,
) {
    match blob::array_buffer_from_bytes(scope, bytes) {
        Some(buffer) => promise.resolve(scope, buffer.into()),
        None => promise.reject_webcrypto(scope, WebCryptoRejection::Type),
    }
}
