impl PageVm {
    pub(super) fn vm(&self) -> &ScriptVm {
        self.vm
            .as_ref()
            .expect("PageVm must retain a live ScriptVm until drop")
    }

    pub(super) fn vm_mut(&mut self) -> &mut ScriptVm {
        self.vm
            .as_mut()
            .expect("PageVm must retain a live ScriptVm until drop")
    }

    pub(super) fn renderer_backend_node_id_for_live_handle(
        &mut self,
        handle: DomHandle,
    ) -> Option<u32> {
        let document_id = self.vm().document_id_for_live_node_handle(handle)?;
        Some(self.renderer_backend_node_id_for_node_key(document_id, handle))
    }

    pub(super) fn renderer_backend_node_id_for_inspector_node(
        &mut self,
        host: DomHandle,
        inspector_identity: moli_page_types::DocumentNodeInspectorIdentity,
    ) -> Option<u32> {
        let document_id = self.vm().document_id_for_live_node_handle(host)?;
        Some(self.dom_agent_state.backend_node_id_for_inspector_node(
            document_id,
            host,
            inspector_identity,
        ))
    }

    fn renderer_backend_node_id_for_node_key(
        &mut self,
        document_id: DocumentId,
        handle: DomHandle,
    ) -> u32 {
        self.dom_agent_state
            .backend_node_id_for_node(document_id, handle)
    }

    pub(super) fn live_handle_for_renderer_backend_node_id(
        &mut self,
        backend_node_id: u32,
    ) -> Option<DomHandle> {
        let key = self.current_renderer_backend_node_key_for_id(backend_node_id)?;
        key.inspector_identity.is_none().then_some(key.handle)
    }

    pub(super) fn current_renderer_backend_node_key_for_id(
        &mut self,
        backend_node_id: u32,
    ) -> Option<backend_node_registry::RendererBackendNodeKey> {
        let key = self
            .dom_agent_state
            .backend_node_key_for_id(backend_node_id)?;
        let handle = key.handle;
        let current_document_id = self.vm().document_id_for_live_node_handle(handle);
        let node_exists = self.vm().document_runtime.dom_host().node(handle).is_some();
        let still_current = current_document_id == Some(key.document_id) && node_exists;
        let retained_detached = node_exists
            && self
                .dom_agent_state
                .backend_node_resolves_while_detached(backend_node_id);
        if still_current || retained_detached {
            return Some(key);
        }

        self.dom_agent_state
            .remove_stale_backend_node_id(backend_node_id, key);
        None
    }

    fn current_dom_agent_document_id(&self) -> Option<DocumentId> {
        self.vm()
            .current_main_document_task_owner()
            .map(|owner| owner.document_id)
            .or_else(|| {
                let document_handle = self
                    .vm()
                    .document_runtime
                    .dom_host()
                    .dom()
                    .document_node_id();
                self.vm().document_id_for_live_node_handle(document_handle)
            })
    }

    pub(crate) fn configure_document_dom_agent_session(
        &mut self,
        inspector_session_id: Option<&str>,
        include_whitespace: bool,
    ) {
        let document_id = self.current_dom_agent_document_id();
        self.dom_agent_state.set_include_whitespace(
            inspector_session_id,
            document_id,
            include_whitespace,
        );
    }

    pub(super) fn document_dom_agent_includes_whitespace(
        &self,
        inspector_session_id: Option<&str>,
    ) -> bool {
        self.dom_agent_state
            .includes_whitespace(inspector_session_id, self.current_dom_agent_document_id())
    }

    pub(super) fn discard_document_frontend_bindings(
        &mut self,
        inspector_session_id: Option<&str>,
    ) {
        let document_id = self.current_dom_agent_document_id();
        self.dom_agent_state
            .discard_frontend_bindings(inspector_session_id, document_id);
        #[cfg(feature = "devtools-protocol")]
        self.sync_devtools_dom_mutation_recording_interest();
    }

