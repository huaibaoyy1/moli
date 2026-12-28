//! `window.scheduler`：按优先级执行页面任务。

use std::{cell::RefCell, rc::Rc};

use moli_webapi_declare::v8;

use super::type_error;
use crate::abort_signal_route::ResolvedAbortSignal;
use crate::util::{context_host_ptr_from_global_bridge, v8str};
use crate::web_api_interfaces;

/// 三档优先级；后续（yield）任务排在同档普通任务之前。
pub(super) const PRIORITIES: [&str; 3] = ["user-blocking", "user-visible", "background"];
pub(super) const DEFAULT_PRIORITY: u8 = 1;
/// 后台任务让出的轮数，使已到期的定时器和消息先执行。
const BACKGROUND_YIELDS: u8 = 2;

struct Task {
    id: u64,
    priority: u8,
    /// 优先级来自 TaskSignal，信号变化时要跟着改。
    follows_signal: bool,
    continuation: bool,
    ready: bool,
    yields: u8,
    callback: Option<v8::Global<v8::Function>>,
    resolver: v8::Global<v8::PromiseResolver>,
    signal: Option<(v8::Global<v8::Object>, v8::Global<v8::Function>)>,
}

/// 一个 Realm 的任务队列；`current` 是正在同步执行的任务优先级，供 `yield()` 继承。
#[derive(Default)]
struct Queue { next_id: u64, tasks: Vec<Task>, current: Option<u8> }

type SharedQueue = Rc<RefCell<Queue>>;

/// 取得当前 Realm 的队列，首次使用时创建。
fn queue(scope: &mut v8::PinScope<'_, '_>) -> SharedQueue {
    let context = scope.get_current_context();
    if let Some(queue) = context.get_slot::<RefCell<Queue>>() { return queue; }
    let queue = SharedQueue::default();
    context.set_slot(queue.clone());
    queue
}

/// 向页面或 Worker 的任务队列提交一次取任务动作；`task` 为延迟到期后需要转为就绪的任务编号。
fn schedule(scope: &mut v8::PinScope<'_, '_>, task: Option<u64>, delay_ms: u64) -> bool {
    let data = v8::BigInt::new_from_u64(scope, task.unwrap_or(u64::MAX));
    let Some(callback) = v8::Function::builder(run_callback).data(data.into()).build(scope) else { return false; };
    queue_task(scope, callback, delay_ms)
}

/// 把内部回调放进页面或 Worker 的任务队列；环境已销毁时返回 `false`。
pub(in crate::context_bootstrap) fn queue_task<'s>(scope: &mut v8::PinScope<'s, '_>, callback: v8::Local<'s, v8::Function>, delay_ms: u64) -> bool {
    match context_host_ptr_from_global_bridge(scope) {
        Some(host) => unsafe { &mut *host }.queue_internal_task_after(scope, callback, delay_ms),
        None => crate::worker::queue_worker_internal_task_after(scope, callback, delay_ms),
    }
}

/// 信号的优先级改变后，更新仍在排队且跟随该信号的任务；下次取任务时按新优先级竞争。
pub(super) fn reprioritize(scope: &mut v8::PinScope<'_, '_>, signal: v8::Local<'_, v8::Object>, priority: u8) {
    for task in &mut queue(scope).borrow_mut().tasks {
        if task.follows_signal && task.signal.as_ref().is_some_and(|(owner, _)| *owner == signal) { task.priority = priority; }
    }
}

/// 从回调 data 取回任务编号。
fn task_id(args: &v8::FunctionCallbackArguments<'_>) -> u64 {
    v8::Local::<v8::BigInt>::try_from(args.data()).map_or(u64::MAX, |id| id.u64_value().0)
}

