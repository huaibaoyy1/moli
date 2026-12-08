fn start_focus_emulation_enabled_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    let params: params::SetFocusEmulationEnabledParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    if conn.browser_context.is_none() {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::success());
    }
    if let Err(message) =
        page_session::update_page_emulation_state(conn, cmd.session_id, |mut state| {
            state.set_focus_emulation_enabled(params.enabled);
        })
    {
        let code = if message == "BrowserContextNotLoaded" {
            -31998
        } else {
            -32000
        };
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(code, message));
    }
    if let Some(step) = native_configuration::try_start_surface(conn, cmd) {
        return step;
    }
    let pending = match start_surface_override_page_commands(conn, cmd) {
        Ok(pending) => pending,
        Err(error) => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(-32000, error));
        }
    };
    if pending.is_empty() {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::success());
    }
    EmulationCommandTaskStep::Pending(PendingEmulationCommandDispatch {
        command_id: cmd.id,
        session_id: cmd.session_id.map(str::to_owned),
        pending: PendingEmulationRendererDispatch::Pages(pending),
    })
}

fn start_touch_emulation_enabled_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    let params: params::SetTouchEmulationEnabledParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let max_touch_points = params.max_touch_points.unwrap_or(1);
    if !(1..=16).contains(&max_touch_points) {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
            -32602,
            "Touch points must be between 1 and 16",
        ));
    }
    if conn.browser_context.is_none() {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({})));
    }
    if let Err(message) =
        page_session::update_page_emulation_state(conn, cmd.session_id, |mut state| {
            state.set_max_touch_points(if params.enabled {
                max_touch_points as u32
            } else {
                0
            });
        })
    {
        let code = if message == "BrowserContextNotLoaded" {
            -31998
        } else {
            -32000
        };
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(code, message));
    }
    start_navigator_override_page_command(conn, cmd)
}

fn start_hardware_concurrency_override_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    let value = match cmd.get_params::<params::SetHardwareConcurrencyOverrideParams>() {
        Ok(Some(params)) => params.hardware_concurrency,
        _ => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let Some(value) = u32::try_from(value)
        .ok()
        .filter(|value| *value <= i32::MAX as u32)
        .and_then(std::num::NonZeroU32::new)
    else {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
            -32602,
            "HardwareConcurrency must be a positive int32",
        ));
    };
    if let Err(message) =
        conn.update_navigator_emulation_for_session_owner(cmd.session_id, |sessions, key| {
            sessions.session_mut(key).hardware_concurrency = Some(value);
        })
    {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(-31998, message));
    }
    start_navigator_override_page_command(conn, cmd)
}

fn start_data_saver_override_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    let value = match cmd.get_params::<params::SetDataSaverOverrideParams>() {
        Ok(params) => params.and_then(|params| params.data_saver_enabled),
        Err(_) => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    if let Err(message) =
        conn.update_navigator_emulation_for_session_owner(cmd.session_id, |sessions, key| {
            sessions.session_mut(key).data_saver = value;
        })
    {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(-31998, message));
    }
    start_navigator_override_page_command(conn, cmd)
}

fn start_automation_override_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    let enabled = match cmd.get_params::<params::SetAutomationOverrideParams>() {
        Ok(Some(params)) => params.enabled,
        _ => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    if let Err(message) = conn
        .update_navigator_emulation_for_session_owner(cmd.session_id, |sessions, key| {
            sessions.set_automation(key, enabled)
        })
    {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(-31998, message));
    }
    start_navigator_override_page_command(conn, cmd)
}

fn start_navigator_override_page_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    let owner_scope = CommandOwnerScope::capture(conn, cmd.session_id);
    let overrides = conn
        .navigation_load_inputs_for_owner(&owner_scope)
        .navigator_overrides;
    if let Some(step) = native_configuration::try_start(
        conn,
        cmd,
        native_configuration::unit(moli_core::RendererPageCommand::SetNavigatorOverrides(
            overrides.clone(),
        )),
        PendingEmulationPageOperation::SetNavigatorOverrides,
    ) {
        return step;
    }
    let Some(page) = loaded_page_mut_for_target_configuration(conn, cmd.session_id) else {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({})));
    };
    let pending = match page.start_set_navigator_overrides(&overrides) {
        Ok(pending) => pending,
        Err(error) => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                -32000,
                error.to_string(),
            ));
        }
    };
    EmulationCommandTaskStep::Pending(single_pending_emulation_dispatch(
        cmd.id,
        owner_scope,
        PendingEmulationPageOperation::SetNavigatorOverrides,
        pending,
        None,
    ))
}

