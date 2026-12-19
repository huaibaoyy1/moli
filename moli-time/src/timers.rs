//! 使用期限有序集和ID哈希表，取消立即释放payload，暂停不会保留旧堆节点。
use std::{collections::{BTreeSet, HashMap, HashSet}, time::{Duration, Instant}};
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub struct TimerId(u32);
impl TimerId { pub fn new(id: u32) -> Option<Self> { (id != 0).then_some(Self(id)) } pub fn get(self) -> u32 { self.0 } }
#[derive(Debug)]
/// 已取出执行的定时器；`deadline` 为本次原定期限（逻辑或真实域），供 setInterval 按原节拍计算下一次期限。
pub struct ReadyTimer<T> { pub id: TimerId, pub delay_ms: u64, pub deadline: Instant, pub payload: T }
#[derive(Debug)]
struct ScheduledTimer<T> { sequence: u64, run_at: Instant, delay_ms: u64, payload: T, paused: Option<Duration>, real: bool }
#[derive(Debug)]
pub struct TimerScheduler<T> { pending: HashMap<TimerId, ScheduledTimer<T>>, deadlines: [BTreeSet<(Instant, u64, TimerId)>;2], running: HashSet<TimerId>, cancelled_running: HashSet<TimerId>, paused_running: HashSet<TimerId>, next_id: u32, next_sequence: u64 }
impl<T> Default for TimerScheduler<T> { fn default() -> Self { Self { pending: HashMap::new(), deadlines: [BTreeSet::new(),BTreeSet::new()], running: HashSet::new(), cancelled_running: HashSet::new(), paused_running: HashSet::new(), next_id: 1, next_sequence: 0 } } }
impl<T> TimerScheduler<T> {
    /// 登记期限；参数为payload、毫秒延迟及所属逻辑时刻，返回非零ID；超大期限饱和到最远可表示时刻，不提前执行或panic。
    pub fn schedule_after(&mut self, payload: T, delay_ms: u64, now: Instant) -> TimerId { let id = self.allocate_id(); self.schedule_existing_after(id, payload, delay_ms, now, false); id }
    /// 永久取消并释放payload；参数为ID，返回是否有效，无错误；执行中的回调仅取消后续轮次。
    pub fn cancel(&mut self, id: TimerId) -> bool { if let Some(timer) = self.pending.remove(&id) { self.deadlines[timer.real as usize].remove(&(timer.run_at, timer.sequence, id)); return true; } if self.running.contains(&id) { self.paused_running.remove(&id); return self.cancelled_running.insert(id); } false }
    /// 按payload条件取消；返回取消数量，无错误；销毁Realm时也清理已暂停任务。
    pub fn cancel_matching<F: FnMut(&T) -> bool>(&mut self, mut predicate: F) -> usize { let ids: Vec<_> = self.pending.iter().filter_map(|(id,t)| predicate(&t.payload).then_some(*id)).collect(); let count = ids.len(); for id in ids { self.cancel(id); } count }
    pub fn active_payload(&self, id: TimerId) -> Option<&T> { self.pending.get(&id).map(|t| &t.payload) }
    /// 查询执行中任务暂停状态；参数为ID，返回可选暂停布尔，已取消返回None，不暴露payload。
    pub fn running_state(&self,id:TimerId) -> Option<bool> { (self.running.contains(&id) && !self.cancelled_running.contains(&id)).then(||self.paused_running.contains(&id)) }
    /// 暂停并保留剩余延迟；参数为ID和逻辑当前时刻，返回是否改变，无错误。
    pub fn pause(&mut self, id: TimerId, now: Instant) -> bool { if let Some(t) = self.pending.get_mut(&id) { if t.paused.is_some() { return false; } t.paused = Some(t.run_at.saturating_duration_since(now)); self.deadlines[t.real as usize].remove(&(t.run_at,t.sequence,id)); return true; } self.running.contains(&id) && !self.cancelled_running.contains(&id) && self.paused_running.insert(id) }
    /// 恢复剩余延迟，不补暂停期间任务；参数为ID和当前时刻，返回是否改变，无错误。
    pub fn resume(&mut self, id: TimerId, now: Instant) -> bool { if let Some(t) = self.pending.get_mut(&id) { let Some(delay) = t.paused.take() else { return false; }; t.run_at = deadline_after(now,delay); self.deadlines[t.real as usize].insert((t.run_at,t.sequence,id)); return true; } self.paused_running.remove(&id) }
    /// 返回受控任务快照；参数为逻辑当前时刻，返回ID、暂停、剩余毫秒及借用payload，无错误。
    pub fn snapshot(&self, now: Instant) -> Vec<(TimerId,bool,f64,&T)> { let mut result: Vec<_> = self.pending.iter().map(|(id,t)| (*id,t.paused.is_some(),t.paused.unwrap_or_else(|| t.run_at.saturating_duration_since(now)).as_secs_f64()*1000.0,&t.payload)).collect(); result.sort_by_key(|x| x.0); result }
    pub fn take_next_ready(&mut self, now: Instant) -> Option<ReadyTimer<T>> { self.take_next_ready_dual(now,now,|_|true) }
    fn take(&mut self, id: TimerId) -> Option<ReadyTimer<T>> { let timer = self.pending.remove(&id)?; self.deadlines[timer.real as usize].remove(&(timer.run_at, timer.sequence, id)); self.running.insert(id); Some(ReadyTimer { id, delay_ms: timer.delay_ms, deadline: timer.run_at, payload: timer.payload }) }
    pub fn take_next_ready_matching<F: FnMut(&T) -> bool>(&mut self, now: Instant, predicate: F) -> Option<ReadyTimer<T>> { self.take_next_ready_dual(now,now,predicate) }
    pub fn has_ready_matching<F: FnMut(&T) -> bool>(&self, now: Instant, predicate: F) -> bool { self.next_ready_deadline_dual(now,now,predicate).is_some() }
    /// 真实内部任务使用独立期限索引；参数与schedule_after相同，返回ID，不会被页面虚拟时间提前触发。
    pub fn schedule_real_after(&mut self,payload:T,delay_ms:u64,now:Instant) -> TimerId { let id=self.allocate_id(); self.schedule_existing_after(id,payload,delay_ms,now,true); id }
    /// 分别按逻辑/真实当前时刻选择已就绪任务；predicate只控制归属/暂停，返回任务，无错误。
    pub fn take_next_ready_dual<F:FnMut(&T)->bool>(&mut self,logical:Instant,real:Instant,mut predicate:F) -> Option<ReadyTimer<T>> { let id=self.ready_key(logical,real,&mut predicate)?.2;self.take(id) }
    /// 查询两条时间域中的就绪期限；参数为各时钟及筛选条件，返回可选期限，无错误。
    pub fn next_ready_deadline_dual<F:FnMut(&T)->bool>(&self,logical:Instant,real:Instant,mut predicate:F) -> Option<Instant> { self.ready_key(logical,real,&mut predicate).map(|key|key.0) }
    fn ready_key<F:FnMut(&T)->bool>(&self,logical:Instant,real:Instant,predicate:&mut F) -> Option<(Instant,u64,TimerId)> { self.deadlines.iter().zip([logical,real]).filter_map(|(set,now)|set.iter().take_while(|(at,_,_)|*at<=now).find(|(_,_,id)|self.pending.get(id).is_some_and(|timer|predicate(&timer.payload))).copied()).min() }
    /// 获取指定期限域头部；real表示宿主真实域，返回可选期限，O(1)头部查询，不混入另一个时钟。
    pub fn domain_deadline(&self,real:bool) -> Option<Instant> { self.deadlines[real as usize].first().map(|key|key.0) }
    /// 预算竞争未领取成功时归还任务；参数为尚未执行payload与原期限，无返回值，无错误，保留ID及原周期。
    pub fn return_ready(&mut self,timer:ReadyTimer<T>,deadline:Instant) { self.running.remove(&timer.id);let sequence=self.next_sequence;self.next_sequence=self.next_sequence.wrapping_add(1);self.pending.insert(timer.id,ScheduledTimer { sequence,run_at:deadline,delay_ms:timer.delay_ms,payload:timer.payload,paused:None,real:false });self.deadlines[0].insert((deadline,sequence,timer.id)); }
    pub fn finish_running(&mut self, id: TimerId) { self.running.remove(&id); self.cancelled_running.remove(&id); self.paused_running.remove(&id); }
    pub fn reschedule_running_after(&mut self, id: TimerId, payload: T, delay_ms: u64, now: Instant) -> bool { self.reschedule_running_at(id,payload,delay_ms,deadline_after(now,Duration::from_millis(delay_ms)),now) }
    /// 把执行中的重复任务放回逻辑域并指定下一次期限。
    ///
    /// 参数：`delay_ms` 记为新周期，`deadline` 为调用方算好的下一次期限（setInterval 节拍对齐），`now` 用于执行中被暂停时计算剩余时间。
    /// 返回 false 表示回调期间已被取消，任务不再放回；执行中被暂停的任务放回后立即保持暂停。
    pub fn reschedule_running_at(&mut self, id: TimerId, payload: T, delay_ms: u64, deadline: Instant, now: Instant) -> bool { self.running.remove(&id); if self.cancelled_running.remove(&id) { self.paused_running.remove(&id); return false; } let paused = self.paused_running.remove(&id); self.schedule_existing_at(id,payload,delay_ms,deadline,false); if paused { self.pause(id,now); } true }
    pub fn has_ready_timer(&self, now: Instant) -> bool { self.next_deadline().is_some_and(|deadline| deadline <= now) }
    pub fn next_ready_deadline_matching<F: FnMut(&T) -> bool>(&self, now: Instant, predicate: F) -> Option<Instant> { self.next_ready_deadline_dual(now,now,predicate) }
    pub fn next_deadline(&self) -> Option<Instant> { self.deadlines.iter().filter_map(|set|set.first().map(|key|key.0)).min() }
    pub fn ms_to_next(&self, now: Instant) -> Option<u64> { self.next_deadline().map(|at| if at <= now { 0 } else { (at.duration_since(now).as_millis() as u64).max(1) }) }
    pub fn pending_count(&self) -> usize { self.pending.len() }
    /// 批量跳过逻辑域到期轮次；through为闭区间终点，limit限制精确计数，repeat返回None保留任务、Some(bool)标记是否周期；返回丢弃次数，溢出/超限时Err且不改记录。真实/暂停/执行中任务不动，复杂度取决于timer数量而非跳过次数。
    pub fn skip_logical_due<F:FnMut(&T)->Option<bool>>(&mut self,through:Instant,limit:u64,mut repeat:F)->Result<u64,&'static str>{
        let mut changes=Vec::new();let mut dropped=0u64;
        for (&id,timer) in &self.pending {
            if timer.real || timer.paused.is_some() || timer.run_at>through {continue;}
            let Some(interval)=repeat(&timer.payload) else{continue;};
            let (count,next)=if interval {
                let period=Duration::from_millis(timer.delay_ms.max(1)).as_nanos();
                let elapsed=through.duration_since(timer.run_at).as_nanos();
                let count=u64::try_from(elapsed/period+1).map_err(|_|"skipped timer count overflow")?;
                let remaining=period-elapsed%period;
                let delay=Duration::new((remaining/1_000_000_000) as u64,(remaining%1_000_000_000) as u32);
                let next=deadline_after(through,delay);
                (count,(next>through).then_some(next))
            }else{(1,None)};
            dropped=dropped.checked_add(count).filter(|total|*total<=limit).ok_or("skipped timer count exceeds limit")?;
            changes.push((id,next));
        }
        // 先完成全部计算和计数校验，再修改索引；不调用payload，避免半途失败或按每轮回调线性遍历。
        for (id,next) in changes {
            if let Some(next)=next {
                let timer=self.pending.get_mut(&id).expect("planned timer remains pending");
                self.deadlines[0].remove(&(timer.run_at,timer.sequence,id));timer.run_at=next;self.deadlines[0].insert((next,timer.sequence,id));
            }else{self.cancel(id);}
        }
        Ok(dropped)
    }
    fn schedule_existing_after(&mut self, id: TimerId, payload: T, delay_ms: u64, now: Instant,real:bool) { self.schedule_existing_at(id,payload,delay_ms,deadline_after(now,Duration::from_millis(delay_ms)),real) }
    fn schedule_existing_at(&mut self, id: TimerId, payload: T, delay_ms: u64, run_at: Instant,real:bool) { let sequence = self.next_sequence; self.next_sequence = self.next_sequence.wrapping_add(1); self.pending.insert(id,ScheduledTimer { sequence, run_at, delay_ms, payload, paused: None,real }); self.deadlines[real as usize].insert((run_at,sequence,id)); }
    fn allocate_id(&mut self) -> TimerId { loop { let id=TimerId(self.next_id.max(1)); self.next_id=self.next_id.wrapping_add(1).max(1); if !self.pending.contains_key(&id) && !self.running.contains(&id) { return id; } } }
}
#[cfg(test)]
#[path = "timers/tests.rs"]
mod tests;
#[cfg(test)]
#[path = "timers/shift_tests.rs"]
mod shift_tests;

/// 将过大延迟饱和到最远可表示期限；参数为当前时刻与延迟，返回未来期限，无错误，仅溢出慢路径做有界二分。
fn deadline_after(now:Instant,delay:Duration) -> Instant { if let Some(deadline)=now.checked_add(delay) { return deadline; } let mut low=0_u64; let mut high=delay.as_secs(); while low<high { let middle=low+(high-low)/2+(high-low)%2; if now.checked_add(Duration::from_secs(middle)).is_some() { low=middle; } else { high=middle-1; } } now.checked_add(Duration::from_secs(low)).unwrap_or(now) }
