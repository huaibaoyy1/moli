//! Page 与 Worker 共用的直接 V8 执行器；不持有调试会话或协议对象。

#[path = "execution/value.rs"]
mod value;

use anyhow::{Result, anyhow};
use serde_json::{Value, json};
use std::{cell::Cell, pin::pin};

thread_local! { static HOST_EVALUATION: Cell<usize> = const { Cell::new(0) }; }

pub(crate) enum ExecutionOutcome {
    Complete(Value),
    Pending(PendingExecution),
}

pub(crate) struct PendingExecution {
    promise: v8::Global<v8::Promise>,
    context: v8::Global<v8::Context>,
}

struct HostEvaluationScope(bool);

pub(crate) struct ExecutionContextIdentity(pub(crate) i64);

/// 返回当前 Realm 的内部执行标识；上下文尚未注册时返回0，正常console不依赖Inspector实例。
pub(crate) fn current_execution_context_id(scope: &v8::PinScope<'_, '_>) -> i64 {
    #[cfg(feature = "devtools-protocol")]
    {
        i64::from(v8::inspector::V8Inspector::execution_context_id(
            scope.get_current_context(),
        ))
    }
    #[cfg(not(feature = "devtools-protocol"))]
    {
        scope
            .get_current_context()
            .get_slot::<ExecutionContextIdentity>()
            .map_or(0, |identity| identity.0)
    }
}

/// 编译受信任的宿主内部源码；权限仅在编译栈内有效，失败由调用方TryCatch接收。
pub(crate) fn compile_internal<'s>(
    scope: &v8::PinScope<'s, '_>,
    source: v8::Local<'s, v8::String>,
) -> Option<v8::Local<'s, v8::Script>> {
    let _policy = HostEvaluationScope::new(true);
    v8::Script::compile(scope, source, None)
}

impl HostEvaluationScope {
    fn new(enabled: bool) -> Self {
        if enabled {
            HOST_EVALUATION.with(|depth| depth.set(depth.get() + 1));
        }
        Self(enabled)
    }
}

impl Drop for HostEvaluationScope {
    fn drop(&mut self) {
        if self.0 {
            HOST_EVALUATION.with(|depth| depth.set(depth.get() - 1));
        }
    }
}

/// 返回当前同步宿主调用是否获准绕过 CSP；无参数、无副作用、不会失败。
pub(crate) fn allows_host_code_generation() -> bool {
    HOST_EVALUATION.with(|depth| depth.get() != 0)
}

/// 在已进入的目标 Realm 编译执行 expression；await_promise 保留最终 Promise，bypass_csp 仅覆盖当前栈。
/// 返回值为可传输结果或待续句柄；分配失败返回错误，JS 异常以 exception 返回；调用方负责完成微任务边界。
pub(crate) fn begin(
    scope: &mut v8::PinScope<'_, '_>,
    expression: &str,
    await_promise: bool,
    bypass_csp: bool,
) -> Result<ExecutionOutcome> {
    let _policy = HostEvaluationScope::new(bypass_csp);
    let catch = pin!(v8::TryCatch::new(scope));
    let scope = &mut catch.init();
    let source = v8::String::new(scope, expression)
        .ok_or_else(|| anyhow!("failed to allocate evaluation source"))?;
    let Some(script) = v8::Script::compile(scope, source, None) else {
        let error = scope.exception();
        return Ok(ExecutionOutcome::Complete(exception(scope, error)));
    };
    let Some(result) = crate::script_execution::execute_compiled_script(scope, script) else {
        let error = scope.exception();
        return Ok(ExecutionOutcome::Complete(exception(scope, error)));
    };
    if await_promise && let Ok(promise) = v8::Local::<v8::Promise>::try_from(result) {
        promise.mark_as_handled();
        let pending = PendingExecution {
            promise: v8::Global::new(scope, promise),
            context: v8::Global::new(scope, scope.get_current_context()),
        };
        // 即使Promise已兑现，按值快照也须位于调用方的微任务完成边界之后。
        return Ok(ExecutionOutcome::Pending(pending));
    }
    value::serialize(scope, result).map(ExecutionOutcome::Complete)
}

