use super::*;
use moli_fetch::{
    BrowserRequestMetadata, FetchCancelHandle, NetworkFetchResult, RedirectInfo,
    RequestCredentialsMode, RequestMode, RequestRedirectMode, ResponseHead, StreamingRawResponse,
    is_cors_safelisted_method,
};

const MAX_MANUAL_CORS_REDIRECTS: usize = 20;

#[cfg(test)]
pub(crate) async fn fetch_browser_subresource_with_preflight(
    loader: ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
) -> Result<Response, String> {
    fetch_browser_subresource_with_preflight_and_network_metadata(loader, request, cancel_handle)
        .await
        .map(NetworkFetchResult::into_response)
}

pub(crate) async fn fetch_browser_subresource_with_preflight_and_network_metadata(
    loader: ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
) -> Result<NetworkFetchResult<Response>, String> {
    let preflight_request_headers = request.request_headers.to_byte_strings();
    fetch_browser_subresource_with_preflight_headers_and_observer(
        loader,
        request,
        cancel_handle,
        preflight_request_headers,
        None,
    )
    .await
}

pub(crate) async fn fetch_browser_subresource_with_preflight_headers(
    loader: ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
    preflight_request_headers: Vec<(String, String)>,
) -> Result<Response, String> {
    fetch_browser_subresource_with_preflight_headers_and_network_metadata(
        loader,
        request,
        cancel_handle,
        preflight_request_headers,
    )
    .await
    .map(NetworkFetchResult::into_response)
}

pub(crate) async fn fetch_browser_subresource_with_preflight_headers_and_network_metadata(
    loader: ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
    preflight_request_headers: Vec<(String, String)>,
) -> Result<NetworkFetchResult<Response>, String> {
    fetch_browser_subresource_with_preflight_headers_and_observer(
        loader,
        request,
        cancel_handle,
        preflight_request_headers,
        None,
    )
    .await
}

async fn fetch_browser_subresource_with_preflight_headers_and_observer(
    loader: ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
    preflight_request_headers: Vec<(String, String)>,
    preflight_observer: Option<&CorsPreflightNetworkObserver>,
) -> Result<NetworkFetchResult<Response>, String> {
    let integrity = fetch_integrity(&request).map(str::to_owned);
    let (no_cors, origin) = (request.request_mode == RequestMode::NoCors, request.request_origin().cloned());
    let result = fetch_browser_subresource_unchecked(loader, request, cancel_handle, preflight_request_headers, preflight_observer).await?;
    let Some(integrity) = integrity else { return Ok(result) };
    let (response, request_observation) = result.into_parts();
    let opaque = no_cors && origin.is_none_or(|origin| !moli_url::WebOrigin::from_url(&response.final_url).same_origin(&origin));
    if !crate::subresource_integrity::response_matches_subresource_integrity_metadata(response.body_bytes(), Some(&integrity), !opaque) {
        return Err(format!("request `{}` failed its integrity check", response.final_url));
    }
    Ok(NetworkFetchResult::new(response, request_observation))
}

/// 页面为 `fetch()` 指定的 `integrity`；其他资源类型由各自的加载代码校验，返回 `None`。
/// 有值时响应必须先完整缓冲并校验，不能走流式路径。
pub(crate) fn fetch_integrity(request: &Request) -> Option<&str> {
    if !matches!(request.browser_request_metadata(), Some(BrowserRequestMetadata::Fetch)) { return None; }
    request.subresource_request_metadata()?.integrity.as_deref().filter(|integrity| !integrity.trim().is_empty())
}

