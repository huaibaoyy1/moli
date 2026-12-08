use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::pin::Pin;
use std::ptr::NonNull;
use std::rc::Rc;
#[cfg(debug_assertions)]
use std::thread::ThreadId;

use anyhow::Context;

use super::access::run_named_owner_local_task;
use super::document_lifecycle_turn::DocumentLifecycleObserverOutcome;
use super::lifecycle_decision::PendingLifecycleDecision;
use super::navigation::{
    PageCreationNavigationFailureObserver, PageCreationNavigationFailurePublication,
    PageCreationNavigationFailurePublisher, PageCreationResolution, PageCreationRetirement,
    PageNavigationOwnerFailure, page_creation_navigation_failure_scope,
};
use super::owner::RendererCreateStreamingRawPageRequest;
use super::owner_deadline_index::OwnerDeadlineIndex;
use super::owner_local::RendererAttachedPage;
use super::owner_maintenance::{
    RendererOwnerMaintenanceTask, RendererPageOwnerMaintenanceResidence,
};
use super::page_entry_residence::{RendererPageEntryCheckout, RendererPageEntryRestore};
use super::page_turn_scheduler::{
    DocumentLifecycleClassReadiness, PageTurnAdmission, PageTurnClass, PageTurnScheduler,
    PageTurnTrigger, ScheduledPageTurnCheckout,
};
use super::page_vm::{
    DocumentLifecycleTurnAction, DocumentLifecycleTurnOutcome, DocumentLifecycleTurnReadiness,
    renderer_document_lifecycle_milestone_for_stage,
};
use super::phase_one::{ParseTimePageVmCreationOutcome, PendingPhaseOneResumeOutcome};
use super::*;
use crate::page_task_queue::{
    PostParsePageOwnedWork, RendererPageOwnedTaskSources, RendererPageSchedulerTask,
};
use crate::script_vm::{
    DocumentInspectorBinding, PendingRuntimeEvaluateCall, RendererDocumentIsolateBootstrap,
    RendererDocumentIsolateHandle, RendererDocumentIsolateReservationAccounting,
    RendererPageScriptEnvironment, RuntimeEvaluateResultMode,
};
use crate::{RendererNavigationReplyPolicy, RendererTopLevelNavigationDispatch};
use tokio::sync::oneshot;

mod auxiliary_pages;
mod bound;
mod entry;
mod navigation_follow;
mod phase_one;
#[cfg(test)]
mod tests;

pub(in crate::runtime) use bound::*;
#[cfg(test)]
use entry::RendererNavigationFollowState;
pub(in crate::runtime) use entry::{
    CommittedNavigationEntry, LivePageEntry, PublishedReplacementDocument, RetiringPageEntry,
};
pub(in crate::runtime) use navigation_follow::{
    LivePageNavigationFollowEntryAdvance, LivePageNavigationFollowOutcome,
    LivePageNavigationFollowTurn, commit_prepared_document_response_on_entry_via_local_task,
    follow_pending_location_navigation_one_turn_on_entry_via_local_task,
};
pub(in crate::runtime) use self::phase_one::{
    LivePagePendingNavigationPhaseOneAdvance, PendingPhaseOneEntryAdvance,
    advance_pending_phase_one_navigation_on_entry_via_local_task,
};


#[cfg(feature = "devtools-protocol")]
use super::page_vm::{PageVmRuntimeCommandLifecycleAdvance, PageVmRuntimeCommandOutputScopeId};
