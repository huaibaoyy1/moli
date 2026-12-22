/// Identifies the renderer realm that invoked one Runtime binding.
///
/// The realm generation is the renderer's opaque runtime-observable context
/// token, not a protocol execution-context id. It is only exact together with
/// the installed Page generation carried by the protocol prepared batch.
/// Keeping it on the call prevents a delayed consumer from reinterpreting the
/// call through whichever realm currently reuses the public context id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RuntimeBindingCallSourceIdentity {
    local_window_id: u64,
    realm_generation: u64,
}

impl RuntimeBindingCallSourceIdentity {
    pub const fn new(local_window_id: u64, realm_generation: u64) -> Self {
        Self {
            local_window_id,
            realm_generation,
        }
    }

    pub const fn local_window_id(self) -> u64 {
        self.local_window_id
    }

    pub const fn realm_generation(self) -> u64 {
        self.realm_generation
    }
}

/// One Runtime binding invocation frozen at the renderer callback boundary.
///
/// `execution_context_id` is the public compatibility id emitted to CDP.
/// `source` is the opaque renderer identity that proves which realm produced
/// it; consumers must not recompute either value from current Page state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRuntimeBindingCall {
    pub source: RuntimeBindingCallSourceIdentity,
    pub name: String,
    pub payload: String,
    pub execution_context_id: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeBindingRegistration {
    /// Renderer DevTools session that owns this binding when it is part of an
    /// aggregate Page snapshot. Session-local Inspector configuration leaves
    /// this as `None` because the containing session is already authoritative.
    pub devtools_session: Option<DevToolsSessionKey>,
    pub name: String,
    pub execution_context_name: Option<String>,
}

