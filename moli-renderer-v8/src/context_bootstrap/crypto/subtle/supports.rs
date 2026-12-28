use super::*;

pub(crate) fn crypto_subtle_generate_key_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !subtle_crypto_receiver_is_valid(scope, &args, &mut rv) {
        return;
    }
    // Chromium parses generateKey keyUsages before NormalizeAlgorithm, so an
    // invalid usage list must not trigger algorithm.name getter side effects.
    let extractable = match subtle_required_arg::<webidl::Boolean>(scope, &args, 1, "SubtleCrypto.generateKey") {
        Ok(value) => value,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    let usages = match subtle_key_usages_arg(scope, &args, 2, "SubtleCrypto.generateKey") {
        Ok(value) => value,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    let extractable = extractable.0;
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
    let name = match key_algorithm(&name, "generateKey") {
        Ok(algorithm) => algorithm,
        Err(rejection) => {
            promise.reject_webcrypto(scope, rejection);
            return;
        }
    };

    match name {
        WebCryptoKeyAlgorithm::AesCbc
        | WebCryptoKeyAlgorithm::AesCtr
        | WebCryptoKeyAlgorithm::AesGcm
        | WebCryptoKeyAlgorithm::AesKw => {
            if key_usages_contain_invalid(name, "secret", &usages) {
                promise.reject_webcrypto(scope, WebCryptoRejection::InvalidUsages);
                return;
            }
            let Some(algorithm_object) = algorithm_parameters(scope, args.get(0)) else {
                promise.reject_webcrypto(scope, WebCryptoRejection::Type);
                return;
            };
            let length_bits = match aes_key_length_bits(scope, algorithm_object, "AesKeyGenParams")
            {
                Ok(length_bits) => length_bits,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            if usages.is_empty() {
                promise.reject_webcrypto(scope, WebCryptoRejection::EmptyUsages);
                return;
            }
            let key_bytes = match generate_aes_key(length_bits) {
                Ok(bytes) => bytes,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            };
            let algorithm = build_symmetric_algorithm_object(
                scope,
                webcrypto_algorithm_display_name(name),
                length_bits,
            );
            let Some(key) =
                new_crypto_key_object(scope, "secret", algorithm, extractable, &usages, &key_bytes)
            else {
                promise.reject_webcrypto(scope, WebCryptoRejection::Type);
                return;
            };
            promise.resolve(scope, key.into());
        }
        WebCryptoKeyAlgorithm::Chacha20Poly1305 => {
            if key_usages_contain_invalid(name, "secret", &usages) {
                promise.reject_webcrypto(scope, WebCryptoRejection::InvalidUsages);
                return;
            }
            if usages.is_empty() {
                promise.reject_webcrypto(scope, WebCryptoRejection::EmptyUsages);
                return;
            }
            let key_bytes = match generate_chacha20_poly1305_key() {
                Ok(bytes) => bytes,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            };
            let algorithm =
                build_named_algorithm_object(scope, webcrypto_algorithm_display_name(name));
            let Some(key) =
                new_crypto_key_object(scope, "secret", algorithm, extractable, &usages, &key_bytes)
            else {
                promise.reject_webcrypto(scope, WebCryptoRejection::Type);
                return;
            };
            promise.resolve(scope, key.into());
        }
        WebCryptoKeyAlgorithm::Hkdf | WebCryptoKeyAlgorithm::Pbkdf2 => {
            promise.reject_webcrypto(scope, WebCryptoRejection::unsupported(webcrypto_algorithm_display_name(name), "generateKey"));
        }
        WebCryptoKeyAlgorithm::Hmac => {
            let Some(algorithm_object) = algorithm_parameters(scope, args.get(0)) else {
                promise.reject_webcrypto(scope, WebCryptoRejection::Type);
                return;
            };
            let hash = match required_hash_algorithm(scope, algorithm_object, "HmacKeyGenParams") {
                Ok(hash) => hash,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            if key_usages_contain_invalid(WebCryptoKeyAlgorithm::Hmac, "secret", &usages) {
                promise.reject_webcrypto(scope, WebCryptoRejection::InvalidUsages);
                return;
            }
            let length_bits = match hmac_generate_key_length_bits(scope, algorithm_object, hash) {
                Ok(length_bits) => length_bits,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            if usages.is_empty() {
                promise.reject_webcrypto(scope, WebCryptoRejection::EmptyUsages);
                return;
            }
            let key_bytes = match generate_hmac_key(hash, Some(length_bits)) {
                Ok(bytes) => bytes,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            };
            let algorithm = build_hmac_algorithm_object(scope, hash.as_ref(), length_bits);
            let Some(key) =
                new_crypto_key_object(scope, "secret", algorithm, extractable, &usages, &key_bytes)
            else {
                promise.reject_webcrypto(scope, WebCryptoRejection::Type);
                return;
            };
            promise.resolve(scope, key.into());
        }
        WebCryptoKeyAlgorithm::RsaOaep
        | WebCryptoKeyAlgorithm::RsaPss
        | WebCryptoKeyAlgorithm::RsassaPkcs1V15 => {
            let Some(algorithm_object) = algorithm_parameters(scope, args.get(0)) else {
                promise.reject_webcrypto(scope, WebCryptoRejection::Type);
                return;
            };
            // NormalizeAlgorithm validates RSA key-generation members before
            // checking whether the requested usages are compatible with the
            // resolved algorithm. WPT relies on this ordering for invalid
            // hashes such as `{ name: "RSA-PSS", hash: "SHA", ... }`, which
            // must surface as NotSupportedError even when the usage list would
            // later be invalid for RSA-PSS.
            let (modulus_length_bits, public_exponent, hash) =
                match rsa_key_gen_params(scope, algorithm_object) {
                    Ok(params) => params,
                    Err(rejection) => {
                        promise.reject_webcrypto(scope, rejection);
                        return;
                    }
                };
            if key_pair_usages_contain_invalid(name, &usages) {
                promise.reject_webcrypto(scope, WebCryptoRejection::InvalidUsages);
                return;
            }
            if key_pair_usages_for_key_type(name, "private", &usages).is_empty() {
                promise.reject_webcrypto(scope, WebCryptoRejection::EmptyUsages);
                return;
            }
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                let usages = usages.clone();
                handle.spawn_blocking(move || {
                    let result = generate_rsa_key_pair(modulus_length_bits, &public_exponent)
                        .map(|key_pair| {
                            let (private_key, public_key) = generated_rsa_key_pair_payloads(
                                name,
                                hash,
                                extractable,
                                &usages,
                                key_pair,
                            );
                            WebCryptoTaskResult::CryptoKeyPair {
                                private_key: Box::new(private_key),
                                public_key: Box::new(public_key),
                            }
                        })
                        .map_err(WebCryptoRejection::from);
                    completion_tx.send(result);
                });
                return;
            }
            let key_pair = match generate_rsa_key_pair(modulus_length_bits, &public_exponent) {
                Ok(key_pair) => key_pair,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            };
            let (private_key, public_key) =
                generated_rsa_key_pair_payloads(name, hash, extractable, &usages, key_pair);
            resolve_crypto_key_pair_payloads(scope, &promise, private_key, public_key);
        }
        WebCryptoKeyAlgorithm::Ecdh | WebCryptoKeyAlgorithm::Ecdsa => {
            let Some(algorithm_object) = algorithm_parameters(scope, args.get(0)) else {
                promise.reject_webcrypto(scope, WebCryptoRejection::Type);
                return;
            };
            // EC named-curve normalization is part of NormalizeAlgorithm and
            // must run before semantic usage checks. This keeps invalid curves
            // such as P-512 observable as NotSupportedError even when usages
            // are empty.
            let curve = match ec_named_curve_param(scope, algorithm_object, "EcKeyGenParams") {
                Ok(curve) => curve,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            if key_pair_usages_contain_invalid(name, &usages) {
                promise.reject_webcrypto(scope, WebCryptoRejection::InvalidUsages);
                return;
            }
            if key_pair_usages_for_key_type(name, "private", &usages).is_empty() {
                promise.reject_webcrypto(scope, WebCryptoRejection::EmptyUsages);
                return;
            }
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                let usages = usages.clone();
                spawn_webcrypto_key_pair_task(handle, completion_tx, move || {
                    generate_ec_key_pair(curve).map(|key_pair| {
                        generated_ec_key_pair_payloads(name, curve, extractable, &usages, key_pair)
                    })
                });
                return;
            }
            let key_pair = match generate_ec_key_pair(curve) {
                Ok(key_pair) => key_pair,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            };
            let (private_key, public_key) =
                generated_ec_key_pair_payloads(name, curve, extractable, &usages, key_pair);
            resolve_crypto_key_pair_payloads(scope, &promise, private_key, public_key);
        }
        WebCryptoKeyAlgorithm::Ed25519
        | WebCryptoKeyAlgorithm::Ed448
        | WebCryptoKeyAlgorithm::X448 => {
            if key_pair_usages_contain_invalid(name, &usages) {
                promise.reject_webcrypto(scope, WebCryptoRejection::InvalidUsages);
                return;
            }
            if key_pair_usages_for_key_type(name, "private", &usages).is_empty() {
                promise.reject_webcrypto(scope, WebCryptoRejection::EmptyUsages);
                return;
            }
            let curve = match okp_curve_for_algorithm(name) {
                Some(curve) => curve,
                None => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::NotSupported);
                    return;
                }
            };
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                let usages = usages.clone();
                spawn_webcrypto_key_pair_task(handle, completion_tx, move || {
                    generate_okp_key_pair(curve).map(|key_pair| {
                        generated_okp_key_pair_payloads(name, extractable, &usages, key_pair)
                    })
                });
                return;
            }
            let key_pair = match generate_okp_key_pair(curve) {
                Ok(key_pair) => key_pair,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            };
            let (private_key, public_key) =
                generated_okp_key_pair_payloads(name, extractable, &usages, key_pair);
            resolve_crypto_key_pair_payloads(scope, &promise, private_key, public_key);
        }
        WebCryptoKeyAlgorithm::X25519 => {
            if key_usages_contain_invalid(WebCryptoKeyAlgorithm::X25519, "private", &usages) {
                promise.reject_webcrypto(scope, WebCryptoRejection::InvalidUsages);
                return;
            }
            if usages.is_empty() {
                promise.reject_webcrypto(scope, WebCryptoRejection::EmptyUsages);
                return;
            }
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                let usages = usages.clone();
                spawn_webcrypto_key_pair_task(handle, completion_tx, move || {
                    generate_x25519_key_pair().map(|key_pair| {
                        generated_x25519_key_pair_payloads(extractable, &usages, key_pair)
                    })
                });
                return;
            }
            let key_pair = match generate_x25519_key_pair() {
                Ok(key_pair) => key_pair,
                Err(_) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::Operation);
                    return;
                }
            };
            let (private_key, public_key) =
                generated_x25519_key_pair_payloads(extractable, &usages, key_pair);
            resolve_crypto_key_pair_payloads(scope, &promise, private_key, public_key);
        }
    }
}

