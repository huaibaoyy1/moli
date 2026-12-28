//! WebCodecs 四个编解码器的状态机：参数校验、排队、事件与报错和 Chrome 一致。
//!
//! shortcut: 没有编解码器, 输入排队后直接丢弃、不产生输出; 页面需要编解码结果时接入编解码库。

use super::signatures::{Member, NO, NULL};
use super::*;

type Object<'s> = v8::Local<'s, v8::Object>;
type Any<'s> = v8::Local<'s, v8::Value>;

const QUANTIZER: Type = Type::EnforceRange("unsigned short", 0.0, 65_535.0);
const ENCODE_OPTIONS: &[Member] = &[
    ("VideoEncoderEncodeOptions", "av1", Type::Dictionary("VideoEncoderEncodeOptionsForAv1", &[("VideoEncoderEncodeOptionsForAv1", "quantizer", QUANTIZER, NULL)]), NULL),
    ("VideoEncoderEncodeOptions", "avc", Type::Dictionary("VideoEncoderEncodeOptionsForAvc", &[("VideoEncoderEncodeOptionsForAvc", "quantizer", QUANTIZER, NULL)]), NULL),
    ("VideoEncoderEncodeOptions", "keyFrame", Type::Boolean, NO),
    ("VideoEncoderEncodeOptions", "vp9", Type::Dictionary("VideoEncoderEncodeOptionsForVp9", &[("VideoEncoderEncodeOptionsForVp9", "quantizer", QUANTIZER, NULL)]), NULL),
];

/// 是否由本模块处理。
pub(super) fn handles(interface: &str) -> bool {
    matches!(interface, "AudioDecoder" | "AudioEncoder" | "VideoDecoder" | "VideoEncoder")
}

fn get<'s>(scope: &mut v8::PinScope<'s, '_>, codec: Object<'s>, interface: &str, name: &str) -> Option<Any<'s>> {
    bulk_value(scope, codec, &format!("{interface}::{name}")).filter(|value| !value.is_null_or_undefined())
}

fn set<'s>(scope: &mut v8::PinScope<'s, '_>, codec: Object<'s>, interface: &str, name: &str, value: Any<'s>) {
    set_bulk_value(scope, codec, &format!("{interface}::{name}"), value);
}

fn flag<'s>(scope: &mut v8::PinScope<'s, '_>, codec: Object<'s>, interface: &str, name: &str) -> bool {
    get(scope, codec, interface, name).is_some_and(|value| value.is_true())
}

fn set_flag<'s>(scope: &mut v8::PinScope<'s, '_>, codec: Object<'s>, interface: &str, name: &str, value: bool) {
    let value = v8::Boolean::new(scope, value).into();
    set(scope, codec, interface, name, value);
}

fn set_state<'s>(scope: &mut v8::PinScope<'s, '_>, codec: Object<'s>, interface: &str, state: &str) {
    let state = text_value(scope, state);
    set(scope, codec, interface, "state", state);
}

fn queue_name(interface: &str) -> &'static str {
    if interface.ends_with("Encoder") { "encodeQueueSize" } else { "decodeQueueSize" }
}

fn set_queue<'s>(scope: &mut v8::PinScope<'s, '_>, codec: Object<'s>, interface: &str, size: u32) {
    let size = v8::Integer::new_from_unsigned(scope, size).into();
    set(scope, codec, interface, queue_name(interface), size);
}

/// 新建对象的初始状态。
pub(super) fn initialize<'s>(scope: &mut v8::PinScope<'s, '_>, codec: Object<'s>, interface: &str) {
    set_state(scope, codec, interface, "unconfigured");
    set_queue(scope, codec, interface, 0);
}

/// 状态不允许调用时抛 `InvalidStateError` 并返回 `None`；`configured` 表示还要求已配置。
fn require_state<'s>(scope: &mut v8::PinScope<'s, '_>, codec: Object<'s>, interface: &str, method: &str, configured: bool) -> Option<()> {
    let state = get(scope, codec, interface, "state")?.to_rust_string_lossy(scope);
    let kind = match state.as_str() { "closed" => "a closed", "unconfigured" if configured => "an unconfigured", _ => return Some(()) };
    throw_dom_exception_value(scope, &format!("Cannot call '{method}' on {kind} codec."), "InvalidStateError");
    None
}

/// 编解码器的方法；出错时异常已抛出并返回 `None`。
pub(super) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str, method: &str) -> Option<Any<'s>> {
    let codec = args.this();
    match method {
        "configure" => configure(scope, args, interface)?,
        "encode" | "decode" => submit(scope, args, interface, method)?,
        "flush" => return flush(scope, codec, interface),
        "reset" | "close" => {
            require_state(scope, codec, interface, method, false)?;
            let reason = crate::context_bootstrap::new_dom_exception_value(scope, &format!("Aborted due to {method}()"), "AbortError");
            stop(scope, codec, interface, if method == "close" { "closed" } else { "unconfigured" }, reason);
        }
        _ => return None,
    }
    Some(v8::undefined(scope).into())
}

