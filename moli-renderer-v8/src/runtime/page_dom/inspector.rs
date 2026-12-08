#[cfg(feature = "devtools-protocol")]
impl PageVm {
    pub(crate) fn dispatch_runtime_protocol_message_for_inspector_session(
        &mut self,
        inspector_session_id: Option<&str>,
        raw_json: &str,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>> {
        let messages = self
            .vm_mut()
            .dispatch_inspector_protocol_message_for_session(inspector_session_id, raw_json)?;
        self.capture_runtime_inspector_v8_state(inspector_session_id);
        self.record_runtime_inspector_protocol_configuration_command(
            inspector_session_id,
            raw_json,
            &messages,
        );
        Ok(messages)
    }

    pub(crate) fn dispatch_frontend_runtime_protocol_message_for_inspector_session_with_deferred_response(
        &mut self,
        inspector_session_id: Option<&str>,
        raw_json: &str,
        deferred_response: RendererRuntimeInspectorResponseSender,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>> {
        self.dispatch_runtime_protocol_message_with_command_output(
            inspector_session_id,
            raw_json,
            deferred_response,
        )
    }

    pub(crate) fn dispatch_runtime_protocol_message_for_inspector_session_with_context_resolution(
        &mut self,
        inspector_session_id: Option<&str>,
        action: &str,
        raw_json: &str,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>> {
        if action == "evaluate"
            && let Some(messages) = self.try_dispatch_child_default_runtime_evaluate(raw_json)?
        {
            return Ok(messages);
        }
        let prepared_json =
            self.prepare_runtime_protocol_message_with_context_resolution(action, raw_json)?;
        let messages = self
            .vm_mut()
            .dispatch_inspector_protocol_message_for_session(
                inspector_session_id,
                &prepared_json,
            )?;
        self.capture_runtime_inspector_v8_state(inspector_session_id);
        self.record_runtime_inspector_protocol_configuration_command(
            inspector_session_id,
            &prepared_json,
            &messages,
        );
        Ok(messages)
    }

    pub(crate) fn dispatch_frontend_runtime_protocol_message_for_inspector_session_with_context_resolution_and_deferred_response(
        &mut self,
        inspector_session_id: Option<&str>,
        action: &str,
        raw_json: &str,
        deferred_response: RendererRuntimeInspectorResponseSender,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>> {
        if action == "evaluate"
            && let Some(messages) = self.try_dispatch_child_default_runtime_evaluate(raw_json)?
        {
            let call_id = deferred_response.call_id();
            if let Some(message) = messages.into_iter().next() {
                if deferred_response.response_delivery()
                    == moli_page_types::RendererInspectorResponseDelivery::SessionSink
                {
                    let deferred_response = self.vm().route_frontend_runtime_inspector_response(
                        inspector_session_id,
                        deferred_response,
                    )?;
                    let settlement = deferred_response.finalize_output(
                        RendererRuntimeCommandOutput::from_inspector_message(message),
                    );
                    self.append_runtime_command_output_settlement(settlement);
                } else if let Err(message) =
                    deferred_response.send(message.into_v8_inspector_message())
                {
                    tracing::debug!(
                        call_id,
                        message = ?message,
                        "dropping child-frame runtime response because deferred receiver was closed"
                    );
                }
            }
            return Ok(Vec::new());
        }
        let prepared_json =
            self.prepare_runtime_protocol_message_with_context_resolution(action, raw_json)?;
        self.dispatch_runtime_protocol_message_with_command_output(
            inspector_session_id,
            &prepared_json,
            deferred_response,
        )
    }

    fn dispatch_runtime_protocol_message_with_command_output(
        &mut self,
        inspector_session_id: Option<&str>,
        raw_json: &str,
        mut deferred_response: RendererRuntimeInspectorResponseSender,
    ) -> Result<Vec<RendererRuntimeInspectorMessage>> {
        ensure!(
            self.pending_runtime_command_output.is_none(),
            "renderer runtime command output scopes cannot overlap"
        );
        ensure!(
            !self.runtime_command_settlement.has_session_response(),
            "a previous runtime session response must settle at its owner boundary before another command starts"
        );
        // A V8 Inspector response can settle after this command's physical
        // Page turn. Commit it through the Page owner so the response carries
        // the exact concrete-output tail visible at that owner boundary.
        // Otherwise the protocol scheduler could expose the response before
        // Console/lifecycle/target records produced by the same Page.
        if let Some(owner_wake) = self.runtime_hooks.owner_wake() {
            deferred_response = deferred_response.defer_publication_to_page_owner(owner_wake);
        }
        let protocol_configuration_command = serde_json::from_str::<Value>(raw_json)
            .ok()
            .and_then(|message| {
                renderer_inspector_protocol_configuration_command_from_message(&message)
            })
            .map(|(_, command)| command);
        let scope_id = PageVmRuntimeCommandOutputScopeId(self.next_runtime_command_output_scope_id);
        self.next_runtime_command_output_scope_id = self
            .next_runtime_command_output_scope_id
            .checked_add(1)
            .ok_or_else(|| anyhow::anyhow!("renderer runtime command output scope ID overflow"))?;
        let recorder = RendererRuntimeCommandOutputRecorder::new(
            inspector_session_id.map(str::to_owned),
            deferred_response.call_id(),
        );
        self.pending_runtime_command_output = Some(PageVmRuntimeCommandOutputScope {
            id: scope_id,
            inspector_session_id: inspector_session_id.map(str::to_owned),
            protocol_configuration_command,
            recorder: recorder.clone(),
            lifecycle_target:
                PageVmRuntimeCommandLifecycleTarget::AwaitingExplicitDocumentReplacement,
        });
        let dispatch_result = self
            .vm_mut()
            .dispatch_inspector_protocol_message_for_session_with_deferred_response_and_command_output(
                inspector_session_id,
                raw_json,
                deferred_response,
                recorder.clone(),
            );
        if let Some(state) = self.vm().inspector_v8_session_state(inspector_session_id) {
            recorder.set_v8_state_update(state);
        }
        let replacement_lifecycle_ready = dispatch_result.is_ok()
            && self
                .ready_document_replacement_lifecycle_admission()
                .is_some();
        if replacement_lifecycle_ready {
            return Ok(Vec::new());
        }

        let had_response = recorder.has_response();
        let command_error = dispatch_result.as_ref().err().map(ToString::to_string);
        self.finish_pending_runtime_command_output(command_error, dispatch_result.is_err());

        if had_response {
            return Ok(Vec::new());
        }
        dispatch_result?;
        Ok(Vec::new())
    }

    fn capture_runtime_inspector_v8_state(&mut self, inspector_session_id: Option<&str>) {
        if let Some(state) = self.vm().inspector_v8_session_state(inspector_session_id) {
            self.runtime_command_settlement.set_v8_state_update(state);
        }
    }

    pub(super) fn has_pending_runtime_command_lifecycle(&self) -> bool {
        self.pending_runtime_command_output.is_some()
    }

    pub(super) fn pending_runtime_command_output_scope_id(
        &self,
    ) -> Option<PageVmRuntimeCommandOutputScopeId> {
        self.pending_runtime_command_output
            .as_ref()
            .map(|scope| scope.id)
    }

    pub(super) fn bind_pending_runtime_command_lifecycle_observer(
        &mut self,
        document: RendererDocumentLifecycleIdentity,
    ) -> Result<()> {
        let scope = self
            .pending_runtime_command_output
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("runtime command lifecycle observer is not pending"))?;
        match scope.lifecycle_target {
            PageVmRuntimeCommandLifecycleTarget::AwaitingExplicitDocumentReplacement => {
                scope.lifecycle_target = PageVmRuntimeCommandLifecycleTarget::Exact(document);
                Ok(())
            }
            PageVmRuntimeCommandLifecycleTarget::Exact(existing) => {
                ensure!(
                    existing == document,
                    "runtime command lifecycle observer cannot be rebound to another Document"
                );
                Ok(())
            }
        }
    }

    pub(super) fn abandon_pending_runtime_command_lifecycle(
        &mut self,
        expected_scope_id: PageVmRuntimeCommandOutputScopeId,
    ) -> bool {
        if !self
            .pending_runtime_command_output
            .as_ref()
            .is_some_and(|scope| scope.id == expected_scope_id)
        {
            return false;
        }
        let Some(scope) = self.pending_runtime_command_output.take() else {
            return false;
        };
        self.vm()
            .end_runtime_inspector_command_output(scope.inspector_session_id.as_deref());
        self.vm().cancel_runtime_inspector_response_for_session(
            scope.inspector_session_id.as_deref(),
            scope.recorder.call_id(),
        );
        true
    }

    pub(super) fn finish_pending_runtime_command_output(
        &mut self,
        error_message: Option<String>,
        cancel_unparked_response: bool,
    ) -> bool {
        let Some(scope) = self.pending_runtime_command_output.take() else {
            return false;
        };
        let had_response = scope.recorder.has_response();
        self.vm()
            .end_runtime_inspector_command_output(scope.inspector_session_id.as_deref());

        if scope.recorder.response_succeeded()
            && let Some(command) = scope.protocol_configuration_command
        {
            self.apply_successful_runtime_inspector_protocol_configuration_command(
                scope.inspector_session_id.as_deref(),
                command,
            );
        }
        if cancel_unparked_response && !had_response {
            self.vm().cancel_runtime_inspector_response_for_session(
                scope.inspector_session_id.as_deref(),
                scope.recorder.call_id(),
            );
        }
        let settlement = match error_message {
            Some(message) if had_response => {
                Some(scope.recorder.finish_with_error_for_page(message))
            }
            Some(_) => {
                let _ = scope.recorder.finish();
                None
            }
            None => Some(scope.recorder.finish_for_page()),
        };
        if let Some(settlement) = settlement {
            self.append_runtime_command_output_settlement(settlement);
        }
        had_response
    }

    fn append_runtime_command_output_settlement(
        &mut self,
        settlement: super::RendererRuntimeCommandOutputSettlement,
    ) {
        self.runtime_command_settlement.append(settlement);
    }

    fn record_runtime_inspector_protocol_configuration_command(
        &mut self,
        inspector_session_id: Option<&str>,
        raw_json: &str,
        messages: &[RendererRuntimeInspectorMessage],
    ) {
        let Ok(message) = serde_json::from_str::<Value>(raw_json) else {
            return;
        };
        let Some(call_id) = message.get("id").and_then(Value::as_u64) else {
            return;
        };
        if renderer_inspector_response_succeeded(messages, call_id)
            && let Some((_call_id, command)) =
                renderer_inspector_protocol_configuration_command_from_message(&message)
        {
            self.apply_successful_runtime_inspector_protocol_configuration_command(
                inspector_session_id,
                command,
            );
        }
    }

    fn apply_successful_runtime_inspector_protocol_configuration_command(
        &mut self,
        inspector_session_id: Option<&str>,
        command: RendererInspectorProtocolConfigurationCommand,
    ) {
        let session_key = DevToolsSessionKey::from_wire_session_id(
            inspector_session_id.filter(|session_id| !session_id.is_empty()),
        );
        let remove = {
            let configuration = self
                .runtime_inspector_protocol_configurations
                .entry(session_key.clone())
                .or_default();
            configuration.apply_successful_command(command);
            !configuration.requires_restore()
        };
        if remove {
            self.runtime_inspector_protocol_configurations
                .remove(&session_key);
        }
    }

    fn runtime_inspector_frontend_restore_enabled(
        &self,
        inspector_session_id: Option<&str>,
    ) -> bool {
        let session_key = DevToolsSessionKey::from_wire_session_id(
            inspector_session_id.filter(|session_id| !session_id.is_empty()),
        );
        self.runtime_inspector_protocol_configurations
            .get(&session_key)
            .is_some_and(|configuration| configuration.runtime_frontend_enabled)
    }

    pub(crate) fn configure_dom_debugger_event_listener_breakpoint(
        &mut self,
        inspector_session_id: Option<&str>,
        breakpoint: RendererDomDebuggerEventListenerBreakpoint,
        enabled: bool,
    ) {
        self.vm_mut()
            .configure_dom_debugger_event_listener_breakpoint(
                inspector_session_id,
                breakpoint.clone(),
                enabled,
            );
        let session_key = DevToolsSessionKey::from_wire_session_id(
            inspector_session_id.filter(|session_id| !session_id.is_empty()),
        );
        let remove = {
            let configuration = self
                .runtime_inspector_protocol_configurations
                .entry(session_key.clone())
                .or_default();
            if enabled {
                configuration.set_dom_debugger_event_listener_breakpoint(breakpoint);
            } else {
                configuration.remove_dom_debugger_event_listener_breakpoint(&breakpoint);
            }
            !configuration.requires_restore()
        };
        if remove {
            self.runtime_inspector_protocol_configurations
                .remove(&session_key);
        }
    }

    pub(crate) fn configure_dom_debugger_xhr_breakpoint(
        &mut self,
        inspector_session_id: Option<&str>,
        breakpoint: RendererDomDebuggerXhrBreakpoint,
        enabled: bool,
    ) {
        self.vm_mut().configure_dom_debugger_xhr_breakpoint(
            inspector_session_id,
            breakpoint.clone(),
            enabled,
        );
        let session_key = DevToolsSessionKey::from_wire_session_id(
            inspector_session_id.filter(|session_id| !session_id.is_empty()),
        );
        let remove = {
            let configuration = self
                .runtime_inspector_protocol_configurations
                .entry(session_key.clone())
                .or_default();
            if enabled {
                configuration.set_dom_debugger_xhr_breakpoint(breakpoint);
            } else {
                configuration.remove_dom_debugger_xhr_breakpoint(&breakpoint);
            }
            !configuration.requires_restore()
        };
        if remove {
            self.runtime_inspector_protocol_configurations
                .remove(&session_key);
        }
    }

    fn try_dispatch_child_default_runtime_evaluate(
        &mut self,
        raw_json: &str,
    ) -> Result<Option<Vec<RendererRuntimeInspectorMessage>>> {
        let message: Value = serde_json::from_str(raw_json)?;
        if message.get("method").and_then(Value::as_str) != Some("Runtime.evaluate") {
            return Ok(None);
        }
        let Some(params) = message.get("params").and_then(Value::as_object) else {
            return Ok(None);
        };
        let Some(context_id) = params.get("contextId").and_then(Value::as_i64) else {
            return Ok(None);
        };
        if self
            .vm_mut()
            .child_default_frame_id_for_execution_context_id(context_id)
            .is_none()
        {
            return Ok(None);
        }
        if params.get("objectGroup").is_some()
            || params.get("generatePreview").and_then(Value::as_bool) == Some(true)
            || params.get("returnByValue").and_then(Value::as_bool) != Some(true)
        {
            return Ok(None);
        }
        let expression = params
            .get("expression")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let await_promise = params
            .get("awaitPromise")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let user_gesture = params
            .get("userGesture")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let file_prompt_handler = params
            .get(crate::script_vm::WEBDRIVER_BIDI_FILE_PROMPT_HANDLER_PARAM)
            .and_then(Value::as_str)
            .filter(|handler| matches!(*handler, "accept" | "dismiss"));
        let id = message.get("id").cloned().unwrap_or(Value::Null);
        let result = self
            .vm_mut()
            .evaluate_expression_by_value_payload_in_context_with_await(
                Some(context_id),
                expression,
                await_promise,
                user_gesture,
                file_prompt_handler,
            );
        let response = match result {
            Ok(payload) if payload.get("exception").is_none() => {
                json!({ "id": id, "result": { "result": payload } })
            }
            Ok(payload) => {
                let description = payload
                    .get("exception")
                    .and_then(Value::as_str)
                    .unwrap_or("Error");
                json!({
                    "id": id,
                    "result": {
                        "result": {
                            "type": "object",
                            "subtype": "error",
                            "description": description,
                        },
                        "exceptionDetails": {
                            "text": "Uncaught",
                            "executionContextId": context_id,
                            "exception": {
                                "type": "object",
                                "subtype": "error",
                                "description": description,
                            },
                        },
                    },
                })
            }
            Err(error) => {
                json!({
                    "id": id,
                    "error": {
                        "code": -32000,
                        "message": error.to_string(),
                    },
                })
            }
        };
        Ok(Some(vec![RendererRuntimeInspectorMessage::protocol(
            response,
        )]))
    }

    fn prepare_runtime_protocol_message_with_context_resolution(
        &mut self,
        action: &str,
        raw_json: &str,
    ) -> Result<String> {
        let context_param_name = match action {
            "evaluate" => Some("contextId"),
            "callFunctionOn" | "addBinding" => Some("executionContextId"),
            _ => None,
        };
        let Some(context_param_name) = context_param_name else {
            return Ok(raw_json.to_owned());
        };

        let mut message: Value = serde_json::from_str(raw_json)?;
        let params = message
            .as_object_mut()
            .and_then(|message| {
                message
                    .entry("params")
                    .or_insert_with(|| json!({}))
                    .as_object_mut()
            })
            .ok_or_else(|| anyhow!("runtime protocol params must be an object"))?;

        if let Some(context_id) = params.get(context_param_name).and_then(Value::as_i64) {
            self.rewrite_isolated_runtime_context_param(params, context_param_name, context_id)?;
        } else if action == "callFunctionOn"
            && !params.contains_key("objectId")
            && !params.contains_key("uniqueContextId")
            && let Some(context_id) = self.default_execution_context_id()
        {
            params.insert(context_param_name.to_owned(), json!(context_id));
        }

        Ok(serde_json::to_string(&message)?)
    }

    fn rewrite_isolated_runtime_context_param(
        &mut self,
        params: &mut serde_json::Map<String, Value>,
        context_param_name: &str,
        context_id: i64,
    ) -> Result<()> {
        if !self.has_isolated_execution_context_id(context_id) {
            return Ok(());
        }

        self.ensure_isolated_worlds_attached_to_inspector()?;
        if let Some(inspector_context_id) =
            self.inspector_execution_context_id_for_isolated_context(context_id)
        {
            params.insert(context_param_name.to_owned(), json!(inspector_context_id));
        }
        Ok(())
    }
}
