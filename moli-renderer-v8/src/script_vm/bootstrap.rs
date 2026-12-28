pub(crate) struct ScriptVmInitialDocumentEnvironment {
    security_token: Option<v8::Global<v8::Value>>,
    origin: String,
    pub(crate) policy_container: crate::document_runtime::DocumentPolicyContainer,
    fallback_base_url: Option<url::Url>,
    storage_key: Option<moli_storage_key::MoliStorageKey>,
}

pub(crate) use document_environment::ScriptVmCapturedDocumentEnvironment;

impl ScriptVmPageRealmBootstrap {
    fn new_from_dom_host(
        mut dom_host: DomHost,
        bypass_content_security_policy: bool,
        page_task_tx: RuntimePageTaskSender,
        page_task_parser_boundary_injection_tx: tokio::sync::mpsc::UnboundedSender<PageTask>,
        resource_completion_tx: RendererResourceCompletionSender,
        initial_document_loader_bootstrap: crate::network::context::DocumentResourceLoaderBootstrap,
        browser_context_runtime: RendererBrowserContextRuntime,
        javascript_dialog_runtime: crate::runtime::RendererJavaScriptDialogRuntime,
        mut renderer_document_isolate_bootstrap: RendererDocumentIsolateBootstrap,
        #[cfg(feature = "devtools-protocol")]
        runtime_inspector_session_restore_snapshots:
            &[crate::runtime::RendererInspectorSessionRestoreSnapshot],
        backend_node_registry: SharedRendererBackendNodeRegistry,
        root_frame_id: Option<String>,
        main_document_commit: Option<crate::runtime::RendererMainDocumentCommit>,
        top_level_storage_key: Option<moli_storage_key::MoliStorageKey>,
        reserved_service_worker_client_id: Option<
            crate::service_worker_runtime::ServiceWorkerClientId,
        >,
        initial_environment: Option<ScriptVmInitialDocumentEnvironment>,
    ) -> std::result::Result<Self, ScriptVmBootstrapError> {
        let initial_environment = initial_environment.or_else(|| {
            renderer_document_isolate_bootstrap
                .initial_document_environment
                .take()
        });
        let document_handle = dom_host.document_handle();
        if let Some(base) = initial_environment
            .as_ref()
            .and_then(|environment| environment.fallback_base_url.clone())
        {
            dom_host.set_document_fallback_base_url_for_handle(document_handle, Some(base));
        }
        let top_level_storage_key = initial_environment
            .as_ref()
            .and_then(|environment| environment.storage_key.clone())
            .or(top_level_storage_key);
        let document_url = dom_host
            .dom()
            .final_url()
            .expect("parsed native dom must retain a document url")
            .clone();
        let document_base_url = dom_host
            .document_base_url_for_handle(document_handle)
            .unwrap_or_else(|| document_url.clone());
        let initial_origin = initial_environment
            .as_ref()
            .map(|environment| environment.origin.clone())
            .unwrap_or_else(|| moli_url::origin_ascii_serialization(&document_url));
        let initial_policy = initial_environment
            .as_ref()
            .map(|environment| environment.policy_container.clone())
            .unwrap_or_default();
        let mut frame_owner_store = FrameOwnerStore::default();
        frame_owner_store.ensure_main_frame(
            document_handle,
            document_url.clone(),
            document_base_url,
            initial_origin.clone(),
            initial_policy.clone(),
            crate::types::SubresourcePolicyContext::default(),
            None,
        );
        let main_document_owner = frame_owner_store
            .current_main_document_task_owner()
            .expect("main frame admission must produce a Document owner");
        let post_domcontentloaded_page_task_tx = page_task_tx.page_task_sender();
        let page_runtime_wake_tx = page_task_tx.page_runtime_wake_sender();
        let top_level_navigation_handoff_tx = page_task_tx.top_level_navigation_handoff_sender();
        let service_worker_task_tx = page_task_tx.service_worker_task_sender();
        let stylesheet_task_sender = page_task_tx.stylesheet_task_sender();
        let main_parser_continuation_sender = page_task_tx.main_parser_continuation_sender();
        let resource_owner_id = crate::resource_owner::ResourceOwnerId::new();
        let author_styles_disabled = initial_document_loader_bootstrap.author_styles_disabled();
        let mut document_runtime = Box::new(DocumentRuntime::from_main_frame_dom_host(
            dom_host,
            main_document_owner,
            Some(post_domcontentloaded_page_task_tx.clone()),
            page_task_parser_boundary_injection_tx,
            stylesheet_task_sender,
            main_parser_continuation_sender,
        ));
        if initial_environment.is_some() {
            document_runtime.set_initial_document_policy_container(initial_policy);
        }
        document_runtime.set_author_styles_disabled(author_styles_disabled);
        document_runtime.set_bypass_content_security_policy(bypass_content_security_policy);
        let (page_context_cancel_tx, page_context_cancel_rx) =
            renderer_page_context_cancel_channel();

        let inherited_security_token =
            initial_environment.and_then(|environment| environment.security_token);
        let RendererDocumentIsolateBootstrap {
            initial_document_environment: _,
            renderer_document_isolate,
            bridge_bindings,
            renderer_document_isolate_teardown,
            page_inspector,
            renderer_page_script_environment,
            reuse_main_window_proxy,
        } = renderer_document_isolate_bootstrap;
        #[cfg(feature = "devtools-protocol")]
        if !runtime_inspector_session_restore_snapshots.is_empty() {
            renderer_document_isolate.with_renderer_document_isolate_and_inspector_mut(
                |_, backend| {
                    page_inspector
                        .reattach_v8_sessions(backend, runtime_inspector_session_restore_snapshots);
                },
            );
        }
        let browsing_context_group = main_document_commit
            .as_ref()
            .and_then(|commit| commit.browsing_context_group.clone());
        if let (Some(environment), Some(commit)) = (
            renderer_page_script_environment.as_ref(),
            main_document_commit.clone(),
        ) {
            // V8 session reattachment above has already appended
            // executionContextsCleared. The default world has not been
            // created yet, so this exact append point gives the Page FIFO the
            // same reset -> frame commit -> context-created order as Blink.
            environment.output_journal().append(
                crate::runtime::PendingRendererOutputRecord::observation(
                    None,
                    crate::runtime::RendererProtocolObservation::MainDocumentCommit(commit),
                ),
            );
        }
        #[cfg(feature = "devtools-protocol")]
        let dom_debugger_pause_scheduler = page_inspector.dom_debugger_pause_scheduler();

        let context_host = Rc::new(RefCell::new(JsContextHost::new(
            document_runtime.as_mut(),
            frame_owner_store,
            bridge_bindings,
            backend_node_registry,
            #[cfg(feature = "devtools-protocol")]
            dom_debugger_pause_scheduler,
            resource_completion_tx,
            top_level_navigation_handoff_tx,
            service_worker_task_tx,
            browser_context_runtime,
            javascript_dialog_runtime,
            page_context_cancel_rx,
            top_level_storage_key,
            reserved_service_worker_client_id,
        )));
        context_host
            .borrow_mut()
            .bind_deferred_context_host_release_queue(
                renderer_document_isolate.deferred_context_host_release_queue(),
            );
        if let Some(root_frame_id) = root_frame_id.as_deref() {
            let name = context_host
                .borrow()
                .browser_context_runtime()
                .browsing_context_name(root_frame_id);
            if let Some(group) = browsing_context_group {
                name.set_group(group);
            }
            context_host.borrow_mut().bind_browsing_context_name(name);
            let window = context_host
                .borrow()
                .browser_context_runtime()
                .auxiliary_window(root_frame_id);
            context_host.borrow_mut().bind_auxiliary_window(window);
        }
        if root_frame_id.is_none()
            && let Some(environment) = renderer_page_script_environment.as_ref()
        {
            environment.inherit_window_identity(&mut context_host.borrow_mut());
        }
        let main_document_owner = context_host
            .borrow()
            .current_main_document_task_owner()
            .expect("main Document owner must exist after native host construction");
        let initial_document_context = {
            let context_host = context_host.borrow();
            let document_url = context_host.document_url().clone();
            let document_handle = context_host.document_handle();
            crate::network::context::DocumentFetchContext::new(
                crate::native_bridge::WindowDocumentOwner::Frame(main_document_owner),
                document_url.clone(),
                context_host.document_base_url_for_handle(document_handle),
                initial_origin,
            )
        };
        let initial_document_loader =
            initial_document_loader_bootstrap.commit(initial_document_context);
        context_host
            .borrow_mut()
            .register_main_document_resource_loader(&initial_document_loader);
        document_runtime.set_cookie_store(initial_document_loader.request_client().cookie_store());
        assert_eq!(
            document_runtime.has_main_document_runtime_route(),
            page_runtime_wake_tx.has_main_document_runtime_route(),
            "main Document runtime construction must match the PageVm route capability"
        );
        {
            let context_host = context_host.borrow();
            document_runtime.set_service_worker_connected_link_context(
                context_host.browser_context_runtime(),
                context_host.service_worker_client_id(),
            );
        }
        let promise_reject_dispatch = promise_reject_dispatch_slot(context_host.clone());
        let prebootstrapped_child_default_contexts = Rc::new(RefCell::new(HashMap::new()));
        context_host
            .borrow_mut()
            .install_child_default_context_bootstrap(
                Rc::downgrade(&context_host),
                Rc::downgrade(&prebootstrapped_child_default_contexts),
                resource_owner_id,
                promise_reject_dispatch.clone(),
            );

        Ok(Self {
            inherited_security_token,
            resource_owner_id,
            promise_reject_dispatch,
            page_inspector,
            renderer_document_isolate,
            renderer_document_isolate_teardown,
            document_runtime,
            root_frame_id,
            context_host,
            prebootstrapped_child_default_contexts,
            page_context_cancel_tx,
            post_domcontentloaded_page_task_tx,
            page_runtime_wake_tx,
            storage_bucket_store: crate::context_bootstrap::new_shared_storage_bucket_store(),
            renderer_page_script_environment,
            reuse_main_window_proxy,
            navigation_response_timing: main_document_commit
                .as_ref()
                .and_then(|commit| commit.navigation_response_timing.clone()),
        })
    }

