impl JsContextHost {

    pub(crate) fn stylesheet_owner_is_csp_blocked(&self, owner: DomHandle) -> bool {
        unsafe { &*self.runtime }.stylesheet_owner_is_csp_blocked(owner)
    }

    /// 子文档解析器插入节点后，按所属文档的策略检查 `<style>`、`<link>` 与 `style` 属性。
    pub(crate) fn apply_child_parser_style_csp(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        mutations: &crate::document_runtime::StyleCspMutations,
        stylesheet_owner_changes: &[crate::dom::native::DomStylesheetOwnerChange],
    ) {
        let host_ptr: *mut JsContextHost = self;
        // SAFETY: JsContextHost 由持有该 DocumentRuntime 的 ScriptVm 拥有。
        unsafe { &mut *self.runtime }.apply_child_parser_style_csp(
            scope,
            host_ptr,
            mutations,
            stylesheet_owner_changes,
        );
    }

    pub(crate) fn set_owner_style_sheet_csp_suppressed(
        &mut self,
        owner: DomHandle,
        suppressed: bool,
    ) -> bool {
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .set_owner_style_sheet_csp_suppressed_with_host(
                unsafe { &*dom_host },
                owner,
                suppressed,
            )
    }

    pub(crate) fn install_linked_stylesheet(
        &mut self,
        operation: crate::document_runtime::InstallLinkedStylesheet,
    ) {
        self.clear_layout_rect_cache();
        let (owner, request_url, prepared) = operation.into_parts();
        let live_stylesheet = if prepared.has_import_rules() {
            self.dom_host()
                .owner_document_handle(owner)
                .and_then(|document| {
                    self.create_live_stylesheet_from_parsed_source(document, prepared.source())
                })
        } else {
            let shared_contents = prepared.source().shared_initial_contents().expect(
                "no-import prepared linked stylesheet must retain its immutable parsed contents",
            );
            let stylesheet =
                self.create_live_stylesheet_from_shared_initial_contents(shared_contents);
            Some(stylesheet)
        };
        if let Some(stylesheet) = &live_stylesheet {
            let media = self
                .dom_host()
                .get_attribute(owner, "media")
                .unwrap_or_default();
            stylesheet.set_media_text(&media);
            stylesheet.set_disabled(self.dom_host().get_attribute(owner, "disabled").is_some());
            stylesheet.set_origin_clean(prepared.source().origin_clean());
        }
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .install_linked_stylesheet_source_and_live_owner_with_host(
                unsafe { &*dom_host },
                owner,
                &request_url,
                prepared.source().clone(),
                live_stylesheet,
            );
        self.queue_stylesheet_source_css_projection(owner);
    }

    pub(crate) fn linked_stylesheet_source_for_owner(
        &self,
        owner: DomHandle,
    ) -> Option<StyloStylesheetSource> {
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .linked_stylesheet_source_for_owner_with_host(unsafe { &*dom_host }, owner)
    }

    pub(crate) fn linked_live_stylesheet(
        &self,
        owner: DomHandle,
    ) -> Option<crate::live_stylesheet::LiveStylesheetRef> {
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .linked_live_stylesheet_with_host(unsafe { &*dom_host }, owner)
    }

    pub(crate) fn install_cached_linked_stylesheet_for_owner(
        &mut self,
        owner: DomHandle,
        request_url: &url::Url,
    ) -> bool {
        let dom_host = self.dom_host() as *const _;
        let Some(source) = self.style_engine.cached_linked_stylesheet_source_with_host(
            unsafe { &*dom_host },
            owner,
            request_url,
        ) else {
            return false;
        };
        let live_stylesheet = source
            .shared_initial_contents()
            .map(|shared_contents| {
                self.create_live_stylesheet_from_shared_initial_contents(shared_contents)
            })
            .or_else(|| {
                self.dom_host()
                    .owner_document_handle(owner)
                    .and_then(|document| {
                        self.create_live_stylesheet_from_parsed_source(document, &source)
                    })
            });
        if let Some(stylesheet) = &live_stylesheet {
            let media = unsafe { &*dom_host }
                .get_attribute(owner, "media")
                .unwrap_or_default();
            stylesheet.set_media_text(&media);
            stylesheet.set_disabled(
                unsafe { &*dom_host }
                    .get_attribute(owner, "disabled")
                    .is_some(),
            );
            stylesheet.set_origin_clean(source.origin_clean());
        }
        self.style_engine
            .install_linked_stylesheet_source_and_live_owner_with_host(
                unsafe { &*dom_host },
                owner,
                request_url,
                source,
                live_stylesheet,
            );
        self.queue_stylesheet_source_css_projection(owner);
        true
    }

    pub(crate) fn stylesheet_font_faces_for_owner(
        &self,
        owner: DomHandle,
    ) -> Option<std::sync::Arc<[crate::style_engine::StylesheetFontFaceDescriptor]>> {
        if self.author_styles_disabled() {
            return None;
        }
        let dom_host = self.dom_host();
        let element = dom_host.node(owner).and_then(Node::as_element)?;
        if !dom_host.is_connected(owner)
            || dom_host.get_attribute(owner, "disabled").is_some()
            || !crate::style_engine::stylesheet_owner_type_is_supported(element)
        {
            return None;
        }
        if dom_host.is_inline_style_sheet_owner(owner) {
            return self
                .owner_style_sheet_processing_source(owner)
                .map(|source| source.font_faces());
        }
        if element.is_html_element("link") {
            return self
                .linked_stylesheet_source_for_owner(owner)
                .map(|source| source.font_faces());
        }
        None
    }

    pub(crate) fn set_shadow_root_adopted_style_sheet_installations(
        &mut self,
        root: DomHandle,
        installations: Vec<AdoptedStyleSheetInstallation>,
    ) {
        self.clear_layout_rect_cache();
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .set_shadow_root_adopted_style_sheet_installations_with_host(
                unsafe { &*dom_host },
                root,
                installations,
            );
    }

    pub(crate) fn shadow_root_adopted_style_sheet_sources(
        &self,
        root: DomHandle,
    ) -> Vec<StyloStylesheetSource> {
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .shadow_root_adopted_style_sheet_sources_with_host(unsafe { &*dom_host }, root)
    }

