//! Page owner推进事务；这里只持有原生状态，实际JS任务仍由既有selected-task dispatcher执行。
use super::*;
use std::{cell::RefCell,collections::VecDeque,rc::Rc};
pub(crate) struct ClockAdvanceOptions { pub max_tasks:usize,pub timeout:Duration }
impl Default for ClockAdvanceOptions { fn default()->Self { Self { max_tasks:10000,timeout:Duration::from_millis(5000) } } }
pub(crate) type ClockAdvanceCallback=Box<dyn FnOnce(&mut crate::script_vm::ScriptVm)->Result<(),String>>;
pub(crate) struct ClockAdvanceStep { pub offset_ms:f64,pub callback:ClockAdvanceCallback }
pub(crate) enum ClockAdvanceProgress { Idle,Advanced,Input(ClockAdvanceCallback),Finished }
struct Request { resolver:v8::Global<v8::PromiseResolver>,context:v8::Global<v8::Context>,clock:moli_time::PageClock,start:Instant,target:Instant,until:Instant,max_tasks:usize,steps:VecDeque<ClockAdvanceStep>,tick_queued:bool,resume_after:bool,ended:bool }
impl Request {
    /// 结束本事务并恢复离散输入前的运行状态；无参数/返回，重复调用无副作用；在Promise结算前调用，避免drop影响重入创建的新事务。
    fn end(&mut self){if self.ended{return;}self.ended=true;self.clock.end_advance();if self.resume_after{self.clock.resume();}}
}
impl Drop for Request { fn drop(&mut self) { self.end(); } }
#[derive(Clone,Default)]
struct Pending(Rc<RefCell<Option<Request>>>);

struct ClockTickTemplate(v8::Global<v8::FunctionTemplate>);

/// 登记Page推进；scope为调用Realm，delta为毫秒，options为真实预算，steps只捕获原生输入数据；返回Promise，错误不改标准API。
pub(crate) fn queue_clock_advance<'s>(scope:&mut v8::PinScope<'s,'_>,delta_ms:f64,options:ClockAdvanceOptions,steps:Vec<ClockAdvanceStep>)->Result<v8::Local<'s,v8::Promise>,String> {
    queue_advance(scope,delta_ms,options,steps,false)
}

/// 登记离散原生输入；参数为owner scope和纯Rust步骤，返回Promise，预算/并发/关闭拒绝；只在原先运行时恢复运行，保留已冻结状态。
pub(crate) fn queue_native_input<'s>(scope:&mut v8::PinScope<'s,'_>,steps:Vec<ClockAdvanceStep>)->Result<v8::Local<'s,v8::Promise>,String>{queue_advance(scope,0.0,ClockAdvanceOptions::default(),steps,true)}

/// 共用推进登记；参数含时长、预算、步骤和时钟恢复策略，返回Promise，校验错误返回Err；原有advance保持结束冻结合同。
fn queue_advance<'s>(scope:&mut v8::PinScope<'s,'_>,delta_ms:f64,options:ClockAdvanceOptions,steps:Vec<ClockAdvanceStep>,restore:bool)->Result<v8::Local<'s,v8::Promise>,String> {
    if !delta_ms.is_finite() || delta_ms<0.0 || delta_ms>86400000000.0 || options.max_tasks==0 || options.timeout.is_zero() { return Err("invalid clock advance budget or duration".into()); }
    let mut previous=0.0;for step in &steps { if !step.offset_ms.is_finite() || step.offset_ms<previous || step.offset_ms>delta_ms { return Err("input offsets must be finite, ordered and within advance duration".into()); } previous=step.offset_ms; }
    context_host_ptr_from_global_bridge(scope).ok_or("clock advance requires a live Page owner")?;
    let resolver=v8::PromiseResolver::new(scope).ok_or("cannot create clock advance promise")?;let promise=resolver.get_promise(scope);
    let clock=moli_v8_platform::current_clock().ok_or("Page clock is unavailable")?;let resume_after=restore&&!clock.is_frozen();let until=Instant::now()+options.timeout;if !clock.begin_advance(options.max_tasks,until) { return Err("clock advance is already active for this Page".into()); }
    let start=clock.now_instant();
    let pending=scope.get_slot::<Pending>().cloned().unwrap_or_default();scope.set_slot(pending.clone());
    *pending.0.borrow_mut()=Some(Request { resolver:v8::Global::new(scope,resolver),context:v8::Global::new(scope,scope.get_current_context()),clock,start,target:start+Duration::from_secs_f64(delta_ms/1000.0),until,max_tasks:options.max_tasks,steps:steps.into(),tick_queued:false,resume_after,ended:false });
    queue_clock_tick(scope);Ok(promise)
}