/// 发送请求并缓冲完整响应；参数同 [`fetch_browser_subresource_with_preflight_headers_and_observer`]，不校验 `integrity`。
async fn fetch_browser_subresource_unchecked(
    loader: ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
    preflight_request_headers: Vec<(String, String)>,
    preflight_observer: Option<&CorsPreflightNetworkObserver>,
) -> Result<NetworkFetchResult<Response>, String> {
    let (request, local) = loader.prepare_browser_resource(request.with_page_network_policy()).await.map_err(format_network_error)?;
    if let Some(response) = local { return Ok(NetworkFetchResult::without_request_observation(response)); }
    if browser_request_needs_manual_preflight_redirects(&request, &preflight_request_headers) {
        return fetch_browser_subresource_with_manual_preflight_redirects(
            loader,
            request,
            cancel_handle,
            preflight_request_headers,
            preflight_observer,
        )
        .await;
    }
    run_cors_preflight_if_needed(
        &loader,
        &request,
        cancel_handle.clone(),
        &preflight_request_headers,
        preflight_observer,
    )
    .await?;
    fetch_once_with_network_metadata(&loader, request, cancel_handle).await
}

pub(crate) fn browser_request_needs_manual_preflight_redirects(
    request: &Request,
    preflight_request_headers: &[(String, String)],
) -> bool {
    matches!(
        request.browser_request_metadata(),
        Some(
            BrowserRequestMetadata::Fetch
                | BrowserRequestMetadata::EventSource
                | BrowserRequestMetadata::JsonModule
                | BrowserRequestMetadata::Manifest
                | BrowserRequestMetadata::StyleModule
                | BrowserRequestMetadata::Xhr,
        )
    ) && request.request_mode == RequestMode::Cors
        && request.cookie_context.initiator_url.is_some()
        && (!is_cors_safelisted_method(&request.method)
            || !moli_fetch::cors_unsafe_request_header_names(preflight_request_headers).is_empty())
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum ManualCorsRedirectTransition {
    FinalResponse,
    ManualResponse { response_url: url::Url },
    FollowedRedirect,
}

struct ManualCorsRedirectState {
    request: Request,
    preflight_request_headers: Vec<(String, String)>,
}

impl ManualCorsRedirectState {
    fn new(request: Request, preflight_request_headers: Vec<(String, String)>) -> Self {
        Self {
            request,
            preflight_request_headers,
        }
    }

    fn request(&self) -> &Request {
        &self.request
    }

    fn preflight_request_headers(&self) -> &[(String, String)] {
        &self.preflight_request_headers
    }

    fn hop_request(&self) -> Request {
        self.request.clone().with_follow_redirects(false)
    }

    async fn run_current_hop_preflight(
        &self,
        loader: &ResourceRequestClient,
        cancel_handle: Option<FetchCancelHandle>,
        preflight_observer: Option<&CorsPreflightNetworkObserver>,
    ) -> Result<(), String> {
        run_cors_preflight_if_needed(
            loader,
            self.request(),
            cancel_handle,
            self.preflight_request_headers(),
            preflight_observer,
        )
        .await
    }

    /// 校验 `head` 后推进请求。手动模式只分类响应，供调用方生成 opaque redirect；CORS 或跟随目标无效时返回错误。
    fn advance(
        &mut self,
        head: ResponseHead,
        network_extra_info_available: bool,
    ) -> Result<ManualCorsRedirectTransition, String> {
        // Keep redirect-mode error precedence aligned with Fetch: an error-mode
        // redirect is rejected before the redirect response is CORS-checked.
        if self.request.redirect_mode == RequestRedirectMode::Error {
            // error 模式只看重定向状态码，不看 Location（上游 c053c08137）：无 Location 的 3xx 也是网络错误。
            if is_redirect_status(head.status) {
                return Err(redirect_mode_error_message(&head.final_url));
            }
            validate_actual_cors_response_head(&self.request, &head)?;
            return Ok(ManualCorsRedirectTransition::FinalResponse);
        }

        validate_actual_cors_response_head(&self.request, &head)?;
        if self.request.redirect_mode == RequestRedirectMode::Manual {
            return Ok(if is_redirect_status(head.status) {
                ManualCorsRedirectTransition::ManualResponse { response_url: head.final_url }
            } else {
                ManualCorsRedirectTransition::FinalResponse
            });
        }
        let Some(next_url) = next_redirect_url(
            &head.final_url,
            head.status,
            &head.headers,
            self.request.redirect_count(),
        )?
        else {
            return Ok(ManualCorsRedirectTransition::FinalResponse);
        };

        let redirect_status = head.status;
        self.request.record_redirect(RedirectInfo {
            source: moli_fetch::RedirectSource::Network,
            from_url: head.final_url,
            to_url: next_url.clone(),
            status: redirect_status,
            headers: head.headers,
            network_extra_info_available,
            request_extra_info: None,
            response_extra_info: None,
            redirect_has_extra_info: network_extra_info_available,
            request_cookie_report: head.request_cookie_report,
            cookie_set_reports: head.cookie_set_reports,
            from_cache: head.from_cache,
            negotiated_http_version: head.negotiated_http_version,
        });
        self.request.apply_redirect_status(redirect_status);
        self.request.url = next_url;
        self.preflight_request_headers = self.request.request_headers.to_byte_strings();
        Ok(ManualCorsRedirectTransition::FollowedRedirect)
    }

    fn into_redirect_chain(self) -> Vec<RedirectInfo> {
        self.request.redirect_chain().to_vec()
    }
}

async fn fetch_browser_subresource_with_manual_preflight_redirects(
    loader: ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
    preflight_request_headers: Vec<(String, String)>,
    preflight_observer: Option<&CorsPreflightNetworkObserver>,
) -> Result<NetworkFetchResult<Response>, String> {
    let mut redirects = ManualCorsRedirectState::new(request.with_page_network_policy(), preflight_request_headers);

    loop {
        let (request, local) = loader.prepare_browser_resource(redirects.hop_request()).await.map_err(format_network_error)?;
        let mut observed = if let Some(response) = local {
            NetworkFetchResult::without_request_observation(response)
        } else {
            redirects.run_current_hop_preflight(&loader, cancel_handle.clone(), preflight_observer).await?;
            fetch_once_with_network_metadata_unvalidated(&loader, request, cancel_handle.clone()).await?
        };
        let network_extra_info_available = observed.request_observation().is_some();
        match redirects.advance(observed.response().head(), network_extra_info_available)? {
            ManualCorsRedirectTransition::FinalResponse => {
                let redirect_chain = redirects.into_redirect_chain();
                observed.response_mut().redirected = !redirect_chain.is_empty();
                observed.response_mut().redirect_chain = redirect_chain;
                return Ok(observed);
            }
            ManualCorsRedirectTransition::ManualResponse { .. } => return Ok(observed),
            ManualCorsRedirectTransition::FollowedRedirect => {}
        }
    }
}

async fn fetch_browser_subresource_raw_stream_with_manual_preflight_redirects(
    loader: &ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
    preflight_request_headers: Vec<(String, String)>,
    preflight_observer: Option<&CorsPreflightNetworkObserver>,
) -> Result<NetworkFetchResult<StreamingRawResponse>, String> {
    let mut redirects = ManualCorsRedirectState::new(request.with_page_network_policy(), preflight_request_headers);

    loop {
        let (request, local) = loader.prepare_browser_resource(redirects.hop_request()).await.map_err(format_network_error)?;
        let mut observed = if let Some(response) = local {
            NetworkFetchResult::without_request_observation(crate::network::streaming_raw_response_from_local_response(response).map_err(format_network_error)?)
        } else {
            redirects.run_current_hop_preflight(loader, cancel_handle.clone(), preflight_observer).await?;
            loader.fetch_raw_stream_with_cancel_and_network_metadata(request, cancel_handle.clone().unwrap_or_default()).await.map_err(format_network_error)?
        };
        let network_extra_info_available = observed.request_observation().is_some();
        let head = observed.response().head();
        match redirects.advance(head, network_extra_info_available)? {
            ManualCorsRedirectTransition::FinalResponse => {
                let redirect_chain = redirects.into_redirect_chain();
                observed.response_mut().redirected = !redirect_chain.is_empty();
                observed.response_mut().redirect_chain = redirect_chain;
                return Ok(observed);
            }
            ManualCorsRedirectTransition::ManualResponse { response_url } => {
                return Err(format!(
                    "manual redirect unexpectedly entered follow-mode streaming from {}",
                    response_url
                ));
            }
            ManualCorsRedirectTransition::FollowedRedirect => {}
        }

        // Redirect bodies are not exposed to Fetch/XHR. Finish this hop before
        // reusing the logical request's cancel handle for the redirected hop;
        // the final non-redirect response remains headers-first and streaming.
        observed
            .response_mut()
            .finish()
            .await
            .map_err(format_network_error)?;
    }
}

fn validate_actual_cors_response_head(
    request: &Request,
    response: &ResponseHead,
) -> Result<(), String> {
    request.validate_cors_response_for_url(&response.final_url, &response.headers)
}

/// 识别 Fetch 支持的重定向状态码 `status`，返回是否为重定向。
fn is_redirect_status(status: u16) -> bool {
    matches!(status, 301 | 302 | 303 | 307 | 308)
}

/// 从响应 `headers` 解析跟随目标。无目标返回 `None`，超出 `redirect_count` 上限或解析失败返回错误。
fn next_redirect_url(
    final_url: &url::Url,
    status: u16,
    headers: &[(String, Vec<u8>)],
    redirect_count: usize,
) -> Result<Option<url::Url>, String> {
    if !is_redirect_status(status) {
        return Ok(None);
    }
    let Some(location) = headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("location"))
        .map(|(_, value)| moli_fetch::decode_header_value(value))
    else {
        return Ok(None);
    };
    if redirect_count >= MAX_MANUAL_CORS_REDIRECTS {
        return Err(format!("redirect limit exceeded for {final_url}"));
    }
    final_url
        .join(&location)
        .or_else(|_| url::Url::parse(&location))
        .map(Some)
        .map_err(|error| {
            format!("failed to resolve redirect location `{location}` from {final_url}: {error}")
        })
}

