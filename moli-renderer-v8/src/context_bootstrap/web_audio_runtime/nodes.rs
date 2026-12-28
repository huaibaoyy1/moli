//! 音频节点的属性表、创建与校验：`context.createXxx()` 与 `new XxxNode(context, options)` 共用。
//!
//! 属性值按“接口::属性”存进批量属性槽，由共用的取值与赋值回调读写；赋值在 [`convert_attribute`] 校验。

use super::response::{Coefficients, biquad};
use super::*;
use crate::context_bootstrap::bulk_surface::{bulk_value, set_bulk_value};
use crate::context_bootstrap::constructors::data_objects::new_instance;
use crate::webidl::{Context, WebIdlError, WebIdlErrorKind, convert};

const FLOAT_MAX: f64 = f32::MAX as f64;
/// 参数范围里的占位值，创建时换成所在上下文采样率的一半。
const NYQUIST: f64 = f64::INFINITY;
/// `AudioBufferSourceNode.buffer` 是否已经设过非空值。
const BUFFER_ASSIGNED: &str = "__moliAudioSourceBufferAssigned";
const FEEDFORWARD: &str = "__moliIirFeedforward";
const FEEDBACK: &str = "__moliIirFeedback";
const MEDIA_ELEMENT_CONNECTED: &str = "__moliAudioMediaElementConnected";

/// 节点的一个属性。
#[derive(Clone, Copy)]
enum Member {
    /// 只读的 `AudioParam`：默认值、最小值、最大值；构造选项写它的 `value`。
    Param(f64, f64, f64),
    Number(f64, Limit),
    /// 枚举类型名与合法值，第一个为默认值。
    Enum(&'static str, &'static [&'static str]),
    Boolean(bool),
    Buffer,
    Curve,
    FftSize,
}

/// 数值属性的取值限制。
#[derive(Clone, Copy)]
enum Limit {
    Any,
    AtLeastZero,
    AboveZero,
    ConeGain,
    Smoothing,
    MaxDecibels,
    MinDecibels,
}

const SIGNAL: Member = Member::Param(0.0, -FLOAT_MAX, FLOAT_MAX);
const DETUNE: Member = Member::Param(0.0, -153_600.0, 153_600.0);

/// 接口名、构造选项的字典名、按字典序排列的属性。
const NODES: &[(&str, &str, &[(&str, Member)])] = &[
    ("AnalyserNode", "AnalyserOptions", &[
        ("fftSize", Member::FftSize),
        ("maxDecibels", Member::Number(-30.0, Limit::MaxDecibels)),
        ("minDecibels", Member::Number(-100.0, Limit::MinDecibels)),
        ("smoothingTimeConstant", Member::Number(0.8, Limit::Smoothing)),
    ]),
    ("AudioBufferSourceNode", "AudioBufferSourceOptions", &[
        ("buffer", Member::Buffer),
        ("detune", SIGNAL),
        ("loop", Member::Boolean(false)),
        ("loopEnd", Member::Number(0.0, Limit::Any)),
        ("loopStart", Member::Number(0.0, Limit::Any)),
        ("playbackRate", Member::Param(1.0, -FLOAT_MAX, FLOAT_MAX)),
    ]),
    ("BiquadFilterNode", "BiquadFilterOptions", &[
        ("Q", Member::Param(1.0, -FLOAT_MAX, FLOAT_MAX)),
        ("detune", DETUNE),
        ("frequency", Member::Param(350.0, 0.0, NYQUIST)),
        ("gain", Member::Param(0.0, -FLOAT_MAX, 1541.273681640625)),
        ("type", Member::Enum("BiquadFilterType", &["lowpass", "highpass", "bandpass", "lowshelf", "highshelf", "peaking", "notch", "allpass"])),
    ]),
    ("ChannelMergerNode", "ChannelMergerOptions", &[]),
    ("ChannelSplitterNode", "ChannelSplitterOptions", &[]),
    ("ConstantSourceNode", "ConstantSourceOptions", &[("offset", Member::Param(1.0, -FLOAT_MAX, FLOAT_MAX))]),
    ("ConvolverNode", "ConvolverOptions", &[("buffer", Member::Buffer), ("normalize", Member::Boolean(true))]),
    ("DelayNode", "DelayOptions", &[("delayTime", Member::Param(0.0, 0.0, 1.0))]),
    ("DynamicsCompressorNode", "DynamicsCompressorOptions", &[
        ("attack", Member::Param(0.003, 0.0, 1.0)),
        ("knee", Member::Param(30.0, 0.0, 40.0)),
        ("ratio", Member::Param(12.0, 1.0, 20.0)),
        ("release", Member::Param(0.25, 0.0, 1.0)),
        ("threshold", Member::Param(-24.0, -100.0, 0.0)),
    ]),
    ("GainNode", "GainOptions", &[("gain", Member::Param(1.0, -FLOAT_MAX, FLOAT_MAX))]),
    ("IIRFilterNode", "IIRFilterOptions", &[]),
    ("OscillatorNode", "OscillatorOptions", &[
        ("detune", DETUNE),
        ("frequency", Member::Param(440.0, -NYQUIST, NYQUIST)),
        ("type", Member::Enum("OscillatorType", &["sine", "square", "sawtooth", "triangle", "custom"])),
    ]),
    ("PannerNode", "PannerOptions", &[
        ("coneInnerAngle", Member::Number(360.0, Limit::Any)),
        ("coneOuterAngle", Member::Number(360.0, Limit::Any)),
        ("coneOuterGain", Member::Number(0.0, Limit::ConeGain)),
        ("distanceModel", Member::Enum("DistanceModelType", &["inverse", "linear", "exponential"])),
        ("maxDistance", Member::Number(10000.0, Limit::AboveZero)),
        ("orientationX", Member::Param(1.0, -FLOAT_MAX, FLOAT_MAX)),
        ("orientationY", SIGNAL),
        ("orientationZ", SIGNAL),
        ("panningModel", Member::Enum("PanningModelType", &["equalpower", "HRTF"])),
        ("positionX", SIGNAL),
        ("positionY", SIGNAL),
        ("positionZ", SIGNAL),
        ("refDistance", Member::Number(1.0, Limit::AtLeastZero)),
        ("rolloffFactor", Member::Number(1.0, Limit::AtLeastZero)),
    ]),
    ("StereoPannerNode", "StereoPannerOptions", &[("pan", Member::Param(0.0, -1.0, 1.0))]),
    ("WaveShaperNode", "WaveShaperOptions", &[
        ("curve", Member::Curve),
        ("oversample", Member::Enum("OverSampleType", &["none", "2x", "4x"])),
    ]),
];

fn key(interface: &str, name: &str) -> String {
    format!("{interface}::{name}")
}

fn find_member(interface: &str, name: &str) -> Option<Member> {
    let (_, _, members) = NODES.iter().find(|(node, ..)| *node == interface)?;
    members.iter().find(|(member, _)| *member == name).map(|(_, member)| *member)
}

fn number<'s>(scope: &mut v8::PinScope<'s, '_>, value: f64) -> v8::Local<'s, v8::Value> {
    v8::Number::new(scope, value).into()
}

/// 读取节点的数值属性；节点不是该接口时返回 `None`。
pub(super) fn number_attribute<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, interface: &str, name: &str) -> Option<f64> {
    bulk_value(scope, node, &key(interface, name))?.number_value(scope)
}

/// 读取节点上某个 `AudioParam` 的当前值。
fn param_value<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, interface: &str, name: &str) -> Option<f64> {
    let param = v8::Local::<v8::Object>::try_from(bulk_value(scope, node, &key(interface, name))?).ok()?;
    audio_param::value(scope, param)
}

