//! 页面入口及宿主 WebIDL 控制。

use anyhow::{Context, Result, ensure};
use moli_webapi_declare::debug;
use moli_v8_util::{get_private_value, private_key};
use std::rc::Rc;
use crate::util::{throw_type_error, v8str};
use crate::v8_execution_watchdog::{SCRIPT_TURN_WATCHDOG_TIMEOUT, V8ExecutionWatchdog, V8ExecutionWatchdogKind, V8ExecutionWatchdogOutcome};

mod create_function;
mod reorder;

const HOST_CONTROLLER: &str = "__moliHostWebIdlController";
struct HostTurn;
struct HostTurnGuard<'s>(v8::Local<'s, v8::Context>);

impl Drop for HostTurnGuard<'_> {
    fn drop(&mut self) { let _ = self.0.remove_slot::<HostTurn>(); }
}

/// 在页面脚本前保存重排所需的原生检查器；绑定失败返回错误，不注册接管。
pub(super) fn prepare_window<'s>(scope: &mut v8::PinScope<'s, '_>, global: v8::Local<'s, v8::Object>) -> Result<()> {
    reorder::capture_checker(scope, global)
}

/// 为当前 Window 安装 WebIDL 入口；scope/global/huaibao 属于同一 Realm，成功返回空，绑定失败报错，不按 URL 筛选。
pub(super) fn attach<'s>(scope: &mut v8::PinScope<'s, '_>, global: v8::Local<'s, v8::Object>, huaibao: v8::Local<'s, v8::Object>) -> Result<()> {
    let webidl = v8::Object::new(scope);
    bind_methods(scope, global, webidl, false)?;
    ensure!(huaibao.create_data_property(scope, v8str(scope, "webidl").into(), webidl.into()) == Some(true), "failed to expose huaibao.webidl");
    Ok(())
}

/// 复用相同的绑定和品牌校验；宿主方法仅在同步控制调用期间允许变更状态。
fn bind_methods<'s>(scope: &mut v8::PinScope<'s, '_>, global: v8::Local<'s, v8::Object>, target: v8::Local<'s, v8::Object>, host_only: bool) -> Result<()> {
    let authority = v8::Boolean::new(scope, host_only);
    let install = v8::Function::builder(install_callback).data(authority.into()).length(2)
        .constructor_behavior(v8::ConstructorBehavior::Throw).build(scope).context("could not bind webidlinstall")?;
    let restore = v8::Function::builder(restore_callback).data(authority.into()).length(1)
        .constructor_behavior(v8::ConstructorBehavior::Throw).build(scope).context("could not bind webidlrestore")?;
    let call_original = v8::Function::builder(call_original_callback).length(2)
        .constructor_behavior(v8::ConstructorBehavior::Throw).build(scope).context("could not bind webidlcalloriginal")?;
    let reorder = reorder::bind(scope, global, host_only)?;
    let create = create_function::bind(scope, authority)?;
    for (name, function) in [("webidlinstall", install), ("webidlrestore", restore), ("webidlcalloriginal", call_original), ("webidlreorder", reorder), ("createFunction", create)] {
        let key = v8str(scope, name);
        function.set_name(key);
        ensure!(target.create_data_property(scope, key.into(), function.into()) == Some(true), "failed to expose {name}");
    }
    Ok(())
}

/// 在当前宿主控制调用期间允许变更；无权限时抛出 TypeError，由调用方立即返回。
fn require_host_turn(scope: &mut v8::PinScope<'_, '_>) -> bool {
    if scope.get_current_context().get_slot::<HostTurn>().is_some() { return true; }
    throw_type_error(scope, "WebIDL changes require an active host control call");
    false
}

