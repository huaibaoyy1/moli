use super::*;
use crate::web_api_interfaces;

const DEFAULT_VALUE: &str = "__moliAudioParamDefaultValue";
const MIN_VALUE: &str = "__moliAudioParamMinValue";
const MAX_VALUE: &str = "__moliAudioParamMaxValue";
const VALUE: &str = "__moliAudioParamValue";
const CONTEXT: &str = "__moliAudioParamContext";
const AUTOMATION_RATE: &str = "__moliAudioParamAutomationRate";
/// 自动化速率不可改时，报错里使用的参数名。
const FIXED_RATE_NAME: &str = "__moliAudioParamFixedRateName";
/// 已安排的自动化事件，每项为 `[方法, 时间, 时长, 目标值]`。
const EVENTS: &str = "__moliAudioParamEvents";

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::AudioParam)]
struct AudioParamObjectDeclaration {
    #[webapi(slot = VALUE)]
    value: f64,
    #[webapi(slot = DEFAULT_VALUE)]
    default_value: f64,
    #[webapi(slot = MIN_VALUE)]
    min_value: f64,
    #[webapi(slot = MAX_VALUE)]
    max_value: f64,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AudioParam, enumerable)]
struct AudioParamPrototypeDeclaration {
    #[webapi(accessor_property, getter = value_getter, setter = value_setter)]
    value: (),
    #[webapi(accessor_property, getter = automation_rate_getter, setter = automation_rate_setter)]
    automation_rate: (),
    #[webapi(accessor_property, getter = default_value)]
    default_value: (),
    #[webapi(accessor_property, getter = min_value)]
    min_value: (),
    #[webapi(accessor_property, getter = max_value)]
    max_value: (),
    #[webapi(method = "cancelAndHoldAtTime", length = 1, callback = schedule_callback, data = v8str(scope, "cancelAndHoldAtTime"))]
    cancel_and_hold_at_time: (),
    #[webapi(method = "cancelScheduledValues", length = 1, callback = schedule_callback, data = v8str(scope, "cancelScheduledValues"))]
    cancel_scheduled_values: (),
    #[webapi(method = "exponentialRampToValueAtTime", length = 2, callback = schedule_callback, data = v8str(scope, "exponentialRampToValueAtTime"))]
    exponential_ramp_to_value_at_time: (),
    #[webapi(method = "linearRampToValueAtTime", length = 2, callback = schedule_callback, data = v8str(scope, "linearRampToValueAtTime"))]
    linear_ramp_to_value_at_time: (),
    #[webapi(method = "setTargetAtTime", length = 3, callback = schedule_callback, data = v8str(scope, "setTargetAtTime"))]
    set_target_at_time: (),
    #[webapi(method = "setValueAtTime", length = 2, callback = schedule_callback, data = v8str(scope, "setValueAtTime"))]
    set_value_at_time: (),
    #[webapi(method = "setValueCurveAtTime", length = 3, callback = schedule_callback, data = v8str(scope, "setValueCurveAtTime"))]
    set_value_curve_at_time: (),
}

pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    AudioParamPrototypeDeclaration::initialize_prototype_template(
        scope,
        template.prototype_template(scope),
    );
}

pub(super) fn audio_param<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: f64,
    min: f64,
    max: f64,
) -> v8::Local<'s, v8::Object> {
    let value = value as f32 as f64;
    AudioParamObjectDeclaration::new(value, value, min as f32 as f64, max as f32 as f64)
        .bind(scope)
        .expect("AudioParam declaration should bind")
}

/// 记录参数所属的上下文；`fixed_rate_name` 存在时速率固定为 `k-rate`。
pub(super) fn attach<'s>(scope: &mut v8::PinScope<'s, '_>, param: v8::Local<'s, v8::Object>, context: v8::Local<'s, v8::Object>, fixed_rate_name: Option<String>) {
    crate::util::set_private_value(scope, param, CONTEXT, context.into());
    if let Some(name) = fixed_rate_name.and_then(|name| v8_string(scope, &name)) { crate::util::set_private_value(scope, param, FIXED_RATE_NAME, name.into()); }
}

pub(super) fn context<'s>(scope: &mut v8::PinScope<'s, '_>, param: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    web_audio_object_slot(scope, param, CONTEXT)
}

pub(super) fn set_maximum(scope: &mut v8::PinScope<'_, '_>, param: v8::Local<'_, v8::Object>, maximum: f64) {
    set_web_audio_number_slot(scope, param, MAX_VALUE, f64::from(maximum as f32));
}

pub(super) fn value<'s>(scope: &mut v8::PinScope<'s, '_>, param: v8::Local<'s, v8::Object>) -> Option<f64> {
    web_audio_number_slot(scope, param, VALUE)
}