/// 在 `context` 所属的 Realm 中创建默认状态的节点；接口不在表中或 context 已脱离时返回 `None`。
pub(super) fn create_audio_node<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, interface: &str) -> Option<v8::Local<'s, v8::Object>> {
    let (interface, _, members) = NODES.iter().find(|(name, ..)| *name == interface)?;
    let realm = context.get_creation_context(scope)?;
    let scope = &mut v8::ContextScope::new(scope, realm);
    let nyquist = audio_context_sample_rate(scope, context) / 2.0;
    let node = new_instance(scope, interface)?;
    for (name, member) in *members {
        let value = match *member {
            Member::Param(default, min, max) => {
                let bound = |limit: f64| if limit.is_infinite() { nyquist.copysign(limit) } else { limit };
                let param = audio_param(scope, default, bound(min), bound(max));
                // Chrome 里这两类节点的参数固定为 k-rate。
                let fixed = match *interface { "DynamicsCompressorNode" => Some("DynamicsCompressor"), "AudioBufferSourceNode" => Some("AudioBufferSource"), _ => None };
                audio_param::attach(scope, param, context, fixed.map(|owner| format!("{owner}.{name}")));
                param.into()
            }
            Member::Number(default, _) => number(scope, default),
            Member::Enum(_, allowed) => v8str(scope, allowed[0]).into(),
            Member::Boolean(default) => v8::Boolean::new(scope, default).into(),
            Member::Buffer | Member::Curve => v8::null(scope).into(),
            Member::FftSize => number(scope, 2048.0),
        };
        set_bulk_value(scope, node, &key(interface, name), value);
    }
    graph::initialize_node(scope, node, context);
    match *interface {
        "OscillatorNode" | "ConstantSourceNode" | "AudioBufferSourceNode" => graph::initialize_source(scope, node),
        "DynamicsCompressorNode" => {
            set_web_audio_number_slot(scope, node, DYNAMICS_COMPRESSOR_REDUCTION_SLOT, 0.0);
            remember_context_compressor(scope, context, node);
        }
        _ => {}
    }
    Some(node)
}

/// 创建上下文的 `AudioListener`，默认朝向 -Z、头顶朝向 +Y。
pub(super) fn new_listener<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>) -> v8::Local<'s, v8::Object> {
    let listener = new_instance(scope, "AudioListener").expect("AudioListener interface should be installed");
    for name in ["positionX", "positionY", "positionZ", "forwardX", "forwardY", "forwardZ", "upX", "upY", "upZ"] {
        let default = match name { "forwardZ" => -1.0, "upY" => 1.0, _ => 0.0 };
        let param = audio_param(scope, default, -FLOAT_MAX, FLOAT_MAX);
        audio_param::attach(scope, param, context, None);
        set_bulk_value(scope, listener, &key("AudioListener", name), param.into());
    }
    listener
}

/// 渲染结束后更新节点全部参数的当前值。
pub(super) fn settle_params<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, end_time: f64) {
    let Some(interface) = moli_webapi_declare::web_api_object_type(scope, node).map(|interface| interface.name()) else { return };
    let Some((_, _, members)) = NODES.iter().find(|(name, ..)| *name == interface) else { return };
    for (name, _) in members.iter().filter(|(_, member)| matches!(member, Member::Param(..))) {
        let param = bulk_value(scope, node, &key(interface, name)).and_then(|param| v8::Local::<v8::Object>::try_from(param).ok());
        if let Some(param) = param { audio_param::settle(scope, param, end_time); }
    }
}