fn cpu_throttling_rate_command_output_plan(cmd: &Cmd<'_>) -> CommandOutputPlan {
    let params = match cmd.get_params::<params::SetCpuThrottlingRateParams>() {
        Ok(Some(params)) if params.rate.is_finite() => params,
        _ => return CommandOutputPlan::error(-32602, "InvalidParams"),
    };
    if params.rate > 1.0 {
        return CommandOutputPlan::error(-32000, "CPU throttling is not supported");
    }
    CommandOutputPlan::success()
}

fn emit_touch_events_for_mouse_command_output_plan(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> CommandOutputPlan {
    let params: params::SetEmitTouchEventsForMouseParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => return CommandOutputPlan::error(-32602, "InvalidParams"),
    };
    if conn.browser_context.is_none() {
        return CommandOutputPlan::result(json!({}));
    }
    match page_session::update_page_emulation_state(conn, cmd.session_id, |mut state| {
        state.set_emit_touch_events_for_mouse(params.enabled);
    }) {
        Ok(()) => CommandOutputPlan::result(json!({})),
        Err(message) if message == "BrowserContextNotLoaded" => {
            CommandOutputPlan::error(-31998, "BrowserContextNotLoaded")
        }
        Err(message) => CommandOutputPlan::error(-32000, message),
    }
}

fn start_script_execution_disabled_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    let params: params::SetScriptExecutionDisabledParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    if conn.browser_context.is_none() {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({})));
    }
    if !conn.update_emulation_state_for_session_owner(cmd.session_id, |state| {
        if let Some(mut state) = state {
            state.set_script_execution_disabled(params.value);
        }
    }) {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
            -31998,
            "BrowserContextNotLoaded",
        ));
    }
    let Some(attachment_id) = loaded_page_mut_for_target_configuration(conn, cmd.session_id)
        .and_then(|page| page.renderer_agent_attachment_id())
    else {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({})));
    };
    let renderer_inspector_session_id =
        conn.target_renderer_runtime_inspector_session_id_for_session(cmd.session_id);
    let response_delivery = cmd.terminal_response_delivery();
    if cmd.id.is_none()
        || response_delivery == moli_page_types::RendererInspectorResponseDelivery::AdapterReply
    {
        let page = loaded_page_mut_for_target_configuration(conn, cmd.session_id)
            .expect("the captured Emulation Page must remain loaded synchronously");
        let pending = page.start_set_script_execution_disabled_from_io(params.value);
        return EmulationCommandTaskStep::Pending(PendingEmulationCommandDispatch {
            command_id: cmd.id,
            session_id: cmd.session_id.map(str::to_owned),
            pending: PendingEmulationRendererDispatch::IoAdapterReply(pending),
        });
    }
    let command_id = cmd
        .id
        .expect("session output requires a frontend command id");
    let descriptor = RendererCommandDescriptor::set_script_execution_disabled(
        cmd.json.to_owned(),
        cmd.renderer_policy(),
        params.value,
        response_delivery,
    );
    let prepared = match conn.try_register_renderer_call_for_session_owner(
        cmd.session_id,
        command_id,
        Some(attachment_id),
        descriptor,
    ) {
        Ok(prepared) => prepared,
        Err(error) => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(-32000, error));
        }
    };
    let (correlation, response, response_rx) = prepared.into_parts();
    debug_assert!(
        response_rx.is_none(),
        "Emulation session output must not allocate an adapter-reply receiver",
    );
    let pending = loaded_page_mut_for_target_configuration(conn, cmd.session_id)
        .filter(|page| page.renderer_agent_attachment_id() == Some(attachment_id))
        .ok_or_else(|| "Emulation renderer attachment changed before IO dispatch".to_owned())
        .and_then(|page| {
            page.start_set_script_execution_disabled_from_io_with_response(
                renderer_inspector_session_id,
                params.value,
                response,
            )
            .map_err(|error| error.to_string())
        });
    let pending = match pending {
        Ok(pending) => pending,
        Err(error) => {
            let removed = conn.take_renderer_call_if_correlation_matches_for_session_owner(
                cmd.session_id,
                correlation,
            );
            debug_assert!(removed);
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(-32000, error));
        }
    };
    EmulationCommandTaskStep::Pending(PendingEmulationCommandDispatch {
        command_id: cmd.id,
        session_id: cmd.session_id.map(str::to_owned),
        pending: PendingEmulationRendererDispatch::IoSessionOutput {
            pending,
            correlation,
        },
    })
}

