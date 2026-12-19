pub(crate) type ScriptVmBootstrapError = Box<(anyhow::Error, DomHost)>;

/// A one-shot commit for a source context whose page ownership and stable
/// WindowProxy have already been checked. The navigation task must enter its
/// committed typestate before consuming this token.
pub(crate) struct MainWindowProxyNavigationCommit {
    context: v8::Global<v8::Context>,
    renderer_document_isolate: RendererDocumentIsolateHandle,
    page_id: u64,
}
impl MainWindowProxyNavigationCommit {
    pub(crate) fn detach(self) {
        self.renderer_document_isolate
            .with_renderer_document_isolate_mut(|isolate| {
                let scope = pin!(v8::HandleScope::new(isolate));
                let scope = &mut scope.init();
                let context = v8::Local::new(scope, &self.context);
                let scope = &mut v8::ContextScope::new(scope, context);
                // Preserve the outgoing global's cached Document while the
                // WindowProxy still forwards private properties to it.
                crate::context_bootstrap::retain_window_document_in_retired_realm(scope);
                context.detach_global();
            });
        tracing::debug!(
            page_id = self.page_id,
            isolate_identity_key = self.renderer_document_isolate.identity_key(),
            "detached committed main WindowProxy for replacement context"
        );
    }
}

/// 判断单isolate的OOM保护升级；used/limit为V8字节数，返回布尔，无错误或副作用，未提供上限时不升级。
fn renderer_document_isolate_critical_pressure_required(used_heap_size: usize, heap_size_limit: usize) -> bool {
    if heap_size_limit == 0 { return false; }
    let critical_threshold = heap_size_limit / 3 + usize::from(!heap_size_limit.is_multiple_of(3));
    used_heap_size >= critical_threshold
}

#[cfg(test)]
fn expect_ready_child_frame_owner_source_future_for_test<F>(future: F) -> F::Output
where
    F: std::future::Future,
{
    use std::task::{Context as TaskContext, Poll, Waker};

    let mut future = pin!(future);
    let waker = Waker::noop();
    let mut cx = TaskContext::from_waker(waker);
    match future.as_mut().poll(&mut cx) {
        Poll::Ready(output) => output,
        Poll::Pending => {
            panic!("child frame owner-source future returned Pending in a synchronous test turn");
        }
    }
}

#[cfg(feature = "devtools-protocol")]
const PERFORMANCE_METRICS_SNAPSHOT_EXPRESSION: &str = r#"
(() => {
  const numeric = (value) => {
    const number = Number(value);
    return Number.isFinite(number) ? number : 0;
  };
  const perf = globalThis.performance || {};
  const timing = perf.timing || {};
  const timeOriginMs =
    numeric(perf.timeOrigin) || numeric(timing.navigationStart) || Date.now();
  const nowMs = typeof perf.now === "function" ? numeric(perf.now()) : 0;
  const navigationStartMs = numeric(timing.navigationStart) || timeOriginMs;
  const domContentLoadedMs =
    numeric(timing.domContentLoadedEventEnd) ||
    numeric(timing.domContentLoadedEventStart) ||
    timeOriginMs + nowMs;
  const loadEventMs =
    numeric(timing.loadEventEnd) ||
    numeric(timing.loadEventStart) ||
    domContentLoadedMs;

  let nodeCount = 0;
  let documentCount = 0;
  let frameCount = 0;
  let resourceCount = 0;
  try {
    if (globalThis.document) {
      documentCount = 1;
      nodeCount = 1;
      if (document.querySelectorAll) {
        nodeCount += document.querySelectorAll("*").length;
        frameCount = document.querySelectorAll("iframe,frame").length;
      }
      frameCount += 1;
    }
  } catch (_error) {
  }
  try {
    if (typeof perf.getEntriesByType === "function") {
      resourceCount = perf.getEntriesByType("resource").length;
    } else if (typeof perf.getEntries === "function") {
      resourceCount = perf.getEntries().length;
    }
  } catch (_error) {
  }

  return JSON.stringify({
    timeOriginMs,
    nowMs,
    navigationStartMs,
    domContentLoadedMs,
    loadEventMs,
    documentCount,
    frameCount,
    nodeCount,
    resourceCount,
  });
})()
"#;

