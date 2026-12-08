use std::ffi::c_void;

use anyhow::Result;
use serde_json::Value;

use crate::MoliBuffer;

pub type Done = unsafe extern "C" fn(*mut c_void, u64, i32, MoliBuffer);

/// 独占一次原生完成权；context只作为不透明整数跨线程，宿主保证回调前有效。
pub struct Completion {
    done: Option<Done>,
    context: usize,
    engine: u64,
}

impl Completion {
    /// 参数为已校验回调、宿主context和engine；返回独占完成权，无错误；拒绝提交前须disarm。
    pub fn new(done: Done, context: *mut c_void, engine: u64) -> Self { Self { done: Some(done), context: context as usize, engine } }

    /// 无参数；放弃未接受请求的完成权，无返回/错误；只允许提交拒绝路径调用。
    pub fn disarm(&mut self) { self.done = None; }

    /// 参数为业务结果；消费并完成一次，无返回；回调不得阻塞/抛异常，buffer所有权交给宿主。
    pub fn finish(mut self, result: Result<Value>) { self.deliver(result); }

    /// 参数为业务结果；交出序列化buffer，无返回；先清除回调，避免正常返回后Drop再次通知。
    fn deliver(&mut self, result: Result<Value>) {
        let Some(done) = self.done.take() else { return; };
        let (status, buffer) = encode(result);
        unsafe { done(self.context as *mut c_void, self.engine, status, buffer); }
    }
}

impl Drop for Completion {
    /// 无参数；异常退出或关闭时通知未完成请求，无返回；回调仍必须满足原生线程合同。
    fn drop(&mut self) { if self.done.is_some() { self.deliver(Err(anyhow::anyhow!("engine stopped before completing the request"))); } }
}

/// 参数为业务结果；返回状态与本库独占字节，序列化错误作为错误文本返回，宿主必须释放一次。
pub fn encode(result: Result<Value>) -> (i32, MoliBuffer) {
    let (status, bytes) = match result {
        Ok(value) => match serde_json::to_vec(&value) { Ok(bytes) => (0, bytes), Err(error) => (-1, error.to_string().into_bytes()) },
        Err(error) => (-1, format!("{error:#}").into_bytes()),
    };
    let mut body = bytes.into_boxed_slice();
    let buffer = MoliBuffer { data: body.as_mut_ptr(), len: body.len() };
    std::mem::forget(body);
    (status, buffer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// 参数为测试计数器及回调结果；计数并释放buffer，无返回；仅测试持有context至完成。
    unsafe extern "C" fn count(context: *mut c_void, _: u64, status: i32, buffer: MoliBuffer) {
        let counter = unsafe { &*(context as *const AtomicUsize) };
        counter.fetch_add(if status == 0 { 1 } else { 10 }, Ordering::SeqCst);
        unsafe { crate::moli_buffer_free(buffer); }
    }

    #[test]
    fn completion_has_one_owner_on_success_cancel_and_rejection() {
        let counter = AtomicUsize::new(0);
        let context = (&counter as *const AtomicUsize).cast_mut().cast();
        Completion::new(count, context, 1).finish(Ok(Value::Null));
        assert_eq!(counter.load(Ordering::SeqCst), 1);
        drop(Completion::new(count, context, 1));
        assert_eq!(counter.load(Ordering::SeqCst), 11);
        let mut rejected = Completion::new(count, context, 1);
        rejected.disarm();
        drop(rejected);
        assert_eq!(counter.load(Ordering::SeqCst), 11);
    }
}
