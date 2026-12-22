//! Page本地FIFO：Core/Rc只在原engine owner的LocalSet运行，跨Page等待不占用全局分发器。
use anyhow::{Context, Result, bail, ensure};
use moli_core::runtime::EmbeddedPage;
use serde_json::{Map, Value, json};
use std::time::Duration;
use tokio::{sync::{mpsc, watch}, task::JoinSet, time::{Instant, timeout_at}};
use super::{ClientState, Command, Completion, create_page, value};
use crate::control::Controls;

/// 已接受的 Page 命令：`deadline` 为硬截止（超过即关闭本 Page），`timeout` 为传给 Promise/加载等待的软超时。
pub(super) struct PageRequest { pub command: Command, pub done: Completion, pub deadline: Instant, pub timeout: Duration }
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
    let controls = client.controls.clone();
    tasks.spawn_local(async move { (id, run(id, options, done, deadline, receiver, stopped, controls).await) });
    PageLane { sender, stop }
}

/// 独占Page的创建、FIFO执行和释放；关闭优先打断等待，所有已接受请求恰好完成一次，释放失败返回engine。
/// 每个命令的硬截止从提交时刻起算；超过时只关闭本 Page 并拒绝其排队命令，engine 与其他 Page 继续可用。
/// reset/close自身不被旧会话关闭信号提前取消。
async fn run(id: u64, options: Map<String, Value>, done: Completion, deadline: Instant, mut receiver: mpsc::Receiver<PageRequest>, mut stopped: watch::Receiver<bool>, controls: Controls) -> Result<()> {
    let initialized = tokio::select! { biased; _ = stopped.changed() => { done.finish(Err(anyhow::anyhow!("engine stopped before completing the request"))); return Ok(()); } result = timeout_at(deadline, create_page(&options)) => result };
    let page = match initialized {
        Ok(Ok(page)) => page,
        Ok(Err(error)) => { done.finish(Err(error)); return Ok(()); }
        Err(_) => { done.finish(Err(anyhow::anyhow!("Page creation timed out"))); return Ok(()); }
    };
    controls.insert(id, 0, page.network_controller(), page.file_checksum_controller());
    let mut entry = Some(PageSession { page, options }); done.finish(Ok(json!({"page":id})));
    loop {
        let request = tokio::select! { biased; _ = stopped.changed() => break, request = receiver.recv() => match request { Some(request) => request, None => break } };
        let PageRequest { command, done, deadline, timeout } = request;
        let closing = matches!(command, Command::ClosePage { .. });
        let cancel_page = if matches!(command, Command::ClosePage { .. } | Command::ResetPage { .. }) { None } else { Some(id) };
        let page_closed = controls.wait_page_closed(cancel_page); tokio::pin!(page_closed);
        let mut stopping = false;
        let result = {
            let operation = timeout_at(deadline, execute(command, id, &mut entry, &controls, timeout)); tokio::pin!(operation);
            tokio::select! {
                biased;
                _ = stopped.changed() => { stopping = true; Err(anyhow::anyhow!("Page operation cancelled because Page was closed")) }
                _ = &mut page_closed => Err(anyhow::anyhow!("Page operation cancelled because Page was closed")),
                result = &mut operation => match result {
                    Ok(result) => result,
                    // renderer 线程卡死（如同步死循环）时软超时无法生效；关闭本 Page 会终止其 isolate，其他 Page 不受影响。
                    Err(_) => { stopping = true; Err(anyhow::anyhow!("Page operation exceeded {} ms; Page closed", timeout.as_millis())) }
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
/// `timeout` 为本次命令的软超时，传给 evaluate/宿主控制的 Promise 等待与 goto 的加载等待。
async fn execute(command: Command, id: u64, slot: &mut Option<PageSession>, controls: &Controls, timeout: Duration) -> Result<Value> {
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
        Command::Goto { url, approval, .. } => { ensure!(approval.is_none_or(|id| (1..=9_007_199_254_740_991).contains(&id)), "invalid main-document approval ID"); Ok(json!({"url":entry.page.goto_with_approval_timeout(&url, approval, timeout).await?})) }
        Command::Cookies { domain, .. } => entry.page.cookies(domain.as_deref()),
        Command::SetCookie { cookie, .. } => Ok(json!(entry.page.set_cookies(&cookie)?)),
        Command::Dom { .. } => Ok(json!(entry.page.dom().await?)),
        Command::SetPaused { paused, .. } => Ok(json!({"paused":entry.page.set_paused(paused).await?})),
        Command::Evaluate { script, await_promise, .. } => { ensure!(await_promise != Some(false), "awaitPromise=false is unsupported; evaluate awaits the final Promise"); value::decode(entry.page.evaluate_with_timeout(&script, timeout).await?) }
        Command::HuaibaoControl { group, method, args, .. } => {
            // 组名、方法名会拼进宿主表达式：只允许纯 ASCII 字母，参数以 JSON 字面量传入（JSON 是 JS 表达式子集）。
            let identifier = |name: &str| !name.is_empty() && name.len() <= 32 && name.bytes().all(|byte| byte.is_ascii_alphabetic());
            ensure!(identifier(&group) && identifier(&method), "invalid huaibao control name");
            let args = args.iter().map(serde_json::to_string).collect::<Result<Vec<_>, _>>()?.join(",");
            value::decode(entry.page.huaibao_control(&format!("huaibao.{group}.{method}({args})"), timeout).await?)
        }
        Command::WebIdl { source, .. } => { entry.page.configure_webidl(source).await?; Ok(Value::Null) }
        Command::AddInitScript { script, target, .. } => { entry.page.add_init_script(&script, target).await?; Ok(Value::Null) }
        _ => bail!("global command reached a Page queue"),
    }
}
