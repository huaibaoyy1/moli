// Copyright 2026 the Moli authors. MIT license.

//! 开发版 exe 的逐步日志入口。需要用 `build-v8-trace.yml` 编译的 V8 静态库，正式构建不启用。

use std::ffi::{CStr, CString, c_char};

use crate::Value;

unsafe extern "C" {
  fn moli_step_trace_configure(prefix: *const c_char, filter: *const c_char);
  fn moli_step_trace_native(fields: *const c_char, length: usize);
  fn moli_step_trace_describe(value: *const Value, full: bool) -> *mut c_char;
  fn moli_step_trace_free(text: *mut c_char);
  fn moli_step_trace_pause(delta: i32);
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

/// 用逐步日志的格式描述一个值，同一对象编号相同。`value` 是当前 isolate 中仍有效的句柄地址；
/// `full` 为真时，长文字、数组、普通对象与像素的完整内容另写一条 `data` 记录。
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
