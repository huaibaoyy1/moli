pub(crate) struct PendingEmulationCommandDispatch {
    command_id: Option<u64>,
    session_id: Option<String>,
    pending: PendingEmulationRendererDispatch,
}

pub(crate) struct CompletedEmulationCommandDispatch {
    command_id: Option<u64>,
    session_id: Option<String>,
    completed: CompletedEmulationRendererDispatch,
}

enum PendingEmulationRendererDispatch {
    HuaibaoPageOptions(tokio::task::JoinHandle<Result<external_profile::PreparedPageOptions, String>>),
    Pages(Vec<PendingEmulationPageCommand>),
    IoAdapterReply(PendingDevToolsIoCommandDispatch),
    IoSessionOutput {
        pending: PendingDevToolsIoCommandDispatch,
        correlation: RendererCommandCorrelation,
    },
}

enum CompletedEmulationRendererDispatch {
    HuaibaoPageOptions(Result<external_profile::PreparedPageOptions, (i32, String)>),
    Pages(Vec<CompletedEmulationPageCommand>),
    IoAdapterReply(Result<CompletedDevToolsIoCommandDispatch, String>),
    IoSessionOutput {
        completed: Result<CompletedDevToolsIoCommandDispatch, String>,
        correlation: RendererCommandCorrelation,
    },
}

struct PendingEmulationPageCommand {
    target: PendingEmulationPageTarget,
    operation: PendingEmulationPageOperation,
    pending: PendingPageCommand,
    runtime_response_rx: Option<RuntimeInspectorAsyncCompletionReceiver>,
}

struct CompletedEmulationPageCommand {
    target: PendingEmulationPageTarget,
    operation: PendingEmulationPageOperation,
    dispatched_attachment_id: Option<moli_core::page::RendererAgentAttachmentId>,
    completed: Result<CompletedPageCommand, String>,
}

#[derive(Clone)]
enum PendingEmulationPageTarget {
    SessionOwner {
        owner_scope: CommandOwnerScope,
    },
    BrowserContextTarget {
        browser_context_id: String,
        target_id: String,
    },
}

pub(crate) enum EmulationCommandTaskStep {
    Native(Box<crate::domains::native::PendingNativeCommand>),
    Pending(PendingEmulationCommandDispatch),
    Complete(CommandOutputPlan),
}

enum PendingEmulationPageOperation {
    SetExtraHttpHeaders,
    SetNetworkConditions,
    SetIdleOverride,
    SetNavigatorOverrides,
    SetNavigatorAndDocumentActivity,
    SetEmulatedMedia,
    SetScrollbarsHidden,
    SetViewportSurface,
    SetUserAgentLoader,
    ReplaceBrowserResourceRuntime,
}

impl PendingEmulationPageOperation {
    fn has_authoritative_replay_state(&self) -> bool {
        match self {
            Self::SetExtraHttpHeaders
            | Self::SetNavigatorOverrides
            | Self::SetNavigatorAndDocumentActivity
            | Self::SetNetworkConditions
            | Self::SetEmulatedMedia
            | Self::SetScrollbarsHidden
            | Self::SetViewportSurface
            | Self::SetUserAgentLoader
            | Self::ReplaceBrowserResourceRuntime => true,
            // Chromium owns this state on RenderFrameHostImpl::IdleManager.
            // It can survive same-site RFH reuse, but it is not target policy
            // that may be replayed after an arbitrary attachment replacement.
            Self::SetIdleOverride => false,
        }
    }
}

impl PendingEmulationCommandDispatch {
    /// 无额外参数；在协议actor外等待renderer或纯文件准备，返回完成消息；错误保留交回actor，不借用连接状态。
    pub(crate) async fn wait(self) -> CompletedEmulationCommandDispatch {
        let completed = match self.pending {
            PendingEmulationRendererDispatch::HuaibaoPageOptions(pending) => {
                CompletedEmulationRendererDispatch::HuaibaoPageOptions(pending.await.map_err(|error| (-32000, error.to_string())).and_then(|result| result.map_err(|error| (-32602, error))))
            }
            PendingEmulationRendererDispatch::Pages(pending_pages) => {
                let mut completed = Vec::with_capacity(pending_pages.len());
                for pending in pending_pages {
                    let PendingEmulationPageCommand {
                        target,
                        operation,
                        pending,
                        runtime_response_rx,
                    } = pending;
                    let dispatched_attachment_id = pending.renderer_agent_attachment_id();
                    let completed_page = pending.wait().await.map_err(|error| error.to_string());
                    if completed_page.is_ok()
                        && let Some(response_rx) = runtime_response_rx
                    {
                        let _ = response_rx.await;
                    }
                    completed.push(CompletedEmulationPageCommand {
                        target,
                        operation,
                        dispatched_attachment_id,
                        completed: completed_page,
                    });
                }
                CompletedEmulationRendererDispatch::Pages(completed)
            }
            PendingEmulationRendererDispatch::IoAdapterReply(pending) => {
                CompletedEmulationRendererDispatch::IoAdapterReply(
                    pending.wait().await.map_err(|error| error.to_string()),
                )
            }
            PendingEmulationRendererDispatch::IoSessionOutput {
                pending,
                correlation,
            } => CompletedEmulationRendererDispatch::IoSessionOutput {
                completed: pending.wait().await.map_err(|error| error.to_string()),
                correlation,
            },
        };
        CompletedEmulationCommandDispatch {
            command_id: self.command_id,
            session_id: self.session_id,
            completed,
        }
    }
}

