//! 只保存数据、不依赖外部设备的接口构造函数（`MediaStream`、`ScrollTimeline`、`XRRay` 等）及其成员行为。
//!
//! 属性值写入批量接口的私有槽，由 `bulk_getter_callback` 读出；键统一是“声明接口::属性”。

use super::*;
use crate::context_bootstrap::bulk_surface::{bulk_value, set_bulk_value};
use crate::{web_api_interfaces, webidl};

mod audio_data;
mod codecs;
mod css_values;
mod encrypted_media;
pub(in crate::context_bootstrap) mod media;
mod media_element;
mod media_keys;
mod methods;
mod observable;
mod origin;
mod payment;
mod platform;
mod recorder;
mod rtc;
mod sanitizer;
mod session;
mod signatures;
pub(crate) use sanitizer::{from_options as html_sanitizer_from_options, from_unsafe_options as html_sanitizer_from_unsafe_options};
mod timeline;
pub(in crate::context_bootstrap) mod video_frame;
mod xr;

pub(in crate::context_bootstrap) use css_values::unparsed_value_text;
pub(in crate::context_bootstrap) use media_element::initial_media_value;
pub(in crate::context_bootstrap) use signatures::{Absent, Type, convert};
pub(in crate::context_bootstrap) use origin::origin_from_callback;
pub(in crate::context_bootstrap) use timeline::animation_timeline_getter;
pub(crate) use timeline::remember_animation_frame_time;
pub(in crate::context_bootstrap) use timeline::document_timeline_time;
pub(in crate::context_bootstrap) use xr::{dom_point_read_only_from_point_callback, dom_quad_static_callback};

