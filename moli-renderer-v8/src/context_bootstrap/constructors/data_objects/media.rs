//! `MediaStream`、`MediaMetadata` 与 `SpeechGrammarList`。

use super::*;

const TRACKS: &str = "MediaStream::tracks";

/// 流中的轨道，按加入顺序。
pub(in crate::context_bootstrap) fn stream_tracks<'s>(scope: &mut v8::PinScope<'s, '_>, stream: v8::Local<'s, v8::Object>) -> Vec<v8::Local<'s, v8::Object>> {
    let Some(array) = bulk_value(scope, stream, TRACKS).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok()) else { return Vec::new() };
    (0..array.length()).filter_map(|index| array.get_index(scope, index)).filter_map(|value| v8::Local::<v8::Object>::try_from(value).ok()).collect()
}

fn track_text<'s>(scope: &mut v8::PinScope<'s, '_>, track: v8::Local<'s, v8::Object>, name: &'static str) -> String {
    bulk_value(scope, track, &format!("MediaStreamTrack::{name}")).map(|value| value.to_rust_string_lossy(scope)).unwrap_or_default()
}

fn object_array<'s>(scope: &mut v8::PinScope<'s, '_>, values: &[v8::Local<'s, v8::Object>]) -> v8::Local<'s, v8::Array> {
    let values = values.iter().map(|value| (*value).into()).collect::<Vec<v8::Local<v8::Value>>>();
    v8::Array::new_with_elements(scope, &values)
}

/// 流是否还有未结束的轨道。
pub(in crate::context_bootstrap) fn stream_is_active<'s>(scope: &mut v8::PinScope<'s, '_>, stream: v8::Local<'s, v8::Object>) -> bool {
    stream_tracks(scope, stream).into_iter().any(|track| track_text(scope, track, "readyState") == "live")
}

/// 覆盖轨道列表；`active` 在读取时按轨道状态计算。
pub(in crate::context_bootstrap) fn set_stream_tracks<'s>(scope: &mut v8::PinScope<'s, '_>, stream: v8::Local<'s, v8::Object>, tracks: &[v8::Local<'s, v8::Object>]) {
    let tracks = object_array(scope, tracks);
    set_bulk_value(scope, stream, TRACKS, tracks.into());
}

/// 给流写入品牌、随机 id 与轨道；系统随机源不可用时返回 `None`。
fn initialize_stream<'s>(scope: &mut v8::PinScope<'s, '_>, stream: v8::Local<'s, v8::Object>, tracks: &[v8::Local<'s, v8::Object>]) -> Option<()> {
    let id = text_value(scope, &crate::context_bootstrap::crypto::random_uuid().ok()?);
    initialize_instance(scope, stream, "MediaStream");
    set_bulk_value(scope, stream, "MediaStream::id", id);
    set_stream_tracks(scope, stream, tracks);
    Some(())
}

/// 创建不含轨道的 `MediaStream`。
pub(super) fn new_stream<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<v8::Local<'s, v8::Object>> {
    let stream = new_interface_object(scope, "MediaStream")?;
    initialize_stream(scope, stream, &[])?;
    Some(stream)
}

fn track_from<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<v8::Local<'s, v8::Object>> {
    let track = v8::Local::<v8::Object>::try_from(value).ok()?;
    web_api_interfaces::MediaStreamTrack::is_instance(scope, track).then_some(track)
}

/// 创建实时、未静音的媒体轨道；`interface` 是轨道的实际接口。
fn new_media_stream_track<'s>(scope: &mut v8::PinScope<'s, '_>, interface: &'static str, kind: &'static str, label: &'static str) -> Option<v8::Local<'s, v8::Object>> {
    let id = text_value(scope, &crate::context_bootstrap::crypto::random_uuid().ok()?);
    let track = new_instance(scope, interface)?;
    set_bulk_value(scope, track, "MediaStreamTrack::id", id);
    for (key, text) in [("MediaStreamTrack::kind", kind), ("MediaStreamTrack::label", label), ("MediaStreamTrack::readyState", "live"), ("MediaStreamTrack::contentHint", "")] {
        let text = v8str(scope, text).into();
        set_bulk_value(scope, track, key, text);
    }
    for (key, value) in [("MediaStreamTrack::enabled", true), ("MediaStreamTrack::muted", false)] {
        let value = v8::Boolean::new(scope, value).into();
        set_bulk_value(scope, track, key, value);
    }
    Some(track)
}

