use super::super::*;
use crate::web_api_interfaces;
use crate::{util::get_private_value, webidl};
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

const MEDIA_CAPABILITIES_SECURE_CONTEXT_SLOT: &str = "__moliMediaCapabilitiesSecureContext";
const MEDIA_CAPABILITIES_WORKER_SLOT: &str = "__moliMediaCapabilitiesWorker";

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::MediaCapabilities)]
struct MediaCapabilitiesObjectDeclaration {
    #[webapi(slot = MEDIA_CAPABILITIES_SECURE_CONTEXT_SLOT)]
    secure_context: bool,

    #[webapi(slot = MEDIA_CAPABILITIES_WORKER_SLOT)]
    worker: bool,
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::MediaCapabilities, enumerable)]
struct MediaCapabilitiesPrototypeDeclaration {
    #[webapi(method, length = 1, callback = media_capabilities_decoding_info_callback, returns_promise)]
    decoding_info: (),

    #[webapi(method, length = 1, callback = media_capabilities_encoding_info_callback, returns_promise)]
    encoding_info: (),
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct MediaCapabilitiesDecodingInfoDeclaration<'scope> {
    #[webapi(data_property, enumerable)]
    power_efficient: bool,

    #[webapi(data_property, enumerable)]
    smooth: bool,

    #[webapi(data_property, enumerable)]
    supported: bool,

    #[webapi(data_property, enumerable)]
    key_system_access: v8::Local<'scope, v8::Value>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct MediaCapabilitiesEncodingInfoDeclaration {
    #[webapi(data_property, enumerable)]
    power_efficient: bool,

    #[webapi(data_property, enumerable)]
    smooth: bool,

    #[webapi(data_property, enumerable)]
    supported: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, webidl::WebIdlEnum)]
#[webidl(name = "MediaDecodingType", rename_all = "kebab-case")]
enum MediaDecodingType {
    File,
    MediaSource,
    Webrtc,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, webidl::WebIdlEnum)]
#[webidl(name = "MediaEncodingType")]
enum MediaEncodingType {
    Record,
    Webrtc,
}

#[derive(Clone, Copy, Debug, webidl::WebIdlEnum)]
#[webidl(name = "HdrMetadataType")]
enum HdrMetadataType {
    #[webidl(token = "smpteSt2086")]
    SmpteSt2086,
    #[webidl(token = "smpteSt2094-10")]
    SmpteSt2094_10,
    #[webidl(token = "smpteSt2094-40")]
    SmpteSt2094_40,
}

#[derive(Clone, Copy, Debug, webidl::WebIdlEnum)]
#[webidl(name = "ColorGamut")]
enum ColorGamut {
    Srgb,
    P3,
    Rec2020,
}

#[derive(Clone, Copy, Debug, webidl::WebIdlEnum)]
#[webidl(name = "TransferFunction")]
enum TransferFunction {
    Srgb,
    Pq,
    Hlg,
}

