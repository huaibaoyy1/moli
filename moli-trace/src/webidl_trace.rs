/// 一次完整的原生接口调用。`failed` 为真时 `value` 是错误文字，否则是返回值。
/// `receiver`、`args`、`value` 必须已按 JSON 字符串转义（见 [`escape`]），其余字段是原文。
pub struct WebidlCall<'a> {
    pub operation: &'a str,
    pub callback: &'a str,
    /// 调用方式：`get`、`set`、`call`、`static`、`construct`；绑定没有说明时为空。
    pub access: &'a str,
    /// 由另一次原生调用在内部顺带发起，不是网页代码写的操作。
    pub internal: bool,
    /// 结果来源：`native`、`huaibao-hook` 或 `huaibao-original`。
    pub by: &'a str,
    pub realm: &'a str,
    pub receiver: &'a str,
    pub args: &'a [String],
    pub source: &'a str,
    pub status: &'a str,
    pub value: &'a str,
    pub failed: bool,
}

#[cfg(debug_assertions)]
mod enabled {
    use std::sync::{OnceLock, atomic::{AtomicU64, Ordering}};

    use super::WebidlCall;

    static NEXT_ID: AtomicU64 = AtomicU64::new(1);
    static SINK: OnceLock<fn(&str)> = OnceLock::new();
    static DESCRIBER: OnceLock<fn(*const (), bool) -> String> = OnceLock::new();
    static PAUSE: OnceLock<fn(bool)> = OnceLock::new();
    static NEST: OnceLock<fn(Option<&str>)> = OnceLock::new();

    /// 在 V8 启动前登记日志去向；参数收到的是一条记录的 JSON 成员，不含外层花括号。重复设置保留第一次。
    pub fn set_webidl_sink(sink: fn(&str)) { let _ = SINK.set(sink); }

    /// 登记值描述函数，让原生调用日志与逐步日志共用对象编号；参数是 V8 句柄地址（只在调用期间有效）和是否连特别长的内容也完整保存。
    pub fn set_value_describer(describer: fn(*const (), bool) -> String) { let _ = DESCRIBER.set(describer); }

    /// 登记暂停函数；`true` 暂停，`false` 恢复。
    pub fn set_pause_hook(pause: fn(bool)) { let _ = PAUSE.set(pause); }

    /// 登记嵌套通知；原生调用开始时收到来源位置，结束时收到 `None`。
    pub fn set_nesting_hook(nest: fn(Option<&str>)) { let _ = NEST.set(nest); }

    /// 通知一次原生调用开始（`Some(来源位置)`）或结束（`None`），必须成对。
    pub fn nest(source: Option<&str>) { if let Some(hook) = NEST.get() { hook(source); } }

    /// 执行 Moli 自己的内部脚本，期间不写逐步日志，免得淹没网页的记录。
    pub fn internal_script<R>(run: impl FnOnce() -> R) -> R {
        /// 出错提前返回或展开时同样恢复记录。
        struct Resume(fn(bool));
        impl Drop for Resume { fn drop(&mut self) { (self.0)(false); } }
        let _resume = PAUSE.get().map(|pause| { pause(true); Resume(*pause) });
        run()
    }

    /// 用已登记的函数描述句柄；未登记时返回 None，返回的文字已按 JSON 转义。省略的内容另写一条 `data` 记录，特别长的只在 `full` 为真时写。
    pub fn describe_value(value: *const (), full: bool) -> Option<String> { DESCRIBER.get().map(|describe| describe(value, full)) }

    /// 把文字编码为 JSON 字符串并追加到 out。
    fn push_json(out: &mut String, text: &str) {
        out.push('"');
        out.push_str(&escape(text));
        out.push('"');
    }

