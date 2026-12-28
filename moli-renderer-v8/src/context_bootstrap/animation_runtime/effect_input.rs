//! `Element.animate()`、`KeyframeEffect` 与 `updateTiming()` 共用的参数转换；检查顺序与文案对应 Blink 的 `TimingInput` 和 `EffectInput`。

use super::*;
use crate::native_bridge::element::normalize_timing_function_value;
use crate::web_animations::{self, EffectTiming, Keyframe, KeyframeValue};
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

impl From<FillMode> for web_animations::FillMode {
    fn from(fill: FillMode) -> Self {
        match fill {
            FillMode::None => Self::None,
            FillMode::Forwards => Self::Forwards,
            FillMode::Backwards => Self::Backwards,
            FillMode::Both => Self::Both,
            FillMode::Auto => Self::Auto,
        }
    }
}

impl From<PlaybackDirection> for web_animations::PlaybackDirection {
    fn from(direction: PlaybackDirection) -> Self {
        match direction {
            PlaybackDirection::Normal => Self::Normal,
            PlaybackDirection::Reverse => Self::Reverse,
            PlaybackDirection::Alternate => Self::Alternate,
            PlaybackDirection::AlternateReverse => Self::AlternateReverse,
        }
    }
}

impl CompositeOperation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Replace => "replace",
            Self::Add => "add",
            Self::Accumulate => "accumulate",
        }
    }
}

impl CompositeOperationOrAuto {
    fn as_str(self) -> &'static str {
        match self {
            Self::Replace => "replace",
            Self::Add => "add",
            Self::Accumulate => "accumulate",
            Self::Auto => "auto",
        }
    }
}

/// 效果的全部构造参数。
pub(super) struct EffectInput<'s> {
    pub(super) timing: EffectTiming,
    pub(super) keyframes: Vec<Keyframe>,
    pub(super) composite: &'static str,
    pub(super) iteration_composite: Option<v8::Local<'s, v8::Value>>,
    pub(super) pseudo_element: Option<v8::Local<'s, v8::Value>>,
}

/// 转换时间参数与关键帧；失败时已抛出异常并返回 `None`。
///
/// `position` 是关键帧在公开方法里的参数序号，用于报错。`keyframes` 可为 null、属性索引对象或可迭代对象；`options` 为数值时按 `duration` 处理。
/// 异常不带外层前缀，由传播回调按公开成员补全。
pub(super) fn convert_effect_input<'s>(scope: &mut v8::PinScope<'s, '_>, keyframes: v8::Local<'s, v8::Value>, position: u32, options: v8::Local<'s, v8::Value>) -> Option<EffectInput<'s>> {
    if !keyframes.is_object() && !keyframes.is_null_or_undefined() {
        throw_type_error(scope, &format!("parameter {position} is not of type 'object'."));
        return None;
    }
    let mut input = EffectInput { timing: EffectTiming::default(), keyframes: Vec::new(), composite: "replace", iteration_composite: None, pseudo_element: None };
    let result = convert_options(scope, options, &mut input).and_then(|()| convert_keyframes(scope, keyframes));
    input.keyframes = finish(scope, result)?;
    if let Some(text) = input.pseudo_element.map(|value| value.to_rust_string_lossy(scope)).filter(|text| !text.starts_with(':')) {
        crate::context_bootstrap::throw_dom_exception_value(scope, &format!("{text} is a syntactically invalid pseudo-element"), "SyntaxError");
        return None;
    }
    Some(input)
}

/// `updateTiming()`：只改写出现的成员；失败时已抛出异常、不改动 `timing` 并返回 `None`。
pub(super) fn update_timing<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Value>, timing: &EffectTiming) -> Option<EffectTiming> {
    if options.is_null_or_undefined() {
        return Some(timing.clone());
    }
    let Ok(options) = v8::Local::<v8::Object>::try_from(options) else {
        throw_type_error(scope, "The provided value is not of type 'OptionalEffectTiming'.");
        return None;
    };
    let result = convert_timing(scope, options, "OptionalEffectTiming", timing.clone(), |_, _| Ok(()));
    finish(scope, result)
}

/// `setKeyframes()`；失败时已抛出异常并返回 `None`。
pub(super) fn convert_keyframes_argument<'s>(scope: &mut v8::PinScope<'s, '_>, keyframes: v8::Local<'s, v8::Value>) -> Option<Vec<Keyframe>> {
    if !keyframes.is_object() && !keyframes.is_null_or_undefined() {
        throw_type_error(scope, "parameter 1 is not of type 'object'.");
        return None;
    }
    let result = convert_keyframes(scope, keyframes);
    finish(scope, result)
}

