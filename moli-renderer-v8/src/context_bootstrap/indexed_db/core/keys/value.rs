use super::*;
use crate::webidl;

pub(in crate::context_bootstrap::indexed_db) fn parse_idb_key(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> std::result::Result<Option<Key>, &'static str> {
    parse_idb_key_with_depth(scope, value, 0)
}

/// 不合法主键的统一报错。
const INVALID_KEY: &str = "The parameter is not a valid key.";

fn parse_idb_key_with_depth(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
    depth: usize,
) -> std::result::Result<Option<Key>, &'static str> {
    if value.is_undefined() {
        return Ok(None);
    }
    // 自引用数组也由层数上限拦下。
    if depth > 64 {
        return Err(INVALID_KEY);
    }
    if value.is_string() {
        return Ok(Some(Key::String(value.to_rust_string_lossy(scope))));
    }
    if value.is_number() {
        let number = value.number_value(scope).ok_or(INVALID_KEY)?;
        return Key::from_number(number).map(Some).ok_or(INVALID_KEY);
    }
    if let Ok(date) = v8::Local::<v8::Date>::try_from(value) {
        return Key::from_date(date.value_of()).map(Some).ok_or(INVALID_KEY);
    }
    let buffer = match v8::Local::<v8::ArrayBufferView>::try_from(value) {
        Ok(view) => view.buffer(scope),
        Err(_) => v8::Local::<v8::ArrayBuffer>::try_from(value).ok(),
    };
    if buffer.is_some_and(|buffer| buffer.was_detached()) {
        return Err(INVALID_KEY);
    }
    if let Some(bytes) = crate::blob::buffer_source_bytes_from_value(scope, value) {
        return Ok(Some(Key::Binary(bytes)));
    }
    if let Ok(array) = v8::Local::<v8::Array>::try_from(value) {
        let mut keys = Vec::with_capacity((array.length() as usize).min(1024));
        for index in 0..array.length() {
            let entry = array.get_index(scope, index).ok_or(INVALID_KEY)?;
            let key = parse_idb_key_with_depth(scope, entry, depth + 1)?.ok_or(INVALID_KEY)?;
            keys.push(key);
        }
        return Ok(Some(Key::Array(keys)));
    }
    Err(INVALID_KEY)
}

pub(in crate::context_bootstrap::indexed_db) fn compare_idb_keys(left: &Key, right: &Key) -> i32 {
    match left.cmp(right) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

pub(in crate::context_bootstrap::indexed_db) fn key_to_js_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: &Key,
) -> v8::Local<'s, v8::Value> {
    match key {
        Key::String(value) => v8_string(scope, value)
            .map(Into::into)
            .unwrap_or_else(|| v8::undefined(scope).into()),
        Key::Integer(value) => v8::Number::new(scope, *value as f64).into(),
        Key::Number(bits) => v8::Number::new(scope, f64::from_bits(*bits)).into(),
        Key::Date(bits) => v8::Date::new(scope, f64::from_bits(*bits))
            .map(Into::into)
            .unwrap_or_else(|| v8::undefined(scope).into()),
        Key::Binary(bytes) => {
            let store = v8::ArrayBuffer::new_backing_store_from_vec(bytes.clone()).make_shared();
            v8::ArrayBuffer::with_backing_store(scope, &store).into()
        }
        Key::Array(values) => {
            let values = values
                .iter()
                .map(|value| key_to_js_value(scope, value))
                .collect::<Vec<_>>();
            let array = crate::util::serialize_v8_array(scope, values.as_slice())
                .unwrap_or_else(|| v8::Array::new(scope, 0));
            array.into()
        }
    }
}

pub(in crate::context_bootstrap::indexed_db) fn parse_optional_count<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    operation_name: &'static str,
) -> std::result::Result<Option<usize>, webidl::WebIdlError> {
    if value.is_undefined() {
        return Ok(None);
    }
    let context = webidl::Context::argument(operation_name, 2);
    webidl::convert::<webidl::EnforceRangeUnsignedLong>(scope, value, context)
        .map(|count| Some(count.0 as usize))
}
