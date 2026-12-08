fn send_background_navigation_started(
    conn: &mut CdpConnection,
    token: DocumentNavigationToken,
    owner: &CommandOwnerScope,
    frame_id: &str,
    loader_id: &str,
    url: &str,
    initiator: NavigationStartInitiator,
) {
    for session_id in conn.page_event_session_ids_for_owner(owner) {
        let mut events = Vec::new();
        emit_navigation_started_background_events(
            &mut events,
            session_id.as_deref(),
            frame_id,
            loader_id,
            url,
            initiator,
        );
        for event in events {
            conn.send_navigation_background_protocol_event(token.clone(), event);
        }
    }
}

fn emit_navigation_started_for_session_owner(
    conn: &CdpConnection,
    out: &mut Vec<BackgroundProtocolEvent>,
    owner: &CommandOwnerScope,
    frame_id: &str,
    loader_id: &str,
    url: &str,
    initiator: NavigationStartInitiator,
) {
    for session_id in conn.page_event_session_ids_for_owner(owner) {
        emit_navigation_started_background_events(
            out,
            session_id.as_deref(),
            frame_id,
            loader_id,
            url,
            initiator,
        );
    }
}

pub(crate) struct MaterializedNavigationCompletion {
    token: DocumentNavigationToken,
    state: NavigationDispatchState,
    navigation: network::MaterializedNavigationLoadOutcome,
}

impl MaterializedNavigationCompletion {
    pub(crate) fn new(
        token: DocumentNavigationToken,
        state: NavigationDispatchState,
        navigation: network::MaterializedNavigationLoadOutcome,
    ) -> Self {
        Self {
            token,
            state,
            navigation,
        }
    }

    pub(crate) fn requested_url(&self) -> &str {
        self.state.requested_url.as_str()
    }

    pub(crate) fn navigate_id(&self) -> Option<u64> {
        self.state.navigate_id
    }

    pub(crate) fn navigate_session_id(&self) -> Option<&str> {
        self.state.owner.session_id()
    }

    pub(crate) fn into_parts(
        self,
    ) -> (
        DocumentNavigationToken,
        NavigationDispatchState,
        network::MaterializedNavigationLoadOutcome,
    ) {
        (self.token, self.state, self.navigation)
    }
}

pub struct BackgroundMainDocumentBodyCompletion {
    token: DocumentNavigationToken,
    state: NavigationDispatchState,
    body: anyhow::Result<CapturedBody>,
    synthetic: bool,
    body_progress_source: network::MainDocumentBodyProgressSource,
    final_url: Url,
    response_headers: Vec<(String, Vec<u8>)>,
    response_from_cache: bool,
}

impl BackgroundMainDocumentBodyCompletion {
    pub(crate) fn new(
        token: DocumentNavigationToken,
        state: NavigationDispatchState,
        body: anyhow::Result<CapturedBody>,
        synthetic: bool,
        body_progress_source: network::MainDocumentBodyProgressSource,
        final_url: Url,
        response_headers: Vec<(String, Vec<u8>)>,
        response_from_cache: bool,
    ) -> Self {
        Self {
            token,
            state,
            body,
            synthetic,
            body_progress_source,
            final_url,
            response_headers,
            response_from_cache,
        }
    }

    pub(crate) fn is_current_for_connection(&self, conn: &CdpConnection) -> bool {
        conn.accepts_document_body_completion_for_owner(&self.state.owner, &self.token)
    }

    pub(crate) fn record_if_current(self, conn: &mut CdpConnection) {
        if !self.is_current_for_connection(conn) {
            return;
        }
        match self.body {
            Ok(body) => {
                let _ = conn.record_main_document_resource_body_for_owner(
                    &self.state.owner,
                    self.state.frame_id.clone(),
                    self.state.loader_id.clone(),
                    self.final_url,
                    self.response_headers,
                    self.response_from_cache,
                    body.clone(),
                );
                let encoded_data_length = body.len();
                network::record_completed_main_document_response_body(
                    conn,
                    &self.state,
                    self.synthetic,
                    &body,
                );
                self.body_progress_source
                    .emit_body_finished(encoded_data_length);
            }
            Err(error) => {
                tracing::debug!(
                    ?error,
                    "background main document body capture failed after lifecycle commit"
                );
                network::record_failed_main_document_response_body(
                    conn,
                    &self.state,
                    format!("{error:#}"),
                );
            }
        }
    }
}

pub enum BackgroundNavigationCompletion {
    Lifecycle(Box<BackgroundNavigationLifecycleCompletion>),
    MainDocumentBody(Box<BackgroundMainDocumentBodyCompletion>),
}

