use crate::util::{context_host_ptr_from_global_bridge, enqueue_host_microtask};

use super::{ObserverStore, dom_access};

/// 相交与尺寸观察者在每帧的动画帧回调之后投递；比动画帧的 16 毫秒晚 1 毫秒以保持先后。
pub(crate) const OBSERVER_FRAME_DELAY_MS: u64 = 17;

#[derive(Clone, Copy)]
pub(super) enum ObserverTask {
    MutationDelivery,
    IntersectionCheck,
    IntersectionDelivery,
}

impl ObserverStore {
    pub(super) fn request_task(&mut self, task: ObserverTask) -> bool {
        let scheduled = self.task_scheduled_mut(task);
        if *scheduled {
            return false;
        }
        *scheduled = true;
        true
    }

    pub(super) fn cancel_task(&mut self, task: ObserverTask) {
        *self.task_scheduled_mut(task) = false;
    }

    pub(super) fn begin_task(&mut self, task: ObserverTask) {
        *self.task_scheduled_mut(task) = false;
    }

    fn task_scheduled_mut(&mut self, task: ObserverTask) -> &mut bool {
        match task {
            ObserverTask::MutationDelivery => &mut self.mutation_delivery_scheduled,
            ObserverTask::IntersectionCheck => &mut self.intersection_check_scheduled,
            ObserverTask::IntersectionDelivery => &mut self.intersection_delivery_scheduled,
        }
    }
}

/// 登记一次观察者任务；相交检查排到下一帧，其余在微任务中执行；返回是否登记成功。
pub(super) fn enqueue(scope: &mut v8::PinScope<'_, '_>, task: ObserverTask) -> bool {
    if matches!(task, ObserverTask::IntersectionCheck) { return enqueue_intersection_frame(scope); }
    let callback = match task {
        ObserverTask::MutationDelivery => {
            v8::Function::builder(flush_mutation_observers_callback).build(scope)
        }
        ObserverTask::IntersectionCheck => return false,
        ObserverTask::IntersectionDelivery => {
            v8::Function::builder(flush_intersection_observers_callback).build(scope)
        }
    };
    let Some(callback) = callback else {
        return false;
    };
    enqueue_host_microtask(scope, callback);
    true
}

/// 把整页共用的相交检查登记到顶层窗口的下一帧，避免触发变动的子框架移除后检查丢失；返回是否登记成功。
fn enqueue_intersection_frame(scope: &mut v8::PinScope<'_, '_>) -> bool {
    let Some(host) = context_host_ptr_from_global_bridge(scope) else { return false; };
    let context = unsafe { &mut *host }
        .page_top_window(scope)
        .and_then(|window| window.get_creation_context(scope))
        .unwrap_or_else(|| scope.get_current_context());
    let scope = &mut v8::ContextScope::new(scope, context);
    let delay = unsafe { &*host }.observer_frame_delay_ms();
    v8::Function::builder(flush_intersection_checks_callback)
        .build(scope)
        .is_some_and(|callback| unsafe { &mut *host }.queue_internal_task_after(scope, callback, delay))
}

fn flush_mutation_observers_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        dom_access::flush_mutation_observers(scope, host_ptr);
    }
    rv.set_undefined();
}

fn flush_intersection_checks_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        dom_access::flush_intersection_checks(scope, host_ptr);
    }
    rv.set_undefined();
}

fn flush_intersection_observers_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        dom_access::flush_intersection_observers(scope, host_ptr);
    }
    rv.set_undefined();
}
