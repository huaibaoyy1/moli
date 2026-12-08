use crate::execution::{ExecutionOutcome, PendingExecution};
use serde_json::Value;
use tokio::sync::oneshot;

#[derive(Default)]
pub(super) struct WorkerExecutionQueue {
    pending: Vec<(PendingExecution, oneshot::Sender<Result<Value, String>>)>,
}

impl WorkerExecutionQueue {
    /// 无参数，返回是否没有待续调用，无错误；供任务边界跳过空队列的V8作用域分配。
    pub(super) fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }

    /// 在当前Worker Realm执行源码；参数含源码、Promise选项和完成通道，无返回值，执行错误通过通道报告，调用者负责微任务边界。
    pub(super) fn begin(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        expression: &str,
        await_promise: bool,
        response_tx: oneshot::Sender<Result<Value, String>>,
    ) {
        if response_tx.is_closed() {
            return;
        }
        match crate::execution::begin(scope, expression, await_promise, true) {
            Ok(ExecutionOutcome::Complete(value)) => {
                let _ = response_tx.send(Ok(value));
            }
            Ok(ExecutionOutcome::Pending(pending)) => self.pending.push((pending, response_tx)),
            Err(error) => {
                let _ = response_tx.send(Err(error.to_string()));
            }
        }
    }

    /// 微任务检查点后检查结果；参数为所属Worker作用域，无返回值，取消请求在当前任务边界释放Promise引用，错误通过原通道返回。
    pub(super) fn poll(&mut self, scope: &mut v8::PinScope<'_, '_>) {
        let mut index = 0;
        while index < self.pending.len() {
            if self.pending[index].1.is_closed() {
                self.pending.swap_remove(index);
                continue;
            }
            let result = crate::execution::poll(scope, &self.pending[index].0);
            if matches!(result, Ok(None)) {
                index += 1;
                continue;
            }
            let (_, response_tx) = self.pending.swap_remove(index);
            let result = result.map_err(|error| error.to_string()).and_then(|value| {
                value.ok_or_else(|| "Worker evaluation did not settle".to_owned())
            });
            let _ = response_tx.send(result);
        }
    }
}

impl WorkerExecutionQueue {
    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.pending.len()
    }

    /// 结束全部待续调用；无参数及返回值，完成通道报告Worker不可用，必须在所属Isolate销毁前调用以释放全部Global。
    pub(super) fn cancel_all(&mut self) {
        for (_, response_tx) in self.pending.drain(..) {
            let _ = response_tx.send(Err("WorkerRuntimeUnavailable".to_owned()));
        }
    }
}

impl Drop for WorkerExecutionQueue {
    fn drop(&mut self) {
        self.cancel_all();
    }
}