impl BackgroundNavigationCompletion {
    pub fn requested_url(&self) -> &str {
        match self {
            Self::Lifecycle(completion) => completion.state.requested_url.as_str(),
            Self::MainDocumentBody(completion) => completion.state.requested_url.as_str(),
        }
    }

    pub fn kind(&self) -> &'static str {
        match self {
            Self::Lifecycle(_) => "lifecycle",
            Self::MainDocumentBody(_) => "main_document_body",
        }
    }
}

pub struct BackgroundNavigationLifecycleCompletion {
    token: DocumentNavigationToken,
    state: NavigationDispatchState,
    navigation: anyhow::Result<NavigationLoadOutcome>,
    ready_at: std::time::Instant,
}

impl BackgroundNavigationLifecycleCompletion {
    pub(crate) fn new(
        token: DocumentNavigationToken,
        state: NavigationDispatchState,
        navigation: anyhow::Result<NavigationLoadOutcome>,
    ) -> Self {
        Self {
            token,
            state,
            navigation,
            ready_at: std::time::Instant::now(),
        }
    }

    pub(crate) fn navigation_token(&self) -> &DocumentNavigationToken {
        &self.token
    }

    pub(crate) fn requested_url(&self) -> &str {
        self.state.requested_url.as_str()
    }

    pub(crate) fn ready_elapsed_ms(&self) -> u128 {
        self.ready_at.elapsed().as_millis()
    }

    pub(crate) fn materialize(self, conn: &mut CdpConnection) -> MaterializedNavigationCompletion {
        let Self {
            token,
            state,
            navigation,
            ready_at: _,
        } = self;
        let navigation = network::materialize_navigation_load_result(conn, &state, navigation);
        MaterializedNavigationCompletion::new(token, state, navigation)
    }
}

impl BackgroundNavigationCompletion {
    pub(crate) fn new(
        token: DocumentNavigationToken,
        state: NavigationDispatchState,
        navigation: anyhow::Result<NavigationLoadOutcome>,
    ) -> Self {
        Self::Lifecycle(Box::new(BackgroundNavigationLifecycleCompletion::new(
            token, state, navigation,
        )))
    }

    pub(crate) fn main_document_body(
        token: DocumentNavigationToken,
        state: NavigationDispatchState,
        body: anyhow::Result<CapturedBody>,
        synthetic: bool,
        body_progress_source: network::MainDocumentBodyProgressSource,
        final_url: Url,
        response_headers: Vec<(String, Vec<u8>)>,
        response_from_cache: bool,
    ) -> Self {
        Self::MainDocumentBody(Box::new(BackgroundMainDocumentBodyCompletion::new(
            token,
            state,
            body,
            synthetic,
            body_progress_source,
            final_url,
            response_headers,
            response_from_cache,
        )))
    }
}

pub(super) fn start_initial_document_navigation_for_session_owner(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    owner: &CommandOwnerScope,
    result_payload: Value,
) -> Result<NavigateCommandStart, CommandOutputPlan> {
    let Some(url) = conn.runtime_session_owner_target_url_for_owner(owner) else {
        if conn.browser_context.is_none() {
            return Err(CommandOutputPlan::error(-31998, "BrowserContextNotLoaded"));
        }
        return Err(CommandOutputPlan::error(-31998, "TargetNotLoaded"));
    };
    Ok(start_navigate_to_url_command_with_background_policy(
        conn,
        command_id,
        owner,
        url.as_str(),
        None,
        NavigationResultProjection::Cdp(result_payload),
        true,
        NavigationRequestLoadPolicy::BrowserInitiated,
        NavigationStartInitiator::Browser,
    ))
}

pub(super) async fn complete_pending_navigate_load_command(
    conn: &mut CdpConnection,
    completed: CompletedNavigateLoadCommand,
    command_context: &mut crate::conn::CommandDispatchContext,
) -> PageCommandTaskStep {
    let CompletedNavigateLoadCommand {
        prefix_events,
        token,
        state,
        navigation,
    } = completed;
    let navigation = network::materialize_navigation_load_result(conn, &state, navigation);
    let completion = MaterializedNavigationCompletion::new(token, state, navigation);
    let mut output = CommandOutputBuffer::default();
    output.extend_background_events_after_messages(prefix_events);
    conn.drain_materialized_navigation_completion_into_buffer(
        &mut output,
        completion,
        command_context,
    )
    .await;
    PageCommandTaskStep::Complete(output.into_plan())
}

