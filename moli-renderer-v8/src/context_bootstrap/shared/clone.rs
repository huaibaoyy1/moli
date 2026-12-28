use crate::{
    context_bootstrap::{
        current_child_browsing_context_handle_for_runtime_scope, current_worker_script_url,
        message_port_id_from_object,
    },
    structured_clone::{
        RuntimeMessageAgentCluster, V8StructuredClonePayload, WireTransfer, WireTransfers,
        deserialize_from_wire, deserialize_message_event_from_wire, serialize_for_wire_for_runtime,
        serialize_for_wire_for_runtime_message, serialize_for_wire_for_runtime_with_transfers,
        serialize_for_wire_for_storage,
    },
    types::MessagePortId,
    util::{context_host_ptr_from_global_bridge, v8_string, v8str},
    webidl,
};

pub(in crate::context_bootstrap) struct PostMessageTransferList<'s> {
    entries: Vec<WireTransfer<'s>>,
}

impl<'s> PostMessageTransferList<'s> {
    fn wire_transfers(&self) -> WireTransfers<'_, 's> {
        WireTransfers {
            entries: &self.entries,
        }
    }

    pub(in crate::context_bootstrap) fn serialize(
        self,
        scope: &mut v8::PinScope<'s, '_>,
        value: v8::Local<'s, v8::Value>,
    ) -> Option<V8StructuredClonePayload> {
        let mut payload =
            serialize_for_wire_for_runtime_message(scope, value, &self.wire_transfers())?;
        attach_runtime_message_source(&mut payload, RuntimeMessageSourceSecurity::current(scope));
        Some(payload)
    }
}

#[derive(Clone, Copy)]
enum TransferListOperation<'a> {
    PostMessage(&'a str),
    StructuredClone,
}

impl TransferListOperation<'_> {
    fn conversion_context(self) -> webidl::Context {
        match self {
            Self::PostMessage(_) => webidl::Context::member("postMessage", "transfer"),
            Self::StructuredClone => {
                webidl::Context::member("StructuredSerializeOptions", "transfer")
            }
        }
    }

    fn throw_type_error(self, scope: &mut v8::PinScope<'_, '_>, message: &str) {
        match self {
            Self::PostMessage(interface_name) => {
                throw_post_message_type_error(scope, interface_name, message)
            }
            Self::StructuredClone => {
                moli_v8_util::throw_type_error_with_detail(scope, message, message);
            }
        }
    }

    fn throw_data_clone_error(self, scope: &mut v8::PinScope<'_, '_>, message: &str) {
        match self {
            Self::PostMessage(interface_name) => {
                throw_post_message_data_clone_error(scope, interface_name, message)
            }
            Self::StructuredClone => throw_data_clone_error(scope, message),
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct RuntimeMessageSourceSecurity {
    origin: Option<String>,
    agent_cluster: RuntimeMessageAgentCluster,
}

impl RuntimeMessageSourceSecurity {
    pub(crate) fn window(origin: String) -> Self {
        Self {
            origin: Some(origin),
            agent_cluster: RuntimeMessageAgentCluster::WindowOrDedicatedWorker,
        }
    }

    fn current(scope: &mut v8::PinScope<'_, '_>) -> Self {
        Self {
            origin: current_runtime_message_origin(scope),
            agent_cluster: current_runtime_message_agent_cluster(scope),
        }
    }
}

pub(crate) fn structured_serialize_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<V8StructuredClonePayload> {
    serialize_for_wire_for_runtime(scope, value)
}

pub(crate) fn structured_serialize_value_for_storage<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<V8StructuredClonePayload> {
    serialize_for_wire_for_storage(scope, value)
}

pub(crate) fn structured_serialize_value_for_post_message<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    transfer_arg: Option<v8::Local<'s, v8::Value>>,
    interface_name: &str,
) -> Option<V8StructuredClonePayload> {
    structured_serialize_value_for_post_message_with_source_port(
        scope,
        value,
        transfer_arg,
        interface_name,
        None,
    )
}

pub(crate) fn structured_serialize_value_for_post_message_with_source_port<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    transfer_arg: Option<v8::Local<'s, v8::Value>>,
    interface_name: &str,
    source_port_id: Option<MessagePortId>,
) -> Option<V8StructuredClonePayload> {
    let transfers =
        parse_post_message_transfer_list(scope, transfer_arg, interface_name, source_port_id)?;
    transfers.serialize(scope, value)
}

