//! Page共享逻辑时钟；宿主watchdog、网络和GC仍使用真实时间。
use std::sync::{Arc, Mutex, Condvar};
use std::collections::HashMap;
use std::time::{Duration, Instant};

mod synchronization;
pub use synchronization::ClockSynchronization;

#[derive(Clone, Debug)]
pub struct PageClock(Arc<Mutex<State>>, Arc<(Mutex<Participants>, Condvar)>);

#[derive(Default)]
struct Participants { next_id: u64, generation: u64, executed: usize, messages: usize, budget: Option<usize>, exhausted: bool, owners: HashMap<u64, ParticipantState>, synchronization_wake: Option<(u64, std::task::Waker)> }
struct ParticipantState { deadline: Option<Instant>, acknowledged: u64, wake: Arc<dyn Fn() + Send + Sync> }
impl std::fmt::Debug for Participants { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.debug_struct("Participants").field("count", &self.owners.len()).finish() } }
pub struct ClockParticipant { id: u64, clock: PageClock }
impl Drop for ClockParticipant {
    fn drop(&mut self) {
        let (lock, changed) = &*self.clock.1;
        let mut owners = lock.lock().unwrap_or_else(|error| error.into_inner());
        owners.owners.remove(&self.id);
        let wake = owners.synchronization_wake.take();
        drop(owners);
        changed.notify_all();
        if let Some((_, wake)) = wake { wake.wake(); }
    }
}
impl ClockParticipant {
    /// 发布Worker下一期限及完成数量；无返回值，无错误；只有无到期任务时确认本次同步屏障。
    pub fn publish(&self, deadline: Option<Instant>, executed: usize) {
        let now = self.clock.now_instant();
        let (lock, changed) = &*self.clock.1;
        let mut owners = lock.lock().unwrap_or_else(|error| error.into_inner());
        owners.executed += executed;
        let generation = owners.generation;
        if let Some(owner) = owners.owners.get_mut(&self.id) { owner.deadline = deadline; if deadline.is_none_or(|at| at > now) { owner.acknowledged = generation; } }
        let wake = owners.synchronization_wake.take();
        drop(owners);
        changed.notify_all();
        if let Some((_, wake)) = wake { wake.wake(); }
    }
}

#[derive(Debug)]
struct State { anchor: Instant, epoch: f64, elapsed: Duration, running_since: Option<Instant>, host_paused: Option<bool>, advance: Option<ClockAdvance>, shifting: bool, auto_advance: bool, timezone: Option<Arc<str>>, locale: Option<Arc<str>>, navigation: Option<NavigationTiming> }

/// 主文档导航的时间边界；各值取自同一页面时钟，响应时间为相对起点的毫秒。
#[derive(Clone, Debug)]
pub struct NavigationTiming { pub origin: crate::PerformanceTimeOrigin, pub response_start_millis: f64, pub response_end_millis: f64, pub response: NavigationResponse }

/// 主文档响应信息，供页面的导航计时条目读取；`status` 为 0 表示没有网络响应。
#[derive(Clone, Debug, Default)]
pub struct NavigationResponse {
    pub status: u16,
    /// 协商到的协议；未知时为空串。
    pub protocol: &'static str,
    pub content_type: String,
    pub content_encoding: String,
    /// 压缩响应的传输字节数；未压缩或未知时为 None。
    pub encoded_length: Option<u64>,
    /// 解码后已收到的正文字节数，接收端边收边累加。
    pub body_bytes: Arc<std::sync::atomic::AtomicU64>,
}

impl PartialEq for NavigationResponse {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.body_bytes, &other.body_bytes) && (self.status, self.protocol, &self.content_type, &self.content_encoding, self.encoded_length) == (other.status, other.protocol, &other.content_type, &other.content_encoding, other.encoded_length)
    }
}

/// 活跃推进事务的归属和真实截止时间，显式推进由调用方的 Promise 结算。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClockAdvance { Explicit(Instant), Automatic(Instant) }

impl ClockAdvance {
    /// 读取事务真实截止时刻，用于回调 watchdog，无副作用。
    fn deadline(self) -> Instant { match self { Self::Explicit(until) | Self::Automatic(until) => until } }
}

impl Default for PageClock {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(State { anchor: Instant::now(), epoch: crate::unix_epoch_millis(), elapsed: Duration::ZERO, running_since: Some(Instant::now()), host_paused: None, advance: None, shifting: false, auto_advance: false, timezone: None, locale: None, navigation: None })), Arc::new((Mutex::new(Participants::default()), Condvar::new())))
    }
}

