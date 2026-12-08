use anyhow::{Result, anyhow};
use moli_cookie_jar::{StoredCookieQueryReport, advance_cookie_request_context};

use super::*;
use crate::{
    wreq_runtime::{WreqCompletedResponse, WreqRuntimeEvent},
    wreq_transport::WreqResponseHead,
};

impl RuntimeOwner {
    pub(super) fn finish_wreq_completion(
        &self,
        state: &mut OwnerState,
        completion: WreqCompletion,
    ) {
        match completion.event {
            WreqRuntimeEvent::Buffered(result) => {
                let Some(ActiveWreqTransferContext::Buffered(context)) =
                    state.wreq_pending.remove(&completion.id)
                else {
                    return;
                };
                state.active_transfers = state.active_transfers.saturating_sub(1);
                self.finish_wreq_buffered(state, context, result);
            }
            WreqRuntimeEvent::StreamingHeaders(Ok(head)) => {
                let result = match state.wreq_pending.get_mut(&completion.id) {
                    Some(ActiveWreqTransferContext::Streaming { easy, .. }) => {
                        feed_wreq_headers(easy, head)
                    }
                    Some(ActiveWreqTransferContext::StreamingRaw { easy, .. }) => {
                        feed_wreq_headers(easy, head)
                    }
                    _ => return,
                };
                if let Err(error) = result {
                    self.finish_wreq_streaming(state, completion.id, Err(error));
                }
            }
            WreqRuntimeEvent::StreamingHeaders(Err(error)) => {
                self.finish_wreq_streaming(state, completion.id, Err(error));
            }
            WreqRuntimeEvent::StreamingChunk(chunk) => {
                let result = match state.wreq_pending.get_mut(&completion.id) {
                    Some(ActiveWreqTransferContext::Streaming { easy, .. })
                    | Some(ActiveWreqTransferContext::StreamingRaw { easy, .. }) => {
                        feed_wreq_chunk(easy, &chunk)
                    }
                    _ => return,
                };
                if let Err(error) = result {
                    self.finish_wreq_streaming(state, completion.id, Err(error));
                }
            }
            WreqRuntimeEvent::StreamingFinished(result) => {
                self.finish_wreq_streaming(state, completion.id, result);
            }
        }
    }

    fn finish_wreq_streaming(&self, state: &mut OwnerState, id: u64, result: Result<()>) {
        let Some(context) = state.wreq_pending.remove(&id) else {
            return;
        };
        state.active_transfers = state.active_transfers.saturating_sub(1);
        match context {
            ActiveWreqTransferContext::Streaming { mut context, easy } => {
                let response_started = easy
                    .get_ref()
                    .streaming()
                    .is_some_and(StreamingResponseCollector::started);
                if response_started && !context.job.cancel_handle.is_cancelled() && let (Some(attempt), Err(error)) = (&context.job.request.page_http_attempt, &result) { attempt.report(error, true); }
                if !response_started
                    && let Err(error) = &result
                    && !context.job.cancel_handle.is_cancelled()
                    && should_retry_wreq_http2_failure_over_http1(
                        &context.job.request,
                        context.job.http_version,
                        error,
                    )
                {
                    context.job.http_version = RequestHttpVersion::Http1Only;
                    context.job.easy = Some(easy);
                    self.start_streaming_job_or_reply(state, context.job);
                    return;
                }
                if !response_started
                    && let Err(error) = &result
                    && !context.job.cancel_handle.is_cancelled()
                    && let Some(upgraded_url) = empty_http_navigation_https_upgrade_url(
                        &context.job.request,
                        &context.job.current_url,
                        context.job.empty_http_https_upgrade_attempted,
                        error,
                    )
                {
                    context.job.current_cookie_context = advance_cookie_request_context(
                        context.job.current_cookie_context,
                        &context.job.request.url,
                        &upgraded_url,
                    );
                    context.job.request.redirect_chain.push(https_upgrade_redirect_info(
                        context.job.current_url.clone(),
                        upgraded_url.clone(),
                        context.request_cookie_report.clone(),
                    ));
                    context.job.current_url = upgraded_url;
                    context.job.origin_key = origin_key_for_url(&context.job.current_url);
                    context.job.empty_http_https_upgrade_attempted = true;
                    context.job.http_version = RequestHttpVersion::PreferHttp2;
                    context.job.easy = Some(easy);
                    self.start_streaming_job_or_reply(state, context.job);
                    return;
                }
                self.finish_streaming_transfer(state, Some(easy), result, context);
            }
            ActiveWreqTransferContext::StreamingRaw { mut context, easy } => {
                let response_started = easy
                    .get_ref()
                    .raw_streaming()
                    .is_some_and(RawStreamingResponseCollector::started);
                if response_started && !context.job.cancel_handle.is_cancelled() && let (Some(attempt), Err(error)) = (&context.job.request.page_http_attempt, &result) { attempt.report(error, true); }
                if !response_started
                    && let Err(error) = &result
                    && !context.job.cancel_handle.is_cancelled()
                    && should_retry_wreq_http2_failure_over_http1(
                        &context.job.request,
                        context.job.http_version,
                        error,
                    )
                {
                    context.job.http_version = RequestHttpVersion::Http1Only;
                    context.job.easy = Some(easy);
                    self.start_raw_streaming_job_or_reply(state, context.job);
                    return;
                }
                if !response_started
                    && let Err(error) = &result
                    && !context.job.cancel_handle.is_cancelled()
                    && let Some(upgraded_url) = empty_http_navigation_https_upgrade_url(
                        &context.job.request,
                        &context.job.current_url,
                        context.job.empty_http_https_upgrade_attempted,
                        error,
                    )
                {
                    context.job.current_cookie_context = advance_cookie_request_context(
                        context.job.current_cookie_context,
                        &context.job.request.url,
                        &upgraded_url,
                    );
                    context.job.request.redirect_chain.push(https_upgrade_redirect_info(
                        context.job.current_url.clone(),
                        upgraded_url.clone(),
                        context.request_cookie_report.clone(),
                    ));
                    context.job.current_url = upgraded_url;
                    context.job.origin_key = origin_key_for_url(&context.job.current_url);
                    context.job.empty_http_https_upgrade_attempted = true;
                    context.job.http_version = RequestHttpVersion::PreferHttp2;
                    context.job.easy = Some(easy);
                    self.start_raw_streaming_job_or_reply(state, context.job);
                    return;
                }
                self.finish_raw_streaming_transfer(state, Some(easy), result, context);
            }
            ActiveWreqTransferContext::Buffered(context) => {
                send_response(
                    context.job.response_tx,
                    Err(anyhow!("wreq streaming event received for buffered request")),
                );
            }
        }
    }

