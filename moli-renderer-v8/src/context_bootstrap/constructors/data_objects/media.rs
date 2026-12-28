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

/// 覆盖轨道列表并同步 `active`。
pub(in crate::context_bootstrap) fn set_stream_tracks<'s>(scope: &mut v8::PinScope<'s, '_>, stream: v8::Local<'s, v8::Object>, tracks: &[v8::Local<'s, v8::Object>]) {
    let active = tracks.iter().any(|track| track_text(scope, *track, "readyState") == "live");
    let (tracks, active) = (object_array(scope, tracks), v8::Boolean::new(scope, active));
    set_bulk_value(scope, stream, TRACKS, tracks.into());
    set_bulk_value(scope, stream, "MediaStream::active", active.into());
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

/// 创建实时、未静音的媒体轨道。
fn new_media_stream_track<'s>(scope: &mut v8::PinScope<'s, '_>, kind: &'static str, label: &'static str) -> Option<v8::Local<'s, v8::Object>> {
    let id = text_value(scope, &crate::context_bootstrap::crypto::random_uuid().ok()?);
    let track = new_instance(scope, "MediaStreamTrack")?;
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
    let copy = new_media_stream_track(scope, "", "")?;
    for key in ["kind", "label", "readyState", "contentHint", "enabled", "muted"] {
        let key = format!("MediaStreamTrack::{key}");
        if let Some(value) = bulk_value(scope, track, &key) { set_bulk_value(scope, copy, &key, value); }
    }
    Some(copy)
}

/// `MediaStreamTrack` 的 `clone()` 与 `stop()`；停止后 `readyState` 为 `ended`，不派发 `ended` 事件。
pub(super) fn call_track<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    if method == "clone" { return clone_track(scope, args.this()).map(Into::into); }
    let ended = v8str(scope, "ended").into();
    set_bulk_value(scope, args.this(), "MediaStreamTrack::readyState", ended);
    Some(v8::undefined(scope).into())
}

/// 创建接收端的远端轨道：尚未收到媒体，保持静音；`id` 缺省时随机生成。
pub(in crate::context_bootstrap) fn new_remote_track<'s>(scope: &mut v8::PinScope<'s, '_>, video: bool, id: Option<&str>) -> Option<v8::Local<'s, v8::Object>> {
    let (kind, label) = if video { ("video", "remote video") } else { ("audio", "remote audio") };
    let track = new_media_stream_track(scope, kind, label)?;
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
pub(in crate::context_bootstrap) fn new_audio_destination_stream<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<v8::Local<'s, v8::Object>> {
    let track = new_media_stream_track(scope, "audio", "MediaStreamAudioDestinationNode")?;
    let stream = new_interface_object(scope, "MediaStream")?;
    initialize_stream(scope, stream, &[track])?;
    Some(stream)
}

/// 流中是否有音频轨道。
pub(in crate::context_bootstrap) fn has_audio_track<'s>(scope: &mut v8::PinScope<'s, '_>, stream: v8::Local<'s, v8::Object>) -> bool {
    stream_tracks(scope, stream).into_iter().any(|track| track_text(scope, track, "kind") == "audio")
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
pub(super) fn artwork_list<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<v8::Local<'s, v8::Array>> {
    let mut images = Vec::new();
    for value in iterable_values(scope, value, "")? {
        let source = dictionary_object(scope, value, "MediaImage")?;
        let mut texts = [String::new(), String::new(), String::new()];
        let mut has_source = false;
        if let Some(source) = source {
            for (index, name) in ["sizes", "src", "type"].into_iter().enumerate() {
                let Some(value) = member(scope, source, name)? else { continue };
                texts[index] = value.to_string(scope)?.to_rust_string_lossy(scope);
                has_source |= name == "src";
            }
        }
        if !has_source { throw_type_error(scope, "Failed to read the 'src' property from 'MediaImage': Required member is undefined."); return None; }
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
        if let Some(value) = member(scope, options, "artwork")? { artwork = Some(artwork_list(scope, value)?); }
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
