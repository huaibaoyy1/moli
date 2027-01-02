#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::HtmlParser;

    fn runtime_for_html(html: &str) -> DocumentRuntime {
        let document_url = Url::parse("https://example.test/page").expect("document url");
        let document = HtmlParser::SCRIPTING_ENABLED.parse(document_url, html.to_owned());
        DocumentRuntime::from_document(document)
    }

    fn runtime_with_response_csp(policy: &str) -> DocumentRuntime {
        let mut runtime = runtime_for_html("<!doctype html>");
        runtime.set_response_content_security_policies(&[policy.to_owned()]);
        runtime
    }

    fn runtime_with_response_csp_report_only(policy: &str) -> DocumentRuntime {
        let mut runtime = runtime_for_html("<!doctype html>");
        runtime.set_response_content_security_report_only_policies(&[policy.to_owned()]);
        runtime
    }

    #[test]
    fn trusted_types_report_only_requirements_ignore_enforced_meta_policies() {
        let runtime = runtime_for_html(
            r#"<!doctype html>
            <meta http-equiv="Content-Security-Policy"
                  content="require-trusted-types-for 'script'">"#,
        );

        let requirements = runtime.trusted_types_for_script_requirements();
        assert!(requirements.requires_conversion());
        assert!(requirements.is_enforced());
        assert!(
            runtime
                .trusted_types_sink_csp_report_only_violation("Element innerHTML", "plain")
                .is_none()
        );
    }

    #[test]
    fn trusted_types_report_only_response_requires_conversion_without_enforcement() {
        let runtime = runtime_with_response_csp_report_only(
            "require-trusted-types-for 'script'; report-to csp",
        );

        let requirements = runtime.trusted_types_for_script_requirements();
        assert!(requirements.requires_conversion());
        assert!(!requirements.is_enforced());
        let violation = runtime
            .trusted_types_sink_csp_report_only_violation("Element innerHTML", "plain")
            .expect("report-only Trusted Types sink should produce a violation");
        assert_eq!(
            violation.disposition,
            ContentSecurityPolicyDisposition::Report
        );
    }

    #[test]
    fn response_csp_sandbox_updates_current_document_sandbox_policy_record() {
        let mut runtime = runtime_for_html("<!doctype html>");
        assert_eq!(
            runtime.document_sandbox_policy(),
            DocumentSandboxPolicy::default()
        );

        runtime.set_response_content_security_policies(&[String::from("sandbox")]);
        assert_eq!(
            runtime.document_sandbox_policy(),
            DocumentSandboxPolicy {
                forces_opaque_origin: true,
                allows_scripts: false,
                allows_modals: false,
                allows_forms: false,
                allows_popups: false,
                allows_top_navigation: false,
                allows_top_navigation_by_user_activation: false,
                allows_popups_to_escape: false,
                sandboxes_document_domain: true,
            }
        );

        runtime.set_response_content_security_policies(&[String::from(
            "sandbox allow-scripts allow-same-origin allow-modals allow-popups-to-escape-sandbox",
        )]);
        assert_eq!(
            runtime.document_sandbox_policy(),
            DocumentSandboxPolicy {
                forces_opaque_origin: false,
                allows_scripts: true,
                allows_modals: true,
                allows_forms: false,
                allows_popups: false,
                allows_top_navigation: false,
                allows_top_navigation_by_user_activation: false,
                allows_popups_to_escape: true,
                sandboxes_document_domain: true,
            }
        );

        runtime.set_response_content_security_policies(&[
            String::from("sandbox allow-scripts allow-modals allow-popups-to-escape-sandbox"),
            String::from("sandbox allow-same-origin"),
        ]);
        assert_eq!(
            runtime.document_sandbox_policy(),
            DocumentSandboxPolicy {
                forces_opaque_origin: true,
                allows_scripts: false,
                allows_modals: false,
                allows_forms: false,
                allows_popups: false,
                allows_top_navigation: false,
                allows_top_navigation_by_user_activation: false,
                allows_popups_to_escape: false,
                sandboxes_document_domain: true,
            }
        );

        runtime.set_response_content_security_policies(&[String::from("script-src 'self'")]);
        assert_eq!(
            runtime.document_sandbox_policy(),
            DocumentSandboxPolicy::default()
        );
    }

    fn reporting_endpoints() -> ContentSecurityPolicyReportingEndpoints {
        crate::content_security_policy::content_security_policy_reporting_endpoints_from_headers(
            &[(
                "Reporting-Endpoints".to_owned(),
                b"csp=\"/reports/csp\"".to_vec(),
            )],
            &Url::parse("https://example.test/page").unwrap(),
        )
    }

    #[test]
    fn csp_script_src_self_blocks_cross_origin_script_element_request() {
        let runtime = runtime_for_html(
            r#"<!doctype html>
            <meta http-equiv="Content-Security-Policy" content="script-src 'self' 'unsafe-inline'">
            "#,
        );
        let blocked_url = Url::parse("https://cdn.example.test/module.wasm").unwrap();
        let violation = runtime
            .script_element_request_csp_violation(&blocked_url)
            .expect("cross-origin request should violate script-src self");

        assert_eq!(violation.effective_directive, "script-src-elem");
        assert_eq!(
            violation.original_policy,
            "script-src 'self' 'unsafe-inline'"
        );
        assert_eq!(
            violation.disposition,
            ContentSecurityPolicyDisposition::Enforce
        );
    }

    #[test]
    fn delivered_meta_csp_policy_ignores_later_content_attribute_changes() {
        let mut runtime = runtime_for_html(
            r#"<!doctype html>
            <meta http-equiv="Content-Security-Policy" content="img-src 'none'">
            "#,
        );
        let request_url = Url::parse("https://example.test/image.png").expect("image URL");
        let initial_check =
            runtime.document_subresource_csp_check(&request_url, DocumentSubresourceCspKind::Image);
        let initial = initial_check
            .enforced_violation()
            .expect("initial meta CSP should block image");
        assert_eq!(initial.original_policy, "img-src 'none'");

        let meta = runtime
            .dom_host()
            .html_elements_by_local_name_in_document_tree_order(runtime.document_handle(), "meta")
            .into_iter()
            .next()
            .expect("meta element");
        assert!(
            runtime
                .dom_host_mut()
                .set_attribute(meta, "content", "img-src *")
        );

        let after_mutation_check =
            runtime.document_subresource_csp_check(&request_url, DocumentSubresourceCspKind::Image);
        let after_mutation = after_mutation_check
            .enforced_violation()
            .expect("delivered meta CSP should remain enforced");
        assert_eq!(after_mutation.original_policy, "img-src 'none'");
    }

    #[test]
    fn child_document_meta_csp_does_not_leak_into_main_document() {
        let mut runtime = runtime_for_html(
            r#"<!doctype html>
            <meta http-equiv="Content-Security-Policy" content="script-src 'unsafe-eval'">
            "#,
        );
        let child_document = runtime.dom_host_mut().create_detached_html_document();
        let child_meta = runtime.dom_host_mut().create_element("meta");
        assert_eq!(
            runtime
                .dom_host_mut()
                .adopt_node(child_document, child_meta),
            Some(child_meta)
        );
        assert!(runtime.dom_host_mut().set_attribute(
            child_meta,
            "http-equiv",
            "Content-Security-Policy"
        ));
        assert!(runtime.dom_host_mut().set_attribute(
            child_meta,
            "content",
            "require-trusted-types-for 'script'"
        ));
        // `<meta>` 里的策略只有放在 `<head>` 内才生效。
        let child_head = runtime.dom_host_mut().create_element("head");
        assert_eq!(
            runtime.dom_host_mut().adopt_node(child_document, child_head),
            Some(child_head)
        );
        assert!(runtime.dom_host_mut().append_child(child_document, child_head));
        assert!(runtime.dom_host_mut().append_child(child_head, child_meta));
        let reporting_endpoints = ContentSecurityPolicyReportingEndpoints::default();

        assert!(
            runtime
                .trusted_types_for_script_requirements_for_document(
                    Some(child_document),
                    &[],
                    &[],
                    &reporting_endpoints,
                )
                .is_enforced()
        );
        assert!(
            !runtime.requires_trusted_types_for_script(),
            "a child document's meta policy must not affect the parent document"
        );
        assert!(
            runtime
                .trusted_types_for_script_requirements_for_document(
                    Some(child_document),
                    &[],
                    &[],
                    &reporting_endpoints,
                )
                .is_enforced(),
            "checking the parent must not discard the child document's delivered policy"
        );
    }

    #[test]
    fn document_open_does_not_reuse_replaced_document_meta_csp() {
        let mut runtime = runtime_for_html(
            r#"<!doctype html>
            <meta http-equiv="Content-Security-Policy"
                  content="require-trusted-types-for 'script'">
            "#,
        );
        assert!(runtime.requires_trusted_types_for_script());

        runtime.open_document();

        assert!(
            !runtime.requires_trusted_types_for_script(),
            "the replacement document must not inherit delivered meta policies"
        );
    }

    #[test]
    fn csp_bypass_does_not_clear_policy_installed_in_current_document() {
        let mut runtime = runtime_with_response_csp("img-src 'none'");
        let request_url = Url::parse("https://example.test/image.png").expect("image URL");

        runtime.set_bypass_content_security_policy(true);

        assert!(
            runtime
                .document_subresource_csp_check(&request_url, DocumentSubresourceCspKind::Image,)
                .enforced_violation()
                .is_some(),
            "Page.setBypassCSP affects future document policy installation, not the current document's installed CSP"
        );
    }

    #[test]
    fn meta_csp_seen_while_bypass_is_enabled_is_not_installed_later() {
        let mut runtime = runtime_for_html(
            r#"<!doctype html>
            <meta http-equiv="Content-Security-Policy" content="img-src 'none'">
            "#,
        );
        let request_url = Url::parse("https://example.test/image.png").expect("image URL");

        runtime.set_bypass_content_security_policy(true);
        assert!(
            runtime
                .document_subresource_csp_check(&request_url, DocumentSubresourceCspKind::Image,)
                .enforced_violation()
                .is_none()
        );

        runtime.set_bypass_content_security_policy(false);
        assert!(
            runtime
                .document_subresource_csp_check(&request_url, DocumentSubresourceCspKind::Image,)
                .enforced_violation()
                .is_none(),
            "a meta policy ignored at delivery time must not be installed retroactively"
        );
    }

    #[test]
    fn document_subresource_csp_check_keeps_report_and_enforce_results_together() {
        let mut runtime = runtime_with_response_csp("img-src 'none'; media-src 'none'");
        runtime.set_response_content_security_report_only_policies(&[String::from(
            "img-src 'none'; media-src 'none'",
        )]);
        let request_url = Url::parse("https://example.test/resource").expect("resource URL");

        for (kind, directive) in [
            (DocumentSubresourceCspKind::Image, "img-src"),
            (DocumentSubresourceCspKind::Media, "media-src"),
        ] {
            let check = runtime.document_subresource_csp_check(&request_url, kind);
            let report_only = check
                .report_only_violation()
                .expect("report-only policy should produce a violation");
            let enforced = check
                .enforced_violation()
                .expect("enforced policy should produce a violation");

            assert_eq!(report_only.effective_directive, directive);
            assert_eq!(
                report_only.disposition,
                ContentSecurityPolicyDisposition::Report
            );
            assert_eq!(enforced.effective_directive, directive);
            assert_eq!(
                enforced.disposition,
                ContentSecurityPolicyDisposition::Enforce
            );
        }
    }

    #[test]
    fn csp_script_src_self_allows_same_origin_script_element_request() {
        let runtime = runtime_for_html(
            r#"<!doctype html>
            <meta http-equiv="Content-Security-Policy" content="script-src 'self' 'unsafe-inline'">
            "#,
        );
        let allowed_url = Url::parse("https://example.test/module.wasm").unwrap();

        assert!(
            runtime
                .script_element_request_csp_violation(&allowed_url)
                .is_none()
        );
    }

    #[test]
    fn csp_host_source_path_allows_directory_descendants_only() {
        let runtime = runtime_for_html(
            r#"<!doctype html>
            <meta http-equiv="Content-Security-Policy" content="script-src https://cdn.example.test/trusted/">
            "#,
        );
        let allowed = Url::parse("https://cdn.example.test/trusted/module.wasm").unwrap();
        let blocked = Url::parse("https://cdn.example.test/evil/module.wasm").unwrap();
        let percent_encoded_slash =
            Url::parse("https://cdn.example.test/trusted%2Fevil.wasm").unwrap();

        assert!(
            runtime
                .script_element_request_csp_violation(&allowed)
                .is_none()
        );
        assert!(
            runtime
                .script_element_request_csp_violation(&blocked)
                .is_some()
        );
        assert!(
            runtime
                .script_element_request_csp_violation(&percent_encoded_slash)
                .is_some()
        );
    }

    #[test]
    fn csp_host_source_path_without_trailing_slash_requires_exact_path() {
        let runtime = runtime_for_html(
            r#"<!doctype html>
            <meta http-equiv="Content-Security-Policy" content="script-src https://cdn.example.test/trusted/module.wasm">
            "#,
        );
        let allowed = Url::parse("https://cdn.example.test/trusted/module.wasm").unwrap();
        let blocked = Url::parse("https://cdn.example.test/trusted/module.wasm.extra").unwrap();

        assert!(
            runtime
                .script_element_request_csp_violation(&allowed)
                .is_none()
        );
        assert!(
            runtime
                .script_element_request_csp_violation(&blocked)
                .is_some()
        );
    }

    #[test]
    fn csp_host_source_without_path_still_allows_any_path() {
        let runtime = runtime_for_html(
            r#"<!doctype html>
            <meta http-equiv="Content-Security-Policy" content="script-src https://cdn.example.test">
            "#,
        );
        let allowed = Url::parse("https://cdn.example.test/any/module.wasm").unwrap();

        assert!(
            runtime
                .script_element_request_csp_violation(&allowed)
                .is_none()
        );
    }

    #[test]
    fn csp_wildcard_host_source_allows_subdomains_but_not_bare_host() {
        let runtime = runtime_for_html(
            r#"<!doctype html>
            <meta http-equiv="Content-Security-Policy" content="script-src https://*.example.test">
            "#,
        );
        let subdomain = Url::parse("https://cdn.example.test/module.wasm").unwrap();
        let nested_subdomain = Url::parse("https://a.b.example.test/module.wasm").unwrap();
        let bare_host = Url::parse("https://example.test/module.wasm").unwrap();
        let similar_suffix = Url::parse("https://badexample.test/module.wasm").unwrap();

        assert!(
            runtime
                .script_element_request_csp_violation(&subdomain)
                .is_none()
        );
        assert!(
            runtime
                .script_element_request_csp_violation(&nested_subdomain)
                .is_none()
        );
        assert!(
            runtime
                .script_element_request_csp_violation(&bare_host)
                .is_some()
        );
        assert!(
            runtime
                .script_element_request_csp_violation(&similar_suffix)
                .is_some()
        );
    }

    #[test]
    fn csp_exact_host_source_still_allows_bare_host() {
        let runtime = runtime_for_html(
            r#"<!doctype html>
            <meta http-equiv="Content-Security-Policy" content="script-src https://example.test">
            "#,
        );
        let bare_host = Url::parse("https://example.test/module.wasm").unwrap();
        let subdomain = Url::parse("https://cdn.example.test/module.wasm").unwrap();

        assert!(
            runtime
                .script_element_request_csp_violation(&bare_host)
                .is_none()
        );
        assert!(
            runtime
                .script_element_request_csp_violation(&subdomain)
                .is_some()
        );
    }

    #[test]
    fn csp_host_source_without_port_does_not_allow_non_default_ports() {
        let runtime = runtime_for_html(
            r#"<!doctype html>
            <meta http-equiv="Content-Security-Policy" content="script-src https://cdn.example.test">
            "#,
        );
        let blocked = Url::parse("https://cdn.example.test:444/module.wasm").unwrap();

        assert!(
            runtime
                .script_element_request_csp_violation(&blocked)
                .is_some()
        );
    }

    #[test]
    fn csp_host_source_rejects_query_without_path() {
        let runtime = runtime_for_html(
            r#"<!doctype html>
            <meta http-equiv="Content-Security-Policy" content="script-src https://cdn.example.test?ignored">
            "#,
        );
        let blocked = Url::parse("https://cdn.example.test/module.wasm").unwrap();

        assert!(
            runtime
                .script_element_request_csp_violation(&blocked)
                .is_some()
        );
    }

    #[test]
    fn csp_script_element_report_only_uses_shared_url_helper() {
        let runtime = runtime_with_response_csp_report_only("default-src 'none'");
        let request_url = Url::parse("https://example.test/app.js").unwrap();

        let violation = runtime
            .script_element_request_csp_report_only_violation(&request_url)
            .expect("report-only default-src should report external script violation");
        assert_eq!(violation.effective_directive, "script-src-elem");
        assert_eq!(violation.blocked_uri, request_url.to_string());
        assert_eq!(
            violation.disposition,
            ContentSecurityPolicyDisposition::Report
        );
    }

    #[test]
    fn csp_meta_script_report_uri_is_not_a_network_report_endpoint() {
        let runtime = runtime_for_html(
            r#"<!doctype html>
            <meta http-equiv="Content-Security-Policy" content="script-src 'none'; report-uri /csp-report">
            "#,
        );
        let request_url = Url::parse("https://example.test/app.js").unwrap();

        let violation = runtime
            .script_element_request_csp_violation(&request_url)
            .expect("meta script-src should block external script");
        assert_eq!(violation.effective_directive, "script-src-elem");
        assert!(violation.report_uri_endpoints.is_empty());
    }

    #[test]
    fn csp_response_report_to_attaches_reporting_api_endpoint() {
        let mut runtime =
            runtime_with_response_csp("connect-src 'none'; report-uri /legacy; report-to csp");
        runtime.set_content_security_reporting_endpoints(reporting_endpoints());
        let request_url = Url::parse("https://api.example.test/data.json").unwrap();

        let check = runtime.document_connect_csp_check_with_redirect_status(
            &request_url,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
        );
        let violation = check
            .enforced_violation()
            .expect("connect-src none should block request");

        assert!(violation.report_uri_endpoints.is_empty());
        assert_eq!(
            violation.report_to_endpoints,
            vec!["https://example.test/reports/csp".to_owned()]
        );
    }

    #[test]
    fn csp_response_report_to_attaches_inline_and_wasm_reporting_api_endpoint() {
        let mut runtime = runtime_with_response_csp("script-src 'none'; report-to csp");
        runtime.set_content_security_reporting_endpoints(reporting_endpoints());

        let inline = runtime
            .inline_script_csp_violation_for_document(
                Some(runtime.document_handle()),
                runtime.document_url(),
                &["script-src 'none'; report-to csp".to_owned()],
                &reporting_endpoints(),
            )
            .expect("inline script should violate script-src none");
        let wasm = runtime
            .wasm_eval_csp_violation()
            .expect("wasm eval should violate script-src none");

        assert_eq!(
            inline.report_to_endpoints,
            vec!["https://example.test/reports/csp".to_owned()]
        );
        assert_eq!(
            wasm.report_to_endpoints,
            vec!["https://example.test/reports/csp".to_owned()]
        );
    }

    #[test]
    fn csp_wasm_eval_uses_script_src_or_default_src() {
        let default_blocked = runtime_with_response_csp("default-src 'self' 'unsafe-inline'");
        let default_violation = default_blocked
            .wasm_eval_csp_violation()
            .expect("default-src should block wasm eval when unsafe wasm sources are absent");
        assert_eq!(default_violation.blocked_uri, "wasm-eval");
        assert_eq!(
            default_violation.original_policy,
            "default-src 'self' 'unsafe-inline'"
        );

        let script_blocked =
            runtime_with_response_csp("script-src 'self' 'unsafe-inline'; default-src *");
        assert!(script_blocked.wasm_eval_csp_violation().is_some());
    }

    #[test]
    fn csp_report_only_wasm_eval_returns_report_disposition() {
        let runtime = runtime_with_response_csp_report_only("script-src 'self' 'unsafe-inline'");
        let violation = runtime
            .wasm_eval_csp_report_only_violation()
            .expect("report-only script-src without wasm unsafe eval should report");

        assert_eq!(violation.blocked_uri, "wasm-eval");
        assert_eq!(
            violation.disposition,
            ContentSecurityPolicyDisposition::Report
        );
    }

    #[test]
    fn csp_document_connect_uses_connect_src_before_default_src() {
        let runtime = runtime_with_response_csp("connect-src 'self'; default-src *");
        let same_origin = Url::parse("https://example.test/api").unwrap();
        let cross_origin = Url::parse("https://api.example.test/data").unwrap();

        let same_origin_check = runtime.document_connect_csp_check_with_redirect_status(
            &same_origin,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
        );
        assert!(same_origin_check.enforced_violation().is_none());

        let check = runtime.document_connect_csp_check_with_redirect_status(
            &cross_origin,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
        );
        let violation = check
            .enforced_violation()
            .expect("connect-src should block cross-origin document fetch");
        assert_eq!(violation.effective_directive, "connect-src");
        assert_eq!(violation.blocked_uri, cross_origin.to_string());
        assert_eq!(
            violation.disposition,
            ContentSecurityPolicyDisposition::Enforce
        );
    }

    #[test]
    fn csp_document_connect_falls_back_to_default_src() {
        let runtime = runtime_with_response_csp("default-src 'self'");
        let blocked = Url::parse("https://api.example.test/data").unwrap();

        let check = runtime.document_connect_csp_check_with_redirect_status(
            &blocked,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
        );
        let violation = check
            .enforced_violation()
            .expect("default-src should apply when connect-src is absent");
        assert_eq!(violation.effective_directive, "connect-src");
        assert_eq!(violation.original_policy, "default-src 'self'");
    }

    #[test]
    fn csp_document_connect_report_only_returns_report_disposition() {
        let runtime = runtime_with_response_csp_report_only("connect-src 'none'");
        let request_url = Url::parse("https://example.test/api").unwrap();

        let check = runtime.document_connect_csp_check_with_redirect_status(
            &request_url,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
        );
        let violation = check
            .report_only_violation()
            .expect("report-only connect-src should produce a report violation");
        assert_eq!(violation.effective_directive, "connect-src");
        assert_eq!(violation.blocked_uri, request_url.to_string());
        assert_eq!(
            violation.disposition,
            ContentSecurityPolicyDisposition::Report
        );
    }

    #[test]
    fn csp_document_connect_check_keeps_report_only_and_enforce_together() {
        let mut runtime = runtime_with_response_csp("connect-src 'none'");
        runtime.set_response_content_security_report_only_policies(&[String::from(
            "connect-src 'none'",
        )]);
        let request_url = Url::parse("https://api.example.test/redirected").unwrap();

        let check = runtime.document_connect_csp_check_with_redirect_status(
            &request_url,
            ContentSecurityPolicyRedirectStatus::FollowedRedirect,
        );
        let report_only = check
            .report_only_violation()
            .expect("report-only connect-src should be included in the combined check");
        let enforced = check
            .enforced_violation()
            .expect("enforced connect-src should be included in the combined check");

        assert_eq!(
            report_only.disposition,
            ContentSecurityPolicyDisposition::Report
        );
        assert_eq!(
            enforced.disposition,
            ContentSecurityPolicyDisposition::Enforce
        );
    }

    #[test]
    fn csp_document_connect_enforce_includes_meta_policies() {
        let runtime = runtime_for_html(
            r#"<!doctype html>
            <meta http-equiv="Content-Security-Policy" content="connect-src 'none'">
            "#,
        );
        let request_url = Url::parse("https://example.test/api").unwrap();

        let check = runtime.document_connect_csp_check_with_redirect_status(
            &request_url,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
        );
        let violation = check
            .enforced_violation()
            .expect("meta connect-src should block document connect request");
        assert_eq!(violation.original_policy, "connect-src 'none'");
    }

    #[test]
    fn csp_frame_navigation_uses_frame_src_with_child_src_fallback() {
        let blocked_url = Url::parse("https://frames.example.test/child.html").unwrap();
        let frame_src_runtime = runtime_with_response_csp("frame-src 'none'; child-src *");
        let frame_src_violation = frame_src_runtime
            .document_frame_csp_violation(&blocked_url)
            .expect("frame-src should block iframe navigation before child-src fallback");
        assert_eq!(frame_src_violation.effective_directive, "frame-src");
        assert_eq!(
            frame_src_violation.original_policy,
            "frame-src 'none'; child-src *"
        );

        let child_src_runtime = runtime_with_response_csp("child-src 'none'");
        let child_src_violation = child_src_runtime
            .document_frame_csp_violation(&blocked_url)
            .expect("child-src should block iframe navigation when frame-src is absent");
        assert_eq!(child_src_violation.effective_directive, "frame-src");
        assert_eq!(child_src_violation.original_policy, "child-src 'none'");
    }

    #[test]
    fn csp_wasm_eval_allows_wasm_unsafe_eval_and_unsafe_eval() {
        let wasm_allowed =
            runtime_with_response_csp("default-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'");
        assert!(wasm_allowed.wasm_eval_csp_violation().is_none());

        let unsafe_eval_allowed =
            runtime_with_response_csp("script-src 'self' 'unsafe-inline' 'unsafe-eval'");
        assert!(unsafe_eval_allowed.wasm_eval_csp_violation().is_none());
    }

    #[test]
    fn csp_response_header_blocks_child_document_script_requests() {
        let runtime = runtime_for_html("<!doctype html>");
        let document_url = Url::parse("https://example.test/popup.html").unwrap();
        let response_policies = vec!["script-src 'self'".to_owned()];
        let blocked = Url::parse("https://cdn.example.test/popup.js").unwrap();
        let reporting_endpoints = ContentSecurityPolicyReportingEndpoints::default();

        let violation = runtime
            .script_element_request_csp_violation_for_document(
                None,
                &document_url,
                &response_policies,
                &reporting_endpoints,
                &blocked,
            )
            .expect("child response CSP should block cross-origin script request");

        assert_eq!(violation.effective_directive, "script-src-elem");
        assert_eq!(violation.blocked_uri, blocked.to_string());
        assert_eq!(violation.document_uri, document_url.to_string());
    }

    #[test]
    fn csp_response_header_blocks_child_inline_scripts_without_unsafe_inline() {
        let runtime = runtime_for_html("<!doctype html>");
        let document_url = Url::parse("https://example.test/popup.html").unwrap();
        let blocking_policies = vec!["script-src 'self'".to_owned()];
        let allowing_policies = vec!["script-src 'unsafe-inline'".to_owned()];
        let reporting_endpoints = ContentSecurityPolicyReportingEndpoints::default();

        let violation = runtime
            .inline_script_csp_violation_for_document(
                None,
                &document_url,
                &blocking_policies,
                &reporting_endpoints,
            )
            .expect("child response CSP should block inline script without unsafe-inline");

        assert_eq!(violation.effective_directive, "script-src-elem");
        assert_eq!(violation.blocked_uri, "inline");
        assert!(
            runtime
                .inline_script_csp_violation_for_document(
                    None,
                    &document_url,
                    &allowing_policies,
                    &reporting_endpoints,
                )
                .is_none()
        );
    }

    #[test]
    fn csp_response_header_extraction_is_case_insensitive() {
        assert_eq!(
            response_content_security_policies_from_headers(&[
                (
                    "Content-Security-Policy".to_owned(),
                    b" default-src 'self' ".to_vec()
                ),
                (
                    "content-security-policy-report-only".to_owned(),
                    b"default-src 'none'".to_vec()
                ),
                ("X-Other".to_owned(), b"ignored".to_vec()),
            ]),
            vec!["default-src 'self'"]
        );
        assert_eq!(
            response_content_security_report_only_policies_from_headers(&[
                (
                    "Content-Security-Policy".to_owned(),
                    b"default-src 'self'".to_vec()
                ),
                (
                    "content-security-policy-report-only".to_owned(),
                    b" default-src 'none' ".to_vec()
                ),
                ("X-Other".to_owned(), b"ignored".to_vec()),
            ]),
            vec!["default-src 'none'"]
        );
    }

    #[test]
    fn navigation_response_headers_build_one_complete_document_policy_container() {
        let final_url = Url::parse("https://example.test/page").unwrap();
        let headers: Vec<(String, Vec<u8>)> = vec![
            (
                "Content-Security-Policy".to_owned(),
                b"sandbox allow-scripts; frame-ancestors 'self'".to_vec(),
            ),
            (
                "Content-Security-Policy-Report-Only".to_owned(),
                b"frame-ancestors https://embedder.test; report-to csp".to_vec(),
            ),
            ("Referrer-Policy".to_owned(), b"no-referrer".to_vec()),
            (
                "Reporting-Endpoints".to_owned(),
                b"csp=\"/reports/csp\"".to_vec(),
            ),
            (
                "Cross-Origin-Embedder-Policy".to_owned(),
                b"require-corp".to_vec(),
            ),
            (
                "Cross-Origin-Opener-Policy".to_owned(),
                b"same-origin".to_vec(),
            ),
        ];

        let policy =
            DocumentPolicyContainer::from_navigation_response_headers(&headers, &final_url);

        assert_eq!(
            policy.document_content_security_policies,
            policy.response_content_security_policies
        );
        assert_eq!(
            policy.response_content_security_policies,
            vec!["sandbox allow-scripts; frame-ancestors 'self'"]
        );
        assert_eq!(
            policy.response_content_security_report_only_policies,
            vec!["frame-ancestors https://embedder.test; report-to csp"]
        );
        assert_eq!(policy.referrer_policy.as_deref(), Some("no-referrer"));
        assert_eq!(
            policy.cross_origin_embedder_policy,
            crate::cross_origin_isolation::CrossOriginEmbedderPolicy::RequireCorp
        );
        assert!(policy.cross_origin_isolated);
        assert!(policy.sandbox.forces_opaque_origin);
        assert!(policy.sandbox.allows_scripts);
        assert_eq!(
            policy
                .content_security_reporting_endpoints
                .endpoint_for_group("csp"),
            Some("https://example.test/reports/csp")
        );
    }

    #[test]
    fn navigation_response_frame_ancestors_check_distinguishes_top_level_and_nested() {
        let protected_url = Url::parse("https://child.test/frame.html").unwrap();
        let policy = DocumentPolicyContainer {
            response_content_security_policies: vec!["frame-ancestors 'self'".to_owned()],
            response_content_security_report_only_policies: vec![
                "frame-ancestors https://reported.test".to_owned(),
            ],
            ..Default::default()
        };

        assert!(
            policy
                .navigation_response_frame_ancestors_check(
                    &protected_url,
                    DocumentNavigationEmbeddingContext::TopLevel,
                )
                .has_no_violations()
        );

        let ancestors = [Some(Url::parse("https://embedder.test").unwrap())];
        let (report_only, enforced) = policy
            .navigation_response_frame_ancestors_check(
                &protected_url,
                DocumentNavigationEmbeddingContext::Nested(&ancestors),
            )
            .into_violations();
        assert_eq!(
            report_only.unwrap().disposition,
            ContentSecurityPolicyDisposition::Report
        );
        assert_eq!(
            enforced.unwrap().disposition,
            ContentSecurityPolicyDisposition::Enforce
        );
    }
}
