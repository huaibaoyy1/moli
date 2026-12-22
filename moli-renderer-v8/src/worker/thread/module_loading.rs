fn worker_has_pending_async(state: &Rc<RefCell<WorkerGlobalState>>) -> bool {
    let state = state.borrow();
    !state.pending_fetches.is_empty()
        || !state.pending_xhrs.is_empty()
        || !state.websockets.is_empty()
        || !state.pending_webcrypto.is_empty()
        || state
            .opfs_owner_state
            .as_ref()
            .is_some_and(|opfs| opfs.has_pending_tasks())
        || !state.pending_service_worker_client_queries.is_empty()
        || !state.pending_service_worker_client_navigates.is_empty()
        || !state.pending_service_worker_client_focuses.is_empty()
        || !state.pending_service_worker_clients_open_windows.is_empty()
        || !state.pending_service_worker_show_notifications.is_empty()
        || !state.pending_service_worker_get_notifications.is_empty()
        || !state.pending_service_worker_sync_registrations.is_empty()
        || !state.pending_service_worker_sync_get_tags.is_empty()
        || !state
            .pending_service_worker_periodic_sync_registrations
            .is_empty()
        || !state
            .pending_service_worker_periodic_sync_get_tags
            .is_empty()
        || !state
            .pending_service_worker_periodic_sync_unregistrations
            .is_empty()
        || !state.pending_service_worker_push_subscriptions.is_empty()
        || !state
            .pending_service_worker_push_get_subscriptions
            .is_empty()
        || !state.pending_service_worker_push_unsubscriptions.is_empty()
        || !state.pending_service_worker_push_events.is_empty()
        || !state.pending_service_worker_sync_events.is_empty()
}

fn module_graph_csp_violation_message(violation: &ContentSecurityPolicyUrlViolation) -> String {
    format!(
        "Module worker dependency fetch blocked by Content Security Policy for `{}`.",
        violation.blocked_uri
    )
}

