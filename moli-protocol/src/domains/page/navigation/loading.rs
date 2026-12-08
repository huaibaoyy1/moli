#[cfg(test)]
fn merge_child_frame_tree_attachments_into_events(
    events: &mut Vec<PagePreparedChildFrameTreeEvent>,
    additional: Vec<(String, String)>,
) {
    for (frame_id, parent_frame_id) in additional {
        match events
            .iter_mut()
            .rev()
            .find(|event| prepared_child_frame_tree_event_frame_id(event) == frame_id)
        {
            Some(PagePreparedChildFrameTreeEvent::Attached {
                parent_frame_id: existing_parent_frame_id,
                ..
            }) => {
                *existing_parent_frame_id = parent_frame_id;
            }
            Some(PagePreparedChildFrameTreeEvent::Detached { .. }) | None => {
                events.push(PagePreparedChildFrameTreeEvent::Attached {
                    frame_id,
                    parent_frame_id,
                });
            }
        }
    }
}

fn emit_prepared_child_frame_document_open_prefix_for_session(
    conn: &mut CdpConnection,
    out: &mut Vec<BackgroundProtocolEvent>,
    session_id: Option<&str>,
    document: &mut PagePreparedChildFrameDocumentActivity,
) {
    let mut document_opened_events = std::mem::take(&mut document.document_opened_events);
    for tree_event in std::mem::take(&mut document.child_frame_tree_events) {
        if let PagePreparedChildFrameTreeEvent::Detached { frame_id } = &tree_event {
            let mut event_index = 0;
            while event_index < document_opened_events.len() {
                if document_opened_events[event_index].frame_id != *frame_id {
                    event_index += 1;
                    continue;
                }
                let event = document_opened_events.remove(event_index);
                emit_renderer_command_child_frame_document_opened_background_events_with_security(
                    conn,
                    out,
                    session_id,
                    event,
                    document.timestamp,
                    &document.security_origin,
                    &document.secure_context_type,
                );
            }
        }
        emit_prepared_child_frame_tree_background_events(conn, out, session_id, vec![tree_event]);
    }
    for event in document_opened_events {
        emit_renderer_command_child_frame_document_opened_background_events_with_security(
            conn,
            out,
            session_id,
            event,
            document.timestamp,
            &document.security_origin,
            &document.secure_context_type,
        );
    }
}

fn emit_renderer_command_child_frame_document_opened_background_events_with_security(
    conn: &CdpConnection,
    out: &mut Vec<BackgroundProtocolEvent>,
    owner_session_id: Option<&str>,
    event: ChildFrameDocumentOpenedSnapshot,
    timestamp: f64,
    parent_security_origin: &str,
    parent_secure_context_type: &str,
) {
    let (security_origin, secure_context_type) = child_frame_security_identity(
        &event.url,
        event.security_origin_inherited,
        event.security_origin_opaque,
        parent_security_origin,
        parent_secure_context_type,
    );
    for session_id in conn.subscribed_page_event_session_ids_for_session_owner(owner_session_id) {
        let lifecycle_enabled = conn
            .target_page_session_state_for_session(session_id.as_deref())
            .is_some_and(|state| state.page_lifecycle_events);
        emit_child_frame_document_opened_background_events(
            out,
            session_id.as_deref(),
            lifecycle_enabled,
            &event.frame_id,
            event.parent_frame_id.as_deref(),
            event.name.as_deref(),
            event.loader_id.as_deref().unwrap_or(LOADER_ID),
            &event.url,
            &security_origin,
            &secure_context_type,
            timestamp,
        );
    }
}

#[cfg(test)]
fn prepared_child_frame_tree_event_frame_id(event: &PagePreparedChildFrameTreeEvent) -> &str {
    match event {
        PagePreparedChildFrameTreeEvent::Attached { frame_id, .. }
        | PagePreparedChildFrameTreeEvent::Detached { frame_id } => frame_id,
    }
}

