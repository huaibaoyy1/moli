use super::media_queries::simple_object_event_set_ordered_handler;
use super::shared::SIMPLE_EVENT_TARGET_SLOT;
use crate::{
    util::context_host_ptr_from_global_bridge,
    util::{
        callback_data_index_value, callback_data_item, get_private_value, set_private_value,
        throw_range_error, throw_type_error,
    },
    worker::{
        WorkerGlobalKind, WorkerHandle, WorkerNetworkPolicy, WorkerSpawnOptions,
        spawn_worker_with_options, worker_secure_context_for_script_url,
    },
};

const WORKER_HANDLE_SLOT: &str = "__moliWorkerHandle";
const WORKER_ID_SLOT: &str = "__moliWorkerId";
/// 承载 AudioWorklet 的线程对象上记录所属音频上下文；存在时消息直接交给音频实现，不派发事件。
pub(in crate::context_bootstrap) const WORKER_AUDIO_CONTEXT_SLOT: &str = "__moliWorkerAudioContext";
const WORKER_LISTENERS_SLOT: &str = "__moliWorkerListeners";
const WORKER_ONMESSAGE_SLOT: &str = "__moliWorkerOnMessage";
const WORKER_ONERROR_SLOT: &str = "__moliWorkerOnError";

mod constructor;
mod dispatch;
mod methods;
pub(crate) use constructor::worker_id;

pub(in crate::context_bootstrap) use constructor::{WORKER_OPTIONS_AUDIO_WORKLET_SLOT,
    install_worker_constructor_template_bindings, document_query_encoding_override, ensure_worker_script_origin,
    resolve_worker_script_url, throw_worker_dom_exception,
    trusted_worker_script_url_string_or_throw, worker_constructor_base_url, worker_option_enum,
    worker_option_string, worker_script_resource_url,
};

pub(super) use constructor::worker_constructor_callback;
pub(crate) use dispatch::{
    dispatch_worker_error_event_with_kind, dispatch_worker_event,
    flush_pending_worker_messages_for_listener, worker_has_message_delivery_listener,
};
pub(super) use methods::{worker_post_message_callback, worker_terminate_callback};

#[cfg(all(test, feature = "renderer-events-tests"))]
mod tests;
