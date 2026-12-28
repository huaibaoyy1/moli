use crate::parse::{mime_essence, mime_parameter};

/// `canPlayType` 的三态结果。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MediaMimeSupport {
    Unsupported,
    Maybe,
    Probably,
}

impl MediaMimeSupport {
    pub fn as_can_play_type(self) -> &'static str {
        match self {
            Self::Unsupported => "",
            Self::Maybe => "maybe",
            Self::Probably => "probably",
        }
    }
}

/// 单个编码在 Chrome 中的识别结果；`exact` 为假表示写法有歧义，只能回答“可能”。
#[derive(Clone, Copy, PartialEq)]
struct Codec { family: &'static str, video: bool, exact: bool, high_bit_depth: bool }

/// 识别编码字符串；Chrome 默认构建不支持的编码（HEVC、杜比、Theora、ALAC 等）返回 None。
fn codec(input: &str) -> Option<Codec> {
    let audio = |family| Some(Codec { family, video: false, exact: true, high_bit_depth: false });
    let video = |family, exact, high_bit_depth| Some(Codec { family, video: true, exact, high_bit_depth });
    match input {
        "vp8" | "vp8.0" => return video("vp8", true, false),
        "vp9" | "vp9.0" => return video("vp9", true, false),
        "avc1" | "avc3" => return video("avc", false, false),
        "opus" | "Opus" => return audio("opus"),
        "vorbis" => return audio("vorbis"),
        "flac" | "fLaC" => return audio("flac"),
        "mp3" | "mp4a.69" | "mp4a.6B" => return audio("mp3"),
        "1" => return audio("pcm"),
        "mp4a.66" | "mp4a.67" | "mp4a.68" | "mp4a.40.2" | "mp4a.40.02" | "mp4a.40.5" | "mp4a.40.05" | "mp4a.40.29" => return audio("aac"),
        "mp4a.40" => return Some(Codec { family: "aac", video: false, exact: false, high_bit_depth: false }),
        _ => {}
    }
    if let Some(rest) = input.strip_prefix("avc1.").or_else(|| input.strip_prefix("avc3.")) {
        if rest.len() != 6 || !rest.bytes().all(|byte| byte.is_ascii_hexdigit()) { return None; }
        return video("avc", matches!(rest[..2].to_ascii_uppercase().as_str(), "42" | "4D" | "58" | "64"), false);
    }
    let parts = input.split('.').collect::<Vec<_>>();
    let number = |index: usize| parts.get(index).and_then(|part| part.parse::<u8>().ok());
    match parts[0] {
        "vp09" if parts.len() >= 4 => {
            let (profile, _, depth) = (number(1)?, number(2)?, number(3)?);
            (profile <= 3 && matches!(depth, 8 | 10 | 12)).then_some(Codec { family: "vp09", video: true, exact: true, high_bit_depth: depth > 8 })
        }
        "av01" if parts.len() >= 4 => {
            let (profile, depth) = (number(1)?, number(3)?);
            (profile <= 2 && matches!(depth, 8 | 10 | 12) && parts[2].len() == 3 && parts[2].ends_with(['M', 'H'])).then_some(Codec { family: "av01", video: true, exact: true, high_bit_depth: depth > 8 })
        }
        _ => None,
    }
}

/// 容器允许的编码族；None 表示浏览器不认识该容器。
fn container(essence: &str) -> Option<&'static [&'static str]> {
    const MP4: &[&str] = &["avc", "vp09", "av01", "aac", "mp3", "flac", "opus"];
    const WEBM: &[&str] = &["vp8", "vp9", "vp09", "av01", "opus", "vorbis"];
    const MATROSKA: &[&str] = &["avc", "vp8", "vp9", "vp09", "av01", "aac", "mp3", "flac", "opus", "vorbis", "pcm"];
    Some(match essence {
        "video/mp4" | "audio/mp4" | "video/x-m4v" | "audio/x-m4a" => MP4,
        "video/webm" | "audio/webm" => WEBM,
        "video/x-matroska" | "audio/x-matroska" => MATROSKA,
        "video/ogg" | "audio/ogg" | "application/ogg" => &["opus", "vorbis", "flac"],
        "audio/wav" | "audio/x-wav" => &["pcm"],
        "audio/mpeg" | "audio/mp3" | "audio/x-mp3" => &["mp3"],
        "audio/aac" => &["aac"],
        "audio/flac" => &["flac"],
        "video/3gpp" => &["avc", "aac"],
        "application/x-mpegurl" | "application/vnd.apple.mpegurl" | "audio/mpegurl" | "audio/x-mpegurl" => &["avc", "aac", "mp3"],
        _ => return None,
    })
}