/// 复制轨道：新的随机 id，其余状态与原轨道相同。
fn clone_track<'s>(scope: &mut v8::PinScope<'s, '_>, track: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    let interface = if web_api_interfaces::CanvasCaptureMediaStreamTrack::is_instance(scope, track) { "CanvasCaptureMediaStreamTrack" } else { "MediaStreamTrack" };
    let copy = new_media_stream_track(scope, interface, "", "")?;
    if let Some(canvas) = bulk_value(scope, track, CAPTURED_CANVAS) { set_bulk_value(scope, copy, CAPTURED_CANVAS, canvas); }
    for key in ["kind", "label", "readyState", "contentHint", "enabled", "muted", "deviceId", "frameRate", "constraints"] {
        let key = format!("MediaStreamTrack::{key}");
        if let Some(value) = bulk_value(scope, track, &key) { set_bulk_value(scope, copy, &key, value); }
    }
    Some(copy)
}

const CAPTURED_CANVAS: &str = "CanvasCaptureMediaStreamTrack::canvas";
const FRAME_RATE: &str = "MediaStreamTrack::frameRate";
const SAMPLE_RATE: &str = "MediaStreamTrack::sampleRate";
const CONSTRAINTS: &str = "MediaStreamTrack::constraints";

fn set_device_id<'s>(scope: &mut v8::PinScope<'s, '_>, track: v8::Local<'s, v8::Object>, id: &str) {
    let id = text_value(scope, id);
    set_bulk_value(scope, track, "MediaStreamTrack::deviceId", id);
}

/// `canvas.captureStream(frameRate)`：返回含一条画布轨道的流；帧率非法时抛错并返回 `None`。
///
/// shortcut: 轨道只提供属性与设置，不产出画面; 需要把画布内容录制或传输出去时接入帧队列。
pub(in crate::context_bootstrap) fn canvas_capture_stream<'s>(scope: &mut v8::PinScope<'s, '_>, canvas: v8::Local<'s, v8::Object>, frame_rate: v8::Local<'s, v8::Value>) -> Option<v8::Local<'s, v8::Object>> {
    let rate = if frame_rate.is_undefined() { None } else { Some(frame_rate.number_value(scope)?) };
    if rate.is_some_and(|rate| !rate.is_finite()) { throw_type_error(scope, "The provided double value is non-finite."); return None; }
    if rate.is_some_and(|rate| rate < 0.0) { throw_dom_exception_value(scope, "Given frame rate is not supported.", "NotSupportedError"); return None; }
    let track = new_media_stream_track(scope, "CanvasCaptureMediaStreamTrack", "video", "")?;
    let random = crate::context_bootstrap::crypto::random_64_bytes().ok()?;
    // Chrome 用 64 字节随机数的 Base64 作为标签，设备标识与它相同。
    let label = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, random);
    set_device_id(scope, track, &label);
    let label = text_value(scope, &label);
    set_bulk_value(scope, track, "MediaStreamTrack::label", label);
    set_bulk_value(scope, track, CAPTURED_CANVAS, canvas.into());
    let rate = v8::Number::new(scope, rate.unwrap_or(60.0)).into();
    set_bulk_value(scope, track, FRAME_RATE, rate);
    let stream = new_interface_object(scope, "MediaStream")?;
    initialize_stream(scope, stream, &[track])?;
    Some(stream)
}

