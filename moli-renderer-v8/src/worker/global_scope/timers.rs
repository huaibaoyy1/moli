use super::super::timer_callback::WorkerTimerCallback;
use super::*;

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "DedicatedWorkerGlobalScope.requestAnimationFrame")]
struct WorkerRequestAnimationFrameArgs {
    #[webidl(
        required,
        converter = "callback_function"
    )]
    callback: webidl::WebIdlCallbackFunction,
}

/// 把浏览器内部任务放进 Worker 的定时队列，不计入页面可见的定时器；Worker 状态已不存在时返回 false。
pub(crate) fn queue_worker_internal_task_after(scope: &mut v8::PinScope<'_, '_>, callback: v8::Local<'_, v8::Function>, delay_ms: u64) -> bool {
    let (Some(state), Some(timers)) = (get_worker_state(scope), worker_isolate_timer_queues(scope)) else { return false; };
    let id = { let mut state = state.borrow_mut(); state.next_timer_id += 1; state.next_timer_id };
    let callback = WorkerTimerCallback::browser_function(scope, callback);
    timers.push_pending(TimerInfo { id, callback, delay_ms, is_interval: false, html_timer: None, extra_args: Vec::new() });
    true
}

pub(super) fn worker_set_timeout_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(state) = get_worker_state(scope) else {
        return;
    };
    let timer_id = {
        let mut s = state.borrow_mut();
        s.next_timer_id += 1;
        s.next_timer_id
    };

    if args.length() > 0 {
        let Some((handler, delay_ms)) = prepare_worker_timer_arguments(scope, &args, "setTimeout")
        else {
            return;
        };
        let callback = match worker_timer_callback_from_arg(scope, handler, "setTimeout") {
            Ok(Some(callback)) => callback,
            Ok(None) => {
                rv.set_uint32(0);
                return;
            }
            Err(()) => return,
        };

        // Collect extra arguments to pass to the callback
        let extra_args: Vec<v8::Global<v8::Value>> = (2..args.length())
            .map(|i| v8::Global::new(scope, args.get(i)))
            .collect();

        let (html_timer, delay_ms) = crate::html_timer::schedule_html_timer(scope, delay_ms, false);
        let timer_info = TimerInfo {
            id: timer_id,
            callback,
            delay_ms,
            is_interval: false,
            html_timer: Some(html_timer),
            extra_args,
        };
        if let Some(timers) = worker_isolate_timer_queues(scope) {
            timers.push_user_pending(timer_info);
        }
    }

    rv.set(v8::Integer::new(scope, timer_id as i32).into());
}

pub(super) fn worker_set_interval_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(state) = get_worker_state(scope) else {
        return;
    };
    let timer_id = {
        let mut s = state.borrow_mut();
        s.next_timer_id += 1;
        s.next_timer_id
    };

    if args.length() > 0 {
        let Some((handler, delay_ms)) = prepare_worker_timer_arguments(scope, &args, "setInterval")
        else {
            return;
        };
        let callback = match worker_timer_callback_from_arg(scope, handler, "setInterval") {
            Ok(Some(callback)) => callback,
            Ok(None) => {
                rv.set_uint32(0);
                return;
            }
            Err(()) => return,
        };

        let extra_args: Vec<v8::Global<v8::Value>> = (2..args.length())
            .map(|i| v8::Global::new(scope, args.get(i)))
            .collect();

        let (html_timer, delay_ms) = crate::html_timer::schedule_html_timer(scope, delay_ms, true);
        let timer_info = TimerInfo {
            id: timer_id,
            callback,
            delay_ms,
            is_interval: true,
            html_timer: Some(html_timer),
            extra_args,
        };
        if let Some(timers) = worker_isolate_timer_queues(scope) {
            timers.push_user_pending(timer_info);
        }
    }

    rv.set(v8::Integer::new(scope, timer_id as i32).into());
}