    pub(crate) fn shadow_root_has_adopted_style_sheet_sources(&self, root: DomHandle) -> bool {
        self.style_engine
            .shadow_root_has_adopted_style_sheet_sources(self.dom_host(), root)
    }

    pub(crate) fn register_css_custom_property_for_document(
        &mut self,
        document: DomHandle,
        registration: CssCustomPropertyRegistration,
    ) -> Result<(), CssCustomPropertyRegistrationError> {
        self.clear_layout_rect_cache();
        let base_url = self.style_base_url_for_document(document);
        self.style_engine.register_css_custom_property_for_document(
            document,
            registration,
            base_url,
        )
    }

    pub(crate) fn validate_css_custom_property_registration_for_document(
        &self,
        document: DomHandle,
        registration: &CssCustomPropertyRegistration,
    ) -> style::stylist::RegisterCustomPropertyResult {
        let base_url = self.style_base_url_for_document(document);
        self.style_engine
            .validate_css_custom_property_registration(registration, base_url)
    }

    fn style_base_url_for_document(&self, document: DomHandle) -> url::Url {
        self.dom_host()
            .node(document)
            .and_then(Node::as_document)
            .map(|document_node| document_node.base_url().clone())
            .or_else(|| {
                (document == self.document_handle())
                    .then(|| self.dom_host().document_base_url())
                    .flatten()
            })
            .unwrap_or_else(|| self.document_url().clone())
    }

    pub(crate) fn registered_css_custom_property_registration(
        &self,
        document: DomHandle,
        name: &str,
    ) -> Option<CssCustomPropertyRegistration> {
        self.style_engine
            .registered_css_custom_property_registration_for_document(document, name)
    }

    pub(crate) fn script_css_custom_property_registration_records(
        &self,
        document: DomHandle,
    ) -> Vec<crate::style_engine::CssCustomPropertyRegistrationRecord> {
        self.style_engine
            .script_css_custom_property_registration_records_for_document(document)
    }

    pub(crate) fn computed_style_property_value_from_stylo(
        &self,
        handle: DomHandle,
        property: &str,
        pseudo_element: Option<&str>,
        inputs: &FullStyleWorldSnapshot,
        read_document: DomHandle,
        viewport: StyleViewport,
    ) -> Option<String> {
        #[cfg(test)]
        self.stylo_computed_style_property_reads.set(
            self.stylo_computed_style_property_reads
                .get()
                .saturating_add(1),
        );
        let document_context = self.style_source_document_context_for_read_document(read_document);
        self.style_engine
            .computed_style_property_value_with_document_context(
                self.dom_host(),
                self.document_url(),
                handle,
                property,
                pseudo_element,
                inputs,
                document_context.as_ref(),
                read_document,
                viewport,
            )
    }

    /// Runs a compatibility-only provenance probe against an isolated style
    /// engine. The probe must never replace or flush the page's retained
    /// Document style world.
    pub(crate) fn computed_style_property_value_from_ephemeral_stylo(
        &self,
        handle: DomHandle,
        property: &str,
        inputs: &FullStyleWorldSnapshot,
        read_document: DomHandle,
        viewport: StyleViewport,
    ) -> Option<String> {
        let document_context = self.style_source_document_context_for_read_document(read_document);
        let inputs = inputs.independent_style_engine_projection();
        crate::style_engine::MoliStyleEngine::new_with_author_styles_disabled(
            self.style_engine.author_styles_disabled(),
        )
        .computed_style_property_value_with_document_context(
            self.dom_host(),
            &self.document_url_for_handle(read_document),
            handle,
            property,
            None,
            &inputs,
            document_context.as_ref(),
            read_document,
            viewport,
        )
    }

    fn style_source_document_context(&self) -> OwnedStyleSourceDocumentContext {
        OwnedStyleSourceDocumentContext::new(self.document_handle()).with_child_documents(
            self.child_browsing_context_document_handles
                .values()
                .copied(),
        )
    }

    fn style_source_document_context_for_read_document(
        &self,
        read_document: DomHandle,
    ) -> OwnedStyleSourceDocumentContext {
        if read_document != self.document_handle()
            && self
                .lightweight_popup_id_for_document_handle(read_document)
                .is_some()
        {
            return OwnedStyleSourceDocumentContext::new(read_document);
        }
        self.style_source_document_context()
    }

    #[cfg(test)]
    pub(crate) fn drain_pending_style_invalidations_for_document_for_test(
        &self,
        document: DomHandle,
    ) {
        self.style_engine
            .drain_pending_style_invalidations_for_document_for_test(self.dom_host(), document);
    }

    pub(crate) fn drain_pending_style_invalidations_for_computed_style_read(&self) {
        let document_context = self.style_source_document_context();
        self.style_engine
            .drain_pending_style_invalidations_for_computed_style_read_with_document_context(
                self.dom_host(),
                self.document_handle(),
                document_context.as_ref(),
            );
    }

    pub(crate) fn drain_pending_style_invalidations_for_computed_style_read_for_document(
        &self,
        read_document: DomHandle,
    ) {
        if !self.rendering().styles { return; }
        let document_context = self.style_source_document_context_for_read_document(read_document);
        self.style_engine
            .drain_pending_style_invalidations_for_computed_style_read_with_document_context(
                self.dom_host(),
                read_document,
                document_context.as_ref(),
            );
    }

    pub(crate) fn drain_pending_style_invalidations_for_turn_exit(
        &self,
        boundary: crate::style_engine::StyleInvalidationTurnExitBoundary,
    ) {
        if !self.rendering().styles { return; }
        let document_context = self.style_source_document_context();
        self.style_engine
            .drain_pending_style_invalidations_for_turn_exit_with_document_context(
                self.dom_host(),
                document_context.as_ref(),
                boundary,
            );
        self.clear_layout_rect_cache();
    }

    pub(crate) fn style_target_context_epoch(&self) -> u64 {
        self.style_engine
            .target_context_epoch_for_document(self.document_handle())
    }

