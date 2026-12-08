#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RendererDocumentIsolateAccountingDiagnostics {
    pub created: u64,
    pub destroyed: u64,
    pub live: u64,
    pub reserved: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RendererActivityDiagnostics {
    pub document_context_count: usize,
    pub isolated_world_context_count: usize,
    pub child_default_context_count: usize,
    pub pending_subresource_requests: usize,
    pub pending_subresource_fetch_infos: usize,
    pub pending_subresource_continue_events: usize,
    pub pending_file_chooser_activations: usize,
    pub pending_download_activations: usize,
    pub pending_javascript_dialogs: usize,
    pub pending_runtime_binding_calls: usize,
    pub pending_inspector_messages: usize,
    pub runtime_console_messages_with_context: usize,
    pub runtime_console_messages_by_context: BTreeMap<i64, usize>,
    pub runtime_lifecycle_errors: usize,
    pub completed_child_frame_navigation_loads: usize,
    pub pending_popup_activations: usize,
    pub dedicated_worker_loading_count: usize,
    pub dedicated_worker_running_worker_isolate_count: usize,
    pub pending_webcrypto_tasks: usize,
    pub pending_opfs_tasks: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RendererRuntimeObservableSourceSummary {
    default_execution_context_id: Option<i64>,
    source_items: Vec<RendererRuntimeObservableSourceItem>,
    #[cfg(feature = "devtools-protocol")]
    inspector_issues: Vec<moli_page_types::InspectorIssueSnapshot>,
}

#[derive(Debug, Clone, serde::Deserialize, PartialEq, Eq)]
pub struct RuntimeConsoleMessageSnapshot {
    #[serde(rename = "executionContextId")]
    pub execution_context_id: i64,
    pub message: String,
    #[serde(default)]
    pub args: Vec<Value>,
    #[serde(default)]
    pub stack: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RendererCountEntry {
    pub name: String,
    pub count: usize,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RendererRuntimeHeapSpaceUsage {
    pub name: String,
    pub size: usize,
    pub used_size: usize,
    pub available_size: usize,
    pub physical_size: usize,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RendererMoliMemoryScopeDiagnostics {
    pub v8_heap: &'static str,
    pub v8_heap_is_target_local: bool,
    pub counters: &'static str,
    pub garbage_collection: &'static str,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RendererMoliDomMemoryDiagnostics {
    pub node_count: usize,
    pub connected_node_count: usize,
    pub in_document_tree_node_count: usize,
    pub parser_created_node_count: usize,
    pub node_counts_by_kind: BTreeMap<String, usize>,
    pub top_element_tags: Vec<RendererCountEntry>,
    pub attribute_count: usize,
    pub attribute_name_bytes: usize,
    pub attribute_value_bytes: usize,
    pub element_name_bytes: usize,
    pub text_node_count: usize,
    pub text_bytes: usize,
    pub comment_bytes: usize,
    pub cdata_bytes: usize,
    pub processing_instruction_bytes: usize,
    pub string_payload_bytes: usize,
    pub script_element_count: usize,
    pub external_script_count: usize,
    pub external_script_src_bytes: usize,
    pub inline_script_text_bytes: usize,
    pub image_element_count: usize,
    pub iframe_element_count: usize,
    pub style_element_count: usize,
    pub link_stylesheet_count: usize,
    pub template_content_count: usize,
    pub parse_error_count: usize,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RendererMoliRuntimeMemoryDiagnostics {
    pub runtime_observable_context_count: usize,
    pub isolated_context_count: usize,
    pub child_default_context_count: usize,
    pub child_browsing_context_count: usize,
    pub pending_subresource_requests: usize,
    pub pending_subresource_fetch_infos: usize,
    pub pending_subresource_continue_events: usize,
    pub pending_runtime_binding_calls: usize,
    pub completed_child_frame_navigation_loads: usize,
    pub pending_inspector_messages: usize,
    pub inspector_session_registry_owner: &'static str,
    pub inspector_session_registry_lifetime_scope: &'static str,
    pub inspector_session_count: usize,
    pub inspector_context_group_id: i32,
    pub inspector_context_group_scope: &'static str,
    pub inspector_context_registration_count: usize,
    pub main_window_proxy_identity_hash: Option<i32>,
    pub inspector_default_context_registry_count: usize,
    pub inspector_default_context_registry_scope: &'static str,
    pub v8_foreground_task_wake_scope: &'static str,
    pub v8_foreground_task_wake_context_group_id_available: bool,
    pub v8_foreground_task_wake_internal_policy: &'static str,
    pub v8_foreground_task_wake_external_policy: &'static str,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RendererScriptSourceMemoryDiagnostics {
    pub url: String,
    pub source_bytes: usize,
    pub kind: String,
    pub mode: String,
    pub source_kind: String,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RendererScriptExecutionMemoryDiagnostics {
    pub execution_count: usize,
    pub total_source_bytes: usize,
    pub inline_source_bytes: usize,
    pub external_source_bytes: usize,
    pub classic_source_bytes: usize,
    pub module_source_bytes: usize,
    pub import_map_source_bytes: usize,
    pub data_block_source_bytes: usize,
    pub inline_execution_count: usize,
    pub external_execution_count: usize,
    pub classic_execution_count: usize,
    pub module_execution_count: usize,
    pub import_map_execution_count: usize,
    pub data_block_execution_count: usize,
    pub largest_sources: Vec<RendererScriptSourceMemoryDiagnostics>,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RendererMoliMemoryDiagnostics {
    pub scope: RendererMoliMemoryScopeDiagnostics,
    pub dom: RendererMoliDomMemoryDiagnostics,
    pub runtime: RendererMoliRuntimeMemoryDiagnostics,
    pub script_execution: RendererScriptExecutionMemoryDiagnostics,
}

#[derive(Debug, Clone, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RendererRuntimeHeapUsage {
    pub used_size: usize,
    pub total_size: usize,
    pub total_heap_size_executable: usize,
    pub total_physical_size: usize,
    pub total_available_size: usize,
    pub heap_size_limit: usize,
    pub malloced_memory: usize,
    pub peak_malloced_memory: usize,
    pub external_memory: usize,
    pub number_of_native_contexts: usize,
    pub number_of_detached_contexts: usize,
    pub total_allocated_bytes: u64,
    pub total_global_handles_size: usize,
    pub used_global_handles_size: usize,
    pub heap_spaces: Vec<RendererRuntimeHeapSpaceUsage>,
    pub moli: RendererMoliMemoryDiagnostics,
}

impl RendererRuntimeHeapUsage {
    pub fn to_diagnostics_json(&self) -> Value {
        serde_json::to_value(self).expect("renderer runtime heap usage should serialize")
    }
}

#[derive(Debug, Clone, Default, serde::Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RendererPerformanceMetricSnapshot {
    pub time_origin_ms: Option<f64>,
    pub now_ms: Option<f64>,
    pub navigation_start_ms: Option<f64>,
    pub dom_content_loaded_ms: Option<f64>,
    pub load_event_ms: Option<f64>,
    pub document_count: Option<f64>,
    pub frame_count: Option<f64>,
    pub node_count: Option<f64>,
    pub resource_count: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RendererRuntimeObservableSourceItem {
    ConsoleMessage {
        message: RuntimeConsoleMessageSnapshot,
        context_count_end: usize,
    },
    LifecycleError {
        text: String,
        execution_context_id: Option<i64>,
        exception_index: usize,
    },
}

impl RendererRuntimeObservableSourceItem {
    fn console_message(message: RuntimeConsoleMessageSnapshot, context_count_end: usize) -> Self {
        Self::ConsoleMessage {
            message,
            context_count_end,
        }
    }

    fn lifecycle_error(
        text: String,
        execution_context_id: Option<i64>,
        exception_index: usize,
    ) -> Self {
        Self::LifecycleError {
            text,
            execution_context_id,
            exception_index,
        }
    }
}

impl RendererRuntimeObservableSourceSummary {
    pub fn from_source_messages(
        default_execution_context_id: Option<i64>,
        console_messages: Vec<RuntimeConsoleMessageSnapshot>,
        lifecycle_error_messages: Vec<String>,
    ) -> Self {
        let mut source_items = console_messages
            .into_iter()
            .scan(BTreeMap::<i64, usize>::new(), |counts, message| {
                let context_count = counts.entry(message.execution_context_id).or_default();
                *context_count = context_count
                    .checked_add(1)
                    .expect("runtime observable source item context count overflow");
                Some(RendererRuntimeObservableSourceItem::console_message(
                    message,
                    *context_count,
                ))
            })
            .collect::<Vec<_>>();
        source_items.extend(lifecycle_error_messages.into_iter().enumerate().map(
            |(exception_index, error)| {
                RendererRuntimeObservableSourceItem::lifecycle_error(
                    error,
                    default_execution_context_id,
                    exception_index,
                )
            },
        ));
        Self::from_source_items(default_execution_context_id, source_items)
    }

    pub fn is_empty(&self) -> bool {
        #[cfg(feature = "devtools-protocol")]
        if !self.inspector_issues.is_empty() {
            return false;
        }
        self.source_items.is_empty()
    }

    pub fn add_lifecycle_error_messages(&mut self, lifecycle_errors: Vec<String>) {
        let lifecycle_error_start = self.lifecycle_errors();
        self.source_items
            .extend(lifecycle_errors.iter().enumerate().map(|(offset, error)| {
                RendererRuntimeObservableSourceItem::lifecycle_error(
                    error.clone(),
                    self.default_execution_context_id,
                    lifecycle_error_start
                        .checked_add(offset)
                        .expect("runtime observable lifecycle error index overflow"),
                )
            }));
    }

    pub fn default_execution_context_id(&self) -> Option<i64> {
        self.default_execution_context_id
    }

    #[cfg(feature = "devtools-protocol")]
    pub fn inspector_issues(&self) -> &[moli_page_types::InspectorIssueSnapshot] {
        &self.inspector_issues
    }

    #[cfg(feature = "devtools-protocol")]
    pub fn set_inspector_issues(&mut self, issues: Vec<moli_page_types::InspectorIssueSnapshot>) {
        self.inspector_issues = issues;
    }

    pub fn console_messages_with_context(&self) -> usize {
        self.source_items
            .iter()
            .filter(|item| {
                matches!(
                    item,
                    RendererRuntimeObservableSourceItem::ConsoleMessage { .. }
                )
            })
            .count()
    }

    pub fn console_messages_by_context(&self) -> BTreeMap<i64, usize> {
        let mut counts = BTreeMap::<i64, usize>::new();
        for item in &self.source_items {
            if let RendererRuntimeObservableSourceItem::ConsoleMessage { message, .. } = item {
                let count = counts.entry(message.execution_context_id).or_default();
                *count = (*count)
                    .checked_add(1)
                    .expect("runtime observable console message context count overflow");
            }
        }
        counts
    }

    pub fn lifecycle_errors(&self) -> usize {
        self.source_items
            .iter()
            .filter(|item| {
                matches!(
                    item,
                    RendererRuntimeObservableSourceItem::LifecycleError { .. }
                )
            })
            .count()
    }

    pub fn source_items(&self) -> &[RendererRuntimeObservableSourceItem] {
        &self.source_items
    }

    pub fn from_source_items(
        default_execution_context_id: Option<i64>,
        source_items: Vec<RendererRuntimeObservableSourceItem>,
    ) -> Self {
        Self {
            default_execution_context_id,
            source_items,
            #[cfg(feature = "devtools-protocol")]
            inspector_issues: Vec::new(),
        }
    }
}

fn source_items_for_snapshot(
    default_execution_context_id: Option<i64>,
    source_items: &[RendererRuntimeObservableSourceItem],
) -> Vec<RendererRuntimeObservableSourceItem> {
    source_items
        .iter()
        .cloned()
        .map(|item| match item {
            RendererRuntimeObservableSourceItem::ConsoleMessage {
                message,
                context_count_end,
            } => RendererRuntimeObservableSourceItem::console_message(message, context_count_end),
            RendererRuntimeObservableSourceItem::LifecycleError {
                text,
                exception_index,
                ..
            } => RendererRuntimeObservableSourceItem::lifecycle_error(
                text,
                default_execution_context_id,
                exception_index,
            ),
        })
        .collect()
}

fn source_item_next_context_count(
    source_items: &[RendererRuntimeObservableSourceItem],
    execution_context_id: i64,
) -> usize {
    source_items
        .iter()
        .filter(|item| {
            matches!(
                item,
                RendererRuntimeObservableSourceItem::ConsoleMessage { message, .. }
                    if message.execution_context_id == execution_context_id
            )
        })
        .count()
        .checked_add(1)
        .expect("runtime observable source item context count overflow")
}

fn source_item_next_lifecycle_error_index(
    source_items: &[RendererRuntimeObservableSourceItem],
) -> usize {
    source_items
        .iter()
        .filter(|item| {
            matches!(
                item,
                RendererRuntimeObservableSourceItem::LifecycleError { .. }
            )
        })
        .count()
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct RendererRuntimeObservableSourceQueue {
    source_items: Vec<RendererRuntimeObservableSourceItem>,
    pending_console_events: Vec<PendingRuntimeObservableConsoleSourceEvent>,
    report_default_console_message_count: usize,
}

impl RendererRuntimeObservableSourceQueue {
    pub(crate) fn record_lifecycle_error(&mut self, message: String) {
        let exception_index = source_item_next_lifecycle_error_index(&self.source_items);
        self.source_items
            .push(RendererRuntimeObservableSourceItem::lifecycle_error(
                message,
                None,
                exception_index,
            ));
    }

    pub(crate) fn record_pending_console_event(
        &mut self,
        event: PendingRuntimeObservableConsoleSourceEvent,
    ) {
        self.pending_console_events.push(event);
    }

    pub(crate) fn record_console_message(&mut self, message: RuntimeConsoleMessageSnapshot) {
        let context_count_end =
            source_item_next_context_count(&self.source_items, message.execution_context_id);
        self.source_items
            .push(RendererRuntimeObservableSourceItem::console_message(
                message,
                context_count_end,
            ));
    }

    #[cfg(test)]
    pub(crate) fn sync_console_events(
        &mut self,
        active_contexts: &BTreeSet<i64>,
        active_tokens: &BTreeSet<RuntimeObservableContextToken>,
        token_to_execution_context_id: &BTreeMap<RuntimeObservableContextToken, i64>,
        pending_console_events: Vec<PendingRuntimeObservableConsoleSourceEvent>,
    ) {
        self.sync_source_events(
            active_contexts,
            active_tokens,
            token_to_execution_context_id,
            pending_console_events,
        );
    }

    pub(crate) fn sync_source_events(
        &mut self,
        active_contexts: &BTreeSet<i64>,
        active_tokens: &BTreeSet<RuntimeObservableContextToken>,
        token_to_execution_context_id: &BTreeMap<RuntimeObservableContextToken, i64>,
        pending_console_events: Vec<PendingRuntimeObservableConsoleSourceEvent>,
    ) {
        self.source_items.retain(|item| match item {
            RendererRuntimeObservableSourceItem::ConsoleMessage { message, .. } => {
                active_contexts.contains(&message.execution_context_id)
            }
            RendererRuntimeObservableSourceItem::LifecycleError { .. } => true,
        });

        self.pending_console_events.extend(pending_console_events);
        let pending_events = std::mem::take(&mut self.pending_console_events);
        for event in pending_events {
            if !active_tokens.contains(&event.context_token()) {
                continue;
            }
            if let Some(execution_context_id) =
                token_to_execution_context_id.get(&event.context_token())
            {
                let context_count_end =
                    source_item_next_context_count(&self.source_items, *execution_context_id);
                let message = event.into_runtime_console_message_snapshot(*execution_context_id);
                self.source_items
                    .push(RendererRuntimeObservableSourceItem::console_message(
                        message,
                        context_count_end,
                    ));
            } else {
                self.pending_console_events.push(event);
            }
        }
    }

    pub(crate) fn snapshot(
        &self,
        default_execution_context_id: Option<i64>,
    ) -> Option<RendererRuntimeObservableSourceSummary> {
        let source = RendererRuntimeObservableSourceSummary::from_source_items(
            default_execution_context_id,
            source_items_for_snapshot(default_execution_context_id, &self.source_items),
        );
        (!source.is_empty()).then_some(source)
    }

    pub(crate) fn take_report_observable_output(
        &mut self,
        default_execution_context_id: Option<i64>,
        default_context_token: RuntimeObservableContextToken,
    ) -> ScriptObservableOutput {
        let mut output = ScriptObservableOutput::default();
        let mut default_console_message_count = 0usize;
        for item in &self.source_items {
            match item {
                RendererRuntimeObservableSourceItem::ConsoleMessage { message, .. }
                    if Some(message.execution_context_id) == default_execution_context_id =>
                {
                    if default_console_message_count >= self.report_default_console_message_count {
                        output.push_item(ScriptObservableOutputItem::ConsoleMessage(
                            message.message.clone(),
                        ));
                    }
                    default_console_message_count = default_console_message_count
                        .checked_add(1)
                        .expect("report observable console message count overflow");
                }
                RendererRuntimeObservableSourceItem::LifecycleError { text, .. } => {
                    output.push_item(ScriptObservableOutputItem::LifecycleError(text.clone()));
                }
                RendererRuntimeObservableSourceItem::ConsoleMessage { .. } => {}
            }
        }
        for event in &self.pending_console_events {
            if event.context_token() != default_context_token {
                continue;
            }
            if default_console_message_count >= self.report_default_console_message_count {
                output.push_item(ScriptObservableOutputItem::ConsoleMessage(
                    event.message().to_owned(),
                ));
            }
            default_console_message_count = default_console_message_count
                .checked_add(1)
                .expect("report observable pending console message count overflow");
        }
        self.report_default_console_message_count = default_console_message_count;
        self.source_items.retain(|item| {
            matches!(
                item,
                RendererRuntimeObservableSourceItem::ConsoleMessage { .. }
            )
        });
        output
    }

    pub(crate) fn append_lifecycle_error_messages_to_snapshot(
        snapshot: &mut Option<RendererRuntimeObservableSourceSummary>,
        default_execution_context_id: Option<i64>,
        lifecycle_error_messages: Vec<String>,
    ) {
        if lifecycle_error_messages.is_empty() {
            return;
        }
        if let Some(source) = snapshot.as_mut() {
            source.add_lifecycle_error_messages(lifecycle_error_messages);
        } else {
            *snapshot = Some(
                RendererRuntimeObservableSourceSummary::from_source_messages(
                    default_execution_context_id,
                    Vec::new(),
                    lifecycle_error_messages,
                ),
            );
        }
    }

    pub(crate) fn append_report_observable_items_to_snapshot(
        snapshot: &mut Option<RendererRuntimeObservableSourceSummary>,
        default_execution_context_id: Option<i64>,
        items: &[ScriptObservableOutputItem],
    ) -> usize {
        let lifecycle_error_messages = items
            .iter()
            .filter_map(|item| match item {
                ScriptObservableOutputItem::ConsoleMessage(_) => None,
                ScriptObservableOutputItem::LifecycleError(error) => Some(error.clone()),
                _ => None,
            })
            .collect::<Vec<_>>();
        let lifecycle_error_count = lifecycle_error_messages.len();
        Self::append_lifecycle_error_messages_to_snapshot(
            snapshot,
            default_execution_context_id,
            lifecycle_error_messages,
        );
        #[cfg(feature = "devtools-protocol")]
        let inspector_issues = items
            .iter()
            .filter_map(|item| match item {
                ScriptObservableOutputItem::InspectorIssue(issue) => Some((**issue).clone()),
                ScriptObservableOutputItem::ConsoleMessage(_)
                | ScriptObservableOutputItem::LifecycleError(_) => None,
            })
            .collect::<Vec<_>>();
        #[cfg(feature = "devtools-protocol")]
        if !inspector_issues.is_empty() {
            if snapshot.is_none() {
                *snapshot = Some(RendererRuntimeObservableSourceSummary::from_source_items(
                    default_execution_context_id,
                    Vec::new(),
                ));
            }
            if let Some(source) = snapshot.as_mut() {
                source.set_inspector_issues(inspector_issues);
            }
        }
        lifecycle_error_count
    }

    #[cfg(test)]
    pub(crate) fn lifecycle_error_messages_for_testing(&self) -> Vec<String> {
        self.source_items
            .iter()
            .filter_map(|item| match item {
                RendererRuntimeObservableSourceItem::ConsoleMessage { .. } => None,
                RendererRuntimeObservableSourceItem::LifecycleError { text, .. } => {
                    Some(text.clone())
                }
            })
            .collect()
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RendererPageDiagnosticsSnapshot {
    document_lifecycle_identity: Option<RendererDocumentLifecycleIdentity>,
    document_input_stream_opened: bool,
    runtime_observable_source: Option<RendererRuntimeObservableSourceSummary>,
    pub diagnostics: RendererActivityDiagnostics,
}

impl RendererPageDiagnosticsSnapshot {
    pub fn from_diagnostics(diagnostics: RendererActivityDiagnostics) -> Self {
        Self {
            diagnostics,
            ..Default::default()
        }
    }

    pub fn from_runtime_observable_source(source: RendererRuntimeObservableSourceSummary) -> Self {
        Self {
            runtime_observable_source: Some(source),
            ..Default::default()
        }
    }

    pub fn document_lifecycle_identity(&self) -> Option<RendererDocumentLifecycleIdentity> {
        self.document_lifecycle_identity
    }

    pub(crate) fn set_document_lifecycle_identity(
        &mut self,
        identity: RendererDocumentLifecycleIdentity,
    ) {
        self.document_lifecycle_identity = Some(identity);
    }

    pub fn document_input_stream_opened(&self) -> bool {
        self.document_input_stream_opened
    }

    pub fn set_document_input_stream_opened(&mut self, opened: bool) {
        self.document_input_stream_opened = opened;
    }

    pub fn runtime_observable_source(&self) -> Option<&RendererRuntimeObservableSourceSummary> {
        self.runtime_observable_source.as_ref()
    }

    pub fn set_runtime_observable_source(
        &mut self,
        source: Option<RendererRuntimeObservableSourceSummary>,
    ) {
        self.runtime_observable_source = source;
    }

    pub fn has_runtime_observable_source(&self) -> bool {
        self.runtime_observable_source.is_some()
    }

    pub fn append_report_observable_items(
        &mut self,
        default_execution_context_id: Option<i64>,
        items: &[ScriptObservableOutputItem],
    ) -> usize {
        RendererRuntimeObservableSourceQueue::append_report_observable_items_to_snapshot(
            &mut self.runtime_observable_source,
            default_execution_context_id,
            items,
        )
    }
}

#[cfg(test)]
mod page_diagnostics_snapshot_tests {
    use std::collections::{BTreeMap, BTreeSet};

    use super::{
        PendingRuntimeObservableConsoleSourceEvent, RendererRuntimeObservableSourceItem,
        RendererRuntimeObservableSourceQueue, RendererRuntimeObservableSourceSummary,
        RuntimeConsoleMessageSnapshot, RuntimeObservableContextToken,
    };
    use crate::types::ScriptObservableOutputItem;

    #[test]
    fn runtime_observable_source_summary_counts_source_items_by_context() {
        let source = RendererRuntimeObservableSourceSummary::from_source_messages(
            Some(11),
            vec![
                runtime_console_message(3, "first"),
                runtime_console_message(7, "second"),
                runtime_console_message(3, "third"),
            ],
            vec!["failure".to_owned()],
        );

        assert_eq!(source.default_execution_context_id(), Some(11));
        assert_eq!(source.console_messages_with_context(), 3);
        assert_eq!(source.console_messages_by_context().get(&3), Some(&2));
        assert_eq!(source.console_messages_by_context().get(&7), Some(&1));
        assert_eq!(source.lifecycle_errors(), 1);
        assert!(
            matches!(
                &source.source_items()[0],
                RendererRuntimeObservableSourceItem::ConsoleMessage {
                    message,
                    context_count_end: 1,
                } if message.execution_context_id == 3 && message.message == "first"
            ),
            "renderer source summary should expose append-time console cursor item"
        );
        assert!(
            matches!(
                &source.source_items()[2],
                RendererRuntimeObservableSourceItem::ConsoleMessage {
                    message,
                    context_count_end: 2,
                } if message.execution_context_id == 3 && message.message == "third"
            ),
            "renderer source item should carry the per-context end cursor"
        );
        assert!(
            matches!(
                &source.source_items()[3],
                RendererRuntimeObservableSourceItem::LifecycleError {
                    text,
                    execution_context_id: Some(11),
                    exception_index: 0,
                } if text == "failure"
            ),
            "renderer source summary should expose append-time lifecycle cursor item"
        );
    }

    #[test]
    fn runtime_observable_source_queue_owns_lifecycle_errors() {
        let mut queue = RendererRuntimeObservableSourceQueue::default();
        queue.record_lifecycle_error("first failure".to_owned());
        queue.record_lifecycle_error("second failure".to_owned());

        let source = queue
            .snapshot(Some(5))
            .expect("lifecycle errors should produce a source snapshot");

        assert_eq!(source.default_execution_context_id(), Some(5));
        assert_eq!(source.lifecycle_errors(), 2);
        assert_eq!(
            source.source_items(),
            &[
                RendererRuntimeObservableSourceItem::LifecycleError {
                    text: "first failure".to_owned(),
                    execution_context_id: Some(5),
                    exception_index: 0,
                },
                RendererRuntimeObservableSourceItem::LifecycleError {
                    text: "second failure".to_owned(),
                    execution_context_id: Some(5),
                    exception_index: 1,
                },
            ],
        );

        let report_output = queue
            .take_report_observable_output(Some(5), RuntimeObservableContextToken::from_raw(50));
        let report_items: Vec<_> = report_output.into_items().collect();
        assert_eq!(
            report_items,
            vec![
                ScriptObservableOutputItem::LifecycleError("first failure".to_owned()),
                ScriptObservableOutputItem::LifecycleError("second failure".to_owned()),
            ]
        );
        assert!(
            queue.snapshot(Some(5)).is_none(),
            "draining lifecycle errors for the page report should remove queue-owned lifecycle source items"
        );
    }

    #[test]
    fn runtime_observable_source_queue_projects_report_output_by_producer_cursor() {
        let mut queue = RendererRuntimeObservableSourceQueue::default();
        queue
            .source_items
            .push(RendererRuntimeObservableSourceItem::console_message(
                runtime_console_message(5, "log: first"),
                1,
            ));
        queue
            .source_items
            .push(RendererRuntimeObservableSourceItem::console_message(
                runtime_console_message(9, "log: isolated"),
                1,
            ));
        queue.record_lifecycle_error("first failure".to_owned());

        let report_output = queue
            .take_report_observable_output(Some(5), RuntimeObservableContextToken::from_raw(50));
        let report_items: Vec<_> = report_output.into_items().collect();
        assert_eq!(
            report_items,
            vec![
                ScriptObservableOutputItem::ConsoleMessage("log: first".to_owned()),
                ScriptObservableOutputItem::LifecycleError("first failure".to_owned()),
            ]
        );
        assert_eq!(
            queue
                .snapshot(Some(5))
                .expect("console source items should remain available")
                .console_messages_with_context(),
            2,
            "projecting report output must not drain RuntimeObservable console source items"
        );

        queue
            .source_items
            .push(RendererRuntimeObservableSourceItem::console_message(
                runtime_console_message(5, "log: second"),
                2,
            ));
        queue.record_lifecycle_error("second failure".to_owned());

        let report_output = queue
            .take_report_observable_output(Some(5), RuntimeObservableContextToken::from_raw(50));
        let report_items: Vec<_> = report_output.into_items().collect();
        assert_eq!(
            report_items,
            vec![
                ScriptObservableOutputItem::ConsoleMessage("log: second".to_owned()),
                ScriptObservableOutputItem::LifecycleError("second failure".to_owned()),
            ],
            "report output should only include default-context console events after the report cursor"
        );
    }

    #[test]
    fn runtime_observable_source_queue_projects_pending_default_console_to_report() {
        let mut queue = RendererRuntimeObservableSourceQueue::default();
        queue.pending_console_events.push(
            PendingRuntimeObservableConsoleSourceEvent::new_for_testing(50, "log: pending default"),
        );
        queue.pending_console_events.push(
            PendingRuntimeObservableConsoleSourceEvent::new_for_testing(
                90,
                "log: pending isolated",
            ),
        );

        let report_output = queue
            .take_report_observable_output(Some(5), RuntimeObservableContextToken::from_raw(50));
        let report_items: Vec<_> = report_output.into_items().collect();
        assert_eq!(
            report_items,
            vec![ScriptObservableOutputItem::ConsoleMessage(
                "log: pending default".to_owned()
            )],
            "default-token console output should reach the page report before Runtime source resolution"
        );

        queue.sync_console_events(
            &BTreeSet::from([5, 9]),
            &BTreeSet::from([
                RuntimeObservableContextToken::from_raw(50),
                RuntimeObservableContextToken::from_raw(90),
            ]),
            &BTreeMap::from([
                (RuntimeObservableContextToken::from_raw(50), 5),
                (RuntimeObservableContextToken::from_raw(90), 9),
            ]),
            Vec::new(),
        );
        let report_output = queue
            .take_report_observable_output(Some(5), RuntimeObservableContextToken::from_raw(50));
        assert!(
            report_output.is_empty(),
            "pending default console output must not be reported again after it resolves into source items"
        );
    }

    #[test]
    fn runtime_observable_source_queue_projects_report_lifecycle_items() {
        let mut snapshot = None;
        let count =
            RendererRuntimeObservableSourceQueue::append_report_observable_items_to_snapshot(
                &mut snapshot,
                Some(9),
                &[
                    ScriptObservableOutputItem::ConsoleMessage("console ignored".to_owned()),
                    ScriptObservableOutputItem::LifecycleError("first report failure".to_owned()),
                    ScriptObservableOutputItem::LifecycleError("second report failure".to_owned()),
                ],
            );

        assert_eq!(count, 2);
        let source = snapshot.expect("report lifecycle items should produce source summary");
        assert_eq!(source.default_execution_context_id(), Some(9));
        assert_eq!(source.lifecycle_errors(), 2);
        assert_eq!(
            source.source_items(),
            &[
                RendererRuntimeObservableSourceItem::LifecycleError {
                    text: "first report failure".to_owned(),
                    execution_context_id: Some(9),
                    exception_index: 0,
                },
                RendererRuntimeObservableSourceItem::LifecycleError {
                    text: "second report failure".to_owned(),
                    execution_context_id: Some(9),
                    exception_index: 1,
                },
            ],
            "report-side lifecycle merge should preserve renderer producer source items"
        );
    }

    fn runtime_console_message(
        execution_context_id: i64,
        message: &str,
    ) -> RuntimeConsoleMessageSnapshot {
        RuntimeConsoleMessageSnapshot {
            execution_context_id,
            message: message.to_owned(),
            args: Vec::new(),
            stack: None,
        }
    }
}
