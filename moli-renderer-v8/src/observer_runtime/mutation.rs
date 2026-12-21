use super::*;

const MUTATION_RECORD_TARGET_SLOT: &str = "__moliMutationRecordTarget";
const MUTATION_RECORD_TYPE_SLOT: &str = "__moliMutationRecordType";
const MUTATION_RECORD_ATTRIBUTE_NAME_SLOT: &str = "__moliMutationRecordAttributeName";
const MUTATION_RECORD_ATTRIBUTE_NAMESPACE_SLOT: &str = "__moliMutationRecordAttributeNamespace";
const MUTATION_RECORD_OLD_VALUE_SLOT: &str = "__moliMutationRecordOldValue";
const MUTATION_RECORD_ADDED_NODES_SLOT: &str = "__moliMutationRecordAddedNodes";
const MUTATION_RECORD_REMOVED_NODES_SLOT: &str = "__moliMutationRecordRemovedNodes";
const MUTATION_RECORD_PREVIOUS_SIBLING_SLOT: &str = "__moliMutationRecordPreviousSibling";
const MUTATION_RECORD_NEXT_SIBLING_SLOT: &str = "__moliMutationRecordNextSibling";

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::MutationRecord)]
struct MutationRecordDeclaration<'scope> {
    #[webapi(slot = MUTATION_RECORD_TARGET_SLOT)]
    target: v8::Local<'scope, v8::Value>,
    #[webapi(slot = MUTATION_RECORD_TYPE_SLOT)]
    record_type: v8::Local<'scope, v8::Value>,
    #[webapi(slot = MUTATION_RECORD_ATTRIBUTE_NAME_SLOT)]
    attribute_name: v8::Local<'scope, v8::Value>,
    #[webapi(slot = MUTATION_RECORD_ATTRIBUTE_NAMESPACE_SLOT)]
    attribute_namespace: v8::Local<'scope, v8::Value>,
    #[webapi(slot = MUTATION_RECORD_OLD_VALUE_SLOT)]
    old_value: v8::Local<'scope, v8::Value>,
    #[webapi(slot = MUTATION_RECORD_ADDED_NODES_SLOT)]
    added_nodes: v8::Local<'scope, v8::Value>,
    #[webapi(slot = MUTATION_RECORD_REMOVED_NODES_SLOT)]
    removed_nodes: v8::Local<'scope, v8::Value>,
    #[webapi(slot = MUTATION_RECORD_PREVIOUS_SIBLING_SLOT)]
    previous_sibling: v8::Local<'scope, v8::Value>,
    #[webapi(slot = MUTATION_RECORD_NEXT_SIBLING_SLOT)]
    next_sibling: v8::Local<'scope, v8::Value>,
}

pub(super) struct MutationObserverDelivery<'s> {
    pub(super) observer: v8::Local<'s, v8::Object>,
    pub(super) callback: callback::PreparedObserverCallback,
    pub(super) records: Vec<QueuedMutationRecord>,
}

pub(super) struct IntersectionObserverDelivery<'s> {
    pub(super) observer: v8::Local<'s, v8::Object>,
    pub(super) callback: callback::PreparedObserverCallback,
    pub(super) entries: Vec<QueuedIntersectionEntry>,
    pub(super) options: IntersectionObserverOptions,
}

pub(super) fn invoke_mutation_deliveries<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    deliveries: Vec<MutationObserverDelivery<'s>>,
) {
    for delivery in deliveries {
        if !delivery.callback.is_current(unsafe { &*host_ptr }) {
            continue;
        }
        let records_array = build_mutation_records_array(scope, host_ptr, &delivery.records);
        let observer_value: v8::Local<'_, v8::Value> = delivery.observer.into();
        match delivery.callback.invoke(
            scope,
            host_ptr,
            "MutationObserver callback",
            observer_value,
            &[records_array.into(), observer_value],
        ) {
            WindowWebIdlCallbackFunctionOutcome::Threw(report) => {
                report_event_callback_exception(
                    scope,
                    host_ptr,
                    "mutationobserver",
                    delivery.callback.relevant_identity(),
                    None,
                    &report,
                );
            }
            WindowWebIdlCallbackFunctionOutcome::Returned
            | WindowWebIdlCallbackFunctionOutcome::Retired => {}
        }
    }
}