/// 依次写入普通对象的成员。
fn plain_object<'s>(scope: &mut v8::PinScope<'s, '_>, members: &[(&'static str, v8::Local<'s, v8::Value>)]) -> v8::Local<'s, v8::Object> {
    let object = v8::Object::new(scope);
    for (name, value) in members { let _ = object.create_data_property(scope, v8str(scope, name).into(), *value); }
    object
}

fn range<'s>(scope: &mut v8::PinScope<'s, '_>, max: f64, min: f64) -> v8::Local<'s, v8::Value> {
    let (max, min) = (v8::Number::new(scope, max).into(), v8::Number::new(scope, min).into());
    plain_object(scope, &[("max", max), ("min", min)]).into()
}

fn strings<'s>(scope: &mut v8::PinScope<'s, '_>, values: &[&'static str]) -> v8::Local<'s, v8::Value> {
    let values = values.iter().map(|value| v8str(scope, value).into()).collect::<Vec<_>>();
    v8::Array::new_with_elements(scope, &values).into()
}

/// 画布轨道的宽高；不是画布轨道或尺寸为零时返回 `None`。
fn captured_size<'s>(scope: &mut v8::PinScope<'s, '_>, track: v8::Local<'s, v8::Object>) -> Option<(f64, f64)> {
    let canvas = v8::Local::<v8::Object>::try_from(bulk_value(scope, track, CAPTURED_CANVAS)?).ok()?;
    let (width, height) = crate::native_bridge::element::canvas_content_size(scope, canvas);
    (width > 0 && height > 0).then_some((f64::from(width), f64::from(height)))
}

/// `getSettings()`：成员按字母序，只含该种轨道在 Chrome 中给出的项。
fn track_settings<'s>(scope: &mut v8::PinScope<'s, '_>, track: v8::Local<'s, v8::Object>) -> v8::Local<'s, v8::Object> {
    let device = bulk_value(scope, track, "MediaStreamTrack::deviceId").unwrap_or_else(|| v8::String::empty(scope).into());
    let mut members = Vec::new();
    if track_text(scope, track, "kind") == "audio" {
        let sample_rate = bulk_value(scope, track, SAMPLE_RATE);
        if sample_rate.is_some() { members.push(("channelCount", v8::Integer::new(scope, 2).into())); }
        members.push(("deviceId", device));
        if let Some(sample_rate) = sample_rate {
            members.push(("latency", v8::Number::new(scope, 0.01).into()));
            members.push(("sampleRate", sample_rate));
        }
        members.push(("sampleSize", v8::Integer::new(scope, 16).into()));
        return plain_object(scope, &members);
    }
    let size = captured_size(scope, track);
    if let Some((width, height)) = size { members.push(("aspectRatio", v8::Number::new(scope, width / height).into())); }
    members.push(("deviceId", device));
    if let Some(rate) = bulk_value(scope, track, FRAME_RATE) { members.push(("frameRate", rate)); }
    if let Some((_, height)) = size { members.push(("height", v8::Number::new(scope, height).into())); }
    members.push(("resizeMode", v8str(scope, "none").into()));
    if let Some((width, _)) = size { members.push(("width", v8::Number::new(scope, width).into())); }
    plain_object(scope, &members)
}

/// `getCapabilities()`：成员按字母序。
fn track_capabilities<'s>(scope: &mut v8::PinScope<'s, '_>, track: v8::Local<'s, v8::Object>) -> v8::Local<'s, v8::Object> {
    let device = bulk_value(scope, track, "MediaStreamTrack::deviceId").unwrap_or_else(|| v8::String::empty(scope).into());
    let mut members = Vec::new();
    if track_text(scope, track, "kind") == "audio" {
        let mut unavailable = || { let value = v8::Boolean::new(scope, false).into(); v8::Array::new_with_elements(scope, &[value]).into() };
        let (gain, echo, noise, voice) = (unavailable(), unavailable(), unavailable(), unavailable());
        let sample_size = range(scope, 16.0, 16.0);
        return plain_object(scope, &[("autoGainControl", gain), ("deviceId", device), ("echoCancellation", echo), ("noiseSuppression", noise), ("sampleSize", sample_size), ("voiceIsolation", voice)]);
    }
    let size = captured_size(scope, track);
    if let Some((width, height)) = size { members.push(("aspectRatio", range(scope, width, 1.0 / height))); }
    members.push(("deviceId", device));
    members.push(("facingMode", strings(scope, &[])));
    if let Some(rate) = bulk_value(scope, track, FRAME_RATE).and_then(|rate| rate.number_value(scope)) { members.push(("frameRate", range(scope, rate, 0.0))); }
    if let Some((_, height)) = size { members.push(("height", range(scope, height, 1.0))); }
    members.push(("resizeMode", strings(scope, &["none", "crop-and-scale"])));
    if let Some((width, _)) = size { members.push(("width", range(scope, width, 1.0))); }
    plain_object(scope, &members)
}

