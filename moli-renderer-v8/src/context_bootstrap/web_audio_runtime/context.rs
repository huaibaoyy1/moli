//! 音频上下文的状态切换、离线渲染流程、输出设备与解码入口。
//!
//! 渲染不占用真实音频设备：实时上下文只记录状态，离线上下文在微任务里推进到暂停点或结束。

use super::*;
use crate::context_bootstrap::bulk_surface::{bulk_value, set_bulk_value};
use crate::context_bootstrap::constructors::data_objects::new_instance;
use crate::webidl::{Context, WebIdlError, WebIdlErrorKind, convert};

/// 离线上下文是否已经开始渲染。
const RENDER_STARTED: &str = "__moliOfflineAudioRenderStarted";
/// `startRendering()` 返回的 Promise 的 resolver。
const RENDER_RESOLVER: &str = "__moliOfflineAudioRenderResolver";
/// 尚未到达的暂停点，每项为 `[帧, resolver]`。
const SUSPENSIONS: &str = "__moliOfflineAudioSuspensions";
const EVENT_CONTEXT: &str = "__moliAudioEventContext";
const EVENT_TYPE: &str = "__moliAudioEventType";
const RENDER_QUANTUM: f64 = 128.0;

fn state<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>) -> String {
    get_private_value(scope, context, AUDIO_CONTEXT_STATE_SLOT).map(|state| state.to_rust_string_lossy(scope)).unwrap_or_default()
}

/// 写入状态，不派发事件。
fn store_state<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, state: &'static str) {
    let state = v8str(scope, state).into();
    set_private_value(scope, context, AUDIO_CONTEXT_STATE_SLOT, state);
}

/// 切换状态；`statechange` 在下一个微任务派发。
fn set_state<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, state: &'static str) {
    store_state(scope, context, state);
    queue_event(scope, context, "statechange");
}

fn queue_event<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, event_type: &'static str) {
    let payload = v8::Object::new(scope);
    let event_type = v8str(scope, event_type).into();
    set_private_value(scope, payload, EVENT_CONTEXT, context.into());
    set_private_value(scope, payload, EVENT_TYPE, event_type);
    queue_step(scope, payload, dispatch_queued_event);
}

/// 把一个步骤排进微任务；`data` 作为回调数据传入。
fn queue_step<'s>(scope: &mut v8::PinScope<'s, '_>, data: v8::Local<'s, v8::Object>, step: impl v8::MapFnTo<v8::FunctionCallback>) {
    if let Some(callback) = v8::Function::builder(step).data(data.into()).build(scope) { scope.enqueue_microtask(callback); }
}

fn dispatch_queued_event<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(payload) = v8::Local::<v8::Object>::try_from(args.data()) else { return };
    let Some(context) = web_audio_object_slot(scope, payload, EVENT_CONTEXT) else { return };
    let Some(event_type) = get_private_value(scope, payload, EVENT_TYPE).map(|value| value.to_rust_string_lossy(scope)) else { return };
    let Some(realm) = context.get_creation_context(scope) else { return };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let Some(event) = construct_original_event(scope, &event_type) else { return };
    mark_event_trusted(scope, event);
    let listeners = if web_api_interfaces::OfflineAudioContext::is_instance(scope, context) { OFFLINE_AUDIO_LISTENERS_SLOT } else { AUDIO_CONTEXT_LISTENERS_SLOT };
    let _ = dispatch_simple_event_target_event(scope, context, listeners, &event_type, event);
}

fn reject<'s>(scope: &mut v8::PinScope<'s, '_>, rv: &mut v8::ReturnValue<'s, v8::Value>, name: &str, message: &str) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return };
    let error = new_dom_exception_value(scope, message, name);
    let _ = resolver.reject(scope, error);
    rv.set(resolver.get_promise(scope).into());
}

fn resolve_undefined<'s>(scope: &mut v8::PinScope<'s, '_>, rv: &mut v8::ReturnValue<'s, v8::Value>) {
    if let Some(promise) = resolved_undefined_promise(scope) { rv.set(promise.into()); }
}

/// 确认接收者是实时上下文且尚未关闭；不满足时抛出或返回拒绝的 Promise，并返回 `None`。
fn open_context<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, rv: &mut v8::ReturnValue<'s, v8::Value>, action: &str) -> Option<v8::Local<'s, v8::Object>> {
    let context = args.this();
    if !web_api_interfaces::AudioContext::is_instance(scope, context) { throw_type_error(scope, "Illegal invocation"); return None; }
    if state(scope, context) != "closed" { return Some(context); }
    reject(scope, rv, "InvalidStateError", &format!("Cannot {action} a closed AudioContext."));
    None
}

