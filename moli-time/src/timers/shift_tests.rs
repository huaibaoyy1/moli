use super::*;

/// 验证批量跳过的范围及未来周期；无参数，断言失败panic，仅测试逻辑用户任务，真实/内部/暂停任务必须保留。
#[test]
fn skip_due_keeps_other_domains_and_one_future_interval(){
    let now=Instant::now();let mut timers=TimerScheduler::default();
    let interval=timers.schedule_after((true,true),1,now);
    let once=timers.schedule_after((true,false),3,now);
    let future=timers.schedule_after((true,false),20,now);
    let paused=timers.schedule_after((true,true),2,now);assert!(timers.pause(paused,now));
    let internal=timers.schedule_after((false,false),1,now);
    let real=timers.schedule_real_after((true,false),1,now);
    let through=now+Duration::from_millis(9);
    assert_eq!(timers.skip_logical_due(through,u64::MAX,|&(user,repeat)|user.then_some(repeat)),Ok(10));
    assert!(timers.active_payload(once).is_none());
    assert!(timers.active_payload(future).is_some()&&timers.active_payload(internal).is_some()&&timers.active_payload(real).is_some());
    assert_eq!(timers.snapshot(through).into_iter().find(|row|row.0==paused).map(|row|(row.1,row.2)),Some((true,2.0)));
    assert!(timers.take_next_ready_dual(through,now,|&(user,_)|user).is_none());
    let next=through+Duration::from_millis(1);
    let ready=timers.take_next_ready_dual(next,now,|&(user,_)|user).unwrap();assert_eq!(ready.id,interval);
    assert!(timers.reschedule_running_after(ready.id,ready.payload,ready.delay_ms,next));
    assert!(timers.take_next_ready_dual(next,now,|&(user,_)|user).is_none());
}

/// 验证跳过十亿轮无需逐轮执行且超限不半修改；无参数，失败panic，计数校验必须先于索引变更。
#[test]
fn skip_large_interval_count_is_exact_and_limit_is_atomic(){
    let now=Instant::now();let mut timers=TimerScheduler::default();let id=timers.schedule_after(true,1,now);
    let through=now+Duration::from_millis(1_000_000_000);
    let original=timers.domain_deadline(false);
    assert!(timers.skip_logical_due(through,10,|_|Some(true)).is_err());
    assert_eq!(timers.domain_deadline(false),original);assert!(timers.active_payload(id).is_some());
    assert_eq!(timers.skip_logical_due(through,u64::MAX,|_|Some(true)),Ok(1_000_000_000));
    assert_eq!(timers.domain_deadline(false),Some(through+Duration::from_millis(1)));
}

/// 验证正在执行的interval不被批量操作取消；无参数，失败panic；本轮回调已经运行，完成后按新当前时刻重排。
#[test]
fn skip_does_not_discard_running_timer(){
    let now=Instant::now();let mut timers=TimerScheduler::default();let id=timers.schedule_after(true,1,now);
    let ready=timers.take_next_ready(now+Duration::from_millis(1)).unwrap();
    assert_eq!(timers.skip_logical_due(now+Duration::from_secs(9),u64::MAX,|_|Some(true)),Ok(0));
    assert_eq!(timers.running_state(id),Some(false));
    assert!(timers.reschedule_running_after(id,ready.payload,1,now+Duration::from_secs(9)));
    assert_eq!(timers.domain_deadline(false),Some(now+Duration::from_millis(9001)));
}