/// 复制约束字典中 Chrome 认识的成员；`exact` 与 `min` 超出画布尺寸时返回不能满足的成员名。
fn copy_constraints<'s>(scope: &mut v8::PinScope<'s, '_>, track: v8::Local<'s, v8::Object>, options: Option<v8::Local<'s, v8::Object>>) -> Option<Result<v8::Local<'s, v8::Object>, &'static str>> {
    const NAMES: [&str; 17] = ["advanced", "aspectRatio", "autoGainControl", "channelCount", "deviceId", "displaySurface", "echoCancellation", "facingMode", "frameRate", "groupId", "height", "latency", "noiseSuppression", "resizeMode", "sampleRate", "sampleSize", "width"];
    let size = captured_size(scope, track);
    let mut members = Vec::new();
    let Some(options) = options else { return Some(Ok(plain_object(scope, &[]))) };
    for name in NAMES {
        let Some(value) = member(scope, options, name)? else { continue };
        let limit = size.and_then(|(width, height)| match name { "width" => Some(width), "height" => Some(height), _ => None });
        let copied = match v8::Local::<v8::Object>::try_from(value) {
            Ok(object) if !object.is_array() => {
                let mut parts = Vec::new();
                for part in ["exact", "ideal", "max", "min"] {
                    let Some(value) = member(scope, object, part)? else { continue };
                    if matches!(part, "exact" | "min") && limit.is_some_and(|limit| value.number_value(scope).is_some_and(|value| value > limit)) { return Some(Err(name)); }
                    parts.push((part, value));
                }
                plain_object(scope, &parts).into()
            }
            _ => value,
        };
        members.push((name, copied));
    }
    Some(Ok(plain_object(scope, &members)))
}

/// `MediaStreamTrack` 的方法；`stop()` 后 `readyState` 为 `ended`，不派发 `ended` 事件。
///
/// shortcut: `applyConstraints()` 只检查并保存约束，不缩放画面; 需要按约束输出画面时再实现裁剪缩放。
pub(super) fn call_track<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let track = args.this();
    match method {
        "clone" => return clone_track(scope, track).map(Into::into),
        "getSettings" => return Some(track_settings(scope, track).into()),
        "getCapabilities" => return Some(track_capabilities(scope, track).into()),
        "getConstraints" => {
            let saved = bulk_value(scope, track, CONSTRAINTS).and_then(|saved| v8::Local::<v8::Object>::try_from(saved).ok());
            return match copy_constraints(scope, track, saved)? { Ok(copy) => Some(copy.into()), Err(_) => saved.map(Into::into) };
        }
        "getCaptureHandle" => return Some(v8::null(scope).into()),
        "applyConstraints" => {
            let options = dictionary_object(scope, args.get(0), "MediaTrackConstraints")?;
            if track_text(scope, track, "readyState") == "live" {
                match copy_constraints(scope, track, options)? {
                    Ok(copy) => set_bulk_value(scope, track, CONSTRAINTS, copy.into()),
                    Err(name) => {
                        let error = new_interface_object(scope, "OverconstrainedError")?;
                        super::super::dom_exception::initialize_dom_exception_subclass(scope, error, "Cannot satisfy constraints", "OverconstrainedError");
                        let name = v8str(scope, name).into();
                        set_bulk_value(scope, error, "OverconstrainedError::constraint", name);
                        scope.throw_exception(error.into());
                        return None;
                    }
                }
            }
        }
        "stop" => {
            let ended = v8str(scope, "ended").into();
            set_bulk_value(scope, track, "MediaStreamTrack::readyState", ended);
            recorder::tracks_changed(scope);
        }
        _ => {}
    }
    Some(v8::undefined(scope).into())
}

