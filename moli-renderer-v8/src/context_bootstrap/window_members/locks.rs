//! `navigator.locks`：按名称互斥地执行页面回调。
//!
//! shortcut: 锁只在同一 Realm 内互斥，看不到其他 iframe 与 Worker 持有的锁; 页面依赖跨上下文互斥时改为按源共享的锁表。

use std::{cell::RefCell, rc::Rc};

use moli_webapi_declare::v8;

use crate::abort_signal_route::ResolvedAbortSignal;
use crate::context_bootstrap::{bulk_surface::set_bulk_value, constructors::data_objects::new_interface_object, crypto::random_uuid};
use crate::util::{context_host_ptr_from_global_bridge, throw_type_error, v8_string, v8str};
use crate::web_api_interfaces;

/// 请求所处阶段；`Detached` 是 `ifAvailable` 未拿到锁、正在以 `null` 执行回调的请求，不占用锁。
#[derive(Clone, Copy, PartialEq, Eq)]
enum State { Pending, Held, Detached }

struct Request {
    id: u64,
    name: String,
    shared: bool,
    if_available: bool,
    state: State,
    callback: v8::Global<v8::Function>,
    resolver: v8::Global<v8::PromiseResolver>,
    signal: Option<(v8::Global<v8::Object>, v8::Global<v8::Function>)>,
}

/// 一个 Realm 的锁表，请求按到达顺序排列。
#[derive(Default)]
struct Locks { next_id: u64, client_id: String, requests: Vec<Request> }

impl Locks {
    /// 下标处的等待请求能否立即获得锁：同名锁兼容，且前面没有同名请求在等待。
    fn grantable(&self, index: usize) -> bool {
        let request = &self.requests[index];
        self.requests.iter().enumerate().filter(|(_, other)| other.name == request.name).all(|(other_index, other)| match other.state {
            State::Pending => other_index >= index,
            State::Held => other.shared && request.shared,
            State::Detached => true,
        })
    }
}

/// 取得当前 Realm 的锁表，首次使用时创建。
fn locks(scope: &mut v8::PinScope<'_, '_>) -> Rc<RefCell<Locks>> {
    let context = scope.get_current_context();
    if let Some(locks) = context.get_slot::<RefCell<Locks>>() { return locks; }
    let client_id = random_uuid().unwrap_or_default().replace('-', "").to_uppercase();
    let locks = Rc::new(RefCell::new(Locks { client_id, ..Locks::default() }));
    context.set_slot(locks.clone());
    locks
}

/// 当前 Realm 的文档是否已失效（例如所属框架已移除）；Worker 没有文档，始终返回 `false`。
pub(in crate::context_bootstrap) fn document_is_inactive(scope: &mut v8::PinScope<'_, '_>) -> bool {
    context_host_ptr_from_global_bridge(scope).is_some_and(|host| unsafe { &*host }.current_runtime_window_execution_context_identity(scope).is_none())
}

/// 文档已失效或来源不透明时抛出对应的 `DOMException` 并返回 `true`。
fn reject_inactive_document(scope: &mut v8::PinScope<'_, '_>) -> bool {
    let inactive = document_is_inactive(scope);
    if inactive { crate::context_bootstrap::throw_dom_exception_value(scope, "The document is not active.", "InvalidStateError"); return true; }
    let denied = crate::context_bootstrap::storage_buckets::current_storage_denial(scope).is_some();
    if denied { crate::context_bootstrap::throw_dom_exception_value(scope, "Access to the Locks API is denied in this context.", "SecurityError"); }
    denied
}

/// 安排一次授予检查；与 Chrome 一致，锁回调总在新任务中执行，不会与 `request()` 同步。
fn schedule(scope: &mut v8::PinScope<'_, '_>) {
    let Some(callback) = v8::Function::builder(grant_callback).build(scope) else { return; };
    match context_host_ptr_from_global_bridge(scope) {
        Some(host) => unsafe { &mut *host }.queue_internal_task_after(scope, callback, 0),
        None => crate::worker::queue_worker_internal_task_after(scope, callback, 0),
    };
}

