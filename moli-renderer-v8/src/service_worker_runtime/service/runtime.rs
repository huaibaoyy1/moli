#[derive(Clone)]
pub(crate) struct ServiceWorkerRuntimeService {
    inner: Arc<ServiceWorkerRuntimeInner>,
}

fn service_worker_version_snapshot(
    version: Option<&ServiceWorkerVersion>,
) -> Option<ServiceWorkerVersionSnapshot> {
    let version = version?;
    Some(ServiceWorkerVersionSnapshot::new(
        version.id,
        version.script_url.clone(),
        version.lifecycle_state.as_str(),
    ))
}

fn service_worker_registration_snapshot(
    state: &ServiceWorkerRuntimeState,
    registration: &ServiceWorkerRegistration,
) -> ServiceWorkerRegistrationSnapshot {
    ServiceWorkerRegistrationSnapshot::new(
        registration.id,
        registration.scope_url.clone(),
        registration.update_via_cache,
        registration.navigation_preload_state.clone(),
        service_worker_version_snapshot(
            registration
                .installing_version_id
                .and_then(|version_id| state.versions.get(&version_id)),
        ),
        service_worker_version_snapshot(
            registration
                .waiting_version_id
                .and_then(|version_id| state.versions.get(&version_id)),
        ),
        service_worker_version_snapshot(
            registration
                .active_version_id
                .and_then(|version_id| state.versions.get(&version_id)),
        ),
    )
}

#[cfg(test)]
pub(crate) struct ServiceWorkerRuntimeServiceOwner {
    service: ServiceWorkerRuntimeService,
    browser_context_owner: crate::runtime::RendererBrowserContextRuntimeOwner,
}

#[cfg(test)]
impl ServiceWorkerRuntimeServiceOwner {
    pub(crate) fn request_client(&self) -> ResourceRequestClient {
        ResourceRequestClient::from_browser_resource_runtime(
            self.browser_context_owner
                .owner_access()
                .current_browser_resource_runtime()
                .expect("service test browser resource owner should remain live"),
        )
    }

    pub(crate) fn browser_context_runtime(&self) -> RendererBrowserContextRuntime {
        self.browser_context_owner.handle()
    }

    pub(crate) fn replace_browser_resource_runtime(
        &self,
        registration: crate::network::BrowserResourceRuntimeOwnerRegistration,
    ) -> crate::network::BrowserResourceRuntime {
        self.browser_context_owner
            .replace_browser_resource_runtime(registration)
            .expect("service test replacement should target its fixture owner root")
    }
}

#[cfg(test)]
impl std::ops::Deref for ServiceWorkerRuntimeServiceOwner {
    type Target = ServiceWorkerRuntimeService;

    fn deref(&self) -> &Self::Target {
        &self.service
    }
}

#[cfg(test)]
pub(crate) fn new_service_worker_runtime_service() -> ServiceWorkerRuntimeServiceOwner {
    new_service_worker_runtime_service_with_resource_store(
        new_shared_service_worker_resource_store(),
        RendererWorkerContextRuntime::new(
            crate::message_port_runtime::new_message_port_registry(),
            crate::broadcast_channel_runtime::new_broadcast_channel_registry(),
        ),
    )
}

#[cfg(test)]
pub(crate) fn new_service_worker_runtime_service_with_resource_store(
    resource_store: SharedServiceWorkerResourceStore,
    restored_worker_context_runtime: RendererWorkerContextRuntime,
) -> ServiceWorkerRuntimeServiceOwner {
    let browser_context_owner =
        RendererBrowserContextRuntime::new_with_worker_context_and_service_worker_store_for_test(
            restored_worker_context_runtime,
            resource_store,
        );
    let service = browser_context_owner.service_worker_runtime();
    let (target_output_tx, target_output_rx) = crate::runtime::renderer_output_transport_channel();
    browser_context_owner.set_renderer_output_transport_sender(target_output_tx);
    *service.inner.target_output_test_rx.lock() = Some(target_output_rx);
    ServiceWorkerRuntimeServiceOwner {
        service,
        browser_context_owner,
    }
}

pub(crate) fn new_service_worker_runtime_service_with_resource_store_and_browser_resource_runtime_binding(
    resource_store: SharedServiceWorkerResourceStore,
    restored_worker_context_runtime: RendererWorkerContextRuntime,
    browser_resource_runtime: crate::network::BrowserResourceRuntimeBinding,
    client_id_allocator: super::ids::ServiceWorkerClientIdAllocator,
    browser_context_runtime_id: crate::runtime::RendererBrowserContextRuntimeId,
    output_transport: crate::runtime::RendererOutputTransportSenderSlot,
) -> ServiceWorkerRuntimeService {
    let service = ServiceWorkerRuntimeService {
        inner: Arc::new(ServiceWorkerRuntimeInner::new(
            SERVICE_WORKER_DEFAULT_IDLE_DELAY_MS,
            resource_store,
            restored_worker_context_runtime,
            browser_resource_runtime,
            client_id_allocator,
            browser_context_runtime_id,
            output_transport,
        )),
    };
    service.restore_all_stored_registrations();
    service
}

