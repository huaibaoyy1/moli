use super::access::{is_on_script_execution_lane_for, run_named_owner_local_task};
use super::owner_local_store::{
    RendererDocumentIsolateAllocator, RendererDocumentIsolateReservation,
};
use super::*;
use crate::document_runtime::DomHandle;
use crate::document_script_scheduler::{
    PageOwnedDocumentScriptBodyActivity, PageOwnedDocumentScriptBodyExecution,
};
use crate::dom::native::DomHost;
use crate::dynamic_script_owner::{DynamicScriptOwnerId, DynamicScriptPageTaskClaim};
use crate::frame_owner_model::DocumentId;
use crate::live_document_parser::DocumentParserSession;
use crate::local_executor::is_on_named_owner_execution_lane_for;
use crate::module_script_continuation::{
    ModuleScriptCompletionOwner, ModuleScriptContinuation, ModuleScriptContinuationGraphAdvance,
    ModuleScriptEvaluationContinuation, NativeModuleOwnerActions,
};
use crate::page_task_queue::{
    MainDocumentPostParseExecution, MainDocumentPostParseOwner, MainDocumentPostParseWork,
    PostParseLifecycleWork, PostParsePageOwnedWork, RendererOwnerWakeSender,
    RendererResourceCompletionSender,
};
use crate::script_vm::{
    MainDocumentLifecycleBody, MainDocumentLifecycleCallbackEffect,
    MainDocumentLifecycleCompletion, MainDocumentLifecycleFollowup,
    MainDocumentLifecycleTargetEffect, PostParseLifecycleCompletionAction,
};
use crate::script_vm::{
    ParserModuleTerminalDisposition, ParserOwnedClassicScriptCompletion,
    ParserOwnedClassicScriptCompletionApplication, ParserOwnedClassicScriptExecutionContext,
    ScriptVmBootstrapError, ScriptVmDefaultWorldBootstrap,
};
#[cfg(test)]
use crate::script_vm::{
    PostParseLifecycleAdvance, PostParsePageOwnedTask, RendererDocumentIsolateHandle,
};
use crate::script_vm::{PreparedScriptExecutionOutcome, RendererDocumentIsolateBootstrap};
use crate::types::ScriptErrorConstructorKind;
use crate::types::ScriptSkipReason;
#[cfg(feature = "devtools-protocol")]
use moli_page_types::{
    ContentSecurityPolicyIssueSnapshot, ContentSecurityPolicyViolationType, InspectorIssueSnapshot,
    InspectorSourceCodeLocationSnapshot, QuirksModeIssueSnapshot, ScriptObservableOutput,
    ScriptObservableOutputItem, V8InspectorSessionAttach,
};
#[cfg(feature = "devtools-protocol")]
use std::collections::BTreeMap;
use std::{
    collections::HashMap, marker::PhantomData, ptr::NonNull, rc::Rc, sync::Arc, time::Instant,
};
use url::Url;