pub(super) fn close_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(context) = open_context(scope, &args, &mut rv, "close") else { return };
    release_audio_worklet_modules(scope, context);
    set_state(scope, context, "closed");
    resolve_undefined(scope, &mut rv);
}

pub(super) fn resume_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(context) = open_context(scope, &args, &mut rv, "resume") else { return };
    if state(scope, context) != "running" { set_state(scope, context, "running"); }
    resolve_undefined(scope, &mut rv);
}

pub(super) fn suspend_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(context) = open_context(scope, &args, &mut rv, "suspend") else { return };
    if state(scope, context) != "suspended" { set_state(scope, context, "suspended"); }
    resolve_undefined(scope, &mut rv);
}

/// `getOutputTimestamp()`：没有真实输出设备，两个时间都为 0。
pub(super) fn output_timestamp_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::AudioContext::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let timestamp = v8::Object::new(scope);
    for name in ["contextTime", "performanceTime"] {
        let (name, zero) = (v8str(scope, name), v8::Number::new(scope, 0.0));
        let _ = timestamp.create_data_property(scope, name.into(), zero.into());
    }
    rv.set(timestamp.into());
}

/// `setSinkId(id | {type: 'none'})`：只有默认设备与静音输出可用，其他设备号视为不存在。
pub(super) fn set_sink_id_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::AudioContext::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let silent = match requested_silent_sink(scope, args.get(0)) {
        Ok(silent) => silent,
        Err(error) => { webidl::throw_error(scope, &error); return; }
    };
    let id = if silent { String::new() } else { args.get(0).to_rust_string_lossy(scope) };
    let Some(context) = open_context(scope, &args, &mut rv, "proceed setSinkId on") else { return };
    if !id.is_empty() {
        reject(scope, &mut rv, "NotFoundError", &format!("AudioContext.setSinkId(): failed: the device {id} is not found."));
        return;
    }
    let current_silent = bulk_value(scope, context, "AudioContext::sinkId").is_some_and(|sink| sink.is_object());
    if current_silent != silent {
        let sink = if silent { new_instance(scope, "AudioSinkInfo").map(Into::into) } else { Some(v8::String::empty(scope).into()) };
        if let Some(sink) = sink { set_bulk_value(scope, context, "AudioContext::sinkId", sink); }
        queue_event(scope, context, "sinkchange");
    }
    resolve_undefined(scope, &mut rv);
}

/// 参数是否为 `AudioSinkOptions`；返回 `false` 表示按设备号字符串处理。
fn requested_silent_sink<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Result<bool, WebIdlError> {
    if value.is_null_or_undefined() { return Err(WebIdlError::custom_message("The provided value is not of type 'AudioSinkOptions'.")); }
    let Ok(options) = v8::Local::<v8::Object>::try_from(value) else {
        convert::<webidl::DomString>(scope, value, Context::argument("", 1))?;
        return Ok(false);
    };
    let context = Context::member("AudioSinkOptions", "type");
    let kind = options.get(scope, v8str(scope, "type").into()).ok_or_else(|| WebIdlError::pending_exception(context))?;
    if kind.is_undefined() { return Err(WebIdlError::missing_required(context)); }
    let kind = convert::<webidl::DomString>(scope, kind, context)?.0;
    if kind == "none" { return Ok(true); }
    Err(WebIdlError::new(context, WebIdlErrorKind::InvalidEnum { kind: "AudioSinkType", value: kind }))
}

/// `AudioSinkInfo.type`：目前唯一的取值是 `none`。
pub(in crate::context_bootstrap) fn sink_type_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::AudioSinkInfo::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(v8str(scope, "none").into());
}

/// `decodeAudioData(buffer[, success[, error]])`：分离输入缓冲区后报告解码失败。
///
/// shortcut: 不内置音频解码器，合法的音频文件也按无法解码处理；页面依赖解码结果时再接入。
pub(super) fn decode_audio_data_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !require_base_audio_context(scope, args.this()) { return; }
    let Ok(buffer) = v8::Local::<v8::ArrayBuffer>::try_from(args.get(0)) else { throw_type_error(scope, "parameter 1 is not of type 'ArrayBuffer'."); return };
    if let Some(message) = webidl::fixed_buffer_error(args.get(0), "ArrayBuffer") { throw_type_error(scope, &message); return; }
    for index in 1..3 {
        let callback = args.get(index);
        if !callback.is_null_or_undefined() && !callback.is_function() { throw_type_error(scope, &format!("parameter {} is not of type 'Function'.", index + 1)); return; }
    }
    if buffer.was_detached() { reject(scope, &mut rv, "DataCloneError", "Cannot decode detached ArrayBuffer"); return; }
    let _ = buffer.detach(None);
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return };
    rv.set(resolver.get_promise(scope).into());
    let error = new_dom_exception_value(scope, "Unable to decode audio data", "EncodingError");
    let _ = resolver.reject(scope, error);
    if let Ok(callback) = v8::Local::<v8::Function>::try_from(args.get(2)) {
        // 错误回调与 Promise 的反应一样在微任务里执行。
        let callback = v8::Array::new_with_elements(scope, &[callback.into(), error]);
        queue_step(scope, callback.into(), report_decode_error);
    }
}