/// 从回调 data 取回请求编号。
fn request_id(args: &v8::FunctionCallbackArguments<'_>) -> u64 {
    v8::Local::<v8::BigInt>::try_from(args.data()).map_or(u64::MAX, |id| id.u64_value().0)
}

/// 建立带请求编号的内部函数。
fn request_function<'s>(scope: &mut v8::PinScope<'s, '_>, id: u64, callback: impl v8::MapFnTo<v8::FunctionCallback>) -> Option<v8::Local<'s, v8::Function>> {
    let data = v8::BigInt::new_from_u64(scope, id);
    v8::Function::builder(callback).data(data.into()).build(scope)
}

/// 从锁表移除请求；请求已被抢占或中止时返回 `None`。
fn take(scope: &mut v8::PinScope<'_, '_>, id: u64) -> Option<Request> {
    let locks = locks(scope);
    let mut locks = locks.borrow_mut();
    let index = locks.requests.iter().position(|request| request.id == id)?;
    Some(locks.requests.remove(index))
}

/// 依次授予当前所有可获得的锁；回调可能重入 `request()`，因此每次重新查找，不持有借用。
fn grant_callback<'s>(scope: &mut v8::PinScope<'s, '_>, _args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let locks = locks(scope);
    loop {
        let id = {
            let mut locks = locks.borrow_mut();
            let next = (0..locks.requests.len()).filter(|index| locks.requests[*index].state == State::Pending).find_map(|index| {
                let grantable = locks.grantable(index);
                (grantable || locks.requests[index].if_available).then_some((index, grantable))
            });
            let Some((index, grantable)) = next else { return; };
            locks.requests[index].state = if grantable { State::Held } else { State::Detached };
            locks.requests[index].id
        };
        run(scope, id);
    }
}

/// 执行请求的回调，并在其结果确定后释放锁。
fn run<'s>(scope: &mut v8::PinScope<'s, '_>, id: u64) {
    let (callback, name, shared, held, signal) = {
        let locks = locks(scope);
        let mut locks = locks.borrow_mut();
        let Some(request) = locks.requests.iter_mut().find(|request| request.id == id) else { return; };
        (request.callback.clone(), request.name.clone(), request.shared, request.state == State::Held, request.signal.take())
    };
    // 授予之后中止信号不再起作用。
    if let Some((signal, algorithm)) = signal {
        let (signal, algorithm) = (v8::Local::new(scope, &signal), v8::Local::new(scope, &algorithm));
        if let Some(signal) = ResolvedAbortSignal::resolve(scope, signal) { signal.unregister_algorithm(scope, algorithm); }
    }
    let mut argument: v8::Local<'s, v8::Value> = v8::null(scope).into();
    if held && let Some(lock) = new_interface_object(scope, "Lock") {
        let name = v8_string(scope, &name).unwrap_or_else(|| v8::String::empty(scope));
        set_bulk_value(scope, lock, "Lock::name", name.into());
        let mode = v8str(scope, mode_name(shared));
        set_bulk_value(scope, lock, "Lock::mode", mode.into());
        argument = lock.into();
    }
    let callback = v8::Local::new(scope, &callback);
    let undefined = v8::undefined(scope).into();
    let result = {
        let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
        let try_catch = &mut try_catch.init();
        match callback.call(try_catch, undefined, &[argument]) {
            Some(value) => Ok(v8::Global::new(try_catch, value)),
            // 没有异常值说明执行被终止，此时保持锁与 Promise 不变。
            None => match try_catch.exception() { Some(error) => Err(v8::Global::new(try_catch, error)), None => return },
        }
    };
    let Some(waiting) = v8::PromiseResolver::new(scope) else { return; };
    match result {
        Ok(value) => { let value = v8::Local::new(scope, &value); let _ = waiting.resolve(scope, value); }
        Err(error) => { let error = v8::Local::new(scope, &error); let _ = waiting.reject(scope, error); }
    }
    if let (Some(fulfilled), Some(rejected)) = (request_function(scope, id, fulfilled_callback), request_function(scope, id, rejected_callback)) {
        let _ = waiting.get_promise(scope).then2(scope, fulfilled, rejected);
    }
}