/// 属性的初始值，也是选项缺省时的值。
#[derive(Clone, Copy)]
pub(in crate::context_bootstrap) enum Initial {
    Null,
    Bool(bool),
    Number(f64),
    Text(&'static str),
    /// 每个实例各自的空数组。
    List,
}

/// 选项成员的 WebIDL 类型；枚举带类型名与合法值。
#[derive(Clone, Copy)]
enum Kind {
    /// 只有初始值，不从选项读取。
    State,
    Text,
    Boolean,
    UnsignedLong,
    Double,
    Element,
    AbortSignal,
    Enum(&'static str, &'static [&'static str]),
}

/// 一个属性：所在选项字典、成员名、保存位置（空串表示只校验不保存）、类型与初始值。
type Field = (&'static str, &'static str, &'static str, Kind, Initial);

const AXIS: Kind = Kind::Enum("ScrollAxis", &["block", "inline", "x", "y"]);
const PRIMARIES: Kind = Kind::Enum("VideoColorPrimaries", &["bt709", "bt470bg", "smpte170m", "bt2020", "smpte432"]);
const TRANSFER: Kind = Kind::Enum("VideoTransferCharacteristics", &["bt709", "smpte170m", "iec61966-2-1", "linear", "pq", "hlg"]);
const MATRIX: Kind = Kind::Enum("VideoMatrixCoefficients", &["rgb", "bt709", "bt470bg", "smpte170m", "bt2020-ncl"]);
const UNDERLINE_STYLE: Kind = Kind::Enum("UnderlineStyle", &["none", "solid", "dotted", "dashed", "wavy"]);
const UNDERLINE_THICKNESS: Kind = Kind::Enum("UnderlineThickness", &["none", "thin", "thick"]);
const SENSOR: &[Field] = &[
    ("SensorOptions", "frequency", "", Kind::Double, Initial::Null),
    ("SpatialSensorOptions", "referenceFrame", "", Kind::Enum("LocalCoordinateSystem", &["device", "screen"]), Initial::Null),
    ("", "", "Sensor::activated", Kind::State, Initial::Bool(false)),
    ("", "", "Sensor::hasReading", Kind::State, Initial::Bool(false)),
];

/// 接口的选项字典名与属性表，成员按 WebIDL 规定的字典序读取；未收录返回 `None`。
fn specification(interface: &str) -> Option<(Option<&'static str>, &'static [Field])> {
    use Initial::{Bool, List, Null, Number, Text as Str};
    Some(match interface {
        "ScrollTimeline" => (Some("ScrollTimelineOptions"), &[("ScrollTimelineOptions", "axis", "ScrollTimeline::axis", AXIS, Str("block")), ("ScrollTimelineOptions", "source", "ScrollTimeline::source", Kind::Element, Null)]),
        "ViewTimeline" => (Some("ViewTimelineOptions"), &[("ViewTimelineOptions", "axis", "ScrollTimeline::axis", AXIS, Str("block")), ("ViewTimelineOptions", "subject", "ViewTimeline::subject", Kind::Element, Null)]),
        "DocumentTimeline" => (Some("DocumentTimelineOptions"), &[("DocumentTimelineOptions", "originTime", "DocumentTimeline::originTime", Kind::Double, Number(0.0))]),
        "VideoColorSpace" => (Some("VideoColorSpaceInit"), &[("VideoColorSpaceInit", "fullRange", "VideoColorSpace::fullRange", Kind::Boolean, Null), ("VideoColorSpaceInit", "matrix", "VideoColorSpace::matrix", MATRIX, Null), ("VideoColorSpaceInit", "primaries", "VideoColorSpace::primaries", PRIMARIES, Null), ("VideoColorSpaceInit", "transfer", "VideoColorSpace::transfer", TRANSFER, Null)]),
        "TextFormat" => (Some("TextFormatInit"), &[("TextFormatInit", "rangeEnd", "TextFormat::rangeEnd", Kind::UnsignedLong, Number(0.0)), ("TextFormatInit", "rangeStart", "TextFormat::rangeStart", Kind::UnsignedLong, Number(0.0)), ("TextFormatInit", "underlineStyle", "TextFormat::underlineStyle", UNDERLINE_STYLE, Str("none")), ("TextFormatInit", "underlineThickness", "TextFormat::underlineThickness", UNDERLINE_THICKNESS, Str("none"))]),
        "EditContext" => (Some("EditContextInit"), &[("EditContextInit", "selectionEnd", "EditContext::selectionEnd", Kind::UnsignedLong, Number(0.0)), ("EditContextInit", "selectionStart", "EditContext::selectionStart", Kind::UnsignedLong, Number(0.0)), ("EditContextInit", "text", "EditContext::text", Kind::Text, Str("")), ("", "", "EditContext::characterBoundsRangeStart", Kind::State, Number(0.0))]),
        "CloseWatcher" => (Some("CloseWatcherOptions"), &[("CloseWatcherOptions", "signal", "CloseWatcher::signal", Kind::AbortSignal, Null)]),
        "AbsoluteOrientationSensor" | "RelativeOrientationSensor" | "Accelerometer" | "GravitySensor" | "LinearAccelerationSensor" | "Gyroscope" => (Some("SpatialSensorOptions"), SENSOR),
        "SpeechGrammar" => (None, &[("", "", "SpeechGrammar::src", Kind::State, Str("")), ("", "", "SpeechGrammar::weight", Kind::State, Number(1.0))]),
        "SpeechGrammarList" => (None, &[("", "", "SpeechGrammarList::length", Kind::State, Number(0.0))]),
        "SpeechRecognition" => (None, &[("", "", "SpeechRecognition::lang", Kind::State, Str("")), ("", "", "SpeechRecognition::continuous", Kind::State, Bool(false)), ("", "", "SpeechRecognition::interimResults", Kind::State, Bool(false)), ("", "", "SpeechRecognition::maxAlternatives", Kind::State, Number(1.0)), ("", "", "SpeechRecognition::unspokenPunctuation", Kind::State, Bool(false)), ("", "", "SpeechRecognition::quality", Kind::State, Str("command")), ("", "", "SpeechRecognition::processLocally", Kind::State, Bool(false)), ("", "", "SpeechRecognition::phrases", Kind::State, List)]),
        "CaptureController" | "EyeDropper" | "XSLTProcessor" | "Origin" => (None, &[]),
        _ => return None,
    })
}

/// 处理 `new interface(...)`；返回 `false` 表示本模块不负责该接口。参数错误时抛出与 Chrome 相同的异常。
pub(in crate::context_bootstrap) fn construct<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, rv: &mut v8::ReturnValue<'s, v8::Value>, interface: &str) -> bool {
    if let Some(node) = crate::context_bootstrap::web_audio_runtime::nodes::construct(scope, args, interface) {
        if let Some(node) = node { rv.set(node.into()); }
        return true;
    }
    if crate::context_bootstrap::css_runtime::typed_om::math::construct_css_math_value(scope, args, interface) { return true; }
    if signatures::construct(scope, args, interface).is_some() { return true; }
    let this = args.this();
    // `None` 表示已经抛出异常，由 V8 继续传播。
    let _ = match interface {
        "MediaStream" => media::construct_stream(scope, args),
        "MediaMetadata" => media::construct_metadata(scope, args),
        "Observable" => observable::construct(scope, args),
        "MediaRecorder" => recorder::construct(scope, args),
        "PaymentRequest" => payment::construct_payment(scope, args),
        "PresentationRequest" => payment::construct_presentation(scope, args),
        "ClipboardChangeEvent" => construct_clipboard_change_event(scope, args),
        "WebTransportError" => construct_dom_exception_subclass(scope, args, "WebTransportError"),
        "IdentityCredentialError" => construct_dom_exception_subclass(scope, args, "IdentityCredentialError"),
        "DOMPointReadOnly" | "DOMQuad" | "XRRay" | "XRRigidTransform" => xr::construct(scope, args, interface),
        "Sanitizer" => sanitizer::construct(scope, args),
        "AudioData" => audio_data::construct(scope, args),
        "VideoFrame" => video_frame::construct(scope, args),
        "TimelineTrigger" => timeline::construct_trigger(scope, args),
        "CSSUnparsedValue" => css_values::construct_unparsed(scope, args),
        "CSSVariableReferenceValue" => css_values::construct_variable_reference(scope, args),
        _ => {
            let Some((dictionary, fields)) = specification(interface) else { return false };
            construct_from_table(scope, this, args.get(0), interface, dictionary, fields)
        }
    };
    true
}

/// 按表读取选项并写入实例；任何一项非法都在写入品牌之前返回 `None`。
fn construct_from_table<'s>(scope: &mut v8::PinScope<'s, '_>, this: v8::Local<'s, v8::Object>, options: v8::Local<'s, v8::Value>, interface: &str, dictionary: Option<&'static str>, fields: &'static [Field]) -> Option<()> {
    let options = match dictionary { Some(name) => dictionary_object(scope, options, name)?, None => None };
    let mut values = Vec::with_capacity(fields.len());
    for (dictionary, name, key, kind, initial) in fields {
        let value = match (kind, options) {
            (Kind::State, _) | (_, None) => None,
            (_, Some(options)) => read_member(scope, options, dictionary, name, *kind)?,
        };
        let explicit = value.is_some();
        let value = match value { Some(value) => value, None => initial_value(scope, *initial) };
        values.push((*key, value, explicit));
    }
    if interface == "ViewTimeline" && let Some(options) = options {
        let inset = options.get(scope, v8str(scope, "inset").into())?;
        if !inset.is_undefined() && !inset.is_object() {
            let text = inset.to_string(scope)?.to_rust_string_lossy(scope);
            // 只核对写法：一到两个 `auto`、零、百分比或带单位的长度，函数写法放行。
            let valid = |part: &str| part == "auto" || part.contains('(') || part.starts_with(|first: char| first.is_ascii_digit() || matches!(first, '-' | '+' | '.')) && (part.parse::<f64>() == Ok(0.0) || part.ends_with(|last: char| last == '%' || last.is_ascii_alphabetic()));
            let parts = text.split_ascii_whitespace().collect::<Vec<_>>();
            if parts.is_empty() || !text.contains('(') && parts.len() > 2 || !parts.iter().all(|part| valid(part) || text.contains('(')) { throw_type_error(scope, "Invalid inset"); return None; }
        }
    }
    initialize_instance(scope, this, interface);
    for (key, value, _) in values.iter().filter(|(key, ..)| !key.is_empty()) { set_bulk_value(scope, this, key, *value); }
    match interface {
        "ScrollTimeline" if !values.iter().any(|(key, _, explicit)| *key == "ScrollTimeline::source" && *explicit) => {
            let global = scope.get_current_context().global(scope);
            let document = v8::Local::<v8::Object>::try_from(global.get(scope, v8str(scope, "document").into())?).ok()?;
            let source = crate::util::call_native_callback(scope, crate::native_bridge::document::document_scrolling_element_getter_function, document, &[])?;
            set_bulk_value(scope, this, "ScrollTimeline::source", source);
        }
        "SpeechRecognition" => {
            let grammars = new_instance(scope, "SpeechGrammarList")?;
            let length = v8::Integer::new(scope, 0);
            set_bulk_value(scope, grammars, "SpeechGrammarList::length", length.into());
            set_bulk_value(scope, this, "SpeechRecognition::grammars", grammars.into());
        }
        _ => {}
    }
    Some(())
}

/// 写入接口品牌；事件目标另外登记监听器存放位置，使 `addEventListener` 与 `onxxx` 可用。
fn initialize_instance<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, interface: &str) {
    let _ = web_api_interfaces::initialize(scope, object, interface);
    if web_api_interfaces::EventTarget::is_instance(scope, object) { crate::context_bootstrap::media_queries::mark_simple_event_target_slot(scope, object, LISTENERS_SLOT); }
}

/// 本模块所建事件目标的监听器槽。
pub(in crate::context_bootstrap) const LISTENERS_SLOT: &str = "__moliEventTargetListeners";

/// 创建带原型与品牌的实例，不运行页面可见的构造函数；接口未安装时返回 `None`。
pub(in crate::context_bootstrap) fn new_instance<'s>(scope: &mut v8::PinScope<'s, '_>, interface: &'static str) -> Option<v8::Local<'s, v8::Object>> {
    let object = new_interface_object(scope, interface)?;
    initialize_instance(scope, object, interface);
    Some(object)
}