/// 执行宿主控制表达式：编译成以 `huaibao` 为形参的函数，传入安装时保存的原始方法表。
///
/// 表达式里的 `huaibao` 解析到形参而不是 `window.huaibao`，页面替换或修改全局对象不会劫持宿主调用。
/// 返回形状、Promise 等待与 [`begin`] 相同（始终等待最终 Promise）。
///
/// # 参数
/// - `scope`：已进入的目标 Window Realm；
/// - `expression`：宿主生成的调用表达式（如 `huaibao.clock.state()`），不得来自页面。
///
/// # 错误
/// 分配失败返回 `Err`；当前 Realm 没有 `huaibao`、编译或执行抛错时以 `exception` 结果返回。
pub(crate) fn begin_host_control(scope: &mut v8::PinScope<'_, '_>, expression: &str) -> Result<ExecutionOutcome> {
    let _policy = HostEvaluationScope::new(true);
    let catch = pin!(v8::TryCatch::new(scope));
    let scope = &mut catch.init();
    let Some(table) = crate::context_bootstrap::huaibao::host_table(scope) else {
        return Ok(ExecutionOutcome::Complete(json!({ "exception": "huaibao host controls are unavailable in this Realm" })));
    };
    let body = v8::String::new(scope, &format!("return ({expression}\n);")).ok_or_else(|| anyhow!("failed to allocate host control source"))?;
    let parameter = v8::String::new(scope, "huaibao").ok_or_else(|| anyhow!("failed to allocate host control parameter"))?;
    let mut source = v8::script_compiler::Source::new(body, None);
    let compiled = v8::script_compiler::compile_function(scope, &mut source, &[parameter], &[], v8::script_compiler::CompileOptions::NoCompileOptions, v8::script_compiler::NoCacheReason::NoReason);
    let Some(function) = compiled else {
        let error = scope.exception();
        return Ok(ExecutionOutcome::Complete(exception(scope, error)));
    };
    let receiver = v8::undefined(scope).into();
    let Some(result) = function.call(scope, receiver, &[table.into()]) else {
        let error = scope.exception();
        return Ok(ExecutionOutcome::Complete(exception(scope, error)));
    };
    if let Ok(promise) = v8::Local::<v8::Promise>::try_from(result) {
        promise.mark_as_handled();
        let pending = PendingExecution { promise: v8::Global::new(scope, promise), context: v8::Global::new(scope, scope.get_current_context()) };
        return Ok(ExecutionOutcome::Pending(pending));
    }
    value::serialize(scope, result).map(ExecutionOutcome::Complete)
}

/// 在相同 Isolate 检查 pending 的最终值；未完成返回 None，异常/值沿原宿主结果形状返回。
/// 不运行微任务或阻塞线程；调用方须在目标存活时轮询，取消时直接释放句柄。
pub(crate) fn poll(
    scope: &mut v8::PinScope<'_, '_>,
    pending: &PendingExecution,
) -> Result<Option<Value>> {
    let context = v8::Local::new(scope, &pending.context);
    let scope = &mut v8::ContextScope::new(scope, context);
    let promise = v8::Local::new(scope, &pending.promise);
    match promise.state() {
        v8::PromiseState::Pending => Ok(None),
        v8::PromiseState::Fulfilled => {
            let result = promise.result(scope);
            value::serialize(scope, result).map(Some)
        }
        v8::PromiseState::Rejected => {
            let result = promise.result(scope);
            Ok(Some(
                json!({ "exception": result.to_string(scope).map(|text| text.to_rust_string_lossy(scope)).unwrap_or_else(|| "Promise rejected".to_owned()) }),
            ))
        }
    }
}

fn exception(scope: &mut v8::PinScope<'_, '_>, error: Option<v8::Local<'_, v8::Value>>) -> Value {
    let description = error
        .and_then(|value| value.to_string(scope))
        .map(|text| text.to_rust_string_lossy(scope))
        .unwrap_or_else(|| "JavaScript execution terminated".to_owned());
    json!({ "exception": description })
}

#[cfg(test)]
#[path = "execution/tests.rs"]
mod tests;