fn report_decode_error<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(payload) = v8::Local::<v8::Array>::try_from(args.data()) else { return };
    let (Some(callback), Some(error)) = (payload.get_index(scope, 0), payload.get_index(scope, 1)) else { return };
    let Ok(callback) = v8::Local::<v8::Function>::try_from(callback) else { return };
    let receiver = v8::undefined(scope).into();
    let _ = crate::script_execution::call_function(scope, callback, receiver, &[error]);
}

fn offline_number<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, slot: &'static str, default: f64) -> f64 {
    web_audio_number_slot(scope, context, slot).unwrap_or(default)
}

fn render_started<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>) -> bool {
    get_private_value(scope, context, RENDER_STARTED).is_some()
}

/// `OfflineAudioContext.startRendering()`。
pub(super) fn start_rendering_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let context = args.this();
    if !web_api_interfaces::OfflineAudioContext::is_instance(scope, context) { throw_type_error(scope, "Illegal invocation"); return; }
    let error = if state(scope, context) == "closed" { Some("cannot call startRendering on an OfflineAudioContext in a stopped state.") }
        else if render_started(scope, context) { Some("cannot startRendering when an OfflineAudioContext is running") }
        else { None };
    if let Some(error) = error { throw_dom_exception(scope, "InvalidStateError", 11, error); return; }
    let Some(realm) = context.get_creation_context(scope) else { return };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return };
    let started = v8::Boolean::new(scope, true).into();
    set_private_value(scope, context, RENDER_STARTED, started);
    set_private_value(scope, context, RENDER_RESOLVER, resolver.into());
    store_state(scope, context, "running");
    queue_step(scope, context, begin_render);
    rv.set(resolver.get_promise(scope).into());
}

/// 渲染线程启动：先通知状态变化，再推进渲染。多等一个微任务，页面在同一轮里排的微任务先执行。
fn begin_render<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(context) = v8::Local::<v8::Object>::try_from(args.data()) else { return };
    queue_event(scope, context, "statechange");
    queue_step(scope, context, advance_render);
}

/// 推进离线渲染：遇到暂停点就停下并兑现对应的 `suspend()`，否则完成渲染。
fn advance_render<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(context) = v8::Local::<v8::Object>::try_from(args.data()) else { return };
    let Some(realm) = context.get_creation_context(scope) else { return };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let sample_rate = offline_number(scope, context, OFFLINE_AUDIO_SAMPLE_RATE_SLOT, 44_100.0);
    let mut pending = suspensions(scope, context);
    pending.sort_by(|left, right| left.0.total_cmp(&right.0));
    if pending.is_empty() { finish_render(scope, context, sample_rate); return; }
    let (frame, resolver) = pending.remove(0);
    store_suspensions(scope, context, &pending);
    set_web_audio_number_slot(scope, context, AUDIO_CONTEXT_CURRENT_TIME_SLOT, frame / sample_rate);
    store_state(scope, context, "suspended");
    let _ = resolver.resolve(scope, v8::undefined(scope).into());
    queue_event(scope, context, "statechange");
}

fn finish_render<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, sample_rate: f64) {
    let length = offline_number(scope, context, OFFLINE_AUDIO_LENGTH_SLOT, 44_100.0);
    let channels = offline_number(scope, context, OFFLINE_AUDIO_CHANNEL_COUNT_SLOT, 1.0);
    let native = crate::audio_rendering::for_object(scope, context);
    let has_input = graph::prepare_offline_render(scope, context, length / sample_rate) && native;
    let buffer = build_audio_buffer(scope, channels as usize, length as usize, sample_rate, has_input);
    if native { mark_context_compressors_rendered(scope, context); }
    // 渲染按整块推进，结束时间落在块边界上。
    set_web_audio_number_slot(scope, context, AUDIO_CONTEXT_CURRENT_TIME_SLOT, (length / RENDER_QUANTUM).ceil() * RENDER_QUANTUM / sample_rate);
    store_state(scope, context, "closed");
    if let Some(event) = events::audio::new_offline_audio_completion_event(scope, buffer) {
        let _ = dispatch_simple_event_target_event(scope, context, OFFLINE_AUDIO_LISTENERS_SLOT, "complete", event);
    }
    if let Some(resolver) = web_audio_object_slot(scope, context, RENDER_RESOLVER) {
        // SAFETY: 该私有槽只由 `start_rendering_callback` 写入原生 resolver。
        let resolver = unsafe { v8::Local::<v8::PromiseResolver>::cast_unchecked(resolver) };
        let _ = resolver.resolve(scope, buffer.into());
    }
    queue_event(scope, context, "statechange");
}

