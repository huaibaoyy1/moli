#[cfg(feature = "devtools-protocol")]
impl PageVm {
    pub(crate) fn set_stored_runtime_bindings(
        &mut self,
        bindings: &[crate::protocol_types::RuntimeBindingRegistration],
    ) {
        self.runtime_bindings = bindings.to_vec();
        self.vm_mut().set_stored_runtime_bindings(bindings);
    }

    pub(crate) fn set_inspector_session_runtime_bindings(
        &mut self,
        inspector_session_id: Option<&str>,
        bindings: &[crate::protocol_types::RuntimeBindingRegistration],
    ) {
        self.vm_mut()
            .set_inspector_session_runtime_bindings(inspector_session_id, bindings);
        let session_key = DevToolsSessionKey::from_wire_session_id(
            inspector_session_id.filter(|session_id| !session_id.is_empty()),
        );
        let remove = {
            let configuration = self
                .runtime_inspector_protocol_configurations
                .entry(session_key.clone())
                .or_default();
            configuration.runtime_bindings = bindings.to_vec();
            !configuration.requires_restore()
        };
        if remove {
            self.runtime_inspector_protocol_configurations
                .remove(&session_key);
        }
    }

    pub(crate) fn inspector_session_runtime_bindings_for_world(
        &self,
        inspector_session_id: Option<&str>,
        world_name: &str,
    ) -> Vec<crate::protocol_types::RuntimeBindingRegistration> {
        self.vm()
            .inspector_session_runtime_bindings(inspector_session_id)
            .into_iter()
            .filter(|binding| binding.execution_context_name.as_deref() == Some(world_name))
            .collect()
    }

    pub(crate) fn set_runtime_binding_state(
        &mut self,
        inspector_session_id: Option<&str>,
        stored_runtime_bindings: &[crate::protocol_types::RuntimeBindingRegistration],
        session_runtime_bindings: &[crate::protocol_types::RuntimeBindingRegistration],
    ) {
        // Target attachment applies binding state before exposing the session
        // to frontend commands. Even an empty state must establish the
        // concrete renderer DevTools session/output capability: otherwise an
        // attached session whose first command is a non-V8 IO agent has no
        // session host through which to publish its terminal response.
        self.vm_mut()
            .ensure_runtime_inspector_session(inspector_session_id);
        self.set_stored_runtime_bindings(stored_runtime_bindings);
        self.set_inspector_session_runtime_bindings(inspector_session_id, session_runtime_bindings);
    }

    pub(crate) fn detach_runtime_inspector_session(
        &mut self,
        inspector_session_id: Option<&str>,
    ) -> bool {
        let session_key = DevToolsSessionKey::from_wire_session_id(
            inspector_session_id.filter(|session_id| !session_id.is_empty()),
        );
        self.runtime_bindings
            .retain(|binding| binding.devtools_session.as_ref() != Some(&session_key));
        let runtime_bindings = self.runtime_bindings.clone();
        self.vm_mut().set_stored_runtime_bindings(&runtime_bindings);
        let detached = self
            .vm_mut()
            .detach_runtime_inspector_session(inspector_session_id);
        self.runtime_inspector_protocol_configurations
            .remove(&session_key);
        detached
    }

    pub(crate) fn install_runtime_binding(
        &mut self,
        name: &str,
        execution_context_name: Option<&str>,
        execution_context_id: Option<i64>,
    ) -> Result<()> {
        self.vm_mut()
            .install_runtime_binding(name, execution_context_name, execution_context_id)
    }

    pub(crate) fn remove_runtime_binding(&mut self, name: &str) -> Result<()> {
        self.vm_mut().remove_runtime_binding(name)
    }

    pub(crate) fn remove_default_runtime_binding(&mut self, name: &str) -> Result<()> {
        self.vm_mut().remove_default_runtime_binding(name)
    }
}
