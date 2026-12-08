async fn execute_devtools_set_viewport_command_async(
    conn: &mut CdpConnection,
    command: DevToolsSetViewportCommand,
) -> Result<AutomationResult, DevToolsError> {
    if !command.browser_context_ids.is_empty() {
        return execute_devtools_set_viewport_for_browser_contexts(conn, command).await;
    }
    if let Some(target_id) = command.context.target_id.as_ref() {
        let route = if let Some(route) = conn.target_session_route_for_target_id(target_id.as_str())
        {
            route
        } else if conn.has_attached_child_frame_id(target_id.as_str()) {
            return Err(DevToolsError::new(
                DevToolsErrorKind::InvalidArgument,
                "ChildFrameContextNotSupportedForSetViewport",
            ));
        } else {
            return Err(DevToolsError::new(
                DevToolsErrorKind::NoSuchTarget,
                "NoSuchTarget",
            ));
        };
        let mut command = command;
        command.context.session_id = None;
        return match start_devtools_set_viewport_command(
            conn,
            None,
            command,
            CommandOwnerScope::for_route(route),
        ) {
            Ok(Some(pending)) => {
                let completed = pending.wait().await;
                complete_pending_devtools_emulation_command(conn, completed)
            }
            Ok(None) => Ok(AutomationResult::Empty),
            Err(error) => Err(error),
        };
    }
    let owner = CommandOwnerScope::capture(
        conn,
        command.context.session_id.as_ref().map(|id| id.as_str()),
    );
    match start_devtools_set_viewport_command(conn, None, command, owner) {
        Ok(Some(pending)) => {
            let completed = pending.wait().await;
            complete_pending_devtools_emulation_command(conn, completed)
        }
        Ok(None) => Ok(AutomationResult::Empty),
        Err(error) => Err(error),
    }
}

async fn execute_devtools_set_window_state_command_async(
    conn: &mut CdpConnection,
    command: crate::automation::DevToolsSetWindowStateCommand,
) -> Result<AutomationResult, DevToolsError> {
    if let Some(target_id) = command.context.target_id.as_ref() {
        let route = emulation_route_for_target(
            conn,
            target_id,
            "ChildFrameContextNotSupportedForSetWindowState",
        )?;
        let mut command = command;
        command.context.session_id = None;
        return execute_devtools_set_window_state_for_owner(
            conn,
            command,
            CommandOwnerScope::for_route(route),
        )
        .await;
    }
    let owner = CommandOwnerScope::capture(
        conn,
        command.context.session_id.as_ref().map(|id| id.as_str()),
    );
    execute_devtools_set_window_state_for_owner(conn, command, owner).await
}

async fn execute_devtools_set_window_state_for_owner(
    conn: &mut CdpConnection,
    command: crate::automation::DevToolsSetWindowStateCommand,
    owner: CommandOwnerScope,
) -> Result<AutomationResult, DevToolsError> {
    let state = target_window_surface_state_from_devtools(command.state);
    if conn
        .with_target_owner_state_for_owner_mut(&owner, |owner_state| {
            owner_state.set_window_surface_state(state);
        })
        .is_none()
    {
        return Err(DevToolsError::new(
            DevToolsErrorKind::NoSuchTarget,
            "BrowserContextNotLoaded",
        ));
    }
    let pending = start_session_surface_override_page_command_for_owner(conn, &owner)
        .map_err(devtools_emulation_owner_error)?;
    complete_emulation_page_updates(
        conn,
        automation_command_session_id(&command.context),
        pending,
    )
    .await
}