    #[cfg(feature = "devtools-protocol")]
    pub(in crate::runtime::page_vm) fn register_document_search_results(
        &mut self,
        inspector_session_id: Option<&str>,
        matches: Vec<dom_search::DocumentSearchMatch>,
    ) -> crate::RendererDomSearchRegistration {
        let include_whitespace = self.document_dom_agent_includes_whitespace(inspector_session_id);
        let document_handle = self
            .vm()
            .document_runtime
            .dom_host()
            .dom()
            .document_node_id();
        let document_is_published = self
            .renderer_backend_node_id_for_live_handle(document_handle)
            .is_some_and(|document_backend_node_id| {
                self.document_has_frontend_node_id_for_backend_node_id(
                    inspector_session_id,
                    document_backend_node_id,
                )
            });
        let mut nodes = Vec::with_capacity(matches.len());
        for search_match in matches {
            let (backend_node_id, is_whitespace_text) = match search_match {
                dom_search::DocumentSearchMatch::Live(handle) => {
                    let Some(backend_node_id) =
                        self.renderer_backend_node_id_for_live_handle(handle)
                    else {
                        continue;
                    };
                    let is_whitespace_text = super::page_dom::inspector_whitespace_text_node(
                        self.vm().document_runtime.dom_host(),
                        handle,
                    );
                    (backend_node_id, is_whitespace_text)
                }
                dom_search::DocumentSearchMatch::Generated {
                    host,
                    identity,
                    is_whitespace_text,
                } => {
                    let Some(backend_node_id) =
                        self.renderer_backend_node_id_for_inspector_node(host, identity)
                    else {
                        continue;
                    };
                    (backend_node_id, is_whitespace_text)
                }
            };
            let frontend_node_id = if document_is_published {
                self.document_frontend_node_id_for_backend_node_id_in_whitespace_projection(
                    inspector_session_id,
                    backend_node_id,
                    include_whitespace,
                    is_whitespace_text,
                )
            } else {
                // Chromium preserves the result count before a session has
                // requested its document, but keeps every result unbound.
                // Search must not become an implicit document publication path.
                0
            };
            nodes.push(crate::RendererDomSearchResultNode {
                frontend_node_id,
                backend_node_id,
            });
        }
        let document_id = self.current_dom_agent_document_id();
        self.dom_agent_state
            .register_search_results(inspector_session_id, document_id, nodes)
    }

    pub(super) fn document_frontend_node_id_for_backend_node_id(
        &mut self,
        inspector_session_id: Option<&str>,
        backend_node_id: u32,
    ) -> u32 {
        let document_id = self.current_dom_agent_document_id();
        let frontend_node_id = self.dom_agent_state.frontend_node_id_for_backend_node_id(
            inspector_session_id,
            document_id,
            backend_node_id,
        );
        #[cfg(feature = "devtools-protocol")]
        self.sync_devtools_dom_mutation_recording_interest();
        frontend_node_id
    }

    pub(super) fn document_frontend_node_id_for_backend_node_id_in_whitespace_projection(
        &mut self,
        inspector_session_id: Option<&str>,
        backend_node_id: u32,
        include_whitespace: bool,
        is_whitespace_text: bool,
    ) -> u32 {
        // Chromium keeps the node's backend identity and any search-result
        // position, but represents a node hidden from this session's Inspector
        // projection with frontend id 0. In particular, do not create a binding
        // that another command can use to re-expose the whitespace node.
        if !include_whitespace && is_whitespace_text {
            return 0;
        }
        self.document_frontend_node_id_for_backend_node_id(inspector_session_id, backend_node_id)
    }

    pub(super) fn document_has_frontend_node_id_for_backend_node_id(
        &mut self,
        inspector_session_id: Option<&str>,
        backend_node_id: u32,
    ) -> bool {
        let document_id = self.current_dom_agent_document_id();
        self.dom_agent_state
            .has_frontend_node_id_for_backend_node_id(
                inspector_session_id,
                document_id,
                backend_node_id,
            )
    }

