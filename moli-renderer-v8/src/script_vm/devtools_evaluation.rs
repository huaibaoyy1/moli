use super::*;

impl ScriptVm {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn begin_devtools_evaluate(
        &mut self,
        execution_context_id: Option<i64>,
        expression: &str,
        await_promise: bool,
        user_gesture: bool,
        file_prompt_handler: Option<&str>,
        code_generation_policy: RuntimeEvaluateCodeGenerationPolicy,
        result_mode: RuntimeEvaluateResultMode,
    ) -> Result<RuntimeEvaluateOutcome> {
        self.validate_runtime_evaluate_context(execution_context_id)?;
        let call_id = self.next_internal_runtime_evaluate_call_id()?;
        let mut params = serde_json::Map::new();
        params.insert("expression".to_owned(), json!(expression));
        params.insert("awaitPromise".to_owned(), json!(await_promise));
        params.insert(
            "returnByValue".to_owned(),
            json!(result_mode.returns_by_value()),
        );
        params.insert(
            "allowUnsafeEvalBlockedByCSP".to_owned(),
            json!(code_generation_policy.allows_unsafe_eval_blocked_by_csp()),
        );
        if let Some(execution_context_id) = execution_context_id {
            params.insert("contextId".to_owned(), json!(execution_context_id));
        }
        if user_gesture {
            params.insert("userGesture".to_owned(), json!(true));
        }
        if let Some(file_prompt_handler) = file_prompt_handler {
            params.insert(
                WEBDRIVER_BIDI_FILE_PROMPT_HANDLER_PARAM.to_owned(),
                json!(file_prompt_handler),
            );
        }
        let raw_request = serde_json::to_string(&json!({
            "id": call_id,
            "method": "Runtime.evaluate",
            "params": params,
        }))
        .context("failed to encode internal Runtime.evaluate request")?;
        let (response_tx, mut response_rx) = tokio::sync::oneshot::channel();
        self.dispatch_internal_runtime_evaluate_protocol_message(
            &raw_request,
            RendererRuntimeInspectorResponseSender::new(call_id, response_tx),
        )?;
        match response_rx.try_recv() {
            Ok(completion) => self
                .runtime_evaluate_payload_from_completion(completion)
                .map(RuntimeEvaluateOutcome::Complete),
            Err(tokio::sync::oneshot::error::TryRecvError::Empty) if await_promise => {
                self.pending_inspector_runtime_evaluates
                    .insert(call_id, response_rx);
                Ok(RuntimeEvaluateOutcome::Pending(
                    PendingRuntimeEvaluateCall { call_id },
                ))
            }
            Err(tokio::sync::oneshot::error::TryRecvError::Empty) => {
                self.page_inspector
                    .cancel_internal_runtime_evaluate_response(call_id);
                Err(anyhow!(
                    "internal Runtime.evaluate `{call_id}` produced no synchronous response"
                ))
            }
            Err(tokio::sync::oneshot::error::TryRecvError::Closed) => Err(anyhow!(
                "internal Runtime.evaluate `{call_id}` response channel closed"
            )),
        }
    }

    pub(crate) fn poll_pending_devtools_evaluate(
        &mut self,
        pending: PendingRuntimeEvaluateCall,
    ) -> Result<RuntimeEvaluateOutcome> {
        let Some(response_rx) = self
            .pending_inspector_runtime_evaluates
            .get_mut(&pending.call_id)
        else {
            return Err(anyhow!(
                "internal Runtime.evaluate `{}` is no longer pending",
                pending.call_id
            ));
        };
        match response_rx.try_recv() {
            Ok(completion) => {
                self.pending_inspector_runtime_evaluates
                    .remove(&pending.call_id);
                self.runtime_evaluate_payload_from_completion(completion)
                    .map(RuntimeEvaluateOutcome::Complete)
            }
            Err(tokio::sync::oneshot::error::TryRecvError::Empty) => {
                Ok(RuntimeEvaluateOutcome::Pending(pending))
            }
            Err(tokio::sync::oneshot::error::TryRecvError::Closed) => {
                self.pending_inspector_runtime_evaluates
                    .remove(&pending.call_id);
                Err(anyhow!(
                    "internal Runtime.evaluate `{}` response channel closed",
                    pending.call_id
                ))
            }
        }
    }

    pub(crate) fn cancel_pending_devtools_evaluate(&mut self, pending: PendingRuntimeEvaluateCall) {
        if self
            .pending_inspector_runtime_evaluates
            .remove(&pending.call_id)
            .is_some()
        {
            self.page_inspector
                .cancel_internal_runtime_evaluate_response(pending.call_id);
        }
    }

    pub(super) fn runtime_evaluate_payload_from_completion(
        &self,
        completion: RendererRuntimeInspectorAsyncCompletion,
    ) -> Result<Value> {
        let call_id = completion.call_id;
        let response = completion
            .output
            .into_protocol_response(call_id)
            .ok_or_else(|| anyhow!("internal Runtime.evaluate `{call_id}` returned no response"))?;
        if let Some(error) = response.get("error") {
            let message = error
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("unknown inspector error");
            return Err(anyhow!(
                "internal Runtime.evaluate `{call_id}` failed: {message}"
            ));
        }
        let result = response
            .get("result")
            .and_then(Value::as_object)
            .ok_or_else(|| {
                anyhow!("internal Runtime.evaluate `{call_id}` returned an invalid result")
            })?;
        if let Some(exception_details) = result.get("exceptionDetails") {
            let description = exception_details
                .pointer("/exception/description")
                .and_then(Value::as_str)
                .or_else(|| exception_details.get("text").and_then(Value::as_str))
                .unwrap_or("Uncaught");
            return Ok(json!({ "exception": description }));
        }
        result.get("result").cloned().ok_or_else(|| {
            anyhow!("internal Runtime.evaluate `{call_id}` returned no remote object")
        })
    }
}