async fn execute_devtools_set_client_window_state_command_async(
    conn: &mut CdpConnection,
    command: DevToolsSetClientWindowStateCommand,
) -> Result<AutomationResult, DevToolsError> {
    let route = conn
        .target_session_route_for_target_id(command.client_window.as_str())
        .ok_or_else(|| DevToolsError::new(DevToolsErrorKind::NoSuchTarget, "NoSuchTarget"))?;
    let mut window_state_context = command.context.clone();
    window_state_context.session_id = None;
    window_state_context.target_id = Some(command.client_window.clone());
    let result = execute_devtools_set_window_state_for_owner(
        conn,
        crate::automation::DevToolsSetWindowStateCommand {
            context: window_state_context,
            state: command.state,
        },
        CommandOwnerScope::for_route(route.clone()),
    )
    .await;

    match result {
        Ok(_) => {
            let owner = CommandOwnerScope::for_route(route);
            let _ = conn.with_target_owner_state_for_owner_mut(&owner, |owner_state| {
                owner_state.set_window_surface_geometry(
                    command.width,
                    command.height,
                    command.x,
                    command.y,
                );
            });
            super::target::devtools_client_window_info_for_target(conn, &command.client_window)
                .map(|client_window| {
                    AutomationResult::ClientWindow(DevToolsSetClientWindowStateResult {
                        client_window,
                    })
                })
                .ok_or_else(|| DevToolsError::new(DevToolsErrorKind::NoSuchTarget, "NoSuchTarget"))
        }
        Err(error) => Err(error),
    }
}

fn target_window_surface_state_from_devtools(
    state: DevToolsWindowState,
) -> TargetWindowSurfaceState {
    match state {
        DevToolsWindowState::Normal => TargetWindowSurfaceState::Normal,
        DevToolsWindowState::Maximized => TargetWindowSurfaceState::Maximized,
        DevToolsWindowState::Minimized => TargetWindowSurfaceState::Minimized,
        DevToolsWindowState::Fullscreen => TargetWindowSurfaceState::Fullscreen,
    }
}

async fn execute_devtools_set_viewport_for_browser_contexts(
    conn: &mut CdpConnection,
    command: DevToolsSetViewportCommand,
) -> Result<AutomationResult, DevToolsError> {
    let browser_context_ids = resolve_set_viewport_browser_context_ids(conn, &command)?;
    let mut pending = Vec::new();
    for browser_context_id in browser_context_ids {
        let current_default = conn
            .browser_context_by_id(&browser_context_id)
            .and_then(|context| context.default_emulated_device_metrics.as_ref());
        let metrics = set_viewport_metrics_from_current(current_default, &command)?;
        let browser_context = conn
            .browser_context_by_id_mut(&browser_context_id)
            .expect("resolved browser context must remain addressable");
        browser_context.default_emulated_device_metrics = Some(metrics.clone());
        pending.extend(start_browser_context_default_device_metrics_page_commands(
            browser_context,
            &metrics,
        )?);
    }
    if pending.is_empty() {
        return Ok(AutomationResult::Empty);
    }
    complete_pending_devtools_emulation_command(
        conn,
        PendingEmulationCommandDispatch {
            command_id: None,
            session_id: command
                .context
                .session_id
                .as_ref()
                .map(|session_id| session_id.as_str().to_owned()),
            pending: PendingEmulationRendererDispatch::Pages(pending),
        }
        .wait()
        .await,
    )
}

fn resolve_set_viewport_browser_context_ids(
    conn: &mut CdpConnection,
    command: &DevToolsSetViewportCommand,
) -> Result<Vec<String>, DevToolsError> {
    let mut resolved = Vec::new();
    for browser_context_id in &command.browser_context_ids {
        let browser_context_id = browser_context_id.as_str();
        if command.context.protocol == crate::automation::FrontendProtocol::WebDriverBidi
            && browser_context_id == "default"
        {
            let mut default_context_ids = conn
                .browser_contexts()
                .filter(|context| is_moli_internal_default_user_context(&context.id))
                .map(|context| context.id.clone())
                .collect::<Vec<_>>();
            if default_context_ids.is_empty() {
                let id = conn.default_browser_context_id().to_owned();
                conn.insert_browser_context(conn.new_browser_context(id.clone()));
                default_context_ids.push(id);
            }
            resolved.extend(default_context_ids);
            continue;
        }
        if !conn.has_browser_context_id(browser_context_id) {
            return Err(DevToolsError::new(
                DevToolsErrorKind::NoSuchTarget,
                "UnknownBrowserContextId",
            ));
        }
        resolved.push(browser_context_id.to_owned());
    }
    resolved.sort();
    resolved.dedup();
    Ok(resolved)
}

fn is_moli_internal_default_user_context(browser_context_id: &str) -> bool {
    browser_context_id == "BID-default"
        || browser_context_id
            .strip_prefix("BID-")
            .is_some_and(|suffix| {
                !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
            })
}