pub(crate) fn structured_serialize_value_for_window_post_message<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    transfer_arg: Option<v8::Local<'s, v8::Value>>,
    source_security: RuntimeMessageSourceSecurity,
) -> Option<V8StructuredClonePayload> {
    let transfers = parse_window_post_message_transfer_list(scope, transfer_arg)?;
    structured_serialize_value_for_window_post_message_transfers(
        scope,
        value,
        transfers,
        source_security,
    )
}

pub(crate) fn structured_serialize_value_for_window_post_message_options<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    options_arg: v8::Local<'s, v8::Value>,
    source_security: RuntimeMessageSourceSecurity,
) -> Option<V8StructuredClonePayload> {
    let transfers = parse_window_post_message_options_transfer_list(scope, options_arg)?;
    structured_serialize_value_for_window_post_message_transfers(
        scope,
        value,
        transfers,
        source_security,
    )
}

fn structured_serialize_value_for_window_post_message_transfers<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    transfers: PostMessageTransferList<'s>,
    source_security: RuntimeMessageSourceSecurity,
) -> Option<V8StructuredClonePayload> {
    let mut payload =
        serialize_for_wire_for_runtime_message(scope, value, &transfers.wire_transfers())?;
    attach_runtime_message_source(&mut payload, source_security);
    Some(payload)
}

fn empty_post_message_transfer_list<'s>() -> PostMessageTransferList<'s> {
    PostMessageTransferList {
        entries: Vec::new(),
    }
}

pub(crate) fn structured_deserialize_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    payload: &V8StructuredClonePayload,
) -> Option<v8::Local<'s, v8::Value>> {
    deserialize_from_wire(scope, payload)
}

pub(crate) fn structured_deserialize_value_for_message_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    payload: &V8StructuredClonePayload,
) -> Option<(v8::Local<'s, v8::Value>, v8::Local<'s, v8::Array>)> {
    deserialize_message_event_from_wire(scope, payload)
}

pub(crate) fn current_runtime_message_origin(scope: &mut v8::PinScope<'_, '_>) -> Option<String> {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        let host = unsafe { &*host_ptr };
        let top_origin = moli_url::origin_ascii_serialization(host.document_url());
        if let Some(popup_id) = crate::native_bridge::active_lightweight_popup_id(scope) {
            return host.lightweight_popup_origin(popup_id);
        }
        if let Some(handle) = current_child_browsing_context_handle_for_runtime_scope(scope) {
            return host.child_browsing_context_target_origin(handle);
        }
        return Some(top_origin);
    }
    current_worker_script_url(scope).map(|url| moli_url::origin_ascii_serialization(&url))
}

pub(crate) fn current_runtime_message_agent_cluster(
    scope: &mut v8::PinScope<'_, '_>,
) -> RuntimeMessageAgentCluster {
    if context_host_ptr_from_global_bridge(scope).is_some() {
        return RuntimeMessageAgentCluster::WindowOrDedicatedWorker;
    }
    if crate::worker::service_worker_runtime_identity(scope).is_some() {
        return RuntimeMessageAgentCluster::ServiceWorker;
    }
    if crate::worker::worker_uses_shared_worker_agent_cluster(scope) {
        RuntimeMessageAgentCluster::SharedWorker
    } else {
        RuntimeMessageAgentCluster::WindowOrDedicatedWorker
    }
}

pub(crate) fn wasm_module_message_allowed_for_target(
    payload: &V8StructuredClonePayload,
    target_origin: Option<&str>,
    target_agent_cluster: RuntimeMessageAgentCluster,
) -> bool {
    if !payload.metadata.contains_wasm_module || !payload.metadata.origin_check_required {
        return true;
    }
    if payload.metadata.locked_to_sender_agent_cluster
        && payload.metadata.sender_agent_cluster != Some(target_agent_cluster)
    {
        return false;
    }
    matches!(
        (payload.metadata.sender_origin.as_deref(), target_origin),
        (Some(sender), Some(target)) if sender == target
    )
}

pub(crate) fn wasm_module_message_allowed_for_target_origin(
    payload: &V8StructuredClonePayload,
    target_origin: Option<&str>,
) -> bool {
    wasm_module_message_allowed_for_target(
        payload,
        target_origin,
        RuntimeMessageAgentCluster::WindowOrDedicatedWorker,
    )
}

pub(crate) fn runtime_message_allowed_for_current_target(
    scope: &mut v8::PinScope<'_, '_>,
    payload: &V8StructuredClonePayload,
) -> bool {
    let target_origin = current_runtime_message_origin(scope);
    let target_agent_cluster = current_runtime_message_agent_cluster(scope);
    wasm_module_message_allowed_for_target(payload, target_origin.as_deref(), target_agent_cluster)
}