    pub(crate) fn computed_style_cache_generation_for_handle(&self, handle: DomHandle) -> u64 {
        let document = self
            .dom_host()
            .owner_document_handle(handle)
            .unwrap_or_else(|| self.document_handle());
        self.style_engine
            .computed_cache_generation_for_document(document)
    }

    pub(crate) fn retire_computed_style_for_inactive_handle(&self, handle: DomHandle) {
        self.style_engine
            .retire_computed_style_for_inactive_handle(handle);
    }

    pub(crate) fn stylesheet_resource_snapshot_for_document(
        &self,
        document: DomHandle,
    ) -> Option<StylesheetResourceSnapshot> {
        self.style_engine
            .stylesheet_resource_snapshot_for_document(document)
    }

    pub(crate) fn retained_stylesheet_query_snapshot_for_document(
        &self,
        document: DomHandle,
    ) -> Option<std::rc::Rc<FullStyleWorldSnapshot>> {
        self.style_engine
            .retained_stylesheet_query_snapshot_for_document(document)
    }

    #[cfg(test)]
    pub(crate) fn computed_style_cache_generation_for_document_for_test(
        &self,
        document: DomHandle,
    ) -> u64 {
        self.style_engine
            .computed_cache_generation_for_document_for_test(document)
    }

    #[cfg(debug_assertions)]
    pub(crate) fn computed_style_observation_input_epochs(
        &self,
        document: DomHandle,
        tree_scope_versions: crate::style_engine::StyleTreeScopeVersions,
    ) -> crate::style_engine::ComputedStyleObservationInputEpochs {
        self.style_engine.computed_style_observation_input_epochs(
            self.computed_style_observation_dependency_documents(document),
            self.dom_host().dom_version(),
            self.style_viewport_generation(),
            tree_scope_versions,
        )
    }

    #[cfg(debug_assertions)]
    pub(crate) fn complete_computed_style_observation(
        &self,
        document: DomHandle,
        input_epochs_before_read: &crate::style_engine::ComputedStyleObservationInputEpochs,
    ) {
        let tree_scope_versions =
            crate::style_engine::StyleTreeScopeVersions::current(self.dom_host(), Some(document));
        let input_epochs_after_read =
            self.computed_style_observation_input_epochs(document, tree_scope_versions);
        self.style_engine.complete_computed_style_observation(
            document,
            input_epochs_before_read,
            input_epochs_after_read,
        );
    }

    #[cfg(debug_assertions)]
    fn computed_style_observation_dependency_documents(
        &self,
        document: DomHandle,
    ) -> Vec<DomHandle> {
        let mut documents = Vec::new();
        let mut current = Some(document);
        while let Some(candidate) = current {
            if documents.contains(&candidate) {
                break;
            }
            documents.push(candidate);
            if candidate == self.document_handle() {
                break;
            }
            current = self
                .child_browsing_context_host_for_document_handle(candidate)
                .and_then(|frame| self.dom_host().owner_document_handle(frame));
        }
        documents
    }

    #[cfg(all(test, debug_assertions))]
    pub(crate) fn completed_style_observation_stability_check_count_for_document_for_test(
        &self,
        document: DomHandle,
    ) -> u64 {
        self.style_engine
            .completed_style_observation_stability_check_count_for_document_for_test(document)
    }

    #[cfg(test)]
    pub(crate) fn note_style_world_update_materialization_for_test(&self) {
        self.style_world_update_materializations.set(
            self.style_world_update_materializations
                .get()
                .saturating_add(1),
        );
    }

    #[cfg(test)]
    pub(crate) fn style_world_update_materializations_for_test(&self) -> u64 {
        self.style_world_update_materializations.get()
    }

    #[cfg(test)]
    pub(crate) fn note_style_world_full_snapshot_for_test(&self) {
        self.style_world_full_snapshots
            .set(self.style_world_full_snapshots.get().saturating_add(1));
    }

    #[cfg(test)]
    pub(crate) fn style_world_full_snapshots_for_test(&self) -> u64 {
        self.style_world_full_snapshots.get()
    }

    #[cfg(test)]
    pub(crate) fn note_style_world_document_scope_materialization_for_test(&self) {
        self.style_world_document_scope_materializations.set(
            self.style_world_document_scope_materializations
                .get()
                .saturating_add(1),
        );
    }

    #[cfg(test)]
    pub(crate) fn style_world_document_scope_materializations_for_test(&self) -> u64 {
        self.style_world_document_scope_materializations.get()
    }

    #[cfg(test)]
    pub(crate) fn note_style_world_shadow_scope_materialization_for_test(&self) {
        self.style_world_shadow_scope_materializations.set(
            self.style_world_shadow_scope_materializations
                .get()
                .saturating_add(1),
        );
    }

    #[cfg(test)]
    pub(crate) fn style_world_shadow_scope_materializations_for_test(&self) -> u64 {
        self.style_world_shadow_scope_materializations.get()
    }

    #[cfg(test)]
    pub(crate) fn inline_style_base_url_count_for_document_for_test(
        &self,
        document: DomHandle,
    ) -> usize {
        self.style_engine
            .inline_style_base_url_count_for_document_for_test(document)
    }

    #[cfg(test)]
    pub(crate) fn computed_style_cache_entry_count_for_document_for_test(
        &self,
        document: DomHandle,
    ) -> usize {
        self.style_engine
            .computed_style_cache_entry_count_for_document_for_test(document)
    }

    #[cfg(test)]
    pub(crate) fn active_document_style_world_count_for_test(&self) -> usize {
        self.style_engine
            .active_document_style_world_count_for_test()
    }

    #[cfg(test)]
    pub(crate) fn document_style_world_is_active_for_test(&self, document: DomHandle) -> bool {
        self.style_engine
            .document_style_world_is_active_for_test(document)
    }

    #[cfg(test)]
    pub(crate) fn retained_style_system_rebuild_count_for_document_for_test(
        &self,
        document: DomHandle,
    ) -> u64 {
        self.style_engine
            .retained_style_system_rebuild_count_for_document_for_test(document)
    }

