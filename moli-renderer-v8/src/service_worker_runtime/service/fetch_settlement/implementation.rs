use super::*;
use crate::service_worker_runtime::{
    ServiceWorkerDirectFetchResponse, ServiceWorkerFetchRequest, ServiceWorkerRequestDestination,
    service_worker_fetch_request_metadata,
};
use crate::types::{
    AsyncSubresourceFetchEvent, AsyncSubresourceFetchResponseFilter,
    AsyncSubresourceStreamingChunk, AsyncSubresourceStreamingFinished,
    AsyncSubresourceStreamingStarted,
};

const MAX_SERVICE_WORKER_SYNTHETIC_REDIRECTS: usize = 20;

fn is_redirect_status(status: u16) -> bool {
    matches!(status, 301 | 302 | 303 | 307 | 308)
}

fn service_worker_redirect_target(
    job: &ServiceWorkerFetchJob,
    response: &ServiceWorkerFetchResponse,
) -> Result<Option<Url>, String> {
    if !is_redirect_status(response.status) {
        return Ok(None);
    }
    let Some(location) = response
        .headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("location"))
        .map(|(_, value)| moli_fetch::decode_header_value(value))
    else {
        return Ok(None);
    };
    if job.request.redirect_count() >= MAX_SERVICE_WORKER_SYNTHETIC_REDIRECTS {
        return Err(format!(
            "redirect limit exceeded for {}",
            response.final_url.as_ref().unwrap_or(&job.request.url)
        ));
    }
    if let Ok(url) = Url::parse(&location) {
        return Ok(Some(url));
    }
    let Some(base_url) = response.final_url.as_ref() else {
        return Err(format!(
            "failed to resolve redirect location `{location}` for a generated response without a response URL"
        ));
    };
    base_url.join(&location).map(Some).map_err(|error| {
        format!("failed to resolve redirect location `{location}` from {base_url}: {error}")
    })
}

fn fetch_request_for_job(job: &ServiceWorkerFetchJob) -> ServiceWorkerFetchRequest {
    ServiceWorkerFetchRequest {
        client_id: job.client_id,
        resulting_client_id: job.resulting_client_id,
        url: job.request.url.clone(),
        method: job.request.method.clone(),
        headers: job.request.request_headers.to_byte_strings(),
        body: job.request.body.clone(),
        destination: job.destination,
        request_mode: job.request.request_mode,
        credentials_mode: job.request.credentials_mode,
        redirect_mode: job.request.redirect_mode,
        priority: job.request.priority_hints.fetch_priority,
        is_reload: job.is_reload,
        metadata: job.metadata.clone(),
    }
}

pub(super) fn service_worker_network_fallback_request_for_job(
    job: &ServiceWorkerFetchJob,
) -> moli_fetch::Request {
    let mut request = job
        .request
        .clone()
        .with_browser_request_metadata(service_worker_fetch_browser_metadata(
            job.network_context.resource_type,
        ))
        .with_subframe_context(job.network_context.frame_id.is_some());
    if service_worker_fetch_is_navigation_request(job) {
        let initiator_url = request.cookie_context.initiator_url.clone();
        request = request.with_redirect_mode(moli_fetch::RequestRedirectMode::Follow);
        request = if job.network_context.frame_id.is_some() {
            request.with_subframe_navigation_cookie_context()
        } else {
            request.with_top_level_navigation_cookie_context()
        };
        if let Some(initiator_url) = initiator_url {
            request = request.with_initiator_url(&initiator_url);
        }
    }
    if job.network_context.resource_type == crate::types::SubresourceResourceType::EventSource {
        request = request
            .with_cache_mode(moli_fetch::RequestCacheMode::NoStore)
            .without_request_timeout();
    }
    request
}

