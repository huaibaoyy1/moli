use std::sync::Arc;
use parking_lot::Mutex;
use moli_fetch::{ResponseBody, ResponseHead};
use url::Url;
use crate::planning::{PreparedScript, SharedScriptSourceLoadCompleter, external_script_source_load_outcome_from_result, load_prepared_script_source_outcome_with_document_character_set};
use crate::protocol_types::{NavigationResponse, PendingSubresourceFetchInfo, PendingSubresourceResponseInfo, SubresourceResponseBody};
use crate::runtime::{PendingRendererOutputRecord, RendererDocumentLifecycleIdentity, RendererOwnerAction, RendererTurnOutputJournal, WeakRendererTurnOutputJournal};

#[derive(Debug)]
struct DetachedParserScriptFetchContinuationInner {
    script: PreparedScript,
    request_origin: moli_url::WebOrigin,
    request_client: crate::network::ResourceRequestClient,
    task_runner: crate::network::RendererResourceTaskRunner,
    document_character_set: Option<String>,
    completer: SharedScriptSourceLoadCompleter,
    info: PendingSubresourceFetchInfo,
    source_document: RendererDocumentLifecycleIdentity,
    output_journal: WeakRendererTurnOutputJournal,
    response: Option<NavigationResponse>,
}

/// 经典脚本的单次续传能力；真实响应与脚本完成者始终由同一个原生状态持有。
#[derive(Clone, Debug)]
pub struct DetachedParserScriptFetchContinuation {
    inner: Arc<Mutex<Option<DetachedParserScriptFetchContinuationInner>>>,
}

impl PartialEq for DetachedParserScriptFetchContinuation {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }
}

impl DetachedParserScriptFetchContinuation {
    /// 捕获原请求、Document 和输出流；参数均来自同一 Page，返回单次能力，不执行 IO 或产生错误。
    pub(super) fn new(
        script: PreparedScript,
        request_origin: moli_url::WebOrigin,
        request_client: crate::network::ResourceRequestClient,
        task_runner: crate::network::RendererResourceTaskRunner,
        document_character_set: Option<String>,
        completer: SharedScriptSourceLoadCompleter,
        info: PendingSubresourceFetchInfo,
        source_document: RendererDocumentLifecycleIdentity,
        output_journal: RendererTurnOutputJournal,
    ) -> Self {
        Self { inner: Arc::new(Mutex::new(Some(DetachedParserScriptFetchContinuationInner {
            script, request_origin, request_client, task_runner, document_character_set, completer,
            info, source_document, output_journal: output_journal.downgrade(), response: None,
        }))) }
    }

    /// 无参数；移交当前阶段的唯一完成权，已消费返回 None，不等待网络或锁外代码。
    fn take(&self) -> Option<DetachedParserScriptFetchContinuationInner> {
        self.inner.lock().take()
    }

    /// 终止当前暂停；参数为页面可见错误，返回是否成功消费，无有效能力时返回 false。
    pub fn fail(&self, error_text: String) -> bool {
        let Some(inner) = self.take() else { return false; };
        inner.completer.finish(external_script_source_load_outcome_from_result(
            &inner.script, &inner.request_origin, Err(error_text), inner.document_character_set.as_deref(),
        ));
        true
    }

    /// 用给定状态码、头和正文字节完成任一暂停阶段；返回消费结果，失效时 false，不重新请求网络。
    pub fn fulfill(&self, response_code: u16, response_headers: Vec<(String, Vec<u8>)>, response_body: Vec<u8>) -> bool {
        let Some(inner) = self.take() else { return false; };
        let final_url = inner.response.as_ref().map(|response| response.final_url.clone()).unwrap_or_else(|| inner.script.url.clone());
        let text = String::from_utf8_lossy(&response_body).into_owned();
        let response = NavigationResponse::from_head_and_materialized_body(
            ResponseHead {
                final_url, status: response_code, headers: response_headers, request_cookie_report: None,
                cookie_set_reports: Vec::new(), redirected: false, redirect_chain: Vec::new(),
                from_cache: false, negotiated_http_version: None,
            },
            ResponseBody::materialized_text(text, response_body),
        );
        inner.completer.finish(external_script_source_load_outcome_from_result(
            &inner.script, &inner.request_origin, Ok(response), inner.document_character_set.as_deref(),
        ));
        true
    }

