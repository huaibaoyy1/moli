/// 元素所属的文档；没有窗口的文档（如 `DOMParser` 结果）沿用主文档。
fn element_csp_owner(
    host_ptr: *mut JsContextHost,
    element: DomHandle,
) -> crate::native_bridge::OwnerDispatchScope {
    unsafe { &*host_ptr }
        .owner_dispatch_scope_for_node(element)
        .unwrap_or(crate::native_bridge::OwnerDispatchScope::Top)
}

/// 用元素所属文档的策略执行一次检查，返回（仅报告，强制）两种违规。
fn element_csp_check(
    host_ptr: *mut JsContextHost,
    element: DomHandle,
    check: impl FnOnce(&DocumentRuntime, DocumentCspContext<'_>) -> DocumentContentSecurityPolicyCheck,
) -> (
    Option<DocumentContentSecurityPolicyViolation>,
    Option<DocumentContentSecurityPolicyViolation>,
) {
    unsafe { &*host_ptr }
        .with_document_csp_context(element_csp_owner(host_ptr, element), check)
        .unwrap_or_default()
        .into_violations()
}

fn queue_element_csp_violation(
    scope: &mut v8::PinScope<'_, '_>,
    host_ptr: *mut JsContextHost,
    element: DomHandle,
    violation: &DocumentContentSecurityPolicyViolation,
) {
    unsafe { &mut *host_ptr }
        .dispatch_content_security_policy_violation_event_for_element_owner_best_effort(
            scope,
            host_ptr,
            element_csp_owner(host_ptr, element),
            element,
            violation,
        );
}

impl DocumentRuntime {
    /// 子文档解析器插入节点后的样式检查，规则与主文档解析器相同。
    pub(crate) fn apply_child_parser_style_csp(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        mutations: &super::mutation_commands::StyleCspMutations,
        stylesheet_owner_changes: &[crate::dom::native::DomStylesheetOwnerChange],
    ) {
        self.apply_style_csp_mutation_followups(
            scope,
            host_ptr,
            &mutations.attributes,
            &mutations.connected_roots,
            stylesheet_owner_changes,
        );
    }

    #[inline]
    pub(super) fn apply_style_csp_mutation_followups<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        attribute_mutations: &[super::mutation_commands::InlineStyleAttributeCspMutation],
        connected_roots: &[DomHandle],
        stylesheet_owner_changes: &[crate::dom::native::DomStylesheetOwnerChange],
    ) {
        if attribute_mutations.is_empty()
            && connected_roots.is_empty()
            && stylesheet_owner_changes.is_empty()
        {
            return;
        }
        self.apply_nonempty_style_csp_mutation_followups(
            scope,
            host_ptr,
            attribute_mutations,
            connected_roots,
            stylesheet_owner_changes,
        );
    }

    fn apply_nonempty_style_csp_mutation_followups<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        attribute_mutations: &[super::mutation_commands::InlineStyleAttributeCspMutation],
        connected_roots: &[DomHandle],
        stylesheet_owner_changes: &[crate::dom::native::DomStylesheetOwnerChange],
    ) {
        let mut checked_attributes = HashSet::new();
        for mutation in attribute_mutations {
            let target = mutation.target();
            checked_attributes.insert(target);
            self.apply_inline_style_attribute_csp_check(
                scope,
                host_ptr,
                target,
                mutation.new_value(),
            );
        }

        let mut stylesheet_owners = Vec::new();
        for change in stylesheet_owner_changes {
            let owner = change.owner();
            let is_inline_style = self.dom_host.is_inline_style_sheet_owner(owner);
            let is_link = self.dom_host.is_html_element_named(owner, "link");
            let reprocesses_owner = match change.kind() {
                DomStylesheetOwnerChangeKind::Registered
                | DomStylesheetOwnerChangeKind::OwnerDocumentChanged
                | DomStylesheetOwnerChangeKind::TreeConnectionChanged { connected: true } => true,
                DomStylesheetOwnerChangeKind::Contents
                | DomStylesheetOwnerChangeKind::ParsingFinished => is_inline_style,
                DomStylesheetOwnerChangeKind::Attribute {
                    namespace,
                    local_name,
                } => {
                    namespace.is_none()
                        && ((is_inline_style && local_name == "type")
                            || (is_link && attribute_reprocesses_connected_stylesheet(local_name)))
                }
                DomStylesheetOwnerChangeKind::Unregistered
                | DomStylesheetOwnerChangeKind::TreeConnectionChanged { connected: false } => {
                    self.set_stylesheet_owner_csp_disposition(
                        host_ptr,
                        owner,
                        super::StylesheetOwnerCspDisposition::Allowed,
                    );
                    false
                }
            };
            if reprocesses_owner
                && (is_inline_style || is_link)
                && !stylesheet_owners.contains(&owner)
            {
                stylesheet_owners.push(owner);
            }
        }
        for &root in connected_roots {
            let mut stack = vec![root];
            while let Some(handle) = stack.pop() {
                if self.dom_host.node(handle).is_some_and(Node::is_element) {
                    if !checked_attributes.contains(&handle)
                        && unsafe { &*host_ptr }.element_inline_style_csp_state(handle)
                            == crate::style_engine::InlineStyleCspState::Unchecked
                        && let Some(source) = self.dom_host.get_attribute_ns(handle, None, "style")
                    {
                        checked_attributes.insert(handle);
                        self.apply_inline_style_attribute_csp_check(
                            scope,
                            host_ptr,
                            handle,
                            Some(&source),
                        );
                    }
                    if (self.dom_host.is_inline_style_sheet_owner(handle)
                        || self.dom_host.is_html_element_named(handle, "link"))
                        && !stylesheet_owners.contains(&handle)
                    {
                        stylesheet_owners.push(handle);
                    }
                }
                if let Some(shadow_root) = self.dom_host.shadow_root_handle(handle) {
                    stack.push(shadow_root);
                }
                let mut child = self.dom_host.first_child(handle);
                while let Some(current) = child {
                    stack.push(current);
                    child = self.dom_host.next_sibling(current);
                }
            }
        }

        for owner in stylesheet_owners {
            if self.dom_host.is_inline_style_sheet_owner(owner) {
                if self.dom_host.is_style_element_parsing_children(owner) {
                    continue;
                }
                self.apply_inline_style_element_csp_check(scope, host_ptr, owner);
            } else {
                self.apply_link_style_element_csp_check(scope, host_ptr, owner);
            }
        }
    }

    fn set_stylesheet_owner_csp_disposition(
        &mut self,
        host_ptr: *mut JsContextHost,
        owner: DomHandle,
        disposition: super::StylesheetOwnerCspDisposition,
    ) {
        self.stylesheet_lifecycle
            .owner_states
            .set_csp_disposition(owner, disposition);
        unsafe { &mut *host_ptr }
            .set_owner_style_sheet_csp_suppressed(owner, disposition.is_blocked());
    }

    pub(crate) fn stylesheet_owner_is_csp_blocked(&self, owner: DomHandle) -> bool {
        self.stylesheet_lifecycle
            .owner_states
            .csp_disposition(owner)
            .is_blocked()
    }

    fn apply_inline_style_attribute_csp_check<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        target: DomHandle,
        source: Option<&str>,
    ) {
        let Some(source) = source else {
            unsafe { &mut *host_ptr }.set_element_inline_style_csp_state(
                target,
                crate::style_engine::InlineStyleCspState::Unchecked,
            );
            return;
        };
        let (report_only_violation, enforced_violation) =
            element_csp_check(host_ptr, target, |runtime, context| {
                runtime.inline_source_csp_check_in(
                    context,
                    ContentSecurityPolicyNonUrlKind::DocumentInlineStyleAttribute,
                    source,
                )
            });
        unsafe { &mut *host_ptr }.set_element_inline_style_csp_state(
            target,
            if enforced_violation.is_some() {
                crate::style_engine::InlineStyleCspState::BlockedAttribute
            } else {
                crate::style_engine::InlineStyleCspState::AllowedAttribute
            },
        );
        for violation in [report_only_violation, enforced_violation]
            .into_iter()
            .flatten()
        {
            queue_element_csp_violation(scope, host_ptr, target, &violation);
        }
    }

    fn apply_inline_style_element_csp_check<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        owner: DomHandle,
    ) {
        if !self.dom_host.is_connected(owner) {
            return;
        }
        let Some(element) = self.dom_host.node(owner).and_then(Node::as_element) else {
            return;
        };
        let source = self.dom_host.text_content(owner).unwrap_or_default();
        let nonce = element.cryptographic_nonce().map(str::to_owned);
        let is_declarative_css_module =
            super::stylesheet_runtime::is_declarative_css_module_style_element(element);
        let (style_report_only_violation, style_enforced_violation) =
            element_csp_check(host_ptr, owner, |runtime, context| {
                runtime.inline_style_element_csp_check_in(
                    context,
                    &source,
                    ContentSecurityPolicyStyleElementRequest {
                        nonce: nonce.as_deref(),
                    },
                )
            });
        let (script_report_only_violation, script_enforced_violation) = if is_declarative_css_module
        {
            // A declarative CSS module is not a script element and carries no
            // creator-script trust to propagate through `strict-dynamic`.
            // Use the parser-inserted request shape even when script created.
            element_csp_check(host_ptr, owner, |runtime, context| {
                runtime.inline_script_element_csp_check_in(
                    context,
                    &source,
                    ContentSecurityPolicyScriptElementRequest::parser_inserted_with_nonce(
                        nonce.as_deref(),
                    ),
                )
            })
        } else {
            (None, None)
        };
        self.set_stylesheet_owner_csp_disposition(
            host_ptr,
            owner,
            super::StylesheetOwnerCspDisposition::from_blocked(
                style_enforced_violation.is_some() || script_enforced_violation.is_some(),
            ),
        );
        for violation in [
            style_report_only_violation,
            style_enforced_violation,
            script_report_only_violation,
            script_enforced_violation,
        ]
        .into_iter()
        .flatten()
        {
            queue_element_csp_violation(scope, host_ptr, owner, &violation);
        }
    }

    fn apply_link_style_element_csp_check<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        owner: DomHandle,
    ) {
        if !self.dom_host.is_connected(owner) {
            return;
        }
        let nonce = self
            .dom_host
            .node(owner)
            .and_then(Node::as_element)
            .and_then(|element| element.cryptographic_nonce())
            .map(str::to_owned);
        let node_id = NodeId::new(owner.index());
        let request_url =
            crate::stylesheet_blocking::stylesheet_link_disposition(&self.dom_host, node_id)
                .map(|disposition| disposition.url().clone())
                .or_else(|| {
                    crate::stylesheet_blocking::stylesheet_preload_link_request(
                        &self.dom_host,
                        node_id,
                    )
                    .map(|request| request.url().clone())
                });
        let Some(request_url) = request_url else {
            self.set_stylesheet_owner_csp_disposition(
                host_ptr,
                owner,
                super::StylesheetOwnerCspDisposition::Allowed,
            );
            return;
        };
        let (report_only_violation, enforced_violation) =
            element_csp_check(host_ptr, owner, |runtime, context| {
                runtime.style_element_request_csp_check_in(
                    context,
                    &request_url,
                    ContentSecurityPolicyStyleElementRequest {
                        nonce: nonce.as_deref(),
                    },
                )
            });
        self.set_stylesheet_owner_csp_disposition(
            host_ptr,
            owner,
            super::StylesheetOwnerCspDisposition::from_blocked(enforced_violation.is_some()),
        );
        for violation in [report_only_violation, enforced_violation]
            .into_iter()
            .flatten()
        {
            queue_element_csp_violation(scope, host_ptr, owner, &violation);
        }
    }

    pub(crate) fn document_policy_container(&self) -> &DocumentPolicyContainer {
        &self.policy_container
    }

    /// An initial empty Document inherits the complete creator policy,
    /// including sandbox flags supplied by an embedding iframe.
    pub(crate) fn set_initial_document_policy_container(
        &mut self,
        policy: DocumentPolicyContainer,
    ) {
        self.policy_container = policy;
    }

    pub(crate) fn set_main_navigation_policy_container(
        &mut self,
        mut policy: DocumentPolicyContainer,
    ) {
        policy.sandbox = DocumentSandboxPolicy::from_response_content_security_policies(
            &policy.response_content_security_policies,
        );
        self.policy_container = policy;
    }

    pub(crate) fn set_bypass_content_security_policy(&mut self, bypass: bool) {
        self.bypass_content_security_policy = bypass;
    }

    pub(crate) fn bypass_content_security_policy(&self) -> bool {
        self.bypass_content_security_policy
    }

    pub(crate) fn document_content_security_policies(&self) -> &[String] {
        self.policy_container
            .document_content_security_policies
            .as_slice()
    }

    #[cfg(test)]
    pub(crate) fn set_response_content_security_policies(&mut self, policies: &[String]) {
        self.policy_container.response_content_security_policies = policies.to_vec();
        self.policy_container.sandbox =
            DocumentSandboxPolicy::from_response_content_security_policies(policies);
    }

    #[cfg(test)]
    pub(crate) fn set_response_content_security_report_only_policies(
        &mut self,
        policies: &[String],
    ) {
        self.policy_container
            .response_content_security_report_only_policies = policies.to_vec();
    }

    pub(crate) fn set_response_referrer_policy(&mut self, policy: Option<String>) {
        self.policy_container.referrer_policy = policy;
    }

    #[cfg(test)]
    pub(crate) fn opt_out_of_origin_agent_cluster_for_test(&mut self) {
        self.policy_container.origin_agent_cluster_opt_out = true;
    }

    pub(crate) fn response_referrer_policy(&self) -> Option<&str> {
        self.policy_container.referrer_policy.as_deref()
    }

    pub(crate) fn cross_origin_embedder_policy(
        &self,
    ) -> crate::cross_origin_isolation::CrossOriginEmbedderPolicy {
        self.policy_container.cross_origin_embedder_policy
    }

    pub(crate) fn document_isolation_policy(
        &self,
    ) -> crate::cross_origin_isolation::DocumentIsolationPolicy {
        self.policy_container.document_isolation_policy
    }

    pub(crate) fn cross_origin_isolated(&self) -> bool {
        self.policy_container.cross_origin_isolated
    }

    pub(crate) fn ensure_credentialless_storage_nonce(
        &mut self,
        browser_context_runtime: &crate::runtime::RendererBrowserContextRuntime,
    ) -> moli_storage_key::OpaqueOriginNonce {
        if let Some(nonce) = self.policy_container.credentialless_storage_nonce {
            return nonce;
        }
        let nonce = browser_context_runtime.next_web_storage_opaque_context_nonce();
        self.policy_container.credentialless_storage_nonce = Some(nonce);
        nonce
    }

    pub(crate) fn document_sandbox_policy(&self) -> DocumentSandboxPolicy {
        self.policy_container.sandbox
    }

    #[cfg(test)]
    pub(crate) fn set_content_security_reporting_endpoints(
        &mut self,
        endpoints: ContentSecurityPolicyReportingEndpoints,
    ) {
        self.policy_container.content_security_reporting_endpoints = endpoints;
    }
}