    fn bootstrap_default_world(
        self,
    ) -> std::result::Result<ScriptVmDefaultWorldBootstrap, ScriptVmBootstrapError> {
        let ScriptVmPageRealmBootstrap {
            inherited_security_token,
            resource_owner_id,
            promise_reject_dispatch,
            mut page_inspector,
            renderer_document_isolate,
            renderer_document_isolate_teardown,
            document_runtime,
            root_frame_id,
            context_host,
            prebootstrapped_child_default_contexts,
            page_context_cancel_tx,
            post_domcontentloaded_page_task_tx,
            page_runtime_wake_tx,
            storage_bucket_store,
            renderer_page_script_environment,
            reuse_main_window_proxy,
            navigation_response_timing,
        } = self;
        let context_bootstrap = match renderer_document_isolate
            .with_entered_renderer_document_isolate_and_bootstrap(|isolate, isolate_bootstrap| {
                ScriptVmContextBootstrap::new_main_default(
                    isolate,
                    isolate_bootstrap,
                    context_host.clone(),
                    resource_owner_id,
                    &promise_reject_dispatch,
                    None,
                    Some(storage_bucket_store.clone()),
                    renderer_page_script_environment.clone(),
                    reuse_main_window_proxy,
                )
            }) {
            Ok(context) => context,
            Err(error) => {
                return Err(Box::new((
                    error,
                    recover_bootstrap_dom_host_from_holder(
                        renderer_document_isolate,
                        renderer_document_isolate_teardown,
                        context_host,
                        document_runtime,
                    ),
                )));
            }
        };
        let runtime_observable_context_token = context_bootstrap.runtime_observable_context_token;
        let (context, bridge_ref) = context_bootstrap.into_context_and_bridge_ref();
        if let Err(error) =
            renderer_document_isolate.with_entered_renderer_document_isolate(|isolate| {
                let scope = pin!(v8::HandleScope::new(isolate));
                let scope = &mut scope.init();
                let local_context = v8::Local::new(scope, &context);
                context_host
                    .borrow_mut()
                    .install_page_default_context(scope, local_context);
                if let Some(token) = inherited_security_token.as_ref() {
                    local_context.set_security_token(v8::Local::new(scope, token));
                }
                let scope = &mut v8::ContextScope::new(scope, local_context);
                let origin = context_host
                    .borrow()
                    .current_main_document_resource_loader()
                    .expect("bootstrap has a Document resource authority")
                    .fetch_context()
                    .origin()
                    .to_owned();
                let global = local_context.global(scope);
                super::context_bootstrap::set_window_origin_runtime_state(scope, global, &origin)?;
                super::context_bootstrap::initialize_main_session_history(scope);
                super::context_bootstrap::bind_window_navigation_response_timing(
                    scope,
                    global,
                    navigation_response_timing,
                );
                // Initial frames must be discovered independently of Window
                // property enumeration during bootstrap.
                let host = unsafe { &mut *context_host.as_ptr() };
                host.sync_child_browsing_context_subtree(scope, host.document_handle());
                Ok(())
            })
        {
            return Err(Box::new((
                error,
                recover_bootstrap_dom_host_from_holder(
                    renderer_document_isolate,
                    renderer_document_isolate_teardown,
                    context_host,
                    document_runtime,
                ),
            )));
        }
        let inspector_document_isolate = renderer_document_isolate.clone();
        let _baseline_globals = match renderer_document_isolate
            .with_renderer_document_isolate_and_inspector_mut(|isolate, inspector| {
                ScriptVmDefaultWorldBootstrap::attach_context(
                    inspector_document_isolate,
                    isolate,
                    inspector,
                    &mut page_inspector,
                    &context,
                    document_runtime.document_url(),
                    root_frame_id.as_deref(),
                );
                #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
                {
                    let scope = pin!(v8::HandleScope::new(isolate));
                    let scope = &mut scope.init();
                    let context = v8::Local::new(scope, &context);
                    let scope = &mut v8::ContextScope::new(scope, context);
                    ScriptVmDefaultWorldBootstrap::capture_baseline_globals_in_scope(scope)
                }
                #[cfg(not(any(test, feature = "test-support", feature = "devtools-protocol")))]
                Ok(())
            }) {
            Ok(baseline_globals) => baseline_globals,
            Err(error) => {
                drop(page_inspector);
                return Err(Box::new((
                    error,
                    recover_bootstrap_dom_host_from_holder(
                        renderer_document_isolate,
                        renderer_document_isolate_teardown,
                        context_host,
                        document_runtime,
                    ),
                )));
            }
        };
        if let Err(error) = register_main_window_execution_context_for_bootstrap(
            &renderer_document_isolate,
            &context_host,
            &context,
        ) {
            drop(page_inspector);
            drop(bridge_ref);
            drop(context);
            drop(promise_reject_dispatch);
            return Err(Box::new((
                error,
                recover_bootstrap_dom_host_from_holder(
                    renderer_document_isolate,
                    renderer_document_isolate_teardown,
                    context_host,
                    document_runtime,
                ),
            )));
        }
        Ok(ScriptVmDefaultWorldBootstrap {
            resource_owner_id,
            promise_reject_dispatch,
            page_inspector,
            renderer_document_isolate,
            renderer_document_isolate_teardown,
            page_default_context: context,
            bridge_ref,
            runtime_observable_context_token,
            #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
            baseline_globals: _baseline_globals,
            document_runtime,
            root_frame_id,
            context_host,
            prebootstrapped_child_default_contexts,
            page_context_cancel_tx,
            post_domcontentloaded_page_task_tx,
            page_runtime_wake_tx,
            storage_bucket_store,
            renderer_page_script_environment,
        })
    }
}