/// 在Page owner排一个原生空任务作为推进唤醒；scope为所属isolate，无返回值，关闭时由私有槽释放事务，不注入JS。
pub(crate) fn queue_clock_tick(scope:&mut v8::PinScope<'_,'_>) {
    let Some(host)=context_host_ptr_from_global_bridge(scope) else { return; };
    if let Some(pending)=scope.get_slot::<Pending>().cloned() { if let Some(request)=pending.0.borrow_mut().as_mut() { if request.tick_queued { return; }request.tick_queued=true; } }
    let template = if let Some(cached) = scope.get_slot::<ClockTickTemplate>() {
        v8::Local::new(scope, &cached.0)
    } else {
        let template = v8::FunctionTemplate::new(scope, tick);
        let shared = v8::Global::new(scope, template);
        scope.set_slot(ClockTickTemplate(shared));
        template
    };
    if let Some(callback)=template.get_function(scope) { unsafe { &mut *host }.queue_internal_task(scope,callback); }
}
/// 空任务只释放唤醒标记；参数为原生回调，无JS返回值，无错误，不在Scope内执行timer或重入ScriptVm。
fn tick(scope:&mut v8::PinScope<'_,'_>,_args:v8::FunctionCallbackArguments<'_>,_rv:v8::ReturnValue<'_,v8::Value>) {
    if let Some(pending)=scope.get_slot::<Pending>().cloned() { if let Some(request)=pending.0.borrow_mut().as_mut() {
        request.tick_queued=false;
    } }
}

/// 仅在当前Page来源与到期timer均空闲时前进一步；返回输入必须先退出V8 scope再调用ScriptVm，禁止在readiness查询调用。
pub(crate) fn poll_clock_advance(scope:&mut v8::PinScope<'_,'_>)->ClockAdvanceProgress {
    let Some(pending)=scope.get_slot::<Pending>().cloned() else { return ClockAdvanceProgress::Idle; };
    let Some(host)=context_host_ptr_from_global_bridge(scope) else { finish(scope,Err("Page owner was closed".into()));return ClockAdvanceProgress::Finished; };
    let mut state=pending.0.borrow_mut();let Some(request)=state.as_mut() else { return ClockAdvanceProgress::Idle; };
    if Instant::now()>=request.until { drop(state);finish(scope,Err("clock advance exceeded its real timeout".into()));return ClockAdvanceProgress::Finished; }
    let now=request.clock.now_instant();let window=unsafe { &*host }.logical_next_timeout_deadline();let worker=request.clock.participant_deadline();let input=request.steps.front().map(|step|request.start+Duration::from_secs_f64(step.offset_ms/1000.0));
    let next=[window,worker,input].into_iter().flatten().min().filter(|at|*at<=request.target);
    if next.is_some() && request.clock.remaining_tasks()==Some(0) { drop(state);finish(scope,Err("clock advance exceeded maxTasks; pending tasks are retained".into()));return ClockAdvanceProgress::Finished; }
    if input.is_some_and(|at|at<=now) && window.is_none_or(|at|at>now) && worker.is_none_or(|at|at>now) { if !request.clock.claim_task() { drop(state);finish(scope,Err("clock advance exceeded maxTasks; pending tasks are retained".into()));return ClockAdvanceProgress::Finished; }return ClockAdvanceProgress::Input(request.steps.pop_front().unwrap().callback); }
    if let Some(next)=next { request.clock.advance_to(next);return ClockAdvanceProgress::Advanced; }
    if now<request.target { request.clock.advance_to(request.target);return ClockAdvanceProgress::Advanced; }
    drop(state);finish(scope,Ok(()));ClockAdvanceProgress::Finished
}

/// 拒绝当前推进事务；scope为owner，message为错误文本，无返回值，未执行任务保留，输入剩余点随事务释放。
pub(crate) fn fail_clock_advance(scope:&mut v8::PinScope<'_,'_>,message:String) { finish(scope,Err(message)); }
/// 在调用Realm完成Promise；参数为结果，无返回值，关闭时槽自动释放，不从另一线程访问V8。
fn finish(scope:&mut v8::PinScope<'_,'_>,result:Result<(),String>) {
    let Some(pending)=scope.get_slot::<Pending>().cloned() else { return; };let Some(mut request)=pending.0.borrow_mut().take() else { return; };
    let tasks=request.max_tasks.saturating_sub(request.clock.remaining_tasks().unwrap_or(0));let now=request.clock.now_epoch_millis();let advanced=request.clock.now_instant().saturating_duration_since(request.start).as_secs_f64()*1000.0;
    request.end();let context=v8::Local::new(scope,&request.context);let scope=&mut v8::ContextScope::new(scope,context);let resolver=v8::Local::new(scope,&request.resolver);
    match result { Ok(())=>{ let object=v8::Object::new(scope);for (key,value) in [("now",now),("advancedMs",advanced),("tasks",tasks as f64)] { let value=v8::Number::new(scope,value);object.create_data_property(scope,v8str(scope,key).into(),value.into()); }let frozen=v8::Boolean::new(scope,request.clock.is_frozen());object.create_data_property(scope,v8str(scope,"frozen").into(),frozen.into());resolver.resolve(scope,object.into()); },Err(message)=>{ let message=v8_string(scope,&message).unwrap();let error=v8::Exception::error(scope,message);resolver.reject(scope,error); } }
    queue_clock_tick(scope);
}
