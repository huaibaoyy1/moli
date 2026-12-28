/// Spawn a dedicated worker thread.
///
/// `script_source` is the JavaScript source to evaluate in the worker context.
/// `script_url` is the URL associated with the script (for error reporting).
///
/// Returns a `WorkerHandle` the parent can use for communication.
#[cfg(test)]
pub(crate) fn spawn_worker(script_source: String, script_url: String) -> WorkerTestHandle {
    spawn_test_worker_with_options(WorkerSpawnOptions::new(script_source, script_url))
}

#[cfg(test)]
pub(crate) fn spawn_worker_with_request_client(
    script_source: String,
    script_url: String,
    loader: impl Into<WorkerTestRequestClient>,
) -> WorkerTestHandle {
    spawn_test_worker_with_options(
        WorkerSpawnOptions::new(script_source, script_url)
            .with_request_client(loader)
            .with_script_kind(WorkerScriptKind::Classic),
    )
}

#[cfg(test)]
pub(crate) fn spawn_worker_with_request_client_and_kind(
    script_source: String,
    script_url: String,
    loader: impl Into<WorkerTestRequestClient>,
    script_kind: WorkerScriptKind,
) -> WorkerTestHandle {
    spawn_test_worker_with_options(
        WorkerSpawnOptions::new(script_source, script_url)
            .with_request_client(loader)
            .with_script_kind(script_kind),
    )
}

#[cfg(test)]
pub(crate) fn spawn_worker_with_request_client_and_blocked_url_patterns(
    script_source: String,
    script_url: String,
    loader: impl Into<WorkerTestRequestClient>,
    blocked_url_patterns: Vec<String>,
) -> WorkerTestHandle {
    spawn_test_worker_with_options(
        WorkerSpawnOptions::new(script_source, script_url)
            .with_request_client(loader)
            .with_network_policy(WorkerNetworkPolicy {
                blocked_url_patterns,
                ..WorkerNetworkPolicy::default()
            }),
    )
}

#[cfg(test)]
pub(crate) fn spawn_worker_with_request_client_and_network_policy(
    script_source: String,
    script_url: String,
    loader: impl Into<WorkerTestRequestClient>,
    network_policy: WorkerNetworkPolicy,
) -> WorkerTestHandle {
    spawn_test_worker_with_options(
        WorkerSpawnOptions::new(script_source, script_url)
            .with_request_client(loader)
            .with_network_policy(network_policy),
    )
}

#[cfg(test)]
pub(crate) fn spawn_worker_with_request_client_and_kind_and_network_policy(
    script_source: String,
    script_url: String,
    loader: impl Into<WorkerTestRequestClient>,
    script_kind: WorkerScriptKind,
    network_policy: WorkerNetworkPolicy,
) -> WorkerTestHandle {
    spawn_test_worker_with_options(
        WorkerSpawnOptions::new(script_source, script_url)
            .with_request_client(loader)
            .with_script_kind(script_kind)
            .with_network_policy(network_policy),
    )
}

#[cfg(test)]
pub(crate) fn spawn_worker_with_request_client_and_kind_network_policy_and_broadcast_channel_registry(
    script_source: String,
    script_url: String,
    loader: impl Into<WorkerTestRequestClient>,
    script_kind: WorkerScriptKind,
    network_policy: WorkerNetworkPolicy,
    broadcast_channel_registry: SharedBroadcastChannelRegistry,
    storage_key_top_level_site: Option<String>,
    indexed_db_manager: Option<crate::context_bootstrap::WeakIndexedDbManager>,
) -> WorkerTestHandle {
    spawn_test_worker_with_options(
        WorkerSpawnOptions::new(script_source, script_url)
            .with_request_client(loader)
            .with_script_kind(script_kind)
            .with_network_policy(network_policy)
            .with_worker_context_runtime(RendererWorkerContextRuntime::new(
                crate::message_port_runtime::new_message_port_registry(),
                broadcast_channel_registry,
            ))
            .with_storage_key_top_level_site(storage_key_top_level_site)
            .with_indexed_db_manager(indexed_db_manager),
    )
}

#[cfg(test)]
pub(crate) fn spawn_worker_with_source_and_kind_and_network_policy(
    script_source: WorkerScriptSource,
    script_url: String,
    request_client: impl Into<WorkerTestRequestClient>,
    script_kind: WorkerScriptKind,
    network_policy: WorkerNetworkPolicy,
) -> WorkerTestHandle {
    spawn_worker_with_source_and_kind_network_policy_and_broadcast_channel_registry(
        script_source,
        script_url,
        request_client,
        script_kind,
        network_policy,
        new_broadcast_channel_registry(),
        None,
        None,
    )
}