pub(crate) async fn emit_prepared_child_frame_activity(
    conn: &mut CdpConnection,
    out: &mut Vec<BackgroundProtocolEvent>,
    activity: PagePreparedChildFrameActivity,
    browser_initiated_frame_id: Option<&str>,
) {
    let binding_is_current =
        conn.target_root_document_protocol_attachment_identity_is_current(activity.binding());
    if !binding_is_current {
        return;
    }
    let session_id = activity.binding().session_id().map(str::to_owned);
    let (binding, mut document) = activity.into_parts();
    let root_document = binding.root_document();
    let mut activity_events = Vec::new();
    let timing_enabled = moli_trace::cdp_nav_timing_enabled();
    let timing_started = timing_enabled.then(std::time::Instant::now);
    let load_count = document.loads.len();
    let document_network_count = document.document_networks.len();
    let document_opened_count = document.document_opened_events.len();
    let frame_tree_event_count = document.child_frame_tree_events.len();
    let page_event_session_ids =
        conn.subscribed_page_event_session_ids_for_session_owner(session_id.as_deref());
    emit_prepared_child_frame_document_open_prefix_for_session(
        conn,
        &mut activity_events,
        session_id.as_deref(),
        &mut document,
    );
    if !conn.target_root_document_protocol_attachment_identity_is_current(&binding) {
        return;
    }
    if let Some(started) = timing_started {
        tracing::info!(
            target: "moli_cdp_nav_timing",
            stage = "child_frame_activity_opening_events_emitted",
            frame_tree_events = frame_tree_event_count,
            document_networks = document_network_count,
            document_opened = document_opened_count,
            loads = load_count,
            elapsed_ms = started.elapsed().as_millis(),
        );
    }
    for document_network in document.document_networks {
        network::emit_child_document_navigation_network_background_events(
            conn,
            &mut activity_events,
            session_id.as_deref(),
            &document_network.frame_id,
            &document_network.loader_id,
            &document_network.loader_id,
            document_network.timestamp,
            &document_network.snapshot,
        );
    }
    for load in document.loads {
        if load.document_open_replacement {
            for event_session_id in &page_event_session_ids {
                let lifecycle_enabled = conn
                    .target_page_session_state_for_session(event_session_id.as_deref())
                    .is_some_and(|state| state.page_lifecycle_events);
                emit_child_frame_document_open_completed_background_events(
                    &mut activity_events,
                    event_session_id.as_deref(),
                    lifecycle_enabled,
                    &load.navigation_commit.frame_id,
                    &load.navigation_commit.loader_id,
                    document.timestamp,
                );
            }
            continue;
        }
        let (security_origin, secure_context_type) = child_frame_security_identity(
            &load.navigation_commit.url,
            load.navigation_commit.security_origin_inherited,
            load.navigation_commit.security_origin_opaque,
            &document.security_origin,
            &document.secure_context_type,
        );
        let navigation_start_initiator =
            if browser_initiated_frame_id == Some(load.navigation_start.frame_id.as_str()) {
                NavigationStartInitiator::Browser
            } else {
                NavigationStartInitiator::RendererChildFrame
            };
        for event_session_id in &page_event_session_ids {
            emit_navigation_started_background_events(
                &mut activity_events,
                event_session_id.as_deref(),
                &load.navigation_start.frame_id,
                &load.navigation_start.loader_id,
                &load.navigation_start.url,
                navigation_start_initiator,
            );
        }
        if let Some(document_network) = load.document_network.as_ref() {
            network::emit_child_document_navigation_network_background_events(
                conn,
                &mut activity_events,
                session_id.as_deref(),
                &document_network.frame_id,
                &document_network.loader_id,
                &document_network.loader_id,
                document_network.timestamp,
                &document_network.snapshot,
            );
        }
        for event_session_id in &page_event_session_ids {
            emit_child_frame_navigation_commit(
                &mut activity_events,
                event_session_id.as_deref(),
                &load.navigation_commit.frame_id,
                load.navigation_commit.parent_frame_id.as_deref(),
                load.navigation_commit.name.as_deref(),
                &load.navigation_commit.loader_id,
                &load.navigation_commit.url,
                &security_origin,
                &secure_context_type,
            );
            let lifecycle_enabled = conn
                .target_page_session_state_for_session(event_session_id.as_deref())
                .is_some_and(|state| state.page_lifecycle_events);
            emit_child_frame_lifecycle_terminal(
                &mut activity_events,
                event_session_id.as_deref(),
                lifecycle_enabled,
                &load.lifecycle_terminal.frame_id,
                &load.lifecycle_terminal.loader_id,
                load.lifecycle_terminal.timestamp,
            );
        }
    }
    out.extend(
        activity_events
            .into_iter()
            .filter_map(|event| event.bind_to_root_document_route(conn, root_document)),
    );
    if let Some(started) = timing_started {
        tracing::info!(
            target: "moli_cdp_nav_timing",
            stage = "child_frame_activity_emitted",
            loads = load_count,
            elapsed_ms = started.elapsed().as_millis(),
        );
    }
}