fn prepare_worker_timer_arguments<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    timer_name: &'static str,
) -> Option<(v8::Local<'s, v8::Value>, u64)> {
    let value = args.get(0);
    // Web IDL conversions precede both Trusted Types default-policy calls and
    // CSP checks. Preserve callable and TrustedScript union members as objects.
    let preserve_object = v8::Local::<v8::Object>::try_from(value).is_ok_and(|object| {
        object.is_callable() || crate::web_api_interfaces::TrustedScript::is_instance(scope, object)
    });
    let handler = if value.is_string() || preserve_object {
        value
    } else {
        value.to_string(scope)?.into()
    };
    let prefix = match timer_name {
        "setInterval" => "DedicatedWorkerGlobalScope.setInterval",
        _ => "DedicatedWorkerGlobalScope.setTimeout",
    };
    let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
    let mut scope = try_catch.init();
    let delay_ms = worker_timer_delay_ms(&mut scope, args, prefix);
    if scope.has_caught() {
        let _ = scope.rethrow();
        return None;
    }
    Some((handler, delay_ms))
}

fn worker_timer_callback_from_arg<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    timer_name: &'static str,
) -> Result<Option<WorkerTimerCallback>, ()> {
    if let Ok(callback) = v8::Local::<v8::Object>::try_from(value)
        && callback.is_callable()
    {
        let current_context = scope.get_current_context();
        let relevant_context = callback
            .get_creation_context(scope)
            .unwrap_or(current_context);
        let incumbent_context = scope.get_incumbent_context().unwrap_or(current_context);
        let callback = webidl::WebIdlCallbackFunction::try_new(
            scope,
            callback,
            relevant_context,
            incumbent_context,
        )
        .expect("a callable worker timer handler must convert to a callback function");
        return Ok(Some(WorkerTimerCallback::webidl_timer(scope, callback)));
    }

    let require_trusted_types_for_script = get_worker_state(scope).is_some_and(|state| {
        crate::content_security_policy::content_security_policy_requires_trusted_types_for_script(
            &state.borrow().content_security_policies,
        )
    });
    let (sink, error_prefix) = match timer_name {
        "setInterval" => ("WorkerGlobalScope setInterval", "Failed to execute 'setInterval' on 'WorkerGlobalScope'"),
        _ => ("WorkerGlobalScope setTimeout", "Failed to execute 'setTimeout' on 'WorkerGlobalScope'"),
    };
    let Some(source) = crate::context_bootstrap::trusted_script_string_or_type_error(
        scope,
        value,
        crate::content_security_policy::TrustedTypesForScriptRequirements::enforced_only(
            require_trusted_types_for_script,
        ),
        sink,
        error_prefix,
    ) else {
        return Err(());
    };
    let allow_trusted_types_eval = require_trusted_types_for_script
        && worker_allows_trusted_types_eval(scope).unwrap_or(false);
    if !worker_allows_eval_code_generation_by_csp(scope, allow_trusted_types_eval, Some(&source))
        .unwrap_or(true)
    {
        return Ok(None);
    }
    let wrapper = format!("(function() {{\n{source}\n}})");
    let Some(source) = v8::String::new(scope, &wrapper) else {
        return Ok(None);
    };
    Ok(v8::Script::compile(scope, source, None)
        .and_then(|script| crate::script_execution::execute_compiled_script(scope, script))
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
        .map(|callback| WorkerTimerCallback::browser_function(scope, callback)))
}

pub(super) fn worker_clear_timeout_callback(
    scope: &mut v8::PinScope<'_, '_>,
    args: v8::FunctionCallbackArguments<'_>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if args.length() > 0 {
        let id = args.get(0).uint32_value(scope).unwrap_or(0);
        if let Some(timers) = worker_isolate_timer_queues(scope) {
            timers.clear_pending_and_active(id);
        }
    }
}

pub(super) fn worker_timer_delay_ms<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    prefix: &'static str,
) -> u64 {
    u64::from(webidl::timer_milliseconds_arg(scope, args, 1, prefix))
}

pub(super) fn worker_clear_interval_callback(
    scope: &mut v8::PinScope<'_, '_>,
    args: v8::FunctionCallbackArguments<'_>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    // clearInterval is the same as clearTimeout in our implementation.
    worker_clear_timeout_callback(scope, args, rv);
}

