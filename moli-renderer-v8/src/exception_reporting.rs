use std::borrow::Cow;

use tracing::{debug, error, info, warn};

use super::util::{v8_string, v8str};

const LOG_SUMMARY_MAX_BYTES: usize = 4 * 1024;
const LOG_SOURCE_MAX_BYTES: usize = 2 * 1024;
const LOG_SOURCE_LINE_MAX_BYTES: usize = 1024;
const LOG_STACK_MAX_BYTES: usize = 16 * 1024;

pub(super) struct V8ExceptionReport {
    pub(super) summary: String,
    pub(super) source: Option<String>,
    pub(super) line: Option<usize>,
    pub(super) column: Option<usize>,
    pub(super) source_line: Option<String>,
    pub(super) stack: Option<String>,
    pub(super) exception: Option<v8::Global<v8::Value>>,
}

#[derive(Clone, Copy)]
pub(super) enum CallbackExceptionLogLevel {
    Debug,
}

impl V8ExceptionReport {
    pub(super) fn formatted_error(&self, callback_kind: &str, callback_name: &str) -> String {
        let location = match (&self.source, self.line, self.column) {
            (Some(source), Some(line), Some(column)) => format!("{source}:{line}:{column}"),
            (Some(source), Some(line), None) => format!("{source}:{line}"),
            (Some(source), None, _) => source.clone(),
            _ => "<unknown>".to_owned(),
        };
        format!(
            "{callback_kind} `{callback_name}` threw: {location}: {}",
            self.summary
        )
    }
}

fn fill_location_from_stack_trace(
    scope: &mut v8::PinScope<'_, '_>,
    report: &mut V8ExceptionReport,
    stack_trace: v8::Local<'_, v8::StackTrace>,
) {
    // Do not query stack-frame location metadata here.
    //
    // We previously tried to backfill `report.source` from the top frame via
    // `StackFrame::GetScriptNameOrSourceURL()`, but some promise-rejection
    // paths can surface a stack frame object that crashes inside V8 when that
    // metadata accessor runs. The Feishu article crash reproduced this as a
    // native SIGSEGV during unhandled promise rejection reporting.
    //
    // Stable location data should come from `v8::Message` when available. When
    // it is not, we still keep the textual stack trace, but we intentionally
    // skip best-effort frame metadata probing rather than crash the process
    // while trying to print an error.
    let _ = (scope, report, stack_trace);
}

fn local_value_to_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<String> {
    value
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
}

fn exception_property_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    exception: v8::Local<'s, v8::Value>,
    key: &str,
) -> Option<String> {
    let object = v8::Local::<v8::Object>::try_from(exception).ok()?;
    let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
    let scope = try_catch.init();
    let key = v8_string(&scope, key)?;
    let value = object.get(&scope, key.into())?;
    if value.is_null_or_undefined() {
        return None;
    }
    value
        .to_string(&scope)
        .map(|value| value.to_rust_string_lossy(&scope))
}

fn exception_summary_override<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    exception: v8::Local<'s, v8::Value>,
) -> Option<String> {
    let message =
        exception_property_string(scope, exception, "message").filter(|value| !value.is_empty())?;
    if let Some(name) =
        exception_property_string(scope, exception, "name").filter(|value| !value.is_empty())
    {
        Some(format!("Uncaught {name}: {message}"))
    } else {
        Some(format!("Uncaught {message}"))
    }
}

fn exception_stack_property<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    exception: v8::Local<'s, v8::Value>,
) -> Option<String> {
    let object = v8::Local::<v8::Object>::try_from(exception).ok()?;
    let stack_key = v8str(scope, "stack");
    let stack = object.get(scope, stack_key.into())?;
    local_value_to_string(scope, stack).filter(|stack| !stack.is_empty())
}

