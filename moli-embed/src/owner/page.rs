//! Page本地FIFO：Core/Rc只在原engine owner的LocalSet运行，跨Page等待不占用全局分发器。
use anyhow::{Context, Result, bail, ensure};
use moli_core::runtime::EmbeddedPage;
use serde_json::{Map, Value, json};
use tokio::{sync::{mpsc, watch}, task::JoinSet, time::{Instant, timeout_at}};
use super::{ClientState, Command, Completion, create_page, value};
use crate::control::Controls;

pub(super) struct PageRequest { pub command: Command, pub done: Completion, pub deadline: Instant }
pub(super) struct PageLane { sender: mpsc::Sender<PageRequest>, stop: watch::Sender<bool> }
struct PageSession { page: EmbeddedPage, options: Map<String, Value> }

impl PageLane {
    /// 将已接受的命令交给本Page FIFO；满队列/退出通过原完成权报错，无阻塞、无跨Page借用。
    pub(super) fn submit(&self, request: PageRequest) {
        if let Err(error) = self.sender.try_send(request) { let reason = error.to_string(); error.into_inner().done.finish(Err(anyhow::anyhow!("Page command queue unavailable: {reason}"))); }
    }
    /// 通知本地任务取消当前等待并释放Page；无返回/错误，真正释放由engine等待JoinSet确认。
    pub(super) fn stop(&self) { let _ = self.stop.send(true); }
}

/// 创建有界Page任务；参数为ID/配置/完成权/截止时刻及所属engine，返回投递端；创建失败完成原请求，不留Page。
/// spawn_local保持非Send资源的线程归属；只增加本地任务，不为每次命令创建OS线程。
pub(super) fn start(id: u64, options: Map<String, Value>, done: Completion, deadline: Instant, client: &ClientState, tasks: &mut JoinSet<(u64, Result<()>)>) -> PageLane {
    let (sender, receiver) = mpsc::channel(32); let (stop, stopped) = watch::channel(false);
    let controls = client.controls.clone(); let engine_shutdown = client.shutdown.clone();
    tasks.spawn_local(async move { (id, run(id, options, done, deadline, receiver, stopped, controls, engine_shutdown).await) });
    PageLane { sender, stop }
}

/// 独占Page的创建、FIFO执行和释放；关闭优先打断等待，所有已接受请求恰好完成一次，释放失败返回engine。
/// deadline沿用提交时刻及60秒engine失效规则；reset/close自身不被旧会话关闭信号提前取消。
async fn run(id: u64, options: Map<String, Value>, done: Completion, deadline: Instant, mut receiver: mpsc::Receiver<PageRequest>, mut stopped: watch::Receiver<bool>, controls: Controls, engine_shutdown: watch::Sender<bool>) -> Result<()> {
    let initialized = tokio::select! { biased; _ = stopped.changed() => { done.finish(Err(anyhow::anyhow!("engine stopped before completing the request"))); return Ok(()); } result = timeout_at(deadline, create_page(&options)) => result };
    let page = match initialized {
        Ok(Ok(page)) => page,
        Ok(Err(error)) => { done.finish(Err(error)); return Ok(()); }
        Err(_) => { done.finish(Err(anyhow::anyhow!("engine response timed out; engine invalidated"))); let _ = engine_shutdown.send(true); return Ok(()); }
    };
    controls.insert(id, 0, page.network_controller(), page.file_checksum_controller());
    let mut entry = Some(PageSession { page, options }); done.finish(Ok(json!({"page":id})));
    loop {
        let request = tokio::select! { biased; _ = stopped.changed() => break, request = receiver.recv() => match request { Some(request) => request, None => break } };
        let PageRequest { command, done, deadline } = request;
        let closing = matches!(command, Command::ClosePage { .. });
        let cancel_page = if matches!(command, Command::ClosePage { .. } | Command::ResetPage { .. }) { None } else { Some(id) };
        let page_closed = controls.wait_page_closed(cancel_page); tokio::pin!(page_closed);
        let mut stopping = false;
        let result = {
            let operation = timeout_at(deadline, execute(command, id, &mut entry, &controls)); tokio::pin!(operation);
            tokio::select! {
                biased;
                _ = stopped.changed() => { stopping = true; Err(anyhow::anyhow!("Page operation cancelled because Page was closed")) }
                _ = &mut page_closed => Err(anyhow::anyhow!("Page operation cancelled because Page was closed")),
                result = &mut operation => match result {
                    Ok(result) => result,
                    Err(_) => { stopping = true; let _ = engine_shutdown.send(true); Err(anyhow::anyhow!("engine response timed out; engine invalidated")) }
                }
            }
        };
        done.finish(result);
        if closing || stopping || entry.is_none() { break; }
    }
    receiver.close(); while let Ok(request) = receiver.try_recv() { drop(request); }
    controls.close(Some(id)); controls.remove(id);
    if let Some(entry) = entry { entry.page.close().await?; }
    Ok(())
}

/// 执行当前Page已校验命令；返回原业务JSON，错误透传；调用方独占entry，状态变更/失败处理沿原合同。
async fn execute(command: Command, id: u64, slot: &mut Option<PageSession>, controls: &Controls) -> Result<Value> {
    if matches!(command, Command::ClosePage { .. }) { controls.close(Some(id)); controls.remove(id); slot.take().context("unknown or closed page")?.page.close().await?; return Ok(Value::Null); }
    if let Command::ResetPage { options, .. } = command {
        let session = controls.next_session(id)?;
        let entry = slot.as_mut().context("unknown or closed page")?;
        let mut merged = entry.options.clone();
        let rendering=options.get("rendering").and_then(Value::as_object).map(|update| { let mut value=merged.get("rendering").and_then(Value::as_object).cloned().unwrap_or_default();value.extend(update.clone());Value::Object(value) });
        merged.extend(options);if let Some(value)=rendering { merged.insert("rendering".into(),value); }
        let replacement = create_page(&merged).await?;
        if let Err(error) = entry.page.replace_session(replacement).await {
            controls.remove(id); if let Some(invalid) = slot.take() { let _ = invalid.page.close().await; }
            return Err(error).context("Page reset failed during disposal; Page handle invalidated");
        }
        entry.options = merged;
        controls.insert(id, session, entry.page.network_controller(), entry.page.file_checksum_controller());
        return Ok(json!({"session":session}));
    }
    let entry = slot.as_mut().context("unknown or closed page")?;
    match command {
        Command::Goto { url, approval, referrer_policy, .. } => { ensure!(approval.is_none_or(|id| (1..=9_007_199_254_740_991).contains(&id)), "invalid main-document approval ID"); Ok(json!({"url":entry.page.goto_with_policy(&url, approval, referrer_policy.is_some()).await?})) }
        Command::Cookies { domain, .. } => entry.page.cookies(domain.as_deref()),
        Command::SetCookie { cookie, .. } => Ok(json!(entry.page.set_cookies(&cookie)?)),
        Command::Dom { .. } => Ok(json!(entry.page.dom().await?)),
        Command::SetPaused { paused, .. } => Ok(json!({"paused":entry.page.set_paused(paused).await?})),
        Command::Evaluate { script, await_promise, .. } => { ensure!(await_promise != Some(false), "awaitPromise=false is unsupported; evaluate awaits the final Promise"); value::decode(entry.page.evaluate(&script).await?) }
        Command::WebIdl { source, .. } => { entry.page.configure_webidl(source).await?; Ok(Value::Null) }
        Command::AddInitScript { script, .. } => { entry.page.add_init_script(&script).await?; Ok(Value::Null) }
        _ => bail!("global command reached a Page queue"),
    }
}
