use std::{
    cell::RefCell,
    collections::{HashMap, HashSet, VecDeque},
    rc::Weak,
    sync::Arc,
};

use url::Url;

#[cfg(feature = "devtools-protocol")]
mod devtools_mutations;
mod document_write;
mod dom_facade;
mod events;
#[cfg(feature = "devtools-protocol")]
mod inspector_issues;
mod lifecycle;
mod main_parser_continuation;
mod meta_refresh;
mod mutation_commands;
mod parser_blocking;
mod parser_modulepreload;
mod query_facade;
mod runtime_core;
mod script_lifecycle;
mod script_scheduling;
mod security_policy;
#[path = "../stylesheet_runtime/mod.rs"]
mod stylesheet_runtime;

#[cfg(test)]
pub(crate) use mutation_commands::ParserPostStepRuntimeWorkForTest;
pub(crate) use mutation_commands::StyleCspMutations;
use mutation_commands::{ParserPostStepRuntimeWork, TreeAdoptionPlan};

pub(super) use super::host::EventTargetHandle;
use super::{
    context_bootstrap, custom_elements,
    host::{
        HostDocumentState, HostEventTargetRegistry, HostScriptScheduler, HostTimeoutRunResult,
        HostTimeoutScheduler, SelectorDebugCounters, SelectorDebugSnapshot, create_host_event,
        dispatch_public_event, dispatch_public_event_with_original_target, event_target_value,
        host_event_defaults,
    },
    mutation_coordinator::{MutationCoordinator, RuntimeMutationOptions},
    native_bridge::{self, JsContextHost},
    page_task_queue::{PageTask, PageTaskQueue, PostParseLifecycleWork, PostParsePageOwnedWork},
    planning::PreparedScript,
    runtime::RendererBrowserContextRuntime,
    stylesheet_blocking::{
        DocumentBlockingStylesheetSignature, StylesheetBlockingState, StylesheetBlockingStatus,
    },
    util::v8str,
};
#[cfg(test)]
use crate::dom::native::ShadowRootBindingSnapshot;
use crate::{
    dom::{
        NodeId,
        native::{
            DocumentReadyState, DomHost, DomMutationEffects, DomStylesheetOwnerChangeKind,
            NativeDom, NativeNodeId, Node,
        },
    },
    frame_owner_model::FrameDocumentTaskOwner,
    live_document_parser::{
        DocumentParserLifetime, DocumentParserRunState, DocumentParserSession,
        DocumentParserSessionControlHandle, ParserResumeOwner, ParserResumePermit,
        ParserSuspensionCause,
    },
    module_runtime::ModuleMapKey,
    network::ResourceRequestClient,
    parser::{HtmlParser, ParserInputContext, ParserInputSession},
    selector::{QueryEngine, SelectorError},
    service_worker_runtime::ServiceWorkerClientId,
    types::SubresourceResourceType,
};
#[cfg(feature = "devtools-protocol")]
pub(crate) use devtools_mutations::{
    DevToolsDomChildListMutationFact, DevToolsDomMutationFact,
};
#[cfg(feature = "devtools-protocol")]
pub(crate) use inspector_issues::PendingInspectorIssue;
pub(crate) use lifecycle::image_is_small_for_priority_boost;
pub(crate) use meta_refresh::{MetaRefreshNavigation, meta_referrer_policies_from_mutation};
use parser_blocking::{ParserInsertionWork, PendingParserBlockingWork, PendingParserInsertion};
pub(crate) use parser_modulepreload::MainDocumentModulepreloadFetchOutcome;
pub(crate) use script_lifecycle::{
    DeferredPageTask, DeferredPageTaskLane, DeferredPageTaskState, DocumentScriptLifecycle,
    FollowupPageTaskDisposition, PendingMainParserDeferredScriptStart, RuntimeScriptWorkPauseKind,
    RuntimeScriptWorkState, SharedRuntimeScriptWorkState, parser_prepared_script_page_owned_work,
    parser_script_preparation_failure_page_owned_work,
};
pub(crate) use security_policy::{
    DocumentConnectPolicySnapshot, DocumentContentSecurityPolicyCheck,
    DocumentContentSecurityPolicyViolation, DocumentCspContext, DocumentNavigationEmbeddingContext,
    DocumentSubresourceCspKind, create_content_security_policy_violation_event,
    document_content_security_policy_error_message,
};
pub(crate) use stylesheet_runtime::attribute_reprocesses_connected_stylesheet;
#[cfg(test)]
use stylesheet_runtime::{ConnectedLinkReadinessFetchOptions, ConnectedLoadParameters};
pub(crate) use stylesheet_runtime::{
    ConnectedLoadCompletion, LinkedStylesheetImportGraphCompletion,
    LiveStylesheetImportLoadCompletion, StylesheetImportCompletionAuthority,
    fetch_complete_stylesheet_import_graph, live_stylesheet_import_responses,
};
use stylesheet_runtime::{
    ConnectedLoadOperation, LinkedStylesheetImportGraphs, QueuedConnectedStyleLoad,
    StylesheetLinkClientIndex, StylesheetOwnerCspDisposition, StylesheetOwnerRuntimeStates,
};
pub(crate) use stylesheet_runtime::{
    ConnectedStyleEventElementKind, ConnectedStyleLoadEventAdmission, ConnectedStyleLoadEventPlan,
    ConnectedStyleLoadPrimeResult, InstallLinkedStylesheet, NativeModulepreloadLinkFetchOutcome,
    OwnerlessStylesheetAdmissionError, PendingNativeModulepreloadLinkEvent,
    PreparedConnectedStyleLoad, PreparedLinkedStylesheetResource, ReadyConnectedStyleLoad,
    StylesheetLinkClientTerminal,
};

#[cfg(feature = "devtools-protocol")]
pub(crate) use devtools_mutations::DevToolsDomPrepublishedRemoval;
