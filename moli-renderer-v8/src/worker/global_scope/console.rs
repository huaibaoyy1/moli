//! Worker console bindings and forwarding to captured native console methods.

use super::*;

const WORKER_ORIGINAL_CONSOLE_SLOT: &str = "__moliWorkerOriginalConsole";

#[derive(WebApiObject)]
#[webapi(plain)]
struct WorkerGlobalConsoleDeclaration<'scope> {
    #[webapi(data_property)]
    console: v8::Local<'scope, v8::Object>,
}

pub(super) fn install_console<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) -> Result<()> {
    let console_key = v8str(scope, "console");
    if let Some(original_console) = global.get(scope, console_key.into()) {
        set_private_value(
            scope,
            global,
            WORKER_ORIGINAL_CONSOLE_SLOT,
            original_console,
        );
    }
    let _ = global.delete(scope, console_key.into());

    let console = crate::context_bootstrap::build_console_object(scope, console_log_callback, false)
        .map_err(|error| anyhow!("failed to create worker console: {error}"))?;

    WorkerGlobalConsoleDeclaration::new(console)
        .initialize(scope, global)
        .map_err(|error| anyhow!("failed to initialize worker console: {error}"))
}

fn format_console_args(
    scope: &mut v8::PinScope<'_, '_>,
    args: &v8::FunctionCallbackArguments<'_>,
) -> String {
    let mut parts = Vec::new();
    for i in 0..args.length() {
        let val = args.get(i);
        if let Some(s) = val.to_detail_string(scope) {
            parts.push(s.to_rust_string_lossy(scope));
        }
    }
    parts.join(" ")
}

fn console_arg_snapshots_json(
    scope: &mut v8::PinScope<'_, '_>,
    args: &v8::FunctionCallbackArguments<'_>,
) -> Vec<serde_json::Value> {
    let mut snapshots = Vec::with_capacity(args.length().max(0) as usize);
    for index in 0..args.length() {
        snapshots.push(crate::context_bootstrap::console_arg_remote_object_json(
            scope,
            args.get(index),
        ));
    }
    snapshots
}

/// 转发Worker console；参数为命令索引和原始调用，返回原生结果；保持parent消息/参数快照，断开的parent发送失败沿用原忽略策略，原生调用异常保留。
fn console_log_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(level) = crate::context_bootstrap::console_method_name(scope, &args) else { return; };
    if level == "assert" && args.get(0).boolean_value(scope) { rv.set_undefined(); return; }
    if matches!(level, "debug" | "error" | "info" | "log" | "warn" | "dir" | "dirxml" | "table" | "trace" | "group" | "groupCollapsed" | "assert") {
        let text = format_console_args(scope, &args);
        let message = format!("{level}: {text}");
        let snapshots = console_arg_snapshots_json(scope, &args);
        let stack = crate::context_bootstrap::current_console_stack(scope);
        if let Some(state) = get_worker_state(scope) { let parent = state.borrow().parent_tx.clone(); let _ = parent.send(WorkerToParentMessage::Console(WorkerConsoleMessage { message, args: snapshots, stack })); }
    }
    if let Some(value) = call_original_worker_console_method(scope, &args, level) {
        rv.set(value);
        #[cfg(not(feature = "devtools-protocol"))]
        crate::context_bootstrap::observe_console_arguments(scope, &args, level);
    }
}

fn call_original_worker_console_method<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    method_name: &'static str,
) -> Option<v8::Local<'s, v8::Value>> {
    let global = scope.get_current_context().global(scope);
    let Some(original_console) = get_private_value(scope, global, WORKER_ORIGINAL_CONSOLE_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    else {
        return None;
    };
    let Some(method) = original_console
        .get(scope, v8str(scope, method_name).into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
    else {
        return None;
    };

    let mut forwarded_args = Vec::with_capacity(args.length().max(0) as usize);
    for index in 0..args.length() {
        forwarded_args.push(args.get(index));
    }
    method.call(scope, original_console.into(), &forwarded_args)
}
