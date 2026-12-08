use crate::exception_reporting::{
    CallbackExceptionLogLevel, V8ExceptionReport, build_callback_context,
    build_event_handler_exception_report, invoke_callback_with_report, log_callback_exception,
};
use crate::{
    host::WINDOW_EVENT_SLOT,
    native_bridge::{JsContextHost, RuntimeObservableContextToken, WindowExecutionContextIdentity},
    util::{get_private_value, set_private_value},
};
use moli_webidl_callback::{
    PreparedWebIdlCallbackFunction, PreparedWebIdlCallbackInterface, WebIdlCallbackInvocation,
    WebIdlCallbackResolutionFailure, invoke_webidl_callback, invoke_webidl_callback_function,
    with_webidl_callback_contexts,
};

fn trace_value_kind(value: v8::Local<'_, v8::Value>) -> &'static str {
    if value.is_undefined() { "undefined" } else if value.is_null() { "null" } else if value.is_boolean() { "boolean" } else if value.is_number() { "number" } else if value.is_string() { "string" } else if value.is_symbol() { "symbol" } else if value.is_function() { "function" } else if value.is_object() { "object" } else { "other" }
}

fn trace_arg_kinds(arguments: &[v8::Local<'_, v8::Value>]) -> String {
    arguments.iter().map(|value| trace_value_kind(*value)).collect::<Vec<_>>().join(",")
}

fn trace_stack(scope: &v8::PinScope<'_, '_>) -> String {
    let mode = moli_trace::webidl_trace_stack_mode();
    if mode == "off" { return String::new(); }
    let limit = if mode == "full" { 32 } else { 1 };
    let Some(stack) = v8::StackTrace::current_stack_trace(scope, limit) else { return String::new(); };
    (0..stack.get_frame_count()).filter_map(|index| stack.get_frame(scope, index)).filter_map(|frame| {
        let name = frame.get_function_name(scope).map(|value| value.to_rust_string_lossy(scope)).unwrap_or_default();
        let url = frame.get_script_name_or_source_url(scope).map(|value| value.to_rust_string_lossy(scope)).unwrap_or_default();
        if url.is_empty() { None } else { Some(format!("{}@{}:{}:{}", name, url, frame.get_line_number(), frame.get_column())) }
    }).collect::<Vec<_>>().join("|")
}

/// Invokes one synchronous Web IDL callback function while preserving a thrown
/// V8 exception for the calling Web API algorithm.
///
/// This helper does not report exceptions, perform a microtask checkpoint, or
/// acquire Page/Document authority. The synchronous API owner remains
/// responsible for receiver/argument construction, abrupt completion, and
/// result conversion.
pub(crate) fn invoke_synchronous_webidl_callback_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    callback: &PreparedWebIdlCallbackFunction,
    receiver: v8::Local<'s, v8::Value>,
    arguments: &[v8::Local<'s, v8::Value>],
) -> Option<v8::Global<v8::Value>> {
    let trace = if moli_trace::webidl_trace_enabled() { moli_trace::webidl_trace_begin("callback_function", "<callback>", "<prepared>", trace_value_kind(receiver), &trace_arg_kinds(arguments), &trace_stack(scope)) } else { None };
    let result = invoke_webidl_callback_function(
        scope,
        callback,
        receiver,
        arguments,
        |scope, callback, receiver, arguments| {
            callback
                .call(scope, receiver, arguments)
                .map(|value| v8::Global::new(scope, value))
                .ok_or(())
        },
    ).ok();
    moli_trace::webidl_trace_end(trace, if result.is_some() { "returned" } else { "threw_or_terminated" });
    result
}

/// The synchronous completion of a callback-interface invocation.
///
/// `Threw` retains the exact JavaScript exception report so the calling Web API
/// can either rethrow the exception or report it before mapping the algorithm
/// to another failure. `Terminated` represents V8 termination or another abrupt
/// call that did not expose a catchable exception. This boundary itself never
/// reports or translates either outcome.
pub(crate) enum SynchronousWebIdlCallbackOutcome<R> {
    Returned(R),
    Threw(Box<V8ExceptionReport>),
    Terminated,
}

/// Invokes one prepared single-operation Web IDL callback interface.
///
/// The callback crate owns relevant/incumbent context entry and the
/// callable-versus-operation-lookup branch. The API owner supplies the
/// operation name, callable-branch receiver, arguments, and return conversion.
/// This boundary performs no exception reporting, microtask checkpoint, or
/// Page/Document scheduling.
pub(crate) fn invoke_synchronous_webidl_callback_interface<'s, R>(
    scope: &mut v8::PinScope<'s, '_>,
    callback: &PreparedWebIdlCallbackInterface,
    callback_this: v8::Local<'s, v8::Value>,
    operation_name: &str,
    arguments: &[v8::Local<'s, v8::Value>],
    convert_return: impl FnOnce(&mut v8::PinScope<'s, '_>, v8::Local<'s, v8::Value>) -> Option<R>,
) -> SynchronousWebIdlCallbackOutcome<R> {
    enum Failure {
        Captured(Box<V8ExceptionReport>),
        Pending,
    }

    let relevant_context = callback.relevant_context(scope);
    let incumbent_context = callback.incumbent_context(scope);
    let trace = if moli_trace::webidl_trace_enabled() { moli_trace::webidl_trace_begin("callback_interface", operation_name, "<prepared>", trace_value_kind(callback_this), &trace_arg_kinds(arguments), &trace_stack(scope)) } else { None };
    let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
    let mut scope = try_catch.init();
    let result =
        with_webidl_callback_contexts(&mut scope, relevant_context, incumbent_context, |scope| {
            let callback_object = callback.callback(scope);
            invoke_webidl_callback(
                scope,
                WebIdlCallbackInvocation::new(
                    callback_object,
                    callback_this,
                    callback.callable_at_conversion(),
                    operation_name,
                    arguments,
                ),
                |scope, callback, receiver, arguments| {
                    let value = callback
                        .call(scope, receiver, arguments)
                        .ok_or(Failure::Pending)?;
                    convert_return(scope, value).ok_or(Failure::Pending)
                },
                |scope, failure| {
                    Failure::Captured(Box::new(build_event_handler_exception_report(
                        scope,
                        failure.exception(),
                        failure.message(),
                        failure.stack_trace(),
                    )))
                },
            )
        });

    let outcome = match result {
        Ok(value) => SynchronousWebIdlCallbackOutcome::Returned(value),
        Err(Failure::Captured(exception)) => SynchronousWebIdlCallbackOutcome::Threw(exception),
        Err(Failure::Pending) if scope.exception().is_some() => {
            let exception = scope.exception();
            let message = scope.message();
            let stack_trace = scope.stack_trace();
            SynchronousWebIdlCallbackOutcome::Threw(Box::new(build_event_handler_exception_report(
                &mut scope,
                exception,
                message,
                stack_trace,
            )))
        }
        Err(Failure::Pending) => SynchronousWebIdlCallbackOutcome::Terminated,
    };
    let status = match &outcome { SynchronousWebIdlCallbackOutcome::Returned(_) => "returned", SynchronousWebIdlCallbackOutcome::Threw(_) => "threw", SynchronousWebIdlCallbackOutcome::Terminated => "terminated" };
    moli_trace::webidl_trace_end(trace, status);
    outcome
}

pub(crate) struct CallbackInvocation<'s, 'a> {
    callback: v8::Local<'s, v8::Object>,
    callback_this: v8::Local<'s, v8::Value>,
    relevant_context: v8::Local<'s, v8::Context>,
    incumbent_context: v8::Local<'s, v8::Context>,
    relevant_identity: Option<WindowExecutionContextIdentity>,
    host_ptr: Option<*mut JsContextHost>,
    is_callable: bool,
    legacy_event_handler: bool,
    operation_name: &'a str,
    arguments: &'a [v8::Local<'s, v8::Value>],
    current_event: Option<v8::Local<'s, v8::Object>>,
}

impl<'s, 'a> CallbackInvocation<'s, 'a> {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        callback: v8::Local<'s, v8::Object>,
        callback_this: v8::Local<'s, v8::Value>,
        relevant_context: v8::Local<'s, v8::Context>,
        incumbent_context: v8::Local<'s, v8::Context>,
        is_callable: bool,
        operation_name: &'a str,
        arguments: &'a [v8::Local<'s, v8::Value>],
        current_event: Option<v8::Local<'s, v8::Object>>,
    ) -> Self {
        Self {
            callback,
            callback_this,
            relevant_context,
            incumbent_context,
            relevant_identity: None,
            host_ptr: None,
            is_callable,
            legacy_event_handler: false,
            operation_name,
            arguments,
            current_event,
        }
    }

    /// HTML event handlers retain non-callable objects but do not look up
    /// callback-interface operations or enter their realm when invoked.
    pub(crate) fn with_legacy_event_handler(mut self) -> Self {
        self.legacy_event_handler = true;
        self
    }

    pub(crate) fn with_execution_context_currentness(
        mut self,
        host_ptr: *mut JsContextHost,
        relevant_identity: Option<WindowExecutionContextIdentity>,
    ) -> Self {
        self.host_ptr = Some(host_ptr);
        self.relevant_identity = relevant_identity;
        self
    }
}