fn start_worker_module_graph_fetch(
    request: WorkerModuleGraphFetchRequest,
    loader: WorkerResourceLoader,
    network_partition_key: Option<String>,
    module_static_import_content_security_policies: Vec<String>,
    worker_global_content_security_policies: Vec<String>,
    worker_global_content_security_report_only_policies: Vec<String>,
    worker_global_content_security_reporting_endpoints: ContentSecurityPolicyReportingEndpoints,
    completion_tx: mpsc::UnboundedSender<WorkerModuleGraphFetchCompletion>,
) {
    let fetch_id = request.fetch_id();
    let (
        content_security_policies,
        content_security_report_only_policies,
        content_security_reporting_endpoints,
        resource_kind,
    ) =
        match request.csp_source() {
        WorkerModuleGraphFetchCspSource::StaticModuleGraph => (
            module_static_import_content_security_policies,
            Vec::new(),
            ContentSecurityPolicyReportingEndpoints::default(),
            crate::content_security_policy::ContentSecurityPolicyResourceKind::WorkerStaticModuleImport,
        ),
        WorkerModuleGraphFetchCspSource::DynamicImportGraph => (
            worker_global_content_security_policies,
            worker_global_content_security_report_only_policies,
            worker_global_content_security_reporting_endpoints,
            crate::content_security_policy::ContentSecurityPolicyResourceKind::WorkerDynamicModuleImport,
        ),
    };
    let initial_csp_report_only_violation =
        content_security_policy_url_violation_with_redirect_status_disposition_and_reporting_endpoints(
            &content_security_report_only_policies,
            request.initiator_url(),
            request.url(),
            resource_kind,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
            ContentSecurityPolicyDisposition::Report,
            &content_security_reporting_endpoints,
        );
    if let Some(violation) = content_security_policy_url_violation_with_redirect_status_disposition_and_reporting_endpoints(
        &content_security_policies,
        request.initiator_url(),
        request.url(),
        resource_kind,
        ContentSecurityPolicyRedirectStatus::NoRedirect,
        ContentSecurityPolicyDisposition::Enforce,
        &content_security_reporting_endpoints,
    ) {
        let message = module_graph_csp_violation_message(&violation);
        let mut completion = WorkerModuleGraphFetchCompletion::new(fetch_id, Err(message))
            .with_csp_violation(violation);
        if let Some(report_only_violation) = initial_csp_report_only_violation {
            completion = completion.with_csp_report_only_violation(report_only_violation);
        }
        let _ = completion_tx.send(completion);
        return;
    }
    let browser_request_metadata = request.browser_request_metadata();
    let mut fetch_request =
        match moli_fetch::Request::new("GET", request.url().as_str(), None, vec![]) {
            Ok(request) => request
                .with_page_network_policy()
                .with_network_partition_key(network_partition_key.clone())
                .with_browser_request_metadata(browser_request_metadata),
            Err(error) => {
                let _ = completion_tx.send(WorkerModuleGraphFetchCompletion::new(
                    fetch_id,
                    Err(error.to_string()),
                ));
                return;
            }
        };
    if let Some(referrer_policy) = request.referrer_policy() {
        fetch_request =
            fetch_request.with_script_fetch_metadata(moli_fetch::ScriptFetchRequestMetadata {
                document_referrer_policy: Some(referrer_policy.to_owned()),
                ..moli_fetch::ScriptFetchRequestMetadata::default()
            });
    }
    fetch_request = fetch_request
        .with_initiator_url(request.initiator_url())
        .with_referrer_url(request.referrer_url())
        .with_request_origin(moli_url::WebOrigin::from_url(request.initiator_url()))
        .with_credentials_mode(request.credentials_mode());
    // Chrome 154 实测：Service Worker 的脚本模块要求重新验证，JSON 等其他模块不要求。
    if browser_request_metadata == moli_fetch::BrowserRequestMetadata::ServiceWorker { fetch_request = fetch_request.with_cache_mode(moli_fetch::RequestCacheMode::Validate); }
    let requested_url = request.url().clone();
    let request_initiator_url = request.initiator_url().clone();
    let requested_module_type = request.module_type();
    let request_credentials_mode = request.credentials_mode();
    let response_content_security_policies = content_security_policies.clone();
    let response_content_security_report_only_policies =
        content_security_report_only_policies.clone();
    let response_content_security_reporting_endpoints =
        content_security_reporting_endpoints.clone();
    let response_resource_kind = resource_kind;
    let completion_tx_for_callback = completion_tx.clone();
    let response_started_at = Instant::now();
    let send_completion = move |result: Result<moli_fetch::Response, anyhow::Error>| {
        let mut csp_violation = None;
        let mut csp_report_only_violation = initial_csp_report_only_violation;
        let result = result
            .map_err(|error| {
                format!("failed to fetch module worker dependency `{requested_url}`: {error}")
            })
            .and_then(|response| {
                moli_fetch::ensure_http_status_success(
                    response.final_url.as_str(),
                    response.status,
                    false,
                )
                .map_err(|error| error.to_string())?;
                let redirect_status = if response.redirect_chain.is_empty() {
                    ContentSecurityPolicyRedirectStatus::NoRedirect
                } else {
                    ContentSecurityPolicyRedirectStatus::FollowedRedirect
                };
                if redirect_status == ContentSecurityPolicyRedirectStatus::FollowedRedirect
                    && csp_report_only_violation.is_none()
                {
                    csp_report_only_violation =
                        content_security_policy_url_violation_with_redirect_status_disposition_and_reporting_endpoints(
                            &response_content_security_report_only_policies,
                            &request_initiator_url,
                            &response.final_url,
                            response_resource_kind,
                            redirect_status,
                            ContentSecurityPolicyDisposition::Report,
                            &response_content_security_reporting_endpoints,
                        );
                }
                if let Some(violation) = content_security_policy_url_violation_with_redirect_status_disposition_and_reporting_endpoints(
                    &response_content_security_policies,
                    &request_initiator_url,
                    &response.final_url,
                    response_resource_kind,
                    redirect_status,
                    ContentSecurityPolicyDisposition::Enforce,
                    &response_content_security_reporting_endpoints,
                ) {
                    let message = module_graph_csp_violation_message(&violation);
                    csp_violation = Some(violation);
                    return Err(message);
                }
                crate::network_host::validate_fetch_response_security_policy(
                    &request_initiator_url,
                    &response.head(),
                    moli_fetch::RequestMode::Cors,
                    request_credentials_mode,
                    Default::default(),
                )?;
                let response_kind = requested_module_type.response_kind(
                    &response.final_url,
                    &response.headers,
                    response.body_bytes(),
                )?;
                let response_time_ms = response_started_at
                    .elapsed()
                    .as_millis()
                    .min(u64::MAX as u128) as u64;
                let (head, body_bytes) = response.into_byte_parts();
                let response_referrer_policy =
                    crate::referrer_policy::response_referrer_policy_from_headers(&head.headers);
                let resource = WorkerScriptResource::from_response_parts(
                    requested_url.clone(),
                    &head,
                    &body_bytes,
                    response_time_ms,
                )
                .with_kind(response_kind);
                let final_url = head.final_url.clone();
                let source = WorkerModuleSource::from_bytes(response_kind, body_bytes);
                Ok(WorkerModuleFetchedSource::new(final_url, source)
                    .with_resource(resource)
                    .with_response_referrer_policy(response_referrer_policy))
            });
        let mut completion = WorkerModuleGraphFetchCompletion::new(fetch_id, result);
        if let Some(violation) = csp_report_only_violation {
            completion = completion.with_csp_report_only_violation(violation);
        }
        if let Some(violation) = csp_violation {
            completion = completion.with_csp_violation(violation);
        }
        let _ = completion_tx_for_callback.send(completion);
    };
    let Some(load) = loader.register_load(
        ResourceLoadKind::Script,
        ResourceLoadDisposition::Ordinary,
        None,
    ) else {
        let _ = completion_tx.send(WorkerModuleGraphFetchCompletion::new(
            fetch_id,
            Err("worker module dependency fetch rejected during shutdown".to_owned()),
        ));
        return;
    };
    if let Err(error) = loader
        .request_client()
        .fetch_cacheable_script_text_callback_with_load(fetch_request, load, send_completion)
    {
        let mut completion = WorkerModuleGraphFetchCompletion::new(
            fetch_id,
            Err(format!(
                "failed to start module worker dependency fetch `{}`: {error}",
                request.url()
            )),
        );
        if let Some(violation) =
            content_security_policy_url_violation_with_redirect_status_disposition_and_reporting_endpoints(
                &content_security_report_only_policies,
                request.initiator_url(),
                request.url(),
                resource_kind,
                ContentSecurityPolicyRedirectStatus::NoRedirect,
                ContentSecurityPolicyDisposition::Report,
                &content_security_reporting_endpoints,
            )
        {
            completion = completion.with_csp_report_only_violation(violation);
        }
        let _ = completion_tx.send(completion);
    }
}

