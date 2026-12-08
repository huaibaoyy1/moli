#[cfg(feature = "devtools-protocol")]
use tokio::sync::oneshot;

#[cfg(feature = "devtools-protocol")]
use crate::runtime::{RendererRuntimeInspectorMessage, RendererRuntimeInspectorResponseSender};
use crate::worker::{WorkerDevToolsHandle, WorkerHandle};

use super::{DedicatedWorkerDevToolsTarget, RendererBrowserContextRuntime};

impl RendererBrowserContextRuntime {
    pub async fn evaluate_dedicated_worker(
        &self,
        instance_id: u64,
        expression: &str,
        await_promise: bool,
    ) -> Result<serde_json::Value, String> {
        let handle = self
            .dedicated_worker_devtools_handle(instance_id)
            .ok_or_else(|| "DedicatedWorkerRuntimeUnavailable".to_owned())?;
        handle.evaluate(expression, await_promise).await
    }

    /// Allocates a browser-context-unique identity for one DedicatedWorker
    /// lifetime. The JavaScript-facing worker id is Page-local and therefore
    /// cannot safely key protocol targets after Page replacement.
    pub(crate) fn allocate_dedicated_worker_instance_id(&self) -> u64 {
        self.inner
            .next_dedicated_worker_instance_id
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            .saturating_add(1)
    }

    pub(crate) fn attach_dedicated_worker_devtools_handle(
        &self,
        instance_id: u64,
        handle: &WorkerHandle,
        #[cfg(feature = "devtools-protocol")] output_journal: Option<
            crate::runtime::RendererTurnOutputJournal,
        >,
    ) {
        self.inner.dedicated_worker_devtools_targets.lock().insert(
            instance_id,
            DedicatedWorkerDevToolsTarget {
                handle: handle.devtools_handle(),
                #[cfg(feature = "devtools-protocol")]
                output_journal,
            },
        );
    }

    pub(crate) fn unregister_dedicated_worker_devtools_handle(&self, instance_id: u64) {
        self.inner
            .dedicated_worker_devtools_targets
            .lock()
            .remove(&instance_id);
    }