#[derive(Clone, Copy, Debug, webidl::WebIdlEnum)]
#[webidl(name = "MediaKeysRequirement", rename_all = "kebab-case")]
enum MediaKeysRequirement {
    Required,
    Optional,
    NotAllowed,
}

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "AudioConfiguration")]
#[expect(dead_code, reason = "字段只为按 WebIDL 顺序转换与校验，查询结果不回显配置")]
struct AudioConfiguration {
    #[webidl(required)]
    content_type: String,
    channels: Option<String>,
    bitrate: Option<u64>,
    samplerate: Option<u32>,
    spatial_rendering: Option<bool>,
}

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "VideoConfiguration")]
#[expect(dead_code, reason = "字段只为按 WebIDL 顺序转换与校验，查询结果不回显配置")]
struct VideoConfiguration {
    #[webidl(required)]
    content_type: String,
    #[webidl(required)]
    width: u32,
    #[webidl(required)]
    height: u32,
    #[webidl(required)]
    bitrate: u64,
    #[webidl(required, converter = "double")]
    framerate: f64,
    has_alpha_channel: Option<bool>,
    #[webidl(converter = "enum")]
    hdr_metadata_type: Option<HdrMetadataType>,
    #[webidl(converter = "enum")]
    color_gamut: Option<ColorGamut>,
    #[webidl(converter = "enum")]
    transfer_function: Option<TransferFunction>,
    scalability_mode: Option<String>,
    spatial_scalability: Option<bool>,
}

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "KeySystemTrackConfiguration")]
#[expect(dead_code, reason = "字段只为按 WebIDL 顺序转换与校验，查询结果不回显配置")]
struct KeySystemTrackConfiguration {
    #[webidl(default = "")]
    robustness: String,
    #[webidl(with = optional_nullable_dom_string_member)]
    encryption_scheme: Option<Option<String>>,
}

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "MediaCapabilitiesKeySystemConfiguration")]
#[expect(dead_code, reason = "字段只为按 WebIDL 顺序转换与校验，查询结果不回显配置")]
struct MediaCapabilitiesKeySystemConfiguration {
    #[webidl(required)]
    key_system: String,
    #[webidl(default = "")]
    init_data_type: String,
    #[webidl(converter = "enum", default = MediaKeysRequirement::Optional)]
    distinctive_identifier: MediaKeysRequirement,
    #[webidl(converter = "enum", default = MediaKeysRequirement::Optional)]
    persistent_state: MediaKeysRequirement,
    #[webidl(sequence)]
    session_types: Option<Vec<String>>,
    #[webidl(dictionary)]
    audio: Option<KeySystemTrackConfiguration>,
    #[webidl(dictionary)]
    video: Option<KeySystemTrackConfiguration>,
}

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "MediaDecodingConfiguration")]
struct MediaDecodingConfiguration {
    #[webidl(with = track_configuration)]
    audio: Option<AudioConfiguration>,
    #[webidl(name = "keySystemConfiguration", dictionary)]
    key_system_configuration: Option<MediaCapabilitiesKeySystemConfiguration>,
    #[webidl(name = "type", required, converter = "enum")]
    decoding_type: MediaDecodingType,
    #[webidl(with = track_configuration)]
    video: Option<VideoConfiguration>,
}

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "MediaEncodingConfiguration")]
struct MediaEncodingConfiguration {
    #[webidl(with = track_configuration)]
    audio: Option<AudioConfiguration>,
    #[webidl(name = "type", required, converter = "enum")]
    encoding_type: MediaEncodingType,
    #[webidl(with = track_configuration)]
    video: Option<VideoConfiguration>,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "MediaCapabilities.decodingInfo")]
struct DecodingInfoArgs {
    #[webidl(required, dictionary)]
    configuration: MediaDecodingConfiguration,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "MediaCapabilities.encodingInfo")]
struct EncodingInfoArgs {
    #[webidl(required, dictionary)]
    configuration: MediaEncodingConfiguration,
}

pub(super) fn install_media_capabilities_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    if interface_name == "MediaCapabilities" {
        MediaCapabilitiesPrototypeDeclaration::initialize_prototype_template(
            scope,
            template.prototype_template(scope),
        );
    }
}

pub(super) fn build_media_capabilities_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    secure_context: bool,
    worker: bool,
) -> Result<v8::Local<'s, v8::Object>> {
    MediaCapabilitiesObjectDeclaration::new(secure_context, worker)
        .bind(scope)
        .map_err(|error| anyhow!("failed to bind MediaCapabilities object: {error}"))
}