fn start_browser_context_default_device_metrics_page_commands(
    browser_context: &mut BrowserContext,
    metrics: &EmulatedDeviceMetrics,
) -> Result<Vec<PendingEmulationPageCommand>, DevToolsError> {
    let browser_context_id = browser_context.id.clone();
    let viewport_surface = Some(metrics.viewport_surface());
    let mut pending = Vec::new();
    for target in browser_context.page_targets.iter_mut() {
        if target
            .effective_emulation_state
            .emulated_device_metrics
            .is_some()
        {
            continue;
        }
        let target_id = target.target_id().to_owned();
        let Some(page) = target.loaded_page_mut() else {
            continue;
        };
        pending.push(PendingEmulationPageCommand {
            target: PendingEmulationPageTarget::BrowserContextTarget {
                browser_context_id: browser_context_id.clone(),
                target_id,
            },
            operation: PendingEmulationPageOperation::SetViewportSurface,
            pending: page
                .start_set_viewport_surface(viewport_surface)
                .map_err(|error| {
                    DevToolsError::new(DevToolsErrorKind::Internal, error.to_string())
                })?,
            runtime_response_rx: None,
        });
    }
    Ok(pending)
}

fn complete_pending_devtools_emulation_command(
    conn: &mut CdpConnection,
    completed: CompletedEmulationCommandDispatch,
) -> Result<AutomationResult, DevToolsError> {
    let CompletedEmulationRendererDispatch::Pages(completed_pages) = completed.completed else {
        return Err(DevToolsError::new(
            DevToolsErrorKind::Internal,
            "DevTools emulation command completed through the CDP-only IO receiver",
        ));
    };
    for completed_page in completed_pages {
        let CompletedEmulationPageCommand {
            target,
            operation,
            dispatched_attachment_id,
            completed,
        } = completed_page;
        let completion = match completed {
            Ok(completion) => completion,
            Err(_)
                if pending_emulation_page_configuration_will_be_replayed(
                    conn,
                    &target,
                    &operation,
                    dispatched_attachment_id,
                ) =>
            {
                continue;
            }
            Err(error) => {
                return Err(DevToolsError::new(DevToolsErrorKind::Internal, error));
            }
        };
        finish_pending_emulation_page_command(conn, operation, target, completion)
            .map_err(|error| DevToolsError::new(DevToolsErrorKind::Internal, error))?;
    }
    Ok(AutomationResult::Empty)
}

/// 参数为当前连接与actor外完成结果；返回CDP输出，失败不写新配置；文件准备完成后必须重新验证目标Context。
pub(crate) fn complete_pending_emulation_command(
    conn: &mut CdpConnection,
    completed: CompletedEmulationCommandDispatch,
) -> CommandOutputPlan {
    let session_id = completed.session_id.clone();
    let completed_pages = match completed.completed {
        CompletedEmulationRendererDispatch::HuaibaoPageOptions(completed) => return external_profile::complete(conn, completed),
        CompletedEmulationRendererDispatch::Pages(completed_pages) => completed_pages,
        CompletedEmulationRendererDispatch::IoAdapterReply(completed) => {
            return match completed {
                Ok(CompletedDevToolsIoCommandDispatch::Dispatched) => {
                    CommandOutputPlan::result(json!({}))
                }
                Ok(CompletedDevToolsIoCommandDispatch::SessionResponse { .. }) => {
                    CommandOutputPlan::error(
                        -32000,
                        "adapter-reply Emulation dispatch used session output",
                    )
                }
                Err(error) => CommandOutputPlan::error(-32000, error),
            };
        }
        CompletedEmulationRendererDispatch::IoSessionOutput {
            completed: Ok(CompletedDevToolsIoCommandDispatch::SessionResponse { predecessor, .. }),
            ..
        } => {
            let mut plan = CommandOutputPlan::default();
            plan.set_renderer_output_predecessor(predecessor);
            return plan;
        }
        CompletedEmulationRendererDispatch::IoSessionOutput {
            completed,
            correlation,
        } => {
            if !conn.take_renderer_call_if_correlation_matches_for_session_owner(
                session_id.as_deref(),
                correlation,
            ) {
                return CommandOutputPlan::default();
            }
            return match completed {
                Ok(CompletedDevToolsIoCommandDispatch::Dispatched) => CommandOutputPlan::error(
                    -32000,
                    "Emulation IO dispatch completed without publishing its session response",
                ),
                Ok(CompletedDevToolsIoCommandDispatch::SessionResponse { .. }) => unreachable!(),
                Err(error) => CommandOutputPlan::error(-32000, error),
            };
        }
    };
    for completed_page in completed_pages {
        let CompletedEmulationPageCommand {
            target,
            operation,
            dispatched_attachment_id,
            completed,
        } = completed_page;
        let completion = match completed {
            Ok(completion) => completion,
            Err(_)
                if pending_emulation_page_configuration_will_be_replayed(
                    conn,
                    &target,
                    &operation,
                    dispatched_attachment_id,
                ) =>
            {
                continue;
            }
            Err(error) => return CommandOutputPlan::error(-32000, error),
        };
        let result = finish_pending_emulation_page_command(conn, operation, target, completion);
        if let Err(error) = result {
            return CommandOutputPlan::error(-32000, error);
        }
    }
    CommandOutputPlan::result(json!({}))
}

