//! `put`、`add` 建立请求之前对主键的同步检查。
use super::extraction::value_at_string_key_path;
use super::*;

const INVALID_KEY: &str = "The parameter is not a valid key.";
const IN_LINE_KEY_GIVEN: &str =
    "The object store uses in-line keys and the key parameter was provided.";
const OUT_OF_LINE_KEY_MISSING: &str = "The object store uses out-of-line keys and has no key generator and the key parameter was not provided.";
const KEY_PATH_NO_VALUE: &str = "Evaluating the object store's key path did not yield a value.";
const KEY_PATH_INVALID_KEY: &str =
    "Evaluating the object store's key path yielded a value that is not a valid key.";
pub(super) const GENERATED_KEY_NOT_INSERTED: &str =
    "A generated key could not be inserted into the value.";

/// 检查写入用的主键；不合要求时抛出 `DataError` 并返回 `false`。`key` 为 `undefined` 表示未传。
pub(in crate::context_bootstrap::indexed_db) fn require_write_key<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    store: v8::Local<'s, v8::Object>,
    value: v8::Local<'s, v8::Value>,
    key: v8::Local<'s, v8::Value>,
) -> bool {
    let Some(message) = write_key_problem(scope, store, value, key) else {
        return true;
    };
    crate::context_bootstrap::throw_dom_exception_value(scope, message, "DataError");
    false
}

fn write_key_problem<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    store: v8::Local<'s, v8::Object>,
    value: v8::Local<'s, v8::Value>,
    key: v8::Local<'s, v8::Value>,
) -> Option<&'static str> {
    let info = indexed_db_object_store_metadata(scope, store)?.info().clone();
    let Some(key_path) = info.key_path else {
        return match parse_idb_key(scope, key) {
            Err(_) => Some(INVALID_KEY),
            Ok(None) if !info.auto_increment => Some(OUT_OF_LINE_KEY_MISSING),
            Ok(_) => None,
        };
    };
    if !key.is_undefined() {
        return Some(IN_LINE_KEY_GIVEN);
    }
    let paths = match &key_path {
        KeyPath::String(path) => std::slice::from_ref(path),
        KeyPath::Sequence(paths) => paths.as_slice(),
    };
    for path in paths {
        let found = value_at_string_key_path(scope, value, path);
        match found.map_or(Ok(None), |found| parse_idb_key(scope, found)) {
            Ok(Some(_)) => {}
            Err(_) => return Some(KEY_PATH_INVALID_KEY),
            Ok(None) if !info.auto_increment => return Some(KEY_PATH_NO_VALUE),
            Ok(None) => {
                return (!generated_key_fits(scope, value, path))
                    .then_some(GENERATED_KEY_NOT_INSERTED);
            }
        }
    }
    None
}

/// 生成的主键能否写进 `value` 的 `path`：沿途每一段要么是对象，要么尚不存在。
fn generated_key_fits<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    path: &str,
) -> bool {
    let mut current = value;
    let mut segments = path.split('.').peekable();
    while let Some(segment) = segments.next() {
        let Ok(object) = v8::Local::<v8::Object>::try_from(current) else {
            return false;
        };
        if segments.peek().is_none() {
            return true;
        }
        let Some(next) = v8_string(scope, segment).and_then(|key| object.get(scope, key.into()))
        else {
            return false;
        };
        if next.is_undefined() {
            return true;
        }
        current = next;
    }
    false
}