fn service_worker_fetch_stream_response_head(
    job: &ServiceWorkerFetchJob,
    response_head: &MaterializedServiceWorkerFetchResponseHead,
) -> moli_fetch::ResponseHead {
    moli_fetch::ResponseHead {
        final_url: response_head
            .final_url
            .clone()
            .unwrap_or_else(|| job.request.url.clone()),
        status: response_head.status,
        headers: response_head.headers.clone(),
        request_cookie_report: job.request_cookie_report.clone(),
        cookie_set_reports: Vec::new(),
        redirected: response_head.redirected || !job.request.redirect_chain().is_empty(),
        redirect_chain: job.request.redirect_chain().to_vec(),
        from_cache: false,
        negotiated_http_version: None,
    }
}

fn service_worker_fetch_can_forward_stream(
    job: &ServiceWorkerFetchJob,
    response_head: &MaterializedServiceWorkerFetchResponseHead,
) -> Result<bool, String> {
    let final_url = response_head.final_url.as_ref().unwrap_or(&job.request.url);
    validate_service_worker_fetch_response_head_security_policy(
        job,
        final_url,
        &response_head.headers,
    )?;
    Ok(job.direct_completion_tx.is_none()
        && !matches!(
            job.network_context.resource_type,
            crate::types::SubresourceResourceType::Audio
                | crate::types::SubresourceResourceType::Font
                | crate::types::SubresourceResourceType::Image
                | crate::types::SubresourceResourceType::Media
                | crate::types::SubresourceResourceType::TextTrack
                | crate::types::SubresourceResourceType::Video
        )
        && !is_redirect_status(response_head.status)
        && matches!(response_head.response_type.as_str(), "default" | "basic")
        && !service_worker_fetch_response_requires_body_security_policy(job))
}

fn apply_service_worker_synthetic_redirect(
    job: &mut ServiceWorkerFetchJob,
    response: ServiceWorkerFetchResponse,
    next_url: Url,
) -> Result<(), String> {
    let from_url = response
        .final_url
        .unwrap_or_else(|| job.request.url.clone());
    job.request
        .follow_redirect(moli_fetch::RedirectInfo {
            source: moli_fetch::RedirectSource::ServiceWorker,
            from_url,
            to_url: next_url.clone(),
            status: response.status,
            headers: response.headers,
            network_extra_info_available: false,
            request_extra_info: None,
            response_extra_info: None,
            redirect_has_extra_info: false,
            request_cookie_report: job.request_cookie_report.take(),
            cookie_set_reports: Vec::new(),
            from_cache: false,
            negotiated_http_version: None,
        })
        .map_err(|error| error.to_string())?;
    job.cors_preflight_request_headers = job.request.request_headers.to_byte_strings();
    Ok(())
}

impl ServiceWorkerRuntimeService {
    pub(crate) async fn fetch_main_resource_for_worker_client(
        &self,
        client_id: ServiceWorkerClientId,
        request: &moli_fetch::Request,
        request_client: &ResourceRequestClient,
        resource_task_runner: crate::network::RendererResourceTaskRunner,
        destination: ServiceWorkerRequestDestination,
        cancel_handle: moli_fetch::FetchCancelHandle,
    ) -> Result<Option<crate::protocol_types::NavigationResponse>, String> {
        if !matches!(request.url.scheme(), "http" | "https") {
            return Ok(None);
        }
        if self
            .matching_controller_for_client_fetch(client_id, &request.url)
            .is_none()
        {
            return Ok(None);
        }

        let completion_tx =
            crate::page_task_queue::RendererResourceCompletionSender::direct_completion_only();
        let (direct_completion_tx, direct_completion_rx) = tokio::sync::oneshot::channel();
        let dispatch = ServiceWorkerFetchDispatch {
            internal_id: 0,
            request: ServiceWorkerFetchRequest {
                client_id,
                resulting_client_id: Some(client_id),
                url: request.url.clone(),
                method: request.method.clone(),
                headers: request.request_headers.to_byte_strings(),
                body: request.body.clone(),
                destination,
                request_mode: request.request_mode,
                credentials_mode: request.credentials_mode,
                redirect_mode: request.redirect_mode,
                priority: request.priority_hints.fetch_priority,
                is_reload: false,
                metadata: service_worker_fetch_request_metadata(request),
            },
            cors_preflight_request_headers: Vec::new(),
            request_cookie_report: None,
            network_context: crate::types::AsyncSubresourceNetworkContext {
                frame_id: None,
                request_origin: request
                    .browser_origin()
                    .map_err(|error| error.to_string())?
                    .clone(),
                document_url: request.url.clone(),
                resource_type: crate::types::SubresourceResourceType::Script,
                policy_context: Default::default(),
            },
            completion_tx,
            request_client: request_client.clone(),
            resource_task_runner,
            cancel_handle,
            direct_completion_tx: Some(direct_completion_tx),
        };

        if !self.dispatch_controlled_fetch(dispatch) {
            return Ok(None);
        }

        match direct_completion_rx.await {
            Ok(ServiceWorkerDirectFetchResult::Fallback) => Ok(None),
            Ok(ServiceWorkerDirectFetchResult::Response(response)) => Ok(Some(*response.response)),
            Ok(ServiceWorkerDirectFetchResult::Failure(message)) => Err(message),
            Err(_) => Err(
                "service worker worker main resource fetch completion channel closed".to_owned(),
            ),
        }
    }