#[cfg(test)]
pub(crate) fn spawn_worker_with_source_and_kind_network_policy_and_broadcast_channel_registry(
    script_source: WorkerScriptSource,
    script_url: String,
    request_client: impl Into<WorkerTestRequestClient>,
    script_kind: WorkerScriptKind,
    network_policy: WorkerNetworkPolicy,
    broadcast_channel_registry: SharedBroadcastChannelRegistry,
    storage_key_top_level_site: Option<String>,
    indexed_db_manager: Option<crate::context_bootstrap::WeakIndexedDbManager>,
) -> WorkerTestHandle {
    spawn_test_worker_with_options(
        WorkerSpawnOptions::with_source(script_source, script_url)
            .with_request_client(request_client)
            .with_script_kind(script_kind)
            .with_network_policy(network_policy)
            .with_worker_context_runtime(RendererWorkerContextRuntime::new(
                crate::message_port_runtime::new_message_port_registry(),
                broadcast_channel_registry,
            ))
            .with_storage_key_top_level_site(storage_key_top_level_site)
            .with_indexed_db_manager(indexed_db_manager),
    )
}

#[cfg(test)]
fn worker_test_request_client() -> ResourceRequestClientOwner {
    ResourceRequestClient::new(&moli_fetch::FetchConfig::default())
        .expect("Worker test request client should initialize")
}

#[cfg(test)]
pub(crate) fn spawn_test_worker_with_options(mut options: WorkerSpawnOptions) -> WorkerTestHandle {
    let request_client_owner = options.test_request_client_owner.take();
    let handle = spawn_worker_with_options(options);
    WorkerTestHandle {
        handle: Some(handle),
        _request_client_owner: request_client_owner,
    }
}

/// 将启动参数移入Worker所属线程；参数为完整options，返回通信句柄；线程/运行时创建失败沿既有路径panic，Arc快照只移交不复制大表，测试请求owner须由测试入口持有。
pub(crate) fn spawn_worker_with_options(options: WorkerSpawnOptions) -> WorkerHandle {
    #[cfg(test)]
    assert!(
        options.test_request_client_owner.is_none(),
        "test-owned request clients must use spawn_test_worker_with_options"
    );
    let WorkerSpawnOptions {
        page_clock,
        fingerprint_profile,
        global_count,
        init_scripts,
        canvas_backend,
        rendering,
        script_source,
        script_url,
        request_client,
        script_kind,
        audio_worklet_sample_rate,
        module_static_import_initiator_url,
        module_credentials_mode,
        referrer_policy,
        module_static_import_content_security_policies,
        content_security_policies,
        content_security_report_only_policies,
        content_security_reporting_endpoints,
        network_policy,
        policy_context,
        worker_context_runtime,
        global_kind,
        api_storage_key,
        broadcast_channel_top_level_site,
        creator_storage_key,
        service_worker_runtime,
        reserved_service_worker_client_id,
        indexed_db_manager,
        storage_bucket_store,
        bootstrap_completion_tx,
        #[cfg(feature = "devtools-protocol")]
        pause_evaluation_until_debugger,
        #[cfg(test)]
            test_request_client_owner: _,
    } = options;
    let (parent_to_worker_tx, parent_to_worker_rx) = mpsc::unbounded_channel::<WorkerMessage>();
    let (worker_to_parent_tx, worker_to_parent_rx) =
        mpsc::unbounded_channel::<WorkerToParentMessage>();
    let worker_wake_tx = parent_to_worker_tx.clone();
    let isolate_handle = Arc::new(Mutex::new(None));
    let worker_isolate_handle = Arc::clone(&isolate_handle);
    let devtools =
        WorkerDevToolsHandle::new(parent_to_worker_tx.clone(), Arc::clone(&isolate_handle));
    let worker_inspector_tasks = devtools.inspector_tasks().clone();
    let termination_requested = Arc::new(AtomicBool::new(false));
    let worker_termination_requested = Arc::clone(&termination_requested);

    let page_clock = if matches!(global_kind, WorkerGlobalKind::Dedicated { .. }) { page_clock.or_else(moli_v8_platform::current_clock) } else { None };
    let join_handle = std::thread::Builder::new()
        .name(format!("worker:{script_url}"))
        .stack_size(WORKER_STACK_SIZE)
        .spawn(move || {
            let mut runtime_builder = tokio::runtime::Builder::new_current_thread();
            runtime_builder
                .max_blocking_threads(crate::tokio_blocking_budget::tokio_blocking_thread_budget())
                .enable_all();
            let runtime = runtime_builder
                .build_local(tokio::runtime::LocalOptions::default())
                .expect("failed to build worker runtime");
            runtime.block_on(worker_main(
                page_clock,
                fingerprint_profile,
                global_count,
                init_scripts,
                canvas_backend,
                rendering,
                script_source,
                script_url,
                request_client,
                script_kind,
                audio_worklet_sample_rate,
                module_static_import_initiator_url,
                module_credentials_mode,
                referrer_policy,
                module_static_import_content_security_policies,
                content_security_policies,
                content_security_report_only_policies,
                content_security_reporting_endpoints,
                network_policy,
                policy_context,
                worker_context_runtime,
                global_kind,
                api_storage_key,
                broadcast_channel_top_level_site,
                creator_storage_key,
                service_worker_runtime,
                reserved_service_worker_client_id,
                indexed_db_manager,
                storage_bucket_store,
                bootstrap_completion_tx,
                #[cfg(feature = "devtools-protocol")]
                pause_evaluation_until_debugger,
                worker_wake_tx,
                parent_to_worker_rx,
                worker_to_parent_tx,
                worker_isolate_handle,
                worker_termination_requested,
                worker_inspector_tasks,
            ));
        })
        .expect("failed to spawn worker thread");

    WorkerHandle::new_with_termination_requested_and_devtools(
        parent_to_worker_tx,
        worker_to_parent_rx,
        join_handle,
        isolate_handle,
        termination_requested,
        devtools,
    )
}

