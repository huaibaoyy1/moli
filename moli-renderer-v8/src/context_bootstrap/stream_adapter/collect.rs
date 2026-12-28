//! 把可读流全部读进内存的原生算法，供 `Request`/`Response` 的正文方法使用。
//!
//! 全程走内部读请求，不经过 `getReader`、`TextDecoder` 等页面可以改写的成员，也不留下内部脚本的堆栈帧。

use super::*;

const STREAM: u32 = 0;
const ON_CHUNK: u32 = 1;
const ON_FINISH: u32 = 2;
const CHUNKS: u32 = 3;
const PHASE: u32 = 4;
const REQUEST: u32 = 5;

/// 没有进行中的同步读取；数据到达后要另起一次读取。
const WAITING: i32 = 0;
/// 正在 `pump` 的循环里等同步结果。
const READING: i32 = 1;
/// 循环里已同步拿到一块数据，应继续读。
const GOT_CHUNK: i32 = 2;
const FINISHED: i32 = 3;

type State<'s> = v8::Local<'s, v8::Array>;

/// 锁定 `stream` 并读到结束；流已被锁定或内部对象创建失败时返回 false，此时不会调用任何回调。
///
/// 每读到一块 `Uint8Array` 就在微任务里调用一次 `on_chunk`，因此不会在本函数返回前或页面的 `enqueue()` 里执行；结束时调用一次 `on_finish`：成功传完整的 `ArrayBuffer`，
/// 失败传 `undefined` 与原因。读完后流保持锁定，与 Chrome 一致。
pub(crate) fn collect_readable_stream<'s>(scope: &mut v8::PinScope<'s, '_>, stream: v8::Local<'s, v8::Object>, on_chunk: Option<v8::Local<'s, v8::Function>>, on_finish: v8::Local<'s, v8::Function>) -> bool {
    if readable_stream_locked(scope, stream) { return false; }
    let undefined: v8::Local<v8::Value> = v8::undefined(scope).into();
    let chunks = v8::Map::new(scope);
    let phase = v8::Integer::new(scope, WAITING);
    let state = v8::Array::new_with_elements(scope, &[stream.into(), on_chunk.map_or(undefined, Into::into), on_finish.into(), chunks.into(), phase.into(), undefined]);
    let data = state.into();
    let (Some(chunk), Some(close), Some(error)) = (
        v8::Function::builder(chunk_steps).data(data).build(scope),
        v8::Function::builder(close_steps).data(data).build(scope),
        v8::Function::builder(error_steps).data(data).build(scope),
    ) else { return false };
    let request = new_internal_read_request(scope, chunk, close, error);
    let _ = state.set_own_index(scope, REQUEST, request.into());
    if !lock_readable_stream(scope, stream) { return false; }
    pump(scope, state);
    true
}

fn phase(scope: &mut v8::PinScope<'_, '_>, state: State<'_>) -> i32 {
    state.get_index(scope, PHASE).and_then(|value| value.int32_value(scope)).unwrap_or(FINISHED)
}

fn set_phase(scope: &mut v8::PinScope<'_, '_>, state: State<'_>, phase: i32) {
    let phase = v8::Integer::new(scope, phase);
    let _ = state.set_own_index(scope, PHASE, phase.into());
}

fn object_at<'s>(scope: &mut v8::PinScope<'s, '_>, state: State<'s>, index: u32) -> Option<v8::Local<'s, v8::Object>> {
    state.get_index(scope, index).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

fn callback_state<'s>(args: &v8::FunctionCallbackArguments<'s>) -> Option<State<'s>> { State::try_from(args.data()).ok() }

/// 循环读取，直到数据需要等待或流结束；用循环而非递归，避免大量排队数据块耗尽栈。
fn pump<'s>(scope: &mut v8::PinScope<'s, '_>, state: State<'s>) {
    let (Some(stream), Some(request)) = (object_at(scope, state, STREAM), object_at(scope, state, REQUEST)) else { return };
    loop {
        set_phase(scope, state, READING);
        if perform_read_from_stream(scope, stream, request) { maybe_pull_stream(scope, stream); }
        match phase(scope, state) {
            GOT_CHUNK => {}
            READING => return set_phase(scope, state, WAITING),
            _ => return,
        }
    }
}