    fn finish_wreq_buffered(
        &self,
        state: &mut OwnerState,
        context: ActiveBufferedTransferContext,
        result: Result<WreqCompletedResponse>,
    ) {
        let ActiveBufferedTransferContext {
            mut job,
            request_cookie_report,
            request_extra_info,
            response_policy,
        } = context;
        if self.shutdown_requested.load(Ordering::SeqCst) || job.cancel_handle.is_cancelled() {
            send_response(
                job.response_tx,
                Err(anyhow::Error::new(crate::FetchCancelled)
                    .context("fetch runtime wreq request cancelled during shutdown")),
            );
            return;
        }
        let completed = match result {
            Ok(completed) => completed,
            Err(error) => {
                if !job.cancel_handle.is_cancelled()
                    && should_retry_wreq_http2_failure_over_http1(
                        &job.request,
                        job.http_version,
                        &error,
                    )
                {
                    job.http_version = RequestHttpVersion::Http1Only;
                    self.start_job_or_reply(state, job);
                    return;
                }
                if !job.cancel_handle.is_cancelled()
                    && let Some(upgraded_url) = empty_http_navigation_https_upgrade_url(
                        &job.request,
                        &job.current_url,
                        job.empty_http_https_upgrade_attempted,
                        &error,
                    )
                {
                    job.current_cookie_context = advance_cookie_request_context(
                        job.current_cookie_context,
                        &job.request.url,
                        &upgraded_url,
                    );
                    job.request.redirect_chain.push(https_upgrade_redirect_info(
                        job.current_url.clone(),
                        upgraded_url.clone(),
                        request_cookie_report,
                    ));
                    job.current_url = upgraded_url;
                    job.origin_key = origin_key_for_url(&job.current_url);
                    job.empty_http_https_upgrade_attempted = true;
                    job.http_version = RequestHttpVersion::PreferHttp2;
                    self.start_job_or_reply(state, job);
                    return;
                }
                send_response(job.response_tx, Err(error));
                return;
            }
        };
        record_wreq_observation(
            &job.request,
            request_cookie_report.as_ref(),
            &completed,
        );
        let mut response = match raw_response_from_wreq(completed) {
            Ok(response) => response,
            Err(error) => {
                send_response(job.response_tx, Err(error));
                return;
            }
        };
        log_request_completion(
            &job.request.method,
            &job.current_url,
            &response.final_url,
            response.status,
        );
        let cookie_set_reports = if job.request.allows_credentials_for_url(&response.final_url) {
            match store_response_cookies(
                &self.cookie_store,
                &response.final_url,
                &response.headers,
                &job.current_cookie_context,
            ) {
                Ok(reports) => reports,
                Err(error) => {
                    send_response(job.response_tx, Err(error));
                    return;
                }
            }
        } else {
            Vec::new()
        };
        if response_policy.observe_response(&response.final_url, &response.headers)
            == ClientHintResponseAction::RestartNavigation
        {
            let Some(request_extra_info) = request_extra_info.clone() else {
                send_response(
                    job.response_tx,
                    Err(anyhow!("Critical-CH restart missing request metadata")),
                );
                return;
            };
            job.request
                .redirect_chain
                .push(critical_client_hint_restart_redirect_info(
                    response.final_url.clone(),
                    network_response_extra_info(
                        request_extra_info,
                        response.status,
                        response.headers.clone(),
                        cookie_set_reports,
                    ),
                ));
            self.start_job_or_reply(state, job);
            return;
        }

        response.request_cookie_report = request_cookie_report;
        response.cookie_set_reports = cookie_set_reports;
        response = response.with_network_request_extra_info(request_extra_info.clone());
        let next_url = match next_followed_redirect_url_from_parts(
            &job.request,
            &response.final_url,
            response.status,
            &response.headers,
            job.redirect_count,
        ) {
            Ok(next_url) => next_url,
            Err(error) => {
                send_response(job.response_tx, Err(error));
                return;
            }
        };
        if let Some(next_url) = next_url
            && job.request.follow_redirects
        {
            let redirect_has_extra_info = request_extra_info.is_some();
            job.request.redirect_chain.push(RedirectInfo {
                source: crate::RedirectSource::Network,
                from_url: response.final_url.clone(),
                to_url: next_url.clone(),
                status: response.status,
                headers: response.headers.clone(),
                network_extra_info_available: redirect_has_extra_info,
                request_extra_info: None,
                response_extra_info: request_extra_info.map(|request_extra_info| {
                    network_response_extra_info(
                        request_extra_info,
                        response.status,
                        response.headers.clone(),
                        response.cookie_set_reports.clone(),
                    )
                }),
                redirect_has_extra_info,
                request_cookie_report: None,
                cookie_set_reports: response.cookie_set_reports.clone(),
                from_cache: response.from_cache,
                negotiated_http_version: response.negotiated_http_version,
            });
            job.current_cookie_context = advance_cookie_request_context(
                job.current_cookie_context,
                &job.request.url,
                &next_url,
            );
            job.request.apply_redirect_status(response.status);
            job.current_url = next_url;
            job.origin_key = origin_key_for_url(&job.current_url);
            job.redirect_count += 1;
            job.http_version = RequestHttpVersion::PreferHttp2;
            self.start_job_or_reply(state, job);
            return;
        }

        response.redirected = !job.request.redirect_chain.is_empty();
        response.redirect_chain = job.request.redirect_chain;
        send_response(
            job.response_tx,
            Ok(CompletedBufferedResponse::Raw(response)),
        );
    }
}

