#[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
use crate::types::JsValueSnapshot;
use super::native_bridge::element::ClientRect;
use super::{
    context_bootstrap::{global_location_href, set_window_navigator_identity, sync_global_location_runtime_state},
    custom_elements,
    document_runtime::{CurrentScriptContextSpec, DocumentRuntime, DomHandle},
    dom::native::ShadowRootInclusion,
    host::ScriptHandleSource,
    host::{HostTimeoutRunResult, ScriptEventKind, ScriptEventTask},
    module_runtime::{
        ModuleScriptExecutionOutcome, ModuleSource, execute_external_module_script_graph,
        execute_module_script_source, register_import_map_source,
    },
    native_bridge::{
        JsContextHost, JsContextHostBridgeRef, RuntimeObservableContextToken,
        SharedPrebootstrappedChildDefaultContexts,
    },
    planning::PreparedScript,
    renderer_resource_scheduler::RendererResourceScheduler,
    runtime::{
        RendererInputDispatchOutcome, RendererPageContextCancelReason,
        RendererPageContextCancelSender, RendererRuntimeObservableSourceQueue,
        renderer_page_context_cancel_channel,
    },
    types::{ScriptKind, ScriptMode, ScriptSourceKind, SubresourceResourceType},
};
#[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
use crate::util::v8_string;
#[cfg(feature = "devtools-protocol")]
use crate::{
    native_bridge::node_runtime_and_handle_from_object,
    runtime::{RendererActivityDiagnostics, RendererPageDiagnosticsSnapshot},
};

#[cfg(test)]
use super::native_bridge::PendingRuntimeBindingCall;
#[cfg(test)]
use super::types::{PendingSubresourceContinueEvent, PendingSubresourceFetchInfo};

use crate::module_script_continuation::{
    ModuleScriptCompletionOwner, ModuleScriptContinuation, ModuleScriptContinuationGraphAdvance,
};

