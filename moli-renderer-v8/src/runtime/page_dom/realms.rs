impl PageVm {
    pub(crate) fn default_execution_context_id(&self) -> Option<i64> {
        self.vm().default_execution_context_id()
    }

    pub(crate) fn default_or_initial_execution_context_id(&self) -> Option<i64> {
        self.vm().default_or_initial_execution_context_id()
    }

    pub(crate) fn has_isolated_execution_context_id(&self, execution_context_id: i64) -> bool {
        self.vm()
            .has_isolated_execution_context_id(execution_context_id)
    }

    pub(crate) fn has_isolated_world_named(&self, name: &str) -> bool {
        self.vm().has_isolated_world_named(name)
    }

    pub(crate) fn has_isolated_world_named_for_frame(&self, frame_id: &str, name: &str) -> bool {
        self.vm().has_isolated_world_named_for_frame(frame_id, name)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn inspector_execution_context_id_for_isolated_context(
        &self,
        execution_context_id: i64,
    ) -> Option<i64> {
        self.vm()
            .inspector_execution_context_id_for_isolated_context(execution_context_id)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn isolated_execution_context_id_for_inspector_context(
        &self,
        execution_context_id: i64,
    ) -> Option<i64> {
        self.vm()
            .isolated_execution_context_id_for_inspector_context(execution_context_id)
    }

    pub(crate) fn runtime_realm_inventory(&mut self) -> Vec<RendererRuntimeRealmInfo> {
        self.vm_mut().runtime_realm_inventory()
    }

    pub(crate) fn live_child_default_runtime_realm_inventory(
        &mut self,
    ) -> Vec<RendererRuntimeRealmInfo> {
        self.vm_mut().live_child_default_runtime_realm_inventory()
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn ensure_isolated_worlds_attached_to_inspector(&mut self) -> Result<()> {
        self.vm_mut().ensure_isolated_worlds_attached_to_inspector()
    }

    pub(crate) fn create_isolated_world(
        &mut self,
        name: &str,
        grant_universal_access: bool,
    ) -> Result<i64> {
        self.vm_mut()
            .create_isolated_world(name, grant_universal_access)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn apply_runtime_protocol_state(
        &mut self,
        inspector_session_id: Option<&str>,
        session_restore_snapshots: &[crate::runtime::RendererInspectorSessionRestoreSnapshot],
        isolated_worlds: &[crate::protocol_types::RuntimeIsolatedWorldDefinition],
        stored_runtime_bindings: &[crate::protocol_types::RuntimeBindingRegistration],
        session_runtime_bindings: &[crate::protocol_types::RuntimeBindingRegistration],
    ) -> Result<()> {
        self.vm()
            .reattach_v8_inspector_sessions(session_restore_snapshots);
        self.set_runtime_isolated_world_definitions(isolated_worlds);
        self.set_stored_runtime_bindings(stored_runtime_bindings);
        self.set_inspector_session_runtime_bindings(inspector_session_id, session_runtime_bindings);
        for world in isolated_worlds {
            self.create_isolated_world(&world.name, world.grant_universal_access)?;
        }
        for binding in session_runtime_bindings {
            self.add_runtime_binding(
                inspector_session_id,
                &binding.name,
                binding.execution_context_name.as_deref(),
                None,
            )?;
        }
        for binding in stored_runtime_bindings {
            if binding.devtools_session.is_some() || session_runtime_bindings.contains(binding) {
                continue;
            }
            self.install_runtime_binding(
                &binding.name,
                binding.execution_context_name.as_deref(),
                None,
            )?;
        }
        Ok(())
    }

    pub(crate) fn create_isolated_world_for_frame(
        &mut self,
        frame_id: &str,
        name: &str,
        grant_universal_access: bool,
    ) -> Result<i64> {
        self.vm_mut()
            .create_isolated_world_for_frame(frame_id, name, grant_universal_access)
    }

    #[cfg(feature = "devtools-protocol")]
    fn set_runtime_isolated_world_definitions(
        &mut self,
        isolated_worlds: &[crate::protocol_types::RuntimeIsolatedWorldDefinition],
    ) {
        self.runtime_isolated_worlds.clear();
        for world in isolated_worlds {
            self.remember_runtime_isolated_world_definition(
                &world.name,
                world.grant_universal_access,
            );
        }
    }

    #[cfg(feature = "devtools-protocol")]
    fn remember_runtime_isolated_world_definition(
        &mut self,
        name: &str,
        grant_universal_access: bool,
    ) {
        if let Some(existing) = self
            .runtime_isolated_worlds
            .iter_mut()
            .find(|world| world.name == name)
        {
            existing.grant_universal_access |= grant_universal_access;
            return;
        }
        self.runtime_isolated_worlds
            .push(crate::protocol_types::RuntimeIsolatedWorldDefinition {
                name: name.to_owned(),
                grant_universal_access,
            });
    }

    pub(crate) fn create_isolated_world_runtime_activity(
        &mut self,
        #[cfg(feature = "devtools-protocol")] inspector_session_id: Option<&str>,
        frame_id: Option<&str>,
        name: &str,
        grant_universal_access: bool,
    ) -> Result<i64> {
        #[cfg(feature = "devtools-protocol")]
        let owner = Some(DevToolsSessionKey::from_wire_session_id(
            inspector_session_id.filter(|session_id| !session_id.is_empty()),
        ));
        let had_world = self.vm().has_isolated_world_for_owner(
            #[cfg(feature = "devtools-protocol")]
            owner.as_ref(),
            frame_id,
            name,
        );
        let execution_context_id = match frame_id {
            Some(frame_id) => self.vm_mut().ensure_isolated_world_for_frame_owner(
                #[cfg(feature = "devtools-protocol")]
                owner.as_ref(),
                frame_id,
                name,
                grant_universal_access,
            )?,
            None => self.vm_mut().ensure_isolated_world_for_owner(
                #[cfg(feature = "devtools-protocol")]
                owner.as_ref(),
                name,
                grant_universal_access,
            )?,
        };
        #[cfg(feature = "devtools-protocol")]
        for binding in self.inspector_session_runtime_bindings_for_world(inspector_session_id, name)
        {
            self.install_runtime_binding(&binding.name, Some(name), Some(execution_context_id))?;
        }
        if !had_world {
            let scripts = self
                .document_start_scripts
                .iter()
                .filter(|script| {
                    #[cfg(feature = "devtools-protocol")]
                    if script.devtools_session.as_ref() != owner.as_ref() {
                        return false;
                    }
                    script.world_name.as_deref() == Some(name)
                })
                .cloned()
                .collect::<Vec<_>>();
            for script in scripts {
                if let Err(error) = self
                    .run_document_start_script_in_execution_context(execution_context_id, &script)
                {
                    tracing::debug!(
                        %error,
                        execution_context_id,
                        world_name = name,
                        "isolated world document-start script failed after context creation"
                    );
                }
            }
        }
        Ok(execution_context_id)
    }

    #[cfg(test)]
    pub(crate) fn take_completed_child_frame_navigation_loads(
        &mut self,
    ) -> Vec<crate::protocol_types::ChildFrameNavigationSnapshot> {
        self.vm_mut().take_completed_child_frame_navigation_loads()
    }

    #[cfg(test)]
    pub(crate) fn take_completed_child_document_networks(
        &mut self,
    ) -> Vec<crate::protocol_types::ChildFrameDocumentNetworkActivitySnapshot> {
        self.vm_mut().take_completed_child_document_networks()
    }

    #[cfg(test)]
    pub(crate) fn take_pending_child_frame_tree_events(
        &mut self,
    ) -> Vec<crate::protocol_types::ChildFrameTreeEventSnapshot> {
        self.vm_mut().take_pending_child_frame_tree_events()
    }

    pub(crate) fn evaluate_expression_in_execution_context_with_await(
        &mut self,
        execution_context_id: i64,
        expression: &str,
        await_promise: bool,
    ) -> Result<Value> {
        self.vm_mut()
            .evaluate_expression_payload_in_context_with_await(
                Some(execution_context_id),
                expression,
                await_promise,
                false,
                None,
            )
    }

    pub(crate) fn computed_style_properties_for_live_handle(
        &mut self,
        handle: DomHandle,
    ) -> Result<Option<Vec<(String, String)>>> {
        Ok(self
            .vm()
            .computed_style_properties_for_inspector_handle(handle))
    }

    pub(crate) fn computed_style_properties_for_node(
        &mut self,
        reference: RendererDomNodeReference,
    ) -> Result<Option<Vec<(String, String)>>> {
        let Some(node_id) = self.live_handle_for_document_node_reference(reference) else {
            return Ok(None);
        };
        self.computed_style_properties_for_live_handle(node_id)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn computed_style_properties_for_object_id(
        &mut self,
        inspector_session_id: Option<&str>,
        object_id: &str,
    ) -> Result<Option<Vec<(String, String)>>> {
        let Some(node_id) = self
            .vm_mut()
            .live_node_handle_for_runtime_object_id(inspector_session_id, object_id)?
        else {
            return Ok(None);
        };
        self.computed_style_properties_for_live_handle(node_id)
    }

    pub(in crate::runtime) async fn advance_selector_wait_turn(
        &mut self,
        selector: &str,
        remaining: std::time::Duration,
    ) -> Result<PageVmCommandWaitAdvance> {
        match self.document_query_selector_for_document(None, selector, false) {
            RendererDocumentQuerySelectorResolution::Found(nodes) => {
                if let Some(node) = nodes.into_iter().next() {
                    return Ok(PageVmCommandWaitAdvance::Completed { node });
                }
            }
            RendererDocumentQuerySelectorResolution::MissingRoot => {}
            RendererDocumentQuerySelectorResolution::InvalidSelector(message) => {
                return Err(anyhow!(
                    "wait_for_selector `{selector}` failed inside renderer: {message}"
                ));
            }
        }

        let ms_to_next = self.vm().ms_to_next_timeout();
        let sleep_for = ms_to_next
            .map(std::time::Duration::from_millis)
            .unwrap_or(remaining)
            .min(COMMAND_WAIT_POLL_INTERVAL)
            .min(remaining);
        if sleep_for.is_zero() {
            Ok(PageVmCommandWaitAdvance::Progressed)
        } else {
            Ok(PageVmCommandWaitAdvance::Waiting { sleep_for })
        }
    }

    pub(in crate::runtime) async fn advance_dom_stable_wait_turn(
        &mut self,
        mut state: PageVmDomStableWaitState,
        remaining: std::time::Duration,
    ) -> Result<PageVmDomStableWaitAdvance> {
        if self.vm().has_pending_location_navigation() {
            return Ok(PageVmDomStableWaitAdvance::TriggeredNavigation);
        }

        let evaluation = self.evaluate_expression(
            r#"(() => {
                return [
                    document.readyState || "",
                    location.href || "",
                    document.title || ""
                ].join("|");
            })()"#,
        )?;
        if let Some(message) = evaluation.get("exception").and_then(Value::as_str) {
            return Err(anyhow!(
                "domstable snapshot failed inside renderer: {message}"
            ));
        }
        let snapshot = evaluation
            .get("value")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("domstable snapshot returned a non-string payload"))?
            .to_owned();
        let serialized_document = self.vm().snapshot_live_document().serialize_document();
        let pending_subresource_requests = self.pending_subresource_request_count();
        let pending_runtime_work = self
            .vm_mut()
            .has_post_domcontentloaded_runtime_work_for_wait()
            || self.vm().has_pending_webcrypto_tasks()
            || self.vm().has_pending_opfs_tasks();
        state.saw_post_domcontentloaded_runtime_work |= pending_runtime_work;
        let has_long_pending_timeout = self
            .vm()
            .ms_to_next_timeout()
            .is_some_and(|ms| ms > DOM_STABLE_COMPLETE_BASE_WINDOW.as_millis() as u64);
        let snapshot = format!(
            "{snapshot}|html:{serialized_document}|network:{}|pending:{}|runtime:{}",
            self.vm().subresource_activity_epoch(),
            pending_subresource_requests,
            pending_runtime_work
        );

        let now = std::time::Instant::now();
        let mut stable_remaining = DOM_STABLE_POLL_INTERVAL;
        if pending_subresource_requests == 0 && !pending_runtime_work {
            if state.last_snapshot.as_deref() != Some(snapshot.as_str()) {
                state.saw_long_pending_timeout_for_observation = has_long_pending_timeout;
            } else {
                state.saw_long_pending_timeout_for_observation |= has_long_pending_timeout;
            }
            if let Some(stable_window) = dom_stable_window_for_snapshot(
                &snapshot,
                state.saw_post_domcontentloaded_runtime_work,
                state.saw_long_pending_timeout_for_observation,
            ) {
                if state.last_snapshot.as_deref() == Some(snapshot.as_str()) {
                    let since = state.stable_since.get_or_insert(now);
                    let stable_elapsed = now.saturating_duration_since(*since);
                    if stable_elapsed >= stable_window {
                        return Ok(PageVmDomStableWaitAdvance::Completed);
                    }
                    stable_remaining = stable_window.saturating_sub(stable_elapsed);
                } else {
                    // The stability timer starts when a new eligible snapshot is first observed.
                    // The next identical poll confirms that the serialized native DOM and
                    // subresource activity epoch have not changed since this observation; it does
                    // not restart the timer.
                    state.last_snapshot = Some(snapshot);
                    state.stable_since = Some(now);
                    stable_remaining = stable_window;
                }
            } else {
                state.last_snapshot = Some(snapshot);
                state.stable_since = None;
            }
        } else {
            state.saw_long_pending_timeout_for_observation = false;
            state.last_snapshot = Some(snapshot);
            state.stable_since = None;
        }

        let ms_to_next = self.vm().ms_to_next_timeout();

        let sleep_for = dom_stable_sleep_for(ms_to_next, stable_remaining, remaining);
        if sleep_for.is_zero() {
            Ok(PageVmDomStableWaitAdvance::Progressed { state })
        } else {
            Ok(PageVmDomStableWaitAdvance::Waiting { sleep_for, state })
        }
    }

    pub(in crate::runtime) async fn advance_script_truthy_wait_turn(
        &mut self,
        expression: &str,
        pending_call: Option<PendingRuntimeEvaluateCall>,
        remaining: std::time::Duration,
    ) -> Result<PageVmScriptTruthyWaitAdvance> {
        // Match the predicate convention used by browser automation APIs: a
        // callable result is the predicate, not a truthy value in its own
        // right. Keeping the invocation inside the evaluated expression also
        // lets Runtime.evaluate await a Promise returned by the predicate.
        // The source is evaluated exactly once per polling turn.
        let predicate_expression = script_truthy_predicate_expression(expression);
        let evaluation = self.advance_runtime_evaluate(
            None,
            &predicate_expression,
            pending_call,
            RuntimeEvaluateResultMode::RemoteObject,
        )?;
        let evaluation = match evaluation {
            RuntimeEvaluateOutcome::Pending(pending_call) => {
                return self
                    .advance_pending_script_truthy_wait(Some(pending_call), remaining)
                    .await;
            }
            RuntimeEvaluateOutcome::Complete(evaluation) => evaluation,
        };

        if let Some(message) = evaluation.get("exception").and_then(Value::as_str) {
            return Err(anyhow!(
                "wait_for_script_truthy `{expression}` failed inside renderer: {message}"
            ));
        }
        if evaluation_payload_is_truthy(&evaluation) {
            return Ok(PageVmScriptTruthyWaitAdvance::Completed);
        }

        self.advance_pending_script_truthy_wait(None, remaining)
            .await
    }

    async fn advance_pending_script_truthy_wait(
        &mut self,
        pending_call: Option<PendingRuntimeEvaluateCall>,
        remaining: std::time::Duration,
    ) -> Result<PageVmScriptTruthyWaitAdvance> {
        let ms_to_next = self.vm().ms_to_next_timeout();

        let sleep_for = script_truthy_sleep_for(ms_to_next, remaining);
        if sleep_for.is_zero() {
            Ok(PageVmScriptTruthyWaitAdvance::Progressed { pending_call })
        } else {
            Ok(PageVmScriptTruthyWaitAdvance::Waiting {
                sleep_for,
                pending_call,
            })
        }
    }

    pub(in crate::runtime) async fn advance_runtime_expression_await_turn(
        &mut self,
        execution_context_id: Option<i64>,
        expression: &str,
        pending_call: Option<PendingRuntimeEvaluateCall>,
        remaining: std::time::Duration,
        result_mode: RuntimeEvaluateResultMode,
    ) -> Result<PageVmRuntimeExpressionAwaitAdvance> {
        match self.advance_runtime_evaluate(
            execution_context_id,
            expression,
            pending_call,
            result_mode,
        )? {
            RuntimeEvaluateOutcome::Complete(payload) => {
                Ok(PageVmRuntimeExpressionAwaitAdvance::Completed {
                    payload: RendererRuntimeEvaluationResult::from_protocol_payload(payload),
                })
            }
            RuntimeEvaluateOutcome::Pending(pending_call) => {
                self.advance_pending_runtime_expression_await(Some(pending_call), remaining)
                    .await
            }
        }
    }

    pub(crate) fn cancel_pending_runtime_evaluate(
        &mut self,
        pending_call: Option<PendingRuntimeEvaluateCall>,
    ) {
        if let Some(pending_call) = pending_call {
            self.vm_mut().cancel_pending_runtime_evaluate(pending_call);
        }
    }

    async fn advance_pending_runtime_expression_await(
        &mut self,
        pending_call: Option<PendingRuntimeEvaluateCall>,
        remaining: std::time::Duration,
    ) -> Result<PageVmRuntimeExpressionAwaitAdvance> {
        let ms_to_next = self.vm().ms_to_next_timeout();

        let sleep_for = script_truthy_sleep_for(ms_to_next, remaining);
        if sleep_for.is_zero() {
            Ok(PageVmRuntimeExpressionAwaitAdvance::Progressed { pending_call })
        } else {
            Ok(PageVmRuntimeExpressionAwaitAdvance::Waiting {
                sleep_for,
                pending_call,
            })
        }
    }
}