pub(super) fn worker_request_animation_frame_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(state) = get_worker_state(scope) else {
        rv.set_uint32(0);
        return;
    };
    let Some(parsed) = webidl::parse_args::<WorkerRequestAnimationFrameArgs>(scope, &args) else {
        return;
    };

    let timer_id = {
        let mut s = state.borrow_mut();
        s.next_timer_id += 1;
        s.next_timer_id
    };
    let target_timestamp = crate::context_bootstrap::current_dom_time_millis(scope) + 16.0;
    let timer_info = TimerInfo {
        id: timer_id,
        callback: WorkerTimerCallback::webidl_animation_frame(
            scope,
            parsed.callback,
            target_timestamp,
        ),
        delay_ms: 16,
        is_interval: false,
        html_timer: None,
        extra_args: Vec::new(),
    };
    if let Some(timers) = worker_isolate_timer_queues(scope) {
        timers.push_animation_pending(timer_info);
    }
    rv.set_uint32(timer_id);
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "WorkerGlobalScope", enumerable, receiver = web_api_interfaces::WorkerGlobalScope::is_instance)]
pub(super) struct WorkerGlobalTimerOperationsDeclaration {
    #[webapi(method = "setTimeout", callback = worker_set_timeout_callback, length = 1)]
    set_timeout: (),
    #[webapi(method = "clearTimeout", callback = worker_clear_timeout_callback, length = 0)]
    clear_timeout: (),
    #[webapi(method = "setInterval", callback = worker_set_interval_callback, length = 1)]
    set_interval: (),
    #[webapi(method = "clearInterval", callback = worker_clear_interval_callback, length = 0)]
    clear_interval: (),
    #[webapi(
        method = "queueMicrotask",
        callback = worker_queue_microtask_callback,
        length = 1
    )]
    queue_microtask: (),
}

/// 只有专用 Worker 有动画帧回调，且是全局对象自身的成员。
#[derive(Default, WebApiObject)]
#[webapi(plain, enumerable, receiver = web_api_interfaces::WorkerGlobalScope::is_instance)]
pub(super) struct DedicatedWorkerAnimationFrameDeclaration {
    #[webapi(
        method = "requestAnimationFrame",
        callback = worker_request_animation_frame_callback,
        length = 1
    )]
    request_animation_frame: (),
    #[webapi(
        method = "cancelAnimationFrame",
        callback = worker_clear_timeout_callback,
        length = 1
    )]
    cancel_animation_frame: (),
}

#[derive(Clone, Default)]
pub(in crate::worker) struct WorkerIsolateTimerQueues {
    pending: Rc<RefCell<Vec<TimerInfo>>>,
    cancelled: Rc<RefCell<Vec<u32>>>,
    metadata: Rc<RefCell<HashMap<u32, WorkerTimerMetadata>>>,
}

impl WorkerIsolateTimerQueues {
    pub(in crate::worker) fn push_pending(&self, timer: TimerInfo) { self.push(timer,false,false); }
    fn push_user_pending(&self,timer:TimerInfo) { self.push(timer,true,true); }
    fn push_animation_pending(&self,timer:TimerInfo) { self.push(timer,false,true); }
    fn push(&self,timer:TimerInfo,user:bool,logical:bool) {
        let now=if logical { moli_v8_platform::current_clock().map_or_else(Instant::now,|clock|clock.now_instant()) } else { Instant::now() };
        self.metadata.borrow_mut().insert(timer.id,WorkerTimerMetadata { deadline: now+std::time::Duration::from_millis(timer.delay_ms), paused: None, interval: timer.is_interval, user,logical });
        self.pending.borrow_mut().push(timer);
    }

    pub(in crate::worker) fn clear_pending_and_active(&self, timer_id: u32) {
        self.metadata.borrow_mut().remove(&timer_id);
        self.pending
            .borrow_mut()
            .retain(|timer| timer.id != timer_id);
        self.cancel_active(timer_id);
    }

    pub(in crate::worker) fn cancel_active(&self, timer_id: u32) {
        self.metadata.borrow_mut().remove(&timer_id);
        self.cancelled.borrow_mut().push(timer_id);
    }

    pub(in crate::worker) fn drain_pending(&self) -> Vec<TimerInfo> {
        self.pending.borrow_mut().drain(..).collect()
    }

    pub(in crate::worker) fn drain_cancelled(&self) -> Vec<u32> {
        self.cancelled.borrow_mut().drain(..).collect()
    }
}

