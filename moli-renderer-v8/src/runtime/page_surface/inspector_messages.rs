/// Frozen main-Document commit fact inserted into the Page output FIFO.
///
/// Chromium resets the old V8 contexts, commits the replacement LocalFrame,
/// and only then reports the new default context. Moli constructs the
/// replacement Page off the protocol lane, so this record carries the
/// protocol-neutral navigation identity needed to preserve the same boundary
/// without making protocol splice events between two renderer cursors.
#[derive(Clone, Debug, PartialEq)]
pub struct RendererMainDocumentCommit {
    pub frame_id: String,
    pub loader_id: String,
    pub url: String,
    pub unreachable_url: Option<String>,
    pub security_origin: String,
    pub secure_context_type: String,
    /// Selected request referrer, including an explicitly suppressed empty value.
    pub document_referrer: Option<String>,
    pub timestamp: f64,
    /// 当前主文档真实网络响应的单调纪元时间（毫秒）。
    pub navigation_response_timing: Option<RendererNavigationResponseTiming>,
    /// Browser-owned session-history cursor and length at this document's commit.
    pub session_history_position: Option<moli_session_history::SessionHistoryPosition>,
    /// Browser-selected related page group, including history restoration.
    pub browsing_context_group: Option<super::RendererBrowsingContextGroup>,
}

/// 主文档正文已收到的字节数；接收端边收边累加，供导航计时条目读取。
#[derive(Clone, Debug, Default)]
pub struct RendererDocumentBodyBytes(std::sync::Arc<std::sync::atomic::AtomicU64>);

impl RendererDocumentBodyBytes {
    /// 累加本次收到的字节数 `count`。
    pub fn add(&self, count: usize) { self.0.fetch_add(count as u64, std::sync::atomic::Ordering::Relaxed); }

    /// 返回目前收到的总字节数。
    pub fn total(&self) -> u64 { self.0.load(std::sync::atomic::Ordering::Relaxed) }
}

impl PartialEq for RendererDocumentBodyBytes {
    fn eq(&self, other: &Self) -> bool { std::sync::Arc::ptr_eq(&self.0, &other.0) }
}

/// 主文档网络响应的时间边界与响应信息，时间为相对导航起点的毫秒。
///
/// 仅用于同一导航的 Performance 初始化，不能跨导航复用或写入页面可变状态。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RendererNavigationResponseTiming {
    pub response_start_millis: f64,
    pub response_end_millis: f64,
    pub status: u16,
    /// 协商到的协议；未知时为空串。
    pub protocol: &'static str,
    pub content_type: String,
    pub content_encoding: String,
    /// 压缩响应的传输字节数，取自 `Content-Length`；未压缩或未知时为 None。
    pub encoded_length: Option<u64>,
    pub body_bytes: RendererDocumentBodyBytes,
}

