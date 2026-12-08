use anyhow::Context;
use data_url::DataUrl;
use moli_core::{
    RendererOutputFence,
    page::{
        RendererMainDocumentCommit, RendererPageCreationArtifacts, RendererPageCreationDiagnostics,
        RendererPageReplacementError, RendererPendingDownloadActivation, RendererRuntimeRealmInfo,
    },
    runtime::{
        CommittedDocumentResourceSource, PageVmInitStage, PreparedDocumentPage,
        PreparedDocumentPageCommitConfiguration, PreparedDocumentPageCommitPermit,
        RendererDocumentPreparationTarget, RendererPageReplacementTarget,
        RendererPageReservationToken, RendererReplyBoundary,
    },
};
use moli_fetch::{
    BrowserNavigationRequestKind, FetchCancelHandle, FetchConfig, NetworkFetchFailureContext,
    NetworkFetchResult, NetworkObservationJournal, RawResponse, Request, ResponseHead,
    StreamingRawResponse, url_pattern_matches,
};
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::{mpsc, oneshot};
use url::Url;

use super::*;
use crate::conn::state::{
    InitialDocumentPageBuildWaiter, RendererPageResidenceIdentity, TargetPageAbsenceReason,
};
use crate::domains::network::{
    CompletedDocumentProgressTransfer, CompletedDownloadProgressTransfer,
    CompletedMainDocumentNetworkEvents, MainDocumentBodyNetworkProgress,
    MainDocumentBodyProgressSource,
};

const HTTP_RESPONSE_CODE_FAILURE_ERROR_TEXT: &str = "net::ERR_HTTP_RESPONSE_CODE_FAILURE";
const CAPTURED_RAW_REPLAY_CHUNK_SIZE: usize = 64 * 1024;

fn response_status_has_no_content(status: u16) -> bool {
    matches!(status, 204 | 205)
}

fn apply_navigation_request_load_policy(
    load_inputs: TargetNavigationLoadInputs,
    policy: NavigationRequestLoadPolicy,
) -> TargetNavigationLoadInputs {
    match policy {
        NavigationRequestLoadPolicy::DocumentInitiated => load_inputs,
        NavigationRequestLoadPolicy::BrowserInitiated => load_inputs.without_inferred_referrer(),
        NavigationRequestLoadPolicy::Reload
        | NavigationRequestLoadPolicy::DocumentInitiatedReload => {
            load_inputs.with_browser_navigation_kind(BrowserNavigationRequestKind::Reload)
        }
    }
}
fn document_replacement_for_navigation(
    target: RendererPageReplacementTarget,
    policy: NavigationRequestLoadPolicy,
    environment: Option<moli_core::page::RendererCapturedDocumentEnvironment>,
) -> RendererPageReplacementTarget {
    let target = target.with_initial_document_environment(environment);
    match policy {
        NavigationRequestLoadPolicy::Reload => target.with_document_reload(true),
        NavigationRequestLoadPolicy::DocumentInitiatedReload => target.with_document_reload(false),
        _ => target,
    }
}

const EXTERNAL_RAW_BODY_CHANNEL_CAPACITY: usize = 8;
const ABOUT_BLANK_DOCUMENT_HTML: &str = "<!doctype html><html><head></head><body></body></html>";

fn escape_error_page_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn network_error_page_html(unreachable_url: &Url, error_text: &str) -> String {
    let title = unreachable_url
        .host_str()
        .unwrap_or(unreachable_url.as_str());
    let title = escape_error_page_html(title);
    let url = escape_error_page_html(unreachable_url.as_str());
    let error_text = escape_error_page_html(error_text);
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>{title}</title></head><body><main><h1>This site can’t be reached</h1><p>The webpage at <strong>{url}</strong> could not be loaded.</p><div>{error_text}</div></main></body></html>"
    )
}

fn http_error_page_html(unreachable_url: &Url, status: u16) -> String {
    let title = unreachable_url
        .host_str()
        .unwrap_or(unreachable_url.as_str());
    let title = escape_error_page_html(title);
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>{title}</title></head><body><main><h1>This page isn't working</h1><p>If the problem continues, contact the site owner.</p><p>HTTP ERROR {status}</p></main></body></html>"
    )
}