    /// 继续 Request 暂停；参数为可选改写 URL 与是否暂停响应，返回是否接受，非法阶段返回 false。
    /// 请求使用原客户端与执行器；选中响应阶段时不提前完成脚本，也不在协议 actor 上等待 IO。
    pub fn continue_request(&self, url: Option<Url>, intercept_response: bool) -> bool {
        let mut slot = self.inner.lock();
        if slot.as_ref().is_none_or(|inner| inner.response.is_some()) { return false; }
        let Some(mut inner) = slot.take() else { return false; };
        drop(slot);
        if let Some(url) = url { inner.script.url = url; }
        let task_runner = inner.task_runner.clone();
        let continuation = self.clone();
        task_runner.spawn(async move {
            if !intercept_response {
                let outcome = load_prepared_script_source_outcome_with_document_character_set(
                    &inner.script, &inner.request_origin, &inner.request_client,
                    inner.document_character_set.as_deref(), None,
                ).await;
                inner.completer.finish(outcome);
                return;
            }
            let request = crate::planning::external_script_request(
                &inner.script, &inner.request_origin, None,
            );
            let response = match Box::pin(inner.request_client.fetch_cacheable_script_text_stream(request)).await {
                Ok(response) => NavigationResponse::from(response),
                Err(error) => {
                    inner.completer.finish(external_script_source_load_outcome_from_result(
                        &inner.script, &inner.request_origin, Err(format!("failed to fetch script `{}`: {error}", inner.script.url)), inner.document_character_set.as_deref(),
                    ));
                    return;
                }
            };
            let info = response_info(&inner, &response);
            let source_document = inner.source_document;
            let journal = inner.output_journal.clone();
            inner.response = Some(response);
            *continuation.inner.lock() = Some(inner);
            let record = PendingRendererOutputRecord::owner_action(None, RendererOwnerAction::DetachedParserScriptFetchResponsePause {
                source_document, info: Box::new(info), continuation: continuation.clone(),
            }).resolve();
            let published = record.is_ok_and(|record| journal.try_publish_record(record));
            if !published { continuation.fail("parser script response owner closed before publication".to_owned()); }
        });
        true
    }

    /// 继续 Response 暂停；参数为可选状态码及响应头覆盖，返回消费结果，非法阶段 false，不重新发起请求。
    pub fn continue_response(&self, response_code: Option<u16>, response_headers: Option<Vec<(String, Vec<u8>)>>) -> bool {
        let mut slot = self.inner.lock();
        if slot.as_ref().is_none_or(|inner| inner.response.is_none()) { return false; }
        let Some(mut inner) = slot.take() else { return false; };
        drop(slot);
        let Some(mut response) = inner.response.take() else { return false; };
        if let Some(code) = response_code { response.status = code; }
        if let Some(headers) = response_headers { response.headers = headers; }
        inner.completer.finish(external_script_source_load_outcome_from_result(
            &inner.script, &inner.request_origin, Ok(response), inner.document_character_set.as_deref(),
        ));
        true
    }
}