pub(super) async fn complete_pending_child_frame_navigate_command(
    conn: &mut CdpConnection,
    owner: &CommandOwnerScope,
    completed: CompletedChildFrameNavigateCommand,
    command_context: &mut CommandDispatchContext,
) -> PageCommandTaskStep {
    let CompletedChildFrameNavigateCommand {
        prefix_events,
        completed,
        activity_binding,
        url,
        wait,
        mut result_payload,
    } = completed;
    if !conn.target_root_document_protocol_attachment_identity_is_current(&activity_binding) {
        return PageCommandTaskStep::Complete(CommandOutputPlan::error(-31998, "NoSuchTarget"));
    }
    let completion = match completed {
        Ok(completion) => completion,
        Err(message) => {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(-32000, message));
        }
    };
    let (navigated, renderer_output) = {
        let Some(page) = conn
            .runtime_session_owner_slot_mut_for_owner(owner)
            .ok()
            .and_then(|slot| slot.loaded_page_mut())
        else {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(-31998, "NoSuchTarget"));
        };
        match page.finish_child_frame_navigation_to_url_command_turn(completion) {
            Ok(navigated) => navigated,
            Err(error) => {
                return PageCommandTaskStep::Complete(CommandOutputPlan::error(
                    -32000,
                    error.to_string(),
                ));
            }
        }
    };
    command_context.consume_renderer_command_turn_output(renderer_output);
    if !navigated {
        return PageCommandTaskStep::Complete(CommandOutputPlan::error(-31998, "NoSuchTarget"));
    }

    if wait != DevToolsNavigationWait::None {
        let child_gate = match conn.start_child_frame_lifecycle_work_for_owner(
            owner.clone(),
            CHILD_FRAME_NAVIGATION_LOAD_GATE_TIMEOUT,
        ) {
            Ok(pending) => pending,
            Err(message) => {
                return PageCommandTaskStep::Complete(CommandOutputPlan::error(-32000, message));
            }
        };
        let child_gate = match child_gate.wait().await {
            Ok(completed) => completed,
            Err(message) => {
                return PageCommandTaskStep::Complete(CommandOutputPlan::error(-32000, message));
            }
        };
        let (completed, renderer_output) = match conn
            .complete_child_frame_lifecycle_work_command_turn_for_session_owner(child_gate)
        {
            Ok(completed) => completed,
            Err(message) => {
                return PageCommandTaskStep::Complete(CommandOutputPlan::error(-32000, message));
            }
        };
        command_context.consume_renderer_command_turn_output(renderer_output);
        if !completed {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(
                -32000,
                "ChildFrameNavigationTimeout",
            ));
        }
        // Child-frame events were frozen by their renderer producer turns and
        // are ordered before this response by the exact cursor above. Do not
        // rescan the Page's historical activity queues here: doing so would
        // reintroduce a second producer and race the concrete FIFO.
        if result_payload.get("url").is_some()
            && let Some(payload) = result_payload.as_object_mut()
        {
            payload.insert("url".to_owned(), json!(url));
        }
    }

    let mut output = CommandOutputBuffer::default();
    output.extend_background_events_after_messages(prefix_events);
    output.push_result_after_messages(result_payload);
    PageCommandTaskStep::Complete(output.into_plan())
}

pub(super) async fn complete_pending_same_document_navigate_command(
    conn: &mut CdpConnection,
    owner: &CommandOwnerScope,
    completed: CompletedSameDocumentNavigateCommand,
    command_context: &mut CommandDispatchContext,
) -> PageCommandTaskStep {
    let CompletedSameDocumentNavigateCommand {
        completed,
        result_payload,
    } = completed;
    let completion = match completed {
        Ok(completion) => completion,
        Err(message) => {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(-32000, message));
        }
    };
    let (navigated, output) = {
        let Some(page) = conn
            .runtime_session_owner_slot_mut_for_owner(owner)
            .ok()
            .and_then(|slot| slot.loaded_page_mut())
        else {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(-31998, "NoSuchTarget"));
        };
        match page.finish_top_level_same_document_navigation_command_turn(completion) {
            Ok(navigated) => navigated,
            Err(error) => {
                return PageCommandTaskStep::Complete(CommandOutputPlan::error(
                    -32000,
                    error.to_string(),
                ));
            }
        }
    };
    command_context.consume_renderer_command_turn_output(output);
    if !navigated {
        return PageCommandTaskStep::Complete(CommandOutputPlan::error(
            -32000,
            "Navigation is not same-document",
        ));
    }

    let mut plan = CommandOutputPlan::default();
    plan.push_result(result_payload);
    PageCommandTaskStep::Complete(plan)
}