fn response_status_may_use_http_error_page(status: u16) -> bool {
    (400..600).contains(&status)
}

#[allow(clippy::too_many_arguments)]
async fn prepare_browser_owned_error_page_navigation_with_engine_async(
    engine: &mut NavigationEngine,
    page_reservation: RendererDocumentPreparationTarget,
    load_inputs: &TargetNavigationLoadInputs,
    unreachable_url: Url,
    request_method: String,
    request_headers: moli_fetch::RequestHeaders,
    error_text: String,
    body: CapturedBody,
    reply_boundary: RendererReplyBoundary,
) -> anyhow::Result<ResponseCommitReady> {
    let error_page_url = Url::parse(NETWORK_ERROR_PAGE_URL)
        .expect("the browser-owned network error page URL must be valid");
    let error_page = NetworkErrorPageNavigation::new(error_text, unreachable_url.clone());
    let head = ResponseHead {
        final_url: error_page_url,
        status: 200,
        headers: vec![(
            "content-type".to_owned(),
            b"text/html; charset=utf-8".to_vec(),
        )],
        request_cookie_report: None,
        cookie_set_reports: Vec::new(),
        redirected: false,
        redirect_chain: Vec::new(),
        from_cache: false,
        negotiated_http_version: None,
    };
    prepare_captured_document_response_with_engine_async(
        engine,
        page_reservation,
        load_inputs,
        unreachable_url.clone(),
        request_method,
        request_headers,
        head,
        body,
        MainDocumentBodyProgressSource::default(),
        NetworkObservationJournal::default(),
        Some(error_page),
        true,
        reply_boundary,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn prepare_network_error_page_navigation_with_engine_async(
    engine: &mut NavigationEngine,
    page_reservation: RendererDocumentPreparationTarget,
    load_inputs: &TargetNavigationLoadInputs,
    unreachable_url: Url,
    request_method: String,
    request_headers: moli_fetch::RequestHeaders,
    error_text: String,
    reply_boundary: RendererReplyBoundary,
) -> anyhow::Result<NavigationLoadOutcome> {
    let body = CapturedBody::from_string(network_error_page_html(&unreachable_url, &error_text));
    prepare_browser_owned_error_page_navigation_with_engine_async(
        engine,
        page_reservation,
        load_inputs,
        unreachable_url,
        request_method,
        request_headers,
        error_text,
        body,
        reply_boundary,
    )
    .await
    .map(NavigationLoadOutcome::response_commit_ready)
}

#[derive(Clone, Debug)]
pub(crate) struct InitialDocumentPageOwner {
    pub(crate) browser_context_id: String,
    pub(crate) target_id: String,
}

pub(crate) struct PendingInitialDocumentPageBuild {
    kind: PendingInitialDocumentPageBuildKind,
}

enum PendingInitialDocumentPageBuildKind {
    Build {
        owner: InitialDocumentPageOwner,
        load_inputs: Box<TargetNavigationLoadInputs>,
        override_mode: NavigationLoadInputOverrideMode,
        pending: moli_core::runtime::PendingBuiltDocumentPage,
        auxiliary_page: Option<moli_core::page::RendererPendingAuxiliaryPage>,
    },
    Join {
        waiter: InitialDocumentPageBuildWaiter,
    },
}

pub(crate) enum CompletedInitialDocumentPageBuild {
    Built {
        owner: InitialDocumentPageOwner,
        load_inputs: Box<TargetNavigationLoadInputs>,
        override_mode: NavigationLoadInputOverrideMode,
        built: Box<moli_core::runtime::BuiltDocumentPage>,
    },
    Joined,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InitialDocumentPageInstallResult {
    Installed,
    Stale,
}

#[derive(Debug)]
pub(crate) enum FailedInitialDocumentPageBuild {
    Build {
        owner: InitialDocumentPageOwner,
        message: String,
    },
    Joined {
        message: String,
    },
}

impl FailedInitialDocumentPageBuild {
    fn message(&self) -> &str {
        match self {
            Self::Build { message, .. } | Self::Joined { message } => message,
        }
    }

    fn into_message(self) -> String {
        match self {
            Self::Build { message, .. } | Self::Joined { message } => message,
        }
    }

    fn build_owner(&self) -> Option<&InitialDocumentPageOwner> {
        match self {
            Self::Build { owner, .. } => Some(owner),
            Self::Joined { .. } => None,
        }
    }
}

impl std::fmt::Display for FailedInitialDocumentPageBuild {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}

impl PendingInitialDocumentPageBuild {
    pub async fn wait(
        self,
    ) -> Result<CompletedInitialDocumentPageBuild, FailedInitialDocumentPageBuild> {
        match self.kind {
            PendingInitialDocumentPageBuildKind::Build {
                owner,
                load_inputs,
                override_mode,
                pending,
                auxiliary_page,
            } => {
                let built = match pending.await_ready().await {
                    Ok(built) => built,
                    Err(error) => {
                        return Err(FailedInitialDocumentPageBuild::Build {
                            owner,
                            message: format!("initial document page build failed: {error:#}"),
                        });
                    }
                };
                drop(auxiliary_page);
                Ok(CompletedInitialDocumentPageBuild::Built {
                    owner,
                    load_inputs,
                    override_mode,
                    built: Box::new(built),
                })
            }
            PendingInitialDocumentPageBuildKind::Join { waiter } => match waiter.wait().await {
                Ok(()) => Ok(CompletedInitialDocumentPageBuild::Joined),
                Err(message) => Err(FailedInitialDocumentPageBuild::Joined { message }),
            },
        }
    }
}

#[derive(Default)]
pub(crate) struct LoadedPageCreationDiagnosticsParts {
    pub(crate) initial_runtime_realms: Vec<RendererRuntimeRealmInfo>,
    pub(crate) renderer_output_predecessor: Option<RendererOutputFence>,
}

fn loaded_page_creation_diagnostics_parts(
    diagnostics: RendererPageCreationDiagnostics,
) -> LoadedPageCreationDiagnosticsParts {
    LoadedPageCreationDiagnosticsParts {
        initial_runtime_realms: diagnostics.initial_runtime_realms,
        renderer_output_predecessor: diagnostics.renderer_output_predecessor,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StablePageNavigationCommitTarget {
    pub(crate) target_page: TargetPageResidenceIdentity,
    pub(crate) renderer_page: RendererPageResidenceIdentity,
}

#[derive(Clone)]
pub(crate) struct CapturedPageReplacement {
    pub(crate) target: RendererPageReplacementTarget,
    pub(crate) identity: StablePageNavigationCommitTarget,
}

pub(crate) enum CommittedNavigationPage {
    Created(Box<Page>),
    Replaced(StablePageNavigationCommitTarget),
}

impl From<Page> for CommittedNavigationPage {
    fn from(page: Page) -> Self {
        Self::Created(Box::new(page))
    }
}

impl From<StablePageNavigationCommitTarget> for CommittedNavigationPage {
    fn from(target: StablePageNavigationCommitTarget) -> Self {
        Self::Replaced(target)
    }
}

pub struct ResponseCommitReady {
    stable_page_target: Option<StablePageNavigationCommitTarget>,
    auxiliary_document_response: Option<(
        moli_core::page::RendererAuxiliaryDocumentResponse,
        ResponseHead,
    )>,
    prepared_page: Option<PreparedDocumentPage>,
    body_capture: Option<ResponseCommitBodyCapture>,
    body_completion_sink: Option<BackgroundNavigationBodyCompletionSink>,
    body_progress_source: MainDocumentBodyProgressSource,
    body_network_progress_state: Option<MainDocumentBodyNetworkProgress>,
    synthetic_body: bool,
    requested_url: Url,
    final_url: Url,
    request_method: String,
    request_headers: moli_fetch::RequestHeaders,
    response_status: u16,
    response_headers: Vec<(String, Vec<u8>)>,
    response_from_cache: bool,
    timing_started: Option<std::time::Instant>,
    main_document_commit: Option<Arc<RendererMainDocumentCommit>>,
    network_error_page: Option<NetworkErrorPageNavigation>,
}

struct ResponseCommitBodyCapture {
    task: tokio::task::JoinHandle<anyhow::Result<CapturedBody>>,
    // Replaying an already captured response may block on the bounded parser
    // channel. Its bytes are already available to the browser; waiting for
    // that replay before releasing the commit reply would deadlock the parser.
    captured_body: Option<CapturedBody>,
}

impl ResponseCommitBodyCapture {
    fn abort(self) {
        self.task.abort();
    }

    async fn resolve(self) -> anyhow::Result<CapturedBody> {
        if let Some(body) = self.captured_body {
            // The renderer owns the receiving channel and completion signal.
            // Keep feeding it after this browser-side capture has resolved.
            drop(self.task);
            return Ok(body);
        }
        self.task
            .await
            .context("main document body capture task failed")?
    }
}

impl std::fmt::Debug for ResponseCommitReady {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ResponseCommitReady")
            .field("requested_url", &self.requested_url)
            .field("final_url", &self.final_url)
            .field(
                "renderer_devtools_agent_token",
                &self
                    .prepared_page
                    .as_ref()
                    .map(PreparedDocumentPage::renderer_devtools_agent_token),
            )
            .finish_non_exhaustive()
    }
}

impl ResponseCommitReady {
    pub(crate) fn stable_page_target(&self) -> Option<&StablePageNavigationCommitTarget> {
        self.stable_page_target.as_ref()
    }

    pub(crate) fn final_url(&self) -> &Url {
        &self.final_url
    }

    pub(crate) fn renderer_devtools_agent_token(
        &self,
    ) -> moli_core::page::RendererDevToolsAgentToken {
        self.prepared_page
            .as_ref()
            .expect("response commit-ready value must retain its prepared Page")
            .renderer_devtools_agent_token()
    }

    pub(crate) fn renderer_page_residence_identity(&self) -> RendererPageResidenceIdentity {
        let prepared_page = self
            .prepared_page
            .as_ref()
            .expect("response commit-ready value must retain its prepared Page");
        RendererPageResidenceIdentity::from_parts(
            prepared_page.renderer_owner_local_host_id(),
            prepared_page.renderer_page_id(),
        )
    }

    pub(crate) async fn update_commit_configuration(
        &self,
        configuration: PreparedDocumentPageCommitConfiguration,
    ) -> anyhow::Result<()> {
        self.prepared_page
            .as_ref()
            .expect("response commit-ready value must retain its prepared Page")
            .update_commit_configuration(configuration)
            .await
            .with_context(|| {
                format!(
                    "failed to attach commit-time target configuration for page `{}`",
                    self.requested_url
                )
            })
    }

    pub(crate) fn issue_commit_permit(&self) -> PreparedDocumentPageCommitPermit {
        self.prepared_page
            .as_ref()
            .expect("response commit-ready value must retain its prepared Page")
            .issue_commit_permit()
    }

    pub(crate) async fn commit(
        mut self,
        permit: PreparedDocumentPageCommitPermit,
    ) -> anyhow::Result<LoadedNavigation> {
        anyhow::ensure!(
            self.stable_page_target.is_none(),
            "replacement requires an existing Page commit"
        );
        let prepared_page = self
            .prepared_page
            .take()
            .expect("response commit-ready value must retain its prepared Page");
        let built = match prepared_page.commit(permit).await {
            Ok(built) => built,
            Err(error) => {
                if let Some(body_capture) = self.body_capture.take() {
                    body_capture.abort();
                }
                return Err(error.context(format!(
                    "failed to execute scripts for page `{}`",
                    self.requested_url
                )));
            }
        };
        self.finish_committed_document(
            built.page,
            built.pending_download,
            built.page_creation_diagnostics,
            built.page_creation_artifacts,
        )
        .await
    }

    pub(crate) async fn commit_page_replacement(
        mut self,
        permit: PreparedDocumentPageCommitPermit,
        page: &mut Page,
    ) -> Result<LoadedNavigation<StablePageNavigationCommitTarget>, RendererPageReplacementError>
    {
        let target = self.stable_page_target.take().ok_or_else(|| {
            RendererPageReplacementError::document_preserved(anyhow::anyhow!(
                "prepared Document has no existing Page target"
            ))
        })?;
        if target.renderer_page != RendererPageResidenceIdentity::from_page(page) {
            return Err(RendererPageReplacementError::document_preserved(
                anyhow::anyhow!("prepared Document belongs to a different Page"),
            ));
        }
        let prepared = self
            .prepared_page
            .take()
            .expect("prepared response retains its Document");
        let committed = prepared.commit_page_replacement(permit, page).await?;
        self.finish_committed_document(
            target,
            committed.pending_download,
            committed.page_creation_diagnostics,
            committed.page_creation_artifacts,
        )
        .await
        .map_err(RendererPageReplacementError::document_unavailable)
    }

    async fn finish_committed_document<PageValue>(
        mut self,
        page: PageValue,
        pending_download: Option<RendererPendingDownloadActivation>,
        diagnostics: RendererPageCreationDiagnostics,
        page_creation_artifacts: RendererPageCreationArtifacts,
    ) -> anyhow::Result<LoadedNavigation<PageValue>> {
        let body_capture = self
            .body_capture
            .take()
            .expect("response commit-ready value must retain its body capture");
        let body_network_progress_state = self
            .body_network_progress_state
            .take()
            .expect("response commit-ready value must retain body network progress");
        let auxiliary_document_response = self.auxiliary_document_response.take();
        let document_progress_transfer = if let Some(sink) = self.body_completion_sink.take() {
            let timing_started = self.timing_started;
            let timing_enabled = timing_started.is_some();
            let body_timing_url = self.requested_url.to_string();
            let body_progress_source = self.body_progress_source.clone();
            let final_url = self.final_url.clone();
            let response_headers = self.response_headers.clone();
            let response_from_cache = self.response_from_cache;
            tokio::task::spawn_local(async move {
                let body = body_capture.resolve().await;
                complete_auxiliary_document_response(auxiliary_document_response, body.as_ref());
                if timing_enabled {
                    tracing::info!(
                        target: "moli_cdp_nav_timing",
                        url = %body_timing_url,
                        stage = "body_capture_ready",
                        elapsed_ms = timing_started
                            .map(|started| started.elapsed().as_millis())
                            .unwrap_or_default(),
                    );
                }
                sink.send(
                    body,
                    body_progress_source,
                    final_url,
                    response_headers,
                    response_from_cache,
                );
            });
            CompletedDocumentProgressTransfer::new_pending_body(body_network_progress_state)
        } else {
            let body = body_capture.resolve().await;
            complete_auxiliary_document_response(auxiliary_document_response, body.as_ref());
            let captured_body = body.with_context(|| {
                format!(
                    "failed to execute scripts for page `{}`",
                    self.requested_url
                )
            })?;
            self.body_progress_source
                .emit_body_finished(captured_body.len());
            CompletedDocumentProgressTransfer::new_captured(
                captured_body,
                self.synthetic_body,
                body_network_progress_state,
            )
        };
        let diagnostics = loaded_page_creation_diagnostics_parts(diagnostics);
        Ok(LoadedNavigation {
            page,
            pending_download,
            page_creation_artifacts,
            requested_url: self.requested_url.clone(),
            final_url: self.final_url.clone(),
            request_method: self.request_method.clone(),
            request_headers: std::mem::take(&mut self.request_headers),
            response_status: self.response_status,
            response_headers: std::mem::take(&mut self.response_headers),
            response_from_cache: self.response_from_cache,
            initial_runtime_realms: diagnostics.initial_runtime_realms,
            renderer_output_predecessor: diagnostics.renderer_output_predecessor,
            main_document_commit: self.main_document_commit.take(),
            document_progress_transfer,
            network_error_page: self.network_error_page.take(),
        })
    }
}

impl Drop for ResponseCommitReady {
    fn drop(&mut self) {
        if let Some((response, _)) = self.auxiliary_document_response.take() {
            response.complete(Err(
                "auxiliary navigation was cancelled before commit".to_owned()
            ));
        }
        if let Some(body_capture) = self.body_capture.take() {
            body_capture.abort();
        }
    }
}

fn complete_auxiliary_document_response(
    response: Option<(
        moli_core::page::RendererAuxiliaryDocumentResponse,
        ResponseHead,
    )>,
    body: Result<&CapturedBody, &anyhow::Error>,
) {
    if let Some((producer, head)) = response {
        producer.complete(
            body.map_err(|error| format!("{error:#}"))
                .and_then(|body| {
                    body.materialize_bytes()
                        .map_err(|error| format!("{error:#}"))
                })
                .map(|bytes| moli_fetch::RawResponse::from_head_and_body(head, bytes)),
        );
    }
}

fn complete_auxiliary_download_response(
    load_inputs: &TargetNavigationLoadInputs,
    head: ResponseHead,
) {
    if let Some(producer) = &load_inputs.auxiliary_document_response {
        // The local reference only needs the disposition to retain its old
        // document. The browser's download owns consumption of the body.
        producer.complete(Ok(RawResponse::from_head_and_body(head, Vec::new())));
    }
}

async fn first_nonempty_response_body_chunk(
    response: &mut StreamingRawResponse,
) -> anyhow::Result<Option<Vec<u8>>> {
    loop {
        match response.next_chunk().await {
            Some(chunk) if chunk.is_empty() => continue,
            Some(chunk) => return Ok(Some(chunk)),
            None => {
                response
                    .finish()
                    .await
                    .context("failed to read page body from stream")?;
                return Ok(None);
            }
        }
    }
}

fn spawn_streaming_body_capture(
    mut response: StreamingRawResponse,
    initial_chunk: Option<Vec<u8>>,
    body_tx: mpsc::Sender<Vec<u8>>,
    completion_tx: oneshot::Sender<anyhow::Result<()>>,
) -> tokio::task::JoinHandle<anyhow::Result<CapturedBody>> {
    tokio::spawn(async move {
        // Publish completion before closing the parser's body channel, as the
        // transport-backed capture did before sharing errors with both owners.
        let mut renderer_body_tx = Some(body_tx);
        let result = async {
            let mut body = CapturedBodyWriter::default();
            if let Some(chunk) = initial_chunk {
                body.append(&chunk).context("failed to capture page body")?;
                if let Some(body_tx) = renderer_body_tx.as_ref()
                    && body_tx.send(chunk).await.is_err()
                {
                    renderer_body_tx = None;
                }
            }
            while let Some(chunk) = response.next_chunk().await {
                body.append(&chunk).context("failed to capture page body")?;
                if let Some(body_tx) = renderer_body_tx.as_ref()
                    && body_tx.send(chunk).await.is_err()
                {
                    renderer_body_tx = None;
                }
            }
            response
                .finish()
                .await
                .context("failed to read page body from stream")?;
            body.finish().context("failed to finish captured page body")
        }
        .await;
        complete_body_capture(result, completion_tx)
    })
}

fn spawn_captured_body_replay(
    body: CapturedBody,
    body_tx: mpsc::Sender<Vec<u8>>,
    completion_tx: oneshot::Sender<anyhow::Result<()>>,
) -> tokio::task::JoinHandle<anyhow::Result<CapturedBody>> {
    tokio::spawn(async move {
        let replay_result = async {
            let mut reader = body
                .chunk_reader(CAPTURED_RAW_REPLAY_CHUNK_SIZE)
                .context("failed to open captured page body")?;
            let mut renderer_body_tx = Some(body_tx);
            while let Some(chunk) = reader
                .next_chunk()
                .context("failed to replay captured page body")?
            {
                if let Some(body_tx) = renderer_body_tx.as_ref()
                    && body_tx.send(chunk).await.is_err()
                {
                    renderer_body_tx = None;
                }
            }
            Ok(body)
        }
        .await;
        complete_body_capture(replay_result, completion_tx)
    })
}

/// Both the renderer and the navigation task must observe the same failure.
/// Keep its source chain alive instead of cloning a formatted diagnostic.
#[derive(Clone, Debug)]
struct SharedBodyCaptureError(Arc<anyhow::Error>);

impl std::fmt::Display for SharedBodyCaptureError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("main document body transfer failed")
    }
}

impl std::error::Error for SharedBodyCaptureError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.0.as_ref().as_ref())
    }
}