fn worker_broadcast_channel_storage_key(
    script_url: Option<&url::Url>,
    worker_storage_key: &MoliStorageKey,
    global_kind: &WorkerGlobalKind,
) -> MoliStorageKey {
    if script_url.is_some_and(|url| url.scheme() == "data") {
        return worker_storage_key.clone();
    }
    if let WorkerGlobalKind::Shared { storage_key, .. } = global_kind {
        return storage_key.clone();
    }
    worker_storage_key.clone()
}

fn worker_global_storage_key(
    script_url: Option<&url::Url>,
    api_storage_key: Option<BroadcastChannelStorageKey>,
    broadcast_channel_top_level_site: Option<String>,
    creator_storage_key: Option<MoliStorageKey>,
    registry: &SharedBroadcastChannelRegistry,
    global_kind: &WorkerGlobalKind,
) -> MoliStorageKey {
    if script_url.is_some_and(|url| url.scheme() != "data") {
        if let WorkerGlobalKind::Shared { storage_key, .. } = global_kind {
            return storage_key.clone();
        }
        if let Some(storage_key) = api_storage_key {
            return storage_key;
        }
        if let Some(storage_key) = creator_storage_key {
            return storage_key;
        }
    }
    let Some(script_url) = script_url else {
        let top_level_site = broadcast_channel_top_level_site.unwrap_or_else(|| "null".to_owned());
        return MoliStorageKey::new(
            "null".to_owned(),
            top_level_site.clone(),
            Some(registry.next_opaque_context_nonce()),
            moli_storage_key::StoragePartitionRelation::Unknown,
        );
    };
    let top_level_site = broadcast_channel_top_level_site
        .unwrap_or_else(|| moli_storage_key::site_for_url(script_url));
    let opaque_nonce = if moli_storage_key::url_needs_opaque_nonce(script_url) {
        Some(registry.next_opaque_context_nonce())
    } else {
        None
    };
    MoliStorageKey::from_url_and_top_level_site(script_url, top_level_site, opaque_nonce)
}

fn resource_loader_for_worker_context(
    request_client: ResourceRequestClient,
    network_policy: &WorkerNetworkPolicy,
    global_kind: &WorkerGlobalKind,
    task_runner: crate::network::RendererResourceTaskRunner,
) -> WorkerResourceLoader {
    // Workers share the creator's browser transport/cache, but own their
    // mutable execution-context policy. Parent policy changes are forwarded
    // through typed Worker messages below; sharing the Page Arc here would
    // make a Worker mutation write back into its creator.
    let worker_request_client = request_client.fork_with_isolated_worker_network_policy();
    worker_request_client.set_extra_http_headers(&network_policy.extra_http_headers);
    worker_request_client.set_network_offline(network_policy.network_offline);
    worker_request_client.set_blocked_url_patterns(&network_policy.blocked_url_patterns);
    let owner = match global_kind {
        WorkerGlobalKind::Dedicated { name } => WorkerResourceOwner::Dedicated {
            name: name.clone().into_boxed_str(),
        },
        WorkerGlobalKind::Shared { name, .. } => WorkerResourceOwner::Shared {
            name: name.clone().into_boxed_str(),
        },
        WorkerGlobalKind::Service {
            registration_id,
            version_id,
            ..
        } => WorkerResourceOwner::Service {
            registration_id: registration_id.as_u64(),
            version_id: version_id.as_u64(),
        },
    };
    WorkerResourceLoader::new(worker_request_client, owner, task_runner)
}
