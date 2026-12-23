//! 四个 WebCodecs 编解码类的静态方法 `isConfigSupported()`。
//!
//! 只回答“是否支持”，不提供实际编解码；默认结果与 Chrome 154 一致。

use crate::{util::v8_string, webidl};
use moli_webapi_declare::v8;

/// 声明取值固定的字符串枚举；转换后保留原文。
macro_rules! token_enum {
    ($type:ident, $parse:ident, $name:literal, [$($token:literal),+]) => {
        #[derive(Clone, Copy, webidl::WebIdlEnum)]
        #[webidl(name = $name, parse_with = $parse)]
        struct $type(&'static str);

        /// 解析枚举原文；区分大小写，未知值返回 `None`。
        fn $parse(value: &str) -> Option<$type> {
            [$($token),+].into_iter().find(|token| *token == value).map($type)
        }
    };
}

token_enum!(HardwarePreference, parse_hardware_preference, "HardwarePreference", ["no-preference", "prefer-hardware", "prefer-software"]);
token_enum!(AlphaOption, parse_alpha_option, "AlphaOption", ["keep", "discard"]);
token_enum!(LatencyMode, parse_latency_mode, "LatencyMode", ["quality", "realtime"]);
token_enum!(VideoBitrateMode, parse_video_bitrate_mode, "VideoEncoderBitrateMode", ["constant", "variable", "quantizer"]);
token_enum!(AudioBitrateMode, parse_audio_bitrate_mode, "BitrateMode", ["constant", "variable"]);

/// `VideoDecoderConfig`；字段按属性名排序，与浏览器读取顺序一致。
#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "VideoDecoderConfig")]
struct VideoDecoderConfig<'s> {
    #[webidl(required)]
    codec: String,
    #[webidl(converter = "enforce_range_unsigned_long")]
    coded_height: Option<u32>,
    #[webidl(converter = "enforce_range_unsigned_long")]
    coded_width: Option<u32>,
    #[webidl(converter = "raw")]
    color_space: Option<v8::Local<'s, v8::Value>>,
    #[webidl(converter = "raw")]
    description: Option<v8::Local<'s, v8::Value>>,
    #[webidl(converter = "enforce_range_unsigned_long")]
    display_aspect_height: Option<u32>,
    #[webidl(converter = "enforce_range_unsigned_long")]
    display_aspect_width: Option<u32>,
    flip: Option<bool>,
    #[webidl(converter = "enum")]
    hardware_acceleration: Option<HardwarePreference>,
    optimize_for_latency: Option<bool>,
    rotation: Option<f64>,
}

/// `VideoEncoderConfig`；字段按属性名排序。
#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "VideoEncoderConfig")]
struct VideoEncoderConfig<'s> {
    #[webidl(converter = "enum")]
    alpha: Option<AlphaOption>,
    #[webidl(converter = "raw")]
    avc: Option<v8::Local<'s, v8::Value>>,
    #[webidl(converter = "enforce_range_unsigned_long_long")]
    bitrate: Option<u64>,
    #[webidl(converter = "enum")]
    bitrate_mode: Option<VideoBitrateMode>,
    #[webidl(required)]
    codec: String,
    content_hint: Option<String>,
    #[webidl(converter = "enforce_range_unsigned_long")]
    display_height: Option<u32>,
    #[webidl(converter = "enforce_range_unsigned_long")]
    display_width: Option<u32>,
    framerate: Option<f64>,
    #[webidl(converter = "enum")]
    hardware_acceleration: Option<HardwarePreference>,
    #[webidl(required, converter = "enforce_range_unsigned_long")]
    height: u32,
    #[webidl(converter = "enum")]
    latency_mode: Option<LatencyMode>,
    scalability_mode: Option<String>,
    #[webidl(required, converter = "enforce_range_unsigned_long")]
    width: u32,
}

/// `AudioDecoderConfig`；字段按属性名排序。
#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "AudioDecoderConfig")]
struct AudioDecoderConfig<'s> {
    #[webidl(required)]
    codec: String,
    #[webidl(converter = "raw")]
    description: Option<v8::Local<'s, v8::Value>>,
    #[webidl(required, converter = "enforce_range_unsigned_long")]
    number_of_channels: u32,
    #[webidl(required, converter = "enforce_range_unsigned_long")]
    sample_rate: u32,
}