/// 把一个元素或元素序列转换为数组；类型不符时抛 TypeError 并返回 `None`。
pub(crate) fn element_references<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, single: bool) -> Option<v8::Local<'s, v8::Array>> {
    let kind = if single { Type::Instance("Element") } else { Type::SequenceOf("Element") };
    let converted = convert(scope, value, kind, "", None)?;
    if single { Some(v8::Array::new_with_elements(scope, &[converted])) } else { v8::Local::<v8::Array>::try_from(converted).ok() }
}

/// `fetchLater()` 的返回值：尚未发送。
pub(crate) fn new_fetch_later_result<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<v8::Local<'s, v8::Object>> {
    let result = new_instance(scope, "FetchLaterResult")?;
    let activated = v8::Boolean::new(scope, false).into();
    set_bulk_value(scope, result, "FetchLaterResult::activated", activated);
    Some(result)
}

/// 按接口名创建只带原型与品牌的对象；供 Rust 侧返回平台对象使用。
pub(in crate::context_bootstrap) fn new_interface_object<'s>(scope: &mut v8::PinScope<'s, '_>, interface: &'static str) -> Option<v8::Local<'s, v8::Object>> {
    let prototype = crate::context_bootstrap::exposed_interfaces::ensure_intrinsic_interface_prototype(scope, interface).ok()?;
    let object = v8::Object::new(scope);
    object.set_prototype(scope, prototype.into())?;
    web_api_interfaces::initialize(scope, object, interface).ok()?;
    Some(object)
}