/// 转换出错时的结果：`Some` 为待抛的 WebIDL 错误，`None` 表示异常已经抛出。
type InputResult<T> = Result<T, Option<webidl::WebIdlError>>;

fn finish<T>(scope: &mut v8::PinScope<'_, '_>, result: InputResult<T>) -> Option<T> {
    result.map_err(|error| if let Some(error) = error { webidl::throw_error(scope, &error) }).ok()
}

/// 抛出一条 TypeError 并返回“已抛出”标记。
fn fail<T>(scope: &mut v8::PinScope<'_, '_>, message: &str) -> InputResult<T> {
    throw_type_error(scope, message);
    Err(None)
}

/// 转换 `(unrestricted double or KeyframeEffectOptions)`。
fn convert_options<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Value>, input: &mut EffectInput<'s>) -> InputResult<()> {
    let Ok(object) = v8::Local::<v8::Object>::try_from(options) else {
        // 数值参数即 duration；undefined 与 null 使用默认值。
        if options.is_null_or_undefined() { return Ok(()); }
        let Some(duration) = options.number_value(scope).filter(|duration| *duration >= 0.0) else { return fail(scope, DURATION_ERROR) };
        input.timing.duration = Some(duration);
        return Ok(());
    };
    let timing = convert_timing(scope, object, "EffectTiming", EffectTiming::default(), |scope, object| {
        let options = |member| webidl::Context::member("KeyframeEffectOptions", member);
        if let Some(composite) = webidl::optional_member::<webidl::EnumValue<CompositeOperation>>(scope, object, "composite", options("composite"))? {
            input.composite = composite.0.as_str();
        }
        for (member, slot) in [("iterationComposite", &mut input.iteration_composite), ("pseudoElement", &mut input.pseudo_element)] {
            *slot = match webidl::property_result(scope, object, member, options(member))? {
                Some(value) if !value.is_null_or_undefined() => value.to_string(scope).map(Into::into),
                _ => None,
            };
        }
        Ok(())
    })?;
    input.timing = timing;
    Ok(())
}

/// 转换时间参数字典；成员按 WebIDL 规定的字母序读取，全部读完才做取值检查。`extra` 读取派生字典的成员。
fn convert_timing<'s, 'i>(
    scope: &mut v8::PinScope<'s, 'i>,
    object: v8::Local<'s, v8::Object>,
    dictionary: &'static str,
    mut timing: EffectTiming,
    extra: impl FnOnce(&mut v8::PinScope<'s, 'i>, v8::Local<'s, v8::Object>) -> InputResult<()>,
) -> InputResult<EffectTiming> {
    let context = |member| webidl::Context::member(dictionary, member);
    if let Some(delay) = webidl::optional_member::<webidl::Double>(scope, object, "delay", context("delay"))? { timing.delay = delay.0; }
    if let Some(direction) = webidl::optional_member::<webidl::EnumValue<PlaybackDirection>>(scope, object, "direction", context("direction"))? { timing.direction = direction.0.into(); }
    let duration = webidl::property_result(scope, object, "duration", context("duration"))?.filter(|duration| !duration.is_undefined());
    let easing = webidl::optional_member::<webidl::DomString>(scope, object, "easing", context("easing"))?;
    if let Some(delay) = webidl::optional_member::<webidl::Double>(scope, object, "endDelay", context("endDelay"))? { timing.end_delay = delay.0; }
    if let Some(fill) = webidl::optional_member::<webidl::EnumValue<FillMode>>(scope, object, "fill", context("fill"))? { timing.fill = fill.0.into(); }
    let iteration_start = webidl::optional_member::<webidl::Double>(scope, object, "iterationStart", context("iterationStart"))?;
    let iterations = webidl::optional_member::<webidl::UnrestrictedDouble>(scope, object, "iterations", context("iterations"))?;
    extra(scope, object)?;
    if let Some(start) = iteration_start {
        if start.0 < 0.0 { return fail(scope, "iterationStart must be non-negative"); }
        timing.iteration_start = start.0;
    }
    if let Some(count) = iterations {
        if count.0.is_nan() || count.0 < 0.0 { return fail(scope, "iterationCount must be non-negative"); }
        timing.iterations = count.0;
    }
    if let Some(duration) = duration {
        timing.duration = if duration.is_number() {
            let duration = duration.number_value(scope).filter(|duration| *duration >= 0.0);
            if duration.is_none() { return fail(scope, DURATION_ERROR); }
            duration
        } else if duration.is_object() || duration.to_rust_string_lossy(scope) == "auto" {
            None
        } else {
            return fail(scope, DURATION_ERROR);
        };
    }
    if let Some(easing) = easing { timing.easing = convert_easing(scope, &easing.0)?; }
    Ok(timing)
}

/// 关键帧里一个属性的原始值：脚本名、CSS 属性名与各帧的文字。
type PropertyValues = (String, String, Vec<String>);

/// 转换关键帧；数组形式逐帧读取，对象形式按各属性的值列表展开成帧。
fn convert_keyframes<'s>(scope: &mut v8::PinScope<'s, '_>, keyframes: v8::Local<'s, v8::Value>) -> InputResult<Vec<Keyframe>> {
    let Ok(object) = v8::Local::<v8::Object>::try_from(keyframes) else { return Ok(Vec::new()) };
    let context = webidl::Context::argument("Element.animate", 1);
    let Some(frames) = webidl::convert_optional_sequence::<v8::Local<'s, v8::Value>>(scope, keyframes, context, &())? else {
        return convert_indexed_keyframes(scope, object);
    };
    let (mut offsets, mut easings) = (Vec::new(), Vec::new());
    let mut output = Vec::with_capacity(frames.0.len());
    for frame in &frames.0 {
        let Ok(frame) = v8::Local::<v8::Object>::try_from(*frame) else {
            if !frame.is_null_or_undefined() { return fail(scope, "Keyframes must be objects, or null or undefined"); }
            easings.push("linear".to_owned());
            offsets.push(None);
            output.push(("auto", Vec::new()));
            continue;
        };
        let base = |member| webidl::Context::member("BaseKeyframe", member);
        let composite = webidl::optional_member::<webidl::EnumValue<CompositeOperationOrAuto>>(scope, frame, "composite", base("composite"))?.map_or("auto", |composite| composite.0.as_str());
        easings.push(webidl::optional_member::<webidl::DomString>(scope, frame, "easing", base("easing"))?.map_or_else(|| "linear".to_owned(), |easing| easing.0));
        offsets.push(webidl::property_result(scope, frame, "offset", base("offset"))?);
        output.push((composite, read_properties(scope, frame, false)?));
    }
    let offsets = convert_offsets(scope, &offsets)?;
    let mut keyframes = Vec::with_capacity(output.len());
    for ((offset, easing), (composite, properties)) in offsets.into_iter().zip(easings).zip(output) {
        let values = properties.into_iter().filter_map(|(name, property, mut values)| Some(KeyframeValue { name, property, value: values.pop()? })).collect();
        keyframes.push(Keyframe { offset, computed_offset: 0.0, easing: convert_easing(scope, &easing)?, composite, values });
    }
    web_animations::compute_offsets(&mut keyframes);
    Ok(keyframes)
}

