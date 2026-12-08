use super::*;

/// 为尚未实现的 SubtleCrypto Promise API 保持浏览器可观察的返回形态。
///
/// # 参数
/// - `scope`：当前 V8 作用域。
/// - `args`：调用参数与 receiver；stub 不读取参数。
/// - `rv`：用于返回已兑现 Promise 或非法 receiver 的 rejected Promise。
/// # 返回
/// 无返回值；有效 receiver 得到兑现为 `undefined` 的 Promise。
/// # 错误
/// 非法 receiver 通过 rejected Promise 报告 TypeError，不同步抛出。
/// # 调用注意事项
/// 仅用于异步 SubtleCrypto surface；不要用于同步 WebIDL 成员。
pub(crate) fn crypto_subtle_promise_stub_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !subtle_crypto_receiver_is_valid(scope, &args, &mut rv) {
        return;
    }
    let Some(promise) = PendingCryptoPromise::new(scope, &mut rv) else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    promise.resolve(scope, v8::undefined(scope).into());
}