fn media_capabilities_decoding_info_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let receiver = args.this();
    if !media_capabilities_receiver_branded(scope, receiver) {
        let reason = type_error_value(scope, "Illegal invocation");
        set_rejected_promise(scope, &mut rv, reason);
        return;
    }
    let parsed = match try_parse_promise_args::<DecodingInfoArgs>(scope, &args, "decodingInfo") {
        Ok(parsed) => parsed,
        Err(reason) => {
            set_rejected_promise(scope, &mut rv, reason);
            return;
        }
    };
    let configuration = parsed.configuration;
    if let Err(message) = validate_decoding_configuration(&configuration) {
        let reason = type_error_value(scope, &format!("Failed to execute 'decodingInfo' on 'MediaCapabilities': {message}"));
        set_rejected_promise(scope, &mut rv, reason);
        return;
    }

    if configuration.key_system_configuration.is_some() {
        let (name, message) = if media_capabilities_is_worker(scope, receiver) {
            (
                "InvalidStateError",
                "Encrypted media capabilities are unavailable in workers",
            )
        } else if !media_capabilities_is_secure_context(scope, receiver) {
            (
                "SecurityError",
                "Encrypted media capabilities require a secure context",
            )
        } else {
            let Ok(info) = MediaCapabilitiesDecodingInfoDeclaration::new(
                false,
                false,
                false,
                v8::null(scope).into(),
            )
            .bind(scope) else {
                rv.set_undefined();
                return;
            };
            set_resolved_promise(scope, &mut rv, info.into());
            return;
        };
        let reason = crate::context_bootstrap::new_dom_exception_value(scope, message, name);
        set_rejected_promise(scope, &mut rv, reason);
        return;
    }

    let info = configuration_info(scope, configuration.audio.as_ref(), configuration.video.as_ref(), |media_type| match configuration.decoding_type {
        MediaDecodingType::Webrtc => webrtc_support(media_type),
        kind => moli_web_mime::media_decoding_support(media_type, kind == MediaDecodingType::MediaSource),
    });
    let Ok(info) = MediaCapabilitiesDecodingInfoDeclaration::new(
        info.2,
        info.1,
        info.0,
        v8::null(scope).into(),
    )
    .bind(scope) else {
        rv.set_undefined();
        return;
    };
    set_resolved_promise(scope, &mut rv, info.into());
}

fn media_capabilities_encoding_info_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !media_capabilities_receiver_branded(scope, args.this()) {
        let reason = type_error_value(scope, "Illegal invocation");
        set_rejected_promise(scope, &mut rv, reason);
        return;
    }
    let parsed = match try_parse_promise_args::<EncodingInfoArgs>(scope, &args, "encodingInfo") {
        Ok(parsed) => parsed,
        Err(reason) => {
            set_rejected_promise(scope, &mut rv, reason);
            return;
        }
    };
    let configuration = parsed.configuration;
    if let Err(message) = validate_encoding_configuration(&configuration) {
        let reason = type_error_value(scope, &format!("Failed to execute 'encodingInfo' on 'MediaCapabilities': {message}"));
        set_rejected_promise(scope, &mut rv, reason);
        return;
    }
    let info = configuration_info(scope, configuration.audio.as_ref(), configuration.video.as_ref(), webrtc_support);
    let Ok(info) = MediaCapabilitiesEncodingInfoDeclaration::new(
        info.2,
        info.1,
        info.0,
    )
    .bind(scope) else {
        rv.set_undefined();
        return;
    };
    set_resolved_promise(scope, &mut rv, info.into());
}

fn try_parse_promise_args<'s, T>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    method: &str,
) -> std::result::Result<T, v8::Local<'s, v8::Value>>
where
    T: webidl::WebIdlArguments<'s>,
{
    let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
    let mut scope = try_catch.init();
    match webidl::try_parse_args::<T>(&mut scope, args) {
        Ok(parsed) => Ok(parsed),
        Err(error) if error.is_pending_exception() => Err(scope
            .exception()
            .unwrap_or_else(|| v8::undefined(&scope).into())),
        Err(error) => {
            // 被拒绝的 Promise 不经过异常传播回调，前缀要在这里补上。
            let message = error.to_string();
            let prefix = format!("Failed to execute '{method}' on 'MediaCapabilities': ");
            let message = if message.starts_with(&prefix) { message } else { prefix + &message };
            Err(type_error_value(&mut scope, &message))
        },
    }
}