impl MutationObserverState {
    pub(super) fn matching_record(
        &self,
        dom_host: &DomHost,
        record: &DomMutationRecord,
    ) -> Option<QueuedMutationRecord> {
        let registration = self
            .registrations
            .iter()
            .rev()
            .find(|registration| registration.matches(dom_host, record))?;
        Some(registration.project_record(record))
    }

    pub(super) fn coalesce_child_list_replacement_records(
        &mut self,
        target: NativeNodeId,
        added_nodes: &[NativeNodeId],
        removed_nodes: &[NativeNodeId],
        previous_sibling: Option<NativeNodeId>,
        next_sibling: Option<NativeNodeId>,
    ) {
        let mut next_records = Vec::with_capacity(self.queued_records.len());
        let mut replacement_index = None;
        for record in self.queued_records.drain(..) {
            if child_list_record_belongs_to_replacement(&record, target, added_nodes, removed_nodes)
            {
                replacement_index.get_or_insert(next_records.len());
                continue;
            }
            next_records.push(record);
        }
        if let Some(index) = replacement_index {
            next_records.insert(
                index,
                QueuedMutationRecord {
                    target,
                    kind: QueuedMutationRecordKind::ChildList {
                        added_nodes: Arc::from(added_nodes),
                        removed_nodes: Arc::from(removed_nodes),
                        previous_sibling,
                        next_sibling,
                    },
                },
            );
        }
        self.queued_records = next_records;
    }
}

fn child_list_record_belongs_to_replacement(
    record: &QueuedMutationRecord,
    target: NativeNodeId,
    added_nodes: &[NativeNodeId],
    removed_nodes: &[NativeNodeId],
) -> bool {
    if record.target != target {
        return false;
    }
    let QueuedMutationRecordKind::ChildList {
        added_nodes: record_added_nodes,
        removed_nodes: record_removed_nodes,
        ..
    } = &record.kind
    else {
        return false;
    };
    if !added_nodes.is_empty()
        && record_added_nodes.as_ref() == added_nodes
        && record_removed_nodes.is_empty()
    {
        return true;
    }
    record_added_nodes.is_empty()
        && !record_removed_nodes.is_empty()
        && record_removed_nodes
            .iter()
            .all(|node| removed_nodes.contains(node))
}

impl MutationObserverRegistration {
    fn matches(&self, dom_host: &DomHost, record: &DomMutationRecord) -> bool {
        if self.target != record.target()
            && (!self.options.subtree
                || !is_ancestor_or_self(dom_host, self.target, record.target()))
        {
            return false;
        }

        match record.kind() {
            DomMutationRecordKind::Attributes(mutation) => {
                if !self.options.attributes {
                    return false;
                }
                self.options.attribute_filter.as_ref().is_none_or(|filter| {
                    filter.contains(mutation.local_name())
                        || filter.contains(&mutation.local_name().to_ascii_lowercase())
                })
            }
            DomMutationRecordKind::CharacterData { .. } => self.options.character_data,
            DomMutationRecordKind::ChildList(_) => self.options.child_list,
        }
    }

    fn project_record(&self, record: &DomMutationRecord) -> QueuedMutationRecord {
        let kind = match record.kind() {
            DomMutationRecordKind::Attributes(mutation) => QueuedMutationRecordKind::Attributes {
                attribute_name: mutation.local_name().to_owned(),
                attribute_namespace: mutation.namespace().map(str::to_owned),
                old_value: self
                    .options
                    .attribute_old_value
                    .then(|| mutation.old_value().map(str::to_owned))
                    .flatten(),
            },
            DomMutationRecordKind::CharacterData { old_value } => {
                QueuedMutationRecordKind::CharacterData {
                    old_value: self
                        .options
                        .character_data_old_value
                        .then(|| old_value.clone())
                        .flatten(),
                }
            }
            DomMutationRecordKind::ChildList(mutation) => QueuedMutationRecordKind::ChildList {
                added_nodes: mutation.shared_added_nodes(),
                removed_nodes: mutation.shared_removed_nodes(),
                previous_sibling: mutation.previous_sibling(),
                next_sibling: mutation.next_sibling(),
            },
        };
        QueuedMutationRecord {
            target: record.target(),
            kind,
        }
    }
}