/// 先在 `scope` 的 Worker 图登记 `requests`，再通过 `state` 发送新请求，`module_graph_fetch_tx` 交付完成或错误。
fn start_worker_module_graph_fetch_batch(
    scope: &mut v8::PinScope<'_, '_>,
    requests: WorkerModuleGraphFetchBatch,
    state: &Rc<RefCell<WorkerGlobalState>>,
    module_graph_fetch_tx: &mpsc::UnboundedSender<WorkerModuleGraphFetchCompletion>,
) {
    for request in requests.iter().cloned() {
        if !super::module_runtime::register_worker_module_graph_fetch(scope, &request) {
            continue;
        }
        start_worker_module_graph_fetch(
            request,
            state.borrow().loader.clone(),
            state.borrow().network_partition_key.clone(),
            state
                .borrow()
                .module_static_import_content_security_policies
                .clone(),
            state.borrow().content_security_policies.clone(),
            state.borrow().content_security_report_only_policies.clone(),
            state.borrow().content_security_reporting_endpoints.clone(),
            module_graph_fetch_tx.clone(),
        );
    }
}

fn drain_worker_file_reader_queue(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
) {
    loop {
        let scope = pin!(v8::HandleScope::new(isolate));
        let scope = &mut scope.init();
        let ctx = v8::Local::new(scope, context);
        let scope = &mut v8::ContextScope::new(scope, ctx);
        if !flush_one_pending_file_reader(scope) {
            break;
        }
        perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    }
}