fn initial_value<'s>(scope: &mut v8::PinScope<'s, '_>, initial: Initial) -> v8::Local<'s, v8::Value> {
    match initial {
        Initial::Null => v8::null(scope).into(),
        Initial::Bool(value) => v8::Boolean::new(scope, value).into(),
        Initial::Number(value) => v8::Number::new(scope, value).into(),
        Initial::Text(value) => v8str(scope, value).into(),
        Initial::List => v8::Array::new(scope, 0).into(),
    }
}

fn text_value<'s>(scope: &mut v8::PinScope<'s, '_>, text: &str) -> v8::Local<'s, v8::Value> {
    v8_string(scope, text).unwrap_or_else(|| v8::String::empty(scope)).into()
}

/// 把选项参数视为字典：缺省与 null 返回 `Some(None)`，其他非对象抛 TypeError 并返回 `None`。
fn dictionary_object<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, dictionary: &str) -> Option<Option<v8::Local<'s, v8::Object>>> {
    if value.is_null_or_undefined() { return Some(None); }
    if !value.is_object() {
        throw_type_error(scope, &format!("The provided value is not of type '{dictionary}'."));
        return None;
    }
    Some(v8::Local::<v8::Object>::try_from(value).ok())
}

/// 含必填成员的字典参数：缺省、null 与其他非对象都抛 TypeError 并返回 `None`。
fn required_dictionary<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, dictionary: &str) -> Option<v8::Local<'s, v8::Object>> {
    let object = v8::Local::<v8::Object>::try_from(value).ok();
    if object.is_none() { throw_type_error(scope, &format!("The provided value is not of type '{dictionary}'.")); }
    object
}

/// 读取字典成员的原值；成员缺省返回 `Some(None)`，getter 抛错返回 `None`。
fn member<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, name: &'static str) -> Option<Option<v8::Local<'s, v8::Value>>> {
    object.get(scope, v8str(scope, name).into()).map(|value| (!value.is_undefined()).then_some(value))
}

/// 读取并转换一个字典成员，返回值已是可直接保存的 JS 值；非法值抛 TypeError 并返回 `None`。
fn read_member<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, dictionary: &'static str, name: &'static str, kind: Kind) -> Option<Option<v8::Local<'s, v8::Value>>> {
    let Some(value) = member(scope, object, name)? else { return Some(None) };
    let context = webidl::Context::member(dictionary, name);
    let nullable = matches!(kind, Kind::Element | Kind::Boolean) || dictionary == "VideoColorSpaceInit";
    // `ViewTimelineOptions.subject` 是不可空的 Element。
    if nullable && value.is_null() && dictionary != "ViewTimelineOptions" { return Some(Some(value)); }
    let converted: Result<v8::Local<'s, v8::Value>, webidl::WebIdlError> = match kind {
        Kind::State => Ok(value),
        Kind::Text => return value.to_string(scope).map(|text| Some(text.into())),
        Kind::Boolean => Ok(v8::Boolean::new(scope, value.boolean_value(scope)).into()),
        Kind::UnsignedLong => webidl::convert::<webidl::UnsignedLong>(scope, value, context).map(|value| v8::Number::new(scope, f64::from(value.0)).into()),
        Kind::Double => webidl::convert::<webidl::Double>(scope, value, context).map(|value| v8::Number::new(scope, value.0).into()),
        Kind::Element | Kind::AbortSignal => {
            let target = v8::Local::<v8::Object>::try_from(value).ok();
            let (label, matches) = if matches!(kind, Kind::Element) { ("Element", target.is_some_and(|target| web_api_interfaces::Element::is_instance(scope, target))) } else { ("AbortSignal", target.is_some_and(|target| web_api_interfaces::AbortSignal::is_instance(scope, target))) };
            if !matches {
                throw_type_error(scope, &format!("Failed to read the '{name}' property from '{dictionary}': Failed to convert value to '{label}'."));
                return None;
            }
            Ok(value)
        }
        Kind::Enum(label, allowed) => {
            let text = value.to_string(scope)?;
            let raw = text.to_rust_string_lossy(scope);
            if !allowed.contains(&raw.as_str()) {
                throw_type_error(scope, &format!("Failed to read the '{name}' property from '{dictionary}': The provided value '{raw}' is not a valid enum value of type {label}."));
                return None;
            }
            Ok(text.into())
        }
    };
    match converted {
        Ok(value) => Some(Some(value)),
        Err(error) => { webidl::throw_error(scope, &error); None }
    }
}

/// 把实参转成字符串，缺省用 `default`；转换抛错返回 `None`。
fn text_argument<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, default: &str) -> Option<String> {
    if value.is_undefined() { return Some(default.to_owned()); }
    value.to_string(scope).map(|text| text.to_rust_string_lossy(scope))
}

