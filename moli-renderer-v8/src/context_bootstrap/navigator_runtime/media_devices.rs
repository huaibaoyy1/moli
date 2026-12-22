use super::super::window_runtime::navigator_media_devices_get_user_media_callback;
use super::super::*;
use crate::util::{get_private_value, set_private_value, throw_type_error};
use crate::web_api_interfaces;
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

mod info;

const MEDIA_DEVICES_LISTENERS_SLOT: &str = "__moliMediaDevicesListeners";
const MEDIA_DEVICES_ONDEVICECHANGE_SLOT: &str = "__moliMediaDevicesOndevicechange";

#[derive(Default, WebApiObject)]
#[webapi(interface = web_api_interfaces::MediaDevices)]
struct MediaDevicesObjectDeclaration {
    #[webapi(slot = SIMPLE_EVENT_TARGET_SLOT, value = MEDIA_DEVICES_LISTENERS_SLOT)]
    event_target_slot: (),

    #[webapi(slot = SIMPLE_EVENT_TARGET_ORDERED_HANDLERS_SLOT, init = true)]
    ordered_handlers: (),

    #[webapi(slot = MEDIA_DEVICES_ONDEVICECHANGE_SLOT, init = "null")]
    ondevicechange: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaDevices, enumerable)]
struct MediaDevicesPrototypeDeclaration {
    #[webapi(accessor_property, getter = ondevicechange_getter, setter = ondevicechange_setter)]
    ondevicechange: (),

    #[webapi(method, length = 0, callback = enumerate_devices_callback, returns_promise)]
    enumerate_devices: (),

    #[webapi(method, length = 0, callback = get_supported_constraints_callback)]
    get_supported_constraints: (),

    #[webapi(method, length = 0, callback = navigator_media_devices_get_user_media_callback, returns_promise)]
    get_user_media: (),

    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "MediaDevices::getDisplayMedia"), returns_promise)]
    get_display_media: (),

    #[webapi(method, length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = v8str(scope, "MediaDevices::setCaptureHandleConfig"))]
    set_capture_handle_config: (),
}

pub(super) fn build_media_devices_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Object>> {
    MediaDevicesObjectDeclaration::default().bind(scope).ok()
}

pub(super) fn install_media_devices_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    if name == "MediaDevices" {
        MediaDevicesPrototypeDeclaration::initialize_prototype_template(
            scope,
            template.prototype_template(scope),
        );
    } else {
        info::install(scope, template, name);
    }
}

/// Chrome 154 桌面版支持的约束名，按浏览器返回顺序排列。
const SUPPORTED_CONSTRAINTS: &[&str] = &["aspectRatio", "autoGainControl", "brightness", "channelCount", "colorTemperature", "contrast", "deviceId", "displaySurface", "echoCancellation", "exposureCompensation", "exposureMode", "exposureTime", "facingMode", "focusDistance", "focusMode", "frameRate", "groupId", "height", "iso", "latency", "noiseSuppression", "pan", "pointsOfInterest", "resizeMode", "restrictOwnAudio", "sampleRate", "sampleSize", "saturation", "sharpness", "suppressLocalAudioPlayback", "tilt", "torch", "voiceIsolation", "whiteBalanceMode", "width", "zoom"];

/// 返回新的约束对象；配置 `mediaDevices.supportedConstraints` 为字符串数组时整体替换默认表，非法 receiver 抛 TypeError。
fn get_supported_constraints_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !receiver_is_media_devices(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let configured = crate::fingerprint_profile::for_object(scope, args.this()).and_then(|profile| {
        Some(profile.section("mediaDevices")?.get("supportedConstraints")?.as_array()?.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect::<Vec<_>>())
    });
    let names = configured.unwrap_or_else(|| SUPPORTED_CONSTRAINTS.iter().map(|name| (*name).to_owned()).collect());
    let result = v8::Object::new(scope);
    let enabled = v8::Boolean::new(scope, true).into();
    for name in names {
        if let Some(key) = v8_string(scope, &name) { let _ = result.create_data_property(scope, key.into(), enabled); }
    }
    rv.set(result.into());
}

fn receiver_is_media_devices<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::MediaDevices::is_instance(scope, receiver)
}

fn enumerate_devices_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    rv.set(resolver.get_promise(scope).into());
    if !receiver_is_media_devices(scope, args.this()) {
        let message = v8str(scope, "Illegal invocation");
        let error = moli_v8_util::type_error(scope, message);
        let _ = resolver.reject(scope, error);
        return;
    }

    // Enumeration waits while its associated document is not fully active.
    // In particular, retaining a MediaDevices object must not make a discarded
    // iframe's enumeration resolve against the caller's active document.
    let Some(context) = args.this().get_creation_context(scope) else {
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    // SAFETY: all Window realms use the host owned by this isolate's bridge.
    let host = unsafe { &*host_ptr };
    let Some(identity) = host.window_execution_context_identity_for_v8_context(scope, context)
    else {
        return;
    };
    if !host.window_execution_context_identity_is_current(identity) {
        return;
    }

    // 没有真实音视频设备，未配置时与无设备的 Chrome 一样返回空数组。
    let devices = info::configured_devices(scope, args.this());
    let _ = resolver.resolve(scope, devices.into());
}

fn ondevicechange_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !receiver_is_media_devices(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let value = get_private_value(scope, args.this(), MEDIA_DEVICES_ONDEVICECHANGE_SLOT)
        .unwrap_or_else(|| v8::null(scope).into());
    rv.set(value);
}

fn ondevicechange_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !receiver_is_media_devices(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let value = args.get(0);
    let stored = if value.is_object() {
        value
    } else {
        v8::null(scope).into()
    };
    set_private_value(
        scope,
        args.this(),
        MEDIA_DEVICES_ONDEVICECHANGE_SLOT,
        stored,
    );
    simple_object_event_set_ordered_handler(
        scope,
        args.this(),
        MEDIA_DEVICES_LISTENERS_SLOT,
        "devicechange",
        MEDIA_DEVICES_ONDEVICECHANGE_SLOT,
        stored.is_object(),
    );
}