#[cfg(feature = "devtools-protocol")]
fn moli_dom_memory_counters(document: &NativeDom) -> RendererMoliDomMemoryDiagnostics {
    let mut node_counts = BTreeMap::<String, usize>::new();
    let mut element_tags = BTreeMap::<String, usize>::new();
    let mut connected_nodes = 0usize;
    let mut in_document_tree_nodes = 0usize;
    let mut parser_created_nodes = 0usize;
    let mut attribute_count = 0usize;
    let mut attribute_name_bytes = 0usize;
    let mut attribute_value_bytes = 0usize;
    let mut element_name_bytes = 0usize;
    let mut text_node_count = 0usize;
    let mut text_bytes = 0usize;
    let mut inline_script_text_bytes = 0usize;
    let mut comment_bytes = 0usize;
    let mut cdata_bytes = 0usize;
    let mut processing_instruction_bytes = 0usize;
    let mut script_element_count = 0usize;
    let mut external_script_count = 0usize;
    let mut external_script_src_bytes = 0usize;
    let mut image_element_count = 0usize;
    let mut iframe_element_count = 0usize;
    let mut style_element_count = 0usize;
    let mut link_stylesheet_count = 0usize;
    let mut template_content_count = 0usize;

    for node in document.nodes() {
        *node_counts.entry(node.kind_name().to_owned()).or_default() += 1;
        if node.is_connected() {
            connected_nodes += 1;
        }
        if node.flags().in_document_tree() {
            in_document_tree_nodes += 1;
        }
        if node.flags().parser_created() {
            parser_created_nodes += 1;
        }

        match node.data() {
            NodeData::Element(element) => {
                *element_tags
                    .entry(element.local_name().to_owned())
                    .or_default() += 1;
                element_name_bytes += element.local_name().len()
                    + element.namespace().len()
                    + element.prefix().map(str::len).unwrap_or_default();
                attribute_count += element.attributes().len();
                for attribute in element.attributes() {
                    attribute_name_bytes += attribute.local_name().len()
                        + attribute.namespace().len()
                        + attribute.prefix().map(str::len).unwrap_or_default();
                    attribute_value_bytes += attribute.value().len();
                }
                if element.is_html_element("script") {
                    script_element_count += 1;
                    if let Some(src) = element.attribute("src") {
                        external_script_count += 1;
                        external_script_src_bytes += src.len();
                    }
                } else if element.is_html_element("img") {
                    image_element_count += 1;
                } else if element.is_html_element("iframe") || element.is_html_element("frame") {
                    iframe_element_count += 1;
                } else if element.is_inline_style_element() {
                    style_element_count += 1;
                } else if element.is_html_element("link")
                    && element
                        .attribute("rel")
                        .is_some_and(|rel| rel.eq_ignore_ascii_case("stylesheet"))
                {
                    link_stylesheet_count += 1;
                }
                if element.template_contents().is_some() {
                    template_content_count += 1;
                }
            }
            NodeData::Text(text) => {
                text_node_count += 1;
                let len = text.data().len();
                text_bytes += len;
                if parent_is_html_element(document, node.parent_node(), "script") {
                    inline_script_text_bytes += len;
                }
            }
            NodeData::CDataSection(cdata) => {
                cdata_bytes += cdata.data().len();
            }
            NodeData::Comment(comment) => {
                comment_bytes += comment.data().len();
            }
            NodeData::ProcessingInstruction(processing_instruction) => {
                processing_instruction_bytes +=
                    processing_instruction.target().len() + processing_instruction.data().len();
            }
            NodeData::Document(_) | NodeData::DocumentType(_) | NodeData::DocumentFragment(_) => {}
        }
    }

    let string_payload_bytes = attribute_name_bytes
        + attribute_value_bytes
        + element_name_bytes
        + text_bytes
        + comment_bytes
        + cdata_bytes
        + processing_instruction_bytes;

    RendererMoliDomMemoryDiagnostics {
        node_count: document.len(),
        connected_node_count: connected_nodes,
        in_document_tree_node_count: in_document_tree_nodes,
        parser_created_node_count: parser_created_nodes,
        node_counts_by_kind: node_counts,
        top_element_tags: top_count_entries(element_tags, 16),
        attribute_count,
        attribute_name_bytes,
        attribute_value_bytes,
        element_name_bytes,
        text_node_count,
        text_bytes,
        comment_bytes,
        cdata_bytes,
        processing_instruction_bytes,
        string_payload_bytes,
        script_element_count,
        external_script_count,
        external_script_src_bytes,
        inline_script_text_bytes,
        image_element_count,
        iframe_element_count,
        style_element_count,
        link_stylesheet_count,
        template_content_count,
        parse_error_count: document.parse_errors().len(),
    }
}