impl std::fmt::Debug for ServiceWorkerRuntimeService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut view = f.debug_struct("ServiceWorkerRuntimeService");
        #[cfg(any(test, feature = "devtools-protocol"))]
        view.field("diagnostics", &self.diagnostics_snapshot());
        view.finish()
    }
}

fn request_body_text(body: &Option<Vec<u8>>) -> Option<String> {
    body.as_ref()
        .map(|body| String::from_utf8_lossy(body).into_owned())
}

impl ServiceWorkerRuntimeService {
    pub(super) fn downgrade(&self) -> WeakServiceWorkerRuntimeService {
        WeakServiceWorkerRuntimeService {
            inner: Arc::downgrade(&self.inner),
        }
    }

    pub(super) fn service_lane(&self) -> &ServiceWorkerServiceLane {
        &self.inner.service_lane
    }

    pub(crate) fn add_owner_wake_sender(&self, sender: ServiceWorkerRuntimeOwnerWakeSender) {
        self.inner.owner_wake.lock().register(sender.clone());
        if self.pending_service_lane_event_count() > 0 {
            let _ = sender.send(ServiceWorkerRuntimeOwnerWake::ServiceLane);
        }
    }

    pub(super) fn signal_service_lane_wake(&self) -> bool {
        self.inner
            .owner_wake
            .lock()
            .broadcast(ServiceWorkerRuntimeOwnerWake::ServiceLane)
    }

    pub(crate) fn bind_target_output_transport(
        &self,
        transport: crate::runtime::RendererOutputTransportSender,
    ) {
        self.inner
            .state
            .lock()
            .bind_target_output_transport(transport);
    }

    #[cfg(test)]
    fn take_target_output_events_for_test(
        &self,
    ) -> Vec<crate::runtime::RendererServiceWorkerTargetEvent> {
        let mut receiver = self.inner.target_output_test_rx.lock();
        super::target_output_streams::drain_service_worker_target_events_for_test(
            receiver
                .as_mut()
                .expect("ServiceWorker test service must install a concrete output receiver"),
        )
    }

    pub(super) fn running_host_for_version(
        &self,
        version_id: ServiceWorkerVersionId,
    ) -> Option<SharedRendererServiceWorkerHost> {
        let state = self.inner.state.lock();
        let version = state.versions.get(&version_id)?;
        let ServiceWorkerVersionRunningState::Running { host } = &version.running_state else {
            return None;
        };
        if !host.has_running_worker() {
            return None;
        }
        Some(host.clone())
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn target_output_journal(
        &self,
        version_id: ServiceWorkerVersionId,
    ) -> Option<crate::runtime::RendererTurnOutputJournal> {
        self.inner.state.lock().target_output_journal(version_id)
    }

    pub(super) fn enqueue_target_console_message(
        &self,
        version_id: ServiceWorkerVersionId,
        run: RendererServiceWorkerRunIdentity,
        message: WorkerConsoleMessage,
    ) {
        let mut state = self.inner.state.lock();
        if state.observes_live_target_run(version_id, &run) {
            state.record_target_console_message(
                version_id,
                run,
                RendererServiceWorkerConsoleMessage {
                    message: message.message,
                    args: message.args,
                    stack: message.stack,
                },
            );
        }
    }

    pub(super) fn enqueue_target_exception_message(
        &self,
        version_id: ServiceWorkerVersionId,
        run: RendererServiceWorkerRunIdentity,
        message: String,
        filename: String,
        lineno: u32,
        colno: u32,
        event_kind: WorkerParentErrorEventKind,
        phase: WorkerErrorPhase,
        source: WorkerErrorSource,
    ) {
        let mut state = self.inner.state.lock();
        if state.observes_live_target_run(version_id, &run) {
            state.record_target_exception_message(
                version_id,
                run,
                RendererServiceWorkerExceptionMessage {
                    message,
                    filename,
                    lineno,
                    colno,
                    event_kind: worker_error_event_kind_label(event_kind).to_owned(),
                    phase: worker_error_phase_label(phase).to_owned(),
                    source: worker_error_source_label(source).to_owned(),
                },
            );
        }
    }

    pub(super) fn enqueue_target_fetch_diagnostic(
        &self,
        version_id: ServiceWorkerVersionId,
        run: RendererServiceWorkerRunIdentity,
        diagnostic: RendererServiceWorkerFetchDiagnostic,
    ) {
        let mut state = self.inner.state.lock();
        if !state.observes_live_target_run(version_id, &run) {
            return;
        }
        state.record_target_fetch_diagnostic(version_id, run, diagnostic);
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn enqueue_target_runtime_inspector_messages(
        &self,
        version_id: ServiceWorkerVersionId,
        run: RendererServiceWorkerRunIdentity,
        batches: Vec<WorkerRuntimeInspectorMessageBatch>,
    ) {
        let mut state = self.inner.state.lock();
        if !state.observes_live_target_run(version_id, &run) {
            return;
        }
        for batch in batches {
            let (responses, notifications): (Vec<_>, Vec<_>) = batch
                .messages
                .into_iter()
                .partition(|message| match message {
                    RendererRuntimeInspectorMessage::Protocol(message) => {
                        message.get("id").is_some()
                    }
                    RendererRuntimeInspectorMessage::RuntimeContext(_) => false,
                });
            for message in responses {
                tracing::trace!(
                    version_id = version_id.as_u64(),
                    inspector_session_id = ?batch.inspector_session_id,
                    message = ?message,
                    "dropping stale service worker runtime inspector response without a deferred callback"
                );
            }
            state.record_target_runtime_inspector_messages(
                version_id,
                run.clone(),
                batch.inspector_session_id,
                notifications,
            );
        }
    }
}

fn worker_error_event_kind_label(kind: WorkerParentErrorEventKind) -> &'static str {
    match kind {
        WorkerParentErrorEventKind::Event => "event",
        WorkerParentErrorEventKind::ErrorEvent => "error_event",
    }
}

fn worker_error_phase_label(phase: WorkerErrorPhase) -> &'static str {
    match phase {
        WorkerErrorPhase::Bootstrap => "bootstrap",
        WorkerErrorPhase::Runtime => "runtime",
    }
}

