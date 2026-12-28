//! 动画的播放状态机与逐帧更新，步骤对应 Web Animations Level 1。
//!
//! 只在需要时安排更新：待生效的播放与暂停、待派发的事件，以及预计的结束时刻。

use super::state::{AnimationState, EffectState, PendingEvent, PendingTask, ReplaceState, animation_order, animation_state, effect_state};
use super::*;
use crate::context_bootstrap::{constructors::data_objects::document_timeline_time, events};
use crate::native_bridge::JsContextHost;
use crate::web_animations::AnimatedStyle;

/// 需要逐帧更新或仍在影响样式的动画，保存在全局对象上，使它们不被回收。
const LIVE_ANIMATIONS_SLOT: &str = "__moliLiveAnimations";
/// 已安排的下一次更新时刻（时间线原点起的毫秒数）。
const NEXT_UPDATE_SLOT: &str = "__moliAnimationNextUpdate";
const READY_SLOT: &str = "__moliAnimationReady";
const FINISHED_SLOT: &str = "__moliAnimationFinished";
const INFINITE_END: &str = "Cannot play reversed Animation with infinite target effect end.";

type Scope<'a, 's, 'i> = &'a mut v8::PinScope<'s, 'i>;
type Object<'s> = v8::Local<'s, v8::Object>;

fn invalid_state(scope: Scope<'_, '_, '_>, message: &str) {
    crate::context_bootstrap::throw_dom_exception_value(scope, message, "InvalidStateError");
}

/// 动画时间线的当前时间；没有时间线或时间线不随文档推进时返回 `None`。
fn timeline_time<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) -> Option<f64> {
    let timeline = get_private_object(scope, animation, ANIMATION_TIMELINE_SLOT)?;
    document_timeline_time(scope, timeline)
}

/// 动画关联的 `KeyframeEffect`。
fn effect_of<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) -> Option<Object<'s>> {
    get_private_object(scope, animation, ANIMATION_EFFECT_SLOT)
}

/// 效果的目标元素。
fn target_of<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) -> Option<Object<'s>> {
    let effect = effect_of(scope, animation)?;
    get_private_object(scope, effect, KEYFRAME_EFFECT_TARGET_SLOT)
}

/// 效果的结束时间；没有效果时为 0。
fn effect_end<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) -> f64 {
    effect_of(scope, animation).map_or(0.0, |effect| effect_state(scope, effect).borrow().timing.end_time())
}

/// 动画的当前时间；未开始时返回 `None`。
pub(super) fn current_time<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) -> Option<f64> {
    let now = timeline_time(scope, animation);
    animation_state(scope, animation).borrow().playback.current_time(now)
}

/// `playState` 的值；尚未生效的新速率也计算在内。
pub(super) fn play_state<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) -> &'static str {
    let current = current_time(scope, animation);
    let end = effect_end(scope, animation);
    let state = animation_state(scope, animation);
    let state = state.borrow();
    let rate = state.pending_rate.unwrap_or(state.playback.rate);
    if current.is_none() && state.playback.start_time.is_none() && state.pending.is_none() {
        return "idle";
    }
    if state.pending == Some(PendingTask::Pause) || (state.playback.start_time.is_none() && state.pending.is_none()) {
        return "paused";
    }
    match current {
        Some(current) if (rate > 0.0 && current >= end) || (rate < 0.0 && current <= 0.0) => "finished",
        _ => "running",
    }
}

/// `overallProgress`：当前时间占结束时间的比例，限制在 0 到 1。
pub(super) fn overall_progress<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) -> Option<f64> {
    let end = if effect_of(scope, animation).is_some() { effect_end(scope, animation) } else { return None };
    let current = current_time(scope, animation)?;
    Some(if end == 0.0 {
        if current < 0.0 { 0.0 } else { 1.0 }
    } else if end.is_infinite() {
        0.0
    } else {
        (current / end).clamp(0.0, 1.0)
    })
}

/// 取 Promise 槽里的解析器；没有时新建。
fn resolver<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>, slot: &str) -> Option<v8::Local<'s, v8::PromiseResolver>> {
    if let Some(value) = get_private_value(scope, animation, slot).filter(|value| value.is_promise()) {
        // 该槽只由下面的 `renew` 写入，值就是解析器自身。
        return Some(unsafe { v8::Local::<v8::PromiseResolver>::cast_unchecked(value) });
    }
    renew(scope, animation, slot)
}

