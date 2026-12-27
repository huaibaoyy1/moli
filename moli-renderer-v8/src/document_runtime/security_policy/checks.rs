impl DocumentRuntime {
    #[cfg(test)]
    pub(crate) fn script_element_request_csp_violation(
        &self,
        request_url: &Url,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        self.script_element_request_csp_violation_with_nonce(request_url, None)
    }

    pub(crate) fn script_element_request_csp_violation_with_nonce(
        &self,
        request_url: &Url,
        nonce: Option<&str>,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        self.script_element_request_csp_violation_with_request(
            request_url,
            ContentSecurityPolicyScriptElementRequest::parser_inserted_with_nonce(nonce),
        )
    }

    pub(crate) fn script_element_request_csp_violation_with_request(
        &self,
        request_url: &Url,
        request: ContentSecurityPolicyScriptElementRequest<'_>,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        self.script_element_request_csp_violation_with_redirect_status(
            request_url,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
            request,
        )
    }

    pub(crate) fn script_element_request_csp_violation_with_redirect_status(
        &self,
        request_url: &Url,
        redirect_status: ContentSecurityPolicyRedirectStatus,
        request: ContentSecurityPolicyScriptElementRequest<'_>,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        let document_url = self.document_url();
        let policies = self.document_content_security_policy_strings_for_optional_document(
            Some(self.document_handle()),
            &self.policy_container.response_content_security_policies,
            &self.policy_container.content_security_reporting_endpoints,
        );
        document_script_element_url_policy_violation_from_document_policies(
            policies,
            document_url,
            request_url,
            redirect_status,
            ContentSecurityPolicyDisposition::Enforce,
            request,
        )
    }

    #[cfg(test)]
    pub(crate) fn script_element_request_csp_report_only_violation(
        &self,
        request_url: &Url,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        self.script_element_request_csp_report_only_violation_with_nonce(request_url, None)
    }

    pub(crate) fn script_element_request_csp_report_only_violation_with_nonce(
        &self,
        request_url: &Url,
        nonce: Option<&str>,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        self.script_element_request_csp_report_only_violation_with_request(
            request_url,
            ContentSecurityPolicyScriptElementRequest::parser_inserted_with_nonce(nonce),
        )
    }

    pub(crate) fn script_element_request_csp_report_only_violation_with_request(
        &self,
        request_url: &Url,
        request: ContentSecurityPolicyScriptElementRequest<'_>,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        self.script_element_request_csp_report_only_violation_with_redirect_status(
            request_url,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
            request,
        )
    }

    pub(crate) fn script_element_request_csp_report_only_violation_with_redirect_status(
        &self,
        request_url: &Url,
        redirect_status: ContentSecurityPolicyRedirectStatus,
        request: ContentSecurityPolicyScriptElementRequest<'_>,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        let document_url = self.document_url();
        document_script_element_url_policy_violation(
            &self
                .policy_container
                .response_content_security_report_only_policies,
            &self.policy_container.content_security_reporting_endpoints,
            document_url,
            request_url,
            redirect_status,
            ContentSecurityPolicyDisposition::Report,
            request,
        )
    }

    pub(crate) fn document_connect_csp_check_with_redirect_status(
        &self,
        request_url: &Url,
        redirect_status: ContentSecurityPolicyRedirectStatus,
    ) -> DocumentContentSecurityPolicyCheck {
        let document_url = self.document_url();
        let policies = self.document_content_security_policy_strings_for_optional_document(
            Some(self.document_handle()),
            &self.policy_container.response_content_security_policies,
            &self.policy_container.content_security_reporting_endpoints,
        );
        let enforced_violation = document_connect_policy_violation_from_document_policies(
            policies,
            document_url,
            request_url,
            redirect_status,
            ContentSecurityPolicyDisposition::Enforce,
        );
        let report_only_violation = document_connect_policy_violation(
            &self
                .policy_container
                .response_content_security_report_only_policies,
            &self.policy_container.content_security_reporting_endpoints,
            self.document_url(),
            request_url,
            redirect_status,
            ContentSecurityPolicyDisposition::Report,
        );
        DocumentContentSecurityPolicyCheck {
            report_only_violation,
            enforced_violation,
        }
    }

    /// 按文档策略检查专用 Worker 的脚本地址（`worker-src` 及其回退指令）；`protected_url` 用于匹配 `'self'`。
    pub(crate) fn worker_script_csp_check_for_document(
        &self,
        document_handle: Option<DomHandle>,
        protected_url: &Url,
        policy_container: &DocumentPolicyContainer,
        script_url: &Url,
    ) -> DocumentContentSecurityPolicyCheck {
        // 专用与共享 Worker 的指令和回退相同。
        let kind = ContentSecurityPolicyResourceKind::SharedWorkerScript;
        let policies = self.document_content_security_policy_strings_for_optional_document(
            document_handle,
            &policy_container.response_content_security_policies,
            &policy_container.content_security_reporting_endpoints,
        );
        let enforced_violation = document_url_policy_violation_from_document_policies(
            policies,
            protected_url,
            script_url,
            kind,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
            ContentSecurityPolicyDisposition::Enforce,
        );
        let report_only_violation = document_url_policy_violation(
            &policy_container.response_content_security_report_only_policies,
            &policy_container.content_security_reporting_endpoints,
            protected_url,
            script_url,
            kind,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
            ContentSecurityPolicyDisposition::Report,
        );
        DocumentContentSecurityPolicyCheck {
            report_only_violation,
            enforced_violation,
        }
    }

    pub(crate) fn document_subresource_csp_check(
        &self,
        request_url: &Url,
        kind: DocumentSubresourceCspKind,
    ) -> DocumentContentSecurityPolicyCheck {
        let document_url = self.document_url();
        let policies = self.document_content_security_policy_strings_for_optional_document(
            Some(self.document_handle()),
            &self.policy_container.response_content_security_policies,
            &self.policy_container.content_security_reporting_endpoints,
        );
        let enforced_violation = document_url_policy_violation_from_document_policies(
            policies,
            document_url,
            request_url,
            kind.resource_kind(),
            ContentSecurityPolicyRedirectStatus::NoRedirect,
            ContentSecurityPolicyDisposition::Enforce,
        );
        let report_only_violation = document_url_policy_violation(
            &self
                .policy_container
                .response_content_security_report_only_policies,
            &self.policy_container.content_security_reporting_endpoints,
            document_url,
            request_url,
            kind.resource_kind(),
            ContentSecurityPolicyRedirectStatus::NoRedirect,
            ContentSecurityPolicyDisposition::Report,
        );
        DocumentContentSecurityPolicyCheck {
            report_only_violation,
            enforced_violation,
        }
    }

    pub(crate) fn inline_source_csp_check(
        &self,
        kind: ContentSecurityPolicyNonUrlKind,
        source: &str,
    ) -> DocumentContentSecurityPolicyCheck {
        self.inline_source_csp_check_for_document(
            Some(self.document_handle()),
            self.document_url(),
            &self.policy_container.response_content_security_policies,
            &self
                .policy_container
                .response_content_security_report_only_policies,
            &self.policy_container.content_security_reporting_endpoints,
            kind,
            source,
        )
    }

    pub(crate) fn inline_script_element_csp_check(
        &self,
        source: &str,
        request: ContentSecurityPolicyScriptElementRequest<'_>,
    ) -> DocumentContentSecurityPolicyCheck {
        self.inline_script_element_csp_check_for_document(
            Some(self.document_handle()),
            self.document_url(),
            &self.policy_container.response_content_security_policies,
            &self
                .policy_container
                .response_content_security_report_only_policies,
            &self.policy_container.content_security_reporting_endpoints,
            source,
            request,
        )
    }

    pub(crate) fn inline_style_element_csp_check(
        &self,
        source: &str,
        request: ContentSecurityPolicyStyleElementRequest<'_>,
    ) -> DocumentContentSecurityPolicyCheck {
        let document_url = self.document_url();
        let enforced_policies = self
            .document_content_security_policy_strings_for_optional_document(
                Some(self.document_handle()),
                &self.policy_container.response_content_security_policies,
                &self.policy_container.content_security_reporting_endpoints,
            );
        let enforced_violation =
            document_inline_style_element_policy_violation_from_document_policies(
                enforced_policies,
                document_url,
                source,
                request,
                ContentSecurityPolicyDisposition::Enforce,
            );
        let report_only_policies = document_response_content_security_policy_strings(
            &self
                .policy_container
                .response_content_security_report_only_policies,
            &self.policy_container.content_security_reporting_endpoints,
        );
        let report_only_violation =
            document_inline_style_element_policy_violation_from_document_policies(
                report_only_policies,
                document_url,
                source,
                request,
                ContentSecurityPolicyDisposition::Report,
            );
        DocumentContentSecurityPolicyCheck {
            report_only_violation,
            enforced_violation,
        }
    }

    pub(crate) fn style_element_request_csp_check(
        &self,
        request_url: &Url,
        request: ContentSecurityPolicyStyleElementRequest<'_>,
    ) -> DocumentContentSecurityPolicyCheck {
        let document_url = self.document_url();
        let enforced_policies = self
            .document_content_security_policy_strings_for_optional_document(
                Some(self.document_handle()),
                &self.policy_container.response_content_security_policies,
                &self.policy_container.content_security_reporting_endpoints,
            );
        let enforced_violation = document_style_element_url_policy_violation_from_document_policies(
            enforced_policies,
            document_url,
            request_url,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
            ContentSecurityPolicyDisposition::Enforce,
            request,
        );
        let report_only_policies = document_response_content_security_policy_strings(
            &self
                .policy_container
                .response_content_security_report_only_policies,
            &self.policy_container.content_security_reporting_endpoints,
        );
        let report_only_violation =
            document_style_element_url_policy_violation_from_document_policies(
                report_only_policies,
                document_url,
                request_url,
                ContentSecurityPolicyRedirectStatus::NoRedirect,
                ContentSecurityPolicyDisposition::Report,
                request,
            );
        DocumentContentSecurityPolicyCheck {
            report_only_violation,
            enforced_violation,
        }
    }

    pub(crate) fn response_style_element_request_csp_check(
        &self,
        request_url: &Url,
        request: ContentSecurityPolicyStyleElementRequest<'_>,
    ) -> DocumentContentSecurityPolicyCheck {
        let document_url = self.document_url();
        let enforced_policies = document_response_content_security_policy_strings(
            &self.policy_container.response_content_security_policies,
            &self.policy_container.content_security_reporting_endpoints,
        );
        let enforced_violation = document_style_element_url_policy_violation_from_document_policies(
            enforced_policies,
            document_url,
            request_url,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
            ContentSecurityPolicyDisposition::Enforce,
            request,
        );
        let report_only_policies = document_response_content_security_policy_strings(
            &self
                .policy_container
                .response_content_security_report_only_policies,
            &self.policy_container.content_security_reporting_endpoints,
        );
        let report_only_violation =
            document_style_element_url_policy_violation_from_document_policies(
                report_only_policies,
                document_url,
                request_url,
                ContentSecurityPolicyRedirectStatus::NoRedirect,
                ContentSecurityPolicyDisposition::Report,
                request,
            );
        DocumentContentSecurityPolicyCheck {
            report_only_violation,
            enforced_violation,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn inline_script_element_csp_check_for_document(
        &self,
        document_handle: Option<DomHandle>,
        document_url: &Url,
        response_policies: &[String],
        response_report_only_policies: &[String],
        response_reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
        source: &str,
        request: ContentSecurityPolicyScriptElementRequest<'_>,
    ) -> DocumentContentSecurityPolicyCheck {
        let enforced_policies = self
            .document_content_security_policy_strings_for_optional_document(
                document_handle,
                response_policies,
                response_reporting_endpoints,
            );
        let enforced_violation =
            document_inline_script_element_policy_violation_from_document_policies(
                enforced_policies,
                document_url,
                source,
                request,
                ContentSecurityPolicyDisposition::Enforce,
            );
        let report_only_policies = document_response_content_security_policy_strings(
            response_report_only_policies,
            response_reporting_endpoints,
        );
        let report_only_violation =
            document_inline_script_element_policy_violation_from_document_policies(
                report_only_policies,
                document_url,
                source,
                request,
                ContentSecurityPolicyDisposition::Report,
            );
        DocumentContentSecurityPolicyCheck {
            report_only_violation,
            enforced_violation,
        }
    }

    pub(crate) fn inline_source_csp_check_for_document(
        &self,
        document_handle: Option<DomHandle>,
        document_url: &Url,
        response_policies: &[String],
        response_report_only_policies: &[String],
        response_reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
        kind: ContentSecurityPolicyNonUrlKind,
        source: &str,
    ) -> DocumentContentSecurityPolicyCheck {
        let enforced_policies = self
            .document_content_security_policy_strings_for_optional_document(
                document_handle,
                response_policies,
                response_reporting_endpoints,
            );
        let enforced_violation = document_inline_source_policy_violation_from_document_policies(
            enforced_policies,
            document_url,
            kind,
            source,
            ContentSecurityPolicyDisposition::Enforce,
        );
        let report_only_policies = document_response_content_security_policy_strings(
            response_report_only_policies,
            response_reporting_endpoints,
        );
        let report_only_violation = document_inline_source_policy_violation_from_document_policies(
            report_only_policies,
            document_url,
            kind,
            source,
            ContentSecurityPolicyDisposition::Report,
        );
        DocumentContentSecurityPolicyCheck {
            report_only_violation,
            enforced_violation,
        }
    }

    pub(crate) fn non_url_csp_check_for_document(
        &self,
        document_handle: Option<DomHandle>,
        document_url: &Url,
        response_policies: &[String],
        response_report_only_policies: &[String],
        response_reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
        kind: ContentSecurityPolicyNonUrlKind,
        source: Option<&str>,
    ) -> DocumentContentSecurityPolicyCheck {
        let enforced_policies = self
            .document_content_security_policy_strings_for_optional_document(
                document_handle,
                response_policies,
                response_reporting_endpoints,
            );
        let enforced_violation = document_non_url_policy_violation_from_document_policies(
            enforced_policies,
            document_url,
            kind,
            source,
            ContentSecurityPolicyDisposition::Enforce,
        );
        let report_only_policies = document_response_content_security_policy_strings(
            response_report_only_policies,
            response_reporting_endpoints,
        );
        let report_only_violation = document_non_url_policy_violation_from_document_policies(
            report_only_policies,
            document_url,
            kind,
            source,
            ContentSecurityPolicyDisposition::Report,
        );
        DocumentContentSecurityPolicyCheck {
            report_only_violation,
            enforced_violation,
        }
    }

    #[cfg(test)]
    pub(crate) fn document_frame_csp_violation(
        &self,
        request_url: &Url,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        let document_url = self.document_url();
        let policies = self.document_content_security_policy_strings_for_optional_document(
            Some(self.document_handle()),
            &self.policy_container.response_content_security_policies,
            &self.policy_container.content_security_reporting_endpoints,
        );
        document_frame_policy_violation_from_document_policies(
            policies,
            document_url,
            request_url,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
            ContentSecurityPolicyDisposition::Enforce,
        )
    }

    pub(crate) fn script_element_request_csp_violation_for_document(
        &self,
        document_handle: Option<DomHandle>,
        document_url: &Url,
        response_policies: &[String],
        response_reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
        request_url: &Url,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        self.script_element_request_csp_violation_for_document_with_redirect_status(
            document_handle,
            document_url,
            response_policies,
            response_reporting_endpoints,
            request_url,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
            None,
        )
    }

    pub(crate) fn script_element_request_csp_violation_for_document_with_redirect_status(
        &self,
        document_handle: Option<DomHandle>,
        document_url: &Url,
        response_policies: &[String],
        response_reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
        request_url: &Url,
        redirect_status: ContentSecurityPolicyRedirectStatus,
        nonce: Option<&str>,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        let policies = self.document_content_security_policy_strings_for_optional_document(
            document_handle,
            response_policies,
            response_reporting_endpoints,
        );
        document_script_element_url_policy_violation_from_document_policies(
            policies,
            document_url,
            request_url,
            redirect_status,
            ContentSecurityPolicyDisposition::Enforce,
            ContentSecurityPolicyScriptElementRequest::parser_inserted_with_nonce(nonce),
        )
    }

    pub(crate) fn script_element_request_csp_report_only_violation_for_document(
        &self,
        document_url: &Url,
        response_report_only_policies: &[String],
        response_reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
        request_url: &Url,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        self.script_element_request_csp_report_only_violation_for_document_with_redirect_status(
            document_url,
            response_report_only_policies,
            response_reporting_endpoints,
            request_url,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
            None,
        )
    }

    pub(crate) fn script_element_request_csp_report_only_violation_for_document_with_redirect_status(
        &self,
        document_url: &Url,
        response_report_only_policies: &[String],
        response_reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
        request_url: &Url,
        redirect_status: ContentSecurityPolicyRedirectStatus,
        nonce: Option<&str>,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        document_script_element_url_policy_violation(
            response_report_only_policies,
            response_reporting_endpoints,
            document_url,
            request_url,
            redirect_status,
            ContentSecurityPolicyDisposition::Report,
            ContentSecurityPolicyScriptElementRequest::parser_inserted_with_nonce(nonce),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn document_connect_csp_check_for_document_with_redirect_status(
        &self,
        document_handle: Option<DomHandle>,
        document_url: &Url,
        response_policies: &[String],
        response_report_only_policies: &[String],
        response_reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
        request_url: &Url,
        redirect_status: ContentSecurityPolicyRedirectStatus,
    ) -> DocumentContentSecurityPolicyCheck {
        let policies = self.document_content_security_policy_strings_for_optional_document(
            document_handle,
            response_policies,
            response_reporting_endpoints,
        );
        let enforced_violation = document_connect_policy_violation_from_document_policies(
            policies,
            document_url,
            request_url,
            redirect_status,
            ContentSecurityPolicyDisposition::Enforce,
        );
        let report_only_violation = document_connect_policy_violation(
            response_report_only_policies,
            response_reporting_endpoints,
            document_url,
            request_url,
            redirect_status,
            ContentSecurityPolicyDisposition::Report,
        );
        DocumentContentSecurityPolicyCheck {
            report_only_violation,
            enforced_violation,
        }
    }

    pub(crate) fn document_frame_csp_violation_for_document(
        &self,
        document_handle: Option<DomHandle>,
        document_url: &Url,
        response_policies: &[String],
        response_reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
        request_url: &Url,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        let policies = self.document_content_security_policy_strings_for_optional_document(
            document_handle,
            response_policies,
            response_reporting_endpoints,
        );
        document_frame_policy_violation_from_document_policies(
            policies,
            document_url,
            request_url,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
            ContentSecurityPolicyDisposition::Enforce,
        )
    }

    pub(crate) fn document_frame_csp_report_only_violation_for_document(
        &self,
        document_url: &Url,
        response_report_only_policies: &[String],
        response_reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
        request_url: &Url,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        document_frame_policy_violation(
            response_report_only_policies,
            response_reporting_endpoints,
            document_url,
            request_url,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
            ContentSecurityPolicyDisposition::Report,
        )
    }

    pub(crate) fn inline_script_csp_violation_for_document(
        &self,
        document_handle: Option<DomHandle>,
        document_url: &Url,
        response_policies: &[String],
        response_reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        let policies = self.document_content_security_policy_strings_for_optional_document(
            document_handle,
            response_policies,
            response_reporting_endpoints,
        );
        document_non_url_policy_violation_from_document_policies(
            policies,
            document_url,
            ContentSecurityPolicyNonUrlKind::DocumentInlineScript,
            None,
            ContentSecurityPolicyDisposition::Enforce,
        )
    }

    pub(crate) fn inline_script_csp_report_only_violation_for_document(
        &self,
        document_url: &Url,
        response_report_only_policies: &[String],
        response_reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        let policies = document_response_content_security_policy_strings(
            response_report_only_policies,
            response_reporting_endpoints,
        );
        document_non_url_policy_violation_from_document_policies(
            policies,
            document_url,
            ContentSecurityPolicyNonUrlKind::DocumentInlineScript,
            None,
            ContentSecurityPolicyDisposition::Report,
        )
    }

    #[cfg(test)]
    pub(crate) fn wasm_eval_csp_violation(&self) -> Option<DocumentContentSecurityPolicyViolation> {
        self.non_url_csp_violation(
            ContentSecurityPolicyNonUrlKind::WasmEval,
            None,
            ContentSecurityPolicyDisposition::Enforce,
        )
    }

    #[cfg(test)]
    fn non_url_csp_violation(
        &self,
        kind: ContentSecurityPolicyNonUrlKind,
        source: Option<&str>,
        disposition: ContentSecurityPolicyDisposition,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        let document_url = self.document_url();
        let policies = self.document_content_security_policy_strings_for_optional_document(
            Some(self.document_handle()),
            &self.policy_container.response_content_security_policies,
            &self.policy_container.content_security_reporting_endpoints,
        );
        document_non_url_policy_violation_from_document_policies(
            policies,
            document_url,
            kind,
            source,
            disposition,
        )
    }

    #[cfg(test)]
    fn non_url_csp_report_only_violation(
        &self,
        kind: ContentSecurityPolicyNonUrlKind,
        source: Option<&str>,
        disposition: ContentSecurityPolicyDisposition,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        let document_url = self.document_url();
        let policies = document_response_content_security_policy_strings(
            &self
                .policy_container
                .response_content_security_report_only_policies,
            &self.policy_container.content_security_reporting_endpoints,
        );
        document_non_url_policy_violation_from_document_policies(
            policies,
            document_url,
            kind,
            source,
            disposition,
        )
    }

    #[cfg(test)]
    pub(crate) fn wasm_eval_csp_report_only_violation(
        &self,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        self.non_url_csp_report_only_violation(
            ContentSecurityPolicyNonUrlKind::WasmEval,
            None,
            ContentSecurityPolicyDisposition::Report,
        )
    }

    #[cfg(test)]
    pub(crate) fn trusted_types_sink_csp_report_only_violation(
        &self,
        sink: &str,
        sample: &str,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        let document_url = self.document_url();
        let policies = document_response_content_security_policy_strings(
            &self
                .policy_container
                .response_content_security_report_only_policies,
            &self.policy_container.content_security_reporting_endpoints,
        );
        document_trusted_types_sink_policy_violation_from_document_policies(
            policies,
            document_url,
            sink,
            sample,
            ContentSecurityPolicyDisposition::Report,
        )
    }

    #[cfg(test)]
    pub(crate) fn trusted_types_for_script_requirements(
        &self,
    ) -> TrustedTypesForScriptRequirements {
        let enforced = self.requires_trusted_types_for_script();
        let report_only_policies = document_response_content_security_policy_strings(
            &self
                .policy_container
                .response_content_security_report_only_policies,
            &self.policy_container.content_security_reporting_endpoints,
        );
        TrustedTypesForScriptRequirements::new(
            enforced,
            document_policies_require_trusted_types_for_script(&report_only_policies),
        )
    }

    pub(crate) fn trusted_types_for_script_requirements_for_document(
        &self,
        document_handle: Option<DomHandle>,
        response_policies: &[String],
        report_only_policies: &[String],
        reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
    ) -> TrustedTypesForScriptRequirements {
        let enforced_policies = self
            .document_content_security_policy_strings_for_optional_document(
                document_handle,
                response_policies,
                reporting_endpoints,
            );
        let report_only_policies = document_response_content_security_policy_strings(
            report_only_policies,
            reporting_endpoints,
        );
        TrustedTypesForScriptRequirements::new(
            document_policies_require_trusted_types_for_script(&enforced_policies),
            document_policies_require_trusted_types_for_script(&report_only_policies),
        )
    }

    pub(crate) fn trusted_types_sink_csp_violations_for_document(
        &self,
        document_handle: Option<DomHandle>,
        document_url: &Url,
        response_policies: &[String],
        report_only_policies: &[String],
        reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
        sink: &str,
        sample: &str,
    ) -> Vec<DocumentContentSecurityPolicyViolation> {
        let report_only_policies = document_response_content_security_policy_strings(
            report_only_policies,
            reporting_endpoints,
        );
        let enforced_policies = self
            .document_content_security_policy_strings_for_optional_document(
                document_handle,
                response_policies,
                reporting_endpoints,
            );
        let mut violations = iter_document_trusted_types_sink_policy_violations(
            enforced_policies,
            document_url,
            sink,
            sample,
            ContentSecurityPolicyDisposition::Enforce,
        )
        .collect::<Vec<_>>();
        violations.extend(iter_document_trusted_types_sink_policy_violations(
            report_only_policies,
            document_url,
            sink,
            sample,
            ContentSecurityPolicyDisposition::Report,
        ));
        violations
    }

    pub(crate) fn requires_trusted_types_for_script(&self) -> bool {
        let policies = self.document_content_security_policy_strings_for_optional_document(
            Some(self.document_handle()),
            &self.policy_container.response_content_security_policies,
            &self.policy_container.content_security_reporting_endpoints,
        );
        document_policies_require_trusted_types_for_script(&policies)
    }

    pub(crate) fn allows_trusted_types_eval_for_document(
        &self,
        document_handle: Option<DomHandle>,
        response_policies: &[String],
        response_reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
    ) -> bool {
        let policies = self.document_content_security_policy_strings_for_optional_document(
            document_handle,
            response_policies,
            response_reporting_endpoints,
        );
        document_policies_allow_trusted_types_eval(&policies)
    }

    pub(crate) fn allows_trusted_type_policy_name_for_document(
        &self,
        document_handle: Option<DomHandle>,
        response_policies: &[String],
        response_reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
        policy_name: &str,
    ) -> bool {
        let policies = self.document_content_security_policy_strings_for_optional_document(
            document_handle,
            response_policies,
            response_reporting_endpoints,
        );
        document_policies_allow_trusted_type_policy_name(policies, policy_name)
    }
}