fn pending_emulation_page_configuration_will_be_replayed(
    conn: &CdpConnection,
    target: &PendingEmulationPageTarget,
    operation: &PendingEmulationPageOperation,
    dispatched_attachment_id: Option<moli_core::page::RendererAgentAttachmentId>,
) -> bool {
    if !operation.has_authoritative_replay_state() {
        return false;
    }
    let Some(dispatched_attachment_id) = dispatched_attachment_id else {
        return false;
    };
    let current_attachment_id = match target {
        PendingEmulationPageTarget::SessionOwner { owner_scope } => {
            let Some((browser_context_id, target_id)) =
                conn.target_owner_identity_for_owner(owner_scope)
            else {
                return false;
            };
            let Some(browser_context) = conn.browser_context_by_id(&browser_context_id) else {
                return false;
            };
            let target = match target_id.as_deref() {
                Some(target_id) => browser_context.page_target(target_id),
                None => browser_context.page_targets.active(),
            };
            let Some(target) = target else {
                return false;
            };
            target
                .loaded_page()
                .and_then(moli_core::page::Page::renderer_agent_attachment_id)
        }
        PendingEmulationPageTarget::BrowserContextTarget {
            browser_context_id,
            target_id,
        } => {
            let Some(target) = conn
                .browser_context_by_id(browser_context_id)
                .and_then(|browser_context| browser_context.page_target(target_id))
            else {
                return false;
            };
            target
                .loaded_page()
                .and_then(moli_core::page::Page::renderer_agent_attachment_id)
        }
    };

    // Target-configuration operations store their authoritative state before
    // dispatch. If that exact target has moved away from the dispatched Page,
    // commit configuration either replayed it into the replacement or will do
    // so when the in-flight navigation commits. A cancellation from that
    // retired renderer is therefore not a protocol failure.
    current_attachment_id != Some(dispatched_attachment_id)
}

fn loaded_page_mut_for_target_configuration<'a>(
    conn: &'a mut CdpConnection,
    session_id: Option<&str>,
) -> Option<&'a mut moli_core::page::Page> {
    conn.loaded_page_mut_for_target_configuration(session_id)
        .ok()
}