fn complete_body_capture(
    result: anyhow::Result<CapturedBody>,
    completion_tx: oneshot::Sender<anyhow::Result<()>>,
) -> anyhow::Result<CapturedBody> {
    match result {
        Ok(body) => {
            let _ = completion_tx.send(Ok(()));
            Ok(body)
        }
        Err(error) => {
            let error = SharedBodyCaptureError(Arc::new(error));
            let _ = completion_tx.send(Err(error.clone().into()));
            Err(error.into())
        }
    }
}

/// Inputs captured by the same synchronous transition that claims completion.
/// The target-owned request retains the claim until completion or supersession.
struct BackgroundNavigationClaim {
    load_inputs: TargetNavigationLoadInputs,
    cancellation: FetchCancelHandle,
}

pub(crate) struct BackgroundNavigationLoadJob {
    engine: NavigationEngine,
    page_reservation: RendererDocumentPreparationTarget,
    cancellation: FetchCancelHandle,
    early_result: Option<BackgroundNavigationEarlyResult>,
    load_inputs: TargetNavigationLoadInputs,
    method: String,
    raw_url: String,
    body: Option<Vec<u8>>,
    request_headers: moli_fetch::RequestHeaders,
    body_progress_source: MainDocumentBodyProgressSource,
    /// Browser-context transport/cache state shared with the resident engine.
    ///
    /// The detached job's NavigationEngine handle shares the resident target's
    /// Page policy while retaining this exact browser-resource runtime for the
    /// captured navigation.
    shared_resource_runtime: Option<moli_core::network::BrowserResourceRuntime>,
}