/// 把值转换成属性的 IDL 类型，不检查取值范围。
fn coerce<'s>(scope: &mut v8::PinScope<'s, '_>, member: Member, value: v8::Local<'s, v8::Value>, context: Context) -> Result<v8::Local<'s, v8::Value>, WebIdlError> {
    Ok(match member {
        Member::Param(..) => { let value = convert::<webidl::Float>(scope, value, context)?.0; number(scope, f64::from(value)) }
        Member::Number(..) => { let value = convert::<webidl::Double>(scope, value, context)?.0; number(scope, value) }
        Member::FftSize => { let value = convert::<webidl::UnsignedLong>(scope, value, context)?.0; number(scope, f64::from(value)) }
        Member::Boolean(_) => v8::Boolean::new(scope, value.boolean_value(scope)).into(),
        Member::Enum(kind, allowed) => {
            let text = convert::<webidl::DomString>(scope, value, context)?.0;
            let Some(text) = allowed.iter().find(|allowed| **allowed == text) else {
                return Err(WebIdlError::new(context, WebIdlErrorKind::InvalidEnum { kind, value: text }));
            };
            v8str(scope, text).into()
        }
        Member::Buffer if value.is_null_or_undefined() => v8::null(scope).into(),
        Member::Buffer => {
            let buffer = v8::Local::<v8::Object>::try_from(value).ok().filter(|buffer| web_api_interfaces::AudioBuffer::is_instance(scope, *buffer));
            buffer.ok_or_else(|| WebIdlError::cannot_convert(context, "AudioBuffer"))?.into()
        }
        Member::Curve if value.is_null_or_undefined() => v8::null(scope).into(),
        Member::Curve => {
            let array = v8::Local::<v8::Float32Array>::try_from(value).map_err(|_| WebIdlError::cannot_convert(context, "Float32Array"))?;
            if let Some(message) = webidl::fixed_buffer_error(value, "Float32Array") { return Err(WebIdlError::custom(message)); }
            let samples = float_samples(array);
            float32_array(scope, &samples).ok_or_else(|| WebIdlError::pending_exception(context))?.into()
        }
    })
}

/// 复制 `Float32Array` 的内容。
fn float_samples(array: v8::Local<'_, v8::Float32Array>) -> Vec<f32> {
    let mut bytes = vec![0; array.byte_length()];
    let copied = array.copy_contents(&mut bytes);
    bytes[..copied].as_chunks::<4>().0.iter().map(|bytes| f32::from_ne_bytes(*bytes)).collect()
}

fn float32_array<'s>(scope: &mut v8::PinScope<'s, '_>, samples: &[f32]) -> Option<v8::Local<'s, v8::Float32Array>> {
    let bytes = samples.iter().flat_map(|sample| sample.to_ne_bytes()).collect::<Vec<_>>();
    let store = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
    let buffer = v8::ArrayBuffer::with_backing_store(scope, &store);
    v8::Float32Array::new(scope, buffer, 0, samples.len())
}

/// `The X provided (n) is less than[ or equal to] the minimum bound (b).`
fn below_minimum(name: &str, given: f64, bound: f64) -> String {
    let equal = if given == bound { " or equal to" } else { "" };
    format!("The {name} provided ({given}) is less than{equal} the minimum bound ({bound}).")
}

fn index_error(scope: &mut v8::PinScope<'_, '_>, message: String) -> Option<()> {
    throw_dom_exception(scope, "IndexSizeError", 1, &message);
    None
}

/// 检查已转换的值是否允许写入；不允许时抛出异常并返回 `None`。
fn validate<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, name: &str, member: Member, value: v8::Local<'s, v8::Value>) -> Option<()> {
    let given = value.is_number().then(|| value.number_value(scope)).flatten().unwrap_or(0.0);
    match member {
        Member::Number(_, Limit::AtLeastZero) if given < 0.0 => { throw_range_error(scope, &below_minimum(name, given, 0.0)); None }
        Member::Number(_, Limit::AboveZero) if given <= 0.0 => { throw_range_error(scope, &below_minimum(name, given, 0.0)); None }
        Member::Number(_, Limit::ConeGain) if !(0.0..=1.0).contains(&given) => {
            throw_dom_exception(scope, "InvalidStateError", 11, &format!("The {name} provided ({given}) is outside the range [0, 1]."));
            None
        }
        Member::Number(_, Limit::Smoothing) if !(0.0..=1.0).contains(&given) => index_error(scope, format!("The smoothing value provided ({given}) is outside the range [0, 1].")),
        Member::Number(_, Limit::MaxDecibels) => {
            let bound = number_attribute(scope, node, "AnalyserNode", "minDecibels")?;
            if given <= bound { return index_error(scope, below_minimum(name, given, bound)); }
            Some(())
        }
        Member::Number(_, Limit::MinDecibels) => {
            let bound = number_attribute(scope, node, "AnalyserNode", "maxDecibels")?;
            if given < bound { return Some(()); }
            let equal = if given == bound { " or equal to" } else { "" };
            index_error(scope, format!("The {name} provided ({given}) is greater than{equal} the maximum bound ({bound})."))
        }
        Member::FftSize if !(32.0..=32768.0).contains(&given) => index_error(scope, format!("The FFT size provided ({given}) is outside the range [32, 32768].")),
        Member::FftSize if !(given as u32).is_power_of_two() => index_error(scope, format!("The value provided ({given}) is not a power of two.")),
        Member::Curve => {
            let Ok(curve) = v8::Local::<v8::Float32Array>::try_from(value) else { return Some(()) };
            if curve.length() >= 2 { return Some(()); }
            throw_dom_exception(scope, "InvalidAccessError", 15, &format!("The curve length provided ({}) is less than the minimum bound (2).", curve.length()));
            None
        }
        Member::Buffer => validate_buffer(scope, node, v8::Local::<v8::Object>::try_from(value).ok()?),
        _ => Some(()),
    }
}

/// 卷积节点限制采样率与声道数；音源节点只接受一次非空缓冲。
fn validate_buffer<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, buffer: v8::Local<'s, v8::Object>) -> Option<()> {
    if web_api_interfaces::AudioBufferSourceNode::is_instance(scope, node) {
        if get_private_value(scope, node, BUFFER_ASSIGNED).is_some() {
            throw_dom_exception(scope, "InvalidStateError", 11, "Cannot set buffer to non-null after it has been already been set to a non-null buffer");
            return None;
        }
        let assigned = v8::Boolean::new(scope, true).into();
        set_private_value(scope, node, BUFFER_ASSIGNED, assigned);
        return Some(());
    }
    let context = graph::node_context(scope, node)?;
    let (rate, expected) = (web_audio_number_slot(scope, buffer, "sampleRate")?, audio_context_sample_rate(scope, context));
    let channels = web_audio_number_slot(scope, buffer, AUDIO_BUFFER_CHANNEL_COUNT_SLOT)?;
    let error = if rate != expected { format!("The buffer sample rate of {rate} does not match the context rate of {expected} Hz.") }
        else if !matches!(channels as u32, 1 | 2 | 4) { format!("The buffer must have 1, 2, or 4 channels, not {channels}") }
        else { return Some(()) };
    throw_dom_exception(scope, "NotSupportedError", 9, &error);
    None
}

