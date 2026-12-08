use super::*;

    #[test]
    fn timers_wait_until_their_deadline_in_every_ready_query() {
        let now = Instant::now();
        for delay_ms in [1, 2, 100] {
            for consume_matching in [false, true] {
                let mut scheduler = TimerScheduler::default();
                let id = scheduler.schedule_after("timer", delay_ms, now);
                let deadline = now + Duration::from_millis(delay_ms);

                for before_deadline in [now, deadline - Duration::from_nanos(1)] {
                    assert!(!scheduler.has_ready_timer(before_deadline));
                    assert!(!scheduler.has_ready_matching(before_deadline, |_| true));
                    assert_eq!(
                        scheduler.next_ready_deadline_matching(before_deadline, |_| true),
                        None
                    );
                    assert!(scheduler.take_next_ready(before_deadline).is_none());
                    assert!(
                        scheduler
                            .take_next_ready_matching(before_deadline, |_| true)
                            .is_none()
                    );
                    assert_eq!(scheduler.next_deadline(), Some(deadline));
                    assert!(scheduler.ms_to_next(before_deadline).unwrap() > 0);
                    assert_eq!(scheduler.pending_count(), 1);
                }

                assert!(scheduler.has_ready_timer(deadline));
                assert!(scheduler.has_ready_matching(deadline, |_| true));
                assert_eq!(
                    scheduler.next_ready_deadline_matching(deadline, |_| true),
                    Some(deadline)
                );
                assert_eq!(scheduler.ms_to_next(deadline), Some(0));
                let ready = if consume_matching {
                    scheduler.take_next_ready_matching(deadline, |_| true)
                } else {
                    scheduler.take_next_ready(deadline)
                }
                .unwrap();
                assert_eq!(ready.id, id);
                assert_eq!(ready.payload, "timer");
                scheduler.finish_running(id);
                assert_eq!(scheduler.pending_count(), 0);
            }
        }
    }

    #[test]
    fn ready_timers_fire_by_deadline_then_sequence() {
        let now = Instant::now();
        let mut scheduler = TimerScheduler::default();
        let slow = scheduler.schedule_after("slow", 20, now);
        let first = scheduler.schedule_after("first", 10, now);
        let second = scheduler.schedule_after("second", 10, now);

        let ready = scheduler
            .take_next_ready(now + Duration::from_millis(10))
            .expect("first timer should be ready");
        assert_eq!(ready.id, first);
        assert_eq!(ready.payload, "first");
        scheduler.finish_running(ready.id);

        let ready = scheduler
            .take_next_ready(now + Duration::from_millis(10))
            .expect("second timer should be ready");
        assert_eq!(ready.id, second);
        assert_eq!(ready.payload, "second");
        scheduler.finish_running(ready.id);

        assert!(
            scheduler
                .take_next_ready(now + Duration::from_millis(10))
                .is_none()
        );

        let ready = scheduler
            .take_next_ready(now + Duration::from_millis(20))
            .expect("slow timer should be ready");
        assert_eq!(ready.id, slow);
        assert_eq!(ready.payload, "slow");
        scheduler.finish_running(ready.id);
    }

    #[test]
    fn long_timeouts_preserve_their_full_deadline() {
        let now = Instant::now();
        for delay_ms in [u64::from(u32::MAX) + 1, 9_007_199_254_740_991] {
            let mut scheduler = TimerScheduler::default();
            let id = scheduler.schedule_after("long", delay_ms, now);
            let deadline = now + Duration::from_millis(delay_ms);
            assert_eq!(scheduler.next_deadline(), Some(deadline));
            assert!(
                scheduler
                    .take_next_ready(deadline - Duration::from_millis(1))
                    .is_none()
            );
            let ready = scheduler.take_next_ready(deadline).unwrap();
            assert_eq!(ready.id, id);
            assert_eq!(ready.delay_ms, delay_ms);
            assert!(scheduler.reschedule_running_after(id, ready.payload, delay_ms, deadline));
            assert_eq!(
                scheduler.next_deadline(),
                Some(deadline + Duration::from_millis(delay_ms))
            );
            assert!(scheduler.cancel(id));
            assert_eq!(scheduler.pending_count(), 0);
        }
    }

    #[test]
    fn cancellation_skips_pending_timers() {
        let now = Instant::now();
        let mut scheduler = TimerScheduler::default();
        let cancelled = scheduler.schedule_after("cancelled", 0, now);
        let kept = scheduler.schedule_after("kept", 0, now);

        scheduler.cancel(cancelled);

        let ready = scheduler
            .take_next_ready(now)
            .expect("kept timer should be ready");
        assert_eq!(ready.id, kept);
        assert_eq!(ready.payload, "kept");
        scheduler.finish_running(ready.id);
        assert!(scheduler.take_next_ready(now).is_none());
    }

    #[test]
    fn cancel_while_running_prevents_interval_reschedule() {
        let now = Instant::now();
        let mut scheduler = TimerScheduler::default();
        let interval = scheduler.schedule_after("tick", 0, now);

        let ready = scheduler
            .take_next_ready(now)
            .expect("interval should be ready");
        scheduler.cancel(interval);
        assert!(!scheduler.reschedule_running_after(
            ready.id,
            ready.payload,
            ready.delay_ms.max(1),
            now
        ));
        assert_eq!(scheduler.pending_count(), 0);
    }

    #[test]
    fn active_deadline_queries_ignore_cancelled_timers() {
        let now = Instant::now();
        let mut scheduler = TimerScheduler::default();
        let cancelled = scheduler.schedule_after("cancelled", 5, now);
        let kept = scheduler.schedule_after("kept", 12, now);

        scheduler.cancel(cancelled);

        assert_eq!(
            scheduler.next_deadline(),
            Some(now + Duration::from_millis(12))
        );
        assert_eq!(
            scheduler.ms_to_next(now + Duration::from_millis(8)),
            Some(4)
        );
        assert_eq!(scheduler.pending_count(), 1);

        let ready = scheduler
            .take_next_ready(now + Duration::from_millis(12))
            .expect("kept timer should become ready");
        assert_eq!(ready.id, kept);
        scheduler.finish_running(ready.id);
    }

    #[test]
    fn matching_ready_deadline_observes_selection_and_cancelled_timers() {
        let now = Instant::now();
        let mut scheduler = TimerScheduler::default();
        let cancelled = scheduler.schedule_after("cancelled", 0, now);
        scheduler.schedule_after("skipped", 0, now);
        scheduler.schedule_after("selected", 1, now);
        scheduler.cancel(cancelled);

        assert_eq!(
            scheduler.next_ready_deadline_matching(now, |payload| *payload == "selected",),
            None
        );
        assert_eq!(
            scheduler
                .next_ready_deadline_matching(now + Duration::from_millis(1), |payload| *payload
                    == "selected",),
            Some(now + Duration::from_millis(1))
        );
    }

    #[test]
    fn matching_ready_deadline_does_not_admit_a_future_timer() {
        let now = Instant::now();
        let mut scheduler = TimerScheduler::default();
        scheduler.schedule_after("earlier", 2, now);
        scheduler.schedule_after("selected", 1, now + Duration::from_micros(1_500));
        let before_selected = now + Duration::from_micros(2_499);
        assert!(scheduler.has_ready_timer(before_selected));
        assert_eq!(
            scheduler
                .next_ready_deadline_matching(before_selected, |payload| *payload == "selected"),
            None
        );
        assert!(
            scheduler
                .take_next_ready_matching(before_selected, |payload| *payload == "selected")
                .is_none()
        );
        assert_eq!(
            scheduler.next_ready_deadline_matching(now + Duration::from_micros(2_500), |payload| {
                *payload == "selected"
            },),
            Some(now + Duration::from_micros(2_500))
        );
    }

    #[test]
    fn ms_to_next_rounds_future_submillisecond_deadline_up() {
        let now = Instant::now();
        let mut scheduler = TimerScheduler::default();
        scheduler.schedule_after("soon", 1, now);

        assert_eq!(
            scheduler.ms_to_next(now + Duration::from_micros(500)),
            Some(1),
            "future timer deadlines must not be reported as immediate"
        );
        assert_eq!(
            scheduler.ms_to_next(now + Duration::from_millis(1)),
            Some(0)
        );
    }

    #[test]
    fn rescheduled_short_timer_waits_for_its_new_deadline() {
        let now = Instant::now();
        let mut scheduler = TimerScheduler::default();
        let id = scheduler.schedule_after("tick", 1, now);
        let first_deadline = now + Duration::from_millis(1);
        let ready = scheduler.take_next_ready(first_deadline).unwrap();
        assert!(scheduler.reschedule_running_after(id, ready.payload, 1, first_deadline));

        let next_deadline = first_deadline + Duration::from_millis(1);
        for before_deadline in [first_deadline, next_deadline - Duration::from_nanos(1)] {
            assert!(!scheduler.has_ready_timer(before_deadline));
            assert!(scheduler.take_next_ready(before_deadline).is_none());
            assert_eq!(scheduler.next_deadline(), Some(next_deadline));
        }
        let ready = scheduler.take_next_ready(next_deadline).unwrap();
        assert_eq!(ready.id, id);
        assert_eq!(ready.payload, "tick");
        scheduler.finish_running(id);
        assert_eq!(scheduler.pending_count(), 0);
    }

    #[test]
    fn matching_ready_timer_preserves_other_ready_timers() {
        let now = Instant::now();
        let mut scheduler = TimerScheduler::default();
        let first = scheduler.schedule_after("first", 0, now);
        let selected = scheduler.schedule_after("selected", 0, now);
        let second = scheduler.schedule_after("second", 0, now);

        assert!(scheduler.has_ready_matching(now, |payload| { *payload == "selected" }));
        let ready = scheduler
            .take_next_ready_matching(now, |payload| *payload == "selected")
            .expect("selected timer should be ready");
        assert_eq!(ready.id, selected);
        assert_eq!(ready.payload, "selected");
        scheduler.finish_running(ready.id);

        let ready = scheduler
            .take_next_ready(now)
            .expect("first timer should remain pending");
        assert_eq!(ready.id, first);
        assert_eq!(ready.payload, "first");
        scheduler.finish_running(ready.id);

        let ready = scheduler
            .take_next_ready(now)
            .expect("second timer should remain pending");
        assert_eq!(ready.id, second);
        assert_eq!(ready.payload, "second");
        scheduler.finish_running(ready.id);
    }

    #[test]
    fn matching_ready_timer_skips_many_without_reordering_remaining_timers() {
        let now = Instant::now();
        let mut scheduler = TimerScheduler::default();
        let first = scheduler.schedule_after("first", 0, now);
        let skipped = (0..64)
            .map(|_| scheduler.schedule_after("skipped", 0, now))
            .collect::<Vec<_>>();
        let selected = scheduler.schedule_after("selected", 0, now);

        let ready = scheduler
            .take_next_ready_matching(now, |payload| *payload == "selected")
            .expect("selected timer should be ready after skipped timers");
        assert_eq!(ready.id, selected);
        assert_eq!(ready.payload, "selected");
        scheduler.finish_running(ready.id);

        let ready = scheduler
            .take_next_ready(now)
            .expect("first timer should remain first after matching drain");
        assert_eq!(ready.id, first);
        assert_eq!(ready.payload, "first");
        scheduler.finish_running(ready.id);

        for skipped_id in skipped {
            let ready = scheduler
                .take_next_ready(now)
                .expect("skipped timer should remain pending");
            assert_eq!(ready.id, skipped_id);
            assert_eq!(ready.payload, "skipped");
            scheduler.finish_running(ready.id);
        }
    }