fn configure<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str) -> Option<()> {
    let codec = args.this();
    let checked = crate::context_bootstrap::webcodecs_support::check(scope, args, interface)?;
    // 解码器的报错写成 'decode'，是 Chrome 的原文。
    require_state(scope, codec, interface, if interface.ends_with("Encoder") { "configure" } else { "decode" }, false)?;
    set_state(scope, codec, interface, "configured");
    set_flag(scope, codec, interface, "needsKey", true);
    let name = text_value(scope, &checked.codec);
    set(scope, codec, interface, "codec", name);
    // 不支持的配置先进入已配置状态，随后在任务里报错并关闭。
    let failure = match checked.failure {
        Some((name, message)) => crate::context_bootstrap::new_dom_exception_value(scope, &message, name),
        None => v8::null(scope).into(),
    };
    set(scope, codec, interface, "failure", failure);
    if !failure.is_null() { schedule(scope, codec, interface); }
    Some(())
}

/// 提交一帧或一块数据。
fn submit<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str, method: &str) -> Option<()> {
    if !require_arguments(scope, args, 1) { return None; }
    let expected = match interface { "VideoEncoder" => "VideoFrame", "AudioEncoder" => "AudioData", "VideoDecoder" => "EncodedVideoChunk", _ => "EncodedAudioChunk" };
    let input = v8::Local::<v8::Object>::try_from(args.get(0)).ok().filter(|input| moli_webapi_declare::implements_interface(scope, *input, expected));
    let Some(input) = input else { throw_type_error(scope, &format!("parameter 1 is not of type '{expected}'.")); return None; };
    if interface == "VideoEncoder" {
        let options = dictionary_object(scope, args.get(1), "VideoEncoderEncodeOptions")?;
        signatures::read_members(scope, options, ENCODE_OPTIONS)?;
    }
    let codec = args.this();
    require_state(scope, codec, interface, method, true)?;
    let closed = match interface { "VideoEncoder" => video_frame::is_closed(scope, input), "AudioEncoder" => audio_data::is_closed(scope, input), _ => false };
    if closed { throw_type_error(scope, "Cannot encode closed input."); return None; }
    if method == "decode" && flag(scope, codec, interface, "needsKey") {
        require_key(scope, codec, interface, expected, input)?;
        set_flag(scope, codec, interface, "needsKey", false);
    }
    let size = get(scope, codec, interface, queue_name(interface)).and_then(|size| size.uint32_value(scope)).unwrap_or(0);
    set_queue(scope, codec, interface, size + 1);
    set_flag(scope, codec, interface, "dequeue", true);
    schedule(scope, codec, interface);
    Some(())
}

/// 配置或 `flush()` 之后的第一块必须是关键帧。
fn require_key<'s>(scope: &mut v8::PinScope<'s, '_>, codec: Object<'s>, interface: &str, chunk: &str, input: Object<'s>) -> Option<()> {
    const NEEDS_KEY: &str = "A key frame is required after configure() or flush().";
    let is_key = bulk_value(scope, input, &format!("{chunk}::type"))?.to_rust_string_lossy(scope) == "key";
    let message = if interface == "AudioDecoder" {
        if is_key { return Some(()); }
        // Chrome 在这里没有正文。
        "Failed to execute 'decode' on 'AudioDecoder'".to_owned()
    } else if !is_key {
        NEEDS_KEY.to_owned()
    } else {
        let data = bulk_value(scope, input, &format!("{chunk}::data"))?;
        let bytes = crate::blob::buffer_source_bytes_from_value(scope, data)?;
        let name = get(scope, codec, interface, "codec").map(|name| name.to_rust_string_lossy(scope)).unwrap_or_default();
        if starts_with_key_frame(&name, &bytes) { return Some(()); }
        format!("An EncodedVideoChunk was marked as type `key` but wasn't a key frame. {NEEDS_KEY}")
    };
    throw_dom_exception_value(scope, &message, "DataError");
    None
}

/// 按码流头判断关键帧；只认 VP8 与 VP9，其他编码视为关键帧。
fn starts_with_key_frame(codec: &str, bytes: &[u8]) -> bool {
    if codec.starts_with("vp8") { return bytes.len() >= 10 && bytes[0] & 1 == 0 && bytes[3..6] == [0x9d, 0x01, 0x2a]; }
    if !codec.starts_with("vp09") { return true; }
    let Some(first) = bytes.first() else { return false };
    // 帧标记 2 位、档次 2 位（档次 3 多一个保留位）、复用标记、帧类型。
    let shift = if first & 0x30 == 0x30 { 1 } else { 0 };
    first >> 6 == 2 && (first << shift) & 0x0c == 0
}