/// 必填参数不足时按 Chrome 的方法文案抛 TypeError，返回是否足够。
fn require_arguments(scope: &mut v8::PinScope<'_, '_>, args: &v8::FunctionCallbackArguments<'_>, required: i32) -> bool {
    if args.length() >= required { return true; }
    let plural = if required == 1 { "" } else { "s" };
    throw_type_error(scope, &format!("{required} argument{plural} required, but only {} present.", args.length()));
    false
}

/// `new ClipboardChangeEvent(init)`：事件类型固定。
fn construct_clipboard_change_event<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    let options = dictionary_object(scope, args.get(0), "ClipboardChangeEventInit")?;
    let (mut bubbles, mut cancelable, mut change_id, mut types) = (false, false, 0, Vec::new());
    if let Some(options) = options {
        bubbles = member(scope, options, "bubbles")?.is_some_and(|value| value.boolean_value(scope));
        cancelable = member(scope, options, "cancelable")?.is_some_and(|value| value.boolean_value(scope));
        if let Some(value) = member(scope, options, "changeId")? { change_id = value.to_big_int(scope)?.u64_value().0; }
        if let Some(value) = member(scope, options, "types")? { types = string_sequence(scope, value, "ClipboardChangeEventInit", "types")?; }
    }
    let this = args.this();
    // 事件状态放在私有对象里，实例自己只有 `isTrusted`。
    let state = crate::context_bootstrap::events::new_event_state(scope);
    crate::context_bootstrap::events::initialize_event_object(scope, state, "clipboardchange", bubbles, cancelable);
    crate::web_api_interfaces::initialize(scope, state, "ClipboardChangeEvent").ok()?;
    crate::context_bootstrap::events::initialize_event_wrapper(scope, this, state)?;
    let elements = types.iter().map(|text| text_value(scope, text)).collect::<Vec<_>>();
    let array = v8::Array::new_with_elements(scope, &elements);
    set_bulk_value(scope, this, "ClipboardChangeEvent::types", array.into());
    let change_id = v8::BigInt::new_from_u64(scope, change_id);
    set_bulk_value(scope, this, "ClipboardChangeEvent::changeId", change_id.into());
    Some(())
}

/// 把字典成员转换为字符串列表。
fn string_sequence<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, dictionary: &'static str, name: &'static str) -> Option<Vec<String>> {
    match webidl::convert::<webidl::Sequence<webidl::DomString>>(scope, value, webidl::Context::member(dictionary, name)) {
        Ok(values) => Some(values.0.into_iter().map(|value| value.0).collect()),
        Err(error) => { webidl::throw_error(scope, &error); None }
    }
}

/// 把可迭代对象展开为值列表；`missing` 是不可迭代时的报错。
pub(in crate::context_bootstrap) fn iterable_values<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, missing: &str) -> Option<Vec<v8::Local<'s, v8::Value>>> {
    convert_iterable(scope, value, missing, |_, item| Some(item))
}

/// 同 [`iterable_values`]，每取出一个元素立即用 `convert` 转换；转换返回 `None` 时不再读取后面的元素。
fn convert_iterable<'s, T>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, missing: &str, mut convert: impl FnMut(&mut v8::PinScope<'s, '_>, v8::Local<'s, v8::Value>) -> Option<T>) -> Option<Vec<T>> {
    let object = v8::Local::<v8::Object>::try_from(value).ok();
    let iterator = match object { Some(object) => { let symbol = v8::Symbol::get_iterator(scope); object.get(scope, symbol.into())? } None => v8::undefined(scope).into() };
    let (Some(object), Ok(method)) = (object, v8::Local::<v8::Function>::try_from(iterator)) else {
        throw_type_error(scope, if object.is_some() && missing.is_empty() { "The object must have a callable @@iterator property." } else if missing.is_empty() { "The provided value cannot be converted to a sequence." } else { missing });
        return None;
    };
    let iterator = v8::Local::<v8::Object>::try_from(method.call(scope, object.into(), &[])?).ok()?;
    let next = v8::Local::<v8::Function>::try_from(iterator.get(scope, v8str(scope, "next").into())?).ok()?;
    let mut values = Vec::new();
    loop {
        let step = v8::Local::<v8::Object>::try_from(next.call(scope, iterator.into(), &[])?).ok()?;
        if step.get(scope, v8str(scope, "done").into())?.boolean_value(scope) { return Some(values); }
        let item = step.get(scope, v8str(scope, "value").into())?;
        values.push(convert(scope, item)?);
    }
}

