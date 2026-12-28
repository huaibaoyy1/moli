//! `MediaRecorder`：状态机、码率换算与事件顺序和 Chrome 一致。
//!
//! shortcut: 没有编码器，数据块只含容器头与空的簇，没有画面和声音; 页面需要真实录制内容时接入编码器。

use super::*;

const RECORDER_LIST: &str = "MediaRecorder::active";
const GENERATION: &str = "MediaRecorder::generation";
const HEADER_SENT: &str = "MediaRecorder::headerSent";
const TIMESLICE: &str = "MediaRecorder::timeslice";

/// 按成员名读取录制器保存的文本。
fn text<'s>(scope: &mut v8::PinScope<'s, '_>, recorder: v8::Local<'s, v8::Object>, key: &str) -> String {
    bulk_value(scope, recorder, key).map(|value| value.to_rust_string_lossy(scope)).unwrap_or_default()
}

fn set_text<'s>(scope: &mut v8::PinScope<'s, '_>, recorder: v8::Local<'s, v8::Object>, key: &str, value: &str) {
    let value = text_value(scope, value);
    set_bulk_value(scope, recorder, key, value);
}

fn state<'s>(scope: &mut v8::PinScope<'s, '_>, recorder: v8::Local<'s, v8::Object>) -> String {
    text(scope, recorder, "MediaRecorder::state")
}

fn stream_of<'s>(scope: &mut v8::PinScope<'s, '_>, recorder: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    bulk_value(scope, recorder, "MediaRecorder::stream").and_then(|stream| v8::Local::<v8::Object>::try_from(stream).ok())
}

/// `new MediaRecorder(stream, options)`；参数或类型不受支持时抛错并返回 `None`。
pub(super) fn construct<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    const OPTIONS: &str = "MediaRecorderOptions";
    let stream = v8::Local::<v8::Object>::try_from(args.get(0)).ok().filter(|stream| web_api_interfaces::MediaStream::is_instance(scope, *stream));
    let Some(stream) = stream else { throw_type_error(scope, "parameter 1 is not of type 'MediaStream'."); return None };
    let options = dictionary_object(scope, args.get(1), OPTIONS)?;
    let mut read = |name: &'static str, kind: Kind| match options { Some(options) => read_member(scope, options, OPTIONS, name, kind), None => Some(None) };
    let mode = read("audioBitrateMode", Kind::Enum("BitrateMode", &["constant", "variable"]))?;
    let audio = read("audioBitsPerSecond", Kind::UnsignedLong)?;
    let total = read("bitsPerSecond", Kind::UnsignedLong)?;
    let mime_type = read("mimeType", Kind::Text)?;
    let video = read("videoBitsPerSecond", Kind::UnsignedLong)?;
    let mime_type = mime_type.map(|value| value.to_rust_string_lossy(scope)).unwrap_or_default();
    let configured = crate::fingerprint_profile::media_type_value(scope, &mime_type, "mediaRecorder").and_then(|value| value.as_bool());
    if !configured.unwrap_or_else(|| moli_web_mime::is_media_recorder_type_supported(&mime_type)) {
        throw_dom_exception_value(scope, &format!("Failed to initialize native MediaRecorder the type provided ({mime_type}) is not supported."), "NotSupportedError");
        return None;
    }
    let mut number = |value: Option<v8::Local<'s, v8::Value>>, default: f64| value.and_then(|value| value.number_value(scope)).unwrap_or(default);
    let (mut audio, mut video) = (number(audio, 128_000.0), number(video, 2_500_000.0));
    // 总码率优先：音频取十分之一并限制在 Opus 的范围内，其余给视频。
    if let Some(total) = total.is_some().then(|| number(total, 0.0)) {
        audio = (total / 10.0).trunc().clamp(5_000.0, 510_000.0);
        video = (total - audio).max(75_000.0);
    }
    let this = args.this();
    initialize_instance(scope, this, "MediaRecorder");
    set_bulk_value(scope, this, "MediaRecorder::stream", stream.into());
    set_text(scope, this, "MediaRecorder::mimeType", &mime_type);
    set_text(scope, this, "MediaRecorder::state", "inactive");
    let mode = mode.unwrap_or_else(|| v8str(scope, "variable").into());
    set_bulk_value(scope, this, "MediaRecorder::audioBitrateMode", mode);
    for (key, value) in [("MediaRecorder::audioBitsPerSecond", audio), ("MediaRecorder::videoBitsPerSecond", video)] {
        let value = v8::Number::new(scope, value).into();
        set_bulk_value(scope, this, key, value);
    }
    Some(())
}