pub(crate) async fn fetch_browser_subresource_raw_stream_with_preflight_headers_and_network_metadata(
    loader: &ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
    preflight_request_headers: Vec<(String, String)>,
) -> Result<NetworkFetchResult<StreamingRawResponse>, String> {
    fetch_browser_subresource_raw_stream_with_preflight_headers_and_observer(
        loader,
        request,
        cancel_handle,
        preflight_request_headers,
        None,
    )
    .await
}

async fn fetch_browser_subresource_raw_stream_with_preflight_headers_and_observer(
    loader: &ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
    preflight_request_headers: Vec<(String, String)>,
    preflight_observer: Option<&CorsPreflightNetworkObserver>,
) -> Result<NetworkFetchResult<StreamingRawResponse>, String> {
    let (request, local) = loader.prepare_browser_resource(request.with_page_network_policy()).await.map_err(format_network_error)?;
    if let Some(response) = local { return Ok(NetworkFetchResult::without_request_observation(crate::network::streaming_raw_response_from_local_response(response).map_err(format_network_error)?)); }
    // Borrow the loader so its fetch runtime stays alive until the caller drains
    // and finishes the returned StreamingRawResponse.
    run_cors_preflight_if_needed(
        loader,
        &request,
        cancel_handle.clone(),
        &preflight_request_headers,
        preflight_observer,
    )
    .await?;
    let cancel_handle = cancel_handle.unwrap_or_default();
    let redirect_mode = request.redirect_mode;
    let result = loader
        .fetch_raw_stream_with_cancel_and_network_metadata(request, cancel_handle)
        .await
        .map_err(format_network_error)?;
    validate_redirect_mode_response_head(&result.response().head(), redirect_mode)?;
    Ok(result)
}

