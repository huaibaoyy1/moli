async fn execute_devtools_set_extra_headers_command_async(
    conn: &mut CdpConnection,
    command: DevToolsSetExtraHeadersCommand,
) -> Result<AutomationResult, DevToolsError> {
    if !command.target_ids.is_empty() {
        return execute_devtools_set_extra_headers_for_targets(conn, command).await;
    }
    if !command.browser_context_ids.is_empty() {
        return execute_devtools_set_extra_headers_for_browser_contexts(conn, command).await;
    }
    execute_devtools_set_extra_headers_global(conn, command).await
}

async fn execute_devtools_set_extra_headers_global(
    conn: &mut CdpConnection,
    command: DevToolsSetExtraHeadersCommand,
) -> Result<AutomationResult, DevToolsError> {
    conn.set_global_extra_headers(command.headers.clone());
    let routes = top_level_target_routes_for_browser_contexts(conn, None);
    execute_extra_headers_updates_for_routes(
        conn,
        automation_command_session_id(&command.context),
        routes,
    )
    .await
}

async fn execute_devtools_set_extra_headers_for_browser_contexts(
    conn: &mut CdpConnection,
    command: DevToolsSetExtraHeadersCommand,
) -> Result<AutomationResult, DevToolsError> {
    let browser_context_ids = resolve_bidi_browser_context_ids(conn, &command.browser_context_ids)?;
    for browser_context_id in &browser_context_ids {
        let browser_context = conn
            .browser_context_by_id_mut(browser_context_id)
            .expect("resolved browser context must remain addressable");
        browser_context.default_extra_headers = command.headers.clone();
    }
    let routes = top_level_target_routes_for_browser_contexts(conn, Some(&browser_context_ids));
    execute_extra_headers_updates_for_routes(
        conn,
        automation_command_session_id(&command.context),
        routes,
    )
    .await
}

async fn execute_devtools_set_extra_headers_for_targets(
    conn: &mut CdpConnection,
    command: DevToolsSetExtraHeadersCommand,
) -> Result<AutomationResult, DevToolsError> {
    let mut pending = Vec::new();
    for target_id in &command.target_ids {
        let route = emulation_route_for_target(
            conn,
            target_id,
            "ChildFrameContextNotSupportedForSetExtraHeaders",
        )?;
        let result = start_extra_headers_for_current_route(conn, &route, command.headers.clone());
        pending.extend(result?);
    }
    complete_emulation_page_updates(
        conn,
        automation_command_session_id(&command.context),
        pending,
    )
    .await
}

async fn execute_devtools_set_network_conditions_command_async(
    conn: &mut CdpConnection,
    command: DevToolsSetNetworkConditionsCommand,
) -> Result<AutomationResult, DevToolsError> {
    if !command.target_ids.is_empty() {
        return execute_devtools_set_network_conditions_for_targets(conn, command).await;
    }
    if !command.browser_context_ids.is_empty() {
        return execute_devtools_set_network_conditions_for_browser_contexts(conn, command).await;
    }
    execute_devtools_set_network_conditions_global(conn, command).await
}

async fn execute_devtools_set_geolocation_override_command_async(
    conn: &mut CdpConnection,
    command: DevToolsSetGeolocationOverrideCommand,
) -> Result<AutomationResult, DevToolsError> {
    if !command.target_ids.is_empty() {
        return execute_devtools_set_geolocation_override_for_targets(conn, command).await;
    }
    if !command.browser_context_ids.is_empty() {
        return execute_devtools_set_geolocation_override_for_browser_contexts(conn, command).await;
    }
    execute_devtools_set_geolocation_override_global(conn, command).await
}

async fn execute_devtools_set_geolocation_override_global(
    conn: &mut CdpConnection,
    command: DevToolsSetGeolocationOverrideCommand,
) -> Result<AutomationResult, DevToolsError> {
    conn.set_global_geolocation_override(
        command
            .override_state
            .map(emulated_geolocation_override_state),
    );
    let routes = top_level_target_routes_for_browser_contexts(conn, None);
    execute_geolocation_surface_updates_for_routes(
        conn,
        automation_command_session_id(&command.context),
        routes,
    )
    .await
}

