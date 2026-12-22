//! `Element.animate()` 与 `KeyframeEffect` 构造函数共用的参数校验；检查顺序与文案对应 Blink 的 `TimingInput::Convert` 和 `EffectInput::Convert`。

use super::*;
use crate::native_bridge::element::is_valid_timing_function;
use crate::webidl;

const DURATION_ERROR: &str = "duration must be non-negative or auto";

#[derive(Clone, Copy, webidl::WebIdlEnum)]
#[webidl(name = "FillMode", rename_all = "kebab-case")]
enum FillMode { None, Forwards, Backwards, Both, Auto }

#[derive(Clone, Copy, webidl::WebIdlEnum)]
#[webidl(name = "PlaybackDirection", rename_all = "kebab-case")]
enum PlaybackDirection { Normal, Reverse, Alternate, AlternateReverse }

#[derive(Clone, Copy, webidl::WebIdlEnum)]
#[webidl(name = "CompositeOperation", rename_all = "kebab-case")]
enum CompositeOperation { Replace, Add, Accumulate }

#[derive(Clone, Copy, webidl::WebIdlEnum)]
#[webidl(name = "CompositeOperationOrAuto", rename_all = "kebab-case")]
enum CompositeOperationOrAuto { Replace, Add, Accumulate, Auto }

/// 校验时间参数与关键帧；失败时已抛出异常并返回 None。
///
/// `keyframes` 可为 null、属性索引对象或可迭代对象；可迭代对象只遍历一次，返回收集成数组的结果，调用方必须改用返回值。
/// `options` 为数值时按 `duration` 处理。异常不带外层前缀，由传播回调按公开成员补全。
pub(super) fn convert_effect_input<'s>(scope: &mut v8::PinScope<'s, '_>, keyframes: v8::Local<'s, v8::Value>, options: v8::Local<'s, v8::Value>) -> Option<v8::Local<'s, v8::Value>> {
    if !keyframes.is_object() && !keyframes.is_null_or_undefined() {
        throw_type_error(scope, "parameter 1 is not of type 'object'.");
        return None;
    }
    let result = convert_timing(scope, options).and_then(|()| convert_keyframes(scope, keyframes));
    result.map_err(|error| if let Some(error) = error { webidl::throw_error(scope, &error) }).ok()
}

/// 转换出错时的结果：`Some` 为待抛的 WebIDL 错误，`None` 表示异常已经抛出。
type InputResult<T> = Result<T, Option<webidl::WebIdlError>>;

/// 抛出一条 TypeError 并返回“已抛出”标记。
fn fail<T>(scope: &mut v8::PinScope<'_, '_>, message: &str) -> InputResult<T> {
    throw_type_error(scope, message);
    Err(None)
}

/// 校验 `EffectTiming` 与 `KeyframeEffectOptions`；成员按 WebIDL 规定的字母序读取，全部读完才做取值检查。
fn convert_timing<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Value>) -> InputResult<()> {
    let Ok(object) = v8::Local::<v8::Object>::try_from(options) else {
        // 数值参数即 duration；undefined 与 null 使用默认值。
        let invalid = !options.is_null_or_undefined() && options.number_value(scope).is_none_or(|duration| duration.is_nan() || duration < 0.0);
        return if invalid { fail(scope, DURATION_ERROR) } else { Ok(()) };
    };
    let timing = |member| webidl::Context::member("EffectTiming", member);
    webidl::optional_member::<webidl::Double>(scope, object, "delay", timing("delay"))?;
    webidl::optional_member::<webidl::EnumValue<PlaybackDirection>>(scope, object, "direction", timing("direction"))?;
    let duration = webidl::property_result(scope, object, "duration", timing("duration"))?.filter(|duration| !duration.is_undefined());
    let easing = webidl::optional_member::<webidl::DomString>(scope, object, "easing", timing("easing"))?;
    webidl::optional_member::<webidl::Double>(scope, object, "endDelay", timing("endDelay"))?;
    webidl::optional_member::<webidl::EnumValue<FillMode>>(scope, object, "fill", timing("fill"))?;
    let iteration_start = webidl::optional_member::<webidl::Double>(scope, object, "iterationStart", timing("iterationStart"))?;
    let iterations = webidl::optional_member::<webidl::UnrestrictedDouble>(scope, object, "iterations", timing("iterations"))?;
    webidl::optional_member::<webidl::EnumValue<CompositeOperation>>(scope, object, "composite", webidl::Context::member("KeyframeEffectOptions", "composite"))?;
    if iteration_start.is_some_and(|start| start.0 < 0.0) { return fail(scope, "iterationStart must be non-negative"); }
    if iterations.is_some_and(|count| count.0.is_nan() || count.0 < 0.0) { return fail(scope, "iterationCount must be non-negative"); }
    if let Some(duration) = duration {
        let valid = if duration.is_number() { duration.number_value(scope).is_some_and(|duration| duration >= 0.0) } else { duration.is_object() || duration.to_rust_string_lossy(scope) == "auto" };
        if !valid { return fail(scope, DURATION_ERROR); }
    }
    match easing { Some(easing) => check_easing(scope, &easing.0), None => Ok(()) }
}