fn format_network_error(error: anyhow::Error) -> String {
    format!("{error:#}")
}

async fn run_cors_preflight_if_needed(
    loader: &ResourceRequestClient,
    request: &Request,
    cancel_handle: Option<FetchCancelHandle>,
    preflight_request_headers: &[(String, String)],
    preflight_observer: Option<&CorsPreflightNetworkObserver>,
) -> Result<(), String> {
    let request_origin = request
        .browser_origin()
        .map_err(|error| error.to_string())?;
    if request.request_mode == RequestMode::Cors
        && let Some(preflight_headers) = cors_preflight_request_headers(
            request.has_cross_origin_url(&request.url),
            &request.url,
            &request.method,
            preflight_request_headers,
        )
    {
        let observable_preflight_headers = preflight_headers.clone();
        let mut preflight_request = Request::new_browser_bytes(
            "OPTIONS",
            request.url.as_str(),
            None,
            preflight_headers,
            request_origin.clone(),
        )
        .map_err(|error| format!("cors preflight: failed to build request: {error}"))?
        .with_page_network_policy()
        .with_resource_type(request.resource_type)
        // Preflight performs one HTTP exchange; a redirect is a
        // non-ok response, never another OPTIONS request.
        .with_redirect_mode(RequestRedirectMode::Manual)
        .with_credentials_mode(RequestCredentialsMode::SameOrigin)
        .with_redirect_chain(request.redirect_chain().to_vec())
        .with_network_partition_key(request.network_partition_key().map(str::to_owned));
        if let Some(initiator_url) = request.cookie_context.initiator_url.as_ref() {
            preflight_request = preflight_request.with_initiator_url(initiator_url);
        }
        if let Some(metadata) = request.browser_request_metadata() {
            preflight_request = preflight_request.with_browser_request_metadata(metadata);
        } else {
            preflight_request =
                preflight_request.with_browser_request_metadata(BrowserRequestMetadata::Fetch);
        }

        let preflight_response = match fetch_response_head_once(
            loader,
            preflight_request,
            cancel_handle.clone(),
        )
        .await
        {
            Ok(response) => response,
            Err(error) => {
                if let Some(observer) = preflight_observer {
                    observer.send_preflight_failure(
                        request.url.clone(),
                        moli_fetch::RequestHeaders::from_byte_strings(
                            &observable_preflight_headers,
                        )
                        .expect("observed request headers are ByteStrings"),
                        error.clone(),
                    );
                }
                return Err(error);
            }
        };
        if let Some(observer) = preflight_observer {
            observer.send_preflight_success(
                request.url.clone(),
                moli_fetch::RequestHeaders::from_byte_strings(&observable_preflight_headers)
                    .expect("observed request headers are ByteStrings"),
                &preflight_response,
            );
        }
        validate_cors_preflight_response(
            &request.serialized_origin(),
            request.credentials_mode,
            &request.method,
            preflight_request_headers,
            preflight_response.status,
            &preflight_response.headers,
        )?;
    }
    Ok(())
}