/// 转换 `{ opacity: [0, 1], easing: … }` 形式的关键帧。
fn convert_indexed_keyframes<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> InputResult<Vec<Keyframe>> {
    let mut composites = Vec::new();
    for composite in member_values(scope, object, "composite")? {
        composites.push(webidl::convert::<webidl::EnumValue<CompositeOperationOrAuto>>(scope, composite, webidl::Context::member("BasePropertyIndexedKeyframe", "composite"))?.0.as_str());
    }
    let mut easings = Vec::new();
    for easing in member_values(scope, object, "easing")? { easings.push(easing.to_rust_string_lossy(scope)); }
    let offsets = member_values(scope, object, "offset")?.into_iter().map(Some).collect::<Vec<_>>();
    let properties = read_properties(scope, object, true)?;
    let offsets = convert_offsets(scope, &offsets)?;
    let mut normalized = Vec::with_capacity(easings.len());
    for easing in &easings { normalized.push(convert_easing(scope, easing)?); }
    // 每个属性的值在 0 到 1 之间均分，只有一个值时落在 1；位置相同的合并成一帧。
    let mut frames = Vec::<Keyframe>::new();
    for (name, property, values) in properties {
        let count = values.len();
        for (index, value) in values.into_iter().enumerate() {
            let position = if count == 1 { 1.0 } else { index as f64 / (count - 1) as f64 };
            let at = frames.partition_point(|frame| frame.computed_offset < position);
            if frames.get(at).is_none_or(|frame| frame.computed_offset != position) {
                frames.insert(at, Keyframe { offset: None, computed_offset: position, easing: "linear".to_owned(), composite: "auto", values: Vec::new() });
            }
            frames[at].values.push(KeyframeValue { name: name.clone(), property: property.clone(), value });
        }
    }
    for (index, frame) in frames.iter_mut().enumerate() {
        frame.offset = offsets.get(index).copied().flatten();
        if !normalized.is_empty() { frame.easing = normalized[index % normalized.len()].clone(); }
        if !composites.is_empty() { frame.composite = composites[index % composites.len()]; }
    }
    web_animations::compute_offsets(&mut frames);
    Ok(frames)
}