impl ScriptVmDefaultWorldBootstrap {
    #[cfg(test)]
    fn standalone_from_dom_host_with_resource_completion_sender_and_browser_context_runtime_for_test_with_current_runtime(
        bootstrap_dom_host: DomHost,
        page_task_tx: RuntimePageTaskSender,
        page_task_parser_boundary_injection_tx: tokio::sync::mpsc::UnboundedSender<PageTask>,
        resource_completion_tx: RendererResourceCompletionSender,
        initial_document_loader_bootstrap: crate::network::context::DocumentResourceLoaderBootstrap,
        browser_context_runtime: RendererBrowserContextRuntime,
    ) -> std::result::Result<Self, ScriptVmBootstrapError> {
        let renderer_document_isolate_bootstrap =
            match RendererDocumentIsolateHandle::new_standalone_without_owner_reservation_for_test(
                page_task_tx.v8_foreground_task_sender(),
            ) {
                Ok(bootstrap) => bootstrap,
                Err(error) => return Err(Box::new((error, bootstrap_dom_host))),
            };
        Self::from_dom_host_with_resource_completion_sender_browser_context_runtime_and_document_isolate(
            bootstrap_dom_host,
            false,
            page_task_tx,
            page_task_parser_boundary_injection_tx,
            resource_completion_tx,
            initial_document_loader_bootstrap,
            browser_context_runtime,
            crate::runtime::RendererJavaScriptDialogRuntime::default(),
            renderer_document_isolate_bootstrap,
            &[],
            crate::runtime::new_shared_renderer_backend_node_registry(),
            None,
            None,
            None,
            None,
        )
    }

