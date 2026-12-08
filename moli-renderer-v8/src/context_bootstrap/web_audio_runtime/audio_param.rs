use super::*;
use crate::web_api_interfaces;

const DEFAULT_VALUE: &str = "__moliAudioParamDefaultValue";
const MIN_VALUE: &str = "__moliAudioParamMinValue";
const MAX_VALUE: &str = "__moliAudioParamMaxValue";
const VALUE: &str = "__moliAudioParamValue";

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
    #[webapi(method = "cancelAndHoldAtTime", length = 1, callback = audio_param_empty_method)]
    cancel_and_hold_at_time: (),
    #[webapi(method = "cancelScheduledValues", length = 1, callback = audio_param_empty_method)]
    cancel_scheduled_values: (),
    #[webapi(method = "exponentialRampToValueAtTime", length = 2, callback = audio_param_empty_method)]
    exponential_ramp_to_value_at_time: (),
    #[webapi(method = "linearRampToValueAtTime", length = 2, callback = audio_param_empty_method)]
    linear_ramp_to_value_at_time: (),
    #[webapi(method = "setTargetAtTime", length = 3, callback = set_target_at_time_callback)]
    set_target_at_time: (),
    #[webapi(method = "setValueAtTime", length = 2, callback = audio_param_set_value_at_time_callback)]
    set_value_at_time: (),
    #[webapi(method = "setValueCurveAtTime", length = 3, callback = audio_param_empty_method)]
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

pub(super) fn detune_param<'s>(scope: &mut v8::PinScope<'s, '_>) -> v8::Local<'s, v8::Object> {
    let limit = (1200.0_f32 * f32::MAX.log2()) as f64;
    audio_param(scope, 0.0, -limit, limit)
}

pub(super) fn set_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    param: v8::Local<'s, v8::Object>,
    value: f64,
) {
    crate::util::set_private_value(scope, param, VALUE, v8::Number::new(scope, value).into());
}

fn read_metadata<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    slot: &'static str,
) {
    let Some(value) = web_audio_number_slot(scope, args.this(), slot) else {
        throw_type_error(scope, "Illegal invocation: expected an AudioParam.");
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

fn value_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if let Some(value) = crate::util::get_private_value(scope, args.this(), VALUE).and_then(|value| value.number_value(scope)) { rv.set(v8::Number::new(scope, value).into()); } else { throw_type_error(scope, "Illegal invocation: expected an AudioParam."); }
}

fn value_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::AudioParam::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if let Some(value) = args.get(0).number_value(scope) { set_value(scope, args.this(), value); }
}

fn automation_rate_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if web_api_interfaces::AudioParam::is_instance(scope, args.this()) { rv.set(crate::util::v8str(scope, "a-rate").into()); } else { throw_type_error(scope, "Illegal invocation"); }
}

fn automation_rate_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::AudioParam::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); }
}

fn audio_param_empty_method<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if web_api_interfaces::AudioParam::is_instance(scope, args.this()) { rv.set(args.this().into()); } else { throw_type_error(scope, "Illegal invocation"); }
}

fn set_target_at_time_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::AudioParam::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if let Some(value) = args.get(0).number_value(scope) { set_value(scope, args.this(), value); }
    rv.set(args.this().into());
}
