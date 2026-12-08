impl BackgroundNavigationLoadJob {
    fn emit_early_result_for_successful_document(
        early_result: &mut Option<BackgroundNavigationEarlyResult>,
        navigation: &anyhow::Result<NavigationLoadOutcome>,
    ) -> bool {
        let is_successful_document = match navigation {
            Ok(NavigationLoadOutcome::ResponseCommitReady(navigation)) => {
                navigation.network_error_page.is_none()
            }
            Ok(NavigationLoadOutcome::Loaded(navigation)) => {
                navigation.network_error_page.is_none()
            }
            _ => false,
        };
        if !is_successful_document {
            return false;
        }
        early_result
            .take()
            .is_some_and(BackgroundNavigationEarlyResult::emit)
    }

    pub(crate) async fn run(
        mut self,
        body_completion_sink: Option<BackgroundNavigationBodyCompletionSink>,
    ) -> (anyhow::Result<NavigationLoadOutcome>, bool) {
        let timing_started = moli_trace::cdp_nav_timing_enabled().then(std::time::Instant::now);
        let timing_url = self.raw_url.clone();
        let mut engine = self.engine;
        let mut early_result = self.early_result.take();
        if let Some(resource_runtime) = self.shared_resource_runtime.take()
            && let Err(error) = engine.adopt_registered_resource_runtime(resource_runtime)
        {
            return (Err(error), false);
        }
        let mut early_result_sent = false;
        let navigation = async {
            if let Some(navigation) = load_inline_html_navigation_with_engine_async(
                &mut engine,
                self.page_reservation.clone(),
                &self.load_inputs,
                &self.method,
                &self.raw_url,
                self.request_headers.clone(),
                RendererReplyBoundary::DocumentCommit,
            )
            .await
            {
                early_result_sent =
                    Self::emit_early_result_for_successful_document(&mut early_result, &navigation);
                return navigation;
            }

            if let Some(navigation) = load_data_url_navigation_with_engine_async(
                &mut engine,
                self.page_reservation.clone(),
                &self.load_inputs,
                &self.method,
                &self.raw_url,
                self.request_headers.clone(),
                RendererReplyBoundary::DocumentCommit,
            )
            .await
            {
                early_result_sent =
                    Self::emit_early_result_for_successful_document(&mut early_result, &navigation);
                return navigation;
            }

            ensure_url_not_blocked_for_load_inputs(&self.load_inputs, &self.raw_url)?;
            if self.load_inputs.network_offline {
                // Emulated offline is a network failure, not a protocol error.
                // Report it like any other transport failure: commit a
                // browser-owned error page so Page.navigate resolves with an
                // `errorText` and the target stays responsive (Chromium
                // reports net::ERR_INTERNET_DISCONNECTED here).
                let requested_url = Url::parse(&self.raw_url)
                    .with_context(|| format!("failed to parse request url `{}`", self.raw_url))?;
                tracing::debug!(
                    url = %self.raw_url,
                    network_error_text = NavigationNetworkErrorKind::InternetDisconnected.error_text(),
                    "main document blocked by emulated offline conditions"
                );
                return prepare_network_error_page_navigation_with_engine_async(
                    &mut engine,
                    self.page_reservation,
                    &self.load_inputs,
                    requested_url,
                    self.method,
                    self.request_headers,
                    NavigationNetworkErrorKind::InternetDisconnected.error_text().to_owned(),
                    RendererReplyBoundary::DocumentCommit,
                )
                .await;
            }

            let requested_url = Url::parse(&self.raw_url)
                .with_context(|| format!("failed to parse request url `{}`", self.raw_url))?;
            let resource_storage = self.load_inputs.resource_storage_handles();
            let navigation_response = engine
                .fetch_navigation_streaming_raw_response_bytes_with_storage_async(
                    resource_storage.into_navigation_storage(),
                    self.load_inputs.navigation_initiator_url.as_ref(),
                    self.load_inputs.browser_navigation_kind,
                    self.load_inputs.infer_navigation_referrer,
                    self.load_inputs.navigation_request_metadata.clone(),
                    self.load_inputs.navigation_request_origin.clone(),
                    &self.method,
                    &self.raw_url,
                    self.body,
                    self.request_headers.clone(),
                    None,
                    self.cancellation.clone(),
                )
                .await;
            let navigation_response = match navigation_response {
                Ok(response) => response,
                Err(error) => {
                    if let Some(failure) = error.downcast_ref::<NetworkFetchFailureContext>() {
                        let unreachable_url = failure
                            .request_context()
                            .map(|request_context| request_context.current_url().clone())
                            .unwrap_or_else(|| requested_url.clone());
                        if let Some(request_context) = failure.request_context() {
                            self.body_progress_source.emit_failed_request_progress(
                                request_context.request_method(),
                                request_context
                                    .request_body()
                                    .and_then(|body| std::str::from_utf8(body).ok()),
                                &request_context.request_headers().to_byte_strings(),
                                request_context.redirect_chain(),
                                failure.observation_journal(),
                            );
                        } else {
                            self.body_progress_source
                                .emit_failed_initial_request_extra_info(
                                    failure.observation_journal(),
                                );
                        }
                        if moli_fetch::is_fetch_cancelled(&error) {
                            return Err(error);
                        }
                        tracing::debug!(
                            url = %self.raw_url,
                            error = ?error,
                            network_error_text = failure.network_error_text(),
                            "main document transport failed before response metadata"
                        );
                        return prepare_network_error_page_navigation_with_engine_async(
                            &mut engine,
                            self.page_reservation,
                            &self.load_inputs,
                            unreachable_url,
                            self.method,
                            self.request_headers,
                            failure.network_error_text().to_owned(),
                            RendererReplyBoundary::DocumentCommit,
                        )
                        .await;
                    }
                    return Err(error.context(format!("failed to fetch page `{}`", self.raw_url)));
                }
            };
            let (response, network_observation_journal) = navigation_response
                .fetch_result
                .into_parts_with_observation_journal();
            let reserved_service_worker_client = navigation_response.reserved_service_worker_client;
            let document_fetch_context_seed = navigation_response.document_fetch_context_seed;
            let defer_early_result_for_http_error_body =
                response_status_may_use_http_error_page(response.status);
            if !super::downloads::response_headers_indicate_download(&response.headers)
                && !defer_early_result_for_http_error_body
                && !response_status_has_no_content(response.status)
                && let Some(early_result) = early_result.take()
            {
                early_result_sent = early_result.emit();
            }
            let navigation = build_navigation_from_streaming_raw_response_with_engine_async(
                &mut engine,
                self.page_reservation,
                &self.load_inputs,
                requested_url,
                self.method,
                self.request_headers,
                response,
                network_observation_journal,
                None,
                Vec::new(),
                self.body_progress_source,
                body_completion_sink,
                reserved_service_worker_client,
                CommittedDocumentResourceSource::Navigation(Box::new(document_fetch_context_seed)),
                RendererReplyBoundary::DocumentCommit,
            )
            .await;
            if defer_early_result_for_http_error_body {
                early_result_sent =
                    Self::emit_early_result_for_successful_document(&mut early_result, &navigation);
            }
            navigation
        }
        .await;
        if let Some(started) = timing_started {
            tracing::info!(
                target: "moli_cdp_nav_timing",
                url = %timing_url,
                stage = "background_navigation_job_done",
                elapsed_ms = started.elapsed().as_millis(),
            );
        }
        (navigation, early_result_sent)
    }
}