fn feed_wreq_headers(
    easy: &mut curl::easy::Easy2<FetchTransferHandler>,
    head: WreqResponseHead,
) -> Result<()> {
    let handler = easy.get_mut();
    let status_line = format!(
        "{} {} {}\r\n",
        wreq_version_text(head.version),
        head.status,
        http_status_reason(head.status),
    );
    handler.header(status_line.as_bytes());
    for (name, value) in head.headers.iter() {
        let mut line = Vec::with_capacity(name.as_str().len() + value.len() + 4);
        line.extend_from_slice(name.as_str().as_bytes());
        line.extend_from_slice(b": ");
        line.extend_from_slice(value.as_bytes());
        line.extend_from_slice(b"\r\n");
        handler.header(&line);
    }
    handler.header(b"\r\n");
    Ok(())
}

fn feed_wreq_chunk(easy: &mut curl::easy::Easy2<FetchTransferHandler>, chunk: &[u8]) -> Result<()> {
    let written = easy
        .get_mut()
        .write(chunk)
        .map_err(|error| anyhow!("wreq response body callback failed: {error:?}"))?;
    if written != chunk.len() {
        return Err(anyhow!("wreq response body callback accepted only {written} of {} bytes", chunk.len()));
    }
    Ok(())
}

fn raw_response_from_wreq(completed: WreqCompletedResponse) -> Result<RawResponse> {
    let headers = completed
        .headers
        .iter()
        .map(|(name, value)| (name.as_str().to_owned(), value.as_bytes().to_vec()))
        .collect::<Vec<_>>();
    Ok(RawResponse::from_head_and_body(
        ResponseHead {
            final_url: completed.url,
            status: completed.status,
            headers,
            request_cookie_report: None,
            cookie_set_reports: Vec::new(),
            redirected: false,
            redirect_chain: Vec::new(),
            from_cache: false,
            negotiated_http_version: negotiated_http_version(completed.version),
        },
        completed.body,
    ))
}

