//! 动画时间线：`DocumentTimeline`、滚动时间线与 `TimelineTrigger`。

use super::*;

const FRAME_TIME_SLOT: &str = "__moliLastAnimationFrameTime";
/// 60Hz 显示器的帧间隔，单位毫秒。
const FRAME_INTERVAL: f64 = 1000.0 / 60.0;

/// 记录一次动画帧的时间，使同一帧内 `document.timeline.currentTime` 等于回调收到的时间戳。
pub(crate) fn remember_animation_frame_time(scope: &mut v8::PinScope<'_, '_>, time: f64) {
    let global = scope.get_current_context().global(scope);
    let time = v8::Number::new(scope, time);
    set_private_value(scope, global, FRAME_TIME_SLOT, time.into());
}

/// 当前帧的时间：从最近一次动画帧起按帧间隔推进，因此同一任务内多次读取得到同一个值。
fn frame_time(scope: &mut v8::PinScope<'_, '_>) -> f64 {
    let now = crate::context_bootstrap::current_dom_time_millis(scope);
    let global = scope.get_current_context().global(scope);
    let last = get_private_value(scope, global, FRAME_TIME_SLOT).and_then(|value| value.number_value(scope)).unwrap_or(0.0).min(now);
    ((last + ((now - last) / FRAME_INTERVAL).floor() * FRAME_INTERVAL) * 10.0).round() / 10.0
}

/// 文档时间线的当前时间；滚动时间线等不随时间推进的时间线返回 `None`。
pub(in crate::context_bootstrap) fn document_timeline_time<'s>(scope: &mut v8::PinScope<'s, '_>, timeline: v8::Local<'s, v8::Object>) -> Option<f64> {
    if !web_api_interfaces::DocumentTimeline::is_instance(scope, timeline) { return None; }
    let origin = bulk_value(scope, timeline, "DocumentTimeline::originTime").and_then(|value| value.number_value(scope)).unwrap_or(0.0);
    Some(frame_time(scope) - origin)
}

/// `AnimationTimeline` 的 `currentTime` 与 `duration`；函数 data 是属性名，receiver 不是时间线时抛 TypeError。
pub(in crate::context_bootstrap) fn animation_timeline_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let this = args.this();
    if !web_api_interfaces::AnimationTimeline::is_instance(scope, this) { throw_type_error(scope, "Illegal invocation"); return; }
    let current_time = args.data().to_rust_string_lossy(scope) == "currentTime";
    let document_timeline = web_api_interfaces::DocumentTimeline::is_instance(scope, this);
    if current_time && let Some(time) = document_timeline_time(scope, this) {
        rv.set(v8::Number::new(scope, time).into());
    } else if !current_time && !document_timeline {
        rv.set(crate::context_bootstrap::css_runtime::typed_om::math::new_css_unit_value(scope, 100.0, "percent").into());
    } else {
        rv.set(v8::null(scope).into());
    }
}

/// `new TimelineTrigger(ranges)`。
///
/// shortcut: 只记录范围个数; 页面需要读取每个范围的时间线与边界时再保存明细。
pub(super) fn construct_trigger<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    let count = if args.get(0).is_undefined() { 0 } else { iterable_values(scope, args.get(0), "")?.len() };
    let ranges = new_interface_object(scope, "TimelineTriggerRangeList")?;
    let count = v8::Integer::new_from_unsigned(scope, count as u32);
    set_bulk_value(scope, ranges, "TimelineTriggerRangeList::length", count.into());
    let this = args.this();
    initialize_instance(scope, this, "TimelineTrigger");
    set_bulk_value(scope, this, "TimelineTrigger::ranges", ranges.into());
    Some(())
}