pub(super) async fn complete_pending_continue_navigation_without_request_pause_command(
    conn: &mut CdpConnection,
    completed: CompletedContinueNavigationWithoutRequestPauseCommand,
) -> PageCommandTaskStep {
    let CompletedContinueNavigationWithoutRequestPauseCommand {
        prefix_events,
        pending,
    } = completed;
    let mut output = CommandOutputBuffer::default();
    output.extend_background_events_after_messages(prefix_events);
    fetch::continue_navigation_without_request_pause_into_buffer_async(conn, &mut output, pending)
        .await;
    PageCommandTaskStep::Complete(output.into_plan())
}

pub(crate) async fn complete_materialized_navigation_into_buffer_async(
    conn: &mut CdpConnection,
    out: &mut CommandOutputBuffer,
    token: DocumentNavigationToken,
    state: NavigationDispatchState,
    navigation: network::MaterializedNavigationLoadOutcome,
    command_context: &mut crate::conn::CommandDispatchContext,
) {
    if !conn.accepts_pending_document_navigation_for_owner(&state.owner, &token) {
        if let Some(id) = state.web_mcp_invocation.as_ref() {
            out.extend_background_events_after_messages(super::super::web_mcp::navigation_failed(
                conn,
                &state.owner,
                id.invocation_id,
            ));
        }
        push_superseded_navigation_result(out, &state);
        // A stale response cannot commit or alter the current navigation, but
        // its exact renderer-channel suspension still needs to be retired.
        finish_renderer_navigation_into_buffer_async(conn, out, &state.owner, &token).await;
        return;
    }
    complete_materialized_navigation_into_buffer_inner_async(
        conn,
        out,
        token,
        state,
        navigation,
        command_context,
    )
    .await;
}

async fn complete_materialized_navigation_into_buffer_inner_async(
    conn: &mut CdpConnection,
    out: &mut CommandOutputBuffer,
    token: DocumentNavigationToken,
    state: NavigationDispatchState,
    navigation: network::MaterializedNavigationLoadOutcome,
    command_context: &mut crate::conn::CommandDispatchContext,
) {
    let navigation_owner = state.owner.clone();
    let navigation_loader_id = state.loader_id.clone();
    match navigation {
        network::MaterializedNavigationLoadOutcome::ResponseCommitReady(navigation) => {
            let navigation = *navigation;
            let stable_page_target = navigation.stable_page_target().cloned();
            let update_result = match conn.prepared_document_commit_configuration_for_owner(
                &state.owner,
                navigation.final_url(),
            ) {
                Ok(mut configuration) => {
                    configuration.web_mcp_invocation = state.web_mcp_invocation.clone();
                    navigation.update_commit_configuration(configuration).await
                }
                Err(error) => Err(error),
            };
            if let Err(error) = update_result {
                push_navigation_commit_error(out, &state, error);
            } else {
                let renderer_page = navigation.renderer_page_residence_identity();
                let candidate = conn.prepare_renderer_agent_candidate_token_for_owner(
                    &state.owner,
                    &token,
                    navigation.renderer_devtools_agent_token(),
                );
                match candidate.and_then(|candidate| match stable_page_target.as_ref() {
                    Some(expected) => conn.commit_renderer_agent_candidate_for_existing_page(
                        &state.owner,
                        candidate,
                        expected,
                    ),
                    None => conn.commit_renderer_agent_candidate_for_owner(
                        &state.owner,
                        candidate,
                        renderer_page,
                    ),
                }) {
                    Ok(transaction) => {
                        let permit = navigation.issue_commit_permit();
                        let failed_url = navigation.final_url().clone();
                        let committed = match stable_page_target.as_ref() {
                            Some(expected) => conn.commit_existing_page_navigation_document(
                                &state.owner, expected, navigation, permit,
                            ).await.map(|navigation| network::materialize_loaded_navigation_progress(
                                conn, &state, navigation,
                            )),
                            None => navigation.commit(permit).await
                                .map(|navigation| network::materialize_loaded_navigation_progress(
                                    conn, &state, navigation,
                                ))
                                .map_err(moli_core::page::RendererPageReplacementError::document_preserved),
                        };
                        match committed {
                            Ok(navigation) => {
                                commit_loaded_navigation_async(
                                    conn,
                                    out,
                                    Some(&token),
                                    state,
                                    navigation,
                                    Some(transaction),
                                    command_context,
                                )
                                .await;
                            }
                            Err(error) => {
                                if error.disposition() == moli_core::page::RendererPageReplacementFailureDisposition::DocumentUnavailable {
                                    conn.discard_loaded_page_after_failed_navigation_for_owner_async(
                                        &state.owner, &failed_url,
                                    ).await;
                                } else if let Err(rollback_error) = conn
                                    .rollback_committed_renderer_agent_candidate_for_owner(
                                        &state.owner,
                                        transaction,
                                    )
                                {
                                    tracing::warn!(
                                        %rollback_error,
                                        session_id = state.owner.session_id(),
                                        "failed to roll back renderer channel after prepared document commit failure"
                                    );
                                }
                                push_navigation_commit_error(out, &state, error);
                            }
                        }
                    }
                    Err(error) => {
                        tracing::debug!(
                            %error,
                            session_id = state.owner.session_id(),
                            loader_id = token.loader_id,
                            "dropping superseded response commit-ready navigation"
                        );
                        push_navigation_commit_error(out, &state, error);
                    }
                }
            }
        }
        network::MaterializedNavigationLoadOutcome::Loaded(navigation) => {
            commit_loaded_navigation_async(
                conn,
                out,
                Some(&token),
                state,
                *navigation,
                None,
                command_context,
            )
            .await;
        }
        network::MaterializedNavigationLoadOutcome::Download(navigation) => {
            if let Some(id) = state.web_mcp_invocation.as_ref() {
                out.extend_background_events_after_messages(
                    super::super::web_mcp::navigation_failed(conn, &state.owner, id.invocation_id),
                );
            }
            let _ = conn.clear_pending_navigation_history_update_for_owner(&state.owner);
            commit_download_navigation_async(conn, out, state, navigation, command_context).await;
        }
        network::MaterializedNavigationLoadOutcome::Failed(navigation) => {
            if let Some(id) = state.web_mcp_invocation.as_ref() {
                out.extend_background_events_after_messages(
                    super::super::web_mcp::navigation_failed(conn, &state.owner, id.invocation_id),
                );
            }
            let _ = conn.clear_pending_navigation_history_update_for_owner(&state.owner);
            let network::MaterializedFailedDocumentProgress {
                error_text,
                document_policy,
                response_mode,
                progress_gate,
            } = navigation;
            if document_policy.invalidates_committed_document() {
                let _ = conn
                    .discard_loaded_page_after_failed_navigation_for_owner_async(
                        &state.owner,
                        &state.requested_url,
                    )
                    .await;
            }
            activity::MainDocumentFailedNavigationActivity::new(
                state,
                progress_gate,
                response_mode,
            )
            .emit_navigation_error_into_buffer(out, &error_text);
        }
    }
    finish_renderer_navigation_into_buffer_async(conn, out, &navigation_owner, &token).await;
    conn.clear_pending_document_navigation_for_owner_if_loader_matches(
        &navigation_owner,
        &navigation_loader_id,
    );
}