fn record_wreq_observation(
    request: &Request,
    cookie_report: Option<&StoredCookieQueryReport>,
    completed: &WreqCompletedResponse,
) {
    let Some(recorder) = request.network_observation_recorder() else {
        return;
    };
    recorder.set_current_request_cookie_report(cookie_report.cloned());
    recorder.record_response_header_line(
        format!(
            "{} {} {}\r\n",
            wreq_version_text(completed.version),
            completed.status,
            http_status_reason(completed.status),
        )
        .as_bytes(),
    );
    for (name, value) in completed.headers.iter() {
        let mut line = Vec::with_capacity(name.as_str().len() + value.len() + 4);
        line.extend_from_slice(name.as_str().as_bytes());
        line.extend_from_slice(b": ");
        line.extend_from_slice(value.as_bytes());
        line.extend_from_slice(b"\r\n");
        recorder.record_response_header_line(&line);
    }
    recorder.record_response_header_line(b"\r\n");
}

pub(super) fn record_wreq_request_headers(
    request: &Request,
    cookie_report: Option<&StoredCookieQueryReport>,
    headers: &crate::RequestHeaders,
) {
    let Some(recorder) = request.network_observation_recorder() else {
        return;
    };
    recorder.set_current_request_cookie_report(cookie_report.cloned());
    recorder.record_request_headers(
        headers
            .iter()
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect(),
    );
}

fn negotiated_http_version(version: wreq::Version) -> Option<NegotiatedHttpVersion> {
    match version {
        wreq::Version::HTTP_09 => Some(NegotiatedHttpVersion::Http09),
        wreq::Version::HTTP_10 => Some(NegotiatedHttpVersion::Http10),
        wreq::Version::HTTP_11 => Some(NegotiatedHttpVersion::Http11),
        wreq::Version::HTTP_2 => Some(NegotiatedHttpVersion::Http2),
        wreq::Version::HTTP_3 => Some(NegotiatedHttpVersion::Http3),
        _ => None,
    }
}

fn wreq_version_text(version: wreq::Version) -> &'static str {
    match version {
        wreq::Version::HTTP_09 => "HTTP/0.9",
        wreq::Version::HTTP_10 => "HTTP/1.0",
        wreq::Version::HTTP_11 => "HTTP/1.1",
        wreq::Version::HTTP_2 => "HTTP/2",
        wreq::Version::HTTP_3 => "HTTP/3",
        _ => "HTTP/1.1",
    }
}

fn http_status_reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        303 => "See Other",
        307 => "Temporary Redirect",
        308 => "Permanent Redirect",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "",
    }
}

pub(super) fn should_retry_wreq_http2_failure_over_http1(
    request: &Request,
    http_version: RequestHttpVersion,
    error: &anyhow::Error,
) -> bool {
    request.page_http_attempt.is_none() && http_version == RequestHttpVersion::PreferHttp2
        && (request.method.eq_ignore_ascii_case("GET")
            || request.method.eq_ignore_ascii_case("HEAD"))
        && error.chain().any(|cause| {
            cause.downcast_ref::<http2::Error>().is_some()
        })
}

pub(super) fn empty_http_navigation_https_upgrade_url(
    request: &Request,
    current_url: &Url,
    already_attempted: bool,
    error: &anyhow::Error,
) -> Option<Url> {
    if request.page_http_attempt.is_some() || already_attempted
        || !request.is_top_level_navigation_request()
        || !(request.method.eq_ignore_ascii_case("GET")
            || request.method.eq_ignore_ascii_case("HEAD"))
        || current_url.scheme() != "http"
        || !error.chain().any(|cause| {
            cause.downcast_ref::<curl::Error>().is_some_and(curl::Error::is_got_nothing)
                || cause
                    .downcast_ref::<wreq_proto::Error>()
                    .is_some_and(wreq_proto::Error::is_incomplete_message)
        })
    {
        return None;
    }

    let Host::Domain(domain) = current_url.host()? else {
        return None;
    };
    let domain = domain.trim_end_matches('.').to_ascii_lowercase();
    if !domain.contains('.') || is_special_use_domain_for_https_upgrade(&domain) {
        return None;
    }

    let had_explicit_http_port = current_url.port() == Some(80);
    let mut upgraded_url = current_url.clone();
    upgraded_url.set_scheme("https").ok()?;
    if had_explicit_http_port {
        upgraded_url.set_port(None).ok()?;
    }
    Some(upgraded_url)
}

fn is_special_use_domain_for_https_upgrade(domain: &str) -> bool {
    // ICANN resolution 2024.07.29.06 permanently reserves .internal for
    // private-use applications, where an implicit HTTPS retry is undesirable.
    [
        "localhost",
        "test",
        "invalid",
        "example",
        "local",
        "internal",
    ]
    .into_iter()
    .any(|suffix| domain == suffix || domain.ends_with(&format!(".{suffix}")))
}

