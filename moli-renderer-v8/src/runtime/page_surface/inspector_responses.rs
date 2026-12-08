#[derive(Debug, Clone, PartialEq)]
pub struct RendererRuntimeInspectorAsyncCompletion {
    pub call_id: i32,
    pub output: RendererRuntimeCommandOutput,
    renderer_output_predecessor: Option<RendererOutputFence>,
}

impl RendererRuntimeInspectorAsyncCompletion {
    pub fn from_protocol_message(call_id: i32, message: Value) -> Self {
        Self {
            call_id,
            output: RendererRuntimeCommandOutput::from_inspector_message(
                RendererRuntimeInspectorMessage::from_v8_inspector_message(message),
            ),
            renderer_output_predecessor: None,
        }
    }

    pub fn from_command_output(call_id: i32, output: RendererRuntimeCommandOutput) -> Self {
        Self {
            call_id,
            output,
            renderer_output_predecessor: None,
        }
    }

    fn from_renderer_response_edge(
        call_id: i32,
        output: RendererRuntimeCommandOutput,
        renderer_output_predecessor: Option<RendererOutputFence>,
    ) -> Self {
        Self {
            call_id,
            output,
            renderer_output_predecessor,
        }
    }

    pub fn renderer_agent_attachment_id(&self) -> Option<RendererAgentAttachmentId> {
        self.output.renderer_agent_attachment_id()
    }

    /// Exact Page-output cursor committed before this response crossed the
    /// renderer owner boundary.
    ///
    /// The response is already correlated to one Runtime command. This cursor
    /// therefore needs to express only the concrete stream position that the
    /// protocol ingress must admit before exposing the response. It does not
    /// impose process-global ordering on unrelated Pages.
    pub fn renderer_output_predecessor(&self) -> Option<RendererOutputFence> {
        self.renderer_output_predecessor.clone()
    }
}

/// Concrete late Inspector response waiting for the renderer owner to finish
/// the Page turn that produced it.
///
/// A Promise may settle while an unrelated HTML task is still inside V8. That
/// task can also have produced protocol-visible Page facts, but their
/// publications are committed only when the task returns to the renderer
/// owner. Keeping the response as a one-shot value until that owner boundary
/// prevents the response watermark from overtaking those publications.
#[derive(Debug)]
pub(crate) struct RendererRuntimeInspectorResponsePublication {
    call_id: i32,
    output: RendererRuntimeCommandOutput,
    destination: RendererRuntimeInspectorResponseDestination,
}

#[derive(Clone, Debug)]
pub(crate) struct RendererRuntimeInspectorSessionResponseSettlement {
    predecessor: RendererOutputFence,
    response_succeeded: bool,
}

impl RendererRuntimeInspectorSessionResponseSettlement {
    fn new(predecessor: RendererOutputFence, response_succeeded: bool) -> Self {
        Self {
            predecessor,
            response_succeeded,
        }
    }

    pub(crate) fn into_parts(self) -> (RendererOutputFence, bool) {
        (self.predecessor, self.response_succeeded)
    }
}

/// Result of one Worker Inspector command whose terminal response was
/// committed to the target's concrete renderer output stream.
///
/// The immediate messages contain only non-terminal Inspector output returned
/// by dispatch. The response itself is owned by `predecessor` and reaches the
/// frontend through the same target journal as surrounding Worker events.
#[derive(Debug)]
pub struct CompletedWorkerRuntimeInspectorCommandDispatch {
    messages: Vec<RendererRuntimeInspectorMessage>,
    pending_session_response: PendingWorkerRuntimeInspectorSessionResponse,
}

#[derive(Debug)]
pub struct PendingWorkerRuntimeInspectorSessionResponse {
    settlement: oneshot::Receiver<RendererRuntimeInspectorSessionResponseSettlement>,
}

