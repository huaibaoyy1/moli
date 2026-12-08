
#[cfg(test)]
async fn wait_for_page_task_source_load_arrival(
    load: Option<crate::planning::SharedScriptSourceLoad>,
) -> bool {
    let Some(load) = load else {
        return std::future::pending().await;
    };
    let _ = load.wait_outcome().await;
    true
}

fn register_page_vm_creation() -> u64 {
    PAGE_VM_DROP_TRACKER.with(|tracker| {
        let mut tracker = tracker.borrow_mut();
        tracker.next_id = tracker
            .next_id
            .checked_add(1)
            .expect("Page VM creation sequence exhausted");
        let id = tracker.next_id;
        tracker.creation_order.push(id);
        id
    })
}

fn defer_page_vm_drop(creation_id: u64, vm: ScriptVm) {
    let ready_to_drop = PAGE_VM_DROP_TRACKER.with(|tracker| {
        let mut tracker = tracker.borrow_mut();
        tracker.pending.insert(creation_id, vm);

        let mut ready = Vec::new();
        while let Some(latest_id) = tracker.creation_order.last().copied() {
            let Some(vm) = tracker.pending.remove(&latest_id) else {
                break;
            };
            tracker.creation_order.pop();
            ready.push(vm);
        }

        ready
    });

    for vm in ready_to_drop {
        drop(vm);
    }
}

#[cfg(test)]
pub(crate) fn deferred_page_vm_drop_pending_count_for_testing() -> usize {
    PAGE_VM_DROP_TRACKER.with(|tracker| tracker.borrow().pending.len())
}

#[cfg(test)]
pub(super) mod test_support;
#[cfg(all(test, feature = "renderer-lifecycle-tests"))]
mod tests;
