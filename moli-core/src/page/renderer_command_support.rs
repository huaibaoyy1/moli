use std::sync::Arc;

use anyhow::Result;
use url::Url;

use super::dom_protocol_support::DocumentNodeObjectSnapshot;
use super::protocol_support::{
    ChildFrameTreeSnapshot, ScriptExecutionReport, ScriptObservableOutputItem,
    SubresourceNetworkRecord, WebSocketLifecycleEvent, WebSocketNetworkEvent,
};
use super::{CompletedPageCommand, Page, PendingPageCommand};
use crate::renderer::{
    RendererAutofillTriggerOutcome, RendererAutofillTriggerRequest,
    RendererCaptureScreencastFrameReply, RendererCaptureScreencastFrameRequest,
    RendererCaptureScreenshotReply, RendererCaptureScreenshotRequest,
    RendererDocumentChildNodeSnapshotEvents, RendererDocumentHitTestResult,
    RendererDocumentNodeAttributesResolution, RendererDocumentNodeClientRect,
    RendererDocumentNodeGeometry, RendererDocumentNodePropertyResolution,
    RendererDocumentNodeReference, RendererDocumentNodeTextResolution,
    RendererDocumentQuerySelectorResolution,
    RendererDocumentQuerySelectorWithChildNodeSnapshotEvents, RendererDomAttributeMutation,
    RendererDomAttributeMutationOutcome, RendererDomEdit, RendererDomEditOutcome,
    RendererDomFocusOutcome, RendererDomNodeReference, RendererDomSnapshotCaptureOptions,
    RendererDomSnapshotCapturePayload, RendererLayoutMetrics, RendererPageCommand,
    RendererPageDumpOptions, RendererPageReply, RendererPageState,
};
#[cfg(any(test, feature = "devtools-protocol"))]
use crate::renderer::{
    RendererRuntimeRemoteObject, RendererDocumentFrontendNodeIdsResolution,
    RendererDomBidiNodeBindingResolution, RendererDomBidiNodeSharedIdResolution,
    RendererDomFrontendNodeBindingResolution, RendererDomNodeStackTraceResolution,
    RendererDomSearchRegistration, RendererDomSearchResultsResolution,
    RendererStyleSheetInventoryUpdate, RendererStyleSheetPayload,
};

mod state;
mod dom;
mod capture;
#[cfg(any(test, feature = "devtools-protocol"))]
mod styles;
#[cfg(any(test, feature = "devtools-protocol"))]
mod devtools;

pub use state::{DocumentNodeClientRectResolution, PageObservableOutputUpdate, TestingOutcome};
#[cfg(any(test, feature = "devtools-protocol"))]
pub use state::DocumentNodeRuntimeObjectResolution;