/// 创建接收端的远端轨道：尚未收到媒体，保持静音；`id` 缺省时随机生成。
pub(in crate::context_bootstrap) fn new_remote_track<'s>(scope: &mut v8::PinScope<'s, '_>, video: bool, id: Option<&str>) -> Option<v8::Local<'s, v8::Object>> {
    let (kind, label) = if video { ("video", "remote video") } else { ("audio", "remote audio") };
    let track = new_media_stream_track(scope, "MediaStreamTrack", kind, label)?;
    let device = crate::context_bootstrap::crypto::random_uuid().ok()?;
    set_device_id(scope, track, &device);
    if let Some(id) = id { let id = text_value(scope, id); set_bulk_value(scope, track, "MediaStreamTrack::id", id); }
    let muted = v8::Boolean::new(scope, true).into();
    set_bulk_value(scope, track, "MediaStreamTrack::muted", muted);
    Some(track)
}

/// 创建指定标识、不含轨道的流。
pub(in crate::context_bootstrap) fn new_stream_with_id<'s>(scope: &mut v8::PinScope<'s, '_>, id: &str) -> Option<v8::Local<'s, v8::Object>> {
    let stream = new_stream(scope)?;
    let id = text_value(scope, id);
    set_bulk_value(scope, stream, "MediaStream::id", id);
    Some(stream)
}

/// 创建音频目标节点的输出流，含一条实时音频轨道。
pub(in crate::context_bootstrap) fn new_audio_destination_stream<'s>(scope: &mut v8::PinScope<'s, '_>, sample_rate: f64) -> Option<v8::Local<'s, v8::Object>> {
    let track = new_media_stream_track(scope, "MediaStreamTrack", "audio", "MediaStreamAudioDestinationNode")?;
    let device = format!("WebAudio-{}", crate::context_bootstrap::crypto::random_uuid().ok()?);
    set_device_id(scope, track, &device);
    let rate = v8::Number::new(scope, sample_rate).into();
    set_bulk_value(scope, track, SAMPLE_RATE, rate);
    let stream = new_interface_object(scope, "MediaStream")?;
    initialize_stream(scope, stream, &[track])?;
    Some(stream)
}

/// 流中是否有音频轨道。
pub(in crate::context_bootstrap) fn has_audio_track<'s>(scope: &mut v8::PinScope<'s, '_>, stream: v8::Local<'s, v8::Object>) -> bool {
    stream_tracks(scope, stream).into_iter().any(|track| track_text(scope, track, "kind") == "audio")
}

/// 流中是否有视频轨道。
pub(super) fn has_video_track<'s>(scope: &mut v8::PinScope<'s, '_>, stream: v8::Local<'s, v8::Object>) -> bool {
    stream_tracks(scope, stream).into_iter().any(|track| track_text(scope, track, "kind") == "video")
}

/// `new MediaStream()`、`new MediaStream(stream)` 与 `new MediaStream(tracks)`。
pub(super) fn construct_stream<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    let source = v8::Local::<v8::Object>::try_from(args.get(0)).ok().filter(|source| web_api_interfaces::MediaStream::is_instance(scope, *source));
    let mut tracks: Vec<v8::Local<v8::Object>> = Vec::new();
    if let Some(source) = source { tracks = stream_tracks(scope, source); } else if args.length() > 0 {
        for value in iterable_values(scope, args.get(0), "Overload resolution failed.")? {
            let Some(track) = track_from(scope, value) else { throw_type_error(scope, "Failed to convert value to 'MediaStreamTrack'."); return None };
            if !tracks.iter().any(|known| known.strict_equals(track.into())) { tracks.push(track); }
        }
    }
    initialize_stream(scope, args.this(), &tracks)
}

