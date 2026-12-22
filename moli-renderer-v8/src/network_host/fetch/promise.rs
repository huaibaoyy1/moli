use super::*;

/// 网络失败时页面看到的统一文案；具体原因只写入网络记录与日志，与浏览器一致。
pub(crate) const FAILED_TO_FETCH: &str = "Failed to fetch";

pub(super) fn make_rejected_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    message: &str,
) -> v8::Local<'s, v8::Promise> {
    let resolver = v8::PromiseResolver::new(scope).expect("resolver");
    let promise = resolver.get_promise(scope);
    if let Some(message) = v8_string(scope, message) {
        let exception = moli_v8_util::type_error(scope, message);
        resolver.reject(scope, exception);
    } else {
        resolver.reject(scope, v8::undefined(scope).into());
    }
    promise
}

pub(super) fn make_rejected_promise_with_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    reason: v8::Local<'s, v8::Value>,
) -> v8::Local<'s, v8::Promise> {
    let resolver = v8::PromiseResolver::new(scope).expect("resolver");
    let promise = resolver.get_promise(scope);
    let _ = resolver.reject(scope, reason);
    promise
}
