

async fn prepare_navigation_from_captured_raw_response_with_engine_async(
    engine: &mut NavigationEngine,
    page_reservation: RendererDocumentPreparationTarget,
    load_inputs: &TargetNavigationLoadInputs,
    requested_url: Url,
    request_method: String,
    request_headers: moli_fetch::RequestHeaders,
    head: ResponseHead,
    body: CapturedBody,
    body_progress_source: MainDocumentBodyProgressSource,
    network_observation_journal: NetworkObservationJournal,
    network_error_page: Option<NetworkErrorPageNavigation>,
    synthetic_body: bool,
    reply_boundary: RendererReplyBoundary,
) -> anyhow::Result<ResponseCommitReady> {
    let network_extra_info_available = !network_observation_journal.is_empty();
    if network_error_page.is_none()
        && response_status_may_use_http_error_page(head.status)
        && body.len() == 0
    {
        body_progress_source.emit_response_metadata(
            &request_method,
            &request_headers.to_byte_strings(),
            head.request_cookie_report.as_ref(),
            &head.redirect_chain,
            &head.final_url,
            head.status,
            &head.headers,
            &head.cookie_set_reports,
            &network_observation_journal,
            network_extra_info_available,
            head.from_cache,
            head.negotiated_http_version,
        );
        let status = head.status;
        let unreachable_url = head.final_url;
        let body = CapturedBody::from_string(http_error_page_html(&unreachable_url, status));
        return prepare_browser_owned_error_page_navigation_with_engine_async(
            engine,
            page_reservation,
            load_inputs,
            unreachable_url,
            request_method,
            request_headers,
            HTTP_RESPONSE_CODE_FAILURE_ERROR_TEXT.to_owned(),
            body,
            reply_boundary,
        )
        .await;
    }
    prepare_captured_document_response_with_engine_async(
        engine,
        page_reservation,
        load_inputs,
        requested_url,
        request_method,
        request_headers,
        head,
        body,
        body_progress_source,
        network_observation_journal,
        network_error_page,
        synthetic_body,
        reply_boundary,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn prepare_captured_document_response_with_engine_async(
    engine: &mut NavigationEngine,
    page_reservation: RendererDocumentPreparationTarget,
    load_inputs: &TargetNavigationLoadInputs,
    requested_url: Url,
    request_method: String,
    request_headers: moli_fetch::RequestHeaders,
    head: ResponseHead,
    body: CapturedBody,
    body_progress_source: MainDocumentBodyProgressSource,
    network_observation_journal: NetworkObservationJournal,
    network_error_page: Option<NetworkErrorPageNavigation>,
    synthetic_body: bool,
    reply_boundary: RendererReplyBoundary,
) -> anyhow::Result<ResponseCommitReady> {
    let auxiliary_document_response = load_inputs
        .auxiliary_document_response
        .as_ref()
        .map(|producer| (producer.clone(), head.clone()));
    let body_network_progress_state = body_progress_source.body_network_progress_for_response_head(
        &request_method,
        &request_headers,
        &head,
        network_observation_journal,
    );
    let (fetch_subresource_interception_enabled, fetch_subresource_interception_resource_type) =
        load_inputs.fetch_subresource_interception;
    let response_from_cache = head.from_cache;
    let negotiated_http_version = head.negotiated_http_version;
    let final_url = head.final_url;
    let response_status = head.status;
    let response_headers = head.headers;
    let redirected = head.redirected;
    let redirect_count = head.redirect_chain.len();
    let (body_tx, body_rx) = mpsc::channel(EXTERNAL_RAW_BODY_CHANNEL_CAPACITY);
    let (completion_tx, completion_rx) = oneshot::channel();
    let raw_body = moli_core::runtime::ExternalRawDocumentBodyStream::new(body_rx, completion_rx);
    let body_bytes = raw_body.received_bytes();
    let page_storage = load_inputs.page_storage_handles();
    let response_start_millis = moli_time::monotonic_timestamp_seconds() * 1_000.0;
    let main_document_commit = load_inputs
        .main_document_commit_for_final_url(&final_url, network_error_page.as_ref())
        .map(|mut commit| {
            let navigation_start_millis = commit.timestamp * 1_000.0;
            commit.navigation_response_timing = Some(moli_core::page::RendererNavigationResponseTiming::new(navigation_start_millis, response_start_millis, moli_core::page::navigation_response(response_status, &response_headers, negotiated_http_version, body_bytes)));
            Arc::new(commit)
        });
    let prepared_future = engine
        .prepare_streaming_raw_page_from_external_body_with_storage_and_inspector_session_restores_async(
            page_reservation,
            page_storage.into_navigation_storage(),
            requested_url.clone(),
            final_url.clone(),
            load_inputs.navigation_initiator_url.clone(),
            redirected,
            redirect_count,
            response_status,
            response_headers.clone(),
            raw_body,
            load_inputs.document_start_scripts.clone(),
            load_inputs.runtime_bindings.clone(),
            load_inputs
                .runtime_inspector_session_restore_snapshots
                .clone(),
            load_inputs.extra_http_headers.clone(),
            load_inputs.script_execution_disabled,
            load_inputs.bypass_content_security_policy,
            load_inputs.emulated_media.clone(),
            load_inputs.viewport_surface,
            load_inputs.network_offline,
            load_inputs.blocked_url_patterns.clone(),
            fetch_subresource_interception_enabled,
            fetch_subresource_interception_resource_type,
            PageVmInitStage::DomContentLoaded,
            reply_boundary,
            load_inputs.root_frame_id.clone(),
            CommittedDocumentResourceSource::Synthetic,
            None,
            main_document_commit.as_deref().cloned(),
        );
    let captured_body = body.clone();
    let body_capture_task = spawn_captured_body_replay(body, body_tx, completion_tx);
    let prepared_page = match prepared_future.await {
        Ok(prepared_page) => prepared_page,
        Err(error) => {
            body_capture_task.abort();
            return Err(error.context(format!(
                "failed to prepare captured page `{}`",
                requested_url
            )));
        }
    };

    Ok(ResponseCommitReady {
        stable_page_target: load_inputs
            .document_replacement
            .as_ref()
            .map(|replacement| replacement.identity.clone()),
        auxiliary_document_response,
        prepared_page: Some(prepared_page),
        body_capture: Some(ResponseCommitBodyCapture {
            task: body_capture_task,
            captured_body: Some(captured_body),
        }),
        body_completion_sink: None,
        body_progress_source,
        body_network_progress_state: Some(body_network_progress_state),
        synthetic_body,
        requested_url,
        final_url,
        request_method,
        request_headers,
        response_status,
        response_headers,
        response_from_cache,
        timing_started: None,
        main_document_commit,
        network_error_page,
    })
}

fn build_navigation_network_request(
    load_inputs: &TargetNavigationLoadInputs,
    method: &str,
    raw_url: &str,
    body: Option<Vec<u8>>,
    request_headers: moli_fetch::RequestHeaders,
    auth: Option<SubresourceAuthCredentials>,
) -> anyhow::Result<Request> {
    validate_navigation_network_request(load_inputs, method, raw_url, &request_headers)?;
    let mut request = Request::new_browser_bytes(
        method,
        raw_url,
        body,
        request_headers,
        load_inputs
            .navigation_request_origin
            .clone()
            .unwrap_or_else(|| {
                load_inputs
                    .navigation_initiator_url
                    .as_ref()
                    .map_or(moli_url::WebOrigin::Opaque, moli_url::WebOrigin::from_url)
            }),
    )
    .with_context(|| format!("failed to build request for `{raw_url}`"))?
    .with_redirect_headers(load_inputs.redirect_headers.clone())
    .with_redirect_chain(load_inputs.redirect_chain.clone())
    .with_top_level_navigation_cookie_context()
    .with_page_network_policy()
    .with_browser_navigation_kind(load_inputs.browser_navigation_kind);
    if !load_inputs.infer_navigation_referrer {
        request = request.without_inferred_referrer();
    }
    if let Some(metadata) = load_inputs.navigation_request_metadata.as_ref() {
        request = request.with_subresource_request_metadata(metadata.clone());
    }
    if let Some(initiator_url) = load_inputs.navigation_initiator_url.as_ref() {
        request = request.with_initiator_url(initiator_url);
    }
    request.set_auth(auth.map(Into::into));
    Ok(request)
}

fn validate_navigation_network_request(
    load_inputs: &TargetNavigationLoadInputs,
    method: &str,
    raw_url: &str,
    request_headers: &moli_fetch::RequestHeaders,
) -> anyhow::Result<()> {
    ensure_url_not_blocked_for_load_inputs(load_inputs, raw_url)?;
    if load_inputs.network_offline {
        let requested_url = Url::parse(raw_url)
            .with_context(|| format!("failed to parse request url `{raw_url}`"))?;
        return Err(NavigationNetworkError {
            kind: NavigationNetworkErrorKind::InternetDisconnected,
            unreachable_url: requested_url,
            request_method: method.to_owned(),
            request_headers: request_headers.clone(),
        }
        .into());
    }
    Ok(())
}

fn ensure_url_not_blocked_for_load_inputs(
    load_inputs: &TargetNavigationLoadInputs,
    raw_url: &str,
) -> anyhow::Result<()> {
    if load_inputs
        .blocked_url_patterns
        .iter()
        .any(|pattern| url_pattern_matches(pattern, raw_url))
    {
        Err(NavigationRequestBlocked.into())
    } else {
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NavigationLoadInputOverrideMode {
    FreshlyBuiltPage,
    ExistingPage,
}

async fn apply_navigation_load_input_overrides_async(
    page: &mut moli_core::page::Page,
    load_inputs: &TargetNavigationLoadInputs,
    mode: NavigationLoadInputOverrideMode,
) -> anyhow::Result<()> {
    if !load_inputs.permission_overrides.is_empty()
        || mode == NavigationLoadInputOverrideMode::ExistingPage
    {
        page.set_permission_overrides_async(&load_inputs.permission_overrides)
            .await
            .context("failed to apply page permission overrides")?;
    }
    page.set_scrollbars_hidden_async(load_inputs.scrollbars_hidden)
        .await
        .context("failed to apply page scrollbar emulation")?;
    if mode == NavigationLoadInputOverrideMode::FreshlyBuiltPage {
        return Ok(());
    }
    // Locale/timezone claims belong to the protocol configuration owner, not
    // the new Document. Native isolates inherit the process default at entry.
    page.set_script_execution_disabled_async(load_inputs.script_execution_disabled)
        .await
        .context("failed to apply page script execution override")?;
    page.set_bypass_content_security_policy_async(load_inputs.bypass_content_security_policy)
        .await
        .context("failed to apply page CSP bypass override")?;
    page.set_emulated_media_async(&load_inputs.emulated_media)
        .await
        .context("failed to apply page emulated media")?;
    page.set_viewport_surface_async(load_inputs.viewport_surface)
        .await
        .context("failed to apply page viewport surface")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        BackgroundNavigationEarlyResult, decode_data_url_body, decode_data_url_response,
        decode_text_html_data_url, decoded_data_url_navigation_response,
        inline_html_navigation_source,
    };
    use serde_json::json;

    #[tokio::test]
    async fn shared_body_cancellation_keeps_a_typed_cause_for_both_consumers() {
        let (completion_tx, completion_rx) = tokio::sync::oneshot::channel();
        let error = anyhow::Error::new(moli_fetch::FetchCancelled)
            .context("failed to read page body from stream");
        let navigation_error = super::complete_body_capture(Err(error), completion_tx)
            .expect_err("cancelled body capture must fail navigation");
        let renderer_error = completion_rx.await.unwrap().unwrap_err();
        for error in [navigation_error, renderer_error] {
            let error = error.context("consumer context");
            assert!(moli_fetch::is_fetch_cancelled(&error));
            assert!(error.root_cause().is::<moli_fetch::FetchCancelled>());
        }
    }

    #[tokio::test]
    async fn streaming_body_failure_preserves_source_for_renderer_and_navigation() {
        let (chunks_tx, chunks_rx) = tokio::sync::mpsc::unbounded_channel();
        chunks_tx.send(b"partial body".to_vec()).unwrap();
        drop(chunks_tx);
        let (finish_tx, finish_rx) = tokio::sync::oneshot::channel();
        finish_tx
            .send(Err(anyhow::Error::new(std::io::Error::new(
                std::io::ErrorKind::ConnectionReset,
                "typed body transport failure",
            ))
            .context("transport completion failed")))
            .unwrap();
        let response = moli_fetch::StreamingRawResponse::new(
            url::Url::parse("https://example.test/document").unwrap(),
            200,
            Vec::new(),
            None,
            Vec::new(),
            false,
            Vec::new(),
            chunks_rx,
            moli_fetch::FetchCancelHandle::new(),
            finish_rx,
        );
        let (body_tx, mut body_rx) = tokio::sync::mpsc::channel(1);
        let (completion_tx, completion_rx) = tokio::sync::oneshot::channel();
        let task = super::spawn_streaming_body_capture(response, None, body_tx, completion_tx);
        assert_eq!(body_rx.recv().await.unwrap(), b"partial body");
        assert!(body_rx.recv().await.is_none());
        let navigation_error = super::ResponseCommitBodyCapture {
            task,
            captured_body: None,
        }
        .resolve()
        .await
        .expect_err("partial response must fail navigation capture");
        let renderer_error = completion_rx
            .await
            .unwrap()
            .expect_err("renderer must receive the transport failure");
        for error in [&navigation_error, &renderer_error] {
            let cause = error
                .root_cause()
                .downcast_ref::<std::io::Error>()
                .expect("shared body failure must retain the typed I/O cause");
            assert_eq!(cause.kind(), std::io::ErrorKind::ConnectionReset);
            assert!(format!("{error:#}").contains("transport completion failed"));
            assert!(format!("{error:#}").contains("failed to read page body from stream"));
        }
        assert!(std::ptr::eq(
            navigation_error.root_cause(),
            renderer_error.root_cause()
        ));
    }

    #[tokio::test]
    async fn cancelled_body_capture_retains_join_error() {
        let task = tokio::spawn(std::future::pending::<anyhow::Result<super::CapturedBody>>());
        task.abort();
        let error = super::ResponseCommitBodyCapture {
            task,
            captured_body: None,
        }
        .resolve()
        .await
        .expect_err("cancelled capture must fail");
        assert!(
            error
                .downcast_ref::<tokio::task::JoinError>()
                .expect("capture must preserve the task failure type")
                .is_cancelled()
        );
        assert!(format!("{error:#}").contains("main document body capture task failed"));
    }

    #[test]
    fn decode_text_html_data_url_uses_data_url_processor() {
        assert_eq!(
            decode_text_html_data_url("data:text/html,%3Cmain%3Edecoded%3C/main%3E")
                .expect("text/html data url")
                .expect("decoded body"),
            "<main>decoded</main>"
        );
        assert_eq!(
            decode_text_html_data_url(
                "data:text/html;charset=utf-8;base64,PHRpdGxlPmI2NDwvdGl0bGU+"
            )
            .expect("text/html data url")
            .expect("decoded body"),
            "<title>b64</title>"
        );
        assert_eq!(
            decode_text_html_data_url("data:text/html,<style>#x{display:flex}</style>")
                .expect("legacy raw text/html data url")
                .expect("decoded body"),
            "<style>#x{display:flex}</style>"
        );
        assert!(decode_text_html_data_url("data:text/plain,plain").is_none());
    }

    #[test]
    fn inline_html_data_url_navigation_response_reports_content_type() {
        let source = inline_html_navigation_source("data:text/html,<main>hello</main>")
            .expect("inline html data url")
            .expect("navigation source");

        assert_eq!(source.html, "<main>hello</main>");
        assert_eq!(
            source.response_headers,
            vec![("Content-Type".to_owned(), b"text/html".to_vec())]
        );
    }

    #[test]
    fn decode_data_url_body_handles_plain_and_base64_payloads() {
        assert_eq!(
            decode_data_url_body("data:,hello%20world#fragment")
                .expect("data url")
                .expect("decoded body"),
            b"hello world"
        );
        assert_eq!(
            decode_data_url_body("data:application/octet-stream;base64,AP9h")
                .expect("data url")
                .expect("decoded body"),
            vec![0, 255, b'a']
        );
    }

    #[test]
    fn decode_data_url_response_reports_mime_type() {
        let plain = decode_data_url_response("data:,hello%20world")
            .expect("data url")
            .expect("decoded body");
        assert_eq!(plain.content_type, "text/plain;charset=US-ASCII");
        assert_eq!(plain.body, b"hello world");

        let binary = decode_data_url_response("data:application/octet-stream;base64,AP9h")
            .expect("data url")
            .expect("decoded body");
        assert_eq!(binary.content_type, "application/octet-stream");
        assert_eq!(binary.body, vec![0, 255, b'a']);
    }

    #[test]
    fn decoded_data_url_navigation_response_builds_synthetic_raw_response() {
        let navigation_response =
            decoded_data_url_navigation_response("data:image/png;base64,AP9h")
                .expect("data url")
                .expect("navigation response");

        assert_eq!(
            navigation_response.requested_url.as_str(),
            "data:image/png;base64,AP9h"
        );
        assert_eq!(navigation_response.response.status, 200);
        assert_eq!(
            navigation_response.response.headers,
            vec![("Content-Type".to_owned(), b"image/png".to_vec())]
        );
        assert_eq!(navigation_response.response.body_bytes(), &[0, 255, b'a']);
        assert!(navigation_response.response.request_cookie_report.is_none());
        assert!(navigation_response.response.cookie_set_reports.is_empty());
        assert!(!navigation_response.response.redirected);
        assert!(navigation_response.response.redirect_chain.is_empty());
    }

    #[test]
    fn background_navigation_early_result_emits_typed_command_response() {
        let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel();
        let early_result = BackgroundNavigationEarlyResult::new(
            sender,
            42,
            Some("SID-nav".to_owned()),
            json!({ "frameId": "FRAME-1", "loaderId": "LOADER-1" }),
        );

        assert!(early_result.emit());
        let event = receiver
            .try_recv()
            .expect("early navigation result should be sent");

        assert_eq!(event.protocol_message_id(), Some(42));
        assert!(
            event.protocol_message().is_none(),
            "early Page.navigate result should stay as a typed command response until wire projection"
        );
        assert_eq!(
            event.into_protocol_message(),
            json!({
                "id": 42,
                "result": { "frameId": "FRAME-1", "loaderId": "LOADER-1" },
                "sessionId": "SID-nav",
            })
        );
    }
}

