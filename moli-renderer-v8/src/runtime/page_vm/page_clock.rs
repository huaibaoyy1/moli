//! 原生推进只在已完成的selected Page task后处理，普通消息/网络/定时器继续走原有owner仲裁。
use super::PageVm;
use anyhow::Result;
use crate::{host::{ClockAdvanceProgress,poll_clock_advance,queue_clock_tick,fail_clock_advance},page_task_queue::RendererPageTimerSelection};
use moli_time::{ClockAdvance, PageClock};
use std::time::{Duration,Instant};
use std::{future::Future, pin::Pin, sync::Arc, task::{Context, Poll, Wake, Waker}};
const AUTO_CLOCK_MAX_TASKS: usize = 10000;
const AUTO_CLOCK_REAL_TIMEOUT: Duration = Duration::from_secs(5);

pub(super) struct PendingClockSynchronization {
    until: Instant,
    confirmation: moli_time::ClockSynchronization,
    wake: Waker,
    deadline: Option<tokio::task::JoinHandle<()>>,
}

impl Drop for PendingClockSynchronization {
    fn drop(&mut self) {
        if let Some(deadline) = self.deadline.take() { deadline.abort(); }
    }
}

struct ClockOwnerWake(crate::page_task_queue::RendererOwnerWakeSender);
impl Wake for ClockOwnerWake {
    fn wake(self: Arc<Self>) { self.0.signal_scheduler_continuation(); }
    fn wake_by_ref(self: &Arc<Self>) { self.0.signal_scheduler_continuation(); }
}

impl PageVm {
    /// 查询是否有待确认的时钟屏障；无参数，返回布尔，无副作用，供 owner 在无普通任务的唤醒中恢复推进。
    pub(in crate::runtime) fn has_pending_clock_synchronization(&self) -> bool { self.clock_synchronization.is_some() }

