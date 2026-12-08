use super::*;

#[derive(Debug, Clone)]
pub(super) struct DocumentPageLoadOptions {
    pub resource_source: CommittedDocumentResourceSource,
    pub root_frame_id: Option<String>,
    pub main_document_commit: Option<RendererMainDocumentCommit>,
    pub requested_url: Url,
    pub final_url: Url,
    pub navigation_initiator_url: Option<Url>,
    pub redirected: bool,
    pub redirect_count: usize,
    pub response_status: u16,
    pub response_headers: Vec<(String, Vec<u8>)>,
    pub response_body: String,
    pub document_start_scripts: Vec<DocumentStartScript>,
    #[cfg(any(test, feature = "devtools-protocol"))]
    pub runtime_bindings: Vec<crate::page::RuntimeBindingRegistration>,
    #[cfg(any(test, feature = "devtools-protocol"))]
    pub runtime_inspector_session_restore_snapshots: Vec<RendererInspectorSessionRestoreSnapshot>,
    pub extra_http_headers: moli_fetch::RequestHeaders,
    pub script_execution_disabled: bool,
    pub bypass_content_security_policy: bool,
    pub emulated_media: EmulatedMediaOverrides,
    pub viewport_surface: Option<ViewportSurface>,
    pub network_offline: bool,
    pub blocked_url_patterns: Vec<String>,
    pub fetch_subresource_interception_enabled: bool,
    pub fetch_subresource_interception_resource_type: Option<SubresourceResourceType>,
}

/// Explicit resource authority source for a newly committed top-level Document.
///
/// A real network navigation must carry the seed minted by its
/// `NavigationResourceLoader`. Synthetic Documents deliberately use the
/// NavigationEngine's current browser runtime and Page policy. Keeping these
/// cases distinct prevents a missing navigation seed from silently falling
/// back to ambient state.
#[derive(Debug, Clone)]
pub enum CommittedDocumentResourceSource {
    Navigation(Box<DocumentFetchContextSeed>),
    Synthetic,
}

pub(super) fn streaming_raw_response_from_navigation_response(
    response: NavigationResponse,
) -> Result<StreamingRawResponse> {
    let head = response.head();
    let body = response.clone_body_bytes();
    let (body_tx, body_rx) = tokio::sync::mpsc::unbounded_channel();
    if !body.is_empty() {
        body_tx
            .send(body)
            .map_err(|_| anyhow!("failed to enqueue service worker main resource body"))?;
    }
    drop(body_tx);
    let (completion_tx, completion_rx) = tokio::sync::oneshot::channel();
    let _ = completion_tx.send(Ok(()));
    Ok(StreamingRawResponse::new_with_head(
        head,
        body_rx,
        FetchCancelHandle::new(),
        completion_rx,
    ))
}

#[derive(Clone)]
pub struct NavigationResourceStorageHandles {
    pub(super) cookie_store: SharedBrowserCookieStore,
    pub(super) web_storage_store: SharedWebStorageStore,
    pub(super) session_storage_store: SharedWebStorageStore,
}

impl NavigationResourceStorageHandles {
    pub fn new(
        cookie_store: SharedBrowserCookieStore,
        web_storage_store: SharedWebStorageStore,
        session_storage_store: SharedWebStorageStore,
    ) -> Self {
        Self {
            cookie_store,
            web_storage_store,
            session_storage_store,
        }
    }

    pub(super) fn into_cookie_store(self) -> SharedBrowserCookieStore {
        self.cookie_store
    }

    pub(super) fn into_page_parts(self) -> (SharedBrowserCookieStore, RendererWebStorageHandles) {
        (
            self.cookie_store,
            RendererWebStorageHandles::new(self.web_storage_store, self.session_storage_store),
        )
    }
}

#[derive(Clone)]
pub struct NavigationPageStorageHandles {
    pub(super) resource_storage: NavigationResourceStorageHandles,
    pub(super) indexed_db_manager: Option<WeakIndexedDbManager>,
    pub(super) storage_bucket_store: Option<SharedStorageBucketStore>,
}

pub struct NavigationStreamingRawResponse {
    pub fetch_result: NetworkFetchResult<StreamingRawResponse>,
    pub reserved_service_worker_client: Option<RendererReservedServiceWorkerClient>,
    pub document_fetch_context_seed: DocumentFetchContextSeed,
}