pub(crate) fn crypto_subtle_sign_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !subtle_crypto_receiver_is_valid(scope, &args, &mut rv) {
        return;
    }
    let Ok(key) = subtle_crypto_key_arg(scope, &args, 1) else {
        set_rejected_webcrypto_promise(scope, &mut rv, WebCryptoRejection::key_argument(1));
        return;
    };
    let Some(promise) = PendingCryptoPromise::new(scope, &mut rv) else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    let data_preflight = buffer_source_value_can_be_detached_to_empty(args.get(2));
    let name = match crypto_algorithm_name(scope, args.get(0)) {
        Ok(name) => name,
        Err(rejection) => {
            promise.reject_webcrypto(scope, rejection);
        return;
        }
    };
    let algorithm = match key_algorithm(&name, "sign") {
        Ok(algorithm) => algorithm,
        Err(rejection) => {
            promise.reject_webcrypto(scope, rejection);
            return;
        }
    };
    macro_rules! operation_data {
        () => {
            match subtle_buffer_source_arg_with_max_rejection(
                scope,
                &args,
                2,
                "SubtleCrypto.sign",
                MAX_SIGNATURE_OPERATION_BYTES,
                data_preflight,
            ) {
                Ok(data) => data,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            }
        };
    }
    let signature = match algorithm {
        WebCryptoKeyAlgorithm::Hmac => {
            if crypto_key_kind(scope, key).as_deref() != Some("secret")
                || !crypto_key_has_usage(scope, key, "sign")
            {
                let rejection = key_mismatch_rejection(scope, key, WebCryptoKeyAlgorithm::Hmac);
                promise.reject_webcrypto(scope, rejection);
                return;
            }
            let Some(hash) = crypto_key_hmac_hash_algorithm(scope, key) else {
                promise.reject_webcrypto(scope, WebCryptoRejection::Type);
                return;
            };
            let Some(key_bytes) = crypto_key_bytes(scope, key) else {
                promise.reject_webcrypto(scope, WebCryptoRejection::Type);
                return;
            };
            let data = operation_data!();
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                spawn_webcrypto_bytes_task(handle, completion_tx, move || {
                    hmac_signature(hash, &key_bytes, &data).ok_or(WebCryptoError::Operation)
                });
                return;
            }
            let Some(signature) = hmac_signature(hash, &key_bytes, &data) else {
                promise.reject_webcrypto(scope, WebCryptoRejection::Operation);
                return;
            };
            signature
        }
        WebCryptoKeyAlgorithm::RsassaPkcs1V15 => {
            let (key_bytes, hash) =
                match signing_rsa_key_material(scope, key, WebCryptoKeyAlgorithm::RsassaPkcs1V15) {
                    Ok(material) => material,
                    Err(rejection) => {
                        promise.reject_webcrypto(scope, rejection);
                        return;
                    }
                };
            let data = operation_data!();
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                spawn_webcrypto_bytes_task(handle, completion_tx, move || {
                    rsa_pkcs1_sign(&key_bytes, hash, &data)
                });
                return;
            }
            match rsa_pkcs1_sign(&key_bytes, hash, &data) {
                Ok(signature) => signature,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            }
        }
        WebCryptoKeyAlgorithm::RsaPss => {
            let salt_length = match rsa_pss_salt_length_rejection(scope, args.get(0)) {
                Ok(length) => length,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            let (key_bytes, hash) =
                match signing_rsa_key_material(scope, key, WebCryptoKeyAlgorithm::RsaPss) {
                    Ok(material) => material,
                    Err(rejection) => {
                        promise.reject_webcrypto(scope, rejection);
                        return;
                    }
                };
            let data = operation_data!();
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                spawn_webcrypto_bytes_task(handle, completion_tx, move || {
                    rsa_pss_sign(&key_bytes, hash, salt_length, &data)
                });
                return;
            }
            match rsa_pss_sign(&key_bytes, hash, salt_length, &data) {
                Ok(signature) => signature,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            }
        }
        WebCryptoKeyAlgorithm::Ecdsa => {
            let hash = match ecdsa_operation_hash_rejection(scope, args.get(0)) {
                Ok(hash) => hash,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            let (key_bytes, curve) = match signing_ec_key_material(scope, key) {
                Ok(material) => material,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            let data = operation_data!();
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                spawn_webcrypto_bytes_task(handle, completion_tx, move || {
                    ecdsa_sign(&key_bytes, curve, hash, &data)
                });
                return;
            }
            match ecdsa_sign(&key_bytes, curve, hash, &data) {
                Ok(signature) => signature,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            }
        }
        WebCryptoKeyAlgorithm::Ed25519 | WebCryptoKeyAlgorithm::Ed448 => {
            let curve = match required_okp_curve_for_algorithm_rejection(algorithm) {
                Ok(curve) => curve,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            let key_bytes = match signing_okp_key_material(scope, key, algorithm) {
                Ok(bytes) => bytes,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            let data = operation_data!();
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                spawn_webcrypto_bytes_task(handle, completion_tx, move || {
                    eddsa_sign(curve, &key_bytes, &data)
                });
                return;
            }
            match eddsa_sign(curve, &key_bytes, &data) {
                Ok(signature) => signature,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            }
        }
        _ => {
            promise.reject_webcrypto(scope, WebCryptoRejection::unsupported(webcrypto_algorithm_display_name(algorithm), "sign"));
            return;
        }
    };
    match blob::array_buffer_from_bytes(scope, signature) {
        Some(buffer) => promise.resolve(scope, buffer.into()),
        None => promise.reject_webcrypto(scope, WebCryptoRejection::Type),
    }
}