fn chunk_steps<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(state) = callback_state(&args) else { return };
    let phase = phase(scope, state);
    if phase == FINISHED { return; }
    // 分离的缓冲区与非 Uint8Array 一样算读取失败。
    let bytes = v8::Local::<v8::Uint8Array>::try_from(args.get(0)).ok().filter(|chunk| !chunk.buffer(scope).is_some_and(|buffer| buffer.was_detached())).map(|chunk| {
        let mut bytes = vec![0; chunk.byte_length()];
        chunk.copy_contents(&mut bytes);
        bytes
    });
    let Some(bytes) = bytes else {
        let error = moli_v8_util::type_error(scope, v8str(scope, "ReadableStream body chunks must be Uint8Array"));
        return finish(scope, state, Err(error));
    };
    if let Some(chunks) = object_at(scope, state, CHUNKS).and_then(|value| v8::Local::<v8::Map>::try_from(value).ok()) {
        let store = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
        let buffer = v8::ArrayBuffer::with_backing_store(scope, &store);
        let index = v8::Integer::new_from_unsigned(scope, chunks.size() as u32);
        let _ = chunks.set(scope, index.into(), buffer.into());
    }
    if object_at(scope, state, ON_CHUNK).is_some() {
        // 逐块接收方可能正持有自己的状态，等当前调用全部退出后再通知，之后才读下一块。
        let data = v8::Array::new_with_elements(scope, &[state.into(), args.get(0)]);
        if let Some(deliver) = v8::Function::builder(deliver_callback).data(data.into()).build(scope) { scope.enqueue_microtask(deliver); }
        return;
    }
    if phase == READING { return set_phase(scope, state, GOT_CHUNK); }
    // 此刻可能还在页面的 enqueue() 里，下一次读取放到微任务，避免重入。
    if let Some(next) = v8::Function::builder(pump_callback).data(state.into()).build(scope) { scope.enqueue_microtask(next); }
}

fn deliver_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(data) = callback_state(&args) else { return };
    let (Some(state), Some(chunk)) = (data.get_index(scope, 0).and_then(|value| State::try_from(value).ok()), data.get_index(scope, 1)) else { return };
    if phase(scope, state) == FINISHED { return; }
    let Some(on_chunk) = object_at(scope, state, ON_CHUNK).and_then(|value| v8::Local::<v8::Function>::try_from(value).ok()) else { return };
    let undefined = v8::undefined(scope).into();
    if on_chunk.call(scope, undefined, &[chunk]).is_some() { pump(scope, state); }
}

fn pump_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if let Some(state) = callback_state(&args) && phase(scope, state) == WAITING { pump(scope, state); }
}

fn close_steps<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(state) = callback_state(&args) else { return };
    let mut bytes = Vec::new();
    if let Some(chunks) = object_at(scope, state, CHUNKS).and_then(|value| v8::Local::<v8::Map>::try_from(value).ok()) {
        // as_array 依次是键、值，值在奇数位。
        let entries = chunks.as_array(scope);
        for index in (1..entries.length()).step_by(2) {
            let Some(buffer) = entries.get_index(scope, index).and_then(|value| v8::Local::<v8::ArrayBuffer>::try_from(value).ok()) else { continue };
            bytes.extend(buffer.get_backing_store().iter().map(|byte| byte.get()));
        }
    }
    let store = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
    let buffer = v8::ArrayBuffer::with_backing_store(scope, &store);
    finish(scope, state, Ok(buffer.into()));
}

fn error_steps<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if let Some(state) = callback_state(&args) { finish(scope, state, Err(args.get(0))); }
}

fn finish<'s>(scope: &mut v8::PinScope<'s, '_>, state: State<'s>, result: Result<v8::Local<'s, v8::Value>, v8::Local<'s, v8::Value>>) {
    if phase(scope, state) == FINISHED { return; }
    set_phase(scope, state, FINISHED);
    let Some(on_finish) = object_at(scope, state, ON_FINISH).and_then(|value| v8::Local::<v8::Function>::try_from(value).ok()) else { return };
    let undefined: v8::Local<v8::Value> = v8::undefined(scope).into();
    let _ = match result {
        Ok(buffer) => on_finish.call(scope, undefined, &[buffer]),
        Err(reason) => on_finish.call(scope, undefined, &[undefined, reason]),
    };
}