impl NavigationPageStorageHandles {
    pub fn new(
        cookie_store: SharedBrowserCookieStore,
        web_storage_store: SharedWebStorageStore,
        session_storage_store: SharedWebStorageStore,
        indexed_db_manager: Option<WeakIndexedDbManager>,
        storage_bucket_store: Option<SharedStorageBucketStore>,
    ) -> Self {
        Self {
            resource_storage: NavigationResourceStorageHandles::new(
                cookie_store,
                web_storage_store,
                session_storage_store,
            ),
            indexed_db_manager,
            storage_bucket_store,
        }
    }

    pub(super) fn into_parts(
        self,
    ) -> (
        SharedBrowserCookieStore,
        RendererWebStorageHandles,
        Option<WeakIndexedDbManager>,
        Option<SharedStorageBucketStore>,
    ) {
        let (cookie_store, web_storage) = self.resource_storage.into_page_parts();
        (
            cookie_store,
            web_storage,
            self.indexed_db_manager,
            self.storage_bucket_store,
        )
    }
}

pub struct BuiltDocumentPage {
    pub page: Page,
    pub page_creation_diagnostics: RendererPageCreationDiagnostics,
    pub page_creation_artifacts: RendererPageCreationArtifacts,
    pub pending_download: Option<RendererPendingDownloadActivation>,
}

/// Commit metadata for a Document installed in the caller's existing Page.
/// The owning Page handle stays with that caller throughout the operation.
pub struct CommittedDocumentPageReplacement {
    pub page_creation_diagnostics: RendererPageCreationDiagnostics,
    pub page_creation_artifacts: RendererPageCreationArtifacts,
    pub pending_download: Option<RendererPendingDownloadActivation>,
}

/// A renderer document whose isolate and DevTools agent are reserved, but
/// whose parser and execution contexts have not started.
pub struct PreparedDocumentPage {
    pub(super) prepared: moli_renderer_v8::PreparedRendererDocument,
}

#[derive(Debug, Clone)]
pub struct PreparedDocumentPageCommitConfiguration {
    pub web_mcp_invocation: Option<moli_page_types::RendererWebMcpNavigation>,
    pub document_start_scripts: Vec<DocumentStartScript>,
    #[cfg(any(test, feature = "devtools-protocol"))]
    pub runtime_bindings: Vec<RuntimeBindingRegistration>,
    #[cfg(any(test, feature = "devtools-protocol"))]
    pub runtime_inspector_session_restore_snapshots: Vec<RendererInspectorSessionRestoreSnapshot>,
    pub runtime_isolated_worlds: Vec<RuntimeIsolatedWorldDefinition>,
    pub permission_overrides: Vec<PermissionOverrideRegistration>,
    pub extra_http_headers: moli_fetch::RequestHeaders,
    pub document_settings: moli_page_types::DocumentSettings,
    pub browser_resource_runtime: BrowserResourceRuntime,
    pub navigator_identity: moli_browser_profile::BrowserIdentityProfile,
    pub network_offline: bool,
    pub bypass_service_worker: bool,
    pub cache_disabled: bool,
    pub blocked_url_patterns: Vec<String>,
    pub fetch_subresource_interception: (bool, Option<SubresourceResourceType>),
}

impl std::fmt::Debug for PreparedDocumentPage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PreparedDocumentPage")
            .field(
                "renderer_devtools_agent_token",
                &self.prepared.renderer_devtools_agent_token(),
            )
            .finish_non_exhaustive()
    }
}

/// Typed authority to start one exact prepared renderer document.
#[derive(Debug)]
pub struct PreparedDocumentPageCommitPermit {
    pub(super) permit: moli_renderer_v8::RendererDocumentCommitPermit,
}

impl PreparedDocumentPage {
    pub fn renderer_owner_local_host_id(&self) -> moli_renderer_v8::RendererOwnerLocalHostId {
        self.prepared.token().local_host_id()
    }

    pub fn renderer_page_id(&self) -> moli_renderer_v8::PageId {
        self.prepared.token().page_id()
    }

    pub fn renderer_devtools_agent_token(&self) -> crate::page::RendererDevToolsAgentToken {
        self.prepared.renderer_devtools_agent_token()
    }

