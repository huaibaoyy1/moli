//! 一次性主文档批准。只传递独立正文快照，不借用 Page 或 V8 状态。
use std::{sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}}, time::Duration};
use anyhow::{Context, Result, bail, ensure};
use tokio::sync::{Notify, oneshot};

pub const APPROVAL_BODY_LIMIT: usize = 4 * 1024 * 1024;

#[derive(Debug, Default)]
pub struct NavigationApproval {
    slot: Mutex<Option<Slot>>,
    last_id: AtomicU64,
    ready: Notify,
}

#[derive(Debug)]
struct Slot {
    id: u64,
    taken: bool,
    response: Option<crate::response_observer::ObservedResponse>,
    decision: Option<oneshot::Sender<bool>>,
}

impl NavigationApproval {
    /// 查询指定注册仍有效，供独立宿主等待判断结束或空闲。
    pub fn active(&self, id: u64) -> bool { self.slot.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|slot| slot.id == id) }
    /// 注册一次批准；重复注册报错，id 由独立宿主会话校验。
    pub fn start(&self, id: u64) -> Result<()> {
        let mut slot = self.slot.lock().unwrap_or_else(|e| e.into_inner());
        ensure!(slot.is_none(), "main-document approval already registered");
        ensure!(id > self.last_id.load(Ordering::Relaxed), "main-document approval ID has already been used");
        self.last_id.store(id, Ordering::Relaxed);
        *slot = Some(Slot { id, taken: false, response: None, decision: None });
        Ok(())
    }

    /// 将注册绑定到一次导航，返回负责取消的租约；重复或取消报错。
    pub fn claim(self: &Arc<Self>, id: u64) -> Result<ApprovalLease> {
        let mut current = self.slot.lock().unwrap_or_else(|e| e.into_inner());
        let slot = current.as_mut().filter(|slot| slot.id == id && !slot.taken).context("main-document approval is unavailable")?;
        slot.taken = true;
        Ok(ApprovalLease { approval: self.clone(), id })
    }

    /// 等待正文快照；注销后返回空，真实等待上限到达也返回空供宿主继续询问。
    pub async fn next(self: Arc<Self>, id: u64) -> Option<crate::response_observer::ObservedResponse> {
        tokio::time::timeout(Duration::from_secs(25), async {
            loop {
                let ready = self.ready.notified();
                tokio::pin!(ready);
                ready.as_mut().enable();
                {
                    let mut current = self.slot.lock().unwrap_or_else(|e| e.into_inner());
                    let slot = current.as_mut().filter(|slot| slot.id == id)?;
                    if let Some(response) = slot.response.take() { return Some(response); }
                }
                ready.await;
            }
        }).await.ok().flatten()
    }

    /// 消费一次批准权。过期、没收到正文或重复决定报错。
    pub fn decide(&self, id: u64, accepted: bool) -> Result<()> {
        let mut current = self.slot.lock().unwrap_or_else(|e| e.into_inner());
        let Some(slot) = current.as_mut().filter(|slot| slot.id == id) else { bail!("main-document approval has ended"); };
        let decision = slot.decision.take().context("main-document response is not waiting for approval")?;
        *current = None;
        drop(current);
        self.ready.notify_waiters();
        decision.send(accepted).map_err(|_| anyhow::anyhow!("main-document approval has ended"))
    }

    /// 取消指定批准或全部批准；唤醒等待，不再交付快照。
    pub fn stop(&self, id: Option<u64>) {
        let mut current = self.slot.lock().unwrap_or_else(|e| e.into_inner());
        if current.as_ref().is_some_and(|slot| id.is_none_or(|id| id == slot.id)) { *current = None; }
        drop(current);
        self.ready.notify_waiters();
    }
}

pub struct ApprovalLease { approval: Arc<NavigationApproval>, id: u64 }

impl Drop for ApprovalLease {
    fn drop(&mut self) { self.approval.stop(Some(self.id)); }
}

impl ApprovalLease {
    /// 等待取消注册，隐藏通知通道，防止已取消导航仍缓冲正文。
    pub async fn cancelled(&self) {
        loop {
            let ready = self.approval.ready.notified();
            tokio::pin!(ready);
            ready.as_mut().enable();
            if !self.approval.active(self.id) { return; }
            ready.await;
        }
    }

    /// 发布完整正文并等待宿主决定。拒绝、超时、关闭或超限均返回错误，不交付页面。
    pub async fn review(&self, url: String, status: u16, headers: Vec<(String, Vec<u8>)>, bytes: &[u8]) -> Result<()> {
        ensure!(bytes.len() <= APPROVAL_BODY_LIMIT && headers.len() <= 1024 && headers.iter().map(|(name, value)| name.len().saturating_add(value.len())).sum::<usize>() <= 64 * 1024, "main-document approval response exceeds capacity");
        let text = String::from_utf8_lossy(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes)).into_owned();
        let (done, wait) = oneshot::channel();
        {
            let mut current = self.approval.slot.lock().unwrap_or_else(|e| e.into_inner());
            let slot = current.as_mut().filter(|slot| slot.id == self.id).context("main-document approval cancelled")?;
            slot.response = Some(crate::response_observer::ObservedResponse { id: self.id, url, status, headers, text });
            slot.decision = Some(done);
        }
        self.approval.ready.notify_waiters();
        let accepted = tokio::time::timeout(Duration::from_secs(30), wait).await.context("main-document approval timed out")?.context("main-document approval cancelled")?;
        ensure!(accepted, "navigation rejected by response handler");
        Ok(())
    }
}