impl PageClock {
    /// 保存 Page 的时区种子；子 Realm 和 Dedicated Worker 初始化时取得只读引用。
    pub fn set_timezone(&self, zone: Option<Arc<str>>) { self.0.lock().unwrap_or_else(|error| error.into_inner()).timezone = zone; }
    pub fn timezone(&self) -> Option<Arc<str>> { self.0.lock().unwrap_or_else(|error| error.into_inner()).timezone.clone() }
    /// 保存 Page 的 Intl 默认 locale 种子（规范 BCP47 标签）；None 表示沿用进程默认。子 Realm 和 Dedicated Worker 初始化时读取。
    pub fn set_locale(&self, locale: Option<Arc<str>>) { self.0.lock().unwrap_or_else(|error| error.into_inner()).locale = locale; }
    /// 读取 Page 的 locale 种子；无参数，返回规范标签或 None，无副作用。
    pub fn locale(&self) -> Option<Arc<str>> { self.0.lock().unwrap_or_else(|error| error.into_inner()).locale.clone() }
    /// 获取同Page高精度单调坐标；无参数，返回真实Instant零点下的逻辑微秒，无墙钟相减或调度副作用。
    pub fn now_monotonic_micros(&self) -> i64 { crate::monotonic_micros_at(self.now_instant()) }
    /// 同锁捕获Realm出生双坐标；无参数，返回epoch展示值与精确逻辑单调微秒，无错误，不改定时器期限。
    pub fn performance_time_origin(&self) -> crate::PerformanceTimeOrigin {
        let state = self.0.lock().unwrap_or_else(|error| error.into_inner());
        let elapsed = state.elapsed + state.running_since.map(|start| start.elapsed()).unwrap_or_default();
        crate::PerformanceTimeOrigin::new(state.epoch + elapsed.as_secs_f64() * 1000.0, crate::monotonic_micros_at(state.anchor + elapsed))
    }
    /// 记录即将提交的主文档导航；`origin` 为发起请求时的出生坐标，`response` 为响应信息，响应头刚到达时调用。
    pub fn set_navigation_response_start(&self, origin: crate::PerformanceTimeOrigin, response: NavigationResponse) {
        let elapsed = (self.now_monotonic_micros() - origin.monotonic_micros()).max(0) as f64 / 1000.0;
        self.0.lock().unwrap_or_else(|error| error.into_inner()).navigation = Some(NavigationTiming { origin, response_start_millis: elapsed, response_end_millis: elapsed, response });
    }
    /// 读取待提交导航的时间边界，不取走；没有网络导航时返回 None。
    pub fn navigation_timing(&self) -> Option<NavigationTiming> { self.0.lock().unwrap_or_else(|error| error.into_inner()).navigation.clone() }
    /// 取走导航时间边界并以当前时刻作为响应结束，避免后续同页文档误用。
    pub fn take_navigation_timing(&self) -> Option<NavigationTiming> {
        let now = self.now_monotonic_micros();
        let mut timing = self.0.lock().unwrap_or_else(|error| error.into_inner()).navigation.take()?;
        timing.response_end_millis = timing.response_start_millis.max((now - timing.origin.monotonic_micros()).max(0) as f64 / 1000.0);
        Some(timing)
    }
    /// 获取同一Page的逻辑单调时刻；无参数，返回期限锚点，无错误；不能用于宿主超时。
    pub fn now_instant(&self) -> Instant { let state = self.0.lock().unwrap_or_else(|error| error.into_inner()); state.anchor + state.elapsed + state.running_since.map(|start| start.elapsed()).unwrap_or_default() }
    /// 获取页面epoch毫秒；无参数，返回Date取时，无错误，保持非页面宿主时钟独立。
    pub fn now_epoch_millis(&self) -> f64 { let state = self.0.lock().unwrap_or_else(|error| error.into_inner()); state.epoch + (state.elapsed + state.running_since.map(|start| start.elapsed()).unwrap_or_default()).as_secs_f64() * 1000.0 }
    /// 冻结页面时间；无参数、无返回值、无错误，已冻结时不重复累计。
    pub fn freeze(&self) { { let mut state = self.0.lock().unwrap_or_else(|error| error.into_inner()); if let Some(start) = state.running_since.take() { state.elapsed += start.elapsed(); } } self.wake_participants(); }
    /// 恢复真实速率；无参数，推进期间返回false，否则返回true，不补历史时间。
    pub fn resume(&self) -> bool { let mut state = self.0.lock().unwrap_or_else(|error| error.into_inner()); if state.advance.is_some() || state.shifting || state.host_paused.is_some() { return false; } if state.running_since.is_none() { state.running_since = Some(Instant::now()); } drop(state); self.wake_participants(); true }
    /// 变更宿主暂停并保留此前的钟速；活动时间事务报错，Worker 在下一个任务边界确认。
    pub fn set_host_paused(&self, paused: bool) -> Result<bool, &'static str> {
        let mut state = self.0.lock().unwrap_or_else(|error| error.into_inner());
        if paused == state.host_paused.is_some() { return Ok(false); }
        if state.advance.is_some() || state.shifting { return Err("Page clock operation is active"); }
        if paused {
            let previous = state.running_since.take();
            if let Some(start) = previous { state.elapsed += start.elapsed(); }
            state.host_paused = Some(previous.is_some());
        } else if state.host_paused.take() == Some(true) { state.running_since = Some(Instant::now()); }
        drop(state);
        self.wake_participants();
        Ok(true)
    }
    /// 查询是否禁止 Page JS 调度；无参数、无错误。
    pub fn is_host_paused(&self) -> bool { self.0.lock().unwrap_or_else(|error| error.into_inner()).host_paused.is_some() }
    /// 查询冻结状态；无参数，返回布尔，无错误。
    pub fn is_frozen(&self) -> bool { self.0.lock().unwrap_or_else(|error| error.into_inner()).running_since.is_none() }
    /// 查询是否处于推进事务；无参数，返回布尔，无错误，冻结时用户timer仅在事务内运行。
    pub fn is_advancing(&self) -> bool { self.0.lock().unwrap_or_else(|error| error.into_inner()).advance.is_some() }
    /// 设置创建时自动推进策略；推进事务活跃时忽略切换。
    pub fn set_auto_advance_enabled(&self, enabled: bool) { let mut state=self.0.lock().unwrap_or_else(|error|error.into_inner()); if state.advance.is_none() && !state.shifting { state.auto_advance=enabled; } }
    /// 返回创建时自动推进策略；无副作用。
    pub fn auto_advance_enabled(&self) -> bool { self.0.lock().unwrap_or_else(|error|error.into_inner()).auto_advance }
    /// 一次读取是否可启动自动推进及当前事务；手动冻结时不启新批，无错误。
    pub fn advance_state(&self) -> (bool, Option<ClockAdvance>) {
        let state = self.0.lock().unwrap_or_else(|error| error.into_inner());
        (state.auto_advance && state.running_since.is_some(), state.advance)
    }

    /// 采样一次定时器选择所需的逻辑时刻、可选 epoch 和阻塞状态。真实内部定时器由调用方单独取时。
    pub fn timer_selection_state(&self, include_epoch: bool) -> (Instant, Option<f64>, bool) {
        let state = self.0.lock().unwrap_or_else(|error| error.into_inner());
        let elapsed = state.elapsed + state.running_since.map(|start| start.elapsed()).unwrap_or_default();
        let blocked = if state.advance.is_some() { self.remaining_tasks() == Some(0) } else { state.running_since.is_none() };
        let epoch = include_epoch.then(|| state.epoch + elapsed.as_secs_f64() * 1000.0);
        (state.anchor + elapsed, epoch, blocked)
    }
    /// 查询剩余任务预算；无参数，非推进状态返回None，无错误。
    pub fn remaining_tasks(&self) -> Option<usize> { self.1.0.lock().unwrap_or_else(|error|error.into_inner()).budget }
    /// 限制同步回调watchdog；参数为既有上限，返回不超过推进剩余真实时间的期限，无错误。
    pub fn callback_timeout(&self, fallback:Duration) -> Duration { self.0.lock().unwrap_or_else(|error|error.into_inner()).advance.map_or(fallback,|advance|fallback.min(advance.deadline().saturating_duration_since(Instant::now()))).max(Duration::from_millis(1)) }
    /// 领取一个任务预算；无参数，返回是否允许，耗尽时唤醒屏障并保留待执行任务。
    pub fn claim_task(&self) -> bool { let (lock,changed)=&*self.1; let mut owners=lock.lock().unwrap_or_else(|error|error.into_inner()); if let Some(budget)=&mut owners.budget { if *budget==0 { owners.exhausted=true; changed.notify_all(); return false; } *budget-=1; } true }
    /// 原子安装推进事务；参数为任务预算及真实截止时刻，重入返回false，成功冻结但不提前唤醒Worker，结束须end_advance。
    pub fn begin_advance(&self, limit: usize, until: Instant) -> bool { self.begin_advance_kind(limit, ClockAdvance::Explicit(until)) }
    /// 从运行态启动自动批次；limit 是任务预算，until 是真实截止，策略关闭或手动冻结时返回 false。
    pub fn begin_auto_advance(&self, limit: usize, until: Instant) -> bool { self.begin_advance_kind(limit, ClockAdvance::Automatic(until)) }
    /// 先安装 Worker 预算再发布事务类型；活动事务或暂停时调用失败，成功后由 owner 收尾。
    fn begin_advance_kind(&self, limit: usize, advance: ClockAdvance) -> bool {
        let mut state = self.0.lock().unwrap_or_else(|error| error.into_inner());
        if state.advance.is_some() || state.shifting || state.host_paused.is_some() { return false; }
        if matches!(advance, ClockAdvance::Automatic(_)) && (!state.auto_advance || state.running_since.is_none()) { return false; }
        let mut owners = self.1.0.lock().unwrap_or_else(|error| error.into_inner());
        owners.budget = Some(limit);
        owners.exhausted = false;
        if let Some(start) = state.running_since.take() { state.elapsed += start.elapsed(); }
        state.advance = Some(advance);
        true
    }
    /// owner 让出执行后换用新预算和真实截止时间；无活动自动批次返回 false，逻辑时刻及队列保持原样。
    pub fn renew_auto_advance(&self, limit: usize, until: Instant) -> bool {
        let mut state = self.0.lock().unwrap_or_else(|error| error.into_inner());
        if !matches!(state.advance, Some(ClockAdvance::Automatic(_))) { return false; }
        let mut owners = self.1.0.lock().unwrap_or_else(|error| error.into_inner());
        owners.budget = Some(limit);
        owners.exhausted = false;
        state.advance = Some(ClockAdvance::Automatic(until));
        true
    }
    /// 原子开始跳读；无参数，返回是否成功，已有advance/shift返回false；只冻结及互斥，不设Worker预算、不唤醒参与者，成功后必须end_shift。
    pub fn begin_shift(&self) -> bool { let mut state=self.0.lock().unwrap_or_else(|error|error.into_inner());if state.advance.is_some() || state.shifting || state.host_paused.is_some(){return false;}if let Some(start)=state.running_since.take(){state.elapsed+=start.elapsed();}state.shifting=true;true }
    /// 结束本次跳读；无参数/返回/错误，保持冻结，不触碰Worker消息和任务预算；只能由成功begin_shift的owner调用。
    pub fn end_shift(&self) { self.0.lock().unwrap_or_else(|error|error.into_inner()).shifting=false; }
    /// 向指定逻辑期限推进；参数为同一时钟期限，无返回值，无错误，只允许向前。
    pub fn advance_to(&self, deadline: Instant) { let mut state = self.0.lock().unwrap_or_else(|error| error.into_inner()); state.elapsed = state.elapsed.max(deadline.saturating_duration_since(state.anchor)); }
    /// 释放推进事务；无参数、无返回值、无错误，保持冻结便于下一次推进。
    pub fn end_advance(&self) { let mut state=self.0.lock().unwrap_or_else(|error|error.into_inner());self.1.0.lock().unwrap_or_else(|error|error.into_inner()).budget=None;state.advance=None; }
    /// 将逻辑期限转换为真实唤醒期限；冻结时返回None，不应轮询自旋。
    pub fn real_deadline(&self, deadline: Instant) -> Option<Instant> { let state=self.0.lock().unwrap_or_else(|error|error.into_inner());let running=state.running_since?;let base=state.anchor+state.elapsed;Some(if deadline>=base { running.checked_add(deadline.duration_since(base)).unwrap_or(running) } else { running.checked_sub(base.duration_since(deadline)).unwrap_or(running) }) }
    /// 唤醒专用Worker重新计算真实等待；无参数、无返回值、无错误，不持有clock锁调用owner通知。
    fn wake_participants(&self) { let wakes:Vec<_>=self.1.0.lock().unwrap_or_else(|error|error.into_inner()).owners.values().map(|owner|owner.wake.clone()).collect(); for wake in wakes { wake(); } }
    /// 登记专用Worker的owner唤醒；参数为线程安全通知，返回RAII登记；不从此线程进入Worker V8。
    pub fn register_participant(&self, wake: impl Fn() + Send + Sync + 'static) -> ClockParticipant { let (lock, _) = &*self.1; let mut owners = lock.lock().unwrap_or_else(|error| error.into_inner()); owners.next_id += 1; let id = owners.next_id; let generation = owners.generation; owners.owners.insert(id, ParticipantState { deadline: None, acknowledged: generation, wake: Arc::new(wake) }); ClockParticipant { id, clock: self.clone() } }
    /// 记录已序列化并即将入父通道的Worker消息；无参数、无返回值、无错误，发送失败必须message_published回滚。
    pub fn message_enqueued(&self) { self.1.0.lock().unwrap_or_else(|error|error.into_inner()).messages+=1; }
    /// 确认消息已发布到父owner任务来源；无参数、无返回值、无错误，关闭导致丢弃同样释放计数。
    pub fn message_published(&self) { let (lock,changed)=&*self.1;let mut owners=lock.lock().unwrap_or_else(|error|error.into_inner());owners.messages=owners.messages.saturating_sub(1);changed.notify_all(); }
    /// 查询是否尚有父消息未发布；无参数，返回布尔，无错误，owner不能在此条件下提前推进或同步等待同线程relay。
    pub fn has_outgoing_messages(&self) -> bool { self.1.0.lock().unwrap_or_else(|error|error.into_inner()).messages!=0 }
    /// 获取专用Worker最早期限；无参数，返回可选期限，无错误，同期限owner间不承诺全序。
    pub fn participant_deadline(&self) -> Option<Instant> { self.1.0.lock().unwrap_or_else(|error| error.into_inner()).owners.values().filter_map(|owner| owner.deadline).min() }
    /// 唤醒并等待Worker处理当前时刻到期任务；参数为真实截止时刻，返回已执行数，超时报错且不丢任务。
    pub fn synchronize_participants(&self, until: Instant) -> Result<usize, &'static str> {
        let (lock, changed) = &*self.1;
        let (generation, wakes, before) = {
            let mut owners = lock.lock().unwrap_or_else(|error| error.into_inner());
            if owners.owners.is_empty() { return Ok(0); }
            owners.generation += 1;
            (owners.generation, owners.owners.values().map(|owner| owner.wake.clone()).collect::<Vec<_>>(), owners.executed)
        };
        for wake in wakes { wake(); }
        let mut owners = lock.lock().unwrap_or_else(|error| error.into_inner());
        while owners.owners.values().any(|owner| owner.acknowledged < generation) {
            if owners.exhausted { return Err("clock advance exceeded maxTasks; pending tasks are retained"); }
            let remaining = until.saturating_duration_since(Instant::now());
            if remaining.is_zero() { return Err("Worker clock synchronization timed out"); }
            owners = changed.wait_timeout(owners, remaining).unwrap_or_else(|error| error.into_inner()).0;
        }
        Ok(owners.executed.saturating_sub(before))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_selection_snapshot_respects_freeze_and_task_budget() {
        let clock = PageClock::default();
        assert!(!clock.timer_selection_state(false).2);
        clock.freeze();
        assert_eq!(clock.timer_selection_state(true), (clock.now_instant(), Some(clock.now_epoch_millis()), true));
        let until = Instant::now() + Duration::from_secs(1);
        assert!(clock.begin_advance(1, until));
        assert_eq!(clock.advance_state(), (false, Some(ClockAdvance::Explicit(until))));
        assert!(!clock.timer_selection_state(false).2);
        assert!(clock.claim_task());
        assert!(clock.timer_selection_state(false).2);
        clock.end_advance();
        assert_eq!(clock.advance_state(), (false, None));
    }

    #[test]
    fn automatic_batch_renews_at_the_same_logical_time() {
        let clock = PageClock::default();
        clock.set_auto_advance_enabled(true);
        clock.freeze();
        let until = Instant::now() + Duration::from_secs(1);
        assert!(!clock.begin_auto_advance(1, until));
        assert!(clock.begin_advance(1, until));
        assert!(!clock.renew_auto_advance(2, until));
        clock.end_advance();
        assert!(clock.resume());
        assert!(clock.begin_auto_advance(1, until));
        let now = clock.now_instant();
        assert!(clock.claim_task());
        assert!(!clock.claim_task());
        assert!(clock.renew_auto_advance(2, until + Duration::from_secs(1)));
        assert_eq!(clock.now_instant(), now);
        assert_eq!(clock.advance_state(), (false, Some(ClockAdvance::Automatic(until + Duration::from_secs(1)))));
        assert_eq!(clock.remaining_tasks(), Some(2));
        assert!(clock.claim_task());
        clock.end_advance();
    }
    #[test]
    fn frozen_clock_advances_without_waiting_and_is_independent() { let a = PageClock::default(); let b = PageClock::default(); a.freeze(); let start = a.now_instant(); let epoch = a.now_epoch_millis(); a.advance_to(start + Duration::from_secs(10)); assert_eq!(a.now_instant() - start, Duration::from_secs(10)); assert_eq!(a.now_epoch_millis() - epoch, 10000.0); assert!(b.now_epoch_millis() - epoch < 1000.0); assert!(a.begin_advance(10000,Instant::now()+Duration::from_secs(1))); assert!(!a.begin_advance(10000,Instant::now()+Duration::from_secs(1))); assert!(!a.resume()); a.end_advance(); assert!(a.resume()); }
    #[test]
    fn worker_barrier_visits_every_intermediate_deadline() {
        use std::sync::atomic::{AtomicBool,Ordering};
        let clock=PageClock::default();clock.freeze();let start=clock.now_instant();let (tx,rx)=std::sync::mpsc::channel();let wake=tx.clone();let participant=clock.register_participant(move||{let _=wake.send(());});
        let child=clock.clone();let stop=Arc::new(AtomicBool::new(false));let child_stop=stop.clone();
        let thread=std::thread::spawn(move||{let mut next=start+Duration::from_millis(100);while rx.recv().is_ok() { if child_stop.load(Ordering::Acquire) { break; }let mut count=0;while next<=child.now_instant() { if !child.claim_task() { break; }count+=1;next+=Duration::from_millis(100); }participant.publish(Some(next),count); }});
        let until=Instant::now()+Duration::from_secs(1);assert!(clock.begin_advance(10,until));clock.synchronize_participants(until).unwrap();let mut count=0;
        for _ in 0..10 { let next=clock.participant_deadline().unwrap();clock.advance_to(next);count+=clock.synchronize_participants(until).unwrap(); }
        assert_eq!(count,10);assert_eq!(clock.now_instant()-start,Duration::from_secs(1));assert_eq!(clock.remaining_tasks(),Some(0));clock.end_advance();stop.store(true,Ordering::Release);tx.send(()).unwrap();thread.join().unwrap();
    }
    #[test]
    fn advance_budget_is_installed_before_any_worker_wake() { use std::sync::atomic::{AtomicUsize,Ordering};let clock=PageClock::default();let wakes=Arc::new(AtomicUsize::new(0));let observed=wakes.clone();let _registration=clock.register_participant(move||{observed.fetch_add(1,Ordering::SeqCst);});assert!(clock.begin_advance(3,Instant::now()+Duration::from_secs(1)));assert_eq!(wakes.load(Ordering::SeqCst),0);assert_eq!(clock.remaining_tasks(),Some(3));assert!(clock.is_frozen());assert!(clock.claim_task());assert_eq!(clock.remaining_tasks(),Some(2));clock.end_advance(); }

    #[test]
    fn real_deadline_mapping_is_stable_between_queries_and_after_resume() { let clock=PageClock::default();let deadline=clock.now_instant()+Duration::from_millis(80);let first=clock.real_deadline(deadline).unwrap();for _ in 0..1000 { assert_eq!(clock.real_deadline(deadline),Some(first)); }clock.freeze();assert_eq!(clock.real_deadline(deadline),None);clock.advance_to(deadline-Duration::from_millis(30));assert!(clock.resume());let resumed=clock.real_deadline(deadline).unwrap();for _ in 0..1000 { assert_eq!(clock.real_deadline(deadline),Some(resumed)); } }

    #[test]
    fn relay_publication_remains_pending_across_advance_completion() { let clock=PageClock::default();clock.message_enqueued();assert!(clock.has_outgoing_messages());assert!(clock.begin_advance(1,Instant::now()+Duration::from_secs(1)));assert_eq!(clock.synchronize_participants(Instant::now()+Duration::from_millis(20)).unwrap(),0);assert!(clock.has_outgoing_messages());clock.end_advance();assert!(clock.has_outgoing_messages());clock.message_published();assert!(!clock.has_outgoing_messages()); }

}