    #[cfg(test)]
    pub(crate) fn retained_style_system_update_count_for_document_for_test(
        &self,
        document: DomHandle,
    ) -> u64 {
        self.style_engine
            .retained_style_system_update_count_for_document_for_test(document)
    }

    #[cfg(test)]
    pub(crate) fn retained_stylist_identity_for_document_for_test(
        &self,
        document: DomHandle,
    ) -> u64 {
        self.style_engine
            .retained_stylist_identity_for_document_for_test(document)
    }

    #[cfg(test)]
    pub(crate) fn retained_shadow_scope_flush_count_for_document_for_test(
        &self,
        document: DomHandle,
        root: DomHandle,
    ) -> Option<u64> {
        self.style_engine
            .retained_shadow_scope_flush_count_for_document_for_test(document, root)
    }

    #[cfg(test)]
    pub(crate) fn pending_style_invalidation_work_item_count_for_document_for_test(
        &self,
        document: DomHandle,
    ) -> usize {
        self.style_engine
            .pending_style_invalidation_work_item_count_for_document_for_test(document)
    }

    pub(crate) fn computed_style_snapshot_from_stylo_after_style_update(
        &self,
        handle: DomHandle,
        inputs: &FullStyleWorldSnapshot,
        read_document: DomHandle,
        viewport: StyleViewport,
    ) -> Option<crate::style_engine::StyloComputedStyleSnapshot> {
        let document_context = self.style_source_document_context_for_read_document(read_document);
        self.style_engine
            .computed_style_snapshot_after_style_update_with_document_context(
                self.dom_host(),
                self.document_url(),
                handle,
                inputs,
                document_context.as_ref(),
                read_document,
                viewport,
            )
    }

    pub(crate) fn computed_style_snapshot_from_current_observation(
        &self,
        handle: DomHandle,
        read_document: DomHandle,
        viewport: StyleViewport,
        environment: StyloStyleEnvironment,
        tree_scope_versions: crate::style_engine::StyleTreeScopeVersions,
    ) -> StyleObservationSnapshot {
        let document_context = self.style_source_document_context_for_read_document(read_document);
        self.style_engine
            .computed_style_snapshot_from_current_observation(
                self.dom_host(),
                self.document_url(),
                handle,
                environment,
                document_context.as_ref(),
                read_document,
                viewport,
                tree_scope_versions,
            )
    }

    pub(crate) fn computed_style_snapshot_with_world_update(
        &self,
        handle: DomHandle,
        inputs: &PreparedStyleWorldUpdate,
        read_document: DomHandle,
    ) -> Option<crate::style_engine::StyloComputedStyleSnapshot> {
        let document_context = self.style_source_document_context_for_read_document(read_document);
        self.style_engine
            .computed_style_snapshot_after_world_update(
                self.dom_host(),
                self.document_url(),
                handle,
                inputs,
                document_context.as_ref(),
                read_document,
            )
    }

    pub(crate) fn computed_pseudo_style_snapshot_from_current_observation(
        &self,
        handle: DomHandle,
        pseudo_element: &str,
        read_document: DomHandle,
    ) -> Option<crate::style_engine::StyloComputedStyleSnapshot> {
        let document_context = self.style_source_document_context_for_read_document(read_document);
        self.style_engine
            .computed_pseudo_style_snapshot_from_current_observation(
                self.dom_host(),
                self.document_url(),
                handle,
                pseudo_element,
                document_context.as_ref(),
                read_document,
            )
    }

    pub(crate) fn computed_anonymous_style_snapshot_from_current_observation(
        &self,
        owner: DomHandle,
        parent_style: &style::properties::ComputedValues,
        anonymous_kind: crate::style_engine::StyloAnonymousBoxKind,
        read_document: DomHandle,
    ) -> Option<crate::style_engine::StyloComputedStyleSnapshot> {
        let document_context = self.style_source_document_context_for_read_document(read_document);
        self.style_engine
            .computed_anonymous_style_snapshot_from_current_observation(
                self.dom_host(),
                self.document_url(),
                owner,
                parent_style,
                anonymous_kind,
                document_context.as_ref(),
                read_document,
            )
    }

    #[cfg(test)]
    pub(crate) fn stylo_computed_style_property_reads_for_test(&self) -> u64 {
        self.stylo_computed_style_property_reads.get()
    }

    #[cfg(test)]
    pub(crate) fn note_style_observation_environment_resolution_for_test(&self) {
        self.style_observation_environment_resolutions.set(
            self.style_observation_environment_resolutions
                .get()
                .saturating_add(1),
        );
    }

    #[cfg(test)]
    pub(crate) fn style_observation_environment_resolutions_for_test(&self) -> u64 {
        self.style_observation_environment_resolutions.get()
    }

    pub(crate) fn set_document_url(&mut self, url: url::Url) -> bool {
        let document = self.document_handle();
        let inherited_base = (self.main_document_is_initial_empty()
            && moli_url::is_about_blank(&url))
        .then(|| {
            self.dom_host()
                .node(document)
                .and_then(|node| node.as_document())
                .map(|document| document.fallback_base_url().clone())
        })
        .flatten();
        let target_change = DocumentRuntime::set_document_url(self, url);
        if let Some(base) = inherited_base {
            self.dom_host_mut()
                .set_document_fallback_base_url_for_handle(document, Some(base));
        }
        if let Some((previous_target, next_target)) = target_change {
            self.note_target_style_activity(previous_target, next_target);
        }
        target_change.is_some()
    }

    pub(crate) fn set_dom_document_url_for_handle(
        &mut self,
        document_handle: DomHandle,
        url: url::Url,
    ) -> bool {
        let previous_target = self.dom_host().document_target_element(document_handle);
        let changed = self
            .dom_host_mut()
            .set_document_url_for_handle(document_handle, url);
        let next_target = self.dom_host().document_target_element(document_handle);
        if changed && previous_target != next_target {
            self.note_target_style_activity(previous_target, next_target);
        }
        changed
    }