impl BackgroundStreamingResponseNavigationLoadJob {
    pub(crate) async fn run(
        mut self,
        body_completion_sink: Option<BackgroundNavigationBodyCompletionSink>,
    ) -> anyhow::Result<NavigationLoadOutcome> {
        let mut engine = self.engine;
        if let Some(resource_runtime) = self.shared_resource_runtime.take()
            && let Err(error) = engine.adopt_registered_resource_runtime(resource_runtime)
        {
            return Err(error);
        }
        build_navigation_from_streaming_raw_response_with_engine_async(
            &mut engine,
            self.page_reservation,
            &self.load_inputs,
            self.requested_url,
            self.request_method,
            self.request_headers,
            self.response,
            self.network_observation_journal,
            self.response_code,
            self.response_headers_override,
            self.body_progress_source,
            body_completion_sink,
            None,
            CommittedDocumentResourceSource::Synthetic,
            RendererReplyBoundary::DocumentCommit,
        )
        .await
    }
}

#[cfg(test)]
pub(crate) fn decode_data_url_body(raw_url: &str) -> Option<anyhow::Result<Vec<u8>>> {
    decode_data_url_response(raw_url).map(|result| result.map(|response| response.body))
}

pub(crate) struct DecodedDataUrlResponse {
    pub content_type: String,
    pub body: Vec<u8>,
}