pub(crate) fn emit_prepared_child_frame_tree_background_events(
    conn: &mut CdpConnection,
    out: &mut Vec<BackgroundProtocolEvent>,
    owner_session_id: Option<&str>,
    events: Vec<PagePreparedChildFrameTreeEvent>,
) {
    for event in events {
        match event {
            PagePreparedChildFrameTreeEvent::Attached {
                frame_id,
                parent_frame_id,
            } => {
                let is_new_attachment = conn
                    .with_target_owner_state_for_session_mut(owner_session_id, |owner_state| {
                        owner_state.insert_attached_child_frame_id(frame_id.clone())
                    })
                    .unwrap_or(false);
                if is_new_attachment {
                    for session_id in
                        conn.subscribed_page_event_session_ids_for_session_owner(owner_session_id)
                    {
                        out.push(BackgroundProtocolEvent::page_frame_attached(
                            session_id.as_deref(),
                            frame_id.clone(),
                            parent_frame_id.clone(),
                        ));
                    }
                }
            }
            PagePreparedChildFrameTreeEvent::Detached { frame_id } => {
                let was_attached = conn
                    .with_target_owner_state_for_session_mut(owner_session_id, |owner_state| {
                        owner_state.remove_attached_child_frame_id(&frame_id)
                    })
                    .unwrap_or(false);
                if was_attached {
                    for session_id in
                        conn.subscribed_page_event_session_ids_for_session_owner(owner_session_id)
                    {
                        out.push(BackgroundProtocolEvent::page_frame_detached(
                            session_id.as_deref(),
                            frame_id.clone(),
                        ));
                    }
                }
            }
        }
    }
}

pub(super) fn get_navigation_history_command_output_plan(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> CommandOutputPlan {
    let Some((current_index, entries)) =
        conn.target_session_owner_navigation_history_snapshot(cmd.session_id)
    else {
        return CommandOutputPlan::error(-31998, "BrowserContextNotLoaded");
    };
    let entries = entries
        .into_iter()
        .map(|entry| {
            json!({
                "id": entry.id,
                "url": entry.url,
                "userTypedURL": entry.user_typed_url,
                "title": entry.title,
                "transitionType": entry.transition_type,
            })
        })
        .collect::<Vec<_>>();
    CommandOutputPlan::result(json!({
            "currentIndex": current_index,
            "entries": entries,
    }))
}

pub(super) fn try_start_reset_navigation_history_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> PageCommandTaskStep {
    match conn.can_reset_navigation_history_for_session_owner(cmd.session_id) {
        Some(true) => {}
        Some(false) => {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(
                -32000,
                "History cannot be pruned",
            ));
        }
        None => {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(
                -32000,
                "NoDocumentLoaded",
            ));
        }
    }
    let pending = {
        let Some(page) = conn
            .runtime_session_owner_slot_mut(cmd.session_id)
            .ok()
            .and_then(|slot| slot.loaded_page_mut())
        else {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(
                -32000,
                "NoDocumentLoaded",
            ));
        };
        match page.start_reset_navigation_history() {
            Ok(pending) => pending,
            Err(error) => {
                return PageCommandTaskStep::Complete(CommandOutputPlan::error(
                    -32000,
                    error.to_string(),
                ));
            }
        }
    };
    PageCommandTaskStep::Pending(super::PendingPageCommandDispatch {
        command_id: cmd.id,
        owner_scope: crate::conn::CommandOwnerScope::capture(conn, cmd.session_id),
        kind: Box::new(super::PendingPageCommandKind::ResetNavigationHistory { pending }),
    })
}

pub(super) fn complete_reset_navigation_history_command(
    conn: &mut CdpConnection,
    owner: &CommandOwnerScope,
    completed: Result<CompletedPageCommand, String>,
) -> PageCommandTaskStep {
    let completion = match completed {
        Ok(completion) => completion,
        Err(message) => {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(-32000, message));
        }
    };
    let Some(page) = conn
        .runtime_session_owner_slot_mut_for_owner(owner)
        .ok()
        .and_then(|slot| slot.loaded_page_mut())
    else {
        return PageCommandTaskStep::Complete(CommandOutputPlan::error(-32000, "NoDocumentLoaded"));
    };
    match page.finish_reset_navigation_history(completion) {
        Ok(true) => {}
        Ok(false) => {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(
                -32000,
                "History cannot be pruned",
            ));
        }
        Err(error) => {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(
                -32000,
                error.to_string(),
            ));
        }
    }
    // The renderer publishes the prune before disposal callbacks run. Its
    // owner-action FIFO also preserves any history pushes from those callbacks.
    PageCommandTaskStep::Complete(CommandOutputPlan::success())
}