fn start_locale_override_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    let params: params::SetLocaleOverrideParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let locale_override = params.locale.filter(|value| !value.is_empty());
    if let Err(message) =
        conn.set_devtools_locale_override_for_session_owner(cmd.session_id, locale_override)
    {
        let code = if message == "BrowserContextNotLoaded" {
            -31998
        } else {
            -32000
        };
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(code, message));
    }
    // The session owns a process-wide ICU claim. Isolate entry/foreground
    // notifications refresh native V8 caches; navigation must not re-acquire it.
    EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({})))
}

fn start_idle_override_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    let params: params::SetIdleOverrideParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    start_update_idle_override_command(
        conn,
        cmd,
        Some(moli_core::page::EmulatedIdleOverride {
            is_user_active: params.is_user_active,
            is_screen_unlocked: params.is_screen_unlocked,
        }),
    )
}

fn start_clear_idle_override_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    if cmd.get_params::<params::ClearIdleOverrideParams>().is_err() {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
            -32602,
            "InvalidParams",
        ));
    }
    start_update_idle_override_command(conn, cmd, None)
}

fn start_update_idle_override_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
    idle_override: Option<moli_core::page::EmulatedIdleOverride>,
) -> EmulationCommandTaskStep {
    if conn.browser_context.is_none() {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({})));
    }
    let owner_scope = CommandOwnerScope::capture(conn, cmd.session_id);
    if let Some(step) = native_configuration::try_start(
        conn,
        cmd,
        native_configuration::unit(moli_core::RendererPageCommand::SetIdleOverride(
            idle_override,
        )),
        PendingEmulationPageOperation::SetIdleOverride,
    ) {
        if matches!(step, EmulationCommandTaskStep::Native(_)) {
            // Preserve the Browser frame-host admission state while the
            // Renderer publishes the terminal independently of its waiter.
            conn.loaded_page_mut_for_protocol_access_for_owner(&owner_scope)
                .expect("admitted idle command retains its Page until dispatch returns")
                .record_admitted_idle_override(idle_override);
        }
        return step;
    }

    let Some(page) = loaded_page_mut_for_target_configuration(conn, cmd.session_id) else {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({})));
    };
    match page.start_set_idle_override(idle_override) {
        Ok(pending) => EmulationCommandTaskStep::Pending(single_pending_emulation_dispatch(
            cmd.id,
            owner_scope,
            PendingEmulationPageOperation::SetIdleOverride,
            pending,
            None,
        )),
        Err(error) => {
            EmulationCommandTaskStep::Complete(CommandOutputPlan::error(-32000, error.to_string()))
        }
    }
}

fn start_timezone_override_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    let params: params::SetTimezoneOverrideParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let timezone_override = {
        let trimmed = params.timezone_id.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    };
    if let Err(message) =
        conn.set_devtools_timezone_override_for_session_owner(cmd.session_id, timezone_override)
    {
        let code = if message == "BrowserContextNotLoaded" {
            -31998
        } else if message == "Invalid timezone id" {
            -32602
        } else {
            -32000
        };
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(code, message));
    }
    EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({})))
}

fn start_geolocation_override_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    let params: params::SetGeolocationOverrideParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        Ok(None) => params::SetGeolocationOverrideParams::default(),
        Err(_) => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let override_state = match media::geolocation_override_from_params(params) {
        Ok(value) => value,
        Err(()) => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    start_update_geolocation_override_command(conn, cmd, Some(override_state))
}

fn start_clear_geolocation_override_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    if cmd
        .get_params::<params::ClearGeolocationOverrideParams>()
        .is_err()
    {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
            -32602,
            "InvalidParams",
        ));
    }
    start_update_geolocation_override_command(conn, cmd, None)
}

