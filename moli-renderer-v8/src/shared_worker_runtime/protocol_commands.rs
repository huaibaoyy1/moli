#[cfg(feature = "devtools-protocol")]
use tokio::sync::oneshot;

use super::host::RendererSharedWorkerHost;
#[cfg(feature = "devtools-protocol")]
use crate::runtime::{RendererRuntimeInspectorMessage, RendererRuntimeInspectorResponseSender};

impl RendererSharedWorkerHost {
    /// 在运行实例执行内部源码；参数为源码与Promise选项，返回值或异常载荷，实例不可用返回错误，不持锁等待。
    pub(super) async fn evaluate(
        &self,
        expression: &str,
        await_promise: bool,
    ) -> Result<serde_json::Value, String> {
        let handle = self
            .running_devtools_handle()
            .ok_or_else(|| "SharedWorkerRuntimeUnavailable".to_owned())?;
        handle.evaluate(expression, await_promise).await
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) async fn dispatch_runtime_protocol_message(
        &self,
        inspector_session_id: Option<String>,
        raw_json: String,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>, String> {
        self.dispatch_runtime_protocol_message_with_optional_deferred_response(
            inspector_session_id,
            raw_json,
            None,
        )
        .await
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) async fn dispatch_runtime_protocol_message_with_deferred_response(
        &self,
        inspector_session_id: Option<String>,
        raw_json: String,
        deferred_response: RendererRuntimeInspectorResponseSender,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>, String> {
        self.dispatch_runtime_protocol_message_with_optional_deferred_response(
            inspector_session_id,
            raw_json,
            Some(deferred_response),
        )
        .await
    }

    #[cfg(feature = "devtools-protocol")]
    async fn dispatch_runtime_protocol_message_with_optional_deferred_response(
        &self,
        inspector_session_id: Option<String>,
        raw_json: String,
        deferred_response: Option<RendererRuntimeInspectorResponseSender>,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>, String> {
        let Some(handle) = self.running_devtools_handle() else {
            return Err("SharedWorkerRuntimeUnavailable".to_owned());
        };
        let (response_tx, response_rx) = oneshot::channel();
        if !handle.dispatch_runtime_protocol_message(
            inspector_session_id,
            raw_json,
            deferred_response,
            response_tx,
        ) {
            return Err("SharedWorkerRuntimeUnavailable".to_owned());
        }
        response_rx
            .await
            .map_err(|_| "SharedWorkerRuntimeUnavailable".to_owned())?
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn detach_runtime_inspector_session(
        &self,
        inspector_session_id: Option<String>,
    ) -> bool {
        self.running_devtools_handle()
            .is_some_and(|handle| handle.detach_runtime_inspector_session(inspector_session_id))
    }
}