impl PendingWorkerRuntimeInspectorSessionResponse {
    pub async fn wait(self) -> Result<(RendererOutputFence, bool), String> {
        self.settlement
            .await
            .map(RendererRuntimeInspectorSessionResponseSettlement::into_parts)
            .map_err(|_| "WorkerRuntimeInspectorResponseCanceled".to_owned())
    }
}

impl CompletedWorkerRuntimeInspectorCommandDispatch {
    pub fn into_parts(
        self,
    ) -> (
        Vec<RendererRuntimeInspectorMessage>,
        PendingWorkerRuntimeInspectorSessionResponse,
    ) {
        (self.messages, self.pending_session_response)
    }

    pub(crate) fn finish(
        dispatch: Result<Vec<RendererRuntimeInspectorMessage>, String>,
        settlement: oneshot::Receiver<RendererRuntimeInspectorSessionResponseSettlement>,
        error_response: RendererRuntimeInspectorResponseSender,
    ) -> Self {
        let messages = match dispatch {
            Ok(messages) => messages,
            Err(message) => {
                let call_id = error_response.call_id();
                let _ = error_response.send(json!({
                    "id": call_id,
                    "error": {
                        "code": -32000,
                        "message": message,
                    }
                }));
                Vec::new()
            }
        };
        Self {
            messages,
            pending_session_response: PendingWorkerRuntimeInspectorSessionResponse { settlement },
        }
    }
}

impl RendererRuntimeInspectorResponsePublication {
    pub(crate) fn commit(
        self,
        renderer_output_predecessor: Option<RendererOutputFence>,
    ) -> Result<
        Option<RendererRuntimeInspectorSessionResponseSettlement>,
        RendererRuntimeInspectorAsyncCompletion,
    > {
        self.destination.send(
            RendererRuntimeInspectorAsyncCompletion::from_renderer_response_edge(
                self.call_id,
                self.output,
                renderer_output_predecessor,
            ),
        )
    }

    pub(crate) fn commit_error(
        mut self,
        message: String,
        renderer_output_predecessor: Option<RendererOutputFence>,
    ) -> Result<
        Option<RendererRuntimeInspectorSessionResponseSettlement>,
        RendererRuntimeInspectorAsyncCompletion,
    > {
        let error = RendererRuntimeInspectorMessage::from_v8_inspector_message(json!({
            "id": self.call_id,
            "error": {
                "code": -32000,
                "message": message,
            }
        }));
        let mut response_indices =
            self.output
                .messages
                .iter()
                .enumerate()
                .filter_map(|(index, candidate)| {
                    matches!(
                    candidate,
                    RendererRuntimeInspectorMessage::Protocol(protocol)
                        if protocol.renderer_call_id().is_some_and(|id| id.get() == self.call_id)
                )
                .then_some(index)
                });
        let response_index = response_indices
            .next()
            .expect("a parked session response must remain exactly once");
        assert!(
            response_indices.next().is_none(),
            "a parked session response must remain exactly once"
        );
        self.output.messages[response_index] = error;
        self.commit(renderer_output_predecessor)
    }
}

#[derive(Debug, Default)]
pub(crate) struct RendererRuntimeCommandOutputSettlement {
    output: RendererRuntimeCommandOutput,
    session_response: Option<RendererRuntimeInspectorResponsePublication>,
}

impl RendererRuntimeCommandOutputSettlement {
    fn adapter_reply(output: RendererRuntimeCommandOutput) -> Self {
        Self {
            output,
            session_response: None,
        }
    }

    fn session_response(publication: RendererRuntimeInspectorResponsePublication) -> Self {
        Self {
            output: RendererRuntimeCommandOutput::default(),
            session_response: Some(publication),
        }
    }

    pub(crate) fn append(&mut self, other: Self) {
        self.output.append(other.output);
        if let Some(session_response) = other.session_response {
            assert!(
                self.session_response.replace(session_response).is_none(),
                "one Page command cannot settle multiple terminal session responses"
            );
        }
    }

    pub(crate) fn has_session_response(&self) -> bool {
        self.session_response.is_some()
    }

