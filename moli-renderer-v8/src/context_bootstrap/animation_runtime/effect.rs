//! `AnimationEffect` 与 `KeyframeEffect` 的成员。

use std::rc::Rc;

use super::state::effect_state;
use super::*;
use crate::web_animations::{EffectTiming, FillMode};

/// 效果当前所属的动画，保存在效果上；一个效果同时只属于一个动画。
const EFFECT_ANIMATION_SLOT: &str = "__moliEffectAnimation";
const COMPOSITE_KEY: &str = "KeyframeEffect::composite";
const PSEUDO_ELEMENT_KEY: &str = "KeyframeEffect::pseudoElement";
const ITERATION_COMPOSITE_KEY: &str = "KeyframeEffect::iterationComposite";

fn require_effect<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>) -> bool {
    if web_api_interfaces::AnimationEffect::is_instance(scope, receiver) { return true; }
    throw_type_error(scope, "Illegal invocation");
    false
}

fn require_keyframe_effect<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>) -> bool {
    if web_api_interfaces::KeyframeEffect::is_instance(scope, receiver) { return true; }
    throw_type_error(scope, "Illegal invocation");
    false
}

/// 效果所属的动画。
pub(super) fn owner<'s>(scope: &mut v8::PinScope<'s, '_>, effect: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    get_private_object(scope, effect, EFFECT_ANIMATION_SLOT)
}

pub(super) fn set_owner<'s>(scope: &mut v8::PinScope<'s, '_>, effect: v8::Local<'s, v8::Object>, animation: Option<v8::Local<'s, v8::Object>>) {
    let value = animation.map_or_else(|| v8::null(scope).into(), Into::into);
    set_private_value(scope, effect, EFFECT_ANIMATION_SLOT, value);
}

fn notify_owner<'s>(scope: &mut v8::PinScope<'s, '_>, effect: v8::Local<'s, v8::Object>) {
    if let Some(animation) = owner(scope, effect) { playback::effect_changed(scope, animation); }
}

/// 按已转换的参数填好一个 `KeyframeEffect`。
pub(super) fn initialize<'s>(scope: &mut v8::PinScope<'s, '_>, effect: v8::Local<'s, v8::Object>, target: v8::Local<'s, v8::Value>, input: effect_input::EffectInput<'s>) {
    let _ = web_api_interfaces::initialize(scope, effect, "KeyframeEffect");
    let target = if target.is_null_or_undefined() { v8::null(scope).into() } else { target };
    set_private_value(scope, effect, KEYFRAME_EFFECT_TARGET_SLOT, target);
    {
        let state = effect_state(scope, effect);
        let mut state = state.borrow_mut();
        state.timing = input.timing;
        state.keyframes = Rc::new(input.keyframes);
    }
    let composite = v8str(scope, input.composite).into();
    set_bulk_value(scope, effect, COMPOSITE_KEY, composite);
    for (key, value) in [(PSEUDO_ELEMENT_KEY, input.pseudo_element), (ITERATION_COMPOSITE_KEY, input.iteration_composite)] {
        if let Some(value) = value { set_bulk_value(scope, effect, key, value); }
    }
}

/// `new KeyframeEffect(source)`：复制参数，不复制所属动画。
pub(super) fn copy<'s>(scope: &mut v8::PinScope<'s, '_>, effect: v8::Local<'s, v8::Object>, source: v8::Local<'s, v8::Object>) {
    let _ = web_api_interfaces::initialize(scope, effect, "KeyframeEffect");
    let target = get_private_value(scope, source, KEYFRAME_EFFECT_TARGET_SLOT).unwrap_or_else(|| v8::null(scope).into());
    set_private_value(scope, effect, KEYFRAME_EFFECT_TARGET_SLOT, target);
    let (source_state, state) = (effect_state(scope, source), effect_state(scope, effect));
    {
        let (source, mut state) = (source_state.borrow(), state.borrow_mut());
        state.timing = source.timing.clone();
        state.keyframes = source.keyframes.clone();
    }
    for key in [COMPOSITE_KEY, PSEUDO_ELEMENT_KEY, ITERATION_COMPOSITE_KEY] {
        if let Some(value) = bulk_value(scope, source, key) { set_bulk_value(scope, effect, key, value); }
    }
}

