async fn execute_devtools_set_user_agent_override_command_async(
    conn: &mut CdpConnection,
    command: DevToolsSetUserAgentOverrideCommand,
) -> Result<AutomationResult, DevToolsError> {
    if !command.target_ids.is_empty() {
        return execute_devtools_set_user_agent_override_for_targets(conn, command).await;
    }
    if !command.browser_context_ids.is_empty() {
        return execute_devtools_set_user_agent_override_for_browser_contexts(conn, command).await;
    }
    conn.set_global_browser_identity_override_from_user_agent(command.user_agent.clone());
    let routes = top_level_target_routes_for_browser_contexts(conn, None);
    execute_user_agent_loader_updates_for_routes(
        conn,
        command
            .context
            .session_id
            .as_ref()
            .map(|session_id| session_id.as_str().to_owned()),
        routes,
    )
    .await
}

async fn execute_devtools_set_user_agent_override_for_targets(
    conn: &mut CdpConnection,
    command: DevToolsSetUserAgentOverrideCommand,
) -> Result<AutomationResult, DevToolsError> {
    let mut pending = Vec::new();
    for target_id in &command.target_ids {
        let route = emulation_route_for_target(
            conn,
            target_id,
            "ChildFrameContextNotSupportedForUserAgentOverride",
        )?;
        let result =
            start_user_agent_override_for_current_route(conn, &route, command.user_agent.clone());
        if let Some(pending_command) = result? {
            pending.push(pending_command);
        }
    }
    complete_emulation_page_updates(
        conn,
        command
            .context
            .session_id
            .as_ref()
            .map(|session_id| session_id.as_str().to_owned()),
        pending,
    )
    .await
}

async fn execute_devtools_set_user_agent_override_for_browser_contexts(
    conn: &mut CdpConnection,
    command: DevToolsSetUserAgentOverrideCommand,
) -> Result<AutomationResult, DevToolsError> {
    let browser_context_ids = resolve_bidi_browser_context_ids(conn, &command.browser_context_ids)?;
    let fallback_identity = conn.base_browser_identity().clone();
    for browser_context_id in &browser_context_ids {
        let browser_context = conn
            .browser_context_by_id_mut(browser_context_id)
            .expect("resolved browser context must remain addressable");
        browser_context
            .set_default_user_agent_override(command.user_agent.clone(), &fallback_identity);
    }
    let routes = top_level_target_routes_for_browser_contexts(conn, Some(&browser_context_ids));
    execute_user_agent_loader_updates_for_routes(
        conn,
        command
            .context
            .session_id
            .as_ref()
            .map(|session_id| session_id.as_str().to_owned()),
        routes,
    )
    .await
}

async fn execute_user_agent_loader_updates_for_routes(
    conn: &mut CdpConnection,
    session_id: Option<String>,
    routes: Vec<CdpSessionRoute>,
) -> Result<AutomationResult, DevToolsError> {
    let mut pending = Vec::new();
    for route in routes {
        let result = start_user_agent_loader_update_for_current_route(conn, &route);
        if let Some(pending_command) = result? {
            pending.push(pending_command);
        }
    }
    complete_emulation_page_updates(conn, session_id, pending).await
}

async fn complete_emulation_page_updates(
    conn: &mut CdpConnection,
    session_id: Option<String>,
    pending: Vec<PendingEmulationPageCommand>,
) -> Result<AutomationResult, DevToolsError> {
    if pending.is_empty() {
        return Ok(AutomationResult::Empty);
    }
    complete_pending_devtools_emulation_command(
        conn,
        PendingEmulationCommandDispatch {
            command_id: None,
            session_id,
            pending: PendingEmulationRendererDispatch::Pages(pending),
        }
        .wait()
        .await,
    )
}

fn start_user_agent_override_for_current_route(
    conn: &mut CdpConnection,
    route: &CdpSessionRoute,
    user_agent: Option<String>,
) -> Result<Option<PendingEmulationPageCommand>, DevToolsError> {
    let target = pending_emulation_target_for_route(conn, route)?;
    let owner = CommandOwnerScope::for_route(route.clone());
    let pending = conn
        .start_set_base_user_agent_override_for_owner(&owner, user_agent)
        .map_err(devtools_emulation_owner_error)?;
    if let Some(pending) = pending {
        return Ok(Some(PendingEmulationPageCommand {
            target,
            operation: PendingEmulationPageOperation::ReplaceBrowserResourceRuntime,
            pending,
            runtime_response_rx: None,
        }));
    }
    start_user_agent_loader_update_for_current_route(conn, route)
}

