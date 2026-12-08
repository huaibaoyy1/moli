fn document_connect_policy_violation(
    policies: &[String],
    reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
    document_url: &Url,
    request_url: &Url,
    redirect_status: ContentSecurityPolicyRedirectStatus,
    disposition: ContentSecurityPolicyDisposition,
) -> Option<DocumentContentSecurityPolicyViolation> {
    document_url_policy_violation(
        policies,
        reporting_endpoints,
        document_url,
        request_url,
        ContentSecurityPolicyResourceKind::DocumentConnect,
        redirect_status,
        disposition,
    )
}

fn document_frame_policy_violation(
    policies: &[String],
    reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
    document_url: &Url,
    request_url: &Url,
    redirect_status: ContentSecurityPolicyRedirectStatus,
    disposition: ContentSecurityPolicyDisposition,
) -> Option<DocumentContentSecurityPolicyViolation> {
    document_url_policy_violation(
        policies,
        reporting_endpoints,
        document_url,
        request_url,
        ContentSecurityPolicyResourceKind::DocumentFrame,
        redirect_status,
        disposition,
    )
}

fn document_url_policy_violation(
    policies: &[String],
    reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
    document_url: &Url,
    request_url: &Url,
    kind: ContentSecurityPolicyResourceKind,
    redirect_status: ContentSecurityPolicyRedirectStatus,
    disposition: ContentSecurityPolicyDisposition,
) -> Option<DocumentContentSecurityPolicyViolation> {
    content_security_policy_url_violation_with_redirect_status_disposition_and_reporting_endpoints(
        policies,
        document_url,
        request_url,
        kind,
        redirect_status,
        disposition,
        reporting_endpoints,
    )
}

fn document_script_element_url_policy_violation(
    policies: &[String],
    reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
    document_url: &Url,
    request_url: &Url,
    redirect_status: ContentSecurityPolicyRedirectStatus,
    disposition: ContentSecurityPolicyDisposition,
    request: ContentSecurityPolicyScriptElementRequest<'_>,
) -> Option<DocumentContentSecurityPolicyViolation> {
    content_security_policy_script_element_url_violation_with_redirect_status_disposition_reporting_endpoints_and_request(
        policies,
        document_url,
        request_url,
        redirect_status,
        disposition,
        reporting_endpoints,
        request,
    )
}

fn document_style_element_url_policy_violation(
    policies: &[String],
    reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
    document_url: &Url,
    request_url: &Url,
    redirect_status: ContentSecurityPolicyRedirectStatus,
    disposition: ContentSecurityPolicyDisposition,
    request: ContentSecurityPolicyStyleElementRequest<'_>,
) -> Option<DocumentContentSecurityPolicyViolation> {
    content_security_policy_style_element_url_violation_with_redirect_status_disposition_reporting_endpoints_and_request(
        policies,
        document_url,
        request_url,
        redirect_status,
        disposition,
        reporting_endpoints,
        request,
    )
}

#[derive(Debug, Clone)]
struct DocumentContentSecurityPolicyString {
    policy: String,
    report_uri_enabled: bool,
    reporting_endpoints: ContentSecurityPolicyReportingEndpoints,
}

fn document_response_content_security_policy_strings(
    response_policies: &[String],
    response_reporting_endpoints: &ContentSecurityPolicyReportingEndpoints,
) -> Vec<DocumentContentSecurityPolicyString> {
    response_policies
        .iter()
        .map(|policy| DocumentContentSecurityPolicyString {
            policy: policy.to_owned(),
            report_uri_enabled: true,
            reporting_endpoints: response_reporting_endpoints.clone(),
        })
        .collect()
}

fn document_connect_policy_violation_from_document_policies(
    policies: Vec<DocumentContentSecurityPolicyString>,
    document_url: &Url,
    request_url: &Url,
    redirect_status: ContentSecurityPolicyRedirectStatus,
    disposition: ContentSecurityPolicyDisposition,
) -> Option<DocumentContentSecurityPolicyViolation> {
    document_url_policy_violation_from_document_policies(
        policies,
        document_url,
        request_url,
        ContentSecurityPolicyResourceKind::DocumentConnect,
        redirect_status,
        disposition,
    )
}

fn document_frame_policy_violation_from_document_policies(
    policies: Vec<DocumentContentSecurityPolicyString>,
    document_url: &Url,
    request_url: &Url,
    redirect_status: ContentSecurityPolicyRedirectStatus,
    disposition: ContentSecurityPolicyDisposition,
) -> Option<DocumentContentSecurityPolicyViolation> {
    document_url_policy_violation_from_document_policies(
        policies,
        document_url,
        request_url,
        ContentSecurityPolicyResourceKind::DocumentFrame,
        redirect_status,
        disposition,
    )
}