async fn finish_renderer_navigation_into_buffer_async(
    conn: &mut CdpConnection,
    out: &mut CommandOutputBuffer,
    owner: &CommandOwnerScope,
    token: &DocumentNavigationToken,
) {
    let navigation_session_id = owner.session_id().map(str::to_owned);
    let primary_protocol_session_id = conn
        .runtime_session_owner_primary_session_id_for_owner(owner)
        .or_else(|| navigation_session_id.clone());
    let (routed_renderer_output, renderer_call_replacements) = conn
        .finish_renderer_document_navigation_for_owner(owner, token)
        .map(|finish| (finish.released_output, finish.renderer_call_replacements))
        .unwrap_or_default();
    if !routed_renderer_output.is_empty() {
        let mut background_events = Vec::new();
        crate::domains::runtime::push_routed_renderer_runtime_inspector_message_batch_background_events(
            conn,
            &mut background_events,
            routed_renderer_output,
            primary_protocol_session_id.as_deref(),
        );
        out.extend_background_events_after_messages(background_events);
    }
    if let Some(renderer_call_replacements) = renderer_call_replacements {
        let (new_attachment_id, terminations, replays) = renderer_call_replacements.into_parts();
        let termination_events = conn.terminate_prepared_renderer_calls_after_navigation(
            terminations,
            "Execution context was destroyed.",
        );
        out.extend_background_events_after_messages(termination_events);
        match conn
            .replay_prepared_renderer_calls_after_navigation_async(replays, new_attachment_id)
            .await
        {
            Ok(events) => out.extend_background_events_after_messages(events),
            Err(error) => tracing::warn!(
                %error,
                session_id = navigation_session_id.as_deref(),
                "failed to replay renderer Inspector commands after navigation"
            ),
        }
    }
}