struct DecodedDataUrlNavigationResponse {
    requested_url: Url,
    response: RawResponse,
}

struct InlineHtmlNavigationSource {
    document_url: Url,
    html: String,
    response_headers: Vec<(String, Vec<u8>)>,
}

pub(crate) fn decode_data_url_response(
    raw_url: &str,
) -> Option<anyhow::Result<DecodedDataUrlResponse>> {
    let data_url = DataUrl::process(raw_url).ok()?;
    let content_type = data_url.mime_type().to_string();
    Some(
        data_url
            .decode_to_vec()
            .map(|(body, _fragment)| DecodedDataUrlResponse { content_type, body })
            .context("failed to decode data url body"),
    )
}

fn decoded_data_url_navigation_response(
    raw_url: &str,
) -> Option<anyhow::Result<DecodedDataUrlNavigationResponse>> {
    let decoded = decode_data_url_response(raw_url)?;
    Some(decoded.and_then(|decoded| {
        let requested_url = Url::parse(raw_url).context("failed to parse data url")?;
        let response = RawResponse::from_head_and_body(
            ResponseHead {
                final_url: requested_url.clone(),
                status: 200,
                headers: vec![(
                    "Content-Type".to_owned(),
                    moli_fetch::header_value_from_byte_string(&decoded.content_type)
                        .expect("serialized MIME types contain ByteStrings"),
                )],
                request_cookie_report: None,
                cookie_set_reports: Vec::new(),
                redirected: false,
                redirect_chain: Vec::new(),
                from_cache: false,
                negotiated_http_version: None,
            },
            decoded.body,
        );
        Ok(DecodedDataUrlNavigationResponse {
            requested_url,
            response,
        })
    }))
}

pub(crate) fn decode_text_html_data_url(raw_url: &str) -> Option<anyhow::Result<String>> {
    if let Some(payload) = raw_url.strip_prefix("data:text/html,")
        && payload.contains('#')
    {
        // CDP/Page tests and callers historically pass raw inline HTML here.
        // Preserve unescaped fragment markers inside that legacy HTML payload.
        return Some(Ok(payload.to_owned()));
    }

    let data_url = DataUrl::process(raw_url).ok()?;
    if !data_url.mime_type().matches("text", "html") {
        return None;
    }
    Some(
        data_url
            .decode_to_vec()
            .context("failed to decode text/html data url body")
            .and_then(|(body, _fragment)| {
                String::from_utf8(body).context("failed to decode text/html data url text")
            }),
    )
}