mod auxiliary_page;
pub(crate) mod backend_node_registry;
mod command_turn_output;
#[cfg(feature = "devtools-protocol")]
mod css_agent_state;
mod document_lifecycle_turn;
pub(crate) mod dom_agent_state;
mod dom_mutations;
#[cfg(feature = "devtools-protocol")]
mod dom_search;
mod followed_navigation;
mod frontend_node_bindings;
mod javascript_navigation_lifecycle;
mod main_document_lifecycle_completion;
mod page_action_window;
mod page_clock;
mod page_broadcast_channel_delivery;
mod page_callback_task_completion;
mod page_child_classic_script_source_load_task_completion;
#[cfg(test)]
mod page_child_document_lifecycle_body_test_support;
mod page_child_document_lifecycle_task_completion;
#[cfg(test)]
mod page_child_document_script_ready_body_test_support;
mod page_child_document_script_ready_task_completion;
mod page_child_frame_task;
#[cfg(test)]
mod page_child_host_load_body_test_support;
mod page_child_host_load_task_completion;
mod page_child_module_dependency_fetch_start;
mod page_child_module_dependency_fetch_start_task_completion;
mod page_child_module_script_terminal;
mod page_child_module_script_terminal_task_completion;
mod page_child_modulepreload_event_action;
mod page_child_navigation_commit;
mod page_child_parser_module_root_start_task_completion;
mod page_child_realm_materialization_task_completion;
mod page_dedicated_worker_client_event;
#[cfg(test)]
mod page_dedicated_worker_client_event_body_test_support;
mod page_dom_manipulation;
mod page_dom_manipulation_task_completion;
#[cfg(test)]
mod page_dom_manipulation_test_support;
mod page_dynamic_import_owner_action;
mod page_element_toggle_event;
mod page_file_entry_file_callback;
mod page_file_reading;
mod page_hash_change_delivery;
mod page_history_traversal;
#[cfg(test)]
mod page_history_traversal_body_test_support;
mod page_image_load_event;
mod page_indexed_db_task;
mod page_internal_loading;
mod page_internal_loading_task_completion;
mod page_main_document_post_parse;
mod page_main_document_runtime;
mod page_main_native_module_task;
mod page_main_parser_continuation;
mod page_media_element_event;
#[cfg(test)]
mod page_media_element_event_body_test_support;
mod page_message_port_delivery;
mod page_misc_platform_api;
mod page_module_reaction;
#[cfg(test)]
mod page_module_reaction_body_test_support;
mod page_modulepreload_start;
mod page_modulepreload_start_task_completion;
mod page_navigation_and_traversal;
mod page_navigation_api_task;
#[cfg(test)]
mod page_navigation_api_task_body_test_support;
mod page_networking;
mod page_networking_task_completion;
mod page_opfs_task;
mod page_owned_document_script;
mod page_owned_document_script_completion;
mod page_owned_document_script_hooks;
mod page_parser_async_module_admission;
mod page_parser_owned_module_continuation;
mod page_popup_load_event;
mod page_rendering_update;
#[cfg(test)]
mod page_rendering_update_body_test_support;
mod page_resource_completion;
mod resource_search;
pub use resource_search::{
    RendererMainDocumentResource, RendererResourceContentBody, RendererResourceSearchRequest,
};
mod page_resource_completion_task_completion;
#[cfg(test)]
mod page_selected_task_test_harness;
mod page_service_worker_client_message;
#[cfg(test)]
mod page_service_worker_client_message_body_test_support;
mod page_service_worker_internal;
#[cfg(test)]
mod page_service_worker_internal_body_test_support;
mod page_shared_worker_client_event;
#[cfg(test)]
mod page_shared_worker_client_event_body_test_support;
mod page_storage_event_delivery;
mod page_stylesheet_task;
#[cfg(test)]
mod page_stylesheet_task_body_test_support;
mod page_task_checkpoint;
mod page_task_completion;

use backend_node_registry::new_shared_renderer_backend_node_registry;
#[cfg(feature = "devtools-protocol")]
use css_agent_state::RendererCssAgentSessionState;
use dom_agent_state::RendererDomAgentState;
pub(in crate::runtime) use followed_navigation::{
    PageVmCommittedNavigationBootstrap, PageVmDocumentCommitPreparation,
    PageVmPreparedFollowedNavigationCommit, PageVmSourceDocumentCommit,
    PageVmValidatedFollowedNavigationCommit, attach_navigation_response_to_page_vm,
};
#[cfg(test)]
pub(crate) use page_dom_manipulation_test_support::PageDomManipulationTestFamily;
#[cfg(test)]
pub(crate) use page_selected_task_test_harness::{
    ClaimedPageSelectedTaskForTest, PageSelectedTaskTestSelector,
};
pub(crate) use page_task_completion::{IntoPageTaskCompletion, PageTaskCompletion};
mod page_text_track_default_mode;
mod page_text_track_default_mode_task_completion;
mod page_text_track_load;
mod page_text_track_load_task_completion;
mod page_timer;
mod page_typed_immediate_source;
mod page_user_interaction;
mod page_v8_foreground_task;
mod page_view_transition_update;
mod page_webcrypto_task;
mod page_websocket;
mod page_window_message;
mod page_worker_host_bridge;
#[cfg(test)]
mod page_worker_host_bridge_body_test_support;
mod parser_completion;
pub(in crate::runtime) use parser_completion::ParseTimeMainParserBoundaryOutcome;
mod parser_continuation;
mod parser_deferred_classic;
mod parser_module_ready;
mod parser_owned_document_script;
mod parser_owned_module_completion;
mod parser_task_completion;
mod selected_page_task;