fn reloaded_after_crash_session_ids(
    conn: &CdpConnection,
    owner: &CommandOwnerScope,
) -> Vec<Option<String>> {
    if !conn
        .target_owner_state_for_owner(owner)
        .is_some_and(|owner_state| owner_state.target_crash_state.is_crashed())
    {
        return Vec::new();
    }
    conn.page_event_session_ids_for_owner(owner)
        .into_iter()
        .filter(|event_session_id| {
            conn.target_runtime_session_state_for_session(event_session_id.as_deref())
                .is_some_and(|state| state.inspector_target_crashed_delivered())
        })
        .collect()
}

fn clear_crash_state_after_navigation(
    conn: &mut CdpConnection,
    out: &mut Vec<BackgroundProtocolEvent>,
    owner: &CommandOwnerScope,
    reloaded_after_crash_session_ids: &[Option<String>],
) {
    let _ = conn.with_target_owner_state_for_owner_mut(owner, |owner_state| {
        owner_state.target_crash_state.clear();
    });
    for session_id in reloaded_after_crash_session_ids {
        out.push(inspector_target_reloaded_after_crash_event(
            session_id.as_deref(),
        ));
    }
}

fn clear_crash_state_after_navigation_into_plan(
    conn: &mut CdpConnection,
    plan: &mut CommandOutputPlan,
    owner: &CommandOwnerScope,
    reloaded_after_crash_session_ids: &[Option<String>],
) {
    let _ = conn.with_target_owner_state_for_owner_mut(owner, |owner_state| {
        owner_state.target_crash_state.clear();
    });
    for session_id in reloaded_after_crash_session_ids {
        plan.push_background_event(inspector_target_reloaded_after_crash_event(
            session_id.as_deref(),
        ));
    }
}

fn inspector_target_reloaded_after_crash_event(
    session_id: Option<&str>,
) -> BackgroundProtocolEvent {
    BackgroundProtocolEvent::inspector_target_reloaded_after_crash(session_id)
}

fn clear_crash_state_for_renderer_navigation(
    conn: &mut CdpConnection,
    mut start: NavigateCommandStart,
    owner: &CommandOwnerScope,
    reloaded_after_crash_session_ids: &[Option<String>],
) -> NavigateCommandStart {
    match &mut start {
        NavigateCommandStart::CompletePlan(_) => {}
        NavigateCommandStart::CompleteImmediate(plan) => {
            clear_crash_state_after_navigation_into_plan(
                conn,
                plan,
                owner,
                reloaded_after_crash_session_ids,
            )
        }
        NavigateCommandStart::PendingLoad(pending) => clear_crash_state_after_navigation(
            conn,
            &mut pending.prefix_events,
            owner,
            reloaded_after_crash_session_ids,
        ),
        NavigateCommandStart::PendingChildFrame(_) => {}
        NavigateCommandStart::PendingSameDocument(_) => {}
        NavigateCommandStart::PendingContinueWithoutRequestPause(pending) => {
            clear_crash_state_after_navigation(
                conn,
                &mut pending.prefix_events,
                owner,
                reloaded_after_crash_session_ids,
            )
        }
    }
    start
}

fn start_navigate_to_url_command_with_background_policy(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    owner: &CommandOwnerScope,
    url: &str,
    referrer: Option<&str>,
    result_projection: NavigationResultProjection,
    allow_background_navigation: bool,
    request_load_policy: NavigationRequestLoadPolicy,
    initiator: NavigationStartInitiator,
) -> NavigateCommandStart {
    start_navigate_to_url_command_with_background_policy_and_request(
        conn,
        command_id,
        owner,
        url,
        referrer,
        result_projection,
        "GET",
        None,
        Vec::new(),
        allow_background_navigation,
        request_load_policy,
        initiator,
        None,
        None,
        None,
        None,
    )
}