async fn execute_devtools_set_geolocation_override_for_targets(
    conn: &mut CdpConnection,
    command: DevToolsSetGeolocationOverrideCommand,
) -> Result<AutomationResult, DevToolsError> {
    let mut pending = Vec::new();
    for target_id in &command.target_ids {
        let route = emulation_route_for_target(
            conn,
            target_id,
            "ChildFrameContextNotSupportedForGeolocationOverride",
        )?;
        let result = start_geolocation_override_for_current_route(
            conn,
            &route,
            command
                .override_state
                .map(emulated_geolocation_override_state),
        );
        pending.extend(result?);
    }
    complete_emulation_page_updates(
        conn,
        automation_command_session_id(&command.context),
        pending,
    )
    .await
}

async fn execute_devtools_set_geolocation_override_for_browser_contexts(
    conn: &mut CdpConnection,
    command: DevToolsSetGeolocationOverrideCommand,
) -> Result<AutomationResult, DevToolsError> {
    let browser_context_ids = resolve_bidi_browser_context_ids(conn, &command.browser_context_ids)?;
    for browser_context_id in &browser_context_ids {
        let browser_context = conn
            .browser_context_by_id_mut(browser_context_id)
            .expect("resolved browser context must remain addressable");
        browser_context.default_geolocation_override = command
            .override_state
            .map(emulated_geolocation_override_state);
    }
    let routes = top_level_target_routes_for_browser_contexts(conn, Some(&browser_context_ids));
    execute_geolocation_surface_updates_for_routes(
        conn,
        automation_command_session_id(&command.context),
        routes,
    )
    .await
}

async fn execute_geolocation_surface_updates_for_routes(
    conn: &mut CdpConnection,
    session_id: Option<String>,
    routes: Vec<CdpSessionRoute>,
) -> Result<AutomationResult, DevToolsError> {
    let mut pending = Vec::new();
    for route in routes {
        let target = pending_emulation_target_for_route(conn, &route)?;
        let result = start_surface_override_for_route(conn, target, &route);
        pending.extend(
            result.map_err(|error| DevToolsError::new(DevToolsErrorKind::Internal, error))?,
        );
    }
    complete_emulation_page_updates(conn, session_id, pending).await
}

fn start_geolocation_override_for_current_route(
    conn: &mut CdpConnection,
    route: &CdpSessionRoute,
    override_state: Option<EmulatedGeolocationOverrideState>,
) -> Result<Vec<PendingEmulationPageCommand>, DevToolsError> {
    let owner = CommandOwnerScope::for_route(route.clone());
    if !conn.update_emulation_state_for_owner(&owner, |state| {
        if let Some(mut state) = state {
            state.set_geolocation_override(override_state);
        }
    }) {
        return Err(devtools_emulation_owner_error(
            "BrowserContextNotLoaded".to_owned(),
        ));
    }
    let target = pending_emulation_target_for_route(conn, route)?;
    start_surface_override_for_route(conn, target, route)
        .map_err(|error| DevToolsError::new(DevToolsErrorKind::Internal, error))
}

async fn execute_devtools_set_network_conditions_global(
    conn: &mut CdpConnection,
    command: DevToolsSetNetworkConditionsCommand,
) -> Result<AutomationResult, DevToolsError> {
    conn.set_global_network_conditions(command.network_conditions.map(emulated_network_conditions));
    let routes = top_level_target_routes_for_browser_contexts(conn, None);
    execute_network_conditions_updates_for_routes(
        conn,
        automation_command_session_id(&command.context),
        routes,
    )
    .await
}

async fn execute_devtools_set_network_conditions_for_targets(
    conn: &mut CdpConnection,
    command: DevToolsSetNetworkConditionsCommand,
) -> Result<AutomationResult, DevToolsError> {
    let mut pending = Vec::new();
    for target_id in &command.target_ids {
        let route = emulation_route_for_target(
            conn,
            target_id,
            "ChildFrameContextNotSupportedForNetworkConditions",
        )?;
        let result =
            start_network_conditions_for_current_route(conn, &route, command.network_conditions);
        pending.extend(result?);
    }
    complete_emulation_page_updates(
        conn,
        automation_command_session_id(&command.context),
        pending,
    )
    .await
}