impl RendererNavigationResponseTiming {
    /// 由响应头信息构造，响应结束时间取当前时刻。
    ///
    /// `navigation_start_millis`、`response_start_millis` 为同一单调纪元下的毫秒；`body_bytes` 为正文字节计数。
    pub fn from_response(navigation_start_millis: f64, response_start_millis: f64, status: u16, headers: &[(String, Vec<u8>)], version: Option<moli_fetch::NegotiatedHttpVersion>, body_bytes: RendererDocumentBodyBytes) -> Self {
        let header = |name: &str| headers.iter().find(|(key, _)| key.eq_ignore_ascii_case(name)).map(|(_, value)| String::from_utf8_lossy(value).trim().to_owned());
        let content_encoding = header("content-encoding").unwrap_or_default();
        // 与 performance.now() 的 0.1 毫秒精度一致。
        let relative = |millis: f64| ((millis - navigation_start_millis).max(0.0) * 10.0).round() / 10.0;
        Self {
            response_start_millis: relative(response_start_millis),
            response_end_millis: relative(moli_time::monotonic_timestamp_seconds() * 1_000.0),
            status,
            protocol: version.map_or("", moli_fetch::NegotiatedHttpVersion::protocol_name),
            content_type: moli_web_mime::response_content_type(headers).and_then(|value| moli_web_mime::mime_essence(&value)).unwrap_or_default(),
            encoded_length: header("content-length").filter(|_| !content_encoding.is_empty()).and_then(|value| value.parse().ok()),
            content_encoding,
            body_bytes,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RendererPageCreationDiagnostics {
    pub initial_runtime_realms: Vec<RendererRuntimeRealmInfo>,
    pub renderer_output_predecessor: Option<RendererOutputFence>,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg(feature = "devtools-protocol")]
pub enum RendererRuntimeInspectorMessage {
    RuntimeContext(crate::protocol_types::RuntimeContextRestoreEvent),
    Protocol(RendererRuntimeInspectorProtocolMessage),
}

#[derive(Debug, Clone, PartialEq)]
#[cfg(feature = "devtools-protocol")]
pub struct RendererRuntimeInspectorProtocolMessage {
    renderer_call_id: Option<moli_page_types::RendererCallId>,
    value: Value,
}

#[cfg(feature = "devtools-protocol")]
pub struct RendererRuntimeInspectorProtocolMessageValueMut<'a> {
    message: &'a mut RendererRuntimeInspectorProtocolMessage,
}

#[derive(Debug, Clone, Default, PartialEq)]
#[cfg(feature = "devtools-protocol")]
pub struct RendererRuntimeCommandOutput {
    renderer_agent_attachment_id: Option<RendererAgentAttachmentId>,
    v8_state_update: Option<V8InspectorSessionState>,
    messages: Vec<RendererRuntimeInspectorMessage>,
}

#[cfg(feature = "devtools-protocol")]
impl RendererRuntimeCommandOutput {
    pub fn from_messages(messages: Vec<RendererRuntimeInspectorMessage>) -> Self {
        Self {
            renderer_agent_attachment_id: None,
            v8_state_update: None,
            messages,
        }
    }

    pub fn from_inspector_message(message: RendererRuntimeInspectorMessage) -> Self {
        Self {
            renderer_agent_attachment_id: None,
            v8_state_update: None,
            messages: vec![message],
        }
    }

    pub fn from_parts(
        renderer_agent_attachment_id: Option<RendererAgentAttachmentId>,
        v8_state_update: Option<V8InspectorSessionState>,
        messages: Vec<RendererRuntimeInspectorMessage>,
    ) -> Self {
        Self {
            renderer_agent_attachment_id,
            v8_state_update,
            messages,
        }
    }

    pub fn messages(&self) -> &[RendererRuntimeInspectorMessage] {
        &self.messages
    }

    pub fn messages_mut(&mut self) -> &mut [RendererRuntimeInspectorMessage] {
        &mut self.messages
    }

    pub fn into_messages(self) -> Vec<RendererRuntimeInspectorMessage> {
        self.messages
    }

    pub fn len(&self) -> usize {
        self.messages.len()
    }

    pub fn into_parts(
        self,
    ) -> (
        Option<RendererAgentAttachmentId>,
        Option<V8InspectorSessionState>,
        Vec<RendererRuntimeInspectorMessage>,
    ) {
        (
            self.renderer_agent_attachment_id,
            self.v8_state_update,
            self.messages,
        )
    }

    pub fn renderer_agent_attachment_id(&self) -> Option<RendererAgentAttachmentId> {
        self.renderer_agent_attachment_id
    }

    pub fn v8_state_update(&self) -> Option<&V8InspectorSessionState> {
        self.v8_state_update.as_ref()
    }

    pub(crate) fn set_v8_state_update(&mut self, state: V8InspectorSessionState) {
        self.v8_state_update = Some(state);
    }

    #[doc(hidden)]
    pub fn bind_renderer_agent_attachment(&mut self, id: RendererAgentAttachmentId) {
        match self.renderer_agent_attachment_id {
            Some(current) => assert_eq!(
                current, id,
                "renderer command output cannot change attachment identity"
            ),
            None => self.renderer_agent_attachment_id = Some(id),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }

    pub fn protocol_response(&self, call_id: i32) -> Option<&Value> {
        self.messages.iter().find_map(|message| match message {
            RendererRuntimeInspectorMessage::Protocol(message)
                if message
                    .renderer_call_id()
                    .is_some_and(|id| id.get() == call_id) =>
            {
                Some(message.value())
            }
            _ => None,
        })
    }

    pub fn into_protocol_response(self, call_id: i32) -> Option<Value> {
        self.messages.into_iter().find_map(|message| match message {
            RendererRuntimeInspectorMessage::Protocol(message)
                if message
                    .renderer_call_id()
                    .is_some_and(|id| id.get() == call_id) =>
            {
                Some(message.into_value())
            }
            _ => None,
        })
    }

    pub fn extend_messages(
        &mut self,
        messages: impl IntoIterator<Item = RendererRuntimeInspectorMessage>,
    ) {
        self.messages.extend(messages);
    }

    pub(crate) fn push_inspector_message(&mut self, message: Value) {
        self.messages
            .push(RendererRuntimeInspectorMessage::from_v8_inspector_message(
                message,
            ));
    }

    pub(crate) fn append(&mut self, mut other: Self) {
        if let Some(id) = other.renderer_agent_attachment_id {
            self.bind_renderer_agent_attachment(id);
        }
        if let Some(state) = other.v8_state_update.take() {
            self.set_v8_state_update(state);
        }
        self.messages.append(&mut other.messages);
    }
}

#[cfg(feature = "devtools-protocol")]
impl RendererRuntimeInspectorMessage {
    pub fn from_v8_inspector_message(message: Value) -> Self {
        if let Some(event) =
            crate::protocol_types::RuntimeContextRestoreEvent::from_v8_inspector_message(
                message.clone(),
            )
        {
            return Self::RuntimeContext(event);
        }
        Self::Protocol(RendererRuntimeInspectorProtocolMessage::new(message))
    }

    pub fn protocol(message: Value) -> Self {
        Self::Protocol(RendererRuntimeInspectorProtocolMessage::new(message))
    }

    pub(crate) fn renderer_transport_charge_bytes_with(
        &self,
        json_charge: impl Fn(&Value) -> usize,
        string_charge: impl Fn(&str) -> usize,
    ) -> usize {
        match self {
            Self::Protocol(message) => json_charge(message.value()),
            Self::RuntimeContext(event) => {
                event.renderer_transport_charge_bytes_with(string_charge)
            }
        }
    }

    pub(crate) fn has_resolved_source_identity(&self) -> bool {
        let Self::RuntimeContext(crate::protocol_types::RuntimeContextRestoreEvent::Created(event)) =
            self
        else {
            return true;
        };
        // The embedder must bind a default context's origin directly through
        // V8ContextInfo before calling contextCreated. Keep the publication
        // boundary strict so a missing creation-time identity cannot be hidden
        // by reconstructing it from mutable renderer state. Non-default worlds
        // legitimately use an empty origin.
        event.is_default != Some(true)
            || event
                .origin
                .as_deref()
                .is_some_and(|origin| !origin.is_empty())
    }

    pub fn into_v8_inspector_message(self) -> Value {
        match self {
            Self::Protocol(message) => message.into_value(),
            Self::RuntimeContext(event) => {
                runtime_context_restore_event_v8_inspector_message(event)
            }
        }
    }

    pub fn has_v8_inspector_method(&self) -> bool {
        match self {
            Self::Protocol(message) => message.value().get("method").is_some(),
            Self::RuntimeContext(_) => true,
        }
    }
}

#[cfg(feature = "devtools-protocol")]
impl RendererRuntimeInspectorProtocolMessage {
    pub fn new(value: Value) -> Self {
        let renderer_call_id = renderer_call_id_from_protocol_message(&value);
        Self {
            renderer_call_id,
            value,
        }
    }

    pub fn renderer_call_id(&self) -> Option<moli_page_types::RendererCallId> {
        self.renderer_call_id
    }

    pub fn value(&self) -> &Value {
        &self.value
    }

    pub fn value_mut(&mut self) -> RendererRuntimeInspectorProtocolMessageValueMut<'_> {
        RendererRuntimeInspectorProtocolMessageValueMut { message: self }
    }

    pub fn into_value(self) -> Value {
        self.value
    }
}

#[cfg(feature = "devtools-protocol")]
impl std::ops::Deref for RendererRuntimeInspectorProtocolMessageValueMut<'_> {
    type Target = Value;

    fn deref(&self) -> &Self::Target {
        &self.message.value
    }
}

#[cfg(feature = "devtools-protocol")]
impl std::ops::DerefMut for RendererRuntimeInspectorProtocolMessageValueMut<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.message.value
    }
}