fn push_navigation_commit_error(
    out: &mut CommandOutputBuffer,
    state: &NavigationDispatchState,
    error: impl std::fmt::Display,
) {
    let error = format!("{error:#}");
    if state.navigate_id.is_some() {
        out.push_error_after_messages(-32000, error);
    } else {
        tracing::warn!(
            %error,
            session_id = state.owner.session_id(),
            "navigation commit failed after early Page.navigate result"
        );
    }
}

fn emit_same_document_navigation_background_event(
    conn: &mut CdpConnection,
    out: &mut Vec<BackgroundProtocolEvent>,
    owner: &CommandOwnerScope,
    url: Url,
    navigation_type: &str,
) {
    let Some(frame_id) = conn.runtime_session_owner_frame_id_for_owner(owner) else {
        return;
    };
    for event_session_id in conn.page_event_session_ids_for_owner(owner) {
        let event = SameDocumentNavigationEvent {
            target_id: DevToolsTargetId::from(frame_id.as_str()),
            frame_id: DevToolsFrameId::from(frame_id.as_str()),
            url: url.as_str().to_owned(),
            navigation_type: navigation_type.to_owned(),
        };
        out.push(BackgroundProtocolEvent::page_same_document_navigation(
            event_session_id.as_deref(),
            event,
        ));
    }
}

pub(crate) async fn emit_same_document_navigation_background_events_async(
    conn: &mut CdpConnection,
    out: &mut Vec<BackgroundProtocolEvent>,
    owner: &CommandOwnerScope,
    navigations: Vec<super::PagePreparedSameDocumentNavigation>,
) {
    for navigation in navigations {
        let session_id = owner.session_id();
        let source_document = navigation.source_document();
        if !conn.target_page_residence_identity_is_current(navigation.owner()) {
            tracing::debug!(
                session_id,
                ?source_document,
                browser_context_id = navigation.owner().browser_context_id(),
                target_id = navigation.owner().target_id(),
                page_attachment_id = navigation.owner().page_attachment_id().get(),
                "dropping same-document navigation produced by a stale Page residence"
            );
            continue;
        }
        let navigation = navigation.into_navigation();
        let Ok(url) = Url::parse(&navigation.url) else {
            continue;
        };
        if conn.has_pending_document_navigation_for_owner(owner) {
            tracing::debug!(
                session_id,
                url = url.as_str(),
                navigation_type = navigation.navigation_type.as_str(),
                "dropping renderer same-document navigation while cross-document navigation is pending"
            );
            continue;
        }
        crate::domains::target::emit_target_info_changed_for_owner_background_event(
            conn, out, owner,
        );
        emit_same_document_navigation_background_event(
            conn,
            out,
            owner,
            url,
            &navigation.navigation_type,
        );
    }
}

#[cfg(test)]
mod child_frame_attachment_tests {
    use crate::automation::{
        AutomationCommand, DevToolsHistoryTraversalDestination, DevToolsNavigationWait,
        FrontendProtocol,
    };
    use serde_json::{Value, json};

    use crate::conn::{CdpConnection, Cmd};

    use super::{
        DevToolsNavigationStartOptions, NavigationResultProjection, PageCommandTaskStep,
        PagePreparedChildFrameTreeEvent, build_cdp_navigate_command, build_cdp_reload_command,
        build_cdp_traverse_history_command, merge_child_frame_tree_attachments_into_events,
        start_devtools_page_command, update_navigation_result_payload_identity,
    };

    #[test]
    fn navigation_identity_update_uses_typed_protocol_not_payload_keys() {
        let mut bidi = NavigationResultProjection::WebDriverBidi(json!({
            "frameId": "payload-collision",
            "navigation": "old-navigation"
        }));
        update_navigation_result_payload_identity(&mut bidi, "FRAME-new", "LOADER-new");
        assert_eq!(bidi.payload()["frameId"], "payload-collision");
        assert_eq!(bidi.payload()["navigation"], "navigation-LOADER-new");
        assert!(bidi.payload().get("loaderId").is_none());

        let mut cdp = NavigationResultProjection::Cdp(json!({
            "frameId": "old-frame",
            "navigation": "payload-collision"
        }));
        update_navigation_result_payload_identity(&mut cdp, "FRAME-new", "LOADER-new");
        assert_eq!(cdp.payload()["frameId"], "FRAME-new");
        assert_eq!(cdp.payload()["loaderId"], "LOADER-new");
        assert_eq!(cdp.payload()["navigation"], "payload-collision");

        let mut classic = NavigationResultProjection::WebDriverClassic(json!({
            "frameId": "old-frame"
        }));
        update_navigation_result_payload_identity(&mut classic, "FRAME-new", "LOADER-new");
        assert_eq!(classic.payload()["frameId"], "FRAME-new");
        assert_eq!(classic.payload()["loaderId"], "LOADER-new");
        assert!(classic.payload().get("navigation").is_none());

        let mut cdp_reload = NavigationResultProjection::Cdp(json!({}));
        update_navigation_result_payload_identity(&mut cdp_reload, "FRAME-new", "LOADER-new");
        assert_eq!(cdp_reload.payload(), &json!({}));
    }

