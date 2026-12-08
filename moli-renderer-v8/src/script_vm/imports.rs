#[cfg(feature = "devtools-protocol")]
use crate::runtime::{
    RendererCountEntry, RendererMoliDomMemoryDiagnostics, RendererMoliMemoryDiagnostics,
    RendererMoliMemoryScopeDiagnostics, RendererMoliRuntimeMemoryDiagnostics,
    RendererPerformanceMetricSnapshot, RendererRuntimeHeapSpaceUsage, RendererRuntimeHeapUsage,
    RendererScriptExecutionMemoryDiagnostics, RendererScriptSourceMemoryDiagnostics,
};
#[cfg(feature = "devtools-protocol")]
use crate::{
    inspector_microtasks::with_scoped_inspector_microtasks,
    inspector_session::dispatch_with_runtime_defaults,
};
#[cfg(feature = "devtools-protocol")]
use crate::{
    runtime::{
        RendererRuntimeInspectorAsyncCompletion, RendererRuntimeInspectorMessage,
        RendererRuntimeInspectorResponseSender,
    },
    runtime_binding_data::{build_runtime_binding_data, runtime_binding_callback},
};
#[cfg(feature = "devtools-protocol")]
use moli_page_types::{
    RendererDomDebuggerDomBreakpointType, RendererDomDebuggerEventListenerBreakpoint,
    RendererDomDebuggerXhrBreakpoint, RendererInspectorProtocolConfiguration,
    V8InspectorSessionAttach,
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, HashMap},
    pin::pin,
    rc::Rc,
    time::Instant,
};

use crate::{
    DocumentStartScript,
    content_security_policy::ContentSecurityPolicyScriptElementRequest,
    dom::{
        NodeId,
        native::{Attribute, DomHost, DomMutationEffects, NativeDom, NativeNodeId},
    },
    frame_owner_model::{
        ChildDocumentModulatorStore, DocumentId, FrameDocumentTaskOwner, FrameOwnerStore,
        FrameRealmId, FrameScriptJob, FrameScriptJobKind,
    },
    network::{ResourceRequestClient, context::DocumentResourceLoader},
    page_task_queue::{
        PageRuntimeWakeSender, PageTask, PageTaskSender, PostParseLifecycleWork,
        RendererResourceCompletionSender, RuntimePageTaskSender,
    },
    runtime::{
        RendererBrowserContextRuntime, RendererRuntimeRealmInfo, RendererScrollIntoViewResult,
        SharedRendererBackendNodeRegistry,
    },
    script_provenance::CompiledStringProvenance,
    types::ScriptObservableOutput,
};
use anyhow::{Context, Result, anyhow};
#[cfg(feature = "devtools-protocol")]
use moli_page_types::DevToolsSessionKey;

#[cfg(feature = "devtools-protocol")]
use crate::{dom::native::NodeData, runtime::RuntimeConsoleMessageSnapshot};
#[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
use serde::Deserialize;
use serde_json::Value;
#[cfg(feature = "devtools-protocol")]
use serde_json::json;
use tracing::debug;
use url::Url;