#[cfg(feature = "devtools-protocol")]
impl Drop for RendererRuntimeInspectorProtocolMessageValueMut<'_> {
    fn drop(&mut self) {
        self.message.renderer_call_id = renderer_call_id_from_protocol_message(&self.message.value);
    }
}

#[cfg(feature = "devtools-protocol")]
impl std::ops::Deref for RendererRuntimeInspectorProtocolMessage {
    type Target = Value;

    fn deref(&self) -> &Self::Target {
        self.value()
    }
}

#[cfg(feature = "devtools-protocol")]
fn renderer_call_id_from_protocol_message(
    value: &Value,
) -> Option<moli_page_types::RendererCallId> {
    value
        .get("id")
        .and_then(Value::as_i64)
        .and_then(|id| i32::try_from(id).ok())
        .map(moli_page_types::RendererCallId::new)
}

#[cfg(feature = "devtools-protocol")]
fn runtime_context_restore_event_v8_inspector_message(
    event: crate::protocol_types::RuntimeContextRestoreEvent,
) -> Value {
    match event {
        crate::protocol_types::RuntimeContextRestoreEvent::Created(event) => {
            let crate::protocol_types::RuntimeExecutionContextRestoreEvent {
                context_id,
                realm_id,
                frame_id,
                origin,
                name,
                is_default,
                context_type,
                grant_universal_access,
            } = event;
            let mut aux_data = serde_json::Map::new();
            if let Some(frame_id) = frame_id {
                aux_data.insert("frameId".to_owned(), json!(frame_id));
            }
            aux_data.insert("isDefault".to_owned(), json!(is_default));
            aux_data.insert("type".to_owned(), json!(context_type));
            if let Some(grant_universal_access) = grant_universal_access {
                aux_data.insert(
                    "grantUniversalAccess".to_owned(),
                    json!(grant_universal_access),
                );
            }
            json!({
                "method": "Runtime.executionContextCreated",
                "params": {
                    "context": {
                        "id": context_id,
                        "uniqueId": realm_id,
                        "origin": origin,
                        "name": name,
                        "auxData": Value::Object(aux_data),
                    },
                },
            })
        }
        crate::protocol_types::RuntimeContextRestoreEvent::Destroyed(event) => {
            let crate::protocol_types::RuntimeExecutionContextRestoreEvent {
                context_id,
                realm_id,
                ..
            } = event;
            json!({
                "method": "Runtime.executionContextDestroyed",
                "params": {
                    "executionContextId": context_id,
                    "executionContextUniqueId": realm_id,
                },
            })
        }
        crate::protocol_types::RuntimeContextRestoreEvent::Cleared(_event) => {
            json!({
                "method": "Runtime.executionContextsCleared",
                "params": {},
            })
        }
    }
}