/// 创建带自有数据属性的普通对象。
fn plain_object<'s>(scope: &mut v8::PinScope<'s, '_>, members: impl IntoIterator<Item = (String, v8::Local<'s, v8::Value>)>) -> v8::Local<'s, v8::Object> {
    let object = v8::Object::new(scope);
    for (name, value) in members {
        if let Some(name) = v8_string(scope, &name) { let _ = object.create_data_property(scope, name.into(), value); }
    }
    object
}

fn timing_members<'s>(scope: &mut v8::PinScope<'s, '_>, timing: &EffectTiming, computed: bool) -> Vec<(String, v8::Local<'s, v8::Value>)> {
    let fill = if computed && timing.fill == FillMode::Auto { FillMode::None } else { timing.fill };
    let duration = match timing.duration {
        Some(duration) => v8::Number::new(scope, duration).into(),
        None if computed => v8::Number::new(scope, 0.0).into(),
        None => v8str(scope, "auto").into(),
    };
    let easing = v8_string(scope, &timing.easing).map_or_else(|| v8::String::empty(scope).into(), Into::into);
    let members: [(&str, v8::Local<'s, v8::Value>); 8] = [
        ("delay", v8::Number::new(scope, timing.delay).into()),
        ("direction", v8str(scope, timing.direction.as_str()).into()),
        ("duration", duration),
        ("easing", easing),
        ("endDelay", v8::Number::new(scope, timing.end_delay).into()),
        ("fill", v8str(scope, fill.as_str()).into()),
        ("iterationStart", v8::Number::new(scope, timing.iteration_start).into()),
        ("iterations", v8::Number::new(scope, timing.iterations).into()),
    ];
    members.into_iter().map(|(name, value)| (name.to_owned(), value)).collect()
}

/// `getTiming()`：返回页面设定的时间参数。
pub(crate) fn animation_effect_get_timing<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_effect(scope, args.this()) { return; }
    let timing = effect_state(scope, args.this()).borrow().timing.clone();
    let members = timing_members(scope, &timing, false);
    rv.set(plain_object(scope, members).into());
}

/// `getComputedTiming()`：时间参数加上此刻的进度。
pub(crate) fn animation_effect_get_computed_timing<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_effect(scope, args.this()) { return; }
    let timing = effect_state(scope, args.this()).borrow().timing.clone();
    let (local, rate) = match owner(scope, args.this()) {
        Some(animation) => (playback::current_time(scope, animation), state::animation_state(scope, animation).borrow().playback.rate),
        None => (None, 1.0),
    };
    let progress = timing.progress(local, rate);
    let mut members = timing_members(scope, &timing, true);
    for (name, value) in [("activeDuration", Some(timing.active_duration())), ("currentIteration", progress.iteration), ("endTime", Some(timing.end_time())), ("localTime", local), ("progress", progress.progress)] {
        members.push((name.to_owned(), playback::number_or_null(scope, value)));
    }
    rv.set(plain_object(scope, members).into());
}

/// `updateTiming()`：参数无效时抛出异常且不改动任何成员。
pub(crate) fn animation_effect_update_timing<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_effect(scope, args.this()) { return; }
    let timing = effect_state(scope, args.this()).borrow().timing.clone();
    let Some(timing) = effect_input::update_timing(scope, args.get(0), &timing) else { return };
    effect_state(scope, args.this()).borrow_mut().timing = timing;
    notify_owner(scope, args.this());
}

pub(super) fn target_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_keyframe_effect(scope, args.this()) { return; }
    rv.set(get_private_value(scope, args.this(), KEYFRAME_EFFECT_TARGET_SLOT).unwrap_or_else(|| v8::null(scope).into()));
}