/// 执行一个优先级最高的就绪任务；延迟任务到期时先标记就绪，再与其他任务一起竞争。
fn run_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let queue = queue(scope);
    let id = task_id(&args);
    let task = {
        let mut queue = queue.borrow_mut();
        if let Some(task) = queue.tasks.iter_mut().find(|task| task.id == id) { task.ready = true; }
        let best = queue.tasks.iter().enumerate().filter(|(_, task)| task.ready).min_by_key(|(_, task)| (task.priority, !task.continuation, task.id)).map(|(index, _)| index);
        let Some(index) = best else { return; };
        if queue.tasks[index].priority == 2 && queue.tasks[index].yields < BACKGROUND_YIELDS {
            queue.tasks[index].yields += 1;
            None
        } else { Some(queue.tasks.remove(index)) }
    };
    let Some(task) = task else { schedule(scope, None, 0); return; };
    release_signal(scope, &task);
    let resolver = v8::Local::new(scope, &task.resolver);
    let undefined = v8::undefined(scope).into();
    let Some(callback) = task.callback.as_ref().map(|callback| v8::Local::new(scope, callback)) else { let _ = resolver.resolve(scope, undefined); return; };
    let previous = queue.borrow_mut().current.replace(task.priority);
    let result = {
        let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
        let try_catch = &mut try_catch.init();
        match callback.call(try_catch, undefined, &[]) {
            Some(value) => Some(Ok(v8::Global::new(try_catch, value))),
            None => try_catch.exception().map(|error| Err(v8::Global::new(try_catch, error))),
        }
    };
    queue.borrow_mut().current = previous;
    // 没有异常值说明执行被终止，此时保持 Promise 未决。
    match result {
        Some(Ok(value)) => { let value = v8::Local::new(scope, &value); let _ = resolver.resolve(scope, value); }
        Some(Err(error)) => { let error = v8::Local::new(scope, &error); let _ = resolver.reject(scope, error); }
        None => {}
    }
}

/// 解除任务与中止信号的关联。
fn release_signal(scope: &mut v8::PinScope<'_, '_>, task: &Task) {
    let Some((signal, algorithm)) = &task.signal else { return; };
    let (signal, algorithm) = (v8::Local::new(scope, signal), v8::Local::new(scope, algorithm));
    if let Some(signal) = ResolvedAbortSignal::resolve(scope, signal) { signal.unregister_algorithm(scope, algorithm); }
}

/// 中止算法：从队列移除任务并以信号的原因拒绝；任务已开始执行时不做任何事。
fn abort_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let queue = queue(scope);
    let id = task_id(&args);
    let task = { let mut queue = queue.borrow_mut(); let Some(index) = queue.tasks.iter().position(|task| task.id == id) else { return; }; queue.tasks.remove(index) };
    let Some((signal, _)) = &task.signal else { return; };
    let signal = v8::Local::new(scope, signal);
    let reason = abort_reason(scope, signal);
    let resolver = v8::Local::new(scope, &task.resolver);
    let _ = resolver.reject(scope, reason);
}

/// 读取中止原因；信号没有原因时使用标准 AbortError。
pub(super) fn abort_reason<'s>(scope: &mut v8::PinScope<'s, '_>, signal: v8::Local<'s, v8::Object>) -> v8::Local<'s, v8::Value> {
    ResolvedAbortSignal::resolve(scope, signal).and_then(|signal| signal.reason(scope)).unwrap_or_else(|| crate::native_bridge::abort::abort_error_value(scope))
}

/// 已转换的 `postTask` 选项。
struct Options<'s> { priority: Option<u8>, delay_ms: u64, signal: Option<v8::Local<'s, v8::Object>> }

/// 按 WebIDL 字典顺序读取选项；返回 Err(None) 表示页面 getter 已抛出异常。
fn read_options<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Result<Options<'s>, Option<String>> {
    let mut options = Options { priority: None, delay_ms: 0, signal: None };
    if value.is_null_or_undefined() { return Ok(options); }
    let Ok(object) = v8::Local::<v8::Object>::try_from(value) else { return Err(Some("The provided value is not of type 'SchedulerPostTaskOptions'.".to_owned())); };
    let member = |scope: &mut v8::PinScope<'s, '_>, name: &'static str| { let key = v8str(scope, name); object.get(scope, key.into()).ok_or(None::<String>) };
    let failed = |name: &str, message: &str| Err(Some(format!("Failed to read the '{name}' property from 'SchedulerPostTaskOptions': {message}")));
    let delay = member(scope, "delay")?;
    if !delay.is_undefined() {
        let number = delay.number_value(scope).ok_or(None)?.trunc();
        if !(0.0..=9_007_199_254_740_991.0).contains(&number) { return failed("delay", "Value is outside the 'unsigned long long' value range."); }
        options.delay_ms = number as u64;
    }
    let priority = member(scope, "priority")?;
    if !priority.is_undefined() {
        let name = priority.to_string(scope).ok_or(None)?.to_rust_string_lossy(scope);
        let Some(index) = PRIORITIES.iter().position(|item| *item == name) else { return failed("priority", &format!("The provided value '{name}' is not a valid enum value of type TaskPriority.")); };
        options.priority = Some(index as u8);
    }
    let signal = member(scope, "signal")?;
    if !signal.is_undefined() {
        let resolved = v8::Local::<v8::Object>::try_from(signal).ok().filter(|signal| ResolvedAbortSignal::resolve(scope, *signal).is_some());
        if resolved.is_none() { return failed("signal", "Failed to convert value to 'AbortSignal'."); }
        options.signal = resolved;
    }
    Ok(options)
}