pub(crate) fn spawn_async_subresource_fetch(
    task_runner: crate::network::RendererResourceTaskRunner,
    completion_tx: RendererResourceCompletionSender,
    loader: ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
    preflight_request_headers: Vec<(String, String)>,
    internal_id: u64,
    network_context: AsyncSubresourceNetworkContext,
    request_url: url::Url,
    request_method: String,
    request_headers: moli_fetch::RequestHeaders,
    request_body: Option<String>,
) {
    let parkable_image_manager = matches!(
        request.browser_request_metadata(),
        Some(BrowserRequestMetadata::Image)
    )
    .then(|| loader.parkable_image_manager(&task_runner));
    task_runner.spawn(async move {
        let preflight_observer =
            CorsPreflightNetworkObserver::new(completion_tx.clone(), network_context);
        let auth_requires_buffered_transport = request.auth_requires_buffered_transport();
        let requires_manual_preflight_redirects =
            browser_request_needs_manual_preflight_redirects(&request, &preflight_request_headers);
        let can_stream_subresource_body = matches!(
            request.browser_request_metadata(),
            Some(
                BrowserRequestMetadata::Fetch
                    | BrowserRequestMetadata::EventSource
                    | BrowserRequestMetadata::JsonModule
                    | BrowserRequestMetadata::Manifest
                    | BrowserRequestMetadata::StyleModule
                    | BrowserRequestMetadata::Xhr,
            )
        ) && request.follow_redirects
            && request.request_mode != RequestMode::NoCors
            && fetch_integrity(&request).is_none();
        let can_collect_image_body = parkable_image_manager.is_some() && request.follow_redirects;
        if moli_trace::cdp_runtime_trace_enabled() {
            tracing::info!(
                target: "moli_cdp_nav_timing",
                url = %request.url,
                method = %request.method,
                browser_request_metadata = ?request.browser_request_metadata(),
                request_mode = ?request.request_mode,
                redirect_mode = ?request.redirect_mode,
                follow_redirects = request.follow_redirects,
                auth_requires_buffered_transport,
                requires_manual_preflight_redirects,
                can_stream_subresource_body,
                can_collect_image_body,
                stage = "async_subresource_transport_selected",
            );
        }
        if !auth_requires_buffered_transport && can_collect_image_body {
            let result = fetch_browser_image_into_parkable(
                &loader,
                request,
                cancel_handle,
                preflight_request_headers,
                Some(&preflight_observer),
                parkable_image_manager
                    .expect("an image transport selection must retain its parkable manager"),
            )
            .await;
            let _ = completion_tx.send_async_subresource(AsyncSubresourceFetchCompletion {
                internal_id,
                request_url,
                request_method,
                request_headers,
                request_body,
                response_status_text: None,
                skip_fetch_security_validation: false,
                response_filter: None,
                network_error_text: None,
                result: crate::types::AsyncSubresourceFetchResult::from_image_result(result),
            });
            return;
        }
        if auth_requires_buffered_transport || !can_stream_subresource_body {
            let result = fetch_browser_subresource_with_preflight_headers_and_observer(
                loader,
                request,
                cancel_handle,
                preflight_request_headers,
                Some(&preflight_observer),
            )
            .await
            .map(|observed| {
                let (response, request_observation) = observed.into_parts();
                crate::protocol_types::NavigationResponse::from(response)
                    .with_network_request_headers(
                        request_observation.map(|observation| observation.into_headers()),
                    )
            });
            let _ = completion_tx.send_async_subresource(AsyncSubresourceFetchCompletion {
                internal_id,
                request_url,
                request_method,
                request_headers,
                request_body,
                response_status_text: None,
                skip_fetch_security_validation: false,
                response_filter: None,
                network_error_text: None,
                result: result.into(),
            });
            return;
        }

        let request_url_for_event = request_url.clone();
        let request_method_for_event = request_method.clone();
        let request_headers_for_event = request_headers.clone();
        let request_body_for_event = request_body.clone();
        let result = fetch_browser_subresource_streaming_with_preflight_headers(
            completion_tx.clone(),
            loader,
            request,
            cancel_handle,
            preflight_request_headers,
            Some(&preflight_observer),
            internal_id,
            request_url_for_event,
            request_method_for_event,
            request_headers_for_event,
            request_body_for_event,
        )
        .await;
        if let Err(error) = result {
            let _ = completion_tx.send_async_subresource(AsyncSubresourceFetchCompletion {
                internal_id,
                request_url,
                request_method,
                request_headers,
                request_body,
                response_status_text: None,
                skip_fetch_security_validation: false,
                response_filter: None,
                network_error_text: None,
                result: crate::types::AsyncSubresourceFetchResult::Failure(error),
            });
        }
    });
}