    #[test]
    fn cdp_navigate_builds_protocol_neutral_navigate_command() {
        let params = Value::Null;
        let cmd = Cmd::for_test(
            Some(11),
            "Page.navigate",
            &params,
            Some("SID-1"),
            r#"{"id":11,"method":"Page.navigate"}"#,
        );

        let command = build_cdp_navigate_command(
            &cmd,
            Some("TID-1"),
            "https://example.test/",
            Some("https://referrer.test/"),
        );

        assert_eq!(command.context.protocol, FrontendProtocol::Cdp);
        assert_eq!(
            command.context.session_id.as_ref().map(|id| id.as_str()),
            Some("SID-1")
        );
        assert_eq!(
            command.context.target_id.as_ref().map(|id| id.as_str()),
            Some("TID-1")
        );
        assert_eq!(command.context.browser_context_id, None);
        assert_eq!(command.url, "https://example.test/");
        assert_eq!(command.referrer.as_deref(), Some("https://referrer.test/"));
        assert_eq!(command.wait, DevToolsNavigationWait::DocumentInstalled);
    }

    #[test]
    fn devtools_page_entry_routes_navigate_command_to_navigation_owner() {
        let mut conn = CdpConnection::new();
        let params = Value::Null;
        let cmd = Cmd::for_test(
            Some(12),
            "Page.navigate",
            &params,
            Some("SID-2"),
            r#"{"id":12,"method":"Page.navigate"}"#,
        );
        let command =
            build_cdp_navigate_command(&cmd, Some("TID-2"), "not a valid navigation url", None);
        let owner = crate::conn::CommandOwnerScope::capture(&conn, cmd.session_id);

        let step = start_devtools_page_command(
            &mut conn,
            cmd.id,
            AutomationCommand::Navigate(command),
            DevToolsNavigationStartOptions {
                owner,
                result_projection: NavigationResultProjection::Cdp(json!({})),
                reloaded_after_crash_session_ids: Vec::new(),
                allow_background_navigation: true,
            },
        );

        let PageCommandTaskStep::Complete(plan) = step else {
            panic!("invalid Page.navigate should complete through the unified page entry");
        };
        let mut out = Vec::new();
        plan.emit_into(&mut out, cmd.id, cmd.session_id);
        assert_eq!(out[0]["id"], json!(12));
        assert_eq!(out[0]["error"]["message"], "Invalid navigation URL");
    }

    #[test]
    fn cdp_reload_builds_protocol_neutral_reload_command() {
        let params = json!({
            "ignoreCache": true,
            "scriptToEvaluateOnLoad": "globalThis.reloaded = true"
        });
        let cmd = Cmd::for_test(
            Some(13),
            "Page.reload",
            &params,
            Some("SID-3"),
            r#"{"id":13,"method":"Page.reload"}"#,
        );
        let params = cmd
            .get_params()
            .expect("reload params should parse")
            .expect("reload params should be present");

        let command = build_cdp_reload_command(&cmd, Some("TID-3"), params);

        assert_eq!(command.context.protocol, FrontendProtocol::Cdp);
        assert_eq!(
            command.context.session_id.as_ref().map(|id| id.as_str()),
            Some("SID-3")
        );
        assert_eq!(
            command.context.target_id.as_ref().map(|id| id.as_str()),
            Some("TID-3")
        );
        assert!(command.ignore_cache);
        assert_eq!(
            command.script_to_evaluate_on_load.as_deref(),
            Some("globalThis.reloaded = true")
        );
        assert_eq!(command.wait, DevToolsNavigationWait::DocumentInstalled);
    }