fn renew<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>, slot: &str) -> Option<v8::Local<'s, v8::PromiseResolver>> {
    let resolver = v8::PromiseResolver::new(scope)?;
    set_private_value(scope, animation, slot, resolver.into());
    Some(resolver)
}

/// `ready` Promise；没有待生效操作时已经兑现。
pub(super) fn ready_promise<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) -> Option<v8::Local<'s, v8::Promise>> {
    let resolver = resolver(scope, animation, READY_SLOT)?;
    if animation_state(scope, animation).borrow().pending.is_none() {
        let _ = resolver.resolve(scope, animation.into());
    }
    Some(resolver.get_promise(scope))
}

/// `finished` Promise。
pub(super) fn finished_promise<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) -> Option<v8::Local<'s, v8::Promise>> {
    let resolver = resolver(scope, animation, FINISHED_SLOT)?;
    if animation_state(scope, animation).borrow().finished_resolved {
        let _ = resolver.resolve(scope, animation.into());
    }
    Some(resolver.get_promise(scope))
}

fn resolve_ready<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) {
    if let Some(resolver) = resolver(scope, animation, READY_SLOT) {
        let _ = resolver.resolve(scope, animation.into());
    }
}

impl AnimationState {
    fn effective_rate(&self) -> f64 {
        self.pending_rate.unwrap_or(self.playback.rate)
    }

    fn apply_pending_rate(&mut self) {
        if let Some(rate) = self.pending_rate.take() {
            self.playback.rate = rate;
        }
    }

    /// 直接改当前时间，不触发完成状态更新。
    fn seek(&mut self, time: f64, now: Option<f64>) {
        match now {
            Some(now) if self.playback.hold_time.is_none() && self.playback.start_time.is_some() && self.playback.rate != 0.0 => {
                self.playback.start_time = Some(now - time / self.playback.rate);
            }
            _ => self.playback.hold_time = Some(time),
        }
        if now.is_none() {
            self.playback.start_time = None;
        }
        self.previous_time = None;
    }
}

/// 开始一次待生效操作；已有待生效操作时沿用原来的 `ready`。
fn begin_pending<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>, task: PendingTask) {
    let previous = animation_state(scope, animation).borrow_mut().pending.replace(task);
    if previous.is_none() {
        let _ = renew(scope, animation, READY_SLOT);
    }
    update_finished(scope, animation, false, false);
    schedule_next_frame(scope);
}

/// 播放；`rewind` 为真时已到末尾的动画从头开始。出错时已抛出异常并返回 `false`。
pub(super) fn play<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>, rewind: bool) -> bool {
    let current = current_time(scope, animation);
    let end = effect_end(scope, animation);
    let state = animation_state(scope, animation);
    let (rate, aborted_pause) = {
        let state = state.borrow();
        (state.effective_rate(), state.pending == Some(PendingTask::Pause))
    };
    let seek = if rate >= 0.0 && ((rewind && current.is_none_or(|time| time < 0.0 || time >= end)) || current.is_none()) {
        Some(0.0)
    } else if rate < 0.0 && ((rewind && current.is_none_or(|time| time <= 0.0 || time > end)) || current.is_none()) {
        if end.is_infinite() {
            invalid_state(scope, INFINITE_END);
            return false;
        }
        Some(end)
    } else {
        None
    };
    {
        let mut state = state.borrow_mut();
        if let Some(seek) = seek {
            state.playback.hold_time = Some(seek);
            state.playback.start_time = None;
        } else if state.playback.hold_time.is_some() {
            state.playback.start_time = None;
        }
        if state.playback.hold_time.is_none() && !aborted_pause && state.pending_rate.is_none() {
            return true;
        }
    }
    begin_pending(scope, animation, PendingTask::Play);
    true
}

/// 暂停；出错时已抛出异常。
pub(super) fn pause<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) {
    let state = animation_state(scope, animation);
    if state.borrow().pending == Some(PendingTask::Pause) || play_state(scope, animation) == "paused" {
        return;
    }
    if current_time(scope, animation).is_none() {
        let end = effect_end(scope, animation);
        let seek = if state.borrow().playback.rate >= 0.0 { 0.0 } else { end };
        if seek.is_infinite() {
            invalid_state(scope, INFINITE_END);
            return;
        }
        state.borrow_mut().playback.hold_time = Some(seek);
    }
    begin_pending(scope, animation, PendingTask::Pause);
}