/// `AudioEncoderConfig`；字段按属性名排序。
#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "AudioEncoderConfig")]
struct AudioEncoderConfig<'s> {
    #[webidl(converter = "enforce_range_unsigned_long_long")]
    bitrate: Option<u64>,
    #[webidl(converter = "enum")]
    bitrate_mode: Option<AudioBitrateMode>,
    #[webidl(required)]
    codec: String,
    #[webidl(required, converter = "enforce_range_unsigned_long")]
    number_of_channels: u32,
    #[webidl(converter = "raw")]
    opus: Option<v8::Local<'s, v8::Value>>,
    #[webidl(required, converter = "enforce_range_unsigned_long")]
    sample_rate: u32,
}

/// 写入一个普通数据属性；`value` 为 `None` 时跳过。
fn put<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, name: &str, value: Option<v8::Local<'s, v8::Value>>) {
    if let (Some(value), Some(key)) = (value, v8_string(scope, name)) { object.create_data_property(scope, key.into(), value); }
}

/// 写入数值属性；`value` 为 `None` 时跳过。
fn put_number<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, name: &str, value: Option<f64>) {
    let value = value.map(|value| v8::Number::new(scope, value).into());
    put(scope, object, name, value);
}

/// 写入字符串属性。
fn put_string<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, name: &str, value: &str) {
    let value = v8_string(scope, value).map(Into::into);
    put(scope, object, name, value);
}

/// 写入布尔属性。
fn put_bool<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, name: &str, value: bool) {
    let value = v8::Boolean::new(scope, value).into();
    put(scope, object, name, Some(value));
}

/// 复制嵌套字典中的已知成员；`members` 为成员名与缺省值（JSON 写法），`source` 不是对象时返回 `None`。
/// 页面 getter 抛出异常时提前返回，异常留在作用域中传播。
fn copy_nested<'s>(scope: &mut v8::PinScope<'s, '_>, source: Option<v8::Local<'s, v8::Value>>, members: &[(&str, &str)]) -> Option<v8::Local<'s, v8::Value>> {
    let source = v8::Local::<v8::Object>::try_from(source?).ok()?;
    let copy = v8::Object::new(scope);
    for (name, default) in members {
        let key = v8_string(scope, name)?;
        let value = source.get(scope, key.into())?;
        let default = v8_string(scope, default)?;
        let value = if value.is_undefined() { v8::json::parse(scope, default)? } else { value };
        copy.create_data_property(scope, key.into(), value);
    }
    Some(copy.into())
}

/// 读取首个实参为字典；缺参、非对象或成员非法时抛出异常并返回 `None`，由声明宏转成拒绝的 Promise。
fn parse_config<'s, T: webidl::WebIdlDictionary<'s>>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, name: &'static str) -> Option<T> {
    let context = webidl::Context::argument(name, 1);
    let result = if args.length() < 1 {
        Err(webidl::WebIdlError::missing_arguments(context, 1, 0))
    } else {
        v8::Local::<v8::Object>::try_from(args.get(0))
            .map_err(|_| webidl::WebIdlError::new(context, webidl::WebIdlErrorKind::NotDictionary(name)))
            .and_then(|object| webidl::parse_dictionary_object::<T>(scope, object))
    };
    result.map_err(|error| webidl::throw_error(scope, &error)).ok()
}

/// 抛出配置本身无效的 `TypeError`；`message` 不带调用前缀。
fn invalid(scope: &mut v8::PinScope<'_, '_>, message: &str) {
    webidl::throw_error(scope, &webidl::WebIdlError::custom(message.to_owned()));
}

/// 以 `{config, supported}` 兑现返回的 Promise。
fn resolve<'s>(scope: &mut v8::PinScope<'s, '_>, rv: &mut v8::ReturnValue<'s, v8::Value>, config: v8::Local<'s, v8::Object>, supported: bool) {
    let result = v8::Object::new(scope);
    put(scope, result, "config", Some(config.into()));
    put_bool(scope, result, "supported", supported);
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return };
    let _ = resolver.resolve(scope, result.into());
    rv.set(resolver.get_promise(scope).into());
}

