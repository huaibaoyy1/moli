#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PublicEventDispatchResult {
    pub default_prevented: bool,
}

impl PublicEventDispatchResult {
    pub(crate) fn allows_default(self) -> bool {
        !self.default_prevented
    }

    pub(crate) fn dispatch_event_return_value(self) -> bool {
        self.allows_default()
    }
}

impl HostEventTargetRegistry {
    pub(crate) fn clear_targets_matching(
        &mut self,
        mut should_clear: impl FnMut(EventTargetHandle) -> bool,
    ) -> HashSet<crate::native_bridge::EventCallbackId> {
        let mut retired = HashSet::new();
        let targets_to_clear = self
            .listeners
            .keys()
            .chain(self.handler_properties.keys())
            .copied()
            .collect::<HashSet<_>>()
            .into_iter()
            .filter(|target| should_clear(*target))
            .collect::<HashSet<_>>();
        self.listeners.retain(|target, listeners| {
            if targets_to_clear.contains(target) {
                retired.extend(listeners.values().flatten().map(|entry| entry.callback_id));
                false
            } else {
                true
            }
        });
        for (target, handlers) in &mut self.handler_properties {
            if targets_to_clear.contains(target) {
                for handler in handlers.values_mut() {
                    if let EventHandlerPropertyEntry::Callback { callback_id, .. } = *handler {
                        retired.insert(callback_id);
                    }
                    *handler = EventHandlerPropertyEntry::Null;
                }
            }
        }
        #[cfg(feature = "devtools-protocol")]
        self.event_type_registration_ids
            .retain(|target, _| !targets_to_clear.contains(target));
        retired
    }

    #[cfg(debug_assertions)]
    fn describe_listener(
        scope: &mut v8::PinScope<'_, '_>,
        listener: v8::Local<'_, v8::Function>,
    ) -> (String, i32, Option<String>, Option<u32>, Option<u32>) {
        let function_name = v8::Local::<v8::String>::try_from(listener.get_name(scope))
            .map(|name| name.to_rust_string_lossy(scope))
            .unwrap_or_default();
        let script_id = listener.script_id();
        let script_url = listener
            .get_script_origin(scope)
            .resource_name()
            .map(|value| value.to_rust_string_lossy(scope))
            .filter(|value| !value.is_empty());
        let line_number = listener.get_script_line_number();
        let column_number = listener.get_script_column_number();
        (
            function_name,
            script_id,
            script_url,
            line_number,
            column_number,
        )
    }

    pub(crate) fn set_event_handler_property(
        &mut self,
        target: EventTargetHandle,
        event_type: &str,
        callback_id: Option<crate::native_bridge::EventCallbackId>,
    ) -> Option<crate::native_bridge::EventCallbackId> {
        let existing_registration_id = self
            .handler_properties
            .get(&target)
            .and_then(|handlers| handlers.get(event_type))
            .and_then(EventHandlerPropertyEntry::registration_id);
        let entry = match callback_id {
            Some(callback_id) => {
                let registration_id =
                    existing_registration_id.unwrap_or_else(|| self.allocate_listener_id());
                #[cfg(feature = "devtools-protocol")]
                self.ensure_event_type_registration_id(target, event_type, registration_id);
                EventHandlerPropertyEntry::Callback {
                    callback_id,
                    registration_id,
                }
            }
            None => EventHandlerPropertyEntry::Null,
        };
        let previous = self
            .handler_properties
            .entry(target)
            .or_default()
            .insert(event_type.to_owned(), entry);
        let previous_callback = match previous {
            Some(EventHandlerPropertyEntry::Callback { callback_id, .. }) => Some(callback_id),
            Some(EventHandlerPropertyEntry::Attribute { .. } | EventHandlerPropertyEntry::Null) | None => None,
        };
        #[cfg(feature = "devtools-protocol")]
        if callback_id.is_none() {
            self.remove_event_type_registration_id_if_unused(target, event_type);
        }
        previous_callback
    }

    /// `on*` 内容属性被写入：作废已编译的处理函数，等用到时再编译。返回需要释放的旧回调。
    ///
    /// 已有处理函数时保留它的调用次序，否则排在现有监听器之后。
    pub(crate) fn mark_event_handler_attribute(&mut self, target: EventTargetHandle, event_type: &str) -> Option<crate::native_bridge::EventCallbackId> {
        let position = self.event_handler_position(target, event_type);
        let previous = self.clear_event_handler_property(target, event_type);
        let registration_id = if position == 0 { self.allocate_listener_id() } else { position };
        self.handler_properties.entry(target).or_default().insert(event_type.to_owned(), EventHandlerPropertyEntry::Attribute { registration_id });
        previous
    }