fn start_user_agent_loader_update_for_current_route(
    conn: &mut CdpConnection,
    route: &CdpSessionRoute,
) -> Result<Option<PendingEmulationPageCommand>, DevToolsError> {
    let target = pending_emulation_target_for_route(conn, route)?;
    let owner = CommandOwnerScope::for_route(route.clone());
    let load_inputs = conn.navigation_load_inputs_for_owner(&owner);
    let resource_runtime = conn
        .build_registered_browser_resource_runtime_for_navigation_load_inputs(&load_inputs)
        .map_err(|error| DevToolsError::new(DevToolsErrorKind::Internal, error))?;
    let Some(page) = conn
        .loaded_page_mut_for_target_configuration_for_owner(&owner)
        .ok()
    else {
        return Ok(None);
    };
    let pending = page
        .start_replace_browser_resource_runtime(&resource_runtime)
        .map_err(|error| DevToolsError::new(DevToolsErrorKind::Internal, error.to_string()))?;
    Ok(Some(PendingEmulationPageCommand {
        target,
        operation: PendingEmulationPageOperation::ReplaceBrowserResourceRuntime,
        pending,
        runtime_response_rx: None,
    }))
}

/// One process cannot promise independent BiDi environments. Reject a batch
/// before changing any owner rather than applying a prefix and then conflicting.
/// Choosing one owner already updates every Page/Worker's native defaults.
fn single_environment_owner<T>(owners: &[T]) -> Result<&T, DevToolsError> {
    let [owner] = owners else {
        return Err(DevToolsError::new(
            DevToolsErrorKind::Unsupported,
            "Locale/timezone overrides are process-wide; select one configuration owner",
        ));
    };
    Ok(owner)
}

async fn execute_devtools_set_locale_override_command_async(
    conn: &mut CdpConnection,
    command: DevToolsSetLocaleOverrideCommand,
) -> Result<AutomationResult, DevToolsError> {
    if !command.target_ids.is_empty() {
        return execute_devtools_set_locale_override_for_targets(conn, command).await;
    }
    if !command.browser_context_ids.is_empty() {
        return execute_devtools_set_locale_override_for_browser_contexts(conn, command).await;
    }
    Err(DevToolsError::new(
        DevToolsErrorKind::InvalidArgument,
        "LocaleOverrideRequiresContextOrUserContext",
    ))
}

async fn execute_devtools_set_locale_override_for_targets(
    conn: &mut CdpConnection,
    command: DevToolsSetLocaleOverrideCommand,
) -> Result<AutomationResult, DevToolsError> {
    let target_id = single_environment_owner(&command.target_ids)?;
    let route = emulation_route_for_target(
        conn,
        target_id,
        "ChildFrameContextNotSupportedForLocaleOverride",
    )?;
    let pending = start_locale_override_for_current_route(conn, &route, command.locale)?;
    complete_emulation_page_updates(
        conn,
        automation_command_session_id(&command.context),
        pending,
    )
    .await
}

async fn execute_devtools_set_locale_override_for_browser_contexts(
    conn: &mut CdpConnection,
    command: DevToolsSetLocaleOverrideCommand,
) -> Result<AutomationResult, DevToolsError> {
    let browser_context_ids = resolve_bidi_browser_context_ids(conn, &command.browser_context_ids)?;
    let fallback_identity = conn.base_browser_identity().clone();
    let browser_context_id = single_environment_owner(&browser_context_ids)?;
    conn.browser_context_by_id_mut(browser_context_id)
        .expect("resolved browser context must remain addressable")
        .set_default_locale_override(command.locale, &fallback_identity)
        .map_err(|message| DevToolsError::new(DevToolsErrorKind::InvalidArgument, message))?;
    let routes = top_level_target_routes_for_browser_contexts(conn, Some(&browser_context_ids));
    execute_locale_updates_for_routes(
        conn,
        automation_command_session_id(&command.context),
        routes,
    )
    .await
}

async fn execute_locale_updates_for_routes(
    conn: &mut CdpConnection,
    session_id: Option<String>,
    routes: Vec<CdpSessionRoute>,
) -> Result<AutomationResult, DevToolsError> {
    let mut pending = Vec::new();
    for route in routes {
        let result = start_locale_update_for_current_route(conn, &route);
        pending.extend(result?);
    }
    complete_emulation_page_updates(conn, session_id, pending).await
}

fn start_locale_override_for_current_route(
    conn: &mut CdpConnection,
    route: &CdpSessionRoute,
    locale: Option<String>,
) -> Result<Vec<PendingEmulationPageCommand>, DevToolsError> {
    let owner = CommandOwnerScope::for_route(route.clone());
    conn.set_base_locale_override_for_owner(&owner, locale)
        .map_err(|message| DevToolsError::new(DevToolsErrorKind::InvalidArgument, message))?;
    start_locale_update_for_current_route(conn, route)
}

fn start_locale_update_for_current_route(
    conn: &mut CdpConnection,
    route: &CdpSessionRoute,
) -> Result<Vec<PendingEmulationPageCommand>, DevToolsError> {
    // BiDi locale also controls transport language. Date/Intl use the already
    // committed process default, not a second renderer-side configuration.
    Ok(
        start_user_agent_loader_update_for_current_route(conn, route)?
            .into_iter()
            .collect(),
    )
}

