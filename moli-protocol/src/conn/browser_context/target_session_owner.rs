use super::*;
use crate::automation::{DevToolsNetworkInterceptId, DevToolsNetworkResourceType};
use crate::conn::state::{
    BrowserContextPageStorageHandles, BrowserContextResourceStorageHandles, DevToolsSessionState,
    PageNavigationHistoryEntry, PageTargetHost, RendererMainDocumentCommitSeed, TargetFetchConfig,
    TargetNetworkPolicyState, TargetOwnerState, TargetPageAbsenceReason,
    TargetPageResidenceIdentity, TargetRuntimeSessionState, TargetRuntimeSlot,
};
use crate::conn::{
    BackgroundProtocolEvent, CommandOwnerScope, ConnectionNetworkRequestIdAllocator,
    DocumentStartScript, EmulatedDeviceMetrics, FetchInterceptionPattern, FetchRequestStage,
    InitialDocumentPageInstallResult, InitialDocumentPageOwner, LoadedNavigationPageCommit,
    LoadedNavigationRendererAttachmentCommit, NETWORK_ERROR_PAGE_URL, NetworkErrorPageNavigation,
    PausedDocumentTransfer, PendingFetchAuthNavigation, PendingFetchNavigation,
    PendingSubresourceFetchAuthRequest, PendingSubresourceFetchRequest,
    PendingSubresourceFetchResponseRequest, RuntimeBindingDefinition,
};
use moli_cookie_jar::{StoredCookieQueryReport, StoredCookieSetReport};
#[cfg(test)]
use moli_core::page::RendererServiceWorkerVersionStatus;
use moli_core::page::{
    BidiPreloadChannelHandoff, Page, RendererInspectorSessionRestoreSnapshot,
    RendererMainDocumentCommit, RendererPageCreationArtifacts, SubresourceResourceType,
};
use moli_core::runtime::RendererBrowserContextRuntimeOwnerAccess;
use moli_fetch::BrowserNavigationRequestKind;
use moli_page_types::DevToolsSessionKey;
use std::sync::Arc;
use url::Url;

include!("target_session_owner/types.rs");
include!("target_session_owner/inputs.rs");
include!("target_session_owner/canvas_backend.rs");
include!("target_session_owner/session_ref.rs");
include!("target_session_owner/session_mut.rs");
include!("target_session_owner/connection.rs");
include!("target_session_owner/tests.rs");