    #[test]
    fn devtools_page_entry_routes_reload_command_to_navigation_owner() {
        let mut conn = CdpConnection::new();
        let params = Value::Null;
        let cmd = Cmd::for_test(
            Some(14),
            "Page.reload",
            &params,
            Some("SID-4"),
            r#"{"id":14,"method":"Page.reload"}"#,
        );
        let command = build_cdp_reload_command(&cmd, Some("TID-4"), Default::default());
        let owner = crate::conn::CommandOwnerScope::capture(&conn, cmd.session_id);

        let step = start_devtools_page_command(
            &mut conn,
            cmd.id,
            AutomationCommand::Reload(command),
            DevToolsNavigationStartOptions {
                owner,
                result_projection: NavigationResultProjection::Cdp(json!({})),
                reloaded_after_crash_session_ids: Vec::new(),
                allow_background_navigation: true,
            },
        );

        let PageCommandTaskStep::Complete(plan) = step else {
            panic!("missing Page.reload target should complete through the unified page entry");
        };
        let mut out = Vec::new();
        plan.emit_into(&mut out, cmd.id, cmd.session_id);
        assert_eq!(out[0]["id"], json!(14));
        assert_eq!(out[0]["error"]["message"], "TargetNotLoaded");
    }

    #[test]
    fn cdp_history_traversal_builds_protocol_neutral_command() {
        let params = Value::Null;
        let cmd = Cmd::for_test(
            Some(15),
            "Page.navigateToHistoryEntry",
            &params,
            Some("SID-5"),
            r#"{"id":15,"method":"Page.navigateToHistoryEntry"}"#,
        );

        let command = build_cdp_traverse_history_command(
            &cmd,
            Some("TID-5"),
            7,
            "https://example.test/history".to_owned(),
        );

        assert_eq!(command.context.protocol, FrontendProtocol::Cdp);
        assert_eq!(
            command.context.session_id.as_ref().map(|id| id.as_str()),
            Some("SID-5")
        );
        assert_eq!(
            command.context.target_id.as_ref().map(|id| id.as_str()),
            Some("TID-5")
        );
        assert_eq!(
            command.destination,
            DevToolsHistoryTraversalDestination::Entry {
                entry_id: 7,
                url: "https://example.test/history".to_owned(),
            }
        );
        assert_eq!(command.wait, DevToolsNavigationWait::DocumentInstalled);
    }

    #[test]
    fn devtools_page_entry_routes_history_traversal_to_navigation_owner() {
        let mut conn = CdpConnection::new();
        let params = Value::Null;
        let cmd = Cmd::for_test(
            Some(16),
            "Page.navigateToHistoryEntry",
            &params,
            Some("SID-6"),
            r#"{"id":16,"method":"Page.navigateToHistoryEntry"}"#,
        );
        let command = build_cdp_traverse_history_command(
            &cmd,
            Some("TID-6"),
            9,
            "https://example.test/history".to_owned(),
        );
        let owner = crate::conn::CommandOwnerScope::capture(&conn, cmd.session_id);

        let step = start_devtools_page_command(
            &mut conn,
            cmd.id,
            AutomationCommand::TraverseHistory(command),
            DevToolsNavigationStartOptions {
                owner,
                result_projection: NavigationResultProjection::Cdp(json!({})),
                reloaded_after_crash_session_ids: Vec::new(),
                allow_background_navigation: true,
            },
        );

        let PageCommandTaskStep::Complete(plan) = step else {
            panic!(
                "missing Page.navigateToHistoryEntry target should complete through the unified page entry"
            );
        };
        let mut out = Vec::new();
        plan.emit_into(&mut out, cmd.id, cmd.session_id);
        assert_eq!(out[0]["id"], json!(16));
        assert_eq!(out[0]["error"]["message"], "TargetNotLoaded");
    }

    #[test]
    fn frame_tree_attachments_keep_existing_root_parent_reference() {
        let mut events = vec![PagePreparedChildFrameTreeEvent::Attached {
            frame_id: "outer".to_owned(),
            parent_frame_id: "root".to_owned(),
        }];
        merge_child_frame_tree_attachments_into_events(
            &mut events,
            vec![
                ("outer".to_owned(), "root".to_owned()),
                ("inner".to_owned(), "outer".to_owned()),
            ],
        );
        assert_eq!(
            events,
            vec![
                PagePreparedChildFrameTreeEvent::Attached {
                    frame_id: "outer".to_owned(),
                    parent_frame_id: "root".to_owned(),
                },
                PagePreparedChildFrameTreeEvent::Attached {
                    frame_id: "inner".to_owned(),
                    parent_frame_id: "outer".to_owned(),
                },
            ]
        );

        let mut events = vec![PagePreparedChildFrameTreeEvent::Attached {
            frame_id: "inner".to_owned(),
            parent_frame_id: "root".to_owned(),
        }];
        merge_child_frame_tree_attachments_into_events(
            &mut events,
            vec![("inner".to_owned(), "outer".to_owned())],
        );
        assert_eq!(
            events,
            vec![PagePreparedChildFrameTreeEvent::Attached {
                frame_id: "inner".to_owned(),
                parent_frame_id: "outer".to_owned(),
            }]
        );
    }
}
