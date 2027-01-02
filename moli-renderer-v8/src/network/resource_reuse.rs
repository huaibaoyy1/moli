use anyhow::{Result, anyhow};
use moli_fetch::{FetchCancelHandle, NetworkFetchResult, Request, RequestCacheMode, StreamingRawResponse};

use super::{PageResourceCache, ResourceRequestClient, resource_cache::stream::tee_response};

impl ResourceRequestClient {
    /// 参数 request 为请求；返回选中的自动缓存，无 I/O 或错误。显式本地覆盖优先。
    pub(super) fn resource_reuse_cache(&self, request: &Request) -> Option<PageResourceCache> {
        let policy = self.page_network_policy.snapshot();
        if policy.local_resource_override(&request.url).is_some() {
            return None;
        }
        policy.resource_cache().filter(|cache| cache.matches(request))
    }

    /// 参数 request/cancel 为选中请求及取消句柄；返回原始流和网络观察或校验/请求错误。
    /// 在缓存实际读出后检查策略；未命中绕过普通缓存发 wreq，保证固定 TTL 能更新。
    pub(super) async fn fetch_reused_raw_stream(&self, mut request: Request, cancel: FetchCancelHandle) -> Result<NetworkFetchResult<StreamingRawResponse>> {
        request.browser_origin()?;
        if request.timing_capture().is_none() { request = request.with_timing_capture(self.page_network_policy.request_broker().timing_capture()); }
        if let Some(context) = self.browser_site_context.as_deref() {
            request = request.with_browser_site_context(context.clone());
        }
        request = self.apply_document_referrer_policy(request);
        let policy = self.page_network_policy.snapshot();
        let cache = policy.resource_cache().ok_or_else(|| anyhow!("page resource cache was removed"))?;
        if policy.blocks_url(&request.url) {
            return Err(anyhow!("net::ERR_BLOCKED_BY_CLIENT"));
        }
        let cached = if !policy.cache_disabled() && request.cache_mode().allows_memory_cache_lookup() { cache.get(&request.url).await? } else { None };
        request = policy.apply_to_request_with_cached_resource(request, cached.is_some())?;
        request.validate_request_mode_for_url(&request.url)?;
        if cancel.is_cancelled() {
            return Err(anyhow!("fetch cancelled"));
        }
        if let Some(cached) = cached {
            let (body_tx, body_rx) = tokio::sync::mpsc::unbounded_channel();
            let (done_tx, done_rx) = tokio::sync::oneshot::channel();
            if !cached.body.is_empty() { let _ = body_tx.send(cached.body.to_vec()); }
            drop(body_tx);
            let _ = done_tx.send(Ok(()));
            if let Some(timing) = request.timing_capture() { timing.record_local(&request, &request.url, "cache", cached.head.status); }
            return Ok(NetworkFetchResult::without_request_observation(StreamingRawResponse::new_with_head(cached.head.clone(), body_rx, cancel, done_rx)));
        }
        let url = request.url.clone();
        let broker = self.page_network_policy.request_broker();
        if broker.has_http_policy() { request.interception = Some(broker); }
        let observed = self.resource_runtime.client().fetch_raw_stream_with_cancel_and_network_metadata(request.with_cache_mode(RequestCacheMode::Bypass), cancel).await?;
        let (response, journal) = observed.into_parts_with_observation_journal();
        let response = response.with_lifetime_lease(self.resource_runtime.clone());
        let response = tee_response(cache, url, response).with_lifetime_lease(self.resource_runtime.clone());
        Ok(NetworkFetchResult::with_observation_journal(response, journal))
    }
}