pub(crate) use page_broadcast_channel_delivery::AuthorizedCurrentBroadcastChannelDelivery;
pub(crate) use page_child_frame_task::{
    AuthorizedCurrentPageChildClassicScriptSourceLoad, AuthorizedCurrentPageChildDocumentLifecycle,
    AuthorizedCurrentPageChildDocumentScriptReady, AuthorizedCurrentPageChildHostLoad,
    AuthorizedCurrentPageChildParserModuleRootStart,
    AuthorizedCurrentPageChildRealmMaterialization,
};
pub(crate) use page_child_module_dependency_fetch_start::AuthorizedCurrentChildModuleDependencyFetchStart;
pub(crate) use page_child_module_script_terminal::AuthorizedCurrentChildModuleScriptTerminal;
pub(crate) use page_child_modulepreload_event_action::AuthorizedCurrentChildModulepreloadEventAction;
pub(crate) use page_child_navigation_commit::AuthorizedCurrentPageChildNavigationCommit;
pub(crate) use page_dedicated_worker_client_event::AuthorizedCurrentPageDedicatedWorkerClientEvent;
pub(crate) use page_dynamic_import_owner_action::AuthorizedCurrentChildDynamicImportOwnerAction;
pub(crate) use page_element_toggle_event::AuthorizedCurrentPageElementToggleEvent;
pub(crate) use page_file_entry_file_callback::AuthorizedCurrentPageFileEntryFileCallback;
pub(crate) use page_file_reading::AuthorizedCurrentPageFileReadingTask;
pub(crate) use page_hash_change_delivery::AuthorizedCurrentPageHashChangeDelivery;
pub(crate) use page_history_traversal::AuthorizedCurrentPageHistoryTraversal;
pub(crate) use page_image_load_event::AuthorizedCurrentPageImageLoadEvent;
pub(crate) use page_indexed_db_task::AuthorizedCurrentPageIndexedDbTask;
pub(crate) use page_media_element_event::AuthorizedCurrentPageMediaElementEvent;
pub(crate) use page_message_port_delivery::AuthorizedCurrentPageMessagePortDelivery;
pub(crate) use page_misc_platform_api::AuthorizedCurrentPageMiscPlatformApiTask;
pub(crate) use page_module_reaction::AuthorizedCurrentPageModuleReaction;
pub(crate) use page_modulepreload_start::AuthorizedCurrentChildModulepreloadStartTask;
pub(crate) use page_navigation_api_task::AuthorizedCurrentPageNavigationApiTask;
pub(crate) use page_opfs_task::AuthorizedCurrentPageOpfsTask;
pub(crate) use page_popup_load_event::AuthorizedCurrentPagePopupLoadEvent;
pub(crate) use page_rendering_update::AuthorizedCurrentPageRenderingUpdate;
pub(crate) use page_resource_completion::{
    AuthorizedCurrentChildDocumentLoadCompletion, AuthorizedCurrentChildModuleFetchCompletion,
    AuthorizedCurrentDocumentWriteExternalScriptLoadCompletion,
    AuthorizedCurrentMainDynamicImportGraphFetchCompletion,
    AuthorizedCurrentMainParserModuleGraphFetchCompletion,
    AuthorizedCurrentMainRuntimeModuleGraphFetchCompletion,
    AuthorizedCurrentPopupClassicScriptLoadCompletion,
    AuthorizedCurrentPopupDocumentLoadCompletion, AuthorizedLiveMainModulepreloadFetchCompletion,
    CurrentChildDocumentLoadApplication,
};
pub(crate) use page_service_worker_client_message::AuthorizedCurrentPageServiceWorkerClientMessage;
pub(crate) use page_service_worker_internal::AuthorizedCurrentPageServiceWorkerInternalTask;
pub(crate) use page_shared_worker_client_event::AuthorizedCurrentPageSharedWorkerClientEvent;
pub(crate) use page_storage_event_delivery::AuthorizedCurrentPageStorageEventDelivery;
pub(crate) use page_text_track_default_mode::AuthorizedCurrentPageTextTrackDefaultMode;
pub(crate) use page_text_track_load::AuthorizedCurrentPageTextTrackLoad;
pub(crate) use page_typed_immediate_source::AuthorizedCurrentWindowDocumentTask;
pub(crate) use page_user_interaction::AuthorizedCurrentPageUserInteractionTask;
pub(crate) use page_view_transition_update::AuthorizedCurrentPageViewTransitionUpdate;
pub(crate) use page_webcrypto_task::AuthorizedCurrentPageWebCryptoTask;
pub(crate) use page_window_message::AuthorizedCurrentPageWindowMessage;

pub(in crate::runtime) use super::document_lifecycle_turn::{
    DocumentLifecycleTurnAction, DocumentLifecycleTurnOutcome, DocumentLifecycleTurnReadiness,
};

#[cfg(test)]
async fn wait_for_page_timer_deadline(deadline: Option<Instant>) {
    let Some(deadline) = deadline else {
        std::future::pending::<()>().await;
        return;
    };
    tokio::time::sleep_until(tokio::time::Instant::from_std(deadline)).await;
}