fn start_update_geolocation_override_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
    override_state: Option<EmulatedGeolocationOverrideState>,
) -> EmulationCommandTaskStep {
    if conn.browser_context.is_none() {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({})));
    }
    if !conn.update_emulation_state_for_session_owner(cmd.session_id, |state| {
        if let Some(mut state) = state {
            state.set_geolocation_override(override_state.clone());
        }
    }) {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
            -31998,
            "BrowserContextNotLoaded",
        ));
    }
    if let Some(step) = native_configuration::try_start_surface(conn, cmd) {
        return step;
    }
    let pending = match start_surface_override_page_commands(conn, cmd) {
        Ok(pending) => pending,
        Err(error) => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(-32000, error));
        }
    };
    if pending.is_empty() {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({})));
    }
    EmulationCommandTaskStep::Pending(PendingEmulationCommandDispatch {
        command_id: cmd.id,
        session_id: cmd.session_id.map(str::to_owned),
        pending: PendingEmulationRendererDispatch::Pages(pending),
    })
}

fn default_background_color_command(conn: &mut CdpConnection, cmd: &Cmd<'_>) -> CommandOutputPlan {
    let params: params::SetDefaultBackgroundColorOverrideParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        Ok(None) => Default::default(),
        Err(error) => return CommandOutputPlan::error(-32602, error),
    };
    if params.color.as_ref().is_some_and(|color| {
        [color.r, color.g, color.b]
            .into_iter()
            .any(|channel| i32::try_from(channel).is_err())
    }) {
        return CommandOutputPlan::error(-32602, "Color channels must be int32 values");
    }
    let color = params.color.map(|color| {
        // Blink's Color constructor clamps the channels and quantizes alpha.
        [
            color.r.clamp(0, 255) as u8,
            color.g.clamp(0, 255) as u8,
            color.b.clamp(0, 255) as u8,
            (color.a.unwrap_or(1.0).clamp(0.0, 1.0) * 255.0).round() as u8,
        ]
    });
    match page_session::update_page_emulation_state(conn, cmd.session_id, |mut state| {
        state.set_default_background_color(color);
    }) {
        // Paint is demand-driven; each capture samples the target's current base color.
        Ok(()) => CommandOutputPlan::success(),
        Err(error) => CommandOutputPlan::error(-31998, error),
    }
}

fn start_scrollbars_hidden_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    let params: params::SetScrollbarsHiddenParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    if !conn.layout_policy().uses_real_layout() {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
            -32000,
            "Emulation.setScrollbarsHidden requires --layout",
        ));
    }
    let mut changed = false;
    if let Err(message) =
        page_session::update_page_emulation_state(conn, cmd.session_id, |mut state| {
            changed = state.set_scrollbars_hidden(params.hidden);
        })
    {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(-31998, message));
    }
    if !changed {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::success());
    }
    if let Some(step) = native_configuration::try_start(
        conn,
        cmd,
        native_configuration::unit(moli_core::RendererPageCommand::SetScrollbarsHidden(
            params.hidden,
        )),
        PendingEmulationPageOperation::SetScrollbarsHidden,
    ) {
        return step;
    }
    let owner_scope = CommandOwnerScope::capture(conn, cmd.session_id);
    let Some(page) = loaded_page_mut_for_target_configuration(conn, cmd.session_id) else {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::success());
    };
    match page.start_set_scrollbars_hidden(params.hidden) {
        Ok(pending) => EmulationCommandTaskStep::Pending(single_pending_emulation_dispatch(
            cmd.id,
            owner_scope,
            PendingEmulationPageOperation::SetScrollbarsHidden,
            pending,
            None,
        )),
        Err(error) => {
            EmulationCommandTaskStep::Complete(CommandOutputPlan::error(-32000, error.to_string()))
        }
    }
}