/// `MediaStream` 的轨道方法；未知方法返回 undefined。
pub(super) fn call_stream<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let this = args.this();
    let mut tracks = stream_tracks(scope, this);
    match method {
        "getTracks" => {}
        "getAudioTracks" => tracks.retain(|track| track_text(scope, *track, "kind") == "audio"),
        "getVideoTracks" => tracks.retain(|track| track_text(scope, *track, "kind") == "video"),
        "getTrackById" => {
            if !require_arguments(scope, args, 1) { return None; }
            let id = args.get(0).to_string(scope)?.to_rust_string_lossy(scope);
            return Some(tracks.into_iter().find(|track| track_text(scope, *track, "id") == id).map_or_else(|| v8::null(scope).into(), Into::into));
        }
        "addTrack" | "removeTrack" => {
            if !require_arguments(scope, args, 1) { return None; }
            let Some(track) = track_from(scope, args.get(0)) else { throw_type_error(scope, "parameter 1 is not of type 'MediaStreamTrack'."); return None };
            tracks.retain(|known| !known.strict_equals(track.into()) || method == "addTrack");
            if method == "addTrack" && !tracks.iter().any(|known| known.strict_equals(track.into())) { tracks.push(track); }
            set_stream_tracks(scope, this, &tracks);
            return Some(v8::undefined(scope).into());
        }
        "clone" => {
            let mut copies = Vec::with_capacity(tracks.len());
            for track in tracks {
                copies.push(clone_track(scope, track)?);
            }
            let stream = new_interface_object(scope, "MediaStream")?;
            initialize_stream(scope, stream, &copies)?;
            return Some(stream.into());
        }
        _ => return Some(v8::undefined(scope).into()),
    }
    Some(object_array(scope, &tracks).into())
}

/// 当前文档的基准地址解析 `raw`；没有文档或地址非法返回 `None`。
fn resolve_url(scope: &mut v8::PinScope<'_, '_>, raw: &str) -> Option<String> {
    let base = crate::context_bootstrap::css_stylesheet_runtime::constructor_document_base_url(scope, None);
    url::Url::options().base_url(base.as_ref()).parse(raw).ok().map(String::from)
}

/// 转换 `sequence<MediaImage>`，返回冻结的数组与冻结的图片对象；地址非法抛 TypeError。
pub(super) fn artwork_list<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, prefix: &str) -> Option<v8::Local<'s, v8::Array>> {
    let mut images = Vec::new();
    let missing = if value.is_object() { "The object must have a callable @@iterator property." } else { "The provided value cannot be converted to a sequence." };
    for value in iterable_values(scope, value, &format!("{prefix}{missing}"))? {
        if !value.is_object() && !value.is_null_or_undefined() { throw_type_error(scope, &format!("{prefix}The provided value is not of type 'MediaImage'.")); return None; }
        let source = v8::Local::<v8::Object>::try_from(value).ok();
        let mut texts = [String::new(), String::new(), String::new()];
        let mut has_source = false;
        if let Some(source) = source {
            for (index, name) in ["sizes", "src", "type"].into_iter().enumerate() {
                let Some(value) = member(scope, source, name)? else { continue };
                texts[index] = value.to_string(scope)?.to_rust_string_lossy(scope);
                has_source |= name == "src";
            }
        }
        if !has_source { throw_type_error(scope, &format!("{prefix}Failed to read the 'src' property from 'MediaImage': Required member is undefined.")); return None; }
        let Some(url) = resolve_url(scope, &texts[1]) else { throw_type_error(scope, &format!("'{}' can't be resolved to a valid URL.", texts[1])); return None };
        texts[1] = url;
        let image = v8::Object::new(scope);
        for (name, text) in ["sizes", "src", "type"].into_iter().zip(&texts) {
            let text = text_value(scope, text);
            image.create_data_property(scope, v8str(scope, name).into(), text)?;
        }
        image.set_integrity_level(scope, v8::IntegrityLevel::Frozen)?;
        images.push(image);
    }
    let list = object_array(scope, &images);
    list.set_integrity_level(scope, v8::IntegrityLevel::Frozen)?;
    Some(list)
}

