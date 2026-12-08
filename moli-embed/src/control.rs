//! 纯Rust Page控制能力表；网络及原生搜索通知不借EmbeddedPage，evaluate等待期间仍可交付。
use std::{collections::HashMap, sync::{Arc, Mutex}};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use crate::owner::Request;
use moli_core::runtime::EmbeddedNetworkController;
use moli_core::runtime::EmbeddedFileChecksumController;

#[derive(Clone, Default)]
pub(crate) struct Controls(Arc<Mutex<HashMap<u64, (u64, EmbeddedNetworkController, EmbeddedFileChecksumController)>>>);
impl Controls {
    /// 登记 Page 会话及纯 Rust 控制器；换代需在旧控制器关闭后登记，不持有 V8 句柄。
    pub(crate) fn insert(&self, id: u64, session: u64, controller: EmbeddedNetworkController, checksum: EmbeddedFileChecksumController) { self.0.lock().unwrap_or_else(|e| e.into_inner()).insert(id, (session, controller, checksum)); }
    /// 返回下一代控制器的安全整数编号；Page 关闭或编号耗尽报错，不修改当前会话。
    pub(crate) fn next_session(&self, id: u64) -> Result<u64> {
        let controls = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let (session, _, _) = controls.get(&id).context("unknown or closed page")?;
        ensure!(*session < 9_007_199_254_740_991, "Page session IDs exhausted");
        Ok(session + 1)
    }
    /// 参数为目标Page或空（全部）；无返回/错误，先唤醒全部Pending再排入原Page关闭，不自动回填。
    pub(crate) fn close(&self, page: Option<u64>) { let controls = self.0.lock().unwrap_or_else(|e| e.into_inner()); for (id, (_, control, checksum)) in controls.iter() { if page.is_none_or(|page| page == *id) { control.close(); checksum.close(); } } }
    /// 参数为已关闭Page ID；无返回/错误，只移除控制能力，不收回已交宿主的快照。
    pub(crate) fn remove(&self, id: u64) { self.0.lock().unwrap_or_else(|e| e.into_inner()).remove(&id); }
    /// 内部等待指定Page关闭；id为空时永不就绪，返回纯RustFuture，无错误；只用于owner操作取消，不校验宿主订阅代号。
    pub(crate) fn wait_page_closed(&self, id: Option<u64>) -> impl std::future::Future<Output=()> + Send + 'static + use<> {
        let controller=id.and_then(|id|self.0.lock().unwrap_or_else(|e|e.into_inner()).get(&id).map(|(_,_,controller)|controller.clone()));
        async move {if let Some(controller)=controller {controller.wait_closed().await;}else {std::future::pending::<()>().await;}}
    }
    /// 参数为控制请求；返回已验证独占控制器；失效ID拒绝，无Page可变重入。
    fn get(&self, request: &Value) -> Result<(EmbeddedNetworkController, EmbeddedFileChecksumController)> {
        let id = request.get("page").and_then(Value::as_u64).context("network page required")?;
        let session = request.get("session").map(|value| value.as_u64().context("invalid Page session ID")).transpose()?.unwrap_or_default();
        let controls = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let (current, controller, checksum) = controls.get(&id).context("unknown or closed page")?;
        ensure!(session == *current, "network control belongs to a retired Page session");
        Ok((controller.clone(), checksum.clone()))
    }
    /// 参数为独占ABI请求；无返回；poll独立spawn等待，其余同步操作即刻完成，所有完成权只消费一次。
    pub(crate) fn dispatch(&self, request: Request) {
        if request.value.get("action").and_then(Value::as_str) == Some("closeAll") { self.close(None); request.done.finish(Ok(Value::Null)); return; }
        let (controller, checksum) = match self.get(&request.value) { Ok(controller) => controller, Err(error) => { request.done.finish(Err(error)); return; } };
        if request.value.get("op").and_then(Value::as_str) == Some("huaibaoFileChecksum") {
            if request.value.get("action").and_then(Value::as_str) == Some("next") {
                let waiting=checksum.next(&request.value);tokio::task::spawn_local(async move {request.done.finish(waiting.await);});
            } else {request.done.finish(checksum.control(&request.value));}
            return;
        }
        let action = request.value.get("action").and_then(Value::as_str);
        if action == Some("nextRequestFailure") {
            let waiting = controller.next_request_failure(&request.value);
            tokio::task::spawn_local(async move { request.done.finish(waiting.await); });
        } else if action == Some("nextApproval") {
            let waiting = controller.next_approval(&request.value);
            tokio::task::spawn_local(async move { request.done.finish(waiting.await); });
        } else if action == Some("nextResponse") {
            let waiting = controller.next_response(&request.value);
            tokio::task::spawn_local(async move { request.done.finish(waiting.await); });
        } else if action == Some("nextRequest") {
            let timeout_ms = match request.value.get("timeoutMs").map(|value| value.as_u64().context("nextRequest timeoutMs must be an integer")).transpose() { Ok(value) => value.unwrap_or(30000), Err(error) => { request.done.finish(Err(error)); return; } };
            let waiting = controller.next_request(timeout_ms);
            tokio::task::spawn_local(async move { request.done.finish(waiting.await); });
        } else { request.done.finish(controller.control(&request.value)); }
    }
}