#[cfg(feature = "devtools-protocol")]
fn runtime_protocol_message_user_gesture(raw_json: &str) -> bool {
    let Ok(message) = serde_json::from_str::<Value>(raw_json) else {
        return false;
    };
    match message.get("method").and_then(Value::as_str) {
        Some("Runtime.evaluate") | Some("Runtime.callFunctionOn") => message
            .get("params")
            .and_then(|params| params.get("userGesture"))
            .and_then(Value::as_bool)
            .unwrap_or(false),
        _ => false,
    }
}

#[derive(Clone, Copy)]
enum InspectorWindowDispatchTarget {
    DefaultTop,
    ExecutionContext(i64),
}

#[cfg(feature = "devtools-protocol")]
fn runtime_protocol_message_window_dispatch_target(
    raw_json: &str,
) -> Option<InspectorWindowDispatchTarget> {
    let message = serde_json::from_str::<Value>(raw_json).ok()?;
    let params = message.get("params")?;
    match message.get("method").and_then(Value::as_str) {
        Some("Runtime.evaluate") | Some("Runtime.compileScript") => Some(
            params
                .get("contextId")
                .or_else(|| params.get("executionContextId"))
                .and_then(Value::as_i64)
                .map(InspectorWindowDispatchTarget::ExecutionContext)
                .unwrap_or(InspectorWindowDispatchTarget::DefaultTop),
        ),
        Some("Runtime.callFunctionOn") | Some("Runtime.runScript") => params
            .get("executionContextId")
            .and_then(Value::as_i64)
            .map(InspectorWindowDispatchTarget::ExecutionContext),
        _ => None,
    }
}

#[derive(Clone, Copy)]
struct InspectorWindowDispatchScope {
    context_ptr: *const v8::Global<v8::Context>,
    child_handle: Option<DomHandle>,
}

fn enter_inspector_window_dispatch_scope(
    scope: &mut v8::PinScope<'_, '_>,
    owner: InspectorWindowDispatchScope,
) -> v8::Global<v8::Value> {
    let context = unsafe { v8::Local::new(scope, &*owner.context_ptr) };
    let owner_scope = &mut v8::ContextScope::new(scope, context);
    let previous =
        crate::native_bridge::enter_active_child_window_scope(owner_scope, owner.child_handle);
    v8::Global::new(owner_scope, previous)
}

fn restore_inspector_window_dispatch_scope(
    scope: &mut v8::PinScope<'_, '_>,
    owner: InspectorWindowDispatchScope,
    previous: &v8::Global<v8::Value>,
) {
    let context = unsafe { v8::Local::new(scope, &*owner.context_ptr) };
    let owner_scope = &mut v8::ContextScope::new(scope, context);
    let previous = v8::Local::new(owner_scope, previous);
    crate::native_bridge::restore_active_child_window_scope(owner_scope, previous);
}

#[cfg(feature = "devtools-protocol")]
fn runtime_protocol_message_runs_embedder_microtask_checkpoint(raw_json: &str) -> bool {
    let Ok(message) = serde_json::from_str::<Value>(raw_json) else {
        return true;
    };
    !message
        .get("method")
        .and_then(Value::as_str)
        .is_some_and(|method| method.starts_with("Debugger."))
}

#[cfg(feature = "devtools-protocol")]
pub(crate) const WEBDRIVER_BIDI_FILE_PROMPT_HANDLER_PARAM: &str =
    "__moliWebDriverBidiFilePromptHandler";
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RuntimeEvaluateCodeGenerationPolicy {
    AllowDuringEvaluation,
    EnforceContextPolicy,
}

impl RuntimeEvaluateCodeGenerationPolicy {
    pub(super) fn from_cdp(value: Option<bool>) -> Self {
        if value.unwrap_or(true) {
            Self::AllowDuringEvaluation
        } else {
            Self::EnforceContextPolicy
        }
    }

