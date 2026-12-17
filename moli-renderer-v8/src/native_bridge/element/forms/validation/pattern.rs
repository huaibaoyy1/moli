//! 表单 `pattern` 约束校验的正则编译与匹配。
//!
//! 全部通过 [`moli_v8_util::NativeRegExp`] 在隔离 Context 中进行（上游 `3946a7aa59`）：页面改写 `RegExp.prototype.exec`
//! 不能左右 `checkValidity()`，匹配不更新页面的 `RegExp.$1`，并有回溯上限。S220 曾在页面全局对象上按 Realm 缓存已编译的
//! RegExp，但那些对象属于页面 Realm，与隔离匹配冲突；上游最终方案同样去掉了缓存，V8 自身按 Context 缓存正则编译结果。

use moli_v8_util::NativeRegExp;

use crate::util::v8_string;

/// 按 V8 的 Unicode Sets 语法检查独立模式 `pattern`。有效返回 `Some(())`，无效或无法编译返回 `None`；不向页面抛异常。
pub(crate) fn v8_pattern_is_usable(scope: &mut v8::PinScope<'_, '_>, pattern: &str) -> Option<()> {
    let source = v8_string(scope, pattern)?;
    NativeRegExp::new(scope, source, v8::RegExpCreationFlags::UNICODE_SETS).map(|_| ())
}

/// 编译 HTML `pattern` 的完整匹配形式 `^(?:pattern)$`。
///
/// 先独立校验原始 `pattern`，避免包装后让非法模式（例如不配对的括号）变得合法。无效模式返回 `None`，
/// 按 HTML 规范此时不做 pattern 校验。
pub(super) fn compile_html_pattern<'s>(scope: &mut v8::PinScope<'s, '_>, pattern: &str) -> Option<NativeRegExp<'s>> {
    v8_pattern_is_usable(scope, pattern)?;
    let anchored = v8_string(scope, &format!("^(?:{pattern})$"))?;
    NativeRegExp::new(scope, anchored, v8::RegExpCreationFlags::UNICODE_SETS)
}

/// 判断 `value` 是否未被 `pattern` 完整匹配。回溯达到上限按不匹配处理；执行异常时沿用 HTML 校验的忽略行为（返回 false）。
pub(super) fn mismatches(scope: &mut v8::PinScope<'_, '_>, pattern: &NativeRegExp<'_>, value: &str) -> bool {
    v8_string(scope, value)
        .and_then(|subject| pattern.is_match(scope, subject))
        .is_some_and(|matched| !matched)
}