pub(in crate::worker) fn worker_isolate_timer_queues(
    scope: &mut v8::PinScope<'_, '_>,
) -> Option<WorkerIsolateTimerQueues> {
    scope.get_slot::<WorkerIsolateTimerQueues>().cloned()
}

pub(in crate::worker) struct TimerInfo {
    pub(in crate::worker) id: u32,
    pub(in crate::worker) callback: crate::worker::timer_callback::WorkerTimerCallback,
    pub(in crate::worker) delay_ms: u64,
    pub(in crate::worker) is_interval: bool,
    /// Worker 内 setTimeout/setInterval 的嵌套层级；内部任务（rAF、XHR 超时、AbortSignal.timeout）为 `None`。
    pub(in crate::worker) html_timer: Option<crate::html_timer::HtmlTimerTask>,
    pub(in crate::worker) extra_args: Vec<v8::Global<v8::Value>>,
}

#[derive(Clone)]
pub(in crate::worker) struct WorkerTimerMetadata { pub(in crate::worker) deadline: Instant, pub(in crate::worker) paused: Option<std::time::Duration>, interval: bool, pub(in crate::worker) user: bool,pub(in crate::worker) logical: bool }
impl WorkerIsolateTimerQueues {
    /// 读取活跃期限；id为timer标识，返回快照，已取消返回None，不借用跨回调引用。
    pub(in crate::worker) fn metadata(&self,id:u32) -> Option<WorkerTimerMetadata> { self.metadata.borrow().get(&id).cloned() }
    /// 回调完成后更新下一轮；id/interval/delay/now表示已执行任务，无返回值，取消的记录不会复活。
    /// `previous`为页面setInterval的上一周期（内部任务传None）：有值时按原节拍对齐下一次期限，否则完成后再等一个周期。
    pub(in crate::worker) fn finish(&self,id:u32,interval:bool,previous:Option<std::time::Duration>,delay:std::time::Duration,now:Instant) { let mut timers=self.metadata.borrow_mut(); if !interval { timers.remove(&id); } else if let Some(timer)=timers.get_mut(&id) { timer.deadline=match previous { Some(previous)=>crate::html_timer::next_interval_deadline(timer.deadline,now,previous.as_millis() as u64,delay.as_millis() as u64), None=>now+delay }; if timer.paused.is_some() { timer.paused=Some(delay); } } }
    /// 安装当前Worker控制器；scope为所属V8作用域，返回空，关闭时槽与队列一并释放，不触及其他Worker。
    pub(in crate::worker) fn install_controller(&self,scope:&mut v8::PinScope<'_,'_>) {
        let list=self.clone(); let control=self.clone();
        scope.set_slot(crate::host::NativeTimerController { list:Rc::new(move|| { let now=moli_v8_platform::current_clock().map_or_else(Instant::now,|clock|clock.now_instant()); let mut result:Vec<_>=list.metadata.borrow().iter().filter(|(_,timer)|timer.user).map(|(id,timer)|crate::host::TimerControlSnapshot { id:*id,interval:timer.interval,paused:timer.paused.is_some(),remaining_ms:timer.paused.unwrap_or_else(||timer.deadline.saturating_duration_since(now)).as_secs_f64()*1000.0 }).collect(); result.sort_by_key(|timer|timer.id); result }), control:Rc::new(move|id,action| { let now=moli_v8_platform::current_clock().map_or_else(Instant::now,|clock|clock.now_instant()); let ids:Vec<_>=control.metadata.borrow().iter().filter(|(key,timer)|timer.user && id.is_none_or(|id|id==**key)).map(|(key,_)|*key).collect(); let mut changed=0; for id in ids { match action { crate::host::TimerControlAction::Clear=>{ control.clear_pending_and_active(id); changed+=1; },crate::host::TimerControlAction::Pause=>{ let mut timers=control.metadata.borrow_mut(); if let Some(timer)=timers.get_mut(&id) { if timer.paused.is_none() { timer.paused=Some(timer.deadline.saturating_duration_since(now)); changed+=1; } } },crate::host::TimerControlAction::Resume=>{ let mut timers=control.metadata.borrow_mut(); if let Some(timer)=timers.get_mut(&id) { if let Some(remaining)=timer.paused.take() { timer.deadline=now+remaining; changed+=1; } } } } } changed }) });
    }
}
