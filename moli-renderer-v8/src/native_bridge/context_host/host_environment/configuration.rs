impl JsContextHost {

    /// Registers the exact resource authority of the initial committed main
    /// Document.
    pub(crate) fn register_main_document_resource_loader(
        &mut self,
        loader: &DocumentResourceLoader,
    ) {
        let loader = loader.clone();
        self.apply_page_network_policy_to_document_loader(&loader);
        let owner = self
            .current_main_document_task_owner()
            .expect("main Document must have an owner before its resource loader is installed");
        let owner = crate::native_bridge::WindowDocumentOwner::Frame(owner);
        self.document_resource_loaders.register(owner, loader);
        unsafe { &mut *self.runtime }
            .bind_document_resource_loader(self.document_resource_loaders.clone(), owner);
    }

    /// Replaces only the transport view of the already-registered main
    /// Document authority.
    pub(crate) fn replace_main_document_resource_transport(
        &mut self,
        loader: &DocumentResourceLoader,
    ) {
        let loader = loader.clone();
        self.apply_page_network_policy_to_document_loader(&loader);
        let owner = self
            .current_main_document_task_owner()
            .expect("main Document must retain an owner while replacing its resource transport");
        self.document_resource_loaders.replace_transport_view(
            crate::native_bridge::WindowDocumentOwner::Frame(owner),
            loader,
        );
    }

    /// Installs the storage-partition and browsing-context Web Storage stores.
    ///
    /// These handles deliberately do not travel through `ResourceRequestClient`: network
    /// backend replacement must leave a live Document's storage identity
    /// untouched.
    pub(crate) fn set_web_storage_handles(&mut self, handles: &RendererWebStorageHandles) {
        self.web_storage_store = handles.local_storage();
        self.session_storage_store = handles.session_storage();
    }

    pub(crate) fn set_stored_document_start_scripts(
        &mut self,
        scripts: Vec<std::sync::Arc<crate::DocumentStartScript>>,
    ) {
        self.stored_document_start_scripts = scripts;
    }

    pub(crate) fn stored_default_document_start_scripts(&self) -> Vec<std::sync::Arc<crate::DocumentStartScript>> {
        self.stored_document_start_scripts
            .iter()
            .filter(|script| script.world_name.is_none() && script.runs_in_documents())
            .cloned()
            .collect()
    }

    /// 需要传给新建 Dedicated/Shared Worker 的宿主脚本；无参数，返回共享引用列表，无错误。
    pub(crate) fn stored_worker_init_scripts(&self) -> crate::worker::init_scripts::WorkerInitScripts {
        self.stored_document_start_scripts.iter().filter(|script| script.runs_in_workers()).cloned().collect()
    }

    pub(crate) fn stored_document_start_scripts(&self) -> Vec<std::sync::Arc<crate::DocumentStartScript>> {
        self.stored_document_start_scripts.clone()
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn stored_default_runtime_binding_names(&self) -> Vec<String> {
        self.stored_runtime_bindings
            .iter()
            .filter(|binding| binding.execution_context_name.is_none())
            .map(|binding| binding.name.clone())
            .collect()
    }

    pub(crate) fn browser_cookie_enabled(&self) -> bool {
        unsafe { (&*self.runtime).host_document().browser_cookie_enabled() }
    }

    pub(crate) fn web_storage_store(&self) -> SharedWebStorageStore {
        self.web_storage_store.clone()
    }

    pub(crate) fn session_storage_store(&self) -> SharedWebStorageStore {
        self.session_storage_store.clone()
    }

    pub(crate) fn set_indexed_db_manager(&mut self, manager: Option<WeakIndexedDbManager>) {
        self.indexed_db_manager = manager;
    }

    pub(crate) fn indexed_db_manager(&self) -> Option<WeakIndexedDbManager> {
        self.indexed_db_manager.clone()
    }

    pub(crate) fn set_storage_bucket_store(&mut self, store: SharedStorageBucketStore) {
        self.storage_bucket_store = store;
    }

    pub(crate) fn storage_bucket_store(&self) -> SharedStorageBucketStore {
        self.storage_bucket_store.clone()
    }

    pub(crate) fn document_resource_loader_for_owner(
        &self,
        owner: crate::frame_owner_model::FrameDocumentTaskOwner,
    ) -> Option<DocumentResourceLoader> {
        self.document_resource_loader_for_window_owner(
            crate::native_bridge::WindowDocumentOwner::Frame(owner),
        )
    }

    pub(crate) fn current_main_document_resource_loader(&self) -> Option<DocumentResourceLoader> {
        self.document_resource_loader_for_owner(self.current_main_document_task_owner()?)
    }

    pub(crate) fn document_resource_loader_for_window_owner(
        &self,
        owner: crate::native_bridge::WindowDocumentOwner,
    ) -> Option<DocumentResourceLoader> {
        use crate::native_bridge::WindowDocumentOwner;
        let loader = self.document_resource_loaders.get(owner)?;
        // 子框架在提交文档和遇到 `<meta>` 时就写好了；主文档与弹窗在取用时同步。
        match owner {
            WindowDocumentOwner::Frame(frame)
                if self.current_main_document_task_owner() == Some(frame) =>
            {
                loader.set_document_referrer_policy(
                    self.response_referrer_policy().map(str::to_owned),
                );
            }
            WindowDocumentOwner::LightweightPopup(popup) => {
                if let Some(document) = self.lightweight_popup_document_handle(popup.popup_id()) {
                    loader.set_document_referrer_policy(
                        crate::context_bootstrap::document_referrer_policy_for_native_document(
                            self, document,
                        ),
                    );
                }
            }
            WindowDocumentOwner::Frame(_) => {}
        }
        Some(loader)
    }

    /// 文档里插入或改动 `<meta name="referrer">` 后更新该文档的来源策略。
    ///
    /// 与 Chrome 一致：后处理的覆盖先前的，之后删掉 `<meta>` 也不恢复。
    pub(crate) fn apply_meta_referrer_policies(&mut self, policies: Vec<(DomHandle, String)>) {
        for (document, policy) in policies {
            if document == self.document_handle() {
                // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
                unsafe { &mut *self.runtime }.set_response_referrer_policy(Some(policy));
            } else if let Some(handle) =
                self.child_browsing_context_host_for_document_handle(document)
            {
                if let Some(entry) = self.child_browsing_contexts.get_mut(&handle) {
                    entry.set_document_referrer_policy(policy);
                }
                self.sync_child_document_loader_referrer_policy(handle);
            }
        }
    }

    /// 把子框架当前文档的来源策略写进它的资源加载器。
    pub(in crate::native_bridge::context_host) fn sync_child_document_loader_referrer_policy(
        &self,
        handle: DomHandle,
    ) {
        if let Some(owner) = self.current_child_document_task_owner(handle)
            && let Some(loader) = self.document_resource_loader_for_owner(owner)
        {
            loader.set_document_referrer_policy(
                self.child_browsing_context_response_referrer_policy(handle),
            );
        }
    }

    pub(crate) fn document_resource_loader_for_dispatch_scope(
        &self,
        dispatch_scope: crate::native_bridge::OwnerDispatchScope,
    ) -> Option<DocumentResourceLoader> {
        let target = self.current_window_document_task_target_for_dispatch_scope(dispatch_scope)?;
        self.document_resource_loader_for_window_owner(target.owner())
    }

    pub(crate) fn document_referrer_source_url_for_dispatch_scope(
        &self,
        dispatch_scope: crate::native_bridge::OwnerDispatchScope,
    ) -> Option<url::Url> {
        use crate::native_bridge::OwnerDispatchScope;
        let mut document = match dispatch_scope {
            OwnerDispatchScope::Top => self.document_handle(),
            OwnerDispatchScope::Child(handle) => {
                self.child_browsing_context_document_handle(handle)?
            }
            OwnerDispatchScope::LightweightPopup(popup_id) => {
                self.lightweight_popup_document_handle(popup_id)?
            }
        };
        loop {
            let url = self.document_url_for_handle(document);
            if url.scheme() != "about" || url.path() != "srcdoc" {
                return Some(url);
            }
            // Srcdoc uses its containing Document's URL, repeating for nested
            // srcdoc. Its own base URL still belongs to URL resolution only.
            let frame = self.child_browsing_context_handle_for_stored_document(document)?;
            document = self.dom_host().node(frame).and_then(Node::owner_document)?;
        }
    }

    pub(crate) fn subresource_request_environment(
        &self,
        loader: &DocumentResourceLoader,
        dispatch_scope: crate::native_bridge::OwnerDispatchScope,
    ) -> Option<crate::network::context::SubresourceRequestEnvironment> {
        use crate::native_bridge::OwnerDispatchScope;
        let context = loader.fetch_context();
        let target = self.current_window_document_task_target_for_dispatch_scope(dispatch_scope)?;
        if target.owner() != context.owner() {
            return None;
        }
        let (document, frame_id) = match dispatch_scope {
            OwnerDispatchScope::Top => (self.document_handle(), None),
            OwnerDispatchScope::Child(handle) => (
                self.child_browsing_context_document_handle(handle)?,
                Some(self.frame_owner_current_child_snapshot(handle)?.frame_id.0),
            ),
            OwnerDispatchScope::LightweightPopup(popup_id) => {
                (self.lightweight_popup_document_handle(popup_id)?, None)
            }
        };
        let base_url = self
            .dom_host()
            .document_base_url_for_handle(document)
            .unwrap_or_else(|| context.base_url().clone());
        let mut environment = context.subresource_environment(base_url, frame_id);
        // 请求按发出时的地址带来源：`pushState` 后是新地址，`srcdoc` 用父文档地址。
        if let Some(url) = self.document_referrer_source_url_for_dispatch_scope(dispatch_scope) {
            environment.document_url = url;
        }
        Some(environment)
    }

    pub(crate) fn parent_document_resource_loader_for_child_context(
        &self,
        handle: DomHandle,
    ) -> Option<DocumentResourceLoader> {
        match self.child_browsing_context_parent_handle(handle) {
            Some(parent) => {
                let owner = self.current_child_document_task_owner(parent)?;
                self.document_resource_loader_for_owner(owner)
            }
            None => self.current_main_document_resource_loader(),
        }
    }

    /// Registers the one resource authority owned by a committed Document.
    ///
    /// Callers must choose a navigation seed or an exact inherited authority
    /// before entering this boundary. There is deliberately no ambient loader
    /// fallback: using the wrong generation here would let later subresources
    /// escape the committed Document's policy and lifecycle.
    pub(crate) fn register_committed_document_resource_loader(
        &mut self,
        context: crate::network::context::DocumentFetchContext,
        source: crate::network::context::DocumentResourceAuthoritySource,
    ) -> DocumentResourceLoader {
        let owner = context.owner();
        let document_loader = DocumentResourceLoader::for_committed_document(context, source);
        self.document_resource_loaders
            .register(owner, document_loader.clone());
        document_loader
    }

    pub(crate) fn retire_document_resource_loader(
        &mut self,
        owner: crate::native_bridge::WindowDocumentOwner,
    ) -> Option<DocumentResourceLoader> {
        let retired = self.document_resource_loaders.retire(owner)?;
        let registry_id = retired.load_diagnostics().registry_id;
        let (aborted, detached_keepalive) =
            self.retire_document_resource_load_consumers(registry_id);
        tracing::debug!(
            ?owner,
            registry_id,
            aborted,
            detached_keepalive,
            "retired committed Document resource authority and its consumers"
        );
        Some(retired)
    }

    pub(crate) fn retire_all_document_resource_loaders(&mut self) {
        let retired = self.document_resource_loaders.retire_all();
        for loader in retired {
            let registry_id = loader.load_diagnostics().registry_id;
            let _ = self.retire_document_resource_load_consumers(registry_id);
        }
    }

    /// Replaces a Document authority while preserving its LocalWindow loads.
    ///
    /// `document.open()` replaces Moli's exact Document owner but
    /// does not abort an otherwise non-navigating Document's active Fetch,
    /// XHR, image, or WebSocket work. Existing leases move to the replacement
    /// lifecycle registry while retaining their captured request clients and
    /// policy snapshots. Only newly-created loads use the replacement
    /// Document context.
    pub(crate) fn replace_document_resource_loader_for_document_open(
        &mut self,
        retired_owner: crate::native_bridge::WindowDocumentOwner,
        context: crate::network::context::DocumentFetchContext,
        source: crate::network::context::DocumentResourceAuthoritySource,
    ) -> DocumentResourceLoader {
        assert_ne!(
            retired_owner,
            context.owner(),
            "a Document owner transition must allocate a new generation"
        );
        let current_owner = context.owner();
        let retired = self
            .document_resource_loaders
            .get(retired_owner)
            .expect("document.open() requires its exact source resource authority");
        let replacement = DocumentResourceLoader::for_committed_document(context, source);
        replacement.set_document_referrer_policy(
            retired.request_client().document_referrer_policy(),
        );
        let transferred_loads = retired.transfer_existing_loads_to(&replacement);
        self.retire_document_resource_loader(retired_owner)
            .expect("a committed Document transition must retire its exact resource authority");
        self.document_resource_loaders
            .register(current_owner, replacement.clone());
        tracing::debug!(
            ?retired_owner,
            ?current_owner,
            transferred_loads,
            "transferred existing LocalWindow loads across document.open()"
        );
        replacement
    }

    pub(crate) fn replace_main_document_resource_loader(
        &mut self,
        transition: crate::frame_owner_model::MainDocumentOwnerTransition,
    ) {
        let retired_owner =
            crate::native_bridge::WindowDocumentOwner::Frame(transition.retired_owner());
        let current = self
            .document_resource_loaders
            .get(retired_owner)
            .expect("document.open() requires its exact source resource authority");
        let document_url = self.document_url().clone();
        let base_url = self.document_base_url_for_handle(self.document_handle());
        let context = crate::network::context::DocumentFetchContext::new(
            crate::native_bridge::WindowDocumentOwner::Frame(transition.current_owner()),
            document_url.clone(),
            base_url,
            moli_url::origin_ascii_serialization(&document_url),
        );
        self.replace_document_resource_loader_for_document_open(
            retired_owner,
            context,
            crate::network::context::DocumentResourceAuthoritySource::Inherited(current),
        );
        unsafe { &mut *self.runtime }.bind_document_resource_loader(
            self.document_resource_loaders.clone(),
            crate::native_bridge::WindowDocumentOwner::Frame(transition.current_owner()),
        );
    }

    pub(crate) fn set_wpt_extensions_enabled(&mut self, enabled: bool) {
        self.wpt_extensions_enabled = enabled;
    }

    #[cfg(feature = "wpt-extensions")]
    pub(crate) fn wpt_extensions_enabled(&self) -> bool {
        self.wpt_extensions_enabled
    }

    #[cfg(feature = "wpt-extensions")]
    pub(crate) fn delete_all_cookies_for_wpt(&mut self) {
        if let Some(resource_loader) = self.current_main_document_resource_loader() {
            resource_loader
                .request_client()
                .cookie_store()
                .lock()
                .clear();
        }
    }

    pub(crate) fn set_extra_http_headers(&mut self, headers: &moli_fetch::RequestHeaders) {
        self.extra_http_headers = headers.clone();
        if let Some(resource_loader) = self.current_main_document_resource_loader() {
            resource_loader
                .request_client()
                .set_extra_http_headers(headers);
        }
        for worker in self.workers.values() {
            if let super::workers::WorkerExecutionState::Running { handle } = &worker.execution {
                handle.set_extra_http_headers(headers);
            }
        }
    }

    pub(crate) fn extra_http_headers(&self) -> &moli_fetch::RequestHeaders {
        &self.extra_http_headers
    }

    pub(crate) fn document_content_security_policies(&self) -> &[String] {
        unsafe { &*self.runtime }.document_content_security_policies()
    }

    pub(crate) fn set_permission_overrides(
        &mut self,
        overrides: &[crate::protocol_types::PermissionOverrideRegistration],
    ) {
        self.permission_overrides = overrides.to_vec();
    }

    pub(crate) fn permission_overrides(
        &self,
    ) -> &[crate::protocol_types::PermissionOverrideRegistration] {
        &self.permission_overrides
    }

    pub(crate) fn set_idle_override(
        &mut self,
        idle_override: Option<crate::protocol_types::EmulatedIdleOverride>,
    ) {
        self.idle_override = idle_override;
    }

    pub(crate) fn idle_override(&self) -> Option<crate::protocol_types::EmulatedIdleOverride> {
        self.idle_override
    }

    pub(crate) fn begin_protocol_user_gesture_activation(&mut self) {
        self.protocol_user_gesture_activation_depth = self
            .protocol_user_gesture_activation_depth
            .saturating_add(1);
    }

    pub(crate) fn end_protocol_user_gesture_activation(&mut self) {
        self.protocol_user_gesture_activation_depth = self
            .protocol_user_gesture_activation_depth
            .saturating_sub(1);
    }

    pub(crate) fn protocol_user_gesture_activation(&self) -> bool {
        self.protocol_user_gesture_activation_depth > 0
    }

    /// 记录一次可信输入激活（HTML activation-triggering input event）。
    ///
    /// 只能由原生输入派发入口在派发事件前调用；页面脚本构造或 `dispatchEvent()` 的事件不会走到这里。
    /// 同时置 sticky 激活并把瞬时激活续到 5 秒后（Chromium 的 transient activation 时长）。
    /// shortcut: 未实现“消费”（window.open/全屏/剪贴板等门控 API 没接入激活检查），瞬时激活只按时长过期；接入门控 API 时补消费。
    pub(crate) fn notify_user_activation(&mut self) {
        const TRANSIENT_ACTIVATION: std::time::Duration = std::time::Duration::from_secs(5);
        self.user_activation_sticky = true;
        self.user_activation_transient_until = Some(std::time::Instant::now() + TRANSIENT_ACTIVATION);
    }

    /// `navigator.userActivation.isActive`：可信输入后 5 秒内，或 CDP `userGesture` 求值期间为 true。无副作用。
    pub(crate) fn has_transient_user_activation(&self) -> bool {
        self.protocol_user_gesture_activation()
            || self.user_activation_transient_until.is_some_and(|until| std::time::Instant::now() < until)
    }

    /// `navigator.userActivation.hasBeenActive`：页面收到过可信激活输入，或处于 CDP `userGesture` 求值期间。无副作用。
    pub(crate) fn has_sticky_user_activation(&self) -> bool {
        self.protocol_user_gesture_activation() || self.user_activation_sticky
    }

    pub(crate) fn replace_current_input_event(
        &mut self,
        event: Option<crate::native_bridge::CurrentInputEvent>,
    ) -> Option<crate::native_bridge::CurrentInputEvent> {
        std::mem::replace(&mut self.current_input_event, event)
    }

    pub(crate) fn current_input_event(&self) -> Option<crate::native_bridge::CurrentInputEvent> {
        self.current_input_event
    }

    pub(crate) fn begin_webdriver_bidi_file_prompt_handler(&mut self, handler: &str) {
        self.webdriver_bidi_file_prompt_handler_stack
            .push(handler.to_owned());
    }

    pub(crate) fn end_webdriver_bidi_file_prompt_handler(&mut self) {
        self.webdriver_bidi_file_prompt_handler_stack.pop();
    }

    pub(crate) fn webdriver_bidi_should_auto_cancel_file_chooser(&self) -> bool {
        matches!(
            self.webdriver_bidi_file_prompt_handler_stack
                .last()
                .map(String::as_str),
            Some("accept" | "dismiss")
        )
    }

    pub(crate) fn set_emulated_media(
        &mut self,
        overrides: &crate::protocol_types::EmulatedMediaOverrides,
    ) {
        if self.emulated_media != *overrides {
            self.invalidate_layout_inputs(LayoutInputChange::StyleEnvironment);
        }
        self.emulated_media = overrides.clone();
    }

    pub(crate) fn emulated_media(&self) -> &crate::protocol_types::EmulatedMediaOverrides {
        &self.emulated_media
    }

    pub(crate) fn set_viewport_surface(
        &mut self,
        viewport_surface: Option<crate::protocol_types::ViewportSurface>,
    ) -> bool {
        let changed = self.viewport_surface != viewport_surface;
        if changed {
            self.invalidate_layout_inputs(LayoutInputChange::StyleEnvironment);
        }
        self.viewport_surface = viewport_surface;
        changed
    }

    pub(crate) fn style_viewport(&self) -> StyleViewport {
        self.viewport_surface
            .map(StyleViewport::from_viewport_surface)
            .unwrap_or_else(|| {
                StyleViewport::new(
                    Some(DEFAULT_WINDOW_SURFACE_PROFILE.inner_width),
                    Some(DEFAULT_WINDOW_SURFACE_PROFILE.inner_height),
                )
                .with_screen_size(
                    Some(DEFAULT_WINDOW_SURFACE_PROFILE.screen_width),
                    Some(DEFAULT_WINDOW_SURFACE_PROFILE.screen_height),
                )
            })
    }

    pub(crate) fn viewport_surface(&self) -> Option<crate::protocol_types::ViewportSurface> {
        self.viewport_surface
    }

    pub(crate) fn document_base_url_for_handle(&self, document: DomHandle) -> url::Url {
        self.dom_host()
            .document_base_url_for_handle(document)
            .unwrap_or_else(|| self.document_url().clone())
    }

    pub(crate) fn document_url_for_handle(&self, document: DomHandle) -> url::Url {
        self.dom_host()
            .document_url_for_handle(document)
            .cloned()
            .unwrap_or_else(|| self.document_url().clone())
    }

    pub(crate) fn document_ready_state_for_handle(&self, document: DomHandle) -> String {
        self.dom_host()
            .document_ready_state_for_handle(document)
            .unwrap_or_else(|| self.host_document().ready_state())
            .as_str()
            .to_owned()
    }

    pub(crate) fn element_inline_style_base_url(&self, handle: DomHandle) -> url::Url {
        let document = if self.dom_host().node(handle).is_some_and(Node::is_document) {
            Some(handle)
        } else {
            self.dom_host().node(handle).and_then(Node::owner_document)
        };
        document
            .map(|document| self.document_base_url_for_handle(document))
            .unwrap_or_else(|| self.document_url().clone())
    }

    pub(crate) fn set_document_adopted_style_sheet_installations(
        &mut self,
        document: DomHandle,
        installations: Vec<AdoptedStyleSheetInstallation>,
    ) {
        self.style_engine
            .set_document_adopted_style_sheet_installations(document, installations);
    }

    pub(crate) fn adopted_style_sheet_sources_for_document(
        &self,
        document: DomHandle,
    ) -> Vec<StyloStylesheetSource> {
        self.style_engine
            .adopted_style_sheet_sources_for_document(document)
    }

    pub(crate) fn document_has_adopted_style_sheet_sources(&self, document: DomHandle) -> bool {
        self.style_engine
            .document_has_adopted_style_sheet_sources(document)
    }

    pub(crate) fn document_has_style_state(&self, document: DomHandle) -> bool {
        self.style_engine.document_has_style_state(document)
    }

    /// Initialize sources when taking ownership of an already constructed DOM.
    /// Ordinary reads and synchronization only install lifecycle-prepared sources.
    pub(crate) fn initialize_style_element_sources_for_document(&mut self, document: DomHandle) {
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .initialize_style_element_sources_with_host(unsafe { &*dom_host }, document);
        self.install_prepared_style_sheets_for_document(document);
    }

    pub(crate) fn apply_stylesheet_owner_changes(&mut self, changes: &[DomStylesheetOwnerChange]) {
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .apply_stylesheet_owner_changes_with_host(unsafe { &*dom_host }, changes);
        let mut owners = Vec::new();
        let mut attribute_owners = Vec::new();
        let mut linked_attribute_owners = Vec::new();
        for change in changes {
            let owner = change.owner();
            if unsafe { &*dom_host }.is_inline_style_sheet_owner(owner) && !owners.contains(&owner)
            {
                owners.push(owner);
            }
            if unsafe { &*dom_host }.is_inline_style_sheet_owner(owner)
                && matches!(
                    change.kind(),
                    DomStylesheetOwnerChangeKind::Attribute {
                        namespace: None,
                        local_name,
                    } if local_name == "media"
                )
                && !attribute_owners.contains(&owner)
            {
                attribute_owners.push(owner);
            }
            if unsafe { &*dom_host }.is_html_element_named(owner, "link")
                && matches!(
                    change.kind(),
                    DomStylesheetOwnerChangeKind::Attribute {
                        namespace: None,
                        local_name,
                    } if local_name == "media"
                )
                && !linked_attribute_owners.contains(&owner)
            {
                linked_attribute_owners.push(owner);
            }
        }
        for owner in owners {
            self.install_owner_live_stylesheet(owner);
        }
        for owner in attribute_owners {
            self.refresh_owner_live_stylesheet_attributes(owner);
        }
        for owner in linked_attribute_owners {
            self.refresh_linked_live_stylesheet_attributes(owner);
        }
    }

    pub(crate) fn install_prepared_style_sheets_for_document(&mut self, document: DomHandle) {
        let owners = {
            let host = self.dom_host();
            let mut owners = Vec::new();
            for (_, candidate_handles) in host
                .stylesheet_candidate_tree_scope_snapshots_for_document(document)
                .iter()
            {
                owners.extend(
                    candidate_handles
                        .iter()
                        .copied()
                        .filter(|owner| host.is_inline_style_sheet_owner(*owner)),
                );
            }
            owners
        };
        for owner in owners {
            self.install_owner_live_stylesheet(owner);
        }
    }

    pub(crate) fn sync_pending_document_style_sources(&mut self) {
        let pending = {
            let runtime: &mut DocumentRuntime = self;
            runtime.take_style_source_document_sync_pending()
        };
        if pending {
            self.install_prepared_style_sheets_for_document(self.document_handle());
        }
    }

    pub(crate) fn take_pending_main_document_owner_transitions(
        &mut self,
    ) -> Vec<crate::frame_owner_model::MainDocumentOwnerTransition> {
        self.frame_owner_store
            .take_pending_main_document_owner_transitions()
    }

    pub(crate) fn close_document(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
    ) {
        self.close_root_document_parser_stream(scope, host_ptr);
        self.sync_pending_document_style_sources();
    }

    pub(crate) fn owner_style_sheet_text(&self, owner: DomHandle) -> Option<String> {
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .owner_style_sheet_text_with_host(unsafe { &*dom_host }, owner)
    }

    pub(crate) fn owner_style_sheet_source(
        &self,
        owner: DomHandle,
    ) -> Option<StyloStylesheetSource> {
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .owner_style_sheet_source_with_host(unsafe { &*dom_host }, owner)
    }

    pub(crate) fn owner_live_stylesheet(
        &self,
        owner: DomHandle,
    ) -> Option<crate::live_stylesheet::LiveStylesheetRef> {
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .owner_live_stylesheet_with_host(unsafe { &*dom_host }, owner)
    }

    pub(crate) fn note_owner_live_stylesheet_mutation(
        &mut self,
        owner: DomHandle,
        stylesheet_id: crate::live_stylesheet::StylesheetId,
    ) -> bool {
        let dom_host = self.dom_host() as *const _;
        if self.style_engine.refresh_owner_live_stylesheet_with_host(
            unsafe { &*dom_host },
            owner,
            stylesheet_id,
        ) {
            let canceled_load_event_bindings =
                unsafe { &mut *self.runtime }.invalidate_style_related_state(owner);
            for binding in canceled_load_event_bindings {
                let settled = self.settle_main_style_load_event(binding);
                tracing::debug!(
                    owner = ?binding.owner(),
                    element = ?binding.element(),
                    load_delay_token = ?binding.load_delay_token(),
                    settled,
                    "settled invalidated connected-style lease at CSSOM commit"
                );
            }
            let host_ptr = self as *mut Self;
            unsafe { &mut *self.runtime }
                .apply_inline_cssom_source_change_after_invalidation(host_ptr, owner);
            return true;
        }
        if self.style_engine.refresh_linked_live_stylesheet_with_host(
            unsafe { &*dom_host },
            owner,
            stylesheet_id,
        ) {
            self.clear_layout_rect_cache();
            self.queue_stylesheet_source_css_projection(owner);
            let host_ptr = self as *mut Self;
            unsafe { &mut *self.runtime }.apply_linked_cssom_source_change(host_ptr, owner);
            return true;
        }
        false
    }

    pub(crate) fn note_owner_live_stylesheet_runtime_state_change(
        &mut self,
        owner: DomHandle,
        stylesheet_id: crate::live_stylesheet::StylesheetId,
    ) -> bool {
        let dom_host = self.dom_host() as *const _;
        let refreshed = self.style_engine.refresh_owner_live_stylesheet_with_host(
            unsafe { &*dom_host },
            owner,
            stylesheet_id,
        ) || self.style_engine.refresh_linked_live_stylesheet_with_host(
            unsafe { &*dom_host },
            owner,
            stylesheet_id,
        );
        if refreshed {
            self.clear_layout_rect_cache();
        }
        refreshed
    }

    pub(crate) fn owner_style_sheet_processing_source(
        &self,
        owner: DomHandle,
    ) -> Option<std::sync::Arc<crate::style_engine::OwnerStyleSheetSource>> {
        self.style_engine.owner_style_sheet_processing_source(owner)
    }
}