/// 录制器的方法；状态不符时抛 `InvalidStateError` 并返回 `None`。
pub(super) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let this = args.this();
    let current = state(scope, this);
    let invalid = if method == "start" { current != "inactive" } else { current == "inactive" && method != "stop" };
    if method == "start" && !invalid {
        let stream = stream_of(scope, this)?;
        if media::stream_tracks(scope, stream).is_empty() {
            // 缺少空格是 Chrome 的原文。
            throw_dom_exception_value(scope, "The MediaRecorder cannot start becausethere are no audio or video tracks available.", "NotSupportedError");
            return None;
        }
        let timeslice = if args.get(0).is_undefined() { None } else { Some(args.get(0).int32_value(scope)?.max(0)) };
        let timeslice = timeslice.map_or_else(|| v8::null(scope).into(), |value| v8::Integer::new(scope, value).into());
        set_bulk_value(scope, this, TIMESLICE, timeslice);
        let generation = generation(scope, this) + 1;
        let generation = v8::Integer::new(scope, generation).into();
        set_bulk_value(scope, this, GENERATION, generation);
        let unsent = v8::Boolean::new(scope, false).into();
        set_bulk_value(scope, this, HEADER_SENT, unsent);
        set_text(scope, this, "MediaRecorder::state", "recording");
        remember(scope, this);
        queue(scope, this, Task::Start, 0);
        finish_if_tracks_ended(scope, this);
    }
    if invalid {
        throw_dom_exception_value(scope, &format!("The MediaRecorder's state is '{current}'."), "InvalidStateError");
        return None;
    }
    match method {
        "pause" if current == "recording" => { set_text(scope, this, "MediaRecorder::state", "paused"); queue(scope, this, Task::Pause, 0); }
        "resume" if current == "paused" => { set_text(scope, this, "MediaRecorder::state", "recording"); queue(scope, this, Task::Resume, 0); }
        "requestData" => queue(scope, this, Task::Data, 0),
        "stop" if current != "inactive" => finish(scope, this),
        _ => {}
    }
    Some(v8::undefined(scope).into())
}

/// 录制任务的种类，作为任务数据中的编号。
#[derive(Clone, Copy, PartialEq)]
enum Task { Start, Pause, Resume, Data, Slice, Stop }

const TASKS: [Task; 6] = [Task::Start, Task::Pause, Task::Resume, Task::Data, Task::Slice, Task::Stop];

/// 第几次录制；重新开始后，上一次留下的分段任务不再生效。
fn generation<'s>(scope: &mut v8::PinScope<'s, '_>, recorder: v8::Local<'s, v8::Object>) -> i32 {
    bulk_value(scope, recorder, GENERATION).and_then(|value| value.int32_value(scope)).unwrap_or(0)
}

fn queue<'s>(scope: &mut v8::PinScope<'s, '_>, recorder: v8::Local<'s, v8::Object>, task: Task, delay_ms: u64) {
    let Some(host) = context_host_ptr_from_global_bridge(scope) else { return };
    let generation = generation(scope, recorder);
    let (kind, generation) = (v8::Integer::new(scope, task as i32).into(), v8::Integer::new(scope, generation).into());
    let data = v8::Array::new_with_elements(scope, &[recorder.into(), kind, generation]);
    if let Some(callback) = v8::Function::builder(run_task).data(data.into()).build(scope) {
        unsafe { &mut *host }.queue_internal_task_after(scope, callback, delay_ms);
    }
}

