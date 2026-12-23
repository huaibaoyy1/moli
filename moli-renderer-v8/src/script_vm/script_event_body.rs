//! Body-only dispatch for script-element terminal events and internal Window errors.
//!
//! These primitives may enter author code, but they never decide that an HTML
//! task or an algorithm step has ended. Selected Page tasks and the few
//! synchronous parser/module/runtime algorithms that still need a checkpoint
//! consume them through their own named completion boundary.

use crate::types::ScriptErrorConstructorKind;
use std::pin::pin;

use anyhow::{Result, anyhow};

use super::ScriptVm;
use crate::context_bootstrap::{
    ORIGINAL_WEBASSEMBLY_COMPILE_ERROR_CONSTRUCTOR_SLOT,
    ORIGINAL_WEBASSEMBLY_LINK_ERROR_CONSTRUCTOR_SLOT, dispatch_window_error_event_with_details,
};
use crate::host::ScriptEventTask;
use crate::native_bridge::JsContextHost;
use crate::util::{get_private_value, v8_string};

impl ScriptVm {
    pub(crate) fn dispatch_script_event_body_best_effort(&mut self, task: &ScriptEventTask) {
        if let Err(error) = self.dispatch_script_event_body(task) {
            self.record_runtime_warning(format_args!(
                "script {} body dispatch failed for `{}`: {error}",
                task.event_name(),
                task.handle
            ));
        }
    }

    pub(crate) fn dispatch_script_event_body(&mut self, task: &ScriptEventTask) -> Result<()> {
        let context_ptr: *const v8::Global<v8::Context> = &self.page_default_context;
        let context_host = self._context_host.clone();
        let document_runtime = &mut self.document_runtime;
        self.renderer_document_isolate
            .with_renderer_document_isolate_mut(|isolate| {
                let scope = pin!(v8::HandleScope::new(isolate));
                let scope = &mut scope.init();
                let context = unsafe { v8::Local::new(scope, &*context_ptr) };
                let scope = &mut v8::ContextScope::new(scope, context);
                // SAFETY: as_ptr() — V8 callbacks are re-entrant; borrow_mut() panics. See util.rs.
                let host_ptr: *mut JsContextHost = (*context_host).as_ptr();
                document_runtime
                    .host_dispatch_script_event(scope, host_ptr, task)
                    .map_err(anyhow::Error::msg)
            })
    }

    pub(crate) fn report_window_error_body_best_effort(
        &mut self,
        message: &str,
        filename: Option<&str>,
        error_constructor: Option<ScriptErrorConstructorKind>,
    ) {
        if let Err(error) = self.report_window_error_body(message, filename, error_constructor) {
            self.record_runtime_warning(format_args!(
                "window script failure body dispatch failed for `{}`: {error}",
                filename.unwrap_or("")
            ));
        }
    }

    pub(crate) fn report_window_error_body(
        &mut self,
        message: &str,
        filename: Option<&str>,
        error_constructor: Option<ScriptErrorConstructorKind>,
    ) -> Result<()> {
        let context_ptr: *const v8::Global<v8::Context> = &self.page_default_context;
        let context_host = self._context_host.clone();
        self.renderer_document_isolate
            .with_renderer_document_isolate_mut(|isolate| {
                let scope = pin!(v8::HandleScope::new(isolate));
                let scope = &mut scope.init();
                let context = unsafe { v8::Local::new(scope, &*context_ptr) };
                let scope = &mut v8::ContextScope::new(scope, context);
                // 直接派发等价的 ErrorEvent，不调用页面可改写的 window.reportError。
                // SAFETY: as_ptr() — V8 callbacks are re-entrant; borrow_mut() panics. See util.rs.
                let host_ptr: *mut JsContextHost = (*context_host).as_ptr();
                if let Some(stored) = crate::script_exception::stored_script_exception(scope, error_constructor) {
                    let error = v8::Local::new(scope, &stored.value);
                    // 没有脚本位置的异常（如抛出数字）按 Chrome 报告文档地址。SAFETY: 只读当前文档地址。
                    let filename = if stored.filename.is_empty() { unsafe { &*host_ptr }.document_url().to_string() } else { stored.filename.clone() };
                    return dispatch_window_error_event_with_details(scope, host_ptr, &stored.message, &filename, stored.line, stored.column, Some(error)).map_err(anyhow::Error::msg);
                }
                let error_constructor = error_constructor.or_else(|| crate::script_exception::import_map_error_constructor(message));
                let global = scope.get_current_context().global(scope);
                let message_value = v8_string(scope, message)
                    .ok_or_else(|| anyhow!("failed to allocate reportError message"))?;
                let error_value = window_script_failure_error_value(scope, global, error_constructor, message_value);
                // 解析、属性等错误没有脚本位置，Chrome 报告文档地址与 `Uncaught <类型>: ` 前缀。
                let prefix = match error_constructor {
                    Some(ScriptErrorConstructorKind::TypeError) => "Uncaught TypeError: ",
                    Some(ScriptErrorConstructorKind::SyntaxError) => "Uncaught SyntaxError: ",
                    _ => "",
                };
                // SAFETY: 同上，只读当前文档地址。
                let document_url = unsafe { &*host_ptr }.document_url().to_string();
                let filename = if prefix.is_empty() { filename.unwrap_or_default() } else { &document_url };
                dispatch_window_error_event_with_details(scope, host_ptr, &format!("{prefix}{message}"), filename, 0, 0, Some(error_value))
                .map_err(anyhow::Error::msg)
            })
    }
}

fn window_script_failure_error_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    error_constructor: Option<ScriptErrorConstructorKind>,
    message: v8::Local<'s, v8::String>,
) -> v8::Local<'s, v8::Value> {
    let constructor = match error_constructor {
        Some(ScriptErrorConstructorKind::WebAssemblyCompileError) => {
            original_webassembly_error_constructor(
                scope,
                global,
                ORIGINAL_WEBASSEMBLY_COMPILE_ERROR_CONSTRUCTOR_SLOT,
            )
        }
        Some(ScriptErrorConstructorKind::WebAssemblyLinkError) => {
            original_webassembly_error_constructor(
                scope,
                global,
                ORIGINAL_WEBASSEMBLY_LINK_ERROR_CONSTRUCTOR_SLOT,
            )
        }
        _ => None,
    };
    constructor
        .and_then(|constructor| constructor.new_instance(scope, &[message.into()]))
        .map(v8::Local::<v8::Value>::from)
        .unwrap_or_else(|| match error_constructor {
            Some(ScriptErrorConstructorKind::SyntaxError) => {
                v8::Exception::syntax_error(scope, message)
            }
            Some(ScriptErrorConstructorKind::TypeError) => {
                moli_v8_util::type_error(scope, message)
            }
            _ => v8::Exception::error(scope, message),
        })
}

fn original_webassembly_error_constructor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    original_slot: &str,
) -> Option<v8::Local<'s, v8::Function>> {
    get_private_value(scope, global, original_slot)
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
}
