//! 用户timer控制只操作原生记录，不影响内部生命周期和其他Realm。
use super::*;

#[derive(Clone, Copy)]
pub(crate) enum TimerControlAction { Pause, Resume, Clear }
pub(crate) struct TimerControlSnapshot { pub id: u32, pub interval: bool, pub paused: bool, pub remaining_ms: f64 }
#[derive(Clone)]
pub(crate) struct NativeTimerController { pub list: std::rc::Rc<dyn Fn() -> Vec<TimerControlSnapshot>>, pub control: std::rc::Rc<dyn Fn(Option<u32>, TimerControlAction) -> usize> }

impl ScheduledTimerTask {
    pub(super) fn is_user_timer(&self) -> bool { matches!(self.callback, ScheduledTimerCallback::Source(_)) || matches!(&self.callback, ScheduledTimerCallback::WindowWebIdl(callback) if callback.is_user_timer()) }
    pub(super) fn is_logical_time(&self) -> bool { matches!(self.callback,ScheduledTimerCallback::Source(_) | ScheduledTimerCallback::WindowWebIdl(_)) }
    fn belongs_to_realm(&self, realm: RuntimeObservableContextToken) -> bool { self.is_user_timer() && self.owner.window_binding().is_some_and(|binding| binding.realm_token() == realm) }
}

impl HostTimeoutScheduler {

    /// 丢弃所有Window Realm的到期用户timer；through为新逻辑时刻，返回timeout及interval跳过轮数，计数超出JS精确范围时报错且不修改；不动内部真实任务、RAF/idle或Worker队列。
    pub(crate) fn skip_user_until(&mut self,through:Instant)->Result<u64,&'static str>{self.scheduler.skip_logical_due(through,9_007_199_254_740_991,|task|task.is_user_timer().then_some(task.is_interval))}
    /// 列出当前Realm用户timer；参数为原生Realm标识，返回快照，无错误，不枚举内部回调。
    pub(crate) fn control_list(&self, realm: RuntimeObservableContextToken) -> Vec<TimerControlSnapshot> {
        let mut result:Vec<_>=self.scheduler.snapshot(self.now()).into_iter().filter(|(_,_,_,task)| task.belongs_to_realm(realm)).map(|(id,paused,remaining_ms,task)| TimerControlSnapshot { id: id.get(), interval: task.is_interval, paused, remaining_ms }).collect();
        if let Some(running)=self.running_timer.filter(|timer|timer.user && timer.target_realm_token==Some(realm)) { if let Some(paused)=self.scheduler.running_state(running.id) { result.push(TimerControlSnapshot { id:running.id.get(),interval:running.interval,paused,remaining_ms:if running.interval { running.delay_ms as f64 } else { 0.0 } }); } }
        result.sort_by_key(|timer|timer.id); result
    }
    /// 控制当前Realm的一个或全部用户timer；id为空时批量，返回改变数量，不影响其他Realm或内部任务。
    pub(crate) fn control_timers(&mut self, realm: RuntimeObservableContextToken, id: Option<u32>, action: TimerControlAction) -> usize {
        let mut ids: Vec<_> = self.scheduler.snapshot(self.now()).into_iter().filter(|(key,_,_,task)| id.is_none_or(|id| key.get() == id) && task.belongs_to_realm(realm)).map(|(id,_,_,_)| id).collect();
        if let Some(running) = self.running_timer.filter(|running| running.user && running.target_realm_token == Some(realm) && id.is_none_or(|id| running.id.get() == id)) { ids.push(running.id); }
        let now = self.now();
        ids.into_iter().filter(|id| match action { TimerControlAction::Pause => self.scheduler.pause(*id, now), TimerControlAction::Resume => self.scheduler.resume(*id, now), TimerControlAction::Clear => self.scheduler.cancel(*id) }).count()
    }
    /// 取得Page逻辑最早期限；无参数，返回可选期限，无错误，供原生推进而非宿主sleep使用。
    pub(crate) fn logical_next_deadline(&self) -> Option<Instant> { self.scheduler.domain_deadline(false) }
}