async fn execute_devtools_set_network_conditions_for_browser_contexts(
    conn: &mut CdpConnection,
    command: DevToolsSetNetworkConditionsCommand,
) -> Result<AutomationResult, DevToolsError> {
    let browser_context_ids = resolve_bidi_browser_context_ids(conn, &command.browser_context_ids)?;
    for browser_context_id in &browser_context_ids {
        let browser_context = conn
            .browser_context_by_id_mut(browser_context_id)
            .expect("resolved browser context must remain addressable");
        browser_context.default_network_conditions =
            command.network_conditions.map(emulated_network_conditions);
    }
    let routes = top_level_target_routes_for_browser_contexts(conn, Some(&browser_context_ids));
    execute_network_conditions_updates_for_routes(
        conn,
        automation_command_session_id(&command.context),
        routes,
    )
    .await
}

async fn execute_network_conditions_updates_for_routes(
    conn: &mut CdpConnection,
    session_id: Option<String>,
    routes: Vec<CdpSessionRoute>,
) -> Result<AutomationResult, DevToolsError> {
    let mut pending = Vec::new();
    for route in routes {
        let result = start_network_conditions_update_for_current_route(conn, &route);
        pending.extend(result?);
    }
    complete_emulation_page_updates(conn, session_id, pending).await
}

fn start_network_conditions_for_current_route(
    conn: &mut CdpConnection,
    route: &CdpSessionRoute,
    network_conditions: Option<DevToolsNetworkConditions>,
) -> Result<Vec<PendingEmulationPageCommand>, DevToolsError> {
    let owner = CommandOwnerScope::for_route(route.clone());
    if !conn.update_emulation_state_for_owner(&owner, |state| {
        if let Some(mut state) = state {
            state.set_network_conditions(network_conditions.map(emulated_network_conditions));
        }
    }) {
        return Err(devtools_emulation_owner_error(
            "BrowserContextNotLoaded".to_owned(),
        ));
    }
    start_network_conditions_update_for_current_route(conn, route)
}

fn start_network_conditions_update_for_current_route(
    conn: &mut CdpConnection,
    route: &CdpSessionRoute,
) -> Result<Vec<PendingEmulationPageCommand>, DevToolsError> {
    let target = pending_emulation_target_for_route(conn, route)?;
    let effective_offline = match &target {
        PendingEmulationPageTarget::BrowserContextTarget {
            browser_context_id,
            target_id,
        } => conn
            .browser_context_by_id(browser_context_id)
            .is_some_and(|browser_context| {
                browser_context.effective_network_offline_for_target(target_id)
            }),
        PendingEmulationPageTarget::SessionOwner { .. } => false,
    };
    let owner = CommandOwnerScope::for_route(route.clone());
    let network_update = conn
        .start_set_network_offline_for_owner(&owner, effective_offline)
        .map_err(devtools_emulation_owner_error)?;
    let mut pending = Vec::new();
    if let Some(network_update) = network_update {
        pending.push(PendingEmulationPageCommand {
            target: target.clone(),
            operation: PendingEmulationPageOperation::SetNetworkConditions,
            pending: network_update,
            runtime_response_rx: None,
        });
    }
    pending.extend(
        start_surface_override_for_route(conn, target, route)
            .map_err(|error| DevToolsError::new(DevToolsErrorKind::Internal, error))?,
    );
    Ok(pending)
}

fn start_extra_headers_for_current_route(
    conn: &mut CdpConnection,
    route: &CdpSessionRoute,
    headers: moli_fetch::RequestHeaders,
) -> Result<Vec<PendingEmulationPageCommand>, DevToolsError> {
    let target = pending_emulation_target_for_route(conn, route)?;
    let owner = CommandOwnerScope::for_route(route.clone());
    let pending = conn
        .start_set_target_extra_http_headers_for_owner(&owner, headers)
        .map_err(devtools_emulation_owner_error)?;
    Ok(pending
        .map(|pending| {
            vec![PendingEmulationPageCommand {
                target,
                operation: PendingEmulationPageOperation::SetExtraHttpHeaders,
                pending,
                runtime_response_rx: None,
            }]
        })
        .unwrap_or_default())
}

