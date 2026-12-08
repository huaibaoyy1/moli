use std::{cell::RefCell, collections::HashMap, rc::Rc, time::{Duration, Instant}};
use anyhow::Result;
use moli_webapi_declare::WebApiObject;
use serde_json::Value;
use tokio::sync::oneshot;
use crate::{util::{context_host_ptr_from_global_bridge, get_private_value, set_private_value, throw_type_error}, worker::WorkerTimerAction};

const RESOLVER: &str = "__moliWorkerControlResolver";
const REQUEST: &str = "__moliWorkerControlRequest";
const CALLBACK: &str = "__moliWorkerControlCallback";

#[derive(Default, WebApiObject)]
#[webapi(plain)]
struct Workers {
    #[webapi(method = "controlTimers", length = 2, callback = control_timers)]
    control_timers: (),
}

struct Pending { receiver: oneshot::Receiver<Result<Value, String>>, deadline: Instant }
#[derive(Default)]
struct Requests { next: u32, pending: HashMap<u32, Pending> }

/// 创建Window宿主入口；参数为所属Realm作用域，返回原生对象或绑定错误；Worker全局不安装该对象，不暴露线程控制器。
pub(super) fn build<'s>(scope: &mut v8::PinScope<'s, '_>) -> Result<v8::Local<'s, v8::Object>> { Ok(Workers::default().bind(scope)?) }

/// 取得调用Realm纯Rust请求表；参数为作用域，返回Rc，无错误；表中不保存V8引用，owner销毁时释放未完成接收端，避免Context自引用环。
fn requests(scope: &mut v8::PinScope<'_, '_>) -> Rc<RefCell<Requests>> {
    let context = scope.get_current_context();
    context.get_slot::<RefCell<Requests>>().unwrap_or_else(|| { let state = Rc::new(RefCell::new(Requests::default())); context.set_slot(state.clone()); state })
}

/// 按原生内部真实任务等待响应；参数为作用域/私有callback，返回是否登记成功；owner失效返回false，不使用用户setTimeout或虚拟时间。
fn queue<'s>(scope: &mut v8::PinScope<'s, '_>, callback: v8::Local<'s, v8::Function>) -> bool {
    let Some(host) = context_host_ptr_from_global_bridge(scope) else { return false; };
    // shortcut: 控制响应目前最多每1ms检查一次，批量控制频率变高时改为独立owner完成任务源。
    unsafe { &mut *host }.queue_internal_task_after(scope, callback, 1)
}

/// 在调用Realm结算Promise；参数为作用域、仅由原生创建的私有data及JSON结果，无返回值；序列化失败或控制错误拒绝Promise，不抛跨线程V8对象。
fn settle<'s>(scope: &mut v8::PinScope<'s, '_>, data: v8::Local<'s, v8::Object>, result: Result<Value, String>) {
    let Some(resolver) = get_private_value(scope, data, RESOLVER).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()) else { return; };
    let resolver = unsafe { v8::Local::<v8::PromiseResolver>::cast_unchecked(resolver) };
    match result.and_then(|value| serde_v8::to_v8(scope, value).map_err(|error| error.to_string())) {
        Ok(value) => { resolver.resolve(scope, value); },
        Err(error) => { if let Some(message) = v8::String::new(scope, &error) { let error = v8::Exception::type_error(scope, message); resolver.reject(scope, error); } }
    }
}

/// 处理一次非阻塞响应检查；参数为原生callback/私有data，无JS返回值；终止、关闭或真实超时拒绝Promise，完成后移除请求，不跨V8操作持有RefCell借用。
fn poll<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    let Ok(data) = v8::Local::<v8::Object>::try_from(args.data()) else { return; };
    let Some(id) = get_private_value(scope, data, REQUEST).and_then(|value| value.uint32_value(scope)) else { return; };
    let state = requests(scope);
    let result = {
        let mut state = state.borrow_mut();
        let result = match state.pending.get_mut(&id) {
            Some(pending) => match pending.receiver.try_recv() {
                Ok(value) => Some(value),
                Err(oneshot::error::TryRecvError::Closed) => Some(Err("Worker control channel is closed".into())),
                Err(oneshot::error::TryRecvError::Empty) if Instant::now() >= pending.deadline => Some(Err("Worker timer control exceeded its real timeout".into())),
                Err(oneshot::error::TryRecvError::Empty) => None,
            },
            None => Some(Err("Worker timer control is unavailable".into())),
        };
        if result.is_some() { state.pending.remove(&id); }
        result
    };
    if let Some(result) = result { settle(scope, data, result); return; }
    let callback = get_private_value(scope, data, CALLBACK).and_then(|value| v8::Local::<v8::Function>::try_from(value).ok());
    if !callback.is_some_and(|callback| queue(scope, callback)) { state.borrow_mut().pending.remove(&id); settle(scope, data, Err("Worker control owner is unavailable".into())); }
}

/// 从Window控制本Page的Dedicated Worker；参数为worker/action/可选ID，返回Promise；非法参数同步TypeError，失效目标/终止/超时异步拒绝，仅传纯Rust消息，不执行Worker注入脚本。
fn control_timers<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(worker) = v8::Local::<v8::Object>::try_from(args.get(0)) else { throw_type_error(scope, "controlTimers requires a Dedicated Worker"); return; };
    if !crate::web_api_interfaces::Worker::is_instance(scope, worker) { throw_type_error(scope, "controlTimers requires a Dedicated Worker"); return; }
    let Some(worker_id) = crate::context_bootstrap::worker_host::worker_id(scope, worker) else { throw_type_error(scope, "invalid Worker object"); return; };
    let Some(action) = args.get(1).to_string(scope).map(|value| value.to_rust_string_lossy(scope)) else { return; };
    let Ok(action) = action.parse::<WorkerTimerAction>() else { throw_type_error(scope, "unknown Worker timer action"); return; };
    let id = if action.needs_id() {
        let Some(id) = args.get(2).number_value(scope) else { return; };
        if !id.is_finite() || id < 1.0 || id > u32::MAX as f64 || id.fract() != 0.0 { throw_type_error(scope, "timer id must be a positive integer"); return; }
        Some(id as u32)
    } else { if !args.get(2).is_undefined() { throw_type_error(scope, "this Worker timer action does not accept an id"); return; } None };
    let Some(host) = context_host_ptr_from_global_bridge(scope) else { throw_type_error(scope, "Worker control requires a Window owner"); return; };
    let state = requests(scope);
    let id_request = { let mut state = state.borrow_mut(); let Some(next) = state.next.checked_add(1) else { throw_type_error(scope, "Worker control request limit exceeded"); return; }; state.next = next; next };
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return; };
    rv.set(resolver.get_promise(scope).into());
    let data = v8::Object::new(scope);
    set_private_value(scope, data, RESOLVER, resolver.into());
    set_private_value(scope, data, REQUEST, v8::Integer::new_from_unsigned(scope, id_request).into());
    let Some(callback) = v8::Function::builder(poll).data(data.into()).build(scope) else { settle(scope, data, Err("cannot allocate Worker control callback".into())); return; };
    set_private_value(scope, data, CALLBACK, callback.into());
    let receiver = unsafe { &*host }.control_worker_timers(scope, worker, worker_id, action, id);
    match receiver {
        Ok(receiver) => { state.borrow_mut().pending.insert(id_request, Pending { receiver, deadline: Instant::now() + Duration::from_secs(5) }); if !queue(scope, callback) { state.borrow_mut().pending.remove(&id_request); settle(scope, data, Err("Worker control owner is unavailable".into())); } },
        Err(error) => settle(scope, data, Err(error)),
    }
}
