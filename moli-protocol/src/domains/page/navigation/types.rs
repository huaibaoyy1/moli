use crate::automation::{
    AutomationCommand, AutomationResult, DevToolsError, DevToolsErrorKind, DevToolsFrameId,
    DevToolsGetNavigationHistoryCommand, DevToolsGetNavigationHistoryResult,
    DevToolsHistoryTraversalDestination, DevToolsLoaderId, DevToolsNavigateCommand,
    DevToolsNavigateResult, DevToolsNavigationHistoryEntry, DevToolsNavigationId,
    DevToolsNavigationWait, DevToolsReloadCommand, DevToolsTargetId,
    DevToolsTraverseHistoryCommand, DevToolsTraverseHistoryResult, FrontendProtocol,
    SameDocumentNavigationEvent, webdriver_bidi_navigation_id_from_loader_id,
};
use chromiumoxide_cdp::cdp::browser_protocol::page::{
    NavigateParams, NavigateToHistoryEntryParams, ReloadParams,
};
use moli_core::page::{ChildFrameDocumentOpenedSnapshot, CompletedPageCommand, PendingPageCommand};
use moli_fetch::NET_ERR_ABORTED_ERROR_TEXT;
use moli_url_policy::{LocalFileNavigationAccess, route_navigation_url};
use serde_json::{Value, json};
use url::Url;

use crate::conn::{
    BackgroundNavigationClaimError, BackgroundNavigationLoadJob, BackgroundProtocolEvent,
    CapturedBody, CdpConnection, CdpSessionRoute, Cmd, CommandDispatchContext, CommandOwnerScope,
    DocumentNavigationToken, FetchRequestStage, NavigationDispatchState, NavigationLoadOutcome,
    NavigationRequestLoadPolicy, NavigationResultProjection,
    NavigationSourceDocumentSecurityContext, PendingFetchNavigation, ResponseStageUrlMatchPolicy,
    monotonic_timestamp_seconds,
};
use moli_cookie_jar::{NetworkCookieRequestContext, StoredCookieQueryReport};

use crate::domains::{
    activity,
    command_output::{CommandOutputBuffer, CommandOutputPlan},
    fetch, network,
};

use super::{
    LOADER_ID, PageCommandTaskStep,
    child_frame_activity::{
        PagePreparedChildFrameActivity, PagePreparedChildFrameDocumentActivity,
        PagePreparedChildFrameTreeEvent,
    },
    child_frame_security_identity,
    lifecycle::{
        NavigationStartInitiator, emit_child_frame_document_open_completed_background_events,
        emit_child_frame_document_opened_background_events, emit_child_frame_lifecycle_terminal,
        emit_child_frame_navigation_commit, emit_navigation_started_background_events,
    },
    navigation_commit::{commit_download_navigation_async, commit_loaded_navigation_async},
};

pub(super) struct PendingNavigateLoadCommand {
    prefix_events: Vec<BackgroundProtocolEvent>,
    token: DocumentNavigationToken,
    state: NavigationDispatchState,
    job: BackgroundNavigationLoadJob,
}

pub(super) struct CompletedNavigateLoadCommand {
    prefix_events: Vec<BackgroundProtocolEvent>,
    token: DocumentNavigationToken,
    state: NavigationDispatchState,
    navigation: anyhow::Result<NavigationLoadOutcome>,
}

pub(super) struct PendingChildFrameNavigateCommand {
    prefix_events: Vec<BackgroundProtocolEvent>,
    pending: PendingPageCommand,
    activity_binding: crate::conn::TargetRootDocumentProtocolAttachmentIdentity,
    url: String,
    wait: DevToolsNavigationWait,
    result_payload: Value,
}

pub(super) struct PendingSameDocumentNavigateCommand {
    pending: PendingPageCommand,
    result_payload: Value,
}

pub(super) struct CompletedChildFrameNavigateCommand {
    prefix_events: Vec<BackgroundProtocolEvent>,
    completed: Result<CompletedPageCommand, String>,
    activity_binding: crate::conn::TargetRootDocumentProtocolAttachmentIdentity,
    url: String,
    wait: DevToolsNavigationWait,
    result_payload: Value,
}

pub(super) struct CompletedSameDocumentNavigateCommand {
    completed: Result<CompletedPageCommand, String>,
    result_payload: Value,
}