/// `isConfigSupported()` 的统一入口；`data` 为接口名，返回兑现为 `{config, supported}` 的 Promise。
/// 配置无法转换或明显无效时抛出 `TypeError`，声明中的 `returns_promise` 会把它转成拒绝。
pub(crate) fn is_config_supported_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let interface = args.data().to_rust_string_lossy(scope);
    let result = match interface.as_str() {
        "VideoDecoder" => video_decoder(scope, &args),
        "VideoEncoder" => video_encoder(scope, &args),
        "AudioDecoder" => audio_decoder(scope, &args),
        _ => audio_encoder(scope, &args),
    };
    if let Some((config, supported)) = result { resolve(scope, &mut rv, config, supported); }
}

/// 检查并复制 `VideoDecoderConfig`；返回复制后的配置与是否支持，配置无效时已抛出异常并返回 `None`。
fn video_decoder<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<(v8::Local<'s, v8::Object>, bool)> {
    let config = parse_config::<VideoDecoderConfig<'s>>(scope, args, "VideoDecoderConfig")?;
    if config.codec.is_empty() { invalid(scope, "Invalid codec; codec is required."); return None; }
    match (config.coded_width, config.coded_height) {
        (Some(_), None) => { invalid(scope, "Invalid config, codedWidth specified without codedHeight."); return None; }
        (None, Some(_)) => { invalid(scope, "Invalid config, codedHeight specified without codedWidth."); return None; }
        (Some(width), Some(height)) if width == 0 || height == 0 => { invalid(scope, &format!("Invalid coded size ({width}, {height}).")); return None; }
        _ => {}
    }
    let hardware = config.hardware_acceleration.map_or("no-preference", |value| value.0);
    let copy = v8::Object::new(scope);
    put_string(scope, copy, "codec", &config.codec);
    put_number(scope, copy, "codedHeight", config.coded_height.map(f64::from));
    put_number(scope, copy, "codedWidth", config.coded_width.map(f64::from));
    let color_space = copy_nested(scope, config.color_space, &[("fullRange", "null"), ("matrix", "null"), ("primaries", "null"), ("transfer", "null")]);
    put(scope, copy, "colorSpace", color_space);
    put(scope, copy, "description", config.description);
    put_number(scope, copy, "displayAspectHeight", config.display_aspect_height.map(f64::from));
    put_number(scope, copy, "displayAspectWidth", config.display_aspect_width.map(f64::from));
    put_bool(scope, copy, "flip", config.flip.unwrap_or(false));
    put_string(scope, copy, "hardwareAcceleration", hardware);
    if let Some(value) = config.optimize_for_latency { put_bool(scope, copy, "optimizeForLatency", value); }
    put_number(scope, copy, "rotation", Some(config.rotation.unwrap_or(0.0)));
    Some((copy, hardware_allows(hardware) && moli_web_mime::webcodecs_video_support(&config.codec, None)))
}

/// 检查并复制 `VideoEncoderConfig`；返回值同 [`video_decoder`]。
fn video_encoder<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<(v8::Local<'s, v8::Object>, bool)> {
    let config = parse_config::<VideoEncoderConfig<'s>>(scope, args, "VideoEncoderConfig")?;
    if config.codec.is_empty() { invalid(scope, "Invalid codec; codec is required."); return None; }
    if config.width == 0 || config.height == 0 { invalid(scope, "Invalid size; height and width must be greater than zero."); return None; }
    let hardware = config.hardware_acceleration.map_or("no-preference", |value| value.0);
    let copy = v8::Object::new(scope);
    put_string(scope, copy, "alpha", config.alpha.map_or("discard", |value| value.0));
    let avc = copy_nested(scope, config.avc, &[("format", "\"avc\"")]);
    put(scope, copy, "avc", avc);
    put_number(scope, copy, "bitrate", config.bitrate.map(|value| value as f64));
    put_string(scope, copy, "bitrateMode", config.bitrate_mode.map_or("variable", |value| value.0));
    put_string(scope, copy, "codec", &config.codec);
    put_string(scope, copy, "contentHint", config.content_hint.as_deref().unwrap_or_default());
    put_number(scope, copy, "displayHeight", config.display_height.map(f64::from));
    put_number(scope, copy, "displayWidth", config.display_width.map(f64::from));
    put_number(scope, copy, "framerate", config.framerate);
    put_string(scope, copy, "hardwareAcceleration", hardware);
    put_number(scope, copy, "height", Some(f64::from(config.height)));
    put_string(scope, copy, "latencyMode", config.latency_mode.map_or("quality", |value| value.0));
    if let Some(mode) = &config.scalability_mode { put_string(scope, copy, "scalabilityMode", mode); }
    put_number(scope, copy, "width", Some(f64::from(config.width)));
    Some((copy, hardware_allows(hardware) && moli_web_mime::webcodecs_video_support(&config.codec, Some((config.width, config.height)))))
}