    pub(super) fn dispatch_fetch_fallback(&self, mut job: ServiceWorkerFetchJob) {
        job.cancel_pending_navigation_preload();
        if let Some(completion_tx) = job.direct_completion_tx.take() {
            if job.request.redirect_count() != 0 {
                self.dispatch_direct_fetch_network_fallback(job, completion_tx);
                return;
            }
            let _ = completion_tx.send(ServiceWorkerDirectFetchResult::Fallback);
            return;
        }
        let request_client = job.request_client.clone();
        let request = service_worker_network_fallback_request_for_job(&job);
        crate::network_host::spawn_async_subresource_fetch(
            job.resource_task_runner.clone(),
            job.completion_tx,
            request_client,
            request,
            Some(job.cancel_handle),
            job.cors_preflight_request_headers,
            job.internal_id,
            job.network_context,
            job.request.url,
            job.request.method,
            job.request.request_headers.clone(),
            request_body_text(&job.request.body),
        );
    }

    fn dispatch_direct_fetch_network_fallback(
        &self,
        job: ServiceWorkerFetchJob,
        completion_tx: tokio::sync::oneshot::Sender<ServiceWorkerDirectFetchResult>,
    ) {
        let request_client = job.request_client.clone();
        let request = service_worker_network_fallback_request_for_job(&job);
        let cancel_handle = job.cancel_handle.clone();
        let request_origin = match request.browser_origin() {
            Ok(origin) => origin.clone(),
            Err(error) => {
                let _ =
                    completion_tx.send(ServiceWorkerDirectFetchResult::Failure(error.to_string()));
                return;
            }
        };
        let request_mode = job.request.request_mode;
        let credentials_mode = job.request.credentials_mode;
        job.resource_task_runner.spawn(async move {
            let result = match request_client
                .fetch_raw_stream_with_cancel(request, cancel_handle)
                .await
            {
                Ok(response) => response.into_materialized_raw_response().await,
                Err(error) => Err(error),
            };
            let result = match result {
                Ok(response) => {
                    let head = response.head();
                    // This is a network response after a synthetic redirect,
                    // not a worker-produced readable Response. Authorize CORS
                    // before the direct consumer can trust an absent filter.
                    if request_mode == moli_fetch::RequestMode::Cors
                        && let Err(message) = crate::network_host::validate_cors_response_chain(
                            &request_origin,
                            &head,
                            credentials_mode,
                        )
                    {
                        let _ =
                            completion_tx.send(ServiceWorkerDirectFetchResult::Failure(message));
                        return;
                    }
                    let response_filter = crate::network_host::network_response_filter(
                        &request_origin,
                        &head,
                        request_mode,
                    );
                    let body = response.clone_body_bytes();
                    let navigation_response =
                        crate::protocol_types::NavigationResponse::from_head_and_body(
                            head,
                            String::from_utf8_lossy(&body).into_owned(),
                            body,
                        );
                    ServiceWorkerDirectFetchResult::Response(ServiceWorkerDirectFetchResponse {
                        response: Box::new(navigation_response),
                        response_filter,
                    })
                }
                Err(error) => ServiceWorkerDirectFetchResult::Failure(error.to_string()),
            };
            let _ = completion_tx.send(result);
        });
    }