pub(crate) fn mutation_observer_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !args.is_construct_call() {
        throw_type_error(
            scope,
            "Failed to construct 'MutationObserver': Please use the 'new' operator.",
        );
        return;
    }
    let Some(parsed) = webidl::parse_args::<MutationObserverConstructorArgs>(scope, &args) else {
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set_undefined();
        return;
    };
    dom_access::init_mutation_observer(scope, host_ptr, args.this(), parsed.callback);
    rv.set(args.this().into());
}

pub(crate) fn mutation_observer_observe_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let raw_target = args.get(0);
    let Some(target) = callback_value_dom_handle(scope, raw_target)
        .or_else(|| detached_native_target_handle(scope, raw_target))
    else {
        if is_detached_node_value(scope, raw_target) {
            match parse_mutation_observer_options(scope, args.get(1)) {
                Ok(_) => {
                    rv.set_undefined();
                    return;
                }
                Err(message) => {
                    throw_type_error(scope, message);
                    return;
                }
            }
        }
        throw_type_error(
            scope,
            "Failed to execute 'observe' on 'MutationObserver': parameter 1 is not of type 'Node'.",
        );
        return;
    };
    let options = match parse_mutation_observer_options(scope, args.get(1)) {
        Ok(options) => options,
        Err(message) => {
            throw_type_error(scope, message);
            return;
        }
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set_undefined();
        return;
    };
    dom_access::observe_mutation_target(scope, host_ptr, args.this(), target, options);
    rv.set_undefined();
}

fn detached_native_target_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<NativeNodeId> {
    let object = v8::Local::<v8::Object>::try_from(value).ok()?;
    let runtime_ptr = context_host_ptr_from_global_bridge(scope)?;
    detached_native_handle_for_runtime(scope, runtime_ptr, object)
}

fn is_detached_node_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'_, v8::Value>,
) -> bool {
    let Ok(object) = v8::Local::<v8::Object>::try_from(value) else {
        return false;
    };
    let object = v8::Global::new(scope, object);
    let object = v8::Local::new(scope, object);
    get_private_object(scope, object, DETACHED_STATE_SLOT).is_some()
}

pub(crate) fn mutation_observer_disconnect_callback(
    scope: &mut v8::PinScope<'_, '_>,
    args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set_undefined();
        return;
    };
    dom_access::disconnect_mutation_observer(scope, host_ptr, args.this());
    rv.set_undefined();
}

pub(crate) fn mutation_observer_take_records_callback(
    scope: &mut v8::PinScope<'_, '_>,
    args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set(v8::Array::new(scope, 0).into());
        return;
    };
    let Some(records) = dom_access::take_mutation_records(scope, host_ptr, args.this()) else {
        rv.set(v8::Array::new(scope, 0).into());
        return;
    };
    rv.set(records.into());
}


pub(super) fn build_mutation_records_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    records: &[QueuedMutationRecord],
) -> v8::Local<'s, v8::Array> {
    let values = records
        .iter()
        .map(|record| {
            build_mutation_record_object(scope, host_ptr, record)
                .map(v8::Local::<v8::Value>::from)
                .unwrap_or_else(|| v8::null(scope).into())
        })
        .collect::<Vec<_>>();
    serialize_v8_iter_array(scope, values).unwrap_or_else(|| v8::Array::new(scope, 0))
}

