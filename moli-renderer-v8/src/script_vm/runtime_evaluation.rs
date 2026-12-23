use super::*;

impl ScriptVm {
    pub(crate) fn evaluate_expression_payload_with_await(
        &mut self,
        expression: &str,
        await_promise: bool,
        user_gesture: bool,
    ) -> Result<Value> {
        let outcome = self.begin_runtime_evaluate(
            None,
            expression,
            await_promise,
            user_gesture,
            None,
            RuntimeEvaluateCodeGenerationPolicy::from_cdp(None),
            RuntimeEvaluateResultMode::RemoteObject,
        )?;
        self.require_completed_runtime_evaluate(outcome)
    }

    pub(crate) fn evaluate_expression_payload_in_context_with_await(
        &mut self,
        execution_context_id: Option<i64>,
        expression: &str,
        await_promise: bool,
        user_gesture: bool,
        file_prompt_handler: Option<&str>,
    ) -> Result<Value> {
        let outcome = self.begin_runtime_evaluate(
            execution_context_id,
            expression,
            await_promise,
            user_gesture,
            file_prompt_handler,
            RuntimeEvaluateCodeGenerationPolicy::from_cdp(None),
            RuntimeEvaluateResultMode::RemoteObject,
        )?;
        self.require_completed_runtime_evaluate(outcome)
    }