    pub(super) fn finish_fetch_stream_started(&self, started: ServiceWorkerFetchStreamStarted) {
        let stream_rejection = {
            let state = self.inner.state.lock();
            state
                .pending_fetch_jobs
                .get(&started.event_id)
                .and_then(|job| {
                    if !job.is_bound_to_owner(&started.owner) {
                        return None;
                    }
                    service_worker_fetch_can_forward_stream(job, &started.response_head).err()
                })
        };
        if let Some(message) = stream_rejection {
            self.reject_fetch_stream_started(started, message);
            return;
        }

        let Some((completion_tx, streaming_started)) = ({
            let mut state = self.inner.state.lock();
            let Some(job) = state.pending_fetch_jobs.get_mut(&started.event_id) else {
                return;
            };
            if !job.is_bound_to_owner(&started.owner) {
                return;
            }
            match service_worker_fetch_can_forward_stream(job, &started.response_head) {
                Ok(true) => {}
                Ok(false) => {
                    return;
                }
                Err(_) => {
                    return;
                }
            }
            job.streaming_body_source_id = Some(started.body_source_id);
            Some((
                job.completion_tx.clone(),
                AsyncSubresourceFetchEvent::StreamingStarted(Box::new(
                    AsyncSubresourceStreamingStarted {
                        skip_fetch_security_validation: true,
                        response_filter: service_worker_response_type_filter(
                            &started.response_head.response_type,
                        ),
                        internal_id: job.internal_id,
                        request_url: job.request.url.clone(),
                        request_method: job.request.method.clone(),
                        request_headers: job.request.request_headers.clone(),
                        request_body: request_body_text(&job.request.body),
                        body_source_id: started.body_source_id,
                        network_request_headers: None,
                        head: service_worker_fetch_stream_response_head(
                            job,
                            &started.response_head,
                        ),
                    },
                )),
            ))
        }) else {
            return;
        };
        let _ = completion_tx.send_async_subresource_event(streaming_started);
    }

    fn reject_fetch_stream_started(
        &self,
        started: ServiceWorkerFetchStreamStarted,
        message: String,
    ) {
        let rejected = {
            let mut state = self.inner.state.lock();
            {
                let Some(version) = state.versions.get(&started.owner.version_id()) else {
                    return;
                };
                if &version.run != started.owner.run_identity() {
                    return;
                }
            }
            let Some(job) = state.pending_fetch_jobs.remove(&started.event_id) else {
                return;
            };
            if !job.is_bound_to_owner(&started.owner) {
                return;
            }
            let stream_cancel = state.versions.get(&job.version_id()).and_then(|version| {
                if version.run_owner() != *job.owner() {
                    return None;
                }
                let ServiceWorkerVersionRunningState::Running { host } = &version.running_state
                else {
                    return None;
                };
                (host.run_owner() == *job.owner()).then_some((
                    host.clone(),
                    started.event_id,
                    started.body_source_id,
                ))
            });
            if let Some(version) = state.versions.get_mut(&started.owner.version_id()) {
                version.in_flight_event_count = version.in_flight_event_count.saturating_sub(1);
            }
            job.cancel_handle.cancel();
            let unregistration_progress = self.unregistration_progress_for_version_if_ready_locked(
                &mut state,
                started.owner.version_id(),
            );
            let activation_progress = if unregistration_progress.is_empty() {
                self.activation_progress_for_active_version_if_ready_locked(
                    &mut state,
                    started.owner.version_id(),
                )
            } else {
                Vec::new()
            };
            let idle_timeout =
                self.maybe_schedule_idle_timeout_locked(&mut state, started.owner.version_id());
            let mut lifecycle_progress = unregistration_progress;
            lifecycle_progress.extend(activation_progress);
            Some((job, idle_timeout, lifecycle_progress, stream_cancel))
        };
        let Some((job, idle_timeout, lifecycle_progress, stream_cancel)) = rejected else {
            return;
        };
        if let Some((host, event_id, body_source_id)) = stream_cancel {
            host.cancel_fetch_stream(event_id, body_source_id);
        }
        let result = ServiceWorkerFetchResult::Failure(message.clone());
        let diagnostic =
            super::event_completion::service_worker_fetch_diagnostic_from_job_result(&job, &result);
        self.enqueue_target_fetch_diagnostic(
            started.owner.version_id(),
            started.owner.cloned_run_identity(),
            diagnostic,
        );
        for progress in lifecycle_progress {
            self.run_lifecycle_progress(progress);
        }
        if let Some(idle_timeout) = idle_timeout {
            self.schedule_idle_timeout(idle_timeout);
        }
        self.complete_fetch_with_failure(job, message);
    }