fn build_mutation_record_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    record: &QueuedMutationRecord,
) -> Option<v8::Local<'s, v8::Object>> {
    let target = wrap_node_handle(scope, host_ptr, record.target)?;
    let (
        record_type,
        attribute_name,
        attribute_namespace,
        old_value,
        added_nodes,
        removed_nodes,
        previous_sibling,
        next_sibling,
    ) = match &record.kind {
        QueuedMutationRecordKind::Attributes {
            attribute_name,
            attribute_namespace,
            old_value,
        } => {
            let attribute_namespace_value = attribute_namespace
                .as_ref()
                .and_then(|namespace| v8_string(scope, namespace))
                .map(v8::Local::<v8::Value>::from)
                .unwrap_or_else(|| v8::null(scope).into());
            let added_nodes = build_static_handle_node_list_wrapper(scope, host_ptr, &[]);
            let removed_nodes = build_static_handle_node_list_wrapper(scope, host_ptr, &[]);
            (
                v8str(scope, "attributes").into(),
                v8_string(scope, attribute_name)?.into(),
                attribute_namespace_value,
                old_value
                    .as_ref()
                    .and_then(|value| v8_string(scope, value))
                    .map(v8::Local::<v8::Value>::from)
                    .unwrap_or_else(|| v8::null(scope).into()),
                added_nodes.into(),
                removed_nodes.into(),
                v8::null(scope).into(),
                v8::null(scope).into(),
            )
        }
        QueuedMutationRecordKind::CharacterData { old_value } => {
            let added_nodes = build_static_handle_node_list_wrapper(scope, host_ptr, &[]);
            let removed_nodes = build_static_handle_node_list_wrapper(scope, host_ptr, &[]);
            (
                v8str(scope, "characterData").into(),
                v8::null(scope).into(),
                v8::null(scope).into(),
                old_value
                    .as_ref()
                    .and_then(|value| v8_string(scope, value))
                    .map(v8::Local::<v8::Value>::from)
                    .unwrap_or_else(|| v8::null(scope).into()),
                added_nodes.into(),
                removed_nodes.into(),
                v8::null(scope).into(),
                v8::null(scope).into(),
            )
        }
        QueuedMutationRecordKind::ChildList {
            added_nodes,
            removed_nodes,
            previous_sibling,
            next_sibling,
        } => {
            let added_nodes = build_static_handle_node_list_wrapper(scope, host_ptr, added_nodes);
            let removed_nodes =
                build_static_handle_node_list_wrapper(scope, host_ptr, removed_nodes);
            let previous_sibling = previous_sibling
                .and_then(|handle| wrap_node_handle(scope, host_ptr, handle))
                .map(v8::Local::<v8::Value>::from)
                .unwrap_or_else(|| v8::null(scope).into());
            let next_sibling = next_sibling
                .and_then(|handle| wrap_node_handle(scope, host_ptr, handle))
                .map(v8::Local::<v8::Value>::from)
                .unwrap_or_else(|| v8::null(scope).into());
            (
                v8str(scope, "childList").into(),
                v8::null(scope).into(),
                v8::null(scope).into(),
                v8::null(scope).into(),
                added_nodes.into(),
                removed_nodes.into(),
                previous_sibling,
                next_sibling,
            )
        }
    };
    MutationRecordDeclaration {
        target: target.into(),
        record_type,
        attribute_name,
        attribute_namespace,
        old_value,
        added_nodes,
        removed_nodes,
        previous_sibling,
        next_sibling,
    }
    .bind(scope)
    .ok()
}


fn parse_mutation_observer_options(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> Result<MutationObserverOptions, &'static str> {
    let object = v8::Local::<v8::Object>::try_from(value).map_err(
        |_| "Failed to execute 'observe' on 'MutationObserver': parameter 2 is not an object.",
    )?;
    let attributes_specified = has_property(scope, object, "attributes");
    let attributes_enabled = bool_option(scope, object, "attributes");
    let character_data_specified = has_property(scope, object, "characterData");
    let character_data_enabled = bool_option(scope, object, "characterData");
    let mut options = MutationObserverOptions {
        child_list: bool_option(scope, object, "childList"),
        attributes: attributes_enabled,
        character_data: character_data_enabled,
        subtree: bool_option(scope, object, "subtree"),
        attribute_old_value: bool_option(scope, object, "attributeOldValue"),
        character_data_old_value: bool_option(scope, object, "characterDataOldValue"),
        attribute_filter: string_set_option(scope, object, "attributeFilter"),
    };

    if attributes_specified
        && !attributes_enabled
        && (options.attribute_old_value || options.attribute_filter.is_some())
    {
        return Err(
            "Failed to execute 'observe' on 'MutationObserver': attributeOldValue and attributeFilter require attributes to be true.",
        );
    }
    if character_data_specified && !character_data_enabled && options.character_data_old_value {
        return Err(
            "Failed to execute 'observe' on 'MutationObserver': characterDataOldValue requires characterData to be true.",
        );
    }

    if !attributes_specified && (options.attribute_old_value || options.attribute_filter.is_some())
    {
        options.attributes = true;
    }
    if !character_data_specified && options.character_data_old_value {
        options.character_data = true;
    }
    if !options.child_list && !options.attributes && !options.character_data {
        return Err(
            "Failed to execute 'observe' on 'MutationObserver': The options object must set at least one of 'attributes', 'characterData', or 'childList' to true.",
        );
    }
    Ok(options)
}

fn has_property(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    key: &str,
) -> bool {
    let Some(key) = v8_string(scope, key) else {
        return false;
    };
    object.has(scope, key.into()).unwrap_or(false)
}