/// 跳到末尾；出错时已抛出异常。
pub(super) fn finish<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) {
    let end = effect_end(scope, animation);
    let now = timeline_time(scope, animation);
    let state = animation_state(scope, animation);
    let rate = state.borrow().effective_rate();
    if rate == 0.0 {
        invalid_state(scope, "Cannot finish Animation with a playbackRate of 0.");
        return;
    }
    if rate > 0.0 && end.is_infinite() {
        invalid_state(scope, "Cannot finish Animation with an infinite target effect end.");
        return;
    }
    let was_pending = {
        let mut state = state.borrow_mut();
        state.apply_pending_rate();
        let limit = if rate > 0.0 { end } else { 0.0 };
        state.seek(limit, now);
        if let (None, Some(now)) = (state.playback.start_time, now) {
            state.playback.start_time = Some(now - limit / rate);
        }
        if state.pending == Some(PendingTask::Pause) {
            state.playback.hold_time = None;
        }
        state.playback.start_time.is_some() && state.pending.take().is_some()
    };
    if was_pending {
        resolve_ready(scope, animation);
    }
    update_finished(scope, animation, true, true);
}

/// 反向播放；出错时已抛出异常，速率保持不变。
pub(super) fn reverse<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) {
    if timeline_time(scope, animation).is_none() {
        invalid_state(scope, "Cannot reverse an animation with no active timeline");
        return;
    }
    let state = animation_state(scope, animation);
    let original = state.borrow().pending_rate;
    let rate = state.borrow().effective_rate();
    state.borrow_mut().pending_rate = Some(-rate);
    if effect_end(scope, animation).is_infinite() && -rate < 0.0 {
        state.borrow_mut().pending_rate = original;
        invalid_state(scope, INFINITE_END);
        return;
    }
    if !play(scope, animation, true) {
        state.borrow_mut().pending_rate = original;
    }
}

/// 取消动画：清除时间，拒绝未完成的 Promise，并在下一帧派发 `cancel`。
pub(super) fn cancel<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) {
    if play_state(scope, animation) != "idle" {
        let now = timeline_time(scope, animation);
        let state = animation_state(scope, animation);
        let (pending, finished) = {
            let mut state = state.borrow_mut();
            state.apply_pending_rate();
            state.events.retain(|event| event.event_type != "finish");
            state.events.push(PendingEvent { event_type: "cancel", current_time: None, timeline_time: now });
            (state.pending.take().is_some(), std::mem::take(&mut state.finished_resolved))
        };
        if pending {
            abort_promise(scope, animation, READY_SLOT);
        }
        if finished {
            let _ = renew(scope, animation, FINISHED_SLOT);
        } else {
            abort_promise(scope, animation, FINISHED_SLOT);
        }
        schedule_next_frame(scope);
    }
    {
        let state = animation_state(scope, animation);
        let mut state = state.borrow_mut();
        state.playback.start_time = None;
        state.playback.hold_time = None;
        state.previous_time = None;
    }
    sync(scope, animation);
}

/// 用 `AbortError` 拒绝槽里的 Promise 并换成新的；网页没有处理也不算未捕获的拒绝。
fn abort_promise<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>, slot: &str) {
    if let Some(resolver) = resolver(scope, animation, slot) {
        resolver.get_promise(scope).mark_as_handled();
        let error = crate::context_bootstrap::new_dom_exception_value(scope, "The user aborted a request.", "AbortError");
        let _ = resolver.reject(scope, error);
    }
    let _ = renew(scope, animation, slot);
}

/// 设置 `currentTime`；调用方已处理空值。
pub(super) fn set_current_time<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>, time: f64) {
    let now = timeline_time(scope, animation);
    let state = animation_state(scope, animation);
    let paused = {
        let mut state = state.borrow_mut();
        state.seek(time, now);
        let paused = state.pending == Some(PendingTask::Pause);
        if paused {
            state.playback.hold_time = Some(time);
            state.apply_pending_rate();
            state.playback.start_time = None;
            state.pending = None;
        }
        paused
    };
    if paused {
        resolve_ready(scope, animation);
    }
    update_finished(scope, animation, true, false);
}