    pub(super) fn from_dom_host_with_resource_completion_sender_browser_context_runtime_and_document_isolate(
        bootstrap_dom_host: DomHost,
        bypass_content_security_policy: bool,
        page_task_tx: RuntimePageTaskSender,
        page_task_parser_boundary_injection_tx: tokio::sync::mpsc::UnboundedSender<PageTask>,
        resource_completion_tx: RendererResourceCompletionSender,
        initial_document_loader_bootstrap: crate::network::context::DocumentResourceLoaderBootstrap,
        browser_context_runtime: RendererBrowserContextRuntime,
        javascript_dialog_runtime: crate::runtime::RendererJavaScriptDialogRuntime,
        renderer_document_isolate_bootstrap: RendererDocumentIsolateBootstrap,
        #[cfg(feature = "devtools-protocol")]
        runtime_inspector_session_restore_snapshots:
            &[crate::runtime::RendererInspectorSessionRestoreSnapshot],
        backend_node_registry: SharedRendererBackendNodeRegistry,
        root_frame_id: Option<String>,
        main_document_commit: Option<crate::runtime::RendererMainDocumentCommit>,
        top_level_storage_key: Option<moli_storage_key::MoliStorageKey>,
        reserved_service_worker_client_id: Option<
            crate::service_worker_runtime::ServiceWorkerClientId,
        >,
    ) -> std::result::Result<Self, ScriptVmBootstrapError> {
        ScriptVmPageRealmBootstrap::new_from_dom_host(
            bootstrap_dom_host,
            bypass_content_security_policy,
            page_task_tx,
            page_task_parser_boundary_injection_tx,
            resource_completion_tx,
            initial_document_loader_bootstrap,
            browser_context_runtime,
            javascript_dialog_runtime,
            renderer_document_isolate_bootstrap,
            #[cfg(feature = "devtools-protocol")]
            runtime_inspector_session_restore_snapshots,
            backend_node_registry,
            root_frame_id,
            main_document_commit,
            top_level_storage_key,
            reserved_service_worker_client_id,
            None,
        )?
        .bootstrap_default_world()
    }

