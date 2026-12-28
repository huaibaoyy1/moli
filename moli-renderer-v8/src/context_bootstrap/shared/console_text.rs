//! `console` 参数转文字时网页能观察到的步骤，与 Chrome 156 一致；结果不使用。
//!
//! 只编入正式包：带调试协议的构建挂着 V8 调试器，它已按同样的规则转换，再转一次会变成两遍。

use std::pin::pin;

/// 数组累计元素上限，超过后放弃该参数。
const ARRAY_LIMIT: u32 = 10_000;
/// 数组嵌套上限，防止网页构造的深层数组耗尽原生栈。
const DEPTH_LIMIT: usize = 200;

/// 按 Chrome 的次序转换 `method` 的参数；标签转换抛出的异常保持待处理，其余异常吞掉。
///
/// 要在 V8 自带的 `console` 方法之后调用：`%s`、`%d` 对应的参数已由它转换过。
///
/// shortcut: `%s` 换入的文字里再含格式符时不继续解析, 需要时改为读取 V8 格式化后的参数。
pub(crate) fn observe_console_arguments<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) {
    if !(0..args.length()).any(|index| args.get(index).is_object() || args.get(index).is_symbol()) {
        return;
    }
    let first = match method {
        "count" | "countReset" | "time" | "timeEnd" | "timeStamp" | "profile" | "profileEnd" | "timeLog" => {
            let label = args.get(0);
            if (!label.is_undefined() && label.to_string(scope).is_none()) || method != "timeLog" {
                return;
            }
            1
        }
        "assert" => 1,
        "context" => return,
        _ => 0,
    };
    let formats = matches!(method, "debug" | "error" | "info" | "log" | "warn" | "trace" | "group" | "groupCollapsed" | "assert");
    let converted = if formats { converted_by_format(scope, args, first) } else { Vec::new() };
    for index in first..args.length() {
        let value = args.get(index);
        if converted.contains(&index) || !value.is_object() {
            continue;
        }
        if !observe_argument(scope, value) {
            return;
        }
    }
}

/// 转换一个参数并吞掉异常；脚本正被终止时返回 `false`。
fn observe_argument<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> bool {
    let try_catch = pin!(v8::TryCatch::new(scope));
    let mut scope = try_catch.init();
    let mut limit = ARRAY_LIMIT;
    let _ = append(&mut scope, value, &mut Vec::new(), &mut limit);
    if scope.is_execution_terminating() {
        let _ = scope.rethrow();
        return false;
    }
    true
}

/// 格式串里 `%s`、`%d`、`%i`、`%f` 占用的参数下标。
fn converted_by_format<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, first: i32) -> Vec<i32> {
    let format = args.get(first);
    if !format.is_string() {
        return Vec::new();
    }
    let format = format.to_rust_string_lossy(scope);
    let mut converted = Vec::new();
    let mut next = first + 1;
    let mut chars = format.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '%' {
            continue;
        }
        match chars.peek() {
            Some('s' | 'd' | 'i' | 'f') => converted.push(next),
            Some('c' | 'o' | 'O' | '_') => {}
            _ => continue,
        }
        next += 1;
        chars.next();
    }
    converted
}

/// 转换一个值；网页代码抛错或超出上限时返回 `None`，该参数到此为止。
fn append<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, visited: &mut Vec<v8::Local<'s, v8::Array>>, limit: &mut u32) -> Option<()> {
    if !value.is_object() || value.is_proxy() || value.is_string_object() || value.is_number_object() || value.is_boolean_object() || value.is_symbol_object() || value.is_big_int_object() {
        return Some(());
    }
    if let Ok(array) = v8::Local::<v8::Array>::try_from(value) {
        if visited.iter().any(|seen| seen.strict_equals(array.into())) {
            return Some(());
        }
        let length = array.length();
        if length > *limit || visited.len() >= DEPTH_LIMIT {
            return None;
        }
        *limit -= length;
        visited.push(array);
        for index in 0..length {
            let item = array.get_index(scope, index)?;
            append(scope, item, visited, limit)?;
        }
        visited.pop();
        return Some(());
    }
    if value.is_date() || value.is_function() || value.is_native_error() || value.is_reg_exp() {
        return value.to_string(scope).map(|_| ());
    }
    let object = v8::Local::<v8::Object>::try_from(value).ok()?;
    let tag = v8::Symbol::get_to_string_tag(scope);
    object.get(scope, tag.into()).map(|_| ())
}
