use std::path::PathBuf;

use moli_core::runtime::{NavigationEngine, PageResourceOptions};
use serde::Deserialize;
use serde_json::Value;

use super::{CompletedNetworkCommandDispatch, CompletedNetworkCommandWork, NetworkCommandTaskStep, PendingNetworkCommandDispatch, PendingNetworkCommandKind, PendingNetworkCommandWork};
use crate::conn::{CdpConnection, Cmd, CommandOwnerScope};
use crate::domains::command_output::CommandOutputPlan;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Params {
    resources: Value,
    base_dir: PathBuf,
}

pub(super) struct PendingResourceOptions {
    engine: NavigationEngine,
    resources: Value,
    base_dir: PathBuf,
}

impl PendingResourceOptions {
    /// 在唯一 pending 等待中转交 Core 配置，协议不解析资源规则或读取文件。
    /// 无参数；返回需保存的 URL 配置或错误；文件/目录准备在 actor 外等待，Core安装成功后才返回。
    pub(super) async fn wait(self) -> Result<Vec<String>, String> {
        let Self { mut engine, resources, base_dir } = self;
        let options = tokio::task::spawn_blocking(move || PageResourceOptions::from_json(&resources, base_dir)).await.map_err(|error| error.to_string())?.map_err(|error| format!("{error:#}"))?;
        engine.set_page_resource_options(&options).await.map_err(|error| format!("{error:#}"))?;
        Ok(options.blocked_url_patterns)
    }
}

/// 冻结载体与 Page 句柄；参数 conn/cmd 为协议命令，返回单一pending步骤；无匹配和规则判断，载体/路由错误立即返回。
pub(super) fn start(conn: &mut CdpConnection, cmd: &Cmd<'_>) -> NetworkCommandTaskStep {
    let params: Params = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => return NetworkCommandTaskStep::Complete(CommandOutputPlan::error(-32602, "InvalidParams")),
    };
    let owner = CommandOwnerScope::capture(conn, cmd.session_id);
    let engine = match conn.resource_options_engine_for_owner(&owner) {
        Ok(engine) => engine,
        Err(error) => return NetworkCommandTaskStep::Complete(CommandOutputPlan::error(-32000, error)),
    };
    NetworkCommandTaskStep::Pending(PendingNetworkCommandDispatch {
        command_id: cmd.id,
        owner_scope: owner,
        kind: PendingNetworkCommandKind::SetPageResourceOptions,
        pending: PendingNetworkCommandWork::ResourceOptions(Box::new(PendingResourceOptions { engine, resources: params.resources, base_dir: params.base_dir })),
    })
}

/// 仅同步已由Core解析安装的URL状态，复用现有Network字段避免下次导航覆盖。
/// 参数为连接与完成结果；返回旧URL设置的同一pending步骤；失效路由/准备失败原样报错，不在协议层执行规则。
pub(super) fn complete(conn: &mut CdpConnection, completed: CompletedNetworkCommandDispatch) -> NetworkCommandTaskStep {
    let CompletedNetworkCommandWork::ResourceOptions(result) = completed.completed else {
        return NetworkCommandTaskStep::Complete(CommandOutputPlan::error(-32000, "InvalidResourceOptionsCompletion"));
    };
    let urls = match result {
        Ok(urls) => urls,
        Err(error) => return NetworkCommandTaskStep::Complete(CommandOutputPlan::error(-32602, error)),
    };
    let owner = completed.owner_scope;
    if conn.resource_options_engine_for_owner(&owner).is_err() {
        return NetworkCommandTaskStep::Complete(CommandOutputPlan::error(-32000, "PageSessionRequired"));
    }
    match conn.start_set_blocked_url_patterns_for_session_owner(owner.session_id(), urls) {
        Ok(Some(pending)) => NetworkCommandTaskStep::Pending(PendingNetworkCommandDispatch { command_id: completed.command_id, owner_scope: owner, kind: PendingNetworkCommandKind::SetBlockedUrls, pending: PendingNetworkCommandWork::page(pending) }),
        Ok(None) => NetworkCommandTaskStep::Complete(CommandOutputPlan::success()),
        Err(error) => NetworkCommandTaskStep::Complete(CommandOutputPlan::error(-32000, error)),
    }
}