    pub(crate) fn evaluate_expression_by_value_payload_in_context_with_await(
        &mut self,
        execution_context_id: Option<i64>,
        expression: &str,
        await_promise: bool,
        user_gesture: bool,
        file_prompt_handler: Option<&str>,
    ) -> Result<Value> {
        let outcome = self.begin_runtime_evaluate(
            execution_context_id,
            expression,
            await_promise,
            user_gesture,
            file_prompt_handler,
            RuntimeEvaluateCodeGenerationPolicy::from_cdp(None),
            RuntimeEvaluateResultMode::ByValue,
        )?;
        self.require_completed_runtime_evaluate(outcome)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn performance_metric_snapshot(
        &mut self,
    ) -> Result<RendererPerformanceMetricSnapshot> {
        let snapshot_json = self
            .eval(PERFORMANCE_METRICS_SNAPSHOT_EXPRESSION)
            .context("failed to evaluate performance metric snapshot")?;
        serde_json::from_str(&snapshot_json).context("failed to decode performance metric snapshot")
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn performance_metric_snapshot_without_script(
        &self,
        lifecycle: crate::runtime::RendererDocumentLifecycleSnapshot,
        resource_count: usize,
    ) -> RendererPerformanceMetricSnapshot {
        let started_micros = lifecycle.started.timestamp_micros;
        let timestamp_ms = |timestamp_micros: u64| timestamp_micros as f64 / 1_000.0;
        let dom = moli_dom_memory_counters(self.document_runtime.dom_host().dom());
        RendererPerformanceMetricSnapshot {
            time_origin_ms: Some(timestamp_ms(started_micros)),
            now_ms: Some(
                moli_time::monotonic_timestamp_micros().saturating_sub(started_micros) as f64
                    / 1_000.0,
            ),
            navigation_start_ms: Some(timestamp_ms(started_micros)),
            dom_content_loaded_ms: lifecycle
                .dom_content_loaded
                .map(|stamp| timestamp_ms(stamp.timestamp_micros)),
            load_event_ms: lifecycle
                .load
                .map(|stamp| timestamp_ms(stamp.timestamp_micros)),
            document_count: Some(1.0),
            frame_count: Some((1 + dom.iframe_element_count) as f64),
            node_count: Some(dom.node_count as f64),
            resource_count: Some(resource_count as f64),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn begin_runtime_evaluate(
        &mut self,
        execution_context_id: Option<i64>,
        expression: &str,
        await_promise: bool,
        user_gesture: bool,
        file_prompt_handler: Option<&str>,
        code_generation_policy: RuntimeEvaluateCodeGenerationPolicy,
        result_mode: RuntimeEvaluateResultMode,
    ) -> Result<RuntimeEvaluateOutcome> {
        #[cfg(feature = "devtools-protocol")]
        if matches!(result_mode, RuntimeEvaluateResultMode::RemoteObject) {
            return self.begin_devtools_evaluate(
                execution_context_id,
                expression,
                await_promise,
                user_gesture,
                file_prompt_handler,
                code_generation_policy,
                result_mode,
            );
        }
        self.validate_runtime_evaluate_context(execution_context_id)?;
        let call_id = self.next_internal_runtime_evaluate_call_id()?;
        let target = execution_context_id
            .map(InspectorWindowDispatchTarget::ExecutionContext)
            .unwrap_or(InspectorWindowDispatchTarget::DefaultTop);
        let owner = self
            .inspector_window_dispatch_scope_for_target(target)
            .ok_or_else(|| anyhow!("evaluation Realm is no longer live"))?;
        let host_control = matches!(result_mode, RuntimeEvaluateResultMode::HostControl);
        if user_gesture {
            self._context_host
                .borrow_mut()
                .begin_protocol_user_gesture_activation();
        }
        if let Some(handler) = file_prompt_handler {
            self._context_host
                .borrow_mut()
                .begin_webdriver_bidi_file_prompt_handler(handler);
        }
        let result = self.with_context_scope_by_ptr(owner.context_ptr, |scope, _| {
            let previous = enter_inspector_window_dispatch_scope(scope, owner);
            let outcome = if host_control {
                crate::execution::begin_host_control(scope, expression)
            } else {
                crate::execution::begin(
                    scope,
                    expression,
                    await_promise,
                    code_generation_policy.allows_unsafe_eval_blocked_by_csp(),
                )
            };
            let checkpoint = Self::perform_microtask_checkpoints(scope, None);
            restore_inspector_window_dispatch_scope(scope, owner, &previous);
            checkpoint?;
            match outcome? {
                crate::execution::ExecutionOutcome::Pending(pending) => {
                    match crate::execution::poll(scope, &pending)? {
                        Some(value) => Ok(crate::execution::ExecutionOutcome::Complete(value)),
                        None => Ok(crate::execution::ExecutionOutcome::Pending(pending)),
                    }
                }
                complete => Ok(complete),
            }
        });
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
        match result? {
            crate::execution::ExecutionOutcome::Complete(value) => {
                Ok(RuntimeEvaluateOutcome::Complete(value))
            }
            crate::execution::ExecutionOutcome::Pending(pending) => {
                self.pending_internal_runtime_evaluates
                    .insert(call_id, (execution_context_id, pending));
                Ok(RuntimeEvaluateOutcome::Pending(
                    PendingRuntimeEvaluateCall { call_id },
                ))
            }
        }
    }

    /// 检查 owner 保留的 Promise；不阻塞线程，目标失效或重复消费返回错误。
    pub(crate) fn poll_pending_runtime_evaluate(
        &mut self,
        pending: PendingRuntimeEvaluateCall,
    ) -> Result<RuntimeEvaluateOutcome> {
        #[cfg(feature = "devtools-protocol")]
        if self
            .pending_inspector_runtime_evaluates
            .contains_key(&pending.call_id)
        {
            return self.poll_pending_devtools_evaluate(pending);
        }
        let (execution_context_id, evaluation) = self
            .pending_internal_runtime_evaluates
            .remove(&pending.call_id)
            .ok_or_else(|| anyhow!("evaluation `{}` is no longer pending", pending.call_id))?;
        if let Err(error) = self.validate_runtime_evaluate_context(execution_context_id) {
            self.renderer_document_isolate
                .with_renderer_document_isolate_mut(|_| drop(evaluation));
            return Err(error);
        }
        let outcome = self.with_default_context_scope(|scope, _| {
            match crate::execution::poll(scope, &evaluation) {
                Ok(Some(value)) => {
                    drop(evaluation);
                    Ok(crate::execution::ExecutionOutcome::Complete(value))
                }
                Ok(None) => Ok(crate::execution::ExecutionOutcome::Pending(evaluation)),
                Err(error) => {
                    drop(evaluation);
                    Err(error)
                }
            }
        })?;
        match outcome {
            crate::execution::ExecutionOutcome::Complete(value) => {
                Ok(RuntimeEvaluateOutcome::Complete(value))
            }
            crate::execution::ExecutionOutcome::Pending(evaluation) => {
                self.pending_internal_runtime_evaluates
                    .insert(pending.call_id, (execution_context_id, evaluation));
                Ok(RuntimeEvaluateOutcome::Pending(pending))
            }
        }
    }

    /// 取消 pending 并立即释放其 V8 句柄；重复取消无副作用，不会失败。
    pub(crate) fn cancel_pending_runtime_evaluate(&mut self, pending: PendingRuntimeEvaluateCall) {
        if let Some(evaluation) = self
            .pending_internal_runtime_evaluates
            .remove(&pending.call_id)
        {
            self.renderer_document_isolate
                .with_renderer_document_isolate_mut(|_| drop(evaluation));
        }
        #[cfg(feature = "devtools-protocol")]
        self.cancel_pending_devtools_evaluate(pending);
    }

    pub(super) fn validate_runtime_evaluate_context(
        &self,
        execution_context_id: Option<i64>,
    ) -> Result<()> {
        let Some(execution_context_id) = execution_context_id else {
            return Ok(());
        };
        if self.runtime_observable_default_execution_context_id() == Some(execution_context_id)
            || self
                .page_isolated_world_contexts
                .has_execution_context_id(execution_context_id)
            || self
                .child_frame_realm_store
                .contains_key(&execution_context_id)
        {
            return Ok(());
        }
        Err(anyhow!(
            "unknown execution context `{execution_context_id}`"
        ))
    }

    pub(super) fn next_internal_runtime_evaluate_call_id(&mut self) -> Result<i32> {
        let call_id = self.next_internal_runtime_evaluate_call_id;
        self.next_internal_runtime_evaluate_call_id =
            call_id.checked_add(1).filter(|next| *next > 0).unwrap_or(1);
        if self
            .pending_internal_runtime_evaluates
            .contains_key(&call_id)
        {
            return Err(anyhow!("internal Runtime.evaluate call id space exhausted"));
        }
        #[cfg(feature = "devtools-protocol")]
        if self
            .pending_inspector_runtime_evaluates
            .contains_key(&call_id)
        {
            return Err(anyhow!("evaluation call id space exhausted"));
        }
        Ok(call_id)
    }

    pub(super) fn require_completed_runtime_evaluate(
        &mut self,
        outcome: RuntimeEvaluateOutcome,
    ) -> Result<Value> {
        match outcome {
            RuntimeEvaluateOutcome::Complete(payload) => Ok(payload),
            RuntimeEvaluateOutcome::Pending(pending) => {
                self.cancel_pending_runtime_evaluate(pending);
                Err(anyhow!(
                    "internal Runtime.evaluate promise remained pending outside an owner continuation"
                ))
            }
        }
    }

    pub(crate) fn exec_in_execution_context(
        &mut self,
        execution_context_id: i64,
        source: &str,
    ) -> Result<()> {
        if self
            .child_frame_realm_store
            .contains_key(&execution_context_id)
        {
            return self.exec_child_frame_source_script_job_for_execution_context_id(
                execution_context_id,
                FrameScriptJobKind::Eval,
                source,
            );
        }
        self.exec_in_isolated_context(execution_context_id, source)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn runtime_binding_document_owner(
        &mut self,
        execution_context_id: Option<i64>,
    ) -> Result<FrameDocumentTaskOwner> {
        if execution_context_id.is_none()
            || execution_context_id == self.runtime_observable_default_execution_context_id()
        {
            return self
                .current_main_document_task_owner()
                .ok_or_else(|| anyhow!("Runtime binding has no current main document owner"));
        }

        let execution_context_id = execution_context_id.expect("checked execution context id");
        if let Some(world) = self
            .page_isolated_world_contexts
            .context(execution_context_id)
        {
            let owner = world.document_owner;
            if !self
                ._context_host
                .borrow()
                .document_task_owner_is_current(owner)
            {
                return Err(anyhow!(
                    "isolated execution context `{execution_context_id}` belongs to a retired document"
                ));
            }
            return Ok(owner);
        }

        self.prune_stale_child_default_execution_contexts();
        let child_handle = self
            .child_frame_realm_store
            .get(&execution_context_id)
            .map(|world| world.child_handle)
            .ok_or_else(|| anyhow!("unknown execution context `{execution_context_id}`"))?;
        self.child_frame_owner_realm_id_for_execution_context_id(execution_context_id)?;
        self._context_host
            .borrow()
            .current_child_document_task_owner(child_handle)
            .ok_or_else(|| {
                anyhow!(
                    "child execution context `{execution_context_id}` has no current document owner"
                )
            })
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn install_runtime_binding_in_default_context(&mut self, name: &str) -> Result<()> {
        let owner = self.runtime_binding_document_owner(None)?;
        let context_ptr: *const v8::Global<v8::Context> = &self.page_default_context as *const _;
        let execution_context_id = self.default_or_initial_execution_context_id().unwrap_or(0);
        self.install_runtime_binding_in_context(context_ptr, execution_context_id, owner, name)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn install_runtime_binding_in_execution_context(
        &mut self,
        execution_context_id: i64,
        name: &str,
    ) -> Result<()> {
        if execution_context_id == 0 {
            return self.install_runtime_binding_in_default_context(name);
        }
        if self
            .child_frame_realm_store
            .contains_key(&execution_context_id)
        {
            return self
                .install_runtime_binding_in_child_default_context(execution_context_id, name);
        }
        self.install_runtime_binding_in_isolated_context(execution_context_id, name)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn install_runtime_binding_in_isolated_context(
        &mut self,
        execution_context_id: i64,
        name: &str,
    ) -> Result<()> {
        let owner = self.runtime_binding_document_owner(Some(execution_context_id))?;
        let context_ptr: *const v8::Global<v8::Context> = self
            .page_isolated_world_contexts
            .context(execution_context_id)
            .map(|world| &world.context as *const _)
            .ok_or_else(|| {
                anyhow!("unknown isolated execution context `{execution_context_id}`")
            })?;
        self.install_runtime_binding_in_context(context_ptr, execution_context_id, owner, name)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn install_runtime_binding_in_child_default_context(
        &mut self,
        execution_context_id: i64,
        name: &str,
    ) -> Result<()> {
        let owner = self.runtime_binding_document_owner(Some(execution_context_id))?;
        let context_ptr =
            self.child_frame_realm_context_ptr_for_execution_context_id(execution_context_id)?;
        self.install_runtime_binding_in_context(context_ptr, execution_context_id, owner, name)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn install_runtime_binding_in_context(
        &mut self,
        context_ptr: *const v8::Global<v8::Context>,
        execution_context_id: i64,
        owner: FrameDocumentTaskOwner,
        name: &str,
    ) -> Result<()> {
        self.with_context_scope_by_ptr(context_ptr, |scope, runtime_ptr| {
            let context_token = crate::native_bridge::current_runtime_observable_context_token(
                scope,
            )
            .ok_or_else(|| anyhow!("Runtime binding context has no runtime context token"))?;
            let execution_context = crate::native_bridge::RuntimeBindingExecutionContext::new(
                owner.local_window_id,
                context_token,
            );
            // SAFETY: `with_context_scope_by_ptr` keeps the context host alive and
            // invokes this closure synchronously without retaining `runtime_ptr`.
            if !unsafe { &mut *runtime_ptr }
                .register_runtime_binding_execution_context(execution_context, owner)
            {
                return Err(anyhow!(
                    "Runtime binding context belongs to a retired document owner"
                ));
            }
            let global = scope.get_current_context().global(scope);
            let key = v8_string(scope, name)
                .ok_or_else(|| anyhow!("failed to allocate runtime binding key `{name}`"))?;
            let data = build_runtime_binding_data(
                scope,
                runtime_ptr.cast::<std::ffi::c_void>(),
                key,
                execution_context_id,
                execution_context,
            )
            .map_err(|error| anyhow!("failed to declare runtime binding data: {error}"))?;
            let binding = v8::Function::builder(runtime_binding_callback)
                .data(data.into())
                .build(scope)
                .ok_or_else(|| anyhow!("failed to create runtime binding `{name}`"))?;
            global
                .define_own_property(
                    scope,
                    key.into(),
                    binding.into(),
                    v8::PropertyAttribute::DONT_ENUM,
                )
                .unwrap_or(false)
                .then_some(())
                .ok_or_else(|| anyhow!("failed to install runtime binding `{name}`"))?;
            Ok(())
        })
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn remove_runtime_binding_from_default_context(&mut self, name: &str) -> Result<()> {
        let context_ptr: *const v8::Global<v8::Context> = &self.page_default_context as *const _;
        self.with_context_scope_by_ptr(context_ptr, |scope, _| {
            let global = scope.get_current_context().global(scope);
            let key = v8_string(scope, name)
                .ok_or_else(|| anyhow!("failed to allocate runtime binding key `{name}`"))?;
            let _ = global.delete(scope, key.into());
            Ok(())
        })
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn remove_runtime_binding_from_isolated_context(
        &mut self,
        execution_context_id: i64,
        name: &str,
    ) -> Result<()> {
        let context_ptr: *const v8::Global<v8::Context> = self
            .page_isolated_world_contexts
            .context(execution_context_id)
            .map(|world| &world.context as *const _)
            .ok_or_else(|| {
                anyhow!("unknown isolated execution context `{execution_context_id}`")
            })?;
        self.with_context_scope_by_ptr(context_ptr, |scope, _| {
            let global = scope.get_current_context().global(scope);
            let key = v8_string(scope, name)
                .ok_or_else(|| anyhow!("failed to allocate runtime binding key `{name}`"))?;
            let _ = global.delete(scope, key.into());
            Ok(())
        })
    }

    #[cfg(feature = "devtools-protocol")]
    pub(super) fn remove_runtime_binding_from_child_default_contexts(
        &mut self,
        name: &str,
    ) -> Result<()> {
        let context_ids = self
            .child_frame_realm_store
            .execution_context_ids()
            .collect::<Vec<_>>();
        for execution_context_id in context_ids {
            self.with_child_frame_realm_context_scope(execution_context_id, |scope, _| {
                let global = scope.get_current_context().global(scope);
                let key = v8_string(scope, name)
                    .ok_or_else(|| anyhow!("failed to allocate runtime binding key `{name}`"))?;
                let _ = global.delete(scope, key.into());
                Ok(())
            })?;
        }
        Ok(())
    }

    pub(super) fn content_security_policy_script_element_request<'a>(
        &self,
        script: &'a PreparedScript,
    ) -> ContentSecurityPolicyScriptElementRequest<'a> {
        let parser_inserted_by_handle =
            script.host_script_handle.as_deref().is_some_and(|handle| {
                matches!(
                    self.document_runtime.script_handle_source(handle),
                    ScriptHandleSource::ParserOwned | ScriptHandleSource::DocumentWriteOwned
                )
            });
        let parser_inserted_by_node = self
            .document_runtime
            .dom_host()
            .node(script.node_id)
            .is_some_and(|node| node.flags().parser_created());
        ContentSecurityPolicyScriptElementRequest {
            nonce: script.fetch_metadata.nonce.as_deref(),
            integrity: script.fetch_metadata.integrity.as_deref(),
            parser_inserted: parser_inserted_by_handle || parser_inserted_by_node,
        }
    }
}