/// 设置 `startTime`；`None` 使动画停在当前时间。
pub(super) fn set_start_time<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>, start: Option<f64>) {
    let now = timeline_time(scope, animation);
    let state = animation_state(scope, animation);
    let was_pending = {
        let mut state = state.borrow_mut();
        if now.is_none() && start.is_some() {
            state.playback.hold_time = None;
        }
        let previous = state.playback.current_time(now);
        state.apply_pending_rate();
        state.playback.start_time = start;
        if start.is_none() {
            state.playback.hold_time = previous;
        } else if state.playback.rate != 0.0 {
            state.playback.hold_time = None;
        }
        state.pending.take().is_some()
    };
    if was_pending {
        resolve_ready(scope, animation);
    }
    update_finished(scope, animation, true, false);
}

/// 设置 `playbackRate`，当前时间保持不变。
pub(super) fn set_playback_rate<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>, rate: f64) {
    let previous = current_time(scope, animation);
    let state = animation_state(scope, animation);
    {
        let mut state = state.borrow_mut();
        state.pending_rate = None;
        state.playback.rate = rate;
    }
    if let Some(previous) = previous
        && timeline_time(scope, animation).is_some()
    {
        set_current_time(scope, animation, previous);
    }
}

/// `updatePlaybackRate()`：播放中的动画到下一帧才换速率，避免跳动。
pub(super) fn update_playback_rate<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>, rate: f64) {
    let previous = play_state(scope, animation);
    let now = timeline_time(scope, animation);
    let state = animation_state(scope, animation);
    state.borrow_mut().pending_rate = Some(rate);
    if state.borrow().pending.is_some() {
        return;
    }
    match previous {
        "idle" | "paused" => state.borrow_mut().apply_pending_rate(),
        "finished" => {
            {
                let mut state = state.borrow_mut();
                let current = state.playback.running_time(now);
                state.playback.start_time = match (current, now) {
                    (Some(_), Some(now)) if rate == 0.0 => Some(now),
                    (Some(current), Some(now)) => Some(now - current / rate),
                    _ => None,
                };
                state.apply_pending_rate();
            }
            update_finished(scope, animation, false, false);
        }
        _ => {
            let _ = play(scope, animation, false);
        }
    }
}

/// 更换时间线；`start` 时间保留，暂停中的动画保持原来的当前时间。
pub(super) fn set_timeline<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>, timeline: v8::Local<'s, v8::Value>) {
    set_private_value(scope, animation, ANIMATION_TIMELINE_SLOT, timeline);
    if animation_state(scope, animation).borrow().playback.start_time.is_some() {
        animation_state(scope, animation).borrow_mut().playback.hold_time = None;
    }
    update_finished(scope, animation, false, false);
}

/// 效果的时间参数、关键帧或关联关系变化后重新计算完成状态。
pub(super) fn effect_changed<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) {
    update_finished(scope, animation, false, false);
}

/// 规范的 “update an animation's finished state”。
fn update_finished<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>, did_seek: bool, synchronous: bool) {
    let now = timeline_time(scope, animation);
    let end = effect_end(scope, animation);
    let state = animation_state(scope, animation);
    {
        let mut guard = state.borrow_mut();
        let state = &mut *guard;
        let playback = &mut state.playback;
        let unconstrained = if did_seek { playback.current_time(now) } else { playback.running_time(now) };
        if let (Some(time), Some(_), None, Some(now)) = (unconstrained, playback.start_time, state.pending, now) {
            if playback.rate > 0.0 && time >= end {
                playback.hold_time = Some(if did_seek { time } else { state.previous_time.map_or(end, |previous| previous.max(end)) });
            } else if playback.rate < 0.0 && time <= 0.0 {
                playback.hold_time = Some(if did_seek { time } else { state.previous_time.map_or(0.0, |previous| previous.min(0.0)) });
            } else if playback.rate != 0.0 {
                if did_seek && let Some(hold) = playback.hold_time {
                    playback.start_time = Some(now - hold / playback.rate);
                }
                playback.hold_time = None;
            }
        }
        state.previous_time = state.playback.current_time(now);
    }
    let finished = play_state(scope, animation) == "finished";
    let resolved = state.borrow().finished_resolved;
    if finished && !resolved {
        if synchronous {
            notify_finished(scope, animation);
        } else if !std::mem::replace(&mut state.borrow_mut().finish_queued, true)
            && let Some(callback) = v8::Function::builder(finish_microtask).data(animation.into()).build(scope)
        {
            scope.enqueue_microtask(callback);
        }
    } else if !finished && resolved {
        state.borrow_mut().finished_resolved = false;
        let _ = renew(scope, animation, FINISHED_SLOT);
    }
    sync(scope, animation);
}