    #[cfg(feature = "devtools-protocol")]
    pub fn set_dedicated_worker_pause_on_start_for_devtools(&self, pause: bool) {
        self.inner
            .dedicated_worker_pause_on_start_for_devtools
            .store(pause, std::sync::atomic::Ordering::Relaxed);
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn dedicated_worker_pause_on_start_for_devtools(&self) -> bool {
        self.inner
            .dedicated_worker_pause_on_start_for_devtools
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    fn dedicated_worker_devtools_handle(&self, instance_id: u64) -> Option<WorkerDevToolsHandle> {
        self.inner
            .dedicated_worker_devtools_targets
            .lock()
            .get(&instance_id)
            .map(|target| target.handle.clone())
    }

    #[cfg(feature = "devtools-protocol")]
    fn dedicated_worker_devtools_target(
        &self,
        instance_id: u64,
    ) -> Option<DedicatedWorkerDevToolsTarget> {
        self.inner
            .dedicated_worker_devtools_targets
            .lock()
            .get(&instance_id)
            .cloned()
    }

    #[cfg(feature = "devtools-protocol")]
    pub async fn dispatch_dedicated_worker_runtime_protocol_message(
        &self,
        instance_id: u64,
        inspector_session_id: Option<String>,
        raw_json: String,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>, String> {
        self.dispatch_dedicated_worker_runtime_protocol_message_with_optional_deferred_response(
            instance_id,
            inspector_session_id,
            raw_json,
            None,
        )
        .await
    }

    #[cfg(feature = "devtools-protocol")]
    pub async fn dispatch_dedicated_worker_runtime_protocol_message_with_deferred_response(
        &self,
        instance_id: u64,
        inspector_session_id: Option<String>,
        raw_json: String,
        deferred_response: RendererRuntimeInspectorResponseSender,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>, String> {
        self.dispatch_dedicated_worker_runtime_protocol_message_with_optional_deferred_response(
            instance_id,
            inspector_session_id,
            raw_json,
            Some(deferred_response),
        )
        .await
    }

    #[cfg(feature = "devtools-protocol")]
    pub async fn dispatch_dedicated_worker_runtime_protocol_message_with_devtools_session_response(
        &self,
        instance_id: u64,
        inspector_session_id: String,
        raw_json: String,
        response: RendererRuntimeInspectorResponseSender,
    ) -> Result<crate::runtime::CompletedWorkerRuntimeInspectorCommandDispatch, String> {
        let Some(target) = self.dedicated_worker_devtools_target(instance_id) else {
            return Err("DedicatedWorkerRuntimeUnavailable".to_owned());
        };
        let Some(output_journal) = target.output_journal else {
            return Err("DedicatedWorkerRuntimeUnavailable".to_owned());
        };
        let response = response
            .route_to_worker_devtools_session_output(inspector_session_id.clone(), output_journal);
        let error_response = response.clone();
        let settlement = response
            .take_session_response_settlement_receiver()
            .expect("a Worker DevTools response must own one settlement receiver");
        let (response_tx, response_rx) = oneshot::channel();
        let dispatched = target.handle.dispatch_runtime_protocol_message(
            Some(inspector_session_id),
            raw_json,
            Some(response),
            response_tx,
        );
        let dispatch = if dispatched {
            response_rx
                .await
                .unwrap_or_else(|_| Err("DedicatedWorkerRuntimeUnavailable".to_owned()))
        } else {
            Err("DedicatedWorkerRuntimeUnavailable".to_owned())
        };
        Ok(
            crate::runtime::CompletedWorkerRuntimeInspectorCommandDispatch::finish(
                dispatch,
                settlement,
                error_response,
            ),
        )
    }

    #[cfg(feature = "devtools-protocol")]
    async fn dispatch_dedicated_worker_runtime_protocol_message_with_optional_deferred_response(
        &self,
        instance_id: u64,
        inspector_session_id: Option<String>,
        raw_json: String,
        deferred_response: Option<RendererRuntimeInspectorResponseSender>,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>, String> {
        let Some(handle) = self.dedicated_worker_devtools_handle(instance_id) else {
            return Err("DedicatedWorkerRuntimeUnavailable".to_owned());
        };
        let (response_tx, response_rx) = oneshot::channel();
        if !handle.dispatch_runtime_protocol_message(
            inspector_session_id,
            raw_json,
            deferred_response,
            response_tx,
        ) {
            return Err("DedicatedWorkerRuntimeUnavailable".to_owned());
        }
        response_rx
            .await
            .map_err(|_| "DedicatedWorkerRuntimeUnavailable".to_owned())?
    }

    #[cfg(feature = "devtools-protocol")]
    pub fn attach_dedicated_worker_runtime_inspector_session(
        &self,
        instance_id: u64,
        inspector_session_id: Option<String>,
    ) -> bool {
        self.dedicated_worker_devtools_handle(instance_id)
            .is_some_and(|handle| handle.attach_runtime_inspector_session(inspector_session_id))
    }

    #[cfg(feature = "devtools-protocol")]
    pub fn detach_dedicated_worker_runtime_inspector_session(
        &self,
        instance_id: u64,
        inspector_session_id: Option<String>,
    ) -> bool {
        self.dedicated_worker_devtools_handle(instance_id)
            .is_some_and(|handle| handle.detach_runtime_inspector_session(inspector_session_id))
    }

    #[cfg(feature = "devtools-protocol")]
    pub fn run_dedicated_worker_if_waiting_for_debugger_for_devtools(
        &self,
        instance_id: u64,
    ) -> bool {
        self.dedicated_worker_devtools_handle(instance_id)
            .is_some_and(|handle| handle.run_if_waiting_for_debugger())
    }

    #[cfg(feature = "devtools-protocol")]
    pub fn close_dedicated_worker_for_devtools(&self, instance_id: u64) -> bool {
        self.dedicated_worker_devtools_handle(instance_id)
            .is_some_and(|handle| handle.terminate())
    }
}