    /// body 或 frameset 的内容属性写入窗口处理函数：同 [`Self::mark_event_handler_attribute`]，并记下源码所在的元素。
    pub(crate) fn mark_window_handler_body(&mut self, body: crate::document_runtime::DomHandle, event_type: &str) -> Option<crate::native_bridge::EventCallbackId> {
        self.window_handler_bodies.insert(event_type.to_owned(), body);
        self.mark_event_handler_attribute(EventTargetHandle::Window, event_type)
    }

    pub(crate) fn window_handler_body(&self, event_type: &str) -> Option<crate::document_runtime::DomHandle> {
        self.window_handler_bodies.get(event_type).copied()
    }

    /// 开始编译内容属性：先把处理函数记为空，返回原来占住的次序（没有则为 `None`）。
    pub(crate) fn begin_event_handler_compilation(&mut self, target: EventTargetHandle, event_type: &str) -> Option<u64> {
        let entry = self.handler_properties.entry(target).or_default().insert(event_type.to_owned(), EventHandlerPropertyEntry::Null);
        entry.as_ref().and_then(EventHandlerPropertyEntry::registration_id)
    }

    /// 编译成功后恢复原来的次序，随后写入的处理函数沿用它。
    pub(crate) fn restore_event_handler_position(&mut self, target: EventTargetHandle, event_type: &str, position: Option<u64>) {
        if let Some(registration_id) = position {
            self.handler_properties.entry(target).or_default().insert(event_type.to_owned(), EventHandlerPropertyEntry::Attribute { registration_id });
        }
    }

    pub(crate) fn clear_event_handler_property(
        &mut self,
        target: EventTargetHandle,
        event_type: &str,
    ) -> Option<crate::native_bridge::EventCallbackId> {
        let removed = self
            .handler_properties
            .get_mut(&target)
            .and_then(|handlers| handlers.remove(event_type));
        let remove_target = self
            .handler_properties
            .get(&target)
            .is_some_and(HashMap::is_empty);
        if remove_target {
            self.handler_properties.remove(&target);
        }
        let callback_id = match removed {
            Some(EventHandlerPropertyEntry::Callback { callback_id, .. }) => Some(callback_id),
            Some(EventHandlerPropertyEntry::Attribute { .. } | EventHandlerPropertyEntry::Null) | None => None,
        };
        #[cfg(feature = "devtools-protocol")]
        self.remove_event_type_registration_id_if_unused(target, event_type);
        callback_id
    }

    fn event_handler_property_value(
        &self,
        target: EventTargetHandle,
        event_type: &str,
    ) -> Option<EventHandlerPropertyValue> {
        match self
            .handler_properties
            .get(&target)
            .and_then(|target_handlers| target_handlers.get(event_type))?
        {
            EventHandlerPropertyEntry::Callback { callback_id, .. } => {
                Some(EventHandlerPropertyValue::Callback(*callback_id))
            }
            EventHandlerPropertyEntry::Attribute { .. } => None,
            EventHandlerPropertyEntry::Null => Some(EventHandlerPropertyValue::Null),
        }
    }

    pub(crate) fn event_handler_property_callback_id(
        &self,
        target: EventTargetHandle,
        event_type: &str,
    ) -> Option<Option<crate::native_bridge::EventCallbackId>> {
        match self
            .handler_properties
            .get(&target)
            .and_then(|target_handlers| target_handlers.get(event_type))?
        {
            EventHandlerPropertyEntry::Callback { callback_id, .. } => Some(Some(*callback_id)),
            EventHandlerPropertyEntry::Attribute { .. } => None,
            EventHandlerPropertyEntry::Null => Some(None),
        }
    }