fn finish_microtask<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if let Ok(animation) = v8::Local::<v8::Object>::try_from(args.data()) {
        notify_finished(scope, animation);
    }
}

/// 兑现 `finished` 并把 `finish` 事件排到下一帧；期间又被改动而不再是完成状态时什么都不做。
fn notify_finished<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) {
    let state = animation_state(scope, animation);
    state.borrow_mut().finish_queued = false;
    if play_state(scope, animation) != "finished" || std::mem::replace(&mut state.borrow_mut().finished_resolved, true) {
        return;
    }
    if let Some(resolver) = resolver(scope, animation, FINISHED_SLOT) {
        let _ = resolver.resolve(scope, animation.into());
    }
    let event = PendingEvent { event_type: "finish", current_time: current_time(scope, animation), timeline_time: timeline_time(scope, animation) };
    state.borrow_mut().events.push(event);
    sync(scope, animation);
    schedule_next_frame(scope);
}

/// 全局对象上仍需保留的动画，按登记先后。
fn live_animations<'s>(scope: Scope<'_, 's, '_>) -> Vec<Object<'s>> {
    let global = scope.get_current_context().global(scope);
    let Some(list) = get_private_value(scope, global, LIVE_ANIMATIONS_SLOT).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok()) else { return Vec::new() };
    (0..list.length()).filter_map(|index| list.get_index(scope, index)).filter_map(|value| v8::Local::<v8::Object>::try_from(value).ok()).collect()
}

fn store_live_animations<'s>(scope: Scope<'_, 's, '_>, animations: &[Object<'s>]) {
    let global = scope.get_current_context().global(scope);
    let values = animations.iter().map(|animation| (*animation).into()).collect::<Vec<v8::Local<'s, v8::Value>>>();
    let list = v8::Array::new_with_elements(scope, &values);
    set_private_value(scope, global, LIVE_ANIMATIONS_SLOT, list.into());
}

/// 动画正在播放、暂停，或结束后仍按填充方式影响样式。
fn is_relevant<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) -> bool {
    let Some(effect) = effect_of(scope, animation) else { return false };
    let current = current_time(scope, animation);
    let state = animation_state(scope, animation);
    let state = state.borrow();
    if state.replace_state == ReplaceState::Removed {
        return false;
    }
    let effect = effect_state(scope, effect);
    let timing = &effect.borrow().timing;
    let rate = state.effective_rate();
    let Some(current) = current else { return false };
    timing.progress(Some(current), rate).progress.is_some() || (rate > 0.0 && current < timing.end_time()) || (rate < 0.0 && current > 0.0)
}

/// 目标元素的宿主句柄。
fn target_handle<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) -> Option<(*mut JsContextHost, crate::document_runtime::DomHandle)> {
    let target = target_of(scope, animation)?;
    node_runtime_and_handle_from_object(scope, target).ok()
}

/// 状态变化后，更新保活列表、目标元素的样式记录，并安排预计的结束时刻。
fn sync<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) {
    let relevant = is_relevant(scope, animation);
    let state = animation_state(scope, animation);
    let keep = relevant || { let state = state.borrow(); state.pending.is_some() || !state.events.is_empty() };
    let mut animations = live_animations(scope);
    let listed = animations.iter().any(|candidate| candidate.strict_equals(animation.into()));
    if keep != listed {
        if keep { animations.push(animation) } else { animations.retain(|candidate| !candidate.strict_equals(animation.into())) }
        store_live_animations(scope, &animations);
    }
    let order = animation_order(scope, animation);
    if let Some((host, handle)) = target_handle(scope, animation) {
        let style = if relevant { animated_style(scope, animation, order) } else { None };
        unsafe { &mut *host }.set_script_animation_style(handle, order, style);
    }
    let playback = state.borrow().playback;
    if state.borrow().pending.is_none()
        && let (Some(start), None, true) = (playback.start_time, playback.hold_time, playback.rate != 0.0)
    {
        let end = effect_end(scope, animation);
        let limit = if playback.rate > 0.0 { start + end / playback.rate } else { start };
        if limit.is_finite() {
            schedule_at(scope, limit);
        }
    }
}