    pub(crate) fn set_v8_state_update(&mut self, state: V8InspectorSessionState) {
        self.output.set_v8_state_update(state);
    }

    fn into_adapter_reply_output(self) -> RendererRuntimeCommandOutput {
        assert!(
            self.session_response.is_none(),
            "a session-sink response cannot become a typed adapter reply"
        );
        self.output
    }

    pub(crate) fn into_parts(
        self,
    ) -> (
        RendererRuntimeCommandOutput,
        Option<RendererRuntimeInspectorResponsePublication>,
    ) {
        (self.output, self.session_response)
    }
}

#[derive(Clone)]
pub(crate) struct RendererRuntimeCommandOutputRecorder(
    Rc<RefCell<RendererRuntimeCommandOutputRecorderState>>,
);

struct RendererRuntimeCommandOutputRecorderState {
    causal_identity: RendererRuntimeCommandCausalIdentity,
    output: RendererRuntimeCommandOutput,
    response: Option<(RendererRuntimeInspectorResponseSender, Value)>,
}

impl std::fmt::Debug for RendererRuntimeCommandOutputRecorder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let state = self.0.borrow();
        f.debug_struct("RendererRuntimeCommandOutputRecorder")
            .field("messages", &state.output.messages.len())
            .field("has_response", &state.response.is_some())
            .finish()
    }
}

impl RendererRuntimeCommandOutputRecorder {
    pub(crate) fn new(inspector_session_id: Option<String>, expected_call_id: i32) -> Self {
        Self(Rc::new(RefCell::new(
            RendererRuntimeCommandOutputRecorderState {
                causal_identity: RendererRuntimeCommandCausalIdentity::new(
                    inspector_session_id,
                    expected_call_id,
                ),
                output: RendererRuntimeCommandOutput::default(),
                response: None,
            },
        )))
    }

    pub(crate) fn owns_response(&self, call_id: i32) -> bool {
        self.0.borrow().causal_identity.call_id() == call_id
    }

    pub(crate) fn call_id(&self) -> i32 {
        self.0.borrow().causal_identity.call_id()
    }

    pub(crate) fn causal_identity(&self) -> RendererRuntimeCommandCausalIdentity {
        self.0.borrow().causal_identity.clone()
    }

    pub(crate) fn has_response(&self) -> bool {
        self.0.borrow().response.is_some()
    }

    pub(crate) fn response_succeeded(&self) -> bool {
        self.0
            .borrow()
            .response
            .as_ref()
            .is_some_and(|(_, message)| message.get("error").is_none())
    }

    pub(crate) fn push_inspector_message(&self, message: Value) {
        self.0.borrow_mut().output.push_inspector_message(message);
    }

    pub(crate) fn set_v8_state_update(&self, state: V8InspectorSessionState) {
        self.0.borrow_mut().output.set_v8_state_update(state);
    }

    pub(crate) fn park_response(
        &self,
        sender: RendererRuntimeInspectorResponseSender,
        message: Value,
    ) {
        let mut state = self.0.borrow_mut();
        debug_assert_eq!(state.causal_identity.call_id(), sender.call_id());
        assert!(
            state.response.is_none(),
            "one runtime command output scope cannot own multiple responses"
        );
        state.response = Some((sender, message));
    }

    pub(crate) fn finish(self) -> RendererRuntimeCommandOutput {
        self.finish_settlement_with_response_override(None)
            .into_adapter_reply_output()
    }

    pub(crate) fn finish_for_page(self) -> RendererRuntimeCommandOutputSettlement {
        self.finish_settlement_with_response_override(None)
    }

    pub(crate) fn finish_with_error_for_page(
        self,
        message: String,
    ) -> RendererRuntimeCommandOutputSettlement {
        self.finish_settlement_with_response_override(Some(message))
    }

