use super::install::create_performance_object;
use crate::{
    context_bootstrap::{
        WindowLazySurface, ensure_window_lazy_surface_object,
        rematerialize_window_lazy_surface_if_cached, unix_epoch_millis,
    },
    util::{get_private_value, set_private_value, v8_string},
};
use anyhow::{Result, anyhow};

mod pending;

use pending::clear_pending_window_performance_state;
pub(super) use pending::{
    increment_pending_event_count, queue_pending_resource_entry,
    record_pending_dom_content_loaded_end, record_pending_dom_content_loaded_start,
    record_pending_load_end, record_pending_load_start, take_pending_event_counts,
    take_pending_lifecycle_timestamps, take_pending_resource_entries,
};

const WINDOW_PERFORMANCE_TIME_ORIGIN_SEED_SLOT: &str = "__moliWindowPerformanceTimeOriginSeed";
const WINDOW_PERFORMANCE_NAVIGATION_TYPE_SEED_SLOT: &str =
    "__moliWindowPerformanceNavigationTypeSeed";
const WINDOW_PERFORMANCE_NAVIGATION_RESPONSE_START_SEED_SLOT: &str =
    "__moliWindowPerformanceNavigationResponseStartSeed";
const WINDOW_PERFORMANCE_NAVIGATION_RESPONSE_END_SEED_SLOT: &str =
    "__moliWindowPerformanceNavigationResponseEndSeed";

pub(crate) fn bind_window_performance_seed<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    navigation_type: &str,
    time_origin: moli_time::PerformanceTimeOrigin,
) -> Result<()> {
    let relevant_context = window
        .get_creation_context(scope)
        .ok_or_else(|| anyhow!("Performance seed target has no creation context"))?;
    if relevant_context != scope.get_current_context() {
        let target_scope = &mut v8::ContextScope::new(scope, relevant_context);
        let target_window = relevant_context.global(target_scope);
        return bind_window_performance_seed_in_current_realm(
            target_scope,
            target_window,
            navigation_type,
            time_origin,
        );
    }
    let target_window = relevant_context.global(scope);
    bind_window_performance_seed_in_current_realm(
        scope,
        target_window,
        navigation_type,
        time_origin,
    )
}

/// 绑定主文档网络响应时间种子。
///
/// 参数为当前 Realm 的 Window 和可选响应边界；无返回值、无异常。
/// 该函数只写入原生私有槽，不能作为页面脚本公开状态或跨 Realm 共享入口。
pub(crate) fn bind_window_navigation_response_timing<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    timing: Option<crate::runtime::RendererNavigationResponseTiming>,
) {
    let clock_timing = moli_v8_platform::current_clock().and_then(|clock| clock.take_navigation_timing());
    let timing = timing.or_else(|| clock_timing.map(|timing| crate::runtime::RendererNavigationResponseTiming { response_start_millis: timing.response_start_millis, response_end_millis: timing.response_end_millis, response: timing.response }));
    let (start, end): (v8::Local<'_, v8::Value>, v8::Local<'_, v8::Value>) = match &timing {
        // 与 performance.now() 用同一算法收敛精度。
        Some(timing) => {
            let start = crate::context_bootstrap::dom_time_at_offset_millis(scope, window, timing.response_start_millis);
            let end = crate::context_bootstrap::dom_time_at_offset_millis(scope, window, timing.response_end_millis);
            (v8::Number::new(scope, start).into(), v8::Number::new(scope, end).into())
        }
        None => (v8::undefined(scope).into(), v8::undefined(scope).into()),
    };
    set_private_value(scope, window, WINDOW_PERFORMANCE_NAVIGATION_RESPONSE_START_SEED_SLOT, start);
    set_private_value(scope, window, WINDOW_PERFORMANCE_NAVIGATION_RESPONSE_END_SEED_SLOT, end);
    if let Some(timing) = timing { let _ = scope.get_current_context().set_slot(std::rc::Rc::new(timing.response)); }
}

/// 读取当前 Window 的导航响应时间种子。
///
/// 参数为当前 V8 作用域和 Window；返回有效的开始/结束纪元毫秒或 None；无异常。
/// 读取不修改页面状态，调用方必须在创建导航条目前完成读取。
pub(super) fn navigation_response_timing_seed<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) -> Option<(f64, f64)> {
    let start = get_private_value(scope, window, WINDOW_PERFORMANCE_NAVIGATION_RESPONSE_START_SEED_SLOT)
        .and_then(|value| value.number_value(scope))?;
    let end = get_private_value(scope, window, WINDOW_PERFORMANCE_NAVIGATION_RESPONSE_END_SEED_SLOT)
        .and_then(|value| value.number_value(scope))?;
    (start.is_finite() && end.is_finite() && end >= start).then_some((start, end))
}