pub(super) struct PendingContinueNavigationWithoutRequestPauseCommand {
    prefix_events: Vec<BackgroundProtocolEvent>,
    pending: PendingFetchNavigation,
}

pub(super) struct CompletedContinueNavigationWithoutRequestPauseCommand {
    prefix_events: Vec<BackgroundProtocolEvent>,
    pending: PendingFetchNavigation,
}

struct HistoryTraversalUrlFallback {
    entry_id: i32,
    url: String,
    owner: CommandOwnerScope,
    result_projection: NavigationResultProjection,
    reloaded_after_crash_session_ids: Vec<Option<String>>,
    allow_background_navigation: bool,
}

pub(super) struct PendingSameDocumentHistoryTraversalCommand {
    pending: PendingPageCommand,
    fallback: HistoryTraversalUrlFallback,
}

pub(super) struct CompletedSameDocumentHistoryTraversalCommand {
    completed: Result<CompletedPageCommand, String>,
    fallback: HistoryTraversalUrlFallback,
}

impl CompletedChildFrameNavigateCommand {
    pub(super) fn renderer_output_predecessor(&self) -> Option<moli_core::RendererOutputFence> {
        self.completed
            .as_ref()
            .ok()
            .and_then(CompletedPageCommand::renderer_output_predecessor)
    }
}

impl CompletedSameDocumentNavigateCommand {
    pub(super) fn renderer_output_predecessor(&self) -> Option<moli_core::RendererOutputFence> {
        self.completed
            .as_ref()
            .ok()
            .and_then(CompletedPageCommand::renderer_output_predecessor)
    }
}

impl CompletedSameDocumentHistoryTraversalCommand {
    pub(super) fn renderer_output_predecessor(&self) -> Option<moli_core::RendererOutputFence> {
        self.completed
            .as_ref()
            .ok()
            .and_then(CompletedPageCommand::renderer_output_predecessor)
    }
}

impl PendingNavigateLoadCommand {
    pub(super) async fn wait(self) -> CompletedNavigateLoadCommand {
        let (navigation, _early_result_sent) = self.job.run(None).await;
        CompletedNavigateLoadCommand {
            prefix_events: self.prefix_events,
            token: self.token,
            state: self.state,
            navigation,
        }
    }
}

impl PendingChildFrameNavigateCommand {
    pub(super) async fn wait(self) -> CompletedChildFrameNavigateCommand {
        CompletedChildFrameNavigateCommand {
            prefix_events: self.prefix_events,
            completed: self.pending.wait().await.map_err(|error| error.to_string()),
            activity_binding: self.activity_binding,
            url: self.url,
            wait: self.wait,
            result_payload: self.result_payload,
        }
    }
}

impl PendingSameDocumentNavigateCommand {
    pub(super) async fn wait(self) -> CompletedSameDocumentNavigateCommand {
        CompletedSameDocumentNavigateCommand {
            completed: self.pending.wait().await.map_err(|error| error.to_string()),
            result_payload: self.result_payload,
        }
    }
}

impl PendingContinueNavigationWithoutRequestPauseCommand {
    pub(super) async fn wait(self) -> CompletedContinueNavigationWithoutRequestPauseCommand {
        CompletedContinueNavigationWithoutRequestPauseCommand {
            prefix_events: self.prefix_events,
            pending: self.pending,
        }
    }
}

impl PendingSameDocumentHistoryTraversalCommand {
    pub(super) async fn wait(self) -> CompletedSameDocumentHistoryTraversalCommand {
        CompletedSameDocumentHistoryTraversalCommand {
            completed: self.pending.wait().await.map_err(|error| error.to_string()),
            fallback: self.fallback,
        }
    }
}

pub(super) enum NavigateCommandStart {
    CompletePlan(CommandOutputPlan),
    CompleteImmediate(CommandOutputPlan),
    PendingLoad(Box<PendingNavigateLoadCommand>),
    PendingChildFrame(Box<PendingChildFrameNavigateCommand>),
    PendingSameDocument(Box<PendingSameDocumentNavigateCommand>),
    PendingContinueWithoutRequestPause(Box<PendingContinueNavigationWithoutRequestPauseCommand>),
}

