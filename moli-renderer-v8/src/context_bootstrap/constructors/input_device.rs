use crate::{util::{get_private_value, set_private_value, throw_type_error}, webidl};

const TOUCH_SLOT: &str = "__moliInputDeviceFiresTouch";

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "InputDeviceCapabilitiesInit")]
struct DeviceInit {
    #[webidl(name = "firesTouchEvents", default = false)]
    touch: bool,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "InputDeviceCapabilities")]
struct DeviceArgs {
    #[webidl(dictionary)]
    init: DeviceInit,
}

/// 构造原生输入能力实例；参数为可选firesTouchEvents字典，返回当前new目标；非法调用或字典转换错误抛出，状态仅保存在私有槽，支持正常子类构造。
pub(in crate::context_bootstrap) fn input_device_capabilities_constructor<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if !args.is_construct_call() { throw_type_error(scope, "InputDeviceCapabilities constructor must be called with new"); return; }
    let Some(parsed) = webidl::parse_args::<DeviceArgs>(scope, &args) else { return; };
    let value = v8::Boolean::new(scope, parsed.init.touch);
    set_private_value(scope, args.this(), TOUCH_SLOT, value.into());
    rv.set(args.this().into());
}

/// 读取实例输入能力；参数为标准getter调用，返回保存的布尔值；无私有品牌的receiver抛TypeError，不能从公开原型继承伪造状态。
pub(in crate::context_bootstrap) fn input_device_fires_touch_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    if let Some(value) = get_private_value(scope, args.this(), TOUCH_SLOT) { rv.set(value); } else { throw_type_error(scope, "Illegal invocation"); }
}
