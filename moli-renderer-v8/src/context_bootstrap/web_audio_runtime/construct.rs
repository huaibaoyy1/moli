//! 音频节点的创建：`context.createGain()` 与 `new GainNode(context)` 共用同一份默认值。

use super::*;

/// 各节点构造选项的字典名。
const OPTIONS: &[(&str, &str)] = &[
    ("AnalyserNode", "AnalyserOptions"),
    ("BiquadFilterNode", "BiquadFilterOptions"),
    ("DynamicsCompressorNode", "DynamicsCompressorOptions"),
    ("GainNode", "GainOptions"),
    ("OscillatorNode", "OscillatorOptions"),
];

/// 在 `context` 所属的 Realm 中创建 `interface` 节点；接口未支持或 context 已脱离时返回 `None`。
pub(super) fn create_audio_node<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, interface: &str) -> Option<v8::Local<'s, v8::Object>> {
    let realm = context.get_creation_context(scope)?;
    let scope = &mut v8::ContextScope::new(scope, realm);
    let nyquist = audio_context_sample_rate(scope, context) / 2.0;
    let node = match interface {
        "OscillatorNode" => {
            let frequency = audio_param(scope, 440.0, -nyquist, nyquist);
            let detune = detune_param(scope);
            OscillatorNodeObjectDeclaration::new("sine", frequency, detune).bind(scope).ok()?
        }
        "DynamicsCompressorNode" => {
            let threshold = audio_param(scope, -24.0, -100.0, 0.0);
            let knee = audio_param(scope, 30.0, 0.0, 40.0);
            let ratio = audio_param(scope, 12.0, 1.0, 20.0);
            let attack = audio_param(scope, 0.003, 0.0, 1.0);
            let release = audio_param(scope, 0.25, 0.0, 1.0);
            DynamicsCompressorNodeObjectDeclaration::new(threshold, knee, ratio, attack, release, 0.0).bind(scope).ok()?
        }
        "AnalyserNode" => AnalyserNodeObjectDeclaration::new(2048.0, -100.0, -30.0, 0.8).bind(scope).ok()?,
        "GainNode" => {
            let gain = audio_param(scope, 1.0, -f64::MAX, f64::MAX);
            GainNodeObjectDeclaration::new(gain).bind(scope).ok()?
        }
        "BiquadFilterNode" => biquad::new_biquad_filter(scope, nyquist),
        _ => return None,
    };
    graph::initialize_node(scope, node, context);
    match interface {
        "OscillatorNode" => graph::initialize_source(scope, node),
        "DynamicsCompressorNode" => remember_context_compressor(scope, context, node),
        _ => {}
    }
    Some(node)
}

/// 处理 `new XxxNode(context, options)`；返回新节点，参数错误时抛异常并返回 `None`。
///
/// 选项按节点上的同名属性写入：值是 `AudioParam` 的写它的 `value`，其余直接赋值，因此范围与枚举校验沿用属性 setter。
/// shortcut: `type` 之外的非法枚举值按 setter 规则忽略; 页面依赖 `channelCountMode` 等选项报错时再逐项校验。
pub(in crate::context_bootstrap) fn construct_audio_node<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str) -> Option<v8::Local<'s, v8::Object>> {
    let (_, dictionary) = OPTIONS.iter().find(|(name, _)| *name == interface)?;
    let context = v8::Local::<v8::Object>::try_from(args.get(0)).ok().filter(|context| web_api_interfaces::BaseAudioContext::is_instance(scope, *context));
    let Some(context) = context else {
        throw_type_error(scope, "parameter 1 is not of type 'BaseAudioContext'.");
        return None;
    };
    let options = args.get(1);
    if !options.is_null_or_undefined() && !options.is_object() {
        throw_type_error(scope, &format!("The provided value is not of type '{dictionary}'."));
        return None;
    }
    let options = v8::Local::<v8::Object>::try_from(options).ok();
    if interface == "OscillatorNode" && let Some(options) = options {
        let value = options.get(scope, v8str(scope, "type").into())?;
        if !value.is_undefined() {
            let value = value.to_string(scope)?.to_rust_string_lossy(scope);
            if value == "custom" {
                crate::context_bootstrap::throw_dom_exception_value(scope, "A PeriodicWave must be specified if the type is set to \"custom\"", "InvalidStateError");
                return None;
            }
            if !matches!(value.as_str(), "sine" | "square" | "sawtooth" | "triangle") {
                throw_type_error(scope, &format!("Failed to read the 'type' property from '{dictionary}': The provided value '{value}' is not a valid enum value of type OscillatorType."));
                return None;
            }
        }
    }
    let node = create_audio_node(scope, context, interface)?;
    // 子类构造时保留 `new.target` 的原型。
    if let Some(prototype) = args.this().get_prototype(scope) { let _ = node.set_prototype(scope, prototype); }
    let Some(options) = options else { return Some(node) };
    for name in ["type", "frequency", "detune", "Q", "gain", "threshold", "knee", "ratio", "attack", "release", "fftSize", "maxDecibels", "minDecibels", "smoothingTimeConstant", "channelCount", "channelCountMode", "channelInterpretation"] {
        let key = v8str(scope, name);
        if !node.has(scope, key.into())? { continue; }
        let value = options.get(scope, key.into())?;
        if value.is_undefined() { continue; }
        let current = node.get(scope, key.into())?;
        match v8::Local::<v8::Object>::try_from(current) {
            Ok(param) => param.set(scope, v8str(scope, "value").into(), value)?,
            Err(_) => node.set(scope, key.into(), value)?,
        };
    }
    Some(node)
}