    fn finish_settlement_with_response_override(
        self,
        error_message: Option<String>,
    ) -> RendererRuntimeCommandOutputSettlement {
        let mut state = self.0.borrow_mut();
        let mut output = std::mem::take(&mut state.output);
        let response = state.response.take();
        drop(state);
        let Some((sender, message)) = response else {
            return RendererRuntimeCommandOutputSettlement::adapter_reply(output);
        };
        let message = error_message.map_or(message, |message| {
            json!({
                "id": sender.call_id(),
                "error": {
                    "code": -32000,
                    "message": message,
                }
            })
        });
        output.push_inspector_message(message);
        sender.finalize_output(output)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RendererRuntimeInspectorResponseChannel {
    delivery: moli_page_types::RendererInspectorResponseDelivery,
    authority: RendererCommandResponseAuthority<
        RendererRuntimeInspectorAsyncCompletion,
        RendererRuntimeInspectorSessionResponseSettlement,
    >,
}

type RendererRuntimeInspectorResponseLease = RendererCommandResponseLease<
    RendererRuntimeInspectorAsyncCompletion,
    RendererRuntimeInspectorSessionResponseSettlement,
>;

impl RendererRuntimeInspectorResponseChannel {
    pub fn new() -> (
        Self,
        oneshot::Receiver<RendererRuntimeInspectorAsyncCompletion>,
    ) {
        let (tx, rx) = oneshot::channel();
        (
            Self {
                delivery: moli_page_types::RendererInspectorResponseDelivery::AdapterReply,
                authority: RendererCommandResponseAuthority::adapter(tx),
            },
            rx,
        )
    }

    pub fn new_for_delivery(
        delivery: moli_page_types::RendererInspectorResponseDelivery,
    ) -> (
        Self,
        Option<oneshot::Receiver<RendererRuntimeInspectorAsyncCompletion>>,
    ) {
        match delivery {
            moli_page_types::RendererInspectorResponseDelivery::AdapterReply => {
                let (channel, receiver) = Self::new();
                (channel, Some(receiver))
            }
            moli_page_types::RendererInspectorResponseDelivery::SessionSink => (
                Self {
                    delivery,
                    authority: RendererCommandResponseAuthority::session(),
                },
                None,
            ),
        }
    }

    pub fn activate_sender(
        &self,
        call_id: i32,
        attachment_id: Option<RendererAgentAttachmentId>,
    ) -> RendererRuntimeInspectorResponseSender {
        self.try_activate_sender(call_id, attachment_id)
            .expect("cannot activate a renderer response lease after terminal completion")
    }

    pub fn try_activate_sender(
        &self,
        call_id: i32,
        attachment_id: Option<RendererAgentAttachmentId>,
    ) -> Option<RendererRuntimeInspectorResponseSender> {
        let lease = self.authority.activate()?;
        let destination = match self.delivery {
            moli_page_types::RendererInspectorResponseDelivery::AdapterReply => {
                RendererRuntimeInspectorResponseDestination::AdapterReply(lease)
            }
            moli_page_types::RendererInspectorResponseDelivery::SessionSink => {
                RendererRuntimeInspectorResponseDestination::DevToolsSessionPending(lease)
            }
        };
        Some(RendererRuntimeInspectorResponseSender {
            call_id,
            attachment_id,
            destination,
            publication_boundary: RendererRuntimeInspectorResponsePublicationBoundary::Immediate,
        })
    }

    /// Revokes the current renderer sender without settling the frontend call.
    ///
    /// Attachment replacement uses this to prevent the retired renderer from
    /// publishing while the protocol session still owns terminal completion.
    /// A response that already claimed the channel wins and returns `false`.
    pub fn try_revoke_active_lease(&self) -> bool {
        self.authority.try_revoke_active_lease()
    }

    pub fn cancel(&self) {
        self.authority.cancel();
    }
}

/// Output capability for one concrete renderer attachment and DevTools
/// session.
///
/// Navigation creates another Page journal and attachment identity; closing
/// the old journal structurally prevents an old session response from entering
/// the replacement stream.
#[derive(Clone, Debug)]
pub(crate) struct RendererDevToolsSessionOutputHost {
    agent_token: RendererDevToolsAgentToken,
    session: DevToolsSessionKey,
    attachment_id: Option<RendererAgentAttachmentId>,
    output_journal: RendererTurnOutputJournal,
}

impl RendererDevToolsSessionOutputHost {
    pub(crate) fn new(
        agent_token: RendererDevToolsAgentToken,
        session: DevToolsSessionKey,
        attachment_id: RendererAgentAttachmentId,
        output_journal: RendererTurnOutputJournal,
    ) -> Self {
        Self {
            agent_token,
            session,
            attachment_id: Some(attachment_id),
            output_journal,
        }
    }

    fn for_worker(session_id: String, output_journal: RendererTurnOutputJournal) -> Self {
        Self {
            agent_token: output_journal.stream().renderer_agent(),
            session: DevToolsSessionKey::Attached(session_id),
            attachment_id: None,
            output_journal,
        }
    }

    fn publish(
        &self,
        completion: RendererRuntimeInspectorAsyncCompletion,
    ) -> Result<RendererOutputFence, RendererRuntimeInspectorAsyncCompletion> {
        if completion.renderer_agent_attachment_id() != self.attachment_id {
            return Err(completion);
        }
        if completion
            .renderer_output_predecessor()
            .is_some_and(|predecessor| {
                predecessor.cursor().stream() != self.output_journal.stream()
            })
        {
            return Err(completion);
        }

        // Keep the completion intact until the exact stream accepts
        // ownership. If the capability already closed, protocol attachment
        // teardown owns terminal completion for the pending frontend call.
        let (_, v8_state_update, messages) = completion.output.clone().into_parts();
        let mut batch = RendererRuntimeInspectorMessageBatch::new(
            self.agent_token,
            self.session.clone(),
            messages,
        );
        batch.v8_state_update = v8_state_update;
        if let Some(attachment_id) = self.attachment_id {
            batch.bind_renderer_agent_attachment(attachment_id);
        }
        if !batch.has_resolved_source_identities() {
            return Err(completion);
        }
        let record = PendingRendererOutputRecord::observation(
            None,
            RendererProtocolObservation::RuntimeInspector(batch),
        );
        self.output_journal
            .try_publish_terminal_records_and_declare_fence([record])
            .ok_or(completion)
    }
}

#[derive(Clone, Debug)]
enum RendererRuntimeInspectorResponseDestination {
    AdapterReply(RendererRuntimeInspectorResponseLease),
    DevToolsSessionPending(RendererRuntimeInspectorResponseLease),
    DevToolsSession {
        lease: RendererRuntimeInspectorResponseLease,
        host: RendererDevToolsSessionOutputHost,
    },
}

impl RendererRuntimeInspectorResponseDestination {
    fn send(
        self,
        completion: RendererRuntimeInspectorAsyncCompletion,
    ) -> Result<
        Option<RendererRuntimeInspectorSessionResponseSettlement>,
        RendererRuntimeInspectorAsyncCompletion,
    > {
        match self {
            Self::AdapterReply(lease) => lease.send_adapter_reply(completion).map(|()| None),
            Self::DevToolsSessionPending(_) => Err(completion),
            Self::DevToolsSession { lease, host } => {
                let settlement_tx = match lease.claim_session() {
                    Ok(settlement_tx) => settlement_tx,
                    Err(()) => return Err(completion),
                };
                let mut responses =
                    completion
                        .output
                        .messages
                        .iter()
                        .filter_map(|message| match message {
                            RendererRuntimeInspectorMessage::Protocol(response)
                                if response.renderer_call_id().is_some_and(
                                    |renderer_call_id| renderer_call_id.get() == completion.call_id,
                                ) =>
                            {
                                Some(response.value())
                            }
                            _ => None,
                        });
                let Some(response) = responses.next() else {
                    return Err(completion);
                };
                if responses.next().is_some() {
                    return Err(completion);
                }
                let response_succeeded = response.get("error").is_none();
                let fence = host.publish(completion)?;
                let settlement = RendererRuntimeInspectorSessionResponseSettlement::new(
                    fence,
                    response_succeeded,
                );
                if let Some(settlement_tx) = settlement_tx {
                    let _ = settlement_tx.send(settlement.clone());
                }
                Ok(Some(settlement))
            }
        }
    }

    fn take_session_response_settlement_receiver(
        &self,
    ) -> Option<oneshot::Receiver<RendererRuntimeInspectorSessionResponseSettlement>> {
        match self {
            Self::AdapterReply(_) => None,
            Self::DevToolsSessionPending(lease) | Self::DevToolsSession { lease, .. } => {
                lease.take_session_response_settlement_receiver()
            }
        }
    }
}

#[derive(Clone)]
enum RendererRuntimeInspectorResponsePublicationBoundary {
    Immediate,
    PageOwner(RendererOwnerWakeSender),
    WorkerParent(tokio::sync::mpsc::UnboundedSender<crate::worker::WorkerToParentMessage>),
}

#[derive(Clone)]
pub struct RendererRuntimeInspectorResponseSender {
    call_id: i32,
    attachment_id: Option<RendererAgentAttachmentId>,
    destination: RendererRuntimeInspectorResponseDestination,
    publication_boundary: RendererRuntimeInspectorResponsePublicationBoundary,
}

impl std::fmt::Debug for RendererRuntimeInspectorResponseSender {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RendererRuntimeInspectorResponseSender")
            .field("call_id", &self.call_id)
            .finish_non_exhaustive()
    }
}

impl RendererRuntimeInspectorResponseSender {
    pub fn new(call_id: i32, tx: oneshot::Sender<RendererRuntimeInspectorAsyncCompletion>) -> Self {
        RendererRuntimeInspectorResponseChannel {
            delivery: moli_page_types::RendererInspectorResponseDelivery::AdapterReply,
            authority: RendererCommandResponseAuthority::adapter(tx),
        }
        .activate_sender(call_id, None)
    }

