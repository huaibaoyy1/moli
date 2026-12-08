use moli_time::PageClock;
use std::{sync::{Arc,atomic::{AtomicUsize,Ordering}},time::{Duration,Instant}};

/// 验证互斥两方向和Worker门控；无参数，失败panic；shift不进入is_advancing或建立Worker预算，结束保持冻结。
#[test]
fn shift_and_advance_are_exclusive_without_driving_workers(){
    let clock=PageClock::default();let wakes=Arc::new(AtomicUsize::new(0));let observed=wakes.clone();
    let _worker=clock.register_participant(move||{observed.fetch_add(1,Ordering::SeqCst);});
    assert!(clock.begin_shift());assert!(clock.is_frozen());assert!(!clock.is_advancing());assert!(!clock.resume());assert!(!clock.begin_shift());
    let other=clock.clone();assert!(!std::thread::spawn(move||other.begin_advance(100,Instant::now()+Duration::from_secs(1))).join().unwrap());
    let start=clock.now_instant();clock.advance_to(start+Duration::from_secs(9));clock.end_shift();
    assert_eq!(clock.now_instant()-start,Duration::from_secs(9));assert!(clock.is_frozen());assert_eq!(clock.remaining_tasks(),None);assert_eq!(wakes.load(Ordering::SeqCst),0);
    assert!(clock.begin_advance(100,Instant::now()+Duration::from_secs(1)));assert!(!clock.begin_shift());clock.end_advance();assert!(clock.begin_shift());clock.end_shift();
}