/// 按单精度保存参数值，并限制在参数范围内。
pub(super) fn set_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    param: v8::Local<'s, v8::Object>,
    value: f64,
) {
    let min = web_audio_number_slot(scope, param, MIN_VALUE).unwrap_or(f64::MIN);
    let max = web_audio_number_slot(scope, param, MAX_VALUE).unwrap_or(f64::MAX);
    set_web_audio_number_slot(scope, param, VALUE, f64::from(value as f32).clamp(min, max));
}

/// 离线渲染结束后，把 `end_time` 之前安排的 `setValueAtTime` 落到参数值上。
/// shortcut: 其余渐变事件不影响读回值；页面依赖渐变后的 `value` 时再求解时间线。
pub(super) fn settle<'s>(scope: &mut v8::PinScope<'s, '_>, param: v8::Local<'s, v8::Object>, end_time: f64) {
    let last = events(scope, param).into_iter().filter(|event| event.method == "setValueAtTime" && event.time <= end_time).max_by(|left, right| left.time.total_cmp(&right.time));
    if let Some(event) = last { set_value(scope, param, event.value); }
}

/// 一个自动化事件；`duration` 只有曲线使用。
struct Event {
    method: String,
    time: f64,
    duration: f64,
    value: f64,
    time_constant: f64,
}

impl Event {
    fn is_curve(&self) -> bool {
        self.method == "setValueCurveAtTime"
    }

    /// 两个事件是否冲突：曲线占用的时间段内不能有其他事件。
    fn overlaps(&self, other: &Self) -> bool {
        match (self.is_curve(), other.is_curve()) {
            (true, true) => self.time < other.time + other.duration && other.time < self.time + self.duration,
            (true, false) => self.time < other.time && other.time < self.time + self.duration,
            (false, true) => other.time <= self.time && self.time < other.time + other.duration,
            (false, false) => false,
        }
    }

    /// 报错里的写法；Chrome 对指数渐变少写了 `AtTime`。
    fn describe(&self) -> String {
        match self.method.as_str() {
            "setValueCurveAtTime" => format!("setValueCurveAtTime(..., {}, {})", self.time, self.duration),
            "setTargetAtTime" => format!("setTargetAtTime({}, {}, {})", self.value as f32, self.time, self.time_constant as f32),
            "exponentialRampToValueAtTime" => format!("exponentialRampToValue({}, {})", self.value as f32, self.time),
            method => format!("{method}({}, {})", self.value as f32, self.time),
        }
    }
}

fn events<'s>(scope: &mut v8::PinScope<'s, '_>, param: v8::Local<'s, v8::Object>) -> Vec<Event> {
    let Some(entries) = web_audio_array_slot(scope, param, EVENTS) else { return Vec::new() };
    (0..entries.length()).filter_map(|index| {
        let entry = v8::Local::<v8::Array>::try_from(entries.get_index(scope, index)?).ok()?;
        let method = entry.get_index(scope, 0)?.to_rust_string_lossy(scope);
        let number = |index| entry.get_index(scope, index).and_then(|value| value.number_value(scope)).unwrap_or(0.0);
        Some(Event { method, time: number(1), duration: number(2), value: number(3), time_constant: number(4) })
    }).collect()
}

fn store_events<'s>(scope: &mut v8::PinScope<'s, '_>, param: v8::Local<'s, v8::Object>, events: &[Event]) {
    let mut entries: Vec<v8::Local<v8::Value>> = Vec::with_capacity(events.len());
    for event in events {
        let Some(method) = v8_string(scope, &event.method) else { return };
        let mut entry: Vec<v8::Local<v8::Value>> = vec![method.into()];
        for number in [event.time, event.duration, event.value, event.time_constant] { entry.push(v8::Number::new(scope, number).into()); }
        entries.push(v8::Array::new_with_elements(scope, &entry).into());
    }
    let entries = v8::Array::new_with_elements(scope, &entries);
    crate::util::set_private_value(scope, param, EVENTS, entries.into());
}

/// 七个自动化方法共用；回调数据为方法名。校验通过后登记事件并返回参数自身。
fn schedule_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let param = args.this();
    if !web_api_interfaces::AudioParam::is_instance(scope, param) { throw_type_error(scope, "Illegal invocation"); return; }
    let method = args.data().to_rust_string_lossy(scope);
    match schedule(scope, &args, method) {
        Ok(Some(())) => rv.set(param.into()),
        Ok(None) => {}
        Err(error) => webidl::throw_error(scope, &error),
    }
}