/// 音频节点属性赋值；不属于音频节点返回 `None`，值非法或应忽略时返回 `Some(None)`。
pub(in crate::context_bootstrap) fn convert_attribute<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, key: &str, value: v8::Local<'s, v8::Value>) -> Option<Option<v8::Local<'s, v8::Value>>> {
    let (interface, name) = key.split_once("::")?;
    let member = find_member(interface, name)?;
    let value = match coerce(scope, member, value, Context::argument("", 0)) {
        Ok(value) => value,
        // 赋非法枚举值静默忽略。
        Err(error) => { if !matches!(member, Member::Enum(..)) || error.is_pending_exception() { webidl::throw_error(scope, &error); } return Some(None); }
    };
    if interface == "OscillatorNode" && name == "type" && value.to_rust_string_lossy(scope) == "custom" {
        throw_dom_exception(scope, "InvalidStateError", 11, "'type' cannot be set directly to 'custom'.  Use setPeriodicWave() to create a custom Oscillator type.");
        return Some(None);
    }
    if !value.is_null() && validate(scope, node, name, member, value).is_none() { return Some(None); }
    Some(Some(value))
}

/// `WaveShaperNode.curve` 每次读取都返回新副本。
pub(in crate::context_bootstrap) fn wave_shaper_curve_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::WaveShaperNode::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let curve = bulk_value(scope, args.this(), "WaveShaperNode::curve").and_then(|curve| v8::Local::<v8::Float32Array>::try_from(curve).ok());
    let copy = curve.and_then(|curve| float32_array(scope, &float_samples(curve)));
    rv.set(copy.map_or_else(|| v8::null(scope).into(), Into::into));
}

/// 读取字典成员；缺省返回 `Ok(None)`。
/// 读取选项字典的一个成员；缺省或为 undefined 时返回 None。
pub(super) fn option<'s, T: webidl::WebIdlConverter<'s>>(scope: &mut v8::PinScope<'s, '_>, options: Option<v8::Local<'s, v8::Object>>, dictionary: &'static str, name: &'static str) -> Result<Option<T>, WebIdlError> {
    let context = Context::member(dictionary, name);
    let Some(options) = options else { return Ok(None) };
    let value = options.get(scope, v8str(scope, name).into()).ok_or_else(|| WebIdlError::pending_exception(context))?;
    if value.is_undefined() { return Ok(None); }
    convert(scope, value, context).map(Some)
}

/// 所有节点共有的声道选项。
pub(super) struct ChannelOptions {
    count: Option<u32>,
    mode: Option<String>,
    interpretation: Option<String>,
}

pub(super) fn channel_options<'s>(scope: &mut v8::PinScope<'s, '_>, options: Option<v8::Local<'s, v8::Object>>) -> Result<ChannelOptions, WebIdlError> {
    const DICTIONARY: &str = "AudioNodeOptions";
    let count = option::<webidl::UnsignedLong>(scope, options, DICTIONARY, "channelCount")?.map(|count| count.0);
    let mut choice = |name: &'static str, kind: &'static str, allowed: &[&str]| -> Result<Option<String>, WebIdlError> {
        let Some(value) = option::<webidl::DomString>(scope, options, DICTIONARY, name)?.map(|value| value.0) else { return Ok(None) };
        if allowed.contains(&value.as_str()) { return Ok(Some(value)); }
        Err(WebIdlError::new(Context::member(DICTIONARY, name), WebIdlErrorKind::InvalidEnum { kind, value }))
    };
    let mode = choice("channelCountMode", "ChannelCountMode", graph::COUNT_MODES)?;
    let interpretation = choice("channelInterpretation", "ChannelInterpretation", graph::INTERPRETATIONS)?;
    Ok(ChannelOptions { count, mode, interpretation })
}

/// 处理 `new XxxNode(context, options)` 与 `new PeriodicWave(context, options)`。
///
/// 返回 `None` 表示不属于本模块；`Some(None)` 表示已经抛出异常。
pub(in crate::context_bootstrap) fn construct<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str) -> Option<Option<v8::Local<'s, v8::Object>>> {
    let dictionary = if interface == "PeriodicWave" { "PeriodicWaveOptions" } else { NODES.iter().find(|(name, ..)| *name == interface)?.1 };
    let context = v8::Local::<v8::Object>::try_from(args.get(0)).ok().filter(|context| web_api_interfaces::BaseAudioContext::is_instance(scope, *context));
    let Some(context) = context else { throw_type_error(scope, "parameter 1 is not of type 'BaseAudioContext'."); return Some(None) };
    let options = args.get(1);
    // IIR 滤波器的选项是必填的。
    if !options.is_object() && (interface == "IIRFilterNode" || !options.is_null_or_undefined()) {
        throw_type_error(scope, &format!("The provided value is not of type '{dictionary}'."));
        return Some(None);
    }
    let options = v8::Local::<v8::Object>::try_from(options).ok();
    let object = match construct_with(scope, context, options, interface, dictionary) {
        Ok(object) => object,
        Err(error) => { webidl::throw_error(scope, &error); None }
    };
    // 子类构造时保留 `new.target` 的原型。
    if let (Some(object), Some(prototype)) = (object, args.this().get_prototype(scope)) { let _ = object.set_prototype(scope, prototype); }
    Some(object)
}

