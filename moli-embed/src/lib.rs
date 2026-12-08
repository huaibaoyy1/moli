//! 为语言包装器提供同进程的 UTF-8 JSON 与不透明句柄边界，Core 对象只在 owner 线程使用。

#[cfg(debug_assertions)]
mod cpu_sample;
mod options;
#[cfg(debug_assertions)]
mod allocator_diagnostics;
mod owner;
mod control;
mod value;
mod completion;
mod reaper;

use std::{collections::HashMap, ffi::c_void, slice, sync::{Mutex, OnceLock, atomic::{AtomicU64, Ordering}}};

use anyhow::{Context, Result, ensure};
use serde_json::Value;

static ENGINES: OnceLock<Mutex<HashMap<u64, owner::Client>>> = OnceLock::new();
static NEXT_ENGINE: AtomicU64 = AtomicU64::new(1);
const MAX_REQUEST: usize = 32 * 1024 * 1024;

#[cfg(all(not(debug_assertions), feature = "memory-diagnostics"))]
compile_error!("memory-diagnostics is restricted to dev builds with debug_assertions");

/// ABI 返回的独占字节；data/len 只能交回 moli_buffer_free 一次，不得跨分配器释放。
#[repr(C)]
pub struct MoliBuffer {
    pub data: *mut u8,
    pub len: usize,
}

/// 无参数；返回 ABI 版本2；无错误，语言包装器须先核对，旧同步签名不得调用。
#[unsafe(no_mangle)]
pub extern "C" fn moli_abi_version() -> u32 { 2 }

/// 参数为完成回调、宿主context和错误输出；返回0表示接受，非0只返回错误buffer；成功启动通过回调给engine。
/// # Safety
/// error必须可写，回调/context须活到完成；回调可能早于本函数返回，不得阻塞或跨线程访问JS。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn moli_engine_new(done: Option<completion::Done>, context: *mut c_void, error: *mut MoliBuffer) -> i32 {
    if error.is_null() { return -1; }
    unsafe { error.write(MoliBuffer { data: std::ptr::null_mut(), len: 0 }); }
    let result = (|| {
        let done = done.context("completion callback is null")?;
        let id = NEXT_ENGINE.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1)).map_err(|_| anyhow::anyhow!("engine handles exhausted"))?;
        let mut registry = ENGINES.get_or_init(Mutex::default).lock().map_err(|_| anyhow::anyhow!("engine registry unavailable"))?;
        let client = owner::start(id, completion::Completion::new(done, context, id))?;
        registry.insert(id, client);
        Ok(())
    })();
    unsafe { submission_status(result, error) }
}

/// 参数为已退出engine；移除注册句柄，无返回/错误；只允许收尾线程在join后调用。
fn remove_engine(id: u64) {
    if let Some(registry) = ENGINES.get() { registry.lock().unwrap_or_else(|error| error.into_inner()).remove(&id); }
}

/// 参数为engine、JSON指针/长度、完成回调/context和错误输出；0表示已入队，业务结果由回调给出。
/// 非0无回调，错误buffer归宿主；不等待owner结果，不把Core对象传给宿主线程。
/// # Safety
/// request须可读len字节，error须可写且不别名request；回调/context活到完成，所有输出buffer须释放一次。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn moli_engine_submit(engine: u64, request: *const u8, len: usize, done: Option<completion::Done>, context: *mut c_void, error: *mut MoliBuffer) -> i32 {
    if error.is_null() { return -1; }
    unsafe { error.write(MoliBuffer { data: std::ptr::null_mut(), len: 0 }); }
    let result = (|| {
        let done = done.context("completion callback is null")?;
        ensure!(!request.is_null(), "request pointer is null");
        ensure!(len > 0 && len <= MAX_REQUEST, "request size must be between 1 and 33554432 bytes");
        let bytes = unsafe { slice::from_raw_parts(request, len) };
        let request: Value = serde_json::from_slice(bytes).context("invalid request JSON")?;
        dispatch(engine, request, done, context)
    })();
    unsafe { submission_status(result, error) }
}

/// 参数为提交结果及可写错误指针；成功返回0不写buffer，失败交出错误buffer；无业务完成通知。
/// # Safety
/// error须为已校验的独占可写指针，宿主必须释放非空输出一次。
unsafe fn submission_status(result: Result<()>, error: *mut MoliBuffer) -> i32 {
    match result { Ok(()) => 0, Err(failure) => { let (status, buffer) = completion::encode(Err(failure)); unsafe { error.write(buffer); } status } }
}

/// 参数为已拥有的JSON命令和完成函数/context；返回是否接受，拒绝前不创建完成权；回调不持注册锁。
fn dispatch(engine: u64, request: Value, done: completion::Done, context: *mut c_void) -> Result<()> {
    let registry = ENGINES.get_or_init(Mutex::default);
    let client = registry.lock().map_err(|_| anyhow::anyhow!("engine registry unavailable"))?.get(&engine).cloned();
    let client = client.context("engine is closed or unknown")?;
    #[cfg(debug_assertions)]
    if request.get("op").and_then(Value::as_str) == Some("runtimeStats") {
        ensure!(request.as_object().is_some_and(|request| request.len() == 1), "runtimeStats accepts only op");
        let engines = registry.lock().map_err(|_| anyhow::anyhow!("engine registry unavailable"))?.len();
        completion::Completion::new(done, context, engine).finish(Ok(serde_json::json!({"liveEngineHandles":engines,"registeredIsolates":moli_v8_platform::active_isolate_count(),"rustAllocations":allocator_diagnostics::snapshot()})));
        return Ok(());
    }
    #[cfg(debug_assertions)]
    if cpu_sample::accepts(&request) { return cpu_sample::dispatch(request, completion::Completion::new(done, context, engine)); }
    if request.get("op").and_then(Value::as_str) == Some("shutdownEngine") {
        ensure!(request.as_object().is_some_and(|request| request.len() == 1), "shutdownEngine accepts only op");
        return client.shutdown(completion::Completion::new(done, context, engine));
    }
    client.submit(request, completion::Completion::new(done, context, engine))
}

/// 参数为本库返回的 buffer；无返回值及错误，空buffer可传入；不得重复释放或修改其长度。
/// # Safety
/// 非空buffer须来自本库错误输出或完成回调且由调用方独占，禁止其他分配器地址。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn moli_buffer_free(buffer: MoliBuffer) {
    if !buffer.data.is_null() { unsafe { drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(buffer.data, buffer.len))); } }
}

#[cfg(test)]
mod control_bounds_tests {
    use super::*;
    /// ABI边界测试回调不得被拒绝提交调用；意外进入时立即释放buffer，避免测试自身泄漏。
    unsafe extern "C" fn ignored(_: *mut c_void, _: u64, _: i32, buffer: MoliBuffer) { unsafe { moli_buffer_free(buffer); } }
    /// 无参数；证明超界在构造JSON/创建完成权前拒绝；错误buffer由本库释放，不分配32MiB测试正文。
    #[test]
    fn oversized_json_rejected_before_dereference() {
        let mut error = MoliBuffer { data: std::ptr::null_mut(), len: 0 };
        let status = unsafe { moli_engine_submit(0, std::ptr::dangling::<u8>(), MAX_REQUEST+1, Some(ignored), std::ptr::null_mut(), &mut error) };
        assert_ne!(status,0); assert!(!error.data.is_null()); unsafe { moli_buffer_free(error); }
    }
}
