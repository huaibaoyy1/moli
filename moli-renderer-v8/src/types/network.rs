pub(super) enum PendingSubresourceContinuation {
    Beacon,
    CspReport {
        client_id: crate::service_worker_runtime::ServiceWorkerClientId,
    },
    EventSource(v8::Global<v8::Object>),
    Fetch(PendingWindowFetchContinuation),
    Image {
        image_handle: crate::document_runtime::DomHandle,
        sequence: crate::native_bridge::ImageLoadEventId,
        request_initiator_type: SubresourceRequestInitiatorType,
    },
    Media {
        media_handle: crate::document_runtime::DomHandle,
        sequence: crate::native_bridge::MediaLoadSequenceId,
    },
    TextTrack {
        track_handle: crate::document_runtime::DomHandle,
        sequence: crate::native_bridge::TextTrackLoadSequenceId,
    },
    StylesheetSubresource {
        binding: crate::frame_owner_model::StylesheetSubresourceLoadDelayBinding,
        web_font: Option<crate::css_resource_urls::StylesheetWebFont>,
        css_image: Option<crate::native_bridge::CssImageResourceRequestIdentity>,
    },
    Xhr(v8::Global<v8::Object>),
    WebSocket(PendingWebSocketConnection),
    WorkerFetch {
        worker_id: DedicatedWorkerId,
        fetch_id: u32,
    },
    WorkerXhr {
        worker_id: DedicatedWorkerId,
        xhr_id: u32,
    },
    WorkerCspReport {
        worker_id: DedicatedWorkerId,
        report_id: u32,
    },
    SharedWorkerFetch {
        instance_id: moli_shared_worker::SharedWorkerInstanceId,
        fetch_id: u32,
    },
    SharedWorkerXhr {
        instance_id: moli_shared_worker::SharedWorkerInstanceId,
        xhr_id: u32,
    },
    SharedWorkerCspReport {
        instance_id: moli_shared_worker::SharedWorkerInstanceId,
        report_id: u32,
    },
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum ImageRequestCorsMode {
    NoCors,
    Anonymous,
    UseCredentials,
}

impl ImageRequestCorsMode {
    pub(super) fn from_cross_origin_attribute(value: Option<&str>) -> Self {
        match value {
            None => Self::NoCors,
            Some(value) if value.trim().eq_ignore_ascii_case("use-credentials") => {
                Self::UseCredentials
            }
            Some(_) => Self::Anonymous,
        }
    }
}

impl PendingSubresourceContinuation {
    pub(super) fn request_initiator_type(&self) -> SubresourceRequestInitiatorType {
        match self {
            Self::Image {
                request_initiator_type,
                ..
            } => *request_initiator_type,
            Self::Media { .. } | Self::TextTrack { .. } => SubresourceRequestInitiatorType::Other,
            Self::StylesheetSubresource { .. } => SubresourceRequestInitiatorType::Css,
            _ => SubresourceRequestInitiatorType::Script,
        }
    }

    #[cfg(test)]
    pub(super) fn delays_document_load_event(&self) -> bool {
        matches!(
            self,
            Self::Image { .. }
                | Self::Media { .. }
                | Self::TextTrack { .. }
                | Self::StylesheetSubresource { .. }
        )
    }

    pub(super) fn dedicated_worker_id(&self) -> Option<DedicatedWorkerId> {
        match self {
            Self::WorkerFetch { worker_id, .. }
            | Self::WorkerXhr { worker_id, .. }
            | Self::WorkerCspReport { worker_id, .. } => Some(*worker_id),
            _ => None,
        }
    }

    pub(super) fn stylesheet_subresource_owner(
        &self,
    ) -> Option<crate::frame_owner_model::FrameDocumentTaskOwner> {
        match self {
            Self::StylesheetSubresource { binding, .. } => Some(binding.owner()),
            _ => None,
        }
    }

    pub(super) fn is_window_xhr(&self) -> bool {
        matches!(self, Self::Xhr(_))
    }

    pub(super) fn is_window_fetch(&self) -> bool {
        matches!(self, Self::Fetch(_))
    }

    pub(super) fn is_window_event_source(&self) -> bool {
        matches!(self, Self::EventSource(_))
    }

    pub(super) fn window_fetch_keepalive(&self) -> bool {
        match self {
            Self::Fetch(fetch) => fetch.keepalive(),
            _ => false,
        }
    }

    pub(super) fn is_detached_window_fetch(&self) -> bool {
        match self {
            Self::Fetch(fetch) => fetch.is_detached(),
            _ => false,
        }
    }

    pub(super) fn window_fetch(&self) -> Option<&PendingWindowFetchContinuation> {
        match self {
            Self::Fetch(fetch) => Some(fetch),
            _ => None,
        }
    }
}

pub(super) struct PendingWindowFetchContinuation {
    promise: PendingWindowFetchPromise,
    keepalive: bool,
    connect_policy: crate::document_runtime::DocumentConnectPolicySnapshot,
    csp_report_context: crate::network_host::WindowCspReportRequestContext,
}

enum PendingWindowFetchPromise {
    Active(v8::Global<v8::PromiseResolver>),
    DetachedKeepalive,
}

impl PendingWindowFetchContinuation {
    pub(super) fn new(
        resolver: v8::Global<v8::PromiseResolver>,
        keepalive: bool,
        connect_policy: crate::document_runtime::DocumentConnectPolicySnapshot,
        csp_report_context: crate::network_host::WindowCspReportRequestContext,
    ) -> Self {
        Self {
            promise: PendingWindowFetchPromise::Active(resolver),
            keepalive,
            connect_policy,
            csp_report_context,
        }
    }

    pub(super) fn keepalive(&self) -> bool {
        self.keepalive
    }

    pub(super) fn is_detached(&self) -> bool {
        matches!(self.promise, PendingWindowFetchPromise::DetachedKeepalive)
    }

    pub(super) fn detach(&mut self) -> bool {
        if !self.keepalive || self.is_detached() {
            return false;
        }
        self.promise = PendingWindowFetchPromise::DetachedKeepalive;
        true
    }

    pub(super) fn into_resolver(self) -> Option<v8::Global<v8::PromiseResolver>> {
        match self.promise {
            PendingWindowFetchPromise::Active(resolver) => Some(resolver),
            PendingWindowFetchPromise::DetachedKeepalive => None,
        }
    }

    pub(super) fn resolver(&self) -> Option<&v8::Global<v8::PromiseResolver>> {
        match &self.promise {
            PendingWindowFetchPromise::Active(resolver) => Some(resolver),
            PendingWindowFetchPromise::DetachedKeepalive => None,
        }
    }

    pub(super) fn connect_policy(&self) -> &crate::document_runtime::DocumentConnectPolicySnapshot {
        &self.connect_policy
    }

    pub(super) fn csp_report_context(&self) -> &crate::network_host::WindowCspReportRequestContext {
        &self.csp_report_context
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct ImageRequestKey {
    url: String,
    cors_mode: ImageRequestCorsMode,
    density_bits: u64,
}

impl ImageRequestKey {
    pub(super) fn with_density(url: String, cors_mode: ImageRequestCorsMode, density: f64) -> Self {
        let density = if density == 0.0 { 0.0 } else { density };
        // A width descriptor divided by a zero source size has positive
        // infinite density. Preserve it so the image's natural dimensions
        // become zero instead of incorrectly falling back to 1x.
        debug_assert!(!density.is_nan() && density >= 0.0);
        Self {
            url,
            cors_mode,
            density_bits: density.to_bits(),
        }
    }

    pub(super) fn url(&self) -> &str {
        &self.url
    }

    pub(super) fn density(&self) -> f64 {
        f64::from_bits(self.density_bits)
    }
}
pub(super) struct PendingWebSocketConnection {
    pub(super) connector: Option<moli_fetch::CurlWebSocketConnector>,
    pub(super) socket_id: u64,
    pub(super) protocols: Vec<String>,
    pub(super) connect_options: moli_websocket::ConnectOptions,
}

pub(super) struct PendingWebSocketResponseState {
    pub(super) internal_id: u64,
    pub(super) socket_id: u64,
}

pub(super) enum PendingSubresourceExecutionContext {
    Window(crate::native_bridge::WindowExecutionContextBinding),
    WindowFetch(crate::native_bridge::WindowFetchContext),
    WindowNetworkOnly(crate::native_bridge::WindowExecutionContextIdentity),
    WindowDocumentNetworkOnly(crate::native_bridge::WindowDocumentNetworkRequestIdentity),
    DetachedWindowFetch(crate::native_bridge::DetachedWindowFetchContext),
    Adapter {
        dispatch_scope: crate::native_bridge::OwnerDispatchScope,
        context: v8::Global<v8::Context>,
    },
}

impl PendingSubresourceExecutionContext {
    pub(super) fn window(binding: crate::native_bridge::WindowExecutionContextBinding) -> Self {
        Self::Window(binding)
    }

    pub(super) fn window_fetch(context: crate::native_bridge::WindowFetchContext) -> Self {
        Self::WindowFetch(context)
    }

    pub(super) fn window_network_only(
        identity: crate::native_bridge::WindowExecutionContextIdentity,
    ) -> Self {
        Self::WindowNetworkOnly(identity)
    }

    pub(super) fn window_document_network_only(
        identity: crate::native_bridge::WindowDocumentNetworkRequestIdentity,
    ) -> Self {
        Self::WindowDocumentNetworkOnly(identity)
    }

    pub(super) fn adapter(
        dispatch_scope: crate::native_bridge::OwnerDispatchScope,
        context: v8::Global<v8::Context>,
    ) -> Self {
        Self::Adapter {
            dispatch_scope,
            context,
        }
    }

    /// Window whose request policy and host-side continuation scope apply.
    ///
    /// `WindowFetch` derives both this scope and its script realm from one
    /// authorized receiver. They remain separate fields because a keepalive
    /// request may outlive JS delivery, not because callers may pair unrelated
    /// realms and Windows.
    pub(super) fn dispatch_scope(&self) -> crate::native_bridge::OwnerDispatchScope {
        match self {
            Self::Window(binding) => binding.dispatch_scope(),
            Self::WindowFetch(context) => context.request_target().dispatch_scope(),
            Self::WindowNetworkOnly(identity) => identity.dispatch_scope(),
            Self::WindowDocumentNetworkOnly(identity) => identity.dispatch_scope(),
            Self::DetachedWindowFetch(context) => context.request_target().dispatch_scope(),
            Self::Adapter { dispatch_scope, .. } => *dispatch_scope,
        }
    }

    pub(super) fn context_global(&self) -> Option<&v8::Global<v8::Context>> {
        match self {
            Self::Window(binding) => Some(binding.context_global()),
            Self::WindowFetch(context) => Some(context.script_realm().context_global()),
            Self::WindowNetworkOnly(_)
            | Self::WindowDocumentNetworkOnly(_)
            | Self::DetachedWindowFetch(_) => None,
            Self::Adapter { context, .. } => Some(context),
        }
    }

    pub(super) fn window_realm_binding(
        &self,
    ) -> Option<&crate::native_bridge::WindowExecutionContextBinding> {
        match self {
            Self::Window(binding) => Some(binding),
            Self::WindowFetch(context) => Some(context.script_realm()),
            Self::WindowNetworkOnly(_)
            | Self::WindowDocumentNetworkOnly(_)
            | Self::DetachedWindowFetch(_)
            | Self::Adapter { .. } => None,
        }
    }

    #[cfg(test)]
    pub(super) fn active_window_fetch_context(
        &self,
    ) -> Option<&crate::native_bridge::WindowFetchContext> {
        match self {
            Self::WindowFetch(context) => Some(context),
            _ => None,
        }
    }

    pub(super) fn window_request_target(&self) -> Option<crate::native_bridge::WindowTaskTarget> {
        match self {
            Self::Window(binding) => Some(crate::native_bridge::WindowTaskTarget::new(
                binding.dispatch_scope(),
                binding.owner(),
            )),
            Self::WindowFetch(context) => Some(context.request_target()),
            Self::WindowNetworkOnly(identity) => Some(crate::native_bridge::WindowTaskTarget::new(
                identity.dispatch_scope(),
                identity.owner(),
            )),
            Self::WindowDocumentNetworkOnly(_)
            | Self::DetachedWindowFetch(_)
            | Self::Adapter { .. } => None,
        }
    }

    pub(super) fn window_realm_owner(
        &self,
    ) -> Option<crate::native_bridge::WindowExecutionContextOwner> {
        match self {
            Self::Window(binding) => Some(binding.owner()),
            Self::WindowFetch(context) => Some(context.script_realm().owner()),
            Self::WindowNetworkOnly(identity) => Some(identity.owner()),
            Self::WindowDocumentNetworkOnly(_)
            | Self::DetachedWindowFetch(_)
            | Self::Adapter { .. } => None,
        }
    }

    pub(super) fn realm_token(
        &self,
    ) -> Option<crate::native_bridge::RuntimeObservableContextToken> {
        match self {
            Self::Window(binding) => Some(binding.realm_token()),
            Self::WindowFetch(context) => Some(context.script_realm().realm_token()),
            Self::WindowNetworkOnly(identity) => Some(identity.realm_token()),
            Self::WindowDocumentNetworkOnly(_)
            | Self::DetachedWindowFetch(_)
            | Self::Adapter { .. } => None,
        }
    }

    pub(super) fn is_window_network_only(&self) -> bool {
        matches!(
            self,
            Self::WindowNetworkOnly(_) | Self::WindowDocumentNetworkOnly(_)
        )
    }

    pub(super) fn window_network_only_identity(
        &self,
    ) -> Option<crate::native_bridge::WindowExecutionContextIdentity> {
        match self {
            Self::WindowNetworkOnly(identity) => Some(*identity),
            _ => None,
        }
    }

    pub(super) fn window_document_network_only_identity(
        &self,
    ) -> Option<crate::native_bridge::WindowDocumentNetworkRequestIdentity> {
        match self {
            Self::WindowDocumentNetworkOnly(identity) => Some(*identity),
            _ => None,
        }
    }

    pub(super) fn detached_window_fetch_context(
        &self,
    ) -> Option<crate::native_bridge::DetachedWindowFetchContext> {
        match self {
            Self::DetachedWindowFetch(context) => Some(*context),
            _ => None,
        }
    }

    pub(super) fn detached_window_fetch_identity(
        &self,
    ) -> Option<(
        crate::native_bridge::WindowExecutionContextOwner,
        crate::native_bridge::RuntimeObservableContextToken,
    )> {
        let context = self.detached_window_fetch_context()?;
        Some((
            context.request_target().owner(),
            context.script_realm_token(),
        ))
    }
}

pub(super) struct PendingSubresourceFetchState {
    pub(super) redirect_headers: Option<moli_fetch::RequestHeaders>,
    pub(super) request_origin: moli_url::WebOrigin,
    pub(super) info: PendingSubresourceFetchInfo,
    pub(super) load: crate::network::loads::ResourceLoadLease,
    pub(super) execution_context: PendingSubresourceExecutionContext,
    pub(super) credentials_mode: moli_fetch::RequestCredentialsMode,
    pub(super) request_mode: moli_fetch::RequestMode,
    pub(super) network_partition_key: Option<String>,
    pub(super) policy_context: SubresourcePolicyContext,
    pub(super) continuation: PendingSubresourceContinuation,
    // Window fetches that need CORS preflight emit the actual request-start
    // after the preflight record, not when the pending fetch is registered.
    pub(super) deferred_request_started: bool,
}

impl PendingSubresourceFetchState {
    pub(super) fn detach_keepalive_window_fetch(&mut self) -> bool {
        let PendingSubresourceExecutionContext::WindowFetch(context) = &self.execution_context
        else {
            return false;
        };
        if !self.continuation.window_fetch_keepalive() {
            return false;
        }
        // Detaching a keepalive request intentionally drops the V8 Global but
        // preserves both logical addresses: the request target remains useful
        // for network/CSP observation, while the promise realm locator is kept
        // only for diagnostics and must never be used for JS delivery.
        let detached_context = context.detached();
        let PendingSubresourceContinuation::Fetch(fetch) = &mut self.continuation else {
            return false;
        };
        if !fetch.detach() {
            return false;
        }
        self.execution_context =
            PendingSubresourceExecutionContext::DetachedWindowFetch(detached_context);
        true
    }
}

pub(super) struct PendingSubresourceResponseState {
    pub(super) pending: PendingSubresourceFetchState,
    pub(super) request_url: Url,
    pub(super) request_method: String,
    pub(super) request_headers: moli_fetch::RequestHeaders,
    pub(super) request_body: Option<String>,
    pub(super) response: NavigationResponse,
}

pub(super) struct PendingSubresourceAuthState {
    pub(super) pending: PendingSubresourceFetchState,
    pub(super) request_url: Url,
    pub(super) request_method: String,
    pub(super) request_headers: moli_fetch::RequestHeaders,
    pub(super) request_body: Option<String>,
    pub(super) intercept_response: bool,
    pub(super) initial_network_request_headers: Option<Vec<(String, String)>>,
    pub(super) response: NavigationResponse,
}

pub(super) struct RunningSubresourceFetchState {
    pub(super) pending: PendingSubresourceFetchState,
    pub(super) request_url: Url,
    pub(super) request_method: String,
    pub(super) request_headers: moli_fetch::RequestHeaders,
    pub(super) request_body: Option<String>,
    pub(super) intercept_response: bool,
    pub(super) handle_auth_requests: bool,
    pub(super) initial_auth_network_request_headers: Option<Vec<(String, String)>>,
}

pub(super) struct InFlightWorkerSubresourceFetchState {
    pub(super) pending: PendingSubresourceFetchState,
    pub(super) request_url: Url,
    pub(super) request_method: String,
    pub(super) request_headers: moli_fetch::RequestHeaders,
    pub(super) request_body: Option<String>,
}

#[derive(Debug)]
pub(super) struct AsyncSubresourceFetchCompletion {
    pub(super) internal_id: u64,
    pub(super) request_url: Url,
    pub(super) request_method: String,
    pub(super) request_headers: moli_fetch::RequestHeaders,
    pub(super) request_body: Option<String>,
    pub(super) response_status_text: Option<String>,
    pub(super) skip_fetch_security_validation: bool,
    pub(super) response_filter: Option<AsyncSubresourceFetchResponseFilter>,
    pub(super) network_error_text: Option<String>,
    pub(super) result: AsyncSubresourceFetchResult,
}

#[derive(Debug)]
pub(super) enum AsyncSubresourceFetchResult {
    Response(NavigationResponse),
    Image {
        response: NavigationResponse,
        encoded: moli_parkable_image::ParkableImage,
    },
    Failure(String),
}

impl AsyncSubresourceFetchResult {
    pub(super) fn from_image_result(
        result: std::result::Result<
            (NavigationResponse, moli_parkable_image::ParkableImage),
            String,
        >,
    ) -> Self {
        match result {
            Ok((response, encoded)) => Self::Image { response, encoded },
            Err(error) => Self::Failure(error),
        }
    }

    pub(super) fn from_image_parts(
        result: std::result::Result<NavigationResponse, String>,
        encoded: Option<moli_parkable_image::ParkableImage>,
    ) -> Self {
        match (result, encoded) {
            (Ok(response), Some(encoded)) => Self::Image { response, encoded },
            (Ok(response), None) => Self::Response(response),
            (Err(error), _) => Self::Failure(error),
        }
    }

    pub(super) fn into_result(self) -> std::result::Result<NavigationResponse, String> {
        match self {
            Self::Response(response) | Self::Image { response, .. } => Ok(response),
            Self::Failure(error) => Err(error),
        }
    }

    #[cfg(test)]
    pub(super) fn as_ref(&self) -> std::result::Result<&NavigationResponse, &String> {
        match self {
            Self::Response(response) | Self::Image { response, .. } => Ok(response),
            Self::Failure(error) => Err(error),
        }
    }

    #[cfg(test)]
    pub(super) fn encoded(&self) -> Option<&moli_parkable_image::ParkableImage> {
        match self {
            Self::Image { encoded, .. } => Some(encoded),
            Self::Response(_) | Self::Failure(_) => None,
        }
    }

    #[cfg(test)]
    pub(super) fn is_ok(&self) -> bool {
        !matches!(self, Self::Failure(_))
    }

    #[cfg(test)]
    pub(super) fn err(self) -> Option<String> {
        match self {
            Self::Failure(error) => Some(error),
            Self::Response(_) | Self::Image { .. } => None,
        }
    }

    #[cfg(test)]
    pub(super) fn expect(self, message: &str) -> NavigationResponse {
        match self {
            Self::Response(response) | Self::Image { response, .. } => response,
            Self::Failure(error) => panic!("{message}: {error:?}"),
        }
    }

    #[cfg(test)]
    pub(super) fn expect_err(self, message: &str) -> String {
        match self {
            Self::Failure(error) => error,
            Self::Response(response) | Self::Image { response, .. } => {
                panic!("{message}: {response:?}")
            }
        }
    }
}

impl From<std::result::Result<NavigationResponse, String>> for AsyncSubresourceFetchResult {
    fn from(result: std::result::Result<NavigationResponse, String>) -> Self {
        match result {
            Ok(response) => Self::Response(response),
            Err(error) => Self::Failure(error),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum AsyncSubresourceFetchResponseFilter {
    Basic,
    Cors,
    Opaque,
    OpaqueRedirect,
}

impl AsyncSubresourceFetchResponseFilter {
    pub(super) fn is_readable(self) -> bool {
        matches!(self, Self::Basic | Self::Cors)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct SubresourcePolicyContext {
    pub(super) cross_origin_embedder_policy:
        crate::cross_origin_isolation::CrossOriginEmbedderPolicy,
    pub(super) document_isolation_policy: crate::cross_origin_isolation::DocumentIsolationPolicy,
    pub(super) cross_origin_isolated: bool,
}

impl SubresourcePolicyContext {
    pub(super) fn from_document_policy(policy: &DocumentPolicyContainer) -> Self {
        Self {
            cross_origin_embedder_policy: policy.cross_origin_embedder_policy,
            document_isolation_policy: policy.document_isolation_policy,
            cross_origin_isolated: policy.cross_origin_isolated,
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct AsyncSubresourceNetworkContext {
    pub(super) request_origin: moli_url::WebOrigin,
    pub(super) frame_id: Option<String>,
    pub(super) document_url: Url,
    pub(super) resource_type: SubresourceResourceType,
    pub(super) policy_context: SubresourcePolicyContext,
}

#[derive(Debug)]
pub(super) struct AsyncSubresourceStreamingStarted {
    pub(super) skip_fetch_security_validation: bool,
    pub(super) response_filter: Option<AsyncSubresourceFetchResponseFilter>,
    pub(super) internal_id: u64,
    pub(super) request_url: Url,
    pub(super) request_method: String,
    pub(super) request_headers: moli_fetch::RequestHeaders,
    pub(super) request_body: Option<String>,
    pub(super) body_source_id: NetworkBodySourceId,
    pub(super) head: moli_fetch::ResponseHead,
    pub(super) network_request_headers: Option<Vec<(String, String)>>,
}

#[derive(Debug)]
pub(super) struct AsyncSubresourceStreamingChunk {
    pub(super) body_source_id: NetworkBodySourceId,
    pub(super) bytes: Vec<u8>,
}

#[derive(Debug)]
pub(super) struct AsyncSubresourceStreamingFinished {
    pub(super) internal_id: u64,
    pub(super) body_source_id: NetworkBodySourceId,
    pub(super) result: std::result::Result<(), String>,
}

/// PageVm-local identity needed to authorize one async-subresource networking
/// event before it can touch request or body-stream state.
///
/// The stable Page envelope adds the root renderer Document token. Keeping the
/// phase in this target prevents a completion, stream start, chunk, or finish
/// from being accepted merely because one of their numeric ids was reused by
/// another kind of resident.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum AsyncSubresourceFetchEventTarget {
    Completion {
        internal_id: u64,
    },
    StreamingStart {
        internal_id: u64,
        body_source_id: NetworkBodySourceId,
    },
    StreamingChunk {
        body_source_id: NetworkBodySourceId,
    },
    StreamingFinish {
        internal_id: u64,
        body_source_id: NetworkBodySourceId,
    },
    /// A producer-captured network fact has no live JS request owner. It is
    /// still namespaced by the root Document in the Page task envelope.
    ObservedNetworkRecord,
}

#[derive(Debug)]
pub(super) enum AsyncSubresourceFetchEvent {
    Completion(Box<AsyncSubresourceFetchCompletion>),
    ObservedNetworkRecord(Box<SubresourceNetworkRecord>),
    StreamingStarted(Box<AsyncSubresourceStreamingStarted>),
    StreamingChunk(AsyncSubresourceStreamingChunk),
    StreamingFinished(AsyncSubresourceStreamingFinished),
}

impl AsyncSubresourceFetchEvent {
    pub(crate) fn target(&self) -> AsyncSubresourceFetchEventTarget {
        match self {
            Self::Completion(completion) => AsyncSubresourceFetchEventTarget::Completion {
                internal_id: completion.internal_id,
            },
            Self::ObservedNetworkRecord(_) => {
                AsyncSubresourceFetchEventTarget::ObservedNetworkRecord
            }
            Self::StreamingStarted(started) => AsyncSubresourceFetchEventTarget::StreamingStart {
                internal_id: started.internal_id,
                body_source_id: started.body_source_id,
            },
            Self::StreamingChunk(chunk) => AsyncSubresourceFetchEventTarget::StreamingChunk {
                body_source_id: chunk.body_source_id,
            },
            Self::StreamingFinished(finished) => {
                AsyncSubresourceFetchEventTarget::StreamingFinish {
                    internal_id: finished.internal_id,
                    body_source_id: finished.body_source_id,
                }
            }
        }
    }
}
