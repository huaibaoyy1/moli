use super::*;

/// `encapsulateBits` 与 `encapsulateKey`。
pub(crate) fn crypto_subtle_encapsulate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    reject_encapsulation(scope, &args, &mut rv, "encapsulate");
}

/// `decapsulateBits` 与 `decapsulateKey`，第三个参数为密文。
pub(crate) fn crypto_subtle_decapsulate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    reject_encapsulation(scope, &args, &mut rv, "decapsulate");
}

/// 按 Chrome 的检查顺序拒绝密钥封装。
///
/// shortcut: 没有 ML-KEM 后端，也就生成不出可用的密钥，因此所有调用都会在密钥检查前后被拒绝；
/// 接入后端时在密钥算法匹配后执行真实运算。
fn reject_encapsulation<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    operation: &'static str,
) {
    if !subtle_crypto_receiver_is_valid(scope, args, rv) {
        return;
    }
    let rejection = if subtle_crypto_key_arg(scope, args, 1).is_err() {
        WebCryptoRejection::key_argument(1)
    } else if operation == "decapsulate" && !buffer_source_value_is_acceptable(args.get(2)) {
        WebCryptoRejection::BufferArgument
    } else {
        match crypto_algorithm_name(scope, args.get(0)) {
            Ok(name) if matches!(name.as_str(), "ml-kem-768" | "ml-kem-1024") => {
                WebCryptoRejection::InvalidAccess.text("key.algorithm does not match that of operation")
            }
            Ok(name) => match key_algorithm(&name, operation) {
                Ok(algorithm) => WebCryptoRejection::unsupported(webcrypto_algorithm_display_name(algorithm), operation),
                Err(rejection) => rejection,
            },
            Err(rejection) => rejection,
        }
    };
    set_rejected_webcrypto_promise(scope, rv, rejection);
}