impl CompletedEmulationCommandDispatch {
    pub(crate) fn command_id(&self) -> Option<u64> {
        self.command_id
    }

    pub(crate) fn session_id(&self) -> Option<&str> {
        self.session_id.as_deref()
    }
}

pub(crate) fn try_start_emulation_command_dispatch(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> Option<EmulationCommandTaskStep> {
    match cmd.parse_action::<EmulationAction>() {
        Some(EmulationAction::Enable | EmulationAction::Disable) => Some(
            EmulationCommandTaskStep::Complete(CommandOutputPlan::result(json!({}))),
        ),
        Some(EmulationAction::SetFocusEmulationEnabled) => {
            Some(start_focus_emulation_enabled_command(conn, cmd))
        }
        Some(EmulationAction::SetDeviceMetricsOverride) => {
            Some(start_device_metrics_override_command(conn, cmd))
        }
        Some(EmulationAction::ClearDeviceMetricsOverride) => {
            Some(start_clear_device_metrics_override_command(conn, cmd))
        }
        Some(EmulationAction::SetCpuThrottlingRate) => Some(EmulationCommandTaskStep::Complete(
            cpu_throttling_rate_command_output_plan(cmd),
        )),
        Some(EmulationAction::SetAutomationOverride) => {
            Some(start_automation_override_command(conn, cmd))
        }
        Some(EmulationAction::SetDataSaverOverride) => {
            Some(start_data_saver_override_command(conn, cmd))
        }
        Some(EmulationAction::SetHardwareConcurrencyOverride) => {
            Some(start_hardware_concurrency_override_command(conn, cmd))
        }
        Some(EmulationAction::SetTouchEmulationEnabled) => {
            Some(start_touch_emulation_enabled_command(conn, cmd))
        }
        Some(EmulationAction::SetEmitTouchEventsForMouse) => {
            Some(EmulationCommandTaskStep::Complete(
                emit_touch_events_for_mouse_command_output_plan(conn, cmd),
            ))
        }
        Some(EmulationAction::SetScriptExecutionDisabled) => {
            Some(start_script_execution_disabled_command(conn, cmd))
        }
        Some(EmulationAction::SetScrollbarsHidden) => {
            Some(start_scrollbars_hidden_command(conn, cmd))
        }
        Some(EmulationAction::SetGeolocationOverride) => {
            Some(start_geolocation_override_command(conn, cmd))
        }
        Some(EmulationAction::ClearGeolocationOverride) => {
            Some(start_clear_geolocation_override_command(conn, cmd))
        }
        Some(EmulationAction::SetIdleOverride) => Some(start_idle_override_command(conn, cmd)),
        Some(EmulationAction::ClearIdleOverride) => {
            Some(start_clear_idle_override_command(conn, cmd))
        }
        Some(EmulationAction::SetLocaleOverride) => Some(start_locale_override_command(conn, cmd)),
        Some(EmulationAction::SetTimezoneOverride) => {
            Some(start_timezone_override_command(conn, cmd))
        }
        Some(EmulationAction::SetUserAgentOverride) => {
            Some(start_user_agent_override_command(conn, cmd))
        }
        Some(EmulationAction::SetHuaibaoPageOptions) => {
            Some(external_profile::start(conn, cmd))
        }
        Some(EmulationAction::SetEmulatedMedia) => Some(start_emulated_media_command(conn, cmd)),
        Some(EmulationAction::SetDefaultBackgroundColorOverride) => Some(
            EmulationCommandTaskStep::Complete(default_background_color_command(conn, cmd)),
        ),
        None => Some(EmulationCommandTaskStep::Complete(
            CommandOutputPlan::error(-32601, "UnknownMethod"),
        )),
    }
}

