pub(crate) type DocumentContentSecurityPolicyViolation = ContentSecurityPolicyUrlViolation;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DocumentSubresourceCspKind {
    /// 表单提交地址（`form-action`）。
    FormAction,
    Frame,
    Image,
    Manifest,
    Media,
    Object,
}

impl DocumentSubresourceCspKind {
    fn resource_kind(self) -> ContentSecurityPolicyResourceKind {
        match self {
            Self::FormAction => ContentSecurityPolicyResourceKind::DocumentFormAction,
            Self::Frame => ContentSecurityPolicyResourceKind::DocumentFrame,
            Self::Image => ContentSecurityPolicyResourceKind::DocumentImage,
            Self::Manifest => ContentSecurityPolicyResourceKind::DocumentManifest,
            Self::Media => ContentSecurityPolicyResourceKind::DocumentMedia,
            Self::Object => ContentSecurityPolicyResourceKind::DocumentObject,
        }
    }
}

/// 一份文档的内容安全策略：文档节点（用来取 `<meta>` 策略）、匹配 `'self'` 的地址与响应头策略。
#[derive(Clone, Copy)]
pub(crate) struct DocumentCspContext<'a> {
    document_handle: Option<DomHandle>,
    self_url: &'a Url,
    policy_container: &'a DocumentPolicyContainer,
}

impl<'a> DocumentCspContext<'a> {
    pub(crate) fn new(
        document_handle: Option<DomHandle>,
        self_url: &'a Url,
        policy_container: &'a DocumentPolicyContainer,
    ) -> Self {
        Self {
            document_handle,
            self_url,
            policy_container,
        }
    }
}

#[derive(Default)]
#[must_use = "report-only and enforced CSP results must be handled together"]
pub(crate) struct DocumentContentSecurityPolicyCheck {
    report_only_violation: Option<DocumentContentSecurityPolicyViolation>,
    enforced_violation: Option<DocumentContentSecurityPolicyViolation>,
}

impl DocumentContentSecurityPolicyCheck {
    pub(crate) fn has_no_violations(&self) -> bool {
        self.report_only_violation.is_none() && self.enforced_violation.is_none()
    }

    pub(crate) fn into_violations(
        self,
    ) -> (
        Option<DocumentContentSecurityPolicyViolation>,
        Option<DocumentContentSecurityPolicyViolation>,
    ) {
        (self.report_only_violation, self.enforced_violation)
    }

    #[cfg(test)]
    fn report_only_violation(&self) -> Option<&DocumentContentSecurityPolicyViolation> {
        self.report_only_violation.as_ref()
    }

