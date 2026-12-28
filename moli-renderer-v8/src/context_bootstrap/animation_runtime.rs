//! Web Animations 的脚本接口；计时与取值见 `crate::web_animations`，状态机见 `playback`。

use super::*;
use super::bulk_surface::{bulk_value, set_bulk_value};
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;

use crate::native_bridge::{JsContextHost, node_runtime_and_handle_from_object};
use crate::util::{get_private_object, get_private_value, set_private_value};

mod effect;
mod effect_input;
mod playback;
mod range;
mod state;

pub(crate) use effect::{animation_effect_get_computed_timing, animation_effect_get_timing, animation_effect_update_timing};
pub(crate) use playback::update_animations_for_frame;

const ANIMATION_ID_SLOT: &str = "__moliAnimationId";
const ANIMATION_EFFECT_SLOT: &str = "__moliAnimationEffect";
const ANIMATION_TIMELINE_SLOT: &str = "__moliAnimationTimeline";
const CSS_ANIMATION_TARGET_SLOT: &str = "__moliCssAnimationTarget";
const KEYFRAME_EFFECT_TARGET_SLOT: &str = "__moliKeyframeEffectTarget";

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Animation, enumerable)]
struct AnimationPrototypeMethodsDeclaration {
    #[webapi(
        accessor_property,
        getter = animation_effect_getter,
        setter = animation_effect_setter
    )]
    effect: (),
    #[webapi(
        accessor_property,
        getter = animation_timeline_getter,
        setter = animation_timeline_setter
    )]
    timeline: (),
    #[webapi(
        accessor_property = "startTime",
        getter = animation_start_time_getter,
        setter = animation_start_time_setter
    )]
    start_time: (),
    #[webapi(accessor_property = "currentTime", getter = animation_current_time_getter, setter = animation_current_time_setter)]
    current_time: (),
    #[webapi(
        accessor_property = "playbackRate",
        getter = animation_playback_rate_getter,
        setter = animation_playback_rate_setter
    )]
    playback_rate: (),
    #[webapi(
        accessor_property = "rangeStart",
        getter = range::getter,
        setter = range::setter,
        data = v8::Boolean::new(scope, false)
    )]
    range_start: (),
    #[webapi(
        accessor_property = "rangeEnd",
        getter = range::getter,
        setter = range::setter,
        data = v8::Boolean::new(scope, true)
    )]
    range_end: (),
    #[webapi(
        accessor_property = "playState",
        getter = animation_play_state_getter
    )]
    play_state: (),
    #[webapi(accessor_property = "replaceState", getter = animation_replace_state_getter)]
    replace_state: (),
    #[webapi(accessor_property, getter = animation_pending_getter)]
    pending: (),
    #[webapi(
        accessor_property,
        getter = animation_id_getter_callback,
        setter = animation_id_setter_callback
    )]
    id: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "Animation"))]
    onfinish: (),
    #[webapi(
        accessor_property = "oncancel",
        getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback,
        setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback,
        data = crate::util::v8str(scope, "Animation")
    )]
    oncancel: (),
    #[webapi(
        accessor_property = "onremove",
        getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback,
        setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback,
        data = crate::util::v8str(scope, "Animation")
    )]
    onremove: (),
    #[webapi(accessor_property, getter = animation_finished_getter, returns_promise)]
    finished: (),
    #[webapi(accessor_property, getter = animation_ready_getter, returns_promise)]
    ready: (),
    #[webapi(
        method,
        length = 0,
        callback = animation_cancel_callback
    )]
    cancel: (),
    #[webapi(
        method,
        length = 0,
        callback = animation_commit_styles_callback
    )]
    commit_styles: (),
    #[webapi(method, length = 0, callback = animation_finish_callback)]
    finish: (),
    #[webapi(method, length = 0, callback = animation_pause_callback)]
    pause: (),
    #[webapi(method = "persist", length = 0, callback = animation_persist_callback)]
    persist: (),
    #[webapi(method, length = 0, callback = animation_play_callback)]
    play: (),
    #[webapi(method, length = 0, callback = animation_reverse_callback)]
    reverse: (),
    #[webapi(method = "updatePlaybackRate", length = 1, callback = animation_update_playback_rate_callback)]
    update_playback_rate: (),
    #[webapi(accessor_property = "overallProgress", getter = animation_overall_progress_getter)]
    overall_progress: (),
}

fn animation_id_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_animation_receiver(scope, args.this()) {
        return;
    }
    let id = get_private_value(scope, args.this(), ANIMATION_ID_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_default();
    if let Some(id) = v8_string(scope, &id) {
        rv.set(id.into());
    }
}