fn suspensions<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>) -> Vec<(f64, v8::Local<'s, v8::PromiseResolver>)> {
    let Some(entries) = web_audio_array_slot(scope, context, SUSPENSIONS) else { return Vec::new() };
    (0..entries.length()).filter_map(|index| {
        let entry = v8::Local::<v8::Array>::try_from(entries.get_index(scope, index)?).ok()?;
        let frame = entry.get_index(scope, 0)?.number_value(scope)?;
        let resolver = v8::Local::<v8::Object>::try_from(entry.get_index(scope, 1)?).ok()?;
        // SAFETY: 列表只由 `store_suspensions` 写入原生 resolver，不对页面公开。
        let resolver = unsafe { v8::Local::<v8::PromiseResolver>::cast_unchecked(resolver) };
        Some((frame, resolver))
    }).collect()
}

fn store_suspensions<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, pending: &[(f64, v8::Local<'s, v8::PromiseResolver>)]) {
    let mut entries: Vec<v8::Local<v8::Value>> = Vec::with_capacity(pending.len());
    for (frame, resolver) in pending {
        let frame = v8::Number::new(scope, *frame).into();
        entries.push(v8::Array::new_with_elements(scope, &[frame, (*resolver).into()]).into());
    }
    let entries = v8::Array::new_with_elements(scope, &entries);
    set_private_value(scope, context, SUSPENSIONS, entries.into());
}

/// `OfflineAudioContext.suspend(time)`：时间向上取整到渲染块边界，到达时兑现。
pub(super) fn offline_suspend_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let context = args.this();
    if !web_api_interfaces::OfflineAudioContext::is_instance(scope, context) { throw_type_error(scope, "Illegal invocation"); return; }
    let time = match convert::<webidl::Double>(scope, args.get(0), Context::argument("", 1)) {
        Ok(time) => time.0,
        Err(error) => { webidl::throw_error(scope, &error); return; }
    };
    let sample_rate = offline_number(scope, context, OFFLINE_AUDIO_SAMPLE_RATE_SLOT, 44_100.0);
    let length = offline_number(scope, context, OFFLINE_AUDIO_LENGTH_SLOT, 44_100.0);
    let frame = (time * sample_rate / RENDER_QUANTUM).ceil() * RENDER_QUANTUM;
    let mut pending = suspensions(scope, context);
    let error = if state(scope, context) == "closed" { Some("the rendering is already finished".to_owned()) }
        else if time < 0.0 { Some(format!("negative suspend time ({time}) is not allowed")) }
        else if time * sample_rate >= length { Some(format!("cannot schedule a suspend at {time} seconds because it is greater than or equal to the total render duration of {length} frames ({} seconds)", length / sample_rate)) }
        else if pending.iter().any(|(existing, _)| *existing == frame) { Some(format!("cannot schedule more than one suspend at frame {frame} ({} seconds)", frame / sample_rate)) }
        else { None };
    if let Some(error) = error { throw_dom_exception(scope, "InvalidStateError", 11, &error); return; }
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return };
    pending.push((frame, resolver));
    store_suspensions(scope, context, &pending);
    rv.set(resolver.get_promise(scope).into());
}

/// `OfflineAudioContext.resume()`：从暂停点继续渲染。
pub(super) fn offline_resume_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let context = args.this();
    if !web_api_interfaces::OfflineAudioContext::is_instance(scope, context) { throw_type_error(scope, "Illegal invocation"); return; }
    let state = state(scope, context);
    if state == "closed" || !render_started(scope, context) {
        throw_dom_exception(scope, "InvalidStateError", 11, "cannot resume an offline context that has not started");
        return;
    }
    if state == "suspended" {
        store_state(scope, context, "running");
        queue_step(scope, context, begin_render);
    }
    resolve_undefined(scope, &mut rv);
}