fn inline_html_navigation_source(
    raw_url: &str,
) -> Option<anyhow::Result<InlineHtmlNavigationSource>> {
    if Url::parse(raw_url).is_ok_and(|url| moli_url::is_about_blank(&url)) {
        return Some(
            Url::parse(raw_url)
                .map(|document_url| InlineHtmlNavigationSource {
                    document_url,
                    html: ABOUT_BLANK_DOCUMENT_HTML.to_owned(),
                    response_headers: vec![("content-type".into(), "text/html".into())],
                })
                .context("failed to parse about:blank url"),
        );
    }

    let html = decode_text_html_data_url(raw_url)?;
    Some(html.and_then(|html| {
        let content_type = DataUrl::process(raw_url)
            .ok()
            .map(|data_url| data_url.mime_type().to_string())
            .unwrap_or_else(|| "text/html".to_owned());
        Url::parse(raw_url)
            .map(|document_url| InlineHtmlNavigationSource {
                document_url,
                html,
                response_headers: vec![(
                    "Content-Type".into(),
                    moli_fetch::header_value_from_byte_string(&content_type)
                        .expect("serialized MIME types contain ByteStrings"),
                )],
            })
            .context("failed to parse data url")
    }))
}

async fn load_inline_html_navigation_with_engine_async(
    engine: &mut NavigationEngine,
    page_reservation: RendererDocumentPreparationTarget,
    load_inputs: &TargetNavigationLoadInputs,
    method: &str,
    raw_url: &str,
    request_headers: moli_fetch::RequestHeaders,
    reply_boundary: RendererReplyBoundary,
) -> Option<anyhow::Result<NavigationLoadOutcome>> {
    let source = inline_html_navigation_source(raw_url)?;
    Some(
        async {
            let InlineHtmlNavigationSource {
                document_url,
                html,
                response_headers,
            } = source?;
            let head = ResponseHead {
                final_url: document_url.clone(),
                status: 200,
                headers: response_headers,
                request_cookie_report: None,
                cookie_set_reports: Vec::new(),
                redirected: false,
                redirect_chain: Vec::new(),
                from_cache: false,
                negotiated_http_version: None,
            };
            prepare_navigation_from_captured_raw_response_with_engine_async(
                engine,
                page_reservation,
                load_inputs,
                document_url,
                method.to_owned(),
                request_headers,
                head,
                CapturedBody::from_string(html),
                MainDocumentBodyProgressSource::default(),
                NetworkObservationJournal::default(),
                None,
                true,
                reply_boundary,
            )
            .await
            .map(NavigationLoadOutcome::response_commit_ready)
        }
        .await,
    )
}

async fn load_data_url_navigation_with_engine_async(
    engine: &mut NavigationEngine,
    page_reservation: RendererDocumentPreparationTarget,
    load_inputs: &TargetNavigationLoadInputs,
    method: &str,
    raw_url: &str,
    request_headers: moli_fetch::RequestHeaders,
    reply_boundary: RendererReplyBoundary,
) -> Option<anyhow::Result<NavigationLoadOutcome>> {
    let source = decoded_data_url_navigation_response(raw_url)?;
    Some(
        async {
            let DecodedDataUrlNavigationResponse {
                requested_url,
                response,
            } = source?;
            let head = response.head();
            let body = CapturedBody::from_bytes(response.clone_body_bytes());
            prepare_navigation_from_captured_raw_response_with_engine_async(
                engine,
                page_reservation,
                load_inputs,
                requested_url,
                method.to_owned(),
                request_headers,
                head,
                body,
                MainDocumentBodyProgressSource::default(),
                NetworkObservationJournal::default(),
                None,
                false,
                reply_boundary,
            )
            .await
            .map(NavigationLoadOutcome::response_commit_ready)
        }
        .await,
    )
}