/// Build parse-error diagnostics without evaluating author-provided stack hooks.
pub(super) fn build_exception_report_without_stack<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    exception: Option<v8::Local<'s, v8::Value>>,
    message: Option<v8::Local<'s, v8::Message>>,
) -> V8ExceptionReport {
    // Prefer v8::Message when it exists because it carries richer source text, but do not
    // assume it is present or complete for every exception path.
    let summary = message
        .map(|message| message.get(scope).to_rust_string_lossy(scope))
        .or_else(|| exception.and_then(|exception| local_value_to_string(scope, exception)))
        .unwrap_or_else(|| "Uncaught exception".to_owned());
    let summary = if summary.trim() == "Uncaught" {
        exception
            .and_then(|exception| exception_summary_override(scope, exception))
            .unwrap_or(summary)
    } else {
        summary
    };
    let source = message
        .and_then(|message| message.get_script_resource_name(scope))
        .filter(|name| !name.is_null_or_undefined())
        .and_then(|value| local_value_to_string(scope, value))
        .filter(|value| !value.is_empty());
    let line = message.and_then(|message| message.get_line_number(scope));
    let column = message.and_then(|message| {
        // V8 may report an "unknown" start column via a sentinel that would overflow when turned
        // into the user-facing 1-based column number. Treat that as "no precise column".
        message.get_start_column().checked_add(1)
    });
    let source_line = message
        .and_then(|message| message.get_source_line(scope))
        .map(|line| line.to_rust_string_lossy(scope))
        .filter(|line| !line.is_empty());
    V8ExceptionReport {
        summary,
        source,
        line,
        column,
        source_line,
        stack: None,
        exception: exception.map(|exception| v8::Global::new(scope, exception)),
    }
}

pub(super) fn build_event_handler_exception_report<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    exception: Option<v8::Local<'s, v8::Value>>,
    message: Option<v8::Local<'s, v8::Message>>,
    stack_value: Option<v8::Local<'s, v8::Value>>,
) -> V8ExceptionReport {
    let mut report = build_exception_report_without_stack(scope, exception, message);
    report.stack = stack_value
        .and_then(|value| local_value_to_string(scope, value))
        .filter(|stack| !stack.is_empty())
        .or_else(|| exception.and_then(|exception| exception_stack_property(scope, exception)));
    if let Some(stack_trace) = v8::StackTrace::current_stack_trace(scope, 32) {
        // Preserve the existing diagnostic fallback for callers that request a stack.
        fill_location_from_stack_trace(scope, &mut report, stack_trace);
    }
    report
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DiagnosticLogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

struct DiagnosticLogFields<'a> {
    message: Cow<'a, str>,
    source: Cow<'a, str>,
    source_line: Cow<'a, str>,
}

impl<'a> DiagnosticLogFields<'a> {
    fn from_report(report: &'a V8ExceptionReport) -> Self {
        Self {
            message: bounded_log_field(&report.summary, LOG_SUMMARY_MAX_BYTES),
            source: bounded_log_field(
                report.source.as_deref().unwrap_or("<unknown>"),
                LOG_SOURCE_MAX_BYTES,
            ),
            source_line: bounded_log_field(
                report.source_line.as_deref().unwrap_or(""),
                LOG_SOURCE_LINE_MAX_BYTES,
            ),
        }
    }
}

fn v8_message_log_level(level_bits: i32) -> DiagnosticLogLevel {
    if level_bits == v8::MessageErrorLevel::WARNING.bits() {
        DiagnosticLogLevel::Warn
    } else if level_bits == v8::MessageErrorLevel::INFO.bits() {
        DiagnosticLogLevel::Info
    } else if level_bits == v8::MessageErrorLevel::DEBUG.bits()
        || level_bits == v8::MessageErrorLevel::LOG.bits()
    {
        DiagnosticLogLevel::Debug
    } else {
        DiagnosticLogLevel::Error
    }
}