fn animated_style<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>, order: u64) -> Option<AnimatedStyle> {
    let effect = effect_of(scope, animation)?;
    // 伪元素的样式由各自的查询读取，不写到宿主元素上。
    if crate::context_bootstrap::bulk_surface::bulk_value(scope, effect, "KeyframeEffect::pseudoElement").is_some_and(|value| !value.is_null_or_undefined()) {
        return None;
    }
    let playback = animation_state(scope, animation).borrow().playback;
    let effect = effect_state(scope, effect);
    let effect: &EffectState = &effect.borrow();
    if effect.keyframes.is_empty() {
        return None;
    }
    let origin = crate::window_host::current_time_ms() - crate::context_bootstrap::current_dom_time_millis(scope);
    Some(AnimatedStyle { animation: order, playback, timing: effect.timing.clone(), keyframes: effect.keyframes.clone(), origin })
}

/// 目标更换前，移除动画留在旧目标上的样式记录。
pub(super) fn detach_target<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) {
    let order = animation_order(scope, animation);
    if let Some((host, handle)) = target_handle(scope, animation) {
        unsafe { &mut *host }.set_script_animation_style(handle, order, None);
    }
}

/// 当前文档里仍有效的动画，按创建先后；`accept` 按目标元素筛选。
pub(super) fn relevant_animations<'s>(scope: Scope<'_, 's, '_>, accept: impl Fn(&JsContextHost, crate::document_runtime::DomHandle) -> bool) -> Vec<Object<'s>> {
    let mut animations = Vec::new();
    for animation in live_animations(scope) {
        let Some((host, handle)) = target_handle(scope, animation) else { continue };
        let host = unsafe { &*host };
        if host.dom_host().is_connected(handle) && accept(host, handle) && is_relevant(scope, animation) {
            animations.push((animation_order(scope, animation), animation));
        }
    }
    animations.sort_by_key(|(order, _)| *order);
    animations.into_iter().map(|(_, animation)| animation).collect()
}

/// 安排在下一帧更新。
fn schedule_next_frame(scope: Scope<'_, '_, '_>) {
    let now = crate::context_bootstrap::current_dom_time_millis(scope);
    let target = crate::window_host::next_animation_frame_time(scope, now);
    schedule(scope, target, now);
}

/// 安排在 `time`（时间线毫秒数）之后的第一帧更新。
fn schedule_at(scope: Scope<'_, '_, '_>, time: f64) {
    let now = crate::context_bootstrap::current_dom_time_millis(scope);
    let next = crate::window_host::next_animation_frame_time(scope, now);
    let frames = ((time - next) / crate::window_host::ANIMATION_FRAME_INTERVAL_MS).ceil().max(0.0);
    schedule(scope, next + frames * crate::window_host::ANIMATION_FRAME_INTERVAL_MS, now);
}

/// 已安排的更新不晚于 `target` 时不重复安排。
fn schedule(scope: Scope<'_, '_, '_>, target: f64, now: f64) {
    let global = scope.get_current_context().global(scope);
    if next_update(scope).is_some_and(|scheduled| scheduled <= target) {
        return;
    }
    let value: v8::Local<'_, v8::Value> = v8::Number::new(scope, target).into();
    set_private_value(scope, global, NEXT_UPDATE_SLOT, value);
    let Some(host) = crate::util::context_host_ptr_from_global_bridge(scope) else { return };
    let Some(callback) = v8::Function::builder(update_task).data(value).build(scope) else { return };
    let delay = (target - now).ceil().clamp(0.0, 1e9) as u64;
    unsafe { &mut *host }.queue_internal_task_after(scope, callback, delay);
}

