impl PageVm {
    pub(crate) fn run_page_surface_override_script(&mut self, source: &str) -> Result<()> {
        if self.script_execution_disabled() {
            return Ok(());
        }
        self.vm_mut().exec_runtime_turn(source, None)
    }

    pub(crate) fn run_document_start_script_now_with_runtime_state(
        &mut self,
        #[cfg(feature = "devtools-protocol")] inspector_session_id: Option<&str>,
        script: &DocumentStartScript,
    ) -> Result<Option<(i64, bool)>> {
        if self.script_execution_disabled() {
            return Ok(None);
        }

        #[cfg(not(feature = "devtools-protocol"))]
        let created_world_before_script = false;
        #[cfg(feature = "devtools-protocol")]
        let mut created_world_before_script = false;
        #[cfg(feature = "devtools-protocol")]
        if let Some(world_name) = script.world_name.as_deref() {
            let session_key = DevToolsSessionKey::from_wire_session_id(
                inspector_session_id.filter(|session_id| !session_id.is_empty()),
            );
            let runtime_bindings = if script.devtools_session.as_ref() == Some(&session_key) {
                self.inspector_session_runtime_bindings_for_world(inspector_session_id, world_name)
            } else {
                self.runtime_bindings
                    .iter()
                    .filter(|binding| {
                        binding.devtools_session.as_ref() == script.devtools_session.as_ref()
                            && binding.execution_context_name.as_deref() == Some(world_name)
                    })
                    .cloned()
                    .collect()
            };
            if !runtime_bindings.is_empty() {
                let had_world = self.vm().has_isolated_world_for_owner(
                    script.devtools_session.as_ref(),
                    None,
                    world_name,
                );
                let execution_context_id = self.vm_mut().ensure_isolated_world_for_owner(
                    script.devtools_session.as_ref(),
                    world_name,
                    false,
                )?;
                created_world_before_script = !had_world;
                for binding in runtime_bindings {
                    self.install_runtime_binding(
                        &binding.name,
                        Some(world_name),
                        Some(execution_context_id),
                    )?;
                }
            }
        }

        Ok(self.vm_mut().run_document_start_script_now(script)?.map(
            |(execution_context_id, created)| {
                (execution_context_id, created || created_world_before_script)
            },
        ))
    }

    pub(crate) fn add_document_start_script_runtime_activity(
        &mut self,
        #[cfg(feature = "devtools-protocol")] inspector_session_id: Option<&str>,
        script: &DocumentStartScript,
        run_immediately: bool,
    ) -> Result<Option<(i64, bool)>> {
        self.document_start_scripts.push(std::sync::Arc::new(script.clone()));
        let scripts = self.document_start_scripts.clone();
        self.vm_mut().set_shared_document_start_scripts(scripts);
        if !run_immediately {
            return Ok(None);
        }
        if !script.runs_in_documents() {
            return self.vm_mut().check_script_syntax(&script.source).map(|()| None);
        }
        // 先记下已有子框架：主文档执行期间新建的 iframe 会自行执行已登记的脚本，不能重复。
        let children = if script.host_target.is_some() { self.vm().materialized_child_execution_context_ids() } else { Vec::new() };
        let result = self.run_document_start_script_now_with_runtime_state(
            #[cfg(feature = "devtools-protocol")]
            inspector_session_id,
            script,
        )?;
        for id in children {
            if let Err(error) = self.run_document_start_script_in_execution_context(id, script) {
                tracing::warn!(%error, execution_context_id = id, "init script failed in existing child frame");
            }
        }
        Ok(result)
    }

    pub(crate) fn run_document_start_script_in_execution_context(
        &mut self,
        execution_context_id: i64,
        script: &DocumentStartScript,
    ) -> Result<()> {
        if self.script_execution_disabled() {
            return Ok(());
        }
        self.vm_mut()
            .run_document_start_script_in_execution_context(execution_context_id, script)
    }

    #[cfg(test)]
    pub(crate) fn set_stored_document_start_scripts(&mut self, scripts: &[DocumentStartScript]) {
        self.document_start_scripts = scripts.iter().cloned().map(std::sync::Arc::new).collect();
        let scripts = self.document_start_scripts.clone();
        self.vm_mut().set_shared_document_start_scripts(scripts);
    }

    pub(crate) fn remove_document_start_script_by_registry_key(&mut self, registry_key: &str) {
        self.document_start_scripts
            .retain(|script| script.registry_key.as_deref() != Some(registry_key));
        let scripts = self.document_start_scripts.clone();
        self.vm_mut().set_shared_document_start_scripts(scripts);
    }
}