pub(super) fn target_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_keyframe_effect(scope, args.this()) { return; }
    let value = args.get(0);
    if !value.is_null_or_undefined() && !v8::Local::<v8::Object>::try_from(value).is_ok_and(|target| web_api_interfaces::Element::is_instance(scope, target)) {
        throw_type_error(scope, "Failed to convert value to 'Element'.");
        return;
    }
    let value = if value.is_null_or_undefined() { v8::null(scope).into() } else { value };
    if let Some(animation) = owner(scope, args.this()) { playback::detach_target(scope, animation); }
    set_private_value(scope, args.this(), KEYFRAME_EFFECT_TARGET_SLOT, value);
    notify_owner(scope, args.this());
}

pub(super) fn composite_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_keyframe_effect(scope, args.this()) { return; }
    rv.set(bulk_value(scope, args.this(), COMPOSITE_KEY).unwrap_or_else(|| v8str(scope, "replace").into()));
}

/// 不是合法枚举值时按 WebIDL 规定忽略。
pub(super) fn composite_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_keyframe_effect(scope, args.this()) { return; }
    let Some(value) = args.get(0).to_string(scope) else { return };
    if matches!(value.to_rust_string_lossy(scope).as_str(), "replace" | "add" | "accumulate") {
        set_bulk_value(scope, args.this(), COMPOSITE_KEY, value.into());
    }
}

/// `pseudoElement` 只接受空值或以冒号开头的伪元素写法。
pub(super) fn pseudo_element_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_keyframe_effect(scope, args.this()) { return; }
    let value = if args.get(0).is_null_or_undefined() {
        v8::null(scope).into()
    } else {
        let Some(value) = args.get(0).to_string(scope) else { return };
        let text = value.to_rust_string_lossy(scope);
        if !text.starts_with(':') {
            crate::context_bootstrap::throw_dom_exception_value(scope, &format!("{text} is a syntactically invalid pseudo-element"), "SyntaxError");
            return;
        }
        value.into()
    };
    if let Some(animation) = owner(scope, args.this()) { playback::detach_target(scope, animation); }
    set_bulk_value(scope, args.this(), PSEUDO_ELEMENT_KEY, value);
    notify_owner(scope, args.this());
}

/// `getKeyframes()`：每次返回新对象，成员次序与 Chrome 一致。
pub(super) fn get_keyframes<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_keyframe_effect(scope, args.this()) { return; }
    let keyframes = effect_state(scope, args.this()).borrow().keyframes.clone();
    let mut frames = Vec::<v8::Local<'s, v8::Value>>::with_capacity(keyframes.len());
    for frame in keyframes.iter() {
        let easing = v8_string(scope, &frame.easing).map_or_else(|| v8::String::empty(scope).into(), Into::into);
        let mut members: Vec<(String, v8::Local<'s, v8::Value>)> = vec![
            ("offset".to_owned(), playback::number_or_null(scope, frame.offset)),
            ("easing".to_owned(), easing),
            ("composite".to_owned(), v8str(scope, frame.composite).into()),
        ];
        for value in &frame.values {
            if let Some(text) = v8_string(scope, &value.value) { members.push((value.name.clone(), text.into())); }
        }
        members.push(("computedOffset".to_owned(), v8::Number::new(scope, frame.computed_offset).into()));
        frames.push(plain_object(scope, members).into());
    }
    rv.set(v8::Array::new_with_elements(scope, &frames).into());
}

pub(super) fn set_keyframes<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_keyframe_effect(scope, args.this()) { return; }
    if args.length() == 0 {
        throw_type_error(scope, "1 argument required, but only 0 present.");
        return;
    }
    let Some(keyframes) = effect_input::convert_keyframes_argument(scope, args.get(0)) else { return };
    effect_state(scope, args.this()).borrow_mut().keyframes = Rc::new(keyframes);
    notify_owner(scope, args.this());
}
