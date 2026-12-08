#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererDragDataItem {
    pub mime_type: String,
    pub data: String,
    pub title: Option<String>,
    pub base_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RendererDraggedFile {
    pub bytes: Vec<u8>,
    pub mime_type: String,
    pub name: String,
    pub last_modified: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RendererDraggedDirectory {
    pub name: String,
    pub files: Vec<RendererDraggedFile>,
    pub directories: Vec<RendererDraggedDirectory>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RendererDragData {
    pub items: Vec<RendererDragDataItem>,
    pub files: Vec<RendererDraggedFile>,
    pub directories: Vec<RendererDraggedDirectory>,
    pub drag_operations_mask: i32,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RendererInputDispatchOutcome {
    pub handled: bool,
    pub triggered_top_level_navigation: bool,
    pub pending_download: Option<RendererPendingDownloadActivation>,
    pub pending_file_chooser: Option<RendererPendingFileChooserActivation>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RendererPointerEventProperties {
    pub pointer_id: i32,
    pub pointer_type: String,
    pub pressure: f64,
    pub tangential_pressure: f64,
    pub tilt_x: f64,
    pub tilt_y: f64,
    pub twist: f64,
}

impl Default for RendererPointerEventProperties {
    fn default() -> Self {
        Self {
            pointer_id: 1,
            pointer_type: "mouse".to_owned(),
            pressure: 0.0,
            tangential_pressure: 0.0,
            tilt_x: 0.0,
            tilt_y: 0.0,
            twist: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RendererTouchPoint {
    pub id: i32,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererPendingWindowOpenEvent {
    pub url: String,
    pub window_name: String,
    pub window_features: Vec<String>,
    pub user_gesture: bool,
}

impl RendererPendingWindowOpenEvent {
    pub fn browser_window(url: &str, window_name: &str, user_gesture: bool) -> Self {
        Self {
            url: url.to_owned(),
            window_name: if window_name.is_empty() {
                "_blank".to_owned()
            } else {
                window_name.to_owned()
            },
            window_features: ["menubar", "toolbar", "status", "scrollbars", "resizable"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            user_gesture,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererSharedWorkerTargetInfo {
    pub owner_local_host_id: super::RendererOwnerLocalHostId,
    pub instance_id: SharedWorkerInstanceId,
    pub url: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererSharedWorkerConsoleMessage {
    pub message: String,
    pub args: Vec<Value>,
    pub stack: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RendererSharedWorkerTargetEvent {
    Created(RendererSharedWorkerTargetInfo),
    Destroyed {
        instance_id: SharedWorkerInstanceId,
    },
    Console {
        instance_id: SharedWorkerInstanceId,
        message: RendererSharedWorkerConsoleMessage,
    },
    #[cfg(feature = "devtools-protocol")]
    RuntimeInspectorMessages {
        instance_id: SharedWorkerInstanceId,
        inspector_session_id: Option<String>,
        messages: Vec<RendererRuntimeInspectorMessage>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererDedicatedWorkerTargetInfo {
    pub owner_local_host_id: super::RendererOwnerLocalHostId,
    pub page_id: super::PageId,
    pub instance_id: u64,
    pub request_url: String,
    pub document_url: String,
    pub name: String,
}

/// Page-owned lifecycle facts for one DedicatedWorker target.
///
/// Chromium publishes the initial main-script request through the creator
/// Page's Network agent, but publishes the response and terminal event through
/// the Worker target's Network agent. Keeping the response on this target
/// event stream lets protocol preserve that split without manufacturing a
/// complete Page subresource record.
#[derive(Debug, Clone)]
pub enum RendererDedicatedWorkerTargetEvent {
    Created(RendererDedicatedWorkerTargetInfo),
    ScriptLoaded {
        instance_id: u64,
        script_url: String,
        response: Box<crate::protocol_types::NavigationResponse>,
    },
    ScriptLoadFailed {
        instance_id: u64,
        script_url: String,
        error_message: String,
        response: Option<Box<crate::protocol_types::NavigationResponse>>,
    },
    Console {
        instance_id: u64,
        message: RendererSharedWorkerConsoleMessage,
    },
    #[cfg(feature = "devtools-protocol")]
    RuntimeInspectorMessages {
        instance_id: u64,
        inspector_session_id: Option<String>,
        messages: Vec<RendererRuntimeInspectorMessage>,
    },
    Destroyed {
        instance_id: u64,
    },
}

impl PartialEq for RendererDedicatedWorkerTargetEvent {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Created(left), Self::Created(right)) => left == right,
            (
                Self::ScriptLoaded {
                    instance_id: left_instance,
                    script_url: left_url,
                    response: left_response,
                },
                Self::ScriptLoaded {
                    instance_id: right_instance,
                    script_url: right_url,
                    response: right_response,
                },
            ) => {
                left_instance == right_instance
                    && left_url == right_url
                    && dedicated_worker_navigation_response_eq(left_response, right_response)
            }
            (
                Self::ScriptLoadFailed {
                    instance_id: left_instance,
                    script_url: left_url,
                    error_message: left_error,
                    response: left_response,
                },
                Self::ScriptLoadFailed {
                    instance_id: right_instance,
                    script_url: right_url,
                    error_message: right_error,
                    response: right_response,
                },
            ) => {
                left_instance == right_instance
                    && left_url == right_url
                    && left_error == right_error
                    && match (left_response, right_response) {
                        (Some(left), Some(right)) => {
                            dedicated_worker_navigation_response_eq(left, right)
                        }
                        (None, None) => true,
                        _ => false,
                    }
            }
            (
                Self::Console {
                    instance_id: left_instance,
                    message: left_message,
                },
                Self::Console {
                    instance_id: right_instance,
                    message: right_message,
                },
            ) => left_instance == right_instance && left_message == right_message,
            #[cfg(feature = "devtools-protocol")]
            (
                Self::RuntimeInspectorMessages {
                    instance_id: left_instance,
                    inspector_session_id: left_session,
                    messages: left_messages,
                },
                Self::RuntimeInspectorMessages {
                    instance_id: right_instance,
                    inspector_session_id: right_session,
                    messages: right_messages,
                },
            ) => {
                left_instance == right_instance
                    && left_session == right_session
                    && left_messages == right_messages
            }
            (
                Self::Destroyed {
                    instance_id: left_instance,
                },
                Self::Destroyed {
                    instance_id: right_instance,
                },
            ) => left_instance == right_instance,
            _ => false,
        }
    }
}

fn dedicated_worker_navigation_response_eq(
    left: &crate::protocol_types::NavigationResponse,
    right: &crate::protocol_types::NavigationResponse,
) -> bool {
    left.final_url == right.final_url
        && left.status == right.status
        && left.headers == right.headers
        && left.body_bytes() == right.body_bytes()
        && left.request_cookie_report == right.request_cookie_report
        && left.cookie_set_reports == right.cookie_set_reports
        && left.redirected == right.redirected
        && left.redirect_chain == right.redirect_chain
        && left.from_cache == right.from_cache
        && left.negotiated_http_version == right.negotiated_http_version
        && left.network_request_headers() == right.network_request_headers()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererServiceWorkerTargetInfo {
    pub registration_id: u64,
    pub version_id: u64,
    pub script_url: String,
    pub scope_url: String,
    pub status: RendererServiceWorkerVersionStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RendererServiceWorkerVersionStatus {
    New,
    Installing,
    Installed,
    Activating,
    Activated,
    Redundant,
}

impl RendererServiceWorkerVersionStatus {
    pub fn as_cdp_str(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Installing => "installing",
            Self::Installed => "installed",
            Self::Activating => "activating",
            Self::Activated => "activated",
            Self::Redundant => "redundant",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererServiceWorkerConsoleMessage {
    pub message: String,
    pub args: Vec<Value>,
    pub stack: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererServiceWorkerExceptionMessage {
    pub message: String,
    pub filename: String,
    pub lineno: u32,
    pub colno: u32,
    pub event_kind: String,
    pub phase: String,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererServiceWorkerFetchDiagnostic {
    pub internal_id: u64,
    pub document_url: String,
    pub request_url: String,
    pub method: String,
    pub request_headers: Vec<(String, String)>,
    pub request_body: Option<String>,
    pub destination: String,
    pub result: RendererServiceWorkerFetchDiagnosticResult,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RendererServiceWorkerFetchDiagnosticResult {
    Fallback,
    Response {
        final_url: String,
        status: u16,
        status_text: String,
        response_headers: Vec<(String, Vec<u8>)>,
        body_len: usize,
    },
    Failure {
        message: String,
    },
}

/// Renderer facts for one stable ServiceWorker version target.
///
/// `version_id` survives worker restarts. Run-specific facts carry the opaque
/// identity created by the renderer's ServiceWorker runtime authority;
/// protocol consumers must never reconstruct a run from a scalar generation.
/// `VersionUpdated` never manufactures a run. `Destroyed` is a version-level
/// terminal but snapshots the exact active run, when one exists, so a delayed
/// terminal cannot retire a restarted worker beneath the same version id.
#[derive(Debug, Clone, PartialEq)]
pub enum RendererServiceWorkerTargetEvent {
    Created {
        info: RendererServiceWorkerTargetInfo,
        /// Exact run already owned by a live worker host when this stable
        /// version target is first exposed. Restored stopped versions carry
        /// `None`; target creation alone must never manufacture a run.
        active_run: Option<super::RendererServiceWorkerRunIdentity>,
    },
    Started {
        version_id: u64,
        run: super::RendererServiceWorkerRunIdentity,
    },
    Stopped {
        version_id: u64,
        run: super::RendererServiceWorkerRunIdentity,
        reason: String,
    },
    Destroyed {
        version_id: u64,
        active_run: Option<super::RendererServiceWorkerRunIdentity>,
    },
    VersionUpdated {
        version_id: u64,
        status: RendererServiceWorkerVersionStatus,
    },
    Console {
        version_id: u64,
        run: super::RendererServiceWorkerRunIdentity,
        message: RendererServiceWorkerConsoleMessage,
    },
    Exception {
        version_id: u64,
        run: super::RendererServiceWorkerRunIdentity,
        message: RendererServiceWorkerExceptionMessage,
    },
    FetchDiagnostic {
        version_id: u64,
        run: super::RendererServiceWorkerRunIdentity,
        diagnostic: RendererServiceWorkerFetchDiagnostic,
    },
    #[cfg(feature = "devtools-protocol")]
    RuntimeInspectorMessages {
        version_id: u64,
        run: super::RendererServiceWorkerRunIdentity,
        inspector_session_id: Option<String>,
        messages: Vec<RendererRuntimeInspectorMessage>,
    },
}