const CHILD_FRAME_NAVIGATION_LOAD_GATE_TIMEOUT: std::time::Duration =
    std::time::Duration::from_secs(30);

#[derive(Debug, Clone)]
struct DirectNavigationResult {
    protocol: FrontendProtocol,
    result_kind: DevToolsNavigationCommandResultKind,
    url: String,
    frame_id: Option<DevToolsFrameId>,
    loader_id: Option<DevToolsLoaderId>,
    navigation_id: Option<DevToolsNavigationId>,
    error_text: Option<String>,
    is_download: Option<bool>,
}

impl DirectNavigationResult {
    fn navigate(
        protocol: FrontendProtocol,
        frame_id: Option<&str>,
        loader_id: Option<&str>,
        url: impl Into<String>,
    ) -> Self {
        let navigation_id = if protocol == FrontendProtocol::WebDriverBidi {
            loader_id.map(webdriver_bidi_navigation_id_from_loader_id)
        } else {
            None
        };
        Self {
            protocol,
            result_kind: DevToolsNavigationCommandResultKind::Navigate,
            url: url.into(),
            frame_id: if protocol == FrontendProtocol::WebDriverBidi {
                None
            } else {
                frame_id.map(DevToolsFrameId::from)
            },
            loader_id: if protocol == FrontendProtocol::WebDriverBidi {
                None
            } else {
                loader_id.map(DevToolsLoaderId::from)
            },
            navigation_id,
            error_text: None,
            is_download: None,
        }
    }

    fn empty() -> Self {
        Self {
            protocol: FrontendProtocol::Cdp,
            result_kind: DevToolsNavigationCommandResultKind::Empty,
            url: String::new(),
            frame_id: None,
            loader_id: None,
            navigation_id: None,
            error_text: None,
            is_download: None,
        }
    }

    fn traverse_history(protocol: FrontendProtocol, same_document: bool) -> Self {
        Self {
            protocol,
            result_kind: DevToolsNavigationCommandResultKind::TraverseHistory { same_document },
            url: String::new(),
            frame_id: None,
            loader_id: None,
            navigation_id: None,
            error_text: None,
            is_download: None,
        }
    }

    fn set_history_traversal_same_document(&mut self, same_document: bool) {
        if matches!(
            self.result_kind,
            DevToolsNavigationCommandResultKind::TraverseHistory { .. }
        ) {
            self.result_kind =
                DevToolsNavigationCommandResultKind::TraverseHistory { same_document };
        }
    }

    fn set_navigation_identity(&mut self, frame_id: &str, loader_id: &str) {
        if self.protocol != FrontendProtocol::WebDriverBidi {
            self.frame_id = Some(DevToolsFrameId::from(frame_id));
            self.loader_id = Some(DevToolsLoaderId::from(loader_id));
        }
        self.navigation_id = (self.protocol == FrontendProtocol::WebDriverBidi)
            .then(|| webdriver_bidi_navigation_id_from_loader_id(loader_id));
    }

    fn set_url(&mut self, url: String) {
        self.url = url;
    }

    fn set_cdp_navigation_aborted(&mut self, frame_id: &str) {
        self.frame_id = Some(DevToolsFrameId::from(frame_id));
        self.loader_id = None;
        self.error_text = Some(NET_ERR_ABORTED_ERROR_TEXT.to_owned());
        self.is_download = Some(false);
    }

    fn ensure_navigation_id_from_loader(&mut self, loader_id: Option<String>) {
        if self.navigation_id.is_none() {
            self.navigation_id = loader_id
                .as_deref()
                .map(webdriver_bidi_navigation_id_from_loader_id);
        }
    }

    fn into_result(self) -> AutomationResult {
        match self.result_kind {
            DevToolsNavigationCommandResultKind::Empty => AutomationResult::Empty,
            DevToolsNavigationCommandResultKind::TraverseHistory { same_document } => {
                AutomationResult::TraverseHistory(DevToolsTraverseHistoryResult { same_document })
            }
            DevToolsNavigationCommandResultKind::Navigate => {
                AutomationResult::Navigate(DevToolsNavigateResult {
                    navigation_id: self.navigation_id,
                    frame_id: self.frame_id,
                    loader_id: self.loader_id,
                    url: self.url,
                    error_text: self.error_text,
                    is_download: self.is_download,
                })
            }
        }
    }
}

