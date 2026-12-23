use crate::web_api_interfaces;
use std::ptr;

use moli_crypto::fill_secure_random;
use uuid::Builder as UuidBuilder;

use crate::native_bridge::throw_dom_exception;

use super::helpers::is_crypto_integer_typed_array;
use super::*;

pub(super) fn crypto_get_random_values_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::Crypto::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }

    let target = args.get(0);
    let Ok(view) = v8::Local::<v8::ArrayBufferView>::try_from(target) else {
        throw_type_error(
            scope,
            if args.length() == 0 { "1 argument required, but only 0 present." } else { "parameter 1 is not of type 'ArrayBufferView'." },
        );
        return;
    };
    let Some(backing_store) = view.get_backing_store() else {
        throw_type_error(
            scope,
            "crypto.getRandomValues requires a valid ArrayBufferView argument",
        );
        return;
    };
    if backing_store.is_shared() {
        throw_type_error(
            scope,
            "crypto.getRandomValues does not accept SharedArrayBuffer-backed views",
        );
        return;
    }

    if !is_crypto_integer_typed_array(target) {
        throw_dom_exception(
            scope,
            "TypeMismatchError",
            17,
            format!("The provided ArrayBufferView is of type '{}', which is not an integer array type.", crypto_view_type_name(target)),
        );
        return;
    }

    if view.byte_length() > 65_536 {
        // Crypto spec: throw QuotaExceededError DOMException (code 22) when
        // the buffer exceeds 65,536 bytes. WPT asserts the .code property
        // via assert_throws_dom, so a plain Error wouldn't satisfy.
        throw_dom_exception(
            scope,
            "QuotaExceededError",
            22,
            format!("The ArrayBufferView's byte length ({}) exceeds the number of bytes of entropy available via this API (65536).", view.byte_length()),
        );
        return;
    }

    let mut bytes = vec![0; view.byte_length()];
    if let Err(error) = fill_secure_random(&mut bytes) {
        throw_error_exception(scope, &format!("getRandomValues failed: {error}"));
        return;
    }

    let data = view.data();
    if !data.is_null() && !bytes.is_empty() {
        // TypedArray views expose writable contiguous backing storage, so
        // crypto.getRandomValues can fill the caller-provided buffer in place.
        unsafe {
            ptr::copy_nonoverlapping(bytes.as_ptr(), data.cast::<u8>(), bytes.len());
        }
    }

    rv.set(target);
}

/// 生成小写的第 4 版 UUID；系统随机源失败时返回错误。
pub(in crate::context_bootstrap) fn random_uuid() -> Result<String, impl std::fmt::Display> {
    let mut bytes = [0_u8; 16];
    fill_secure_random(&mut bytes).map(|_| UuidBuilder::from_random_bytes(bytes).into_uuid().to_string())
}

pub(super) fn crypto_random_uuid_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::Crypto::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }

    let uuid = match random_uuid() {
        Ok(uuid) => uuid,
        Err(error) => {
            throw_error_exception(scope, &format!("randomUUID failed: {error}"));
            return;
        }
    };

    if let Some(value) = v8_string(scope, &uuid) {
        rv.set(value.into());
    }
}

/// Chrome 报错中使用的视图类型名；参数为已确认是 ArrayBufferView 的值，返回静态文本，无错误。
fn crypto_view_type_name(value: v8::Local<'_, v8::Value>) -> &'static str {
    if value.is_float64_array() { "Float64" } else if value.is_float32_array() { "Float32" } else if value.is_data_view() { "DataView" } else { "Float16" }
}