    pub(super) fn finish_fetch_stream_chunk(&self, chunk: ServiceWorkerFetchStreamChunk) {
        let Some(completion_tx) = ({
            let state = self.inner.state.lock();
            state
                .pending_fetch_jobs
                .get(&chunk.event_id)
                .and_then(|job| {
                    (job.streaming_body_source_id == Some(chunk.body_source_id))
                        .then(|| job.completion_tx.clone())
                })
        }) else {
            return;
        };
        let _ = completion_tx.send_async_subresource_event(
            AsyncSubresourceFetchEvent::StreamingChunk(AsyncSubresourceStreamingChunk {
                body_source_id: chunk.body_source_id,
                bytes: chunk.bytes,
            }),
        );
    }

    pub(super) fn complete_fetch_with_service_worker_response(
        &self,
        mut job: ServiceWorkerFetchJob,
        response: ServiceWorkerFetchResponse,
    ) {
        job.cancel_pending_navigation_preload();
        if is_redirect_status(response.status)
            && response.response_type == "opaqueredirect"
            && service_worker_fetch_is_navigation_request(&job)
        {
            match service_worker_redirect_target(&job, &response) {
                Ok(Some(next_url)) => {
                    if let Err(error) =
                        apply_service_worker_synthetic_redirect(&mut job, response, next_url)
                    {
                        self.complete_fetch_with_failure(job, error);
                        return;
                    }
                    let request = fetch_request_for_job(&job);
                    if let Err(job) = self.dispatch_controlled_fetch_job(job, request) {
                        self.dispatch_fetch_fallback(*job);
                    }
                    return;
                }
                Ok(None) => {}
                Err(error) => {
                    self.complete_fetch_with_network_failure(
                        job,
                        error,
                        crate::network_host::FAILED_ERROR_TEXT.to_owned(),
                    );
                    return;
                }
            }
        }
        if is_redirect_status(response.status)
            && job.request.redirect_mode != moli_fetch::RequestRedirectMode::Manual
        {
            match service_worker_redirect_target(&job, &response) {
                Ok(Some(next_url)) => match job.request.redirect_mode {
                    moli_fetch::RequestRedirectMode::Error => {
                        self.complete_fetch_with_network_failure(
                            job,
                            format!(
                                "FetchEvent.respondWith rejected a redirect Response for a request whose redirect mode is error: {next_url}"
                            ),
                            crate::network_host::FAILED_ERROR_TEXT.to_owned(),
                        );
                        return;
                    }
                    moli_fetch::RequestRedirectMode::Manual => {}
                    moli_fetch::RequestRedirectMode::Follow => {
                        if let Err(error) =
                            apply_service_worker_synthetic_redirect(&mut job, response, next_url)
                        {
                            self.complete_fetch_with_failure(job, error);
                            return;
                        }
                        let request = fetch_request_for_job(&job);
                        if let Err(job) = self.dispatch_controlled_fetch_job(job, request) {
                            self.dispatch_fetch_fallback(*job);
                        }
                        return;
                    }
                },
                Ok(None) => {}
                Err(error) => {
                    self.complete_fetch_with_network_failure(
                        job,
                        error,
                        crate::network_host::FAILED_ERROR_TEXT.to_owned(),
                    );
                    return;
                }
            }
        }
        if let Some(message) = service_worker_fetch_response_rejection(&job, &response) {
            self.complete_fetch_with_network_failure(
                job,
                message,
                crate::network_host::FAILED_ERROR_TEXT.to_owned(),
            );
            return;
        }
        let final_url = response
            .final_url
            .clone()
            .unwrap_or_else(|| job.request.url.clone());
        if let Err(message) =
            validate_service_worker_fetch_response_security_policy(&job, &response, &final_url)
        {
            self.complete_fetch_with_failure(job, message);
            return;
        }
        let response_filter = service_worker_fetch_response_filter(&response);
        let navigation_response = crate::protocol_types::NavigationResponse::from_head_and_body(
            moli_fetch::ResponseHead {
                final_url,
                status: response.status,
                headers: response.headers,
                request_cookie_report: job.request_cookie_report,
                cookie_set_reports: Vec::new(),
                redirected: response.redirected || !job.request.redirect_chain().is_empty(),
                redirect_chain: job.request.redirect_chain().to_vec(),
                from_cache: false,
                negotiated_http_version: None,
            },
            String::from_utf8_lossy(&response.body).into_owned(),
            response.body,
        );
        if let Some(completion_tx) = job.direct_completion_tx.take() {
            let _ = completion_tx.send(ServiceWorkerDirectFetchResult::Response(
                ServiceWorkerDirectFetchResponse {
                    response: Box::new(navigation_response),
                    response_filter,
                },
            ));
            return;
        }
        if let Some(body_source_id) = job.streaming_body_source_id.take() {
            let _ = job.completion_tx.send_async_subresource_event(
                AsyncSubresourceFetchEvent::StreamingFinished(AsyncSubresourceStreamingFinished {
                    internal_id: job.internal_id,
                    body_source_id,
                    result: Ok(()),
                }),
            );
            return;
        }
        let _ = job
            .completion_tx
            .send_async_subresource(AsyncSubresourceFetchCompletion {
                internal_id: job.internal_id,
                request_url: job.request.url,
                request_method: job.request.method,
                request_headers: job.request.request_headers.clone(),
                request_body: request_body_text(&job.request.body),
                response_status_text: Some(response.status_text),
                skip_fetch_security_validation: true,
                response_filter,
                network_error_text: None,
                result: Ok(navigation_response).into(),
            });
    }

