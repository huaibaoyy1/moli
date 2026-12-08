use std::sync::Arc;

use anyhow::{Context, Result, anyhow, ensure};
use moli_fetch::{FetchCancelHandle, FetchClient, Request, RequestCacheMode, StreamingRawResponse, navigation_approval::{APPROVAL_BODY_LIMIT, ApprovalLease}};

use super::{ResourceRequestClient, request_client::streaming_raw_response_from_head_and_body, streaming_raw_response_from_local_response};

impl ResourceRequestClient {
    /// 暂存最终主文档直到宿主批准。失败时丢弃 Cookie 副本和正文，从未向渲染器交付响应。
    pub(crate) async fn fetch_main_document_for_approval(&self, request: Request, lease: ApprovalLease) -> Result<StreamingRawResponse> {
        let origin_cookies = self.cookie_store();
        let (staged, generation) = {
            let source = origin_cookies.lock();
            (Arc::new(parking_lot::Mutex::new(source.clone())), source.document_cookie_generation())
        };
        let (head, body) = tokio::select! {
            biased;
            _ = lease.cancelled() => return Err(anyhow!("main-document approval cancelled")),
            result = async {
                let (request, local) = self.prepare_browser_resource(request.with_cache_mode(RequestCacheMode::NoStore)).await?;
                let client;
                let mut response = if let Some(local) = local {
                    streaming_raw_response_from_local_response(local)?
                } else {
                    let mut config = self.resource_runtime.client().fetch_config().clone();
                    config.set_http_cache_dir(None);
                    config.set_connection_limits(config.http_max_concurrent(), config.http_max_host_open(), Some(config.http_max_response_size().unwrap_or(APPROVAL_BODY_LIMIT).min(APPROVAL_BODY_LIMIT)));
                    client = FetchClient::new(&config, staged.clone());
                    client.fetch_raw_stream_with_cancel(request, FetchCancelHandle::new()).await?
                };
                ensure!(!matches!(response.status, 204 | 205), "main-document approval requires a document response");
                let mime = response.headers.iter().find(|(name, _)| name.eq_ignore_ascii_case("content-type"))
                    .and_then(|(_, value)| std::str::from_utf8(value).ok()).context("main-document approval requires an HTML Content-Type")?;
                ensure!(moli_web_mime::is_html_document_mime(mime) || moli_web_mime::mime_essence(mime).as_deref() == Some("application/xhtml+xml"), "main-document approval requires HTML");
                ensure!(!response.headers.iter().any(|(name, value)| name.eq_ignore_ascii_case("content-disposition") && String::from_utf8_lossy(value).trim_start().to_ascii_lowercase().starts_with("attachment")), "main-document approval excludes downloads");
                let mut body = Vec::new();
                while let Some(chunk) = response.next_chunk().await {
                    ensure!(chunk.len() <= APPROVAL_BODY_LIMIT.saturating_sub(body.len()), "main-document approval body exceeds 4 MiB");
                    body.extend_from_slice(&chunk);
                }
                response.finish().await?;
                Ok::<_, anyhow::Error>((response.head(), body))
            } => result?,
        };
        lease.review(head.final_url.to_string(), head.status, head.headers.clone(), &body).await?;
        let response = streaming_raw_response_from_head_and_body(head, body)?;
        let changed = staged.lock().document_cookie_generation() != generation;
        if changed {
            let staged = Arc::try_unwrap(staged).map(parking_lot::Mutex::into_inner).unwrap_or_else(|shared| shared.lock().clone());
            let mut live = origin_cookies.lock();
            ensure!(live.document_cookie_generation() == generation, "Page cookies changed while main-document approval was pending");
            *live = staged;
        }
        Ok(response)
    }
}