/// 读取全部选项后再创建节点；`Ok(None)` 表示已经抛出异常。
fn construct_with<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, options: Option<v8::Local<'s, v8::Object>>, interface: &str, dictionary: &'static str) -> Result<Option<v8::Local<'s, v8::Object>>, WebIdlError> {
    if interface == "PeriodicWave" {
        let _ = option::<webidl::Boolean>(scope, options, "PeriodicWaveConstraints", "disableNormalization")?;
        let imag = float_sequence(scope, options, dictionary, "imag")?;
        let real = float_sequence(scope, options, dictionary, "real")?;
        return Ok(new_periodic_wave(scope, context, real, imag));
    }
    let channels = channel_options(scope, options)?;
    let mut values = Vec::new();
    let mut size = None;
    let mut wave = None;
    let node = match interface {
        "IIRFilterNode" => {
            let feedback = coefficients(scope, options, "feedback")?;
            let feedforward = coefficients(scope, options, "feedforward")?;
            new_iir_filter(scope, context, feedforward, feedback)
        }
        _ => {
            match interface {
                "ChannelSplitterNode" => size = option::<webidl::UnsignedLong>(scope, options, dictionary, "numberOfOutputs")?.map(|size| f64::from(size.0)),
                "ChannelMergerNode" => size = option::<webidl::UnsignedLong>(scope, options, dictionary, "numberOfInputs")?.map(|size| f64::from(size.0)),
                _ => {}
            }
            let members = NODES.iter().find(|(name, ..)| *name == interface).map_or(&[][..], |(_, _, members)| *members);
            for (name, member) in members {
                let value = match (interface, *name) {
                    ("ConvolverNode", "normalize") => option::<webidl::Boolean>(scope, options, dictionary, "disableNormalization")?.map(|disabled| v8::Boolean::new(scope, !disabled.0).into()),
                    ("WaveShaperNode", "curve") => match float_sequence(scope, options, dictionary, "curve")? {
                        Some(samples) => float32_array(scope, &samples).map(Into::into),
                        None => None,
                    },
                    _ => match option::<v8::Local<'s, v8::Value>>(scope, options, dictionary, name)? {
                        Some(value) => Some(coerce(scope, *member, value, Context::member(dictionary, name))?),
                        None => None,
                    },
                };
                if let Some(value) = value { values.push((*name, *member, value)); }
            }
            if interface == "DelayNode" { size = option::<webidl::Double>(scope, options, dictionary, "maxDelayTime")?.map(|size| size.0); }
            if interface == "OscillatorNode" {
                wave = option::<v8::Local<'s, v8::Value>>(scope, options, dictionary, "periodicWave")?;
                if wave.is_some_and(|wave| !is_periodic_wave(scope, wave)) { return Err(WebIdlError::cannot_convert(Context::member(dictionary, "periodicWave"), "PeriodicWave")); }
                let custom = values.iter().any(|(name, _, value)| *name == "type" && value.to_rust_string_lossy(scope) == "custom");
                if custom && wave.is_none() {
                    throw_dom_exception(scope, "InvalidStateError", 11, "A PeriodicWave must be specified if the type is set to \"custom\"");
                    return Ok(None);
                }
            }
            new_sized_node(scope, context, interface, size)
        }
    };
    let Some(node) = node else { return Ok(None) };
    Ok(apply_options(scope, node, interface, channels, &values, wave).map(|()| node))
}

/// 把已转换的选项写进新节点；任何一项超出范围时抛出异常并返回 `None`。
/// 写入声道选项；取值不被节点接受时抛出异常并返回 None。
pub(super) fn apply_channel_options<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, channels: ChannelOptions) -> Option<()> {
    if let Some(count) = channels.count { graph::set_channel_count(scope, node, count)?; }
    if let Some(mode) = channels.mode { graph::set_channel_count_mode(scope, node, &mode)?; }
    if let Some(interpretation) = channels.interpretation { graph::set_channel_interpretation(scope, node, &interpretation)?; }
    Some(())
}

fn apply_options<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, interface: &str, channels: ChannelOptions, values: &[(&'static str, Member, v8::Local<'s, v8::Value>)], wave: Option<v8::Local<'s, v8::Value>>) -> Option<()> {
    apply_channel_options(scope, node, channels)?;
    if interface == "AnalyserNode" {
        // 两个分贝边界一起生效，因此先比较彼此再写入。
        let given = |name: &str, default: f64| values.iter().find(|(member, ..)| *member == name).and_then(|(_, _, value)| value.number_value(scope)).unwrap_or(default);
        let (max, min) = (given("maxDecibels", -30.0), given("minDecibels", -100.0));
        if min >= max {
            throw_dom_exception(scope, "IndexSizeError", 1, &format!("maxDecibels ({max}) must be greater than or equal to minDecibels ( {min})."));
            return None;
        }
    }
    for (name, member, value) in values {
        let target = key(interface, name);
        if matches!(member, Member::Param(..)) {
            let param = v8::Local::<v8::Object>::try_from(bulk_value(scope, node, &target)?).ok()?;
            let value = value.number_value(scope)?;
            audio_param::set_value(scope, param, value);
            continue;
        }
        let decibels = matches!(member, Member::Number(_, Limit::MaxDecibels | Limit::MinDecibels));
        if !decibels && !value.is_null() { validate(scope, node, name, *member, *value)?; }
        set_bulk_value(scope, node, &target, *value);
    }
    if wave.is_some() { let custom = v8str(scope, "custom").into(); set_bulk_value(scope, node, "OscillatorNode::type", custom); }
    Some(())
}

/// 创建可指定端口数（分离、合并）或最大延迟（延迟）的节点；`size` 省略时用默认值，越界抛异常。
fn new_sized_node<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, interface: &str, size: Option<f64>) -> Option<v8::Local<'s, v8::Object>> {
    match (interface, size) {
        ("ChannelSplitterNode" | "ChannelMergerNode", Some(size)) if !(1.0..=32.0).contains(&size) => {
            let ports = if interface == "ChannelSplitterNode" { "outputs" } else { "inputs" };
            throw_dom_exception(scope, "IndexSizeError", 1, &format!("The number of {ports} provided ({size}) is outside the range [1, 32]."));
            return None;
        }
        ("DelayNode", Some(size)) if size <= 0.0 || size >= 180.0 => {
            throw_dom_exception(scope, "NotSupportedError", 9, &format!("The max delay time provided ({size}) is outside the range (0, 180)."));
            return None;
        }
        _ => {}
    }
    let node = create_audio_node(scope, context, interface)?;
    if let Some(size) = size {
        match interface {
            "ChannelSplitterNode" => graph::set_ports(scope, node, None, Some(size as u32)),
            "ChannelMergerNode" => graph::set_ports(scope, node, Some(size as u32), None),
            "DelayNode" => {
                let param = v8::Local::<v8::Object>::try_from(bulk_value(scope, node, "DelayNode::delayTime")?).ok()?;
                audio_param::set_maximum(scope, param, size);
            }
            _ => {}
        }
    }
    Some(node)
}