fn document_url_policy_violation_from_document_policies(
    policies: Vec<DocumentContentSecurityPolicyString>,
    document_url: &Url,
    request_url: &Url,
    kind: ContentSecurityPolicyResourceKind,
    redirect_status: ContentSecurityPolicyRedirectStatus,
    disposition: ContentSecurityPolicyDisposition,
) -> Option<DocumentContentSecurityPolicyViolation> {
    policies.into_iter().find_map(|policy| {
        let single_policy = [policy.policy.clone()];
        let mut violation = document_url_policy_violation(
            &single_policy,
            &policy.reporting_endpoints,
            document_url,
            request_url,
            kind,
            redirect_status,
            disposition,
        )?;
        apply_document_policy_reporting_flags(&mut violation, &policy);
        Some(violation)
    })
}

fn document_script_element_url_policy_violation_from_document_policies(
    policies: Vec<DocumentContentSecurityPolicyString>,
    document_url: &Url,
    request_url: &Url,
    redirect_status: ContentSecurityPolicyRedirectStatus,
    disposition: ContentSecurityPolicyDisposition,
    request: ContentSecurityPolicyScriptElementRequest<'_>,
) -> Option<DocumentContentSecurityPolicyViolation> {
    policies.into_iter().find_map(|policy| {
        let single_policy = [policy.policy.clone()];
        let mut violation = document_script_element_url_policy_violation(
            &single_policy,
            &policy.reporting_endpoints,
            document_url,
            request_url,
            redirect_status,
            disposition,
            request,
        )?;
        apply_document_policy_reporting_flags(&mut violation, &policy);
        Some(violation)
    })
}

fn document_style_element_url_policy_violation_from_document_policies(
    policies: Vec<DocumentContentSecurityPolicyString>,
    document_url: &Url,
    request_url: &Url,
    redirect_status: ContentSecurityPolicyRedirectStatus,
    disposition: ContentSecurityPolicyDisposition,
    request: ContentSecurityPolicyStyleElementRequest<'_>,
) -> Option<DocumentContentSecurityPolicyViolation> {
    policies.into_iter().find_map(|policy| {
        let single_policy = [policy.policy.clone()];
        let mut violation = document_style_element_url_policy_violation(
            &single_policy,
            &policy.reporting_endpoints,
            document_url,
            request_url,
            redirect_status,
            disposition,
            request,
        )?;
        apply_document_policy_reporting_flags(&mut violation, &policy);
        Some(violation)
    })
}

fn document_non_url_policy_violation_from_document_policies(
    policies: Vec<DocumentContentSecurityPolicyString>,
    document_url: &Url,
    kind: ContentSecurityPolicyNonUrlKind,
    source: Option<&str>,
    disposition: ContentSecurityPolicyDisposition,
) -> Option<DocumentContentSecurityPolicyViolation> {
    policies.into_iter().find_map(|policy| {
        let mut violation = content_security_policy_non_url_violation_with_source(
            &policy.policy,
            document_url,
            kind,
            source,
            disposition,
            &policy.reporting_endpoints,
        )?;
        apply_document_policy_reporting_flags(&mut violation, &policy);
        Some(violation)
    })
}

fn document_inline_source_policy_violation_from_document_policies(
    policies: Vec<DocumentContentSecurityPolicyString>,
    document_url: &Url,
    kind: ContentSecurityPolicyNonUrlKind,
    source: &str,
    disposition: ContentSecurityPolicyDisposition,
) -> Option<DocumentContentSecurityPolicyViolation> {
    policies.into_iter().find_map(|policy| {
        let mut violation = content_security_policy_inline_source_violation_with_disposition_and_reporting_endpoints(
            &policy.policy,
            document_url,
            kind,
            source,
            disposition,
            &policy.reporting_endpoints,
        )?;
        apply_document_policy_reporting_flags(&mut violation, &policy);
        Some(violation)
    })
}

fn document_inline_script_element_policy_violation_from_document_policies(
    policies: Vec<DocumentContentSecurityPolicyString>,
    document_url: &Url,
    source: &str,
    request: ContentSecurityPolicyScriptElementRequest<'_>,
    disposition: ContentSecurityPolicyDisposition,
) -> Option<DocumentContentSecurityPolicyViolation> {
    policies.into_iter().find_map(|policy| {
        let mut violation = content_security_policy_inline_script_element_violation_with_disposition_and_reporting_endpoints(
            &policy.policy,
            document_url,
            source,
            request,
            disposition,
            &policy.reporting_endpoints,
        )?;
        apply_document_policy_reporting_flags(&mut violation, &policy);
        Some(violation)
    })
}

fn document_inline_style_element_policy_violation_from_document_policies(
    policies: Vec<DocumentContentSecurityPolicyString>,
    document_url: &Url,
    source: &str,
    request: ContentSecurityPolicyStyleElementRequest<'_>,
    disposition: ContentSecurityPolicyDisposition,
) -> Option<DocumentContentSecurityPolicyViolation> {
    policies.into_iter().find_map(|policy| {
        let mut violation = content_security_policy_inline_style_element_violation_with_disposition_and_reporting_endpoints(
            &policy.policy,
            document_url,
            source,
            request,
            disposition,
            &policy.reporting_endpoints,
        )?;
        apply_document_policy_reporting_flags(&mut violation, &policy);
        Some(violation)
    })
}

