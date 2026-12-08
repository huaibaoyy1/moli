//! 开发版宿主V8 CPU采样；父模块用debug_assertions门控，正式release不编入。
use std::sync::{Arc, Mutex};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use moli_v8_platform::{V8CpuTraceConfiguration, V8CpuTraceSession, start_v8_cpu_trace};
use crate::completion::Completion;

static SESSION: Mutex<Option<V8CpuTraceSession>> = Mutex::new(None);

/// 校验开发诊断操作名；request为宿主JSON，返回是否由本模块处理，无副作用或错误。
pub(crate) fn accepts(request: &Value) -> bool { matches!(request.get("op").and_then(Value::as_str), Some("diagnosticCpuStart" | "diagnosticCpuStop")) }

/// 参数为开发诊断请求及独占完成权，返回提交结果；不在语言线程操作V8，由既有owner路由执行开始/结束，超时拒绝。
pub(crate) fn dispatch(request: Value, done: Completion) -> Result<()> {
    if !request.as_object().is_some_and(|v|v.len()==1) { done.finish(Err(anyhow::anyhow!("CPU diagnostic accepts only op"))); return Ok(()); }
    let completion=Arc::new(Mutex::new(Some(done)));let pending=Arc::clone(&completion);
    let spawned=std::thread::Builder::new().name("dll-cpu-diagnostic".into()).spawn(move || {
        let done=pending.lock().unwrap().take().unwrap();
        let result = (|| -> Result<Value> {
            let runtime=tokio::runtime::Builder::new_current_thread().enable_time().build()?;
            runtime.block_on(async {
                // 仅诊断线程持锁串行化整轮控制，避免start/stop交错；owner回调不读取此锁。
                let mut state=SESSION.lock().unwrap_or_else(|error|error.into_inner());
                if request["op"]=="diagnosticCpuStart" {
                    ensure!(state.is_none(),"CPU diagnostic already active");
                    let session=start_v8_cpu_trace(V8CpuTraceConfiguration::bounded_for_trace_buffer(16*1024*1024)).map_err(|error|anyhow::anyhow!("{error:?}"))?;
                    let barrier=session.start_barrier();
                    tokio::time::timeout(std::time::Duration::from_secs(20),barrier.wait()).await.context("CPU start timed out")?;
                    *state=Some(session);
                    Ok(json!({"started":true}))
                } else {
                    let pending=state.take().context("CPU diagnostic not active")?.stop();
                    let result=tokio::time::timeout(std::time::Duration::from_secs(20),pending.wait()).await.context("CPU stop timed out")?;
                    let profiles=result.profiles().iter().map(|part|Ok(json!({"isolateId":part.isolate_id(),"samples":part.sample_count(),"profile":serde_json::from_slice::<Value>(part.profile_json())?}))).collect::<Result<Vec<_>>>()?;
                    Ok(json!({"profiles":profiles,"dataLoss":result.data_loss_occurred()}))
                }
            })
        })();
        done.finish(result);
    });
    if let Err(error)=spawned { if let Some(done)=completion.lock().unwrap().take() { done.finish(Err(error).context("CPU diagnostic thread failed")); } }
    Ok(())
}
