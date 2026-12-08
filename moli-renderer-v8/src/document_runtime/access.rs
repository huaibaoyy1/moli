
impl DocumentRuntime {
    #[cfg(test)]
    /// Exposes the synchronous parser-blocking execution depth to contract
    /// tests; it is not a general measure of parser ownership or activity.
    pub(crate) fn parser_script_nesting_level(&self) -> usize {
        self.parser_reentry.script_nesting_level
    }

    #[cfg(test)]
    pub(crate) fn parser_pause_depth(&self) -> usize {
        self.parser_reentry.pause_depth
    }

    #[cfg(test)]
    pub(crate) fn is_parser_paused_for_reentry(&self) -> bool {
        self.parser_reentry.pause_depth > 0
    }

    #[cfg(test)]
    pub(crate) fn parser_insertion_session_depth(&self) -> usize {
        self.parser_reentry.insertion_session_depth
    }

    pub(crate) fn is_parser_insertion_session_active(&self) -> bool {
        self.parser_reentry.insertion_session_depth > 0
    }

    #[cfg(test)]
    fn active_parser_step_document_incarnation(
        &self,
    ) -> Option<DocumentRuntimeIncarnationIdentity> {
        self.parser_reentry
            .active_step_owner_guard
            .as_ref()
            .map(|guard| guard.document_incarnation.clone())
    }

    #[cfg(test)]
    pub(crate) fn active_parser_step_depth(&self) -> Option<usize> {
        self.parser_reentry
            .active_step_owner_guard
            .as_ref()
            .map(|guard| guard.depth)
    }

    pub(crate) fn should_checkpoint_before_parser_custom_element_constructor(&self) -> bool {
        self.parser_reentry.script_nesting_level == 0
    }

    pub(crate) fn enter_parser_script_nesting(&mut self) -> ParserScriptNestingGuard {
        let parser_session = self
            .current_parser_bridge()
            .map(|bridge| bridge.enter_parser_script_nesting());
        self.parser_reentry.script_nesting_level = self
            .parser_reentry
            .script_nesting_level
            .checked_add(1)
            .expect("parser script nesting level overflow");
        ParserScriptNestingGuard {
            runtime: self as *mut DocumentRuntime,
            _parser_session: parser_session,
        }
    }

    fn exit_parser_script_nesting(&mut self) {
        assert!(
            self.parser_reentry.script_nesting_level > 0,
            "parser script nesting guard exited without matching enter"
        );
        self.parser_reentry.script_nesting_level -= 1;
    }

    pub(crate) fn enter_parser_pause(&mut self) -> ParserPauseGuard {
        self.parser_reentry.pause_depth = self
            .parser_reentry
            .pause_depth
            .checked_add(1)
            .expect("parser pause depth overflow");
        ParserPauseGuard {
            runtime: self as *mut DocumentRuntime,
        }
    }

    fn exit_parser_pause(&mut self) {
        assert!(
            self.parser_reentry.pause_depth > 0,
            "parser pause guard exited without matching enter"
        );
        self.parser_reentry.pause_depth -= 1;
    }

    pub(crate) fn enter_parser_insertion_session(&mut self) -> ParserInsertionSessionGuard {
        self.parser_reentry.insertion_session_depth = self
            .parser_reentry
            .insertion_session_depth
            .checked_add(1)
            .expect("parser insertion session depth overflow");
        ParserInsertionSessionGuard {
            runtime: self as *mut DocumentRuntime,
        }
    }

    fn exit_parser_insertion_session(&mut self) {
        assert!(
            self.parser_reentry.insertion_session_depth > 0,
            "parser insertion session guard exited without matching enter"
        );
        self.parser_reentry.insertion_session_depth -= 1;
    }

    pub(crate) fn enter_throw_on_dynamic_markup_insertion(&mut self, document: DomHandle) {
        *self
            .parser_reentry
            .dynamic_markup_insertion_counters
            .entry(document)
            .or_insert(0) += 1;
    }

    pub(crate) fn exit_throw_on_dynamic_markup_insertion(&mut self, document: DomHandle) {
        let Some(counter) = self
            .parser_reentry
            .dynamic_markup_insertion_counters
            .get_mut(&document)
        else {
            return;
        };
        *counter = counter.saturating_sub(1);
        if *counter == 0 {
            self.parser_reentry
                .dynamic_markup_insertion_counters
                .remove(&document);
        }
    }

    pub(crate) fn has_throw_on_dynamic_markup_insertion_counter(
        &self,
        document: DomHandle,
    ) -> bool {
        self.parser_reentry
            .dynamic_markup_insertion_counters
            .get(&document)
            .is_some_and(|counter| *counter > 0)
    }