pub(crate) struct BackgroundStreamingResponseNavigationLoadJob {
    engine: NavigationEngine,
    page_reservation: RendererDocumentPreparationTarget,
    load_inputs: TargetNavigationLoadInputs,
    requested_url: Url,
    request_method: String,
    request_headers: moli_fetch::RequestHeaders,
    response: StreamingRawResponse,
    network_observation_journal: NetworkObservationJournal,
    response_code: Option<u16>,
    response_headers_override: Vec<(String, Vec<u8>)>,
    body_progress_source: MainDocumentBodyProgressSource,
    shared_resource_runtime: Option<moli_core::network::BrowserResourceRuntime>,
}

pub(crate) struct BackgroundNavigationEarlyResult {
    sender: BackgroundEventSender,
    navigate_id: u64,
    session_id: Option<String>,
    result_payload: Value,
}

pub(crate) struct BackgroundNavigationBodyCompletionSink {
    sender:
        tokio::sync::mpsc::UnboundedSender<crate::domains::page::BackgroundNavigationCompletion>,
    token: DocumentNavigationToken,
    state: NavigationDispatchState,
}

impl BackgroundNavigationBodyCompletionSink {
    pub(crate) fn new(
        sender: tokio::sync::mpsc::UnboundedSender<
            crate::domains::page::BackgroundNavigationCompletion,
        >,
        token: DocumentNavigationToken,
        state: NavigationDispatchState,
    ) -> Self {
        Self {
            sender,
            token,
            state,
        }
    }

    fn send(
        self,
        body: anyhow::Result<CapturedBody>,
        body_progress_source: MainDocumentBodyProgressSource,
        final_url: Url,
        response_headers: Vec<(String, Vec<u8>)>,
        response_from_cache: bool,
    ) {
        let _ = self.sender.send(
            crate::domains::page::BackgroundNavigationCompletion::main_document_body(
                self.token,
                self.state,
                body,
                false,
                body_progress_source,
                final_url,
                response_headers,
                response_from_cache,
            ),
        );
    }
}

impl BackgroundNavigationEarlyResult {
    pub(crate) fn new(
        sender: BackgroundEventSender,
        navigate_id: u64,
        session_id: Option<String>,
        result_payload: Value,
    ) -> Self {
        Self {
            sender,
            navigate_id,
            session_id,
            result_payload,
        }
    }

    fn emit(self) -> bool {
        let session_id = self.session_id;
        self.sender
            .send(BackgroundProtocolEvent::command_success(
                Some(self.navigate_id),
                session_id.as_deref(),
                self.result_payload,
            ))
            .is_ok()
    }
}