    pub(crate) fn set_dom_document_content_type_for_handle(
        &mut self,
        document_handle: DomHandle,
        content_type: impl Into<String>,
    ) -> bool {
        self.dom_host_mut()
            .set_document_content_type_for_handle(document_handle, content_type)
    }

    pub(crate) fn set_dom_document_ready_state_for_handle(
        &mut self,
        document_handle: DomHandle,
        ready_state: DocumentReadyState,
    ) -> bool {
        self.dom_host_mut()
            .set_document_ready_state_for_handle(document_handle, ready_state)
    }

    pub(crate) fn note_focus_style_activity(
        &mut self,
        previous: Option<DomHandle>,
        next: Option<DomHandle>,
    ) {
        let dom_host = self.dom_host() as *const _;
        let emulated_media = self.emulated_media().clone();
        let viewport = self.style_viewport();
        self.style_engine.invalidate_for_focus_change_with_viewport(
            unsafe { &*dom_host },
            previous,
            next,
            &emulated_media,
            viewport,
        );
    }

    pub(crate) fn note_focus_style_activity_with_previous_focus_within(
        &mut self,
        previous: Option<DomHandle>,
        next: Option<DomHandle>,
        previous_focus_within: Option<Vec<DomHandle>>,
    ) {
        let dom_host = self.dom_host() as *const _;
        let emulated_media = self.emulated_media().clone();
        let viewport = self.style_viewport();
        self.style_engine
            .invalidate_for_focus_change_with_previous_focus_within_and_viewport(
                unsafe { &*dom_host },
                previous,
                next,
                previous_focus_within,
                &emulated_media,
                viewport,
            );
    }

    pub(crate) fn note_target_style_activity(
        &mut self,
        previous: Option<DomHandle>,
        next: Option<DomHandle>,
    ) {
        let dom_host = self.dom_host() as *const _;
        let emulated_media = self.emulated_media().clone();
        let viewport = self.style_viewport();
        self.style_engine
            .invalidate_for_target_change_with_viewport(
                unsafe { &*dom_host },
                previous,
                next,
                &emulated_media,
                viewport,
            );
    }

    pub(crate) fn note_element_state_style_activity_with_old_state(
        &mut self,
        element: DomHandle,
        state: StyloElementState,
        old_state: Option<StyloElementState>,
    ) {
        let dom_host = self.dom_host() as *const _;
        let emulated_media = self.emulated_media().clone();
        let viewport = self.style_viewport();
        self.style_engine
            .invalidate_for_element_state_change_with_old_state_and_viewport(
                unsafe { &*dom_host },
                element,
                state,
                old_state,
                &emulated_media,
                viewport,
            );
    }

    pub(crate) fn set_hovered_element_for_input(&mut self, hit: Option<DomHandle>) -> bool {
        let next = hover_chain_for_input_hit(self, hit);
        let previous = self.dom_host().hovered_element_handles();
        if previous == next {
            return false;
        }
        let changed = previous
            .iter()
            .chain(&next)
            .copied()
            .filter(|handle| previous.contains(handle) != next.contains(handle))
            .collect::<Vec<_>>();
        let old_states = changed
            .iter()
            .map(|handle| (*handle, self.retained_current_element_state(*handle)))
            .collect::<Vec<_>>();
        if !self.dom_host().set_hovered_element_handles(next) {
            return false;
        }
        for (handle, old_state) in old_states {
            self.note_element_state_style_activity_with_old_state(
                handle,
                StyloElementState::HOVER,
                old_state,
            );
        }
        // Hover changes the source style, not the published rendered world.
        // Geometry reads and pointer phases keep consuming the retained
        // snapshot until a fresh visual publication replaces it.
        self.invalidate_layout_after_interaction_state_change();
        true
    }

    pub(crate) fn note_custom_state_style_activity(
        &mut self,
        element: DomHandle,
        state_name: &str,
        old_custom_states: Vec<String>,
    ) {
        self.note_custom_states_style_activity(
            element,
            vec![state_name.to_owned()],
            old_custom_states,
        );
    }

    pub(crate) fn note_custom_states_style_activity(
        &mut self,
        element: DomHandle,
        state_names: Vec<String>,
        old_custom_states: Vec<String>,
    ) {
        let dom_host = self.dom_host() as *const _;
        let emulated_media = self.emulated_media().clone();
        let viewport = self.style_viewport();
        self.style_engine
            .invalidate_for_custom_state_change_with_viewport(
                unsafe { &*dom_host },
                element,
                state_names,
                old_custom_states,
                &emulated_media,
                viewport,
            );
    }

    pub(crate) fn set_media_paused(&mut self, handle: DomHandle, paused: bool) -> bool {
        let old_state = self.retained_current_element_state(handle);
        let changed =
            unsafe { DocumentRuntime::set_media_paused(&mut *self.runtime, handle, paused) };
        if changed {
            self.note_element_state_style_activity_with_old_state(
                handle,
                StyloElementState::PAUSED,
                old_state,
            );
        }
        changed
    }

    pub(crate) fn set_media_error_code(
        &mut self,
        handle: DomHandle,
        error_code: Option<u32>,
    ) -> bool {
        unsafe { DocumentRuntime::set_media_error_code(&mut *self.runtime, handle, error_code) }
    }

    pub(crate) fn set_media_muted(&mut self, handle: DomHandle, muted: bool) -> bool {
        let old_state = self.retained_current_element_state(handle);
        let changed =
            unsafe { DocumentRuntime::set_media_muted(&mut *self.runtime, handle, muted) };
        if changed {
            self.note_element_state_style_activity_with_old_state(
                handle,
                StyloElementState::MUTED,
                old_state,
            );
        }
        changed
    }

    pub(crate) fn set_media_seeking(&mut self, handle: DomHandle, seeking: bool) -> bool {
        let old_state = self.retained_current_element_state(handle);
        let changed =
            unsafe { DocumentRuntime::set_media_seeking(&mut *self.runtime, handle, seeking) };
        if changed {
            self.note_element_state_style_activity_with_old_state(
                handle,
                StyloElementState::SEEKING,
                old_state,
            );
        }
        changed
    }

