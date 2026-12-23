#[cfg(any(test, feature = "devtools-protocol"))]
mod devtools;

use anyhow::{Result, anyhow};
use super::{CompletedPageCommand, Page, PendingPageCommand, RendererCommandTurnOutput, RendererRuntimeRealmInfo};
use super::protocol_support::DocumentStartScript;
use crate::renderer::{RendererPageCommand, RendererPageReply};

impl Page {
    /// 在当前 Page 关联的 DedicatedWorker 中执行脚本。
    ///
    /// 参数 `instance_id` 是浏览器上下文内部的 Worker 生命周期标识；`expression` 是要执行的
    /// JavaScript；`await_promise` 控制是否等待 Promise 结算。返回值是 Worker Runtime 的
    /// RemoteObject 协议值；Worker 不具备 Window/Document，因此不能访问页面 DOM。
    /// 失败时返回 Worker 不可用、脚本异常或执行通道关闭错误。调用注意事项：该入口只在
    /// Page owner 内部路由到 Worker，不会把 Worker 调试字段安装到网页全局。
    pub async fn evaluate_dedicated_worker_expression_async(
        &mut self,
        instance_id: u64,
        expression: &str,
        await_promise: bool,
    ) -> Result<serde_json::Value> {
        let runtime = self
            .browser_context_runtime
            .clone()
            .ok_or_else(|| anyhow!("Page has no browser context runtime"))?;
        runtime
            .evaluate_dedicated_worker(instance_id, expression, await_promise)
            .await
            .map_err(anyhow::Error::msg)
    }

    /// 在当前 Page 关联的 SharedWorker 中执行脚本，目标通过内部实例标识选择。
    ///
    /// 参数 `instance_id` 是 SharedWorker 生命周期标识；`expression` 是 JavaScript；
    /// `await_promise` 控制 Promise 等待。返回值为 Worker Runtime 的 RemoteObject 协议值；
    /// 失败时返回 Worker 不可用、脚本异常或执行通道错误。调用注意事项：该方法不暴露
    /// DevTools/Inspector 会话，也不会改变网页可见对象。
    pub async fn evaluate_shared_worker_expression_async(
        &mut self,
        instance_id: u64,
        expression: &str,
        await_promise: bool,
    ) -> Result<serde_json::Value> {
        let runtime = self
            .browser_context_runtime
            .clone()
            .ok_or_else(|| anyhow!("Page has no browser context runtime"))?;
        runtime
            .evaluate_shared_worker_by_id(instance_id, expression, await_promise)
            .await
            .map_err(anyhow::Error::msg)
    }

    /// 在当前 Page 关联的 ServiceWorker 版本中执行脚本。
    ///
    /// 参数 `version_id` 是 ServiceWorker 版本标识；`expression` 是 JavaScript；
    /// `await_promise` 控制 Promise 等待。返回值为 Worker Runtime 的 RemoteObject 协议值；
    /// 失败时返回注册不存在、Worker 不可用、脚本异常或执行通道错误。调用注意事项：
    /// ServiceWorker 没有 Window/Document，且该调用不会创建外部调试会话。
    pub async fn evaluate_service_worker_expression_async(
        &mut self,
        version_id: u64,
        expression: &str,
        await_promise: bool,
    ) -> Result<serde_json::Value> {
        let runtime = self
            .browser_context_runtime
            .clone()
            .ok_or_else(|| anyhow!("Page has no browser context runtime"))?;
        runtime
            .evaluate_service_worker(version_id, expression, await_promise)
            .await
            .map_err(anyhow::Error::msg)
    }

    pub async fn evaluate_runtime_expression_async(
        &mut self,
        expression: &str,
    ) -> Result<serde_json::Value> {
        self.evaluate_runtime_expression_with_await_async(expression, false)
            .await
    }

    pub async fn evaluate_runtime_expression_with_await_async(
        &mut self,
        expression: &str,
        await_promise: bool,
    ) -> Result<serde_json::Value> {
        let command = RendererPageCommand::EvaluateExpressionAndFollowPendingNavigation {
            expression: expression.to_owned(),
            await_promise,
        };
        let reply = self.dispatch_page_command_async(command).await?;
        expect_page_reply!(
            reply,
            "evaluate expression page command",
            "a runtime evaluation result reply",
            RendererPageReply::RuntimeEvaluationResult(result) => Ok(result.into_protocol_payload()),
        )
    }

