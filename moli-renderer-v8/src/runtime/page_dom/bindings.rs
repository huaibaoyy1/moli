#[cfg(feature = "devtools-protocol")]
impl PageVm {
    pub(crate) fn runtime_enable_events(
        &mut self,
        inspector_session_id: Option<&str>,
    ) -> Result<RendererRuntimeCommandOutput> {
        const INTERNAL_RUNTIME_ENABLE_ID: u64 = 900_003;

        // The renderer-owner command boundary has already waited for pending
        // exact-Document child-realm tasks. Runtime.enable can therefore use
        // V8's authoritative reportAllContexts() result directly. Do not add
        // a realm-inventory replay here: live context creation has exactly one
        // producer, while late enable is this command-local V8 report.
        let already_enabled = self.runtime_inspector_frontend_restore_enabled(inspector_session_id);
        let mut messages = if already_enabled {
            Vec::new()
        } else {
            let request = json!({
                "id": INTERNAL_RUNTIME_ENABLE_ID,
                "method": "Runtime.enable",
            });
            let raw_request = serde_json::to_string(&request)?;
            let messages = self
                .vm_mut()
                .dispatch_internal_inspector_protocol_message_for_session(
                    inspector_session_id,
                    &raw_request,
                    i32::try_from(INTERNAL_RUNTIME_ENABLE_ID)
                        .expect("bounded internal Runtime.enable call id"),
                )?;
            self.record_runtime_inspector_protocol_configuration_command(
                inspector_session_id,
                &raw_request,
                &messages,
            );
            messages
        };
        self.vm_mut()
            .ensure_isolated_worlds_attached_to_inspector()?;
        messages.extend(
            self.vm_mut()
                .take_runtime_inspector_messages(inspector_session_id),
        );
        let messages = messages
            .into_iter()
            .filter(RendererRuntimeInspectorMessage::has_v8_inspector_method)
            .collect();
        let mut output = RendererRuntimeCommandOutput::from_messages(messages);
        if let Some(state) = self.vm().inspector_v8_session_state(inspector_session_id) {
            output.set_v8_state_update(state);
        }
        Ok(output)
    }

    pub(crate) fn add_runtime_binding(
        &mut self,
        inspector_session_id: Option<&str>,
        name: &str,
        execution_context_name: Option<&str>,
        execution_context_id: Option<i64>,
    ) -> Result<()> {
        const INTERNAL_RUNTIME_ADD_BINDING_ID: u64 = 900_004;

        let inspector_execution_context_id = if let Some(execution_context_id) =
            execution_context_id
        {
            if self.has_isolated_execution_context_id(execution_context_id) {
                match self.inspector_execution_context_id_for_isolated_context(execution_context_id)
                {
                    Some(inspector_context_id) => Some(inspector_context_id),
                    None => {
                        self.install_runtime_binding(
                            name,
                            execution_context_name,
                            Some(execution_context_id),
                        )?;
                        return Ok(());
                    }
                }
            } else {
                Some(execution_context_id)
            }
        } else {
            None
        };

        let mut params = json!({ "name": name });
        if let Some(execution_context_name) = execution_context_name {
            params["executionContextName"] = json!(execution_context_name);
        }
        if let Some(inspector_execution_context_id) = inspector_execution_context_id {
            params["executionContextId"] = json!(inspector_execution_context_id);
        }
        let request = json!({
            "id": INTERNAL_RUNTIME_ADD_BINDING_ID,
            "method": "Runtime.addBinding",
            "params": params,
        });
        let raw_request = serde_json::to_string(&request)?;
        let messages = self
            .vm_mut()
            .dispatch_inspector_protocol_message_for_session(inspector_session_id, &raw_request)?;
        if let Some(response) =
            runtime_inspector_response_message(&messages, INTERNAL_RUNTIME_ADD_BINDING_ID)
            && let Some(error) = response.get("error")
        {
            return Err(anyhow!("failed to add runtime binding: {error}"));
        }
        self.install_runtime_binding(name, execution_context_name, execution_context_id)?;
        Ok(())
    }
}
