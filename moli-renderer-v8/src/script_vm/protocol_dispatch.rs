impl ScriptVm {
    #[cfg(not(feature = "devtools-protocol"))]
    pub(crate) fn execution_interrupt(&self) -> PageExecutionInterrupt {
        self.page_inspector
            .isolate_backend_handle()
            .execution_interrupt()
    }
    pub(crate) fn document_isolate_identity_for_diagnostics(&self) -> usize {
        self.renderer_document_isolate.identity_key()
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn devtools_target(&self) -> crate::devtools::target::RendererDevToolsTargetHandle {
        self.page_inspector.devtools_target()
    }

    pub(super) fn set_root_document_lifecycle(
        &mut self,
        lifecycle: crate::runtime::RendererDocumentLifecycleJournalHandle,
    ) {
        self._context_host
            .borrow_mut()
            .set_root_document_lifecycle(lifecycle);
    }

    pub(super) fn run_v8_foreground_task(
        &mut self,
        task: moli_v8_platform::V8ForegroundTask,
    ) -> bool {
        self.renderer_document_isolate
            .with_renderer_document_isolate_mut(|_| task.run())
    }

    #[cfg(test)]
    pub(crate) fn has_pending_image_network_requests(&self) -> bool {
        self._context_host
            .borrow()
            .has_pending_image_network_requests()
    }

    #[cfg(test)]
    pub(crate) fn has_pending_load_event_delaying_subresource_requests(&self) -> bool {
        self._context_host
            .borrow()
            .has_pending_load_event_delaying_subresource_requests()
    }

    pub(crate) fn with_dom_host_parse_step<R>(&mut self, step: impl FnOnce(&mut Self) -> R) -> R {
        struct FinishParserStepOnDrop<'a> {
            vm: &'a mut ScriptVm,
        }

        impl Drop for FinishParserStepOnDrop<'_> {
            fn drop(&mut self) {
                self.vm.document_runtime.finish_dom_host_parse_step();
            }
        }

        self.document_runtime.begin_dom_host_parse_step();
        let guard = FinishParserStepOnDrop { vm: self };
        step(&mut *guard.vm)
    }

    pub(super) fn set_indexed_db_manager(
        &mut self,
        manager: Option<crate::context_bootstrap::WeakIndexedDbManager>,
    ) {
        self.indexed_db_manager = manager.clone();
        self._context_host
            .borrow_mut()
            .set_indexed_db_manager(manager.clone());
        let mut context_ptrs: Vec<*const v8::Global<v8::Context>> = Vec::with_capacity(
            1 + self.page_isolated_world_contexts.len() + self.child_frame_realm_store.len(),
        );
        context_ptrs.push(&self.page_default_context as *const _);
        context_ptrs.extend(
            self.page_isolated_world_contexts
                .contexts()
                .map(|world| &world.context as *const _),
        );
        context_ptrs.extend(
            self.child_frame_realm_store
                .values()
                .map(|world| &world.context as *const _),
        );

        let _ = self
            .renderer_document_isolate
            .with_entered_renderer_document_isolate(|isolate| {
                let scope = pin!(v8::HandleScope::new(isolate));
                let scope = &mut scope.init();
                for context_ptr in context_ptrs {
                    let context = unsafe { v8::Local::new(scope, &*context_ptr) };
                    crate::context_bootstrap::set_indexed_db_manager_for_context(
                        context,
                        manager.clone(),
                    );
                }
                Ok(())
            });
    }

    pub(super) fn set_storage_bucket_store(
        &mut self,
        store: crate::context_bootstrap::SharedStorageBucketStore,
    ) {
        self.storage_bucket_store = store.clone();
        self._context_host
            .borrow_mut()
            .set_storage_bucket_store(store.clone());
        let mut context_ptrs: Vec<*const v8::Global<v8::Context>> = Vec::with_capacity(
            1 + self.page_isolated_world_contexts.len() + self.child_frame_realm_store.len(),
        );
        context_ptrs.push(&self.page_default_context as *const _);
        context_ptrs.extend(
            self.page_isolated_world_contexts
                .contexts()
                .map(|world| &world.context as *const _),
        );
        context_ptrs.extend(
            self.child_frame_realm_store
                .values()
                .map(|world| &world.context as *const _),
        );

        let _ = self
            .renderer_document_isolate
            .with_entered_renderer_document_isolate(|isolate| {
                let scope = pin!(v8::HandleScope::new(isolate));
                let scope = &mut scope.init();
                for context_ptr in context_ptrs {
                    let context = unsafe { v8::Local::new(scope, &*context_ptr) };
                    crate::context_bootstrap::set_storage_bucket_store_for_context(
                        context,
                        Some(store.clone()),
                    );
                }
                Ok(())
            });
    }

    #[cfg(test)]
    #[cfg(feature = "devtools-protocol")]
    pub(super) fn dispatch_inspector_protocol_message(
        &mut self,
        raw_json: &str,
    ) -> Result<Vec<Value>> {
        self.dispatch_inspector_protocol_message_for_session(None, raw_json)
            .map(|messages| {
                messages
                    .into_iter()
                    .map(RendererRuntimeInspectorMessage::into_v8_inspector_message)
                    .collect()
            })
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn dispatch_inspector_protocol_message_for_session(
        &mut self,
        inspector_session_id: Option<&str>,
        raw_json: &str,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>> {
        self.dispatch_inspector_protocol_message_for_session_with_optional_deferred_response(
            PageInspectorSessionTarget::Frontend(inspector_session_id),
            raw_json,
            None,
            None,
            None,
        )
    }

    /// Dispatches a renderer-owned Inspector command whose response is an
    /// implementation detail rather than frontend protocol output.
    ///
    /// Runtime.enable is used here to ask V8 for the authoritative live-context
    /// replay. Its notifications belong to the command-local replay returned
    /// by this call, while the synthetic response ID must never enter the
    /// Page's concrete output stream. Marking the dispatch internal also keeps
    /// the replay from becoming a second live Runtime producer.
    #[cfg(feature = "devtools-protocol")]
    pub(super) fn dispatch_internal_inspector_protocol_message_for_session(
        &mut self,
        inspector_session_id: Option<&str>,
        raw_json: &str,
        internal_call_id: i32,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>> {
        self.dispatch_inspector_protocol_message_for_session_with_optional_deferred_response(
            PageInspectorSessionTarget::Frontend(inspector_session_id),
            raw_json,
            None,
            None,
            Some(internal_call_id),
        )
    }

    /// 按请求的 Realm 与对象组包装有效节点；Realm 或节点失效时返回 None。
    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn wrap_live_node_for_inspector(
        &mut self,
        session_id: Option<&str>,
        handle: DomHandle,
        context_id: Option<i64>,
        group: &str,
    ) -> Result<Option<crate::runtime::RendererRuntimeRemoteObject>> {
        let target = context_id.map_or(InspectorWindowDispatchTarget::DefaultTop, InspectorWindowDispatchTarget::ExecutionContext);
        let Some(owner) = self.inspector_window_dispatch_scope_for_target(target) else {
            return Ok(None);
        };
        let host = self._context_host.clone();
        let inspector = &self.page_inspector;
        self.renderer_document_isolate.with_entered_renderer_document_isolate_and_inspector_mut(|isolate, backend| {
            let scope = pin!(v8::HandleScope::new(isolate));
            let scope = &mut scope.init();
            let context = unsafe { v8::Local::new(scope, &*owner.context_ptr) };
            let scope = &mut v8::ContextScope::new(scope, context);
            let host_ptr = (*host).as_ptr();
            let Some(node) = (unsafe { &mut *host_ptr }).native_bridge_mut().wrap_handle(scope, host_ptr, handle) else {
                return Ok(None);
            };
            let remote = inspector.with_session_and_outbound(backend, PageInspectorSessionTarget::Frontend(session_id), |session, _, _| {
                let remote = session.wrap_object(scope, context, node.into(), v8::inspector::StringView::from(group.as_bytes()), false)?;
                let json = v8::crdtp::cbor_to_json(&remote.to_bytes())?;
                crate::runtime::RendererRuntimeRemoteObject::from_protocol_value(serde_json::from_slice(&json).ok()?)
            });
            Ok(remote)
        })
    }

    /// 从当前 Inspector 会话识别 Window 对象；失效句柄或普通对象返回 None。
    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn bidi_window_context_for_object_id(
        &mut self,
        session_id: Option<&str>,
        object_id: &str,
        target_context: &str,
    ) -> Result<Option<String>> {
        let default_context = &self.page_default_context;
        let host = self._context_host.clone();
        let inspector = &self.page_inspector;
        self.renderer_document_isolate.with_entered_renderer_document_isolate_and_inspector_mut(|isolate, backend| {
            let scope = pin!(v8::HandleScope::new(isolate));
            let scope = &mut scope.init();
            let default = v8::Local::new(scope, default_context);
            let scope = &mut v8::ContextScope::new(scope, default);
            let matched = inspector.with_session_and_outbound(backend, PageInspectorSessionTarget::Frontend(session_id), |session, _, _| {
                let (value, context, _) = session.unwrap_object(scope, v8::inspector::StringView::from(object_id.as_bytes())).ok()?;
                let scope = &mut v8::ContextScope::new(scope, context);
                if value.strict_equals(context.global(scope).into()) {
                    return Some(target_context.to_owned());
                }
                let object = v8::Local::<v8::Object>::try_from(value).ok()?;
                let slot = crate::context_bootstrap::CHILD_BROWSING_CONTEXT_HANDLE_SLOT;
                let handle = crate::util::get_private_value(scope, object, slot)?.uint32_value(scope)?;
                host.borrow().child_browsing_context_frame_id_by_owner_node_id(DomHandle::new(handle as usize))
            });
            Ok(matched)
        })
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn live_node_handle_for_runtime_object_id(
        &mut self,
        inspector_session_id: Option<&str>,
        object_id: &str,
    ) -> Result<Option<DomHandle>> {
        let context_ptr: *const v8::Global<v8::Context> = &self.page_default_context;
        let context_host = self._context_host.clone();
        let page_inspector = &self.page_inspector;
        let renderer_document_isolate = self.renderer_document_isolate.clone();
        renderer_document_isolate.with_entered_renderer_document_isolate_and_inspector_mut(
            |isolate, inspector| {
                let scope = pin!(v8::HandleScope::new(isolate));
                let scope = &mut scope.init();
                let context = unsafe { v8::Local::new(scope, &*context_ptr) };
                let scope = &mut v8::ContextScope::new(scope, context);
                let expected_runtime_ptr: *mut JsContextHost = (*context_host).as_ptr();
                page_inspector.with_session_and_outbound(
                    inspector,
                    PageInspectorSessionTarget::Frontend(inspector_session_id),
                    |session, _, _| -> Result<Option<DomHandle>> {
                        let Ok((value, context, _object_group)) = session.unwrap_object(
                            scope,
                            v8::inspector::StringView::from(object_id.as_bytes()),
                        ) else {
                            return Ok(None);
                        };
                        let Ok(object) = v8::Local::<v8::Object>::try_from(value) else {
                            return Ok(None);
                        };
                        let scope = &mut v8::ContextScope::new(scope, context);
                        let Ok((runtime_ptr, handle)) =
                            node_runtime_and_handle_from_object(scope, object)
                        else {
                            return Ok(None);
                        };
                        if runtime_ptr != expected_runtime_ptr
                            || unsafe { &*runtime_ptr }.dom_host().node(handle).is_none()
                        {
                            return Ok(None);
                        }
                        Ok(Some(handle))
                    },
                )
            },
        )
    }

    pub(super) fn child_frame_id_for_live_node_handle(&self, handle: DomHandle) -> Option<String> {
        let host = self._context_host.borrow();
        let handle = host.dom_host().document_identity_handle(handle)?;
        let document_handle = host.dom_host().owner_document_handle(handle)?;
        if document_handle == host.dom_host().document_handle() {
            return None;
        }
        let child_handle = host.child_browsing_context_host_for_document_handle(document_handle)?;
        host.frame_owner_frame_id_for_child_handle(child_handle)
            .map(|frame_id| frame_id.0)
    }

    pub(super) fn document_id_for_live_node_handle(&self, handle: DomHandle) -> Option<DocumentId> {
        let host = self._context_host.borrow();
        let handle = host.dom_host().document_identity_handle(handle)?;
        let document_handle = host.dom_host().owner_document_handle(handle)?;
        if document_handle == host.dom_host().document_handle() {
            return host
                .current_main_document_task_owner()
                .map(|owner| owner.document_id);
        }
        let child_handle = host.child_browsing_context_host_for_document_handle(document_handle)?;
        host.frame_owner_current_child_snapshot(child_handle)
            .map(|snapshot| snapshot.document_id)
    }

    pub(super) fn outer_html_for_live_node_handle(
        &self,
        handle: DomHandle,
        include_shadow_dom: bool,
    ) -> Option<String> {
        let host = self._context_host.borrow();
        let shadow_root_inclusion = if include_shadow_dom {
            ShadowRootInclusion::AllAuthorForInspector
        } else {
            ShadowRootInclusion::None
        };
        let should_serialize_registry_attribute =
            |_: DomHandle, shadow_root: DomHandle, _: &crate::dom::native::ShadowRootInit| {
                host.should_serialize_shadow_root_registry_attribute(shadow_root)
            };
        let scripting_enabled_for_node = |node| host.node_document_scripting_enabled(node);
        host.dom_host().outer_html_with_shadow_roots(
            handle,
            &scripting_enabled_for_node,
            shadow_root_inclusion,
            Some(&should_serialize_registry_attribute),
        )
    }

    pub(crate) fn renderer_dom_agent_state(&self) -> crate::runtime::RendererDomAgentState {
        self._context_host.borrow().renderer_dom_agent_state()
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn dispatch_inspector_protocol_message_for_session_with_deferred_response_and_command_output(
        &mut self,
        inspector_session_id: Option<&str>,
        raw_json: &str,
        deferred_response: RendererRuntimeInspectorResponseSender,
        command_output: crate::runtime::RendererRuntimeCommandOutputRecorder,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>> {
        self.dispatch_inspector_protocol_message_for_session_with_optional_deferred_response(
            PageInspectorSessionTarget::Frontend(inspector_session_id),
            raw_json,
            Some(deferred_response),
            Some(command_output),
            None,
        )
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn route_frontend_runtime_inspector_response(
        &self,
        inspector_session_id: Option<&str>,
        response: RendererRuntimeInspectorResponseSender,
    ) -> Result<RendererRuntimeInspectorResponseSender> {
        self.page_inspector
            .route_frontend_response(inspector_session_id, response)
    }

    #[cfg(feature = "devtools-protocol")]
    fn dispatch_internal_runtime_evaluate_protocol_message(
        &mut self,
        raw_json: &str,
        deferred_response: RendererRuntimeInspectorResponseSender,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>> {
        self.dispatch_inspector_protocol_message_for_session_with_optional_deferred_response(
            PageInspectorSessionTarget::InternalRuntimeEvaluate,
            raw_json,
            Some(deferred_response),
            None,
            None,
        )
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn end_runtime_inspector_command_output(&self, inspector_session_id: Option<&str>) {
        self.page_inspector
            .end_runtime_command_output_for_session(inspector_session_id);
    }

    pub(super) fn begin_command_turn_output(
        &self,
        recorder: crate::runtime::RendererCommandTurnOutputRecorder,
    ) -> Result<ScriptVmCommandTurnOutputScope> {
        self._context_host
            .borrow_mut()
            .begin_command_turn_output(recorder.clone())?;
        #[cfg(feature = "devtools-protocol")]
        let inspector_scope = match self
            .page_inspector
            .begin_command_turn_output(recorder.clone())
        {
            Ok(scope) => scope,
            Err(error) => {
                self._context_host
                    .borrow_mut()
                    .end_command_turn_output(&recorder);
                return Err(error);
            }
        };
        Ok(ScriptVmCommandTurnOutputScope {
            context_host: Rc::clone(&self._context_host),
            recorder,
            #[cfg(feature = "devtools-protocol")]
            _inspector_scope: inspector_scope,
        })
    }

    pub(super) fn begin_ordinary_page_turn_navigation_handoff(
        &self,
    ) -> Result<ScriptVmOrdinaryPageTurnNavigationHandoffScope> {
        self._context_host
            .borrow_mut()
            .begin_ordinary_page_turn_navigation_handoff()?;
        Ok(ScriptVmOrdinaryPageTurnNavigationHandoffScope {
            context_host: Rc::clone(&self._context_host),
        })
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn cancel_runtime_inspector_response_for_session(
        &self,
        inspector_session_id: Option<&str>,
        call_id: i32,
    ) {
        self.page_inspector
            .cancel_response_callback_for_session(inspector_session_id, call_id);
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn initialize_inspector_session_after_attach(
        &mut self,
        inspector_session_id: Option<&str>,
        protocol_configuration: &RendererInspectorProtocolConfiguration,
        v8_attach: &V8InspectorSessionAttach,
    ) -> Result<()> {
        const INTERNAL_RUNTIME_ENABLE_ID: u64 = 900_013;
        const INTERNAL_CONSOLE_ENABLE_ID: u64 = 900_014;
        if protocol_configuration.web_mcp_enabled {
            self.prepare_web_mcp_session(
                &moli_page_types::DevToolsSessionKey::from_wire_session_id(inspector_session_id),
            );
        }
        crate::context_bootstrap::web_mcp::configure_session(
            &mut self._context_host.borrow_mut(),
            moli_page_types::DevToolsSessionKey::from_wire_session_id(inspector_session_id),
            protocol_configuration.web_mcp_enabled,
        );

        self.set_inspector_session_runtime_bindings(
            inspector_session_id,
            &protocol_configuration.runtime_bindings,
        );
        for breakpoint in &protocol_configuration.dom_debugger_event_listener_breakpoints {
            self.configure_dom_debugger_event_listener_breakpoint(
                inspector_session_id,
                breakpoint.clone(),
                true,
            );
        }
        for breakpoint in &protocol_configuration.dom_debugger_xhr_breakpoints {
            self.configure_dom_debugger_xhr_breakpoint(
                inspector_session_id,
                breakpoint.clone(),
                true,
            );
        }
        let is_first_attach = matches!(v8_attach, V8InspectorSessionAttach::FirstAttach);
        let mut first_attach_bootstrap_commands = Vec::new();
        if is_first_attach && protocol_configuration.runtime_frontend_enabled {
            first_attach_bootstrap_commands.push((
                INTERNAL_RUNTIME_ENABLE_ID,
                "Runtime.enable",
                serde_json::to_string(&json!({
                    "id": INTERNAL_RUNTIME_ENABLE_ID,
                    "method": "Runtime.enable",
                }))?,
            ));
        }
        if is_first_attach && protocol_configuration.console_frontend_enabled {
            first_attach_bootstrap_commands.push((
                INTERNAL_CONSOLE_ENABLE_ID,
                "Console.enable",
                serde_json::to_string(&json!({
                    "id": INTERNAL_CONSOLE_ENABLE_ID,
                    "method": "Console.enable",
                }))?,
            ));
        }
        let context_ptr: *const v8::Global<v8::Context> = &self.page_default_context;
        let runtime_binding_replay_context_ptrs = self.runtime_binding_replay_context_ptrs();
        let renderer_document_isolate = self.renderer_document_isolate.clone();
        let page_inspector = &mut self.page_inspector;
        renderer_document_isolate.with_entered_renderer_document_isolate_and_inspector_mut(
            |isolate, inspector| {
                let scope = pin!(v8::HandleScope::new(isolate));
                let scope = &mut scope.init();
                let context = unsafe { v8::Local::new(scope, &*context_ptr) };
                let scope = &mut v8::ContextScope::new(scope, context);
                page_inspector.with_session_and_outbound(
                    inspector,
                    PageInspectorSessionTarget::Frontend(inspector_session_id),
                    |session, outbound, runtime_bindings_to_replay| -> Result<()> {
                        let replay_global_snapshots =
                            capture_runtime_binding_replay_global_snapshots(
                                scope,
                                &runtime_binding_replay_context_ptrs,
                                &runtime_bindings_to_replay,
                            );
                        for (index, binding) in runtime_bindings_to_replay.iter().enumerate() {
                            let (replay_call_id, replay_request) =
                                runtime_binding_replay_request_json(binding, index)?;
                            let replay_snap = outbound.len();
                            {
                                let _internal_response_capture =
                                    outbound.capture_internal_dispatch_response(replay_call_id);
                                let _dispatch_response_capture =
                                    outbound.capture_dispatch_responses();
                                with_scoped_inspector_microtasks(scope, || {
                                    session.dispatch_protocol_message(
                                        v8::inspector::StringView::from(replay_request.as_bytes()),
                                    );
                                });
                            }
                            outbound.discard_messages_after(replay_snap);
                        }
                        restore_runtime_binding_replay_global_snapshots(
                            scope,
                            replay_global_snapshots,
                        );
                        for (call_id, method, raw_json) in &first_attach_bootstrap_commands {
                            let restore_snapshot = outbound.len();
                            {
                                let _internal_response_capture = outbound
                                    .capture_internal_dispatch_response(
                                        i32::try_from(*call_id)
                                            .expect("bounded inspector restore call id"),
                                    );
                                let _dispatch_response_capture =
                                    outbound.capture_dispatch_responses();
                                with_scoped_inspector_microtasks(scope, || {
                                    dispatch_with_runtime_defaults(session, raw_json, &outbound)
                                })
                                .map_err(anyhow::Error::msg)?;
                            }
                            let response = outbound
                                .take_response_for_call_id_after(
                                    restore_snapshot,
                                    i64::try_from(*call_id)
                                        .expect("bounded inspector restore call id"),
                                )
                                .ok_or_else(|| {
                                    anyhow!("{method} restore produced no inspector response")
                                })?;
                            if let Some(error) = response.get("error") {
                                return Err(anyhow!("{method} restore failed: {error}"));
                            }
                            outbound.append_messages_after_to_output_journal(restore_snapshot)?;
                        }
                        Ok(())
                    },
                )
            },
        )?;
        self.sync_child_browsing_context_records();
        self.finish_runtime_turn_with_style_drain(
            crate::style_engine::StyleInvalidationTurnExitBoundary::RuntimeEvaluate,
            (),
        );
        Ok(())
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn configure_dom_debugger_event_listener_breakpoint(
        &mut self,
        inspector_session_id: Option<&str>,
        breakpoint: RendererDomDebuggerEventListenerBreakpoint,
        enabled: bool,
    ) {
        self._context_host
            .borrow_mut()
            .configure_dom_debugger_event_listener_breakpoint(
                inspector_session_id,
                breakpoint,
                enabled,
            );
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn configure_dom_debugger_xhr_breakpoint(
        &mut self,
        inspector_session_id: Option<&str>,
        breakpoint: RendererDomDebuggerXhrBreakpoint,
        enabled: bool,
    ) {
        self._context_host
            .borrow_mut()
            .configure_dom_debugger_xhr_breakpoint(inspector_session_id, breakpoint, enabled);
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn configure_dom_debugger_dom_breakpoint(
        &mut self,
        inspector_session_id: Option<&str>,
        document_id: DocumentId,
        handle: DomHandle,
        breakpoint_type: RendererDomDebuggerDomBreakpointType,
        enabled: bool,
    ) {
        self._context_host
            .borrow_mut()
            .configure_dom_debugger_dom_breakpoint(
                inspector_session_id,
                document_id,
                handle,
                breakpoint_type,
                enabled,
            );
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn clear_dom_debugger_dom_breakpoints_for_session(
        &mut self,
        inspector_session_id: Option<&str>,
    ) {
        self._context_host
            .borrow_mut()
            .clear_dom_debugger_dom_breakpoints_for_session(inspector_session_id);
    }

    #[cfg(feature = "devtools-protocol")]
    fn dispatch_inspector_protocol_message_for_session_with_optional_deferred_response(
        &mut self,
        target: PageInspectorSessionTarget<'_>,
        raw_json: &str,
        deferred_response: Option<RendererRuntimeInspectorResponseSender>,
        command_output: Option<crate::runtime::RendererRuntimeCommandOutputRecorder>,
        internal_dispatch_call_id: Option<i32>,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>> {
        let user_gesture = runtime_protocol_message_user_gesture(raw_json);
        let file_prompt_handler = runtime_protocol_message_file_prompt_handler(raw_json);
        if user_gesture {
            self._context_host
                .borrow_mut()
                .begin_protocol_user_gesture_activation();
        }
        if let Some(handler) = file_prompt_handler.as_deref() {
            self._context_host
                .borrow_mut()
                .begin_webdriver_bidi_file_prompt_handler(handler);
        }
        let runtime_command_cause = command_output
            .as_ref()
            .map(|recorder| recorder.causal_identity());
        let previous_runtime_command_cause = self
            ._context_host
            .borrow_mut()
            .replace_active_runtime_command_cause(runtime_command_cause.clone());
        let previous_inspector_dispatch = self
            ._context_host
            .borrow_mut()
            .replace_active_inspector_dispatch(true);
        let result = self.dispatch_inspector_protocol_message_with_current_activation(
            target,
            raw_json,
            deferred_response,
            command_output,
            internal_dispatch_call_id,
        );
        let replaced_inspector_dispatch = self
            ._context_host
            .borrow_mut()
            .replace_active_inspector_dispatch(previous_inspector_dispatch);
        assert!(
            replaced_inspector_dispatch,
            "the V8 Inspector dispatch scope must remain active for the complete dispatch"
        );
        let replaced_runtime_command_cause = self
            ._context_host
            .borrow_mut()
            .replace_active_runtime_command_cause(previous_runtime_command_cause);
        assert_eq!(
            replaced_runtime_command_cause, runtime_command_cause,
            "the exact Runtime command output scope must remain active for the complete V8 dispatch"
        );
        if file_prompt_handler.is_some() {
            self._context_host
                .borrow_mut()
                .end_webdriver_bidi_file_prompt_handler();
        }
        if user_gesture {
            self._context_host
                .borrow_mut()
                .end_protocol_user_gesture_activation();
        }
        result
    }

    #[cfg(feature = "devtools-protocol")]
    fn dispatch_inspector_protocol_message_with_current_activation(
        &mut self,
        target: PageInspectorSessionTarget<'_>,
        raw_json: &str,
        deferred_response: Option<RendererRuntimeInspectorResponseSender>,
        command_output: Option<crate::runtime::RendererRuntimeCommandOutputRecorder>,
        internal_dispatch_call_id: Option<i32>,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>> {
        let timing_started = moli_trace::cdp_nav_timing_enabled().then(Instant::now);
        let context_ptr: *const v8::Global<v8::Context> = &self.page_default_context;
        let inspector_window_dispatch_scope =
            runtime_protocol_message_window_dispatch_target(raw_json)
                .and_then(|target| self.inspector_window_dispatch_scope_for_target(target));
        let runtime_binding_replay_context_ptrs = self.runtime_binding_replay_context_ptrs();
        let renderer_document_isolate = self.renderer_document_isolate.clone();
        let page_inspector = &mut self.page_inspector;
        let root_frame_id = self.root_frame_id.clone();
        let deferred_call_id = deferred_response
            .as_ref()
            .map(|callback| callback.call_id());
        let captures_command_output = command_output.is_some();
        let messages = renderer_document_isolate
            .with_entered_renderer_document_isolate_and_inspector_mut(|isolate, inspector| {
                let scope = pin!(v8::HandleScope::new(isolate));
                let scope = &mut scope.init();
                let context = unsafe { v8::Local::new(scope, &*context_ptr) };
                let scope = &mut v8::ContextScope::new(scope, context);
                let previous_window_dispatch_scope = inspector_window_dispatch_scope
                    .map(|owner| enter_inspector_window_dispatch_scope(scope, owner));
                let messages = page_inspector.with_session_and_outbound(
                    inspector,
                    target,
                    |session, outbound, runtime_bindings_to_replay| -> Result<Vec<Value>> {
                        let replay_global_snapshots =
                            capture_runtime_binding_replay_global_snapshots(
                                scope,
                                &runtime_binding_replay_context_ptrs,
                                &runtime_bindings_to_replay,
                            );
                        for (index, binding) in runtime_bindings_to_replay.iter().enumerate() {
                            let (replay_call_id, replay_request) =
                                runtime_binding_replay_request_json(binding, index)?;
                            let replay_snap = outbound.len();
                            {
                                let _internal_response_capture =
                                    outbound.capture_internal_dispatch_response(replay_call_id);
                                let _dispatch_response_capture =
                                    outbound.capture_dispatch_responses();
                                with_scoped_inspector_microtasks(scope, || {
                                    session.dispatch_protocol_message(
                                        v8::inspector::StringView::from(replay_request.as_bytes()),
                                    );
                                });
                            }
                            outbound.discard_messages_after(replay_snap);
                        }
                        restore_runtime_binding_replay_global_snapshots(
                            scope,
                            replay_global_snapshots,
                        );
                        let snap = outbound.len();
                        if let Some(command_output) = command_output.clone() {
                            outbound.begin_runtime_command_output(command_output);
                        }
                        if let Some(callback) = deferred_response {
                            outbound.register_frontend_response_callback(callback);
                        }
                        let _internal_response_capture = internal_dispatch_call_id
                            .map(|call_id| outbound.capture_internal_dispatch_response(call_id));
                        // Active dispatch responses are returned directly from this call. Deferred
                        // awaitPromise responses with a registered callback are delivered to that
                        // callback even if they settle in this same owner turn.
                        let dispatch_response_capture = outbound.capture_dispatch_responses();
                        let dispatch_started = timing_started.map(|_| Instant::now());
                        if let Err(error) = with_scoped_inspector_microtasks(scope, || {
                            dispatch_with_runtime_defaults(session, raw_json, &outbound)
                        }) {
                            outbound.discard_messages_after(snap);
                            return Err(anyhow::Error::msg(error));
                        }
                        if let (Some(total_started), Some(started)) =
                            (timing_started, dispatch_started)
                        {
                            tracing::info!(
                                target: "moli_cdp_nav_timing",
                                stage = "renderer_inspector_dispatch_protocol_message_done",
                                phase_ms = started.elapsed().as_millis(),
                                elapsed_ms = total_started.elapsed().as_millis(),
                            );
                        }
                        if runtime_protocol_message_runs_embedder_microtask_checkpoint(raw_json) {
                            let microtask_started = timing_started.map(|_| Instant::now());
                            Self::perform_microtask_checkpoints(scope, None)?;
                            if let (Some(total_started), Some(started)) =
                                (timing_started, microtask_started)
                            {
                                tracing::info!(
                                    target: "moli_cdp_nav_timing",
                                    stage = "renderer_inspector_microtask_checkpoint_done",
                                    phase_ms = started.elapsed().as_millis(),
                                    elapsed_ms = total_started.elapsed().as_millis(),
                                );
                            }
                        }
                        drop(dispatch_response_capture);
                        Ok(outbound.take_messages_after(snap))
                    },
                );
                if let (Some(owner), Some(previous)) = (
                    inspector_window_dispatch_scope,
                    previous_window_dispatch_scope.as_ref(),
                ) {
                    restore_inspector_window_dispatch_scope(scope, owner, previous);
                }
                let messages = messages?;
                page_inspector.record_execution_context_state(&messages, root_frame_id.as_deref());
                Ok(messages)
            });
        let messages = match messages {
            Ok(messages) => messages,
            Err(error) => {
                if captures_command_output
                    && let Some(inspector_session_id) = target.frontend_session_id()
                {
                    page_inspector.end_runtime_command_output_for_session(inspector_session_id);
                }
                if let Some(call_id) = deferred_call_id {
                    match target {
                        PageInspectorSessionTarget::Frontend(inspector_session_id) => {
                            page_inspector.cancel_response_callback_for_session(
                                inspector_session_id,
                                call_id,
                            );
                        }
                        PageInspectorSessionTarget::InternalRuntimeEvaluate => {
                            page_inspector.cancel_internal_runtime_evaluate_response(call_id);
                        }
                    }
                }
                return Err(error);
            }
        };
        if let Some(started) = timing_started {
            tracing::info!(
                target: "moli_cdp_nav_timing",
                stage = "renderer_inspector_entered_scope_done",
                messages = messages.len(),
                elapsed_ms = started.elapsed().as_millis(),
            );
        }
        let record_sync_started = timing_started.map(|_| Instant::now());
        self.sync_child_browsing_context_records();
        if let (Some(total_started), Some(started)) = (timing_started, record_sync_started) {
            tracing::info!(
                target: "moli_cdp_nav_timing",
                stage = "renderer_inspector_child_context_sync_done",
                phase_ms = started.elapsed().as_millis(),
                elapsed_ms = total_started.elapsed().as_millis(),
            );
        }
        self.finish_runtime_turn_with_style_drain(
            crate::style_engine::StyleInvalidationTurnExitBoundary::RuntimeEvaluate,
            (),
        );
        self.page_isolated_world_contexts
            .record_inspector_context_state(&messages, self.root_frame_id.as_deref());
        if let Some(started) = timing_started {
            tracing::info!(
                target: "moli_cdp_nav_timing",
                stage = "renderer_inspector_dispatch_done",
                messages = messages.len(),
                elapsed_ms = started.elapsed().as_millis(),
            );
        }
        Ok(self.runtime_inspector_messages_from_v8_messages(messages))
    }
}
