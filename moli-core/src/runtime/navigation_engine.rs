use crate::{
    network::{ResourceRequestClient, SharedWebStorageStore},
    page::{
        CompletedPageCommand, DocumentStartScript, EmulatedMediaOverrides, NavigationResponse,
        Page, PendingPageCommand, PermissionOverrideRegistration,
        RendererMainDocumentCommit,
        RendererPageCreationArtifacts, RendererPageCreationDiagnostics,
        RendererPendingDownloadActivation,
        RuntimeIsolatedWorldDefinition, SubresourceAuthCredentials, SubresourceResourceType,
        ViewportSurface,
    },
    renderer::ExternalRawDocumentBodyStream,
    renderer::JsRuntime,
    renderer::PageVmInitStage,
};
use anyhow::{Context, Result, anyhow};
use moli_cookie_jar::{SharedBrowserCookieStore, new_shared_browser_cookie_store};
use moli_fetch::{
    BrowserNavigationRequestKind, FetchCancelHandle, FetchConfig, NetworkFetchResult, Request,
    StreamingRawResponse, ensure_http_status_success,
};
use moli_page_types::{LayoutConfiguration, LayoutPolicy, OptionalResourceFetchMask};
use moli_renderer_v8::{
    RendererBrowserContextRuntime, RendererBrowserContextRuntimeOwner,
    RendererBrowserContextRuntimeOwnerAccess, RendererReservedServiceWorkerClient,
    RendererServiceWorkerMainResourceFetch, RendererWebStorageHandles, SharedStorageBucketStore,
    WeakIndexedDbManager,
    network::{
        BrowserResourceRuntime, BrowserResourceRuntimeOwner, PageNetworkPolicy,
        navigation::{DocumentFetchContextSeed, NavigationResourceLoader},
    },
};
use std::{rc::Rc, sync::Arc};
use url::Url;

#[cfg(any(test, feature = "devtools-protocol"))]
use crate::page::{RendererInspectorSessionRestoreSnapshot, RuntimeBindingRegistration};

mod types;
mod engine;
mod documents;
#[cfg(test)]
mod tests;

use types::{DocumentPageLoadOptions, streaming_raw_response_from_navigation_response};
pub use types::{
    CommittedDocumentResourceSource, NavigationResourceStorageHandles,
    NavigationPageStorageHandles, NavigationStreamingRawResponse, BuiltDocumentPage,
    CommittedDocumentPageReplacement, PreparedDocumentPage,
    PreparedDocumentPageCommitConfiguration, PreparedDocumentPageCommitPermit,
    PendingBuiltDocumentPage
};
pub use engine::{NavigationEngine, NavigationRuntimeConfig};