#[cfg(test)]
fn document_trusted_types_sink_policy_violation_from_document_policies(
    policies: Vec<DocumentContentSecurityPolicyString>,
    document_url: &Url,
    sink: &str,
    sample: &str,
    disposition: ContentSecurityPolicyDisposition,
) -> Option<DocumentContentSecurityPolicyViolation> {
    iter_document_trusted_types_sink_policy_violations(
        policies,
        document_url,
        sink,
        sample,
        disposition,
    )
    .next()
}

fn iter_document_trusted_types_sink_policy_violations<'a>(
    policies: Vec<DocumentContentSecurityPolicyString>,
    document_url: &'a Url,
    sink: &'a str,
    sample: &'a str,
    disposition: ContentSecurityPolicyDisposition,
) -> impl Iterator<Item = DocumentContentSecurityPolicyViolation> + 'a {
    policies.into_iter().filter_map(move |policy| {
        let single_policy = [policy.policy.clone()];
        let mut violation =
            content_security_policy_trusted_types_sink_violation_with_disposition_and_reporting_endpoints(
                &single_policy,
                document_url,
                sink,
                sample,
                disposition,
                &policy.reporting_endpoints,
            )?;
        apply_document_policy_reporting_flags(&mut violation, &policy);
        Some(violation)
    })
}

fn document_policies_allow_trusted_type_policy_name(
    policies: Vec<DocumentContentSecurityPolicyString>,
    policy_name: &str,
) -> bool {
    policies.into_iter().all(|policy| {
        content_security_policy_allows_trusted_type_policy_name(&[policy.policy], policy_name)
    })
}

fn document_policies_require_trusted_types_for_script(
    policies: &[DocumentContentSecurityPolicyString],
) -> bool {
    policies.iter().any(|policy| {
        content_security_policy_requires_trusted_types_for_script(std::slice::from_ref(
            &policy.policy,
        ))
    })
}

fn document_policies_allow_trusted_types_eval(
    policies: &[DocumentContentSecurityPolicyString],
) -> bool {
    let policies = policies
        .iter()
        .map(|policy| policy.policy.clone())
        .collect::<Vec<_>>();
    content_security_policy_allows_trusted_types_eval(&policies)
}

fn apply_document_policy_reporting_flags(
    violation: &mut DocumentContentSecurityPolicyViolation,
    policy: &DocumentContentSecurityPolicyString,
) {
    if !policy.report_uri_enabled {
        violation.report_uri_endpoints.clear();
    }
}

pub(crate) fn document_content_security_policy_error_message(
    violation: &DocumentContentSecurityPolicyViolation,
    operation: &'static str,
) -> String {
    format!(
        "{operation}: blocked by Content Security Policy for `{}`.",
        violation.blocked_uri
    )
}

pub(crate) fn create_content_security_policy_violation_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    current_target: v8::Local<'s, v8::Value>,
    target: v8::Local<'s, v8::Value>,
    violation: &DocumentContentSecurityPolicyViolation,
) -> anyhow::Result<v8::Local<'s, v8::Object>> {
    let event = create_security_policy_violation_event(
        scope,
        &ContentSecurityPolicyViolationEventFields::from(violation),
    )
    .ok_or_else(|| anyhow::anyhow!("failed to create CSP violation event"))?;
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        v8str(scope, "target").into(),
        target,
    );
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        v8str(scope, "srcElement").into(),
        target,
    );
    let _ = crate::context_bootstrap::event_backing(scope, event).set(
        scope,
        v8str(scope, "currentTarget").into(),
        current_target,
    );
    Ok(event)
}

pub(crate) fn response_content_security_policies_from_headers(
    headers: &[(String, Vec<u8>)],
) -> Vec<String> {
    content_security_policy_headers(headers)
}

pub(crate) fn response_content_security_report_only_policies_from_headers(
    headers: &[(String, Vec<u8>)],
) -> Vec<String> {
    content_security_policy_report_only_headers(headers)
}

impl<'a> From<&'a DocumentContentSecurityPolicyViolation>
    for ContentSecurityPolicyViolationEventFields<'a>
{
    fn from(violation: &'a DocumentContentSecurityPolicyViolation) -> Self {
        Self {
            document_uri: violation.document_uri.as_str(),
            referrer: "",
            blocked_uri: violation.blocked_uri.as_str(),
            effective_directive: violation.effective_directive,
            violated_directive: violation.effective_directive,
            original_policy: violation.original_policy.as_str(),
            disposition: violation.disposition,
            source_file: violation.source_file.as_str(),
            sample: violation.sample.as_str(),
            line_number: violation.line_number,
            column_number: violation.column_number,
            status_code: 0,
        }
    }
}
