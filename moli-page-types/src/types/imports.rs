#[path = "../document_activity.rs"]
mod document_activity;
#[path = "../document_settings.rs"]
mod document_settings;
#[path = "../inspector_identity.rs"]
mod inspector_identity;
#[cfg(any(test, feature = "devtools-protocol"))]
#[path = "../inspector_state.rs"]
mod inspector_state;
#[path = "../layout.rs"]
mod layout;
#[path = "../navigation_history.rs"]
mod navigation_history;
#[path = "../navigator_overrides.rs"]
mod navigator_overrides;
#[path = "../renderer_transport_memory.rs"]
mod renderer_transport_memory;
#[path = "../session_history.rs"]
mod session_history;
#[path = "../web_mcp.rs"]
mod web_mcp;

pub use session_history::{SessionHistoryCommit, SessionHistorySeed, SessionHistoryUpdate};
pub use web_mcp::{
    RendererWebMcpAnnotations, RendererWebMcpCommand, RendererWebMcpError, RendererWebMcpEvent,
    RendererWebMcpNavigation, RendererWebMcpObservation, RendererWebMcpResult, RendererWebMcpTool,
    RendererWebMcpToolId,
};

use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
    io::{self, Write},
    sync::Arc,
};

use moli_disk_pool::{DiskData, DiskPool};
use moli_parkable_image::ParkableImage;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use http_auth::parser::ChallengeParser;
use moli_cookie_jar::{StoredCookieQueryReport, StoredCookieSetReport};
use moli_dom::NodeId;
use moli_fetch::{
    NegotiatedHttpVersion, NetworkRequestExtraInfo, NetworkResponseExtraInfo, RedirectInfo,
    RequestAuth, RequestAuthScheme, RequestAuthTarget, Response, ResponseBody, ResponseHead,
};
use moli_web_mime::{extract_response_mime_essence, is_json_mime};

const SUBRESOURCE_RESPONSE_BODY_MEMORY_LIMIT: usize = 1024 * 1024;

pub use document_activity::DocumentActivity;
pub use document_settings::DocumentSettings;
pub use inspector_identity::{
    DevToolsSessionKey, FrontendCommandId, RendererAgentAttachmentId, RendererCallId,
    RendererCallIdOutOfRange, RendererDevToolsAgentToken, RendererDevToolsCommandId,
    RendererInspectorResponseDelivery,
};
pub use layout::{LayoutConfiguration, LayoutPolicy};
pub use navigator_overrides::{
    GeolocationPositionOverride, NavigatorOverrides,
    NavigatorQueryOverrides,
};


#[cfg(any(test, feature = "devtools-protocol"))]
pub use navigator_overrides::NavigatorEmulationSessions;