    /// 轮询 Worker 确认；clock/until 为本次推进时钟及真实截止，返回是否可继续，超时或预算错误沿原合同返回；Pending 时允许 Page 处理消息。
    fn poll_clock_participants(&mut self, clock: &PageClock, until: Instant) -> std::result::Result<bool, &'static str> {
        if Instant::now() >= until {
            let waiting = self.clock_synchronization.take().is_some();
            return Err(if waiting { "Worker clock synchronization timed out" } else { "clock advance exceeded its real timeout" });
        }
        if self.clock_synchronization.as_ref().is_some_and(|pending| pending.until != until) { self.clock_synchronization.take(); }
        let owner_wake = self.runtime_hooks.owner_wake();
        if self.clock_synchronization.is_none() {
            let wake = owner_wake.as_ref().cloned().map(|wake| Waker::from(Arc::new(ClockOwnerWake(wake)))).unwrap_or_else(|| Waker::noop().clone());
            self.clock_synchronization = Some(PendingClockSynchronization { until, confirmation: clock.begin_synchronization(), wake, deadline: None });
        }
        let pending = self.clock_synchronization.as_mut().unwrap();
        let mut cx = Context::from_waker(&pending.wake);
        match Pin::new(&mut pending.confirmation).poll(&mut cx) {
            Poll::Ready(result) => {
                self.clock_synchronization.take();
                result.map(|_| true)
            }
            Poll::Pending => {
                if owner_wake.is_some() && pending.deadline.is_none() {
                    let wake = pending.wake.clone();
                    pending.deadline = Some(tokio::spawn(async move { tokio::time::sleep_until(until.into()).await; wake.wake(); }));
                }
                if owner_wake.is_none() { self.vm_mut().with_huaibao_clock_scope(queue_clock_tick).map_err(|_| "Page owner was closed")?; }
                Ok(false)
            }
        }
    }

    /// 在 Page 任务边界同步暂停时钟、Worker 和 HTTP 发送。若 Worker 未能停到任务边界则恢复原状态。
    pub(in crate::runtime) fn set_host_paused(&self, paused: bool) -> Result<()> {
        let clock = self.vm().page_clock();
        let broker = self.request_client.page_network_policy().request_broker();
        if paused {
            broker.set_transport_paused(true);
            let result = clock.set_host_paused(true).and_then(|changed| {
                if changed { clock.synchronize_participants(Instant::now() + Duration::from_secs(2))?; }
                Ok(())
            });
            if let Err(error) = result {
                let _ = clock.set_host_paused(false);
                broker.set_transport_paused(false);
                return Err(anyhow::anyhow!(error));
            }
        } else {
            clock.set_host_paused(false).map_err(anyhow::Error::msg)?;
            broker.set_transport_paused(false);
            if let Some(wake) = self.runtime_hooks.owner_wake() { wake.signal_scheduler_continuation(); }
        }
        Ok(())
    }

    /// 在 owner 上同步原生时钟；成功不进入 V8。预算或真实超时错误仍在原 Realm 结算推进 Promise。
    fn synchronize_explicit_clock(&mut self, clock: &PageClock, until: Instant) -> Result<bool> {
        match self.poll_clock_participants(clock, until) {
            Ok(ready) => Ok(ready),
            Err(error) => {
                self.vm_mut().with_huaibao_clock_scope(|scope| fail_clock_advance(scope, error.to_owned()))?;
                Ok(false)
            }
        }
    }
    /// 判断当前时刻是否仍有可运行普通来源；无参数，返回布尔，无错误，待处理任务优先于推进下一期限。
    fn clock_has_ready_sources(&mut self) -> bool {
        if self.vm().next_ready_timeout_deadline(RendererPageTimerSelection::AnyReady).is_some() { return true; }
        let sources=self.runtime_hooks.owner_wake().map(|wake|super::super::owner_local_store::page_ready_sources_for_clock_on_bound_owner_local_store(wake.token())).unwrap_or_default();
        sources.into_iter().any(|descriptor|self.page_ready_descriptor_is_eligible(descriptor))
    }
    /// 每个selected任务结束后至多推进一个期限或输入；loader为当前请求客户端，返回空；原生控制错误交付其Promise，owner上下文错误传播。
    pub(in crate::runtime) async fn progress_huaibao_clock(&mut self,loader:&crate::network::ResourceRequestClient) -> Result<()> {
        let clock = self.vm().page_clock();
        let (can_start_auto, advance) = clock.advance_state();
        let until = match advance {
            Some(ClockAdvance::Explicit(until)) => until,
            Some(ClockAdvance::Automatic(until)) => return self.progress_auto_clock(&clock, until).await,
            None if can_start_auto => {
                if self.clock_has_ready_sources() { return Ok(()); }
                tokio::task::yield_now().await;
                if self.pending_subresource_request_count() != 0 || self.vm().logical_next_timeout_deadline().is_none() { return Ok(()); }
                let until = Instant::now() + AUTO_CLOCK_REAL_TIMEOUT;
                if !clock.begin_auto_advance(AUTO_CLOCK_MAX_TASKS, until) { return Ok(()); }
                return self.progress_auto_clock(&clock, until).await;
            }
            None => { self.clock_synchronization.take(); return Ok(()); }
        };
        if !self.synchronize_explicit_clock(&clock, until)? { return Ok(()); }
        if self.vm().has_huaibao_clock_messages() { self.vm_mut().with_huaibao_clock_scope(queue_clock_tick)?; tokio::task::yield_now().await; return Ok(()); }
        if self.clock_has_ready_sources() { return Ok(()); }
        let progress=self.vm_mut().with_huaibao_clock_scope(poll_clock_advance)?;
        match progress {
            ClockAdvanceProgress::Input(callback)=> {
                let result=callback(self.vm_mut());
                // 输入body不自行checkpoint，这里复用同一任务结束边界，避免重复微任务或遗漏host followup。
                self.finish_selected_page_callback_task(loader).await?;
                if let Err(error)=result { self.vm_mut().with_huaibao_clock_scope(|scope|fail_clock_advance(scope,error))?;return Ok(()); }
                if clock.advance_state().1 != Some(ClockAdvance::Explicit(until)) { return Ok(()); }
            }
            ClockAdvanceProgress::Finished|ClockAdvanceProgress::Idle=>return Ok(()),
            ClockAdvanceProgress::Advanced=>{}
        }
        // 到期Worker可能刚向Page发消息；重新观察来源，先归还owner完成消息链，再考虑下一次时间推进。
        if self.synchronize_explicit_clock(&clock, until)? {
            if self.vm().has_huaibao_clock_messages() { self.vm_mut().with_huaibao_clock_scope(queue_clock_tick)?; tokio::task::yield_now().await; }
            else if !self.clock_has_ready_sources() { self.vm_mut().with_huaibao_clock_scope(queue_clock_tick)?; }
        }
        Ok(())
    }

    /// 自动批次以真实截止及任务预算分段，轮换不改逻辑时刻；Worker 唤醒失败时恢复实时走时。
    async fn progress_auto_clock(&mut self, clock: &PageClock, mut until: Instant) -> Result<()> {
        if clock.remaining_tasks() == Some(0) || Instant::now() >= until {
            tokio::task::yield_now().await;
            until = Instant::now() + AUTO_CLOCK_REAL_TIMEOUT;
            if !clock.renew_auto_advance(AUTO_CLOCK_MAX_TASKS, until) { return Ok(()); }
        }
        if self.pending_subresource_request_count() != 0 {
            clock.end_advance();
            let _ = clock.resume();
            return Ok(());
        }
        match self.poll_clock_participants(clock, until) {
            Ok(false) => return Ok(()),
            Ok(true) => {},
            Err(_) => {
                if clock.remaining_tasks() == Some(0) {
                    self.vm_mut().with_huaibao_clock_scope(queue_clock_tick)?;
                } else {
                    clock.end_advance();
                    let _ = clock.resume();
                }
                return Ok(());
            }
        }
        if self.vm().has_huaibao_clock_messages() { self.vm_mut().with_huaibao_clock_scope(|scope| queue_clock_tick(scope))?; return Ok(()); }
        if self.clock_has_ready_sources() { return Ok(()); }
        let worker = clock.participant_deadline();
        let next = [self.vm().logical_next_timeout_deadline(), worker].into_iter().flatten().min();
        let now = clock.now_instant();
        match next {
            Some(deadline) if deadline >= now => {
                clock.advance_to(deadline);
                // Window timer 已经就绪，owner 归还 Page 时会排下一轮。Worker 到期仍需唤醒同步路径。
                if worker == Some(deadline) || self.runtime_hooks.owner_wake().is_none() {
                    self.vm_mut().with_huaibao_clock_scope(queue_clock_tick)?;
                }
            }
            _ => { clock.end_advance(); let _ = clock.resume(); },
        }
        Ok(())
    }
}