    fn attach_context(
        renderer_document_isolate: RendererDocumentIsolateHandle,
        isolate: &mut v8::OwnedIsolate,
        inspector: &mut RendererInspectorIsolateBackend,
        page_inspector: &mut DocumentInspectorBinding,
        context: &v8::Global<v8::Context>,
        document_url: &Url,
        root_frame_id: Option<&str>,
    ) {
        let scope = pin!(v8::HandleScope::new(isolate));
        let scope = &mut scope.init();
        let local_context = v8::Local::new(scope, context);
        let default_context = v8::Global::new(scope.as_ref(), local_context);
        let registered_context = v8::Global::new(scope.as_ref(), local_context);
        let _scope = &mut v8::ContextScope::new(scope, local_context);
        page_inspector.attach_context(
            renderer_document_isolate,
            inspector,
            local_context,
            default_context,
            registered_context,
            document_url,
            root_frame_id,
        );
    }

    #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
    fn capture_baseline_globals_in_scope(
        scope: &mut v8::PinScope<'_, '_>,
    ) -> Result<ScriptGlobalsBaseline> {
        {
            let baseline_source = v8_string(
                scope,
                "JSON.stringify(Object.getOwnPropertyNames(globalThis))",
            )
            .ok_or_else(|| anyhow!("failed to allocate v8 baseline snapshot source string"))?;
            let baseline_script = v8::Script::compile(scope, baseline_source, None)
                .ok_or_else(|| anyhow!("v8 failed to compile baseline snapshot script"))?;
            let baseline_value =
                moli_trace::internal_script(|| crate::script_execution::execute_compiled_script(scope, baseline_script))
                    .ok_or_else(|| anyhow!("v8 failed to execute baseline snapshot script"))?;
            let baseline_json = baseline_value
                .to_string(scope)
                .ok_or_else(|| anyhow!("v8 baseline snapshot did not return a string"))?
                .to_rust_string_lossy(scope);

            serde_json::from_str(&baseline_json)
                .context("failed to deserialize baseline v8 globals")
        }
    }