fn animation_id_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !require_animation_receiver(scope, args.this()) {
        return;
    }
    let id = match crate::webidl::convert::<crate::webidl::DomString>(
        scope,
        args.get(0),
        crate::webidl::Context::member("Animation", "id"),
    ) {
        Ok(id) => id.0,
        Err(error) => {
            crate::webidl::throw_error(scope, &error);
            return;
        }
    };
    if let Some(id) = v8_string(scope, &id) {
        set_private_value(scope, args.this(), ANIMATION_ID_SLOT, id.into());
    }
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::KeyframeEffect, enumerable)]
struct KeyframeEffectPrototypeDeclaration {
    #[webapi(accessor_property = "target", getter = effect::target_getter, setter = effect::target_setter)]
    r#target: (),
    #[webapi(accessor_property = "pseudoElement", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = effect::pseudo_element_setter, data = crate::util::v8str(scope, "KeyframeEffect"))]
    r#pseudo_element: (),
    #[webapi(accessor_property = "composite", getter = effect::composite_getter, setter = effect::composite_setter)]
    r#composite: (),
    #[webapi(method = "getKeyframes", length = 0, callback = effect::get_keyframes)]
    r#get_keyframes: (),
    #[webapi(method, length = 1, callback = effect::set_keyframes)]
    set_keyframes: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Element, enumerable)]
struct ElementAnimationPrototypeDeclaration {
    #[webapi(method, length = 1, callback = element_animate_callback)]
    animate: (),
    #[webapi(method, length = 0, callback = element_get_animations_callback)]
    get_animations: (),
}

pub(super) fn install_animation_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    let prototype = template.prototype_template(scope);
    match interface_name {
        "Animation" => {
            AnimationPrototypeMethodsDeclaration::initialize_prototype_template(scope, prototype);
        }
        "KeyframeEffect" => {
            KeyframeEffectPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Element" => {
            ElementAnimationPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        _ => {}
    }
}

pub(super) fn animation_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !is_effect_or_nullish(scope, args.get(0)) {
        throw_type_error(scope, "parameter 1 is not of type 'AnimationEffect'.");
        return;
    }
    let timeline = args.get(1);
    if !is_timeline_or_nullish(scope, timeline) {
        throw_type_error(scope, "parameter 2 is not of type 'AnimationTimeline'.");
        return;
    }
    initialize_animation(scope, args.this(), args.get(0), timeline);
    rv.set(args.this().into());
}

pub(super) fn keyframe_effect_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    // 一个参数是复制已有效果，否则第一个参数是目标元素或 null。
    let target = v8::Local::<v8::Object>::try_from(args.get(0)).ok();
    if args.length() == 1 {
        let Some(source) = target.filter(|target| web_api_interfaces::KeyframeEffect::is_instance(scope, *target)) else {
            throw_type_error(scope, "parameter 1 is not of type 'KeyframeEffect'.");
            return;
        };
        effect::copy(scope, args.this(), source);
    } else {
        if !args.get(0).is_null_or_undefined() && !target.is_some_and(|target| web_api_interfaces::Element::is_instance(scope, target)) {
            throw_type_error(scope, "parameter 1 is not of type 'Element'.");
            return;
        }
        let Some(input) = effect_input::convert_effect_input(scope, args.get(1), 2, args.get(2)) else { return };
        effect::initialize(scope, args.this(), args.get(0), input);
    }
    rv.set(args.this().into());
}

/// 是否为 `AnimationEffect` 或空值。
fn is_effect_or_nullish<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> bool {
    value.is_null_or_undefined() || v8::Local::<v8::Object>::try_from(value).is_ok_and(|effect| web_api_interfaces::AnimationEffect::is_instance(scope, effect))
}

/// 是否为 `AnimationTimeline` 或空值。
fn is_timeline_or_nullish<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> bool {
    value.is_null_or_undefined() || v8::Local::<v8::Object>::try_from(value).is_ok_and(|timeline| web_api_interfaces::AnimationTimeline::is_instance(scope, timeline))
}

/// 未指定时间线时使用当前文档的 `document.timeline`。
fn default_timeline<'s>(scope: &mut v8::PinScope<'s, '_>) -> v8::Local<'s, v8::Value> {
    crate::context_bootstrap::range::current_document_object(scope)
        .and_then(|document| crate::native_bridge::document::document_object(scope, document, "timeline"))
        .unwrap_or_else(|| v8::null(scope).into())
}

