#[cfg(any(test, feature = "devtools-protocol"))]
use super::diagnostics::{
    ServiceWorkerMainScriptUpdateCheckDiagnostics, ServiceWorkerRegistrationDiagnostics,
    ServiceWorkerRuntimeDiagnostics, ServiceWorkerScriptResourceDiagnostics,
    ServiceWorkerVersionDiagnostics,
};
#[cfg(any(test, feature = "devtools-protocol"))]
use super::pending_clear::pending_clear_phase_for_registration_locked;
#[cfg(feature = "devtools-protocol")]
use super::state::ServiceWorkerDevToolsRelatedPauseOnStartPolicy;
#[cfg(feature = "devtools-protocol")]
use crate::runtime::RendererRuntimeInspectorMessage;
#[cfg(feature = "devtools-protocol")]
use crate::worker::WorkerRuntimeInspectorMessageBatch;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    sync::{Arc, atomic::Ordering},
};

use url::Url;

use crate::{
    network::ResourceRequestClient,
    page_task_queue::RendererPageServiceWorkerTaskSender,
    runtime::{
        RendererBrowserContextRuntime, RendererServiceWorkerConsoleMessage,
        RendererServiceWorkerExceptionMessage, RendererServiceWorkerFetchDiagnostic,
        RendererServiceWorkerRunIdentity, RendererWorkerContextRuntime,
    },
    structured_clone::V8StructuredClonePayload,
    types::{
        AsyncSubresourceFetchCompletion, ServiceWorkerClientFocusCompletion,
        ServiceWorkerClientFocusRequestCompletion, ServiceWorkerClientNavigateCompletion,
        ServiceWorkerClientNavigateRequestCompletion, ServiceWorkerClientsOpenWindowCompletion,
        ServiceWorkerClientsOpenWindowRequestCompletion, ServiceWorkerLifecycleClientEvent,
        ServiceWorkerReadyCompletion,
    },
    worker::{
        WorkerBootstrapFailure, WorkerConsoleMessage, WorkerErrorPhase, WorkerErrorSource,
        WorkerNetworkPolicy, WorkerParentErrorEventKind, WorkerScriptKind, WorkerScriptResource,
    },
};

