use crate::context_bootstrap::bound_dom_time_millis;
use moli_webapi_declare::v8;

/// `performance.now()`；参数为原生方法回调，写回按身份步长收敛的毫秒数。Window 也绑有原点，非 Performance 的 receiver 由接口声明的品牌检查先行拒绝。
pub(in crate::context_bootstrap) fn performance_now_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(now) = bound_dom_time_millis(scope, args.this()) else { crate::util::throw_type_error(scope, "Illegal invocation"); return; };
    rv.set_double(now);
}