fn worker_has_pending_module_runtime_activity(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
) -> bool {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    worker_has_pending_dynamic_module_imports(scope)
}

fn worker_has_runnable_module_runtime_activity(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
) -> bool {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    worker_has_runnable_dynamic_module_imports(scope)
}

fn worker_has_pending_indexed_db_tasks(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
) -> bool {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    crate::context_bootstrap::indexed_db_has_pending_tasks(scope)
}

fn flush_one_worker_indexed_db_task(
    scope: &mut v8::PinScope<'_, '_>,
    state: &Rc<RefCell<WorkerGlobalState>>,
    module_graph_fetch_tx: &mpsc::UnboundedSender<WorkerModuleGraphFetchCompletion>,
) {
    let flushed = crate::context_bootstrap::flush_next_indexed_db_task(scope);
    if !flushed {
        return;
    }
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
    drain_worker_dynamic_module_imports(scope, state, module_graph_fetch_tx);
}

fn handle_worker_dynamic_module_import_advance(
    scope: &mut v8::PinScope<'_, '_>,
    advance: WorkerDynamicModuleImportAdvance,
    state: &Rc<RefCell<WorkerGlobalState>>,
    module_graph_fetch_tx: &mpsc::UnboundedSender<WorkerModuleGraphFetchCompletion>,
) {
    match advance {
        WorkerDynamicModuleImportAdvance::Complete
        | WorkerDynamicModuleImportAdvance::WaitingFetches
        | WorkerDynamicModuleImportAdvance::WaitingEvaluation { .. } => {}
        WorkerDynamicModuleImportAdvance::NeedFetches(requests) => {
            start_worker_module_graph_fetch_batch(scope, requests, state, module_graph_fetch_tx);
        }
    }
}

fn report_service_worker_module_script_resource(
    state: &Rc<RefCell<WorkerGlobalState>>,
    resource: WorkerScriptResource,
) {
    let state = state.borrow();
    let WorkerGlobalKind::Service {
        registration_id,
        version_id,
        ..
    } = &state.global_kind
    else {
        return;
    };
    let _ = state
        .parent_tx
        .send(WorkerToParentMessage::ServiceWorkerImportedScriptLoaded {
            registration_id: *registration_id,
            version_id: *version_id,
            resource,
        });
}

fn drain_worker_dynamic_module_imports(
    scope: &mut v8::PinScope<'_, '_>,
    state: &Rc<RefCell<WorkerGlobalState>>,
    module_graph_fetch_tx: &mpsc::UnboundedSender<WorkerModuleGraphFetchCompletion>,
) {
    const MAX_DYNAMIC_IMPORT_DRAIN_STEPS: usize = 1_000;
    for _ in 0..MAX_DYNAMIC_IMPORT_DRAIN_STEPS {
        let Some(advance) = run_next_worker_dynamic_module_import(scope) else {
            break;
        };
        handle_worker_dynamic_module_import_advance(scope, advance, state, module_graph_fetch_tx);
    }
    // 上面各步自行跑过微任务；没有其他任务唤醒循环时，也要派发导入失败产生的 `unhandledrejection`。
    queue_pending_worker_promise_rejection_task(scope);
}

fn drain_worker_dynamic_module_imports_for_context(
    isolate: &mut v8::OwnedIsolate,
    context: &v8::Global<v8::Context>,
    state: &Rc<RefCell<WorkerGlobalState>>,
    module_graph_fetch_tx: &mpsc::UnboundedSender<WorkerModuleGraphFetchCompletion>,
) {
    let scope = pin!(v8::HandleScope::new(isolate));
    let scope = &mut scope.init();
    let ctx = v8::Local::new(scope, context);
    let scope = &mut v8::ContextScope::new(scope, ctx);
    drain_worker_dynamic_module_imports(scope, state, module_graph_fetch_tx);
}