fn float_sequence<'s>(scope: &mut v8::PinScope<'s, '_>, options: Option<v8::Local<'s, v8::Object>>, dictionary: &'static str, name: &'static str) -> Result<Option<Vec<f32>>, WebIdlError> {
    Ok(option::<webidl::Sequence<webidl::Float>>(scope, options, dictionary, name)?.map(|values| values.0.into_iter().map(|value| value.0).collect()))
}

/// 读取 IIR 滤波器必填的系数列表。
fn coefficients<'s>(scope: &mut v8::PinScope<'s, '_>, options: Option<v8::Local<'s, v8::Object>>, name: &'static str) -> Result<Vec<f64>, WebIdlError> {
    let values = option::<webidl::Sequence<webidl::Double>>(scope, options, "IIRFilterOptions", name)?;
    let values = values.ok_or_else(|| WebIdlError::missing_required(Context::member("IIRFilterOptions", name)))?;
    Ok(values.0.into_iter().map(|value| value.0).collect())
}

fn new_iir_filter<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, feedforward: Vec<f64>, feedback: Vec<f64>) -> Option<v8::Local<'s, v8::Object>> {
    for (name, values) in [("feedforward", &feedforward), ("feedback", &feedback)] {
        if !(1..=20).contains(&values.len()) {
            throw_dom_exception(scope, "NotSupportedError", 9, &format!("The number of {name} coefficients provided ({}) is outside the range [1, 20].", values.len()));
            return None;
        }
    }
    let error = if feedforward.iter().all(|value| *value == 0.0) { Some("At least one feedforward coefficient must be non-zero.") }
        else if feedback[0] == 0.0 { Some("First feedback coefficient cannot be zero.") }
        else { None };
    if let Some(error) = error { throw_dom_exception(scope, "InvalidStateError", 11, error); return None; }
    let node = create_audio_node(scope, context, "IIRFilterNode")?;
    for (slot, values) in [(FEEDFORWARD, feedforward), (FEEDBACK, feedback)] {
        let values = values.into_iter().map(|value| number(scope, value)).collect::<Vec<_>>();
        let values = v8::Array::new_with_elements(scope, &values);
        set_private_value(scope, node, slot, values.into());
    }
    Some(node)
}

/// 创建周期波；两组系数长度须一致且不少于 2，省略的一组按 0 处理。
fn new_periodic_wave<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, real: Option<Vec<f32>>, imag: Option<Vec<f32>>) -> Option<v8::Local<'s, v8::Object>> {
    let error = match (&real, &imag) {
        (Some(real), Some(imag)) if real.len() != imag.len() => Some(format!("length of real array ({}) and length of imaginary array ({}) must match.", real.len(), imag.len())),
        (Some(real), _) if real.len() < 2 => Some(format!("The length of the real array provided ({}) is less than the minimum bound (2).", real.len())),
        (None, Some(imag)) if imag.len() < 2 => Some(format!("The length of the imaginary array provided ({}) is less than the minimum bound (2).", imag.len())),
        _ => None,
    };
    if let Some(error) = error { throw_dom_exception(scope, "IndexSizeError", 1, &error); return None; }
    let realm = context.get_creation_context(scope)?;
    let scope = &mut v8::ContextScope::new(scope, realm);
    new_instance(scope, "PeriodicWave")
}

fn is_periodic_wave<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> bool {
    v8::Local::<v8::Object>::try_from(value).is_ok_and(|wave| web_api_interfaces::PeriodicWave::is_instance(scope, wave))
}

/// `OscillatorNode.setPeriodicWave(wave)`：把类型切换为 `custom`。
pub(super) fn set_periodic_wave<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::OscillatorNode::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if !is_periodic_wave(scope, args.get(0)) { throw_type_error(scope, "parameter 1 is not of type 'PeriodicWave'."); return; }
    let custom = v8str(scope, "custom").into();
    set_bulk_value(scope, args.this(), "OscillatorNode::type", custom);
}

/// 无参数的 `createXxx()`；回调数据为节点接口名。
pub(super) fn create_node_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !require_base_audio_context(scope, args.this()) { return; }
    let interface = args.data().to_rust_string_lossy(scope);
    if let Some(node) = create_audio_node(scope, args.this(), &interface) { rv.set(node.into()); }
}

/// `createDelay`、`createChannelSplitter`、`createChannelMerger`、`createIIRFilter`、`createPeriodicWave` 与 `createScriptProcessor`；回调数据为节点接口名。
pub(super) fn create_configured_node_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !require_base_audio_context(scope, args.this()) { return; }
    let interface = args.data().to_rust_string_lossy(scope);
    match create_configured_node(scope, &args, &interface) {
        Ok(Some(node)) => rv.set(node.into()),
        Ok(None) => {}
        Err(error) => webidl::throw_error(scope, &error),
    }
}