pub(crate) async fn dispose_page_session_async(
    conn: &mut CdpConnection,
    session_id: &str,
) -> anyhow::Result<()> {
    let mut first_error = conn
        .clear_devtools_emulation_session_policy_async(session_id)
        .await
        .err();

    let Some(delta) = conn.disable_emulation_session_handler_for_session_owner(session_id) else {
        return first_error.map_or(Ok(()), Err);
    };
    let owner = CommandOwnerScope::capture(conn, Some(session_id));
    let load_inputs = conn.navigation_load_inputs_for_owner(&owner);
    if let Some(page) = loaded_page_mut_for_target_configuration(conn, Some(session_id)) {
        if delta.script_execution_disabled {
            record_emulation_disposal_result(
                &mut first_error,
                "script execution",
                page.set_script_execution_disabled_async(load_inputs.script_execution_disabled)
                    .await,
            );
        }
        if delta.emulated_media {
            record_emulation_disposal_result(
                &mut first_error,
                "emulated media",
                page.set_emulated_media_async(&load_inputs.emulated_media)
                    .await,
            );
        }
        if delta.scrollbars_hidden {
            record_emulation_disposal_result(
                &mut first_error,
                "scrollbar visibility",
                page.set_scrollbars_hidden_async(load_inputs.scrollbars_hidden)
                    .await,
            );
        }
        if delta.network_conditions {
            record_emulation_disposal_result(
                &mut first_error,
                "network conditions",
                page.set_network_offline_async(load_inputs.network_offline)
                    .await,
            );
        }
        if delta.emulated_device_metrics {
            record_emulation_disposal_result(
                &mut first_error,
                "device metrics viewport",
                page.set_viewport_surface_async(load_inputs.viewport_surface)
                    .await,
            );
        }
    }
    if delta.surface_changed() {
        record_emulation_disposal_result(
            &mut first_error,
            "page surfaces",
            apply_session_surface_state_async(conn, session_id).await,
        );
    }
    first_error.map_or(Ok(()), Err)
}

async fn apply_session_surface_state_async(
    conn: &mut CdpConnection,
    session_id: &str,
) -> anyhow::Result<()> {
    let Some(CdpSessionRoute::PageTarget {
        browser_context_id,
        target_id,
        ..
    }) = conn.session_route(Some(session_id))
    else {
        return Ok(());
    };
    let Some(browser_context) = conn.browser_context_by_id_mut(&browser_context_id) else {
        return Ok(());
    };
    if browser_context.is_active_target(&target_id) {
        browser_context
            .apply_surface_overrides_to_loaded_page_async()
            .await
    } else {
        browser_context
            .apply_background_target_surface_overrides_async(&target_id)
            .await
            .map(|_applied| ())
    }
}

fn record_emulation_disposal_result(
    first_error: &mut Option<anyhow::Error>,
    surface: &'static str,
    result: anyhow::Result<()>,
) {
    if let Err(error) = result {
        first_error.get_or_insert_with(|| {
            anyhow::anyhow!("failed to clear detached session {surface}: {error}")
        });
    }
}

fn single_pending_emulation_dispatch(
    command_id: Option<u64>,
    owner_scope: CommandOwnerScope,
    operation: PendingEmulationPageOperation,
    pending: PendingPageCommand,
    runtime_response_rx: Option<RuntimeInspectorAsyncCompletionReceiver>,
) -> PendingEmulationCommandDispatch {
    let session_id = owner_scope.session_id().map(str::to_owned);
    PendingEmulationCommandDispatch {
        command_id,
        session_id: session_id.clone(),
        pending: PendingEmulationRendererDispatch::Pages(vec![PendingEmulationPageCommand {
            target: PendingEmulationPageTarget::SessionOwner { owner_scope },
            operation,
            pending,
            runtime_response_rx,
        }]),
    }
}

fn emulation_command_is_context_wide(conn: &CdpConnection, session_id: Option<&str>) -> bool {
    match session_id {
        None => true,
        Some(session_id) => matches!(
            conn.session_route(Some(session_id)),
            Some(CdpSessionRoute::Browser)
        ),
    }
}

fn start_context_emulated_media_page_commands(
    conn: &mut CdpConnection,
    overrides: &moli_core::page::EmulatedMediaOverrides,
) -> Result<Vec<PendingEmulationPageCommand>, String> {
    let Some(browser_context) = conn.browser_context.as_mut() else {
        return Ok(Vec::new());
    };
    let browser_context_id = browser_context.id.clone();
    let mut pending = Vec::new();
    for target in browser_context.page_targets.iter_mut() {
        let target_id = target.target_id().to_owned();
        let Some(page) = target.loaded_page_mut() else {
            continue;
        };
        pending.push(PendingEmulationPageCommand {
            target: PendingEmulationPageTarget::BrowserContextTarget {
                browser_context_id: browser_context_id.clone(),
                target_id,
            },
            operation: PendingEmulationPageOperation::SetEmulatedMedia,
            pending: page
                .start_set_emulated_media(overrides)
                .map_err(|error| error.to_string())?,
            runtime_response_rx: None,
        });
    }
    Ok(pending)
}