pub(crate) fn crypto_subtle_verify_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !subtle_crypto_receiver_is_valid(scope, &args, &mut rv) {
        return;
    }
    let Ok(key) = subtle_crypto_key_arg(scope, &args, 1) else {
        set_rejected_webcrypto_promise(scope, &mut rv, WebCryptoRejection::key_argument(1));
        return;
    };
    let Some(promise) = PendingCryptoPromise::new(scope, &mut rv) else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    let signature_preflight = buffer_source_value_can_be_detached_to_empty(args.get(2));
    let data_preflight = buffer_source_value_can_be_detached_to_empty(args.get(3));
    let name = match crypto_algorithm_name(scope, args.get(0)) {
        Ok(name) => name,
        Err(rejection) => {
            promise.reject_webcrypto(scope, rejection);
        return;
        }
    };
    let algorithm = match key_algorithm(&name, "verify") {
        Ok(algorithm) => algorithm,
        Err(rejection) => {
            promise.reject_webcrypto(scope, rejection);
            return;
        }
    };
    macro_rules! verification_inputs {
        () => {{
            let signature = match subtle_buffer_source_arg_with_max_rejection(
                scope,
                &args,
                2,
                "SubtleCrypto.verify",
                MAX_SIGNATURE_OPERATION_BYTES,
                signature_preflight,
            ) {
                Ok(signature) => signature,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            let data = match subtle_buffer_source_arg_with_max_rejection(
                scope,
                &args,
                3,
                "SubtleCrypto.verify",
                MAX_SIGNATURE_OPERATION_BYTES,
                data_preflight,
            ) {
                Ok(data) => data,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            (signature, data)
        }};
    }
    let verified = match algorithm {
        WebCryptoKeyAlgorithm::Hmac => {
            if crypto_key_kind(scope, key).as_deref() != Some("secret")
                || !crypto_key_has_usage(scope, key, "verify")
            {
                let rejection = key_mismatch_rejection(scope, key, WebCryptoKeyAlgorithm::Hmac);
                promise.reject_webcrypto(scope, rejection);
                return;
            }
            let Some(hash) = crypto_key_hmac_hash_algorithm(scope, key) else {
                promise.reject_webcrypto(scope, WebCryptoRejection::Type);
                return;
            };
            let Some(key_bytes) = crypto_key_bytes(scope, key) else {
                promise.reject_webcrypto(scope, WebCryptoRejection::Type);
                return;
            };
            let (signature, data) = verification_inputs!();
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                spawn_webcrypto_bool_task(handle, completion_tx, move || {
                    Ok(verify_hmac(hash, &key_bytes, &data, &signature))
                });
                return;
            }
            verify_hmac(hash, &key_bytes, &data, &signature)
        }
        WebCryptoKeyAlgorithm::RsassaPkcs1V15 => {
            let (key_bytes, hash) =
                match verifying_rsa_key_material(scope, key, WebCryptoKeyAlgorithm::RsassaPkcs1V15)
                {
                    Ok(material) => material,
                    Err(rejection) => {
                        promise.reject_webcrypto(scope, rejection);
                        return;
                    }
                };
            let (signature, data) = verification_inputs!();
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                spawn_webcrypto_bool_task(handle, completion_tx, move || {
                    rsa_pkcs1_verify(&key_bytes, hash, &data, &signature)
                });
                return;
            }
            match rsa_pkcs1_verify(&key_bytes, hash, &data, &signature) {
                Ok(verified) => verified,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            }
        }
        WebCryptoKeyAlgorithm::RsaPss => {
            let salt_length = match rsa_pss_salt_length_rejection(scope, args.get(0)) {
                Ok(length) => length,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            let (key_bytes, hash) =
                match verifying_rsa_key_material(scope, key, WebCryptoKeyAlgorithm::RsaPss) {
                    Ok(material) => material,
                    Err(rejection) => {
                        promise.reject_webcrypto(scope, rejection);
                        return;
                    }
                };
            let (signature, data) = verification_inputs!();
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                spawn_webcrypto_bool_task(handle, completion_tx, move || {
                    rsa_pss_verify(&key_bytes, hash, salt_length, &data, &signature)
                });
                return;
            }
            match rsa_pss_verify(&key_bytes, hash, salt_length, &data, &signature) {
                Ok(verified) => verified,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            }
        }
        WebCryptoKeyAlgorithm::Ecdsa => {
            let hash = match ecdsa_operation_hash_rejection(scope, args.get(0)) {
                Ok(hash) => hash,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            let (key_bytes, curve) = match verifying_ec_key_material(scope, key) {
                Ok(material) => material,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            let (signature, data) = verification_inputs!();
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                spawn_webcrypto_bool_task(handle, completion_tx, move || {
                    ecdsa_verify(&key_bytes, curve, hash, &data, &signature)
                });
                return;
            }
            match ecdsa_verify(&key_bytes, curve, hash, &data, &signature) {
                Ok(verified) => verified,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            }
        }
        WebCryptoKeyAlgorithm::Ed25519 | WebCryptoKeyAlgorithm::Ed448 => {
            let curve = match required_okp_curve_for_algorithm_rejection(algorithm) {
                Ok(curve) => curve,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            let key_bytes = match verifying_okp_key_material(scope, key, algorithm) {
                Ok(bytes) => bytes,
                Err(rejection) => {
                    promise.reject_webcrypto(scope, rejection);
                    return;
                }
            };
            let (signature, data) = verification_inputs!();
            if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
                spawn_webcrypto_bool_task(handle, completion_tx, move || {
                    eddsa_verify(curve, &key_bytes, &data, &signature)
                });
                return;
            }
            match eddsa_verify(curve, &key_bytes, &data, &signature) {
                Ok(verified) => verified,
                Err(error) => {
                    promise.reject_webcrypto(scope, WebCryptoRejection::from(error));
                    return;
                }
            }
        }
        _ => {
            promise.reject_webcrypto(scope, WebCryptoRejection::unsupported(webcrypto_algorithm_display_name(algorithm), "verify"));
            return;
        }
    };
    promise.resolve(scope, v8::Boolean::new(scope, verified).into());
}