    pub(super) fn document_node_children_requested(
        &mut self,
        inspector_session_id: Option<&str>,
        backend_node_id: u32,
    ) -> bool {
        let document_id = self.current_dom_agent_document_id();
        self.dom_agent_state
            .children_requested(inspector_session_id, document_id, backend_node_id)
    }

    pub(super) fn document_frontend_node_binding(
        &mut self,
        inspector_session_id: Option<&str>,
        frontend_node_id: u32,
    ) -> crate::RendererDomFrontendNodeBindingResolution {
        let document_id = self.current_dom_agent_document_id();
        self.dom_agent_state.frontend_node_binding(
            inspector_session_id,
            document_id,
            frontend_node_id,
        )
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn register_document_bidi_node_binding(
        &mut self,
        inspector_session_id: Option<&str>,
        shared_id: String,
        backend_node_id: u32,
    ) {
        let document_id = self.current_dom_agent_document_id();
        self.dom_agent_state.register_bidi_node_binding(
            inspector_session_id,
            document_id,
            shared_id,
            backend_node_id,
        );
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn document_bidi_node_binding(
        &mut self,
        inspector_session_id: Option<&str>,
        shared_id: &str,
    ) -> crate::RendererDomBidiNodeBindingResolution {
        let document_id = self.current_dom_agent_document_id();
        self.dom_agent_state
            .bidi_node_binding(inspector_session_id, document_id, shared_id)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn document_bidi_node_shared_id_for_backend_node_id(
        &mut self,
        inspector_session_id: Option<&str>,
        backend_node_id: u32,
    ) -> crate::RendererDomBidiNodeSharedIdResolution {
        let document_id = self.current_dom_agent_document_id();
        self.dom_agent_state
            .bidi_node_shared_id_for_backend_node_id(
                inspector_session_id,
                document_id,
                backend_node_id,
            )
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn document_search_results(
        &mut self,
        inspector_session_id: Option<&str>,
        search_id: &str,
        from_index: usize,
        to_index: usize,
    ) -> crate::RendererDomSearchResultsResolution {
        let document_id = self.current_dom_agent_document_id();
        self.dom_agent_state.search_results_slice(
            inspector_session_id,
            document_id,
            search_id,
            from_index,
            to_index,
        )
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn discard_document_search_results(
        &mut self,
        inspector_session_id: Option<&str>,
        search_id: &str,
    ) {
        let document_id = self.current_dom_agent_document_id();
        self.dom_agent_state
            .discard_search_results(inspector_session_id, document_id, search_id);
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn set_document_node_stack_traces_enabled(
        &mut self,
        inspector_session_id: Option<&str>,
        enabled: bool,
    ) {
        let document_id = self.current_dom_agent_document_id();
        self.dom_agent_state.set_node_stack_traces_enabled(
            inspector_session_id,
            document_id,
            enabled,
        );
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn document_node_stack_trace(
        &mut self,
        inspector_session_id: Option<&str>,
        frontend_node_id: u32,
    ) -> crate::RendererDomNodeStackTraceResolution {
        let document_id = self.current_dom_agent_document_id();
        let crate::RendererDomFrontendNodeBindingResolution::BackendNodeId(backend_node_id) = self
            .dom_agent_state
            .frontend_node_binding(inspector_session_id, document_id, frontend_node_id)
        else {
            return crate::RendererDomNodeStackTraceResolution::MissingNode;
        };
        let Some(key) = self
            .dom_agent_state
            .backend_node_key_for_id(backend_node_id)
        else {
            return crate::RendererDomNodeStackTraceResolution::MissingNode;
        };
        if Some(key.document_id) != document_id
            || key.inspector_identity.is_some()
            || self
                .vm()
                .document_runtime
                .dom_host()
                .node(key.handle)
                .is_none()
        {
            return crate::RendererDomNodeStackTraceResolution::MissingNode;
        }
        crate::RendererDomNodeStackTraceResolution::Found(
            self.dom_agent_state.node_creation_stack_trace(
                inspector_session_id,
                document_id,
                key.document_id,
                key.handle,
            ),
        )
    }

    pub(super) fn bind_file_chooser_activation_backend_node_id(
        &mut self,
        activation: &mut crate::RendererPendingFileChooserActivation,
    ) -> bool {
        let Some((handle, document_id)) = activation.live_node_source() else {
            return activation.backend_node_id != 0;
        };
        activation.node_id = Some(handle);
        activation.backend_node_id =
            self.renderer_backend_node_id_for_node_key(document_id, handle);
        assert!(
            self.dom_agent_state
                .retain_detached_backend_node_resolution(activation.backend_node_id),
            "file chooser backend node id must exist before it is exposed"
        );
        true
    }

    /// Returns the exact authority for the currently committed main Document.
    ///
    /// `PageVm` deliberately does not cache this value: `document.open()` and
    /// cross-document commits replace the owner generation inside `ScriptVm`.
    /// Looking it up here prevents orchestration code from retaining a stale
    /// Document authority while the Page-level request client remains stable.
    pub(super) fn main_document_resource_loader(&self) -> DocumentResourceLoader {
        self.vm()
            .current_main_document_resource_loader()
            .expect("a live PageVm must retain its committed Document resource authority")
    }

    pub(super) fn resource_task_runner(&self) -> crate::network::RendererResourceTaskRunner {
        self.main_document_resource_loader().task_runner()
    }

    pub(super) fn set_document_character_set(&mut self, character_set: impl Into<String>) {
        self.vm_mut()
            .document_runtime
            .set_document_character_set(character_set);
    }

    pub(super) fn script_execution_disabled(&self) -> bool {
        self.vm().script_execution_disabled()
    }

    pub(super) fn main_document_scripting_enabled(&self) -> bool {
        self.vm().document_runtime.document_scripting_enabled()
    }

    pub(crate) fn script_execution_control(
        &self,
    ) -> crate::script_execution_control::RendererScriptExecutionControl {
        self.vm().script_execution_control()
    }

    pub(crate) fn bind_script_execution_control(
        &mut self,
        control: crate::script_execution_control::RendererScriptExecutionControl,
    ) {
        self.vm_mut().bind_script_execution_control(control);
    }

    pub(super) fn set_target_stage(&mut self, stage: PageVmInitStage) {
        self.target_stage = stage;
    }

    #[cfg(test)]
    pub(super) async fn finish_post_parse_execution_on_named_owner_lane(
        mut self,
        work: Vec<PostParsePageOwnedWork>,
        stage: PageVmInitStage,
        started: Instant,
    ) -> Result<PageVmNavigationTurnOutcome> {
        debug_assert!(
            is_on_named_owner_execution_lane_for(&self.local_executor),
            "post-parse runtime finish must execute on the matching named owner lane"
        );
        self.set_target_stage(stage);
        let lifecycle_driver = {
            let PageVm {
                vm,
                page_task_queue,
                report,
                ..
            } = &mut self;
            vm.as_mut()
                .expect("PageVm must retain a live ScriptVm until drop")
                .start_post_parse_lifecycle_round(stage, page_task_queue, report, work)
                .await
        };
        if self.vm().has_pending_location_navigation() {
            return Ok(PageVmNavigationTurnOutcome::TriggeredNavigation);
        }
        let completion_action = self
            .drive_post_parse_lifecycle_loop_on_named_owner_lane(stage, lifecycle_driver)
            .await?;
        let triggered_navigation = matches!(
            completion_action,
            PostParseLifecycleCompletionAction::TriggeredNavigation
        );
        self.finish_post_parse_lifecycle_completion_on_named_owner_lane(
            stage,
            started,
            completion_action,
        )
        .await?;
        if triggered_navigation || self.vm().has_pending_location_navigation() {
            return Ok(PageVmNavigationTurnOutcome::TriggeredNavigation);
        }

        debug_assert!(
            is_on_named_owner_execution_lane_for(&self.local_executor),
            "phase-2 final handout must execute on the matching named owner lane"
        );
        Ok(PageVmNavigationTurnOutcome::Completed(Box::new(self)))
    }
}