async fn fetch_browser_image_into_parkable(
    loader: &ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
    preflight_request_headers: Vec<(String, String)>,
    preflight_observer: Option<&CorsPreflightNetworkObserver>,
    manager: moli_parkable_image::ParkableImageManager,
) -> Result<
    (
        crate::protocol_types::NavigationResponse,
        moli_parkable_image::ParkableImage,
    ),
    String,
> {
    let requires_manual_preflight_redirects =
        browser_request_needs_manual_preflight_redirects(&request, &preflight_request_headers);
    let observed = if requires_manual_preflight_redirects {
        fetch_browser_subresource_raw_stream_with_manual_preflight_redirects(
            loader,
            request,
            cancel_handle,
            preflight_request_headers,
            preflight_observer,
        )
        .await?
    } else {
        fetch_browser_subresource_raw_stream_with_preflight_headers_and_observer(
            loader,
            request,
            cancel_handle,
            preflight_request_headers,
            preflight_observer,
        )
        .await?
    };
    collect_image_response_into_parkable(observed, manager).await
}

pub(crate) async fn collect_image_response_into_parkable(
    observed: NetworkFetchResult<StreamingRawResponse>,
    manager: moli_parkable_image::ParkableImageManager,
) -> Result<
    (
        crate::protocol_types::NavigationResponse,
        moli_parkable_image::ParkableImage,
    ),
    String,