/// 解析后的类型：容器名与编码列表；任一编码不受支持或与容器不符时返回 None。
fn parse(input: &str) -> Option<(String, Vec<Codec>)> {
    let essence = mime_essence(input)?;
    let allowed = container(&essence)?;
    let mut codecs = Vec::new();
    if let Some(list) = mime_parameter(input, "codecs") {
        for item in list.split(',').map(str::trim).filter(|item| !item.is_empty()) {
            let found = codec(item)?;
            if !allowed.contains(&found.family) || (found.video && essence.starts_with("audio/")) { return None; }
            codecs.push(found);
        }
    }
    Some((essence, codecs))
}

/// 容器本身就决定唯一编码，不写 `codecs` 也能给出确定答案。
fn implies_codec(essence: &str) -> bool { matches!(essence, "audio/mpeg" | "audio/mp3" | "audio/x-mp3" | "audio/aac" | "audio/flac") }

/// `HTMLMediaElement.canPlayType` 的默认结果，与 Chrome 154 一致；参数为完整类型文本。
pub fn media_mime_support(input: &str) -> MediaMimeSupport {
    match parse(input) {
        None => MediaMimeSupport::Unsupported,
        Some((essence, codecs)) if codecs.is_empty() => if implies_codec(&essence) { MediaMimeSupport::Probably } else { MediaMimeSupport::Maybe },
        Some((_, codecs)) => if codecs.iter().all(|codec| codec.exact) { MediaMimeSupport::Probably } else { MediaMimeSupport::Maybe },
    }
}

/// `MediaSource.isTypeSupported` 的默认结果；MP4/WebM 必须写明编码，流式音频容器不需要。
pub fn is_media_source_type_supported(input: &str) -> bool {
    if mime_essence(input).as_deref() == Some("video/mp2t") {
        return mime_parameter(input, "codecs").is_none_or(|list| list.split(',').all(|item| codec(item.trim()).is_some_and(|codec| matches!(codec.family, "avc" | "aac" | "mp3"))));
    }
    parse(input).is_some_and(|(essence, codecs)| match essence.as_str() {
        "video/mp4" | "audio/mp4" | "video/webm" | "audio/webm" => !codecs.is_empty(),
        "audio/mpeg" | "audio/aac" => true,
        _ => false,
    })
}

/// `MediaRecorder.isTypeSupported` 的默认结果；空串表示由浏览器自选格式，始终支持。
pub fn is_media_recorder_type_supported(input: &str) -> bool {
    if input.is_empty() { return true; }
    // Chrome 在这里按原文比较容器名，大写写法不被接受。
    let video: &[&str] = match input.split(';').next().unwrap_or_default().trim() {
        "video/mp4" => &["avc", "vp9", "av01"],
        "video/webm" | "video/x-matroska" => &["avc", "vp8", "vp9", "av01"],
        "audio/mp4" | "audio/webm" => &[],
        _ => return false,
    };
    let Some(list) = mime_parameter(input, "codecs") else { return true; };
    list.split(',').map(str::trim).filter(|item| !item.is_empty()).all(|item| codec(item).is_some_and(|codec| codec.family == "opus" || (codec.exact && !codec.high_bit_depth && video.contains(&codec.family))))
}

/// EME 能力协商是否接受该类型：只认 MP4 与 WebM，编码必须写明、无歧义，并且与容器的音视频类别一致。
pub fn is_encrypted_media_type_supported(input: &str) -> bool {
    parse(input).is_some_and(|(essence, codecs)| {
        let video = essence.starts_with("video/");
        matches!(essence.as_str(), "video/mp4" | "audio/mp4" | "video/webm" | "audio/webm") && !codecs.is_empty() && codecs.iter().all(|codec| codec.exact && codec.video == video)
    })
}