    pub(super) fn complete_fetch_with_failure(&self, job: ServiceWorkerFetchJob, message: String) {
        self.complete_fetch_with_failure_inner(job, message, None);
    }

    fn complete_fetch_with_network_failure(
        &self,
        job: ServiceWorkerFetchJob,
        message: String,
        network_error_text: String,
    ) {
        self.complete_fetch_with_failure_inner(job, message, Some(network_error_text));
    }

    fn complete_fetch_with_failure_inner(
        &self,
        mut job: ServiceWorkerFetchJob,
        message: String,
        mut network_error_text: Option<String>,
    ) {
        job.cancel_pending_navigation_preload();
        if network_error_text.is_none() {
            network_error_text = service_worker_fetch_failure_network_error_text(&message);
        }
        if let Some(completion_tx) = job.direct_completion_tx.take() {
            let _ = completion_tx.send(ServiceWorkerDirectFetchResult::Failure(message));
            return;
        }
        if let Some(body_source_id) = job.streaming_body_source_id.take() {
            let _ = job.completion_tx.send_async_subresource_event(
                AsyncSubresourceFetchEvent::StreamingFinished(AsyncSubresourceStreamingFinished {
                    internal_id: job.internal_id,
                    body_source_id,
                    result: Err(message),
                }),
            );
            return;
        }
        let _ = job
            .completion_tx
            .send_async_subresource(AsyncSubresourceFetchCompletion {
                internal_id: job.internal_id,
                request_url: job.request.url,
                request_method: job.request.method,
                request_headers: job.request.request_headers.clone(),
                request_body: request_body_text(&job.request.body),
                response_status_text: None,
                skip_fetch_security_validation: false,
                response_filter: None,
                network_error_text,
                result: Err(message).into(),
            });
    }
}

