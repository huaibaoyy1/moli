use super::*;

impl NavigationEngine {
    #[allow(clippy::too_many_arguments)]
    pub async fn build_inline_html_document_page_best_effort_with_inspector_session_restores_async(
        &mut self,
        cookie_store: SharedBrowserCookieStore,
        web_storage: RendererWebStorageHandles,
        indexed_db_manager: Option<WeakIndexedDbManager>,
        storage_bucket_store: Option<SharedStorageBucketStore>,
        document_url: Url,
        navigation_initiator_url: Option<Url>,
        response_body: String,
        document_start_scripts: Vec<DocumentStartScript>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_bindings: Vec<crate::page::RuntimeBindingRegistration>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_inspector_session_restore_snapshots: Vec<RendererInspectorSessionRestoreSnapshot>,
        extra_http_headers: moli_fetch::RequestHeaders,
        script_execution_disabled: bool,
        emulated_media: EmulatedMediaOverrides,
        viewport_surface: Option<ViewportSurface>,
        network_offline: bool,
        blocked_url_patterns: Vec<String>,
        fetch_subresource_interception_enabled: bool,
        fetch_subresource_interception_resource_type: Option<SubresourceResourceType>,
        root_frame_id: Option<String>,
        main_document_commit: Option<RendererMainDocumentCommit>,
    ) -> Result<BuiltDocumentPage> {
        let built = self
            .build_html_page_from_response_options_async(
                cookie_store,
                web_storage,
                indexed_db_manager,
                storage_bucket_store,
                DocumentPageLoadOptions {
                    resource_source: CommittedDocumentResourceSource::Synthetic,
                    root_frame_id,
                    main_document_commit,
                    requested_url: document_url.clone(),
                    final_url: document_url,
                    navigation_initiator_url,
                    redirected: false,
                    redirect_count: 0,
                    response_status: 200,
                    response_headers: Vec::new(),
                    response_body,
                    document_start_scripts,
                    #[cfg(any(test, feature = "devtools-protocol"))]
                    runtime_bindings,
                    #[cfg(any(test, feature = "devtools-protocol"))]
                    runtime_inspector_session_restore_snapshots,
                    extra_http_headers,
                    script_execution_disabled,
                    bypass_content_security_policy: false,
                    emulated_media,
                    viewport_surface,
                    network_offline,
                    blocked_url_patterns,
                    fetch_subresource_interception_enabled,
                    fetch_subresource_interception_resource_type,
                },
            )
            .await?;
        if built.pending_download.is_some() {
            return Err(anyhow!(
                "document page creation produced a pending download side-effect for a caller that expects a pure page"
            ));
        }
        Ok(built)
    }