    pub(crate) fn retained_current_element_state(
        &self,
        element: DomHandle,
    ) -> Option<StyloElementState> {
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .retained_current_element_state(unsafe { &*dom_host }, element)
    }

    pub(crate) fn set_input_value(&mut self, handle: DomHandle, value: &str) -> bool {
        self.clear_text_control_change_pending(handle);
        let old_state = self.retained_current_element_state(handle);
        let container_old_states = self.retained_old_states_for_validity_container_change(handle);
        let changed =
            unsafe { DocumentRuntime::set_input_value(&mut *self.runtime, handle, value) };
        if changed {
            self.note_input_value_state_style_activity(handle, old_state, &container_old_states);
        }
        changed
    }

    pub(crate) fn set_input_value_with_dirty(
        &mut self,
        handle: DomHandle,
        value: &str,
        dirty: bool,
    ) -> bool {
        self.clear_text_control_change_pending(handle);
        let old_state = self.retained_current_element_state(handle);
        let container_old_states = self.retained_old_states_for_validity_container_change(handle);
        let changed = unsafe {
            DocumentRuntime::set_input_value_with_dirty(&mut *self.runtime, handle, value, dirty)
        };
        if changed {
            self.note_input_value_state_style_activity(handle, old_state, &container_old_states);
        }
        changed
    }

    pub(crate) fn set_input_value_from_user_edit(
        &mut self,
        handle: DomHandle,
        value: &str,
    ) -> bool {
        let old_state = self.retained_current_element_state(handle);
        let container_old_states = self.retained_old_states_for_validity_container_change(handle);
        let changed = unsafe {
            DocumentRuntime::set_input_value_from_user_edit(&mut *self.runtime, handle, value)
        };
        if changed {
            self.note_input_value_state_style_activity(handle, old_state, &container_old_states);
        }
        changed
    }

    pub(crate) fn set_autofilled(&mut self, handle: DomHandle, autofilled: bool) -> bool {
        let old_state = self.retained_current_element_state(handle);
        let changed =
            unsafe { DocumentRuntime::set_autofilled(&mut *self.runtime, handle, autofilled) };
        if changed {
            self.note_element_state_style_activity_with_old_state(
                handle,
                StyloElementState::AUTOFILL,
                old_state,
            );
        }
        changed
    }

    pub(crate) fn set_web_mcp_activity(&mut self, handle: DomHandle, form: bool, submit: bool) {
        let old_state = self.retained_current_element_state(handle);
        if unsafe {
            DocumentRuntime::set_web_mcp_activity(&mut *self.runtime, handle, form, submit)
        } {
            self.note_element_state_style_activity_with_old_state(
                handle,
                StyloElementState::TOOL_FORM_ACTIVE | StyloElementState::TOOL_SUBMIT_ACTIVE,
                old_state,
            );
        }
    }

    fn note_input_value_state_style_activity(
        &mut self,
        handle: DomHandle,
        old_state: Option<StyloElementState>,
        container_old_states: &[(DomHandle, StyloElementState)],
    ) {
        self.note_element_state_style_activity_with_old_state(
            handle,
            StyloElementState::AUTOFILL
                | StyloElementState::PLACEHOLDER_SHOWN
                | StyloElementState::LTR
                | StyloElementState::RTL
                | StyloElementState::INRANGE
                | StyloElementState::OUTOFRANGE
                | StyloElementState::VALIDITY_STATES,
            old_state,
        );
        for (container, old_state) in container_old_states {
            self.note_element_state_style_activity_with_old_state(
                *container,
                StyloElementState::VALIDITY_STATES,
                Some(*old_state),
            );
        }
    }

    pub(crate) fn set_checked_state(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        checked: bool,
    ) -> bool {
        let old_states = self.retained_old_states_for_checked_state_change(handle, checked);
        unsafe {
            DocumentRuntime::set_checked_state_with_old_states(
                &mut *self.runtime,
                scope,
                host_ptr,
                handle,
                checked,
                &old_states,
            )
        }
    }

    pub(crate) fn set_checked_state_with_dirty(
        &mut self,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        checked: bool,
        dirty: bool,
    ) -> bool {
        let old_states = self.retained_old_states_for_checked_state_change(handle, checked);
        unsafe {
            DocumentRuntime::set_checked_state_with_dirty_and_old_states(
                &mut *self.runtime,
                host_ptr,
                handle,
                checked,
                dirty,
                &old_states,
            )
        }
    }

    fn retained_old_states_for_checked_state_change(
        &self,
        handle: DomHandle,
        checked: bool,
    ) -> Vec<(DomHandle, StyloElementState)> {
        self.dom_host()
            .checked_state_change_candidate_handles(handle, checked)
            .into_iter()
            .filter_map(|candidate| {
                self.retained_current_element_state(candidate)
                    .map(|state| (candidate, state))
            })
            .collect()
    }

    fn retained_old_states_for_validity_container_change(
        &self,
        handle: DomHandle,
    ) -> Vec<(DomHandle, StyloElementState)> {
        let mut containers = Vec::new();
        if let Some(form) = self.dom_host().form_control_owner(handle) {
            push_unique_handle(&mut containers, form);
        }
        let mut current = self.dom_host().parent_node(handle);
        while let Some(parent) = current {
            if self.dom_host().is_html_element_named(parent, "form")
                || self.dom_host().is_html_element_named(parent, "fieldset")
            {
                push_unique_handle(&mut containers, parent);
            }
            current = self.dom_host().parent_node(parent);
        }
        containers
            .into_iter()
            .filter_map(|container| {
                self.retained_current_element_state(container)
                    .map(|state| (container, state))
            })
            .collect()
    }

    fn validity_containers_for_child_list_mutations(
        &self,
        effects: &[StyleMutationEffect],
    ) -> Vec<DomHandle> {
        let mut containers = Vec::new();
        for effect in effects {
            let StyleMutationEffect::ChildList { parent, .. } = effect else {
                continue;
            };
            let mut current = Some(*parent);
            while let Some(handle) = current {
                if self.dom_host().is_html_element_named(handle, "form")
                    || self.dom_host().is_html_element_named(handle, "fieldset")
                {
                    push_unique_handle(&mut containers, handle);
                }
                current = self.dom_host().parent_node(handle);
            }
        }
        containers
    }

