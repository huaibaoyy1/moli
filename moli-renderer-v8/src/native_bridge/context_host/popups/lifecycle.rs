impl JsContextHost {
    fn lightweight_popup_record(
        &self,
        popup_id: u64,
    ) -> Option<&LightweightPopupBrowsingContextRecord> {
        self.lightweight_popup_browsing_contexts.get(&popup_id)
    }

    fn lightweight_popup_record_mut(
        &mut self,
        popup_id: u64,
    ) -> Option<&mut LightweightPopupBrowsingContextRecord> {
        self.lightweight_popup_browsing_contexts.get_mut(&popup_id)
    }

    fn lightweight_popup_document_record(
        &self,
        popup_id: u64,
    ) -> Option<&LightweightPopupDocumentRecord> {
        match &self.lightweight_popup_record(popup_id)?.lifecycle {
            LightweightPopupLifecycle::Open(open) => Some(&open.document),
            LightweightPopupLifecycle::Closed => None,
        }
    }

    fn lightweight_popup_document_record_mut(
        &mut self,
        popup_id: u64,
    ) -> Option<&mut LightweightPopupDocumentRecord> {
        match &mut self.lightweight_popup_record_mut(popup_id)?.lifecycle {
            LightweightPopupLifecycle::Open(open) => Some(&mut open.document),
            LightweightPopupLifecycle::Closed => None,
        }
    }

    fn lightweight_popup_has_document_projection(&self, popup_id: u64) -> bool {
        self.lightweight_popup_document_record(popup_id)
            .is_some_and(|document| document.wrapper.is_some())
    }

    fn set_lightweight_popup_document_wrapper(
        &mut self,
        popup_id: u64,
        wrapper: v8::Global<v8::Object>,
    ) -> bool {
        let Some(document) = self.lightweight_popup_document_record_mut(popup_id) else {
            return false;
        };
        document.wrapper = Some(wrapper);
        true
    }

    fn clear_lightweight_popup_document_projection(&mut self, popup_id: u64) {
        self.forget_lightweight_popup_document_handle(popup_id);
        if let Some(document) = self.lightweight_popup_document_record_mut(popup_id) {
            document.wrapper = None;
        }
    }

    fn lightweight_popup_navigation_id(
        &self,
        popup_id: u64,
    ) -> Option<LightweightPopupNavigationId> {
        self.lightweight_popup_record(popup_id)
            .map(|record| record.navigation_id)
    }

    fn close_lightweight_popup_browsing_context(
        &mut self,
        popup_id: u64,
    ) -> Option<LightweightPopupCloseTransition> {
        let record = self.lightweight_popup_record_mut(popup_id)?;
        let lifecycle = std::mem::replace(&mut record.lifecycle, LightweightPopupLifecycle::Closed);
        let LightweightPopupLifecycle::Open(open) = lifecycle else {
            return None;
        };
        record.navigation_id = LightweightPopupNavigationId::new(
            record
                .navigation_id
                .as_u64()
                .checked_add(1)
                .expect("lightweight popup navigation id space exhausted"),
        );
        record.opener = None;
        Some(LightweightPopupCloseTransition {
            retired_owner: open.document.owner,
            retired_local_window_id: open.document.local_window_id,
            retired_document_handle: open.document.handle,
        })
    }

    fn set_lightweight_popup_same_document_url(&mut self, popup_id: u64, url: Url) -> bool {
        let Some(record) = self.lightweight_popup_record_mut(popup_id) else {
            return false;
        };
        let LightweightPopupLifecycle::Open(open) = &mut record.lifecycle else {
            return false;
        };
        record.location_url = url.clone();
        open.document.url = url;
        true
    }

    fn set_lightweight_popup_window_name(&mut self, popup_id: u64, next: &str) {
        let Some(record) = self
            .lightweight_popup_record(popup_id)
            .filter(|record| record.is_open())
        else {
            return;
        };
        record.name.set(next.to_owned());
    }

    fn auxiliary_document_response_channel(
        &self,
        href: &str,
    ) -> (
        Option<crate::runtime::RendererAuxiliaryDocumentResponse>,
        Option<crate::runtime::AuxiliaryDocumentResponseReceiver>,
    ) {
        if self
            .browser_context_runtime()
            .browser_owns_auxiliary_document_responses()
            && Url::parse(href).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
        {
            let (producer, receiver) = crate::runtime::RendererAuxiliaryDocumentResponse::channel();
            (Some(producer), Some(receiver))
        } else {
            (None, None)
        }
    }

    pub(crate) fn open_lightweight_popup_window<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        opener: Option<v8::Local<'s, v8::Object>>,
        opener_child_handle: Option<DomHandle>,
        target_name: &str,
        href: &str,
        creator_base_url: Url,
        creator_policy_container: DocumentPolicyContainer,
        update_existing_opener: bool,
    ) -> Option<OpenedLightweightPopup<'s>> {
        if opener.is_some()
            && let Some(name) = trackable_lightweight_popup_window_name(target_name)
            && let Some(popup_id) =
                self.lightweight_popup_browsing_contexts
                    .iter()
                    .find_map(|(id, record)| {
                        (record.is_open()
                            && record.name_lookup_allowed
                            && record.name.get() == name)
                            .then_some(*id)
                    })
        {
            let window = self.lightweight_popup_window(scope, popup_id)?;
            if update_existing_opener && let Some(opener) = opener {
                set_private_value(scope, window, LIGHTWEIGHT_POPUP_OPENER_SLOT, opener.into());
            }
            if href.is_empty() {
                return Some(OpenedLightweightPopup {
                    window,
                    popup_id,
                    created_new_browsing_context: false,
                    document_response: None,
                });
            }
            let (document_response, receiver) = self.auxiliary_document_response_channel(href);
            if let Some(window) = self.reopen_lightweight_popup_window(
                scope,
                popup_id,
                opener,
                opener_child_handle,
                href,
                creator_base_url.clone(),
                creator_policy_container.clone(),
                receiver,
            ) {
                return Some(OpenedLightweightPopup {
                    window,
                    popup_id,
                    created_new_browsing_context: false,
                    document_response,
                });
            }
        }
        let href = if href.is_empty() { "about:blank" } else { href };
        let (document_response, receiver) = self.auxiliary_document_response_channel(href);
        let (window, popup_id) = self.create_lightweight_popup_window(
            scope,
            host_ptr,
            opener,
            opener_child_handle,
            target_name,
            href,
            opener_child_handle
                .and_then(|handle| self.child_browsing_context_popup_opener_sandbox_policy(handle)),
            creator_base_url,
            creator_policy_container,
            receiver,
        )?;
        Some(OpenedLightweightPopup {
            window,
            popup_id,
            created_new_browsing_context: true,
            document_response,
        })
    }

    pub(crate) fn create_lightweight_popup_window<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        opener: Option<v8::Local<'s, v8::Object>>,
        opener_child_handle: Option<DomHandle>,
        target_name: &str,
        href: &str,
        opener_sandbox_policy: Option<DocumentSandboxPolicy>,
        creator_base_url: Url,
        creator_policy_container: DocumentPolicyContainer,
        response: Option<crate::runtime::AuxiliaryDocumentResponseReceiver>,
    ) -> Option<(v8::Local<'s, v8::Object>, u64)> {
        let parsed_url = Url::parse(href).ok()?;
        let initial_url = if parsed_url.scheme() == "javascript" {
            about_blank_url()
        } else {
            parsed_url.clone()
        };
        let initial_base_url = lightweight_popup_initial_base_url(&initial_url, creator_base_url);
        let initial_referrer = creator_policy_container.document_referrer.clone();
        let opener_endpoint =
            lightweight_popup_initiator_endpoint(scope, opener, opener_child_handle);
        let creator_resource_authority = self
            .document_resource_loader_for_dispatch_scope(self.entered_owner_dispatch_scope(scope))
            .expect("new popup Document requires its creator's exact resource authority")
            .clone();
        let storage_scope = self.lightweight_popup_storage_scope_for_initiated_navigation(
            scope,
            opener,
            opener_child_handle,
            &initial_url,
            opener_sandbox_policy.is_some_and(|policy| policy.forces_opaque_origin),
        );
        let initiator_name = opener
            .and_then(|window| lightweight_popup_id_from_window(scope, window))
            .and_then(|id| self.lightweight_popup_record(id))
            .map(|record| &record.name)
            .unwrap_or(&self.browsing_context_name);
        // Named reuse was resolved before creating this Window: browser-owned
        // Pages use named_related_window; standalone popups use the local map.
        let browsing_context_name = if opener.is_some() {
            crate::runtime::RendererBrowsingContextName::new_auxiliary(initiator_name)
        } else {
            crate::runtime::RendererBrowsingContextName::default()
        };
        browsing_context_name
            .set(trackable_lightweight_popup_window_name(target_name).unwrap_or_default());
        let auxiliary_window = self.browser_context_runtime.new_auxiliary_window();
        let popup_id = auxiliary_window.id();
        let window = self
            .bridge
            .bindings
            .instantiate_window_shell(scope, host_ptr);
        crate::web_api_interfaces::Window::DESCRIPTOR.initialize(scope, window).ok()?;
        if let Some(dom_exception) = global_constructor_object(scope, "DOMException") {
            // Lightweight popups share the opener's V8 realm, so their
            // synthetic Window shell must expose the same realm constructor
            // used by DOM exceptions thrown from popup-owned callbacks.
            define_non_enumerable_static_property(
                scope,
                window,
                "DOMException",
                dom_exception.into(),
            );
        }
        let popup_id_private_value = v8::BigInt::new_from_u64(scope, popup_id);
        set_private_value(
            scope,
            window,
            LIGHTWEIGHT_POPUP_ID_SLOT,
            popup_id_private_value.into(),
        );
        let initial_window_name =
            trackable_lightweight_popup_window_name(target_name).unwrap_or_default();
        let initial_window_name = v8_string(scope, &initial_window_name)?;
        set_private_value(scope, window, WINDOW_NAME_SLOT, initial_window_name.into());
        LightweightPopupWindowStateDeclaration::default()
            .initialize(scope, window)
            .ok()?;
        install_window_location_history_navigation_runtime_state(
            scope,
            window,
            initial_url.as_str(),
        )
        .ok()?;
        sync_window_location_history_navigation_runtime_surface(scope, window);
        set_private_value(scope, window, "__moliWindowSelf", window.into());
        set_private_value(scope, window, "__moliWindowParent", window.into());
        set_private_value(scope, window, "__moliWindowTop", window.into());
        set_private_value(scope, window, "__moliWindowFrames", window.into());

        set_object_slot(scope, window, "self", window.into());
        set_object_slot(scope, window, "window", window.into());
        set_object_slot(scope, window, "globalThis", window.into());
        set_object_slot(scope, window, "parent", window.into());
        set_object_slot(scope, window, "top", window.into());
        set_object_slot(scope, window, "frames", window.into());
        if let Some(opener) = opener {
            set_private_value(scope, window, LIGHTWEIGHT_POPUP_OPENER_SLOT, opener.into());
            install_lightweight_popup_viewport_surface_from_opener(scope, opener, window);
        } else {
            let opener = v8::null(scope);
            set_private_value(scope, window, LIGHTWEIGHT_POPUP_OPENER_SLOT, opener.into());
        }
        if let Ok(navigator) =
            crate::context_bootstrap::build_lightweight_popup_window_navigator_object(
                scope, popup_id,
            )
        {
            set_object_slot(scope, window, "navigator", navigator.into());
            if let Err(error) = crate::context_bootstrap::install_lightweight_popup_legacy_objects(
                scope, window, navigator,
            ) {
                tracing::warn!(%error, "failed to initialize popup legacy Window objects");
            }
        }
        let _ = install_storage_aliases_for_window(scope, window);
        install_simple_event_target_methods(
            scope,
            window,
            LIGHTWEIGHT_POPUP_EVENT_LISTENERS_SLOT,
            false,
        );
        let _ = LightweightPopupWindowMethodsDeclaration::default().initialize(scope, window);
        let initial_document_owner = self.allocate_lightweight_popup_document_owner(popup_id);
        let initial_local_window_id = self.allocate_lightweight_popup_local_window_id();
        let initial_execution_context_owner =
            super::WindowExecutionContextOwner::LightweightPopup {
                popup_id,
                local_window_id: initial_local_window_id,
            };
        let initial_origin =
            if opener_sandbox_policy.is_some_and(|policy| policy.forces_opaque_origin) {
                super::window_security_tokens::WindowAccessOrigin::opaque(
                    initial_execution_context_owner,
                )
            } else if moli_url::is_about_blank(&initial_url)
                && let Some(inherited) = opener_endpoint.and_then(|endpoint| {
                    self.window_access_origin_for_dispatch_scope(endpoint.dispatch_scope())
                })
            {
                inherited
            } else if storage_scope.origin() == "null" {
                super::window_security_tokens::WindowAccessOrigin::opaque(
                    initial_execution_context_owner,
                )
            } else {
                super::window_security_tokens::WindowAccessOrigin::from_serialized_origin(
                    storage_scope.origin().to_owned(),
                    None,
                )?
            };
        let mut initial_policy_container = creator_policy_container;
        inherit_lightweight_popup_opener_sandbox(
            &mut initial_policy_container.sandbox,
            opener_sandbox_policy,
        );
        let initial_document_state =
            LightweightPopupDocumentState::new(initial_base_url.clone(), initial_policy_container);
        let initial_resource_origin = initial_origin.serialized_origin();
        let session_storage_store = match opener {
            Some(opener) => self.cloned_lightweight_popup_session_storage_store(
                scope,
                opener,
                opener_child_handle,
                &storage_scope,
            ),
            None => new_shared_web_storage_store(),
        };
        self.lightweight_popup_browsing_contexts.insert(
            popup_id,
            LightweightPopupBrowsingContextRecord {
                auxiliary_window,
                name_lookup_allowed: opener.is_some(),
                name: browsing_context_name,
                window_proxy: v8::Global::new(scope, window),
                opener: opener_endpoint,
                location_url: initial_url.clone(),
                opener_sandbox_policy,
                lifecycle: LightweightPopupLifecycle::Open(Box::new(LightweightPopupOpenState {
                    document: LightweightPopupDocumentRecord {
                        owner: initial_document_owner,
                        local_window_id: initial_local_window_id,
                        url: initial_url.clone(),
                        access_origin: initial_origin,
                        state: initial_document_state.clone(),
                        storage_scope,
                        wrapper: None,
                        handle: None,
                        script_globals: HashMap::new(),
                        incomplete_child_frame_loads: HashSet::new(),
                        pending_load_event: None,
                        queued_load_event: None,
                        load_event_dispatched: false,
                    },
                    session_storage_store,
                })),
                navigation_id: LightweightPopupNavigationId::new(1),
            },
        );
        self.register_committed_document_resource_loader(
            crate::network::context::DocumentFetchContext::new(
                super::WindowDocumentOwner::LightweightPopup(initial_document_owner),
                initial_url.clone(),
                initial_base_url.clone(),
                initial_resource_origin,
            ),
            crate::network::context::DocumentResourceAuthoritySource::Inherited(
                creator_resource_authority,
            ),
        );
        self.refresh_lightweight_popup_indexed_db_factory(scope, popup_id, window);
        if matches!(initial_url.scheme(), "http" | "https") {
            let _ = self.register_or_update_service_worker_popup_client(
                initial_document_owner,
                initial_url.clone(),
            );
        }
        if moli_url::is_about_blank(&initial_url)
            && let Some(document) =
                crate::dom_parser::parse_browsing_context_document_projection_from_source(
                    scope,
                    initial_url.clone(),
                    "<html><head></head><body></body></html>", // 与 Chromium 一致：初始空白弹窗没有 doctype（quirks）
                    Some("text/html"),
                    None,
                    crate::parser::HtmlParser::with_scripting_enabled(
                        self.lightweight_popup_scripting_enabled(popup_id),
                    ),
                )
        {
            if let Some(document_handle) =
                self.remember_lightweight_popup_document_handle(scope, popup_id, document)
            {
                let _ = crate::context_bootstrap::install_css_runtime_state_for_document(
                    scope,
                    window,
                    Some(document_handle),
                );
                install_lightweight_popup_get_computed_style(scope, window, document_handle);
            }
            sync_lightweight_popup_document_window_slots(
                scope,
                document,
                window,
                &initial_base_url,
                &initial_referrer,
            );
            set_object_slot(scope, window, "document", document.into());
            let _ = self
                .set_lightweight_popup_document_wrapper(popup_id, v8::Global::new(scope, document));
        }
        let navigation_id = self
            .lightweight_popup_navigation_id(popup_id)
            .expect("newly inserted popup record must have a navigation id");
        let navigation_task =
            LightweightPopupNavigationTaskToken::from_parts(initial_document_owner, navigation_id);
        let queue_synthetic_load = if parsed_url.scheme() == "javascript" {
            let source = crate::javascript_url::decoded_source(&parsed_url);
            self.queue_lightweight_popup_javascript_url_task(scope, navigation_task, source);
            true
        } else if moli_url::is_about_blank(&initial_url) {
            false
        } else {
            self.start_lightweight_popup_document_load(
                navigation_task,
                Request::get_with_url(initial_url.clone()),
                about_blank_url(),
                initial_document_state,
                response,
            )
            .is_none()
        };
        if queue_synthetic_load {
            self.queue_lightweight_popup_load_event(navigation_task);
        }
        Some((window, popup_id))
    }

    fn reopen_lightweight_popup_window<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        popup_id: u64,
        opener: Option<v8::Local<'s, v8::Object>>,
        opener_child_handle: Option<DomHandle>,
        href: &str,
        creator_base_url: Url,
        creator_policy_container: DocumentPolicyContainer,
        response: Option<crate::runtime::AuxiliaryDocumentResponseReceiver>,
    ) -> Option<v8::Local<'s, v8::Object>> {
        let parsed_url = Url::parse(href).ok()?;
        let initial_base_url = lightweight_popup_initial_base_url(&parsed_url, creator_base_url);
        let window = self.lightweight_popup_window(scope, popup_id)?;
        let mut navigation_state =
            LightweightPopupDocumentState::new(initial_base_url, creator_policy_container);
        let opener_sandbox_policy = self
            .lightweight_popup_record(popup_id)
            .and_then(|record| record.opener_sandbox_policy);
        inherit_lightweight_popup_opener_sandbox(
            &mut navigation_state.policy_container.sandbox,
            opener_sandbox_policy,
        );
        let initiator_endpoint =
            lightweight_popup_initiator_endpoint(scope, opener, opener_child_handle);
        let previous_url =
            lightweight_popup_location_href(scope, window).unwrap_or_else(about_blank_url);
        let target_url = parsed_url;
        let document_target = if target_url.scheme() == "javascript" {
            LightweightPopupNavigationDocumentTarget::CurrentDocument
        } else {
            LightweightPopupNavigationDocumentTarget::NewDocument
        };
        let navigation_task = self.start_lightweight_popup_navigation_attempt(
            popup_id,
            target_url.clone(),
            document_target,
        )?;
        if target_url.scheme() == "javascript" {
            let source = crate::javascript_url::decoded_source(&target_url);
            self.queue_lightweight_popup_javascript_url_task(scope, navigation_task, source);
            return Some(window);
        }
        let document_owner = navigation_task.document_owner();
        self.apply_lightweight_popup_location_navigation(
            scope,
            popup_id,
            window,
            &target_url,
            crate::context_bootstrap::LocationNavigationKind::Assign,
            Some(&previous_url),
        );
        let queue_synthetic_load = if moli_url::is_about_blank(&target_url) {
            let storage_scope = self.lightweight_popup_storage_scope_for_initiated_navigation(
                scope,
                opener,
                opener_child_handle,
                &target_url,
                opener_sandbox_policy.is_some_and(|policy| policy.forces_opaque_origin),
            );
            navigation_state.reset_for_empty_document(target_url.clone());
            if !self.commit_lightweight_popup_document(
                scope,
                window,
                LightweightPopupDocumentCommit {
                    owner: document_owner,
                    location_url: target_url.clone(),
                    origin: if opener_sandbox_policy
                        .is_some_and(|policy| policy.forces_opaque_origin)
                    {
                        LightweightPopupDocumentCommitOrigin::FromNavigationResponse(
                            "null".to_owned(),
                        )
                    } else if let Some(inherited) = initiator_endpoint.and_then(|endpoint| {
                        self.window_access_origin_for_dispatch_scope(endpoint.dispatch_scope())
                    }) {
                        LightweightPopupDocumentCommitOrigin::InheritExact(inherited)
                    } else {
                        LightweightPopupDocumentCommitOrigin::FromNavigationResponse(
                            storage_scope.origin().to_owned(),
                        )
                    },
                    state: navigation_state,
                    storage_scope,
                    navigation_loader: None,
                },
            ) {
                return None;
            }
            if !self.lightweight_popup_committed_navigation_task_is_current(navigation_task) {
                return Some(window);
            }
            self.unregister_service_worker_popup_client(popup_id);
            self.install_lightweight_popup_empty_document(scope, popup_id, window, target_url);
            true
        } else {
            self.start_lightweight_popup_document_load(
                navigation_task,
                Request::get_with_url(target_url),
                previous_url,
                navigation_state,
                response,
            )
            .is_none()
        };
        if queue_synthetic_load {
            if !self.lightweight_popup_committed_navigation_task_is_current(navigation_task) {
                return Some(window);
            }
            self.queue_lightweight_popup_load_event(navigation_task);
        }
        Some(window)
    }

    pub(crate) fn lightweight_popup_window<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
        popup_id: u64,
    ) -> Option<v8::Local<'s, v8::Object>> {
        self.lightweight_popup_browsing_contexts
            .get(&popup_id)
            .map(|record| v8::Local::new(scope, &record.window_proxy))
    }

    pub(in crate::native_bridge::context_host) fn lightweight_popup_opener_endpoint(
        &self,
        popup_id: u64,
    ) -> Option<super::PendingWindowMessageEndpoint> {
        self.lightweight_popup_browsing_contexts
            .get(&popup_id)
            .and_then(|record| record.opener)
    }

    pub(crate) fn lightweight_popup_origin(&self, popup_id: u64) -> Option<String> {
        self.lightweight_popup_access_origin(popup_id)
            .map(|origin| origin.serialized_origin())
    }

    pub(in crate::native_bridge::context_host) fn lightweight_popup_access_origin(
        &self,
        popup_id: u64,
    ) -> Option<super::window_security_tokens::WindowAccessOrigin> {
        self.lightweight_popup_document_record(popup_id)
            .map(|document| document.access_origin.clone())
    }

    pub(crate) fn lightweight_popup_bound_web_storage_scope(
        &self,
        popup_id: u64,
    ) -> Option<super::child_frames::WebStorageScope> {
        self.lightweight_popup_document_record(popup_id)
            .map(|document| {
                let scope = &document.storage_scope;
                super::child_frames::WebStorageScope::from_parts(
                    scope.origin().to_owned(),
                    scope.area_key().to_owned(),
                    scope.storage_key().clone(),
                )
            })
    }

    fn lightweight_popup_location_url(&self, popup_id: u64) -> Option<Url> {
        self.lightweight_popup_browsing_contexts
            .get(&popup_id)
            .map(|record| record.location_url.clone())
    }

    pub(crate) fn lightweight_popup_document_url(&self, popup_id: u64) -> Option<Url> {
        self.lightweight_popup_document_record(popup_id)
            .map(|document| document.url.clone())
    }

    pub(crate) fn lightweight_popup_session_storage_store(
        &self,
        popup_id: u64,
    ) -> Option<SharedWebStorageStore> {
        match &self.lightweight_popup_record(popup_id)?.lifecycle {
            LightweightPopupLifecycle::Open(open) => Some(open.session_storage_store.clone()),
            LightweightPopupLifecycle::Closed => None,
        }
    }

    pub(crate) fn lightweight_popup_initial_empty_document_storage_key(
        &self,
        popup_id: u64,
    ) -> Option<MoliStorageKey> {
        let document = self.lightweight_popup_document_record(popup_id)?;
        moli_url::is_about_blank(&document.url)
            .then(|| document.storage_scope.storage_key().clone())
    }

    fn cloned_lightweight_popup_session_storage_store<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        opener: v8::Local<'s, v8::Object>,
        opener_child_handle: Option<DomHandle>,
        target_scope: &LightweightPopupStorageScope,
    ) -> SharedWebStorageStore {
        let opener_popup_id = lightweight_popup_id_from_window(scope, opener);
        let source_store = if let Some(popup_id) = opener_popup_id {
            let Some(store) = self.lightweight_popup_session_storage_store(popup_id) else {
                return new_shared_web_storage_store();
            };
            store
        } else {
            self.session_storage_store.clone()
        };
        let target_store = deep_clone_shared_web_storage_store(&source_store);
        let Some(source_scope) =
            self.lightweight_popup_opener_storage_scope(scope, Some(opener), opener_child_handle)
        else {
            return target_store;
        };
        if source_scope.origin() != target_scope.origin()
            || source_scope.area_key() == target_scope.area_key()
        {
            return target_store;
        }
        let entries = {
            let mut source = source_store.lock();
            source
                .sorted_keys_utf16(source_scope.area_key())
                .into_iter()
                .filter_map(|key| {
                    source
                        .get_item_utf16(source_scope.area_key(), &key)
                        .map(|value| (key, value))
                })
                .collect::<Vec<_>>()
        };
        {
            let mut target = target_store.lock();
            for (key, value) in entries {
                let _ = target.set_item_utf16(target_scope.area_key(), &key, &value);
            }
        }
        target_store
    }

    fn lightweight_popup_storage_scope_for_initiated_navigation<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        opener: Option<v8::Local<'s, v8::Object>>,
        opener_child_handle: Option<DomHandle>,
        target_url: &Url,
        sandbox_forces_opaque_origin: bool,
    ) -> LightweightPopupStorageScope {
        if sandbox_forces_opaque_origin {
            return self.lightweight_popup_opaque_storage_scope(target_url);
        }
        if moli_url::is_about_blank(target_url)
            && let Some(opener_scope) =
                self.lightweight_popup_opener_storage_scope(scope, opener, opener_child_handle)
        {
            if opener_scope.origin() == "null" {
                return opener_scope;
            }
            if opener_child_handle.is_none() {
                return opener_scope;
            }
            let storage_key = web_storage_key_for_child_about_blank_popup(&opener_scope);
            let area_key = web_storage_area_key_for_storage_key(&storage_key);
            return LightweightPopupStorageScope::new(
                opener_scope.origin().to_owned(),
                area_key,
                storage_key,
            );
        }
        LightweightPopupStorageScope::from_web_storage_scope(
            self.web_storage_scope_for_url_as_first_party(target_url),
        )
    }

    fn lightweight_popup_response_storage_scope(
        &mut self,
        final_url: &Url,
        response_content_security_policies: &[String],
        sandbox_forces_opaque_origin: bool,
    ) -> LightweightPopupStorageScope {
        if sandbox_forces_opaque_origin
            || content_security_policy_forces_opaque_origin(response_content_security_policies)
        {
            return self.lightweight_popup_opaque_storage_scope(final_url);
        }
        LightweightPopupStorageScope::from_web_storage_scope(
            self.web_storage_scope_for_url_as_first_party(final_url),
        )
    }

    fn lightweight_popup_opaque_storage_scope(
        &mut self,
        url: &Url,
    ) -> LightweightPopupStorageScope {
        let top_level_site = site_for_url(self.document_url());
        let relation = StoragePartitionRelation::from_sites(&site_for_url(url), &top_level_site);
        let storage_key = MoliStorageKey::new(
            "null".to_owned(),
            top_level_site,
            Some(
                self.browser_context_runtime
                    .next_web_storage_opaque_context_nonce(),
            ),
            relation,
        );
        LightweightPopupStorageScope::new(
            "null".to_owned(),
            web_storage_area_key_for_storage_key(&storage_key),
            storage_key,
        )
    }

    fn lightweight_popup_opener_storage_scope<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        opener: Option<v8::Local<'s, v8::Object>>,
        opener_child_handle: Option<DomHandle>,
    ) -> Option<LightweightPopupStorageScope> {
        if let Some(opener) = opener
            && let Some(popup_id) = lightweight_popup_id_from_window(scope, opener)
        {
            return self
                .lightweight_popup_bound_web_storage_scope(popup_id)
                .map(LightweightPopupStorageScope::from_web_storage_scope);
        }
        if let Some(handle) = opener_child_handle {
            let top_origin = origin_ascii_serialization(self.document_url());
            return self
                .child_browsing_context_web_storage_scope(handle, &top_origin)
                .map(LightweightPopupStorageScope::from_web_storage_scope);
        }
        Some(LightweightPopupStorageScope::from_web_storage_scope(
            self.top_web_storage_scope(),
        ))
    }

    pub(crate) fn active_lightweight_popup_base_url(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
    ) -> Option<Url> {
        active_lightweight_popup_id(scope)
            .and_then(|popup_id| self.lightweight_popup_base_url(scope, popup_id))
    }

    pub(crate) fn lightweight_popup_request_base_url(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
        popup_id: u64,
    ) -> Option<Url> {
        self.lightweight_popup_base_url(scope, popup_id)
    }

    pub(crate) fn active_lightweight_popup_content_security_policies(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
    ) -> Option<&[String]> {
        let popup_id = active_lightweight_popup_id(scope)?;
        Some(
            self.lightweight_popup_document_record(popup_id)?
                .state
                .policy_container
                .document_content_security_policies
                .as_slice(),
        )
    }

    pub(crate) fn active_lightweight_popup_policy_container(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
    ) -> Option<&DocumentPolicyContainer> {
        let popup_id = active_lightweight_popup_id(scope)?;
        self.lightweight_popup_document_record(popup_id)
            .map(|document| &document.state.policy_container)
    }

    pub(crate) fn lightweight_popup_policy_container(
        &self,
        popup_id: u64,
    ) -> Option<&DocumentPolicyContainer> {
        self.lightweight_popup_document_record(popup_id)
            .map(|document| &document.state.policy_container)
    }

    pub(crate) fn active_lightweight_popup_referrer_policy(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
    ) -> Option<&str> {
        self.active_lightweight_popup_policy_container(scope)
            .and_then(|policy| policy.referrer_policy.as_deref())
    }

    pub(crate) fn lightweight_popup_referrer_policy(&self, popup_id: u64) -> Option<&str> {
        self.lightweight_popup_document_record(popup_id)
            .and_then(|document| document.state.policy_container.referrer_policy.as_deref())
    }

    pub(crate) fn lightweight_popup_cross_origin_embedder_policy(
        &self,
        popup_id: u64,
    ) -> crate::cross_origin_isolation::CrossOriginEmbedderPolicy {
        self.lightweight_popup_document_record(popup_id)
            .map(|document| document.state.policy_container.cross_origin_embedder_policy)
            .unwrap_or_default()
    }

    pub(crate) fn lightweight_popup_document_isolation_policy(
        &self,
        popup_id: u64,
    ) -> crate::cross_origin_isolation::DocumentIsolationPolicy {
        self.lightweight_popup_document_record(popup_id)
            .map(|document| document.state.policy_container.document_isolation_policy)
            .unwrap_or_default()
    }

    pub(crate) fn lightweight_popup_cross_origin_isolated(&self, popup_id: u64) -> bool {
        self.lightweight_popup_document_record(popup_id)
            .is_some_and(|document| document.state.policy_container.cross_origin_isolated)
    }

    fn lightweight_popup_base_url(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
        popup_id: u64,
    ) -> Option<Url> {
        self.lightweight_popup_document_record(popup_id)
            .map(|document| document.state.base_url.clone())
            .or_else(|| {
                self.lightweight_popup_window(scope, popup_id)
                    .and_then(|window| lightweight_popup_location_href(scope, window))
            })
            .or_else(|| self.lightweight_popup_location_url(popup_id))
    }

    fn apply_lightweight_popup_location_navigation<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        popup_id: u64,
        window: v8::Local<'s, v8::Object>,
        target_url: &Url,
        kind: crate::context_bootstrap::LocationNavigationKind,
        current_url: Option<&Url>,
    ) {
        let effective_kind = lightweight_popup_effective_navigation_kind(current_url, kind);
        let base_url = self
            .lightweight_popup_base_url(scope, popup_id)
            .unwrap_or_else(|| target_url.clone());
        let document_referrer = self
            .lightweight_popup_document_record(popup_id)
            .map(|document| document.state.policy_container.document_referrer.clone())
            .unwrap_or_default();
        sync_lightweight_popup_window_location(
            scope,
            window,
            target_url.as_str(),
            &base_url,
            &document_referrer,
        );
        apply_local_window_location_navigation(scope, window, target_url, effective_kind);
        sync_window_location_history_navigation_runtime_surface(scope, window);
    }


}
