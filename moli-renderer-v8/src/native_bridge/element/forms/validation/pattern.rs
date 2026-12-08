use crate::util::{get_private_value, set_private_value, v8_string};

const CACHE_SLOT: &str = "__moliInputPatternCache";
const CACHE_CAPACITY: usize = 256;
const MAX_CACHED_PATTERN_BYTES: usize = 4096;

/// 按 V8 的 Unicode Sets 语法检查独立模式 `pattern`。有效返回 `Some(())`，无效或无法编译返回 `None`。
pub(crate) fn v8_pattern_is_usable(scope: &mut v8::PinScope<'_, '_>, pattern: &str) -> Option<()> {
    let source = v8_string(scope, pattern)?;
    compile(scope, source)?.map(|_| ())
}

/// 编译或复用当前 Realm 中的完整匹配模式。缺失时写入缓存，无效或无法分配时返回 `None`。
pub(super) fn compile_or_reuse_html_pattern<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    pattern: &str,
) -> Option<v8::Local<'s, v8::RegExp>> {
    let source = v8_string(scope, pattern)?;
    if pattern.len() > MAX_CACHED_PATTERN_BYTES {
        return compile_html_pattern(scope, source, pattern)?;
    }
    // 缓存由当前 V8 全局对象持有，Realm 回收时随它释放，也不会跟随节点跨文档移动。
    let global = scope.get_current_context().global(scope);
    let map = get_private_value(scope, global, CACHE_SLOT)
        .and_then(|value| v8::Local::<v8::Map>::try_from(value).ok())
        .unwrap_or_else(|| {
            let map = v8::Map::new(scope);
            set_private_value(scope, global, CACHE_SLOT, map.into());
            map
        });
    let cached = map.get(scope, source.into())?;
    if !cached.is_undefined() {
        return v8::Local::<v8::RegExp>::try_from(cached).ok();
    }
    let regexp = compile_html_pattern(scope, source, pattern)?;
    if map.size() >= CACHE_CAPACITY {
        map.clear();
    }
    let value = regexp.map_or_else(|| v8::null(scope).into(), v8::Local::<v8::Value>::from);
    let _ = map.set(scope, source.into(), value);
    regexp
}

/// 先独立校验 `source` 再将 `pattern` 加上锚点，避免包装让非法模式变得合法。
fn compile_html_pattern<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    source: v8::Local<'s, v8::String>,
    pattern: &str,
) -> Option<Option<v8::Local<'s, v8::RegExp>>> {
    if compile(scope, source)?.is_none() {
        return Some(None);
    }
    let anchored = v8_string(scope, &format!("^(?:{pattern})$"))?;
    compile(scope, anchored)
}

/// 编译原生 `source`。以 `Some(None)` 区分语法异常和无法继续的执行，后者不进入缓存。
fn compile<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    source: v8::Local<'s, v8::String>,
) -> Option<Option<v8::Local<'s, v8::RegExp>>> {
    let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
    let mut scope = try_catch.init();
    if let Some(regexp) = v8::RegExp::new(&scope, source, v8::RegExpCreationFlags::UNICODE_SETS) {
        return Some(Some(regexp));
    }
    if scope.has_caught() && scope.can_continue() {
        scope.reset();
        return Some(None);
    }
    None
}

/// 判断 `value` 是否未被 `regex` 完整匹配。无法获得结果时继续沿用 HTML 校验的忽略行为。
pub(super) fn mismatches(
    scope: &mut v8::PinScope<'_, '_>,
    regex: v8::Local<'_, v8::RegExp>,
    value: &str,
) -> bool {
    let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
    let mut scope = try_catch.init();
    let Some(subject) = v8_string(&scope, value) else {
        return false;
    };
    if let Some(result) = regex.exec(&scope, subject) {
        return result.is_null();
    }
    scope.reset();
    false
}

#[cfg(test)]
#[test]
fn form_pattern_cache_reuses_sources_and_releases_full_batches() {
    crate::ensure_v8_for_test();
    let mut isolate = v8::Isolate::new(Default::default());
    let scope = std::pin::pin!(v8::HandleScope::new(&mut isolate));
    let scope = &mut scope.init();
    let context = v8::Context::new(scope, Default::default());
    let scope = &mut v8::ContextScope::new(scope, context);
    let original = compile_or_reuse_html_pattern(scope, "abc").unwrap();
    assert!(original == compile_or_reuse_html_pattern(scope, "abc").unwrap());
    assert!(compile_or_reuse_html_pattern(scope, "[").is_none());
    for index in 0..CACHE_CAPACITY {
        assert!(compile_or_reuse_html_pattern(scope, &format!("pattern{index}")).is_some());
    }
    assert!(original != compile_or_reuse_html_pattern(scope, "abc").unwrap());
}