fn attach_runtime_message_source(
    payload: &mut V8StructuredClonePayload,
    source_security: RuntimeMessageSourceSecurity,
) {
    if payload.metadata.contains_wasm_module && payload.metadata.origin_check_required {
        payload.metadata.sender_origin = source_security.origin;
        payload.metadata.sender_agent_cluster = Some(source_security.agent_cluster);
    }
}

pub(crate) fn structured_clone_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Value>> {
    let bytes = structured_serialize_value(scope, value)?;
    structured_deserialize_value(scope, &bytes)
}

pub(crate) fn structured_clone_value_with_options<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    options: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Value>> {
    let payload = structured_serialize_value_with_options(scope, value, options)?;
    structured_deserialize_value(scope, &payload)
}

pub(crate) fn structured_serialize_value_with_options<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    options: v8::Local<'s, v8::Value>,
) -> Option<V8StructuredClonePayload> {
    let transfers = parse_structured_clone_options_transfer_list(scope, options)?;
    serialize_for_wire_for_runtime_with_transfers(scope, value, &transfers.wire_transfers())
}

pub(crate) fn structured_clone_value_for_storage<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Value>> {
    let bytes = structured_serialize_value_for_storage(scope, value)?;
    structured_deserialize_value(scope, &bytes)
}

pub(in crate::context_bootstrap) fn parse_post_message_transfer_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    transfer_arg: Option<v8::Local<'s, v8::Value>>,
    interface_name: &str,
    source_port_id: Option<MessagePortId>,
) -> Option<PostMessageTransferList<'s>> {
    let Some((transfer_value, in_options)) =
        resolve_post_message_transfer_value(scope, transfer_arg, interface_name)?
    else {
        return Some(empty_post_message_transfer_list());
    };
    let operation = TransferListOperation::PostMessage(interface_name);
    let sequence = transfer_sequence(scope, transfer_value, operation, in_options)?;

    parse_transfer_values(scope, sequence, operation, source_port_id, in_options)
}

fn parse_window_post_message_transfer_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    transfer_arg: Option<v8::Local<'s, v8::Value>>,
) -> Option<PostMessageTransferList<'s>> {
    let Some(transfer_value) = transfer_arg else {
        return Some(empty_post_message_transfer_list());
    };
    if transfer_value.is_undefined() {
        return Some(empty_post_message_transfer_list());
    }
    if transfer_value.is_null() {
        throw_post_message_type_error(scope, "Window", SEQUENCE_ERROR);
        return None;
    }
    let operation = TransferListOperation::PostMessage("Window");
    let sequence = transfer_sequence(scope, transfer_value, operation, false)?;
    parse_transfer_values(scope, sequence, operation, None, false)
}

fn parse_window_post_message_options_transfer_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    options_arg: v8::Local<'s, v8::Value>,
) -> Option<PostMessageTransferList<'s>> {
    let Ok(options) = v8::Local::<v8::Object>::try_from(options_arg) else {
        return Some(empty_post_message_transfer_list());
    };
    let transfer_key = v8str(scope, "transfer").into();
    if !options.has(scope, transfer_key).unwrap_or(false) {
        return Some(empty_post_message_transfer_list());
    }
    let transfer = options.get(scope, transfer_key)?;
    if transfer.is_undefined() {
        return Some(empty_post_message_transfer_list());
    }
    let operation = TransferListOperation::PostMessage("Window");
    let sequence = transfer_sequence(scope, transfer, operation, true)?;
    parse_transfer_values(scope, sequence, operation, None, true)
}

fn parse_structured_clone_options_transfer_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    options_arg: v8::Local<'s, v8::Value>,
) -> Option<PostMessageTransferList<'s>> {
    if options_arg.is_null_or_undefined() {
        return Some(empty_post_message_transfer_list());
    }
    let Ok(options) = v8::Local::<v8::Object>::try_from(options_arg) else {
        TransferListOperation::StructuredClone.throw_type_error(scope, "The provided value is not of type 'StructuredSerializeOptions'.");
        return None;
    };
    let transfer_key = v8str(scope, "transfer").into();
    let transfer = options.get(scope, transfer_key)?;
    if transfer.is_undefined() {
        return Some(empty_post_message_transfer_list());
    }
    let operation = TransferListOperation::StructuredClone;
    let sequence = transfer_sequence(scope, transfer, operation, true)?;
    parse_transfer_values(scope, sequence, operation, None, true)
}

/// 转移列表不是可迭代对象、含非对象成员时的正文。
const SEQUENCE_ERROR: &str = "The provided value cannot be converted to a sequence.";
const OBJECT_ENTRY_ERROR: &str = "Failed to convert value to 'object'.";