    pub async fn update_commit_configuration(
        &self,
        configuration: PreparedDocumentPageCommitConfiguration,
    ) -> Result<()> {
        self.prepared
            .update_commit_configuration(
                moli_renderer_v8::RendererPreparedDocumentCommitConfiguration {
                    web_mcp_invocation: configuration.web_mcp_invocation,
                    document_start_scripts: configuration.document_start_scripts,
                    #[cfg(any(test, feature = "devtools-protocol"))]
                    runtime_bindings: configuration.runtime_bindings,
                    #[cfg(any(test, feature = "devtools-protocol"))]
                    runtime_inspector_session_restore_snapshots: configuration
                        .runtime_inspector_session_restore_snapshots,
                    runtime_isolated_worlds: configuration.runtime_isolated_worlds,
                    permission_overrides: configuration.permission_overrides,
                    extra_http_headers: configuration.extra_http_headers,
                    document_settings: configuration.document_settings,
                    browser_resource_runtime: configuration.browser_resource_runtime,
                    navigator_identity: configuration.navigator_identity,
                    network_offline: configuration.network_offline,
                    bypass_service_worker: configuration.bypass_service_worker,
                    cache_disabled: configuration.cache_disabled,
                    blocked_url_patterns: configuration.blocked_url_patterns,
                    fetch_subresource_interception_enabled: configuration
                        .fetch_subresource_interception
                        .0,
                    fetch_subresource_interception_resource_type: configuration
                        .fetch_subresource_interception
                        .1,
                },
            )
            .await
    }

    pub fn issue_commit_permit(&self) -> PreparedDocumentPageCommitPermit {
        PreparedDocumentPageCommitPermit {
            permit: self.prepared.issue_commit_permit(),
        }
    }

    pub async fn commit(
        self,
        permit: PreparedDocumentPageCommitPermit,
    ) -> Result<BuiltDocumentPage> {
        let browser_context_runtime = self.prepared.browser_context_runtime();
        let (
            handle,
            page_state,
            page_creation_diagnostics,
            page_creation_artifacts,
            pending_download,
        ) = self
            .prepared
            .commit(permit.permit)
            .await
            .context("failed to commit prepared streaming raw page")?;
        let mut page = Page::from_attached_handle(handle, page_state);
        page.attach_browser_context_runtime(browser_context_runtime);
        Ok(BuiltDocumentPage {
            page,
            page_creation_diagnostics,
            page_creation_artifacts,
            pending_download,
        })
    }

    pub async fn cancel(self) -> Result<()> {
        self.prepared.cancel().await
    }

    pub async fn commit_page_replacement(
        self,
        permit: PreparedDocumentPageCommitPermit,
        page: &mut Page,
    ) -> std::result::Result<
        CommittedDocumentPageReplacement,
        moli_renderer_v8::RendererPageReplacementError,
    > {
        use moli_renderer_v8::RendererPageReplacementError;
        if self.renderer_owner_local_host_id() != page.renderer_owner_local_host_id()
            || self.renderer_page_id() != page.renderer_page_id()
        {
            return Err(RendererPageReplacementError::document_preserved(anyhow!(
                "prepared Document belongs to a different live Page"
            )));
        }
        let mut replacement = self.prepared.commit_page_replacement(permit.permit).await?;
        let pending_download = replacement.take_pending_download();
        let (page_creation_diagnostics, page_creation_artifacts) = page
            .adopt_renderer_document_replacement(replacement)
            .map_err(RendererPageReplacementError::document_unavailable)?;
        Ok(CommittedDocumentPageReplacement {
            page_creation_diagnostics,
            page_creation_artifacts,
            pending_download,
        })
    }
}

/// Handle to an in-flight document page build started via
/// [`NavigationEngine::start_build_html_page_from_response`]. The renderer
/// thread is concurrently performing the V8 + parse work; the caller awaits
/// [`Self::await_ready`] when the resulting page is needed.
pub struct PendingBuiltDocumentPage {
    pub(super) pending: moli_renderer_v8::PendingHtmlPage,
}

impl PendingBuiltDocumentPage {
    pub async fn await_ready(self) -> Result<BuiltDocumentPage> {
        let browser_context_runtime = self.pending.browser_context_runtime();
        let (
            handle,
            page_state,
            page_creation_diagnostics,
            page_creation_artifacts,
            pending_download,
        ) = self
            .pending
            .await_ready()
            .await
            .context("failed to build html page")?;
        let mut page = Page::from_attached_handle(handle, page_state);
        page.attach_browser_context_runtime(browser_context_runtime);
        Ok(BuiltDocumentPage {
            page,
            page_creation_diagnostics,
            page_creation_artifacts,
            pending_download,
        })
    }
}