fn type_error_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    message: &str,
) -> v8::Local<'s, v8::Value> {
    let message = v8_string(scope, message).unwrap_or_else(|| v8::String::empty(scope));
    moli_v8_util::type_error(scope, message)
}

fn set_rejected_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    reason: v8::Local<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        rv.set_undefined();
        return;
    };
    let promise = resolver.get_promise(scope);
    let _ = resolver.reject(scope, reason);
    rv.set(promise.into());
}

fn set_resolved_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    value: v8::Local<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        rv.set_undefined();
        return;
    };
    let promise = resolver.get_promise(scope);
    let _ = resolver.resolve(scope, value);
    rv.set(promise.into());
}

fn media_capabilities_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::MediaCapabilities::is_instance(scope, receiver)
}

fn media_capabilities_is_secure_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    get_private_value(scope, receiver, MEDIA_CAPABILITIES_SECURE_CONTEXT_SLOT)
        .is_some_and(|value| value.boolean_value(scope))
}

fn media_capabilities_is_worker<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    get_private_value(scope, receiver, MEDIA_CAPABILITIES_WORKER_SLOT)
        .is_some_and(|value| value.boolean_value(scope))
}

fn optional_nullable_dom_string_member<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &'static str,
) -> std::result::Result<Option<Option<String>>, webidl::WebIdlError> {
    let context = webidl::Context::member("KeySystemTrackConfiguration", name);
    let Some(value) = webidl::property_result(scope, object, name, context)? else {
        return Ok(None);
    };
    if value.is_undefined() {
        return Ok(None);
    }
    if value.is_null() {
        return Ok(Some(None));
    }
    webidl::convert::<webidl::DomString>(scope, value, context).map(|value| Some(Some(value.0)))
}

/// 读取 `MediaConfiguration` 的 `audio`/`video` 成员；undefined 视为缺省，其余非对象值（含 null）报类型错误。
fn track_configuration<'s, T: webidl::WebIdlDictionary<'s>>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &'static str,
) -> std::result::Result<Option<T>, webidl::WebIdlError> {
    let context = webidl::Context::member("MediaConfiguration", name);
    let Some(value) = webidl::property_result(scope, object, name, context)?.filter(|value| !value.is_undefined()) else { return Ok(None) };
    let Ok(value) = v8::Local::<v8::Object>::try_from(value) else { return Err(webidl::WebIdlError::new(context, webidl::WebIdlErrorKind::NotDictionary(T::NAME))) };
    T::parse_dictionary(scope, value).map(Some).map_err(|error| error.within(context))
}

fn validate_decoding_configuration(
    configuration: &MediaDecodingConfiguration,
) -> std::result::Result<(), &'static str> {
    validate_media_configuration(
        configuration.audio.as_ref(),
        configuration.video.as_ref(),
        configuration.decoding_type == MediaDecodingType::Webrtc,
        true,
    )?;
    if let Some(key_system) = configuration.key_system_configuration.as_ref() {
        if configuration.decoding_type == MediaDecodingType::Webrtc {
            return Err("The keySystemConfiguration object cannot be set for webrtc MediaDecodingType.");
        }
        if key_system.audio.is_some() && configuration.audio.is_none() {
            return Err("The keySystemConfiguration object contains an audio property but the root configuration has no audio configuration.");
        }
        if key_system.video.is_some() && configuration.video.is_none() {
            return Err("The keySystemConfiguration object contains a video property but the root configuration has no video configuration.");
        }
        if key_system.session_types.as_ref().is_some_and(|types| {
            types
                .iter()
                .any(|value| !matches!(value.as_str(), "temporary" | "persistent-license"))
        }) {
            return Err("keySystemConfiguration contains an invalid session type");
        }
    }
    Ok(())
}

fn validate_encoding_configuration(
    configuration: &MediaEncodingConfiguration,
) -> std::result::Result<(), &'static str> {
    // Chrome 默认只开放 webrtc 编码查询，record 在字典转换成功后按无效枚举值拒绝。
    if configuration.encoding_type == MediaEncodingType::Record {
        return Err("The provided value 'record' is not a valid enum value of type MediaEncodingType.");
    }
    validate_media_configuration(
        configuration.audio.as_ref(),
        configuration.video.as_ref(),
        true,
        false,
    )
}