/// 从原请求与真实响应构造可跨线程的暂停快照；返回元数据和正文载体，不修改响应，分配失败由平台处理。
fn response_info(inner: &DetachedParserScriptFetchContinuationInner, response: &NavigationResponse) -> PendingSubresourceResponseInfo {
    let network_request_headers = response.network_request_headers().map(|headers| headers.to_vec());
    PendingSubresourceResponseInfo {
        internal_id: inner.info.internal_id, url: inner.script.url.clone(), final_url: response.final_url.clone(),
        method: inner.info.method.clone(),
        request_headers: network_request_headers.clone().map(moli_fetch::RequestHeaders::from_utf8).unwrap_or_else(|| inner.info.request_headers.clone()),
        request_body: inner.info.request_body.clone(), resource_type: inner.info.resource_type,
        request_cookie_report: response.request_cookie_report.clone(), network_request_headers,
        response_status: response.status, response_headers: response.headers.clone(),
        response_body: SubresourceResponseBody::from_navigation_response(response), from_cache: response.from_cache,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::planning::{ScriptFetchMetadata, ScriptSource, SharedScriptSourceLoad};
    use crate::runtime::{PageId, RendererDocumentToken, RendererFrameToken, RendererLifecycleEpoch, RendererOutputStreamIdentity};
    use crate::types::{ScriptKind, ScriptMode, ScriptSourceKind};

    /// 无参数；创建内存暂停 fixture 并返回能力、源加载和原流，构造失败只由断言报告，不发网络请求。
    fn fixture() -> (
        DetachedParserScriptFetchContinuation,
        SharedScriptSourceLoad,
        RendererTurnOutputJournal,
        crate::network::ResourceRequestClientOwner,
    ) {
        let url = Url::parse("https://example.test/script.js").expect("url");
        let script = PreparedScript {
            position: 0, node_id: crate::dom::NodeId::new(1), kind: ScriptKind::Classic, mode: ScriptMode::Normal,
            source_kind: ScriptSourceKind::External, fetch_metadata: ScriptFetchMetadata::default(), source: ScriptSource::External,
            url: url.clone(), base_url: url.clone(), initiator_url: url.clone(), host_script_handle: None,
        };
        let info = PendingSubresourceFetchInfo {
            internal_id: 9, network_request_handle: None, frame_id: Some("frame".to_owned()), document_url: url.clone(), url: url.clone(),
            websocket_socket_id: None, method: "GET".to_owned(), request_headers: Default::default(), request_body: None, request_body_bytes: None,
            resource_type: crate::protocol_types::SubresourceResourceType::Script, request_cookie_report: None,
        };
        let page_id = PageId::new_for_testing(71);
        let source_document = RendererDocumentLifecycleIdentity {
            frame: RendererFrameToken { page_id }, document: RendererDocumentToken::new_for_testing(page_id, 1), epoch: RendererLifecycleEpoch(1),
        };
        let journal = RendererTurnOutputJournal::new(RendererOutputStreamIdentity::new_page_for_protocol_test(page_id));
        let (load, completer) = SharedScriptSourceLoad::pending_with_owner_wake(None);
        let request_client_owner = crate::network::ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("client");
        let continuation = DetachedParserScriptFetchContinuation::new(
            script, moli_url::WebOrigin::from_url(&url), request_client_owner.handle(),
            crate::network::RendererResourceTaskRunner::for_test(), Some("utf-8".to_owned()), completer, info, source_document, journal.clone(),
        );
        (continuation, load, journal, request_client_owner)
    }

    /// 参数为暂停能力；在内存装入真实格式响应，返回空，无网络 IO，fixture 已消费时断言失败。
    fn install_response(continuation: &DetachedParserScriptFetchContinuation) {
        let mut slot = continuation.inner.lock();
        let inner = slot.as_mut().expect("request pending");
        let body = "globalThis.responseHeld=1;".to_owned();
        inner.response = Some(NavigationResponse::from_head_and_body(
            ResponseHead {
                final_url: inner.script.url.clone(), status: 200, headers: vec![("Content-Type".to_owned(), b"application/javascript".to_vec())],
                request_cookie_report: None, cookie_set_reports: Vec::new(), redirected: false, redirect_chain: Vec::new(), from_cache: false, negotiated_http_version: None,
            }, body.clone(), body.into_bytes(),
        ));
    }

    /// 无参数；验证错误阶段不消费、响应暂存不完成及一次恢复，返回空，违反合同则断言失败。
    #[test]
    fn response_pause_holds_source_and_resumes_exactly_once() {
        let (continuation, load, _journal, _request_client_owner) = fixture();
        assert!(!continuation.continue_response(None, None));
        install_response(&continuation);
        assert!(load.try_outcome().is_none());
        assert!(!continuation.continue_request(None, false));
        assert!(continuation.continue_response(None, None));
        assert_eq!(load.try_outcome().expect("completed").source_result.expect("script"), "globalThis.responseHeld=1;");
        assert!(!continuation.continue_response(None, None));
        assert!(!continuation.fail("late".to_owned()));
    }

    /// 无参数；验证响应失败/回填消耗同一能力，返回空，正文或失败不正确时断言失败。
    #[test]
    fn response_pause_supports_failure_and_replacement_without_refetch() {
        let (failed, failed_load, _first_journal, _first_request_client_owner) = fixture();
        install_response(&failed);
        assert!(failed.fail("blocked response".to_owned()));
        assert_eq!(failed_load.try_outcome().expect("failed").source_result.expect_err("error"), "blocked response");
        assert!(!failed.continue_response(None, None));
        let (fulfilled, load, _second_journal, _second_request_client_owner) = fixture();
        install_response(&fulfilled);
        assert!(fulfilled.fulfill(200, vec![("Content-Type".to_owned(), b"application/javascript".to_vec())], b"globalThis.responseHeld=7;".to_vec()));
        assert_eq!(load.try_outcome().expect("completed").source_result.expect("script"), "globalThis.responseHeld=7;");
        assert!(!fulfilled.continue_response(None, None));
    }

    /// 无参数；验证未绑定输出流与暂停记录互持时也可回收，返回空，出现引用环则断言失败。
    #[test]
    fn deferred_response_publication_does_not_keep_its_journal_alive() {
        let (continuation, load, journal, _request_client_owner) = fixture();
        install_response(&continuation);
        let weak = journal.downgrade();
        let (source_document, info) = {
            let slot = continuation.inner.lock();
            let inner = slot.as_ref().expect("response pending");
            (inner.source_document, response_info(inner, inner.response.as_ref().expect("response")))
        };
        let record = PendingRendererOutputRecord::owner_action(None, RendererOwnerAction::DetachedParserScriptFetchResponsePause {
            source_document, info: Box::new(info), continuation: continuation.clone(),
        }).resolve().expect("resolved action");
        assert!(weak.try_publish_record(record));
        drop(continuation);
        drop(journal);
        assert!(load.try_outcome().expect("dropped owner completes load").source_result.is_err());
    }

    /// 无参数；验证原流关闭后拒绝迟到响应且可结束原加载，返回空，异常接纳或未结束时断言失败。
    #[test]
    fn closed_original_journal_rejects_late_response_without_panicking() {
        let (continuation, load, journal, _request_client_owner) = fixture();
        install_response(&continuation);
        let (source_document, info) = {
            let slot = continuation.inner.lock();
            let inner = slot.as_ref().expect("response pending");
            (inner.source_document, response_info(inner, inner.response.as_ref().expect("response")))
        };
        journal.retire(crate::runtime::RendererOutputStreamCloseReason::ResidenceRetired);
        let record = PendingRendererOutputRecord::owner_action(None, RendererOwnerAction::DetachedParserScriptFetchResponsePause {
            source_document, info: Box::new(info), continuation: continuation.clone(),
        }).resolve().expect("resolved action");
        assert!(!journal.downgrade().try_publish_record(record));
        assert!(continuation.fail("original stream closed".to_owned()));
        assert!(load.try_outcome().expect("closed load").source_result.is_err());
    }
}
