#[cfg(feature = "devtools-protocol")]
impl PageVm {
    pub(crate) fn resolve_runtime_object_for_live_handle(
        &mut self,
        inspector_session_id: Option<&str>,
        handle: crate::dom::NodeId,
        execution_context_id: Option<i64>,
        object_group: Option<&str>,
    ) -> Result<Option<RendererRuntimeRemoteObject>> {
        let context_id = if let Some(context_id) =
            self.runtime_evaluate_context_id_for_resolution(execution_context_id)?
        {
            Some(context_id)
        } else if execution_context_id.is_some() {
            return Ok(None);
        } else {
            None
        };
        self.vm_mut().wrap_live_node_for_inspector(inspector_session_id, handle, context_id, object_group.unwrap_or(""))
    }

    pub(crate) fn resolve_runtime_object_for_backend_node_id(
        &mut self,
        inspector_session_id: Option<&str>,
        backend_node_id: u32,
        execution_context_id: Option<i64>,
        object_group: Option<&str>,
    ) -> Result<RendererRuntimeRemoteObjectResolution> {
        let Some(handle) = self.live_handle_for_backend_node_id(backend_node_id) else {
            return Ok(RendererRuntimeRemoteObjectResolution::MissingNode);
        };
        let remote_object = self.resolve_runtime_object_for_live_handle(
            inspector_session_id,
            handle,
            execution_context_id,
            object_group,
        )?;
        match remote_object {
            Some(remote_object) => Ok(RendererRuntimeRemoteObjectResolution::Found(remote_object)),
            None if execution_context_id.is_some() => {
                Ok(RendererRuntimeRemoteObjectResolution::MissingContext)
            }
            None => Ok(RendererRuntimeRemoteObjectResolution::MissingNode),
        }
    }

    fn runtime_evaluate_context_id_for_resolution(
        &self,
        execution_context_id: Option<i64>,
    ) -> Result<Option<i64>> {
        match execution_context_id {
            Some(context_id) => {
                if let Some(inspector_context_id) =
                    self.inspector_execution_context_id_for_isolated_context(context_id)
                {
                    Ok(Some(inspector_context_id))
                } else if self.has_isolated_execution_context_id(context_id) {
                    Ok(None)
                } else {
                    Ok(Some(context_id))
                }
            }
            None => Ok(None),
        }
    }

}
