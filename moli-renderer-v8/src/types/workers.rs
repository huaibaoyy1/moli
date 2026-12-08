#[derive(Debug)]
pub(super) struct ServiceWorkerRegisterCompletion {
    pub(super) request_id: u64,
    pub(super) document_owner: crate::window_document_identity::WindowDocumentOwner,
    pub(super) result: std::result::Result<
        crate::service_worker_runtime::ServiceWorkerRegistrationSnapshot,
        crate::service_worker_runtime::ServiceWorkerRegistrationError,
    >,
}

#[derive(Debug)]
pub(super) struct ServiceWorkerReadyCompletion {
    pub(super) request_id: u64,
    pub(super) document_owner: crate::window_document_identity::WindowDocumentOwner,
    pub(super) registration: crate::service_worker_runtime::ServiceWorkerRegistrationSnapshot,
}

#[derive(Debug)]
pub(super) struct ServiceWorkerUnregisterCompletion {
    pub(super) request_id: u64,
    pub(super) document_owner: crate::window_document_identity::WindowDocumentOwner,
    pub(super) result: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct ServiceWorkerWindowClientTarget {
    pub(super) client_id: crate::service_worker_runtime::ServiceWorkerClientId,
    pub(super) document_owner: crate::window_document_identity::WindowDocumentOwner,
}

#[derive(Debug)]
pub(super) struct ServiceWorkerClientMessageCompletion {
    pub(super) target: ServiceWorkerWindowClientTarget,
    pub(super) source_version_id: crate::service_worker_runtime::ServiceWorkerVersionId,
    pub(super) source_script_url: url::Url,
    pub(super) source_state: &'static str,
    pub(super) payload: crate::structured_clone::V8StructuredClonePayload,
}

#[derive(Debug)]
pub(super) struct ServiceWorkerClientNavigateRequestCompletion {
    pub(super) target: ServiceWorkerWindowClientTarget,
    pub(super) request_id: u64,
    pub(super) source_version_id: crate::service_worker_runtime::ServiceWorkerVersionId,
    pub(super) source_run: crate::runtime::RendererServiceWorkerRunIdentity,
    pub(super) url: url::Url,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ServiceWorkerClientNavigateContinuation {
    pub(super) request_id: u64,
    pub(super) source_version_id: crate::service_worker_runtime::ServiceWorkerVersionId,
    pub(super) source_run: crate::runtime::RendererServiceWorkerRunIdentity,
}

#[derive(Debug)]
pub(super) struct ServiceWorkerClientNavigateCompletion {
    pub(super) request_id: u64,
    pub(super) source_version_id: crate::service_worker_runtime::ServiceWorkerVersionId,
    pub(super) source_run: crate::runtime::RendererServiceWorkerRunIdentity,
    pub(super) result: std::result::Result<
        Option<crate::service_worker_runtime::ServiceWorkerClientSnapshot>,
        crate::service_worker_runtime::ServiceWorkerClientNavigateError,
    >,
}

#[derive(Debug)]
pub(super) struct ServiceWorkerClientFocusRequestCompletion {
    pub(super) target: ServiceWorkerWindowClientTarget,
    pub(super) request_id: u64,
    pub(super) source_version_id: crate::service_worker_runtime::ServiceWorkerVersionId,
    pub(super) source_run: crate::runtime::RendererServiceWorkerRunIdentity,
}

#[derive(Debug)]
pub(super) struct ServiceWorkerClientFocusCompletion {
    pub(super) request_id: u64,
    pub(super) source_version_id: crate::service_worker_runtime::ServiceWorkerVersionId,
    pub(super) source_run: crate::runtime::RendererServiceWorkerRunIdentity,
    pub(super) result: std::result::Result<
        crate::service_worker_runtime::ServiceWorkerClientSnapshot,
        crate::service_worker_runtime::ServiceWorkerClientFocusError,
    >,
}

#[derive(Debug)]
pub(super) struct ServiceWorkerClientsOpenWindowRequestCompletion {
    pub(super) host: ServiceWorkerWindowClientTarget,
    pub(super) request_id: u64,
    pub(super) source_version_id: crate::service_worker_runtime::ServiceWorkerVersionId,
    pub(super) source_run: crate::runtime::RendererServiceWorkerRunIdentity,
    pub(super) url: url::Url,
}

#[derive(Debug)]
pub(super) struct ServiceWorkerClientsOpenWindowCompletion {
    pub(super) request_id: u64,
    pub(super) source_version_id: crate::service_worker_runtime::ServiceWorkerVersionId,
    pub(super) source_run: crate::runtime::RendererServiceWorkerRunIdentity,
    pub(super) result: std::result::Result<
        Option<crate::service_worker_runtime::ServiceWorkerClientSnapshot>,
        crate::service_worker_runtime::ServiceWorkerClientsOpenWindowError,
    >,
}

#[derive(Debug)]
pub(super) struct ServiceWorkerNotificationActionNavigateRequestCompletion {
    pub(super) host: ServiceWorkerWindowClientTarget,
    pub(super) url: url::Url,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(super) enum ServiceWorkerLifecycleClientEvent {
    UpdateFound,
    WorkerStateChanged {
        version_id: crate::service_worker_runtime::ServiceWorkerVersionId,
        state: &'static str,
    },
}

#[derive(Debug)]
pub(super) struct ServiceWorkerLifecycleNotification {
    pub(super) document_owner: crate::window_document_identity::WindowDocumentOwner,
    pub(super) storage_key: String,
    pub(super) registration: crate::service_worker_runtime::ServiceWorkerRegistrationSnapshot,
    pub(super) events: Vec<ServiceWorkerLifecycleClientEvent>,
}

#[derive(Debug)]
pub(super) struct ServiceWorkerControllerChangeCompletion {
    pub(super) target: ServiceWorkerWindowClientTarget,
}

pub(super) struct StreamingSubresourceFetchState {
    pub(super) response_filter: Option<AsyncSubresourceFetchResponseFilter>,
    pub(super) pending: PendingSubresourceFetchState,
    pub(super) request_url: Url,
    pub(super) request_method: String,
    pub(super) request_headers: moli_fetch::RequestHeaders,
    pub(super) request_body: Option<String>,
    pub(super) body_source_id: NetworkBodySourceId,
    pub(super) head: moli_fetch::ResponseHead,
    pub(super) network_request_headers: Option<Vec<(String, String)>>,
    pub(super) body_writer: SubresourceResponseBodyWriter,
    pub(super) event_source_parser: Option<crate::network_host::EventSourceParser>,
    pub(super) xhr_response: Option<XhrStreamingResponseState>,
}

pub(super) struct EventSourceStreamingChunkDelivery<'s> {
    pub(super) context: v8::Local<'s, v8::Context>,
    pub(super) event_source: v8::Local<'s, v8::Object>,
    pub(super) request_handle: Option<SubresourceNetworkRequestHandle>,
    pub(super) messages: Vec<crate::network_host::EventSourceMessage>,
}

pub(super) struct XhrStreamingResponseState {
    pending_utf8_bytes: Vec<u8>,
    loaded: usize,
    total: Option<usize>,
}

impl XhrStreamingResponseState {
    pub(super) fn new(headers: &[(String, Vec<u8>)]) -> Self {
        let total = headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
            .and_then(|(_, value)| {
                moli_fetch::decode_header_value(value)
                    .trim()
                    .parse::<usize>()
                    .ok()
            });
        Self {
            pending_utf8_bytes: Vec::new(),
            loaded: 0,
            total,
        }
    }

