/// 一次回调的轻量快照，避免原生回调按值消费`FunctionCallbackArguments`后无法记录返回值。
pub struct Context { interface: String, operation: String, callback: String, receiver: String, args: String, source: String }

fn summary<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> String {
    if value.is_string() { return value.to_rust_string_lossy(scope).chars().take(256).collect(); }
    if value.is_number() { return value.number_value(scope).map(|number| number.to_string()).unwrap_or_else(|| "number".to_owned()); }
    if value.is_undefined() { return "undefined".to_owned(); }
    if value.is_null() { return "null".to_owned(); }
    if value.is_boolean() { return if value.is_true() { "true" } else { "false" }.to_owned(); }
    if value.is_function() { return "function".to_owned(); }
    if let Ok(array) = v8::Local::<v8::Array>::try_from(value) {
        let length = array.length().min(8);
        let mut items = Vec::with_capacity(length as usize);
        for index in 0..length { let key: v8::Local<'s, v8::Value> = v8::Number::new(scope, index as f64).into(); items.push(array.get(scope, key).map(|item| summary(scope, item)).unwrap_or_else(|| "<missing>".to_owned())); }
        let items = items.join(",");
        return format!("Array[len={},items=[{}]]", array.length(), items);
    }
    if let Ok(object) = v8::Local::<v8::Object>::try_from(value) {
        let constructor = object.get_constructor_name().to_rust_string_lossy(scope);
        if constructor == "MediaQueryList" {
            let media = v8::String::new(scope, "media").and_then(|key| object.get(scope, key.into())).map(|value| summary(scope, value)).unwrap_or_else(|| "unknown".to_owned());
            let matches = v8::String::new(scope, "matches").and_then(|key| object.get(scope, key.into())).map(|value| summary(scope, value)).unwrap_or_else(|| "unknown".to_owned());
            return format!("MediaQueryList{{media:{media},matches:{matches}}}");
        }
        return format!("{constructor}{{}}");
    }
    "other".to_owned()
}

/// 获取当前调用来源。无来源返回空，避免记录原生初始化内部调用。
fn call_source(scope: &mut v8::PinScope<'_, '_>) -> String {
    let mode = moli_trace::webidl_trace_stack_mode();
    if mode == "off" { String::new() } else { let limit = if mode == "full" { 32 } else { 1 }; v8::StackTrace::current_stack_trace(scope, limit).map(|stack| (0..stack.get_frame_count()).filter_map(|index| stack.get_frame(scope, index)).filter_map(|frame| { let name = frame.get_function_name(scope).map(|text| text.to_rust_string_lossy(scope)).unwrap_or_default(); let url = frame.get_script_name_or_source_url(scope).map(|text| text.to_rust_string_lossy(scope)).unwrap_or_default(); if url.is_empty() { let line = frame.get_line_number(); let column = frame.get_column(); if line == 1 && column <= 12 { Some(format!("{}@console://anonymous:{}:{}", name, line, column)) } else { None } } else { Some(format!("{}@{}:{}:{}", name, url, frame.get_line_number(), frame.get_column())) } }).collect::<Vec<_>>().join("|")).unwrap_or_default() }
}

/// 手写回调只摘要基础值或类型，避免触发用户属性、代理或参数转换。
#[cfg(debug_assertions)]
fn shallow_summary<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> String {
    if value.is_number() { return value.number_value(scope).expect("numeric value").to_string(); }
    if value.is_string() { return "string".to_owned(); }
    if value.is_undefined() { return "undefined".to_owned(); }
    if value.is_null() { return "null".to_owned(); }
    if value.is_boolean() { return value.is_true().to_string(); }
    if value.is_symbol() { return "symbol".to_owned(); }
    if value.is_function() { return "function".to_owned(); }
    if value.is_array() { return "array".to_owned(); }
    if value.is_object() { return "object".to_owned(); }
    "other".to_owned()
}

/// 采集原生手写入口的来源和参数；关闭 trace 或无来源时返回 None。
#[cfg(debug_assertions)]
pub(crate) fn capture_shallow<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str, operation: &str, callback: &str) -> Option<Context> {
    if !moli_trace::webidl_trace_enabled() { return None; }
    let source = call_source(scope);
    if source.is_empty() { return None; }
    Some(Context {
        interface: interface.to_owned(), operation: operation.to_owned(), callback: callback.to_owned(),
        receiver: if operation == "constructor" && !args.is_construct_call() { "call" } else { "object" }.to_owned(),
        args: (0..args.length()).map(|index| shallow_summary(scope, args.get(index))).collect::<Vec<_>>().join(","), source,
    })
}

/// 写入原生调用状态及返回值摘要，失败时不读取异常对象。
#[cfg(debug_assertions)]
pub(crate) fn finish_shallow<'s>(scope: &mut v8::PinScope<'s, '_>, context: Context, status: &str, result: Option<v8::Local<'s, v8::Value>>) {
    let value = result.map(|value| shallow_summary(scope, value)).unwrap_or_default();
    emit(context, status, &value);
}

/// 采集开启日志时的元数据；scope/args为当前原生调用，其他参数为静态身份，关闭时返回None且不读参数/栈；无日志错误，不改变正常回调流程。
pub fn capture<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str, operation: &str, callback: &str) -> Option<Context> {
    if !moli_trace::webidl_trace_enabled() { return None; }
    let kind = |value: v8::Local<'s, v8::Value>| { if value.is_undefined() { "undefined" } else if value.is_null() { "null" } else if value.is_boolean() { "boolean" } else if value.is_number() { "number" } else if value.is_string() { "string" } else if value.is_symbol() { "symbol" } else if value.is_function() { "function" } else if value.is_object() { "object" } else { "other" } };
    let source = call_source(scope);
    Some(Context { interface: interface.to_owned(), operation: operation.to_owned(), callback: callback.to_owned(), receiver: kind(args.this().into()).to_owned(), args: (0..args.length()).map(|index| summary(scope, args.get(index))).collect::<Vec<_>>().join(","), source })
}

/// 完成已开启的事件；context为空时不读result，返回空，无日志错误；scope/status/result属于同次同步调用，不执行页面维护。
pub fn finish<'s>(scope: &mut v8::PinScope<'s, '_>, context: Option<Context>, status: &str, result: v8::Local<'s, v8::Value>) {
    let Some(context) = context else { return; };
    let value = summary(scope, result);
    emit(context, status, &value);
}

fn emit(context: Context, status: &str, value: &str) {
    let operation = if context.interface.is_empty() { context.operation } else { format!("{}.{}", context.interface, context.operation) };
    moli_trace::webidl_trace_call("webidl", &operation, &context.callback, &context.receiver, &context.args, &context.source, status, value);
}
