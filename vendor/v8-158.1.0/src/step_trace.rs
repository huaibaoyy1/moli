// Copyright 2026 the Moli authors. MIT license.

//! 开发版 exe 的逐步日志入口。需要用 `build-v8-trace.yml` 编译的 V8 静态库，正式构建不启用。

use std::ffi::{CStr, CString, c_char};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::{FunctionCallbackInfo, Local, Name, Object, Value};

unsafe extern "C" {
  fn moli_step_trace_configure(prefix: *const c_char, filter: *const c_char);
  fn moli_step_trace_native(fields: *const c_char, length: usize);
  fn moli_step_trace_describe(value: *const Value, full: bool) -> *mut c_char;
  fn moli_step_trace_free(text: *mut c_char);
  fn moli_step_trace_pause(delta: i32);
  fn moli_step_trace_enter();
  fn moli_step_trace_claim() -> bool;
  fn moli_step_trace_leave(
    callback: *const c_char,
    length: usize,
    info: *const FunctionCallbackInfo,
    exception: *const Value,
  );
  fn moli_step_trace_property(
    access: *const c_char,
    holder: *const Object,
    name: *const Name,
    index: u32,
    value: *const Value,
  );
}

/// 打开函数进出日志；`filter` 非空时另外记录匹配函数内的每一步。
///
/// 必须在 V8 初始化之前调用一次。`prefix` 是日志文件路径前缀，每个 isolate 写一个
/// `<prefix>-NNN.jsonl`。参数含 NUL 时返回错误，不改变任何状态。
pub fn configure(
  prefix: &str,
  filter: &str,
) -> Result<(), std::ffi::NulError> {
  let prefix = CString::new(prefix)?;
  let filter = CString::new(filter)?;
  // 被优化的函数会内联调用方，日志中的函数名会错位；源码位置也要在编译时就保留。
  crate::V8::set_flags_from_string(
    "--trace --no-opt --no-maglev --no-sparkplug --no-enable-lazy-source-positions",
  );
  unsafe { moli_step_trace_configure(prefix.as_ptr(), filter.as_ptr()) };
  Ok(())
}

/// 把一次原生接口调用写进当前 isolate 的日志。`fields` 是已编码好的 JSON 成员，不含外层花括号。
pub fn write_native(fields: &str) {
  unsafe { moli_step_trace_native(fields.as_ptr().cast(), fields.len()) };
}

/// 暂停或恢复当前线程的记录，可嵌套；用于运行宿主自己的脚本。`true` 与 `false` 必须成对。
pub fn pause(on: bool) {
  unsafe { moli_step_trace_pause(if on { 1 } else { -1 }) };
}

static WATCHES_FUNCTIONS: AtomicBool = AtomicBool::new(false);

/// 让每个原生函数都经过日志：上层没有记录的，由本模块补记。必须在 V8 初始化之前调用。
pub fn watch_functions() {
  WATCHES_FUNCTIONS.store(true, Ordering::Relaxed);
}

#[inline(always)]
pub(crate) fn watches_functions() -> bool {
  WATCHES_FUNCTIONS.load(Ordering::Relaxed)
}

/// 原生函数开始执行；必须与 [`leave_function`] 成对。
pub(crate) fn enter_function() {
  unsafe { moli_step_trace_enter() };
}

/// 由上层声明“这次调用我来记录”。返回它是否由另一次原生调用在内部顺带发起，而不是网页写的操作。
pub fn claim_function() -> bool {
  unsafe { moli_step_trace_claim() }
}

/// 原生函数执行完毕；没有被上层声明过的调用在这里记录。`callback` 是 Rust 函数名，只在取不到 JS 函数名时使用。
pub(crate) fn leave_function(
  callback: &'static str,
  info: &FunctionCallbackInfo,
  exception: Option<Local<'_, Value>>,
) {
  let callback = callback.rsplit("::").next().unwrap_or(callback);
  let exception =
    exception.map_or(std::ptr::null(), |value| &raw const *value);
  unsafe {
    moli_step_trace_leave(
      callback.as_ptr().cast(),
      callback.len(),
      info,
      exception,
    )
  };
}

/// 记录由属性拦截器或原生数据属性处理的读写，例如 `style.color`、`dataset.x`、`list[0]`，它们不经过普通的接口函数。
/// `key` 为 `Ok(属性名)` 或 `Err(下标)`；`value` 是读到或写入的值。
pub(crate) fn property(
  access: &'static str,
  holder: Local<'_, Object>,
  key: Result<Local<'_, Name>, u32>,
  value: Local<'_, Value>,
) {
  let access = match access {
    "get" => c"get",
    "set" => c"set",
    _ => c"delete",
  };
  let (name, index) = match &key {
    Ok(name) => (&raw const **name, 0),
    Err(index) => (std::ptr::null(), *index),
  };
  unsafe {
    moli_step_trace_property(
      access.as_ptr(),
      &raw const *holder,
      name,
      index,
      &raw const *value,
    )
  };
}

/// 用逐步日志的格式描述一个值，同一对象编号相同。`value` 是当前 isolate 中仍有效的句柄地址；
/// 描述里省略的长文字、数组、普通对象与像素另写一条 `data` 记录；超过 4096 字或字节的只在 `full` 为真时写。
/// 返回的文字已按 JSON 字符串转义，因此不会丢掉空字符和不成对的代理字符。
pub fn describe(value: *const (), full: bool) -> String {
  unsafe {
    let text = moli_step_trace_describe(value.cast(), full);
    if text.is_null() {
      return String::new();
    }
    let result = CStr::from_ptr(text).to_string_lossy().into_owned();
    moli_step_trace_free(text);
    result
  }
}
