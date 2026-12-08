use crate::automation::{
    AutomationCommand, AutomationResult, DevToolsDevicePixelRatioSetting, DevToolsError,
    DevToolsErrorKind, DevToolsGeolocationOverride, DevToolsGeolocationOverrideState,
    DevToolsNetworkConditions, DevToolsSetClientWindowStateCommand,
    DevToolsSetClientWindowStateResult, DevToolsSetExtraHeadersCommand,
    DevToolsSetGeolocationOverrideCommand, DevToolsSetLocaleOverrideCommand,
    DevToolsSetNetworkConditionsCommand, DevToolsSetTimezoneOverrideCommand,
    DevToolsSetUserAgentOverrideCommand, DevToolsSetViewportCommand, DevToolsTargetId,
    DevToolsViewportSetting, DevToolsWindowState,
};
use crate::conn::{
    BrowserContext, CdpConnection, CdpSessionRoute, Cmd, CommandOwnerScope, EmulatedDeviceMetrics,
    EmulatedGeolocationOverrideState, EmulatedViewportSurface, RendererCommandCorrelation,
    RendererCommandDescriptor, RuntimeInspectorAsyncCompletionReceiver, TargetWindowSurfaceState,
};
use crate::domains::actions::EmulationAction;
use crate::domains::command_output::CommandOutputPlan;
use moli_core::page::{
    CompletedDevToolsIoCommandDispatch, CompletedPageCommand, PendingDevToolsIoCommandDispatch,
    PendingPageCommand,
};
use serde_json::json;

mod device;
mod external_profile;
mod media;
mod native_configuration;
mod page_session;
mod params;
#[cfg(test)]
mod tests;

include!("emulation/dispatch.rs");
include!("emulation/commands.rs");
include!("emulation/network.rs");
include!("emulation/environment.rs");
include!("emulation/surface.rs");