/// 获取当前 Realm 私有控制对象，状态由该 Window 持有；首次绑定失败返回错误。
fn host_controller<'s>(scope: &mut v8::PinScope<'s, '_>) -> Result<v8::Local<'s, v8::Object>> {
    let context = scope.get_current_context();
    let global = context.global(scope);
    if let Some(object) = get_private_value(scope, global, HOST_CONTROLLER).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        && object.get_creation_context(scope) == Some(context) { return Ok(object); }
    let target = v8::Object::new(scope);
    bind_methods(scope, global, target, true)?;
    let state = v8::Object::new(scope);
    let key = v8str(scope, "state");
    ensure!(target.create_data_property(scope, key.into(), state.into()) == Some(true), "failed to bind WebIDL host state");
    let key = private_key(scope, HOST_CONTROLLER).context("failed to create WebIDL host key")?;
    ensure!(global.set_private(scope, key, target.into()) == Some(true), "failed to retain WebIDL host controller");
    Ok(target)
}

/// 运行宿主提供的同步函数体。源码只收到私有控制对象，返回值忽略；异常、Promise 或超时返回错误，已完成修改保留。
pub(crate) fn run_host(scope: &mut v8::PinScope<'_, '_>, source: &str) -> Result<()> {
    let caught = std::pin::pin!(v8::TryCatch::new(scope));
    let scope = &mut caught.init();
    let watchdog = V8ExecutionWatchdog::arm(V8ExecutionWatchdogKind::ScriptTurn, scope.thread_safe_handle(), SCRIPT_TURN_WATCHDOG_TIMEOUT);
    let result = (|| {
        let context = scope.get_current_context();
        ensure!(context.get_slot::<HostTurn>().is_none(), "WebIDL host control is already running");
        let wrapped = format!("(function(webidl) {{\n'use strict';\n{source}\n}})");
        let code = v8::String::new(scope, &wrapped).context("failed to allocate WebIDL host source")?;
        let script = v8::Script::compile(scope, code, None).context("could not compile WebIDL host script")?;
        let function = crate::script_execution::execute_compiled_script(scope, script)
            .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok()).context("WebIDL host script did not compile to a function")?;
        let controller = host_controller(scope)?;
        let _ = context.set_slot(Rc::new(HostTurn));
        let _guard = HostTurnGuard(context);
        let receiver = v8::undefined(scope);
        let value = crate::script_execution::call_function(scope, function, receiver.into(), &[controller.into()]).context("WebIDL host script threw")?;
        ensure!(!value.is_promise(), "WebIDL host script must complete synchronously");
        Ok(())
    })();
    ensure!(watchdog.disarm() != V8ExecutionWatchdogOutcome::TimedOut, "WebIDL host script timed out");
    if result.is_err() && let Some(message) = scope.message() {
        anyhow::bail!("WebIDL host script: {}", message.get(scope).to_rust_string_lossy(scope));
    }
    result
}

/// 接收原生目标与同 Realm 回调，返回撤销 token，无效调用抛 TypeError。
fn install_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s>) {
    if args.data().is_true() && !require_host_turn(scope) { return; }
    match debug::install(scope, args.get(0), args.get(1)) {
        Ok(token) => rv.set(token.into()),
        Err(error) => throw_type_error(scope, error),
    }
}

/// 接收 token，返回本次是否撤销了当前 Realm 的注册。
fn restore_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s>) {
    if args.data().is_true() && !require_host_turn(scope) { return; }
    rv.set_bool(debug::restore(scope, args.get(0)));
}

/// 接收当前 token、原生 receiver 及实参，返回原调用结果。无效 token 抛 TypeError，原调用异常保持原样。
fn call_original_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s>) {
    if args.length() < 2 {
        throw_type_error(scope, "WebIDL original call requires a token and receiver");
        return;
    }
    let values = (2..args.length()).map(|index| args.get(index)).collect::<Vec<_>>();
    match debug::call_original(scope, args.get(0), args.get(1), &values) {
        Ok(Some(value)) => rv.set(value),
        Ok(None) => {},
        Err(error) => throw_type_error(scope, error),
    }
}