fn start_surface_override_page_commands(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> Result<Vec<PendingEmulationPageCommand>, String> {
    if cmd.session_id.is_some() {
        return start_session_surface_override_page_command(conn, cmd.session_id);
    }
    let Some(browser_context) = conn.browser_context.as_mut() else {
        return Ok(Vec::new());
    };
    let navigator_overrides = browser_context.active_navigator_overrides();
    let document_activity = browser_context.active_document_activity();
    let browser_context_id = browser_context.id.clone();
    let Some(target_id) = browser_context.active_target_id_owned() else {
        return Ok(Vec::new());
    };
    let Some(page) = browser_context
        .active_page_target_mut()
        .runtime_slot
        .loaded_page_mut()
    else {
        return Ok(Vec::new());
    };
    start_surface_override_page_command(
        PendingEmulationPageTarget::BrowserContextTarget {
            browser_context_id,
            target_id,
        },
        page,
        navigator_overrides,
        document_activity,
    )
}

fn start_session_surface_override_page_command(
    conn: &mut CdpConnection,
    session_id: Option<&str>,
) -> Result<Vec<PendingEmulationPageCommand>, String> {
    let owner = CommandOwnerScope::capture(conn, session_id);
    start_session_surface_override_page_command_for_owner(conn, &owner)
}

fn start_session_surface_override_page_command_for_owner(
    conn: &mut CdpConnection,
    owner_scope: &CommandOwnerScope,
) -> Result<Vec<PendingEmulationPageCommand>, String> {
    let (document_activity, navigator_overrides) = {
        let Some((browser_context_id, target_id)) =
            conn.target_owner_identity_for_owner(owner_scope)
        else {
            return Err("BrowserContextNotLoaded".to_owned());
        };
        let Some(browser_context) = conn.browser_context_by_id(&browser_context_id) else {
            return Err("BrowserContextNotLoaded".to_owned());
        };
        if let Some(target_id) = target_id.as_deref()
            && browser_context.background_target(target_id).is_some()
        {
            (
                browser_context
                    .document_activity_for_target(target_id)
                    .expect("resolved target"),
                browser_context
                    .navigator_overrides_for_target(target_id)
                    .expect("resolved target"),
            )
        } else {
            (
                browser_context.active_document_activity(),
                browser_context.active_navigator_overrides(),
            )
        }
    };
    let Some(page) = conn
        .loaded_page_mut_for_target_configuration_for_owner(owner_scope)
        .ok()
    else {
        return Ok(Vec::new());
    };
    start_surface_override_page_command(
        PendingEmulationPageTarget::SessionOwner {
            owner_scope: owner_scope.clone(),
        },
        page,
        navigator_overrides,
        document_activity,
    )
}

fn start_surface_override_for_route(
    conn: &mut CdpConnection,
    target: PendingEmulationPageTarget,
    route: &CdpSessionRoute,
) -> Result<Vec<PendingEmulationPageCommand>, String> {
    let (document_activity, navigator_overrides) = match &target {
        PendingEmulationPageTarget::BrowserContextTarget {
            browser_context_id,
            target_id,
        } => {
            let Some(browser_context) = conn.browser_context_by_id(browser_context_id) else {
                return Err("BrowserContextNotLoaded".to_owned());
            };
            (
                browser_context
                    .document_activity_for_target(target_id)
                    .unwrap_or_default(),
                browser_context
                    .navigator_overrides_for_target(target_id)
                    .unwrap_or_default(),
            )
        }
        PendingEmulationPageTarget::SessionOwner { owner_scope } => {
            return start_session_surface_override_page_command_for_owner(conn, owner_scope);
        }
    };
    let owner = CommandOwnerScope::for_route(route.clone());
    let Some(page) = conn
        .loaded_page_mut_for_target_configuration_for_owner(&owner)
        .ok()
    else {
        return Ok(Vec::new());
    };
    start_surface_override_page_command(target, page, navigator_overrides, document_activity)
}

fn start_surface_override_page_command(
    target: PendingEmulationPageTarget,
    page: &moli_core::page::Page,
    navigator_overrides: moli_page_types::NavigatorOverrides,
    document_activity: moli_page_types::DocumentActivity,
) -> Result<Vec<PendingEmulationPageCommand>, String> {
    let pending = page
        .start_set_navigator_and_document_activity(navigator_overrides, document_activity)
        .map_err(|error| error.to_string())?;
    Ok(vec![PendingEmulationPageCommand {
        target,
        operation: PendingEmulationPageOperation::SetNavigatorAndDocumentActivity,
        pending,
        runtime_response_rx: None,
    }])
}

fn finish_pending_emulation_page_command(
    conn: &mut CdpConnection,
    operation: PendingEmulationPageOperation,
    target: PendingEmulationPageTarget,
    completion: CompletedPageCommand,
) -> Result<(), String> {
    match target {
        PendingEmulationPageTarget::SessionOwner { owner_scope } => {
            if matches!(operation, PendingEmulationPageOperation::SetUserAgentLoader) {
                return conn.finish_rebuild_resource_runtime_for_owner(&owner_scope, completion);
            }
            let page = conn
                .loaded_page_mut_for_target_configuration_for_owner(&owner_scope)
                .ok();
            finish_emulation_page_operation_on_current_attachment(page, operation, completion)
        }
        PendingEmulationPageTarget::BrowserContextTarget {
            browser_context_id,
            target_id,
        } => {
            let page = conn
                .browser_context_by_id_mut(&browser_context_id)
                .and_then(|browser_context| browser_context.page_target_mut(&target_id))
                .and_then(|target| target.loaded_page_mut());
            finish_emulation_page_operation_on_current_attachment(page, operation, completion)
        }
    }
}

fn finish_emulation_page_operation_on_current_attachment(
    page: Option<&mut moli_core::page::Page>,
    operation: PendingEmulationPageOperation,
    completion: CompletedPageCommand,
) -> Result<(), String> {
    let completion_attachment = completion.renderer_agent_attachment_id();
    if let Some(page) = page
        && page.renderer_agent_attachment_id() == completion_attachment
    {
        return finish_emulation_page_operation(page, operation, completion);
    }

    // The renderer command has already settled successfully. A cross-Document
    // navigation may replace its Page before the protocol actor decodes that
    // frozen completion; decode the terminal reply, but never apply the old
    // PageState snapshot to the replacement attachment. Whether state carries
    // across the navigation is decided separately at the commit boundary.
    let output = completion.into_unit_page_command_turn();
    output
        .map(drop)
        .map_err(|error| format!("stale Emulation command returned an unexpected reply: {error}"))
}

fn finish_emulation_page_operation(
    page: &mut moli_core::page::Page,
    operation: PendingEmulationPageOperation,
    completion: CompletedPageCommand,
) -> Result<(), String> {
    match operation {
        PendingEmulationPageOperation::SetExtraHttpHeaders => page
            .finish_set_extra_http_headers(completion)
            .map_err(|error| error.to_string()),
        PendingEmulationPageOperation::SetNetworkConditions => page
            .finish_set_network_offline(completion)
            .map_err(|error| error.to_string()),
        PendingEmulationPageOperation::SetIdleOverride => page
            .finish_set_idle_override(completion)
            .map_err(|error| error.to_string()),
        // Both operations acknowledge the captured policy with a unit reply.
        PendingEmulationPageOperation::SetNavigatorOverrides
        | PendingEmulationPageOperation::SetNavigatorAndDocumentActivity => page
            .finish_set_navigator_overrides(completion)
            .map_err(|error| error.to_string()),
        PendingEmulationPageOperation::SetEmulatedMedia => page
            .finish_set_emulated_media(completion)
            .map_err(|error| error.to_string()),
        PendingEmulationPageOperation::SetScrollbarsHidden => page
            .finish_set_scrollbars_hidden(completion)
            .map_err(|error| error.to_string()),
        PendingEmulationPageOperation::SetViewportSurface => page
            .finish_set_viewport_surface(completion)
            .map_err(|error| error.to_string()),
        PendingEmulationPageOperation::ReplaceBrowserResourceRuntime => page
            .finish_replace_browser_resource_runtime(completion)
            .map_err(|error| error.to_string()),
        PendingEmulationPageOperation::SetUserAgentLoader => {
            unreachable!("user agent loader rebuild finishes through the session owner")
        }
    }
}