    pub(crate) fn note_style_mutation_effects(&mut self, effects: &[StyleMutationEffect]) {
        if style_mutation_effects_affect_layout_metric(effects) {
            self.clear_layout_rect_cache();
        }
        let validity_containers = self.validity_containers_for_child_list_mutations(effects);
        let dom_host = self.dom_host() as *const _;
        let emulated_media = self.emulated_media().clone();
        let viewport = self.style_viewport();
        self.style_engine.invalidate_for_mutations_with_viewport(
            unsafe { &*dom_host },
            effects,
            &emulated_media,
            viewport,
        );
        for container in validity_containers {
            // Child-list effects are produced after the tree splice, so the
            // previous aggregate validity is unavailable. An absent old state
            // deliberately selects the conservative state invalidation path.
            self.note_element_state_style_activity_with_old_state(
                container,
                StyloElementState::VALIDITY_STATES,
                None,
            );
        }
    }

    pub(crate) fn note_element_inline_style_subtree_activity(&mut self, root: DomHandle) {
        self.clear_layout_rect_cache();
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .invalidate_inline_style_subtree(unsafe { &*dom_host }, root);
    }

    pub(crate) fn note_style_subtree_context_change(&mut self, root: DomHandle) {
        self.clear_layout_rect_cache();
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .invalidate_style_subtree(unsafe { &*dom_host }, root);
    }

    pub(crate) fn migrate_inline_style_metadata_in_subtree(&mut self, root: DomHandle) {
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .migrate_inline_style_metadata_subtree_with_host(unsafe { &*dom_host }, root);
    }

    pub(crate) fn ensure_element_inline_style_base_url(
        &mut self,
        handle: DomHandle,
        base_url: url::Url,
    ) {
        let dom_host = self.dom_host() as *const _;
        self.style_engine.ensure_inline_style_base_url_with_host(
            unsafe { &*dom_host },
            handle,
            base_url,
        );
    }

    pub(crate) fn set_element_inline_style_base_url(
        &mut self,
        handle: DomHandle,
        base_url: url::Url,
    ) {
        let dom_host = self.dom_host() as *const _;
        self.style_engine.set_inline_style_base_url_with_host(
            unsafe { &*dom_host },
            handle,
            base_url,
        );
    }

    pub(crate) fn existing_element_inline_style_base_url(
        &self,
        handle: DomHandle,
    ) -> Option<url::Url> {
        self.style_engine
            .inline_style_base_url_with_host(self.dom_host(), handle)
    }

    pub(crate) fn clear_element_inline_style_base_url(&mut self, handle: DomHandle) {
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .clear_inline_style_base_url_with_host(unsafe { &*dom_host }, handle);
    }

    pub(crate) fn set_element_inline_style_resolution_text(
        &mut self,
        handle: DomHandle,
        text: String,
    ) {
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .set_inline_style_resolution_text_with_host(unsafe { &*dom_host }, handle, text);
    }

    pub(crate) fn clear_element_inline_style_resolution_text(&mut self, handle: DomHandle) {
        let dom_host = self.dom_host() as *const _;
        self.style_engine
            .clear_inline_style_resolution_text_with_host(unsafe { &*dom_host }, handle);
    }

    pub(crate) fn set_element_inline_style_csp_state(
        &mut self,
        handle: DomHandle,
        state: crate::style_engine::InlineStyleCspState,
    ) -> bool {
        let dom_host = self.dom_host() as *const _;
        let changed = self.style_engine.set_inline_style_csp_state_with_host(
            unsafe { &*dom_host },
            handle,
            state,
        );
        if changed {
            self.note_element_inline_style_subtree_activity(handle);
        }
        changed
    }

    pub(crate) fn element_inline_style_csp_state(
        &self,
        handle: DomHandle,
    ) -> crate::style_engine::InlineStyleCspState {
        self.style_engine
            .inline_style_csp_state_with_host(self.dom_host(), handle)
    }

    pub(crate) fn element_inline_style_declaration_state(
        &self,
        handle: DomHandle,
    ) -> Option<&crate::css_style::CssInlineStyleDeclarationState> {
        self.inline_style_declarations.get(&handle)
    }

    pub(crate) fn set_element_inline_style_declaration_state(
        &mut self,
        handle: DomHandle,
        state: crate::css_style::CssInlineStyleDeclarationState,
    ) {
        self.inline_style_declarations.insert(handle, state);
    }

    pub(crate) fn clear_element_inline_style_declaration_state(&mut self, handle: DomHandle) {
        self.inline_style_declarations.remove(&handle);
        self.clear_element_inline_style_resolution_text(handle);
    }

    pub(crate) fn set_element_inline_style_current_base_url(&mut self, handle: DomHandle) {
        let base_url = self.element_inline_style_base_url(handle);
        self.set_element_inline_style_base_url(handle, base_url);
    }

    pub(crate) fn mark_disconnected_shadow_roots_in_subtree(&mut self, root: DomHandle) {
        for shadow_root in self.shadow_roots_in_subtree(root) {
            self.disconnected_shadow_roots.insert(shadow_root);
        }
    }

    pub(crate) fn clear_disconnected_shadow_roots_in_subtree(&mut self, root: DomHandle) {
        for shadow_root in self.shadow_roots_in_subtree(root) {
            self.disconnected_shadow_roots.remove(&shadow_root);
        }
    }

    pub(crate) fn shadow_root_is_disconnected_for_style(&self, root: DomHandle) -> bool {
        self.disconnected_shadow_roots.contains(&root)
    }

    pub(crate) fn shadow_roots_in_subtree(&self, root: DomHandle) -> Vec<DomHandle> {
        let mut roots = Vec::new();
        let mut stack = vec![root];
        while let Some(handle) = stack.pop() {
            if let Some(shadow_root) = self.dom_host().shadow_root_handle(handle) {
                roots.push(shadow_root);
                stack.push(shadow_root);
            }
            let mut child = self.dom_host().first_child(handle);
            while let Some(current) = child {
                stack.push(current);
                child = self.dom_host().next_sibling(current);
            }
        }
        roots
    }

