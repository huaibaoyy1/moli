impl JsContextHost {
    /// 设置轻量popup创建时UI状态；id为当前Page所有的窗口，is_popup为原生解析结果，返回空，未知id无操作；仅新建时调用。
    pub(crate) fn set_lightweight_popup_is_popup(&self, id: u64, is_popup: bool) { if let Some(record) = self.lightweight_popup_browsing_contexts.get(&id) { record.auxiliary_window.set_is_popup(is_popup); } }

    /// 查询轻量窗口BarProp可见性；id为owner标识，返回打开且非popup时true，未知/关闭返回false，无错误。
    pub(crate) fn lightweight_popup_bars_visible(&self, id: u64) -> bool { self.lightweight_popup_browsing_contexts.get(&id).is_some_and(|record| record.is_open() && !record.auxiliary_window.is_popup()) }

    pub(crate) fn has_pending_lightweight_popup_document_loads(&self) -> bool {
        !self.pending_lightweight_popup_document_loads.is_empty()
    }

    pub(crate) fn has_pending_lightweight_popup_resource_loads(&self) -> bool {
        self.has_pending_lightweight_popup_document_loads()
            || !self
                .pending_lightweight_popup_classic_script_loads
                .is_empty()
    }

    pub(crate) fn lightweight_popup_has_pending_document_load(&self, popup_id: u64) -> bool {
        self.pending_lightweight_popup_document_loads
            .values()
            .any(|pending| pending.target.task().popup_id() == popup_id)
    }

    pub(crate) fn lightweight_popup_has_pending_history_traversal(&self, popup_id: u64) -> bool {
        self.pending_lightweight_popup_document_loads
            .values()
            .any(|pending| {
                pending.target.task().popup_id() == popup_id && pending.history_traversal
            })
    }

    pub(crate) fn lightweight_popup_is_open(&self, popup_id: u64) -> bool {
        self.lightweight_popup_record(popup_id)
            .is_some_and(LightweightPopupBrowsingContextRecord::is_open)
    }

    pub(crate) fn open_lightweight_popup_ids(&self) -> Vec<u64> {
        let mut popup_ids = self
            .lightweight_popup_browsing_contexts
            .iter()
            .filter_map(|(popup_id, record)| record.is_open().then_some(*popup_id))
            .collect::<Vec<_>>();
        popup_ids.sort_unstable();
        popup_ids
    }

    pub(crate) fn navigate_lightweight_popup_window_to_url(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        popup_id: u64,
        target_url: Url,
        kind: crate::context_bootstrap::LocationNavigationKind,
    ) -> bool {
        if !self.lightweight_popup_is_open(popup_id)
            || self.lightweight_popup_window(scope, popup_id).is_none()
        {
            return false;
        }
        let (document_response, response) =
            self.auxiliary_document_response_channel(target_url.as_str());
        if target_url.scheme() != "javascript" {
            let window = self
                .lightweight_popup_record(popup_id)
                .unwrap()
                .auxiliary_window
                .clone();
            let kind = match kind {
                crate::context_bootstrap::LocationNavigationKind::Assign => {
                    crate::runtime::RendererAuxiliaryNavigationKind::Assign
                }
                crate::context_bootstrap::LocationNavigationKind::Replace => {
                    crate::runtime::RendererAuxiliaryNavigationKind::Replace
                }
                crate::context_bootstrap::LocationNavigationKind::Reload => {
                    crate::runtime::RendererAuxiliaryNavigationKind::Reload
                }
            };
            // Freeze the addressed window before any same-document event can
            // run script and request a second navigation. Protocol applies the
            // requests in this order, independently of the current active tab.
            self.append_live_turn_items(vec![crate::runtime::RendererOutputItem::OwnerAction(
                crate::runtime::RendererOwnerAction::NavigateAuxiliaryWindow {
                    window,
                    url: target_url.as_str().to_owned(),
                    kind,
                    document_response,
                },
            )]);
        }
        self.navigate_lightweight_popup_window_with_response(
            scope,
            popup_id,
            Request::get_with_url(target_url),
            kind,
            response,
        )
    }

    pub(crate) fn navigate_lightweight_popup_window_with_request(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        popup_id: u64,
        request: Request,
        kind: crate::context_bootstrap::LocationNavigationKind,
    ) -> bool {
        self.navigate_lightweight_popup_window_with_response(scope, popup_id, request, kind, None)
    }

    fn navigate_lightweight_popup_window_with_response(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        popup_id: u64,
        request: Request,
        kind: crate::context_bootstrap::LocationNavigationKind,
        response: Option<crate::runtime::AuxiliaryDocumentResponseReceiver>,
    ) -> bool {
        if !self.lightweight_popup_is_open(popup_id) {
            return false;
        }
        let Some(window) = self.lightweight_popup_window(scope, popup_id) else {
            return false;
        };
        let current_url = lightweight_popup_location_href(scope, window)
            .or_else(|| self.lightweight_popup_location_url(popup_id));
        let target_url = request.url.clone();
        let allows_fragment_navigation = request.method == "GET"
            && target_url.fragment().is_some()
            && !matches!(
                kind,
                crate::context_bootstrap::LocationNavigationKind::Reload
            );
        if allows_fragment_navigation
            && urls_refer_to_same_document_except_fragment(current_url.as_ref(), &target_url)
        {
            let previous_url = current_url.clone();
            let base_url = self
                .lightweight_popup_base_url(scope, popup_id)
                .unwrap_or_else(|| target_url.clone());
            let document_referrer = self
                .lightweight_popup_document_record(popup_id)
                .map(|document| document.state.policy_container.document_referrer.clone())
                .unwrap_or_default();
            let _ = self.set_lightweight_popup_same_document_url(popup_id, target_url.clone());
            sync_lightweight_popup_window_location(
                scope,
                window,
                target_url.as_str(),
                &base_url,
                &document_referrer,
            );
            if let Some(previous_url) = previous_url {
                self.dispatch_lightweight_popup_same_document_navigation_events(
                    scope,
                    popup_id,
                    window,
                    previous_url.as_str(),
                    target_url.as_str(),
                );
            }
            return true;
        }
        if allows_fragment_navigation
            && let Some(previous_url) =
                self.pending_lightweight_popup_same_document_previous_url(popup_id, &target_url)
        {
            let base_url = self
                .lightweight_popup_base_url(scope, popup_id)
                .unwrap_or_else(|| target_url.clone());
            let document_referrer = self
                .lightweight_popup_document_record(popup_id)
                .map(|document| document.state.policy_container.document_referrer.clone())
                .unwrap_or_default();
            if let Some(record) = self.lightweight_popup_record_mut(popup_id) {
                record.location_url = target_url.clone();
            }
            self.update_pending_lightweight_popup_previous_urls(popup_id, target_url.clone());
            sync_lightweight_popup_window_location(
                scope,
                window,
                target_url.as_str(),
                &base_url,
                &document_referrer,
            );
            self.dispatch_lightweight_popup_same_document_navigation_events(
                scope,
                popup_id,
                window,
                previous_url.as_str(),
                target_url.as_str(),
            );
            return true;
        }

        let previous_url = current_url.clone().unwrap_or_else(about_blank_url);
        if target_url.scheme() == "javascript" {
            let owner = self.entered_owner_dispatch_scope(scope);
            let csp_source = crate::javascript_url::csp_source(&target_url);
            if !self.allows_inline_javascript_navigation_by_csp(scope, owner, &csp_source) {
                return true;
            }
            let Some(navigation_task) = self.start_lightweight_popup_navigation_attempt(
                popup_id,
                target_url.clone(),
                LightweightPopupNavigationDocumentTarget::CurrentDocument,
            ) else {
                return false;
            };
            let source = crate::javascript_url::decoded_source(&target_url);
            self.queue_lightweight_popup_javascript_url_task(scope, navigation_task, source);
            return true;
        }
        let Some((mut navigation_state, storage_scope)) =
            self.lightweight_popup_document_commit_seed(popup_id)
        else {
            return false;
        };
        let Some(navigation_task) = self.start_lightweight_popup_navigation_attempt(
            popup_id,
            target_url.clone(),
            LightweightPopupNavigationDocumentTarget::NewDocument,
        ) else {
            return false;
        };
        let document_owner = navigation_task.document_owner();
        if moli_url::is_about_blank(&target_url) {
            navigation_state.reset_for_empty_document(target_url.clone());
            let inherited_origin = self
                .window_access_origin_for_dispatch_scope(self.entered_owner_dispatch_scope(scope));
            if !self.commit_lightweight_popup_document(
                scope,
                window,
                LightweightPopupDocumentCommit {
                    owner: document_owner,
                    location_url: target_url.clone(),
                    origin: inherited_origin.map_or(
                        LightweightPopupDocumentCommitOrigin::RetainCurrent,
                        LightweightPopupDocumentCommitOrigin::InheritExact,
                    ),
                    state: navigation_state,
                    storage_scope,
                    navigation_loader: None,
                },
            ) {
                return false;
            }
            if !self.lightweight_popup_committed_navigation_task_is_current(navigation_task) {
                return true;
            }
            self.unregister_service_worker_popup_client(popup_id);
            self.apply_lightweight_popup_location_navigation(
                scope,
                popup_id,
                window,
                &target_url,
                kind,
                current_url.as_ref(),
            );
            self.install_lightweight_popup_empty_document(scope, popup_id, window, target_url);
            self.queue_lightweight_popup_load_event(navigation_task);
            return true;
        }

        self.apply_lightweight_popup_location_navigation(
            scope,
            popup_id,
            window,
            &target_url,
            kind,
            current_url.as_ref(),
        );
        if self
            .start_lightweight_popup_document_load(
                navigation_task,
                request,
                previous_url,
                navigation_state,
                response,
            )
            .is_none()
        {
            self.queue_lightweight_popup_load_event(navigation_task);
        }
        true
    }

    pub(crate) fn queue_lightweight_popup_cross_document_traversal(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        popup_id: u64,
        target_url: &str,
        entry_seed: NavigationHistoryEntrySeed,
    ) -> bool {
        if !self.lightweight_popup_is_open(popup_id) {
            return false;
        }
        let Some(window) = self.lightweight_popup_window(scope, popup_id) else {
            return false;
        };
        let Some(target_url) = Url::parse(target_url).ok() else {
            return false;
        };
        let previous_url = lightweight_popup_location_href(scope, window)
            .or_else(|| self.lightweight_popup_location_url(popup_id))
            .unwrap_or_else(about_blank_url);
        let Some((mut navigation_state, storage_scope)) =
            self.lightweight_popup_document_commit_seed(popup_id)
        else {
            return false;
        };
        let Some(navigation_task) = self.start_lightweight_popup_navigation_attempt(
            popup_id,
            target_url.clone(),
            LightweightPopupNavigationDocumentTarget::NewDocument,
        ) else {
            return false;
        };
        let document_owner = navigation_task.document_owner();
        install_navigation_bootstrap_entry_for_holder(scope, window, &entry_seed);
        let base_url = self
            .lightweight_popup_base_url(scope, popup_id)
            .unwrap_or_else(|| target_url.clone());
        let document_referrer = navigation_state.policy_container.document_referrer.clone();
        sync_lightweight_popup_window_location(
            scope,
            window,
            target_url.as_str(),
            &base_url,
            &document_referrer,
        );
        if moli_url::is_about_blank(&target_url) {
            navigation_state.reset_for_empty_document(target_url.clone());
            if !self.commit_lightweight_popup_document(
                scope,
                window,
                LightweightPopupDocumentCommit {
                    owner: document_owner,
                    location_url: target_url.clone(),
                    // Traversal history does not yet persist an exact origin
                    // snapshot for lightweight popups. Keep the current exact
                    // origin instead of reconstructing one from about:blank.
                    origin: LightweightPopupDocumentCommitOrigin::RetainCurrent,
                    state: navigation_state,
                    storage_scope,
                    navigation_loader: None,
                },
            ) {
                return false;
            }
            if !self.lightweight_popup_committed_navigation_task_is_current(navigation_task) {
                return true;
            }
            self.unregister_service_worker_popup_client(popup_id);
            self.install_lightweight_popup_empty_document(scope, popup_id, window, target_url);
            self.queue_lightweight_popup_load_event(navigation_task);
            return true;
        }
        if let Some(load_id) = self.start_lightweight_popup_document_load(
            navigation_task,
            Request::get_with_url(target_url),
            previous_url,
            navigation_state,
            None,
        ) {
            if let Some(pending) = self
                .pending_lightweight_popup_document_loads
                .get_mut(&load_id)
            {
                pending.history_traversal = true;
            }
        } else {
            self.queue_lightweight_popup_load_event(navigation_task);
        }
        true
    }

    pub(crate) fn lightweight_popup_document_is_open(
        &self,
        document_handle: crate::document_runtime::DomHandle,
    ) -> bool {
        self.lightweight_popup_id_for_document_handle(document_handle)
            .is_some_and(|popup_id| self.lightweight_popup_is_open(popup_id))
    }

    pub(crate) fn current_lightweight_popup_document_owner(
        &self,
        popup_id: u64,
    ) -> Option<LightweightPopupDocumentOwner> {
        if !self.lightweight_popup_is_open(popup_id) {
            return None;
        }
        self.lightweight_popup_document_record(popup_id)
            .map(|document| document.owner)
    }

    pub(crate) fn lightweight_popup_document_owner_is_current(
        &self,
        owner: LightweightPopupDocumentOwner,
    ) -> bool {
        self.current_lightweight_popup_document_owner(owner.popup_id()) == Some(owner)
    }

    fn lightweight_popup_navigation_attempt_is_current(
        &self,
        task: LightweightPopupNavigationTaskToken,
    ) -> bool {
        self.lightweight_popup_is_open(task.popup_id())
            && self.lightweight_popup_navigation_id(task.popup_id()) == Some(task.navigation_id)
    }

    fn lightweight_popup_committed_navigation_task_is_current(
        &self,
        task: LightweightPopupNavigationTaskToken,
    ) -> bool {
        self.lightweight_popup_navigation_attempt_is_current(task)
            && self.lightweight_popup_document_owner_is_current(task.document_owner)
    }

    pub(crate) fn current_lightweight_popup_local_window_id(
        &self,
        popup_id: u64,
    ) -> Option<LightweightPopupLocalWindowId> {
        self.lightweight_popup_document_record(popup_id)
            .map(|document| document.local_window_id)
    }

    fn allocate_lightweight_popup_local_window_id(&mut self) -> LightweightPopupLocalWindowId {
        let id = LightweightPopupLocalWindowId::new(self.next_lightweight_popup_local_window_id);
        self.next_lightweight_popup_local_window_id = self
            .next_lightweight_popup_local_window_id
            .checked_add(1)
            .expect("lightweight popup LocalWindow id overflow");
        id
    }

    fn allocate_lightweight_popup_document_owner(
        &mut self,
        popup_id: u64,
    ) -> LightweightPopupDocumentOwner {
        let document_id = LightweightPopupDocumentId::new(self.next_lightweight_popup_document_id);
        self.next_lightweight_popup_document_id = self
            .next_lightweight_popup_document_id
            .wrapping_add(1)
            .max(1);
        LightweightPopupDocumentOwner::new(popup_id, document_id)
    }

    fn lightweight_popup_document_commit_seed(
        &self,
        popup_id: u64,
    ) -> Option<(LightweightPopupDocumentState, LightweightPopupStorageScope)> {
        let document = self.lightweight_popup_document_record(popup_id)?;
        Some((document.state.clone(), document.storage_scope.clone()))
    }

    fn commit_lightweight_popup_document<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        window: v8::Local<'s, v8::Object>,
        commit: LightweightPopupDocumentCommit,
    ) -> bool {
        let popup_id = commit.owner.popup_id();
        let committed_document_url = commit.location_url.clone();
        let committed_base_url = commit.state.base_url.clone();
        let Some(current_document) = self.lightweight_popup_document_record(popup_id) else {
            return false;
        };
        let changed_document = current_document.owner != commit.owner;
        let inherited_resource_authority = (changed_document && commit.navigation_loader.is_none())
            .then(|| {
                self.document_resource_loader_for_window_owner(
                    super::WindowDocumentOwner::LightweightPopup(current_document.owner),
                )
                .expect("synthetic popup Document requires its previous exact authority")
                .clone()
            });
        let retained_access_origin = current_document.access_origin.clone();
        let current_local_window_id = if changed_document {
            self.allocate_lightweight_popup_local_window_id()
        } else {
            current_document.local_window_id
        };
        let execution_context_owner = super::WindowExecutionContextOwner::LightweightPopup {
            popup_id,
            local_window_id: current_local_window_id,
        };
        let access_origin = match commit.origin {
            LightweightPopupDocumentCommitOrigin::RetainCurrent => retained_access_origin,
            LightweightPopupDocumentCommitOrigin::InheritExact(origin) => origin,
            LightweightPopupDocumentCommitOrigin::FromNavigationResponse(serialized_origin) => {
                if serialized_origin == "null" {
                    super::window_security_tokens::WindowAccessOrigin::opaque(
                        execution_context_owner,
                    )
                } else {
                    let Some(access_origin) =
                        super::window_security_tokens::WindowAccessOrigin::from_serialized_origin(
                            serialized_origin,
                            commit.state.document_domain_override.clone(),
                        )
                    else {
                        return false;
                    };
                    access_origin
                }
            }
        };
        let resource_context_origin = access_origin.serialized_origin();
        let transition = {
            let Some(record) = self.lightweight_popup_record_mut(popup_id) else {
                return false;
            };
            let LightweightPopupLifecycle::Open(open) = &mut record.lifecycle else {
                return false;
            };
            let retired_document = std::mem::replace(
                &mut open.document,
                LightweightPopupDocumentRecord {
                    owner: commit.owner,
                    local_window_id: current_local_window_id,
                    url: commit.location_url.clone(),
                    access_origin,
                    state: commit.state,
                    storage_scope: commit.storage_scope,
                    wrapper: None,
                    handle: None,
                    script_globals: HashMap::new(),
                    incomplete_child_frame_loads: HashSet::new(),
                    pending_load_event: None,
                    queued_load_event: None,
                    load_event_dispatched: false,
                },
            );
            record.location_url = commit.location_url;
            LightweightPopupDocumentTransition {
                retired_owner: changed_document.then_some(retired_document.owner),
                retired_local_window_id: changed_document
                    .then_some(retired_document.local_window_id),
                retired_document_handle: retired_document.handle,
                current_local_window_id,
            }
        };
        if changed_document {
            clear_lightweight_popup_window_document_event_state(scope, window);
        }
        if let Some(retired_document_handle) = transition.retired_document_handle {
            self.retire_lightweight_popup_document_handle(popup_id, retired_document_handle);
            self.clear_custom_element_registry_associations_for_document(retired_document_handle);
        }
        if let Some(retired_owner) = transition.retired_owner {
            self.retire_lightweight_popup_document_owner(retired_owner);
        }
        if changed_document {
            let resource_authority = match commit.navigation_loader {
                Some(loader) => {
                    let seed = loader.commit(committed_document_url.clone()).expect(
                        "successful popup navigation must commit its exact resource loader",
                    );
                    crate::network::context::DocumentResourceAuthoritySource::Navigation(seed)
                }
                None => crate::network::context::DocumentResourceAuthoritySource::Inherited(
                    inherited_resource_authority
                        .expect("synthetic popup Document must capture its previous authority"),
                ),
            };
            self.register_committed_document_resource_loader(
                crate::network::context::DocumentFetchContext::new(
                    super::WindowDocumentOwner::LightweightPopup(commit.owner),
                    committed_document_url,
                    committed_base_url,
                    resource_context_origin,
                ),
                resource_authority,
            );
        }
        if let Some(retired_local_window_id) = transition.retired_local_window_id {
            self.retire_lightweight_popup_local_window(popup_id, retired_local_window_id);
        }
        self.refresh_lightweight_popup_indexed_db_factory(scope, popup_id, window);
        tracing::debug!(
            retired_owner = ?transition.retired_owner,
            owner = ?commit.owner,
            retired_local_window_id = ?transition.retired_local_window_id,
            current_local_window_id = ?transition.current_local_window_id,
            "committed lightweight popup document and LocalWindow owner"
        );
        true
    }

    fn retire_lightweight_popup_document_owner(&mut self, owner: LightweightPopupDocumentOwner) {
        let _ = self
            .retire_document_resource_loader(super::WindowDocumentOwner::LightweightPopup(owner));
        self.finish_service_worker_clients_open_window_popup_with_null_for_owner(owner);
        self.retire_service_worker_window_document_owner(
            super::WindowDocumentOwner::LightweightPopup(owner),
        );
    }

    fn retire_lightweight_popup_local_window(
        &mut self,
        popup_id: u64,
        local_window_id: LightweightPopupLocalWindowId,
    ) {
        let execution_context_owner = super::WindowExecutionContextOwner::LightweightPopup {
            popup_id,
            local_window_id,
        };
        self.pending_history_traversal_admissions
            .retire_owner(execution_context_owner);
        let retired_timer_count = unsafe { &mut *self.runtime }
            .cancel_window_execution_context_timers(execution_context_owner);
        let retired_webcrypto_count =
            self.retire_webcrypto_execution_context_owner(execution_context_owner);
        self.retire_opfs_execution_context_owner(execution_context_owner);
        let retired_worker_count =
            self.retire_workers_for_execution_context_owner(execution_context_owner);
        let retired_shared_worker_count = self
            .disconnect_shared_worker_clients_for_execution_context_owner(execution_context_owner);
        let retired_xhr_count =
            self.retire_window_xhrs_for_execution_context_owner(execution_context_owner);
        let retired_fetch_count =
            self.retire_window_fetches_for_execution_context_owner(execution_context_owner);
        self.retire_window_event_sources_for_execution_context_owner(execution_context_owner);
        let retired_window_message_count =
            self.retire_window_messages_for_execution_context_owner(execution_context_owner);
        let retired_window_execution_context =
            self.retire_window_execution_context(execution_context_owner);
        let retired_broadcast_channel_count =
            self.close_broadcast_channels_for_execution_context_owner(execution_context_owner);
        let retired_websocket_count =
            self.retire_websockets_for_execution_context_owner(execution_context_owner);
        let retired_image_decode_count =
            self.retire_image_decode_requests_for_execution_context_owner(execution_context_owner);
        let retired_message_port_count =
            self.retire_message_ports_for_execution_context_owner(execution_context_owner);
        tracing::debug!(
            ?execution_context_owner,
            retired_timer_count,
            retired_webcrypto_count,
            retired_worker_count,
            retired_shared_worker_count,
            retired_xhr_count,
            aborted_fetch_count = retired_fetch_count.0,
            detached_keepalive_fetch_count = retired_fetch_count.1,
            retired_window_execution_context,
            retired_broadcast_channel_count,
            retired_websocket_count,
            retired_image_decode_count,
            retired_message_port_count,
            retired_window_message_count,
            "retired lightweight popup runtime objects with LocalWindow"
        );
    }

    fn refresh_lightweight_popup_indexed_db_factory<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        popup_id: u64,
        window: v8::Local<'s, v8::Object>,
    ) {
        let dispatch_scope = super::OwnerDispatchScope::LightweightPopup(popup_id);
        let storage_scope = self
            .lightweight_popup_document_record(popup_id)
            .map(|document| document.storage_scope.clone());
        let execution_context = self
            .register_lightweight_popup_execution_context(scope, popup_id)
            .then(|| self.current_registered_window_execution_context_identity(dispatch_scope))
            .flatten();
        let (Some(storage_scope), Some(execution_context)) = (storage_scope, execution_context)
        else {
            // Never retain a factory stamped for the popup's retired LocalWindow.
            set_object_slot(scope, window, "indexedDB", v8::undefined(scope).into());
            tracing::warn!(
                popup_id,
                "failed to bind popup IndexedDB to its exact LocalWindow"
            );
            return;
        };
        if !install_lightweight_popup_indexed_db_factory(
            scope,
            window,
            &storage_scope,
            execution_context,
        ) {
            set_object_slot(scope, window, "indexedDB", v8::undefined(scope).into());
            tracing::warn!(popup_id, "failed to install popup IndexedDB factory");
        }
    }

    fn start_lightweight_popup_navigation_attempt(
        &mut self,
        popup_id: u64,
        target_url: Url,
        document_target: LightweightPopupNavigationDocumentTarget,
    ) -> Option<LightweightPopupNavigationTaskToken> {
        let current_owner = self.current_lightweight_popup_document_owner(popup_id)?;
        let document_owner = match document_target {
            LightweightPopupNavigationDocumentTarget::CurrentDocument => current_owner,
            LightweightPopupNavigationDocumentTarget::NewDocument => {
                self.allocate_lightweight_popup_document_owner(popup_id)
            }
        };
        self.finish_service_worker_clients_open_window_popup_with_null_for_owner(current_owner);
        self.cancel_lightweight_popup_document_loads(popup_id);
        self.cancel_lightweight_popup_classic_script_loads(popup_id);
        let record = self
            .lightweight_popup_record_mut(popup_id)
            .expect("current popup document owner must belong to an open browsing context");
        record.navigation_id = LightweightPopupNavigationId::new(
            record
                .navigation_id
                .as_u64()
                .checked_add(1)
                .expect("lightweight popup navigation id space exhausted"),
        );
        record.location_url = target_url;
        Some(LightweightPopupNavigationTaskToken::from_parts(
            document_owner,
            record.navigation_id,
        ))
    }

    fn cancel_lightweight_popup_document_loads(&mut self, popup_id: u64) {
        let canceled_loads = self
            .pending_lightweight_popup_document_loads
            .iter()
            .filter_map(|(load_id, pending)| {
                (pending.target.task().popup_id() == popup_id).then_some(*load_id)
            })
            .collect::<Vec<_>>();
        for load_id in canceled_loads {
            self.pending_lightweight_popup_document_loads
                .remove(&load_id);
        }
    }

    fn cancel_lightweight_popup_classic_script_loads(&mut self, popup_id: u64) {
        let canceled_loads = self
            .pending_lightweight_popup_classic_script_loads
            .iter()
            .filter_map(|(load_id, pending)| {
                (pending.target.task().popup_id() == popup_id).then_some(*load_id)
            })
            .collect::<Vec<_>>();
        for load_id in canceled_loads {
            if let Some(pending) = self
                .pending_lightweight_popup_classic_script_loads
                .remove(&load_id)
            {
                pending.cancel_handle.cancel();
            }
        }
    }

    fn pending_lightweight_popup_same_document_previous_url(
        &self,
        popup_id: u64,
        target_url: &Url,
    ) -> Option<Url> {
        self.pending_lightweight_popup_document_loads
            .values()
            .find_map(|pending| {
                (pending.target.task().popup_id() == popup_id
                    && urls_refer_to_same_document_except_fragment(
                        Some(&pending.previous_url),
                        target_url,
                    ))
                .then(|| pending.previous_url.clone())
            })
    }

    fn update_pending_lightweight_popup_previous_urls(&mut self, popup_id: u64, target_url: Url) {
        for pending in self.pending_lightweight_popup_document_loads.values_mut() {
            if pending.target.task().popup_id() == popup_id {
                pending.previous_url = target_url.clone();
            }
        }
    }

    fn install_lightweight_popup_empty_document<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        popup_id: u64,
        window: v8::Local<'s, v8::Object>,
        document_url: Url,
    ) {
        clear_lightweight_popup_window_document_event_state(scope, window);
        self.clear_lightweight_popup_document_projection(popup_id);
        let base_url = self
            .lightweight_popup_base_url(scope, popup_id)
            .unwrap_or_else(|| document_url.clone());
        let document_referrer =
            if let Some(document) = self.lightweight_popup_document_record_mut(popup_id) {
                document.state.base_url = base_url.clone();
                document.state.policy_container.document_referrer.clone()
            } else {
                String::new()
            };
        let Some(document) =
            crate::dom_parser::parse_browsing_context_document_projection_from_source(
                scope,
                document_url,
                "<html><head></head><body></body></html>", // 与 Chromium 一致：初始空白弹窗没有 doctype（quirks）
                Some("text/html"),
                None,
                crate::parser::HtmlParser::with_scripting_enabled(
                    self.lightweight_popup_scripting_enabled(popup_id),
                ),
            )
        else {
            return;
        };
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
            &base_url,
            &document_referrer,
        );
        set_object_slot(scope, window, "document", document.into());
        let _ =
            self.set_lightweight_popup_document_wrapper(popup_id, v8::Global::new(scope, document));
    }


}
