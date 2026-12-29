//! 开发版原生接口日志：整个模块只编译进 debug 构建，描述值时不执行网页代码。描述出的文字都已按 JSON 转义。

use crate::v8;

/// 一次回调的轻量快照，避免原生回调按值消费`FunctionCallbackArguments`后无法记录返回值。
pub struct Context { operation: String, access: &'static str, internal: bool, callback: String, by: &'static str, realm: String, receiver: String, args: Vec<String>, source: String }

thread_local! {
    /// 刚由 `webidlcalloriginal` 绕过接管进入原实现；分派返回后立即读取并清除。
    static FORWARDED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 正在执行的各层原生调用的来源位置，用来认出 Moli 内部顺带发起的调用。
    static RUNNING: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 登记当前原生调用来自 hook 内的 `webidlcalloriginal`，供 [`route`] 区分来源。
pub(crate) fn mark_forwarded() { FORWARDED.set(true); }

/// 标明结果由谁给出：`native` 为原实现，`huaibao-hook` 为接管函数，`huaibao-original` 为接管函数调回的原实现。
///
/// 必须在调试分派返回后立即调用；`patched` 为分派是否已由接管函数处理。
pub fn route(context: &mut Option<Context>, patched: bool) {
    let forwarded = FORWARDED.take();
    if let Some(context) = context { context.by = if patched { "huaibao-hook" } else if forwarded { "huaibao-original" } else { "native" }; }
}

/// 执行 `createFunction` 造出的函数，日志里标为 `huaibao-hook`；`name` 为该函数的名字。
pub fn invoke_created_function<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s>, name: &str, callback: impl for<'i> FnOnce(&mut v8::PinScope<'s, 'i>, v8::FunctionCallbackArguments<'s>, v8::ReturnValue<'s>)) {
    let mut context = capture(scope, &args, "", name, "createFunction", "call");
    if let Some(context) = &mut context { context.by = "huaibao-hook"; }
    v8::tc_scope!(let scope, scope);
    callback(scope, args, rv);
    let status = if !scope.can_continue() { "terminated" } else if scope.has_caught() { "threw" } else { "returned" };
    let value = scope.exception().unwrap_or_else(|| rv.get(scope));
    finish(scope, context, status, value);
    if scope.has_caught() { scope.rethrow(); }
}

/// 描述一个值，`full` 为真时特别长的内容也完整保存。逐步日志已打开时与其共用对象编号；否则只写基础值和对象类型，不读属性，避免触发 getter 或代理。
fn describe<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, full: bool) -> String {
    // 句柄在本次调用内有效，描述函数只在调用期间读取它。
    if let Some(text) = moli_trace::describe_value((&raw const *value).cast(), full) { return text; }
    moli_trace::escape_json(&describe_plain(scope, value))
}

/// 没有打开逐步日志时的描述，未转义。
fn describe_plain<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> String {
    if value.is_string() {
        let text = value.to_rust_string_lossy(scope);
        let short: String = text.chars().take(256).collect();
        return if short.len() < text.len() { format!("\"{short}…\" ({} chars)", text.encode_utf16().count()) } else { format!("\"{text}\"") };
    }
    if value.is_symbol() { return "Symbol".to_owned(); }
    if value.is_function() { return "function".to_owned(); }
    if let Ok(array) = v8::Local::<v8::Array>::try_from(value) { return format!("Array({})", array.length()); }
    if let Ok(object) = v8::Local::<v8::Object>::try_from(value) { return object.get_constructor_name().to_rust_string_lossy(scope); }
    value.to_rust_string_lossy(scope)
}

/// 把平台异常写成文字；不认识的异常返回 None。不得执行网页代码。
pub type ErrorText = for<'a, 's, 'i> fn(&'a mut v8::PinScope<'s, 'i>, v8::Local<'s, v8::Value>) -> Option<String>;

static ERROR_TEXT: std::sync::OnceLock<ErrorText> = std::sync::OnceLock::new();

/// 登记平台异常的写法。V8 不认识 `DOMException`，自己只能写出空文字。重复登记保留第一次。
pub fn set_error_text(text: ErrorText) { let _ = ERROR_TEXT.set(text); }

