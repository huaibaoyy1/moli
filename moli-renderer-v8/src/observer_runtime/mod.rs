//! Web-visible observer state and callback bindings.

mod callback;
mod dom_access;
mod intersection;
mod schedule;
mod store;
mod mutation;
mod intersection_api;
mod intersection_geometry;

pub(crate) use callback::ObserverCallbackId;
#[cfg(test)]
pub(crate) use dom_access::callback_binding_count_for_test;
pub(crate) use dom_access::{ObserverCallbackResidence, ObserverStoreAccessToken, activate_performance_observer_callback, active_performance_observer_callbacks, callback_is_current, coalesce_child_list_replacement_records, deactivate_performance_observer_callback, flush_slotchange_microtask, prepare_callback, queue_intersection_checks, queue_mutation_records, register_callback, request_intersection_frame, retire_context_token, retire_execution_context_owner};

use crate::web_api_interfaces;
use std::{cmp::Ordering, collections::{HashMap, HashSet}, mem, sync::Arc, time::{SystemTime, UNIX_EPOCH}};
use crate::{css_style::parse_css_declaration_list, dom::native::{DomHost, DomMutationEffects, DomMutationRecord, DomMutationRecordKind, NativeNodeId}, webidl};
use indexmap::IndexSet;
use moli_css_parse::{normalize_root_margin, root_margin_components};
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};
use super::{context_bootstrap::build_dom_rect_object, host::report_event_callback_exception, native_bridge::document::{DETACHED_STATE_SLOT, detached_native_handle_for_runtime}, native_bridge::{JsContextHost, build_static_handle_node_list_wrapper, callback_value_dom_handle, wrapped_handle_value, compute_mock_intersection_client_rect, compute_mock_intersection_scrollport_client_rect}, util::{callback_data_index_value, callback_data_item, context_host_ptr_from_global_bridge, get_private_object, get_private_value, serialize_v8_array, serialize_v8_iter_array, set_private_value, throw_range_error, throw_type_error, v8_string, v8str}, window_webidl_callback::WindowWebIdlCallbackFunctionOutcome};

pub(crate) use schedule::OBSERVER_FRAME_DELAY_MS;

use store::*;
use mutation::*;
use intersection_api::*;
use intersection_geometry::*;

pub(crate) use store::ObserverStore;
pub(crate) use mutation::{
    mutation_observer_constructor_callback, mutation_observer_disconnect_callback,
    mutation_observer_observe_callback, mutation_observer_take_records_callback,
};
pub(crate) use intersection_api::{
    intersection_observer_constructor_callback, intersection_observer_disconnect_callback,
    intersection_observer_observe_callback,
    intersection_observer_take_records_callback, intersection_observer_unobserve_callback,
    install_intersection_observer_template_accessors,
};