/// `mediaCapabilities.decodingInfo` 的默认结果，依次为支持、流畅、省电；要求恰好一个无歧义的编码。
///
/// `media_source` 为真时还须通过 MSE 判断。视频按软件解码回答，不宣称省电；有硬解机型的画像用配置覆盖。
pub fn media_decoding_support(input: &str, media_source: bool) -> (bool, bool, bool) {
    let Some((essence, codecs)) = parse(input) else { return (false, false, false); };
    let known = match codecs.as_slice() { [] => implies_codec(&essence), [codec] => codec.family != "vp9", _ => false };
    let supported = known && (!media_source || is_media_source_type_supported(input));
    (supported, supported, supported && codecs.first().is_none_or(|codec| !codec.video))
}

/// WebCodecs 视频编码是否受支持。`codec` 必须写全档次与级别（`vp8` 除外）；
/// `encode_size` 为编码尺寸，解码时传 `None`。H.264 编码要求宽高为偶数且不超过级别允许的帧大小。
pub fn webcodecs_video_support(codec_name: &str, encode_size: Option<(u32, u32)>) -> bool {
    let Some(found) = codec(codec_name) else { return false; };
    if !found.video || !found.exact || !matches!(found.family, "vp8" | "vp09" | "av01" | "avc") || codec_name == "vp8.0" { return false; }
    let (Some((width, height)), "avc") = (encode_size, found.family) else { return true; };
    let blocks = u64::from(width.div_ceil(16)) * u64::from(height.div_ceil(16));
    width % 2 == 0 && height % 2 == 0 && u8::from_str_radix(&codec_name[9..11], 16).is_ok_and(|level| blocks <= avc_max_frame_blocks(level))
}

/// WebCodecs 是否认得该编码名且写法完整；`video` 指明视频还是音频，认得不代表支持。
pub fn webcodecs_codec_is_known(codec_name: &str, video: bool) -> bool {
    // HEVC、杜比视界与杜比音频认得但默认构建没有解码器。
    let unavailable: &[&str] = if video { &["hvc1.", "hev1.", "dvh1.", "dvhe."] } else { &["ac-3", "ec-3", "mp4a.a5", "mp4a.a6"] };
    unavailable.iter().any(|prefix| codec_name.starts_with(prefix)) || if video { codec(codec_name).is_some_and(|codec| codec.video && codec.exact && codec.family != "vp9") } else { webcodecs_audio_decoder_support(codec_name) }
}

/// H.264 编码名中的级别与该级别允许的最大像素数；不是 H.264 时返回 `None`。
pub fn webcodecs_avc_level(codec_name: &str) -> Option<(u8, u64)> {
    codec(codec_name).filter(|codec| codec.family == "avc" && codec.exact)?;
    let level = u8::from_str_radix(codec_name.get(9..11)?, 16).ok()?;
    Some((level, avc_max_frame_blocks(level) * 256))
}

/// H.264 各级别允许的最大帧大小（单位为 16×16 宏块），取自标准附录 A 的级别表。
fn avc_max_frame_blocks(level: u8) -> u64 {
    match level {
        0..=10 => 99,
        11..=20 => 396,
        21 => 792,
        22..=30 => 1620,
        31 => 3600,
        32 => 5120,
        40 | 41 => 8192,
        42 => 8704,
        50 => 22080,
        51 | 52 => 36864,
        _ => 139_264,
    }
}

/// `AudioDecoder` 是否支持该编码；`vorbis`、`flac` 须另附 `description`，由调用方检查。
pub fn webcodecs_audio_decoder_support(codec_name: &str) -> bool {
    matches!(codec_name, "ulaw" | "alaw" | "pcm-u8" | "pcm-s16" | "pcm-s24" | "pcm-s32" | "pcm-f32") || (codec_name != "1" && codec(codec_name).is_some_and(|codec| !codec.video && codec.exact))
}

/// `AudioEncoder` 是否支持该配置；参数依次为编码、采样率、声道数和可选码率。
///
/// Opus 在所有平台可用。AAC-LC 只在 Windows 与 macOS 可用，默认画像是 Windows，按系统编码器公布的取值范围回答。
pub fn webcodecs_audio_encoder_support(codec_name: &str, sample_rate: u32, channels: u32, bitrate: Option<u64>) -> bool {
    match codec_name {
        "opus" => true,
        "mp4a.40.2" | "mp4a.40.02" => matches!(sample_rate, 44_100 | 48_000) && matches!(channels, 1 | 2 | 6) && bitrate.is_none_or(|rate| matches!(rate, 96_000 | 128_000 | 160_000 | 192_000)),
        _ => false,
    }
}