    pub async fn build_inline_html_document_page_with_storage_best_effort_async(
        &mut self,
        storage: NavigationPageStorageHandles,
        document_url: Url,
        navigation_initiator_url: Option<Url>,
        response_body: String,
        document_start_scripts: Vec<DocumentStartScript>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_bindings: Vec<crate::page::RuntimeBindingRegistration>,
        extra_http_headers: moli_fetch::RequestHeaders,
        script_execution_disabled: bool,
        emulated_media: EmulatedMediaOverrides,
        viewport_surface: Option<ViewportSurface>,
        network_offline: bool,
        blocked_url_patterns: Vec<String>,
        fetch_subresource_interception_enabled: bool,
        fetch_subresource_interception_resource_type: Option<SubresourceResourceType>,
    ) -> Result<BuiltDocumentPage> {
        self.build_inline_html_document_page_with_storage_and_inspector_session_restores_best_effort_async(
            storage,
            document_url,
            navigation_initiator_url,
            response_body,
            document_start_scripts,
            #[cfg(any(test, feature = "devtools-protocol"))]
            runtime_bindings,
            #[cfg(any(test, feature = "devtools-protocol"))]
            Vec::new(),
            extra_http_headers,
            script_execution_disabled,
            emulated_media,
            viewport_surface,
            network_offline,
            blocked_url_patterns,
            fetch_subresource_interception_enabled,
            fetch_subresource_interception_resource_type,
            None,
            None,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn build_inline_html_document_page_with_storage_and_inspector_session_restores_best_effort_async(
        &mut self,
        storage: NavigationPageStorageHandles,
        document_url: Url,
        navigation_initiator_url: Option<Url>,
        response_body: String,
        document_start_scripts: Vec<DocumentStartScript>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_bindings: Vec<crate::page::RuntimeBindingRegistration>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_inspector_session_restore_snapshots: Vec<RendererInspectorSessionRestoreSnapshot>,
        extra_http_headers: moli_fetch::RequestHeaders,
        script_execution_disabled: bool,
        emulated_media: EmulatedMediaOverrides,
        viewport_surface: Option<ViewportSurface>,
        network_offline: bool,
        blocked_url_patterns: Vec<String>,
        fetch_subresource_interception_enabled: bool,
        fetch_subresource_interception_resource_type: Option<SubresourceResourceType>,
        root_frame_id: Option<String>,
        main_document_commit: Option<RendererMainDocumentCommit>,
    ) -> Result<BuiltDocumentPage> {
        let (cookie_store, web_storage, indexed_db_manager, storage_bucket_store) =
            storage.into_parts();
        self.build_inline_html_document_page_best_effort_with_inspector_session_restores_async(
            cookie_store,
            web_storage,
            indexed_db_manager,
            storage_bucket_store,
            document_url,
            navigation_initiator_url,
            response_body,
            document_start_scripts,
            #[cfg(any(test, feature = "devtools-protocol"))]
            runtime_bindings,
            #[cfg(any(test, feature = "devtools-protocol"))]
            runtime_inspector_session_restore_snapshots,
            extra_http_headers,
            script_execution_disabled,
            emulated_media,
            viewport_surface,
            network_offline,
            blocked_url_patterns,
            fetch_subresource_interception_enabled,
            fetch_subresource_interception_resource_type,
            root_frame_id,
            main_document_commit,
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn build_html_page_from_response_with_inspector_session_restores_async(
        &mut self,
        cookie_store: SharedBrowserCookieStore,
        web_storage: RendererWebStorageHandles,
        indexed_db_manager: Option<WeakIndexedDbManager>,
        storage_bucket_store: Option<SharedStorageBucketStore>,
        requested_url: Url,
        final_url: Url,
        navigation_initiator_url: Option<Url>,
        redirected: bool,
        redirect_count: usize,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: String,
        document_start_scripts: Vec<DocumentStartScript>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_bindings: Vec<crate::page::RuntimeBindingRegistration>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_inspector_session_restore_snapshots: Vec<RendererInspectorSessionRestoreSnapshot>,
        extra_http_headers: moli_fetch::RequestHeaders,
        script_execution_disabled: bool,
        bypass_content_security_policy: bool,
        emulated_media: EmulatedMediaOverrides,
        viewport_surface: Option<ViewportSurface>,
        network_offline: bool,
        blocked_url_patterns: Vec<String>,
        fetch_subresource_interception_enabled: bool,
        fetch_subresource_interception_resource_type: Option<SubresourceResourceType>,
        root_frame_id: Option<String>,
        main_document_commit: Option<RendererMainDocumentCommit>,
    ) -> Result<BuiltDocumentPage> {
        self.build_html_page_from_response_options_async(
            cookie_store,
            web_storage,
            indexed_db_manager,
            storage_bucket_store,
            DocumentPageLoadOptions {
                resource_source: CommittedDocumentResourceSource::Synthetic,
                root_frame_id,
                main_document_commit,
                requested_url,
                final_url,
                navigation_initiator_url,
                redirected,
                redirect_count,
                response_status,
                response_headers,
                response_body,
                document_start_scripts,
                #[cfg(any(test, feature = "devtools-protocol"))]
                runtime_bindings,
                #[cfg(any(test, feature = "devtools-protocol"))]
                runtime_inspector_session_restore_snapshots,
                extra_http_headers,
                script_execution_disabled,
                bypass_content_security_policy,
                emulated_media,
                viewport_surface,
                network_offline,
                blocked_url_patterns,
                fetch_subresource_interception_enabled,
                fetch_subresource_interception_resource_type,
            },
        )
        .await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn build_html_page_from_response_with_storage_and_inspector_session_restores_async(
        &mut self,
        storage: NavigationPageStorageHandles,
        requested_url: Url,
        final_url: Url,
        navigation_initiator_url: Option<Url>,
        redirected: bool,
        redirect_count: usize,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: String,
        document_start_scripts: Vec<DocumentStartScript>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_bindings: Vec<crate::page::RuntimeBindingRegistration>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_inspector_session_restore_snapshots: Vec<RendererInspectorSessionRestoreSnapshot>,
        extra_http_headers: moli_fetch::RequestHeaders,
        script_execution_disabled: bool,
        bypass_content_security_policy: bool,
        emulated_media: EmulatedMediaOverrides,
        viewport_surface: Option<ViewportSurface>,
        network_offline: bool,
        blocked_url_patterns: Vec<String>,
        fetch_subresource_interception_enabled: bool,
        fetch_subresource_interception_resource_type: Option<SubresourceResourceType>,
        root_frame_id: Option<String>,
        main_document_commit: Option<RendererMainDocumentCommit>,
    ) -> Result<BuiltDocumentPage> {
        let (cookie_store, web_storage, indexed_db_manager, storage_bucket_store) =
            storage.into_parts();
        self.build_html_page_from_response_with_inspector_session_restores_async(
            cookie_store,
            web_storage,
            indexed_db_manager,
            storage_bucket_store,
            requested_url,
            final_url,
            navigation_initiator_url,
            redirected,
            redirect_count,
            response_status,
            response_headers,
            response_body,
            document_start_scripts,
            #[cfg(any(test, feature = "devtools-protocol"))]
            runtime_bindings,
            #[cfg(any(test, feature = "devtools-protocol"))]
            runtime_inspector_session_restore_snapshots,
            extra_http_headers,
            script_execution_disabled,
            bypass_content_security_policy,
            emulated_media,
            viewport_surface,
            network_offline,
            blocked_url_patterns,
            fetch_subresource_interception_enabled,
            fetch_subresource_interception_resource_type,
            root_frame_id,
            main_document_commit,
        )
        .await
    }

    /// Fire-and-defer variant of
    /// [`Self::build_html_page_from_response_with_inspector_session_restores_async`].
    ///
    /// Performs the synchronous loader setup and enqueues the renderer command,
    /// returning a [`PendingBuiltDocumentPage`] without awaiting the renderer
    /// reply. Use this to overlap renderer-side V8/parse work with subsequent
    /// conn-side bookkeeping.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn start_build_html_page_from_response(
        &mut self,
        page_reservation: moli_renderer_v8::RendererPageReservationToken,
        cookie_store: SharedBrowserCookieStore,
        web_storage: RendererWebStorageHandles,
        indexed_db_manager: Option<WeakIndexedDbManager>,
        storage_bucket_store: Option<SharedStorageBucketStore>,
        requested_url: Url,
        final_url: Url,
        navigation_initiator_url: Option<Url>,
        redirected: bool,
        redirect_count: usize,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: String,
        document_start_scripts: Vec<DocumentStartScript>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_bindings: Vec<crate::page::RuntimeBindingRegistration>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_inspector_session_restore_snapshots: Vec<RendererInspectorSessionRestoreSnapshot>,
        extra_http_headers: moli_fetch::RequestHeaders,
        network_offline: bool,
        blocked_url_patterns: Vec<String>,
        fetch_subresource_interception_enabled: bool,
        fetch_subresource_interception_resource_type: Option<SubresourceResourceType>,
        root_frame_id: Option<String>,
        top_level_storage_key: Option<moli_storage_key::MoliStorageKey>,
        main_document_commit: Option<RendererMainDocumentCommit>,
        document_settings: moli_page_types::DocumentSettings,
    ) -> Result<PendingBuiltDocumentPage> {
        let loader = self.ensure_resource_request_client(cookie_store)?;
        loader.set_extra_http_headers(&extra_http_headers);
        loader.set_network_offline(network_offline);
        loader.set_blocked_url_patterns(&blocked_url_patterns);
        let pending = self.js_runtime.start_create_html_page_from_response(
            page_reservation,
            requested_url,
            final_url,
            navigation_initiator_url,
            redirected,
            redirect_count,
            response_status,
            response_headers,
            &loader,
            web_storage,
            response_body,
            top_level_storage_key,
            moli_renderer_v8::RendererTopLevelNavigationDispatch::DelegateToBrowser,
            moli_renderer_v8::RendererDocumentOptions {
                indexed_db_manager,
                storage_bucket_store,
                document_start_scripts,
                #[cfg(any(test, feature = "devtools-protocol"))]
                runtime_bindings,
                extra_http_headers,
                document_settings,
                network_offline,
                blocked_url_patterns,
                fetch_subresource_interception_enabled,
                fetch_subresource_interception_resource_type,
                #[cfg(any(test, feature = "devtools-protocol"))]
                runtime_inspector_session_restore_snapshots,
                root_frame_id,
                main_document_commit,
            },
        )?;
        Ok(PendingBuiltDocumentPage { pending })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn start_build_html_page_from_response_with_storage_and_inspector_session_restores(
        &mut self,
        page_reservation: moli_renderer_v8::RendererPageReservationToken,
        storage: NavigationPageStorageHandles,
        requested_url: Url,
        final_url: Url,
        navigation_initiator_url: Option<Url>,
        redirected: bool,
        redirect_count: usize,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: String,
        document_start_scripts: Vec<DocumentStartScript>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_bindings: Vec<crate::page::RuntimeBindingRegistration>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_inspector_session_restore_snapshots: Vec<RendererInspectorSessionRestoreSnapshot>,
        extra_http_headers: moli_fetch::RequestHeaders,
        network_offline: bool,
        blocked_url_patterns: Vec<String>,
        fetch_subresource_interception_enabled: bool,
        fetch_subresource_interception_resource_type: Option<SubresourceResourceType>,
        root_frame_id: Option<String>,
        top_level_storage_key: Option<moli_storage_key::MoliStorageKey>,
        main_document_commit: Option<RendererMainDocumentCommit>,
        document_settings: moli_page_types::DocumentSettings,
    ) -> Result<PendingBuiltDocumentPage> {
        let (cookie_store, web_storage, indexed_db_manager, storage_bucket_store) =
            storage.into_parts();
        self.start_build_html_page_from_response(
            page_reservation,
            cookie_store,
            web_storage,
            indexed_db_manager,
            storage_bucket_store,
            requested_url,
            final_url,
            navigation_initiator_url,
            redirected,
            redirect_count,
            response_status,
            response_headers,
            response_body,
            document_start_scripts,
            #[cfg(any(test, feature = "devtools-protocol"))]
            runtime_bindings,
            #[cfg(any(test, feature = "devtools-protocol"))]
            runtime_inspector_session_restore_snapshots,
            extra_http_headers,
            network_offline,
            blocked_url_patterns,
            fetch_subresource_interception_enabled,
            fetch_subresource_interception_resource_type,
            root_frame_id,
            top_level_storage_key,
            main_document_commit,
            document_settings,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) async fn prepare_streaming_raw_page_from_external_body_async(
        &mut self,
        page_reservation: impl Into<moli_renderer_v8::RendererDocumentPreparationTarget>,
        cookie_store: SharedBrowserCookieStore,
        web_storage: RendererWebStorageHandles,
        indexed_db_manager: Option<WeakIndexedDbManager>,
        storage_bucket_store: Option<SharedStorageBucketStore>,
        requested_url: Url,
        final_url: Url,
        navigation_initiator_url: Option<Url>,
        redirected: bool,
        redirect_count: usize,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        raw_body: ExternalRawDocumentBodyStream,
        document_start_scripts: Vec<DocumentStartScript>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_bindings: Vec<crate::page::RuntimeBindingRegistration>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_inspector_session_restore_snapshots: Vec<RendererInspectorSessionRestoreSnapshot>,
        extra_http_headers: moli_fetch::RequestHeaders,
        script_execution_disabled: bool,
        bypass_content_security_policy: bool,
        emulated_media: EmulatedMediaOverrides,
        viewport_surface: Option<ViewportSurface>,
        network_offline: bool,
        blocked_url_patterns: Vec<String>,
        fetch_subresource_interception_enabled: bool,
        fetch_subresource_interception_resource_type: Option<SubresourceResourceType>,
        stage: PageVmInitStage,
        reply_boundary: moli_renderer_v8::RendererReplyBoundary,
        root_frame_id: Option<String>,
        resource_source: CommittedDocumentResourceSource,
        reserved_service_worker_client: Option<RendererReservedServiceWorkerClient>,
        main_document_commit: Option<RendererMainDocumentCommit>,
    ) -> Result<PreparedDocumentPage> {
        let loader = self.resource_request_client_for_committed_document(
            cookie_store,
            &final_url,
            resource_source,
        )?;
        loader.set_extra_http_headers(&extra_http_headers);
        loader.set_network_offline(network_offline);
        loader.set_blocked_url_patterns(&blocked_url_patterns);
        let prepared = self
            .js_runtime
            .prepare_streaming_raw_document_from_external_body(
                page_reservation,
                requested_url,
                final_url,
                navigation_initiator_url,
                redirected,
                redirect_count,
                Vec::new(),
                response_status,
                response_headers,
                &loader,
                web_storage,
                raw_body,
                false,
                stage,
                reply_boundary,
                moli_renderer_v8::RendererTopLevelNavigationDispatch::DelegateToBrowser,
                moli_renderer_v8::RendererNavigationReplyPolicy::ReturnWithPendingNavigation,
                reserved_service_worker_client,
                None,
                moli_renderer_v8::RendererDocumentOptions {
                    indexed_db_manager,
                    storage_bucket_store,
                    document_start_scripts,
                    #[cfg(any(test, feature = "devtools-protocol"))]
                    runtime_bindings,
                    extra_http_headers,
                    document_settings: moli_page_types::DocumentSettings {
                        script_execution_disabled,
                        scrollbars_hidden: self.emulated_scrollbars_hidden,
                        bypass_content_security_policy,
                        emulated_media,
                        viewport_surface,
                        document_activity: self.document_activity,
                        ..Default::default()
                    },
                    network_offline,
                    blocked_url_patterns,
                    fetch_subresource_interception_enabled,
                    fetch_subresource_interception_resource_type,
                    #[cfg(any(test, feature = "devtools-protocol"))]
                    runtime_inspector_session_restore_snapshots,
                    root_frame_id,
                    main_document_commit,
                },
            )
            .await
            .context("failed to prepare streaming raw page")?;
        Ok(PreparedDocumentPage { prepared })
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn prepare_streaming_raw_page_from_external_body_with_storage_and_inspector_session_restores_async(
        &mut self,
        page_reservation: impl Into<moli_renderer_v8::RendererDocumentPreparationTarget>,
        storage: NavigationPageStorageHandles,
        requested_url: Url,
        final_url: Url,
        navigation_initiator_url: Option<Url>,
        redirected: bool,
        redirect_count: usize,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        raw_body: ExternalRawDocumentBodyStream,
        document_start_scripts: Vec<DocumentStartScript>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_bindings: Vec<crate::page::RuntimeBindingRegistration>,
        #[cfg(any(test, feature = "devtools-protocol"))]
        runtime_inspector_session_restore_snapshots: Vec<RendererInspectorSessionRestoreSnapshot>,
        extra_http_headers: moli_fetch::RequestHeaders,
        script_execution_disabled: bool,
        bypass_content_security_policy: bool,
        emulated_media: EmulatedMediaOverrides,
        viewport_surface: Option<ViewportSurface>,
        network_offline: bool,
        blocked_url_patterns: Vec<String>,
        fetch_subresource_interception_enabled: bool,
        fetch_subresource_interception_resource_type: Option<SubresourceResourceType>,
        stage: PageVmInitStage,
        reply_boundary: moli_renderer_v8::RendererReplyBoundary,
        root_frame_id: Option<String>,
        resource_source: CommittedDocumentResourceSource,
        reserved_service_worker_client: Option<RendererReservedServiceWorkerClient>,
        main_document_commit: Option<RendererMainDocumentCommit>,
    ) -> Result<PreparedDocumentPage> {
        let (cookie_store, web_storage, indexed_db_manager, storage_bucket_store) =
            storage.into_parts();
        self.prepare_streaming_raw_page_from_external_body_async(
            page_reservation,
            cookie_store,
            web_storage,
            indexed_db_manager,
            storage_bucket_store,
            requested_url,
            final_url,
            navigation_initiator_url,
            redirected,
            redirect_count,
            response_status,
            response_headers,
            raw_body,
            document_start_scripts,
            #[cfg(any(test, feature = "devtools-protocol"))]
            runtime_bindings,
            #[cfg(any(test, feature = "devtools-protocol"))]
            runtime_inspector_session_restore_snapshots,
            extra_http_headers,
            script_execution_disabled,
            bypass_content_security_policy,
            emulated_media,
            viewport_surface,
            network_offline,
            blocked_url_patterns,
            fetch_subresource_interception_enabled,
            fetch_subresource_interception_resource_type,
            stage,
            reply_boundary,
            root_frame_id,
            resource_source,
            reserved_service_worker_client,
            main_document_commit,
        )
        .await
    }

    pub(super) async fn build_html_page_from_response_options_async(
        &mut self,
        cookie_store: SharedBrowserCookieStore,
        web_storage: RendererWebStorageHandles,
        indexed_db_manager: Option<WeakIndexedDbManager>,
        storage_bucket_store: Option<SharedStorageBucketStore>,
        options: DocumentPageLoadOptions,
    ) -> Result<BuiltDocumentPage> {
        let loader = self.resource_request_client_for_committed_document(
            cookie_store,
            &options.final_url,
            options.resource_source.clone(),
        )?;
        loader.set_extra_http_headers(&options.extra_http_headers);
        loader.set_network_offline(options.network_offline);
        loader.set_blocked_url_patterns(&options.blocked_url_patterns);
        let (
            handle,
            page_state,
            page_creation_diagnostics,
            page_creation_artifacts,
            pending_download,
        ) = self
            .js_runtime
            .create_html_page_from_response(
                options.requested_url.clone(),
                options.final_url,
                options.navigation_initiator_url,
                options.redirected,
                options.redirect_count,
                options.response_status,
                options.response_headers,
                &loader,
                web_storage,
                options.response_body,
                moli_renderer_v8::RendererDocumentOptions {
                    indexed_db_manager,
                    storage_bucket_store,
                    document_start_scripts: options.document_start_scripts,
                    #[cfg(any(test, feature = "devtools-protocol"))]
                    runtime_bindings: options.runtime_bindings,
                    extra_http_headers: options.extra_http_headers,
                    document_settings: moli_page_types::DocumentSettings {
                        script_execution_disabled: options.script_execution_disabled,
                        scrollbars_hidden: self.emulated_scrollbars_hidden,
                        bypass_content_security_policy: options.bypass_content_security_policy,
                        emulated_media: options.emulated_media,
                        viewport_surface: options.viewport_surface,
                        document_activity: self.document_activity,
                        ..Default::default()
                    },
                    network_offline: options.network_offline,
                    blocked_url_patterns: options.blocked_url_patterns,
                    fetch_subresource_interception_enabled: options
                        .fetch_subresource_interception_enabled,
                    fetch_subresource_interception_resource_type: options
                        .fetch_subresource_interception_resource_type,
                    #[cfg(any(test, feature = "devtools-protocol"))]
                    runtime_inspector_session_restore_snapshots: options
                        .runtime_inspector_session_restore_snapshots,
                    root_frame_id: options.root_frame_id,
                    main_document_commit: options.main_document_commit,
                },
            )
            .await
            .context("failed to build html page")?;
        let mut page = Page::from_attached_handle(handle, page_state);
        page.attach_browser_context_runtime(self.browser_context_runtime());
        Ok(BuiltDocumentPage {
            page,
            page_creation_diagnostics,
            page_creation_artifacts,
            pending_download,
        })
    }

    pub(super) fn start_page_child_frame_lifecycle_work_best_effort(
        &mut self,
        cookie_store: SharedBrowserCookieStore,
        page: &Page,
        timeout: std::time::Duration,
    ) -> Result<PendingPageCommand> {
        let loader = self.ensure_resource_request_client_clone(cookie_store)?;
        page.start_complete_child_frame_lifecycle_work_best_effort(&loader, timeout)
    }

    pub fn start_page_child_frame_lifecycle_work_with_storage_best_effort(
        &mut self,
        storage: NavigationResourceStorageHandles,
        page: &Page,
        timeout: std::time::Duration,
    ) -> Result<PendingPageCommand> {
        self.start_page_child_frame_lifecycle_work_best_effort(
            storage.into_cookie_store(),
            page,
            timeout,
        )
    }

    pub fn complete_page_child_frame_lifecycle_work_best_effort(
        &mut self,
        page: &mut Page,
        completion: CompletedPageCommand,
    ) -> Result<(bool, moli_renderer_v8::RendererCommandTurnOutput)> {
        page.finish_complete_child_frame_lifecycle_work_best_effort_command_turn(completion)
    }

}

