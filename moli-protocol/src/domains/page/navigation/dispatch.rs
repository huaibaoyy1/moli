pub(crate) fn navigation_cookie_access_report(
    conn: &CdpConnection,
    owner_session_id: Option<&str>,
    request_url: &Url,
    method: &str,
    previous_request_url: Option<&Url>,
    _request_load_policy: NavigationRequestLoadPolicy,
    initiator_url_override: Option<&Url>,
) -> Option<StoredCookieQueryReport> {
    let owner = CommandOwnerScope::capture(conn, owner_session_id);
    navigation_cookie_access_report_for_owner(
        conn,
        &owner,
        request_url,
        method,
        previous_request_url,
        _request_load_policy,
        initiator_url_override,
    )
}

#[allow(clippy::too_many_arguments)]
fn navigation_cookie_access_report_for_owner(
    conn: &CdpConnection,
    owner: &CommandOwnerScope,
    request_url: &Url,
    method: &str,
    previous_request_url: Option<&Url>,
    _request_load_policy: NavigationRequestLoadPolicy,
    initiator_url_override: Option<&Url>,
) -> Option<StoredCookieQueryReport> {
    // Once a navigation commits, the target identity and loaded page already point
    // at the destination document. Redirect diagnostics still need the
    // pre-commit initiator, so callers may override it with a snapshot taken
    // before mutating browser context state.
    let initiator_url = initiator_url_override
        .cloned()
        .or_else(|| conn.navigation_initiator_url_for_owner(owner));
    let request_context = network::navigation_cookie_request_context(
        request_url,
        method,
        previous_request_url,
        initiator_url.as_ref(),
    );
    navigation_cookie_access_report_for_context(conn, request_url, request_context)
}

fn navigation_cookie_access_report_for_context(
    conn: &CdpConnection,
    request_url: &Url,
    request_context: NetworkCookieRequestContext,
) -> Option<StoredCookieQueryReport> {
    let browser_context = conn.browser_context.as_ref()?;
    browser_context.observe_request_cookie_access_report(request_url, request_context)
}