    pub fn call_id(&self) -> i32 {
        self.call_id
    }

    pub(crate) fn response_delivery(&self) -> moli_page_types::RendererInspectorResponseDelivery {
        match self.destination {
            RendererRuntimeInspectorResponseDestination::AdapterReply(_) => {
                moli_page_types::RendererInspectorResponseDelivery::AdapterReply
            }
            RendererRuntimeInspectorResponseDestination::DevToolsSessionPending(_)
            | RendererRuntimeInspectorResponseDestination::DevToolsSession { .. } => {
                moli_page_types::RendererInspectorResponseDelivery::SessionSink
            }
        }
    }

    pub(crate) fn take_session_response_settlement_receiver(
        &self,
    ) -> Option<oneshot::Receiver<RendererRuntimeInspectorSessionResponseSettlement>> {
        self.destination.take_session_response_settlement_receiver()
    }

    pub(crate) fn renderer_agent_attachment_id(&self) -> Option<RendererAgentAttachmentId> {
        self.attachment_id
    }

    pub fn with_renderer_agent_attachment(
        mut self,
        attachment_id: RendererAgentAttachmentId,
    ) -> Self {
        self.attachment_id = Some(attachment_id);
        self
    }

    pub(crate) fn defer_publication_to_page_owner(
        mut self,
        owner_wake: RendererOwnerWakeSender,
    ) -> Self {
        self.publication_boundary =
            RendererRuntimeInspectorResponsePublicationBoundary::PageOwner(owner_wake);
        self
    }