pub(crate) fn crypto_subtle_get_public_key_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !subtle_crypto_receiver_is_valid(scope, &args, &mut rv) {
        return;
    }
    let Ok(key) = subtle_crypto_key_arg(scope, &args, 0) else {
        set_rejected_webcrypto_promise(scope, &mut rv, WebCryptoRejection::key_argument(0));
        return;
    };
    let usages = match subtle_key_usages_arg(scope, &args, 1, "SubtleCrypto.getPublicKey") {
        Ok(value) => value,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    let Some(key_type) = crypto_key_kind(scope, key) else {
        set_rejected_webcrypto_promise(scope, &mut rv, WebCryptoRejection::Type);
        return;
    };
    let Some(algorithm) = crypto_key_algorithm_name(scope, key)
        .and_then(|name| name.parse::<WebCryptoKeyAlgorithm>().ok())
    else {
        set_rejected_webcrypto_promise(scope, &mut rv, WebCryptoRejection::NotSupported);
        return;
    };
    if !get_public_key_algorithm_is_supported(algorithm) {
        let rejection = WebCryptoRejection::NotSupported.argument("getPublicKey can only be called with keys from an asymmetric algorithm");
        set_rejected_webcrypto_promise(scope, &mut rv, rejection);
        return;
    }
    if key_type != "private" {
        let rejection = WebCryptoRejection::InvalidAccess.argument("getPublicKey can only be called with a private key");
        set_rejected_webcrypto_promise(scope, &mut rv, rejection);
        return;
    }
    if !key_usages_are_valid(algorithm, "public", &usages) {
        set_rejected_webcrypto_promise(scope, &mut rv, usages_rejection(algorithm, "public", &usages));
        return;
    }
    let Some(private_key) = crypto_key_clone_payload_from_object(scope, key) else {
        set_rejected_webcrypto_promise(scope, &mut rv, WebCryptoRejection::Type);
        return;
    };

    let Some(promise) = PendingCryptoPromise::new(scope, &mut rv) else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    if let Some((handle, completion_tx)) = register_webcrypto_task(scope, &promise) {
        spawn_webcrypto_key_task(handle, completion_tx, move || {
            public_key_payload_from_private_payload(private_key, algorithm, usages)
        });
        return;
    }

    match public_key_payload_from_private_payload(private_key, algorithm, usages) {
        Ok(payload) => resolve_crypto_key_payload(scope, &promise, payload),
        Err(rejection) => promise.reject_webcrypto(scope, rejection),
    }
}