fn run_task<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    let Ok(data) = v8::Local::<v8::Array>::try_from(args.data()) else { return };
    let Some(recorder) = data.get_index(scope, 0).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()) else { return };
    let mut number = |index: u32| data.get_index(scope, index).and_then(|value| value.int32_value(scope)).unwrap_or(-1);
    let (kind, expected) = (number(1), number(2));
    let Some(task) = TASKS.into_iter().find(|task| *task as i32 == kind) else { return };
    match task {
        Task::Start => {
            choose_mime_type(scope, recorder);
            emit(scope, recorder, "start");
            schedule_slice(scope, recorder);
        }
        Task::Pause => emit(scope, recorder, "pause"),
        Task::Resume => emit(scope, recorder, "resume"),
        Task::Data => emit_data(scope, recorder),
        Task::Slice => {
            if generation(scope, recorder) != expected || state(scope, recorder) == "inactive" { return; }
            if state(scope, recorder) == "recording" { emit_data(scope, recorder); }
            schedule_slice(scope, recorder);
        }
        Task::Stop => {
            emit_data(scope, recorder);
            emit(scope, recorder, "stop");
        }
    }
}

/// 传入了分段时长时安排下一次数据事件。
fn schedule_slice<'s>(scope: &mut v8::PinScope<'s, '_>, recorder: v8::Local<'s, v8::Object>) {
    let slice = bulk_value(scope, recorder, TIMESLICE).filter(|value| value.is_int32()).and_then(|value| value.uint32_value(scope));
    if let Some(slice) = slice { queue(scope, recorder, Task::Slice, u64::from(slice.max(1))); }
}

/// 没有指定类型时，开始录制后按轨道种类给出实际类型。
fn choose_mime_type<'s>(scope: &mut v8::PinScope<'s, '_>, recorder: v8::Local<'s, v8::Object>) {
    if !text(scope, recorder, "MediaRecorder::mimeType").is_empty() { return; }
    let Some(stream) = stream_of(scope, recorder) else { return };
    let (audio, video) = (media::has_audio_track(scope, stream), media::has_video_track(scope, stream));
    let chosen = match (audio, video) { (true, true) => "video/webm;codecs=vp8,opus", (false, true) => "video/webm;codecs=vp8", _ => "audio/webm;codecs=opus" };
    set_text(scope, recorder, "MediaRecorder::mimeType", chosen);
}

fn emit<'s>(scope: &mut v8::PinScope<'s, '_>, recorder: v8::Local<'s, v8::Object>, event_type: &str) {
    if let Some(event) = simple_event(scope, event_type, false) {
        crate::context_bootstrap::media_queries::dispatch_simple_event_target_event(scope, recorder, LISTENERS_SLOT, event_type, event);
    }
}

/// 派发一次 `dataavailable`：第一块带容器头，之后每块是一个空的簇。
fn emit_data<'s>(scope: &mut v8::PinScope<'s, '_>, recorder: v8::Local<'s, v8::Object>) {
    let mime_type = text(scope, recorder, "MediaRecorder::mimeType");
    let first = !bulk_value(scope, recorder, HEADER_SENT).is_some_and(|value| value.is_true());
    let sent = v8::Boolean::new(scope, true).into();
    set_bulk_value(scope, recorder, HEADER_SENT, sent);
    let now = moli_v8_platform::current_clock().map_or_else(moli_time::unix_epoch_millis, |clock| clock.now_epoch_millis());
    let Some(blob) = crate::blob::build_blob_object(scope, container_bytes(&mime_type, first), mime_type) else { return };
    if let Some(event) = crate::context_bootstrap::events::new_trusted_blob_event(scope, "dataavailable", blob, now) {
        crate::context_bootstrap::media_queries::dispatch_simple_event_target_event(scope, recorder, LISTENERS_SLOT, "dataavailable", event);
    }
}

