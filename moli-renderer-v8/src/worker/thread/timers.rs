use super::*;

/// 更新所属Worker定时器；参数为JS任务队列和活跃表，无返回值，无错误，取消查找使用哈希集合避免嵌套扫描。
pub(super) fn update(
    worker_timer_queues: &WorkerIsolateTimerQueues,
    active_timers: &mut Vec<ActiveTimer>,
) {
    // Collect newly registered timers from JS.
    {
        for timer in worker_timer_queues.drain_pending() {
            let delay = Duration::from_millis(timer.delay_ms);
            active_timers.push(ActiveTimer {
                id: timer.id,
                callback: timer.callback,
                delay,
                is_interval: timer.is_interval,
                html_timer: timer.html_timer,
                extra_args: timer.extra_args,
                next_fire: worker_timer_queues.metadata(timer.id).map(|timer|timer.deadline).unwrap_or_else(std::time::Instant::now),
            });
        }
    }

    // Remove cancelled timers.
    {
        let cancelled_timers = worker_timer_queues.drain_cancelled();
        if !cancelled_timers.is_empty() {
            let cancelled: std::collections::HashSet<u32> = cancelled_timers.into_iter().collect();
            active_timers.retain(|t| !cancelled.contains(&t.id));
        }
    }
}

/// 处理暂停、恢复和取消后的期限；参数为本Worker队列及活跃表，无返回值，已清理记录立即释放callback。
pub(super) fn reconcile(queues:&WorkerIsolateTimerQueues, active:&mut Vec<ActiveTimer>) { active.retain_mut(|timer| { let Some(metadata)=queues.metadata(timer.id) else { return false; }; timer.next_fire=metadata.deadline; true }); }

/// 执行已到期的Worker任务；参数均属于本owner，返回完成数，回调异常沿既有通道报告；每次回调后重读控制状态，避免复活已取消timer。
#[allow(clippy::too_many_arguments)]
pub(super) fn fire_ready(queues:&WorkerIsolateTimerQueues, active:&mut Vec<ActiveTimer>, clock:&moli_time::PageClock, isolate:&mut WorkerIsolateState, context:&v8::Global<v8::Context>, state:&Rc<RefCell<WorkerGlobalState>>, modules:&mpsc::UnboundedSender<WorkerModuleGraphFetchCompletion>, parent:&mpsc::UnboundedSender<WorkerToParentMessage>, url:&str) -> usize {
    let mut executed=0;
    // 每轮重读控制状态与双时钟期限；网络内部任务不受freeze或虚拟advance影响。
    loop {
        update(queues,active); reconcile(queues,active);
        let next=active.iter().enumerate().filter(|(_,timer)|queues.metadata(timer.id).is_some_and(|metadata|metadata.paused.is_none() && if metadata.logical { (!clock.is_frozen() || clock.is_advancing()) && timer.next_fire<=clock.now_instant() } else { timer.next_fire<=Instant::now() })).min_by_key(|(_,timer)|(timer.next_fire,timer.id)).map(|(index,_)|index);
        let Some(index)=next else { break; };let timer=&active[index];let Some(metadata)=queues.metadata(timer.id) else { continue; };
        if metadata.logical && clock.is_advancing() && !clock.claim_task() { break; }
        let watchdog=crate::v8_execution_watchdog::V8ExecutionWatchdog::arm(crate::v8_execution_watchdog::V8ExecutionWatchdogKind::TimerCallback,isolate.worker_isolate_mut().thread_safe_handle(),clock.callback_timeout(Duration::from_secs(8)));
        fire_timer_callback(isolate.worker_isolate_mut(),timer,parent,url);
        let timed_out=watchdog.disarm()==crate::v8_execution_watchdog::V8ExecutionWatchdogOutcome::TimedOut;
        if metadata.logical { executed+=1; }
        let previous=timer.delay; let mut delay=previous.max(Duration::from_millis(1));
        let id=timer.id; let is_interval=timer.is_interval; let cadence=timer.html_timer.is_some();
        if is_interval && let Some((task,delay_ms))=active[index].html_timer.and_then(|task|task.repeat(delay.as_millis() as u64)) { active[index].html_timer=Some(task); delay=Duration::from_millis(delay_ms); }
        active[index].delay=delay;
        queues.finish(id,is_interval,cadence.then_some(previous),delay,if metadata.logical { clock.now_instant() } else { Instant::now() });
        drain_worker_dynamic_module_imports_for_context(isolate.worker_isolate_mut(),context,state,modules);
        if timed_out { break; }
    }
    reconcile(queues,active);executed
}
