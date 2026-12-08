impl JsContextHost {
    fn queue_lightweight_popup_load_event(&mut self, task: LightweightPopupNavigationTaskToken) {
        if !self.lightweight_popup_committed_navigation_task_is_current(task) {
            return;
        }
        let document = self
            .lightweight_popup_document_record_mut(task.popup_id())
            .expect("current popup navigation must retain its Document record");
        if document.load_event_dispatched {
            return;
        }
        document.pending_load_event = Some(task);
        self.publish_lightweight_popup_load_event_if_ready(task.popup_id());
    }

    fn publish_lightweight_popup_load_event_if_ready(&mut self, popup_id: u64) {
        let Some(task) = self
            .lightweight_popup_document_record(popup_id)
            .filter(|document| {
                !document.load_event_dispatched
                    && document.queued_load_event.is_none()
                    && document.incomplete_child_frame_loads.is_empty()
                    && !self
                        .pending_lightweight_popup_classic_script_loads
                        .values()
                        .any(|pending| pending.target.task().popup_id() == popup_id)
            })
            .and_then(|document| document.pending_load_event)
        else {
            return;
        };
        if !self.lightweight_popup_committed_navigation_task_is_current(task) {
            return;
        }
        self.lightweight_popup_document_record_mut(popup_id)
            .expect("ready popup load event must retain its Document record")
            .queued_load_event = Some(task);
        if self.page_popup_load_event_sender().send(task).is_err() {
            let document = self
                .lightweight_popup_document_record_mut(popup_id)
                .expect("rejected popup load event must retain its Document record");
            if document.queued_load_event == Some(task) {
                document.queued_load_event = None;
            }
            tracing::debug!(
                popup_id,
                navigation_id = task.navigation_id(),
                "retired Page DOM-manipulation route rejected popup load delivery"
            );
        }
    }

    pub(in crate::native_bridge::context_host) fn note_lightweight_popup_child_frame_load_started(
        &mut self,
        child_handle: DomHandle,
    ) {
        if !self
            .frame_owner_store
            .current_child_frame_load_is_pending(child_handle)
        {
            return;
        }
        let Some(popup_id) = self.lightweight_popup_id_for_node_owner_document(child_handle) else {
            return;
        };
        let document = self
            .lightweight_popup_document_record_mut(popup_id)
            .expect("a current popup-owned frame must retain its Document record");
        if !document.load_event_dispatched {
            document.incomplete_child_frame_loads.insert(child_handle);
        }
    }

    pub(in crate::native_bridge::context_host) fn note_lightweight_popup_child_frame_load_finished(
        &mut self,
        child_handle: DomHandle,
    ) {
        let Some(popup_id) = self.lightweight_popup_id_for_node_owner_document(child_handle) else {
            return;
        };
        let removed = self
            .lightweight_popup_document_record_mut(popup_id)
            .expect("a current popup-owned frame must retain its Document record")
            .incomplete_child_frame_loads
            .remove(&child_handle);
        if removed {
            self.publish_lightweight_popup_load_event_if_ready(popup_id);
        }
    }

    pub(crate) fn current_lightweight_popup_load_event_task(
        &self,
        expected: LightweightPopupNavigationTaskToken,
    ) -> Option<LightweightPopupNavigationTaskToken> {
        self.lightweight_popup_committed_navigation_task_is_current(expected)
            .then(|| self.lightweight_popup_document_record(expected.popup_id()))
            .flatten()
            .filter(|document| {
                !document.load_event_dispatched
                    && document.incomplete_child_frame_loads.is_empty()
                    && document.pending_load_event == Some(expected)
                    && document.queued_load_event == Some(expected)
            })
            .map(|_| expected)
    }

    pub(crate) fn take_current_lightweight_popup_load_event_task(
        &mut self,
        expected: LightweightPopupNavigationTaskToken,
    ) {
        assert_eq!(
            self.current_lightweight_popup_load_event_task(expected),
            Some(expected),
            "authorized popup load event must retain its exact pending payload"
        );
        let document = self
            .lightweight_popup_document_record_mut(expected.popup_id())
            .expect("authorized popup load event must retain its Document record");
        document.pending_load_event = None;
        document.queued_load_event = None;
        document.load_event_dispatched = true;
    }

    pub(crate) fn discard_stale_lightweight_popup_load_event_task(
        &mut self,
        stale: LightweightPopupNavigationTaskToken,
    ) -> bool {
        let Some(document) = self.lightweight_popup_document_record_mut(stale.popup_id()) else {
            return false;
        };
        if document.queued_load_event != Some(stale) {
            return false;
        }
        document.queued_load_event = None;
        self.publish_lightweight_popup_load_event_if_ready(stale.popup_id());
        true
    }

    fn dispatch_lightweight_popup_same_document_navigation_events<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        popup_id: u64,
        window: v8::Local<'s, v8::Object>,
        old_url: &str,
        new_url: &str,
    ) {
        if old_url == new_url {
            return;
        }
        let Some(document_owner) = self.current_lightweight_popup_document_owner(popup_id) else {
            return;
        };
        let Some(navigation_id) = self.lightweight_popup_navigation_id(popup_id) else {
            return;
        };
        let task = LightweightPopupNavigationTaskToken::from_parts(document_owner, navigation_id);
        let state = v8::null(scope).into();
        if let Some(event) = lightweight_popup_pop_state_event(scope, window, state) {
            self.dispatch_lightweight_popup_window_event(scope, popup_id, "popstate", event);
        }
        if !self.lightweight_popup_committed_navigation_task_is_current(task) {
            return;
        }
        if lightweight_popup_should_dispatch_hash_change(old_url, new_url) {
            self.queue_lightweight_popup_hash_change_event(
                popup_id,
                old_url.to_owned(),
                new_url.to_owned(),
            );
        }
    }

    fn queue_lightweight_popup_hash_change_event(
        &mut self,
        popup_id: u64,
        old_url: String,
        new_url: String,
    ) {
        let dispatch_scope = OwnerDispatchScope::LightweightPopup(popup_id);
        let Some(owner) = self.current_window_execution_context_owner(dispatch_scope) else {
            return;
        };
        let target = WindowTaskTarget::new(dispatch_scope, owner);
        let sender = self.page_hash_change_delivery_sender();
        if sender
            .send(
                target,
                crate::page_task_queue::RendererPageHashChangeData::new(old_url, new_url),
            )
            .is_err()
        {
            tracing::debug!(
                popup_id,
                "retired Page DOM-manipulation route rejected popup hashchange delivery"
            );
        }
    }

    fn queue_lightweight_popup_javascript_url_task(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        task: LightweightPopupNavigationTaskToken,
        source: String,
    ) -> bool {
        if !self.lightweight_popup_committed_navigation_task_is_current(task) {
            return false;
        }
        let popup_id = task.popup_id();
        let Some(window) = self.lightweight_popup_window(scope, popup_id) else {
            return false;
        };
        let data = ObjectLiteralDeclaration::bind(scope).into_object();
        let popup_id_value = v8::BigInt::new_from_u64(scope, popup_id);
        set_object_slot(
            scope,
            data,
            LIGHTWEIGHT_POPUP_JAVASCRIPT_POPUP_ID_SLOT,
            popup_id_value.into(),
        );
        set_object_slot(
            scope,
            data,
            LIGHTWEIGHT_POPUP_JAVASCRIPT_DOCUMENT_ID_SLOT,
            v8::BigInt::new_from_u64(scope, task.document_owner().document_id().as_u64()).into(),
        );
        let navigation_id_value = v8::BigInt::new_from_u64(scope, task.navigation_id());
        set_object_slot(
            scope,
            data,
            LIGHTWEIGHT_POPUP_JAVASCRIPT_NAVIGATION_ID_SLOT,
            navigation_id_value.into(),
        );
        let Some(source_value) = v8_string(scope, &source) else {
            return false;
        };
        set_object_slot(
            scope,
            data,
            LIGHTWEIGHT_POPUP_JAVASCRIPT_SOURCE_SLOT,
            source_value.into(),
        );
        let Some(callback) = v8::Function::builder(lightweight_popup_javascript_url_callback)
            .data(data.into())
            .build(scope)
        else {
            return false;
        };
        self.queue_timeout_with_receiver(
            scope,
            callback,
            window,
            0,
            HostTimerOwner::Window,
            Vec::new(),
        );
        true
    }

    pub(crate) fn record_pending_popup_activation(
        &mut self,
        activation: RendererPendingPopupActivation,
        window_open_event: Option<crate::RendererPendingWindowOpenEvent>,
    ) {
        let activation = match activation
            .popup_id()
            .and_then(|id| self.lightweight_popup_record(id))
        {
            Some(record) => activation
                .with_browsing_context_name(record.name.clone())
                .with_auxiliary_window(Some(record.auxiliary_window.clone())),
            None => activation,
        };
        let mut items = Vec::with_capacity(1 + usize::from(window_open_event.is_some()));
        if let Some(event) = window_open_event {
            items.push(crate::runtime::RendererOutputItem::Observation(
                crate::runtime::RendererProtocolObservation::WindowOpen(event),
            ));
        }
        items.push(crate::runtime::RendererOutputItem::OwnerAction(
            crate::runtime::RendererOwnerAction::Popup(activation.clone()),
        ));
        let published = self.append_live_turn_items(items);
        if published {
            return;
        }
        #[cfg(test)]
        self.pending_popup_activations.push(activation);
        #[cfg(not(test))]
        {
            let _ = activation;
            panic!("a production popup must have a concrete renderer output sink");
        }
    }

    #[cfg(test)]
    pub(crate) fn take_pending_popup_activations(&mut self) -> Vec<RendererPendingPopupActivation> {
        std::mem::take(&mut self.pending_popup_activations)
    }

    pub(crate) fn pending_popup_activation_count(&self) -> usize {
        #[cfg(test)]
        {
            self.pending_popup_activations.len()
        }
        #[cfg(not(test))]
        {
            0
        }
    }
}