fn overlay_navigation_request_headers(
    base: &mut moli_fetch::RequestHeaders,
    overlay: moli_fetch::RequestHeaders,
) {
    base.overlay(overlay);
}

#[allow(clippy::too_many_arguments)]
fn start_navigate_to_url_command_with_background_policy_and_request(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    owner: &CommandOwnerScope,
    url: &str,
    referrer: Option<&str>,
    result_projection: NavigationResultProjection,
    request_method: &str,
    request_body: Option<Vec<u8>>,
    request_headers: Vec<(String, String)>,
    allow_background_navigation: bool,
    request_load_policy: NavigationRequestLoadPolicy,
    initiator: NavigationStartInitiator,
    web_mcp_invocation: Option<moli_page_types::RendererWebMcpNavigation>,
    document_response: Option<moli_core::page::RendererAuxiliaryDocumentResponse>,
    initial_document_environment: Option<moli_core::page::RendererCapturedDocumentEnvironment>,
    navigation_initiator: Option<moli_core::page::RendererNavigationInitiator>,
) -> NavigateCommandStart {
    let command_session_id = owner.session_id();
    let mut out = Vec::new();
    let timestamp = monotonic_timestamp_seconds();
    let mut fetch_request_stage = FetchRequestStage::Request;
    let Some(requested_url) = Url::parse(url).ok() else {
        return NavigateCommandStart::CompletePlan(CommandOutputPlan::error(
            -32000,
            "Invalid navigation URL",
        ));
    };
    if let Err(error) = route_navigation_url(&requested_url, LocalFileNavigationAccess::Denied) {
        return NavigateCommandStart::CompletePlan(CommandOutputPlan::error(
            -32000,
            error.to_string(),
        ));
    }
    let mut navigation_preflight = conn.prepare_navigation_request_for_owner(
        owner,
        &requested_url,
        referrer,
        url.starts_with("data:"),
    );
    let frame_id = navigation_preflight
        .as_ref()
        .map(|preflight| preflight.frame_id.clone())
        .or_else(|| {
            conn.target_owner_identity_for_owner(owner)
                .and_then(|(_, target_id)| target_id)
        })
        .unwrap_or_else(|| "FRAME-0".to_owned());
    let session_id = command_session_id.map(str::to_owned).or_else(|| {
        navigation_preflight
            .as_ref()
            .and_then(|preflight| preflight.session_id.clone())
    });
    let document_loader_id = navigation_preflight
        .as_ref()
        .map(|preflight| preflight.document_loader_id.clone())
        .unwrap_or_else(|| LOADER_ID.to_owned());
    let inherited_security_origin = navigation_preflight
        .as_ref()
        .map(|preflight| preflight.inherited_security_origin.clone())
        .unwrap_or_else(|| "null".to_owned());
    let inherited_secure_context_type = navigation_preflight
        .as_ref()
        .map(|preflight| preflight.inherited_secure_context_type.clone())
        .unwrap_or_else(|| "Secure".to_owned());
    let mut navigation_state = NavigationDispatchState {
        web_mcp_invocation,
        navigation_initiator,
        initial_document_environment,
        auxiliary_document_response: document_response,
        redirect_chain: Vec::new(),
        redirect_headers: None,
        navigate_id: command_id,
        owner: match owner.for_navigation_target(conn) {
            Some(owner) => owner,
            None => return NavigateCommandStart::CompletePlan(CommandOutputPlan::error(-31998, "TargetNotLoaded")),
        },
        result_projection,
        frame_id: frame_id.clone(),
        session_id: None,
        request_id: None,
        loader_id: document_loader_id.clone(),
        request_announced: false,
        requested_url: requested_url.clone(),
        request_method: request_method.to_owned(),
        request_body: request_body
            .as_deref()
            .map(|body| String::from_utf8_lossy(body).into_owned()),
        request_body_bytes: request_body,
        request_headers: moli_fetch::RequestHeaders::from_utf8(request_headers),
        request_load_policy,
        timestamp,
        source_document_security: NavigationSourceDocumentSecurityContext::new(
            inherited_security_origin,
            inherited_secure_context_type,
        ),
    };
    let mut pending_fetch_navigation = None;

    if let Some(preflight) = navigation_preflight.take() {
        navigation_state.session_id = session_id.clone();
        let mut preflight_headers = preflight.request_headers;
        overlay_navigation_request_headers(
            &mut preflight_headers,
            std::mem::take(&mut navigation_state.request_headers),
        );
        navigation_state.request_headers = preflight_headers;
        navigation_state.loader_id = preflight.document_loader_id.clone();
        update_navigation_result_payload_identity(
            &mut navigation_state.result_projection,
            &preflight.frame_id,
            &preflight.document_loader_id,
        );
        if let Some(loader_id) = preflight.document_request_id {
            navigation_state.request_id = Some(loader_id.clone());
        }
        if preflight.document_fetch_request_stage.is_some() || preflight.document_auth_required {
            let request_stage = preflight
                .document_fetch_request_stage
                .unwrap_or(FetchRequestStage::Response);
            fetch_request_stage = request_stage;
            let Some(fetch_request_id) = preflight.fetch_navigation_request_id else {
                return NavigateCommandStart::CompletePlan(CommandOutputPlan::error(
                    -31998,
                    "TargetNotLoaded",
                ));
            };
            pending_fetch_navigation = Some(PendingFetchNavigation {
                fetch_request_id,
                interception_session_id: preflight
                    .document_fetch_event_session_id
                    .or_else(|| session_id.clone()),
                document_navigation_token: None,
                navigation: navigation_state.clone(),
                request_cookie_report: None,
                intercept_response: preflight.document_fetch_response_stage_candidate,
                response_stage_url_match_policy: if preflight
                    .document_fetch_response_stage_candidate
                {
                    ResponseStageUrlMatchPolicy::MatchFinalUrl
                } else {
                    ResponseStageUrlMatchPolicy::AlreadyMatched
                },
                auth_required_blocked_intercepts: preflight
                    .document_auth_required_blocked_intercepts
                    .clone(),
            });
        }
    }

    let navigation_loader_id = navigation_state.loader_id.as_str();
    let document_navigation_token =
        conn.start_document_navigation_for_owner(owner, navigation_loader_id.to_owned());
    let Some(document_navigation_token) = document_navigation_token else {
        return NavigateCommandStart::CompletePlan(CommandOutputPlan::error(
            -31998,
            "TargetNotLoaded",
        ));
    };
    for superseded in
        conn.take_superseded_intercepted_document_navigations(owner, &document_navigation_token)
    {
        out.extend(superseded_intercepted_navigation_events(conn, &superseded));
    }
    if let Some(pending) = pending_fetch_navigation.as_mut() {
        pending.document_navigation_token = Some(document_navigation_token.clone());
    }
    if pending_fetch_navigation.is_some() {
        emit_navigation_started_for_session_owner(
            conn,
            &mut out,
            owner,
            &frame_id,
            navigation_loader_id,
            url,
            initiator,
        );
    } else if allow_background_navigation && conn.background_event_sender().is_some() {
        send_background_navigation_started(
            conn,
            document_navigation_token.clone(),
            owner,
            &frame_id,
            navigation_loader_id,
            url,
            initiator,
        );
    } else {
        emit_navigation_started_for_session_owner(
            conn,
            &mut out,
            owner,
            &frame_id,
            navigation_loader_id,
            url,
            initiator,
        );
    }

    if let Some(mut pending) = pending_fetch_navigation {
        if fetch_request_stage == FetchRequestStage::Request {
            pending.request_cookie_report = navigation_cookie_access_report_for_owner(
                conn,
                &pending.navigation.owner,
                &pending.navigation.requested_url,
                &pending.navigation.request_method,
                None,
                pending.navigation.request_load_policy,
                None,
            );
            if pending.navigation.request_id.is_some() {
                network::emit_fetch_navigation_initial_request_for_pause_background_events(
                    conn,
                    &mut out,
                    &pending.navigation,
                    pending.request_cookie_report.as_ref(),
                );
            }
            pending.navigation.request_announced = pending.navigation.request_id.is_some();
            let _ = conn.register_pending_fetch_navigation_request_for_owner(
                &pending.navigation.owner,
                pending.clone(),
            );
            out.push(fetch::request_paused_background_event(
                pending.interception_session_id.as_deref(),
                &pending,
            ));
            let mut output = CommandOutputBuffer::default();
            output.extend_background_events_after_messages(out);
            return NavigateCommandStart::CompleteImmediate(output.into_plan());
        }
        if pending.navigation.request_id.is_some() {
            pending.request_cookie_report = navigation_cookie_access_report_for_owner(
                conn,
                &pending.navigation.owner,
                &pending.navigation.requested_url,
                &pending.navigation.request_method,
                None,
                pending.navigation.request_load_policy,
                None,
            );
            network::emit_fetch_navigation_initial_request_for_pause_background_events(
                conn,
                &mut out,
                &pending.navigation,
                pending.request_cookie_report.as_ref(),
            );
        }
        pending.navigation.request_announced = pending.navigation.request_id.is_some();
        return NavigateCommandStart::PendingContinueWithoutRequestPause(Box::new(
            PendingContinueNavigationWithoutRequestPauseCommand {
                prefix_events: out,
                pending,
            },
        ));
    }

    if allow_background_navigation
        && let Some(sender) = conn.background_navigation_completion_sender_for_owner(owner)
    {
        let body_progress_source = if navigation_state.request_id.is_some() {
            let request_cookie_report = navigation_cookie_access_report_for_owner(
                conn,
                &navigation_state.owner,
                &navigation_state.requested_url,
                &navigation_state.request_method,
                None,
                navigation_state.request_load_policy,
                None,
            );
            network::start_observed_main_document_navigation_progress_background_events(
                conn,
                &mut out,
                &navigation_state,
                request_cookie_report.as_ref(),
            )
        } else {
            network::MainDocumentBodyProgressSource::default()
        };
        let mut completion_state = navigation_state;
        completion_state.request_announced = completion_state.request_id.is_some();
        let early_result = conn.background_event_sender().and_then(|sender| {
            completion_state.navigate_id.map(|navigate_id| {
                crate::conn::BackgroundNavigationEarlyResult::new(
                    sender,
                    navigate_id,
                    completion_state.owner.session_id().map(str::to_owned),
                    completion_state.result_projection.payload().clone(),
                )
            })
        });
        match conn.background_navigation_load_job_for_navigation(
            &document_navigation_token,
            &completion_state,
            body_progress_source,
            early_result,
        ) {
            Err(BackgroundNavigationClaimError::Stale) => {
                return NavigateCommandStart::CompletePlan(CommandOutputPlan::error(
                    -31998,
                    "NavigationRequestNotCurrent",
                ));
            }
            Err(BackgroundNavigationClaimError::AlreadyClaimed) => {
                // The original job owns both completion and the command reply.
            }
            Ok(job) => {
                tokio::task::spawn_local(async move {
                    let body_completion_sink =
                        crate::conn::BackgroundNavigationBodyCompletionSink::new(
                            sender.clone(),
                            document_navigation_token.clone(),
                            completion_state.clone(),
                        );
                    let (navigation, early_result_sent) = job.run(Some(body_completion_sink)).await;
                    if early_result_sent {
                        completion_state.navigate_id = None;
                    }
                    if moli_trace::cdp_nav_timing_enabled() {
                        tracing::info!(
                            target: "moli_cdp_nav_timing",
                            url = %completion_state.requested_url,
                            stage = "background_lifecycle_completion_send",
                        );
                    }
                    let _ = sender.send(BackgroundNavigationCompletion::new(
                        document_navigation_token,
                        completion_state,
                        navigation,
                    ));
                });
            }
        }
        let mut output = CommandOutputBuffer::default();
        output.extend_background_events_after_messages(out);
        return NavigateCommandStart::CompleteImmediate(output.into_plan());
    }

    let body_progress_source = if navigation_state.request_id.is_some() {
        let request_cookie_report = navigation_cookie_access_report_for_owner(
            conn,
            &navigation_state.owner,
            &navigation_state.requested_url,
            &navigation_state.request_method,
            None,
            navigation_state.request_load_policy,
            None,
        );
        network::start_observed_main_document_navigation_progress_background_events(
            conn,
            &mut out,
            &navigation_state,
            request_cookie_report.as_ref(),
        )
    } else {
        network::MainDocumentBodyProgressSource::default()
    };
    navigation_state.request_announced = navigation_state.request_id.is_some();
    let Some(job) = conn.navigation_load_job_for_navigation(
        &document_navigation_token,
        &navigation_state,
        body_progress_source,
        None,
    ) else {
        return NavigateCommandStart::CompletePlan(CommandOutputPlan::error(
            -31998,
            "NavigationRequestNotCurrent",
        ));
    };
    NavigateCommandStart::PendingLoad(Box::new(PendingNavigateLoadCommand {
        prefix_events: out,
        token: document_navigation_token,
        state: navigation_state,
        job,
    }))
}