    pub(crate) fn permission_state(&self, permission_name: &str) -> &str {
        let current_origin = unsafe {
            (&*self.runtime)
                .document_url()
                .origin()
                .ascii_serialization()
        };
        self.permission_state_for_origins(permission_name, &current_origin, &current_origin)
    }

    /// 判断是否已有针对该权限的运行期授权；参数为权限名，不区分来源。
    pub(crate) fn has_permission_override(&self, permission_name: &str) -> bool {
        self.permission_overrides.iter().any(|entry| permission_override_name(entry).is_some_and(|name| permission_names_match(name, permission_name)))
    }

    pub(crate) fn permission_state_for_origins(
        &self,
        permission_name: &str,
        requesting_origin: &str,
        embedding_origin: &str,
    ) -> &str {
        let mut default_state = None;

        for override_entry in self.permission_overrides.iter().rev() {
            let Some(name) = permission_override_name(override_entry) else {
                continue;
            };
            if !permission_names_match(name, permission_name) {
                continue;
            }

            let Some(configured_embedding_origin) = override_entry.origin.as_deref() else {
                if default_state.is_none() {
                    default_state = Some(override_entry.setting.as_str());
                }
                continue;
            };
            let configured_requesting_origin = override_entry
                .embedded_origin
                .as_deref()
                .unwrap_or(configured_embedding_origin);
            if configured_embedding_origin == embedding_origin
                && configured_requesting_origin == requesting_origin
            {
                return override_entry.setting.as_str();
            }
        }

        default_state.unwrap_or_else(|| default_permission_state(permission_name))
    }

    pub(crate) fn set_network_offline(&mut self, offline: bool) {
        self.network_offline = offline;
        if let Some(resource_loader) = self.current_main_document_resource_loader() {
            resource_loader
                .request_client()
                .set_network_offline(offline);
        }
        for worker in self.workers.values() {
            if let super::workers::WorkerExecutionState::Running { handle } = &worker.execution {
                handle.set_network_offline(offline);
            }
        }
    }

    pub(crate) fn network_offline(&self) -> bool {
        self.network_offline
    }

    pub(crate) fn set_bypass_service_worker(&mut self, bypass: bool) {
        if let Some(resource_loader) = self.current_main_document_resource_loader() {
            resource_loader
                .request_client()
                .set_bypass_service_worker(bypass);
        }
    }

    pub(crate) fn set_cache_disabled(&mut self, disabled: bool) {
        if let Some(resource_loader) = self.current_main_document_resource_loader() {
            resource_loader
                .request_client()
                .set_cache_disabled(disabled);
        }
        for worker in self.workers.values() {
            if let super::workers::WorkerExecutionState::Running { handle } = &worker.execution {
                handle.set_cache_disabled(disabled);
            }
        }
    }

    pub(crate) fn set_blocked_url_patterns(&mut self, patterns: &[String]) {
        self.blocked_url_patterns = patterns.to_vec();
        if let Some(resource_loader) = self.current_main_document_resource_loader() {
            resource_loader
                .request_client()
                .set_blocked_url_patterns(patterns);
        }
        for worker in self.workers.values() {
            if let super::workers::WorkerExecutionState::Running { handle } = &worker.execution {
                handle.set_blocked_url_patterns(patterns);
            }
        }
    }

    pub(crate) fn blocked_url_patterns(&self) -> &[String] {
        &self.blocked_url_patterns
    }

    pub(crate) fn is_url_blocked(&self, url: &url::Url) -> bool {
        let value = url.as_str();
        self.blocked_url_patterns
            .iter()
            .any(|pattern| moli_fetch::url_pattern_matches(pattern, value))
    }

    pub(crate) fn set_fetch_subresource_interception(
        &mut self,
        enabled: bool,
        resource_type: Option<SubresourceResourceType>,
    ) {
        self.fetch_subresource_interception_enabled = enabled;
        self.fetch_subresource_interception_resource_type = resource_type;
        for worker in self.workers.values() {
            if let super::workers::WorkerExecutionState::Running { handle } = &worker.execution {
                handle.set_fetch_subresource_interception(enabled, resource_type);
            }
        }
    }

    pub(crate) fn should_intercept_subresource(
        &self,
        resource_type: SubresourceResourceType,
    ) -> bool {
        self.fetch_subresource_interception_enabled
            && self
                .fetch_subresource_interception_resource_type
                .is_none_or(|expected| expected.has_same_cdp_fetch_interception_type(resource_type))
    }

    pub(crate) fn fetch_subresource_interception_enabled(&self) -> bool {
        self.fetch_subresource_interception_enabled
    }

    pub(crate) fn fetch_subresource_interception_resource_type(
        &self,
    ) -> Option<SubresourceResourceType> {
        self.fetch_subresource_interception_resource_type
    }
}

fn style_mutation_effects_affect_layout_metric(effects: &[StyleMutationEffect]) -> bool {
    effects.iter().any(|effect| match effect {
        StyleMutationEffect::Attribute { name, .. } => {
            StyleAttributeImpact::for_attribute_name(name).affects_layout_metric()
        }
        StyleMutationEffect::ConnectedSubtrees { .. }
        | StyleMutationEffect::DisconnectedSubtrees { .. }
        | StyleMutationEffect::SlotAssignment { .. }
        | StyleMutationEffect::CharacterData { .. }
        | StyleMutationEffect::ChildList { .. } => true,
    })
}

/// 未经授权时各权限的默认状态；参数为已校验的权限名，返回 `granted`/`denied`/`prompt`。
pub(crate) fn default_permission_state(permission_name: &str) -> &'static str {
    match permission_name {
        // Chrome 154 新用户目录下未经授权时的实测状态。
        "background-fetch" | "background-sync" | "accelerometer" | "gyroscope" | "magnetometer" | "screen-wake-lock" | "clipboard-write" | "payment-handler" | "storage-access" | "keyboard-lock" | "pointer-lock" => "granted",
        "periodic-background-sync" => "denied",
        _ => "prompt",
    }
}