/// `Scheduler.postTask(callback, options)`；参数错误、信号已中止或任务抛错都以拒绝的 Promise 返回。
pub(in crate::context_bootstrap) fn post_task_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return; };
    rv.set(resolver.get_promise(scope).into());
    let callback = v8::Local::<v8::Function>::try_from(args.get(0)).ok();
    let error = if !web_api_interfaces::Scheduler::is_instance(scope, args.this()) { Some("Illegal invocation") }
        else if args.length() == 0 { Some("1 argument required, but only 0 present.") }
        else if callback.is_none() { Some("parameter 1 is not of type 'Function'.") }
        else { None };
    let options = match error { Some(message) => Err(Some(message.to_owned())), None => read_options(scope, args.get(1)) };
    let options = match options {
        Ok(options) => options,
        Err(None) => return,
        Err(Some(message)) => { let error = type_error(scope, &format!("Failed to execute 'postTask' on 'Scheduler': {message}")); let _ = resolver.reject(scope, error); return; }
    };
    if let Some(signal) = options.signal && ResolvedAbortSignal::resolve(scope, signal).is_some_and(|signal| signal.is_aborted(scope)) {
        let reason = abort_reason(scope, signal);
        let _ = resolver.reject(scope, reason);
        return;
    }
    enqueue(scope, resolver, callback, options, false);
}

/// `Scheduler.yield()`：让出主线程，之后优先于同档的普通任务继续。
pub(in crate::context_bootstrap) fn yield_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else { return; };
    rv.set(resolver.get_promise(scope).into());
    if !web_api_interfaces::Scheduler::is_instance(scope, args.this()) {
        let error = type_error(scope, "Failed to execute 'yield' on 'Scheduler': Illegal invocation");
        let _ = resolver.reject(scope, error);
        return;
    }
    let priority = queue(scope).borrow().current.unwrap_or(DEFAULT_PRIORITY);
    enqueue(scope, resolver, None, Options { priority: Some(priority), delay_ms: 0, signal: None }, true);
}

/// 登记任务并安排执行；页面已无宿主时任务不会运行，与已卸载文档一致。
fn enqueue<'s>(scope: &mut v8::PinScope<'s, '_>, resolver: v8::Local<'s, v8::PromiseResolver>, callback: Option<v8::Local<'s, v8::Function>>, options: Options<'s>, continuation: bool) {
    let queue = queue(scope);
    let id = { let mut queue = queue.borrow_mut(); queue.next_id += 1; queue.next_id };
    let signal_priority = options.signal.and_then(|signal| super::task_signal::signal_priority(scope, signal));
    let (follows_signal, priority) = (options.priority.is_none() && signal_priority.is_some(), options.priority.or(signal_priority).unwrap_or(DEFAULT_PRIORITY));
    let signal = options.signal.and_then(|signal| {
        let data = v8::BigInt::new_from_u64(scope, id);
        let algorithm = v8::Function::builder(abort_callback).data(data.into()).build(scope)?;
        ResolvedAbortSignal::resolve(scope, signal)?.register_algorithm(scope, algorithm);
        Some((v8::Global::new(scope, signal), v8::Global::new(scope, algorithm)))
    });
    let task = Task { id, priority, follows_signal, continuation, ready: options.delay_ms == 0, yields: 0, callback: callback.map(|callback| v8::Global::new(scope, callback)), resolver: v8::Global::new(scope, resolver), signal };
    queue.borrow_mut().tasks.push(task);
    schedule(scope, (options.delay_ms > 0).then_some(id), options.delay_ms);
}