fn log_stack(level: DiagnosticLogLevel, report: &V8ExceptionReport) {
    let Some(stack) = stack_log_field(report.stack.as_deref()) else {
        return;
    };
    match level {
        DiagnosticLogLevel::Debug => {
            debug!(backtrace = &*stack, "v8 exception stack backtrace:")
        }
        DiagnosticLogLevel::Info => info!(backtrace = &*stack, "v8 exception stack backtrace:"),
        DiagnosticLogLevel::Warn => warn!(backtrace = &*stack, "v8 exception stack backtrace:"),
        DiagnosticLogLevel::Error => error!(backtrace = &*stack, "v8 exception stack backtrace:"),
    }
}

pub(super) fn log_callback_exception(
    level: CallbackExceptionLogLevel,
    log_label: &str,
    callback_name: &str,
    report: &V8ExceptionReport,
) {
    let fields = DiagnosticLogFields::from_report(report);
    match level {
        CallbackExceptionLogLevel::Debug => {
            debug!(
                callback = callback_name,
                message = &*fields.message,
                source = &*fields.source,
                line = report.line.unwrap_or(0),
                column = report.column.unwrap_or(0),
                source_line = &*fields.source_line,
                "{log_label}"
            );
            log_stack(DiagnosticLogLevel::Debug, report);
        }
    }
}

fn log_v8_message_report(level_bits: i32, report: &V8ExceptionReport) {
    let fields = DiagnosticLogFields::from_report(report);
    let line = report.line.unwrap_or(0);
    let column = report.column.unwrap_or(0);
    let level = v8_message_log_level(level_bits);

    macro_rules! log_message {
        ($macro:ident) => {
            $macro!(
                message = &*fields.message,
                source = &*fields.source,
                line = line,
                column = column,
                source_line = &*fields.source_line,
                "v8 message listener"
            )
        };
    }

    match level {
        DiagnosticLogLevel::Debug => log_message!(debug),
        DiagnosticLogLevel::Info => log_message!(info),
        DiagnosticLogLevel::Warn => log_message!(warn),
        DiagnosticLogLevel::Error => log_message!(error),
    }
    log_stack(level, report);
}

pub(super) fn log_uncaught_script_exception(report: &V8ExceptionReport) {
    let fields = DiagnosticLogFields::from_report(report);
    error!(
        message = &*fields.message,
        source = &*fields.source,
        line = report.line.unwrap_or(0),
        column = report.column.unwrap_or(0),
        source_line = &*fields.source_line,
        "uncaught script error"
    );
    log_stack(DiagnosticLogLevel::Error, report);
}

pub(super) fn uncaught_script_error(
    report: V8ExceptionReport,
    phase: &'static str,
) -> anyhow::Error {
    log_uncaught_script_exception(&report);
    let stack = report.stack.unwrap_or_else(|| "<no stack>".to_owned());
    anyhow::anyhow!("v8 failed to {phase} script: {}\n{stack}", report.summary)
}

pub(super) unsafe extern "C" fn v8_message_listener<'s>(
    message: v8::Local<'s, v8::Message>,
    exception: v8::Local<'s, v8::Value>,
) {
    let scope = std::pin::pin!(unsafe { v8::CallbackScope::new(message) });
    let scope = &mut scope.init();
    v8::scope!(let scope, scope);

    let report = build_event_handler_exception_report(scope, Some(exception), Some(message), None);
    log_v8_message_report(message.error_level(), &report);
}

pub(super) fn log_unhandled_promise_rejection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    reason: Option<v8::Local<'s, v8::Value>>,
) {
    let report = build_event_handler_exception_report(scope, reason, None, None);
    let fields = DiagnosticLogFields::from_report(&report);
    error!(
        message = &*fields.message,
        source = &*fields.source,
        line = report.line.unwrap_or(0),
        column = report.column.unwrap_or(0),
        source_line = &*fields.source_line,
        "unhandled promise rejection"
    );
    log_stack(DiagnosticLogLevel::Error, &report);
}

