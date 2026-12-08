//! 让 Page 等待 Worker 同步确认时继续处理所属消息，避免阻塞 owner 线程。

use super::PageClock;
use std::{future::Future, pin::Pin, task::{Context, Poll}};

pub struct ClockSynchronization { clock: PageClock, generation: u64, before: usize }

impl PageClock {
    /// 发起一次同步确认；无参数，返回可轮询 Future，无错误；同一 Page 只保留一个活动屏障，真实截止由调用者管理。
    pub fn begin_synchronization(&self) -> ClockSynchronization {
        let (generation, before, wakes) = {
            let mut owners = self.1.0.lock().unwrap_or_else(|error| error.into_inner());
            owners.generation += 1;
            (owners.generation, owners.executed, owners.owners.values().map(|owner| owner.wake.clone()).collect::<Vec<_>>())
        };
        for wake in wakes { wake(); }
        ClockSynchronization { clock: self.clone(), generation, before }
    }
}

impl Future for ClockSynchronization {
    type Output = Result<usize, &'static str>;

    /// 轮询当前确认；cx 提供 Page 唤醒器，返回完成任务数或 Pending，任务预算耗尽报错；不推进时间、不阻塞线程。
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut owners = self.clock.1.0.lock().unwrap_or_else(|error| error.into_inner());
        if owners.owners.values().all(|owner| owner.acknowledged >= self.generation) {
            return Poll::Ready(Ok(owners.executed.saturating_sub(self.before)));
        }
        if owners.exhausted { return Poll::Ready(Err("clock advance exceeded maxTasks; pending tasks are retained")); }
        owners.synchronization_wake = Some((self.generation, cx.waker().clone()));
        Poll::Pending
    }
}

impl Drop for ClockSynchronization {
    fn drop(&mut self) {
        let mut owners = self.clock.1.0.lock().unwrap_or_else(|error| error.into_inner());
        if owners.synchronization_wake.as_ref().is_some_and(|(generation, _)| *generation == self.generation) { owners.synchronization_wake = None; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::{Arc, atomic::{AtomicUsize, Ordering}}, task::{Wake, Waker}, time::Duration};

    #[derive(Default)]
    struct Counter(AtomicUsize);
    impl Wake for Counter { fn wake(self: Arc<Self>) { self.0.fetch_add(1, Ordering::SeqCst); } }

    #[test]
    fn confirmation_and_retirement_wake_pending_page() {
        let clock = PageClock::default();
        let counter = Arc::new(Counter::default());
        let waker = Waker::from(counter.clone());
        let mut cx = Context::from_waker(&waker);
        let participant = clock.register_participant(|| {});
        let mut sync = clock.begin_synchronization();
        assert!(Pin::new(&mut sync).poll(&mut cx).is_pending());
        participant.publish(None, 2);
        assert_eq!(counter.0.load(Ordering::SeqCst), 1);
        assert_eq!(Pin::new(&mut sync).poll(&mut cx), Poll::Ready(Ok(2)));
        let mut next = clock.begin_synchronization();
        assert!(Pin::new(&mut next).poll(&mut cx).is_pending());
        drop(participant);
        assert_eq!(counter.0.load(Ordering::SeqCst), 2);
        assert_eq!(Pin::new(&mut next).poll(&mut cx), Poll::Ready(Ok(0)));
    }

    #[test]
    fn due_worker_task_and_budget_remain_authoritative() {
        let clock = PageClock::default();
        let participant = clock.register_participant(|| {});
        let until = std::time::Instant::now() + Duration::from_secs(1);
        assert!(clock.begin_advance(1, until));
        let mut sync = clock.begin_synchronization();
        let mut cx = Context::from_waker(Waker::noop());
        participant.publish(Some(clock.now_instant()), 0);
        assert!(Pin::new(&mut sync).poll(&mut cx).is_pending());
        assert!(clock.claim_task());
        assert!(!clock.claim_task());
        assert!(matches!(Pin::new(&mut sync).poll(&mut cx), Poll::Ready(Err(_))));
        clock.end_advance();
    }
}