/// 转换参数并登记事件；`Ok(None)` 表示已经抛出异常。
fn schedule<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: String) -> Result<Option<()>, webidl::WebIdlError> {
    let param = args.this();
    let position = |index: i32| webidl::Context::argument("", index as usize + 1);
    let required = match method.as_str() { "cancelAndHoldAtTime" | "cancelScheduledValues" => 1, "setTargetAtTime" | "setValueCurveAtTime" => 3, _ => 2 };
    if args.length() < required { return Err(webidl::WebIdlError::missing_arguments(position(required - 1), required as usize, args.length() as usize)); }
    let mut event = Event { method, time: 0.0, duration: 0.0, value: 0.0, time_constant: 0.0 };
    let mut curve_length = 0;
    let time_index = if required == 1 { 0 } else { 1 };
    if event.is_curve() {
        curve_length = webidl::convert::<webidl::Sequence<webidl::Float>>(scope, args.get(0), position(0))?.0.len();
    } else if time_index == 1 {
        event.value = f64::from(webidl::convert::<webidl::Float>(scope, args.get(0), position(0))?.0);
    }
    event.time = webidl::convert::<webidl::Double>(scope, args.get(time_index), position(time_index))?.0;
    match event.method.as_str() {
        "setValueCurveAtTime" => event.duration = webidl::convert::<webidl::Double>(scope, args.get(2), position(2))?.0,
        "setTargetAtTime" => event.time_constant = f64::from(webidl::convert::<webidl::Float>(scope, args.get(2), position(2))?.0),
        _ => {}
    }
    if event.is_curve() && curve_length < 2 {
        throw_dom_exception(scope, "InvalidStateError", 11, &format!("The curve length provided ({curve_length}) is less than the minimum bound (2)."));
        return Ok(None);
    }
    let error = if event.method == "exponentialRampToValueAtTime" && event.value == 0.0 { Some("The float target value provided (0) should not be in the range (-1.40130e-45, 1.40130e-45).".to_owned()) }
        else if event.time < 0.0 { Some(format!("Time must be a finite non-negative number: {}", event.time)) }
        else if event.time_constant < 0.0 { Some(format!("Time constant must be a finite non-negative number: {}", event.time_constant)) }
        else if event.is_curve() && event.duration <= 0.0 { Some(format!("Duration must be a finite positive number: {}", event.duration)) }
        else { None };
    if let Some(error) = error { throw_range_error(scope, &error); return Ok(None); }
    let mut events = events(scope, param);
    if time_index == 0 {
        events.retain(|existing| existing.time < event.time);
    } else {
        if let Some(existing) = events.iter().find(|existing| event.overlaps(existing)) {
            let message = format!("{} overlaps {}", event.describe(), existing.describe());
            throw_dom_exception(scope, "NotSupportedError", 9, &message);
            return Ok(None);
        }
        // 同一时刻的同类事件以最后一次为准。
        events.retain(|existing| existing.method != event.method || existing.time != event.time);
        events.push(event);
    }
    store_events(scope, param, &events);
    Ok(Some(()))
}

fn read_metadata<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    slot: &'static str,
) {
    let Some(value) = web_audio_number_slot(scope, args.this(), slot) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    rv.set(v8::Number::new(scope, value).into());
}

fn default_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    read_metadata(scope, args, rv, DEFAULT_VALUE);
}

fn min_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    read_metadata(scope, args, rv, MIN_VALUE);
}

fn max_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    read_metadata(scope, args, rv, MAX_VALUE);
}

fn value_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) {
    read_metadata(scope, args, rv, VALUE);
}

fn value_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::AudioParam::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    match webidl::convert::<webidl::Float>(scope, args.get(0), webidl::Context::argument("", 0)) {
        Ok(value) => set_value(scope, args.this(), f64::from(value.0)),
        Err(error) => webidl::throw_error(scope, &error),
    }
}

/// 把自动化速率设为 `k-rate`；页面仍可改回。
pub(super) fn set_k_rate(scope: &mut v8::PinScope<'_, '_>, param: v8::Local<'_, v8::Object>) {
    let rate = v8str(scope, "k-rate").into();
    crate::util::set_private_value(scope, param, AUTOMATION_RATE, rate);
}

fn automation_rate_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::AudioParam::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let default = if get_private_value(scope, args.this(), FIXED_RATE_NAME).is_some() { "k-rate" } else { "a-rate" };
    let rate = get_private_value(scope, args.this(), AUTOMATION_RATE).unwrap_or_else(|| v8str(scope, default).into());
    rv.set(rate);
}

fn automation_rate_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::AudioParam::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some(rate) = args.get(0).to_string(scope) else { return };
    let text = rate.to_rust_string_lossy(scope);
    // 赋非法枚举值静默忽略。
    if !matches!(text.as_str(), "a-rate" | "k-rate") { return; }
    if let Some(name) = get_private_value(scope, args.this(), FIXED_RATE_NAME) {
        let name = name.to_rust_string_lossy(scope);
        throw_dom_exception(scope, "InvalidStateError", 11, &format!("{name}.automationRate is fixed and cannot be changed to \"{text}\""));
        return;
    }
    crate::util::set_private_value(scope, args.this(), AUTOMATION_RATE, rate.into());
}