mod app_manifest;
mod autofill;
#[cfg(feature = "devtools-protocol")]
mod blob_inspector;
mod broadcast_channel_delivery;
mod child_classic_document_script;
mod child_classic_source_load;
mod child_document_event;
mod child_document_lifecycle;
pub(crate) use child_document_lifecycle::ChildDocumentLifecycleRunOutcome;
mod child_document_modulator;
mod child_document_script_owner_hooks;
mod child_document_script_scheduler;
mod child_document_script_task_effect;
pub(crate) use child_document_script_task_effect::{
    ChildDocumentScriptActivity, ChildDocumentScriptReadyRunOutcome, ChildDocumentScriptRunOutcome,
};
mod child_dynamic_document_script;
mod child_frame_realm;
mod child_frame_realm_materialization;
mod child_realm_materialization_completion;
mod classic_script_exception;
pub(crate) use child_frame_realm_materialization::{
    ChildRealmMaterializationApplication, ChildRealmMaterializationBodyActivity,
};
mod child_host_load;
pub(crate) use child_host_load::ChildHostLoadRunOutcome;
mod child_module_fetch;
mod child_module_script_terminal;
mod child_module_script_terminal_batch;
mod child_modulepreload_event_action;
mod child_navigation_commit;
mod context_scope;
mod dedicated_worker_client_event_body;
#[cfg(test)]
mod dedicated_worker_client_event_test_support;
mod dedicated_worker_error_dispatch;
#[cfg(feature = "devtools-protocol")]
mod devtools_resource_load;
mod directory_reader_callback;
mod document_content;
mod document_isolate;
#[cfg(feature = "devtools-protocol")]
mod dom_debugger;
mod dom_inspector;
mod related_page;
pub(crate) use dom_inspector::{DomInspectorEdit, DomInspectorEditOutcome};
mod drop_cleanup;
mod element_click;
mod element_toggle_event;
mod eval_exec;
mod file_entry_file_callback;
mod frame_script_jobs;
mod hash_change_delivery;
mod history_traversal;
mod image_load_event;
mod indexed_db_task_body;
mod input_dispatch;
mod input_helpers;
#[cfg(feature = "devtools-protocol")]
mod inspector;
#[cfg(not(feature = "devtools-protocol"))]
#[path = "realm.rs"]
mod inspector;
#[path = "inspector/input_state.rs"]
mod inspector_input;
#[cfg(not(feature = "devtools-protocol"))]
pub(crate) use inspector::{
    PageExecutionInterrupt, RendererEnvironmentOwnerWake, dispatch_environment_owner_wake,
};
#[cfg(feature = "devtools-protocol")]
pub(crate) use inspector::{dispatch_inspector_io_owner_wake, dispatch_inspector_main_owner_wake};
mod document_context_transition;
mod initial_window_document;
mod isolated_worlds;
mod main_document_lifecycle;
mod main_document_lifecycle_body;
mod main_document_lifecycle_completion;
#[cfg(test)]
mod main_document_lifecycle_test_support;
mod main_document_owner;
mod main_document_post_parse_body;
mod main_document_post_parse_completion;
mod main_document_script_completion;
mod main_parser_classic_completion;
mod main_parser_continuation_completion;
mod media_element_event;
mod message_port_delivery;
mod misc_platform_api;
mod native_module;
pub(crate) use native_module::script_error_value;
mod navigation_api_task;
mod navigation_history;
#[cfg(test)]
mod opfs_task_test_support;
mod opfs_tasks;
mod page_resource_completion_owner;
mod page_task_capabilities;
mod page_task_enqueue;
mod parser_owned_classic;
pub(crate) use parser_owned_classic::*;
mod parser_module_terminal;
mod popup_load_event;
mod post_parse;
mod post_parse_lifecycle;
mod script_event_body;
mod script_terminal_completion;
pub(crate) use post_parse_lifecycle::RuntimeOwnedModuleFailureBodySettlement;
mod browsing_contexts;
mod child_frame_runtime;
mod document_environment;
pub(crate) mod document_settings;
pub(crate) use document_settings::{
    DocumentSetting, DocumentSettingEffect, DocumentSettingsApplication, huaibao_profile_section,
};
#[cfg(feature = "devtools-protocol")]
mod devtools_evaluation;
mod execution_contexts;
mod layout;
mod prepared_scripts;
mod rendering_update;
mod runtime_bindings;
mod runtime_evaluation;
mod runtime_observability;
mod runtime_script_continuation;
mod script_tasks;
pub(crate) use runtime_script_continuation::RuntimeScriptContinuationBodyEffect;
#[cfg(test)]
pub(crate) use runtime_script_continuation::RuntimeScriptOwnerAdvance;
mod security_policy;
pub(crate) use security_policy::{string_code_generation_check_callback, wasm_code_generation_check_callback};
mod service_worker_client_message_body;
#[cfg(test)]
mod service_worker_client_message_test_support;
mod service_worker_internal_body;
mod service_worker_internal_client_request_body;
mod service_worker_internal_event_body;
mod service_worker_internal_promise_body;
#[cfg(test)]
mod service_worker_internal_test_support;
mod service_workers;
mod shared_worker_client_event_body;
#[cfg(test)]
mod shared_worker_client_event_test_support;
mod storage_event_delivery;
#[cfg(test)]
mod stylesheet_page_task_test_support;
mod stylesheet_page_tasks;
mod subresource_command_completion;
mod subresource_fetch;
pub(crate) use subresource_command_completion::AsyncSubresourceCommandExecution;
pub(crate) use subresource_fetch::AsyncSubresourceFetchBodyActivity;
mod page_resource_completion_task_completion;
mod text_search;
mod text_track_default_mode;
mod text_track_load;
mod user_interaction;
mod view_transition_update;
pub(crate) mod web_fonts;
mod web_mcp;
pub(crate) mod webcrypto_tasks;
mod websocket_event_body;
mod websocket_worker;
mod window_message;
mod worker_host_bridge_body;