    pub(super) fn append(&mut self, bytes: &[u8]) -> (String, usize, Option<usize>) {
        self.loaded = self.loaded.saturating_add(bytes.len());
        self.pending_utf8_bytes.extend_from_slice(bytes);

        let mut decoded = String::new();
        let mut consumed = 0;
        while consumed < self.pending_utf8_bytes.len() {
            let remaining = &self.pending_utf8_bytes[consumed..];
            match std::str::from_utf8(remaining) {
                Ok(text) => {
                    decoded.push_str(text);
                    consumed = self.pending_utf8_bytes.len();
                }
                Err(error) => {
                    let valid_end = consumed + error.valid_up_to();
                    decoded.push_str(
                        std::str::from_utf8(&self.pending_utf8_bytes[consumed..valid_end])
                            .expect("Utf8Error::valid_up_to must identify a valid UTF-8 prefix"),
                    );
                    consumed = valid_end;
                    let Some(invalid_len) = error.error_len() else {
                        break;
                    };
                    decoded.push('\u{fffd}');
                    consumed += invalid_len;
                }
            }
        }
        if consumed > 0 {
            self.pending_utf8_bytes.drain(..consumed);
        }
        (decoded, self.loaded, self.total)
    }
}

pub(super) struct XhrStreamingChunkDelivery<'s> {
    pub(super) context: v8::Local<'s, v8::Context>,
    pub(super) xhr: v8::Local<'s, v8::Object>,
    pub(super) dispatch_scope: crate::native_bridge::OwnerDispatchScope,
    pub(super) realm_token: Option<crate::native_bridge::RuntimeObservableContextToken>,
    pub(super) internal_id: u64,
    pub(super) request_handle: Option<SubresourceNetworkRequestHandle>,
    pub(super) decoded_text: String,
    pub(super) loaded: usize,
    pub(super) total: Option<usize>,
}