> {
    let (mut response, request_observation) = observed.into_parts();
    let head = response.head();
    let mut encoded = Vec::new();
    while let Some(bytes) = response.next_chunk().await {
        encoded.extend_from_slice(&bytes);
    }
    response.finish().await.map_err(format_network_error)?;
    let encoded = manager.from_frozen_bytes(encoded);
    let response = crate::protocol_types::NavigationResponse::from_head_and_body(
        head,
        String::new(),
        Vec::new(),
    )
    .with_network_request_headers(
        request_observation.map(|observation| observation.into_headers()),
    );
    Ok((response, encoded))
}

async fn fetch_browser_subresource_streaming_with_preflight_headers(
    completion_tx: RendererResourceCompletionSender,
    loader: ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
    preflight_request_headers: Vec<(String, String)>,
    preflight_observer: Option<&CorsPreflightNetworkObserver>,
    internal_id: u64,
    request_url: url::Url,
    request_method: String,
    request_headers: moli_fetch::RequestHeaders,
    request_body: Option<String>,
) -> Result<(), String> {
    let body_source_id = new_network_body_source_id();
    let requires_manual_preflight_redirects =
        browser_request_needs_manual_preflight_redirects(&request, &preflight_request_headers);
    let observed = if requires_manual_preflight_redirects {
        fetch_browser_subresource_raw_stream_with_manual_preflight_redirects(
            &loader,
            request,
            cancel_handle,
            preflight_request_headers,
            preflight_observer,
        )
        .await?
    } else {
        fetch_browser_subresource_raw_stream_with_preflight_headers_and_observer(
            &loader,
            request,
            cancel_handle,
            preflight_request_headers,
            preflight_observer,
        )
        .await?
    };
    let (mut response, request_observation) = observed.into_parts();
    let head = response.head();
    let _ = completion_tx.send_async_subresource_event(
        AsyncSubresourceFetchEvent::StreamingStarted(Box::new(AsyncSubresourceStreamingStarted {
            skip_fetch_security_validation: false,
            response_filter: None,
            internal_id,
            request_url,
            request_method,
            request_headers,
            request_body,
            body_source_id,
            head,
            network_request_headers: request_observation
                .map(|observation| observation.into_headers()),
        })),
    );
    while let Some(bytes) = response.next_chunk().await {
        let _ = completion_tx.send_async_subresource_event(
            AsyncSubresourceFetchEvent::StreamingChunk(AsyncSubresourceStreamingChunk {
                body_source_id,
                bytes,
            }),
        );
    }
    let result = response.finish().await.map_err(format_network_error);
    let _ = completion_tx.send_async_subresource_event(
        AsyncSubresourceFetchEvent::StreamingFinished(AsyncSubresourceStreamingFinished {
            internal_id,
            body_source_id,
            result,
        }),
    );
    Ok(())
}

