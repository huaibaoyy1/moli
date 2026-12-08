#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(feature = "devtools-protocol")]
pub struct RendererDomMutationEventBatch {
    pub agent_token: RendererDevToolsAgentToken,
    pub session: DevToolsSessionKey,
    pub events: Vec<RendererDomMutationEvent>,
    renderer_agent_attachment_id: Option<RendererAgentAttachmentId>,
}

#[cfg(feature = "devtools-protocol")]
impl RendererDomMutationEventBatch {
    pub fn new(
        agent_token: RendererDevToolsAgentToken,
        session: DevToolsSessionKey,
        events: Vec<RendererDomMutationEvent>,
    ) -> Self {
        Self {
            agent_token,
            session,
            events,
            renderer_agent_attachment_id: None,
        }
    }

    pub fn renderer_agent_attachment_id(&self) -> Option<RendererAgentAttachmentId> {
        self.renderer_agent_attachment_id
    }

    #[doc(hidden)]
    pub fn bind_renderer_agent_attachment(&mut self, id: RendererAgentAttachmentId) {
        match self.renderer_agent_attachment_id {
            Some(existing) => assert_eq!(
                existing, id,
                "renderer DOM mutation batch cannot move between attachment leases"
            ),
            None => self.renderer_agent_attachment_id = Some(id),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(feature = "devtools-protocol")]
pub enum RendererDomMutationEvent {
    AttributeModified {
        node_id: u32,
        name: String,
        value: String,
    },
    AttributeRemoved {
        node_id: u32,
        name: String,
    },
    CharacterDataModified {
        node_id: u32,
        character_data: String,
    },
    ChildNodeCountUpdated {
        node_id: u32,
        child_node_count: usize,
    },
    SetChildNodes {
        parent_node_id: u32,
        nodes: Vec<DocumentNodeSnapshot>,
    },
    ChildNodeInserted {
        parent_node_id: u32,
        previous_node_id: u32,
        node: Box<DocumentNodeSnapshot>,
    },
    ChildNodeRemoved {
        parent_node_id: u32,
        node_id: u32,
    },
}

#[derive(Clone, Debug, Default)]
pub(crate) struct RendererCommandTurnOutputRecorder(Rc<RefCell<Vec<PendingRendererOutputRecord>>>);

impl RendererCommandTurnOutputRecorder {
    pub(crate) fn records_into_same_sink(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    pub(crate) fn push_record(&self, record: PendingRendererOutputRecord) {
        self.0.borrow_mut().push(record);
    }

    pub(crate) fn push_observation(
        &self,
        causal_command: Option<RendererRuntimeCommandCausalIdentity>,
        observation: RendererProtocolObservation,
    ) {
        self.push_record(PendingRendererOutputRecord::observation(
            causal_command,
            observation,
        ));
    }

    pub(crate) fn drain_records(&self) -> Vec<PendingRendererOutputRecord> {
        std::mem::take(&mut *self.0.borrow_mut())
    }

    pub(crate) fn push_owner_action(
        &self,
        causal_command: Option<RendererRuntimeCommandCausalIdentity>,
        action: RendererOwnerAction,
    ) {
        self.push_record(PendingRendererOutputRecord::owner_action(
            causal_command,
            action,
        ));
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn push_runtime_inspector_message(
        &self,
        agent_token: RendererDevToolsAgentToken,
        session: DevToolsSessionKey,
        message: Value,
    ) {
        self.push_record(PendingRendererOutputRecord::observation(
            None,
            RendererProtocolObservation::RuntimeInspector(
                RendererRuntimeInspectorMessageBatch::new(
                    agent_token,
                    session,
                    vec![RendererRuntimeInspectorMessage::from_v8_inspector_message(
                        message,
                    )],
                ),
            ),
        ));
    }

    pub(crate) fn push_document_lifecycle_event(&self, event: RendererDocumentLifecycleEvent) {
        self.push_record(PendingRendererOutputRecord::observation(
            None,
            RendererProtocolObservation::DocumentLifecycle(event),
        ));
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn push_runtime_binding_call(&self, call: PendingRuntimeBindingCall) {
        self.push_record(PendingRendererOutputRecord::observation(
            None,
            RendererProtocolObservation::RuntimeBinding(call),
        ));
    }

    pub(crate) fn push_child_frame_tree_event(
        &self,
        source_document: RendererDocumentLifecycleIdentity,
        event: ChildFrameTreeEventSnapshot,
    ) {
        self.push_owner_action(
            None,
            RendererOwnerAction::ChildFrameTree {
                source_document,
                event,
            },
        );
    }

    pub(crate) fn push_child_frame_document_opened(
        &self,
        source_document: RendererDocumentLifecycleIdentity,
        event: ChildFrameDocumentOpenedSnapshot,
    ) {
        self.push_owner_action(
            None,
            RendererOwnerAction::ChildFrameDocumentOpened {
                source_document,
                event,
            },
        );
    }

    pub(crate) fn finish(self) -> Vec<PendingRendererOutputRecord> {
        std::mem::take(&mut *self.0.borrow_mut())
    }
}

/// One renderer continuation whose causal work must not be admitted until the
/// matching protocol response has crossed its frontend flush boundary.
///
/// Dropping the capability releases it. This fail-open behavior prevents a
/// disconnected frontend or abandoned command from permanently parking page
/// work.
#[must_use = "carry the capability to the matching response boundary; dropping it releases early"]
pub struct RendererPageCommandPostResponseContinuation {
    release: Option<Box<dyn FnOnce() + Send + 'static>>,
}

impl RendererPageCommandPostResponseContinuation {
    pub(crate) fn new(release: impl FnOnce() + Send + 'static) -> Self {
        Self {
            release: Some(Box::new(release)),
        }
    }

    pub fn release(mut self) {
        self.release_inner();
    }

    fn release_inner(&mut self) {
        if let Some(release) = self.release.take() {
            release();
        }
    }
}

impl Drop for RendererPageCommandPostResponseContinuation {
    fn drop(&mut self) {
        self.release_inner();
    }
}

#[cfg(test)]
mod post_response_continuation_tests {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    use super::RendererPageCommandPostResponseContinuation;

    #[test]
    fn explicit_release_consumes_the_capability_exactly_once() {
        let releases = Arc::new(AtomicUsize::new(0));
        let release_counter = releases.clone();
        RendererPageCommandPostResponseContinuation::new(move || {
            release_counter.fetch_add(1, Ordering::SeqCst);
        })
        .release();

        assert_eq!(releases.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn dropping_the_capability_releases_fail_open() {
        let releases = Arc::new(AtomicUsize::new(0));
        let release_counter = releases.clone();
        drop(RendererPageCommandPostResponseContinuation::new(
            move || {
                release_counter.fetch_add(1, Ordering::SeqCst);
            },
        ));

        assert_eq!(releases.load(Ordering::SeqCst), 1);
    }
}

/// The unique completion boundary at the end of one renderer command turn.
pub struct RendererCommandTurnCompletion {
    reply: RendererPageReply,
    page_state: Arc<RendererPageState>,
    post_response_continuation: Option<RendererPageCommandPostResponseContinuation>,
}

impl RendererCommandTurnCompletion {
    pub fn native_response_was_published(&self) -> bool {
        matches!(self.reply, RendererPageReply::NativeCommandPublished)
    }
    pub fn reply(&self) -> &RendererPageReply {
        &self.reply
    }

    pub fn page_state(&self) -> &Arc<RendererPageState> {
        &self.page_state
    }

    #[cfg(feature = "devtools-protocol")]
    pub fn runtime_inspector_output(&self) -> Option<&RendererRuntimeCommandOutput> {
        match &self.reply {
            RendererPageReply::RuntimeInspectorProtocolMessages(messages) => Some(messages),
            _ => None,
        }
    }

    #[cfg(feature = "devtools-protocol")]
    fn runtime_inspector_output_mut(&mut self) -> Option<&mut RendererRuntimeCommandOutput> {
        match &mut self.reply {
            RendererPageReply::RuntimeInspectorProtocolMessages(messages) => Some(messages),
            _ => None,
        }
    }

    #[cfg(feature = "devtools-protocol")]
    pub fn into_runtime_inspector_output(self) -> Option<RendererRuntimeCommandOutput> {
        match self.reply {
            RendererPageReply::RuntimeInspectorProtocolMessages(messages) => Some(messages),
            _ => None,
        }
    }

    pub fn has_post_response_continuation(&self) -> bool {
        self.post_response_continuation.is_some()
    }

    pub fn take_post_response_continuation(
        &mut self,
    ) -> Option<RendererPageCommandPostResponseContinuation> {
        self.post_response_continuation.take()
    }

    pub fn into_parts(
        self,
    ) -> (
        RendererPageReply,
        Arc<RendererPageState>,
        Option<RendererPageCommandPostResponseContinuation>,
    ) {
        (self.reply, self.page_state, self.post_response_continuation)
    }
}

/// Canonical completion of one renderer command.
///
/// Records produced by the command are settled into the Page's concrete
/// output stream before this value is returned. The exact predecessor cursor
/// therefore carries the ordering contract; duplicating records beside the
/// completion would create a second, competing transport path.
pub struct RendererCommandTurnOutput {
    completion: RendererCommandTurnCompletion,
    renderer_output_predecessor: Option<RendererOutputFence>,
}

impl RendererCommandTurnOutput {
    pub(crate) fn new(
        reply: RendererPageReply,
        page_state: Arc<RendererPageState>,
        #[cfg(feature = "devtools-protocol")]
        runtime_command_output: RendererRuntimeCommandOutput,
        post_response_continuation: Option<RendererPageCommandPostResponseContinuation>,
        mut renderer_output_predecessor: Option<RendererOutputFence>,
    ) -> Result<Self> {
        #[cfg(feature = "devtools-protocol")]
        let reply = match reply {
            RendererPageReply::RuntimeInspectorProtocolMessages(reply_messages) => {
                let mut messages = runtime_command_output;
                messages.append(reply_messages);
                RendererPageReply::RuntimeInspectorProtocolMessages(messages)
            }
            reply => {
                anyhow::ensure!(
                    runtime_command_output.is_empty(),
                    "non-Runtime renderer command produced Runtime command output"
                );
                reply
            }
        };
        let reply = match reply {
            RendererPageReply::NativeCommandReady(ready) => {
                // Settlement has already published this turn's earlier facts.
                // Publish the ready reply here, before a later Main command
                // can append its output, regardless of adapter waiter polling.
                let terminal = ready.publish(&page_state)?;
                if let Some(prefix) = &renderer_output_predecessor {
                    assert_eq!(
                        terminal.cursor(),
                        terminal.cursor().latest_in_same_stream(prefix.cursor()),
                        "native terminal must cover its settled output prefix",
                    );
                }
                // The terminal lease is declared before the covered prefix
                // is released. Only this final boundary leaves the renderer;
                // typed/composite replies still retain independent leases.
                renderer_output_predecessor = Some(terminal);
                RendererPageReply::NativeCommandPublished
            }
            reply => reply,
        };
        Ok(Self {
            completion: RendererCommandTurnCompletion {
                reply,
                page_state,
                post_response_continuation,
            },
            renderer_output_predecessor,
        })
    }

    #[cfg(feature = "devtools-protocol")]
    pub fn bind_renderer_agent_attachment(&mut self, id: RendererAgentAttachmentId) {
        if let RendererPageReply::RuntimeInspectorProtocolMessages(output) =
            &mut self.completion.reply
        {
            output.bind_renderer_agent_attachment(id);
        }
    }

    pub fn completion(&self) -> &RendererCommandTurnCompletion {
        &self.completion
    }

    /// Exact concrete Page-stream position that must cross protocol ingress
    /// before the matching protocol response is exposed.
    ///
    /// This is deliberately a stream cursor, not a process-global watermark.
    /// It covers the Page-stream prefix that preceded command admission plus
    /// any records settled by the command itself. Later Page work receives a
    /// later cursor and cannot delay this response.
    pub fn renderer_output_predecessor(&self) -> Option<RendererOutputFence> {
        self.renderer_output_predecessor.clone()
    }

    pub(crate) fn merge_renderer_output_predecessor(&mut self, predecessor: RendererOutputFence) {
        predecessor.merge_into_same_stream_tail(&mut self.renderer_output_predecessor);
    }

    #[cfg(feature = "devtools-protocol")]
    pub fn runtime_inspector_output(&self) -> Option<&RendererRuntimeCommandOutput> {
        self.completion.runtime_inspector_output()
    }

    #[cfg(feature = "devtools-protocol")]
    pub fn runtime_inspector_output_mut(&mut self) -> Option<&mut RendererRuntimeCommandOutput> {
        self.completion.runtime_inspector_output_mut()
    }

    pub fn into_completion_and_predecessor(
        self,
    ) -> (RendererCommandTurnCompletion, Option<RendererOutputFence>) {
        let Self {
            completion,
            renderer_output_predecessor,
        } = self;
        (completion, renderer_output_predecessor)
    }

    pub fn into_reply_and_state(self) -> (RendererPageReply, Arc<RendererPageState>) {
        let (completion, _renderer_output_predecessor) = self.into_completion_and_predecessor();
        let (reply, page_state, _) = completion.into_parts();
        (reply, page_state)
    }
}