fn bounded_log_field(value: &str, max_bytes: usize) -> Cow<'_, str> {
    if value.len() <= max_bytes {
        return Cow::Borrowed(value);
    }

    let suffix = format!("...[truncated; original_bytes={}]", value.len());
    if suffix.len() >= max_bytes {
        let mut end = max_bytes;
        while !suffix.is_char_boundary(end) {
            end -= 1;
        }
        return Cow::Owned(suffix[..end].to_owned());
    }

    let (prefix, _) = safe_split_at(value, max_bytes - suffix.len());
    Cow::Owned(format!("{prefix}{suffix}"))
}

fn stack_log_field(stack: Option<&str>) -> Option<Cow<'_, str>> {
    stack
        .filter(|stack| !stack.is_empty())
        .map(|stack| bounded_log_field(stack, LOG_STACK_MAX_BYTES))
}

fn safe_split_at(value: &str, mut index: usize) -> (&str, &str) {
    if index >= value.len() {
        return (value, "");
    }
    while index > 0 && !value.is_char_boundary(index) {
        index -= 1;
    }
    value.split_at(index)
}

pub(super) fn invoke_callback_with_report<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    callback_kind: &str,
    log_label: &str,
    log_level: CallbackExceptionLogLevel,
    callback_name: &str,
    handler: v8::Local<'s, v8::Function>,
    receiver: v8::Local<'s, v8::Value>,
    args: &[v8::Local<'s, v8::Value>],
) -> std::result::Result<v8::Global<v8::Value>, Box<V8ExceptionReport>> {
    invoke_callback_with_report_inner(
        scope,
        callback_kind,
        Some((log_label, log_level)),
        callback_name,
        handler,
        receiver,
        args,
    )
}

fn invoke_callback_with_report_inner<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    callback_kind: &str,
    log: Option<(&str, CallbackExceptionLogLevel)>,
    callback_name: &str,
    handler: v8::Local<'s, v8::Function>,
    receiver: v8::Local<'s, v8::Value>,
    args: &[v8::Local<'s, v8::Value>],
) -> std::result::Result<v8::Global<v8::Value>, Box<V8ExceptionReport>> {
    let mut returned_value: Option<v8::Global<v8::Value>> = None;
    let mut captured_report: Option<V8ExceptionReport> = None;

    {
        let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
        let mut scope = try_catch.init();
        if let Some(returned) =
            crate::script_execution::call_function(&mut scope, handler, receiver, args)
        {
            returned_value = Some(v8::Global::new(&scope, returned));
        } else {
            if scope.is_execution_terminating() {
                let _ = scope.rethrow();
                captured_report = Some(V8ExceptionReport {
                    summary: format!("{callback_kind} `{callback_name}` was terminated"),
                    source: None,
                    line: None,
                    column: None,
                    source_line: None,
                    stack: None,
                    exception: None,
                });
                return returned_value.ok_or_else(|| {
                    Box::new(captured_report.expect("termination report should be present"))
                });
            }
            let exception = scope.exception();
            let message = scope.message();
            let stack_trace = scope.stack_trace();
            let exception_report =
                build_event_handler_exception_report(&mut scope, exception, message, stack_trace);
            if let Some((log_label, log_level)) = log {
                log_callback_exception(log_level, log_label, callback_name, &exception_report);
            }
            captured_report = Some(exception_report);
        }
    }

    let _ = callback_kind;
    returned_value.ok_or_else(|| {
        Box::new(captured_report.unwrap_or_else(|| V8ExceptionReport {
            summary: format!("{callback_kind} `{callback_name}` threw"),
            source: None,
            line: None,
            column: None,
            source_line: None,
            stack: None,
            exception: None,
        }))
    })
}

fn invoke_callback_with_reporting<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    callback_kind: &str,
    log_label: &str,
    log_level: CallbackExceptionLogLevel,
    callback_name: &str,
    handler: v8::Local<'s, v8::Function>,
    receiver: v8::Local<'s, v8::Value>,
    args: &[v8::Local<'s, v8::Value>],
) -> std::result::Result<v8::Global<v8::Value>, String> {
    invoke_callback_with_report(
        scope,
        callback_kind,
        log_label,
        log_level,
        callback_name,
        handler,
        receiver,
        args,
    )
    .map_err(|report| report.formatted_error(callback_kind, callback_name))
}