/// 列表来自选项字典时补上成员位置；直接作为参数传入时只有原因。
fn transfer_member_error(in_options: bool, reason: &str) -> String {
    if in_options { format!("Failed to read the 'transfer' property from 'StructuredSerializeOptions': {reason}") } else { reason.to_owned() }
}

fn parse_transfer_values<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    sequence: Vec<v8::Local<'s, v8::Value>>,
    operation: TransferListOperation<'_>,
    source_port_id: Option<MessagePortId>,
    in_options: bool,
) -> Option<PostMessageTransferList<'s>> {
    let mut entries = Vec::with_capacity(sequence.len());
    let mut seen: Vec<v8::Local<'s, v8::Value>> = Vec::new();
    for candidate in sequence {
        if candidate.is_null_or_undefined() {
            operation.throw_type_error(scope, &transfer_member_error(in_options, OBJECT_ENTRY_ERROR));
            return None;
        }
        if seen
            .iter()
            .any(|existing| existing.strict_equals(candidate))
        {
            let kind = if candidate.is_array_buffer() { "ArrayBuffer" } else {
                v8::Local::<v8::Object>::try_from(candidate).ok()
                    .and_then(|object| moli_webapi_declare::web_api_object_type(scope, object))
                    .map_or("MessagePort", |kind| kind.name())
            };
            let message = if kind == "MessagePort" { format!("Message port at index {} is a duplicate of an earlier port.", seen.len()) }
                else { format!("{kind} at index {} is a duplicate of an earlier {kind}.", seen.len()) };
            operation.throw_data_clone_error(scope, &message);
            return None;
        }
        if let Ok(buffer) = v8::Local::<v8::ArrayBuffer>::try_from(candidate) {
            if !buffer.was_detached() && !buffer.is_detachable() {
                operation.throw_type_error(scope, &format!("ArrayBuffer at index {} is not detachable and could not be transferred.", entries.len()));
                return None;
            }
            seen.push(buffer.into());
            entries.push(WireTransfer::ArrayBuffer(buffer));
            continue;
        }
        if let Ok(object) = v8::Local::<v8::Object>::try_from(candidate) {
            match moli_webapi_declare::web_api_object_type(scope, object).map(|kind| kind.name()) {
                Some("MessagePort") => {
                    let target = moli_webapi_declare::web_api_object_target(scope, object)?;
                    if seen
                        .iter()
                        .any(|existing| existing.strict_equals(target.into()))
                    {
                        operation.throw_data_clone_error(scope, &format!("Message port at index {} is a duplicate of an earlier port.", seen.len()));
                        return None;
                    }
                    if source_port_id.is_some()
                        && message_port_id_from_object(scope, target) == source_port_id
                    {
                        operation.throw_data_clone_error(
                            scope,
                            &format!("Port at index {} contains the source port.", entries.len()),
                        );
                        return None;
                    }
                    // A missing endpoint is a detached port, checked by the
                    // transfer steps after the message's getters have run.
                    seen.push(target.into());
                    entries.push(WireTransfer::MessagePort(target));
                    continue;
                }
                Some("ReadableStream") => {
                    seen.push(object.into());
                    entries.push(WireTransfer::ReadableStream(object));
                    continue;
                }
                Some("WritableStream") => {
                    seen.push(object.into());
                    entries.push(WireTransfer::WritableStream(object));
                    continue;
                }
                Some("TransformStream") => {
                    seen.push(object.into());
                    entries.push(WireTransfer::TransformStream(object));
                    continue;
                }
                Some("OffscreenCanvas") => {
                    seen.push(object.into());
                    entries.push(WireTransfer::OffscreenCanvas(object));
                    continue;
                }
                Some("ImageBitmap") => {
                    seen.push(object.into());
                    entries.push(WireTransfer::ImageBitmap(object));
                    continue;
                }
                _ => {}
            }
        }
        if candidate.is_object() {
            operation.throw_data_clone_error(scope, &format!("Value at index {} does not have a transferable type.", entries.len()));
        } else {
            operation.throw_type_error(scope, &transfer_member_error(in_options, OBJECT_ENTRY_ERROR));
        }
        return None;
    }
    Some(PostMessageTransferList { entries })
}