fn start_emulated_media_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    let params: params::SetEmulatedMediaParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    if conn.browser_context.is_none() {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({})));
    }
    let overrides = media::emulated_media_overrides_from_params(params);
    if !conn.update_emulation_state_for_session_owner(cmd.session_id, |state| {
        if let Some(mut state) = state {
            state.set_emulated_media(overrides.clone());
        }
    }) {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
            -31998,
            "BrowserContextNotLoaded",
        ));
    }
    let page_overrides: moli_core::page::EmulatedMediaOverrides = (&overrides).into();
    if !emulation_command_is_context_wide(conn, cmd.session_id)
        && let Some(step) = native_configuration::try_start(
            conn,
            cmd,
            native_configuration::unit(moli_core::RendererPageCommand::SetEmulatedMedia(
                page_overrides.clone(),
            )),
            PendingEmulationPageOperation::SetEmulatedMedia,
        )
    {
        return step;
    }

    let pending = if emulation_command_is_context_wide(conn, cmd.session_id) {
        match start_context_emulated_media_page_commands(conn, &page_overrides) {
            Ok(pending) => pending,
            Err(error) => {
                return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(-32000, error));
            }
        }
    } else {
        let owner_scope = CommandOwnerScope::capture(conn, cmd.session_id);
        let Some(page) = loaded_page_mut_for_target_configuration(conn, cmd.session_id) else {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({})));
        };
        match page.start_set_emulated_media(&page_overrides) {
            Ok(pending) => vec![PendingEmulationPageCommand {
                target: PendingEmulationPageTarget::SessionOwner { owner_scope },
                operation: PendingEmulationPageOperation::SetEmulatedMedia,
                pending,
                runtime_response_rx: None,
            }],
            Err(error) => {
                return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                    -32000,
                    error.to_string(),
                ));
            }
        }
    };
    if pending.is_empty() {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({})));
    }
    EmulationCommandTaskStep::Pending(PendingEmulationCommandDispatch {
        command_id: cmd.id,
        session_id: cmd.session_id.map(str::to_owned),
        pending: PendingEmulationRendererDispatch::Pages(pending),
    })
}

fn start_user_agent_override_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    let base_identity = conn.base_browser_identity().clone();
    let browser_identity = match crate::domains::network::settings::user_agent_override_for_command(
        cmd,
        &base_identity,
    ) {
        Ok(browser_identity) => browser_identity,
        Err(plan) => return EmulationCommandTaskStep::Complete(plan),
    };
    let owner_scope = CommandOwnerScope::capture(conn, cmd.session_id);
    match conn.start_set_devtools_browser_identity_override_for_session_owner(
        cmd.session_id,
        browser_identity,
    ) {
        Ok(Some(pending)) => EmulationCommandTaskStep::Pending(PendingEmulationCommandDispatch {
            command_id: cmd.id,
            session_id: cmd.session_id.map(str::to_owned),
            pending: PendingEmulationRendererDispatch::Pages(vec![PendingEmulationPageCommand {
                target: PendingEmulationPageTarget::SessionOwner { owner_scope },
                operation: PendingEmulationPageOperation::SetUserAgentLoader,
                pending,
                runtime_response_rx: None,
            }]),
        }),
        Ok(None) => EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({}))),
        Err(message) if message == "BrowserContextNotLoaded" => EmulationCommandTaskStep::Complete(
            CommandOutputPlan::error(-31998, "BrowserContextNotLoaded"),
        ),
        Err(message) => {
            EmulationCommandTaskStep::Complete(CommandOutputPlan::error(-32000, message))
        }
    }
}

fn start_device_metrics_override_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    let params: params::SetDeviceMetricsOverrideParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let owner = CommandOwnerScope::capture(conn, cmd.session_id);
    let previous = conn.target_session_owner_emulated_device_metrics_for_owner(&owner);
    let mut base = conn
        .target_owner_identity_for_owner(&owner)
        .and_then(|(context_id, _)| conn.browser_context_by_id(&context_id))
        .and_then(|context| context.default_emulated_device_metrics.as_ref())
        .map(EmulatedDeviceMetrics::viewport_surface)
        .unwrap_or_default();
    if let Some(state) = conn.target_owner_state_for_owner(&owner) {
        let geometry = state.window_surface_geometry;
        if geometry.width != 0 {
            base.inner_width = geometry.width;
            base.outer_width = geometry.width;
        }
        if geometry.height != 0 {
            base.inner_height = geometry.height;
            base.outer_height = geometry.height;
        }
    }
    let metrics = match device::metrics_from_cdp(params, previous.as_ref(), &base) {
        Ok(metrics) => metrics,
        Err(error) => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::from_devtools_error(
                error,
            ));
        }
    };
    if conn.browser_context.is_none()
        && conn
            .target_owner_identity_for_session(cmd.session_id)
            .is_none()
    {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({})));
    }
    if let Some(attachment) = crate::domains::native::frontend_attachment(conn, cmd) {
        if let Err(error) = record_device_metrics(conn, &owner, &metrics) {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::from_devtools_error(
                error,
            ));
        }
        return native_configuration::start_admitted(
            conn,
            cmd,
            native_configuration::unit(moli_core::RendererPageCommand::SetViewportSurface(Some(
                metrics.viewport_surface(),
            ))),
            PendingEmulationPageOperation::SetViewportSurface,
            attachment,
        );
    }
    match start_apply_device_metrics(conn, cmd.id, metrics, owner) {
        Ok(Some(pending)) => EmulationCommandTaskStep::Pending(pending),
        Ok(None) => EmulationCommandTaskStep::Complete(CommandOutputPlan::success()),
        Err(error) => {
            EmulationCommandTaskStep::Complete(CommandOutputPlan::from_devtools_error(error))
        }
    }
}