/// `new WebTransportError(init)` 与 `new IdentityCredentialError(message, init)`；Chrome 的这两种实例都没有 `stack`。
fn construct_dom_exception_subclass<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &'static str) -> Option<()> {
    let this = args.this();
    if interface == "WebTransportError" {
        let (mut message, mut code) = (String::new(), v8::null(scope).into());
        if let Some(options) = dictionary_object(scope, args.get(0), "WebTransportErrorInit")? {
            if let Some(value) = member(scope, options, "message")? { message = value.to_string(scope)?.to_rust_string_lossy(scope); }
            // `[Clamp] octet`：越界取端点，NaN 取 0。
            if let Some(value) = member(scope, options, "streamErrorCode")? && !value.is_null() { code = v8::Number::new(scope, value.number_value(scope)?.max(0.0).min(255.0).round_ties_even()).into(); }
        }
        super::dom_exception::initialize_dom_exception_subclass(scope, this, &message, interface);
        set_bulk_value(scope, this, "WebTransportError::source", v8str(scope, "stream").into());
        set_bulk_value(scope, this, "WebTransportError::streamErrorCode", code);
    } else {
        let message = text_argument(scope, args.get(0), "")?;
        let (mut error, mut url) = (String::new(), String::new());
        if let Some(options) = dictionary_object(scope, args.get(1), "IdentityCredentialErrorInit")? {
            if let Some(value) = member(scope, options, "error")? { error = value.to_string(scope)?.to_rust_string_lossy(scope); }
            if let Some(value) = member(scope, options, "url")? { url = value.to_string(scope)?.to_rust_string_lossy(scope); }
        }
        super::dom_exception::initialize_dom_exception_subclass(scope, this, &message, interface);
        let (error, url, code) = (text_value(scope, &error), text_value(scope, &url), text_value(scope, ""));
        set_bulk_value(scope, this, "IdentityCredentialError::error", error);
        set_bulk_value(scope, this, "IdentityCredentialError::url", url);
        set_bulk_value(scope, this, "IdentityCredentialError::code", code);
    }
    Some(())
}

/// 批量方法的真实行为；`key` 为“接口::方法”，返回 `false` 时由调用方按占位处理。
pub(in crate::context_bootstrap) fn call_method<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, rv: &mut v8::ReturnValue<'s, v8::Value>, key: &str) -> bool {
    if let Some(result) = methods::call(scope, args, key) {
        if let Some(result) = result { rv.set(result); }
        return true;
    }
    if crate::context_bootstrap::web_audio_runtime::nodes::call_method(scope, args, rv, key) { return true; }
    let Some((interface, method)) = key.split_once("::") else { return false };
    let result = match interface {
        "PaymentRequest" if matches!(method, "canMakePayment" | "hasEnrolledInstrument" | "abort" | "show") => payment::call_payment(scope, args, method),
        "Navigator" if matches!(method, "registerProtocolHandler" | "unregisterProtocolHandler") => session::protocol_handler(scope, args),
        _ if platform::handles(interface) => platform::call(scope, args, interface, method),
        "Observable" | "Subscriber" | "EventTarget" => observable::call(scope, args, interface, method),
        "MediaStream" => media::call_stream(scope, args, method),
        "MediaStreamTrack" | "CanvasCaptureMediaStreamTrack" => media::call_track(scope, args, method),
        "MediaRecorder" => recorder::call(scope, args, method),
        "MediaSession" => session::call(scope, args, method),
        "PresentationRequest" => payment::call_presentation(scope, args, method),
        "Keyboard" if method == "lock" => session::lock_keyboard(scope, args),
        "SpeechGrammarList" => media::call_grammar_list(scope, args, method),
        "HTMLMediaElement" | "HTMLVideoElement" | "RemotePlayback" => media_element::call(scope, args, method),
        "Origin" => origin::call(scope, args, method),
        "Sanitizer" => sanitizer::call(scope, args, method),
        "MediaKeys" => media_keys::call_keys(scope, args, method),
        "MediaKeySession" => media_keys::call_session(scope, args, method),
        "AudioData" => audio_data::call(scope, args, method),
        _ if codecs::handles(interface) => codecs::call(scope, args, interface, method),
        "VideoFrame" => video_frame::call(scope, args, method),
        "RTCPeerConnection" | "RTCCertificate" => rtc::call(scope, args, interface, method),
        "RTCRtpSender" | "RTCRtpReceiver" | "RTCRtpTransceiver" | "RTCIceTransport" | "RTCDtlsTransport" => crate::context_bootstrap::webrtc::call(scope, args, interface, method),
        "RTCStatsReport" | "AudioParamMap" | "MediaKeyStatusMap" => crate::context_bootstrap::readonly_maplike::call(scope, args, interface, method),
        "XMLHttpRequest" => call_xml_http_request(scope, args, method),
        "DOMPointReadOnly" | "DOMQuad" => xr::call(scope, args, method),
        "EditContext" => call_edit_context(scope, args, method),
        "CloseWatcher" => call_close_watcher(scope, args, method),
        "VideoColorSpace" if method == "toJSON" => {
            let result = v8::Object::new(scope);
            for (name, key) in [("fullRange", "VideoColorSpace::fullRange"), ("matrix", "VideoColorSpace::matrix"), ("primaries", "VideoColorSpace::primaries"), ("transfer", "VideoColorSpace::transfer")] {
                let value = bulk_value(scope, args.this(), key).unwrap_or_else(|| v8::null(scope).into());
                let _ = result.create_data_property(scope, v8str(scope, name).into(), value);
            }
            Some(result.into())
        }
        "OrientationSensor" if method == "populateMatrix" => {
            if require_arguments(scope, args, 1) { throw_dom_exception_value(scope, "Sensor data is not available.", "NotReadableError"); }
            None
        }
        "CaptureController" if matches!(method, "getSupportedZoomLevels") => {
            throw_dom_exception_value(scope, "Not actively capturing.", "InvalidStateError");
            None
        }
        _ => return false,
    };
    if let Some(result) = result { rv.set(result); }
    true
}