/// 描述已捕获的异常，形如 `TypeError: …`；由 V8 生成，不调用网页的 `toString`。
fn describe_error<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> String {
    if let Some(text) = ERROR_TEXT.get().and_then(|text| text(scope, value)) { return moli_trace::escape_json(&text); }
    let text = v8::Exception::create_message(scope, value).get(scope).to_rust_string_lossy(scope);
    moli_trace::escape_json(text.strip_prefix("Uncaught ").unwrap_or(&text))
}

/// 当前执行环境：全局对象类型加 V8 身份哈希，同一 iframe 或 Worker 内不变。
fn realm(scope: &mut v8::PinScope<'_, '_>) -> String {
    let global = scope.get_current_context().global(scope);
    let kind = global.get_constructor_name().to_rust_string_lossy(scope);
    format!("{kind}#{:x}", global.get_identity_hash())
}

/// 获取当前调用来源，形如 `函数@脚本:行:列`，多帧用 `|` 分隔。没有脚本名的 eval 代码写成 `eval#编号`；引擎自己发起时为空。
fn call_source(scope: &mut v8::PinScope<'_, '_>) -> String {
    let limit = match moli_trace::webidl_trace_stack_mode() { "off" => return String::new(), "full" => 32, _ => 1 };
    let Some(stack) = v8::StackTrace::current_stack_trace(scope, limit) else { return String::new(); };
    (0..stack.get_frame_count()).filter_map(|index| stack.get_frame(scope, index)).map(|frame| {
        let name = frame.get_function_name(scope).map(|text| text.to_rust_string_lossy(scope)).unwrap_or_default();
        let url = frame.get_script_name_or_source_url(scope).map(|text| text.to_rust_string_lossy(scope)).filter(|url| !url.is_empty()).unwrap_or_else(|| format!("eval#{}", frame.get_script_id()));
        format!("{name}@{url}:{}:{}", frame.get_line_number(), frame.get_column())
    }).collect::<Vec<_>>().join("|")
}

/// 采集开启日志时的元数据；scope/args为当前原生调用，其他参数为静态身份，关闭时返回None且不读参数/栈；无日志错误，不改变正常回调流程。
pub fn capture<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, interface: &str, operation: &str, callback: &str, access: &'static str) -> Option<Context> {
    if !moli_trace::webidl_trace_enabled() { return None; }
    let operation = if interface.is_empty() { operation.to_owned() } else { format!("{interface}.{operation}") };
    let receiver = if operation.ends_with(".constructor") && !args.is_construct_call() { "<called without new>".to_owned() } else { describe(scope, args.this().into(), false) };
    let args = (0..args.length()).map(|index| describe(scope, args.get(index), true)).collect();
    let source = call_source(scope);
    // shortcut: 同一位置再次调用就算内部发起；虚拟机式混淆里，同步触发的回调会被误算，需要时改为比较调用深度。
    let repeated = RUNNING.with_borrow_mut(|running| {
        let internal = !source.is_empty() && running.last() == Some(&source);
        running.push(source.clone());
        internal
    });
    let internal = moli_trace::webidl_trace_claim().unwrap_or(repeated);
    Some(Context { operation, access, internal, callback: callback.to_owned(), by: "native", realm: realm(scope), receiver, args, source })
}

/// 完成已开启的事件；context为空时不读value，返回空，无日志错误；value 在 `threw`、`illegal_receiver` 时是异常，其余是返回值。
pub fn finish<'s>(scope: &mut v8::PinScope<'s, '_>, context: Option<Context>, status: &str, value: v8::Local<'s, v8::Value>) {
    let Some(context) = context else { return; };
    RUNNING.with_borrow_mut(Vec::pop);
    let failed = matches!(status, "threw" | "illegal_receiver");
    let text = if failed { describe_error(scope, value) } else { describe(scope, value, false) };
    moli_trace::webidl_trace_call(&moli_trace::WebidlCall {
        operation: &context.operation, access: context.access, internal: context.internal, callback: &context.callback, by: context.by, realm: &context.realm, receiver: &context.receiver,
        args: &context.args, source: &context.source, status, value: &text, failed,
    });
}