/// 第二个参数可以直接是列表，也可以是选项字典；返回列表及它是否来自字典。可迭代对象按列表处理。
fn resolve_post_message_transfer_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    transfer_arg: Option<v8::Local<'s, v8::Value>>,
    interface_name: &str,
) -> Option<Option<(v8::Local<'s, v8::Value>, bool)>> {
    let Some(transfer_arg) = transfer_arg.filter(|value| !value.is_null_or_undefined()) else {
        return Some(None);
    };
    if transfer_arg.is_array() {
        return Some(Some((transfer_arg, false)));
    }
    let Ok(object) = v8::Local::<v8::Object>::try_from(transfer_arg) else {
        throw_post_message_type_error(
            scope,
            interface_name,
            "Overload resolution failed.",
        );
        return None;
    };
    if has_iterator(scope, object) {
        return Some(Some((transfer_arg, false)));
    }
    let transfer = object.get(scope, v8str(scope, "transfer").into())?;
    Some((!transfer.is_undefined()).then_some((transfer, true)))
}

fn transfer_sequence<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    operation: TransferListOperation<'_>,
    in_options: bool,
) -> Option<Vec<v8::Local<'s, v8::Value>>> {
    match webidl::convert::<webidl::Sequence<v8::Local<'s, v8::Value>>>(
        scope,
        value,
        operation.conversion_context(),
    ) {
        Ok(sequence) => Some(sequence.0),
        Err(error) => {
            if !error.is_pending_exception() {
                operation.throw_type_error(scope, &transfer_member_error(in_options, SEQUENCE_ERROR));
            }
            None
        }
    }
}

fn has_iterator<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> bool {
    object
        .get(scope, v8::Symbol::get_iterator(scope).into())
        .is_some_and(|value| !value.is_null_or_undefined())
}

fn throw_post_message_type_error(
    scope: &mut v8::PinScope<'_, '_>,
    interface_name: &str,
    message: &str,
) {
    let formatted = format!("Failed to execute 'postMessage' on '{interface_name}': {message}");
    let message = v8_string(scope, &formatted).unwrap_or_else(|| v8::String::empty(scope));
    scope.throw_exception(moli_v8_util::type_error(scope, message));
}

fn throw_data_clone_error(scope: &mut v8::PinScope<'_, '_>, message: &str) {
    let exception =
        crate::context_bootstrap::new_dom_exception_value(scope, message, "DataCloneError");
    moli_v8_util::throw_with_pending_context(scope, exception, message);
}

fn throw_post_message_data_clone_error(
    scope: &mut v8::PinScope<'_, '_>,
    interface_name: &str,
    message: &str,
) {
    let formatted = format!("Failed to execute 'postMessage' on '{interface_name}': {message}");
    let exception =
        crate::context_bootstrap::new_dom_exception_value(scope, &formatted, "DataCloneError");
    scope.throw_exception(exception);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::structured_clone::{RuntimeMessageAgentCluster, StructuredCloneMetadata};

    fn wasm_message(sender_origin: &str) -> V8StructuredClonePayload {
        let mut payload = V8StructuredClonePayload::default();
        payload.metadata = StructuredCloneMetadata {
            contains_wasm_module: true,
            origin_check_required: true,
            locked_to_sender_agent_cluster: true,
            sender_agent_cluster: Some(RuntimeMessageAgentCluster::WindowOrDedicatedWorker),
            sender_origin: Some(sender_origin.to_owned()),
        };
        payload
    }

    #[test]
    fn wasm_module_message_origin_check_allows_exact_origin_only_by_default() {
        let payload = wasm_message("https://example.test");

        assert!(wasm_module_message_allowed_for_target_origin(
            &payload,
            Some("https://example.test"),
        ));
        assert!(!wasm_module_message_allowed_for_target_origin(
            &payload,
            Some("https://www.example.test"),
        ));
        assert!(!wasm_module_message_allowed_for_target_origin(
            &payload,
            Some("null"),
        ));
    }

    #[test]
    fn wasm_module_message_origin_check_rejects_cross_origin_in_same_agent_cluster() {
        let payload = wasm_message("https://www.example.test");
        assert!(!wasm_module_message_allowed_for_target_origin(
            &payload,
            Some("https://child.example.test"),
        ));
        assert!(!wasm_module_message_allowed_for_target_origin(
            &payload,
            Some("https://www.example.test:8443"),
        ));
    }

    #[test]
    fn wasm_module_message_origin_check_rejects_different_agent_cluster() {
        let payload = wasm_message("https://example.test");

        for target_agent_cluster in [
            RuntimeMessageAgentCluster::SharedWorker,
            RuntimeMessageAgentCluster::ServiceWorker,
        ] {
            assert!(!wasm_module_message_allowed_for_target(
                &payload,
                Some("https://example.test"),
                target_agent_cluster,
            ));
        }
    }
}
