//! `navigator.requestMediaKeySystemAccess()` 的配置协商；只回答能力，不解密。

use super::*;

const CONFIGURATION: &str = "MediaKeySystemAccess::configuration";

/// `MediaKeySystemMediaCapability` 中参与协商的成员。
struct Capability { content_type: String, encryption_scheme: Option<String>, robustness: String }

/// 已转换的 `MediaKeySystemConfiguration`；列表缺省为 `None`。
#[derive(Default)]
struct Configuration { audio: Vec<Capability>, distinctive_identifier: String, init_data_types: Vec<String>, label: String, persistent_state: String, session_types: Option<Vec<String>>, video: Vec<Capability> }

/// 协商首个受支持的配置并返回 `MediaKeySystemAccess`；参数无效或都不支持时抛错并返回 `None`。
pub(super) fn request_access<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<v8::Local<'s, v8::Value>> {
    if !require_arguments(scope, args, 2) { return None; }
    let key_system = args.get(0).to_string(scope)?.to_rust_string_lossy(scope);
    let mut candidates = Vec::new();
    for value in iterable_values(scope, args.get(1), "The provided value cannot be converted to a sequence.")? { candidates.push(read_configuration(scope, value)?); }
    if key_system.is_empty() { throw_type_error(scope, "The keySystem parameter is empty."); return None; }
    if candidates.is_empty() { throw_type_error(scope, "The supportedConfigurations parameter is empty."); return None; }
    let widevine = key_system == "com.widevine.alpha";
    let selected = if widevine || key_system == "org.w3.clearkey" { candidates.iter().find_map(|candidate| negotiate(candidate, widevine)) } else { None };
    let Some(selected) = selected else {
        let error = crate::context_bootstrap::new_dom_exception_value(scope, "Unsupported keySystem or supportedConfigurations.", "NotSupportedError");
        scope.throw_exception(error);
        return None;
    };
    let access = new_interface_object(scope, "MediaKeySystemAccess")?;
    let (key_system, configuration) = (text_value(scope, &key_system), text_value(scope, &selected.to_string()));
    set_bulk_value(scope, access, "MediaKeySystemAccess::keySystem", key_system);
    set_bulk_value(scope, access, CONFIGURATION, configuration);
    Some(access.into())
}

/// `getConfiguration()`：每次返回新的配置副本。
pub(super) fn configuration<'s>(scope: &mut v8::PinScope<'s, '_>, access: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Value>> {
    let text = bulk_value(scope, access, CONFIGURATION)?.to_string(scope)?;
    v8::json::parse(scope, text)
}

/// 按 EME 规则过滤一个候选配置；不支持时返回 `None`，否则返回对页面公开的结果。
fn negotiate(candidate: &Configuration, widevine: bool) -> Option<serde_json::Value> {
    let init_data_types = candidate.init_data_types.iter().filter(|kind| matches!(kind.as_str(), "cenc" | "webm") || (kind.as_str() == "keyids" && !widevine)).collect::<Vec<_>>();
    if init_data_types.is_empty() && !candidate.init_data_types.is_empty() { return None; }
    if candidate.distinctive_identifier == "required" || (candidate.persistent_state == "required" && !widevine) { return None; }
    let session_types = candidate.session_types.clone().unwrap_or_else(|| vec!["temporary".to_owned()]);
    if session_types.iter().any(|kind| kind != "temporary") || (candidate.audio.is_empty() && candidate.video.is_empty()) { return None; }
    let filter = |capabilities: &[Capability], prefix: &str| {
        let supported = capabilities.iter().filter(|capability| supports(capability, prefix, widevine)).map(|capability| serde_json::json!({ "contentType": capability.content_type, "encryptionScheme": capability.encryption_scheme, "robustness": capability.robustness })).collect::<Vec<_>>();
        (capabilities.is_empty() || !supported.is_empty()).then_some(supported)
    };
    Some(serde_json::json!({
        "audioCapabilities": filter(&candidate.audio, "audio/")?,
        "distinctiveIdentifier": "not-allowed",
        "initDataTypes": init_data_types,
        "label": candidate.label,
        "persistentState": if candidate.persistent_state == "required" { "required" } else { "not-allowed" },
        "sessionTypes": session_types,
        "videoCapabilities": filter(&candidate.video, "video/")?,
    }))
}

/// 单项能力是否受支持；软件级 Widevine 不提供 `HW_*` 强度，Clear Key 只接受空强度。
fn supports(capability: &Capability, prefix: &str, widevine: bool) -> bool {
    let robustness = capability.robustness.is_empty() || (widevine && matches!(capability.robustness.as_str(), "SW_SECURE_CRYPTO" | "SW_SECURE_DECODE"));
    robustness && capability.encryption_scheme.as_deref().is_none_or(|scheme| matches!(scheme, "cenc" | "cbcs" | "cbcs-1-9")) && capability.content_type.starts_with(prefix) && moli_web_mime::is_encrypted_media_type_supported(&capability.content_type)
}

/// 按 WebIDL 字典顺序转换一个候选配置。
fn read_configuration<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<Configuration> {
    const NAME: &str = "MediaKeySystemConfiguration";
    let mut result = Configuration::default();
    let Some(object) = dictionary_object(scope, value, NAME)? else { return Some(result) };
    result.audio = read_capabilities(scope, object, "audioCapabilities")?;
    result.distinctive_identifier = read_requirement(scope, object, "distinctiveIdentifier")?;
    if let Some(value) = member(scope, object, "initDataTypes")? { result.init_data_types = string_sequence(scope, value, NAME, "initDataTypes")?; }
    if let Some(value) = member(scope, object, "label")? { result.label = value.to_string(scope)?.to_rust_string_lossy(scope); }
    result.persistent_state = read_requirement(scope, object, "persistentState")?;
    if let Some(value) = member(scope, object, "sessionTypes")? { result.session_types = Some(string_sequence(scope, value, NAME, "sessionTypes")?); }
    result.video = read_capabilities(scope, object, "videoCapabilities")?;
    Some(result)
}

/// 读取 `MediaKeysRequirement` 枚举成员，缺省为 `optional`。
fn read_requirement<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, name: &'static str) -> Option<String> {
    let value = read_member(scope, object, "MediaKeySystemConfiguration", name, Kind::Enum("MediaKeysRequirement", &["required", "optional", "not-allowed"]))?;
    Some(match value { Some(value) => value.to_string(scope)?.to_rust_string_lossy(scope), None => "optional".to_owned() })
}

/// 读取音频或视频能力列表。
fn read_capabilities<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, name: &'static str) -> Option<Vec<Capability>> {
    let Some(value) = member(scope, object, name)? else { return Some(Vec::new()) };
    let mut capabilities = Vec::new();
    for value in iterable_values(scope, value, &format!("Failed to read the '{name}' property from 'MediaKeySystemConfiguration': The provided value cannot be converted to a sequence."))? {
        let mut capability = Capability { content_type: String::new(), encryption_scheme: None, robustness: String::new() };
        if let Some(object) = dictionary_object(scope, value, "MediaKeySystemMediaCapability")? {
            if let Some(value) = member(scope, object, "contentType")? { capability.content_type = value.to_string(scope)?.to_rust_string_lossy(scope); }
            if let Some(value) = member(scope, object, "encryptionScheme")? && !value.is_null() { capability.encryption_scheme = Some(value.to_string(scope)?.to_rust_string_lossy(scope)); }
            if let Some(value) = member(scope, object, "robustness")? { capability.robustness = value.to_string(scope)?.to_rust_string_lossy(scope); }
        }
        capabilities.push(capability);
    }
    Some(capabilities)
}