pub(super) fn try_start_navigate_command_dispatch(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> PageCommandTaskStep {
    let params: NavigateParams = match cmd.get_params() {
        Ok(Some(p)) => p,
        _ => {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let owner = CommandOwnerScope::capture(conn, cmd.session_id);
    let reloaded_after_crash_session_ids = reloaded_after_crash_session_ids(conn, &owner);
    let frame_id = params
        .frame_id
        .as_ref()
        .map(|frame_id| frame_id.as_ref().to_owned())
        .or_else(|| {
            conn.target_owner_identity_for_session(cmd.session_id)
                .and_then(|(_, target_id)| target_id)
        })
        .unwrap_or_else(|| "FRAME-0".to_owned());
    let shared_command = build_cdp_navigate_command(
        cmd,
        Some(frame_id.as_str()),
        &params.url,
        params.referrer.as_deref(),
    );
    let result_payload = cdp_navigate_result_payload(
        None,
        Some(frame_id.as_str()),
        Some(LOADER_ID),
        &shared_command.url,
    );
    let result_projection =
        NavigationResultProjection::new(shared_command.context.protocol, result_payload);
    start_devtools_page_command(
        conn,
        cmd.id,
        AutomationCommand::Navigate(shared_command),
        DevToolsNavigationStartOptions {
            owner,
            result_projection,
            reloaded_after_crash_session_ids,
            allow_background_navigation: true,
        },
    )
}

fn build_cdp_navigate_command(
    cmd: &Cmd<'_>,
    target_id: Option<&str>,
    url: &str,
    referrer: Option<&str>,
) -> DevToolsNavigateCommand {
    DevToolsNavigateCommand {
        context: cmd.automation_context(target_id, Option::<&str>::None),
        url: url.to_owned(),
        referrer: referrer.map(str::to_owned),
        wait: DevToolsNavigationWait::DocumentInstalled,
    }
}

fn cdp_navigate_result_payload(
    navigation_id: Option<&str>,
    frame_id: Option<&str>,
    loader_id: Option<&str>,
    url: &str,
) -> Value {
    CommandOutputPlan::devtools_result_payload(AutomationResult::Navigate(DevToolsNavigateResult {
        navigation_id: navigation_id.map(Into::into),
        frame_id: frame_id.map(DevToolsFrameId::from),
        loader_id: loader_id.map(DevToolsLoaderId::from),
        url: url.to_owned(),
        error_text: None,
        is_download: None,
    }))
}

fn webdriver_bidi_navigate_result_payload(loader_id: Option<&str>, url: &str) -> Value {
    json!({
        "navigation": loader_id
            .map(webdriver_bidi_navigation_id_from_loader_id)
            .map(|navigation_id| Value::String(navigation_id.into_string()))
            .unwrap_or(Value::Null),
        "url": url,
    })
}

fn protocol_neutral_navigate_result_payload(
    protocol: FrontendProtocol,
    frame_id: Option<&str>,
    loader_id: Option<&str>,
    url: &str,
) -> Value {
    if protocol == FrontendProtocol::WebDriverBidi {
        webdriver_bidi_navigate_result_payload(loader_id, url)
    } else {
        cdp_navigate_result_payload(None, frame_id, loader_id, url)
    }
}

fn update_navigation_result_payload_identity(
    result_projection: &mut NavigationResultProjection,
    frame_id: &str,
    loader_id: &str,
) {
    let protocol = result_projection.protocol();
    let Some(payload) = result_projection.payload_mut().as_object_mut() else {
        return;
    };
    match protocol {
        FrontendProtocol::Cdp | FrontendProtocol::WebDriverClassic => {
            if payload.contains_key("frameId") {
                payload.insert("frameId".to_owned(), json!(frame_id));
                payload.insert("loaderId".to_owned(), json!(loader_id));
            }
        }
        FrontendProtocol::WebDriverBidi => {
            if payload.contains_key("navigation") {
                payload.insert(
                    "navigation".to_owned(),
                    json!(webdriver_bidi_navigation_id_from_loader_id(loader_id).into_string()),
                );
            }
        }
    }
}

struct DevToolsNavigationStartOptions {
    owner: CommandOwnerScope,
    result_projection: NavigationResultProjection,
    reloaded_after_crash_session_ids: Vec<Option<String>>,
    allow_background_navigation: bool,
}

fn start_devtools_page_command(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    command: AutomationCommand,
    options: DevToolsNavigationStartOptions,
) -> PageCommandTaskStep {
    match command {
        AutomationCommand::Navigate(command) => {
            let start = start_devtools_navigate_command(
                conn,
                command_id,
                &options.owner,
                &command,
                options.result_projection,
                options.allow_background_navigation,
            );
            finish_started_navigation_command_for_parts(
                conn,
                command_id,
                options.owner,
                start,
                &options.reloaded_after_crash_session_ids,
            )
        }
        AutomationCommand::Reload(command) => {
            start_devtools_reload_command(conn, command_id, &command, options)
        }
        AutomationCommand::TraverseHistory(command) => {
            start_devtools_traverse_history_command(conn, command_id, &command, options)
        }
        _ => PageCommandTaskStep::Complete(CommandOutputPlan::error(
            -32000,
            "UnsupportedDevToolsCommand",
        )),
    }
}

pub(crate) async fn execute_devtools_navigation_command_async_with_protocol_events(
    conn: &mut CdpConnection,
    command: AutomationCommand,
    background_command_id: Option<u64>,
) -> (
    Result<AutomationResult, DevToolsError>,
    Vec<crate::conn::BackgroundProtocolEvent>,
    Option<moli_core::RendererOutputFence>,
) {
    let wait = devtools_navigation_wait(&command);
    let route = match devtools_navigation_target_route(conn, &command) {
        Ok(route) => route,
        Err(error) => return (Err(error), Vec::new(), None),
    };
    let (mut step, mut direct_result) = start_protocol_neutral_navigation_command(
        conn,
        route.clone(),
        command,
        background_command_id,
    );
    let mut command_context = crate::conn::CommandDispatchContext::default();
    loop {
        match step {
            PageCommandTaskStep::Complete(plan) => {
                let (status, events) = plan.into_command_status_and_background_events();
                if let Some(Err(error)) = status {
                    direct_result = Err(error);
                }
                if wait == DevToolsNavigationWait::None
                    && let Ok(direct_result) = direct_result.as_mut()
                {
                    fill_navigation_id_from_current_loader_for_route(conn, &route, direct_result);
                }
                let mut ordered_events = command_context.take_protocol_events_before_events(events);
                ordered_events.extend(command_context.take_post_response_events());
                return (
                    direct_result.map(DirectNavigationResult::into_result),
                    ordered_events,
                    command_context.take_renderer_output_predecessor(),
                );
            }
            PageCommandTaskStep::Pending(pending) => {
                let completed = pending.wait().await;
                if let Ok(result) = direct_result.as_mut()
                    && let Err(error) =
                        direct_navigation_result_from_completed(conn, &completed, result)
                {
                    direct_result = Err(error);
                }
                step = super::complete_pending_page_command(conn, completed, &mut command_context)
                    .await;
            }
        }
    }
}

pub(crate) fn execute_devtools_get_navigation_history_command(
    conn: &mut CdpConnection,
    command: DevToolsGetNavigationHistoryCommand,
) -> Result<AutomationResult, DevToolsError> {
    let target_id = command
        .context
        .target_id
        .as_ref()
        .ok_or_else(|| DevToolsError::new(DevToolsErrorKind::NoSuchTarget, "NoSuchTarget"))?;
    let route = conn
        .target_session_route_for_target_id(target_id.as_str())
        .ok_or_else(|| DevToolsError::new(DevToolsErrorKind::NoSuchTarget, "NoSuchTarget"))?;
    let owner = CommandOwnerScope::for_route(route);
    let snapshot = conn.target_session_owner_navigation_history_snapshot_for_owner(&owner);
    let Some((current_index, entries)) = snapshot else {
        return Err(DevToolsError::new(
            DevToolsErrorKind::NoSuchTarget,
            "NoSuchTarget",
        ));
    };
    Ok(AutomationResult::GetNavigationHistory(
        DevToolsGetNavigationHistoryResult {
            current_index,
            entries: entries
                .into_iter()
                .map(|entry| DevToolsNavigationHistoryEntry {
                    id: entry.id,
                    url: entry.url,
                    user_typed_url: entry.user_typed_url,
                    title: entry.title,
                    transition_type: entry.transition_type,
                })
                .collect(),
        },
    ))
}

fn devtools_navigation_target_route(
    conn: &CdpConnection,
    command: &AutomationCommand,
) -> Result<CdpSessionRoute, DevToolsError> {
    let target_id = match command {
        AutomationCommand::Navigate(command) => command.context.target_id.as_ref(),
        AutomationCommand::Reload(command) => command.context.target_id.as_ref(),
        AutomationCommand::TraverseHistory(command) => command.context.target_id.as_ref(),
        _ => None,
    }
    .ok_or_else(|| DevToolsError::new(DevToolsErrorKind::NoSuchTarget, "NoSuchTarget"))?;
    if let Some(route) = conn.target_session_route_for_target_id(target_id.as_str()) {
        return Ok(route);
    }
    if matches!(command, AutomationCommand::Navigate(_))
        && let Some(route) = conn.target_session_route_for_child_frame_id(target_id.as_str())
    {
        return Ok(route);
    }
    if matches!(command, AutomationCommand::TraverseHistory(_))
        && conn.has_attached_child_frame_id(target_id.as_str())
    {
        return Err(DevToolsError::new(
            DevToolsErrorKind::InvalidArgument,
            "ChildFrameContextNotSupportedForTraverseHistory",
        ));
    }
    Err(DevToolsError::new(
        DevToolsErrorKind::NoSuchTarget,
        "NoSuchTarget",
    ))
}

fn start_protocol_neutral_navigation_command(
    conn: &mut CdpConnection,
    route: CdpSessionRoute,
    command: AutomationCommand,
    background_command_id: Option<u64>,
) -> (
    PageCommandTaskStep,
    Result<DirectNavigationResult, DevToolsError>,
) {
    let wait = devtools_navigation_wait(&command);
    let result_url = match &command {
        AutomationCommand::Navigate(command) => command.url.clone(),
        AutomationCommand::Reload(_) => {
            let owner = CommandOwnerScope::for_route(route.clone());
            match conn.runtime_session_owner_target_url_for_owner(&owner) {
                Some(url) => url,
                None => {
                    let error =
                        DevToolsError::new(DevToolsErrorKind::NoSuchTarget, "TargetNotLoaded");
                    return (
                        PageCommandTaskStep::Complete(CommandOutputPlan::from_devtools_error(
                            error.clone(),
                        )),
                        Err(error),
                    );
                }
            }
        }
        AutomationCommand::TraverseHistory(_) => String::new(),
        _ => String::new(),
    };
    let result_kind = DevToolsNavigationCommandResultKind::Navigate;
    let mut direct_result = match &command {
        AutomationCommand::Navigate(command) => {
            let loader_id = if child_frame_navigation_target_id(conn, command).is_some() {
                None
            } else {
                Some(LOADER_ID)
            };
            DirectNavigationResult::navigate(
                command.context.protocol,
                command
                    .context
                    .target_id
                    .as_ref()
                    .map(|target_id| target_id.as_str()),
                loader_id,
                command.url.clone(),
            )
        }
        AutomationCommand::Reload(command) => DirectNavigationResult::navigate(
            command.context.protocol,
            None,
            Some(LOADER_ID),
            result_url.clone(),
        ),
        AutomationCommand::TraverseHistory(command) => {
            DirectNavigationResult::traverse_history(command.context.protocol, false)
        }
        _ => DirectNavigationResult {
            protocol: FrontendProtocol::Cdp,
            result_kind,
            url: result_url.clone(),
            frame_id: None,
            loader_id: None,
            navigation_id: None,
            error_text: None,
            is_download: None,
        },
    };
    let command_owner = CommandOwnerScope::for_route(route.clone());
    let reloaded_after_crash_session_ids = reloaded_after_crash_session_ids(conn, &command_owner);
    let step = match command {
        AutomationCommand::Navigate(command) => {
            if Url::parse(&command.url).is_err() {
                let error =
                    DevToolsError::new(DevToolsErrorKind::Internal, "Invalid navigation URL");
                return (
                    PageCommandTaskStep::Complete(CommandOutputPlan::from_devtools_error(
                        error.clone(),
                    )),
                    Err(error),
                );
            }
            let frame_id = command
                .context
                .target_id
                .as_ref()
                .map(|target_id| target_id.as_str());
            let result_payload = protocol_neutral_navigate_result_payload(
                command.context.protocol,
                frame_id,
                Some(LOADER_ID),
                &command.url,
            );
            let result_projection =
                NavigationResultProjection::new(command.context.protocol, result_payload);
            start_devtools_page_command(
                conn,
                background_command_id,
                AutomationCommand::Navigate(command),
                DevToolsNavigationStartOptions {
                    owner: command_owner.clone(),
                    result_projection,
                    reloaded_after_crash_session_ids,
                    allow_background_navigation: wait == DevToolsNavigationWait::None,
                },
            )
        }
        AutomationCommand::Reload(mut command) => {
            let result_payload = protocol_neutral_navigate_result_payload(
                command.context.protocol,
                None,
                Some(LOADER_ID),
                &result_url,
            );
            let result_projection =
                NavigationResultProjection::new(command.context.protocol, result_payload);
            command.context.session_id = None;
            start_devtools_page_command(
                conn,
                background_command_id,
                AutomationCommand::Reload(command),
                DevToolsNavigationStartOptions {
                    owner: command_owner.clone(),
                    result_projection,
                    reloaded_after_crash_session_ids,
                    allow_background_navigation: wait == DevToolsNavigationWait::None,
                },
            )
        }
        AutomationCommand::TraverseHistory(mut command) => {
            let result_protocol = command.context.protocol;
            command.context.session_id = None;
            match resolve_devtools_history_traversal_destination(
                conn,
                &command_owner,
                &command.destination,
            ) {
                Ok(ResolvedDevToolsHistoryTraversal::Noop) => {
                    return (
                        PageCommandTaskStep::Complete(CommandOutputPlan::from_devtools_result(
                            AutomationResult::Empty,
                        )),
                        Ok(DirectNavigationResult::empty()),
                    );
                }
                Ok(ResolvedDevToolsHistoryTraversal::Entry {
                    entry_id,
                    url,
                    same_document_delta,
                }) => {
                    direct_result
                        .set_history_traversal_same_document(same_document_delta.is_some());
                    direct_result.set_url(url.clone());
                    command.destination =
                        DevToolsHistoryTraversalDestination::Entry { entry_id, url };
                }
                Err(error) => {
                    return (
                        PageCommandTaskStep::Complete(CommandOutputPlan::from_devtools_error(
                            error.clone(),
                        )),
                        Err(error),
                    );
                }
            }
            start_devtools_page_command(
                conn,
                background_command_id,
                AutomationCommand::TraverseHistory(command),
                DevToolsNavigationStartOptions {
                    owner: command_owner,
                    result_projection: NavigationResultProjection::new(result_protocol, json!({})),
                    reloaded_after_crash_session_ids,
                    allow_background_navigation: wait == DevToolsNavigationWait::None,
                },
            )
        }
        _ => {
            let error =
                DevToolsError::new(DevToolsErrorKind::Unsupported, "UnsupportedDevToolsCommand");
            return (
                PageCommandTaskStep::Complete(CommandOutputPlan::from_devtools_error(
                    error.clone(),
                )),
                Err(error),
            );
        }
    };
    (step, Ok(direct_result))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DevToolsNavigationCommandResultKind {
    Navigate,
    Empty,
    TraverseHistory { same_document: bool },
}

fn devtools_navigation_wait(command: &AutomationCommand) -> DevToolsNavigationWait {
    match command {
        AutomationCommand::Navigate(command) => command.wait,
        AutomationCommand::Reload(command) => command.wait,
        AutomationCommand::TraverseHistory(command) => command.wait,
        _ => DevToolsNavigationWait::Load,
    }
}

fn direct_navigation_result_from_completed(
    conn: &CdpConnection,
    completed: &super::CompletedPageCommandDispatch,
    result: &mut DirectNavigationResult,
) -> Result<(), DevToolsError> {
    match completed.kind.as_ref() {
        super::CompletedPageCommandKind::Navigate(completed) => {
            direct_navigation_result_from_completed_load(conn, completed, result)
        }
        super::CompletedPageCommandKind::ChildFrameNavigate(completed) => {
            direct_navigation_result_from_completed_child_frame(completed, result)
        }
        super::CompletedPageCommandKind::SameDocumentNavigate(completed) => {
            direct_navigation_result_from_completed_same_document(completed, result)
        }
        super::CompletedPageCommandKind::ContinueNavigationWithoutRequestPause(completed) => {
            direct_navigation_result_from_fetch_continuation(completed, result)
        }
        super::CompletedPageCommandKind::TraverseSameDocumentHistory(completed) => {
            direct_navigation_result_from_completed_same_document_traversal(completed, result)
        }
        _ => Ok(()),
    }
}

fn direct_navigation_result_from_completed_same_document(
    completed: &CompletedSameDocumentNavigateCommand,
    result: &mut DirectNavigationResult,
) -> Result<(), DevToolsError> {
    if let Err(message) = &completed.completed {
        return Err(DevToolsError::new(
            DevToolsErrorKind::Internal,
            message.clone(),
        ));
    }
    result.loader_id = None;
    result.navigation_id = None;
    Ok(())
}

fn direct_navigation_result_from_completed_same_document_traversal(
    completed: &CompletedSameDocumentHistoryTraversalCommand,
    result: &mut DirectNavigationResult,
) -> Result<(), DevToolsError> {
    match &completed.completed {
        Ok(completion) => {
            if completion.bool_reply_value() == Some(false) {
                result.set_history_traversal_same_document(false);
            }
            Ok(())
        }
        Err(message) => Err(DevToolsError::new(
            DevToolsErrorKind::Internal,
            message.clone(),
        )),
    }
}

fn direct_navigation_result_from_completed_load(
    conn: &CdpConnection,
    completed: &CompletedNavigateLoadCommand,
    result: &mut DirectNavigationResult,
) -> Result<(), DevToolsError> {
    if !conn.accepts_pending_document_navigation_for_owner(&completed.state.owner, &completed.token)
    {
        if superseded_cdp_page_navigate_payload(&completed.state).is_some() {
            result.set_cdp_navigation_aborted(&completed.state.frame_id);
            return Ok(());
        }
        return Err(DevToolsError::new(
            DevToolsErrorKind::Internal,
            "Navigation aborted",
        ));
    }
    match &completed.navigation {
        Ok(navigation) => {
            result.set_navigation_identity(&completed.state.frame_id, &completed.state.loader_id);
            if result.protocol != FrontendProtocol::WebDriverBidi
                && matches!(navigation, NavigationLoadOutcome::Download(_))
            {
                result.loader_id = None;
            }
            Ok(())
        }
        Err(message) => Err(DevToolsError::new(
            DevToolsErrorKind::Internal,
            format!("{message:#}"),
        )),
    }
}

fn direct_navigation_result_from_completed_child_frame(
    completed: &CompletedChildFrameNavigateCommand,
    result: &mut DirectNavigationResult,
) -> Result<(), DevToolsError> {
    if let Err(message) = &completed.completed {
        return Err(DevToolsError::new(
            DevToolsErrorKind::Internal,
            message.clone(),
        ));
    }
    result.set_url(completed.url.clone());
    Ok(())
}

fn direct_navigation_result_from_fetch_continuation(
    completed: &CompletedContinueNavigationWithoutRequestPauseCommand,
    result: &mut DirectNavigationResult,
) -> Result<(), DevToolsError> {
    if completed.pending.document_navigation_token.is_none() {
        if superseded_cdp_page_navigate_payload(&completed.pending.navigation).is_some() {
            result.set_cdp_navigation_aborted(&completed.pending.navigation.frame_id);
            return Ok(());
        }
        return Err(DevToolsError::new(
            DevToolsErrorKind::Internal,
            "Navigation aborted",
        ));
    }
    let state = &completed.pending.navigation;
    if !result.url.is_empty() {
        result.set_navigation_identity(&state.frame_id, &state.loader_id);
    }
    Ok(())
}

fn superseded_cdp_page_navigate_payload(state: &NavigationDispatchState) -> Option<Value> {
    if state.result_projection.protocol() != FrontendProtocol::Cdp {
        return None;
    }
    let mut result = state.result_projection.payload().clone();
    let payload = result.as_object_mut()?;
    if !payload.contains_key("frameId") {
        return None;
    }
    payload.insert("frameId".to_owned(), json!(state.frame_id));
    payload.remove("loaderId");
    payload.insert("errorText".to_owned(), json!(NET_ERR_ABORTED_ERROR_TEXT));
    payload.insert("isDownload".to_owned(), json!(false));
    Some(result)
}

pub(crate) fn push_superseded_navigation_result(
    out: &mut CommandOutputBuffer,
    state: &NavigationDispatchState,
) {
    if state.navigate_id.is_none() {
        return;
    }
    if let Some(result) = superseded_cdp_page_navigate_payload(state) {
        out.push_result_after_messages(result);
    } else {
        out.push_error_after_messages(-32000, "Navigation aborted");
    }
}

pub(crate) fn superseded_intercepted_navigation_events(
    conn: &mut CdpConnection,
    state: &NavigationDispatchState,
) -> Vec<BackgroundProtocolEvent> {
    let mut events = Vec::new();
    let mut progress =
        network::failed_navigation_progress_gate(conn, state, NET_ERR_ABORTED_ERROR_TEXT);
    network::MainDocumentProgressBackgroundEventBarrier::drain_until_body_finished_visible(
        &mut events,
        &mut progress,
    );
    network::record_failed_main_document_response_body(
        conn,
        state,
        NET_ERR_ABORTED_ERROR_TEXT.to_owned(),
    );
    let mut output = CommandOutputBuffer::default();
    push_superseded_navigation_result(&mut output, state);
    events.extend(
        output
            .into_plan()
            .into_background_events(state.navigate_id, state.owner.session_id()),
    );
    events
}

fn fill_navigation_id_from_current_loader_for_route(
    conn: &mut CdpConnection,
    route: &CdpSessionRoute,
    result: &mut DirectNavigationResult,
) {
    if result.navigation_id.is_some() {
        return;
    }
    let owner = CommandOwnerScope::for_route(route.clone());
    let loader_id = conn.current_document_loader_id_for_owner(&owner);
    result.ensure_navigation_id_from_loader(loader_id);
}

fn start_devtools_navigate_command(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    owner: &CommandOwnerScope,
    command: &DevToolsNavigateCommand,
    result_projection: NavigationResultProjection,
    allow_background_navigation: bool,
) -> NavigateCommandStart {
    if let Some(frame_id) = child_frame_navigation_target_id(conn, command) {
        return start_child_frame_navigate_command(
            conn,
            command_id,
            owner,
            frame_id,
            command.url.as_str(),
            command.wait,
            protocol_neutral_navigate_result_payload(
                command.context.protocol,
                Some(frame_id),
                None,
                &command.url,
            ),
        );
    }
    if session_owner_navigation_is_same_document_fragment(conn, owner, command.url.as_str()) {
        return start_top_level_same_document_navigate_command(conn, owner, command);
    }
    conn.mark_next_browser_navigation_from_initial_document_for_owner(owner);
    start_navigate_to_url_command_with_background_policy(
        conn,
        command_id,
        owner,
        &command.url,
        command.referrer.as_deref(),
        result_projection,
        allow_background_navigation,
        NavigationRequestLoadPolicy::BrowserInitiated,
        NavigationStartInitiator::Browser,
    )
}

fn session_owner_navigation_is_same_document_fragment(
    conn: &CdpConnection,
    owner: &CommandOwnerScope,
    target: &str,
) -> bool {
    let Some(current) = conn.runtime_session_owner_target_url_for_owner(owner) else {
        return false;
    };
    let (Ok(mut current), Ok(mut target)) = (Url::parse(&current), Url::parse(target)) else {
        return false;
    };
    // Chromium treats an exact repeat of a fragment-free URL as a new
    // document navigation. Removing or changing a fragment is same-document,
    // including a repeat of the exact same fragment URL.
    if current.fragment().is_none() && target.fragment().is_none() {
        return false;
    }
    current.set_fragment(None);
    target.set_fragment(None);
    current == target
}

fn start_top_level_same_document_navigate_command(
    conn: &mut CdpConnection,
    owner: &CommandOwnerScope,
    command: &DevToolsNavigateCommand,
) -> NavigateCommandStart {
    let result_payload = protocol_neutral_navigate_result_payload(
        command.context.protocol,
        command
            .context
            .target_id
            .as_ref()
            .map(|target| target.as_str()),
        None,
        &command.url,
    );
    start_top_level_same_document_navigate(conn, owner, command.url.clone(), result_payload, false)
}

fn start_top_level_same_document_navigate(
    conn: &mut CdpConnection,
    owner: &CommandOwnerScope,
    url: String,
    result_payload: Value,
    replace_current: bool,
) -> NavigateCommandStart {
    let Some(page) = conn
        .runtime_session_owner_slot_mut_for_owner(owner)
        .ok()
        .and_then(|slot| slot.loaded_page_mut())
    else {
        return NavigateCommandStart::CompletePlan(CommandOutputPlan::error(
            -32000,
            "NoDocumentLoaded",
        ));
    };
    match page
        .start_top_level_same_document_navigation_with_history_replacement(url, replace_current)
    {
        Ok(pending) => NavigateCommandStart::PendingSameDocument(Box::new(
            PendingSameDocumentNavigateCommand {
                pending,
                result_payload,
            },
        )),
        Err(error) => {
            NavigateCommandStart::CompletePlan(CommandOutputPlan::error(-32000, error.to_string()))
        }
    }
}

fn child_frame_navigation_target_id<'a>(
    conn: &CdpConnection,
    command: &'a DevToolsNavigateCommand,
) -> Option<&'a str> {
    let target_id = command.context.target_id.as_ref()?.as_str();
    if conn.target_session_route_for_target_id(target_id).is_some() {
        return None;
    }
    conn.has_attached_child_frame_id(target_id)
        .then_some(target_id)
}

fn start_child_frame_navigate_command(
    conn: &mut CdpConnection,
    _command_id: Option<u64>,
    owner: &CommandOwnerScope,
    frame_id: &str,
    url: &str,
    wait: DevToolsNavigationWait,
    result_payload: Value,
) -> NavigateCommandStart {
    let Some(source_document) = conn.target_root_document_lifecycle_identity_for_owner(owner)
    else {
        return NavigateCommandStart::CompletePlan(CommandOutputPlan::error(
            -32000,
            "NoDocumentLoaded",
        ));
    };
    let Some(activity_binding) =
        conn.target_root_document_protocol_attachment_identity_for_owner(owner, source_document)
    else {
        return NavigateCommandStart::CompletePlan(CommandOutputPlan::error(
            -32000,
            "NoDocumentLoaded",
        ));
    };
    let Some(page) = conn
        .runtime_session_owner_slot_mut_for_owner(owner)
        .ok()
        .and_then(|slot| slot.loaded_page_mut())
    else {
        return NavigateCommandStart::CompletePlan(CommandOutputPlan::error(
            -32000,
            "NoDocumentLoaded",
        ));
    };
    match page.start_child_frame_navigation_to_url(frame_id, url) {
        Ok(pending) => {
            NavigateCommandStart::PendingChildFrame(Box::new(PendingChildFrameNavigateCommand {
                prefix_events: Vec::new(),
                pending,
                activity_binding,
                url: url.to_owned(),
                wait,
                result_payload,
            }))
        }
        Err(error) => {
            NavigateCommandStart::CompletePlan(CommandOutputPlan::error(-32000, error.to_string()))
        }
    }
}

pub(super) fn try_start_reload_command_dispatch(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> PageCommandTaskStep {
    let params = match cmd.get_params::<ReloadParams>() {
        Ok(Some(params)) => params,
        Ok(None) => ReloadParams::default(),
        Err(_) => {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };

    let Some((_, target_id)) = conn.target_owner_identity_for_session(cmd.session_id) else {
        return PageCommandTaskStep::Complete(CommandOutputPlan::error(
            -31998,
            super::missing_page_target_error_message(conn, cmd.session_id),
        ));
    };
    let Some(target_id) = target_id else {
        return PageCommandTaskStep::Complete(CommandOutputPlan::error(-31998, "TargetNotLoaded"));
    };
    let owner = CommandOwnerScope::capture(conn, cmd.session_id);
    let reloaded_after_crash_session_ids = reloaded_after_crash_session_ids(conn, &owner);
    let shared_command = build_cdp_reload_command(cmd, Some(target_id.as_str()), params);
    let result_projection =
        NavigationResultProjection::new(shared_command.context.protocol, json!({}));
    start_devtools_page_command(
        conn,
        cmd.id,
        AutomationCommand::Reload(shared_command),
        DevToolsNavigationStartOptions {
            owner,
            result_projection,
            reloaded_after_crash_session_ids,
            allow_background_navigation: true,
        },
    )
}

fn build_cdp_reload_command(
    cmd: &Cmd<'_>,
    target_id: Option<&str>,
    params: ReloadParams,
) -> DevToolsReloadCommand {
    DevToolsReloadCommand {
        context: cmd.automation_context(target_id, Option::<&str>::None),
        ignore_cache: params.ignore_cache.unwrap_or(false),
        script_to_evaluate_on_load: params.script_to_evaluate_on_load,
        wait: DevToolsNavigationWait::DocumentInstalled,
    }
}

fn start_devtools_reload_command(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    _command: &DevToolsReloadCommand,
    options: DevToolsNavigationStartOptions,
) -> PageCommandTaskStep {
    let owner = options.owner;
    let Some(url) = conn.runtime_session_owner_target_url_for_owner(&owner) else {
        return PageCommandTaskStep::Complete(CommandOutputPlan::error(-31998, "TargetNotLoaded"));
    };
    if conn
        .mark_next_navigation_history_replace_current_for_owner(&owner)
        .is_none()
    {
        return PageCommandTaskStep::Complete(CommandOutputPlan::error(-31998, "TargetNotLoaded"));
    }
    let start = start_navigate_to_url_command_with_background_policy(
        conn,
        command_id,
        &owner,
        url.as_str(),
        None,
        options.result_projection,
        options.allow_background_navigation,
        NavigationRequestLoadPolicy::Reload,
        NavigationStartInitiator::Browser,
    );
    finish_started_navigation_command_for_parts(
        conn,
        command_id,
        owner,
        start,
        &options.reloaded_after_crash_session_ids,
    )
}

pub(super) fn try_start_navigate_to_history_entry_command_dispatch(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> PageCommandTaskStep {
    let params: NavigateToHistoryEntryParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let Ok(entry_id) = i32::try_from(params.entry_id) else {
        return PageCommandTaskStep::Complete(CommandOutputPlan::error(-32602, "InvalidParams"));
    };
    let Some(url) =
        conn.target_session_owner_navigation_history_entry_url(cmd.session_id, entry_id)
    else {
        return PageCommandTaskStep::Complete(CommandOutputPlan::error(
            -32000,
            "Navigation history entry not found",
        ));
    };
    let shared_command = build_cdp_traverse_history_command(cmd, None, entry_id, url);
    let result_projection =
        NavigationResultProjection::new(shared_command.context.protocol, json!({}));
    let owner = CommandOwnerScope::capture(conn, cmd.session_id);
    let reloaded_after_crash_session_ids = reloaded_after_crash_session_ids(conn, &owner);
    start_devtools_page_command(
        conn,
        cmd.id,
        AutomationCommand::TraverseHistory(shared_command),
        DevToolsNavigationStartOptions {
            owner,
            result_projection,
            reloaded_after_crash_session_ids,
            allow_background_navigation: true,
        },
    )
}

fn build_cdp_traverse_history_command(
    cmd: &Cmd<'_>,
    target_id: Option<&str>,
    entry_id: i32,
    url: String,
) -> DevToolsTraverseHistoryCommand {
    DevToolsTraverseHistoryCommand {
        context: cmd.automation_context(target_id, Option::<&str>::None),
        destination: DevToolsHistoryTraversalDestination::Entry { entry_id, url },
        wait: DevToolsNavigationWait::DocumentInstalled,
    }
}

enum ResolvedDevToolsHistoryTraversal {
    Noop,
    Entry {
        entry_id: i32,
        url: String,
        same_document_delta: Option<i64>,
    },
}

fn resolve_devtools_history_traversal_destination(
    conn: &mut CdpConnection,
    owner: &CommandOwnerScope,
    destination: &DevToolsHistoryTraversalDestination,
) -> Result<ResolvedDevToolsHistoryTraversal, DevToolsError> {
    let Some((current_index, entries)) =
        conn.target_session_owner_navigation_history_snapshot_for_owner(owner)
    else {
        return Err(DevToolsError::new(
            DevToolsErrorKind::NoSuchTarget,
            "TargetNotLoaded",
        ));
    };
    let target_index = match destination {
        DevToolsHistoryTraversalDestination::Entry { entry_id, .. } => entries
            .iter()
            .position(|entry| entry.id == *entry_id)
            .ok_or_else(|| {
                DevToolsError::new(DevToolsErrorKind::NoSuchHistoryEntry, "NoSuchHistoryEntry")
            })?,
        DevToolsHistoryTraversalDestination::Delta(delta) => {
            let target_index = current_index as i128 + i128::from(*delta);
            if target_index < 0 || target_index >= entries.len() as i128 {
                return Err(DevToolsError::new(
                    DevToolsErrorKind::NoSuchHistoryEntry,
                    "NoSuchHistoryEntry",
                ));
            }
            usize::try_from(target_index).map_err(|_| {
                DevToolsError::new(DevToolsErrorKind::NoSuchHistoryEntry, "NoSuchHistoryEntry")
            })?
        }
    };
    if target_index == current_index {
        return Ok(ResolvedDevToolsHistoryTraversal::Noop);
    }
    let current_entry = entries.get(current_index).ok_or_else(|| {
        DevToolsError::new(DevToolsErrorKind::NoSuchHistoryEntry, "NoSuchHistoryEntry")
    })?;
    let target_entry = entries.get(target_index).ok_or_else(|| {
        DevToolsError::new(DevToolsErrorKind::NoSuchHistoryEntry, "NoSuchHistoryEntry")
    })?;
    let same_document_delta = (current_entry.document_sequence_number.is_some()
        && current_entry.document_sequence_number == target_entry.document_sequence_number)
        .then(|| {
            let current_index = i64::try_from(current_index).map_err(|_| {
                DevToolsError::new(DevToolsErrorKind::NoSuchHistoryEntry, "NoSuchHistoryEntry")
            })?;
            let target_index = i64::try_from(target_index).map_err(|_| {
                DevToolsError::new(DevToolsErrorKind::NoSuchHistoryEntry, "NoSuchHistoryEntry")
            })?;
            Ok::<_, DevToolsError>(target_index - current_index)
        })
        .transpose()?;
    Ok(ResolvedDevToolsHistoryTraversal::Entry {
        entry_id: target_entry.id,
        url: target_entry.url.clone(),
        same_document_delta,
    })
}

fn start_same_document_history_traversal_command(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    delta: i64,
    fallback: HistoryTraversalUrlFallback,
) -> PageCommandTaskStep {
    let page = conn
        .runtime_session_owner_slot_mut_for_owner(&fallback.owner)
        .ok()
        .and_then(|slot| slot.loaded_page())
        .ok_or_else(|| anyhow::anyhow!("TargetNotLoaded"));
    let page = match page {
        Ok(page) => page,
        Err(error) => {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(
                -31998,
                error.to_string(),
            ));
        }
    };
    let pending = match page.start_top_level_history_traversal_by_delta(delta) {
        Ok(pending) => pending,
        Err(error) => {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(
                -32000,
                error.to_string(),
            ));
        }
    };
    PageCommandTaskStep::Pending(super::PendingPageCommandDispatch {
        command_id,
        owner_scope: fallback.owner.clone(),
        kind: Box::new(super::PendingPageCommandKind::TraverseSameDocumentHistory(
            Box::new(PendingSameDocumentHistoryTraversalCommand { pending, fallback }),
        )),
    })
}

pub(super) fn complete_pending_same_document_history_traversal_command(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    completed: CompletedSameDocumentHistoryTraversalCommand,
) -> PageCommandTaskStep {
    let CompletedSameDocumentHistoryTraversalCommand {
        completed,
        fallback,
    } = completed;
    let completion = match completed {
        Ok(completion) => completion,
        Err(message) => {
            return PageCommandTaskStep::Complete(CommandOutputPlan::error(-32000, message));
        }
    };
    let result = conn
        .runtime_session_owner_slot_mut_for_owner(&fallback.owner)
        .ok()
        .and_then(|slot| slot.loaded_page_mut())
        .ok_or_else(|| anyhow::anyhow!("TargetNotLoaded"))
        .and_then(|page| page.finish_top_level_history_traversal_by_delta(completion));
    match result {
        Ok(true) => PageCommandTaskStep::Complete(CommandOutputPlan::from_devtools_result(
            AutomationResult::Empty,
        )),
        Ok(false) => start_history_traversal_url_fallback(conn, command_id, fallback),
        Err(error) => {
            PageCommandTaskStep::Complete(CommandOutputPlan::error(-32000, error.to_string()))
        }
    }
}

fn start_history_traversal_url_fallback(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    fallback: HistoryTraversalUrlFallback,
) -> PageCommandTaskStep {
    let HistoryTraversalUrlFallback {
        entry_id,
        url,
        owner,
        result_projection,
        reloaded_after_crash_session_ids,
        allow_background_navigation,
    } = fallback;
    start_resolved_history_traversal_command(
        conn,
        command_id,
        entry_id,
        &url,
        DevToolsNavigationStartOptions {
            owner,
            result_projection,
            reloaded_after_crash_session_ids,
            allow_background_navigation,
        },
        HistoryTraversalStartSource::BrowserCommand,
    )
}

pub(super) fn start_session_owner_history_traversal_from_renderer(
    conn: &mut CdpConnection,
    owner: &CommandOwnerScope,
    delta: i64,
) -> PageCommandTaskStep {
    let reloaded_after_crash_session_ids = reloaded_after_crash_session_ids(conn, owner);
    let destination = DevToolsHistoryTraversalDestination::Delta(delta);
    let (entry_id, url) =
        match resolve_devtools_history_traversal_destination(conn, owner, &destination) {
            Ok(ResolvedDevToolsHistoryTraversal::Entry { entry_id, url, .. }) => (entry_id, url),
            Ok(ResolvedDevToolsHistoryTraversal::Noop) => {
                return PageCommandTaskStep::Complete(CommandOutputPlan::success());
            }
            Err(error) => {
                tracing::debug!(
                    session_id = owner.session_id(),
                    delta,
                    error = error.message.as_str(),
                    "ignoring renderer history traversal without a browser-side destination"
                );
                return PageCommandTaskStep::Complete(CommandOutputPlan::success());
            }
        };
    start_resolved_history_traversal_command(
        conn,
        None,
        entry_id,
        &url,
        DevToolsNavigationStartOptions {
            owner: owner.clone(),
            result_projection: NavigationResultProjection::Cdp(json!({})),
            reloaded_after_crash_session_ids,
            allow_background_navigation: false,
        },
        HistoryTraversalStartSource::Renderer,
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HistoryTraversalStartSource {
    BrowserCommand,
    Renderer,
}

fn start_resolved_history_traversal_command(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    entry_id: i32,
    url: &str,
    options: DevToolsNavigationStartOptions,
    source: HistoryTraversalStartSource,
) -> PageCommandTaskStep {
    if conn
        .mark_next_navigation_history_traverse_to_entry_for_owner(&options.owner, entry_id)
        .is_none()
    {
        return PageCommandTaskStep::Complete(CommandOutputPlan::error(-31998, "TargetNotLoaded"));
    }
    let initiator = match source {
        HistoryTraversalStartSource::BrowserCommand => NavigationStartInitiator::Browser,
        HistoryTraversalStartSource::Renderer => NavigationStartInitiator::Renderer,
    };
    let DevToolsNavigationStartOptions {
        owner,
        result_projection,
        reloaded_after_crash_session_ids,
        allow_background_navigation,
    } = options;
    let start = start_navigate_to_url_command_with_background_policy(
        conn,
        command_id,
        &owner,
        url,
        None,
        result_projection,
        allow_background_navigation,
        NavigationRequestLoadPolicy::BrowserInitiated,
        initiator,
    );
    finish_started_navigation_command_for_parts(
        conn,
        command_id,
        owner,
        start,
        &reloaded_after_crash_session_ids,
    )
}

fn start_devtools_traverse_history_command(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    command: &DevToolsTraverseHistoryCommand,
    options: DevToolsNavigationStartOptions,
) -> PageCommandTaskStep {
    let (entry_id, url, same_document_delta) = match resolve_devtools_history_traversal_destination(
        conn,
        &options.owner,
        &command.destination,
    ) {
        Ok(ResolvedDevToolsHistoryTraversal::Noop) => {
            return PageCommandTaskStep::Complete(CommandOutputPlan::from_devtools_result(
                AutomationResult::Empty,
            ));
        }
        Ok(ResolvedDevToolsHistoryTraversal::Entry {
            entry_id,
            url,
            same_document_delta,
        }) => (entry_id, url, same_document_delta),
        Err(error) => {
            return PageCommandTaskStep::Complete(CommandOutputPlan::from_devtools_error(error));
        }
    };
    if let Some(delta) = same_document_delta {
        let fallback = HistoryTraversalUrlFallback {
            entry_id,
            url,
            owner: options.owner,
            result_projection: options.result_projection,
            reloaded_after_crash_session_ids: options.reloaded_after_crash_session_ids,
            allow_background_navigation: options.allow_background_navigation,
        };
        return start_same_document_history_traversal_command(conn, command_id, delta, fallback);
    }
    start_history_traversal_url_fallback(
        conn,
        command_id,
        HistoryTraversalUrlFallback {
            entry_id,
            url,
            owner: options.owner,
            result_projection: options.result_projection,
            reloaded_after_crash_session_ids: options.reloaded_after_crash_session_ids,
            allow_background_navigation: options.allow_background_navigation,
        },
    )
}

pub(super) fn finish_started_navigation_command_for_parts(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    owner: CommandOwnerScope,
    mut start: NavigateCommandStart,
    reloaded_after_crash_session_ids: &[Option<String>],
) -> PageCommandTaskStep {
    match &mut start {
        NavigateCommandStart::CompletePlan(_) => {}
        NavigateCommandStart::CompleteImmediate(plan) => {
            clear_crash_state_after_navigation_into_plan(
                conn,
                plan,
                &owner,
                reloaded_after_crash_session_ids,
            )
        }
        NavigateCommandStart::PendingLoad(pending) => clear_crash_state_after_navigation(
            conn,
            &mut pending.prefix_events,
            &owner,
            reloaded_after_crash_session_ids,
        ),
        NavigateCommandStart::PendingChildFrame(_) => {}
        NavigateCommandStart::PendingSameDocument(_) => {}
        NavigateCommandStart::PendingContinueWithoutRequestPause(pending) => {
            clear_crash_state_after_navigation(
                conn,
                &mut pending.prefix_events,
                &owner,
                reloaded_after_crash_session_ids,
            )
        }
    }
    match start {
        NavigateCommandStart::CompletePlan(plan) => PageCommandTaskStep::Complete(plan),
        NavigateCommandStart::CompleteImmediate(plan) => PageCommandTaskStep::Complete(plan),
        NavigateCommandStart::PendingLoad(pending) => {
            PageCommandTaskStep::Pending(super::PendingPageCommandDispatch {
                command_id,
                owner_scope: owner.clone(),
                kind: Box::new(super::PendingPageCommandKind::Navigate(pending)),
            })
        }
        NavigateCommandStart::PendingChildFrame(pending) => {
            PageCommandTaskStep::Pending(super::PendingPageCommandDispatch {
                command_id,
                owner_scope: owner.clone(),
                kind: Box::new(super::PendingPageCommandKind::ChildFrameNavigate(pending)),
            })
        }
        NavigateCommandStart::PendingSameDocument(pending) => {
            PageCommandTaskStep::Pending(super::PendingPageCommandDispatch {
                command_id,
                owner_scope: owner.clone(),
                kind: Box::new(super::PendingPageCommandKind::SameDocumentNavigate(pending)),
            })
        }
        NavigateCommandStart::PendingContinueWithoutRequestPause(pending) => {
            PageCommandTaskStep::Pending(super::PendingPageCommandDispatch {
                command_id,
                owner_scope: owner,
                kind: Box::new(
                    super::PendingPageCommandKind::ContinueNavigationWithoutRequestPause(pending),
                ),
            })
        }
    }
}

pub(super) fn start_session_owner_navigation_from_renderer(
    conn: &mut CdpConnection,
    owner: &CommandOwnerScope,
    url: &str,
    request_method: &str,
    request_body: Option<&[u8]>,
    request_headers: &[(String, String)],
    browser_navigation_kind: moli_fetch::BrowserNavigationRequestKind,
    web_mcp_invocation: Option<moli_page_types::RendererWebMcpNavigation>,
    auxiliary_navigation: Option<moli_core::page::RendererAuxiliaryNavigationKind>,
    document_response: Option<moli_core::page::RendererAuxiliaryDocumentResponse>,
    initial_document_environment: Option<moli_core::page::RendererCapturedDocumentEnvironment>,
    navigation_initiator: Option<moli_core::page::RendererNavigationInitiator>,
) -> NavigateCommandStart {
    let session_id = owner.session_id();
    let reloaded_after_crash_session_ids = reloaded_after_crash_session_ids(conn, owner);
    let result_payload = cdp_navigate_result_payload(
        None,
        conn.runtime_session_owner_frame_id(session_id).as_deref(),
        None,
        url,
    );
    let start = if browser_navigation_kind == moli_fetch::BrowserNavigationRequestKind::Navigate
        && request_method.eq_ignore_ascii_case("GET")
        && session_owner_navigation_is_same_document_fragment(conn, owner, url)
    {
        // A renderer-owned top-level navigation follows the same fragment
        // classification as Page.navigate. In particular, a freshly created
        // popup's `about:blank#fragment` target must not discard its initial
        // Document by trying to fetch the non-fetchable about: URL.
        start_top_level_same_document_navigate(
            conn,
            owner,
            url.to_owned(),
            result_payload,
            auxiliary_navigation == Some(moli_core::page::RendererAuxiliaryNavigationKind::Replace),
        )
    } else {
        if let Some(kind) = auxiliary_navigation {
            conn.mark_next_auxiliary_navigation_history_for_owner(owner, kind);
        }
        let result_projection = NavigationResultProjection::Cdp(result_payload);
        start_navigate_to_url_command_with_background_policy_and_request(
            conn,
            None,
            owner,
            url,
            None,
            result_projection,
            request_method,
            request_body.map(<[u8]>::to_vec),
            request_headers.to_vec(),
            // The renderer has already settled the browsing-context action;
            // fetching and committing the destination is a new navigation
            // lifecycle, not work that the current protocol projection may
            // await inline. In particular, popup creation is projected while
            // the opener's concrete output cursor is being completed. Waiting
            // for the popup Page here would make that opener turn depend on a
            // second renderer stream whose publications the scheduler cannot
            // ingest until this call returns. The background navigation gate
            // gives the load its own exact completion and wake. This preserves
            // Blink's observable boundary: `LocalDOMWindow::open()` may invoke
            // navigation synchronously, but it returns without waiting for
            // that navigation's network load or Document commit.
            true,
            match browser_navigation_kind {
                moli_fetch::BrowserNavigationRequestKind::Navigate => {
                    NavigationRequestLoadPolicy::DocumentInitiated
                }
                moli_fetch::BrowserNavigationRequestKind::Reload => {
                    NavigationRequestLoadPolicy::DocumentInitiatedReload
                }
            },
            NavigationStartInitiator::Renderer,
            web_mcp_invocation,
            document_response,
            initial_document_environment,
            navigation_initiator,
        )
    };
    clear_crash_state_for_renderer_navigation(conn, start, owner, &reloaded_after_crash_session_ids)
}