/// 回调结果兑现：释放锁并兑现 `request()` 的 Promise。
fn fulfilled_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(request) = take(scope, request_id(&args)) else { return; };
    let _ = v8::Local::new(scope, &request.resolver).resolve(scope, args.get(0));
    schedule(scope);
}

/// 回调抛错或结果被拒绝：释放锁并以同一原因拒绝。
fn rejected_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(request) = take(scope, request_id(&args)) else { return; };
    let _ = v8::Local::new(scope, &request.resolver).reject(scope, args.get(0));
    schedule(scope);
}

/// 中止算法：移除仍在等待的请求并以信号的原因拒绝，之后重新检查排在它后面的请求。
fn abort_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(request) = take(scope, request_id(&args)) else { return; };
    let Some((signal, _)) = &request.signal else { return; };
    let signal = v8::Local::new(scope, signal);
    let reason = super::scheduler::abort_reason(scope, signal);
    let _ = v8::Local::new(scope, &request.resolver).reject(scope, reason);
    schedule(scope);
}

fn mode_name(shared: bool) -> &'static str { if shared { "shared" } else { "exclusive" } }

/// 已转换的 `LockOptions`。
#[derive(Default)]
struct Options<'s> { if_available: bool, shared: bool, steal: bool, signal: Option<v8::Local<'s, v8::Object>> }

/// 按 WebIDL 字典顺序读取选项；转换失败或页面 getter 抛错时返回 `None`，异常已抛出。
fn read_options<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<Options<'s>> {
    let mut options = Options::default();
    if value.is_null_or_undefined() { return Some(options); }
    let Ok(object) = v8::Local::<v8::Object>::try_from(value) else { throw_type_error(scope, "The provided value is not of type 'LockOptions'."); return None; };
    let member = |scope: &mut v8::PinScope<'s, '_>, name: &'static str| { let key = v8str(scope, name); object.get(scope, key.into()) };
    options.if_available = member(scope, "ifAvailable")?.boolean_value(scope);
    let mode = member(scope, "mode")?;
    if !mode.is_undefined() {
        let mode = mode.to_string(scope)?.to_rust_string_lossy(scope);
        if !matches!(mode.as_str(), "shared" | "exclusive") {
            throw_type_error(scope, &format!("Failed to read the 'mode' property from 'LockOptions': The provided value '{mode}' is not a valid enum value of type LockMode."));
            return None;
        }
        options.shared = mode == "shared";
    }
    let signal = member(scope, "signal")?;
    if !signal.is_undefined() {
        options.signal = v8::Local::<v8::Object>::try_from(signal).ok().filter(|signal| ResolvedAbortSignal::resolve(scope, *signal).is_some());
        if options.signal.is_none() { throw_type_error(scope, "Failed to read the 'signal' property from 'LockOptions': Failed to convert value to 'AbortSignal'."); return None; }
    }
    options.steal = member(scope, "steal")?.boolean_value(scope);
    Some(options)
}