    pub(crate) fn defer_publication_to_worker_parent(
        mut self,
        parent_tx: tokio::sync::mpsc::UnboundedSender<crate::worker::WorkerToParentMessage>,
    ) -> Self {
        self.publication_boundary =
            RendererRuntimeInspectorResponsePublicationBoundary::WorkerParent(parent_tx);
        self
    }

    /// Selects the frontend session output capability without changing when
    /// the response is allowed to publish.
    pub(crate) fn route_to_devtools_session_output(
        mut self,
        host: RendererDevToolsSessionOutputHost,
    ) -> Self {
        assert_eq!(
            self.attachment_id, host.attachment_id,
            "a DevTools session response host must belong to the command attachment"
        );
        self.destination = match self.destination {
            RendererRuntimeInspectorResponseDestination::DevToolsSessionPending(lease) => {
                RendererRuntimeInspectorResponseDestination::DevToolsSession { lease, host }
            }
            RendererRuntimeInspectorResponseDestination::DevToolsSession { lease, host: _ } => {
                RendererRuntimeInspectorResponseDestination::DevToolsSession { lease, host }
            }
            RendererRuntimeInspectorResponseDestination::AdapterReply(_) => {
                panic!("an adapter reply cannot be rebound to session output")
            }
        };
        self
    }