pub(crate) use dedicated_worker_client_event_body::DedicatedWorkerClientEventBodyEffect;
#[cfg(test)]
pub(crate) use indexed_db_task_body::IndexedDbStaleTaskCleanupEffect;
pub(crate) use indexed_db_task_body::IndexedDbTaskBodyEffect;
pub(crate) use main_document_lifecycle::{
    MainDocumentLifecycleBody, MainDocumentLifecycleBodyKind, MainDocumentLifecycleCallbackEffect,
    MainDocumentLifecycleCheckpoint, MainDocumentLifecycleCompletion,
    MainDocumentLifecycleEventDispatch, MainDocumentLifecycleExecution,
    MainDocumentLifecycleFailure, MainDocumentLifecycleFollowup, MainDocumentLifecycleStep,
    MainDocumentLifecycleTargetEffect, MainDocumentLifecycleTargetRejection,
};
pub(crate) use native_module::{
    MainDynamicImportGraphFetchBodySettlement, MainNativeModuleSelectedTaskApplication,
    MainNativeModuleSelectedTaskBodyActivity,
};
pub(crate) use navigation_api_task::NavigationApiTaskBodyApplied;
pub(crate) use service_worker_client_message_body::{
    ServiceWorkerClientMessageBodyCallbackEffect, ServiceWorkerClientMessageBodyEffect,
    ServiceWorkerClientMessageBodyEventKind,
};
pub(crate) use service_worker_internal_body::{
    ServiceWorkerInternalBodyCallbackEffect, ServiceWorkerInternalBodyEffect,
};
pub(crate) use shared_worker_client_event_body::{
    SharedWorkerClientEventBodyEffect, SharedWorkerErrorDispatchEffect,
};
pub(crate) use worker_host_bridge_body::WorkerHostBridgeBodyEffect;

pub(crate) use post_parse::bootstrap_child_default_context_in_scope;

fn input_dispatch_outcome(handled: bool) -> RendererInputDispatchOutcome {
    RendererInputDispatchOutcome {
        handled,
        triggered_top_level_navigation: false,
        pending_download: None,
        pending_file_chooser: None,
    }
}

#[cfg(all(test, feature = "renderer-heavy-tests"))]
mod detached_document_native_handle_tests;
#[cfg(all(test, feature = "renderer-heavy-tests"))]
mod dom_heavy_regression_tests;
pub(crate) mod runtime_work;
#[cfg(test)]
mod standalone_test_harness;

pub(crate) use parser_module_terminal::{
    ParserModuleEvaluationSettlement, ParserModuleTerminalDisposition,
    ParserOwnedModuleSuccessTerminal, PreparedModuleSuccessSettlement,
};
#[cfg(all(test, feature = "renderer-heavy-tests"))]
mod tests;
#[cfg(all(test, feature = "renderer-heavy-tests"))]
mod traversal_tests;
#[cfg(test)]
pub(crate) use standalone_test_harness::StandaloneScriptVmHarness;

use crate::document_runtime::{DeferredPageTaskLane, FollowupPageTaskDisposition};
#[cfg(debug_assertions)]
pub(crate) use document_isolate::renderer_document_isolate_accounting_diagnostics;
use document_isolate::*;
pub(crate) use document_isolate::{
    RendererDeferredContextHostReleaseQueue, RendererDocumentIsolateBootstrap,
    RendererDocumentIsolateHandle, RendererDocumentIsolateReservationAccounting,
    RendererPageScriptEnvironment, ScriptVmDefaultWorldBootstrap,
    WeakRendererPageScriptEnvironment,
};
pub(crate) use eval_exec::execute_source_text_on_current_stack;
pub(crate) use input_helpers::*;
pub(crate) use inspector::DocumentInspectorBinding;
use inspector::*;
#[cfg(feature = "devtools-protocol")]
pub(crate) use inspector::{
    RendererDomDebuggerPauseScheduler, RendererDomDebuggerScheduledPause,
    RendererInspectorObjectWrapper,
};
use isolated_worlds::*;
pub(crate) use runtime_bindings::PromiseRejectDispatchSlot;
pub(crate) use runtime_bindings::perform_microtask_checkpoint_and_report_pending_promise_rejections;
use runtime_bindings::*;
pub(crate) use runtime_work::*;
use std::ops::{Deref, DerefMut};

#[cfg(all(test, feature = "devtools-protocol"))]
#[path = "realm.rs"]
mod production_realm_tests;
