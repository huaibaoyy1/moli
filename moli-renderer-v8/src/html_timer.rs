//! HTML 定时器嵌套层级（HTML 规范 timer initialization steps 第 5、10 步），移植自上游 `f9cef34b27`。
//!
//! 在定时器回调里再次调用 `setTimeout`/`setInterval` 时，新任务的嵌套层级等于当前任务加一；
//! 层级超过 5 时延迟至少 4ms。`setInterval` 每次重复同样计一层。没有这个限制时，
//! `setTimeout(fn, 0)` 递归会以约 0.1ms 的间隔空转，比 Chromium 快约 40 倍，既多耗 CPU，也是可检测的时序差异。

/// 一个 HTML 定时器任务的嵌套层级与是否重复（setInterval）。
#[derive(Clone, Copy)]
pub(crate) struct HtmlTimerTask {
    nesting_level: u8,
    repeating: bool,
}

impl HtmlTimerTask {
    /// 按父任务计算新任务。
    ///
    /// 参数：`parent` 为正在运行的定时器任务（没有则视为第 0 层），`delay_ms` 为调用方给出的延迟，`repeating` 表示 setInterval。
    /// 返回新任务与实际使用的延迟：父层级大于 5 时延迟至少 4ms。层级以饱和加法递增，不会溢出。
    fn schedule(parent: Option<Self>, delay_ms: u64, repeating: bool) -> (Self, u64) {
        let nesting_level = parent.map_or(0, |task| task.nesting_level);
        let delay_ms = if nesting_level > 5 { delay_ms.max(4) } else { delay_ms };
        (Self { nesting_level: nesting_level.saturating_add(1), repeating }, delay_ms)
    }

    /// setInterval 完成一次回调后计算下一次重复。
    ///
    /// 参数为本次使用的延迟；返回下一次的任务与延迟，非重复任务返回 `None`。重复与新调度同样按嵌套层级钳制。
    pub(crate) fn repeat(self, delay_ms: u64) -> Option<(Self, u64)> {
        self.repeating.then(|| Self::schedule(Some(self), delay_ms, true))
    }
}

/// 计算 setInterval 下一次期限，按原节拍对齐（Blink 行为），不随回调耗时累计漂移。
///
/// 参数：`previous_deadline` 为本次原定期限，`dispatched_at` 为回调结束时的当前时间（与期限同一时钟域），
/// `previous_delay_ms`/`delay_ms` 为上一周期与新周期。周期变化（例如嵌套钳制生效）或为 0 时退回 `dispatched_at + delay`；
/// 否则取 `previous_deadline` 之后第一个整周期点，并像 Blink 一样留 5% 提前量：晚到的执行若离下一拍不足 5% 周期，就跳过那一拍。
pub(crate) fn next_interval_deadline(
    previous_deadline: std::time::Instant,
    dispatched_at: std::time::Instant,
    previous_delay_ms: u64,
    delay_ms: u64,
) -> std::time::Instant {
    let period = std::time::Duration::from_millis(delay_ms);
    if delay_ms != previous_delay_ms || period.is_zero() {
        return dispatched_at + period;
    }
    let elapsed = dispatched_at.saturating_duration_since(previous_deadline) + period / 20;
    let next_tick = elapsed.as_nanos().next_multiple_of(period.as_nanos());
    // 不用 from_nanos_u128：本地工具链 1.99 未必已稳定；u64 纳秒可表示约 584 年，超出时饱和。
    previous_deadline + std::time::Duration::from_nanos(u64::try_from(next_tick).unwrap_or(u64::MAX))
}

/// isolate 槽：当前正在执行回调的定时器任务，以及回调已返回、其微任务检查点尚未结束的任务。
/// Window 与同 agent 的子 Realm 共用同一个正在运行的任务。
#[derive(Default)]
struct RunningHtmlTimerTask { running: Option<HtmlTimerTask>, checkpoint: Option<HtmlTimerTask> }

/// 结束定时器任务的微任务检查点；分发方在每个任务的检查点完成后调用，避免层级泄漏到后续任务。
pub(crate) fn finish_html_timer_checkpoint(isolate: &mut v8::Isolate) {
    if let Some(current) = isolate.get_slot_mut::<RunningHtmlTimerTask>() { current.checkpoint = None; }
}

/// 为页面调用的 setTimeout/setInterval 计算嵌套任务与实际延迟。
///
/// 参数：`scope` 为调用所在作用域，`delay_ms` 为已按 WebIDL 转换的延迟，`repeating` 表示 setInterval。
/// 返回任务与钳制后的延迟。定时器回调触发的微任务继承同一层级：真 Chrome 154 里 `await` 链同样从第 7 次起受 4ms 限制。
/// 不抛异常、不执行页面 JavaScript。
pub(crate) fn schedule_html_timer(
    scope: &mut v8::PinScope<'_, '_>,
    delay_ms: u64,
    repeating: bool,
) -> (HtmlTimerTask, u64) {
    let parent = scope.get_slot::<RunningHtmlTimerTask>().and_then(|current| current.running.or(current.checkpoint));
    HtmlTimerTask::schedule(parent, delay_ms, repeating)
}