fn create_configured_node<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str) -> Result<Option<v8::Local<'s, v8::Object>>, WebIdlError> {
    let context = args.this();
    let position = |index: usize| Context::argument("", index);
    if args.length() < 2 && matches!(interface, "IIRFilterNode" | "PeriodicWave") { return Err(WebIdlError::missing_arguments(position(2), 2, args.length() as usize)); }
    match interface {
        "DelayNode" => {
            let size = if args.get(0).is_undefined() { None } else { Some(convert::<webidl::Double>(scope, args.get(0), position(1))?.0) };
            Ok(new_sized_node(scope, context, interface, size))
        }
        "IIRFilterNode" => {
            let feedforward = convert::<webidl::Sequence<webidl::Double>>(scope, args.get(0), position(1))?.0.into_iter().map(|value| value.0).collect();
            let feedback = convert::<webidl::Sequence<webidl::Double>>(scope, args.get(1), position(2))?.0.into_iter().map(|value| value.0).collect();
            Ok(new_iir_filter(scope, context, feedforward, feedback))
        }
        "PeriodicWave" => {
            let real = convert::<webidl::Sequence<webidl::Float>>(scope, args.get(0), position(1))?.0.into_iter().map(|value| value.0).collect();
            let imag = convert::<webidl::Sequence<webidl::Float>>(scope, args.get(1), position(2))?.0.into_iter().map(|value| value.0).collect();
            let constraints = webidl::dictionary_arg(args, 2, "PeriodicWaveConstraints", position(3))?;
            let _ = option::<webidl::Boolean>(scope, constraints, "PeriodicWaveConstraints", "disableNormalization")?;
            Ok(new_periodic_wave(scope, context, Some(real), Some(imag)))
        }
        "ScriptProcessorNode" => {
            let mut size = |index: i32, default: u32| -> Result<u32, WebIdlError> {
                if args.get(index).is_undefined() { return Ok(default); }
                Ok(convert::<webidl::UnsignedLong>(scope, args.get(index), position(index as usize + 1))?.0)
            };
            let (buffer_size, inputs, outputs) = (size(0, 0)?, size(1, 2)?, size(2, 2)?);
            Ok(new_script_processor(scope, context, buffer_size, inputs, outputs))
        }
        _ => {
            let size = if args.get(0).is_undefined() { None } else { Some(f64::from(convert::<webidl::UnsignedLong>(scope, args.get(0), position(1))?.0)) };
            Ok(new_sized_node(scope, context, interface, size))
        }
    }
}

fn new_script_processor<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, buffer_size: u32, inputs: u32, outputs: u32) -> Option<v8::Local<'s, v8::Object>> {
    let error = if inputs == 0 && outputs == 0 { Some("number of input channels and output channels cannot both be zero.".to_owned()) }
        else if inputs > 32 { Some(format!("number of input channels ({inputs}) exceeds maximum (32).")) }
        else if outputs > 32 { Some(format!("number of output channels ({outputs}) exceeds maximum (32).")) }
        else if buffer_size != 0 && !(buffer_size.is_power_of_two() && (256..=16384).contains(&buffer_size)) { Some(format!("buffer size ({buffer_size}) must be 0 or a power of two between 256 and 16384.")) }
        else { None };
    if let Some(error) = error { throw_dom_exception(scope, "IndexSizeError", 1, &error); return None; }
    let realm = context.get_creation_context(scope)?;
    let scope = &mut v8::ContextScope::new(scope, realm);
    let node = new_instance(scope, "ScriptProcessorNode")?;
    // 离线上下文自动选择 256；实时上下文按输出延迟选择，Chrome 在常见设备上为 2048。
    let automatic = if web_api_interfaces::OfflineAudioContext::is_instance(scope, context) { 256 } else { 2048 };
    set_web_audio_number_slot(scope, node, SCRIPT_PROCESSOR_BUFFER_SIZE_SLOT, f64::from(if buffer_size == 0 { automatic } else { buffer_size }));
    graph::initialize_node(scope, node, context);
    graph::force_channel_count(scope, node, inputs);
    Some(node)
}

/// `createMediaStreamDestination`、`createMediaStreamSource` 与 `createMediaElementSource`；回调数据为节点接口名。
pub(super) fn create_media_node_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let context = args.this();
    if !web_api_interfaces::AudioContext::is_instance(scope, context) { throw_type_error(scope, "Illegal invocation"); return; }
    let source = v8::Local::<v8::Object>::try_from(args.get(0)).ok();
    let interface = match args.data().to_rust_string_lossy(scope).as_str() {
        "MediaStreamAudioSourceNode" => {
            if !source.is_some_and(|source| web_api_interfaces::MediaStream::is_instance(scope, source)) { throw_type_error(scope, "parameter 1 is not of type 'MediaStream'."); return; }
            "MediaStreamAudioSourceNode"
        }
        "MediaElementAudioSourceNode" => {
            if !source.is_some_and(|source| web_api_interfaces::HTMLMediaElement::is_instance(scope, source)) { throw_type_error(scope, "parameter 1 is not of type 'HTMLMediaElement'."); return; }
            "MediaElementAudioSourceNode"
        }
        _ => "MediaStreamAudioDestinationNode",
    };
    let Some(realm) = context.get_creation_context(scope) else { return };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let Some(node) = new_instance(scope, interface) else { return };
    if initialize_media_node(scope, node, context, source).is_some() { rv.set(node.into()); }
}

/// 把媒体节点接入音频图；构造函数与 `createMediaXxx()` 共用。来源不可用时抛异常并返回 `None`。
pub(in crate::context_bootstrap) fn initialize_media_node<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, context: v8::Local<'s, v8::Object>, source: Option<v8::Local<'s, v8::Object>>) -> Option<()> {
    use crate::context_bootstrap::constructors::data_objects::media;
    if web_api_interfaces::MediaStreamAudioDestinationNode::is_instance(scope, node) {
        let sample_rate = super::buffers::audio_context_sample_rate(scope, context);
        let stream = media::new_audio_destination_stream(scope, sample_rate)?;
        set_bulk_value(scope, node, "MediaStreamAudioDestinationNode::stream", stream.into());
    } else if web_api_interfaces::MediaStreamAudioSourceNode::is_instance(scope, node) {
        let stream = source?;
        if !media::has_audio_track(scope, stream) {
            throw_dom_exception(scope, "InvalidStateError", 11, "MediaStream has no audio track");
            return None;
        }
        set_bulk_value(scope, node, "MediaStreamAudioSourceNode::mediaStream", stream.into());
    } else {
        let element = source?;
        if get_private_value(scope, element, MEDIA_ELEMENT_CONNECTED).is_some() {
            throw_dom_exception(scope, "InvalidStateError", 11, "HTMLMediaElement already connected previously to a different MediaElementSourceNode.");
            return None;
        }
        let connected = v8::Boolean::new(scope, true).into();
        set_private_value(scope, element, MEDIA_ELEMENT_CONNECTED, connected);
        set_bulk_value(scope, node, "MediaElementAudioSourceNode::mediaElement", element.into());
    }
    graph::initialize_node(scope, node, context);
    Some(())
}