/// 一块数据的字节：MP4 用 `ftyp`/`free` 盒，WebM 与 Matroska 用 EBML 头加不定长 Segment，之后是空 Cluster。
fn container_bytes(mime_type: &str, first: bool) -> Vec<u8> {
    if mime_type.split(';').next().is_some_and(|essence| essence.trim().ends_with("/mp4")) {
        return if first { b"\x00\x00\x00\x18ftypisom\x00\x00\x02\x00isomiso2".to_vec() } else { b"\x00\x00\x00\x08free".to_vec() };
    }
    // Cluster { Timecode 0 }
    const CLUSTER: &[u8] = b"\x1f\x43\xb6\x75\x83\xe7\x81\x00";
    if !first { return CLUSTER.to_vec(); }
    let document: &[u8] = if mime_type.starts_with("video/x-matroska") { b"matroska" } else { b"webm" };
    let mut fields = b"\x42\x86\x81\x01\x42\xf7\x81\x01\x42\xf2\x81\x04\x42\xf3\x81\x08\x42\x82".to_vec();
    fields.push(0x80 | document.len() as u8);
    fields.extend_from_slice(document);
    fields.extend_from_slice(b"\x42\x87\x81\x04\x42\x85\x81\x02");
    let mut bytes = b"\x1a\x45\xdf\xa3".to_vec();
    bytes.push(0x80 | fields.len() as u8);
    bytes.extend(fields);
    bytes.extend_from_slice(b"\x18\x53\x80\x67\x01\xff\xff\xff\xff\xff\xff\xff");
    bytes.extend_from_slice(CLUSTER);
    bytes
}

/// 立即变为 `inactive`，随后依次派发最后一块数据与 `stop`。
fn finish<'s>(scope: &mut v8::PinScope<'s, '_>, recorder: v8::Local<'s, v8::Object>) {
    set_text(scope, recorder, "MediaRecorder::state", "inactive");
    queue(scope, recorder, Task::Stop, 0);
}

fn recorders<'s>(scope: &mut v8::PinScope<'s, '_>) -> Vec<v8::Local<'s, v8::Object>> {
    let global = scope.get_current_context().global(scope);
    let Some(list) = bulk_value(scope, global, RECORDER_LIST).and_then(|list| v8::Local::<v8::Array>::try_from(list).ok()) else { return Vec::new() };
    let mut active = Vec::new();
    for index in 0..list.length() {
        let recorder = list.get_index(scope, index).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok());
        if let Some(recorder) = recorder && state(scope, recorder) != "inactive" { active.push(recorder); }
    }
    active
}

/// 登记正在录制的对象；已停止的在这里一并移除。
fn remember<'s>(scope: &mut v8::PinScope<'s, '_>, recorder: v8::Local<'s, v8::Object>) {
    let mut active = recorders(scope);
    if !active.iter().any(|known| known.strict_equals(recorder.into())) { active.push(recorder); }
    let values = active.into_iter().map(Into::into).collect::<Vec<v8::Local<v8::Value>>>();
    let list = v8::Array::new_with_elements(scope, &values);
    let global = scope.get_current_context().global(scope);
    set_bulk_value(scope, global, RECORDER_LIST, list.into());
}

fn finish_if_tracks_ended<'s>(scope: &mut v8::PinScope<'s, '_>, recorder: v8::Local<'s, v8::Object>) {
    if let Some(stream) = stream_of(scope, recorder) && !media::stream_is_active(scope, stream) { finish(scope, recorder); }
}

/// 轨道停止后调用：全部轨道都结束的录制自动停止。
pub(super) fn tracks_changed(scope: &mut v8::PinScope<'_, '_>) {
    for recorder in recorders(scope) { finish_if_tracks_ended(scope, recorder); }
}

#[cfg(test)]
mod tests {
    use super::container_bytes;

    #[test]
    fn container_header_lengths_match_their_contents() {
        for mime_type in ["video/webm;codecs=vp8", "video/x-matroska"] {
            let bytes = container_bytes(mime_type, true);
            let length = usize::from(bytes[4] & 0x7f);
            assert_eq!(&bytes[..4], b"\x1a\x45\xdf\xa3");
            assert_eq!(&bytes[5 + length..9 + length], b"\x18\x53\x80\x67");
        }
        let bytes = container_bytes("video/mp4", true);
        assert_eq!(usize::from(bytes[3]), bytes.len());
    }
}