pub(super) fn invoke_event_handler<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    handler_name: &str,
    handler: v8::Local<'s, v8::Function>,
    receiver: v8::Local<'s, v8::Value>,
    args: &[v8::Local<'s, v8::Value>],
) -> std::result::Result<v8::Global<v8::Value>, String> {
    invoke_callback_with_reporting(
        scope,
        "event handler",
        "host event handler threw",
        CallbackExceptionLogLevel::Debug,
        handler_name,
        handler,
        receiver,
        args,
    )
}

pub(super) fn invoke_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    callback_name: &str,
    handler: v8::Local<'s, v8::Function>,
    receiver: v8::Local<'s, v8::Value>,
    args: &[v8::Local<'s, v8::Value>],
) -> std::result::Result<v8::Global<v8::Value>, String> {
    invoke_callback_with_reporting(
        scope,
        "callback",
        "host callback threw",
        CallbackExceptionLogLevel::Debug,
        callback_name,
        handler,
        receiver,
        args,
    )
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use super::{
        DiagnosticLogLevel, LOG_STACK_MAX_BYTES, bounded_log_field,
        safe_split_at, stack_log_field, v8_message_log_level,
    };

    #[test]
    fn bounded_log_field_borrows_values_within_the_limit() {
        assert!(matches!(
            bounded_log_field("short diagnostic", 64),
            Cow::Borrowed("short diagnostic")
        ));
    }

    #[test]
    fn bounded_log_field_reports_original_size_within_the_limit() {
        let value = "x".repeat(10_000);
        let bounded = bounded_log_field(&value, 128);

        assert_eq!(bounded.len(), 128);
        assert!(bounded.starts_with('x'));
        assert!(bounded.ends_with("...[truncated; original_bytes=10000]"));
    }

    #[test]
    fn bounded_log_field_preserves_utf8_boundaries() {
        let value = "诊断".repeat(100);
        let bounded = bounded_log_field(&value, 97);

        assert!(bounded.len() <= 97);
        assert!(bounded.contains("[truncated; original_bytes=600]"));
    }

    #[test]
    fn safe_split_at_moves_back_to_a_utf8_boundary() {
        let (prefix, remainder) = safe_split_at("a诊b", 3);

        assert_eq!(prefix, "a");
        assert_eq!(remainder, "诊b");
    }

    #[test]
    fn stack_log_field_omits_missing_stacks_and_bounds_present_stacks() {
        assert!(stack_log_field(None).is_none());
        assert!(stack_log_field(Some("")).is_none());

        let stack = "frame\n".repeat(10_000);
        let bounded = stack_log_field(Some(&stack)).expect("non-empty stack should be logged");
        assert_eq!(bounded.len(), LOG_STACK_MAX_BYTES);
        assert!(bounded.ends_with("...[truncated; original_bytes=60000]"));
    }

    #[test]
    fn v8_message_levels_keep_warning_and_error_diagnostics_separate() {
        assert_eq!(
            v8_message_log_level(v8::MessageErrorLevel::WARNING.bits()),
            DiagnosticLogLevel::Warn
        );
        assert_eq!(
            v8_message_log_level(v8::MessageErrorLevel::INFO.bits()),
            DiagnosticLogLevel::Info
        );
        assert_eq!(
            v8_message_log_level(v8::MessageErrorLevel::DEBUG.bits()),
            DiagnosticLogLevel::Debug
        );
        assert_eq!(
            v8_message_log_level(v8::MessageErrorLevel::LOG.bits()),
            DiagnosticLogLevel::Debug
        );
        assert_eq!(
            v8_message_log_level(v8::MessageErrorLevel::ERROR.bits()),
            DiagnosticLogLevel::Error
        );
    }
}