    fn finish_ownership(self) -> ScriptVm {
        let Self {
            renderer_document_isolate,
            renderer_document_isolate_teardown,
            renderer_page_script_environment,
            page_default_context: context,
            bridge_ref,
            runtime_observable_context_token,
            #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
            baseline_globals,
            document_runtime,
            context_host,
            prebootstrapped_child_default_contexts,
            page_context_cancel_tx,
            post_domcontentloaded_page_task_tx,
            page_runtime_wake_tx,
            resource_owner_id,
            promise_reject_dispatch,
            page_inspector,
            storage_bucket_store,
            root_frame_id,
        } = self;
        let vm = ScriptVm {
            resource_owner_id,
            page_inspector,
            renderer_document_isolate,
            renderer_document_isolate_teardown,
            renderer_page_script_environment,
            page_default_context: context,
            page_default_bridge_ref: Some(bridge_ref),
            page_isolated_world_contexts: PageIsolatedWorldRegistry::new(),
            child_frame_realm_store: child_frame_realm::ChildFrameRealmStore::default(),
            prebootstrapped_child_default_contexts,
            child_document_modulator_store: ChildDocumentModulatorStore::default(),
            page_default_runtime_observable_context_token: runtime_observable_context_token,
            root_frame_id,
            #[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
            baseline_globals,
            document_runtime: ScriptVmDocumentRuntimeOwner::new(document_runtime),
            _context_host: context_host,
            page_context_cancel_tx,
            post_domcontentloaded_page_task_tx,
            page_runtime_wake_tx,
            queued_main_document_runtime_continuation_owner: None,
            queued_main_document_module_continuation_owner: None,
            queued_main_document_parser_module_continuation_owner: None,
            #[cfg(debug_assertions)]
            script_execution_memory: ScriptExecutionMemoryCounters::default(),
            runtime_observable_source_queue: RendererRuntimeObservableSourceQueue::default(),
            pressed_mouse_buttons: 0,
            pending_mouse_press: None,
            element_pointer_press: None,
            mouse_root_position: None,
            hovered_mouse_handle: None,
            hovered_mouse_root_to_frame: moli_layout::LayoutTransform2D::IDENTITY,
            active_touch_pointer_handle: None,
            active_touch_pointer_handles: BTreeMap::new(),
            active_touch_event_handle: None,
            active_touch_point: None,
            active_touch_points: BTreeMap::new(),
            suppress_next_keypress_after_canceled_raw_keydown: false,
            suppress_compat_mouse_events: false,
            active_scrollbar_drag: None,
            active_drag_session: None,
            promise_reject_dispatch,
            next_internal_runtime_evaluate_call_id: 1,
            #[cfg(feature = "devtools-protocol")]
            next_internal_frontend_inspector_call_id: -1,
            pending_internal_runtime_evaluates: HashMap::new(),
            #[cfg(feature = "devtools-protocol")]
            pending_inspector_runtime_evaluates: HashMap::new(),
            indexed_db_manager: None,
            storage_bucket_store,
            app_manifest_cache: None,
            #[cfg(test)]
            test_next_timeout_failure: None,
            #[cfg(test)]
            _page_task_residence_for_executor_test: None,
        };
        vm._context_host
            .borrow_mut()
            .set_storage_bucket_store(vm.storage_bucket_store.clone());
        if let Some(environment) = &vm.renderer_page_script_environment {
            environment.bind_document_host(&vm._context_host);
            vm._context_host
                .borrow_mut()
                .bind_output_journal(environment.output_journal());
            vm._context_host
                .borrow_mut()
                .bind_page_script_environment(environment);
        }
        vm._context_host.borrow_mut().publish_document_host();
        vm
    }

    pub fn finish(self) -> std::result::Result<ScriptVm, ScriptVmBootstrapError> {
        let vm = self.finish_ownership();
        vm.renderer_document_isolate
            .with_renderer_document_isolate_mut(|isolate| {
                let scope = pin!(v8::HandleScope::new(isolate));
                let scope = &mut scope.init();
                vm.retain_native_hosts_in_scope(scope);
            });
        Ok(vm)
    }

    fn finish_in_scope(self, scope: &mut v8::PinScope<'_, '_>) -> ScriptVm {
        let vm = self.finish_ownership();
        vm.retain_native_hosts_in_scope(scope);
        vm
    }
}