    /// Runs a synchronous parser step against the runtime-owned live DOM.
    ///
    /// This keeps the active Document-owner/depth guard owned by `DocumentRuntime`
    /// and guarantees the guard is released when the step returns or unwinds.
    #[track_caller]
    pub(crate) fn with_dom_host_parse_step<R>(&mut self, step: impl FnOnce(&mut Self) -> R) -> R {
        struct FinishParserStepOnDrop<'a> {
            runtime: &'a mut DocumentRuntime,
        }

        impl Drop for FinishParserStepOnDrop<'_> {
            fn drop(&mut self) {
                self.runtime.finish_dom_host_parse_step();
            }
        }

        self.begin_dom_host_parse_step();
        let guard = FinishParserStepOnDrop { runtime: self };
        step(&mut *guard.runtime)
    }

    /// Starts one synchronous parser step against the runtime-owned live DOM.
    ///
    /// Parser sinks do not receive this owner identity. They call back into
    /// `DocumentRuntime`, and each callback short-borrows the current DomHost
    /// after this runtime-private active step guard rejects a replaced
    /// Document incarnation.
    #[track_caller]
    pub(crate) fn begin_dom_host_parse_step(&mut self) {
        let document_incarnation = self.document_incarnation.clone();
        if let Some(active) = self.parser_reentry.active_step_owner_guard.as_mut() {
            assert_eq!(
                active.document_incarnation, document_incarnation,
                "nested parser steps must target the current Document incarnation"
            );
            active.depth = active
                .depth
                .checked_add(1)
                .expect("parser step depth overflow");
            return;
        }
        self.parser_reentry.active_step_owner_guard = Some(ParserStepOwnerGuard {
            document_incarnation,
            depth: 1,
        });
    }

    /// Finishes one synchronous parser step and marks parser-discovered work dirty.
    #[track_caller]
    pub(crate) fn finish_dom_host_parse_step(&mut self) {
        let guard = self
            .parser_reentry
            .active_step_owner_guard
            .as_mut()
            .expect("parser step must be active before finishing");
        assert!(
            guard.depth > 0,
            "parser step must be active before finishing"
        );
        guard.depth -= 1;
        if guard.depth == 0 {
            self.parser_reentry.active_step_owner_guard.take();
        }
    }

    #[track_caller]
    fn assert_active_parser_document_incarnation(&self) {
        let active = self
            .parser_reentry
            .active_step_owner_guard
            .as_ref()
            .expect("parser step must be active");
        assert_eq!(
            active.document_incarnation, self.document_incarnation,
            "parser step must target the current Document incarnation"
        );
    }

    #[track_caller]
    fn dom_host_mut_for_active_parser_step(&mut self) -> &mut DomHost {
        self.assert_active_parser_document_incarnation();
        self.dom_host.borrow_mut()
    }

    fn enter_structural_mutation(&mut self) -> StructuralMutationGuard {
        self.structural_mutation_depth = self
            .structural_mutation_depth
            .checked_add(1)
            .expect("structural mutation depth overflow");
        StructuralMutationGuard {
            runtime: self as *mut DocumentRuntime,
        }
    }

    fn exit_structural_mutation(&mut self) {
        assert!(
            self.structural_mutation_depth > 0,
            "structural mutation guard exited without matching enter"
        );
        self.structural_mutation_depth -= 1;
    }

    pub(crate) fn is_structural_mutation_active(&self) -> bool {
        self.structural_mutation_depth > 0
    }

    pub(crate) fn debug_assert_not_in_structural_mutation(&self, action: &str) {
        debug_assert!(
            !self.is_structural_mutation_active(),
            "{action} must run after structural mutation scope exits"
        );
    }

    #[track_caller]
    fn append_child_effects_in_structural_scope(
        &mut self,
        parent: DomHandle,
        child: DomHandle,
    ) -> DomMutationEffects {
        let _guard = self.enter_structural_mutation();
        self.dom_host.append_child_effects(parent, child)
    }

    #[track_caller]
    fn insert_before_effects_in_structural_scope(
        &mut self,
        parent: DomHandle,
        child: DomHandle,
        reference_child: Option<DomHandle>,
    ) -> DomMutationEffects {
        let _guard = self.enter_structural_mutation();
        self.dom_host
            .insert_before_effects(parent, child, reference_child)
    }

    #[track_caller]
    fn remove_child_effects_in_structural_scope(
        &mut self,
        parent: DomHandle,
        child: DomHandle,
    ) -> DomMutationEffects {
        let _guard = self.enter_structural_mutation();
        self.dom_host.remove_child_effects(parent, child)
    }

    #[track_caller]
    fn replace_child_with_self_effects_in_structural_scope(
        &mut self,
        parent: DomHandle,
        old_child: DomHandle,
    ) -> DomMutationEffects {
        let _guard = self.enter_structural_mutation();
        self.dom_host
            .replace_child_with_self_effects(parent, old_child)
    }

    #[track_caller]
    fn parser_append_child_effects_in_structural_scope(
        &mut self,
        parent: DomHandle,
        child: DomHandle,
    ) -> DomMutationEffects {
        self.assert_active_parser_document_incarnation();
        self.append_child_effects_in_structural_scope(parent, child)
    }

    #[track_caller]
    fn parser_insert_before_effects_in_structural_scope(
        &mut self,
        parent: DomHandle,
        child: DomHandle,
        reference_child: Option<DomHandle>,
    ) -> DomMutationEffects {
        self.assert_active_parser_document_incarnation();
        self.insert_before_effects_in_structural_scope(parent, child, reference_child)
    }

    #[track_caller]
    fn parser_remove_child_effects_in_structural_scope(
        &mut self,
        parent: DomHandle,
        child: DomHandle,
    ) -> DomMutationEffects {
        self.assert_active_parser_document_incarnation();
        self.remove_child_effects_in_structural_scope(parent, child)
    }

    pub(crate) fn node_is_connected_for_web_api(&self, handle: DomHandle) -> bool {
        custom_elements::is_shadow_including_rooted_in_document(self.dom_host.borrow(), handle)
    }
}

