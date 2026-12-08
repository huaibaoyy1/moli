use super::*;
use crate::web_api_interfaces;

const BIQUAD_TYPE_SLOT: &str = "__moliBiquadType";
const BIQUAD_FREQUENCY_SLOT: &str = "__moliBiquadFrequency";
const BIQUAD_DETUNE_SLOT: &str = "__moliBiquadDetune";
const BIQUAD_Q_SLOT: &str = "__moliBiquadQ";
const BIQUAD_GAIN_SLOT: &str = "__moliBiquadGain";

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::BiquadFilterNode)]
struct BiquadFilterNodeObjectDeclaration<'scope> {
    #[webapi(slot = BIQUAD_TYPE_SLOT)]
    kind: &'static str,
    #[webapi(slot = BIQUAD_FREQUENCY_SLOT)]
    frequency: v8::Local<'scope, v8::Object>,
    #[webapi(slot = BIQUAD_DETUNE_SLOT)]
    detune: v8::Local<'scope, v8::Object>,
    #[webapi(slot = BIQUAD_Q_SLOT)]
    q: v8::Local<'scope, v8::Object>,
    #[webapi(slot = BIQUAD_GAIN_SLOT)]
    gain: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BiquadFilterNode, enumerable)]
struct BiquadFilterNodePrototypeDeclaration {
    #[webapi(accessor_property = "type", getter = biquad_type_getter, setter = biquad_type_setter)]
    r#type: (),
    #[webapi(accessor_property = "frequency", getter = biquad_frequency_getter)]
    r#frequency: (),
    #[webapi(accessor_property = "detune", getter = biquad_detune_getter)]
    r#detune: (),
    #[webapi(accessor_property = "Q", getter = biquad_q_getter)]
    r#_q: (),
    #[webapi(accessor_property = "gain", getter = biquad_gain_getter)]
    r#gain: (),
    #[webapi(method, length = 3, callback = get_frequency_response)]
    get_frequency_response: (),
}

/// 读取 BiquadFilterNode 的私有字段；参数为 Realm、receiver、返回槽及 private slot；返回原值；非法 receiver 抛 TypeError；AudioParam对象保持identity。
fn biquad_param_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>, slot: &'static str) {
    if !web_api_interfaces::BiquadFilterNode::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if let Some(value) = get_private_value(scope, args.this(), slot) { rv.set(value); }
}

/// 返回滤波器 type；参数为 Realm、receiver 与返回槽；返回字符串；非法 receiver 抛 TypeError；从private backing读取。
fn biquad_type_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { biquad_param_getter(scope, args, rv, BIQUAD_TYPE_SLOT); }
/// 更新滤波器 type；参数为 Realm、receiver 和新值；无返回值；非法 receiver 抛 TypeError；字符串转换失败保留其异常。
fn biquad_type_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) { if !web_api_interfaces::BiquadFilterNode::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; } if let Some(value) = args.get(0).to_string(scope) { set_private_value(scope, args.this(), BIQUAD_TYPE_SLOT, value.into()); } }
/// 返回 frequency AudioParam；参数为 Realm、receiver 与返回槽；返回构造时同一对象；非法 receiver 抛 TypeError；保持对象identity。
fn biquad_frequency_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { biquad_param_getter(scope, args, rv, BIQUAD_FREQUENCY_SLOT); }
/// 返回 detune AudioParam；参数为 Realm、receiver 与返回槽；返回构造时同一对象；非法 receiver 抛 TypeError；保持对象identity。
fn biquad_detune_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { biquad_param_getter(scope, args, rv, BIQUAD_DETUNE_SLOT); }
/// 返回 Q AudioParam；参数为 Realm、receiver 与返回槽；返回构造时同一对象；非法 receiver 抛 TypeError；保持对象identity。
fn biquad_q_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { biquad_param_getter(scope, args, rv, BIQUAD_Q_SLOT); }
/// 返回 gain AudioParam；参数为 Realm、receiver 与返回槽；返回构造时同一对象；非法 receiver 抛 TypeError；保持对象identity。
fn biquad_gain_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { biquad_param_getter(scope, args, rv, BIQUAD_GAIN_SLOT); }

pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    BiquadFilterNodePrototypeDeclaration::initialize_prototype_template(
        scope,
        template.prototype_template(scope),
    );
}

pub(super) fn create_biquad_filter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !require_base_audio_context(scope, args.this()) {
        return;
    }
    // Match Blink's BiquadFilterNode parameter defaults and float bounds.
    let nyquist = audio_context_sample_rate(scope, args.this()) / 2.0;
    let frequency = audio_param(scope, 350.0, 0.0, nyquist);
    let detune = detune_param(scope);
    let q = audio_param(scope, 1.0, f32::MIN as f64, f32::MAX as f64);
    let gain_max = (40.0_f32 * f32::MAX.log10()) as f64;
    let gain = audio_param(scope, 0.0, f32::MIN as f64, gain_max);
    let node =
        BiquadFilterNodeObjectDeclaration::new("lowpass", frequency, detune, q, gain)
            .bind(scope)
            .expect("BiquadFilterNode declaration should bind");
    graph::initialize_node(scope, node, args.this());
    rv.set(node.into());
}

fn get_frequency_response<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !web_api_interfaces::BiquadFilterNode::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation: expected a BiquadFilterNode.");
        return;
    }
    // Node/AudioParam metadata is available independently of the DSP backend.
    // Do not silently return fabricated response curves for an unimplemented filter.
    throw_dom_exception(
        scope,
        "NotSupportedError",
        9,
        "Biquad frequency response calculation is not implemented.",
    );
}