    fn allows_unsafe_eval_blocked_by_csp(self) -> bool {
        matches!(self, Self::AllowDuringEvaluation)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RuntimeEvaluateResultMode {
    /// Preserve the ordinary `Runtime.evaluate` representation, including a
    /// remote object handle when the result cannot be returned as a primitive.
    RemoteObject,
    /// Serialize the result into a JSON-compatible protocol value instead of
    /// returning a remote object handle.
    ByValue,
    /// Same by-value result, but the expression is a host-built control call
    /// whose `huaibao` binding is the pristine table retained at install time,
    /// so page script cannot replace what the host invokes.
    HostControl,
}

impl RuntimeEvaluateResultMode {
    #[cfg(feature = "devtools-protocol")]
    const fn returns_by_value(self) -> bool {
        matches!(self, Self::ByValue)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct PendingRuntimeEvaluateCall {
    call_id: i32,
}

pub(super) enum RuntimeEvaluateOutcome {
    Complete(Value),
    Pending(PendingRuntimeEvaluateCall),
}

#[cfg(feature = "devtools-protocol")]
fn runtime_protocol_message_file_prompt_handler(raw_json: &str) -> Option<String> {
    let Ok(message) = serde_json::from_str::<Value>(raw_json) else {
        return None;
    };
    match message.get("method").and_then(Value::as_str) {
        Some("Runtime.evaluate") | Some("Runtime.callFunctionOn") => message
            .get("params")
            .and_then(|params| params.get(WEBDRIVER_BIDI_FILE_PROMPT_HANDLER_PARAM))
            .and_then(Value::as_str)
            .filter(|handler| matches!(*handler, "accept" | "dismiss"))
            .map(str::to_owned),
        _ => None,
    }
}

#[cfg(feature = "devtools-protocol")]
fn runtime_binding_replay_request_json(
    binding: &crate::protocol_types::RuntimeBindingRegistration,
    index: usize,
) -> Result<(i32, String)> {
    let replay_id = i64::from(900_100_000_i32)
        .saturating_add(i64::try_from(index).unwrap_or(i64::from(i32::MAX)))
        .min(i64::from(i32::MAX));
    let replay_call_id = i32::try_from(replay_id).expect("bounded inspector replay call id");
    let mut params = serde_json::Map::new();
    params.insert("name".to_owned(), json!(binding.name));
    if let Some(execution_context_name) = &binding.execution_context_name {
        params.insert(
            "executionContextName".to_owned(),
            json!(execution_context_name),
        );
    }
    let request = serde_json::to_string(&json!({
        "id": replay_id,
        "method": "Runtime.addBinding",
        "params": Value::Object(params),
    }))
    .context("runtime binding replay request should serialize")?;
    Ok((replay_call_id, request))
}

#[cfg(feature = "devtools-protocol")]
struct RuntimeBindingReplayGlobalSnapshot<'s> {
    context: v8::Local<'s, v8::Context>,
    key: v8::Local<'s, v8::String>,
    value: v8::Local<'s, v8::Value>,
}

#[cfg(feature = "devtools-protocol")]
fn capture_runtime_binding_replay_global_snapshots<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context_ptrs: &[*const v8::Global<v8::Context>],
    bindings: &[crate::protocol_types::RuntimeBindingRegistration],
) -> Vec<RuntimeBindingReplayGlobalSnapshot<'s>> {
    let mut snapshots = Vec::new();
    for &context_ptr in context_ptrs {
        let context = unsafe { v8::Local::new(scope, &*context_ptr) };
        let scope = &mut v8::ContextScope::new(scope, context);
        let global = context.global(scope);
        for binding in bindings {
            let Some(key) = v8_string(scope, &binding.name) else {
                continue;
            };
            if !global.has_own_property(scope, key.into()).unwrap_or(false) {
                continue;
            }
            let Some(value) = global.get(scope, key.into()) else {
                continue;
            };
            snapshots.push(RuntimeBindingReplayGlobalSnapshot {
                context,
                key,
                value,
            });
        }
    }
    snapshots
}

#[cfg(feature = "devtools-protocol")]
fn restore_runtime_binding_replay_global_snapshots(
    scope: &mut v8::PinScope<'_, '_>,
    snapshots: Vec<RuntimeBindingReplayGlobalSnapshot<'_>>,
) {
    for snapshot in snapshots {
        let scope = &mut v8::ContextScope::new(scope, snapshot.context);
        let global = snapshot.context.global(scope);
        let _ = global.set(scope, snapshot.key.into(), snapshot.value);
    }
}

#[cfg(feature = "devtools-protocol")]
fn parent_is_html_element(document: &NativeDom, parent: Option<NodeId>, local_name: &str) -> bool {
    parent
        .and_then(|parent| document.node(parent))
        .and_then(|parent| parent.as_element())
        .is_some_and(|element| element.is_html_element(local_name))
}

#[cfg(feature = "devtools-protocol")]
fn top_count_entries(counts: BTreeMap<String, usize>, limit: usize) -> Vec<RendererCountEntry> {
    let mut entries = counts
        .into_iter()
        .map(|(name, count)| RendererCountEntry { name, count })
        .collect::<Vec<_>>();
    entries.sort_by(|left, right| {
        right
            .count
            .cmp(&left.count)
            .then_with(|| left.name.cmp(&right.name))
    });
    entries.truncate(limit);
    entries
}

#[derive(Default)]
#[cfg(debug_assertions)]
struct ScriptExecutionMemoryCounters {
    execution_count: usize,
    total_source_bytes: usize,
    inline_source_bytes: usize,
    external_source_bytes: usize,
    classic_source_bytes: usize,
    module_source_bytes: usize,
    import_map_source_bytes: usize,
    data_block_source_bytes: usize,
    inline_execution_count: usize,
    external_execution_count: usize,
    classic_execution_count: usize,
    module_execution_count: usize,
    import_map_execution_count: usize,
    data_block_execution_count: usize,
    largest_sources: Vec<ScriptSourceMemorySample>,
}

#[derive(Clone)]
#[cfg(debug_assertions)]
struct ScriptSourceMemorySample {
    url: String,
    source_bytes: usize,
    kind: ScriptKind,
    mode: ScriptMode,
    source_kind: ScriptSourceKind,
}

#[cfg(debug_assertions)]
impl ScriptExecutionMemoryCounters {
    fn record(&mut self, script: &PreparedScript, source_len: usize) {
        self.execution_count += 1;
        self.total_source_bytes = self.total_source_bytes.saturating_add(source_len);
        match script.source_kind {
            ScriptSourceKind::Inline => {
                self.inline_execution_count += 1;
                self.inline_source_bytes = self.inline_source_bytes.saturating_add(source_len);
            }
            ScriptSourceKind::External => {
                self.external_execution_count += 1;
                self.external_source_bytes = self.external_source_bytes.saturating_add(source_len);
            }
        }
        match script.kind {
            ScriptKind::Classic => {
                self.classic_execution_count += 1;
                self.classic_source_bytes = self.classic_source_bytes.saturating_add(source_len);
            }
            ScriptKind::Module => {
                self.module_execution_count += 1;
                self.module_source_bytes = self.module_source_bytes.saturating_add(source_len);
            }
            ScriptKind::ImportMap => {
                self.import_map_execution_count += 1;
                self.import_map_source_bytes =
                    self.import_map_source_bytes.saturating_add(source_len);
            }
            ScriptKind::DataBlock => {
                self.data_block_execution_count += 1;
                self.data_block_source_bytes =
                    self.data_block_source_bytes.saturating_add(source_len);
            }
        }
        self.largest_sources.push(ScriptSourceMemorySample {
            url: script.url.as_str().to_owned(),
            source_bytes: source_len,
            kind: script.kind,
            mode: script.mode,
            source_kind: script.source_kind,
        });
        self.largest_sources.sort_by(|left, right| {
            right
                .source_bytes
                .cmp(&left.source_bytes)
                .then_with(|| left.url.cmp(&right.url))
        });
        self.largest_sources.truncate(12);
    }