/// 按名字顺序读取关键帧对象自身可枚举的 CSS 属性；不认识的名字和无效的值忽略。`lists` 为真时值可以是数组。
fn read_properties<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, lists: bool) -> InputResult<Vec<PropertyValues>> {
    let Some(names) = object.get_own_property_names(scope, v8::GetPropertyNamesArgs::default()) else { return Err(None) };
    let mut properties = Vec::new();
    for index in 0..names.length() {
        let Some(key) = names.get_index(scope, index) else { return Err(None) };
        let name = key.to_rust_string_lossy(scope);
        if let Some(property) = css_property_name(&name) { properties.push((name, property, key)); }
    }
    properties.sort_by(|left, right| left.0.cmp(&right.0));
    let mut output = Vec::with_capacity(properties.len());
    for (name, property, key) in properties {
        let Some(value) = object.get(scope, key) else { return Err(None) };
        let values = if lists && value.is_object() {
            let context = webidl::Context::member("BasePropertyIndexedKeyframe", "property");
            webidl::convert_optional_sequence::<v8::Local<'s, v8::Value>>(scope, value, context, &())?.map_or_else(|| vec![value], |values| values.0)
        } else {
            vec![value]
        };
        let mut texts = Vec::with_capacity(values.len());
        for value in values {
            let Some(text) = value.to_string(scope) else { return Err(None) };
            let text = text.to_rust_string_lossy(scope);
            if crate::context_bootstrap::css_runtime::css_supports_property_value(&property, &text) { texts.push(specified_text(&property, &text)); }
        }
        if !texts.is_empty() { output.push((name, property, texts)); }
    }
    Ok(output)
}

/// 值按 CSSOM 的写法规范化，如 `#F00` 变成 `rgb(255, 0, 0)`。
fn specified_text(property: &str, value: &str) -> String {
    let mut block = moli_css_parse::CssDeclarationBlock::default();
    if block.set_property(property, value, false) == moli_css_parse::CssSetResult::ParseError {
        return value.trim().to_owned();
    }
    block.property_value(property).filter(|text| !text.is_empty()).unwrap_or_else(|| value.trim().to_owned())
}

/// 关键帧成员名对应的 CSS 属性；`float`、`offset` 等保留名和非 CSS 名字返回 `None`。
fn css_property_name(name: &str) -> Option<String> {
    match name {
        "cssFloat" => return Some("float".to_owned()),
        "cssOffset" => return Some("offset".to_owned()),
        "offset" | "easing" | "composite" | "float" => return None,
        _ if name.starts_with("--") => return Some(name.to_owned()),
        _ if name.contains('-') => return None,
        _ => {}
    }
    crate::detached_css_style::css_style_declaration_exposes_property_name(name).then(|| moli_css_parse::canonical_style_property_identifier(name))
}

/// 读取属性索引关键帧的一个成员；数组展开为多个值，undefined 视为没有。
fn member_values<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, member: &'static str) -> InputResult<Vec<v8::Local<'s, v8::Value>>> {
    let context = webidl::Context::member("BasePropertyIndexedKeyframe", member);
    let Some(value) = webidl::property_result(scope, object, member, context)?.filter(|value| !value.is_undefined()) else { return Ok(Vec::new()) };
    if !value.is_object() { return Ok(vec![value]); }
    Ok(webidl::convert_optional_sequence::<v8::Local<'s, v8::Value>>(scope, value, context, &())?.map_or_else(|| vec![value], |values| values.0))
}

/// 检查数值偏移的范围与顺序；null、字符串和 CSS 数值对象按没写处理。
fn convert_offsets(scope: &mut v8::PinScope<'_, '_>, offsets: &[Option<v8::Local<'_, v8::Value>>]) -> InputResult<Vec<Option<f64>>> {
    let offsets: Vec<Option<f64>> = offsets.iter().map(|offset| offset.filter(|offset| offset.is_number()).and_then(|offset| offset.number_value(scope))).collect();
    let numbers: Vec<f64> = offsets.iter().copied().flatten().collect();
    if numbers.iter().any(|offset| !(0.0..=1.0).contains(offset)) { return fail(scope, "Offsets must be null or in the range [0,1]."); }
    if !numbers.is_sorted() { return fail(scope, "Offsets must be monotonically non-decreasing."); }
    Ok(offsets)
}

/// 检查并规范化缓动函数文本。
fn convert_easing(scope: &mut v8::PinScope<'_, '_>, easing: &str) -> InputResult<String> {
    match normalize_timing_function_value(easing) {
        Some(easing) => Ok(easing),
        None => fail(scope, &format!("'{easing}' is not a valid value for easing")),
    }
}