fn worker_error_source_label(source: WorkerErrorSource) -> &'static str {
    match source {
        WorkerErrorSource::Runtime => "runtime",
        WorkerErrorSource::InitialScriptEvaluation => "initial_script_evaluation",
    }
}

fn registration_ready_to_activate_locked(
    state: &ServiceWorkerRuntimeState,
    registration: &ServiceWorkerRegistration,
) -> bool {
    if registration.active_version_id.is_none() {
        return true;
    }
    if !registration.controlled_client_ids.is_empty() {
        return false;
    }
    let Some(active_version) = registration
        .active_version_id
        .and_then(|active_version_id| state.versions.get(&active_version_id))
    else {
        return false;
    };
    active_version.in_flight_event_count == 0
        && active_version.pending_start_events.is_empty()
        && active_version.pending_activation_fetch_events.is_empty()
}

/// 推送订阅地址，形状与 Chrome 使用的 FCM 地址一致；同一进程内同一注册始终得到同一地址。
///
/// shortcut: 没有接入真实推送服务，往该地址发消息收不到；需要真实推送时改为向 FCM 注册。
fn push_subscription_endpoint(registration_id: ServiceWorkerRegistrationId) -> String {
    use std::hash::{BuildHasher, RandomState};
    static SEED: std::sync::OnceLock<RandomState> = std::sync::OnceLock::new();
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let seed = SEED.get_or_init(RandomState::new);
    let token = |salt: u64, length: u64| {
        (0..length)
            .map(|index| seed.hash_one((registration_id.as_u64(), salt, index)))
            .map(|hash| char::from(ALPHABET[(hash & 63) as usize]))
            .collect::<String>()
    };
    format!("https://fcm.googleapis.com/fcm/send/{}:APA91b{}", token(0, 11), token(1, 134))
}

fn service_worker_push_subscription_snapshot(
    registration_id: ServiceWorkerRegistrationId,
    user_visible_only: bool,
) -> ServiceWorkerPushSubscriptionSnapshot {
    ServiceWorkerPushSubscriptionSnapshot {
        endpoint: push_subscription_endpoint(registration_id),
        user_visible_only,
    }
}

fn service_worker_notifications_for_registration_locked(
    state: &ServiceWorkerRuntimeState,
    registration_id: ServiceWorkerRegistrationId,
    tag: Option<&str>,
) -> Vec<ServiceWorkerNotificationSnapshot> {
    state
        .notification_records
        .iter()
        .filter(|record| record.registration_id == registration_id)
        .filter(|record| tag.is_none_or(|tag| record.tag == tag))
        .map(|record| ServiceWorkerNotificationSnapshot {
            id: record.id,
            registration_id: record.registration_id,
            title: record.title.clone(),
            tag: record.tag.clone(),
            metadata: record.metadata.clone(),
            actions: record.actions.clone(),
            data: record.data.clone(),
        })
        .collect()
}

fn current_epoch_millis() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_millis().min(u128::from(u64::MAX)) as u64)
        .unwrap_or(0)
}

fn lifecycle_notifications_for_registration_locked(
    state: &ServiceWorkerRuntimeState,
    registration_id: ServiceWorkerRegistrationId,
    events: Vec<ServiceWorkerLifecycleClientEvent>,
) -> Vec<ServiceWorkerLifecycleNotificationDelivery> {
    if events.is_empty() {
        return Vec::new();
    }
    let Some(registration) = state.registrations.get(&registration_id) else {
        return Vec::new();
    };
    let snapshot = service_worker_registration_snapshot(state, registration);
    state
        .lifecycle_watchers
        .iter()
        .filter(|watcher| {
            watcher.scope_url == registration.scope_url
                && watcher.storage_key == registration.storage_key
        })
        .cloned()
        .map(|watcher| ServiceWorkerLifecycleNotificationDelivery {
            watcher,
            registration: snapshot.clone(),
            events: events.clone(),
        })
        .collect()
}