    pub(crate) fn route_to_worker_devtools_session_output(
        self,
        session_id: String,
        output_journal: RendererTurnOutputJournal,
    ) -> Self {
        self.route_to_devtools_session_output(RendererDevToolsSessionOutputHost::for_worker(
            session_id,
            output_journal,
        ))
    }

    pub fn send(self, message: Value) -> Result<(), RendererRuntimeInspectorAsyncCompletion> {
        self.send_output(RendererRuntimeCommandOutput::from_inspector_message(
            RendererRuntimeInspectorMessage::from_v8_inspector_message(message),
        ))
    }

    pub fn send_output(
        self,
        mut output: RendererRuntimeCommandOutput,
    ) -> Result<(), RendererRuntimeInspectorAsyncCompletion> {
        let Self {
            call_id,
            attachment_id,
            destination,
            publication_boundary,
        } = self;
        if let Some(attachment_id) = attachment_id {
            output.bind_renderer_agent_attachment(attachment_id);
        }
        let publication = RendererRuntimeInspectorResponsePublication {
            call_id,
            output,
            destination,
        };
        match publication_boundary {
            RendererRuntimeInspectorResponsePublicationBoundary::Immediate => {
                publication.commit(None).map(|_| ())
            }
            RendererRuntimeInspectorResponsePublicationBoundary::PageOwner(owner_wake) => {
                owner_wake.defer_runtime_inspector_response_publication(publication)
            }
            RendererRuntimeInspectorResponsePublicationBoundary::WorkerParent(parent_tx) => {
                match parent_tx.send(
                    crate::worker::WorkerToParentMessage::RuntimeInspectorResponse(publication),
                ) {
                    Ok(()) => Ok(()),
                    Err(error) => {
                        let crate::worker::WorkerToParentMessage::RuntimeInspectorResponse(
                            publication,
                        ) = error.0
                        else {
                            unreachable!("the failed send must return the submitted publication")
                        };
                        publication.commit(None).map(|_| ())
                    }
                }
            }
        }
    }

    pub(crate) fn finalize_output(
        self,
        mut output: RendererRuntimeCommandOutput,
    ) -> RendererRuntimeCommandOutputSettlement {
        if let Some(attachment_id) = self.attachment_id {
            output.bind_renderer_agent_attachment(attachment_id);
        }
        let Self {
            call_id,
            attachment_id: _,
            destination,
            publication_boundary: _,
        } = self;
        match destination {
            RendererRuntimeInspectorResponseDestination::AdapterReply(_) => {
                RendererRuntimeCommandOutputSettlement::adapter_reply(output)
            }
            RendererRuntimeInspectorResponseDestination::DevToolsSessionPending(_) => panic!(
                "a DevTools session response must bind its concrete output host before settlement"
            ),
            RendererRuntimeInspectorResponseDestination::DevToolsSession { lease, host } => {
                RendererRuntimeCommandOutputSettlement::session_response(
                    RendererRuntimeInspectorResponsePublication {
                        call_id,
                        output,
                        destination: RendererRuntimeInspectorResponseDestination::DevToolsSession {
                            lease,
                            host,
                        },
                    },
                )
            }
        }
    }
}