fn start_clear_device_metrics_override_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> EmulationCommandTaskStep {
    if conn.browser_context.is_none()
        && conn
            .target_owner_identity_for_session(cmd.session_id)
            .is_none()
    {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({})));
    }
    if !conn.update_emulation_state_for_session_owner(cmd.session_id, |state| {
        if let Some(mut state) = state {
            state.set_emulated_device_metrics(None);
        }
    }) {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
            -31998,
            "BrowserContextNotLoaded",
        ));
    }
    let owner_scope = CommandOwnerScope::capture(conn, cmd.session_id);
    let viewport_surface = conn
        .navigation_load_inputs_for_owner(&owner_scope)
        .viewport_surface;
    if let Some(step) = native_configuration::try_start(
        conn,
        cmd,
        native_configuration::unit(moli_core::RendererPageCommand::SetViewportSurface(
            viewport_surface,
        )),
        PendingEmulationPageOperation::SetViewportSurface,
    ) {
        return step;
    }

    let Some(page) = loaded_page_mut_for_target_configuration(conn, cmd.session_id) else {
        return EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({})));
    };
    let pending_viewport = match page.start_set_viewport_surface(viewport_surface) {
        Ok(pending) => pending,
        Err(error) => {
            return EmulationCommandTaskStep::Complete(CommandOutputPlan::error(
                -32000,
                error.to_string(),
            ));
        }
    };
    EmulationCommandTaskStep::Pending(single_pending_emulation_dispatch(
        cmd.id,
        owner_scope,
        PendingEmulationPageOperation::SetViewportSurface,
        pending_viewport,
        None,
    ))
}

fn start_devtools_set_viewport_command(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    command: DevToolsSetViewportCommand,
    owner_scope: CommandOwnerScope,
) -> Result<Option<PendingEmulationCommandDispatch>, DevToolsError> {
    if conn.browser_context.is_none()
        && conn.target_owner_identity_for_owner(&owner_scope).is_none()
    {
        return Ok(None);
    }
    let metrics = set_viewport_metrics_from_command(conn, &owner_scope, &command)?;
    start_apply_device_metrics(conn, command_id, metrics, owner_scope)
}

fn record_device_metrics(
    conn: &mut CdpConnection,
    owner_scope: &CommandOwnerScope,
    metrics: &EmulatedDeviceMetrics,
) -> Result<(), DevToolsError> {
    if !conn.update_emulation_state_for_owner(owner_scope, |state| {
        if let Some(mut state) = state {
            state.set_emulated_device_metrics(Some(metrics.clone()));
        }
    }) {
        return Err(DevToolsError::new(
            DevToolsErrorKind::NoSuchTarget,
            "BrowserContextNotLoaded",
        ));
    }
    Ok(())
}

fn start_apply_device_metrics(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    metrics: EmulatedDeviceMetrics,
    owner_scope: CommandOwnerScope,
) -> Result<Option<PendingEmulationCommandDispatch>, DevToolsError> {
    record_device_metrics(conn, &owner_scope, &metrics)?;
    let Some(page) = conn
        .loaded_page_mut_for_target_configuration_for_owner(&owner_scope)
        .ok()
    else {
        return Ok(None);
    };
    let viewport_surface = Some(metrics.viewport_surface());
    let pending_viewport = page
        .start_set_viewport_surface(viewport_surface)
        .map_err(|error| DevToolsError::new(DevToolsErrorKind::Internal, error.to_string()))?;
    Ok(Some(single_pending_emulation_dispatch(
        command_id,
        owner_scope,
        PendingEmulationPageOperation::SetViewportSurface,
        pending_viewport,
        None,
    )))
}

