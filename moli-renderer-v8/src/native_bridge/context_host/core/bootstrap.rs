impl JsContextHost {
    pub(crate) fn new(
        runtime: &mut DocumentRuntime,
        mut frame_owner_store: FrameOwnerStore,
        bindings: NativeBridgeBindings,
        backend_node_registry: SharedRendererBackendNodeRegistry,
        #[cfg(feature = "devtools-protocol")]
        dom_debugger_pause_scheduler: crate::script_vm::RendererDomDebuggerPauseScheduler,
        resource_completion_tx: RendererResourceCompletionSender,
        top_level_navigation_handoff_tx: crate::page_task_queue::RendererTopLevelNavigationHandoffSender,
        service_worker_task_tx: crate::page_task_queue::RendererPageServiceWorkerTaskSender,
        browser_context_runtime: RendererBrowserContextRuntime,
        javascript_dialog_runtime: crate::runtime::RendererJavaScriptDialogRuntime,
        page_context_cancel_rx: RendererPageContextCancelReceiver,
        top_level_storage_key: Option<moli_storage_key::MoliStorageKey>,
        reserved_service_worker_client_id: Option<ServiceWorkerClientId>,
    ) -> Self {
        let message_port_registry = browser_context_runtime.message_port_registry();
        let broadcast_channel_registry = browser_context_runtime.broadcast_channel_registry();
        let shared_worker_client_owner_id =
            browser_context_runtime.next_shared_worker_client_owner_id();
        let javascript_dialog_handler_enabled =
            browser_context_runtime.javascript_dialog_handler_enabled();
        let document_url = runtime.document_url().clone();
        let main_document_owner = frame_owner_store
            .current_main_document_task_owner()
            .expect("main frame owner must exist before client projection");
        assert_eq!(
            runtime.main_frame_document_task_owner(),
            Some(main_document_owner),
            "DocumentRuntime and FrameOwnerStore must admit the same main Document"
        );
        let service_worker_storage_key = top_level_storage_key
            .as_ref()
            .map(moli_storage_key::MoliStorageKey::serialized_storage_key)
            .unwrap_or_else(|| {
                super::service_workers::service_worker_first_party_storage_key(&document_url)
            });
        let service_worker_client_id = Self::register_main_service_worker_client(
            &browser_context_runtime,
            document_url,
            service_worker_storage_key,
            main_document_owner,
            service_worker_task_tx.clone(),
            reserved_service_worker_client_id,
        );
        assert!(
            frame_owner_store
                .set_current_main_service_worker_client_id(Some(service_worker_client_id,)),
            "main service worker client projection requires a current owner"
        );
        let visual_resource_generation =
            super::visual_resource_generation::VisualResourceGeneration::default();
        let mut host = Self {
            session_histories: Default::default(),
            pending_history_traversal_admissions: Default::default(),
            runtime: runtime as *mut DocumentRuntime,
            layout_policy: moli_page_types::LayoutPolicy::default(),
            rendering: Default::default(),
            uncomputed_styles: Default::default(),
            scrollbars_hidden: false,
            document_layout_state: RefCell::new(super::layout_state::DocumentLayoutState::default()),
            layout_pass_active: Cell::new(false),
            completed_layout_pass_count: Cell::new(0),
            completed_layout_pass_time: Cell::new(std::time::Duration::ZERO),
            last_layout_pass_metrics: Cell::new(None),
            layout_snapshot_cache_hits: Cell::new(0),
            layout_snapshot_cache_misses: Cell::new(0),
            layout_snapshot_cache_publishes: Cell::new(0),
            style_viewport_generation: Cell::new(0),
            root_document_lifecycle: None,
            output_journal: None,
            page_context_resources_closed: false,
            context_host_lifecycle: Rc::new(Cell::new(crate::util::ContextHostLifecycle::Active)),
            deferred_context_host_release_queue: Default::default(),
            retained_document_runtime: None,
            published_document_host: false,
            page_default_context: None,
            v8_finalizers: crate::v8_finalizer::V8FinalizerRegistry::default(),
            bridge: NativeDomBridge::new(bindings),
            dom_agent_state: crate::runtime::RendererDomAgentState::new(
                backend_node_registry.clone(),
            ),
            backend_node_registry,
            #[cfg(feature = "devtools-protocol")]
            dom_debugger_state: super::dom_debugger::DomDebuggerState::new(
                dom_debugger_pause_scheduler,
            ),
            #[cfg(test)]
            bridge_ref_count: std::rc::Rc::new(std::cell::Cell::new(0)),
            range_record_registry: range_records::RangeRecordRegistry::new(),
            selection_record_registry: selection_records::SelectionRecordRegistry::new(),
            custom_elements: CustomElementStore::default(),
            custom_element_reactions: CustomElementReactionCoordinator::default(),
            child_custom_elements: HashMap::new(),
            scoped_custom_elements: HashMap::new(),
            parser_defined_autonomous_custom_elements: VecDeque::new(),
            parser_custom_element_handoff_replacements: HashMap::new(),
            scoped_custom_element_registry_wrappers: HashMap::new(),
            custom_element_registry_associations: LinkedHashMap::new(),
            next_scoped_custom_elements_registry_id: 1,
            observers: ObserverStore::default(),
            text_codecs: TextCodecStore::default(),
            child_browsing_contexts: IndexMap::new(),
            frame_owner_store,
            frame_parser_classic_scripts: FrameParserClassicScriptRunnerStore::default(),
            frame_parser_deferred_script_order: FrameParserDeferredScriptOrderStore::default(),
            frame_document_blocking_stylesheets: FrameDocumentBlockingStylesheetStore::default(),
            child_document_script_schedulers: FrameDocumentScriptSchedulerStore::default(),
            child_document_parsers: ChildDocumentParserStore::default(),
            child_window_proxy_records: ChildWindowProxyRecords::default(),
            child_default_context_bootstrap: None,
            #[cfg(test)]
            force_child_default_context_preflight_failure: false,
            child_browsing_context_document_handles: HashMap::new(),
            document_domain_override: None,
            next_child_browsing_context_id: 1,
            next_child_document_load_id: 0,
            next_child_classic_script_load_id: 0,
            pending_child_document_navigations: HashMap::new(),
            document_resource_loaders: DocumentResourceLoaderRegistry::default(),
            web_storage_store: new_shared_web_storage_store(),
            session_storage_store: new_shared_web_storage_store(),
            indexed_db_manager: None,
            storage_bucket_store: new_shared_storage_bucket_store(),
            stored_document_start_scripts: Vec::new(),
            #[cfg(feature = "devtools-protocol")]
            stored_runtime_bindings: Vec::new(),
            app_manifest_link_change_epoch: 0,
            extra_http_headers: Default::default(),
            permission_overrides: Vec::new(),
            idle_override: None,
            protocol_user_gesture_activation_depth: 0,
            user_activation_sticky: false,
            user_activation_transient_until: None,
            current_input_event: None,
            webdriver_bidi_file_prompt_handler_stack: Vec::new(),
            emulated_media: crate::protocol_types::EmulatedMediaOverrides::default(),
            viewport_surface: None,
            document_activity: moli_page_types::DocumentActivity::default(),
            initial_empty_main_document: false,
            subframe_loading_disabled_documents: Rc::default(),
            wpt_extensions_enabled: false,
            network_offline: false,
            navigator_overrides: Default::default(),
            geolocation_objects: Vec::new(),
            blocked_url_patterns: Vec::new(),
            service_worker_client_id,
            service_worker_control: None,
            next_service_worker_request_id: 1,
            pending_service_worker_registers: HashMap::new(),
            pending_service_worker_unregisters: HashMap::new(),
            pending_service_worker_ready: HashMap::new(),
            service_worker_registration_watchers: Vec::new(),
            service_worker_lifecycle_watched_scopes: HashSet::new(),
            service_worker_popup_clients: HashMap::new(),
            pending_service_worker_clients_open_window_popups: HashMap::new(),
            pending_window_messages: VecDeque::new(),
            next_window_message_task_id:
                crate::page_task_queue::RendererPageWindowMessageTaskId::from_raw(1),
            indexed_db_context_tasks: IndexedDbContextState::default(),
            window_execution_contexts: HashMap::new(),
            current_window_message_source: None,
            pending_active_child_window_restore: None,
            pending_active_lightweight_popup_restore: None,
            pending_child_subresource_request_scope_pop: false,
            pending_text_control_change_commit: None,
            directory_reader_callbacks:
                super::directory_reader_callbacks::DirectoryReaderCallbackState::default(),
            misc_platform_api_tasks:
                super::misc_platform_api_tasks::MiscPlatformApiTaskState::default(),
            file_entry_file_callbacks:
                super::file_entry_file_callbacks::FileEntryFileCallbackState::default(),
            user_interaction_tasks:
                super::user_interaction_tasks::UserInteractionTaskState::default(),
            pending_image_load_events: HashMap::new(),
            next_image_load_event_id: 1,
            pending_media_load_sequences: HashMap::new(),
            next_media_load_sequence_id: 1,
            pending_text_track_load_sequences: HashMap::new(),
            next_text_track_load_sequence_id: 1,
            pending_media_text_track_gates: HashMap::new(),
            active_pointer_capture_ids: HashSet::new(),
            pending_pointer_capture_targets: HashMap::new(),
            pointer_capture_targets: HashMap::new(),
            lazy_media_load_candidates: HashSet::new(),
            canvas_resources: super::canvas_resources::CanvasResourceStore::new(
                visual_resource_generation.clone(),
            ),
            image_resources: super::image_resources::ImageResourceStore::new(
                visual_resource_generation,
            ),
            next_image_decode_id: 1,
            pending_image_decode_requests: HashMap::new(),
            resource_timing_buffers: SharedResourceTimingBufferRegistry::new(),
            next_webcrypto_task_id: crate::page_task_queue::RendererPageWebCryptoTaskId::first(),
            pending_webcrypto_tasks: HashMap::new(),
            opfs_owner_state: None,
            history_queue: HistoryQueueState::default(),
            rendering_updates: super::rendering_updates::RenderingUpdateState::default(),
            scroll_observable_effect_batch:
                super::interaction_batch::ScrollObservableEffectBatchState::default(),
            view_transition_updates:
                super::view_transition_updates::ViewTransitionUpdateState::default(),
            media_element_events: super::media_element_events::MediaElementEventState::default(),
            element_toggle_events: super::element_toggle_events::ElementToggleEventState::default(),
            text_track_default_modes:
                super::text_track_default_modes::TextTrackDefaultModeState::default(),
            child_document_script_ready_tasks:
                super::document_script_ready_inputs::ChildDocumentScriptReadyTaskLedger::default(),
            pending_child_external_classic_document_scripts: HashMap::new(),
            pending_child_modulepreload_work_awaiting_realm: VecDeque::new(),
            active_child_browsing_context_host_loads: Vec::new(),
            character_data_utf16_overrides: HashMap::new(),
            child_meta_refresh_navigations: HashMap::new(),
            disconnected_shadow_roots: HashSet::new(),
            live_stylesheets: crate::live_stylesheet::LiveStylesheetRegistry::default(),
            style_engine: MoliStyleEngine::new_with_author_styles_disabled(
                runtime.author_styles_disabled(),
            ),
            inline_style_declarations: HashMap::new(),
            css_module_texts_by_url: HashMap::new(),
            css_module_failed_urls: HashSet::new(),
            popover_focus_restore_targets: HashMap::new(),
            pending_slotchange_slots: Vec::new(),
            deferred_slotchange_slots: Vec::new(),
            slotchange_flush_scheduled: false,
            mutation_observer_delivery_depth: 0,
            #[cfg(test)]
            pending_child_frame_tree_events: Vec::new(),
            #[cfg(test)]
            completed_child_browsing_context_loads: Vec::new(),
            #[cfg(test)]
            completed_child_document_networks: Vec::new(),
            active_child_subresource_request_scopes: Vec::new(),
            child_window_event_listeners: HashMap::new(),
            script_animation_styles: Default::default(),
            child_body_handlers_resolved: Default::default(),
            next_child_window_event_registration_id: 0,
            event_callbacks: Default::default(),
            browser_context_runtime,
            browsing_context_name: Default::default(),
            auxiliary_window: None,
            page_script_environment: None,
            top_level_navigation_handoff_tx,
            service_worker_task_tx,
            message_port_registry,
            message_port_wrappers: HashMap::new(),
            broadcast_channel_registry,
            shared_worker_client_owner_id,
            child_shared_worker_client_owner_ids: HashMap::new(),
            shared_worker_clients: SharedWorkerClientEndpointOwner::default(),
            top_level_storage_key,
            web_storage_opaque_context_nonce: None,
            child_web_storage_opaque_context_nonces: HashMap::new(),
            broadcast_channel_wrappers: HashMap::new(),
            form_past_named_items: HashMap::new(),
            constructing_form_data_forms: Vec::new(),
            active_form_submission_forms: Vec::new(),
            pending_form_submission_child_targets: HashMap::new(),
            active_image_submitter_coordinate: None,
            current_inline_script_stack: Vec::new(),
            compiled_string_provenance: Vec::new(),
            active_runtime_command_cause: None,
            active_inspector_dispatch: false,
            pending_top_level_navigation: None,
            ordinary_page_turn_navigation_handoff_active: false,
            next_navigation_attempt_id: 1,
            active_navigation_attempts: HashMap::new(),
            navigation_lifecycle_trace: VecDeque::new(),
            command_turn_output: None,
            #[cfg(feature = "devtools-protocol")]
            runtime_binding_execution_context_owners: HashMap::new(),
            window_execution_context_realms: Default::default(),
            #[cfg(test)]
            #[cfg(feature = "devtools-protocol")]
            pending_runtime_binding_calls: Vec::new(),
            next_runtime_observable_context_token: super::RuntimeObservableContextToken::first(),
            pending_runtime_observable_console_source_events: Vec::new(),
            #[cfg(test)]
            pending_file_chooser_activations: Vec::new(),
            #[cfg(test)]
            pending_download_activations: Vec::new(),
            #[cfg(test)]
            pending_popup_activations: Vec::new(),
            next_lightweight_popup_local_window_id: 1,
            next_lightweight_popup_document_id: 1,
            next_lightweight_popup_document_load_id: 0,
            next_lightweight_popup_classic_script_load_id: 0,
            lightweight_popup_browsing_contexts: HashMap::new(),
            lightweight_popup_document_handles: HashMap::new(),
            pending_lightweight_popup_document_loads: HashMap::new(),
            pending_lightweight_popup_classic_script_loads: HashMap::new(),
            #[cfg(test)]
            pending_javascript_dialogs: Vec::new(),
            javascript_dialog_runtime,
            next_javascript_dialog_id: 1,
            javascript_dialog_handler_enabled,
            pending_network_output: Vec::new(),
            focus_change_epoch: 0,
            next_subresource_network_request_handle: 1,
            subresource_activity_epoch: 0,
            subresource_last_activity_at: std::time::Instant::now(),
            fetch_subresource_interception_enabled: false,
            fetch_subresource_interception_resource_type: None,
            active_subresource_requests: 0,
            next_pending_subresource_fetch_id: 0,
            pending_subresource_fetches: HashMap::new(),
            pending_subresource_auths: HashMap::new(),
            pending_subresource_responses: HashMap::new(),
            pending_websocket_responses: HashMap::new(),
            #[cfg(test)]
            pending_subresource_fetch_infos: Vec::new(),
            running_subresource_fetches: HashMap::new(),
            streaming_subresource_fetches: HashMap::new(),
            in_flight_worker_subresource_fetches: HashMap::new(),
            #[cfg(test)]
            pending_subresource_continue_events: Vec::new(),
            pending_network_body_sources: HashMap::new(),
            pending_network_body_clones: HashMap::new(),
            page_task_capabilities: std::cell::OnceCell::new(),
            resource_scheduler: RendererResourceScheduler::new(resource_completion_tx.clone()),
            resource_completion_tx,
            next_worker_id: 1,
            workers: HashMap::new(),
            next_websocket_id: 1,
            websockets: HashMap::new(),
            page_context_cancel_rx,
            layout_metric_trace: RefCell::default(),
            layout_rect_cache: RefCell::default(),
            layout_flow_top_cache: RefCell::default(),
            layout_mock_rendered_element_cache: RefCell::default(),
            layout_preceding_flow_count_cache: RefCell::default(),
            layout_flow_prefix_cursor_cache: RefCell::default(),
            #[cfg(test)]
            layout_flow_subtree_node_visits: Cell::new(0),
            #[cfg(test)]
            style_world_update_materializations: Cell::new(0),
            #[cfg(test)]
            style_world_full_snapshots: Cell::new(0),
            #[cfg(test)]
            style_world_document_scope_materializations: Cell::new(0),
            #[cfg(test)]
            style_world_shadow_scope_materializations: Cell::new(0),
            #[cfg(test)]
            stylo_computed_style_property_reads: Cell::new(0),
            #[cfg(test)]
            style_observation_environment_resolutions: Cell::new(0),
        };
        host.initialize_style_element_sources_for_document(host.document_handle());
        host
    }

    pub(crate) fn set_root_document_lifecycle(
        &mut self,
        lifecycle: RendererDocumentLifecycleJournalHandle,
    ) {
        self.root_document_lifecycle = Some(lifecycle);
    }

    /// Returns the exact root Document that owns Page-scoped protocol
    /// handoffs produced by this host.
    ///
    /// Production PageVm instances and ordinary standalone integration
    /// fixtures install a journal before JavaScript can produce browser-owner
    /// work. Only tests that explicitly exercise the no-Page fallback omit it.
    pub(crate) fn root_document_lifecycle_identity(
        &self,
    ) -> Option<crate::runtime::RendererDocumentLifecycleIdentity> {
        self.root_document_lifecycle
            .as_ref()
            .map(RendererDocumentLifecycleJournalHandle::identity)
    }

    pub(crate) fn open_root_document(scope: &mut v8::PinScope<'_, '_>, host_ptr: *mut Self) {
        let (owner, descendant_count_before, document) = {
            let host = unsafe { &*host_ptr };
            (
                host.current_main_document_task_owner(),
                host.child_browsing_contexts.len(),
                host.document_handle(),
            )
        };
        Self::drop_child_browsing_context_subtree_with_window_realm(scope, host_ptr, document);
        if unsafe { &*host_ptr }.current_main_document_task_owner() == owner {
            unsafe { &mut *host_ptr }.commit_root_document_open(scope, descendant_count_before);
        }
    }

    fn commit_root_document_open(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        descendant_count_before: usize,
    ) {
        let retired_document_handle = self.document_handle();
        let _retired_image_event_count =
            self.retire_image_state_for_document(retired_document_handle);
        let _retired_media_load_count =
            self.cancel_pending_media_loads_for_document(retired_document_handle);
        let _retired_text_track_load_count =
            self.cancel_pending_text_track_loads_for_document(retired_document_handle);
        let _retired_stylesheet_subresource_count = self
            .current_main_document_task_owner()
            .map(|owner| self.cancel_stylesheet_subresource_fetches_for_document_owner(owner))
            .unwrap_or_default();
        {
            let runtime: &mut DocumentRuntime = self;
            runtime.open_document();
        }
        let _retired_descendant_count =
            descendant_count_before.saturating_sub(self.child_browsing_contexts.len());
        let document_handle = self.document_handle();
        let document_url = self.document_url().clone();
        let document_base_url = self.document_base_url_for_handle(document_handle);
        let transition = self
            .frame_owner_store
            .replace_main_document(document_handle, document_url, document_base_url)
            .expect("main document owner must exist before document.open() replacement");
        {
            let runtime: &mut DocumentRuntime = self;
            let main_runtime_route_bound =
                runtime.commit_main_document_open(transition.current_owner());
            assert_eq!(
                main_runtime_route_bound,
                runtime.has_main_document_runtime_route(),
                "document.open() must replace every main Document task capability"
            );
            runtime.start_root_document_parser_stream();
        }
        self.dom_agent_state
            .reset_for_document_replacement(transition.current_owner().document_id);
        self.replace_main_document_resource_loader(transition);
        let rebound_meta_refresh = {
            let runtime: &mut DocumentRuntime = self;
            runtime.rebind_top_level_meta_refresh_after_document_open(transition.current_owner())
        };
        if let Some(scheduled) = rebound_meta_refresh {
            let owner = scheduled.owner;
            let url = scheduled.navigation.url.clone();
            let delay_ms = scheduled.navigation.delay_ms;
            let (task, ready_at) = scheduled.into_internal_loading_task();
            tracing::debug!(
                ?owner,
                %url,
                delay_ms,
                ?ready_at,
                "rebound active top-level meta refresh across document.open()"
            );
            if self
                .page_internal_loading_sender()
                .schedule_at(task, ready_at)
                .is_err()
            {
                tracing::debug!("dropped rebound meta refresh because its Page source closed");
            }
        }
        #[cfg(feature = "devtools-protocol")]
        let runtime_binding_transition = self.rebind_runtime_binding_document_owner(
            transition.retired_owner(),
            transition.current_owner(),
        );
        let _image_decode_retirement =
            self.retire_image_decode_requests_for_document_owner(scope, transition.retired_owner());
        self.apply_main_service_worker_document_owner_transition(transition);
        self.update_main_service_worker_client_after_document_replacement(transition);
        #[cfg(feature = "devtools-protocol")]
        tracing::debug!(
            retired_owner = ?transition.retired_owner(),
            current_owner = ?transition.current_owner(),
            retired_descendant_count = _retired_descendant_count,
            retired_image_event_count = _retired_image_event_count,
            retired_media_load_count = _retired_media_load_count,
            retired_text_track_load_count = _retired_text_track_load_count,
            retired_stylesheet_subresource_count = _retired_stylesheet_subresource_count,
            retired_runtime_binding_context_count = runtime_binding_transition
                .retired_execution_context_count(),
            rebound_runtime_binding_context_count = runtime_binding_transition
                .rebound_execution_context_count(),
            rejected_image_decode_count = _image_decode_retirement.rejected_count(),
            dropped_image_decode_context_count = _image_decode_retirement.dropped_context_count(),
            "applied main document replacement owner transaction"
        );
        self.inline_style_declarations.clear();
        self.style_engine
            .clear_for_document_replacement(document_handle);
        if let Some(lifecycle) = &self.root_document_lifecycle {
            lifecycle.did_open_document();
        }
    }
}