impl std::ops::Deref for LiveRuntimeDomHost {
    type Target = DomHost;

    #[track_caller]
    fn deref(&self) -> &Self::Target {
        self.borrow()
    }
}

impl std::ops::DerefMut for LiveRuntimeDomHost {
    #[track_caller]
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.borrow_mut()
    }
}

impl super::planning::ParserPlanningReadView for LiveRuntimeDomHost {
    fn parser_script_read(
        &self,
        node_id: NativeNodeId,
    ) -> Option<super::planning::ParserScriptRead> {
        self.borrow().parser_script_read(node_id)
    }

    fn is_connected(&self, node_id: NativeNodeId) -> bool {
        self.borrow().is_connected(node_id)
    }

    fn script_handles(&self) -> Vec<NativeNodeId> {
        self.borrow().script_handles()
    }

    fn document_order_script_handles(&self) -> Vec<NativeNodeId> {
        self.borrow().document_order_script_handles()
    }

    fn document_order_position(&self, node_id: NativeNodeId) -> Option<usize> {
        self.borrow().document_order_position(node_id)
    }

    fn final_url_clone(&self) -> Option<Url> {
        self.borrow().final_url_clone()
    }

    fn document_base_url_clone(&self) -> Option<Url> {
        <DomHost as super::planning::ParserPlanningReadView>::document_base_url_clone(self.borrow())
    }
}

impl super::stylesheet_blocking::StylesheetBlockingReadView for LiveRuntimeDomHost {
    fn stylesheet_element(
        &self,
        node_id: NativeNodeId,
    ) -> Option<super::stylesheet_blocking::StylesheetElementRead> {
        <DomHost as super::stylesheet_blocking::StylesheetBlockingReadView>::stylesheet_element(
            self.borrow(),
            node_id,
        )
    }

    fn child_ids(&self, node_id: NativeNodeId) -> Vec<NativeNodeId> {
        <DomHost as super::stylesheet_blocking::StylesheetBlockingReadView>::child_ids(
            self.borrow(),
            node_id,
        )
    }

    fn text_content(&self, node_id: NativeNodeId) -> Option<String> {
        self.borrow().text_content(node_id)
    }

    fn final_url_clone(&self) -> Option<Url> {
        <DomHost as super::stylesheet_blocking::StylesheetBlockingReadView>::final_url_clone(
            self.borrow(),
        )
    }

    fn document_base_url_clone(&self) -> Option<Url> {
        <DomHost as super::stylesheet_blocking::StylesheetBlockingReadView>::document_base_url_clone(
            self.borrow(),
        )
    }

    fn stylesheet_base_url_clone(&self, node_id: NativeNodeId) -> Option<Url> {
        <DomHost as super::stylesheet_blocking::StylesheetBlockingReadView>::stylesheet_base_url_clone(self.borrow(), node_id)
    }

    fn document_node_id(&self) -> NativeNodeId {
        self.borrow().document_node_id()
    }

    fn document_order_stylesheet_candidate_ids_before(
        &self,
        target_node_id: Option<NodeId>,
    ) -> Vec<NativeNodeId> {
        <DomHost as super::stylesheet_blocking::StylesheetBlockingReadView>::document_order_stylesheet_candidate_ids_before(
            self.borrow(),
            target_node_id,
        )
    }
}