fn execute_devtools_set_timezone_override_command(
    conn: &mut CdpConnection,
    command: DevToolsSetTimezoneOverrideCommand,
) -> Result<AutomationResult, DevToolsError> {
    if !command.target_ids.is_empty() {
        return execute_devtools_set_timezone_override_for_targets(conn, command);
    }
    if !command.browser_context_ids.is_empty() {
        return execute_devtools_set_timezone_override_for_browser_contexts(conn, command);
    }
    Err(DevToolsError::new(
        DevToolsErrorKind::InvalidArgument,
        "TimezoneOverrideRequiresContextOrUserContext",
    ))
}

fn execute_devtools_set_timezone_override_for_targets(
    conn: &mut CdpConnection,
    command: DevToolsSetTimezoneOverrideCommand,
) -> Result<AutomationResult, DevToolsError> {
    let target_id = single_environment_owner(&command.target_ids)?;
    let route = emulation_route_for_target(
        conn,
        target_id,
        "ChildFrameContextNotSupportedForTimezoneOverride",
    )?;
    let owner = CommandOwnerScope::for_route(route);
    conn.set_base_timezone_override_for_owner(&owner, command.timezone)
        .map_err(|message| DevToolsError::new(DevToolsErrorKind::InvalidArgument, message))?;
    Ok(AutomationResult::Empty)
}

fn execute_devtools_set_timezone_override_for_browser_contexts(
    conn: &mut CdpConnection,
    command: DevToolsSetTimezoneOverrideCommand,
) -> Result<AutomationResult, DevToolsError> {
    let browser_context_ids = resolve_bidi_browser_context_ids(conn, &command.browser_context_ids)?;
    let browser_context_id = single_environment_owner(&browser_context_ids)?;
    conn.browser_context_by_id_mut(browser_context_id)
        .expect("resolved browser context must remain addressable")
        .set_default_timezone_override(command.timezone)
        .map_err(|message| DevToolsError::new(DevToolsErrorKind::InvalidArgument, message))?;
    Ok(AutomationResult::Empty)
}

fn pending_emulation_target_for_route(
    _conn: &CdpConnection,
    route: &CdpSessionRoute,
) -> Result<PendingEmulationPageTarget, DevToolsError> {
    match route {
        CdpSessionRoute::PageTarget {
            browser_context_id,
            target_id,
            ..
        } => Ok(PendingEmulationPageTarget::BrowserContextTarget {
            browser_context_id: browser_context_id.clone(),
            target_id: target_id.clone(),
        }),
        _ => Err(DevToolsError::new(
            DevToolsErrorKind::InvalidArgument,
            "UnsupportedEmulationTarget",
        )),
    }
}

fn emulation_route_for_target(
    conn: &CdpConnection,
    target_id: &DevToolsTargetId,
    child_frame_error: &'static str,
) -> Result<CdpSessionRoute, DevToolsError> {
    if let Some(route) = conn.target_session_route_for_target_id(target_id.as_str()) {
        return Ok(route);
    }
    if conn.has_attached_child_frame_id(target_id.as_str()) {
        return Err(DevToolsError::new(
            DevToolsErrorKind::InvalidArgument,
            child_frame_error,
        ));
    }
    Err(DevToolsError::new(
        DevToolsErrorKind::NoSuchTarget,
        "NoSuchTarget",
    ))
}

fn automation_command_session_id(context: &crate::automation::AutomationContext) -> Option<String> {
    context
        .session_id
        .as_ref()
        .map(|session_id| session_id.as_str().to_owned())
}

fn resolve_bidi_browser_context_ids(
    conn: &mut CdpConnection,
    browser_context_ids: &[crate::automation::DevToolsBrowserContextId],
) -> Result<Vec<String>, DevToolsError> {
    let mut resolved = Vec::new();
    for browser_context_id in browser_context_ids {
        let browser_context_id = browser_context_id.as_str();
        if browser_context_id == "default" {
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

fn top_level_target_routes_for_browser_contexts(
    conn: &CdpConnection,
    browser_context_ids: Option<&[String]>,
) -> Vec<CdpSessionRoute> {
    let mut routes = Vec::new();
    for browser_context in conn.browser_contexts() {
        if let Some(browser_context_ids) = browser_context_ids
            && !browser_context_ids
                .iter()
                .any(|id| id == &browser_context.id)
        {
            continue;
        }
        routes.extend(browser_context.page_targets.iter().map(|target| {
            CdpSessionRoute::PageTarget {
                browser_context_id: browser_context.id.clone(),
                target_id: target.target_id().to_owned(),
                session_key: moli_page_types::DevToolsSessionKey::Primary,
            }
        }));
    }
    routes
}

fn devtools_emulation_owner_error(error: String) -> DevToolsError {
    if error == "BrowserContextNotLoaded" {
        DevToolsError::new(DevToolsErrorKind::NoSuchTarget, "BrowserContextNotLoaded")
    } else {
        DevToolsError::new(DevToolsErrorKind::Internal, error)
    }
}

