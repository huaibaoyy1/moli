pub(crate) fn unix_epoch_millis() -> f64 {
    moli_v8_platform::current_clock().map_or_else(moli_time::unix_epoch_millis, |clock| clock.now_epoch_millis())
}

pub(crate) const PERFORMANCE_MONOTONIC_ORIGIN_SLOT: &str = "__moliPerformanceMonotonicOrigin";
pub(crate) const PERFORMANCE_ISOLATED_CAPABILITY_SLOT: &str = "__moliPerformanceIsolatedCapability";

/// 无参数；捕获当前Page逻辑出生双坐标，无Page时用真实单调钟，不从epoch反推精度。
pub(crate) fn performance_time_origin_now() -> moli_time::PerformanceTimeOrigin {
    moli_v8_platform::current_clock().map_or_else(moli_time::PerformanceTimeOrigin::now, |clock| clock.performance_time_origin())
}

/// 为标准对象保存精确单调原点；参数为作用域、原生owner及出生双坐标，无公开属性、返回值或错误。
pub(crate) fn bind_performance_monotonic_origin<'s>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>, origin: moli_time::PerformanceTimeOrigin) {
    let value = v8::BigInt::new_from_i64(scope, origin.monotonic_micros());
    crate::util::set_private_value(scope, owner, PERFORMANCE_MONOTONIC_ORIGIN_SLOT, value.into());
}

/// 在同Realm的Window与Performance间复制私有原点；参数为作用域和源/目标，无公开属性或错误，缺失源时不伪造epoch坐标。
pub(crate) fn copy_performance_monotonic_origin<'s>(scope: &mut v8::PinScope<'s, '_>, source: v8::Local<'s, v8::Object>, target: v8::Local<'s, v8::Object>) {
    if let Some(value) = crate::util::get_private_value(scope, source, PERFORMANCE_MONOTONIC_ORIGIN_SLOT) {
        crate::util::set_private_value(scope, target, PERFORMANCE_MONOTONIC_ORIGIN_SLOT, value);
    }
}

/// 读取owner所属Realm真实隔离能力；参数为作用域和原生owner，返回布尔，无JS全局属性读取或外部IO。
fn isolated_capability<'s>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>) -> bool {
    if let Some(value) = crate::util::get_private_value(scope, owner, PERFORMANCE_ISOLATED_CAPABILITY_SLOT).filter(|value| value.is_boolean()) { return value.boolean_value(scope); }
    let Some(context) = owner.get_creation_context(scope) else { return false; };
    let scope = &mut v8::ContextScope::new(scope, context);
    let global = context.global(scope);
    let Some(host_ptr) = crate::util::context_host_ptr_from_global_bridge(scope) else { return false; };
    let host = unsafe { &*host_ptr };
    super::super::window_accessors::window_child_context_handle(scope, global)
        .and_then(|handle| host.child_browsing_context_policy_container_snapshot(handle))
        .map_or_else(|| host.cross_origin_isolated(), |policy| policy.cross_origin_isolated)
}

/// 为已按原策略完成创建的Performance保存隔离能力；参数为作用域和原生实例，返回空，无公开属性或错误，避免热路径查询可变host。
pub(crate) fn cache_performance_isolated_capability<'s>(scope: &mut v8::PinScope<'s, '_>, performance: v8::Local<'s, v8::Object>) {
    let value = isolated_capability(scope, performance);
    let value = v8::Boolean::new(scope, value);
    crate::util::set_private_value(scope, performance, PERFORMANCE_ISOLATED_CAPABILITY_SLOT, value.into());
}

/// 计算对页面公开的timeOrigin；参数为作用域、原生owner及原始epoch毫秒，按owner隔离能力收敛后返回，无副作用或错误。
pub(crate) fn coarsened_time_origin_millis<'s>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>, epoch_millis: f64) -> f64 {
    moli_time::coarsened_epoch_millis(epoch_millis, isolated_capability(scope, owner))
}

/// 读取owner的单调出生微秒；参数为作用域和Window/Performance，未绑定原点时返回None，无副作用。
fn monotonic_origin_micros<'s>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>) -> Option<i64> {
    crate::util::get_private_value(scope, owner, PERFORMANCE_MONOTONIC_ORIGIN_SLOT)
        .and_then(|value| v8::Local::<v8::BigInt>::try_from(value).ok()).map(|value| value.i64_value().0)
}

/// 将相对原点的原始毫秒换成与now同一算法的DOM时间；参数为作用域、owner及偏移毫秒，返回非负毫秒，缺少原点返回0。
pub(crate) fn dom_time_at_offset_millis<'s>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>, offset_millis: f64) -> f64 {
    let Some(origin) = monotonic_origin_micros(scope, owner) else { return 0.0; };
    moli_time::dom_time_from_monotonic_micros(origin.saturating_add((offset_millis * 1000.0).round() as i64), origin, isolated_capability(scope, owner))
}

/// 读取当前 isolate 所属时钟的单调微秒；参数为作用域，返回逻辑时间，未安装时钟时用真实单调钟，无错误。
fn current_monotonic_micros(scope: &v8::PinScope<'_, '_>) -> i64 {
    moli_v8_platform::isolate_clock(scope).map_or_else(moli_time::monotonic_clock_micros, |clock| clock.now_monotonic_micros())
}

/// 按原生owner的精确出生坐标计算DOM时间；参数为作用域和Window/Performance，返回非负毫秒，未绑定原点时返回None，不回退epoch差值。
///
/// 只有真实 Window/Performance 绑定过原点，`performance.now()` 以 None 判定非法 receiver，不必另查一次品牌槽。
pub(crate) fn bound_dom_time_millis<'s>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>) -> Option<f64> {
    let origin = monotonic_origin_micros(scope, owner)?;
    let now = current_monotonic_micros(scope);
    Some(moli_time::dom_time_from_monotonic_micros(now, origin, isolated_capability(scope, owner)))
}

/// 同 [`bound_dom_time_millis`]，缺少原点时返回 0；供内部计时使用。
pub(crate) fn dom_time_since_origin_millis<'s>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>) -> f64 {
    bound_dom_time_millis(scope, owner).unwrap_or_default()
}

/// 无其他参数；读取当前Realm的原生DOM时间，无JS全局属性读取，原点缺失返回0。
pub(crate) fn current_dom_time_millis(scope: &mut v8::PinScope<'_, '_>) -> f64 {
    let global = scope.get_current_context().global(scope);
    dom_time_since_origin_millis(scope, global)
}

/// 按owner原生能力计算剩余预算；参数为作用域、原生deadline对象及绝对单调µs期限，返回非负毫秒，无调度副作用。
pub(crate) fn dom_time_remaining_millis<'s>(scope: &mut v8::PinScope<'s, '_>, owner: v8::Local<'s, v8::Object>, deadline: i64) -> f64 {
    let now = current_monotonic_micros(scope);
    moli_time::coarsened_monotonic_millis(deadline.saturating_sub(now).max(0), isolated_capability(scope, owner))
}