    /// 按 JSON 字符串的规则转义，不加外层引号。
    pub fn escape(text: &str) -> String {
        let mut out = String::with_capacity(text.len());
        for ch in text.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                ch if (ch as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", ch as u32)),
                ch => out.push(ch),
            }
        }
        out
    }

    /// 写一条记录；`escaped` 里的字段和 `args` 已经转义过，原样写入。
    fn record(event: &str, seq: u64, fields: &[(&str, &str)], escaped: &[(&str, &str)], args: Option<&[String]>) {
        let Some(sink) = SINK.get() else { return; };
        let mut out = format!("\"seq\":{seq},\"event\":\"{event}\"");
        for (name, value) in fields {
            out.push_str(&format!(",\"{name}\":"));
            push_json(&mut out, value);
        }
        for (name, value) in escaped { out.push_str(&format!(",\"{name}\":\"{value}\"")); }
        if let Some(args) = args {
            out.push_str(",\"args\":[");
            for (index, value) in args.iter().enumerate() {
                if index > 0 { out.push(','); }
                out.push('"');
                out.push_str(value);
                out.push('"');
            }
            out.push(']');
        }
        sink(&out);
    }

    /// 开始记录一次引擎对网页回调的调用；返回调用序号，诊断关闭时返回 None。参数只有类型，不含正文。
    pub fn begin(kind: &str, operation: &str, callback: &str, receiver: &str, args: &str, source: &str) -> Option<u64> {
        if !crate::webidl_trace_enabled() { return None; }
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        record("callback", id, &[("kind", kind), ("operation", operation), ("callback", callback), ("receiver", receiver), ("argTypes", args), ("source", source)], &[], None);
        Some(id)
    }

    /// 结束一次网页回调；id为begin返回的序号、status为结果分类，正常返回不单独记录。
    pub fn end(id: Option<u64>, status: &str) {
        if let Some(seq) = id && status != "returned" { record("callback_end", seq, &[("status", status)], &[], None); }
    }

    /// 输出一条完整的原生接口调用记录。`source` 为空表示不是网页代码发起，网页却可能看到这次调用。
    pub fn call(call: &WebidlCall<'_>) {
        if !crate::webidl_trace_enabled() { return; }
        let seq = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let internal = if call.internal { "1" } else { "" };
        record("call", seq, &[("operation", call.operation), ("access", call.access), ("internal", internal), ("by", call.by), ("status", call.status), ("realm", call.realm), ("source", call.source), ("callback", call.callback)], &[(if call.failed { "error" } else { "result" }, call.value), ("receiver", call.receiver)], Some(call.args));
    }

    #[cfg(test)]
    mod tests {
        use std::sync::Mutex;

        use super::*;

        static LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());

        /// 含引号、换行和控制字符的内容必须仍是合法 JSON，否则比较工具会读错整行。
        #[test]
        fn records_are_valid_json_members() {
            set_webidl_sink(|fields| LINES.lock().unwrap().push(format!("{{{fields}}}")));
            record("call", 7, &[("result", "a\"b\\c\n\u{1}中")], &[("receiver", &escape("\"\0\""))], Some(&["1".to_owned(), escape("\"x\"")]));
            assert_eq!(LINES.lock().unwrap().as_slice(), [r#"{"seq":7,"event":"call","result":"a\"b\\c\n\u0001中","receiver":"\"\u0000\"","args":["1","\"x\""]}"#]);
        }
    }
}

#[cfg(debug_assertions)]
pub use enabled::{begin, call, describe_value, end, escape, internal_script, nest, set_nesting_hook, set_pause_hook, set_value_describer, set_webidl_sink};

/// 发布构建直接执行。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub fn internal_script<R>(run: impl FnOnce() -> R) -> R { run() }

/// 发布构建的空实现；无日志和分配。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub fn call(_: &WebidlCall<'_>) {}

/// 发布构建没有值描述函数，恒返回 None。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub fn describe_value(_: *const (), _: bool) -> Option<String> { None }

/// 发布构建的空实现；参数为诊断事件字段，返回None，无分配和日志。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub fn begin(_: &str, _: &str, _: &str, _: &str, _: &str, _: &str) -> Option<u64> { None }

/// 发布构建的空实现；参数为序号和状态，无返回值和日志。
#[cfg(not(debug_assertions))]
#[inline(always)]
pub fn end(_: Option<u64>, _: &str) {}