    #[cfg(feature = "devtools-protocol")]
    fn to_diagnostics(&self) -> RendererScriptExecutionMemoryDiagnostics {
        RendererScriptExecutionMemoryDiagnostics {
            execution_count: self.execution_count,
            total_source_bytes: self.total_source_bytes,
            inline_source_bytes: self.inline_source_bytes,
            external_source_bytes: self.external_source_bytes,
            classic_source_bytes: self.classic_source_bytes,
            module_source_bytes: self.module_source_bytes,
            import_map_source_bytes: self.import_map_source_bytes,
            data_block_source_bytes: self.data_block_source_bytes,
            inline_execution_count: self.inline_execution_count,
            external_execution_count: self.external_execution_count,
            classic_execution_count: self.classic_execution_count,
            module_execution_count: self.module_execution_count,
            import_map_execution_count: self.import_map_execution_count,
            data_block_execution_count: self.data_block_execution_count,
            largest_sources: self
                .largest_sources
                .iter()
                .map(|sample| RendererScriptSourceMemoryDiagnostics {
                    url: sample.url.clone(),
                    source_bytes: sample.source_bytes,
                    kind: format!("{:?}", sample.kind),
                    mode: format!("{:?}", sample.mode),
                    source_kind: format!("{:?}", sample.source_kind),
                })
                .collect(),
        }
    }
}