/// WebRTC 软件编解码的（支持、流畅、省电）；类型形如 `audio/opus`、`video/H264;profile-level-id=42e01f`，不区分大小写。
fn webrtc_support(media_type: &str) -> (bool, bool, bool) {
    let essence = media_type.split(';').next().unwrap_or_default().trim().to_ascii_lowercase();
    let audio = matches!(essence.as_str(), "audio/opus" | "audio/pcmu" | "audio/pcma" | "audio/g722");
    let supported = audio || matches!(essence.as_str(), "video/vp8" | "video/vp9" | "video/h264" | "video/av1");
    (supported, supported, audio)
}

fn validate_media_configuration(
    audio: Option<&AudioConfiguration>,
    video: Option<&VideoConfiguration>,
    is_webrtc: bool,
    is_decoding: bool,
) -> std::result::Result<(), &'static str> {
    if audio.is_none() && video.is_none() {
        return Err("The configuration dictionary has neither |video| nor |audio| specified and needs at least one of them.");
    }
    if let Some(audio) = audio
        && !valid_media_content_type(&audio.content_type, "audio/", is_webrtc)
    {
        return Err("The audio configuration dictionary is not valid.");
    }
    if let Some(video) = video {
        if !video.framerate.is_finite() || video.framerate <= 0.0 {
            return Err("The video configuration dictionary is not valid.");
        }
        if !valid_media_content_type(&video.content_type, "video/", is_webrtc) {
            return Err("The video configuration dictionary is not valid.");
        }
        if (!is_webrtc || is_decoding) && video.scalability_mode.is_some() {
            return Err("scalabilityMode is only valid for WebRTC encoding");
        }
        if (!is_webrtc || !is_decoding) && video.spatial_scalability.is_some() {
            return Err("The video configuration dictionary is not valid.");
        }
    }
    Ok(())
}

fn valid_media_content_type(content_type: &str, prefix: &str, is_webrtc: bool) -> bool {
    if content_type.trim_end().ends_with(';') {
        return false;
    }
    let Some(parsed) = moli_web_mime::parse_mime(content_type) else {
        return false;
    };
    let Some(essence) = moli_web_mime::mime_essence(content_type) else {
        return false;
    };
    // Chrome 按原文前缀判断，大写类型视为无效；视频也接受 application/ 形式。
    if !content_type.starts_with(prefix) && !essence.starts_with("application/") {
        return false;
    }
    if is_webrtc {
        return true;
    }
    // 只允许一个 codecs 参数；编码是否认识由能力判断回答，不在这里报错。
    let mut parameters = parsed.params();
    parameters.next().is_none_or(|(name, _)| name.as_str().eq_ignore_ascii_case("codecs")) && parameters.next().is_none()
}

/// 汇总音视频的（支持、流畅、省电）；配置 `media.types[类型].decoding` 优先，缺少的字段沿用默认判断。
fn configuration_info(scope: &mut v8::PinScope<'_, '_>, audio: Option<&AudioConfiguration>, video: Option<&VideoConfiguration>, default: impl Fn(&str) -> (bool, bool, bool)) -> (bool, bool, bool) {
    let types = audio.map(|audio| audio.content_type.as_str()).into_iter().chain(video.map(|video| video.content_type.as_str()));
    types.fold((true, true, true), |total, media_type| {
        let base = default(media_type);
        let configured = crate::fingerprint_profile::media_type_value(scope, media_type, "decoding");
        let read = |key: &str, fallback: bool| configured.as_ref().and_then(|value| value.get(key)).and_then(|value| value.as_bool()).unwrap_or(fallback);
        (total.0 && read("supported", base.0), total.1 && read("smooth", base.1), total.2 && read("powerEfficient", base.2))
    })
}
