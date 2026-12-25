//! 冷启动时避免对同一 HTTP/2 站点重复建连。
//!
//! 传输层在握手完成前不知道对方是否支持 HTTP/2，因此并发 N 个请求会建 N 条连接，再丢掉 N-1 条。
//! 这里让首个请求先建连，其余请求等到协议谈成后再出发：HTTP/2 共用一条连接，HTTP/1.1 照旧各建各的。
use dashmap::DashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};
use tokio::sync::Notify;
use url::Url;

/// 最近一次写出请求在此时间内，视为连接仍在。超过后重新选一个先行请求；连接其实还在时只多等几十微秒。
// shortcut: 连接在此窗口内断开又恰逢并发时仍会重复建连；底层暴露连接状态后改为直接查询。
const WARM: Duration = Duration::from_secs(5);

/// 一个连接池内各站点的闸门。
#[derive(Debug, Default)]
pub(crate) struct OriginGates(DashMap<String, Arc<OriginGate>>);

impl OriginGates {
    /// 取目标站点的闸门；明文地址不会协商 HTTP/2，无需等待。
    pub(crate) fn for_url(&self, url: &str) -> Option<Arc<OriginGate>> {
        let url = Url::parse(url).ok().filter(|url| url.scheme() == "https")?;
        Some(self.0.entry(url.origin().ascii_serialization()).or_default().clone())
    }
}

#[derive(Debug, Default)]
pub(crate) struct OriginGate {
    state: Mutex<State>,
    released: Notify,
}

#[derive(Debug, Default)]
struct State {
    connecting: bool,
    http1: bool,
    written_at: Option<Instant>,
}

/// 先行请求的凭证；无论成功、失败还是被取消，丢弃时都会放行其余请求。
pub(crate) struct Lead(Arc<OriginGate>);

impl Drop for Lead {
    fn drop(&mut self) {
        self.0.update(|state| state.connecting = false);
        self.0.released.notify_waiters();
    }
}

impl OriginGate {
    fn update<T>(&self, change: impl FnOnce(&mut State) -> T) -> T {
        change(&mut self.state.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// 需要时等待先行请求谈成协议；返回 `Some` 表示自己就是先行请求，须持有到收到响应为止。
    pub(crate) async fn enter(self: &Arc<Self>) -> Option<Lead> {
        let released = self.released.notified();
        tokio::pin!(released);
        // 先登记再检查状态，否则两者之间的放行会丢失。
        released.as_mut().enable();
        let (ready, lead) = self.update(|state| {
            let ready = state.http1 || state.written_at.is_some_and(|at| at.elapsed() < WARM);
            let lead = !ready && !state.connecting;
            state.connecting |= lead;
            (ready, lead)
        });
        if lead {
            return Some(Lead(self.clone()));
        }
        if !ready {
            released.await;
        }
        None
    }

    /// 请求头开始写出：此时协议已谈成，HTTP/2 连接也已入池。
    pub(crate) fn written(&self, http1: bool) {
        let waiting = self.update(|state| {
            state.http1 = http1;
            state.written_at = Some(Instant::now());
            // 先行请求可能长时间等响应，这里就结束“建连中”，不让后来者跟着等。
            std::mem::take(&mut state.connecting)
        });
        if waiting {
            self.released.notify_waiters();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::timeout;

    const SOON: Duration = Duration::from_millis(50);

    fn gate() -> Arc<OriginGate> {
        OriginGates::default().for_url("https://a.test/x").unwrap()
    }

    #[tokio::test]
    async fn followers_wait_until_the_lead_writes() {
        let gate = gate();
        let lead = gate.enter().await;
        assert!(lead.is_some());
        assert!(timeout(SOON, gate.enter()).await.is_err());
        let (follower, ()) = tokio::join!(gate.enter(), async { gate.written(false) });
        assert!(follower.is_none());
        // 先行请求还在等响应，后来的请求也不必等。
        assert!(timeout(SOON, gate.enter()).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn a_failed_lead_releases_everyone() {
        let gate = gate();
        let lead = gate.enter().await;
        let (first, second, ()) = tokio::join!(gate.enter(), gate.enter(), async { drop(lead) });
        assert!(first.is_none() && second.is_none());
        assert!(gate.enter().await.is_some());
    }

    #[tokio::test]
    async fn http1_origins_and_plain_urls_never_wait() {
        let gate = gate();
        let _lead = gate.enter().await;
        gate.written(true);
        assert!(timeout(SOON, gate.enter()).await.unwrap().is_none());
        assert!(OriginGates::default().for_url("http://a.test/").is_none());
    }
}