    pub async fn evaluate_runtime_expression_without_navigation_follow_with_await_async(
        &mut self,
        expression: &str,
        await_promise: bool,
    ) -> Result<serde_json::Value> {
        let command = RendererPageCommand::EvaluateExpression {
            expression: expression.to_owned(),
            await_promise,
        };
        let reply = self.dispatch_page_command_async(command).await?;
        expect_page_reply!(
            reply,
            "evaluate expression page command",
            "a runtime evaluation result reply",
            RendererPageReply::RuntimeEvaluationResult(result) => Ok(result.into_protocol_payload()),
        )
    }

    pub async fn evaluate_runtime_expression_by_value_async(
        &mut self,
        expression: &str,
    ) -> Result<serde_json::Value> {
        self.evaluate_runtime_expression_by_value_with_options_async(expression, None, false).await
    }

    /// 按值求值并可指定 Promise 等待上限与宿主控制模式。
    ///
    /// # 参数
    /// - `expression`：要执行的源码；`host_control` 为 true 时必须是宿主生成的 `huaibao.<组>.<方法>(...)` 调用；
    /// - `await_timeout`：等待最终 Promise 的上限，`None` 沿用 renderer 默认 30 秒；超时只拒绝本次调用，Page 仍可用；
    /// - `host_control`：true 时表达式里的 `huaibao` 绑定到安装时保存的原始方法表，页面无法劫持。
    ///
    /// # 返回 / 错误
    /// 返回与 [`Self::evaluate_runtime_expression_by_value_async`] 相同的结果封套；Page 失效或等待超时返回错误。
    pub async fn evaluate_runtime_expression_by_value_with_options_async(
        &mut self,
        expression: &str,
        await_timeout: Option<std::time::Duration>,
        host_control: bool,
    ) -> Result<serde_json::Value> {
        let command = RendererPageCommand::EvaluateExpressionByValue {
            expression: expression.to_owned(),
            await_timeout_ms: await_timeout.map(|timeout| u64::try_from(timeout.as_millis()).unwrap_or(u64::MAX)),
            host_control,
        };
        let reply = self.dispatch_page_command_async(command).await?;
        expect_page_reply!(
            reply,
            "evaluate expression by value page command",
            "a runtime evaluation result reply",
            RendererPageReply::RuntimeEvaluationResult(result) => Ok(result.into_protocol_payload()),
        )
    }

    pub async fn evaluate_runtime_expression_in_execution_context_with_await_async(
        &mut self,
        execution_context_id: i64,
        expression: &str,
        await_promise: bool,
    ) -> Result<serde_json::Value> {
        let command =
            RendererPageCommand::EvaluateExpressionInExecutionContextAndFollowPendingNavigation {
                execution_context_id,
                expression: expression.to_owned(),
                await_promise,
            };
        let reply = self.dispatch_page_command_async(command).await?;
        expect_page_reply!(
            reply,
            "evaluate-in-context page command",
            "a runtime evaluation result reply",
            RendererPageReply::RuntimeEvaluationResult(result) => Ok(result.into_protocol_payload()),
        )
    }

    pub async fn evaluate_runtime_expression_in_execution_context_without_navigation_follow_with_await_async(
        &mut self,
        execution_context_id: i64,
        expression: &str,
        await_promise: bool,
    ) -> Result<serde_json::Value> {
        let command = RendererPageCommand::EvaluateExpressionInExecutionContext {
            execution_context_id,
            expression: expression.to_owned(),
            await_promise,
        };
        let reply = self.dispatch_page_command_async(command).await?;
        expect_page_reply!(
            reply,
            "evaluate-in-context page command",
            "a runtime evaluation result reply",
            RendererPageReply::RuntimeEvaluationResult(result) => Ok(result.into_protocol_payload()),
        )
    }

    pub async fn default_execution_context_id_async(&mut self) -> Result<Option<i64>> {
        let reply = self
            .dispatch_page_command_async(RendererPageCommand::DefaultExecutionContextId)
            .await?;
        expect_page_reply!(
            reply,
            "default execution context page command",
            "an optional execution context reply",
            RendererPageReply::OptionalExecutionContextId(id) => Ok(id),
        )
    }

    pub async fn default_or_initial_execution_context_id_async(&mut self) -> Result<Option<i64>> {
        let reply = self
            .dispatch_page_command_async(RendererPageCommand::DefaultOrInitialExecutionContextId)
            .await?;
        expect_page_reply!(
            reply,
            "default or initial execution context page command",
            "an optional execution context reply",
            RendererPageReply::OptionalExecutionContextId(id) => Ok(id),
        )
    }

    pub async fn has_isolated_world_named_async(&mut self, name: &str) -> Result<bool> {
        let reply = self
            .dispatch_page_command_async(RendererPageCommand::HasIsolatedWorldNamed {
                name: name.to_owned(),
                frame_id: None,
            })
            .await?;
        expect_page_reply!(
            reply,
            "has isolated world name page command",
            "a bool reply",
            RendererPageReply::Bool(value) => Ok(value),
        )
    }

