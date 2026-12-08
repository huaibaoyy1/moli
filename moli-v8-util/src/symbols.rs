use v8::{Local, Object, PinScope, Private, PropertyAttribute, Symbol};

use crate::strings::{v8_string, v8str};

pub fn define_symbol_to_string_tag(
    scope: &mut PinScope<'_, '_>,
    object: Local<'_, Object>,
    tag: &str,
    attributes: PropertyAttribute,
) {
    let Some(tag) = v8_string(scope, tag) else {
        return;
    };
    let _ = object.define_own_property(
        scope,
        Symbol::get_to_string_tag(scope).into(),
        tag.into(),
        attributes,
    );
}

pub fn define_static_symbol_to_string_tag(
    scope: &mut PinScope<'_, '_>,
    object: Local<'_, Object>,
    tag: &'static str,
    attributes: PropertyAttribute,
) {
    let _ = object.define_own_property(
        scope,
        Symbol::get_to_string_tag(scope).into(),
        v8str(scope, tag).into(),
        attributes,
    );
}

pub fn set_symbol_to_string_tag(
    scope: &mut PinScope<'_, '_>,
    object: Local<'_, Object>,
    tag: &str,
) {
    define_symbol_to_string_tag(scope, object, tag, PropertyAttribute::DONT_ENUM);
}

/// 在 `scope` 的 isolate 中按 `name` 获取私有槽键。字符串创建失败时返回 `None`，不抛出 JS 异常。
/// 键名在同一 isolate 的 Realm 间共享，调用方须保证槽名不会冲突。
pub fn private_key<'s>(scope: &mut PinScope<'s, '_>, name: &str) -> Option<Local<'s, Private>> {
    // `Private::for_api` 会内部化键名，直接使用规范字符串可避免反复分配和计算哈希。
    let name = v8::String::new_from_utf8(scope, name.as_bytes(), v8::NewStringType::Internalized)?;
    Some(Private::for_api(scope, Some(name)))
}

pub fn set_private_value(
    scope: &mut PinScope<'_, '_>,
    object: Local<'_, Object>,
    slot: &str,
    value: Local<'_, v8::Value>,
) {
    let Some(key) = private_key(scope, slot) else {
        return;
    };
    let _ = object.set_private(scope, key, value);
}

pub fn get_private_value<'s>(
    scope: &mut PinScope<'s, '_>,
    object: Local<'s, Object>,
    slot: &str,
) -> Option<Local<'s, v8::Value>> {
    let key = private_key(scope, slot)?;
    let value = object.get_private(scope, key)?;
    if value.is_undefined() {
        None
    } else {
        Some(value)
    }
}

pub fn get_private_object<'s>(
    scope: &mut PinScope<'s, '_>,
    object: Local<'s, Object>,
    slot: &str,
) -> Option<Local<'s, Object>> {
    get_private_value(scope, object, slot).and_then(|value| Local::<Object>::try_from(value).ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use moli_v8_test_util::ensure_v8;
    use std::pin::pin;

    #[test]
    fn internalized_slot_names_preserve_private_symbols_across_contexts() {
        ensure_v8();
        let mut isolate = v8::Isolate::new(v8::CreateParams::default());
        let scope = pin!(v8::HandleScope::new(&mut isolate));
        let scope = &mut scope.init();
        let first = v8::Context::new(scope, Default::default());
        let second = v8::Context::new(scope, Default::default());
        let scope = &mut v8::ContextScope::new(scope, first);
        for name in ["", "__moliDetachedNativeHandle", "slot\0雪🙂"] {
            let object = Object::new(scope);
            let text = v8_string(scope, name).unwrap();
            let key = Private::for_api(scope, Some(text));
            let value = v8::Number::new(scope, 7.0);
            assert_eq!(object.set_private(scope, key, value.into()), Some(true));
            assert!(object.get(scope, text.into()).unwrap().is_undefined());
            let scope = &mut v8::ContextScope::new(scope, second);
            assert_eq!(private_key(scope, name), Some(key));
            assert_eq!(
                get_private_value(scope, object, name).and_then(|value| value.number_value(scope)),
                Some(7.0)
            );
        }
    }
}