/// 填好新动画的效果与时间线；`timeline` 为 undefined 时使用文档时间线。
fn initialize_animation<'s>(scope: &mut v8::PinScope<'s, '_>, animation: v8::Local<'s, v8::Object>, effect: v8::Local<'s, v8::Value>, timeline: v8::Local<'s, v8::Value>) {
    let _ = web_api_interfaces::initialize(scope, animation, "Animation");
    // 先分配编号，合成顺序按创建先后。
    let _ = state::animation_order(scope, animation);
    let timeline = if timeline.is_undefined() { default_timeline(scope) } else { timeline };
    set_private_value(scope, animation, ANIMATION_TIMELINE_SLOT, timeline);
    attach_effect(scope, animation, effect);
}

/// 关联效果；效果原来属于别的动画时，从那个动画上摘下。
fn attach_effect<'s>(scope: &mut v8::PinScope<'s, '_>, animation: v8::Local<'s, v8::Object>, value: v8::Local<'s, v8::Value>) {
    let effect = v8::Local::<v8::Object>::try_from(value).ok();
    if let Some(previous) = effect.and_then(|effect| effect::owner(scope, effect)).filter(|previous| !previous.strict_equals(animation.into())) {
        replace_effect(scope, previous, None);
    }
    replace_effect(scope, animation, effect);
}

fn replace_effect<'s>(scope: &mut v8::PinScope<'s, '_>, animation: v8::Local<'s, v8::Object>, effect: Option<v8::Local<'s, v8::Object>>) {
    if let Some(previous) = get_private_object(scope, animation, ANIMATION_EFFECT_SLOT) {
        playback::detach_target(scope, animation);
        effect::set_owner(scope, previous, None);
    }
    let value = effect.map_or_else(|| v8::null(scope).into(), Into::into);
    set_private_value(scope, animation, ANIMATION_EFFECT_SLOT, value);
    if let Some(effect) = effect { effect::set_owner(scope, effect, Some(animation)); }
    playback::effect_changed(scope, animation);
}

fn require_animation_receiver<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>) -> bool {
    if web_api_interfaces::Animation::is_instance(scope, receiver) {
        return true;
    }
    throw_type_error(scope, "Illegal invocation");
    false
}

fn animation_play_state_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    let state = playback::play_state(scope, args.this());
    rv.set(v8str(scope, state).into());
}

fn animation_replace_state_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    let state = state::animation_state(scope, args.this()).borrow().replace_state;
    rv.set(v8str(scope, state.as_str()).into());
}

fn animation_pending_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    rv.set_bool(state::animation_state(scope, args.this()).borrow().pending.is_some());
}

fn animation_overall_progress_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    let progress = playback::overall_progress(scope, args.this());
    rv.set(playback::number_or_null(scope, progress));
}

/// 返回 Promise 的访问器由声明层把非法接收者的异常转成拒绝。
fn animation_ready_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    if let Some(promise) = playback::ready_promise(scope, args.this()) { rv.set(promise.into()); }
}

fn animation_finished_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    if let Some(promise) = playback::finished_promise(scope, args.this()) { rv.set(promise.into()); }
}

fn animation_effect_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    rv.set(get_private_value(scope, args.this(), ANIMATION_EFFECT_SLOT).unwrap_or_else(|| v8::null(scope).into()));
}

fn animation_effect_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    if !is_effect_or_nullish(scope, args.get(0)) {
        throw_type_error(scope, "Failed to convert value to 'AnimationEffect'.");
        return;
    }
    attach_effect(scope, args.this(), args.get(0));
}

fn animation_timeline_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    rv.set(get_private_value(scope, args.this(), ANIMATION_TIMELINE_SLOT).unwrap_or_else(|| v8::null(scope).into()));
}

fn animation_timeline_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    if !is_timeline_or_nullish(scope, args.get(0)) {
        throw_type_error(scope, "Failed to convert value to 'AnimationTimeline'.");
        return;
    }
    let value = if args.get(0).is_null_or_undefined() { v8::null(scope).into() } else { args.get(0) };
    playback::set_timeline(scope, args.this(), value);
}

/// 把 `CSSNumberish` 转成毫秒数；失败时已抛出异常并返回 `Err`，空值返回 `Ok(None)`。
fn time_value<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, member: &str) -> Result<Option<f64>, ()> {
    if value.is_null_or_undefined() { return Ok(None); }
    if let Ok(object) = v8::Local::<v8::Object>::try_from(value)
        && web_api_interfaces::CSSNumericValue::is_instance(scope, object)
    {
        let time = crate::context_bootstrap::css_runtime::typed_om::css_unit_value(scope, object).and_then(|(number, unit)| match unit.as_str() {
            "ms" | "number" => Some(number),
            "s" => Some(number * 1000.0),
            _ => None,
        });
        if time.is_none() {
            throw_type_error(scope, &format!("Invalid {member}. CSSNumericValue must be either a number or a time value for time based animations."));
        }
        return time.map(Some).ok_or(());
    }
    let Some(number) = value.number_value(scope) else { return Err(()) };
    if !number.is_finite() {
        throw_type_error(scope, "The provided double value is non-finite.");
        return Err(());
    }
    Ok(Some(number))
}