async fn fetch_once(
    loader: &ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
) -> Result<Response, String> {
    fetch_once_with_network_metadata(loader, request, cancel_handle)
        .await
        .map(NetworkFetchResult::into_response)
}

async fn fetch_once_with_network_metadata(
    loader: &ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
) -> Result<NetworkFetchResult<Response>, String> {
    let redirect_mode = request.redirect_mode;
    let result =
        fetch_once_with_network_metadata_unvalidated(loader, request, cancel_handle).await?;
    let (response, request_observation) = result.into_parts();
    let response = validate_redirect_mode_response(response, redirect_mode)?;
    Ok(NetworkFetchResult::new(response, request_observation))
}

async fn fetch_once_with_network_metadata_unvalidated(
    loader: &ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
) -> Result<NetworkFetchResult<Response>, String> {
    let result = match cancel_handle {
        Some(cancel_handle) => loader
            .fetch_text_stream_with_cancel_and_network_metadata(request, cancel_handle)
            .await
            .map_err(format_network_error),
        None => loader
            .fetch_text_stream_with_network_metadata(request)
            .await
            .map_err(format_network_error),
    }?;
    Ok(result)
}

async fn fetch_response_head_once(
    loader: &ResourceRequestClient,
    request: Request,
    cancel_handle: Option<FetchCancelHandle>,
) -> Result<ResponseHead, String> {
    // Challenge-response auth retries are completed inside the transport on the
    // buffered path. Preemptive Basic auth can still use the streaming head
    // path because credentials are already represented as request headers.
    if request.auth_requires_buffered_transport() {
        return fetch_once(loader, request, cancel_handle)
            .await
            .map(|response| response.head());
    }

    let cancel_handle = cancel_handle.unwrap_or_default();
    let mut response = loader
        .fetch_raw_stream_with_cancel(request, cancel_handle)
        .await
        .map_err(format_network_error)?;
    let head = response.head();
    response.finish().await.map_err(format_network_error)?;
    Ok(head)
}

fn validate_redirect_mode_response(
    response: Response,
    redirect_mode: RequestRedirectMode,
) -> Result<Response, String> {
    validate_redirect_mode_parts(
        &response.final_url,
        response.status,
        &response.headers,
        redirect_mode,
    )?;
    Ok(response)
}

fn validate_redirect_mode_response_head(
    head: &ResponseHead,
    redirect_mode: RequestRedirectMode,
) -> Result<(), String> {
    validate_redirect_mode_parts(&head.final_url, head.status, &head.headers, redirect_mode)
}

/// 校验最终响应的重定向语义。
///
/// manual 模式不校验；error 模式下任何重定向状态码（301/302/303/307/308）都返回错误，
/// 不看 Location 是否存在（上游 c053c08137，Fetch 规范 4.3 步骤）；follow 模式只在 Location 非法时返回错误。
fn validate_redirect_mode_parts(
    final_url: &url::Url,
    status: u16,
    headers: &[(String, Vec<u8>)],
    redirect_mode: RequestRedirectMode,
) -> Result<(), String> {
    if redirect_mode == RequestRedirectMode::Manual {
        return Ok(());
    }
    if redirect_mode == RequestRedirectMode::Error && is_redirect_status(status) {
        return Err(redirect_mode_error_message(final_url));
    }
    next_redirect_url(final_url, status, headers, 0)?;
    Ok(())
}

fn redirect_mode_error_message(final_url: &url::Url) -> String {
    format!("redirect mode error blocked redirect from {final_url}")
}

#[cfg(all(test, feature = "renderer-network-tests"))]
mod tests;