/// Source ordering of one Inspector notification batch relative to the exact
/// frontend command that caused its renderer record.
///
/// Most Inspector notifications are emitted before the matching command
/// response. Debugger resume/step transitions are the important inverse: V8
/// sends the response first, then reports `Debugger.resumed` and any following
/// step pause. Keeping that edge on the frozen batch lets protocol preserve the
/// producer order even though response and surrounding notifications cross
/// separate publication boundaries.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[cfg(feature = "devtools-protocol")]
pub enum RendererRuntimeInspectorMessageResponseOrder {
    #[default]
    BeforeCommandResponse,
    AfterCommandResponse,
}

#[derive(Debug, Clone, PartialEq)]
#[cfg(feature = "devtools-protocol")]
pub struct RendererRuntimeInspectorMessageBatch {
    pub agent_token: RendererDevToolsAgentToken,
    pub session: DevToolsSessionKey,
    pub v8_state_update: Option<V8InspectorSessionState>,
    pub messages: Vec<RendererRuntimeInspectorMessage>,
    command_response_order: RendererRuntimeInspectorMessageResponseOrder,
    renderer_agent_attachment_id: Option<RendererAgentAttachmentId>,
}

#[cfg(feature = "devtools-protocol")]
impl RendererRuntimeInspectorMessageBatch {
    pub fn new(
        agent_token: RendererDevToolsAgentToken,
        session: DevToolsSessionKey,
        messages: Vec<RendererRuntimeInspectorMessage>,
    ) -> Self {
        Self {
            agent_token,
            session,
            v8_state_update: None,
            messages,
            command_response_order:
                RendererRuntimeInspectorMessageResponseOrder::BeforeCommandResponse,
            renderer_agent_attachment_id: None,
        }
    }

    pub fn command_response_order(&self) -> RendererRuntimeInspectorMessageResponseOrder {
        self.command_response_order
    }

    pub fn new_after_command_response(
        agent_token: RendererDevToolsAgentToken,
        session: DevToolsSessionKey,
        messages: Vec<RendererRuntimeInspectorMessage>,
    ) -> Self {
        let mut batch = Self::new(agent_token, session, messages);
        batch.command_response_order =
            RendererRuntimeInspectorMessageResponseOrder::AfterCommandResponse;
        batch
    }

    pub fn renderer_agent_attachment_id(&self) -> Option<RendererAgentAttachmentId> {
        self.renderer_agent_attachment_id
    }

    /// Whether this batch contains a concrete Inspector command response.
    ///
    /// The response is identified from the protocol message itself; no
    /// parallel completion marker or inferred scheduler state is involved.
    pub fn has_renderer_protocol_response(&self) -> bool {
        self.messages.iter().any(|message| {
            matches!(
                message,
                RendererRuntimeInspectorMessage::Protocol(message)
                    if message.renderer_call_id().is_some()
            )
        })
    }

    pub(crate) fn has_resolved_source_identities(&self) -> bool {
        self.messages
            .iter()
            .all(RendererRuntimeInspectorMessage::has_resolved_source_identity)
    }

    #[doc(hidden)]
    pub fn bind_renderer_agent_attachment(&mut self, id: RendererAgentAttachmentId) {
        match self.renderer_agent_attachment_id {
            Some(existing) => assert_eq!(
                existing, id,
                "renderer Inspector batch cannot move between attachment leases"
            ),
            None => self.renderer_agent_attachment_id = Some(id),
        }
    }
}