/// `new MediaMetadata(init)`。
///
/// shortcut: `chapterInfo` 恒为空数组; 页面需要读回章节时按 `ChapterInformation` 转换。
pub(super) fn construct_metadata<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    let options = dictionary_object(scope, args.get(0), "MediaMetadataInit")?;
    let empty: v8::Local<v8::Value> = v8::String::empty(scope).into();
    let (mut album, mut artist, mut title, mut artwork) = (empty, empty, empty, None);
    if let Some(options) = options {
        if let Some(value) = member(scope, options, "album")? { album = value.to_string(scope)?.into(); }
        if let Some(value) = member(scope, options, "artist")? { artist = value.to_string(scope)?.into(); }
        if let Some(value) = member(scope, options, "artwork")? { artwork = Some(artwork_list(scope, value, "Failed to read the 'artwork' property from 'MediaMetadataInit': ")?); }
        if let Some(value) = member(scope, options, "title")? { title = value.to_string(scope)?.into(); }
    }
    let artwork = artwork.unwrap_or_else(|| v8::Array::new(scope, 0));
    let chapters = v8::Array::new(scope, 0);
    for list in [artwork, chapters] { list.set_integrity_level(scope, v8::IntegrityLevel::Frozen)?; }
    let this = args.this();
    initialize_instance(scope, this, "MediaMetadata");
    for (key, value) in [("MediaMetadata::title", title), ("MediaMetadata::artist", artist), ("MediaMetadata::album", album), ("MediaMetadata::artwork", artwork.into()), ("MediaMetadata::chapterInfo", chapters.into())] { set_bulk_value(scope, this, key, value); }
    Some(())
}

/// `SpeechGrammarList` 的 `addFromString`、`addFromUri` 与 `item`。
pub(super) fn call_grammar_list<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    if !require_arguments(scope, args, 1) { return None; }
    let this = args.this();
    let length = bulk_value(scope, this, "SpeechGrammarList::length").and_then(|value| value.uint32_value(scope)).unwrap_or(0);
    if method == "item" {
        let index = args.get(0).uint32_value(scope)?;
        return if index < length { this.get_index(scope, index) } else { Some(v8::null(scope).into()) };
    }
    let text = args.get(0).to_string(scope)?.to_rust_string_lossy(scope);
    let weight = if args.get(1).is_undefined() { 1.0 } else { args.get(1).number_value(scope)? };
    if !weight.is_finite() { throw_type_error(scope, "The provided float value is non-finite."); return None; }
    let source = if method == "addFromUri" { resolve_url(scope, &text).unwrap_or_default() } else { format!("data:application/xml,{}", url::form_urlencoded::byte_serialize(text.as_bytes()).collect::<String>().replace('+', "%20")) };
    let grammar = new_instance(scope, "SpeechGrammar")?;
    let (source, weight) = (text_value(scope, &source), v8::Number::new(scope, f64::from(weight as f32)));
    set_bulk_value(scope, grammar, "SpeechGrammar::src", source);
    set_bulk_value(scope, grammar, "SpeechGrammar::weight", weight.into());
    let key = v8::Integer::new_from_unsigned(scope, length).to_string(scope)?;
    this.define_own_property(scope, key.into(), grammar.into(), v8::PropertyAttribute::READ_ONLY)?;
    let length = v8::Integer::new_from_unsigned(scope, length + 1);
    set_bulk_value(scope, this, "SpeechGrammarList::length", length.into());
    Some(v8::undefined(scope).into())
}