    #[cfg(test)]
    fn enforced_violation(&self) -> Option<&DocumentContentSecurityPolicyViolation> {
        self.enforced_violation.as_ref()
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum DocumentNavigationEmbeddingContext<'a> {
    TopLevel,
    Nested(&'a [Option<Url>]),
}

#[derive(Debug, Clone)]
pub(crate) struct DocumentConnectPolicySnapshot {
    enforce_policies: Vec<String>,
    report_only_policies: Vec<String>,
    reporting_endpoints: ContentSecurityPolicyReportingEndpoints,
}

impl DocumentConnectPolicySnapshot {
    pub(crate) fn from_policy_container(policy: &DocumentPolicyContainer) -> Self {
        let mut enforce_policies = policy.response_content_security_policies.clone();
        enforce_policies.extend(policy.document_content_security_policies.iter().cloned());
        Self {
            enforce_policies,
            report_only_policies: policy
                .response_content_security_report_only_policies
                .clone(),
            reporting_endpoints: policy.content_security_reporting_endpoints.clone(),
        }
    }

    pub(crate) fn enforce_violation(
        &self,
        document_url: &Url,
        request_url: &Url,
        redirect_status: ContentSecurityPolicyRedirectStatus,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        document_connect_policy_violation(
            &self.enforce_policies,
            &self.reporting_endpoints,
            document_url,
            request_url,
            redirect_status,
            ContentSecurityPolicyDisposition::Enforce,
        )
    }

    pub(crate) fn report_only_violation(
        &self,
        document_url: &Url,
        request_url: &Url,
        redirect_status: ContentSecurityPolicyRedirectStatus,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        document_connect_policy_violation(
            &self.report_only_policies,
            &self.reporting_endpoints,
            document_url,
            request_url,
            redirect_status,
            ContentSecurityPolicyDisposition::Report,
        )
    }
}

impl DocumentPolicyContainer {
    pub(crate) fn from_navigation_response_headers(
        headers: &[(String, Vec<u8>)],
        final_url: &Url,
    ) -> Self {
        let response_content_security_policies =
            response_content_security_policies_from_headers(headers);
        let sandbox = DocumentSandboxPolicy::from_response_content_security_policies(
            &response_content_security_policies,
        );
        let origin = if sandbox.forces_opaque_origin {
            url::Origin::new_opaque()
        } else {
            final_url.origin()
        };
        Self {
            referrer_policy: crate::referrer_policy::response_referrer_policy_from_headers(headers),
            cross_origin_embedder_policy:
                crate::cross_origin_isolation::cross_origin_embedder_policy_from_headers(headers),
            document_isolation_policy:
                crate::cross_origin_isolation::document_isolation_policy_from_headers(headers),
            cross_origin_isolated:
                crate::cross_origin_isolation::response_headers_enable_cross_origin_isolation(
                    final_url, headers,
                ),
            origin_agent_cluster_opt_out:
                crate::cross_origin_isolation::origin_agent_cluster_opt_out_from_headers(headers),
            document_content_security_policies: response_content_security_policies.clone(),
            sandbox,
            response_content_security_policies,
            response_content_security_report_only_policies:
                response_content_security_report_only_policies_from_headers(headers),
            content_security_reporting_endpoints:
                crate::content_security_policy::content_security_policy_reporting_endpoints_from_headers(
                    headers,
                    final_url,
                ),
            permissions_policy:
                crate::permissions_policy::DocumentPermissionsPolicy::from_navigation_response_headers(
                    headers,
                    final_url,
                ).for_document_origin(&origin),
            ..Self::default()
        }
    }

    pub(crate) fn navigation_response_frame_ancestors_check(
        &self,
        protected_url: &Url,
        embedding_context: DocumentNavigationEmbeddingContext<'_>,
    ) -> DocumentContentSecurityPolicyCheck {
        let DocumentNavigationEmbeddingContext::Nested(ancestor_origins) = embedding_context else {
            return DocumentContentSecurityPolicyCheck {
                report_only_violation: None,
                enforced_violation: None,
            };
        };
        DocumentContentSecurityPolicyCheck {
            report_only_violation:
                content_security_policy_frame_ancestors_violation_with_disposition_and_reporting_endpoints(
                    &self.response_content_security_report_only_policies,
                    protected_url,
                    ancestor_origins,
                    ContentSecurityPolicyDisposition::Report,
                    &self.content_security_reporting_endpoints,
                ),
            enforced_violation:
                content_security_policy_frame_ancestors_violation_with_disposition_and_reporting_endpoints(
                    &self.response_content_security_policies,
                    protected_url,
                    ancestor_origins,
                    ContentSecurityPolicyDisposition::Enforce,
                    &self.content_security_reporting_endpoints,
                ),
        }
    }

    pub(crate) fn clear_content_security_policy_for_bypass(&mut self) {
        self.clear_content_security_policies();
        self.sandbox = DocumentSandboxPolicy::default();
    }

    /// 只清空内容安全策略本身，不动沙箱标志。
    pub(crate) fn clear_content_security_policies(&mut self) {
        self.document_content_security_policies.clear();
        self.response_content_security_policies.clear();
        self.response_content_security_report_only_policies.clear();
        self.content_security_reporting_endpoints = Default::default();
        self.csp_self_url = None;
        self.required_csp = None;
    }

    /// 在已有策略之外再强制执行一条嵌入方要求的策略，含它的 `sandbox` 指令。
    pub(crate) fn enforce_required_csp(&mut self, required: &str) {
        self.sandbox = self.sandbox.with_response_content_security_policy(
            DocumentSandboxPolicy::from_response_content_security_policies(&[required.to_owned()]),
        );
        self.response_content_security_policies
            .push(required.to_owned());
        self.document_content_security_policies
            .push(required.to_owned());
    }

    pub(crate) fn with_content_security_policy_bypass(mut self, bypass: bool) -> Self {
        if bypass {
            self.clear_content_security_policy_for_bypass();
        }
        self
    }
}