pub(crate) fn public_key_payload_from_private_payload(
    mut private_key: CryptoKeyClonePayload,
    algorithm: WebCryptoKeyAlgorithm,
    usages: Vec<String>,
) -> Result<CryptoKeyClonePayload, WebCryptoRejection> {
    let public_key = match algorithm {
        WebCryptoKeyAlgorithm::RsaOaep
        | WebCryptoKeyAlgorithm::RsaPss
        | WebCryptoKeyAlgorithm::RsassaPkcs1V15 => {
            rsa_public_key_from_private(&private_key.key_bytes).map_err(WebCryptoRejection::from)?
        }
        WebCryptoKeyAlgorithm::Ecdh | WebCryptoKeyAlgorithm::Ecdsa => {
            let curve = private_key
                .algorithm
                .named_curve
                .as_deref()
                .ok_or(WebCryptoRejection::Type)
                .and_then(|curve| parse_ec_named_curve(curve).ok_or(WebCryptoRejection::Type))?;
            ec_public_key_from_private(&private_key.key_bytes, curve)
                .map_err(WebCryptoRejection::from)?
        }
        WebCryptoKeyAlgorithm::Ed25519 | WebCryptoKeyAlgorithm::Ed448 => {
            let curve = required_okp_curve_for_algorithm_rejection(algorithm)?;
            okp_public_key_from_private(curve, &private_key.key_bytes)
                .map_err(WebCryptoRejection::from)?
        }
        WebCryptoKeyAlgorithm::X25519 => {
            let private_bytes = <[u8; 32]>::try_from(private_key.key_bytes.as_slice())
                .map_err(|_| WebCryptoRejection::Type)?;
            x25519_public_key_from_private(&private_bytes)
                .map(|public_key| public_key.to_vec())
                .map_err(WebCryptoRejection::from)?
        }
        WebCryptoKeyAlgorithm::X448 => {
            okp_public_key_from_private(WebCryptoOkpCurve::X448, &private_key.key_bytes)
                .map_err(WebCryptoRejection::from)?
        }
        _ => return Err(WebCryptoRejection::NotSupported),
    };
    private_key.key_type = "public".to_owned();
    private_key.extractable = true;
    private_key.usages = usages;
    private_key.key_bytes = public_key;
    Ok(private_key)
}

pub(crate) fn get_public_key_algorithm_is_supported(algorithm: WebCryptoKeyAlgorithm) -> bool {
    matches!(
        algorithm,
        WebCryptoKeyAlgorithm::RsaOaep
            | WebCryptoKeyAlgorithm::RsaPss
            | WebCryptoKeyAlgorithm::RsassaPkcs1V15
            | WebCryptoKeyAlgorithm::Ecdh
            | WebCryptoKeyAlgorithm::Ecdsa
            | WebCryptoKeyAlgorithm::Ed25519
            | WebCryptoKeyAlgorithm::Ed448
            | WebCryptoKeyAlgorithm::X25519
            | WebCryptoKeyAlgorithm::X448
    )
}