fn bind_window_performance_seed_in_current_realm<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    navigation_type: &str,
    time_origin: moli_time::PerformanceTimeOrigin,
) -> Result<()> {
    if time_origin_seed_value(scope, window) == Some(time_origin.epoch_millis())
        && navigation_type_seed_value(scope, window).as_deref() == Some(navigation_type)
        && get_private_value(scope, window, crate::context_bootstrap::PERFORMANCE_MONOTONIC_ORIGIN_SLOT)
            .and_then(|value| v8::Local::<v8::BigInt>::try_from(value).ok()).is_some_and(|value| value.i64_value().0 == time_origin.monotonic_micros())
    {
        return Ok(());
    }
    let navigation_type = v8_string(scope, navigation_type)
        .ok_or_else(|| anyhow!("failed to allocate Performance navigation type seed"))?;
    crate::context_bootstrap::bind_performance_monotonic_origin(scope, window, time_origin);
    let time_origin = v8::Number::new(scope, time_origin.epoch_millis());
    set_private_value(
        scope,
        window,
        WINDOW_PERFORMANCE_NAVIGATION_TYPE_SEED_SLOT,
        navigation_type.into(),
    );
    set_private_value(
        scope,
        window,
        WINDOW_PERFORMANCE_TIME_ORIGIN_SEED_SLOT,
        time_origin.into(),
    );
    clear_pending_window_performance_state(scope, window);
    rematerialize_window_lazy_surface_if_cached(scope, window, WindowLazySurface::Performance)?;
    Ok(())
}

pub(in crate::context_bootstrap) fn install_default_window_performance_seed<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) -> Result<()> {
    // 主文档的时间原点是导航发起时刻；子文档在建立 Realm 后会写入自己的原点。
    let origin = moli_v8_platform::current_clock().and_then(|clock| clock.navigation_timing()).map_or_else(crate::context_bootstrap::performance_time_origin_now, |timing| timing.origin);
    bind_window_performance_seed(scope, window, "navigate", origin)
}

pub(in crate::context_bootstrap) fn build_window_performance_for_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Object> {
    let navigation_type = navigation_type_seed(scope, window);
    let time_origin = time_origin_seed(scope, window);
    create_performance_object(scope, Some(window), &navigation_type, time_origin)
}

pub(in crate::context_bootstrap) fn finish_window_performance_materialization<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
    performance: v8::Local<'s, v8::Object>,
) {
    super::install::apply_pending_window_performance_state(scope, window, performance);
}

pub(in crate::context_bootstrap) fn ensure_current_window_performance<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Result<v8::Local<'s, v8::Object>> {
    let global = scope.get_current_context().global(scope);
    ensure_window_lazy_surface_object(scope, global, WindowLazySurface::Performance)
}

pub(super) fn current_window_performance_time_origin_seed(
    scope: &mut v8::PinScope<'_, '_>,
) -> Option<f64> {
    let global = scope.get_current_context().global(scope);
    time_origin_seed_value(scope, global)
}

fn navigation_type_seed<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) -> String {
    get_private_value(scope, window, WINDOW_PERFORMANCE_NAVIGATION_TYPE_SEED_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .map(|value| match value.as_str() {
            "reload" => "reload".to_owned(),
            "traverse" => "traverse".to_owned(),
            _ => "navigate".to_owned(),
        })
        .unwrap_or_else(|| "navigate".to_owned())
}

fn navigation_type_seed_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) -> Option<String> {
    get_private_value(scope, window, WINDOW_PERFORMANCE_NAVIGATION_TYPE_SEED_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
}

pub(super) fn time_origin_seed<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) -> f64 {
    get_private_value(scope, window, WINDOW_PERFORMANCE_TIME_ORIGIN_SEED_SLOT)
        .and_then(|value| value.number_value(scope))
        .unwrap_or_else(unix_epoch_millis)
}

fn time_origin_seed_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) -> Option<f64> {
    get_private_value(scope, window, WINDOW_PERFORMANCE_TIME_ORIGIN_SEED_SLOT)
        .and_then(|value| value.number_value(scope))
}
