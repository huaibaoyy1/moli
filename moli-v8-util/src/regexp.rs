//! 宿主内部用的正则表达式（上游 `3946a7aa59` + `a0617d37b5`）。
//!
//! 在一个不含页面对象的独立 Context 里编译和执行，并设每次执行的回溯上限（与 Blink ScriptRegexp 相同的 1,000,000）。
//! 这样页面改写 `RegExp`/`RegExp.prototype.exec` 不会影响宿主匹配，匹配也不会改动页面 Realm 的 `RegExp.$1` 等旧式静态属性；
//! `(a+)+$` 这类灾难性回溯在达到上限后按“不匹配”返回，不会卡住页面线程。

use v8::{Context, Global, Local, PinScope, RegExp, RegExpCreationFlags};

// Blink's ScriptRegexp uses the same budget for user-agent regular expressions.
const NATIVE_REGEXP_BACKTRACK_LIMIT: u32 = 1_000_000;

struct NativeRegExpContext(Global<Context>);

fn native_regexp_context<'s>(scope: &mut PinScope<'s, '_>) -> Local<'s, Context> {
    if let Some(context) = scope.get_slot::<NativeRegExpContext>() {
        return Local::new(scope, &context.0);
    }
    // This context contains no author objects. Keeping it in an isolate slot
    // shares it across host matches without retaining a page's realm graph.
    let context = Context::new(scope, Default::default());
    let retained = Global::new(scope, context);
    scope.set_slot(NativeRegExpContext(retained));
    context
}

/// A bounded user-agent regular expression, isolated from author intrinsics
/// and the observable legacy RegExp statics of every author realm.
pub struct NativeRegExp<'s> {
    context: Local<'s, Context>,
    regexp: Local<'s, RegExp>,
}

impl<'s> NativeRegExp<'s> {
    /// Compile without exposing syntax errors to the surrounding script.
    pub fn new(
        scope: &mut PinScope<'s, '_>,
        pattern: Local<v8::String>,
        flags: RegExpCreationFlags,
    ) -> Option<Self> {
        let context = native_regexp_context(scope);
        let scope = &mut v8::ContextScope::new(scope, context);
        let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
        let mut scope = try_catch.init();
        let regexp =
            RegExp::new_with_backtrack_limit(&scope, pattern, flags, NATIVE_REGEXP_BACKTRACK_LIMIT);
        if regexp.is_none() {
            scope.reset();
        }
        regexp.map(|regexp| Self { context, regexp })
    }

    /// `Some(false)` includes exhausted backtracking budgets. `None` indicates
    /// an exceptional execution failure, distinct from a failed match.
    pub fn is_match(
        &self,
        scope: &mut PinScope<'_, '_>,
        subject: Local<v8::String>,
    ) -> Option<bool> {
        let scope = &mut v8::ContextScope::new(scope, self.context);
        let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
        let mut scope = try_catch.init();
        let result = self.regexp.exec(&scope, subject);
        if result.is_none() {
            scope.reset();
        }
        result.map(|value| !value.is_null())
    }

    /// 已编译的正则；调用方要跨调用保留时存它，再用 [`Self::from_regexp`] 取回。
    pub fn regexp(&self) -> Local<'s, RegExp> { self.regexp }

    /// `regexp` 必须来自 [`Self::regexp`]，这样它才属于隔离 Context。
    pub fn from_regexp(scope: &mut PinScope<'s, '_>, regexp: Local<'s, RegExp>) -> Self {
        Self { context: native_regexp_context(scope), regexp }
    }

    /// 匹配并返回前 `count` 个捕获组，未参与匹配的组为 `None`；不匹配、回溯超限或执行出错都返回 `None`。
    pub fn captures(&self, scope: &mut PinScope<'_, '_>, subject: Local<v8::String>, count: u32) -> Option<Vec<Option<String>>> {
        let scope = &mut v8::ContextScope::new(scope, self.context);
        let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
        let mut scope = try_catch.init();
        let Some(result) = self.regexp.exec(&scope, subject) else {
            scope.reset();
            return None;
        };
        if result.is_null() { return None; }
        Some((1..=count).map(|index| result.get_index(&scope, index).filter(|value| value.is_string()).map(|value| value.to_rust_string_lossy(&scope))).collect())
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;

    use super::*;

    fn eval<'s>(scope: &mut PinScope<'s, '_>, source: &str) -> Local<'s, v8::Value> {
        let source = v8::String::new(scope, source).unwrap();
        v8::Script::compile(scope, source, None)
            .unwrap()
            .run(scope)
            .unwrap()
    }

    #[test]
    fn native_regexp_does_not_read_author_intrinsics_or_change_realm_statics() {
        moli_v8_test_util::ensure_v8();
        let mut isolate = v8::Isolate::new(v8::CreateParams::default());
        let scope = pin!(v8::HandleScope::new(&mut isolate));
        let scope = &mut scope.init();
        let contexts = [
            Context::new(scope, Default::default()),
            Context::new(scope, Default::default()),
        ];
        for context in contexts {
            let scope = &mut v8::ContextScope::new(scope, context);
            eval(
                scope,
                r#"
                globalThis.originalRegExp = RegExp;
                /(sentinel)/.exec('sentinel');
                RegExp.prototype.exec = () => { throw new Error('author exec'); };
                Object.defineProperty(globalThis, 'RegExp', {
                  get() { throw new Error('author RegExp'); }
                });
                "#,
            );
            let source = v8::String::new(scope, "(different)").unwrap();
            let subject = v8::String::new(scope, "different").unwrap();
            let regexp =
                NativeRegExp::new(scope, source, RegExpCreationFlags::UNICODE_SETS).unwrap();
            assert_eq!(regexp.is_match(scope, subject), Some(true));
            assert_eq!(scope.get_current_context(), context);
            assert!(eval(scope, "originalRegExp.$1 === 'sentinel'").is_true());
        }
    }
}