use super::{
    clients::{
        ServiceWorkerClientFrameType, ServiceWorkerClientQuery, ServiceWorkerClientQueryKind,
        ServiceWorkerClientQueryOptions, ServiceWorkerClientQueryResult,
        ServiceWorkerClientQueryType, ServiceWorkerClientSnapshot, ServiceWorkerClientType,
        ServiceWorkerClientVisibilityState, allocate_service_worker_exposed_client_id,
        service_worker_current_url_for_creation_url, service_worker_exposed_client_id,
    },
    errors::ServiceWorkerRegistrationError,
    events::{
        MaterializedServiceWorkerFetchResponseHead, ServiceWorkerClientFocus,
        ServiceWorkerClientFocusError, ServiceWorkerClientFocusResult, ServiceWorkerClientMessage,
        ServiceWorkerClientNavigate, ServiceWorkerClientNavigateError,
        ServiceWorkerClientNavigateResult, ServiceWorkerClientsOpenWindow,
        ServiceWorkerClientsOpenWindowError, ServiceWorkerClientsOpenWindowResult,
        ServiceWorkerCloseNotification, ServiceWorkerDirectFetchResult,
        ServiceWorkerFetchCompletion, ServiceWorkerFetchDispatch, ServiceWorkerFetchEvent,
        ServiceWorkerFetchResponse, ServiceWorkerFetchResult, ServiceWorkerFetchStreamChunk,
        ServiceWorkerFetchStreamStarted, ServiceWorkerGetNotifications,
        ServiceWorkerGetNotificationsResult, ServiceWorkerLifecycleCompletion,
        ServiceWorkerLifecycleEvent, ServiceWorkerLifecycleEventKind,
        ServiceWorkerMessageCompletion, ServiceWorkerMessageEvent, ServiceWorkerNotificationAction,
        ServiceWorkerNotificationCompletion, ServiceWorkerNotificationEvent,
        ServiceWorkerNotificationEventKind, ServiceWorkerNotificationMetadata,
        ServiceWorkerNotificationSnapshot, ServiceWorkerPeriodicSyncCompletion,
        ServiceWorkerPeriodicSyncEvent, ServiceWorkerPeriodicSyncGetTags,
        ServiceWorkerPeriodicSyncGetTagsResult, ServiceWorkerPeriodicSyncRegistration,
        ServiceWorkerPeriodicSyncRegistrationResult, ServiceWorkerPeriodicSyncUnregistration,
        ServiceWorkerPeriodicSyncUnregistrationResult, ServiceWorkerPushCompletion,
        ServiceWorkerPushEvent, ServiceWorkerPushGetSubscription,
        ServiceWorkerPushGetSubscriptionResult, ServiceWorkerPushSubscribe,
        ServiceWorkerPushSubscribeResult, ServiceWorkerPushSubscriptionSnapshot,
        ServiceWorkerPushUnsubscribe, ServiceWorkerPushUnsubscribeResult,
        ServiceWorkerShowNotification, ServiceWorkerShowNotificationResult,
        ServiceWorkerSyncCompletion, ServiceWorkerSyncEvent, ServiceWorkerSyncGetTags,
        ServiceWorkerSyncGetTagsResult, ServiceWorkerSyncRegistration,
        ServiceWorkerSyncRegistrationResult, ServiceWorkerWorkerMessage,
    },
    functional_events::{
        ServiceWorkerNotificationRecord, ServiceWorkerPeriodicSyncRegistrationRecord,
        ServiceWorkerSyncRegistrationRecord,
    },
    host::{RendererServiceWorkerHost, SharedRendererServiceWorkerHost},
    ids::{
        ServiceWorkerClientId, ServiceWorkerEventId, ServiceWorkerRegistrationId,
        ServiceWorkerVersionId,
    },
    jobs::{
        ServiceWorkerAbortedJob, ServiceWorkerLaunchParams,
        ServiceWorkerMainScriptUpdateCheckStart, ServiceWorkerPendingMainScriptUpdateCheck,
        ServiceWorkerPendingRegisterJob, ServiceWorkerQueuedJob, ServiceWorkerQueuedRegisterJob,
        ServiceWorkerRegisterJob, ServiceWorkerRegistrationKey, ServiceWorkerUnregisterJob,
        ServiceWorkerUnregisterStart, ServiceWorkerVersionLaunchConfig,
    },
    matching::service_worker_scope_matches_url,
    owner_wake::{ServiceWorkerRuntimeOwnerWake, ServiceWorkerRuntimeOwnerWakeSender},
    pending_clear::{
        ServiceWorkerPendingClearAction, execute_pending_clear_locked,
        registration_ready_to_delete_locked,
    },
    registration::{
        ServiceWorkerNavigationPreloadState, ServiceWorkerNavigationPreloadStateError,
        ServiceWorkerRegistration, ServiceWorkerUpdateViaCache,
    },
    resource_store::SharedServiceWorkerResourceStore,
    run_owner::ServiceWorkerRunOwner,
    script_loading::{
        LoadedServiceWorkerScript, ServiceWorkerScriptLoadParams, ServiceWorkerScriptResource,
        ServiceWorkerScriptUpdateCheckChange, ServiceWorkerScriptUpdateCheckCompletion,
        ServiceWorkerScriptUpdateCheckFailure, ServiceWorkerScriptUpdateCheckFailureStatus,
        ServiceWorkerScriptUpdateCheckParams, ServiceWorkerScriptUpdateCheckResult,
        load_service_worker_script_update_check,
    },
    service_lane::ServiceWorkerServiceLane,
    snapshots::{
        ServiceWorkerControlState, ServiceWorkerRegistrationSnapshot, ServiceWorkerVersionSnapshot,
    },
    start_completion::ServiceWorkerRuntimeCompletion,
    state::{
        LifecycleProgress, ServiceWorkerClient, ServiceWorkerClientEndpoint,
        ServiceWorkerControllerChangeDelivery, ServiceWorkerFetchJob,
        ServiceWorkerLifecycleNotificationDelivery, ServiceWorkerLifecycleStart,
        ServiceWorkerLifecycleWatcher, ServiceWorkerMessageStart, ServiceWorkerNotificationStart,
        ServiceWorkerPeriodicSyncStart, ServiceWorkerPushStart, ServiceWorkerQueuedLaunch,
        ServiceWorkerReadyJob, ServiceWorkerRuntimeInner, ServiceWorkerRuntimeState,
        ServiceWorkerSyncStart, WeakServiceWorkerRuntimeService,
    },
    version::{
        ServiceWorkerFetchHandlerExistence, ServiceWorkerFetchHandlerType,
        ServiceWorkerIdleTimeout, ServiceWorkerIdleTimeoutToken, ServiceWorkerPendingStartEvent,
        ServiceWorkerVersion, ServiceWorkerVersionLifecycleState, ServiceWorkerVersionRunningState,
        ServiceWorkerVersionStartFailure,
    },
};

mod client_registry;
mod client_requests;
mod context_shutdown;
#[cfg(feature = "devtools-protocol")]
mod devtools_commands;
#[cfg(any(test, feature = "devtools-protocol"))]
mod diagnostics_snapshot;
mod event_completion;
mod event_dispatch;
mod event_start;
mod fetch_settlement;
mod functional_requests;
mod idle_scheduling;
mod lifecycle_completion;
mod lifecycle_requests;
mod registration_jobs;
mod registration_lookup;
mod registration_store;
mod runtime_protocol;
mod service_lane_completions;
mod worker_completion;
use client_registry::{
    claim_live_scope_clients_locked, controller_change_deliveries_for_controlled_clients_locked,
    service_worker_client_snapshot, service_worker_client_snapshot_with_controlled,
};
use registration_lookup::{
    active_registration_id_for_scope_locked, select_controller_for_new_client_locked,
    service_worker_registration_can_see_client, service_worker_registration_matches_client,
    service_worker_registration_matches_url,
};
use registration_store::bump_registration_last_update_check_time_locked;

#[cfg(test)]
use std::time::Duration;

#[cfg(test)]
use super::functional_events::ServiceWorkerTagDispatchState;
#[cfg(test)]
use super::resource_store::{
    ServiceWorkerStoredRegistration, new_shared_service_worker_resource_store,
};
#[cfg(test)]
use crate::types::AsyncSubresourceNetworkContext;

const SERVICE_WORKER_DEFAULT_IDLE_DELAY_MS: u64 = 30_000;
const SERVICE_WORKER_JOB_ABORTED_ERROR: &str = "service worker job was aborted";
#[cfg(feature = "devtools-protocol")]
const SERVICE_WORKER_FORCE_UPDATE_DEVTOOLS_CONSOLE_MESSAGE: &str = concat!(
    "warn: ",
    "Service Worker was updated because \"Update on reload\" was ",
    "checked in the DevTools Application panel."
);
#[cfg(test)]
use super::pending_clear::SERVICE_WORKER_REGISTRATION_DELETED_FETCH_ERROR;