fn service_worker_fetch_failure_network_error_text(message: &str) -> Option<String> {
    if matches_service_worker_respond_with_fetch_failure(message) {
        Some(crate::network_host::FAILED_ERROR_TEXT.to_owned())
    } else {
        None
    }
}

fn matches_service_worker_respond_with_fetch_failure(message: &str) -> bool {
    message.starts_with("FetchEvent.respondWith promise rejected:")
        || message == "FetchEvent.respondWith failed to attach promise reactions"
        || message == "FetchEvent.respondWith failed to attach response body reactions"
        || message.starts_with("FetchEvent.respondWith failed to materialize Response body:")
        || message.starts_with("FetchEvent.respondWith rejected ")
        || message.starts_with("FetchEvent.respondWith requires ")
        || message == "FetchEvent.respondWith Response has an invalid URL."
        || message == "FetchEvent.respondWith failed to materialize Response body bytes."
        || message == "FetchEvent.respondWith ReadableStream body chunks must be Uint8Array."
        || message.starts_with("failed to resolve redirect location `")
}

fn service_worker_fetch_browser_metadata(
    resource_type: crate::types::SubresourceResourceType,
) -> moli_fetch::BrowserRequestMetadata {
    match resource_type {
        crate::types::SubresourceResourceType::Audio => moli_fetch::BrowserRequestMetadata::Audio,
        crate::types::SubresourceResourceType::Image => moli_fetch::BrowserRequestMetadata::Image,
        crate::types::SubresourceResourceType::Font => moli_fetch::BrowserRequestMetadata::Font,
        crate::types::SubresourceResourceType::TextTrack => {
            moli_fetch::BrowserRequestMetadata::TextTrack
        }
        crate::types::SubresourceResourceType::Video => moli_fetch::BrowserRequestMetadata::Video,
        crate::types::SubresourceResourceType::EventSource => {
            moli_fetch::BrowserRequestMetadata::EventSource
        }
        crate::types::SubresourceResourceType::Manifest => {
            moli_fetch::BrowserRequestMetadata::Manifest
        }
        crate::types::SubresourceResourceType::Xhr => moli_fetch::BrowserRequestMetadata::Xhr,
        crate::types::SubresourceResourceType::Script => moli_fetch::BrowserRequestMetadata::Script,
        _ => moli_fetch::BrowserRequestMetadata::Fetch,
    }
}

fn service_worker_fetch_is_navigation_request(job: &ServiceWorkerFetchJob) -> bool {
    matches!(
        job.destination,
        ServiceWorkerRequestDestination::Document | ServiceWorkerRequestDestination::Iframe
    )
}

fn validate_service_worker_fetch_response_security_policy(
    job: &ServiceWorkerFetchJob,
    response: &ServiceWorkerFetchResponse,
    final_url: &Url,
) -> Result<(), String> {
    validate_service_worker_fetch_response_body_security_policy(job, response, final_url)?;
    validate_service_worker_fetch_response_head_security_policy(job, final_url, &response.headers)
}

fn service_worker_fetch_response_requires_body_security_policy(
    job: &ServiceWorkerFetchJob,
) -> bool {
    job.request.request_mode == moli_fetch::RequestMode::NoCors
        && matches!(
            job.network_context.resource_type,
            crate::types::SubresourceResourceType::Fetch
                | crate::types::SubresourceResourceType::Xhr
        )
}