/// `BiquadFilterNode` 与 `IIRFilterNode` 的 `getFrequencyResponse(frequencyHz, magResponse, phaseResponse)`。
fn write_frequency_response<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, nyquist: f64, filter: &Coefficients) {
    let mut arrays = Vec::with_capacity(3);
    for index in 0..3 {
        let Ok(array) = v8::Local::<v8::Float32Array>::try_from(args.get(index)) else {
            throw_type_error(scope, &format!("parameter {} is not of type 'Float32Array'.", index + 1));
            return;
        };
        if let Some(message) = webidl::fixed_buffer_error(array.into(), "Float32Array") { throw_type_error(scope, &message); return; }
        arrays.push(array);
    }
    let length = arrays[0].length();
    for (name, array) in [("magResponse", arrays[1]), ("phaseResponse", arrays[2])] {
        if array.length() != length {
            throw_dom_exception(scope, "InvalidAccessError", 15, &format!("The {name} length provided ({}) is outside the range [{length}, {length}].", array.length()));
            return;
        }
    }
    for (index, frequency) in float_samples(arrays[0]).into_iter().enumerate() {
        let (magnitude, phase) = filter.response(f64::from(frequency) / nyquist);
        for (array, value) in [(arrays[1], magnitude), (arrays[2], phase)] {
            let value = number(scope, f64::from(value));
            if array.set_own_index(scope, index as u32, value).is_none() { return; }
        }
    }
}

pub(super) fn biquad_frequency_response<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    const INTERFACE: &str = "BiquadFilterNode";
    let node = args.this();
    if !web_api_interfaces::BiquadFilterNode::is_instance(scope, node) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some(context) = graph::node_context(scope, node) else { return };
    let nyquist = audio_context_sample_rate(scope, context) / 2.0;
    let kind = bulk_value(scope, node, "BiquadFilterNode::type").map(|kind| kind.to_rust_string_lossy(scope)).unwrap_or_default();
    let mut value = |name| param_value(scope, node, INTERFACE, name).unwrap_or(0.0);
    let frequency = value("frequency") / nyquist * super::response::power(2.0, value("detune") / 1200.0);
    let filter = biquad(&kind, frequency, value("Q"), value("gain"));
    write_frequency_response(scope, &args, nyquist, &filter);
}

/// `IIRFilterNode` 与 `PannerNode` 的方法；不属于本模块的成员返回 `false`。
pub(in crate::context_bootstrap) fn call_method<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, rv: &mut v8::ReturnValue<'s, v8::Value>, method: &str) -> bool {
    let node = args.this();
    match method {
        "IIRFilterNode::getFrequencyResponse" => {
            let Some(context) = graph::node_context(scope, node) else { return true };
            let nyquist = audio_context_sample_rate(scope, context) / 2.0;
            let mut values = |slot| -> Vec<f64> {
                let Some(values) = web_audio_array_slot(scope, node, slot) else { return Vec::new() };
                (0..values.length()).filter_map(|index| values.get_index(scope, index)?.number_value(scope)).collect()
            };
            let filter = Coefficients { numerator: values(FEEDFORWARD), denominator: values(FEEDBACK) };
            write_frequency_response(scope, args, nyquist, &filter);
        }
        "PannerNode::setPosition" | "PannerNode::setOrientation" | "AudioListener::setPosition" | "AudioListener::setOrientation" => {
            let (interface, names): (_, &[&str]) = match method {
                "PannerNode::setOrientation" => ("PannerNode", &["orientationX", "orientationY", "orientationZ"]),
                "PannerNode::setPosition" => ("PannerNode", &["positionX", "positionY", "positionZ"]),
                "AudioListener::setPosition" => ("AudioListener", &["positionX", "positionY", "positionZ"]),
                _ => ("AudioListener", &["forwardX", "forwardY", "forwardZ", "upX", "upY", "upZ"]),
            };
            let mut values = Vec::with_capacity(names.len());
            for index in 0..names.len() {
                match convert::<webidl::Float>(scope, args.get(index as i32), Context::argument("", index + 1)) {
                    Ok(value) => values.push(f64::from(value.0)),
                    Err(error) => { webidl::throw_error(scope, &error); return true; }
                }
            }
            for (name, value) in names.iter().zip(values) {
                let param = bulk_value(scope, node, &key(interface, name)).and_then(|param| v8::Local::<v8::Object>::try_from(param).ok());
                if let Some(param) = param { audio_param::set_value(scope, param, value); }
            }
        }
        "AudioPlaybackStats::resetLatency" => {}
        "AudioPlaybackStats::toJSON" => {
            let json = v8::Object::new(scope);
            for name in ["underrunDuration", "underrunEvents", "totalDuration", "averageLatency", "minimumLatency", "maximumLatency"] {
                let (name, zero) = (v8str(scope, name), number(scope, 0.0));
                let _ = json.create_data_property(scope, name.into(), zero);
            }
            rv.set(json.into());
        }
        _ => return false,
    }
    true
}

/// 音频上下文只读属性的初始值；不属于本模块的成员返回 `None`。
pub(in crate::context_bootstrap) fn initial_value<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, key: &str) -> Option<v8::Local<'s, v8::Value>> {
    Some(match key {
        "AudioContext::baseLatency" => number(scope, 0.01),
        "AudioContext::outputLatency" => number(scope, 0.0),
        "AudioContext::sinkId" => v8::String::empty(scope).into(),
        "BaseAudioContext::renderQuantumSize" => number(scope, 128.0),
        "AudioContext::playbackStats" => {
            let stats = new_instance(scope, "AudioPlaybackStats")?;
            set_bulk_value(scope, object, key, stats.into());
            stats.into()
        }
        _ if key.starts_with("AudioPlaybackStats::") => number(scope, 0.0),
        _ => return None,
    })
}