/// `LockManager.request(name[, options], callback)`；同步抛出的异常由声明层转为被拒绝的 Promise。
pub(in crate::context_bootstrap) fn request_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if args.length() < 2 { moli_webapi_declare::__private::throw_missing_arguments(scope, 2, args.length()); return; }
    if !web_api_interfaces::LockManager::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let Some(name) = args.get(0).to_string(scope).map(|name| name.to_rust_string_lossy(scope)) else { return; };
    // 重载按实参个数选择：两个实参时第二个是回调，否则依次为选项与回调。
    let callback_index = if args.length() == 2 { 1 } else { 2 };
    let options = if callback_index == 2 { let Some(options) = read_options(scope, args.get(1)) else { return; }; options } else { Options::default() };
    let Ok(callback) = v8::Local::<v8::Function>::try_from(args.get(callback_index)) else { throw_type_error(scope, &format!("parameter {} is not of type 'Function'.", callback_index + 1)); return; };
    if reject_inactive_document(scope) { return; }
    let unsupported = if name.starts_with('-') { Some("Names cannot start with '-'.") }
        else if options.steal && options.if_available { Some("The 'steal' and 'ifAvailable' options cannot be used together.") }
        else if options.steal && options.shared { Some("The 'steal' option may only be used with 'exclusive' locks.") }
        else if options.signal.is_some() && options.steal { Some("The 'signal' and 'steal' options cannot be used together.") }
        else if options.signal.is_some() && options.if_available { Some("The 'signal' and 'ifAvailable' options cannot be used together.") }
        else { None };
    if let Some(message) = unsupported { crate::context_bootstrap::throw_dom_exception_value(scope, message, "NotSupportedError"); return; }
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return; };
    rv.set(resolver.get_promise(scope).into());
    if let Some(signal) = options.signal && ResolvedAbortSignal::resolve(scope, signal).is_some_and(|signal| signal.is_aborted(scope)) {
        let reason = super::scheduler::abort_reason(scope, signal);
        let _ = resolver.reject(scope, reason);
        return;
    }
    let locks = locks(scope);
    let id = { let mut locks = locks.borrow_mut(); locks.next_id += 1; locks.next_id };
    let signal = options.signal.and_then(|signal| {
        let algorithm = request_function(scope, id, abort_callback)?;
        ResolvedAbortSignal::resolve(scope, signal)?.register_algorithm(scope, algorithm);
        Some((v8::Global::new(scope, signal), v8::Global::new(scope, algorithm)))
    });
    let request = Request { id, name, shared: options.shared, if_available: options.if_available, state: State::Pending, callback: v8::Global::new(scope, callback), resolver: v8::Global::new(scope, resolver), signal };
    if options.steal {
        // 抢占：持有同名锁的请求全部失效，新请求排到最前。
        let stolen = {
            let mut locks = locks.borrow_mut();
            let (stolen, kept) = std::mem::take(&mut locks.requests).into_iter().partition::<Vec<_>, _>(|held| held.state == State::Held && held.name == request.name);
            locks.requests = kept;
            locks.requests.insert(0, request);
            stolen
        };
        for held in stolen {
            let error = crate::context_bootstrap::new_dom_exception_value(scope, "Lock broken by another request with the 'steal' option.", "AbortError");
            let _ = v8::Local::new(scope, &held.resolver).reject(scope, error);
        }
    } else {
        locks.borrow_mut().requests.push(request);
    }
    schedule(scope);
}

/// `LockManager.query()`：返回已持有与等待中的锁。
pub(in crate::context_bootstrap) fn query_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::LockManager::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if reject_inactive_document(scope) { return; }
    let locks = locks(scope);
    let locks = locks.borrow();
    let result = v8::Object::new(scope);
    for (key, state) in [("held", State::Held), ("pending", State::Pending)] {
        let entries = locks.requests.iter().filter(|request| request.state == state).map(|request| {
            let entry = v8::Object::new(scope);
            for (key, value) in [("clientId", locks.client_id.as_str()), ("mode", mode_name(request.shared)), ("name", request.name.as_str())] {
                let value = v8_string(scope, value).unwrap_or_else(|| v8::String::empty(scope));
                let _ = entry.create_data_property(scope, v8str(scope, key).into(), value.into());
            }
            entry.into()
        }).collect::<Vec<v8::Local<'s, v8::Value>>>();
        let entries = v8::Array::new_with_elements(scope, &entries);
        let _ = result.create_data_property(scope, v8str(scope, key).into(), entries.into());
    }
    rv.set(result.into());
}
