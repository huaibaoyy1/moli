impl JsContextHost {
    pub(crate) fn install_page_task_capabilities(
        &self,
        capabilities: super::JsContextHostPageTaskCapabilities,
    ) {
        assert!(
            self.page_task_capabilities.set(capabilities).is_ok(),
            "PageVm must install its complete Page task capability set exactly once"
        );
    }

    pub(crate) fn page_websocket_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageWebSocketSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before opening a WebSocket",
            )
            .websocket()
    }

    pub(crate) fn page_modulepreload_start_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageModulepreloadStartSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before child modulepreload discovery",
            )
            .modulepreload_start()
    }

    pub(crate) fn page_child_module_dependency_fetch_start_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageChildModuleDependencyFetchStartSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before child module dependency discovery",
            )
            .child_module_dependency_fetch_start()
    }

    pub(crate) fn page_child_module_script_terminal_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageChildModuleScriptTerminalSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before child module terminal routing",
            )
            .child_module_script_terminal()
    }

    pub(crate) fn page_dynamic_import_owner_action_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageDynamicImportOwnerActionSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before child dynamic-import work",
            )
            .dynamic_import_owner_action()
    }

    pub(crate) fn page_broadcast_channel_delivery_sender(
        &self,
    ) -> crate::page_task_queue::RendererPageBroadcastChannelDeliverySender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before script execution",
            )
            .dom_manipulation()
            .broadcast_channel_delivery()
    }

    pub(crate) fn page_storage_event_delivery_sender(
        &self,
    ) -> crate::page_task_queue::RendererPageStorageEventDeliverySender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before Web Storage mutation",
            )
            .dom_manipulation()
            .storage_event_delivery()
    }

    pub(crate) fn page_hash_change_delivery_sender(
        &self,
    ) -> crate::page_task_queue::RendererPageHashChangeDeliverySender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before fragment navigation",
            )
            .dom_manipulation()
            .hash_change_delivery()
    }

    pub(crate) fn page_popup_load_event_sender(
        &self,
    ) -> crate::page_task_queue::RendererPagePopupLoadEventSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before popup load admission",
            )
            .dom_manipulation()
            .popup_load_event()
    }

    pub(crate) fn page_file_entry_file_callback_sender(
        &self,
    ) -> crate::page_task_queue::RendererPageFileEntryFileCallbackSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before FileSystemFileEntry.file callback admission",
            )
            .dom_manipulation()
            .file_entry_file_callback()
    }

    pub(crate) fn page_file_reading_sender(
        &self,
    ) -> crate::page_task_queue::RendererPageFileReadingSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before FileSystemDirectoryReader.readEntries admission",
            )
            .file_reading()
            .clone()
    }

    /// 页面任务能力尚未装好（页面已拆除或仅脚本环境）时返回 `None`。
    pub(crate) fn page_misc_platform_api_sender_if_installed(
        &self,
    ) -> Option<crate::page_task_queue::RendererPageMiscPlatformApiSender> {
        self.page_task_capabilities
            .get()
            .map(|capabilities| capabilities.misc_platform_api().clone())
    }

    pub(crate) fn page_misc_platform_api_sender(
        &self,
    ) -> crate::page_task_queue::RendererPageMiscPlatformApiSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before miscellaneous-platform callback admission",
            )
            .misc_platform_api()
            .clone()
    }

    pub(crate) fn page_view_transition_update_sender(
        &self,
    ) -> crate::page_task_queue::RendererPageViewTransitionUpdateSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before queuing a view-transition update callback",
            )
            .dom_manipulation()
            .view_transition_update()
    }

    pub(crate) fn page_element_toggle_event_sender(
        &self,
    ) -> crate::page_task_queue::RendererPageElementToggleEventSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before queuing an element toggle event",
            )
            .dom_manipulation()
            .element_toggle_event()
    }

    pub(crate) fn page_image_load_event_sender(
        &self,
    ) -> crate::page_task_queue::RendererPageImageLoadEventSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before queuing an image load event",
            )
            .dom_manipulation()
            .image_load_event()
    }

    pub(crate) fn page_text_track_default_mode_sender(
        &self,
    ) -> crate::page_task_queue::RendererPageTextTrackDefaultModeSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before queuing text-track default-mode work",
            )
            .dom_manipulation()
            .text_track_default_mode()
    }

    pub(crate) fn page_text_track_load_sender(
        &self,
    ) -> crate::page_task_queue::RendererPageTextTrackLoadSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before queuing text-track load work",
            )
            .text_track_load()
            .clone()
    }

    pub(crate) fn page_user_interaction_sender(
        &self,
    ) -> crate::page_task_queue::RendererPageUserInteractionSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before queuing a user-interaction task",
            )
            .user_interaction()
            .clone()
    }

    pub(crate) fn page_history_traversal_sender(
        &self,
    ) -> crate::page_task_queue::RendererPageHistoryTraversalSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before history traversal",
            )
            .navigation_and_traversal()
            .history_traversal()
    }

    pub(crate) fn page_child_navigation_commit_sender(
        &self,
    ) -> crate::page_task_queue::RendererPageChildNavigationCommitSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before child navigation admission",
            )
            .navigation_and_traversal()
            .child_navigation_commit()
    }

    pub(crate) fn page_navigation_api_task_sender(
        &self,
    ) -> crate::page_task_queue::RendererPageNavigationApiTaskSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before Navigation API task admission",
            )
            .navigation_and_traversal()
            .navigation_api_task()
    }

    pub(crate) fn page_rendering_update_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageRenderingUpdateSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before rendering-update admission",
            )
            .rendering_update()
    }

    pub(crate) fn page_media_element_event_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageMediaElementEventSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before media-element event admission",
            )
            .media_element_event()
    }

    pub(crate) fn page_dedicated_worker_client_event_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageDedicatedWorkerClientEventSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before Worker construction",
            )
            .dedicated_worker_client_event()
    }

    pub(crate) fn page_shared_worker_client_event_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageSharedWorkerClientEventSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before SharedWorker construction",
            )
            .shared_worker_client_event()
    }

    pub(crate) fn page_worker_host_bridge_event_sender(
        &self,
    ) -> &crate::page_task_queue::RendererWorkerHostBridgeEventSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before Worker construction",
            )
            .worker_host_bridge()
    }

    pub(crate) fn page_webcrypto_task_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageWebCryptoTaskSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before WebCrypto registration",
            )
            .webcrypto_task()
    }

    pub(crate) fn page_indexed_db_task_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageIndexedDbTaskSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before IndexedDB task registration",
            )
            .indexed_db_task()
    }

    pub(crate) fn page_opfs_task_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageOpfsTaskSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before OPFS task registration",
            )
            .opfs_task()
    }

    pub(crate) fn page_internal_loading_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageInternalLoadingSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before internal-loading work",
            )
            .internal_loading()
    }

    pub(crate) fn page_child_modulepreload_event_action_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageChildModulepreloadEventActionSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before child modulepreload event routing",
            )
            .child_modulepreload_event_action()
    }

    pub(crate) fn page_child_frame_task_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageChildFrameTaskSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before child realm materialization",
            )
            .child_frame_task()
    }

    pub(crate) fn page_module_reaction_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageModuleReactionSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before module evaluation",
            )
            .module_reaction()
    }

    /// Readmit a queued child-realm request after an exact child owner is
    /// retired. Bootstrap unwind can run before Page capabilities are
    /// installed, when no typed request could have been accepted.
    pub(super) fn signal_page_child_realm_materialization_reconsideration_if_installed(&self) {
        let Some(capabilities) = self.page_task_capabilities.get() else {
            return;
        };
        capabilities.child_frame_task().signal_reconsideration();
    }

    /// Readmits already-queued IndexedDB work after a realm retirement when
    /// this host reached the Page-owned task bootstrap boundary.
    ///
    /// Teardown can also run while Page bootstrap is unwinding, before the
    /// atomic capability bundle is installed. In that state no stable Page
    /// IndexedDB route could have accepted work, so there is nothing to
    /// readmit. New IndexedDB work continues to use
    /// [`Self::page_indexed_db_task_sender`] and therefore cannot silently
    /// bypass the required capability or fall back to a legacy queue.
    pub(super) fn signal_page_indexed_db_task_reconsideration_if_installed(&self) {
        let Some(capabilities) = self.page_task_capabilities.get() else {
            return;
        };
        capabilities.indexed_db_task().signal_reconsideration();
    }

    pub(crate) fn page_window_message_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageWindowMessageSender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before script execution",
            )
            .window_message()
    }

    pub(crate) fn page_message_port_delivery_sender(
        &self,
    ) -> &crate::page_task_queue::RendererPageMessagePortDeliverySender {
        self.page_task_capabilities
            .get()
            .expect(
                "a live Page Window must install its complete Page task capabilities before script execution",
            )
            .message_port_delivery()
    }

    pub(crate) fn has_explicit_custom_element_registry_associations(&self) -> bool {
        !self.custom_element_registry_associations.is_empty()
    }

    #[cfg(test)]
    pub(crate) fn bridge_ref_count_for_test(&self) -> usize {
        self.bridge_ref_count.get()
    }

    #[cfg(test)]
    pub(crate) fn custom_element_registry_association_count_for_test(&self) -> usize {
        self.custom_element_registry_associations.len()
    }

    #[cfg(test)]
    pub(crate) fn scoped_custom_element_registry_wrapper_count_for_test(&self) -> usize {
        self.scoped_custom_element_registry_wrappers.len()
    }

    #[cfg(test)]
    pub(crate) fn scoped_custom_elements_store_count_for_test(&self) -> usize {
        self.scoped_custom_elements.len()
    }

    #[cfg(test)]
    pub(crate) fn remove_scoped_custom_element_registry_wrapper_for_test(&mut self, id: u64) {
        self.scoped_custom_element_registry_wrappers.remove(&id);
    }

    #[cfg(test)]
    pub(crate) fn compact_scoped_custom_element_registry_wrappers_for_test(&mut self) {
        self.compact_scoped_custom_element_registry_wrappers();
    }

    #[cfg(test)]
    pub(crate) fn has_pending_image_load_event_for_test(&self, handle: DomHandle) -> bool {
        self.pending_image_load_events.contains_key(&handle)
    }

    fn queue_page_module_reaction(&self, event: RendererPageModuleReactionEvent) {
        if self.page_module_reaction_sender().send(event).is_err() {
            tracing::debug!("discarded module reaction after its stable Page route closed");
        }
    }

    pub(crate) fn queue_document_module_script_evaluation_fulfilled(
        &mut self,
        document_owner: FrameDocumentTaskOwner,
        reaction_id: u64,
    ) {
        self.queue_page_module_reaction(
            RendererPageModuleReactionEvent::DocumentModuleScriptEvaluationFulfilled {
                document_owner,
                reaction_id,
            },
        );
    }

    pub(crate) fn queue_document_module_script_evaluation_rejected(
        &mut self,
        document_owner: FrameDocumentTaskOwner,
        reaction_id: u64,
        reason: String,
        error_constructor: Option<ScriptErrorConstructorKind>,
    ) {
        self.queue_page_module_reaction(
            RendererPageModuleReactionEvent::DocumentModuleScriptEvaluationRejected {
                document_owner,
                reaction_id,
                reason,
                error_constructor,
            },
        );
    }

    pub(crate) fn queue_child_parser_module_script_evaluation_fulfilled(
        &mut self,
        document_owner: FrameDocumentTaskOwner,
        realm_id: crate::frame_owner_model::FrameRealmId,
        reaction_id: u64,
    ) {
        self.queue_page_module_reaction(
            RendererPageModuleReactionEvent::ChildParserModuleEvaluationFulfilled {
                document_owner,
                realm_id,
                reaction_id,
            },
        );
    }

    pub(crate) fn queue_child_parser_module_script_evaluation_rejected(
        &mut self,
        document_owner: FrameDocumentTaskOwner,
        realm_id: crate::frame_owner_model::FrameRealmId,
        reaction_id: u64,
        reason: String,
        error_constructor: Option<ScriptErrorConstructorKind>,
    ) {
        self.queue_page_module_reaction(
            RendererPageModuleReactionEvent::ChildParserModuleEvaluationRejected {
                document_owner,
                realm_id,
                reaction_id,
                reason,
                error_constructor,
            },
        );
    }

    pub(crate) fn queue_native_dynamic_module_evaluation_fulfilled(&mut self, reaction_id: u64) {
        let import_owner =
            unsafe { &*self.runtime }.native_dynamic_module_evaluation_reaction_owner(reaction_id);
        let Some(import_owner) = import_owner else {
            tracing::debug!(
                reaction_id,
                "ignored dynamic module fulfillment without a pending execution-context reaction"
            );
            return;
        };
        self.queue_page_module_reaction(
            RendererPageModuleReactionEvent::DynamicModuleEvaluationFulfilled {
                import_owner,
                reaction_id,
            },
        );
    }

    pub(crate) fn queue_native_dynamic_module_evaluation_rejected(
        &mut self,
        reaction_id: u64,
        reason: v8::Global<v8::Value>,
    ) {
        let import_owner =
            unsafe { &*self.runtime }.native_dynamic_module_evaluation_reaction_owner(reaction_id);
        let Some(import_owner) = import_owner else {
            tracing::debug!(
                reaction_id,
                "ignored dynamic module rejection without a pending execution-context reaction"
            );
            return;
        };
        self.queue_page_module_reaction(
            RendererPageModuleReactionEvent::DynamicModuleEvaluationRejected {
                import_owner,
                reaction_id,
                reason,
            },
        );
    }

    #[cfg(test)]
    pub(crate) fn queue_native_dynamic_module_evaluation_fulfilled_for_owner_for_test(
        &mut self,
        import_owner: crate::module_runtime::DynamicModuleImportOwner,
        reaction_id: u64,
    ) {
        self.queue_page_module_reaction(
            RendererPageModuleReactionEvent::DynamicModuleEvaluationFulfilled {
                import_owner,
                reaction_id,
            },
        );
    }

    pub(crate) fn native_bridge_mut(&mut self) -> &mut NativeDomBridge {
        &mut self.bridge
    }

    pub(crate) fn native_bridge(&self) -> &NativeDomBridge {
        &self.bridge
    }

    pub(crate) fn retire_web_mcp_document(
        &mut self,
        owner: crate::native_bridge::WindowDocumentOwner,
    ) {
        #[cfg(feature = "devtools-protocol")]
        let mut events = Vec::new();
        self.bridge.web_mcp.retire_document(
            owner,
            #[cfg(feature = "devtools-protocol")]
            &mut events,
        );
        #[cfg(feature = "devtools-protocol")]
        for event in events {
            crate::context_bootstrap::web_mcp::emit_protocol_event(self, event);
        }
    }

    pub(crate) fn character_data_utf16_units(&self, handle: DomHandle) -> Option<Vec<u16>> {
        self.character_data_utf16_overrides
            .get(&handle)
            .map(|value| value.as_slice().to_vec())
            .or_else(|| {
                self.dom_host()
                    .node(handle)
                    .and_then(moli_dom::native::Node::data_value)
                    .map(utf16_units)
            })
    }

    pub(crate) fn set_character_data_utf16_units(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        units: &[u16],
    ) -> bool {
        self.set_character_data_utf16_units_with_options(scope, host_ptr, handle, units, false)
    }

    pub(crate) fn set_character_data_utf16_units_for_edit(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        units: &[u16],
    ) -> bool {
        self.set_character_data_utf16_units_with_options(scope, host_ptr, handle, units, true)
    }

    fn set_character_data_utf16_units_with_options(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        units: &[u16],
        force_mutation_record: bool,
    ) -> bool {
        let old_value = force_mutation_record
            .then(|| {
                self.dom_host()
                    .node(handle)
                    .and_then(moli_dom::native::Node::node_value)
                    .map(str::to_owned)
            })
            .flatten();
        let value = string_from_utf16_units_lossy(units);
        let changed = self.set_text_content(scope, host_ptr, handle, &value);
        if !changed && force_mutation_record && self.dom_host().mutation_records_enabled() {
            let runtime: &mut DocumentRuntime = self;
            let _ =
                runtime.queue_character_data_mutation_record(scope, host_ptr, handle, old_value);
        }
        if utf16_units_contain_unpaired_surrogate(units) {
            self.character_data_utf16_overrides
                .insert(handle, U16String::from_vec(units.to_vec()));
        }
        changed
    }

    pub(crate) fn set_text_content(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        value: &str,
    ) -> bool {
        self.character_data_utf16_overrides.remove(&handle);
        let runtime: &mut DocumentRuntime = self;
        runtime.set_text_content(scope, host_ptr, handle, value)
    }

    pub(crate) fn push_current_inline_script(&mut self, handle: DomHandle) {
        self.current_inline_script_stack.push(handle);
    }

    pub(crate) fn pop_current_inline_script(&mut self, handle: DomHandle) {
        let popped = self.current_inline_script_stack.pop();
        debug_assert_eq!(popped, Some(handle));
    }

    pub(crate) fn current_inline_script_handle(&self) -> Option<DomHandle> {
        self.current_inline_script_stack.last().copied()
    }

    pub(crate) fn register_compiled_string_provenance(
        &mut self,
        provenance: &crate::script_provenance::CompiledStringProvenance,
    ) {
        if self
            .compiled_string_provenance
            .iter()
            .any(|entry| entry == provenance)
        {
            return;
        }
        self.compiled_string_provenance.push(provenance.clone());
    }

    pub(crate) fn script_base_url_for_compiled_string_resource(
        &self,
        script_url: &Url,
    ) -> Option<Url> {
        self.compiled_string_provenance
            .iter()
            .rev()
            .find(|entry| entry.source_url() == script_url && entry.module_base_url() != script_url)
            .map(|entry| entry.module_base_url().clone())
    }

    pub(crate) fn queue_slotchange_events(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        slots: &[DomHandle],
    ) {
        for &slot in slots {
            if self.pending_slotchange_slots.contains(&slot) {
                if self.mutation_observer_delivery_depth > 0
                    && !self.deferred_slotchange_slots.contains(&slot)
                {
                    self.deferred_slotchange_slots.push(slot);
                }
            } else {
                self.pending_slotchange_slots.push(slot);
            }
        }
        self.schedule_slotchange_flush(scope);
    }

    pub(crate) fn take_pending_slotchange_slots(&mut self) -> Vec<DomHandle> {
        self.slotchange_flush_scheduled = false;
        std::mem::take(&mut self.pending_slotchange_slots)
    }

    pub(crate) fn promote_deferred_slotchange_events(&mut self, scope: &mut v8::PinScope<'_, '_>) {
        for slot in std::mem::take(&mut self.deferred_slotchange_slots) {
            if !self.pending_slotchange_slots.contains(&slot) {
                self.pending_slotchange_slots.push(slot);
            }
        }
        self.schedule_slotchange_flush(scope);
    }

    fn schedule_slotchange_flush(&mut self, scope: &mut v8::PinScope<'_, '_>) {
        if self.slotchange_flush_scheduled || self.pending_slotchange_slots.is_empty() {
            return;
        }
        let Some(callback) = v8::Function::new(scope, slotchange_microtask_callback) else {
            return;
        };
        self.slotchange_flush_scheduled = true;
        crate::util::enqueue_host_microtask(scope, callback);
    }

    pub(crate) fn has_scheduled_mutation_delivery(&self) -> bool {
        self.observers.has_scheduled_mutation_delivery()
    }

    pub(crate) fn defer_slotchange_flush(&mut self, scope: &mut v8::PinScope<'_, '_>) {
        self.slotchange_flush_scheduled = false;
        self.schedule_slotchange_flush(scope);
    }

    pub(crate) fn begin_mutation_observer_delivery(&mut self) {
        self.mutation_observer_delivery_depth += 1;
    }

    pub(crate) fn end_mutation_observer_delivery(&mut self) {
        self.mutation_observer_delivery_depth =
            self.mutation_observer_delivery_depth.saturating_sub(1);
    }

    pub(crate) fn page_context_cancel_receiver(&self) -> RendererPageContextCancelReceiver {
        self.page_context_cancel_rx.clone()
    }

    pub(in crate::native_bridge) fn remember_form_past_named_item(
        &mut self,
        form_handle: DomHandle,
        key: String,
        item_handle: DomHandle,
    ) {
        self.form_past_named_items
            .insert((form_handle, key), item_handle);
    }

    pub(in crate::native_bridge) fn form_past_named_item(
        &self,
        form_handle: DomHandle,
        key: &str,
    ) -> Option<DomHandle> {
        let item_handle = self
            .form_past_named_items
            .get(&(form_handle, key.to_owned()))
            .copied()?;
        self.dom_host()
            .form_control_elements(form_handle)
            .contains(&item_handle)
            .then_some(item_handle)
    }

    pub(in crate::native_bridge) fn replace_active_image_submitter_coordinate(
        &mut self,
        coordinate: Option<(DomHandle, u32, u32)>,
    ) -> Option<(DomHandle, u32, u32)> {
        std::mem::replace(&mut self.active_image_submitter_coordinate, coordinate)
    }

    pub(crate) fn active_image_submitter_coordinate(
        &self,
        handle: DomHandle,
    ) -> Option<(u32, u32)> {
        self.active_image_submitter_coordinate
            .filter(|(active_handle, _, _)| *active_handle == handle)
            .map(|(_, x, y)| (x, y))
    }

    pub(crate) fn mark_text_control_change_pending(
        &mut self,
        handle: DomHandle,
        committed_value: &str,
    ) {
        if self
            .pending_text_control_change_commit
            .as_ref()
            .is_some_and(|commit| commit.handle == handle)
        {
            return;
        }
        self.pending_text_control_change_commit = Some(PendingTextControlChangeCommit {
            handle,
            committed_value: committed_value.to_owned(),
        });
    }

    pub(crate) fn take_text_control_change_commit(&mut self, handle: DomHandle) -> Option<String> {
        if self
            .pending_text_control_change_commit
            .as_ref()
            .is_some_and(|commit| commit.handle == handle)
        {
            return self
                .pending_text_control_change_commit
                .take()
                .map(|commit| commit.committed_value);
        }
        None
    }

    pub(crate) fn clear_text_control_change_pending(&mut self, handle: DomHandle) {
        if self
            .pending_text_control_change_commit
            .as_ref()
            .is_some_and(|commit| commit.handle == handle)
        {
            self.pending_text_control_change_commit = None;
        }
    }

    pub(crate) fn pending_image_load_event(
        &self,
        handle: DomHandle,
    ) -> Option<super::PendingImageLoadEvent> {
        self.pending_image_load_events.get(&handle).copied()
    }

    pub(crate) fn next_image_load_event_id(&mut self) -> super::ImageLoadEventId {
        let id = super::ImageLoadEventId::new(self.next_image_load_event_id);
        self.next_image_load_event_id = self
            .next_image_load_event_id
            .checked_add(1)
            .expect("image load-event id space exhausted");
        id
    }

    pub(crate) fn insert_pending_image_load_event(
        &mut self,
        handle: DomHandle,
        pending: super::PendingImageLoadEvent,
    ) -> bool {
        let std::collections::hash_map::Entry::Vacant(entry) =
            self.pending_image_load_events.entry(handle)
        else {
            return false;
        };
        entry.insert(pending);
        true
    }

    pub(crate) fn take_pending_image_load_event(
        &mut self,
        handle: DomHandle,
    ) -> Option<super::PendingImageLoadEvent> {
        self.pending_image_load_events.remove(&handle)
    }

    pub(crate) fn take_pending_image_load_event_if_matches(
        &mut self,
        handle: DomHandle,
        id: super::ImageLoadEventId,
    ) -> Option<super::PendingImageLoadEvent> {
        if !self
            .pending_image_load_events
            .get(&handle)
            .is_some_and(|pending| pending.id() == id)
        {
            return None;
        }
        self.pending_image_load_events.remove(&handle)
    }

    pub(crate) fn pending_media_load_sequence(
        &self,
        handle: DomHandle,
    ) -> Option<super::PendingMediaLoadSequence> {
        self.pending_media_load_sequences.get(&handle).copied()
    }

    pub(crate) fn next_media_load_sequence_id(&mut self) -> super::MediaLoadSequenceId {
        let id = super::MediaLoadSequenceId::new(self.next_media_load_sequence_id);
        self.next_media_load_sequence_id = self
            .next_media_load_sequence_id
            .checked_add(1)
            .expect("media load-sequence id space exhausted");
        id
    }

    pub(crate) fn insert_pending_media_load_sequence(
        &mut self,
        handle: DomHandle,
        pending: super::PendingMediaLoadSequence,
    ) -> bool {
        let std::collections::hash_map::Entry::Vacant(entry) =
            self.pending_media_load_sequences.entry(handle)
        else {
            return false;
        };
        entry.insert(pending);
        true
    }

    pub(crate) fn take_pending_media_load_sequence(
        &mut self,
        handle: DomHandle,
    ) -> Option<super::PendingMediaLoadSequence> {
        self.pending_media_load_sequences.remove(&handle)
    }

    pub(crate) fn take_pending_media_load_sequence_if_matches(
        &mut self,
        handle: DomHandle,
        id: super::MediaLoadSequenceId,
    ) -> Option<super::PendingMediaLoadSequence> {
        if !self
            .pending_media_load_sequences
            .get(&handle)
            .is_some_and(|pending| pending.id() == id)
        {
            return None;
        }
        self.pending_media_load_sequences.remove(&handle)
    }

    pub(crate) fn pending_text_track_load_sequence(
        &self,
        handle: DomHandle,
    ) -> Option<super::PendingTextTrackLoadSequence> {
        self.pending_text_track_load_sequences.get(&handle).cloned()
    }

    pub(crate) fn next_text_track_load_sequence_id(&mut self) -> super::TextTrackLoadSequenceId {
        let id = super::TextTrackLoadSequenceId::new(self.next_text_track_load_sequence_id);
        self.next_text_track_load_sequence_id = self
            .next_text_track_load_sequence_id
            .checked_add(1)
            .expect("text-track load-sequence id space exhausted");
        id
    }

    pub(crate) fn take_pending_text_track_load_sequence_if_matches(
        &mut self,
        handle: DomHandle,
        id: super::TextTrackLoadSequenceId,
    ) -> Option<super::PendingTextTrackLoadSequence> {
        if !self
            .pending_text_track_load_sequences
            .get(&handle)
            .is_some_and(|pending| pending.id() == id)
        {
            return None;
        }
        self.pending_text_track_load_sequences.remove(&handle)
    }

    pub(crate) fn register_lazy_media_load_candidate(&mut self, handle: DomHandle) {
        self.lazy_media_load_candidates.insert(handle);
    }

    pub(crate) fn remove_lazy_media_load_candidate(&mut self, handle: DomHandle) {
        self.lazy_media_load_candidates.remove(&handle);
    }

    pub(crate) fn lazy_media_load_candidates(&self) -> Vec<DomHandle> {
        self.lazy_media_load_candidates.iter().copied().collect()
    }

    pub(crate) fn begin_form_data_construction(&mut self, form_handle: DomHandle) -> bool {
        if self.constructing_form_data_forms.contains(&form_handle) {
            return false;
        }
        self.constructing_form_data_forms.push(form_handle);
        true
    }

    pub(crate) fn end_form_data_construction(&mut self, form_handle: DomHandle) {
        if let Some(index) = self
            .constructing_form_data_forms
            .iter()
            .rposition(|handle| *handle == form_handle)
        {
            self.constructing_form_data_forms.remove(index);
        }
    }

    pub(crate) fn begin_form_submission(&mut self, form_handle: DomHandle) -> bool {
        if self.active_form_submission_forms.contains(&form_handle) {
            return false;
        }
        self.active_form_submission_forms.push(form_handle);
        true
    }

    pub(crate) fn end_form_submission(&mut self, form_handle: DomHandle) {
        if let Some(index) = self
            .active_form_submission_forms
            .iter()
            .rposition(|handle| *handle == form_handle)
        {
            self.active_form_submission_forms.remove(index);
        }
    }

    pub(crate) fn observers_mut(
        &mut self,
        _access: &ObserverStoreAccessToken,
    ) -> &mut ObserverStore {
        &mut self.observers
    }

    pub(crate) fn custom_element_definition_for_constructor(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
        constructor: v8::Local<'_, v8::Function>,
    ) -> Option<(CustomElementRegistryKey, String, Option<String>)> {
        if let Some((name, extends_local_name)) = self
            .custom_elements
            .definition_for_constructor(scope, constructor)
        {
            return Some((CustomElementRegistryKey::Global, name, extends_local_name));
        }
        if let Some((child_handle, name, extends_local_name)) = self
            .child_custom_elements
            .iter()
            .find_map(|(child_handle, store)| {
                store
                    .definition_for_constructor(scope, constructor)
                    .map(|(name, extends_local_name)| (*child_handle, name, extends_local_name))
            })
        {
            return Some((
                CustomElementRegistryKey::Child(child_handle),
                name,
                extends_local_name,
            ));
        }
        if let Some((scoped_id, name, extends_local_name)) = self
            .scoped_custom_elements
            .iter()
            .find_map(|(scoped_id, store)| {
                store
                    .definition_for_constructor(scope, constructor)
                    .map(|(name, extends_local_name)| (*scoped_id, name, extends_local_name))
            })
        {
            return Some((
                CustomElementRegistryKey::Scoped(scoped_id),
                name,
                extends_local_name,
            ));
        }
        None
    }

    pub(crate) fn create_scoped_custom_elements_registry(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        registry: v8::Local<'_, v8::Object>,
    ) -> u64 {
        let id = self.next_scoped_custom_elements_registry_id;
        self.next_scoped_custom_elements_registry_id = self
            .next_scoped_custom_elements_registry_id
            .checked_add(1)
            .expect("scoped custom element registry id overflowed");
        self.scoped_custom_element_registry_wrappers
            .insert(id, v8::Weak::new(scope, registry));
        if id.is_multiple_of(64) {
            self.compact_scoped_custom_element_registry_wrappers();
        }
        id
    }

    fn compact_scoped_custom_element_registry_wrappers(&mut self) {
        self.scoped_custom_element_registry_wrappers
            .retain(|_, registry| !registry.is_empty());
        let wrappers = &self.scoped_custom_element_registry_wrappers;
        self.scoped_custom_elements
            .retain(|id, _| wrappers.contains_key(id));
    }

    fn remove_scoped_custom_element_registry(&mut self, id: u64) {
        self.scoped_custom_element_registry_wrappers.remove(&id);
        self.scoped_custom_elements.remove(&id);
    }

    pub(crate) fn set_custom_element_registry_association(
        &mut self,
        handle: DomHandle,
        association: CustomElementRegistryAssociation,
    ) {
        if self.custom_element_registry_associations.get(&handle) == Some(&association) {
            return;
        }
        self.custom_element_registry_associations
            .insert(handle, association);
    }

    pub(crate) fn apply_custom_element_registry_association_retargets(
        &mut self,
        retargets: &[RegistryAssociationRetarget],
    ) {
        // Re-association is observable even when the registry itself does not
        // change: adopting a scoped-registry tree into another document moves
        // that document to the end of the registry's association order.
        // LinkedHashMap::insert moves existing entries to the back in O(1),
        // preserving last-retarget order without scanning unrelated entries.
        for retarget in retargets {
            self.custom_element_registry_associations
                .insert(retarget.handle, retarget.association);
        }
    }
}