/// 检查并复制 `AudioDecoderConfig`；返回值同 [`video_decoder`]。
fn audio_decoder<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<(v8::Local<'s, v8::Object>, bool)> {
    let config = parse_config::<AudioDecoderConfig<'s>>(scope, args, "AudioDecoderConfig")?;
    if !valid_audio(scope, &config.codec, config.sample_rate, config.number_of_channels) { return None; }
    if matches!(config.codec.as_str(), "vorbis" | "flac") && config.description.is_none() { invalid(scope, "Invalid config; description is required."); return None; }
    let copy = v8::Object::new(scope);
    put_string(scope, copy, "codec", &config.codec);
    put(scope, copy, "description", config.description);
    put_number(scope, copy, "numberOfChannels", Some(f64::from(config.number_of_channels)));
    put_number(scope, copy, "sampleRate", Some(f64::from(config.sample_rate)));
    Some((copy, moli_web_mime::webcodecs_audio_decoder_support(&config.codec)))
}

/// 检查并复制 `AudioEncoderConfig`；返回值同 [`video_decoder`]。
fn audio_encoder<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<(v8::Local<'s, v8::Object>, bool)> {
    let config = parse_config::<AudioEncoderConfig<'s>>(scope, args, "AudioEncoderConfig")?;
    if !valid_audio(scope, &config.codec, config.sample_rate, config.number_of_channels) { return None; }
    let copy = v8::Object::new(scope);
    put_number(scope, copy, "bitrate", config.bitrate.map(|value| value as f64));
    put_string(scope, copy, "bitrateMode", config.bitrate_mode.map_or("variable", |value| value.0));
    put_string(scope, copy, "codec", &config.codec);
    put_number(scope, copy, "numberOfChannels", Some(f64::from(config.number_of_channels)));
    let opus = copy_nested(scope, config.opus, &[("application", "\"audio\""), ("complexity", "9"), ("format", "\"opus\""), ("frameDuration", "20000"), ("packetlossperc", "0"), ("signal", "\"auto\""), ("usedtx", "false"), ("useinbandfec", "false")]);
    put(scope, copy, "opus", opus);
    put_number(scope, copy, "sampleRate", Some(f64::from(config.sample_rate)));
    Some((copy, moli_web_mime::webcodecs_audio_encoder_support(&config.codec, config.sample_rate, config.number_of_channels, config.bitrate)))
}

/// 检查音频配置的公共必填项；无效时抛出异常并返回 `false`。
fn valid_audio(scope: &mut v8::PinScope<'_, '_>, codec: &str, sample_rate: u32, channels: u32) -> bool {
    let message = if codec.is_empty() { "Invalid codec; codec is required." }
        else if sample_rate == 0 { "Invalid sample rate; sample rate must be non-zero, received 0." }
        else if channels == 0 { "Invalid channel count; channel count must be non-zero, received 0." }
        else { return true };
    invalid(scope, message);
    false
}

/// 是否接受该硬件偏好。
///
/// shortcut: 强制硬件时一律回答不支持（与无硬件编解码的 Chrome 一致）；有 Windows 显卡实测数据后按编码细分。
fn hardware_allows(preference: &str) -> bool { preference != "prefer-hardware" }
