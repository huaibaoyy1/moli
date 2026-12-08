use anyhow::Result;
use moli_fetch::{RawResponse, StreamingRawResponse};
use url::Url;

use super::PageResourceCache;

/// 参数 cache/url/response 是缓存、原 URL 和流；返回透传流，无同步错误。
/// 只在完整成功且未取消后保存；超过单体上限即释放收集缓冲，写盘失败记录并保留响应。
pub(in crate::network) fn tee_response(cache: PageResourceCache, url: Url, mut response: StreamingRawResponse) -> StreamingRawResponse {
    let head = response.head();
    let extra = response.network_request_extra_info().cloned();
    let cancel = response.cancellation_handle();
    let (body_tx, body_rx) = tokio::sync::mpsc::unbounded_channel();
    let (done_tx, done_rx) = tokio::sync::oneshot::channel();
    let limit = cache.max_body_bytes();
    let outward = StreamingRawResponse::new_with_head(head.clone(), body_rx, cancel.clone(), done_rx).with_network_request_extra_info(extra);
    tokio::spawn(async move {
        let mut body = (head.status == 200 && !head.redirected && head.final_url == url).then(Vec::new);
        // body EOF 不是成功证明：必须同时等到传输终态，避免把截断/取消响应发布到缓存。
        let terminal = 'forward: {
            loop {
                let chunk = tokio::select! {
                    _ = body_tx.closed() => break 'forward None,
                    chunk = response.next_chunk() => chunk,
                };
                let Some(chunk) = chunk else { break };
                if let Some(bytes) = body.as_mut() {
                    if bytes.len().saturating_add(chunk.len()) <= limit { bytes.extend_from_slice(&chunk); } else { body = None; }
                }
                if body_tx.send(chunk).is_err() { break 'forward None; }
            }
            Some(tokio::select! {
                _ = body_tx.closed() => break 'forward None,
                terminal = response.finish() => terminal,
            })
        };
        if terminal.as_ref().is_some_and(Result::is_ok) && !cancel.is_cancelled() && !body_tx.is_closed()
            && let Some(body) = body
            && let Err(error) = cache.put(url.clone(), RawResponse::from_head_and_body(head, body)).await
        {
            tracing::warn!(%url, %error, "failed to persist resource cache response");
        }
        drop(response);
        drop(body_tx);
        if let Some(terminal) = terminal { let _ = done_tx.send(terminal); }
    });
    outward
}