fn flush<'s>(scope: &mut v8::PinScope<'s, '_>, codec: Object<'s>, interface: &str) -> Option<Any<'s>> {
    require_state(scope, codec, interface, "flush", true)?;
    set_flag(scope, codec, interface, "needsKey", true);
    let resolver = v8::PromiseResolver::new(scope)?;
    let waiting = match get(scope, codec, interface, "flushes").and_then(|list| v8::Local::<v8::Array>::try_from(list).ok()) {
        Some(list) => list,
        None => { let list = v8::Array::new(scope, 0); set(scope, codec, interface, "flushes", list.into()); list }
    };
    let index = waiting.length();
    let _ = waiting.set_own_index(scope, index, resolver.into());
    schedule(scope, codec, interface);
    Some(resolver.get_promise(scope).into())
}

/// 取出并清空等待中的 `flush()`。
fn take_flushes<'s>(scope: &mut v8::PinScope<'s, '_>, codec: Object<'s>, interface: &str) -> Vec<v8::Local<'s, v8::PromiseResolver>> {
    let Some(list) = get(scope, codec, interface, "flushes").and_then(|list| v8::Local::<v8::Array>::try_from(list).ok()) else { return Vec::new() };
    let null = v8::null(scope).into();
    set(scope, codec, interface, "flushes", null);
    (0..list.length()).filter_map(|index| list.get_index(scope, index).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()))
        // SAFETY: 该列表是私有槽，只由 `flush()` 写入自己创建的 PromiseResolver。
        .map(|object| unsafe { v8::Local::<v8::PromiseResolver>::cast_unchecked(object) })
        .collect()
}

/// 放弃排队的工作并进入 `state`；等待中的 `flush()` 以 `reason` 拒绝。
fn stop<'s>(scope: &mut v8::PinScope<'s, '_>, codec: Object<'s>, interface: &str, state: &str, reason: Any<'s>) {
    set_state(scope, codec, interface, state);
    set_queue(scope, codec, interface, 0);
    let null = v8::null(scope).into();
    set(scope, codec, interface, "failure", null);
    for resolver in take_flushes(scope, codec, interface) { let _ = resolver.reject(scope, reason); }
    if flag(scope, codec, interface, "dequeue") { schedule(scope, codec, interface); }
}

/// 排一个处理任务；已有未执行的任务时不重复排。
fn schedule<'s>(scope: &mut v8::PinScope<'s, '_>, codec: Object<'s>, interface: &str) {
    if flag(scope, codec, interface, "scheduled") { return; }
    let name = text_value(scope, interface);
    let data = v8::Array::new_with_elements(scope, &[codec.into(), name]);
    let Some(callback) = v8::Function::builder(process).data(data.into()).build(scope) else { return };
    if crate::context_bootstrap::window_members::scheduler::queue_task(scope, callback, 0) { set_flag(scope, codec, interface, "scheduled", true); }
}

/// 处理一批排队的输入：先报告失败，再派发一次 `dequeue`，最后兑现等待中的 `flush()`。
fn process<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    let Ok(data) = v8::Local::<v8::Array>::try_from(args.data()) else { return };
    let Some(codec) = data.get_index(scope, 0).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()) else { return };
    let Some(interface) = data.get_index(scope, 1).map(|value| value.to_rust_string_lossy(scope)) else { return };
    let failure = get(scope, codec, &interface, "failure");
    if let Some(failure) = failure {
        // 此时任务标记仍在，`stop()` 不会再排一个任务。
        stop(scope, codec, &interface, "closed", failure);
        if let Some(callback) = get(scope, codec, &interface, "error")
            && let Err(error) = observable::call_callback(scope, callback, &[failure]) { observable::report(scope, error); }
    }
    set_flag(scope, codec, &interface, "scheduled", false);
    set_queue(scope, codec, &interface, 0);
    let flushes = take_flushes(scope, codec, &interface);
    if flag(scope, codec, &interface, "dequeue") {
        set_flag(scope, codec, &interface, "dequeue", false);
        if let Some(event) = simple_event(scope, "dequeue", false) {
            crate::context_bootstrap::media_queries::dispatch_simple_event_target_event(scope, codec, LISTENERS_SLOT, "dequeue", event);
        }
    }
    let undefined = v8::undefined(scope).into();
    for resolver in flushes { let _ = resolver.resolve(scope, undefined); }
}
