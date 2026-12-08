use std::{
    num::NonZeroI64,
    sync::atomic::{AtomicI64, Ordering},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::script_vm) struct DocumentInspectorContextRegistrationId(NonZeroI64);

impl DocumentInspectorContextRegistrationId {
    /// 分配进程唯一内部Realm标识；耗尽时终止，避免复用已失效目标。
    pub(super) fn next() -> Self {
        static NEXT: AtomicI64 = AtomicI64::new(1);
        let id = NEXT
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |value| {
                value.checked_add(1)
            })
            .expect("Realm identity exhausted");
        Self(NonZeroI64::new(id).expect("Realm identity cannot be zero"))
    }
    pub(super) fn value(self) -> i64 {
        self.0.get()
    }
}