/// XHR 的归因与私有令牌方法：只做 Chrome 的参数与状态检查，请求本身不附带这些数据。
fn call_xml_http_request<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    if !require_arguments(scope, args, 1) { return None; }
    let undefined = v8::undefined(scope).into();
    // Chrome 不校验归因报告的参数。
    if method == "setAttributionReporting" { return Some(undefined); }
    let options = Some(required_dictionary(scope, args.get(0), "PrivateToken")?);
    let operation = match options { Some(options) => read_member(scope, options, "PrivateToken", "operation", Kind::Enum("OperationType", &["token-request", "send-redemption-record", "token-redemption"]))?, None => None };
    if operation.is_none() { throw_type_error(scope, "Failed to read the 'operation' property from 'PrivateToken': Required member is undefined."); return None; }
    if crate::network_host::xhr_state_number_property(scope, args.this(), crate::network_host::XHR_READY_STATE_SLOT) != Some(1.0) { throw_dom_exception_value(scope, "Failed to execute 'setPrivateToken' on 'XMLHttpRequest': The object's state must be OPENED.", "InvalidStateError"); return None; }
    Some(undefined)
}

/// 批量属性写入前的转换与校验；返回 `None` 表示不处理（按原值保存），`Some(None)` 表示已处理完毕或已抛错。
pub(in crate::context_bootstrap) fn convert_attribute<'s>(scope: &mut v8::PinScope<'s, '_>, this: v8::Local<'s, v8::Object>, key: &str, value: v8::Local<'s, v8::Value>) -> Option<Option<v8::Local<'s, v8::Value>>> {
    if let Some(value) = crate::context_bootstrap::web_audio_runtime::nodes::convert_attribute(scope, this, key, value) { return Some(value); }
    Some(match key {
        "MediaMetadata::title" | "MediaMetadata::artist" | "MediaMetadata::album" | "SpeechGrammar::src" | "SpeechRecognition::lang" => value.to_string(scope).map(Into::into),
        "MediaMetadata::artwork" => media::artwork_list(scope, value, "").map(Into::into),
        "SpeechRecognition::continuous" | "SpeechRecognition::interimResults" | "SpeechRecognition::processLocally" | "SpeechRecognition::unspokenPunctuation" => Some(v8::Boolean::new(scope, value.boolean_value(scope)).into()),
        "SpeechRecognition::maxAlternatives" => value.uint32_value(scope).map(|value| v8::Integer::new_from_unsigned(scope, value).into()),
        "SpeechRecognition::quality" => value.to_string(scope).filter(|text| matches!(text.to_rust_string_lossy(scope).as_str(), "command" | "dictation" | "conversation")).map(Into::into),
        "SpeechRecognition::grammars" => {
            let valid = v8::Local::<v8::Object>::try_from(value).is_ok_and(|object| web_api_interfaces::SpeechGrammarList::is_instance(scope, object));
            if !valid { throw_type_error(scope, "Failed to convert value to 'SpeechGrammarList'."); }
            valid.then_some(value)
        }
        "SpeechGrammar::weight" => value.number_value(scope).and_then(|number| {
            if !number.is_finite() { throw_type_error(scope, "The provided float value is non-finite."); return None; }
            Some(v8::Number::new(scope, f64::from(number as f32)).into())
        }),
        "MediaSession::metadata" | "MediaSession::playbackState" => session::convert(scope, &key["MediaSession::".len()..], value),
        "HTMLMediaElement::preservesPitch" => Some(v8::Boolean::new(scope, value.boolean_value(scope)).into()),
        "HTMLMediaElement::srcObject" => media_element::source_object(scope, value),
        "HTMLElement::editContext" => attach_edit_context(scope, this, value),
        "CSSVariableReferenceValue::variable" => css_values::variable_name(scope, value).map(Into::into),
        _ => return None,
    })
}

const SHADOW_HOSTS: [&str; 18] = ["article", "aside", "blockquote", "body", "div", "footer", "h1", "h2", "h3", "h4", "h5", "h6", "header", "main", "nav", "p", "section", "span"];
const EDIT_CONTEXT_ELEMENT: &str = "EditContext::element";