fn next_update(scope: Scope<'_, '_, '_>) -> Option<f64> {
    let global = scope.get_current_context().global(scope);
    get_private_value(scope, global, NEXT_UPDATE_SLOT).filter(|value| value.is_number()).and_then(|value| value.number_value(scope))
}

/// 到点的更新任务；已被动画帧抢先执行时跳过。
fn update_task<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if let Some(target) = args.data().number_value(scope)
        && next_update(scope) == Some(target)
    {
        crate::context_bootstrap::remember_animation_frame_time(scope, target);
        update(scope);
    }
}

/// 动画帧回调开始前调用：同一帧到点的动画更新要先于 `requestAnimationFrame` 回调。
pub(crate) fn update_animations_for_frame(scope: &mut v8::PinScope<'_, '_>, timestamp: f64) {
    if next_update(scope).is_some_and(|scheduled| scheduled <= timestamp) {
        update(scope);
    }
}

/// 一帧的更新：结算完成状态、替换被覆盖的动画、派发事件，最后让待生效的操作生效。
fn update(scope: Scope<'_, '_, '_>) {
    let global = scope.get_current_context().global(scope);
    set_private_value(scope, global, NEXT_UPDATE_SLOT, v8::undefined(scope).into());
    let animations = live_animations(scope);
    for animation in &animations {
        update_finished(scope, *animation, false, false);
    }
    scope.perform_microtask_checkpoint();
    remove_replaced(scope);
    dispatch_events(scope);
    let waiting = live_animations(scope).into_iter().any(|animation| animation_state(scope, animation).borrow().pending.is_some());
    if waiting
        && let Some(host) = crate::util::context_host_ptr_from_global_bridge(scope)
        && let Some(callback) = v8::Function::builder(commit_task).build(scope)
    {
        // 播放与暂停在本帧的动画帧回调之后生效。
        unsafe { &mut *host }.queue_internal_task_after(scope, callback, 0);
    }
}

fn commit_task<'s>(scope: &mut v8::PinScope<'s, '_>, _args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    for animation in live_animations(scope) {
        commit_pending(scope, animation);
    }
}

/// 让待生效的播放或暂停以本帧时间生效。
fn commit_pending<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) {
    let Some(now) = timeline_time(scope, animation) else { return };
    let state = animation_state(scope, animation);
    {
        let mut state = state.borrow_mut();
        let Some(task) = state.pending.take() else { return };
        let current = state.playback.current_time(Some(now));
        state.apply_pending_rate();
        let playback = &mut state.playback;
        match task {
            PendingTask::Pause => {
                playback.hold_time = current;
                playback.start_time = None;
            }
            PendingTask::Play => {
                let current = current.unwrap_or(0.0);
                playback.start_time = Some(if playback.rate == 0.0 { now } else { now - current / playback.rate });
                playback.hold_time = (playback.rate == 0.0).then_some(current);
            }
        }
    }
    resolve_ready(scope, animation);
    update_finished(scope, animation, false, false);
}

/// 已结束且保持末值的动画，若其全部属性都被后来的同类动画覆盖，则移除并派发 `remove`。
fn remove_replaced(scope: Scope<'_, '_, '_>) {
    let mut animations = Vec::new();
    for animation in live_animations(scope) {
        let order = animation_order(scope, animation);
        animations.push((order, animation));
    }
    animations.sort_by_key(|(order, _)| std::cmp::Reverse(*order));
    let mut covered = std::collections::HashMap::<crate::document_runtime::DomHandle, std::collections::HashSet<String>>::new();
    for (_, animation) in animations {
        let state = animation_state(scope, animation);
        if state.borrow().replace_state == ReplaceState::Removed || play_state(scope, animation) != "finished" || !is_relevant(scope, animation) {
            continue;
        }
        let (Some((_, handle)), Some(effect)) = (target_handle(scope, animation), effect_of(scope, animation)) else { continue };
        let effect = effect_state(scope, effect);
        let properties = effect.borrow().keyframes.iter().flat_map(|frame| frame.values.iter().map(|value| value.property.clone())).collect::<Vec<_>>();
        let covered = covered.entry(handle).or_default();
        if state.borrow().replace_state == ReplaceState::Active && properties.iter().all(|property| covered.contains(property)) {
            let event = PendingEvent { event_type: "remove", current_time: current_time(scope, animation), timeline_time: timeline_time(scope, animation) };
            {
                let mut state = state.borrow_mut();
                state.replace_state = ReplaceState::Removed;
                state.events.push(event);
            }
            sync(scope, animation);
        }
        covered.extend(properties);
    }
}