fn validate_service_worker_fetch_response_body_security_policy(
    job: &ServiceWorkerFetchJob,
    response: &ServiceWorkerFetchResponse,
    final_url: &Url,
) -> Result<(), String> {
    if job.request.request_mode != moli_fetch::RequestMode::NoCors
        || !matches!(
            job.network_context.resource_type,
            crate::types::SubresourceResourceType::Fetch
                | crate::types::SubresourceResourceType::Xhr
        )
    {
        return Ok(());
    }

    validate_service_worker_fetch_response_head_security_policy(job, final_url, &response.headers)?;
    crate::network_host::validate_opaque_response_blocking_with_body(
        job.request
            .browser_origin()
            .map_err(|error| error.to_string())?,
        final_url,
        &response.headers,
        &response.body,
    )
}

fn validate_service_worker_fetch_response_head_security_policy(
    job: &ServiceWorkerFetchJob,
    final_url: &Url,
    headers: &[(String, Vec<u8>)],
) -> Result<(), String> {
    if job.request.request_mode != moli_fetch::RequestMode::NoCors
        || matches!(
            job.network_context.resource_type,
            crate::types::SubresourceResourceType::WebSocket
        )
    {
        return Ok(());
    }

    let origin = job
        .request
        .browser_origin()
        .map_err(|error| error.to_string())?;
    crate::network_host::validate_cross_origin_resource_policy(origin, final_url, headers)?;
    crate::network_host::validate_cross_origin_embedder_and_document_isolation_policy(
        origin,
        final_url,
        headers,
        job.request.request_mode,
        job.request.credentials_mode,
        job.network_context
            .policy_context
            .cross_origin_embedder_policy,
        job.network_context.policy_context.document_isolation_policy,
    )
}

fn service_worker_fetch_response_rejection(
    job: &ServiceWorkerFetchJob,
    response: &ServiceWorkerFetchResponse,
) -> Option<String> {
    match response.response_type.as_str() {
        "error" => {
            return Some("FetchEvent.respondWith rejected an error Response".to_owned());
        }
        "cors" if job.request.request_mode == moli_fetch::RequestMode::SameOrigin => {
            return Some(
                "FetchEvent.respondWith rejected a cors Response for a same-origin request"
                    .to_owned(),
            );
        }
        "opaque" => {
            if let Some(message) =
                crate::service_worker_runtime::service_worker_opaque_response_rejection(
                    job.request.request_mode,
                    job.destination,
                )
            {
                return Some(message);
            }
        }
        "opaqueredirect"
            if job.request.redirect_mode != moli_fetch::RequestRedirectMode::Manual =>
        {
            return Some(
                "FetchEvent.respondWith rejected an opaqueredirect Response for a request whose redirect mode is not manual"
                    .to_owned(),
            );
        }
        _ => {}
    }
    if response.redirected && job.request.redirect_mode != moli_fetch::RequestRedirectMode::Follow {
        return Some(
            "FetchEvent.respondWith rejected a redirected Response for a request whose redirect mode is not follow"
                .to_owned(),
        );
    }
    None
}

fn service_worker_fetch_response_filter(
    response: &ServiceWorkerFetchResponse,
) -> Option<AsyncSubresourceFetchResponseFilter> {
    if is_redirect_status(response.status)
        && !matches!(response.response_type.as_str(), "opaque" | "opaqueredirect")
    {
        Some(AsyncSubresourceFetchResponseFilter::OpaqueRedirect)
    } else {
        service_worker_response_type_filter(&response.response_type)
    }
}

fn service_worker_response_type_filter(
    response_type: &str,
) -> Option<AsyncSubresourceFetchResponseFilter> {
    match response_type {
        "basic" => Some(AsyncSubresourceFetchResponseFilter::Basic),
        "cors" => Some(AsyncSubresourceFetchResponseFilter::Cors),
        "opaque" => Some(AsyncSubresourceFetchResponseFilter::Opaque),
        "opaqueredirect" => Some(AsyncSubresourceFetchResponseFilter::OpaqueRedirect),
        _ => None,
    }
}