async fn execute_extra_headers_updates_for_routes(
    conn: &mut CdpConnection,
    session_id: Option<String>,
    routes: Vec<CdpSessionRoute>,
) -> Result<AutomationResult, DevToolsError> {
    let mut pending = Vec::new();
    for route in routes {
        pending.extend(start_extra_headers_update_for_route(conn, &route)?);
    }
    complete_emulation_page_updates(conn, session_id, pending).await
}

fn start_extra_headers_update_for_route(
    conn: &mut CdpConnection,
    route: &CdpSessionRoute,
) -> Result<Vec<PendingEmulationPageCommand>, DevToolsError> {
    let target = pending_emulation_target_for_route(conn, route)?;
    let headers = match &target {
        PendingEmulationPageTarget::BrowserContextTarget {
            browser_context_id,
            target_id,
        } => conn
            .browser_context_by_id(browser_context_id)
            .map(|browser_context| browser_context.effective_extra_headers_for_target(target_id)),
        PendingEmulationPageTarget::SessionOwner { .. } => None,
    };
    let Some(headers) = headers else {
        return Ok(Vec::new());
    };
    let Some(page) = loaded_page_mut_for_pending_emulation_target(conn, &target) else {
        return Ok(Vec::new());
    };
    let pending = page
        .start_set_extra_http_headers(&headers)
        .map_err(|error| DevToolsError::new(DevToolsErrorKind::Internal, error.to_string()))?;
    Ok(vec![PendingEmulationPageCommand {
        target,
        operation: PendingEmulationPageOperation::SetExtraHttpHeaders,
        pending,
        runtime_response_rx: None,
    }])
}

fn loaded_page_mut_for_pending_emulation_target<'a>(
    conn: &'a mut CdpConnection,
    target: &PendingEmulationPageTarget,
) -> Option<&'a moli_core::page::Page> {
    match target {
        PendingEmulationPageTarget::BrowserContextTarget {
            browser_context_id,
            target_id,
        } => conn
            .browser_context_by_id_mut(browser_context_id)
            .and_then(|browser_context| browser_context.page_target_mut(target_id))
            .and_then(|target| target.loaded_page_mut())
            .map(|page| &*page),
        PendingEmulationPageTarget::SessionOwner { owner_scope } => conn
            .loaded_page_mut_for_target_configuration_for_owner(owner_scope)
            .ok()
            .map(|page| &*page),
    }
}

fn emulated_network_conditions(
    conditions: DevToolsNetworkConditions,
) -> crate::conn::EmulatedNetworkConditions {
    if conditions.offline {
        crate::conn::EmulatedNetworkConditions::offline()
    } else {
        unreachable!("only offline BiDi network conditions are currently supported")
    }
}

fn emulated_geolocation_override(
    override_state: DevToolsGeolocationOverride,
) -> crate::conn::EmulatedGeolocationOverride {
    crate::conn::EmulatedGeolocationOverride {
        latitude: override_state.latitude,
        longitude: override_state.longitude,
        accuracy: override_state.accuracy,
        altitude: override_state.altitude,
        altitude_accuracy: override_state.altitude_accuracy,
        heading: override_state.heading,
        speed: override_state.speed,
    }
}

fn emulated_geolocation_override_state(
    override_state: DevToolsGeolocationOverrideState,
) -> EmulatedGeolocationOverrideState {
    match override_state {
        DevToolsGeolocationOverrideState::Position(position) => {
            EmulatedGeolocationOverrideState::Position(emulated_geolocation_override(position))
        }
        DevToolsGeolocationOverrideState::PositionUnavailable => {
            EmulatedGeolocationOverrideState::PositionUnavailable
        }
    }
}

