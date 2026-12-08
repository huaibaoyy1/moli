#[cfg(feature = "devtools-protocol")]
use super::protocol_output::{RendererCommandResponseAuthority, RendererCommandResponseLease};
use super::*;
use crate::native_bridge::{
    PendingRuntimeObservableConsoleSourceEvent, RuntimeObservableContextToken,
};
#[cfg(feature = "devtools-protocol")]
use crate::page_task_queue::RendererOwnerWakeSender;
use crate::protocol_types::{
    ChildFrameDocumentOpenedSnapshot, ChildFrameTreeEventSnapshot, ChildFrameTreeSnapshot,
};
use crate::types::{ScriptObservableOutput, ScriptObservableOutputItem};
use anyhow::bail;
pub use moli_page_types::{
    DevToolsSessionKey, DocumentNodeObjectSnapshot, DocumentNodeSnapshot,
    RendererAgentAttachmentId, RendererDevToolsAgentToken,
};
#[cfg(feature = "devtools-protocol")]
pub use moli_page_types::{
    RendererDomDebuggerEventListenerBreakpoint, RendererDomDebuggerXhrBreakpoint,
    RendererInspectorProtocolConfiguration, RendererInspectorProtocolConfigurationCommand,
    RendererInspectorSessionRestoreSnapshot, V8InspectorSessionState,
};
use moli_shared_worker::SharedWorkerInstanceId;
use parking_lot::Mutex;
use serde_json::Value;
#[cfg(feature = "devtools-protocol")]
use serde_json::json;
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
};
#[cfg(feature = "devtools-protocol")]
use tokio::sync::oneshot;

mod auxiliary_document_response;
pub(crate) use auxiliary_document_response::AuxiliaryDocumentResponseReceiver;
pub use auxiliary_document_response::RendererAuxiliaryDocumentResponse;
mod element_click;
pub use element_click::{
    RendererElementClickError, RendererElementClickTarget, RendererPreparedPointerClick,
};

mod javascript_dialog;
mod popup_activation;
mod window_document_source;
pub use self::javascript_dialog::{
    RendererJavaScriptDialogId, RendererJavaScriptDialogSource, RendererPendingJavaScriptDialog,
};
pub use popup_activation::RendererPopupActivationParts;
pub use popup_activation::{
    RendererNavigationInitiator, RendererPendingPopupActivation, RendererPopupActivationSource,
    RendererPopupDisposition,
};
pub use window_document_source::RendererWindowDocumentSource;
