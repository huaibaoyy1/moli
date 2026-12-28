use super::shared::*;
use crate::{
    custom_elements,
    native_bridge::{
        abort::dom_exception_value, node_runtime_and_handle_from_object,
        node_runtime_and_handle_from_object_or_detached,
    },
    text_codec::TextCodecStore,
    util::{
        call_global_bridge_method, context_host_ptr_from_global_bridge, global_bridge_method,
        throw_range_error, throw_type_error, v8_string, v8str,
    },
};

mod core;
mod custom_elements_registry;
pub(in crate::context_bootstrap) mod data_objects;
mod document_nodes;
mod dom_exception;
mod dom_implementation;
mod elements;
mod input_device;
mod text_codecs;

pub(super) use core::{
    event_target_constructor_callback, illegal_constructor_callback,
    unsupported_constructor_callback, xpath_evaluator_constructor_callback,
};
pub(super) use custom_elements_registry::{
    custom_elements_registry_constructor_callback,
    install_custom_element_registry_template_bindings,
};
pub(super) use document_nodes::{
    comment_constructor_callback, document_constructor_callback,
    document_fragment_constructor_callback, text_constructor_callback,
};
pub(crate) use dom_exception::{
    add_exception_context_callback, with_exception_context,
    dom_error_constructor_callback, dom_exception_clone_fields, dom_exception_constructor_callback,
    initialize_websocket_error, install_dom_exception_template_bindings, new_dom_error_value,
    new_dom_exception_value, new_most_derived_dom_exception_value, new_quota_exceeded_error_value,
    new_websocket_error_value, quota_exceeded_error_clone_fields,
    quota_exceeded_error_constructor_callback, throw_dom_exception_value,
    websocket_error_close_info,
};
pub(in crate::context_bootstrap) use dom_exception::initialize_named_dom_exception;
pub(crate) use data_objects::{element_references, html_sanitizer_from_options, html_sanitizer_from_unsafe_options, new_fetch_later_result, remember_animation_frame_time};
pub(in crate::context_bootstrap) use data_objects::new_interface_object;
pub(crate) use dom_implementation::ensure_dom_implementation_singleton;
pub(super) use dom_implementation::install_dom_implementation_template_bindings;
pub(crate) use elements::html_element_constructor_callback;
pub(in crate::context_bootstrap) use input_device::{input_device_capabilities_constructor, input_device_fires_touch_getter};
pub(super) use elements::{
    audio_constructor_callback, image_constructor_callback, option_constructor_callback,
};
pub(in crate::context_bootstrap) use text_codecs::{decode_text_decoder_state, init_text_decoder_state};
pub(super) use text_codecs::{
    install_text_codec_template_bindings, text_decoder_constructor_callback,
    text_encoder_constructor_callback,
};