async fn build_navigation_from_streaming_raw_response_with_engine_async(
    engine: &mut NavigationEngine,
    page_reservation: RendererDocumentPreparationTarget,
    load_inputs: &TargetNavigationLoadInputs,
    requested_url: Url,
    request_method: String,
    request_headers: moli_fetch::RequestHeaders,
    mut response: StreamingRawResponse,
    network_observation_journal: NetworkObservationJournal,
    response_code: Option<u16>,
    response_headers_override: Vec<(String, Vec<u8>)>,
    body_progress_source: MainDocumentBodyProgressSource,
    body_completion_sink: Option<BackgroundNavigationBodyCompletionSink>,
    reserved_service_worker_client: Option<moli_core::runtime::RendererReservedServiceWorkerClient>,
    resource_source: CommittedDocumentResourceSource,
    reply_boundary: RendererReplyBoundary,
) -> anyhow::Result<NavigationLoadOutcome> {
    let timing_enabled = moli_trace::cdp_nav_timing_enabled();
    let timing_started = std::time::Instant::now();
    let response_start_millis = moli_time::monotonic_timestamp_seconds() * 1_000.0;
    let network_extra_info_available = !network_observation_journal.is_empty();
    let response_status = response_code.unwrap_or(response.status);
    let has_header_override = !response_headers_override.is_empty();
    let response_headers = if has_header_override {
        response_headers_override
    } else {
        response.headers.clone()
    };
    let response_cookie_reports = if has_header_override {
        load_inputs.store_response_cookie_reports(&response.final_url, &response_headers)
    } else {
        response.cookie_set_reports.clone()
    };
    let initial_request_cookie_report = response.request_cookie_report.clone();
    let response_from_cache = response.from_cache;
    let negotiated_http_version = response.negotiated_http_version;
    let final_url = response.final_url.clone();
    let redirect_chain = response
        .redirect_chain
        .clone()
        .into_iter()
        .map(Into::into)
        .collect::<Vec<_>>();
    let network_events = CompletedMainDocumentNetworkEvents::new(
        request_method.clone(),
        request_headers.to_byte_strings(),
        initial_request_cookie_report.clone(),
        response_status,
        response_headers.clone(),
        response_cookie_reports.clone(),
        redirect_chain.clone(),
        network_extra_info_available,
        response_from_cache,
    )
    .with_negotiated_http_version(negotiated_http_version)
    .with_network_observation_journal(network_observation_journal.clone());

    if super::downloads::response_headers_indicate_download(&response_headers) {
        let mut head = response.head();
        head.status = response_status;
        head.headers = response_headers;
        head.cookie_set_reports = response_cookie_reports;
        complete_auxiliary_download_response(load_inputs, head);
        return Ok(NavigationLoadOutcome::download(DownloadNavigation {
            final_url,
            progress_transfer: CompletedDownloadProgressTransfer::new_streaming(
                response,
                network_events,
            ),
        }));
    }

    let (fetch_subresource_interception_enabled, fetch_subresource_interception_resource_type) =
        load_inputs.fetch_subresource_interception;
    body_progress_source.emit_response_metadata(
        &request_method,
        &request_headers.to_byte_strings(),
        initial_request_cookie_report.as_ref(),
        &response.redirect_chain,
        &final_url,
        response_status,
        &response_headers,
        &response_cookie_reports,
        &network_observation_journal,
        network_extra_info_available,
        response_from_cache,
        negotiated_http_version,
    );
    if timing_enabled {
        tracing::info!(
            target: "moli_cdp_nav_timing",
            url = %requested_url,
            stage = "response_metadata_ready",
            elapsed_ms = timing_started.elapsed().as_millis(),
        );
    }
    let body_network_progress_state =
        body_progress_source.body_network_progress_for_completed_events(network_events);
    if response_status_has_no_content(response_status) {
        return Ok(NavigationLoadOutcome::NoContent(Box::new(
            NoContentNavigation {
                final_url,
                network_progress: body_network_progress_state,
            },
        )));
    }
    let body_progress_source_for_body_finish = body_progress_source.clone();
    let initial_body_chunk = if response_status_may_use_http_error_page(response_status) {
        match first_nonempty_response_body_chunk(&mut response).await? {
            Some(chunk) => Some(chunk),
            None => {
                let body =
                    CapturedBody::from_string(http_error_page_html(&final_url, response_status));
                return prepare_browser_owned_error_page_navigation_with_engine_async(
                    engine,
                    page_reservation,
                    load_inputs,
                    final_url,
                    request_method,
                    request_headers,
                    HTTP_RESPONSE_CODE_FAILURE_ERROR_TEXT.to_owned(),
                    body,
                    reply_boundary,
                )
                .await
                .map(NavigationLoadOutcome::response_commit_ready);
            }
        }
    } else {
        None
    };

    // Preserve response bytes until the renderer selects the document encoding,
    // including XML charsets and BOMs.
    let (body_tx, body_rx) = mpsc::channel(EXTERNAL_RAW_BODY_CHANNEL_CAPACITY);
    let (completion_tx, completion_rx) = oneshot::channel();
    let raw_body = moli_core::runtime::ExternalRawDocumentBodyStream::new(body_rx, completion_rx);
    let page_storage = load_inputs.page_storage_handles();
    let main_document_commit = load_inputs
        .main_document_commit_for_final_url(&final_url, None)
        .map(|mut commit| {
            let navigation_start_millis = commit.timestamp * 1_000.0;
            commit.navigation_response_timing = Some(
                moli_core::page::RendererNavigationResponseTiming {
                    response_start_millis: (response_start_millis - navigation_start_millis).max(0.0),
                    response_end_millis: (moli_time::monotonic_timestamp_seconds() * 1_000.0 - navigation_start_millis).max(0.0),
                },
            );
            Arc::new(commit)
        });
    let prepared_future = engine
        .prepare_streaming_raw_page_from_external_body_with_storage_and_inspector_session_restores_async(
            page_reservation,
            page_storage.into_navigation_storage(),
            requested_url.clone(),
            final_url.clone(),
            load_inputs.navigation_initiator_url.clone(),
            response.redirected,
            redirect_chain.len(),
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
            resource_source,
            reserved_service_worker_client,
            main_document_commit.as_deref().cloned(),
        );
    let prepared_future = async {
        prepared_future
            .await
            .context("failed to prepare streaming raw page")
    };
    let auxiliary_document_response =
        load_inputs
            .auxiliary_document_response
            .as_ref()
            .map(|producer| {
                let mut head = response.head();
                head.status = response_status;
                head.headers = response_headers.clone();
                head.cookie_set_reports = response_cookie_reports.clone();
                (producer.clone(), head)
            });
    let body_capture_task =
        spawn_streaming_body_capture(response, initial_body_chunk, body_tx, completion_tx);
    let prepare_await_started = std::time::Instant::now();
    let prepared_page = match prepared_future.await {
        Ok(prepared_page) => prepared_page,
        Err(error) => {
            body_capture_task.abort();
            return Err(error.context(format!("failed to prepare page `{}`", requested_url)));
        }
    };
    if timing_enabled {
        tracing::info!(
            target: "moli_cdp_nav_timing",
            url = %requested_url,
            stage = "response_commit_ready",
            phase_ms = prepare_await_started.elapsed().as_millis(),
            elapsed_ms = timing_started.elapsed().as_millis(),
        );
    }
    Ok(NavigationLoadOutcome::response_commit_ready(
        ResponseCommitReady {
            stable_page_target: load_inputs
                .document_replacement
                .as_ref()
                .map(|replacement| replacement.identity.clone()),
            auxiliary_document_response,
            prepared_page: Some(prepared_page),
            body_capture: Some(ResponseCommitBodyCapture {
                task: body_capture_task,
                captured_body: None,
            }),
            body_completion_sink,
            body_progress_source: body_progress_source_for_body_finish,
            body_network_progress_state: Some(body_network_progress_state),
            synthetic_body: false,
            requested_url,
            final_url,
            request_method,
            request_headers,
            response_status,
            response_headers,
            response_from_cache,
            timing_started: timing_enabled.then_some(timing_started),
            main_document_commit,
            network_error_page: None,
        },
    ))
}