fn animation_start_time_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    let start = state::animation_state(scope, args.this()).borrow().playback.start_time;
    rv.set(playback::number_or_null(scope, start));
}

fn animation_start_time_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    if let Ok(start) = time_value(scope, args.get(0), "startTime") { playback::set_start_time(scope, args.this(), start); }
}

fn animation_current_time_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    let time = playback::current_time(scope, args.this());
    rv.set(playback::number_or_null(scope, time));
}

fn animation_current_time_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    match time_value(scope, args.get(0), "currentTime") {
        Ok(Some(time)) => playback::set_current_time(scope, args.this(), time),
        Ok(None) if playback::current_time(scope, args.this()).is_some() => throw_type_error(scope, "currentTime may not be changed from resolved to unresolved"),
        Ok(None) | Err(()) => {}
    }
}

fn animation_playback_rate_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    rv.set_double(state::animation_state(scope, args.this()).borrow().playback.rate);
}

fn playback_rate_argument<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<f64> {
    let rate = value.number_value(scope)?;
    if !rate.is_finite() {
        throw_type_error(scope, "The provided double value is non-finite.");
        return None;
    }
    Some(rate)
}

fn animation_playback_rate_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    if let Some(rate) = playback_rate_argument(scope, args.get(0)) { playback::set_playback_rate(scope, args.this(), rate); }
}

fn animation_update_playback_rate_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    if args.length() == 0 {
        throw_type_error(scope, "1 argument required, but only 0 present.");
        return;
    }
    if let Some(rate) = playback_rate_argument(scope, args.get(0)) { playback::update_playback_rate(scope, args.this(), rate); }
}

fn animation_play_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if require_animation_receiver(scope, args.this()) { let _ = playback::play(scope, args.this(), true); }
}

fn animation_pause_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if require_animation_receiver(scope, args.this()) { playback::pause(scope, args.this()); }
}

fn animation_cancel_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if require_animation_receiver(scope, args.this()) { playback::cancel(scope, args.this()); }
}

fn animation_finish_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if require_animation_receiver(scope, args.this()) { playback::finish(scope, args.this()); }
}

fn animation_reverse_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if require_animation_receiver(scope, args.this()) { playback::reverse(scope, args.this()); }
}

fn animation_persist_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if require_animation_receiver(scope, args.this()) { playback::persist(scope, args.this()); }
}

fn animation_commit_styles_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    if !require_animation_receiver(scope, args.this()) { return; }
    match get_private_object(scope, args.this(), CSS_ANIMATION_TARGET_SLOT) {
        Some(target) => commit_css_animation_styles(scope, target),
        None => playback::commit_styles(scope, args.this()),
    }
}

pub(crate) fn element_animate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if args.length() == 0 {
        throw_type_error(scope, "1 argument required, but only 0 present.");
        return;
    }
    let Some(input) = effect_input::convert_effect_input(scope, args.get(0), 1, args.get(1)) else { return };
    let (mut timeline, mut id) = (v8::undefined(scope).into(), None);
    let mut ranges = [None, None];
    if let Ok(options) = v8::Local::<v8::Object>::try_from(args.get(1)) {
        id = match crate::webidl::optional_member::<crate::webidl::DomString>(scope, options, "id", crate::webidl::Context::member("KeyframeAnimationOptions", "id")) {
            Ok(id) => id.map(|id| id.0),
            Err(error) => {
                crate::webidl::throw_error(scope, &error);
                return;
            }
        };
        for (end, name) in [(true, "rangeEnd"), (false, "rangeStart")] {
            let Some(value) = options.get(scope, v8str(scope, name).into()) else { return };
            // 选项里没给或给 undefined 是 `normal`；省略终点偏移量时取 100%。
            if value.is_undefined() { continue; }
            let Some(range) = range::convert(scope, value, if end { 100.0 } else { 0.0 }, true) else { return };
            ranges[usize::from(end)] = range;
        }
        let Some(value) = options.get(scope, v8str(scope, "timeline").into()) else { return };
        if !is_timeline_or_nullish(scope, value) {
            throw_type_error(scope, "Failed to read the 'timeline' property from 'KeyframeAnimationOptions': Failed to convert value to 'AnimationTimeline'.");
            return;
        }
        timeline = value;
    }
    let Some(effect) = super::constructors::data_objects::new_interface_object(scope, "KeyframeEffect") else { return };
    effect::initialize(scope, effect, args.this().into(), input);
    let Some(animation) = super::constructors::data_objects::new_interface_object(scope, "Animation") else { return };
    initialize_animation(scope, animation, effect.into(), timeline);
    for (end, range) in [false, true].into_iter().zip(ranges) { if range.is_some() { range::store(scope, animation, end, range); } }
    if let Some(id) = id.and_then(|id| v8_string(scope, &id)) { set_private_value(scope, animation, ANIMATION_ID_SLOT, id.into()); }
    // 时间线为 null 的动画没有当前时间，保持 idle。
    if !timeline.is_null() && !playback::play(scope, animation, true) { return; }
    rv.set(animation.into());
}

