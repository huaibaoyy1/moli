//! 设备信息接口。没有真实音视频后端，列表只来自配置 `mediaDevices.devices`；
//! 列出设备不等于能打开它，也不代表已授权。

use super::*;
use moli_webapi_declare::ObjectLiteralDeclaration;

const DEVICE_ID: &str = "__moliMediaDeviceId";
const KIND: &str = "__moliMediaDeviceKind";
const LABEL: &str = "__moliMediaDeviceLabel";
const GROUP_ID: &str = "__moliMediaDeviceGroupId";

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaDeviceInfo, enumerable, receiver)]
struct DeviceInfoAttributes {
    #[webapi(accessor_property, getter = info_getter, data = v8str(scope, DEVICE_ID))]
    device_id: (),
    #[webapi(accessor_property, getter = info_getter, data = v8str(scope, KIND))]
    kind: (),
    #[webapi(accessor_property, getter = info_getter, data = v8str(scope, LABEL))]
    label: (),
    #[webapi(accessor_property, getter = info_getter, data = v8str(scope, GROUP_ID))]
    group_id: (),
    #[webapi(method = "toJSON", length = 0, callback = to_json)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::InputDeviceInfo, enumerable, receiver)]
struct InputDeviceInfoMethods {
    #[webapi(method, length = 0, callback = get_capabilities)]
    get_capabilities: (),
}

pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "MediaDeviceInfo" => DeviceInfoAttributes::initialize_prototype_template(scope, prototype),
        "InputDeviceInfo" => {
            InputDeviceInfoMethods::initialize_prototype_template(scope, prototype)
        }
        _ => {}
    }
}

/// 按配置 `mediaDevices.devices` 生成设备列表；每次调用都是新对象，与 Chrome 一致。
///
/// `receiver` 是所属的 `MediaDevices`。`kind` 不是三种规范值之一的项被忽略，缺少的字符串按空串处理。
pub(super) fn configured_devices<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>) -> v8::Local<'s, v8::Array> {
    let entries = crate::fingerprint_profile::for_object(scope, receiver)
        .and_then(|profile| profile.section("mediaDevices")?.get("devices")?.as_array().cloned())
        .unwrap_or_default();
    let devices = v8::Array::new(scope, 0);
    for entry in &entries {
        let text = |key: &str| entry.get(key).and_then(serde_json::Value::as_str).unwrap_or_default();
        let descriptor = match text("kind") {
            "audioinput" | "videoinput" => web_api_interfaces::InputDeviceInfo::DESCRIPTOR,
            "audiooutput" => web_api_interfaces::MediaDeviceInfo::DESCRIPTOR,
            _ => continue,
        };
        let Ok(prototype) = crate::context_bootstrap::ensure_intrinsic_interface_prototype(scope, descriptor.name()) else { continue };
        let device = v8::Object::new(scope);
        if device.set_prototype(scope, prototype.into()) != Some(true) || descriptor.initialize(scope, device).is_err() { continue; }
        for (slot, key) in [(DEVICE_ID, "deviceId"), (KIND, "kind"), (LABEL, "label"), (GROUP_ID, "groupId")] {
            if let Some(value) = v8_string(scope, text(key)) { set_private_value(scope, device, slot, value.into()); }
        }
        let index = devices.length();
        let _ = devices.set_own_index(scope, index, device.into());
    }
    devices
}

fn info_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let slot = args.data().to_rust_string_lossy(scope);
    if let Some(value) = get_private_value(scope, args.this(), &slot) {
        rv.set(value);
    }
}

fn to_json<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let object = ObjectLiteralDeclaration::bind(scope);
    for (name, slot) in [
        ("deviceId", DEVICE_ID),
        ("kind", KIND),
        ("label", LABEL),
        ("groupId", GROUP_ID),
    ] {
        let value = get_private_value(scope, args.this(), slot)
            .unwrap_or_else(|| v8::undefined(scope).into());
        object.set_string_property(scope, name, value);
    }
    rv.set(object.into_value());
}

fn get_capabilities<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    // There is no capture backend or device permission grant yet. An empty
    // capabilities dictionary also represents privacy-filtered input devices.
    rv.set(ObjectLiteralDeclaration::bind(scope).into_value());
}
