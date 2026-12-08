use super::super::performance_observer_runtime::queue_matching_performance_observers;
use super::super::window_runtime::performance_now_callback;
use super::*;
use crate::util::{
    callback_data_index_value, callback_data_item, get_private_value, serialize_v8_array,
    set_private_value,
};
use crate::web_api_interfaces;
use crate::webidl_iterator::{
    SnapshotWebIdlIteratorKind, invoke_webidl_collection_for_each_callback,
    new_snapshot_webidl_iterator, prepare_webidl_collection_for_each_callback,
};
use moli_webapi_declare::{ObjectLiteralDeclaration, WebApiFunctionTemplate, WebApiObject};

include!("install/declarations.rs");
include!("install/entries.rs");
include!("install/callbacks.rs");
