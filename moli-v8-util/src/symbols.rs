use std::{
    cell::RefCell,
    collections::HashMap,
    hash::{BuildHasherDefault, Hasher},
};

use v8::{Local, Object, PinScope, Private, PropertyAttribute, Symbol};

use crate::strings::{v8_string, v8str};

/// 进程内固定短字符串表（私有槽名、接口名）使用的哈希。
///
/// 这些键由 Rust 声明决定、数量有限且不来自网页输入，不需要 SipHash 的抗碰撞能力。
/// 原生回调每次都会查表，因此按 8 字节一组混合；逐字节计算曾占 `performance.now()` 四分之一的时间。
#[derive(Clone, Copy, Default)]
pub struct ShortKeyHasher(u64);

impl Hasher for ShortKeyHasher {
    /// 折叠高位后返回；`HashMap` 用低位选桶，而乘法只向高位扩散。
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 32)
    }

    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            self.0 = (self.0.rotate_left(5) ^ u64::from_le_bytes(word)).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
    }
}

/// 使用 [`ShortKeyHasher`] 的 `HashMap` 构造器。
pub type ShortKeyBuildHasher = BuildHasherDefault<ShortKeyHasher>;

/// 每个 isolate 的私有槽键缓存：槽名 -> `Private::for_api` 结果。
///
/// `Private::for_api` 在 isolate 内对同名返回同一符号，缓存不改变语义；它省掉每次调用的
/// 键名内部化与注册表查找。条目随 isolate slot 一起释放。
#[derive(Default)]
struct PrivateKeyCache(RefCell<HashMap<Box<str>, v8::Global<Private>, ShortKeyBuildHasher>>);

/// 缓存条目上限。槽名应来自有限的静态集合；超过上限的新名字不再缓存，避免拼接出的动态名无限增长。
const PRIVATE_KEY_CACHE_LIMIT: usize = 4096;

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
///
/// 命中 isolate 级缓存时只做一次 Rust 哈希查表；未命中时按原方式内部化键名并调用
/// `Private::for_api`，再在未超过 [`PRIVATE_KEY_CACHE_LIMIT`] 时写入缓存。缓存借用期间不进入 JS。
pub fn private_key<'s>(scope: &mut PinScope<'s, '_>, name: &str) -> Option<Local<'s, Private>> {
    if let Some(cache) = scope.get_slot::<PrivateKeyCache>()
        && let Some(key) = cache.0.borrow().get(name)
    {
        return Some(Local::new(scope, key));
    }
    // `Private::for_api` 会内部化键名，直接使用规范字符串可避免反复分配和计算哈希。
    let text = v8::String::new_from_utf8(scope, name.as_bytes(), v8::NewStringType::Internalized)?;
    let key = Private::for_api(scope, Some(text));
    if scope.get_slot::<PrivateKeyCache>().is_none() {
        scope.set_slot(PrivateKeyCache::default());
    }
    if let Some(cache) = scope.get_slot::<PrivateKeyCache>() {
        let mut entries = cache.0.borrow_mut();
        if entries.len() < PRIVATE_KEY_CACHE_LIMIT {
            entries.insert(name.into(), v8::Global::new(scope, key));
        }
    }
    Some(key)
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

    /// 缓存命中与未命中返回同一私有符号，缓存只按名字收录一次。
    #[test]
    fn cached_private_keys_match_uncached_symbols() {
        ensure_v8();
        let mut isolate = v8::Isolate::new(v8::CreateParams::default());
        let scope = pin!(v8::HandleScope::new(&mut isolate));
        let scope = &mut scope.init();
        let context = v8::Context::new(scope, Default::default());
        let scope = &mut v8::ContextScope::new(scope, context);
        let first = private_key(scope, "__moliCacheProbe").unwrap();
        let second = private_key(scope, "__moliCacheProbe").unwrap();
        let text = v8_string(scope, "__moliCacheProbe").unwrap();
        assert_eq!(first, second);
        assert_eq!(first, Private::for_api(scope, Some(text)));
        assert_eq!(scope.get_slot::<PrivateKeyCache>().map(|cache| cache.0.borrow().len()), Some(1));
    }
}