fn set_viewport_metrics_from_command(
    conn: &CdpConnection,
    owner: &CommandOwnerScope,
    command: &DevToolsSetViewportCommand,
) -> Result<EmulatedDeviceMetrics, DevToolsError> {
    let current_metrics = conn.target_session_owner_emulated_device_metrics_for_owner(owner);
    set_viewport_metrics_from_current(current_metrics.as_ref(), command)
}

fn set_viewport_metrics_from_current(
    current_metrics: Option<&EmulatedDeviceMetrics>,
    command: &DevToolsSetViewportCommand,
) -> Result<EmulatedDeviceMetrics, DevToolsError> {
    let current = (current_metrics).map_or_else(
        EmulatedViewportSurface::default,
        crate::conn::EmulatedDeviceMetrics::viewport_surface,
    );
    let default = EmulatedViewportSurface::default();
    let (width, height) = match command.viewport {
        DevToolsViewportSetting::Unchanged => (current.inner_width, current.inner_height),
        DevToolsViewportSetting::Default => (default.inner_width, default.inner_height),
        DevToolsViewportSetting::Dimensions { width, height } => (width, height),
    };
    let device_scale_factor = match command.device_pixel_ratio {
        DevToolsDevicePixelRatioSetting::Unchanged => current.device_pixel_ratio,
        DevToolsDevicePixelRatioSetting::Default => default.device_pixel_ratio,
        DevToolsDevicePixelRatioSetting::Scale(value) => value,
    };
    if !device_scale_factor.is_finite() || device_scale_factor <= 0.0 {
        return Err(DevToolsError::new(
            DevToolsErrorKind::InvalidArgument,
            "InvalidParams",
        ));
    }
    Ok(EmulatedDeviceMetrics {
        width,
        height,
        view: None,
        outer_width: width,
        outer_height: height,
        device_scale_factor,
        screen_width: command.screen_width.unwrap_or(width),
        screen_height: command.screen_height.unwrap_or(height),
        // Preserve the existing WebDriver/BiDi headless work area. CDP device
        // emulation supplies its own available screen dimensions instead.
        screen_avail_height: command.screen_height.unwrap_or(height).min(1040),
        window_x: current.window_x,
        window_y: current.window_y,
        screen_orientation: current.screen_orientation,
    })
}

pub(crate) async fn execute_devtools_emulation_command_async(
    conn: &mut CdpConnection,
    command: AutomationCommand,
) -> Result<AutomationResult, DevToolsError> {
    match command {
        AutomationCommand::SetViewport(command) => {
            execute_devtools_set_viewport_command_async(conn, command).await
        }
        AutomationCommand::SetWindowState(command) => {
            execute_devtools_set_window_state_command_async(conn, command).await
        }
        AutomationCommand::SetClientWindowState(command) => {
            execute_devtools_set_client_window_state_command_async(conn, command).await
        }
        AutomationCommand::SetUserAgentOverride(command) => {
            execute_devtools_set_user_agent_override_command_async(conn, command).await
        }
        AutomationCommand::SetLocaleOverride(command) => {
            execute_devtools_set_locale_override_command_async(conn, command).await
        }
        AutomationCommand::SetTimezoneOverride(command) => {
            execute_devtools_set_timezone_override_command(conn, command)
        }
        AutomationCommand::SetGeolocationOverride(command) => {
            execute_devtools_set_geolocation_override_command_async(conn, command).await
        }
        AutomationCommand::SetNetworkConditions(command) => {
            execute_devtools_set_network_conditions_command_async(conn, command).await
        }
        AutomationCommand::SetExtraHeaders(command) => {
            execute_devtools_set_extra_headers_command_async(conn, command).await
        }
        _ => Err(DevToolsError::new(
            DevToolsErrorKind::Unsupported,
            "UnsupportedDevToolsCommand",
        )),
    }
}