pub(crate) enum CallbackInvocationOutcome {
    Returned(v8::Global<v8::Value>),
    Threw(Box<V8ExceptionReport>),
    Retired,
}

pub(crate) struct CallbackInvoker;

impl CallbackInvoker {
    pub(crate) fn invoke<'s>(
        scope: &mut v8::PinScope<'s, '_>,
        callback_kind: &str,
        log_label: &str,
        log_level: CallbackExceptionLogLevel,
        callback_name: &str,
        invocation: CallbackInvocation<'s, '_>,
    ) -> CallbackInvocationOutcome {
        if let Some(host_ptr) = invocation.host_ptr {
            unsafe { &*host_ptr }.debug_assert_not_in_structural_mutation("callback invocation");
        }
        let trace = if moli_trace::webidl_trace_enabled() { moli_trace::webidl_trace_begin("callback_interface", invocation.operation_name, callback_name, trace_value_kind(invocation.callback_this), &trace_arg_kinds(invocation.arguments), &trace_stack(scope)) } else { None };
        if invocation.legacy_event_handler && !invocation.is_callable {
            let value: v8::Local<v8::Value> = v8::undefined(scope).into();
            moli_trace::webidl_trace_end(trace, "non_callable_legacy_handler");
            return CallbackInvocationOutcome::Returned(v8::Global::new(scope, value));
        }
        if let Some(host_ptr) = invocation.host_ptr {
            let host = unsafe { &*host_ptr };
            // Popup dispatch uses scoped registrations in a shared V8
            // context. A callback from another live Window can lack that
            // scoped identity while its own concrete realm is still current.
            let relevant_identity = invocation.relevant_identity.or_else(|| {
                host.window_execution_context_identity_for_access_check(invocation.relevant_context)
            });
            let is_retired = match relevant_identity {
                Some(identity) => !host.window_execution_context_identity_is_current(identity),
                // A retained Window can keep its V8 global attached after its
                // registry entry is removed. Missing authority is not an
                // unrestricted callback realm. Worker contexts have no Window
                // token and continue using their own delivery authority.
                None => invocation
                    .relevant_context
                    .get_slot::<RuntimeObservableContextToken>()
                    .is_some(),
            };
            if is_retired {
                moli_trace::webidl_trace_end(trace, "retired_realm");
                return CallbackInvocationOutcome::Retired;
            }
        }

        let result = with_webidl_callback_contexts(
            scope,
            invocation.relevant_context,
            invocation.incumbent_context,
            |scope| {
                let relevant_context = invocation.relevant_context;
                let previous_window_event =
                    invocation
                        .host_ptr
                        .and(invocation.current_event)
                        .map(|event| {
                            let global = relevant_context.global(scope);
                            let previous = get_private_value(scope, global, WINDOW_EVENT_SLOT)
                                .unwrap_or_else(|| v8::undefined(scope).into());
                            set_private_value(scope, global, WINDOW_EVENT_SLOT, event.into());
                            previous
                        });

                let webidl_invocation = WebIdlCallbackInvocation::new(
                    invocation.callback,
                    invocation.callback_this,
                    invocation.is_callable,
                    invocation.operation_name,
                    invocation.arguments,
                );
                let result = invoke_webidl_callback(
                    scope,
                    webidl_invocation,
                    |scope, callback, receiver, arguments| {
                        invoke_callback_with_report(
                            scope,
                            callback_kind,
                            log_label,
                            log_level,
                            callback_name,
                            callback,
                            receiver,
                            arguments,
                        )
                    },
                    |scope, failure| {
                        capture_callback_resolution_failure(
                            scope,
                            log_label,
                            log_level,
                            callback_name,
                            failure,
                        )
                    },
                );

                if let Some(previous) = previous_window_event {
                    let global = relevant_context.global(scope);
                    set_private_value(scope, global, WINDOW_EVENT_SLOT, previous);
                }
                result
            },
        );

        let outcome = match result {
            Ok(value) => CallbackInvocationOutcome::Returned(value),
            Err(report) => CallbackInvocationOutcome::Threw(report),
        };
        moli_trace::webidl_trace_end(trace, match &outcome { CallbackInvocationOutcome::Returned(_) => "returned", CallbackInvocationOutcome::Threw(_) => "threw", CallbackInvocationOutcome::Retired => "retired_realm" });
        outcome
    }
}

#[allow(clippy::too_many_arguments)]
fn capture_callback_resolution_failure<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    log_label: &str,
    log_level: CallbackExceptionLogLevel,
    callback_name: &str,
    failure: WebIdlCallbackResolutionFailure<'s, '_>,
) -> Box<V8ExceptionReport> {
    let mut captured = build_event_handler_exception_report(
        scope,
        failure.exception(),
        failure.message(),
        failure.stack_trace(),
    );
    captured.callback_context = Some(build_callback_context(
        scope,
        failure.callback().into(),
        failure.arguments(),
    ));
    log_callback_exception(log_level, log_label, callback_name, &captured);
    Box::new(captured)
}