/// 写入 `editContext` 前解除旧对象与 `element` 的关联并关联新对象；`value` 既不是 null 也不是 `EditContext` 时抛 TypeError。
fn attach_edit_context<'s>(scope: &mut v8::PinScope<'s, '_>, element: v8::Local<'s, v8::Object>, value: v8::Local<'s, v8::Value>) -> Option<v8::Local<'s, v8::Value>> {
    let context = v8::Local::<v8::Object>::try_from(value).ok().filter(|context| web_api_interfaces::EditContext::is_instance(scope, *context));
    if context.is_none() && !value.is_null_or_undefined() { throw_type_error(scope, "Failed to convert value to 'EditContext'."); return None; }
    // 有自带编辑行为或不能放影子树的元素不接受，写 null 也一样。
    let name = crate::native_bridge::node_runtime_and_handle_from_object(scope, element).ok().and_then(|(runtime, handle)| unsafe { &*runtime }.dom_host().node(handle).and_then(|node| node.as_element()).map(|element| element.local_name().to_owned()));
    if name.is_some_and(|name| name != "canvas" && !crate::custom_elements::is_valid_custom_element_name(&name) && !SHADOW_HOSTS.contains(&name.as_str())) {
        throw_dom_exception_value(scope, "This element does not support EditContext", "NotSupportedError");
        return None;
    }
    let null: v8::Local<v8::Value> = v8::null(scope).into();
    if let Some(previous) = bulk_value(scope, element, "HTMLElement::editContext").and_then(|previous| v8::Local::<v8::Object>::try_from(previous).ok()) { set_bulk_value(scope, previous, EDIT_CONTEXT_ELEMENT, null); }
    if let Some(context) = context { set_bulk_value(scope, context, EDIT_CONTEXT_ELEMENT, element.into()); }
    Some(context.map_or(null, Into::into))
}

/// `EditContext` 的文本与选区操作；下标按 UTF-16 计，越界取文本末尾。
fn call_edit_context<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let this = args.this();
    let undefined = v8::undefined(scope).into();
    let required = match method { "updateText" => 3, "updateSelection" | "updateCharacterBounds" => 2, "updateControlBounds" | "updateSelectionBounds" => 1, _ => 0 };
    if !require_arguments(scope, args, required) { return None; }
    if method == "attachedElements" {
        let element = bulk_value(scope, this, EDIT_CONTEXT_ELEMENT).filter(|element| element.is_object());
        return Some(v8::Array::new_with_elements(scope, element.as_slice()).into());
    }
    if method == "characterBounds" { return Some(v8::Array::new(scope, 0).into()); }
    if !matches!(method, "updateText" | "updateSelection") { return Some(undefined); }
    let text = bulk_value(scope, this, "EditContext::text").map(|text| text.to_rust_string_lossy(scope)).unwrap_or_default();
    let mut units = text.encode_utf16().collect::<Vec<_>>();
    let start = (args.get(0).uint32_value(scope)? as usize).min(units.len());
    let end = (args.get(1).uint32_value(scope)? as usize).min(units.len());
    if method == "updateText" {
        let replacement = args.get(2).to_string(scope)?.to_rust_string_lossy(scope);
        units.splice(start.min(end)..start.max(end), replacement.encode_utf16());
        let text = v8::String::new_from_two_byte(scope, &units, v8::NewStringType::Normal)?;
        set_bulk_value(scope, this, "EditContext::text", text.into());
    } else {
        for (key, value) in [("EditContext::selectionStart", start), ("EditContext::selectionEnd", end)] {
            let value = v8::Integer::new_from_unsigned(scope, value as u32);
            set_bulk_value(scope, this, key, value.into());
        }
    }
    Some(undefined)
}

/// `CloseWatcher` 的关闭流程：每个实例最多派发一次 `close`，销毁或信号中止后不再派发。
///
/// shortcut: `cancel` 一律可取消; Chrome 只在页面有用户激活时允许取消，需要区分时读取激活状态。
fn call_close_watcher<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    const CLOSED: &str = "CloseWatcher::closed";
    let this = args.this();
    let undefined = v8::undefined(scope).into();
    let signal = bulk_value(scope, this, "CloseWatcher::signal").and_then(|signal| v8::Local::<v8::Object>::try_from(signal).ok());
    let aborted = signal.and_then(|signal| crate::abort_signal_route::ResolvedAbortSignal::resolve(scope, signal)).is_some_and(|signal| signal.is_aborted(scope));
    if aborted || bulk_value(scope, this, CLOSED).is_some() { return Some(undefined); }
    if method == "requestClose" {
        let event = simple_event(scope, "cancel", true)?;
        crate::context_bootstrap::media_queries::dispatch_simple_event_target_event(scope, this, LISTENERS_SLOT, "cancel", event);
        let prevented = crate::context_bootstrap::event_backing(scope, event).get(scope, v8str(scope, "defaultPrevented").into())?.is_true();
        if prevented || bulk_value(scope, this, CLOSED).is_some() { return Some(undefined); }
    }
    let closed = v8::Boolean::new(scope, true);
    set_bulk_value(scope, this, CLOSED, closed.into());
    if method != "destroy" {
        let event = simple_event(scope, "close", false)?;
        crate::context_bootstrap::media_queries::dispatch_simple_event_target_event(scope, this, LISTENERS_SLOT, "close", event);
    }
    Some(undefined)
}

/// 创建一个可信的普通 `Event`。
fn simple_event<'s>(scope: &mut v8::PinScope<'s, '_>, event_type: &str, cancelable: bool) -> Option<v8::Local<'s, v8::Object>> {
    let event = new_interface_object(scope, "Event")?;
    crate::context_bootstrap::events::initialize_event_object(scope, event, event_type, false, cancelable);
    crate::context_bootstrap::events::mark_event_trusted(scope, event);
    Some(event)
}
