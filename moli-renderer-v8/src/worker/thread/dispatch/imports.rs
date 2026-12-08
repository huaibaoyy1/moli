use crate::web_api_interfaces;
use std::{
    cell::{Cell, RefCell},
    pin::pin,
    rc::Rc,
};

use tokio::sync::mpsc;

use moli_webapi_declare::WebApiObject;

use crate::callback_invocation::{CallbackInvocationOutcome, CallbackInvoker};
use crate::context_bootstrap::{
    EVENT_DISPATCHING_SLOT, EVENT_STOP_IMMEDIATE_PROPAGATION_SLOT, EVENT_STOP_PROPAGATION_SLOT,
    MessagePortDeliveryRunResult, SimpleObjectEventListenerSnapshot, dispatch_message_port_event_for_task,
    dispatch_service_worker_controller_change, ensure_message_port_wrapper_for_id,
    event_internal_bool_flag, mark_event_trusted, runtime_message_allowed_for_current_target,
    set_event_internal_flag, simple_object_event_listeners_snapshot,
    structured_deserialize_value_for_message_event,
};
use crate::exception_reporting::{
    CallbackExceptionLogLevel, V8ExceptionReport, log_unhandled_promise_rejection,
};
use crate::network_host::{
    MaterializedResponseBody, MaterializedResponseHead,
    build_navigation_preload_response_object_from_stream_for_request_mode,
    close_pending_network_body_stream, enqueue_pending_network_body_chunk,
    error_pending_network_body_stream_with_reason, materialize_response_object_body,
    materialize_response_object_body_with_chunk_callback,
    materialize_response_object_head_for_service_worker_respond_with,
    materialized_body_bytes_from_value, new_network_body_source_id,
    set_request_destination_for_service_worker_fetch_event,
    set_request_mode_for_service_worker_fetch_event,
    set_request_reload_navigation_for_service_worker_fetch_event,
};
use crate::runtime::{
    MaterializedServiceWorkerFetchResponseHead, ServiceWorkerEventId, ServiceWorkerFetchCompletion,
    ServiceWorkerFetchEvent, ServiceWorkerFetchResponse, ServiceWorkerFetchResult,
    ServiceWorkerFetchStreamChunk, ServiceWorkerFetchStreamStarted,
    ServiceWorkerLifecycleCompletion, ServiceWorkerLifecycleEvent, ServiceWorkerLifecycleEventKind,
    ServiceWorkerMessageCompletion, ServiceWorkerMessageEvent,
    ServiceWorkerNavigationPreloadFailure, ServiceWorkerNavigationPreloadResponseStarted,
    ServiceWorkerNavigationPreloadStreamChunk, ServiceWorkerNavigationPreloadStreamFinished,
    ServiceWorkerNotificationCompletion, ServiceWorkerNotificationEvent,
    ServiceWorkerPeriodicSyncCompletion, ServiceWorkerPeriodicSyncEvent,
    ServiceWorkerPushCompletion, ServiceWorkerPushEvent, ServiceWorkerSyncCompletion,
    ServiceWorkerSyncEvent, service_worker_exposed_client_id,
};
use crate::structured_clone::V8StructuredClonePayload;
use crate::types::{BroadcastChannelId, MessagePortId, NetworkBodySourceId};
use crate::util::{
    get_private_value, serialize_v8_array, set_private_value, throw_type_error, v8str,
};
use crate::webidl::v8_string;
use crate::worker::abort::{
    abort_worker_signal_by_id, worker_abort_error_value, worker_abort_signal_id,
};
use tracing::trace;

use super::super::global_scope::{
    PendingServiceWorkerFetchEvent, PendingServiceWorkerLifecycleEvent,
    PendingServiceWorkerMessageEvent, PendingServiceWorkerNavigationPreload,
    PendingServiceWorkerNotificationEvent, PendingServiceWorkerPeriodicSyncEvent,
    PendingServiceWorkerPushEvent, PendingServiceWorkerSyncEvent, WORKER_EXCEPTION_COLUMN_SLOT,
    WORKER_EXCEPTION_LINE_SLOT, WORKER_EXCEPTION_SOURCE_SLOT, WORKER_GLOBAL_LISTENERS_SLOT,
    get_worker_state, register_shared_worker_connection_port, worker_exception_report_target,
};
use super::super::handle::{
    WorkerErrorPhase, WorkerErrorSource, WorkerMessage, WorkerParentErrorEventKind,
    WorkerToParentMessage,
};
use super::super::timer_callback::WorkerTimerCallbackOutcome;
use super::ActiveTimer;
use super::WorkerExceptionError;

const SERVICE_WORKER_LIFECYCLE_EVENT_ID_SLOT: &str = "__lmServiceWorkerLifecycleEventId";
const SERVICE_WORKER_FETCH_EVENT_ID_SLOT: &str = "__lmServiceWorkerFetchEventId";
const SERVICE_WORKER_MESSAGE_EVENT_ID_SLOT: &str = "__lmServiceWorkerMessageEventId";
const SERVICE_WORKER_NOTIFICATION_EVENT_ID_SLOT: &str = "__lmServiceWorkerNotificationEventId";
const SERVICE_WORKER_PUSH_EVENT_ID_SLOT: &str = "__lmServiceWorkerPushEventId";
const SERVICE_WORKER_PUSH_MESSAGE_DATA_BYTES_SLOT: &str = "__lmServiceWorkerPushMessageDataBytes";
const SERVICE_WORKER_SYNC_EVENT_ID_SLOT: &str = "__lmServiceWorkerSyncEventId";
const SERVICE_WORKER_PERIODIC_SYNC_EVENT_ID_SLOT: &str = "__lmServiceWorkerPeriodicSyncEventId";
// Retain enough reported rejections to populate `rejectionhandled.reason`
// without letting long-lived workers accumulate unbounded promise state.
const MAX_REPORTED_WORKER_PROMISE_REJECTIONS: usize = 1024;

