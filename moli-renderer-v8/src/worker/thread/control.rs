#[cfg(feature = "devtools-protocol")]
fn dispatch_worker_inspector_task(
    worker_isolate: &mut WorkerIsolateState,
    context: &v8::Global<v8::Context>,
    task: WorkerInspectorTask,
    state: &Rc<RefCell<WorkerGlobalState>>,
    module_graph_fetch_tx: &mpsc::UnboundedSender<WorkerModuleGraphFetchCompletion>,
) {
    let (isolate, inspector) = worker_isolate.worker_isolate_and_runtime_inspector();
    inspector.execute_task(isolate, task);
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    drain_worker_dynamic_module_imports(scope, state, module_graph_fetch_tx);
}

#[cfg(feature = "devtools-protocol")]
async fn run_worker_pre_bootstrap_debugger_pause(
    worker_isolate: &mut WorkerIsolateState,
    context: &v8::Global<v8::Context>,
    state: &Rc<RefCell<WorkerGlobalState>>,
    module_graph_fetch_tx: &mpsc::UnboundedSender<WorkerModuleGraphFetchCompletion>,
    script_url: &str,
    rx: &mut mpsc::UnboundedReceiver<WorkerMessage>,
    pending_bootstrap_messages: &mut VecDeque<WorkerMessage>,
    inspector_task_runner: &WorkerInspectorTaskRunner,
) -> bool {
    loop {
        if inspector_task_runner.take_resume_requested() {
            return true;
        }
        match rx.recv().await {
            Some(WorkerMessage::RunEnvironmentNotification) => {
                if let Some(invalidation) = inspector_task_runner.claim_environment_for_owner() {
                    // Cache invalidation is control work, not a JS turn or a
                    // reason to run microtasks while bootstrap is paused.
                    invalidation.notify_isolate(worker_isolate.worker_isolate_mut());
                }
            }
            Some(WorkerMessage::RunInspectorTask(mode)) => {
                if let Some(task) = inspector_task_runner.claim_task(mode) {
                    dispatch_worker_inspector_task(
                        worker_isolate,
                        context,
                        task,
                        state,
                        module_graph_fetch_tx,
                    );
                }
                if mode == WorkerInspectorTaskMode::Interrupt {
                    inspector_task_runner.request_interrupt_if_needed();
                }
                if inspector_task_runner.take_resume_requested() {
                    return true;
                }
            }
            Some(WorkerMessage::SetExtraHttpHeaders(headers)) => {
                let (loader, headers_for_loader) = {
                    let mut state = state.borrow_mut();
                    state.extra_http_headers = headers;
                    (state.loader.clone(), state.extra_http_headers.clone())
                };
                loader
                    .request_client()
                    .set_extra_http_headers(&headers_for_loader);
            }
            Some(WorkerMessage::SetNetworkOffline(offline)) => {
                let loader = {
                    let mut state = state.borrow_mut();
                    state.network_offline = offline;
                    state.loader.clone()
                };
                loader.request_client().set_network_offline(offline);
            }
            Some(WorkerMessage::SetCacheDisabled(disabled)) => {
                state
                    .borrow()
                    .loader
                    .request_client()
                    .set_cache_disabled(disabled);
            }
            Some(WorkerMessage::SetBlockedUrlPatterns(patterns)) => {
                let (loader, patterns_for_loader) = {
                    let mut state = state.borrow_mut();
                    state.blocked_url_patterns = patterns;
                    (state.loader.clone(), state.blocked_url_patterns.clone())
                };
                loader
                    .request_client()
                    .set_blocked_url_patterns(&patterns_for_loader);
            }
            Some(WorkerMessage::SetFetchSubresourceInterception {
                enabled,
                resource_type,
            }) => {
                let mut state = state.borrow_mut();
                state.fetch_subresource_interception_enabled = enabled;
                state.fetch_subresource_interception_resource_type = resource_type;
            }
            Some(WorkerMessage::Terminate) => {
                trace!(url = %script_url, "worker terminated before bootstrap by parent");
                return false;
            }
            Some(message) => {
                pending_bootstrap_messages.push_back(message);
            }
            None => {
                trace!(url = %script_url, "worker channel closed before bootstrap");
                return false;
            }
        }
    }
}

#[cfg(feature = "devtools-protocol")]
fn drain_worker_runtime_protocol_messages(
    inspector: &WorkerRuntimeInspector,
) -> Vec<WorkerRuntimeInspectorMessageBatch> {
    inspector.take_pending_messages()
}

#[cfg(test)]
fn worker_resource_owner_slot_diagnostics(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    state: &Rc<RefCell<WorkerGlobalState>>,
) -> Result<crate::worker::handle::WorkerResourceOwnerSlotDiagnostics, String> {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    let context_owner = scope
        .get_current_context()
        .get_slot::<crate::resource_owner::ResourceOwnerId>()
        .as_deref()
        .copied();
    let navigator_diagnostics = crate::context_bootstrap::navigator_storage_wrapper_diagnostics(
        scope,
    )
    .ok_or_else(|| "worker navigator storage-wrapper diagnostics are unavailable".to_owned())?;
    Ok(crate::worker::handle::WorkerResourceOwnerSlotDiagnostics {
        context_slot_has_owner: context_owner.is_some(),
        current_owner_matches_context: crate::resource_owner::current_resource_owner_id(scope)
            == context_owner,
        isolate_slot_has_owner: scope
            .get_slot::<crate::resource_owner::ResourceOwnerId>()
            .is_some(),
        opfs_owner_state_materialized: state.borrow().opfs_owner_state.is_some(),
        materialized_interfaces: crate::context_bootstrap::lazy_materialized_constructor_names(
            scope,
        ),
        storage_constructor_materializations:
            crate::context_bootstrap::lazy_storage_constructor_materialization_count(scope),
        storage_manager_materialized: navigator_diagnostics.storage_manager_materialized,
        storage_bucket_manager_materialized: navigator_diagnostics
            .storage_bucket_manager_materialized,
    })
}

#[cfg(feature = "devtools-protocol")]
fn forward_pending_worker_runtime_protocol_messages(
    inspector: &WorkerRuntimeInspector,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
) {
    let messages = drain_worker_runtime_protocol_messages(inspector);
    if !messages.is_empty() {
        let _ = parent_tx.send(WorkerToParentMessage::RuntimeInspectorMessages(messages));
    }
}

#[cfg(feature = "devtools-protocol")]
fn forward_worker_script_loaded(
    inspector: &WorkerRuntimeInspector,
    parent_tx: &mpsc::UnboundedSender<WorkerToParentMessage>,
) {
    // Blink notifies each attached worker Inspector agent only after top-level
    // evaluation completes. Flush V8 notifications first so console and
    // exception events retain their Chromium ordering before this terminal.
    forward_pending_worker_runtime_protocol_messages(inspector, parent_tx);
    let messages = inspector.worker_script_loaded_messages();
    if !messages.is_empty() {
        let _ = parent_tx.send(WorkerToParentMessage::RuntimeInspectorMessages(messages));
    }
}