/// `persist()`：保留动画，不再被自动移除。
pub(super) fn persist<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) {
    animation_state(scope, animation).borrow_mut().replace_state = ReplaceState::Persisted;
    sync(scope, animation);
}

/// 按时间线时间、再按创建先后派发本帧排队的事件。
fn dispatch_events(scope: Scope<'_, '_, '_>) {
    let mut events = Vec::new();
    for animation in live_animations(scope) {
        let order = animation_order(scope, animation);
        let pending = std::mem::take(&mut animation_state(scope, animation).borrow_mut().events);
        events.extend(pending.into_iter().map(|event| (event, order, animation)));
    }
    let time = |event: &PendingEvent| event.timeline_time.unwrap_or(f64::NEG_INFINITY);
    events.sort_by(|left, right| time(&left.0).total_cmp(&time(&right.0)).then(left.1.cmp(&right.1)));
    for (_, _, animation) in &events {
        sync(scope, *animation);
    }
    for (event, _, animation) in events {
        dispatch_event(scope, animation, event);
    }
}

fn dispatch_event<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>, pending: PendingEvent) {
    let state = events::new_event_state(scope);
    events::initialize_event_object(scope, state, pending.event_type, false, false);
    web_api_interfaces::initialize(scope, state, "AnimationPlaybackEvent").expect("AnimationPlaybackEvent brand");
    let Some(event) = events::new_event_wrapper(scope, state) else { return };
    for (key, time) in [("AnimationPlaybackEvent::currentTime", pending.current_time), ("AnimationPlaybackEvent::timelineTime", pending.timeline_time)] {
        let value = number_or_null(scope, time);
        crate::context_bootstrap::bulk_surface::set_bulk_value(scope, event, key, value);
    }
    events::mark_event_trusted(scope, event);
    if let Some(listeners) = crate::context_bootstrap::ensure_simple_event_target_slot(scope, animation) {
        let _ = crate::context_bootstrap::dispatch_simple_event_target_event(scope, animation, &listeners, pending.event_type, event);
    }
}

pub(super) fn number_or_null<'s>(scope: Scope<'_, 's, '_>, value: Option<f64>) -> v8::Local<'s, v8::Value> {
    match value {
        Some(value) => v8::Number::new(scope, value).into(),
        None => v8::null(scope).into(),
    }
}

/// 把动画此刻的样式写进目标元素的 `style`；出错时已抛出异常。
pub(super) fn commit_styles<'s>(scope: Scope<'_, 's, '_>, animation: Object<'s>) {
    let (Some((host, handle)), Some(effect)) = (target_handle(scope, animation), effect_of(scope, animation)) else {
        crate::context_bootstrap::throw_dom_exception_value(scope, "Animation not associated with a styled element", "NoModificationAllowedError");
        return;
    };
    if !unsafe { &*host }.dom_host().is_connected(handle) {
        invalid_state(scope, "Target element is not rendered.");
        return;
    }
    let order = animation_order(scope, animation);
    let mut properties = Vec::<(String, String)>::new();
    let mut property_names = std::collections::BTreeSet::new();
    let effect = effect_state(scope, effect);
    for frame in effect.borrow().keyframes.iter() {
        property_names.extend(frame.values.iter().map(|value| value.property.clone()));
    }
    // 被替换的动画不再影响样式，但仍可提交；取值期间临时恢复它的样式记录。
    let removed = animation_state(scope, animation).borrow().replace_state == ReplaceState::Removed;
    if removed {
        let style = animated_style(scope, animation, order);
        unsafe { &mut *host }.set_script_animation_style(handle, order, style);
    }
    for property in property_names {
        let value = crate::native_bridge::element::style_property_value(unsafe { &*host }, handle, crate::native_bridge::element::StyleMode::Computed, &property);
        properties.push((property, value));
    }
    if removed {
        unsafe { &mut *host }.set_script_animation_style(handle, order, None);
    }
    for (property, value) in properties {
        super::set_inline_style(scope, host, handle, &property, &value);
    }
}