/// 在 `task` 作为“正在运行的定时器任务”期间执行 `operation`，结束（含提前返回或展开）时恢复之前的值。
///
/// 参数：`task` 为本次触发的定时器任务（非 HTML 定时器传 `None`，此时若从未设置过槽则直接执行，不写槽），
/// `operation` 为实际的回调调用。返回 `operation` 的结果。可嵌套调用。
pub(crate) fn with_html_timer_task<'s, R>(
    scope: &mut v8::PinScope<'s, '_>,
    task: Option<HtmlTimerTask>,
    operation: impl FnOnce(&mut v8::PinScope<'s, '_>) -> R,
) -> R {
    let previous = if let Some(current) = scope.get_slot_mut::<RunningHtmlTimerTask>() {
        std::mem::replace(&mut current.running, task)
    } else if task.is_some() {
        scope.set_slot(RunningHtmlTimerTask { running: task, checkpoint: None });
        None
    } else {
        return operation(scope);
    };
    let restore = RestoreHtmlTimerTask { scope, previous };
    operation(restore.scope)
}

/// 离开定时器任务作用域时把槽恢复为进入前的值。
struct RestoreHtmlTimerTask<'a, 's, 'i> {
    scope: &'a mut v8::PinScope<'s, 'i>,
    previous: Option<HtmlTimerTask>,
}

impl Drop for RestoreHtmlTimerTask<'_, '_, '_> {
    fn drop(&mut self) {
        let current = self.scope.get_slot_mut::<RunningHtmlTimerTask>().expect("an HTML timer task scope owns its isolate slot");
        current.checkpoint = current.running;
        current.running = self.previous;
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;

    use super::*;

    #[test]
    fn html_timer_clamps_short_delays_after_six_task_levels() {
        let mut parent = None;
        for expected in [0, 0, 0, 0, 0, 0, 4, 4] {
            let (task, delay) = HtmlTimerTask::schedule(parent, 0, false);
            assert_eq!(delay, expected);
            assert!(task.repeat(delay).is_none());
            parent = Some(task);
        }
        assert_eq!(HtmlTimerTask::schedule(parent, 8, false).1, 8);
        assert_eq!(HtmlTimerTask::schedule(None, 1, false).1, 1);
    }

    #[test]
    fn html_timer_applies_the_same_nesting_limit_to_interval_repetition() {
        let (mut task, mut delay) = HtmlTimerTask::schedule(None, 1, true);
        assert_eq!(delay, 1);
        for expected in [1, 1, 1, 1, 1, 4, 4] {
            (task, delay) = task.repeat(delay).unwrap();
            assert_eq!(delay, expected);
        }
    }

    #[test]
    fn html_timer_interval_keeps_its_cadence_and_skips_imminent_late_ticks() {
        let start = std::time::Instant::now();
        let ms = std::time::Duration::from_millis;
        assert_eq!(next_interval_deadline(start, start + ms(3), 10, 10), start + ms(10));
        assert_eq!(next_interval_deadline(start, start + ms(9), 10, 10), start + ms(10));
        // 离下一拍不足周期的 5% 时跳过那一拍。
        assert_eq!(next_interval_deadline(start, start + std::time::Duration::from_micros(9_600), 10, 10), start + ms(20));
        assert_eq!(next_interval_deadline(start, start + ms(25), 10, 10), start + ms(30));
        assert_eq!(next_interval_deadline(start, start + ms(3), 1, 4), start + ms(7));
    }

    #[test]
    fn html_timer_microtasks_inherit_nesting_until_checkpoint_ends() {
        struct MicrotaskDelay(u64);

        fn record_delay<'s>(
            scope: &mut v8::PinScope<'s, '_>,
            _args: v8::FunctionCallbackArguments<'s>,
            _rv: v8::ReturnValue<'s>,
        ) {
            let (_, delay_ms) = schedule_html_timer(scope, 0, false);
            scope.set_slot(MicrotaskDelay(delay_ms));
        }

        crate::ensure_v8_for_test();
        let mut isolate = v8::Isolate::new(v8::CreateParams::default());
        isolate.set_microtasks_policy(v8::MicrotasksPolicy::Explicit);
        let scope = pin!(v8::HandleScope::new(&mut isolate));
        let scope = &mut scope.init();
        let context = v8::Context::new(scope, Default::default());
        let scope = &mut v8::ContextScope::new(scope, context);
        let microtask = v8::Function::new(scope, record_delay).unwrap();
        let mut parent = None;
        for _ in 0..6 {
            parent = Some(HtmlTimerTask::schedule(parent, 0, false).0);
        }

        with_html_timer_task(scope, parent, |scope| {
            assert_eq!(schedule_html_timer(scope, 0, false).1, 4);
            scope.enqueue_microtask(microtask);
            scope.perform_microtask_checkpoint();
            assert_eq!(scope.get_slot::<MicrotaskDelay>().map(|delay| delay.0), Some(4));
            assert_eq!(schedule_html_timer(scope, 0, false).1, 4);
        });
        assert_eq!(schedule_html_timer(scope, 0, false).1, 4);
        finish_html_timer_checkpoint(scope);
        assert_eq!(schedule_html_timer(scope, 0, false).1, 0);
    }
}