    pub(crate) fn listener_callback_ids(
        &self,
        target: EventTargetHandle,
        event_type: &str,
        capture: bool,
    ) -> Vec<crate::native_bridge::EventCallbackId> {
        self.listeners
            .get(&target)
            .and_then(|target_listeners| target_listeners.get(event_type))
            .into_iter()
            .flatten()
            .filter(|entry| !entry.removed && entry.capture == capture)
            .map(|entry| entry.callback_id)
            .collect()
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn inspector_listener_snapshots(
        &self,
        target: EventTargetHandle,
    ) -> Vec<EventListenerInspectorSnapshot> {
        let mut snapshots = Vec::new();
        if let Some(target_listeners) = self.listeners.get(&target) {
            for (event_type, entries) in target_listeners {
                let event_type_registration_id = self
                    .event_type_registration_id(target, event_type)
                    .unwrap_or_else(|| entries.first().map(|entry| entry.id).unwrap_or(u64::MAX));
                snapshots.extend(entries.iter().filter(|entry| !entry.removed).map(|entry| {
                    (
                        event_type_registration_id,
                        EventListenerInspectorSnapshot {
                            registration_id: entry.id,
                            event_type: event_type.clone(),
                            callback_id: entry.callback_id,
                            capture: entry.capture,
                            once: entry.once,
                            passive: entry.passive,
                        },
                    )
                }));
            }
        }
        if let Some(target_handlers) = self.handler_properties.get(&target) {
            for (event_type, entry) in target_handlers {
                let EventHandlerPropertyEntry::Callback {
                    callback_id,
                    registration_id,
                } = *entry
                else {
                    continue;
                };
                snapshots.push((
                    self.event_type_registration_id(target, event_type)
                        .unwrap_or(registration_id),
                    EventListenerInspectorSnapshot {
                        registration_id,
                        event_type: event_type.clone(),
                        callback_id,
                        capture: false,
                        once: false,
                        passive: false,
                    },
                ));
            }
        }
        snapshots.sort_by_key(|(event_type_registration_id, snapshot)| {
            (*event_type_registration_id, snapshot.registration_id)
        });
        snapshots
            .into_iter()
            .map(|(_, snapshot)| snapshot)
            .collect()
    }

    pub(crate) fn insert_listener(
        &mut self,
        target: EventTargetHandle,
        event_type: &str,
        registration: EventListenerRegistration,
    ) {
        let id = self.allocate_listener_id();
        #[cfg(feature = "devtools-protocol")]
        self.ensure_event_type_registration_id(target, event_type, id);
        let entries = self
            .listeners
            .entry(target)
            .or_default()
            .entry(event_type.to_owned())
            .or_default();
        #[cfg(debug_assertions)]
        if moli_trace::cdp_nav_timing_enabled() {
            tracing::info!(
                target: "moli_cdp_nav_timing",
                stage = "event_listener_registered",
                id,
                event_type,
                ?target,
                capture = registration.capture,
                passive = registration.passive,
                function_name = registration.function_name.as_str(),
                script_id = registration.script_id,
                script_url = registration.script_url.as_deref().unwrap_or(""),
                line_number = registration.line_number.map(u64::from),
                column_number = registration.column_number.map(u64::from),
            );
        }
        entries.push(EventListenerEntry {
            id,
            callback_id: registration.callback_id,
            #[cfg(debug_assertions)]
            function_name: registration.function_name,
            #[cfg(debug_assertions)]
            script_id: registration.script_id,
            #[cfg(debug_assertions)]
            script_url: registration.script_url,
            #[cfg(debug_assertions)]
            line_number: registration.line_number,
            #[cfg(debug_assertions)]
            column_number: registration.column_number,
            capture: registration.capture,
            once: registration.once,
            passive: registration.passive,
            removed: false,
        });
    }

    pub(crate) fn remove_listener_by_id(
        &mut self,
        target: EventTargetHandle,
        event_type: &str,
        callback_id: crate::native_bridge::EventCallbackId,
        capture: bool,
    ) -> bool {
        let Some(target_listeners) = self.listeners.get_mut(&target) else {
            return false;
        };
        let Some(entries) = target_listeners.get_mut(event_type) else {
            return false;
        };
        let before = entries.len();
        entries.retain(|entry| entry.callback_id != callback_id || entry.capture != capture);
        let removed = entries.len() != before;
        if entries.is_empty() {
            target_listeners.remove(event_type);
        }
        if target_listeners.is_empty() {
            self.listeners.remove(&target);
        }
        #[cfg(feature = "devtools-protocol")]
        self.remove_event_type_registration_id_if_unused(target, event_type);
        removed
    }

    pub(crate) fn remove_callback_registrations(
        &mut self,
        retired: &std::collections::HashSet<crate::native_bridge::EventCallbackId>,
    ) {
        for target_listeners in self.listeners.values_mut() {
            target_listeners.retain(|_, entries| {
                entries.retain(|entry| !retired.contains(&entry.callback_id));
                !entries.is_empty()
            });
        }
        self.listeners
            .retain(|_, target_listeners| !target_listeners.is_empty());
        for target_handlers in self.handler_properties.values_mut() {
            for entry in target_handlers.values_mut() {
                if matches!(
                    entry,
                    EventHandlerPropertyEntry::Callback { callback_id, .. }
                        if retired.contains(callback_id)
                ) {
                    // Absence enables the legacy wrapper fallback, which can
                    // rediscover a callback from its retired realm.
                    *entry = EventHandlerPropertyEntry::Null;
                }
            }
        }
        #[cfg(feature = "devtools-protocol")]
        self.retain_active_event_type_registration_ids();
    }

    pub(crate) fn has_listener(&self, target: EventTargetHandle, event_type: &str) -> bool {
        self.listeners
            .get(&target)
            .and_then(|target_listeners| target_listeners.get(event_type))
            .is_some_and(|entries| entries.iter().any(|entry| !entry.removed))
    }

    /// 处理函数在登记先后中的位置；没有登记过为 0。
    fn event_handler_position(&self, target: EventTargetHandle, event_type: &str) -> u64 {
        self.handler_properties.get(&target).and_then(|handlers| handlers.get(event_type)).and_then(EventHandlerPropertyEntry::registration_id).unwrap_or(0)
    }

    fn allocate_listener_id(&mut self) -> u64 {
        let id = self.next_listener_id;
        self.next_listener_id = self
            .next_listener_id
            .checked_add(1)
            .expect("event listener registration id overflow");
        id
    }

    #[cfg(feature = "devtools-protocol")]
    fn ensure_event_type_registration_id(
        &mut self,
        target: EventTargetHandle,
        event_type: &str,
        registration_id: u64,
    ) {
        self.event_type_registration_ids
            .entry(target)
            .or_default()
            .entry(event_type.to_owned())
            .or_insert(registration_id);
    }

    #[cfg(feature = "devtools-protocol")]
    fn event_type_registration_id(
        &self,
        target: EventTargetHandle,
        event_type: &str,
    ) -> Option<u64> {
        self.event_type_registration_ids
            .get(&target)
            .and_then(|event_types| event_types.get(event_type))
            .copied()
    }

    #[cfg(feature = "devtools-protocol")]
    fn event_type_has_live_registration(
        &self,
        target: EventTargetHandle,
        event_type: &str,
    ) -> bool {
        self.listeners
            .get(&target)
            .and_then(|listeners| listeners.get(event_type))
            .is_some_and(|entries| entries.iter().any(|entry| !entry.removed))
            || self
                .handler_properties
                .get(&target)
                .and_then(|handlers| handlers.get(event_type))
                .is_some_and(|entry| matches!(entry, EventHandlerPropertyEntry::Callback { .. }))
    }

    #[cfg(feature = "devtools-protocol")]
    fn remove_event_type_registration_id_if_unused(
        &mut self,
        target: EventTargetHandle,
        event_type: &str,
    ) {
        if self.event_type_has_live_registration(target, event_type) {
            return;
        }
        let Some(event_types) = self.event_type_registration_ids.get_mut(&target) else {
            return;
        };
        event_types.remove(event_type);
        if event_types.is_empty() {
            self.event_type_registration_ids.remove(&target);
        }
    }

    #[cfg(feature = "devtools-protocol")]
    fn retain_active_event_type_registration_ids(&mut self) {
        let listeners = &self.listeners;
        let handler_properties = &self.handler_properties;
        self.event_type_registration_ids
            .retain(|target, event_types| {
                event_types.retain(|event_type, _| {
                    listeners
                        .get(target)
                        .and_then(|target_listeners| target_listeners.get(event_type))
                        .is_some_and(|entries| entries.iter().any(|entry| !entry.removed))
                        || handler_properties
                            .get(target)
                            .and_then(|handlers| handlers.get(event_type))
                            .is_some_and(|entry| {
                                matches!(entry, EventHandlerPropertyEntry::Callback { .. })
                            })
                });
                !event_types.is_empty()
            });
    }

    fn call_listeners_filtered<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        target: EventTargetHandle,
        invocation_target_in_shadow_tree: bool,
        event_type: &str,
        event: v8::Local<'s, v8::Object>,
        capture_only: bool,
        at_target: bool,
        ids: std::ops::Range<u64>,
    ) -> std::result::Result<DispatchStatus, String> {
        let snapshot: Vec<EventListenerEntry> = {
            let Some(target_map) = self.listeners.get(&target) else {
                return Ok(DispatchStatus::Continue);
            };
            let Some(entries) = target_map.get(event_type) else {
                return Ok(DispatchStatus::Continue);
            };
            entries
                .iter()
                .filter(|entry| !entry.removed && ids.contains(&entry.id))
                .filter(|entry| {
                    (at_target && entry.capture == capture_only)
                        || (capture_only && entry.capture)
                        || (!capture_only && !entry.capture)
                })
                .cloned()
                .collect()
        };

        if snapshot.is_empty() {
            return Ok(DispatchStatus::Continue);
        }

        let timing_enabled = moli_trace::cdp_nav_timing_enabled();
        if timing_enabled {
            tracing::info!(
                target: "moli_cdp_nav_timing",
                stage = "event_listener_batch_start",
                event_type,
                ?target,
                capture_only,
                at_target,
                listener_count = snapshot.len(),
            );
        }
        for (_listener_index, entry) in snapshot.into_iter().enumerate() {
            let EventListenerEntry {
                id: listener_id,
                callback_id,
                #[cfg(debug_assertions)]
                function_name,
                #[cfg(debug_assertions)]
                script_id,
                #[cfg(debug_assertions)]
                script_url,
                #[cfg(debug_assertions)]
                line_number,
                #[cfg(debug_assertions)]
                column_number,
                capture: capture_flag,
                once: is_once,
                passive: is_passive,
                removed: _,
            } = entry;
            let still_registered = self
                .listeners
                .get(&target)
                .and_then(|listeners| listeners.get(event_type))
                .is_some_and(|entries| {
                    entries.iter().any(|entry| {
                        !entry.removed
                            && entry.capture == capture_flag
                            && entry.callback_id == callback_id
                    })
                });

            if !still_registered {
                continue;
            }

            let Some(prepared) = unsafe { &*host_ptr }.prepare_event_callback(scope, callback_id)
            else {
                self.remove_listener_by_id(target, event_type, callback_id, capture_flag);
                unsafe {
                    (&mut *host_ptr).unregister_abort_target_listener(callback_id);
                    (&mut *host_ptr).release_event_callback(callback_id);
                }
                tracing::debug!(
                    listener_id,
                    ?target,
                    event_type,
                    "skipped event listener owned by a retired execution context"
                );
                continue;
            };

            if is_once {
                self.remove_listener_by_id(target, event_type, callback_id, capture_flag);
                unsafe {
                    (&mut *host_ptr).unregister_abort_target_listener(callback_id);
                    (&mut *host_ptr).release_event_callback(callback_id);
                }
            }

            let listener_name = format!("{event_type} listener");
            set_event_internal_flag(scope, event, EVENT_PASSIVE_SLOT, is_passive);
            #[cfg(debug_assertions)]
            let listener_started = timing_enabled.then(Instant::now);
            #[cfg(debug_assertions)]
            let layout_trace_before =
                timing_enabled.then(|| unsafe { &*host_ptr }.layout_metric_trace_snapshot());
            let _ = invoke_prepared_event_callback(
                scope,
                host_ptr,
                invocation_target_in_shadow_tree,
                event_type,
                &listener_name,
                prepared,
                target,
                event,
                &[event.into()],
            );
            #[cfg(debug_assertions)]
            if let Some(listener_started) = listener_started {
                let layout_trace = layout_trace_before
                    .map(|before| {
                        unsafe { &*host_ptr }
                            .layout_metric_trace_snapshot()
                            .saturating_delta(before)
                    })
                    .unwrap_or_default();
                tracing::info!(
                    target: "moli_cdp_nav_timing",
                    stage = "event_listener_invoked",
                    listener_id,
                    event_type,
                    ?target,
                    capture_only,
                    at_target,
                    listener_index = _listener_index,
                    function_name = function_name.as_str(),
                    script_id,
                    script_url = script_url.as_deref().unwrap_or(""),
                    line_number = line_number.map(u64::from),
                    column_number = column_number.map(u64::from),
                    capture_flag,
                    is_once,
                    is_passive,
                    layout_client_rect_count = layout_trace.client_rect_count,
                    layout_client_rect_ms = layout_trace.client_rect_ms(),
                    layout_offset_parent_count = layout_trace.offset_parent_count,
                    layout_offset_parent_ms = layout_trace.offset_parent_ms(),
                    layout_offset_position_count = layout_trace.offset_position_count,
                    layout_offset_position_ms = layout_trace.offset_position_ms(),
                    elapsed_ms = listener_started.elapsed().as_millis(),
                );
            }
            set_event_internal_flag(scope, event, EVENT_PASSIVE_SLOT, false);

            if event_internal_bool_flag(scope, event, EVENT_STOP_IMMEDIATE_SLOT) {
                return Ok(DispatchStatus::StopImmediate);
            }
        }
        if event_internal_bool_flag(scope, event, EVENT_STOP_PROPAGATION_SLOT) {
            Ok(DispatchStatus::StopPropagation)
        } else {
            Ok(DispatchStatus::Continue)
        }
    }
}
