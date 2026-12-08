pub struct BrowserContext {
    pub id: String,
    storage_partition: BrowserContextStoragePartition,
    pub(crate) page_targets: PageTargetRegistry,
    /// Browser focus is independent of which context is selected for routing.
    pub(crate) window_is_focused: bool,
    pub(crate) named_auxiliary_targets: std::collections::HashSet<String>,
    /// Policy retained while the context has no page target yet. The first
    /// target inherits it; once targets exist, each target owns its surface.
    pub(crate) default_document_cookie_manager_surface: BrowserContextCookieManagerSurface,
    // Chromium exposes the live creator target, immutable creator frame, and
    // window.opener access as three independent TargetInfo properties.
    pub target_opener_ids: HashMap<String, String>,
    pub target_opener_frame_ids: HashMap<String, String>,
    /// Targets whose DOM Window retains script access to its opener.
    ///
    /// DevTools creator identity is stored separately in the opener maps:
    /// an implicit-noopener `_blank` target still has an `openerId`, but is
    /// intentionally absent from this set.
    pub(crate) target_can_access_opener: HashSet<String>,
    pub target_popup_ids: HashMap<String, u64>,
    pending_popup_javascript_dialogs: HashMap<u64, Vec<TargetPreparedJavaScriptDialog>>,
    pub(crate) shared_worker_targets: BTreeMap<SharedWorkerInstanceId, SharedWorkerTargetState>,
    pub(crate) dedicated_worker_targets: BTreeMap<u64, DedicatedWorkerTargetState>,
    pub(crate) service_worker_targets: BTreeMap<u64, ServiceWorkerTargetState>,
    pub(crate) service_worker_domain_sessions: BTreeSet<Option<String>>,
    pub(crate) default_extra_headers: moli_fetch::RequestHeaders,
    pub(crate) global_extra_headers: moli_fetch::RequestHeaders,
    default_browser_identity: super::BaseBrowserIdentityOverrideState,
    default_huaibao_fingerprint_profile:
        Option<Arc<moli_browser_profile::HuaibaoFingerprintProfile>>,
    default_memory_heap_size_limit: Option<u64>,
    default_worker_global_count: Option<u32>,
    default_canvas_backend: Option<moli_browser_profile::CanvasBackend>,
    pub(crate) default_auto_advance_clock: bool,
    pub(crate) default_audio_rendering: bool,
    pub(crate) default_rendering: moli_browser_profile::PageRenderingOptions,
    pub(crate) default_native_file_checksum: bool,
    pub(crate) default_country_environment: Option<std::sync::Arc<moli_browser_profile::PageEnvironmentSnapshot>>,
    environment_owner: moli_core::ProcessEnvironmentOwner,
    pub(crate) default_network_conditions: Option<EmulatedNetworkConditions>,
    pub(crate) default_geolocation_override: Option<EmulatedGeolocationOverrideState>,
    pub(crate) global_network_conditions: Option<EmulatedNetworkConditions>,
    pub(crate) global_geolocation_override: Option<EmulatedGeolocationOverrideState>,
    pub(crate) global_cache_disabled: bool,
    pub(crate) default_http_proxy_override: Option<String>,
    pub(crate) default_http_no_proxy_override: Option<String>,
    pub(crate) default_tls_verify_host_override: Option<bool>,
    pub proxy_autoconfig_url: Option<String>,
    pub proxy_socks_version: Option<u8>,
    pub(crate) default_emulated_device_metrics: Option<EmulatedDeviceMetrics>,
    pub(crate) next_default_document_start_script_id: u32,
    pub(crate) default_document_start_scripts: Vec<(String, DocumentStartScript)>,
    pub(crate) storage_quota_overrides: HashMap<String, f64>,
    pub(crate) http_cache_root: Option<PathBuf>,
    pub(crate) http_cache_max_bytes: Option<u64>,
    pub(crate) page_navigation_runtime_config: Option<NavigationRuntimeConfig>,
    renderer_output_transport_sender: Option<moli_core::RendererOutputTransportSender>,
    // Keep the sole strong per-context network owner last. Protocol teardown
    // must drop pages and NavigationEngines before this field is released.
    pub(crate) renderer_runtime_owner: Option<RendererBrowserContextRuntimeOwner>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BrowserContextStoragePartitionKind {
    ProfileBacked,
    Ephemeral,
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct BrowserContextStoragePartitionIdentity {
    kind: BrowserContextStoragePartitionKind,
    id: String,
}

#[derive(Clone)]
struct BrowserContextStoragePartition {
    identity: BrowserContextStoragePartitionIdentity,
    handles: BrowserContextStoragePartitionHandles,
}

#[derive(Clone)]
pub(crate) struct BrowserContextStoragePartitionHandles {
    cookie_store: SharedBrowserCookieStore,
    web_storage_store: SharedWebStorageStore,
    indexed_db_manager: SharedIndexedDbManager,
    storage_bucket_store: SharedStorageBucketStore,
}

#[derive(Clone)]
pub(crate) struct BrowserContextResourceStorageHandles {
    pub(crate) cookie_store: SharedBrowserCookieStore,
    pub(crate) web_storage_store: SharedWebStorageStore,
    pub(crate) session_storage_store: SharedWebStorageStore,
}

#[derive(Clone)]
pub(crate) struct BrowserContextPageStorageHandles {
    pub(crate) cookie_store: SharedBrowserCookieStore,
    pub(crate) web_storage_store: SharedWebStorageStore,
    pub(crate) session_storage_store: SharedWebStorageStore,
    pub(crate) indexed_db_manager: Option<WeakIndexedDbManager>,
    pub(crate) storage_bucket_store: Option<SharedStorageBucketStore>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) struct BrowserContextOriginStorageUsage {
    pub(crate) local_storage_usage: u64,
    pub(crate) indexed_db_usage: u64,
    pub(crate) storage_buckets_usage: u64,
    pub(crate) total_usage: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct SiteDataClearOptions {
    pub cookies: bool,
    pub local_storage: bool,
    pub indexed_db: bool,
    pub storage_buckets: bool,
    pub http_cache: bool,
}

impl std::fmt::Debug for BrowserContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BrowserContext")
            .field("id", &self.id)
            .field("storage_partition", &self.storage_partition)
            .field("active_target_id", &self.active_target_id())
            .field("active_session_id", &self.active_session_id())
            .field("has_loaded_page", &self.has_loaded_page())
            .finish_non_exhaustive()
    }
}

fn usize_to_u64_saturating(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

fn materialized_initial_empty_document_missing_page_error(
    target_id: &str,
    owner_state: &TargetOwnerState,
    has_loaded_page: bool,
) -> Option<String> {
    if owner_state.has_materialized_current_initial_empty_document() && !has_loaded_page {
        return Some(format!(
            "TargetInitialEmptyDocumentMissingPage: target {target_id} has materialized current initial empty document without loaded Page"
        ));
    }
    None
}