/// 校验关键帧并返回后续使用的值；数组形式逐帧检查，对象形式检查 `offset`/`easing`/`composite` 的单值或列表。
fn convert_keyframes<'s>(scope: &mut v8::PinScope<'s, '_>, keyframes: v8::Local<'s, v8::Value>) -> InputResult<v8::Local<'s, v8::Value>> {
    let Ok(object) = v8::Local::<v8::Object>::try_from(keyframes) else { return Ok(keyframes) };
    let context = webidl::Context::argument("Element.animate", 1);
    let (mut offsets, mut easings) = (Vec::new(), Vec::<String>::new());
    let Some(frames) = webidl::convert_optional_sequence::<v8::Local<'s, v8::Value>>(scope, keyframes, context, &())? else {
        for composite in member_values(scope, object, "composite")? {
            webidl::convert::<webidl::EnumValue<CompositeOperationOrAuto>>(scope, composite, webidl::Context::member("BasePropertyIndexedKeyframe", "composite"))?;
        }
        let values = member_values(scope, object, "easing")?;
        easings.extend(values.into_iter().map(|easing| easing.to_rust_string_lossy(scope)));
        offsets.extend(member_values(scope, object, "offset")?);
        check_offsets(scope, &offsets)?;
        for easing in &easings { check_easing(scope, easing)?; }
        return Ok(keyframes);
    };
    for frame in &frames.0 {
        let Ok(frame) = v8::Local::<v8::Object>::try_from(*frame) else {
            if frame.is_null_or_undefined() { continue; }
            return fail(scope, "Keyframes must be objects, or null or undefined");
        };
        let base = |member| webidl::Context::member("BaseKeyframe", member);
        webidl::optional_member::<webidl::EnumValue<CompositeOperationOrAuto>>(scope, frame, "composite", base("composite"))?;
        easings.extend(webidl::optional_member::<webidl::DomString>(scope, frame, "easing", base("easing"))?.map(|easing| easing.0));
        offsets.extend(webidl::property_result(scope, frame, "offset", base("offset"))?);
    }
    check_offsets(scope, &offsets)?;
    for easing in &easings { check_easing(scope, easing)?; }
    Ok(v8::Array::new_with_elements(scope, &frames.0).into())
}

/// 读取属性索引关键帧的一个成员；数组展开为多个值，undefined 视为没有。
fn member_values<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, member: &'static str) -> InputResult<Vec<v8::Local<'s, v8::Value>>> {
    let context = webidl::Context::member("BasePropertyIndexedKeyframe", member);
    let Some(value) = webidl::property_result(scope, object, member, context)?.filter(|value| !value.is_undefined()) else { return Ok(Vec::new()) };
    if !value.is_object() { return Ok(vec![value]); }
    Ok(webidl::convert_optional_sequence::<v8::Local<'s, v8::Value>>(scope, value, context, &())?.map_or_else(|| vec![value], |values| values.0))
}

/// 检查数值偏移的范围与顺序；null、字符串和 CSS 数值对象不参与比较。
fn check_offsets(scope: &mut v8::PinScope<'_, '_>, offsets: &[v8::Local<'_, v8::Value>]) -> InputResult<()> {
    let numbers: Vec<f64> = offsets.iter().filter(|offset| offset.is_number()).filter_map(|offset| offset.number_value(scope)).collect();
    if numbers.iter().any(|offset| !(0.0..=1.0).contains(offset)) { return fail(scope, "Offsets must be null or in the range [0,1]."); }
    if !numbers.is_sorted() { return fail(scope, "Offsets must be monotonically non-decreasing."); }
    Ok(())
}

/// 检查单个缓动函数文本。
fn check_easing(scope: &mut v8::PinScope<'_, '_>, easing: &str) -> InputResult<()> {
    if is_valid_timing_function(easing) { Ok(()) } else { fail(scope, &format!("'{easing}' is not a valid value for easing")) }
}