#[test]
fn paused_timer_preserves_remaining_delay_and_cancel_releases_payload() {
    use std::{cell::Cell,rc::Rc};
    struct Payload(Rc<Cell<bool>>); impl Drop for Payload { fn drop(&mut self) { self.0.set(true); } }
    let now=Instant::now(); let dropped=Rc::new(Cell::new(false)); let mut timers=TimerScheduler::default();
    let id=timers.schedule_after(Payload(dropped.clone()),100,now);
    assert!(timers.pause(id,now+Duration::from_millis(70)));
    assert!(!timers.pause(id,now+Duration::from_secs(4)));
    assert!(timers.take_next_ready(now+Duration::from_secs(10)).is_none());
    assert!(timers.resume(id,now+Duration::from_secs(10)));
    assert_eq!(timers.next_deadline(),Some(now+Duration::from_millis(10030)));
    assert!(timers.cancel(id)); assert!(dropped.get()); assert!(!timers.resume(id,now));
}
#[test]
fn running_interval_pause_controls_next_iteration_without_catchup() {
    let now=Instant::now();let mut timers=TimerScheduler::default();let id=timers.schedule_after((),100,now);
    let ready=timers.take_next_ready(now+Duration::from_millis(100)).unwrap(); assert!(timers.pause(id,now+Duration::from_millis(100)));
    assert!(timers.reschedule_running_after(id,ready.payload,100,now+Duration::from_millis(100)));
    assert!(timers.take_next_ready(now+Duration::from_secs(20)).is_none());
    assert!(timers.resume(id,now+Duration::from_secs(20))); assert_eq!(timers.next_deadline(),Some(now+Duration::from_millis(20100)));
}

#[test]
fn unrepresentable_timeout_never_becomes_immediately_ready() { let now=Instant::now();let mut timers=TimerScheduler::default();timers.schedule_after((),u64::MAX,now);assert!(!timers.has_ready_timer(now));assert!(timers.next_deadline().unwrap()>now+Duration::from_secs(3600)); }

#[test]
fn logical_advance_cannot_fire_real_network_timeout() { let now=Instant::now();let mut timers=TimerScheduler::default();let network=timers.schedule_real_after("network",100,now);let page=timers.schedule_after("page",500,now);let ready=timers.take_next_ready_dual(now+Duration::from_secs(10),now+Duration::from_millis(10),|_|true).unwrap();assert_eq!(ready.id,page);timers.finish_running(page);assert!(timers.take_next_ready_dual(now+Duration::from_secs(10),now+Duration::from_millis(99),|_|true).is_none());assert_eq!(timers.take_next_ready_dual(now+Duration::from_secs(10),now+Duration::from_millis(100),|_|true).unwrap().id,network); }