impl RuntimeBindingRegistration {
    pub fn with_devtools_session(&self, devtools_session: DevToolsSessionKey) -> Self {
        let mut binding = self.clone();
        binding.devtools_session = Some(devtools_session);
        binding
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RuntimeContextRestoreEvent {
    Created(RuntimeExecutionContextRestoreEvent),
    Destroyed(RuntimeExecutionContextRestoreEvent),
    Cleared(RuntimeExecutionContextsClearedRestoreEvent),
}

impl RuntimeContextRestoreEvent {
    pub fn from_v8_inspector_message(message: Value) -> Option<Self> {
        match message["method"].as_str()? {
            "Runtime.executionContextCreated" => Some(Self::Created(
                RuntimeExecutionContextRestoreEvent::created_from_v8_inspector_params(
                    message["params"].clone(),
                ),
            )),
            "Runtime.executionContextDestroyed" => Some(Self::Destroyed(
                RuntimeExecutionContextRestoreEvent::destroyed_from_v8_inspector_params(
                    message["params"].clone(),
                ),
            )),
            "Runtime.executionContextsCleared" => Some(Self::Cleared(
                RuntimeExecutionContextsClearedRestoreEvent {},
            )),
            _ => None,
        }
    }

    pub fn execution_context_created_id(&self) -> Option<i64> {
        match self {
            Self::Created(event) => event.context_id,
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeExecutionContextRestoreEvent {
    pub context_id: Option<i64>,
    pub realm_id: Option<String>,
    pub frame_id: Option<String>,
    pub origin: Option<String>,
    pub name: Option<String>,
    pub is_default: Option<bool>,
    pub context_type: Option<String>,
    pub grant_universal_access: Option<bool>,
}

impl RuntimeExecutionContextRestoreEvent {
    fn created_from_v8_inspector_params(params: Value) -> Self {
        let context = &params["context"];
        let aux_data = &context["auxData"];
        Self {
            context_id: context["id"].as_i64(),
            realm_id: context["uniqueId"].as_str().map(str::to_owned),
            frame_id: aux_data["frameId"].as_str().map(str::to_owned),
            origin: context["origin"].as_str().map(str::to_owned),
            name: context["name"].as_str().map(str::to_owned),
            is_default: aux_data["isDefault"].as_bool(),
            context_type: aux_data["type"].as_str().map(str::to_owned),
            grant_universal_access: aux_data["grantUniversalAccess"].as_bool(),
        }
    }

    fn destroyed_from_v8_inspector_params(params: Value) -> Self {
        Self {
            context_id: params["executionContextId"].as_i64(),
            realm_id: params["executionContextUniqueId"]
                .as_str()
                .map(str::to_owned),
            frame_id: None,
            origin: None,
            name: None,
            is_default: None,
            context_type: None,
            grant_universal_access: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeExecutionContextsClearedRestoreEvent {}

#[derive(Debug, Clone, PartialEq)]
pub struct PermissionOverrideRegistration {
    pub permission: Value,
    pub setting: String,
    pub origin: Option<String>,
    pub embedded_origin: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeIsolatedWorldDefinition {
    pub name: String,
    pub grant_universal_access: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EmulatedMediaOverrides {
    pub media: Option<String>,
    pub color_scheme: Option<String>,
    pub reduced_motion: Option<String>,
    pub reduced_transparency: Option<String>,
    pub forced_colors: Option<String>,
    pub contrast: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmulatedIdleOverride {
    pub is_user_active: bool,
    pub is_screen_unlocked: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportSurface {
    pub inner_width: u32,
    pub inner_height: u32,
    pub outer_width: u32,
    pub outer_height: u32,
    pub device_pixel_ratio: f64,
    pub screen_width: u32,
    pub screen_height: u32,
    pub screen_avail_width: u32,
    pub screen_avail_height: u32,
    pub window_x: i32,
    pub window_y: i32,
    pub screen_orientation: ScreenOrientation,
    /// Presentation of the native widget, independent of the CSS layout size.
    pub emulated_view: Option<EmulatedView>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EmulatedView {
    pub width: u32,
    pub height: u32,
    pub scale: f64,
    /// The compositor keeps its native DPR even when CSS reports an override.
    pub native_device_pixel_ratio: f64,
    pub viewport: Option<EmulatedViewport>,
}

/// Page-coordinate origin and scale of a forced compositor viewport. Its
/// requested extent is already accounted for in the native widget dimensions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EmulatedViewport {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
}

impl ViewportSurface {
    pub fn visible_size(self) -> (u32, u32) {
        self.emulated_view
            .map_or((self.inner_width, self.inner_height), |view| {
                (view.width, view.height)
            })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenOrientation {
    pub kind: &'static str,
    pub angle: u16,
}

impl Default for ScreenOrientation {
    fn default() -> Self {
        let profile = moli_browser_profile::DEFAULT_WINDOW_SURFACE_PROFILE;
        Self {
            kind: profile.orientation_type,
            angle: profile.orientation_angle as u16,
        }
    }
}

impl Default for ViewportSurface {
    fn default() -> Self {
        let profile = moli_browser_profile::DEFAULT_WINDOW_SURFACE_PROFILE;
        Self {
            inner_width: profile.inner_width as u32,
            inner_height: profile.inner_height as u32,
            outer_width: profile.inner_width as u32,
            outer_height: profile.inner_height as u32,
            device_pixel_ratio: profile.device_pixel_ratio,
            screen_width: profile.screen_width as u32,
            screen_height: profile.screen_height as u32,
            screen_avail_width: profile.screen_avail_width as u32,
            screen_avail_height: profile.screen_avail_height as u32,
            // Chrome 首个窗口的默认摆放位置。
            window_x: 10,
            window_y: 10,
            screen_orientation: Default::default(),
            emulated_view: None,
        }
    }
}

impl From<moli_browser_profile::FingerprintViewport> for ViewportSurface {
    /// 把已校验的基础指纹几何映射为原生视口；value为准备器输出，返回完整表面，无错误；不改变full模式的旧行为。
    fn from(value: moli_browser_profile::FingerprintViewport) -> Self {
        let base = Self::default();
        Self { inner_width: value.width, inner_height: value.height, device_pixel_ratio: value.dpr, screen_width: value.screen_width, screen_height: value.screen_height, screen_avail_width: value.screen_width, screen_avail_height: value.screen_height,
            emulated_view: Some(EmulatedView { width: value.width, height: value.height, scale: 1.0, native_device_pixel_ratio: base.device_pixel_ratio, viewport: None }), ..base }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ChildFrameTreeSnapshot {
    pub frame_id: String,
    #[serde(default)]
    pub loader_id: String,
    pub name: Option<String>,
    #[serde(default)]
    pub owner_element_id: Option<String>,
    pub url: String,
    #[serde(default)]
    pub storage_key: String,
    #[serde(default)]
    pub security_origin_inherited: bool,
    #[serde(default)]
    pub security_origin_opaque: bool,
    #[serde(default)]
    pub child_frames: Vec<ChildFrameTreeSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct ChildFrameAttachmentSnapshot {
    pub frame_id: String,
    #[serde(default)]
    pub parent_frame_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct ChildFrameDocumentOpenedSnapshot {
    pub frame_id: String,
    #[serde(default)]
    pub parent_frame_id: Option<String>,
    #[serde(default)]
    pub loader_id: Option<String>,
    pub name: Option<String>,
    pub url: String,
    #[serde(default)]
    pub security_origin_inherited: bool,
    #[serde(default)]
    pub security_origin_opaque: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct ChildFrameDetachmentSnapshot {
    pub frame_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub enum ChildFrameTreeEventSnapshot {
    Attached(ChildFrameAttachmentSnapshot),
    Detached(ChildFrameDetachmentSnapshot),
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct ChildFrameNavigationSnapshot {
    pub frame_id: String,
    #[serde(default)]
    pub parent_frame_id: Option<String>,
    #[serde(default)]
    pub loader_id: Option<String>,
    pub name: Option<String>,
    pub url: String,
    #[serde(default)]
    pub document_open_replacement: bool,
    #[serde(default)]
    pub security_origin_inherited: bool,
    #[serde(default)]
    pub security_origin_opaque: bool,
    #[serde(default)]
    pub document_network: Option<ChildFrameDocumentNetworkSnapshot>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct ChildFrameDocumentNetworkSnapshot {
    pub request_url: String,
    pub request_method: String,
    #[serde(default)]
    pub request_headers: Vec<(String, String)>,
    pub final_url: String,
    pub status: u16,
    #[serde(default)]
    pub response_headers: Vec<(String, Vec<u8>)>,
    #[serde(default)]
    pub encoded_data_length: usize,
    /// Exact in-process response body source for protocol consumers.
    ///
    /// Renderer/protocol transport shares this carrier without copying the
    /// complete payload. Serialized snapshots retain their historical wire
    /// shape and therefore deserialize without a body source.
    #[serde(skip)]
    pub response_body: Option<SubresourceResponseBody>,
    #[serde(default)]
    pub from_cache: bool,
}

/// A completed child main-resource request whose Network facts remain
/// observable even though its navigation no longer owns the current child
/// Document.
///
/// Keeping this separate from `ChildFrameNavigationSnapshot` prevents a stale
/// response from synthesizing a navigation commit or lifecycle terminal.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct ChildFrameDocumentNetworkActivitySnapshot {
    pub frame_id: String,
    #[serde(default)]
    pub parent_frame_id: Option<String>,
    pub loader_id: String,
    pub snapshot: ChildFrameDocumentNetworkSnapshot,
}

