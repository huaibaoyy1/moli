use url::Url;

use crate::document_runtime::DocumentPolicyContainer;
use crate::dom::native::NativeNodeId;

pub(crate) type MessagePortId = moli_message_port::MessagePortId;
pub(crate) type BroadcastChannelId = moli_broadcast_channel::BroadcastChannelId;
pub(crate) type NetworkBodySourceId = u64;
pub(crate) type SharedNavigationResponseResult =
    std::sync::Arc<std::result::Result<NavigationResponse, String>>;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct DedicatedWorkerId(u64);

impl DedicatedWorkerId {
    pub(crate) fn new(raw: u64) -> Self {
        Self(raw)
    }

    pub(crate) fn as_u64(self) -> u64 {
        self.0
    }
}

impl std::fmt::Display for DedicatedWorkerId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ScriptErrorConstructorKind {
    Error,
    SyntaxError,
    TypeError,
    WebAssemblyCompileError,
    WebAssemblyLinkError,
    /// 保存在当前 isolate 中的原始异常；`syntax` 表示编译或链接错误，见 `crate::script_exception`。
    Original { id: u32, syntax: bool },
}

pub use moli_script::{
    ScriptElementClassificationInput, ScriptPreparationClassificationInput,
    classify_script_preparation,
};
#[cfg(test)]
pub use moli_script::{ScriptSchedulingInput, classify_script_mode};

#[allow(unused_imports)]
pub use crate::protocol_types::{
    ContentSecurityPolicyIssueSnapshot, ContentSecurityPolicyViolationType, DocumentStartScript,
    InspectorIssueSnapshot, InspectorSourceCodeLocationSnapshot, JsValueSnapshot,
    NavigationRedirect, NavigationResponse, PendingSubresourceAuthInfo,
    PendingSubresourceContinueEvent, PendingSubresourceContinueOutcome,
    PendingSubresourceFetchInfo, PendingSubresourceResponseInfo, QuirksModeIssueSnapshot,
    ScriptExecutionReport, ScriptKind, ScriptMode, ScriptNetworkOutput, ScriptNetworkOutputItem,
    ScriptObservableOutput, ScriptObservableOutputItem, ScriptRun, ScriptRunOutcome,
    ScriptSkipReason, ScriptSourceKind, SubresourceAuthChallenge, SubresourceAuthCredentials,
    SubresourceAuthScheme, SubresourceAuthTarget, SubresourceBodyFinished,
    SubresourceBodyFinishedResult, SubresourceDataReceived, SubresourceEventSourceMessageReceived,
    SubresourceJsonPathEquals, SubresourceJsonPathRegex, SubresourceNetworkOutcome,
    SubresourceNetworkRecord, SubresourceNetworkRequestHandle, SubresourceRequestInitiatorType,
    SubresourceRequestStarted, SubresourceResourceType, SubresourceResponseBody,
    SubresourceResponseBodyWriter, SubresourceResponseStarted, SubresourceResponseWaitCriteria,
    WebSocketFrameDirection, WebSocketFrameOpcode, WebSocketLifecycleEvent, WebSocketLifecycleKind,
    WebSocketNetworkEvent,
};

#[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
pub use crate::protocol_types::ScriptGlobalsSnapshotState;
