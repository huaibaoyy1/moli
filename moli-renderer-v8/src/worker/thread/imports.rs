use std::cell::RefCell;
use std::collections::VecDeque;
use std::pin::pin;
use std::rc::Rc;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

#[cfg(test)]
use crate::broadcast_channel_runtime::new_broadcast_channel_registry;
use crate::broadcast_channel_runtime::{
    BroadcastChannelStorageKey, SharedBroadcastChannelRegistry,
};
use crate::content_security_policy::{
    ContentSecurityPolicyDisposition, ContentSecurityPolicyRedirectStatus,
    ContentSecurityPolicyReportingEndpoints, ContentSecurityPolicyUrlViolation,
    content_security_policy_url_violation_with_redirect_status_disposition_and_reporting_endpoints,
};
use crate::context_bootstrap::flush_one_pending_file_reader;
use crate::exception_reporting::{V8ExceptionReport, build_event_handler_exception_report};
#[cfg(test)]
use crate::network::ResourceRequestClientOwner;
use crate::network::{
    ResourceRequestClient,
    context::{WorkerResourceLoader, WorkerResourceOwner},
    loads::{ResourceLoadDisposition, ResourceLoadKind},
};
use crate::runtime::RendererWorkerContextRuntime;
use crate::service_worker_runtime::{
    ServiceWorkerClientId, ServiceWorkerClientType, ServiceWorkerRuntimeService,
};
use parking_lot::Mutex;
use tokio::sync::mpsc;
use tracing::{debug, trace};

mod bootstrap;
mod dispatch;
mod isolate;
mod runtime_execution;
#[cfg(feature = "devtools-protocol")]
mod runtime_inspector;
mod runtime_loop;
mod timers;

pub(crate) use dispatch::dispatch_current_worker_callback_exception;
pub(in crate::worker) use dispatch::{install_service_worker_event_interfaces, service_worker_wait_until_callback};

use bootstrap::*;
use dispatch::{
    abort_service_worker_fetch_request_signal, cancel_service_worker_fetch_stream,
    create_script_origin, dispatch_broadcast_channel_event, dispatch_message_event,
    dispatch_message_port_event, dispatch_queued_worker_promise_rejections,
    dispatch_service_worker_controller_change_event, dispatch_service_worker_fetch_event,
    dispatch_service_worker_lifecycle_event, dispatch_service_worker_message_event,
    dispatch_service_worker_notification_event, dispatch_service_worker_periodic_sync_event,
    dispatch_service_worker_push_event, dispatch_service_worker_sync_event,
    dispatch_shared_worker_connect_event, dispatch_worker_error_event,
    dispatch_worker_exception_with_phase, dispatch_worker_exception_with_phase_and_source,
    enqueue_service_worker_navigation_preload_stream_chunk,
    fail_service_worker_navigation_preload_response,
    finish_service_worker_navigation_preload_stream, fire_timer_callback,
    install_worker_promise_rejection_dispatch,
    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections,
    queue_pending_worker_promise_rejection_task,
    report_exception_to_parent, start_service_worker_navigation_preload_response,
};
use isolate::WorkerIsolateState;
use moli_fetch::RequestCredentialsMode;
use moli_storage_key::MoliStorageKey;
#[cfg(feature = "devtools-protocol")]
use runtime_inspector::WorkerRuntimeInspector;

use super::global_scope::{
    WorkerFetchEvent, WorkerGlobalState, WorkerIsolateTimerQueues, WorkerOpfsCompletion,
    WorkerWebCryptoCompletion, WorkerXhrCompletion, close_worker_owned_broadcast_channels,
    close_worker_owned_message_ports, continue_pending_worker_csp_report,
    continue_pending_worker_fetch, continue_pending_worker_fetch_response,
    continue_pending_worker_xhr, continue_pending_worker_xhr_response,
    dispatch_nested_worker_event, dispatch_worker_csp_violation_event,
    dispatch_worker_websocket_event, drain_service_worker_client_focus_result,
    drain_service_worker_client_navigate_result, drain_service_worker_client_query_result,
    drain_service_worker_clients_open_window_result, drain_service_worker_get_notifications_result,
    drain_service_worker_periodic_sync_get_tags_result,
    drain_service_worker_periodic_sync_registration_result,
    drain_service_worker_periodic_sync_unregistration_result,
    drain_service_worker_push_get_subscription_result, drain_service_worker_push_subscribe_result,
    drain_service_worker_push_unsubscribe_result, drain_service_worker_show_notification_result,
    drain_service_worker_sync_get_tags_result, drain_service_worker_sync_registration_result,
    drain_worker_fetch_completion, drain_worker_opfs_completion, drain_worker_webcrypto_completion,
    drain_worker_xhr_completion, fail_pending_worker_csp_report, fail_pending_worker_fetch,
    fail_pending_worker_fetch_auth, fail_pending_worker_fetch_response, fail_pending_worker_xhr,
    fail_pending_worker_xhr_auth, fail_pending_worker_xhr_response,
    fulfill_pending_worker_csp_report, fulfill_pending_worker_fetch,
    fulfill_pending_worker_fetch_response, fulfill_pending_worker_xhr,
    fulfill_pending_worker_xhr_response, install_worker_global_scope,
    prepare_worker_global_scope_templates, service_worker_fetch_handler_type,
};
#[cfg(feature = "devtools-protocol")]
use super::handle::WorkerRuntimeInspectorMessageBatch;
use super::handle::{
    WorkerBootstrapCompletion, WorkerBootstrapFailure, WorkerBootstrapSuccess,
    WorkerDevToolsHandle, WorkerErrorPhase, WorkerErrorSource, WorkerFetchHandlerType,
    WorkerHandle, WorkerMessage, WorkerNetworkPolicy, WorkerParentErrorEventKind,
    WorkerScriptResource, WorkerToParentMessage,
};
use super::inspector_task_runner::WorkerInspectorTaskRunner;
#[cfg(feature = "devtools-protocol")]
use super::inspector_task_runner::{WorkerInspectorTask, WorkerInspectorTaskMode};
use super::module_runtime::{
    WorkerBootstrapError, WorkerDynamicModuleImportAdvance, WorkerModuleBootstrapResume,
    WorkerModuleBootstrapStart, WorkerModuleEvaluationCompletion, WorkerModuleFetchedSource,
    WorkerModuleGraphFetchBatch, WorkerModuleGraphFetchCompletion, WorkerModuleGraphFetchCspSource,
    WorkerModuleGraphFetchRequest, WorkerModulePendingBootstrap, WorkerModuleSource,
    evaluate_module_worker_bootstrap_source, install_classic_worker_dynamic_module_runtime,
    resume_worker_dynamic_module_evaluation, resume_worker_dynamic_module_fetch,
    run_next_worker_dynamic_module_import, worker_dynamic_module_import_waits_for_fetch,
    worker_has_pending_dynamic_module_imports, worker_has_runnable_dynamic_module_imports,
};