    pub async fn has_isolated_world_named_for_frame_async(
        &mut self,
        frame_id: &str,
        name: &str,
    ) -> Result<bool> {
        let reply = self
            .dispatch_page_command_async(RendererPageCommand::HasIsolatedWorldNamed {
                name: name.to_owned(),
                frame_id: Some(frame_id.to_owned()),
            })
            .await?;
        expect_page_reply!(
            reply,
            "has isolated world name page command",
            "a bool reply",
            RendererPageReply::Bool(value) => Ok(value),
        )
    }

    pub fn start_has_isolated_world_named(
        &self,
        name: &str,
        frame_id: Option<&str>,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::HasIsolatedWorldNamed {
            name: name.to_owned(),
            frame_id: frame_id.map(str::to_owned),
        })
    }

    pub fn finish_has_isolated_world_named(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<bool> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "has isolated world name page command",
            "a bool reply",
            RendererPageReply::Bool(value) => Ok(value),
        )
    }

    pub async fn has_isolated_execution_context_id_async(
        &mut self,
        execution_context_id: i64,
    ) -> Result<bool> {
        let reply = self
            .dispatch_page_command_async(RendererPageCommand::HasIsolatedExecutionContextId(
                execution_context_id,
            ))
            .await?;
        expect_page_reply!(
            reply,
            "has isolated context page command",
            "a bool reply",
            RendererPageReply::Bool(value) => Ok(value),
        )
    }

    pub async fn runtime_realm_inventory_async(&mut self) -> Result<Vec<RendererRuntimeRealmInfo>> {
        let reply = self
            .dispatch_page_command_async(RendererPageCommand::RuntimeRealmInventory)
            .await?;
        expect_page_reply!(
            reply,
            "runtime realm inventory page command",
            "runtime realm inventory",
            RendererPageReply::RuntimeRealmInventory(realms) => Ok(realms),
        )
    }

    pub async fn live_child_default_runtime_realm_inventory_async(
        &mut self,
    ) -> Result<Vec<RendererRuntimeRealmInfo>> {
        let reply = self
            .dispatch_page_command_async(RendererPageCommand::LiveChildDefaultRuntimeRealmInventory)
            .await?;
        expect_page_reply!(
            reply,
            "child default runtime realm inventory page command",
            "runtime realm inventory",
            RendererPageReply::RuntimeRealmInventory(realms) => Ok(realms),
        )
    }

    pub async fn child_frame_id_for_default_execution_context_id_async(
        &mut self,
        execution_context_id: i64,
    ) -> Result<Option<String>> {
        let reply = self
            .dispatch_page_command_async(
                RendererPageCommand::ChildFrameIdForDefaultExecutionContextId(execution_context_id),
            )
            .await?;
        expect_page_reply!(
            reply,
            "child default context frame id page command",
            "an optional string reply",
            RendererPageReply::OptionalString(frame_id) => Ok(frame_id),
        )
    }

    pub async fn child_default_execution_context_id_for_frame_id_async(
        &mut self,
        frame_id: &str,
    ) -> Result<Option<i64>> {
        let reply = self
            .dispatch_page_command_async(
                RendererPageCommand::ChildDefaultExecutionContextIdForFrameId(frame_id.to_owned()),
            )
            .await?;
        expect_page_reply!(
            reply,
            "child default execution context id page command",
            "an optional execution context id reply",
            RendererPageReply::OptionalExecutionContextId(execution_context_id) => {
                Ok(execution_context_id)
            },
        )
    }

    pub fn start_child_frame_id_for_default_execution_context_id(
        &self,
        execution_context_id: i64,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(
            RendererPageCommand::ChildFrameIdForDefaultExecutionContextId(execution_context_id),
        )
    }

    pub fn finish_child_frame_id_for_default_execution_context_id(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<String>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "child default context frame id page command",
            "an optional string reply",
            RendererPageReply::OptionalString(frame_id) => Ok(frame_id),
        )
    }

    pub async fn create_isolated_world_async(
        &mut self,
        name: &str,
        grant_universal_access: bool,
    ) -> Result<i64> {
        let command = RendererPageCommand::CreateIsolatedWorld {
            name: name.to_owned(),
            grant_universal_access,
            frame_id: None,
        };
        let reply = self.dispatch_page_command_async(command).await?;
        expect_page_reply!(
            reply,
            "create isolated world page command",
            "an execution context reply",
            RendererPageReply::ExecutionContextId(id) => Ok(id),
        )
    }

    pub async fn create_isolated_world_for_frame_async(
        &mut self,
        frame_id: &str,
        name: &str,
        grant_universal_access: bool,
    ) -> Result<i64> {
        let command = RendererPageCommand::CreateIsolatedWorld {
            name: name.to_owned(),
            grant_universal_access,
            frame_id: Some(frame_id.to_owned()),
        };
        let reply = self.dispatch_page_command_async(command).await?;
        expect_page_reply!(
            reply,
            "create isolated world page command",
            "an execution context reply",
            RendererPageReply::ExecutionContextId(id) => Ok(id),
        )
    }

    pub fn start_create_isolated_world(
        &self,
        name: &str,
        grant_universal_access: bool,
        frame_id: Option<&str>,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::CreateIsolatedWorld {
            name: name.to_owned(),
            grant_universal_access,
            frame_id: frame_id.map(str::to_owned),
        })
    }

    pub fn finish_create_isolated_world(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<i64> {
        let (execution_context_id, _) =
            self.finish_create_isolated_world_command_turn(completion)?;
        Ok(execution_context_id)
    }

    pub fn finish_create_isolated_world_command_turn(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<(i64, RendererCommandTurnOutput)> {
        let output = self.finish_page_command_turn(completion);
        let RendererPageReply::ExecutionContextId(execution_context_id) =
            output.completion().reply()
        else {
            return Err(anyhow!(
                "create isolated world page command returned an unexpected renderer reply"
            ));
        };
        Ok((*execution_context_id, output))
    }

    #[doc(hidden)]

    /// Admits `Performance.getMetrics` through the same target IO task FIFO used
    /// by interruptible V8 Inspector commands. The snapshot remains the latest
    /// owner-published value because collecting a fresh JS-derived snapshot is
    /// not re-entrant while the isolate is executing JavaScript.

    /// Publishes the terminal `Performance.getMetrics` response through the
    /// concrete renderer DevTools session that owns this Page attachment.

    pub async fn run_page_surface_override_script_async(&mut self, source: &str) -> Result<()> {
        self.dispatch_unit_page_command_async(
            RendererPageCommand::RunPageSurfaceOverrideScript {
                source: source.to_owned(),
            },
            "run page surface override script",
        )
        .await
    }

    pub fn finish_document_start_script_result(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<(i64, bool)>> {
        let (result, _) = self.finish_document_start_script_result_command_turn(completion)?;
        Ok(result)
    }

    pub fn finish_document_start_script_result_command_turn(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<(Option<(i64, bool)>, RendererCommandTurnOutput)> {
        let output = self.finish_page_command_turn(completion);
        let RendererPageReply::DocumentStartScriptResult(result) = output.completion().reply()
        else {
            return Err(anyhow!(
                "run document-start script page command returned an unexpected renderer reply"
            ));
        };
        Ok((*result, output))
    }

    pub async fn add_document_start_script_runtime_activity_async(
        &mut self,
        _inspector_session_id: Option<&str>,
        script: &DocumentStartScript,
        run_immediately: bool,
    ) -> Result<Option<(i64, bool)>> {
        let pending =
            self.start_page_command(RendererPageCommand::AddDocumentStartScriptRuntimeActivity {
                #[cfg(any(test, feature = "devtools-protocol"))]
                inspector_session_id: _inspector_session_id.map(str::to_owned),
                script: script.clone(),
                run_immediately,
            })?;
        self.finish_document_start_script_result(pending.wait().await?)
    }

    pub fn start_add_document_start_script_runtime_activity(
        &self,
        _inspector_session_id: Option<&str>,
        script: &DocumentStartScript,
        run_immediately: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::AddDocumentStartScriptRuntimeActivity {
            #[cfg(any(test, feature = "devtools-protocol"))]
            inspector_session_id: _inspector_session_id.map(str::to_owned),
            script: script.clone(),
            run_immediately,
        })
    }

    pub async fn remove_document_start_script_by_registry_key_async(
        &mut self,
        registry_key: &str,
    ) -> Result<()> {
        self.dispatch_unit_page_command_async(
            RendererPageCommand::RemoveDocumentStartScriptByRegistryKey(registry_key.to_owned()),
            "remove document-start script by registry key",
        )
        .await
    }

    pub fn start_remove_document_start_script_by_registry_key(
        &self,
        registry_key: &str,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::RemoveDocumentStartScriptByRegistryKey(
            registry_key.to_owned(),
        ))
    }

    pub fn finish_unit_runtime_page_command(
        &mut self,
        completion: CompletedPageCommand,
        operation: &str,
    ) -> Result<()> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            operation,
            "a unit reply",
            RendererPageReply::Unit => Ok(()),
        )
    }
}
