use super::{
    JsContextHost, NavigationHistoryEntrySeed, child_frame_runtime::WINDOW_EVENT_HANDLER_PROPERTIES,
};
use crate::{
    content_security_policy::content_security_policy_forces_opaque_origin,
    context_bootstrap::{
        SharedWebStorageStore, WINDOW_NAME_SLOT, apply_local_window_location_navigation,
        deep_clone_shared_web_storage_store, dispatch_simple_event_target_event,
        install_navigation_bootstrap_entry_for_holder, install_simple_event_target_methods,
        install_storage_aliases_for_window,
        install_window_location_history_navigation_runtime_state, new_shared_web_storage_store,
        scoped_indexed_db_factory, sync_document_location_runtime_state_from_window,
        sync_window_location_history_navigation_runtime_surface,
        sync_window_location_runtime_state, web_storage_area_key_for_storage_key,
    },
    document_runtime::create_content_security_policy_violation_event,
    document_runtime::{DocumentPolicyContainer, DocumentSandboxPolicy, DomHandle},
    host::HostTimerOwner,
    native_bridge::{
        ComputedStyleDescriptor, ComputedStyleTargetKey, OwnerDispatchScope, WindowTaskTarget,
        child_window_handle_from_marker_data,
        document::set_document_associated_window,
        element::{
            STYLE_DECLARATION_FORCED_EMPTY_COMPUTED_SLOT, STYLE_DECLARATION_PSEUDO_ELEMENT_SLOT,
            STYLE_DECLARATION_READ_DOCUMENT_SLOT, STYLE_DECLARATION_SCREEN_HEIGHT_SLOT,
            STYLE_DECLARATION_SCREEN_WIDTH_SLOT, STYLE_DECLARATION_TARGET_CONTEXT_EPOCH_SLOT,
            STYLE_DECLARATION_TARGET_EMPTY_COMPUTED_SLOT, STYLE_DECLARATION_VIEWPORT_HEIGHT_SLOT,
            STYLE_DECLARATION_VIEWPORT_WIDTH_SLOT, SpecialBrowsingContextTarget,
        },
        helpers::{
            child_script_declared_global_names, object_has_own_named_property, set_object_slot,
            set_object_value,
        },
    },
    runtime::RendererPendingPopupActivation,
    types::{
        LoadedChildDocument, LoadedChildScriptSource, PopupClassicScriptLoadCompletion,
        PopupDocumentLoadCompletion, PopupDocumentLoadOutcome,
    },
    util::{
        context_host_ptr_from_global_bridge, define_non_enumerable_static_property,
        get_private_value, global_constructor_object, set_private_value, throw_type_error,
        v8_string, v8str,
    },
    window_document_identity::{
        LightweightPopupDocumentId, LightweightPopupDocumentOwner, LightweightPopupLocalWindowId,
    },
};
use anyhow::Result;
use moli_crypto::sha256_hex;
use moli_encoding::decode_html_document_with_fallback;
use moli_fetch::Request;
use moli_storage_key::{MoliStorageKey, StoragePartitionRelation, site_for_url};
use moli_url::origin_ascii_serialization;
use moli_webapi_declare::{ObjectLiteralDeclaration, WebApiObject};
use std::collections::{HashMap, HashSet};
use url::Url;

