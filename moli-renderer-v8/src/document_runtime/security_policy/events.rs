impl DocumentRuntime {
    pub(crate) fn queue_content_security_policy_violation_event_best_effort<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        violation: &DocumentContentSecurityPolicyViolation,
    ) {
        if let Err(error) =
            self.queue_content_security_policy_violation_event(scope, host_ptr, violation)
        {
            tracing::error!(
                blocked_uri = violation.blocked_uri.as_str(),
                message = error.to_string().as_str(),
                "securitypolicyviolation queueing failed"
            );
        }
    }

    pub(crate) fn queue_content_security_policy_violation_event_for_element_best_effort<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        target: DomHandle,
        violation: &DocumentContentSecurityPolicyViolation,
    ) {
        if let Err(error) = self.queue_content_security_policy_violation_event_for_target(
            scope,
            host_ptr,
            Some(target),
            violation,
            true,
        ) {
            tracing::error!(
                blocked_uri = violation.blocked_uri.as_str(),
                message = error.to_string().as_str(),
                "element securitypolicyviolation queueing failed"
            );
        }
    }

    pub(crate) fn queue_content_security_policy_violation_event_without_report_best_effort<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        violation: &DocumentContentSecurityPolicyViolation,
    ) {
        if let Err(error) = self.queue_content_security_policy_violation_event_for_target(
            scope, host_ptr, None, violation, false,
        ) {
            tracing::error!(
                blocked_uri = violation.blocked_uri.as_str(),
                message = error.to_string().as_str(),
                "securitypolicyviolation event-only queueing failed"
            );
        }
    }

    pub(crate) fn queue_content_security_policy_violation_event<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        violation: &DocumentContentSecurityPolicyViolation,
    ) -> anyhow::Result<()> {
        self.queue_content_security_policy_violation_event_for_target(
            scope, host_ptr, None, violation, true,
        )
    }

    fn queue_content_security_policy_violation_event_for_target<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        target: Option<DomHandle>,
        violation: &DocumentContentSecurityPolicyViolation,
        send_report: bool,
    ) -> anyhow::Result<()> {
        #[cfg(feature = "devtools-protocol")]
        self.record_content_security_policy_inspector_issue(target, violation);
        let host = unsafe { &mut *host_ptr };
        let document_owner = host
            .current_main_document_task_owner()
            .ok_or_else(|| anyhow::anyhow!("main CSP violation document owner is unavailable"))?;
        if send_report {
            let fields = ContentSecurityPolicyViolationEventFields::from(violation);
            crate::network_host::send_content_security_policy_reports_for_window(
                scope,
                host,
                document_owner,
                None,
                &fields,
                &violation.report_uri_endpoints,
                &violation.report_to_endpoints,
            );
        }
        let event_task = match target {
            Some(target) => {
                crate::page_task_queue::ContentSecurityPolicyViolationEventTask::for_element(
                    document_owner,
                    target,
                    violation.clone(),
                )
            }
            None => crate::page_task_queue::ContentSecurityPolicyViolationEventTask::new(
                document_owner,
                violation.clone(),
            ),
        };
        let work = PostParseLifecycleWork::DispatchContentSecurityPolicyViolation(event_task);
        if self.has_active_parser_write_insertion_point() {
            self.enqueue_parser_boundary_lifecycle_work(work);
        } else if !self.dom_content_loaded_dispatched() {
            self.enqueue_parser_owned_pre_domcontentloaded_page_owned_work(
                PostParsePageOwnedWork::lifecycle_work(work),
            );
        } else {
            self.script_lifecycle
                .scripts_mut()
                .enqueue_post_parse_lifecycle_work(work);
        }
        Ok(())
    }

    pub(crate) fn dispatch_content_security_policy_violation_event_page_task<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        task: &crate::page_task_queue::ContentSecurityPolicyViolationEventTask,
    ) -> anyhow::Result<()> {
        if unsafe { &*host_ptr }.current_main_document_task_owner() != Some(task.owner()) {
            return Ok(());
        }
        let violation = task.violation();
        let event_target =
            EventTargetHandle::Node(task.target().unwrap_or_else(|| self.document_handle()));
        let event_target_value =
            event_target_value(scope, host_ptr, event_target).map_err(anyhow::Error::msg)?;
        let event = create_content_security_policy_violation_event(
            scope,
            event_target_value,
            event_target_value,
            violation,
        )
        .map_err(anyhow::Error::msg)?;
        self.dispatch_public_event_best_effort(
            scope,
            host_ptr,
            event_target,
            event,
            "securitypolicyviolation",
        )
        .map_err(anyhow::Error::msg)?;
        Ok(())
    }

    fn document_content_security_policy_strings_for_optional_document(
        &self,
        document_handle: Option<DomHandle>,
        response_policies: &[String],
        response_reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
    ) -> Vec<DocumentContentSecurityPolicyString> {
        let mut policies = document_response_content_security_policy_strings(
            response_policies,
            response_reporting_endpoints,
        );
        if let Some(handle) = document_handle {
            policies.extend(
                self.meta_content_security_policy_strings_for_document(handle)
                    .into_iter()
                    .map(|policy| DocumentContentSecurityPolicyString {
                        policy,
                        report_uri_enabled: false,
                        reporting_endpoints: self
                            .policy_container
                            .content_security_reporting_endpoints
                            .clone(),
                    }),
            );
        }
        policies
    }

    pub(crate) fn meta_content_security_policy_strings_for_document(
        &self,
        document_handle: DomHandle,
    ) -> Vec<String> {
        let candidates = self
            .dom_host
            .html_elements_by_local_name_in_document_tree_order(document_handle, "meta")
            .into_iter();
        for handle in candidates {
            self.process_meta_content_security_policy_handle(document_handle, handle);
        }
        self.delivered_meta_content_security_policies
            .borrow()
            .get(&document_handle)
            .cloned()
            .unwrap_or_default()
    }

    pub(crate) fn process_parser_meta_content_security_policy(&self, handle: DomHandle) {
        self.process_meta_content_security_policy_handle(self.document_handle(), handle);
    }

    fn process_meta_content_security_policy_handle(
        &self,
        document_handle: DomHandle,
        handle: DomHandle,
    ) {
        if self.dom_host.owner_document_handle(handle) != Some(document_handle) {
            return;
        }
        let policy = {
            let Some(element) = self
                .dom_host
                .node(handle)
                .and_then(|node| node.as_element())
            else {
                return;
            };
            if element.namespace() != "http://www.w3.org/1999/xhtml"
                || !element.local_name().eq_ignore_ascii_case("meta")
                || !element
                    .attribute("http-equiv")
                    .is_some_and(|value| value.eq_ignore_ascii_case("content-security-policy"))
                // 只有 <head> 的直接子元素生效，写在 <body> 里的忽略。
                || !self
                    .dom_host
                    .node(handle)
                    .and_then(|node| node.parent_node())
                    .and_then(|parent| self.dom_host.node(parent))
                    .and_then(|parent| parent.as_element())
                    .is_some_and(|parent| {
                        parent.namespace() == "http://www.w3.org/1999/xhtml"
                            && parent.local_name() == "head"
                    })
            {
                return;
            }
            element
                .attribute("content")
                .map(str::trim_ascii)
                .filter(|content| !content.is_empty())
                .map(str::to_owned)
        };
        if !self
            .processed_meta_content_security_policy_handles
            .borrow_mut()
            .insert((document_handle, handle))
            || self.bypass_content_security_policy
        {
            return;
        }
        if let Some(policy) = policy {
            self.delivered_meta_content_security_policies
                .borrow_mut()
                .entry(document_handle)
                .or_default()
                .push(policy);
        }
    }
}