/// `getAnimations({ subtree })` 的字典参数；失败时已抛出异常并返回 `None`。
fn subtree_option<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Value>) -> Option<bool> {
    if options.is_null_or_undefined() { return Some(false); }
    let Ok(options) = v8::Local::<v8::Object>::try_from(options) else {
        throw_type_error(scope, "The provided value is not of type 'GetAnimationsOptions'.");
        return None;
    };
    Some(options.get(scope, v8str(scope, "subtree").into())?.boolean_value(scope))
}

pub(crate) fn element_get_animations_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(subtree) = subtree_option(scope, args.get(0)) else { return };
    let mut animations = Vec::<v8::Local<'s, v8::Value>>::new();
    if let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object(scope, args.this()) {
        let relevant = playback::relevant_animations(scope, |host, target| target == handle || (subtree && host.dom_host().dom().contains(handle, target)));
        animations.extend(relevant.into_iter().map(v8::Local::<v8::Value>::from));
        if crate::native_bridge::element::css_animation_start_applies(unsafe { &*runtime_ptr }, handle)
            && let Some(animation) = new_css_animation(scope, args.this())
        {
            animations.push(animation.into());
        }
    }
    rv.set(v8::Array::new_with_elements(scope, &animations).into());
}

/// `document.getAnimations()` 与 `shadowRoot.getAnimations()`：`root` 之内全部有效的脚本动画。
///
/// shortcut: 不含样式表定义的 CSS 动画; 页面依赖时再与 CSS 动画的对象模型一起补。
pub(crate) fn animations_in_root<'s>(scope: &mut v8::PinScope<'s, '_>, root: crate::document_runtime::DomHandle) -> v8::Local<'s, v8::Array> {
    let animations = playback::relevant_animations(scope, |host, target| host.dom_host().dom().contains(root, target))
        .into_iter()
        .map(v8::Local::<v8::Value>::from)
        .collect::<Vec<_>>();
    v8::Array::new_with_elements(scope, &animations)
}

/// 样式表动画对应的 `Animation`：一直处于播放中，只用于 `commitStyles()`。
fn new_css_animation<'s>(scope: &mut v8::PinScope<'s, '_>, target: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    let effect = super::constructors::data_objects::new_interface_object(scope, "KeyframeEffect")?;
    let undefined = v8::undefined(scope).into();
    let mut input = effect_input::convert_effect_input(scope, undefined, 1, undefined)?;
    input.timing.duration = Some(f64::INFINITY);
    effect::initialize(scope, effect, target.into(), input);
    let animation = super::constructors::data_objects::new_interface_object(scope, "Animation")?;
    initialize_animation(scope, animation, effect.into(), undefined);
    {
        let state = state::animation_state(scope, animation);
        state.borrow_mut().playback.start_time = Some(0.0);
    }
    set_private_value(scope, animation, CSS_ANIMATION_TARGET_SLOT, target.into());
    Some(animation)
}

fn commit_css_animation_styles<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
) {
    let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object(scope, target) else {
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let Some(transform) =
        crate::native_bridge::element::active_css_animation_transform_value(runtime, handle)
    else {
        return;
    };
    set_inline_style(scope, runtime_ptr, handle, "transform", &transform);
}

/// 写入元素的内联样式；直接取内部样式对象，不读取网页可见的 `style` 属性。
fn set_inline_style(scope: &mut v8::PinScope<'_, '_>, host: *mut JsContextHost, handle: crate::document_runtime::DomHandle, property: &str, value: &str) {
    let Some(style) = crate::native_bridge::element::style_for_element_handle(scope, host, handle) else { return };
    let Some(value) = v8_string(scope, value) else { return };
    let _ = crate::native_bridge::element::set_live_style_named_property_value(scope, style, property, value.into());
}
