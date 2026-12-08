#[derive(Debug, Clone)]
pub struct SubresourceNetworkRecord {
    inner: Arc<SubresourceNetworkRecordInner>,
}

#[derive(Debug, Clone)]
struct SubresourceNetworkRecordInner {
    frame_id: Option<String>,
    document_url: Url,
    url: Url,
    request_handle: Option<SubresourceNetworkRequestHandle>,
    websocket_socket_id: Option<u64>,
    method: String,
    request_headers: moli_fetch::RequestHeaders,
    request_body: Option<String>,
    request_body_bytes: Option<Vec<u8>>,
    resource_type: SubresourceResourceType,
    request_initiator_type: SubresourceRequestInitiatorType,
    request_cookie_report: Option<StoredCookieQueryReport>,
    outcome: SubresourceNetworkOutcome,
    cookie_set_reports: Vec<StoredCookieSetReport>,
    from_cache: bool,
    network_request_headers: Option<Vec<(String, String)>>,
    negotiated_http_version: Option<NegotiatedHttpVersion>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SubresourceNetworkRequestHandle(u64);

impl SubresourceNetworkRequestHandle {
    pub fn new(value: u64) -> Self {
        Self(value)
    }

    pub fn get(self) -> u64 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubresourceRequestStarted {
    handle: SubresourceNetworkRequestHandle,
    frame_id: Option<String>,
    document_url: Url,
    url: Url,
    method: String,
    request_headers: moli_fetch::RequestHeaders,
    request_body: Option<String>,
    request_body_bytes: Option<Vec<u8>>,
    keepalive: bool,
    resource_type: SubresourceResourceType,
    request_initiator_type: SubresourceRequestInitiatorType,
    request_cookie_report: Option<StoredCookieQueryReport>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubresourceResponseStarted {
    handle: SubresourceNetworkRequestHandle,
    redirect_chain: Vec<NavigationRedirect>,
    final_url: Url,
    status: u16,
    status_text: Option<String>,
    response_headers: Vec<(String, Vec<u8>)>,
    cookie_set_reports: Vec<StoredCookieSetReport>,
    from_cache: bool,
    network_request_headers: Option<Vec<(String, String)>>,
    negotiated_http_version: Option<NegotiatedHttpVersion>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubresourceDataReceived {
    handle: SubresourceNetworkRequestHandle,
    data_length: usize,
    encoded_data_length: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubresourceEventSourceMessageReceived {
    handle: SubresourceNetworkRequestHandle,
    event_name: String,
    event_id: String,
    data: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubresourceBodyFinished {
    handle: SubresourceNetworkRequestHandle,
    result: SubresourceBodyFinishedResult,
    data_was_streamed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubresourceBodyFinishedResult {
    Ready(SubresourceResponseBody),
    Failed(String),
    FailedWithPartialBody {
        error_text: String,
        partial_body: SubresourceResponseBody,
    },
}

impl PartialEq for SubresourceNetworkRecord {
    fn eq(&self, other: &Self) -> bool {
        let left = self.inner.as_ref();
        let right = other.inner.as_ref();
        Arc::ptr_eq(&self.inner, &other.inner)
            || (left.frame_id == right.frame_id
                && left.document_url == right.document_url
                && left.url == right.url
                && left.websocket_socket_id == right.websocket_socket_id
                && left.method == right.method
                && left.request_headers == right.request_headers
                && left.request_body == right.request_body
                && left.request_body_bytes == right.request_body_bytes
                && left.resource_type == right.resource_type
                && left.request_initiator_type == right.request_initiator_type
                && left.request_cookie_report == right.request_cookie_report
                && left.outcome == right.outcome
                && left.cookie_set_reports == right.cookie_set_reports
                && left.from_cache == right.from_cache
                && left.network_request_headers == right.network_request_headers
                && left.negotiated_http_version == right.negotiated_http_version)
    }
}

impl Eq for SubresourceNetworkRecord {}

impl SubresourceRequestStarted {
    pub fn new(
        handle: SubresourceNetworkRequestHandle,
        frame_id: Option<String>,
        document_url: Url,
        url: Url,
        method: String,
        request_headers: moli_fetch::RequestHeaders,
        request_body: Option<String>,
        resource_type: SubresourceResourceType,
        request_initiator_type: SubresourceRequestInitiatorType,
        request_cookie_report: Option<StoredCookieQueryReport>,
    ) -> Self {
        let request_body_bytes = request_body_text_bytes(&request_body);
        Self {
            handle,
            frame_id,
            document_url,
            url,
            method,
            request_headers,
            request_body,
            request_body_bytes,
            keepalive: false,
            resource_type,
            request_initiator_type,
            request_cookie_report,
        }
    }

    pub fn handle(&self) -> SubresourceNetworkRequestHandle {
        self.handle
    }

    pub fn with_request_body_bytes(mut self, request_body_bytes: Option<Vec<u8>>) -> Self {
        self.request_body_bytes =
            request_body_bytes.or_else(|| request_body_text_bytes(&self.request_body));
        self
    }

    pub fn with_keepalive(mut self, keepalive: bool) -> Self {
        self.keepalive = keepalive;
        self
    }

    pub fn frame_id(&self) -> Option<&str> {
        self.frame_id.as_deref()
    }

    pub fn document_url(&self) -> &Url {
        &self.document_url
    }

    pub fn url(&self) -> &Url {
        &self.url
    }

    pub fn method(&self) -> &str {
        &self.method
    }

    pub fn request_headers(&self) -> &moli_fetch::RequestHeaders {
        &self.request_headers
    }

    pub fn request_body(&self) -> Option<&str> {
        self.request_body.as_deref()
    }

    pub fn request_body_bytes(&self) -> Option<&[u8]> {
        self.request_body_bytes.as_deref()
    }

    pub fn keepalive(&self) -> bool {
        self.keepalive
    }

    pub fn resource_type(&self) -> SubresourceResourceType {
        self.resource_type
    }

    pub fn request_initiator_type(&self) -> SubresourceRequestInitiatorType {
        self.request_initiator_type
    }

    pub fn request_cookie_report(&self) -> Option<&StoredCookieQueryReport> {
        self.request_cookie_report.as_ref()
    }
}

impl SubresourceResponseStarted {
    pub fn new(
        handle: SubresourceNetworkRequestHandle,
        redirect_chain: Vec<NavigationRedirect>,
        final_url: Url,
        status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        cookie_set_reports: Vec<StoredCookieSetReport>,
    ) -> Self {
        Self {
            handle,
            redirect_chain,
            final_url,
            status,
            status_text: None,
            response_headers,
            cookie_set_reports,
            from_cache: false,
            network_request_headers: None,
            negotiated_http_version: None,
        }
    }

    pub fn with_status_text(mut self, status_text: Option<String>) -> Self {
        self.status_text = status_text;
        self
    }

    pub fn with_from_cache(mut self, from_cache: bool) -> Self {
        self.from_cache = from_cache;
        self
    }

    pub fn with_network_request_headers(
        mut self,
        network_request_headers: Option<Vec<(String, String)>>,
    ) -> Self {
        self.network_request_headers = network_request_headers;
        self
    }

    pub fn with_negotiated_http_version(
        mut self,
        negotiated_http_version: Option<NegotiatedHttpVersion>,
    ) -> Self {
        self.negotiated_http_version = negotiated_http_version;
        self
    }

    pub fn handle(&self) -> SubresourceNetworkRequestHandle {
        self.handle
    }

    pub fn redirect_chain(&self) -> &[NavigationRedirect] {
        &self.redirect_chain
    }

    pub fn final_url(&self) -> &Url {
        &self.final_url
    }

    pub fn status(&self) -> u16 {
        self.status
    }

    pub fn status_text(&self) -> Option<&str> {
        self.status_text.as_deref()
    }

    pub fn response_headers(&self) -> &[(String, Vec<u8>)] {
        &self.response_headers
    }

    pub fn cookie_set_reports(&self) -> &[StoredCookieSetReport] {
        &self.cookie_set_reports
    }

    pub fn from_cache(&self) -> bool {
        self.from_cache
    }

    pub fn network_request_headers(&self) -> Option<&[(String, String)]> {
        self.network_request_headers.as_deref()
    }

    pub fn negotiated_http_version(&self) -> Option<NegotiatedHttpVersion> {
        self.negotiated_http_version
    }
}

impl SubresourceDataReceived {
    pub fn new(
        handle: SubresourceNetworkRequestHandle,
        data_length: usize,
        encoded_data_length: usize,
    ) -> Self {
        Self {
            handle,
            data_length,
            encoded_data_length,
        }
    }

    pub fn handle(&self) -> SubresourceNetworkRequestHandle {
        self.handle
    }

    pub fn data_length(&self) -> usize {
        self.data_length
    }

    pub fn encoded_data_length(&self) -> usize {
        self.encoded_data_length
    }
}

impl SubresourceEventSourceMessageReceived {
    pub fn new(
        handle: SubresourceNetworkRequestHandle,
        event_name: String,
        event_id: String,
        data: String,
    ) -> Self {
        Self {
            handle,
            event_name,
            event_id,
            data,
        }
    }

    pub fn handle(&self) -> SubresourceNetworkRequestHandle {
        self.handle
    }

    pub fn event_name(&self) -> &str {
        &self.event_name
    }

    pub fn event_id(&self) -> &str {
        &self.event_id
    }

    pub fn data(&self) -> &str {
        &self.data
    }
}

impl SubresourceBodyFinished {
    pub fn ready(handle: SubresourceNetworkRequestHandle, body: SubresourceResponseBody) -> Self {
        Self {
            handle,
            result: SubresourceBodyFinishedResult::Ready(body),
            data_was_streamed: false,
        }
    }

    pub fn ready_after_streaming(
        handle: SubresourceNetworkRequestHandle,
        body: SubresourceResponseBody,
    ) -> Self {
        Self {
            handle,
            result: SubresourceBodyFinishedResult::Ready(body),
            data_was_streamed: true,
        }
    }

    pub fn failed(handle: SubresourceNetworkRequestHandle, error_text: String) -> Self {
        Self {
            handle,
            result: SubresourceBodyFinishedResult::Failed(error_text),
            data_was_streamed: false,
        }
    }

    pub fn failed_with_partial_body(
        handle: SubresourceNetworkRequestHandle,
        error_text: String,
        partial_body: SubresourceResponseBody,
    ) -> Self {
        Self {
            handle,
            result: SubresourceBodyFinishedResult::FailedWithPartialBody {
                error_text,
                partial_body,
            },
            data_was_streamed: false,
        }
    }

    pub fn handle(&self) -> SubresourceNetworkRequestHandle {
        self.handle
    }

    pub fn result(&self) -> &SubresourceBodyFinishedResult {
        &self.result
    }

    pub fn data_was_streamed(&self) -> bool {
        self.data_was_streamed
    }
}

#[derive(Debug, Clone)]
pub struct SubresourceResponseBody {
    inner: Arc<SubresourceResponseBodyInner>,
}

#[derive(Debug)]
enum SubresourceResponseBodyInner {
    Memory(Vec<u8>),
    Disk {
        storage: PooledSubresourceResponseBody,
    },
    ParkableImage(ParkableImage),
}

#[derive(Debug)]
struct PooledSubresourceResponseBody {
    chunks: Vec<DiskData>,
    trailing_bytes: Box<[u8]>,
    len: usize,
}

impl PooledSubresourceResponseBody {
    fn read_range(&self, offset: usize, max_len: usize) -> io::Result<Vec<u8>> {
        if offset >= self.len || max_len == 0 {
            return Ok(Vec::new());
        }
        let len = max_len.min(self.len - offset);
        let mut bytes = vec![0; len];
        self.read_exact_at(offset, &mut bytes)?;
        Ok(bytes)
    }

    fn read_exact_at(&self, mut offset: usize, mut buffer: &mut [u8]) -> io::Result<()> {
        for chunk in &self.chunks {
            if buffer.is_empty() {
                break;
            }
            if offset >= chunk.len() {
                offset -= chunk.len();
                continue;
            }
            let len = buffer.len().min(chunk.len() - offset);
            chunk.read_exact_at(offset, &mut buffer[..len])?;
            buffer = &mut buffer[len..];
            offset = 0;
        }

        if !buffer.is_empty() {
            let trailing = self.trailing_bytes.get(offset..).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "pooled resource body ended before its recorded length",
                )
            })?;
            let len = buffer.len().min(trailing.len());
            buffer[..len].copy_from_slice(&trailing[..len]);
            buffer = &mut buffer[len..];
        }

        if buffer.is_empty() {
            Ok(())
        } else {
            Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "pooled resource body ended before its recorded length",
            ))
        }
    }

    fn write_to<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        for chunk in &self.chunks {
            chunk.write_to(writer)?;
        }
        writer.write_all(&self.trailing_bytes)
    }
}

impl PartialEq for SubresourceResponseBody {
    fn eq(&self, other: &Self) -> bool {
        if Arc::ptr_eq(&self.inner, &other.inner) {
            return true;
        }
        match (self.inner.as_ref(), other.inner.as_ref()) {
            (
                SubresourceResponseBodyInner::Memory(left),
                SubresourceResponseBodyInner::Memory(right),
            ) => left == right,
            (
                SubresourceResponseBodyInner::ParkableImage(left),
                SubresourceResponseBodyInner::ParkableImage(right),
            ) => left.shares_storage_with(right),
            _ => false,
        }
    }
}

impl Eq for SubresourceResponseBody {}

#[derive(Debug)]
pub struct SubresourceResponseBodyWriter {
    memory_limit: usize,
    len: usize,
    memory: Vec<u8>,
    disk_pool: Option<DiskPool>,
    disk_chunks: Vec<DiskData>,
    disk_write_failed: bool,
}

impl Default for SubresourceResponseBodyWriter {
    fn default() -> Self {
        Self::new(SUBRESOURCE_RESPONSE_BODY_MEMORY_LIMIT)
    }
}

impl SubresourceResponseBodyWriter {
    pub fn new(memory_limit: usize) -> Self {
        Self::with_memory_limit_and_disk_pool(memory_limit, None)
    }

    /// Creates a writer using the default in-memory threshold and a shared
    /// browser resource disk pool when one is available.
    pub fn with_disk_pool(disk_pool: Option<DiskPool>) -> Self {
        Self::with_memory_limit_and_disk_pool(SUBRESOURCE_RESPONSE_BODY_MEMORY_LIMIT, disk_pool)
    }

    pub fn with_memory_limit_and_disk_pool(
        memory_limit: usize,
        disk_pool: Option<DiskPool>,
    ) -> Self {
        Self {
            memory_limit,
            len: 0,
            memory: Vec::new(),
            disk_pool,
            disk_chunks: Vec::new(),
            disk_write_failed: false,
        }
    }

    pub fn append(&mut self, mut bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        self.len = self.len.saturating_add(bytes.len());
        if self.disk_write_failed || self.disk_pool.is_none() {
            self.memory.extend_from_slice(bytes);
            return;
        }

        if self.disk_chunks.is_empty()
            && self.memory.len().saturating_add(bytes.len()) <= self.memory_limit
        {
            self.memory.extend_from_slice(bytes);
            return;
        }

        let chunk_size = self.memory_limit.max(1);
        while !bytes.is_empty() {
            if self.memory.len() == chunk_size && !self.flush_memory_to_disk() {
                self.disk_write_failed = true;
                self.memory.extend_from_slice(bytes);
                return;
            }
            let available = chunk_size - self.memory.len();
            let consumed = available.min(bytes.len());
            self.memory.extend_from_slice(&bytes[..consumed]);
            bytes = &bytes[consumed..];
            if self.memory.len() == chunk_size && !self.flush_memory_to_disk() {
                self.disk_write_failed = true;
                self.memory.extend_from_slice(bytes);
                return;
            }
        }
    }

    pub fn finish(mut self) -> SubresourceResponseBody {
        if !self.disk_chunks.is_empty() {
            if !self.memory.is_empty() && !self.disk_write_failed {
                let _ = self.flush_memory_to_disk();
            }
            let stored_len = self
                .disk_chunks
                .iter()
                .map(DiskData::len)
                .sum::<usize>()
                .saturating_add(self.memory.len());
            debug_assert_eq!(stored_len, self.len);
            return SubresourceResponseBody {
                inner: Arc::new(SubresourceResponseBodyInner::Disk {
                    storage: PooledSubresourceResponseBody {
                        chunks: std::mem::take(&mut self.disk_chunks),
                        trailing_bytes: std::mem::take(&mut self.memory).into_boxed_slice(),
                        len: self.len,
                    },
                }),
            };
        }
        SubresourceResponseBody::from_bytes(std::mem::take(&mut self.memory))
    }

    fn flush_memory_to_disk(&mut self) -> bool {
        if self.memory.is_empty() {
            return true;
        }
        let Some(pool) = self.disk_pool.as_ref() else {
            return false;
        };
        let Ok(Some(chunk)) = pool.store(&self.memory) else {
            return false;
        };
        self.disk_chunks.push(chunk);
        self.memory.clear();
        true
    }
}

impl SubresourceResponseBody {
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self {
            inner: Arc::new(SubresourceResponseBodyInner::Memory(bytes)),
        }
    }

    /// Builds a response body that shares the encoded image backing.
    /// Cloning this body does not clone bytes.
    pub fn from_parkable_image(image: ParkableImage) -> Self {
        Self {
            inner: Arc::new(SubresourceResponseBodyInner::ParkableImage(image)),
        }
    }

    /// Copies the exact bytes from a materialized fetch response into the
    /// renderer-neutral subresource body carrier.
    pub fn from_fetch_response(response: &Response) -> Self {
        Self::from_bytes(response.body_bytes().to_vec())
    }

    /// Copies the exact bytes from a materialized navigation response into the
    /// renderer-neutral subresource body carrier.
    pub fn from_navigation_response(response: &NavigationResponse) -> Self {
        Self::from_bytes(response.body_bytes().to_vec())
    }

    pub fn bytes(&self) -> Cow<'_, [u8]> {
        self.diagnostic_bytes()
    }

    /// Best-effort byte view for diagnostics and legacy tests. Production
    /// protocol paths should use `try_bytes`.
    pub fn diagnostic_bytes(&self) -> Cow<'_, [u8]> {
        self.try_bytes().unwrap_or_else(|_| Cow::Owned(Vec::new()))
    }

    pub fn try_bytes(&self) -> io::Result<Cow<'_, [u8]>> {
        match self.inner.as_ref() {
            SubresourceResponseBodyInner::Memory(bytes) => Ok(Cow::Borrowed(bytes)),
            SubresourceResponseBodyInner::Disk { .. } => self.materialize_bytes().map(Cow::Owned),
            SubresourceResponseBodyInner::ParkableImage(image) => image
                .snapshot()
                .map(|snapshot| Cow::Owned(snapshot.to_vec())),
        }
    }

    /// Explicit byte-level equality for callers that intentionally accept
    /// source I/O while comparing bodies.
    pub fn try_byte_eq(&self, other: &Self) -> io::Result<bool> {
        if self.len() != other.len() {
            return Ok(false);
        }
        let left = self.try_bytes()?;
        let right = other.try_bytes()?;
        Ok(left == right)
    }

    /// Best-effort byte-level equality for diagnostics and legacy tests.
    pub fn diagnostic_byte_eq(&self, other: &Self) -> bool {
        self.try_byte_eq(other).unwrap_or(false)
    }

    pub fn clone_body_bytes(&self) -> Vec<u8> {
        self.diagnostic_clone_body_bytes()
    }

    /// Best-effort owned byte clone for diagnostics and legacy tests.
    /// Production protocol paths should use `materialize_bytes`.
    pub fn diagnostic_clone_body_bytes(&self) -> Vec<u8> {
        self.materialize_bytes().unwrap_or_default()
    }

    pub fn clone_body_bytes_from(&self, offset: usize) -> Vec<u8> {
        self.diagnostic_clone_body_bytes_from(offset)
    }

    /// Best-effort owned byte clone from an offset for diagnostics and legacy
    /// tests. Production protocol paths should use `materialize_bytes_from`.
    pub fn diagnostic_clone_body_bytes_from(&self, offset: usize) -> Vec<u8> {
        self.materialize_bytes_from(offset).unwrap_or_default()
    }

    pub fn materialize_bytes(&self) -> io::Result<Vec<u8>> {
        self.materialize_bytes_from(0)
    }

    pub fn materialize_bytes_from(&self, offset: usize) -> io::Result<Vec<u8>> {
        match self.inner.as_ref() {
            SubresourceResponseBodyInner::Memory(bytes) => {
                Ok(bytes.get(offset..).map(<[u8]>::to_vec).unwrap_or_default())
            }
            SubresourceResponseBodyInner::Disk { storage, .. } => {
                storage.read_range(offset, storage.len.saturating_sub(offset))
            }
            SubresourceResponseBodyInner::ParkableImage(image) => {
                image.read_range(offset, image.len().saturating_sub(offset))
            }
        }
    }

    pub fn read_chunk(&self, offset: usize, max_len: usize) -> io::Result<Vec<u8>> {
        if max_len == 0 {
            return Ok(Vec::new());
        }
        match self.inner.as_ref() {
            SubresourceResponseBodyInner::Memory(bytes) => {
                let Some(remaining) = bytes.get(offset..) else {
                    return Ok(Vec::new());
                };
                let len = remaining.len().min(max_len);
                Ok(remaining[..len].to_vec())
            }
            SubresourceResponseBodyInner::Disk { storage, .. } => {
                storage.read_range(offset, max_len)
            }
            SubresourceResponseBodyInner::ParkableImage(image) => image.read_range(offset, max_len),
        }
    }

    pub fn write_bytes_to<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        match self.inner.as_ref() {
            SubresourceResponseBodyInner::Memory(bytes) => writer.write_all(bytes),
            SubresourceResponseBodyInner::Disk { storage, .. } => storage.write_to(writer),
            SubresourceResponseBodyInner::ParkableImage(image) => {
                writer.write_all(&image.snapshot()?)
            }
        }
    }

    pub fn len(&self) -> usize {
        match self.inner.as_ref() {
            SubresourceResponseBodyInner::Memory(bytes) => bytes.len(),
            SubresourceResponseBodyInner::Disk { storage, .. } => storage.len,
            SubresourceResponseBodyInner::ParkableImage(image) => image.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[derive(Debug, Clone, Default)]
pub struct SubresourceResponseWaitCriteria {
    pub url_contains: Option<String>,
    pub url_regex: Option<Regex>,
    pub body_contains: Option<String>,
    pub body_regex: Option<Regex>,
    pub json_path_equals: Option<SubresourceJsonPathEquals>,
    pub json_path_regex: Option<SubresourceJsonPathRegex>,
}

impl SubresourceResponseWaitCriteria {
    pub fn is_empty(&self) -> bool {
        self.url_contains.is_none() && self.url_regex.is_none() && !self.requires_response_body()
    }

    /// Compatibility matcher for diagnostic surfaces that prefer best-effort
    /// matching over surfacing a response-body source read error.
    pub fn matches(&self, record: &SubresourceNetworkRecord) -> bool {
        self.diagnostic_matches(record)
    }

    /// Best-effort matcher for diagnostics such as trace summaries. Unreadable
    /// response bodies are treated as no match so diagnostics can still render.
    pub fn diagnostic_matches(&self, record: &SubresourceNetworkRecord) -> bool {
        self.try_matches(record).unwrap_or(false)
    }

    /// Fallible matcher for production wait paths. A body-backed criterion
    /// should not silently treat an unreadable response body as empty text.
    pub fn try_matches(&self, record: &SubresourceNetworkRecord) -> io::Result<bool> {
        if let Some(needle) = self.url_contains.as_deref()
            && !record.url().as_str().contains(needle)
            && !matches!(
                record.outcome(),
                SubresourceNetworkOutcome::Success { final_url, .. }
                    if final_url.as_str().contains(needle)
            )
        {
            return Ok(false);
        }

        if let Some(regex) = self.url_regex.as_ref()
            && !regex.is_match(record.url().as_str())
            && !matches!(
                record.outcome(),
                SubresourceNetworkOutcome::Success { final_url, .. }
                    if regex.is_match(final_url.as_str())
            )
        {
            return Ok(false);
        }

        let SubresourceNetworkOutcome::Success {
            response_headers,
            response_body,
            ..
        } = record.outcome()
        else {
            return Ok(!self.requires_response_body());
        };

        let response_body_bytes = if self.requires_response_body() {
            Some(response_body.try_bytes()?)
        } else {
            None
        };
        let response_body_text = response_body_bytes.as_deref().map(String::from_utf8_lossy);

        if let Some(needle) = self.body_contains.as_deref()
            && !response_body_text
                .as_deref()
                .unwrap_or_default()
                .contains(needle)
        {
            return Ok(false);
        }

        if let Some(regex) = self.body_regex.as_ref()
            && !regex.is_match(response_body_text.as_deref().unwrap_or_default())
        {
            return Ok(false);
        }

        if let Some(expectation) = self.json_path_equals.as_ref()
            && !json_path_equals(
                response_headers,
                response_body_text.as_deref().unwrap_or_default(),
                expectation,
            )
        {
            return Ok(false);
        }

        if let Some(expectation) = self.json_path_regex.as_ref()
            && !json_path_matches_regex(
                response_headers,
                response_body_text.as_deref().unwrap_or_default(),
                expectation,
            )
        {
            return Ok(false);
        }

        Ok(true)
    }

    fn requires_response_body(&self) -> bool {
        self.body_contains.is_some()
            || self.body_regex.is_some()
            || self.json_path_equals.is_some()
            || self.json_path_regex.is_some()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubresourceJsonPathEquals {
    pub path: Vec<String>,
    pub expected: String,
}

#[derive(Debug, Clone)]
pub struct SubresourceJsonPathRegex {
    pub path: Vec<String>,
    pub regex: Regex,
}

fn json_path_equals(
    headers: &[(String, Vec<u8>)],
    body: &str,
    expectation: &SubresourceJsonPathEquals,
) -> bool {
    json_path_satisfies(headers, body, &expectation.path, |value| {
        json_value_equals_string(value, &expectation.expected)
    })
}

fn json_path_matches_regex(
    headers: &[(String, Vec<u8>)],
    body: &str,
    expectation: &SubresourceJsonPathRegex,
) -> bool {
    json_path_satisfies(headers, body, &expectation.path, |value| {
        json_value_matches_regex(value, &expectation.regex)
    })
}

fn json_path_satisfies(
    headers: &[(String, Vec<u8>)],
    body: &str,
    path: &[String],
    predicate: impl FnOnce(&Value) -> bool,
) -> bool {
    let Some(content_type) = extract_response_mime_essence(headers) else {
        return false;
    };
    if !is_json_mime(&content_type) {
        return false;
    }

    let Ok(parsed) = serde_json::from_str::<Value>(body) else {
        return false;
    };
    let Some(value) = json_path_value(&parsed, path) else {
        return false;
    };
    predicate(value)
}

fn json_path_value<'a>(mut value: &'a Value, path: &[String]) -> Option<&'a Value> {
    for segment in path {
        value = match value {
            Value::Object(object) => object.get(segment)?,
            Value::Array(items) => items.get(segment.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(value)
}

fn json_value_equals_string(value: &Value, expected: &str) -> bool {
    match value {
        Value::String(actual) => actual == expected,
        Value::Bool(actual) => actual.to_string() == expected,
        Value::Number(actual) => actual.to_string() == expected,
        Value::Null => expected == "null",
        Value::Array(_) | Value::Object(_) => *value == expected,
    }
}

fn json_value_matches_regex(value: &Value, regex: &Regex) -> bool {
    match value {
        Value::String(actual) => regex.is_match(actual),
        Value::Bool(actual) => regex.is_match(if *actual { "true" } else { "false" }),
        Value::Number(actual) => regex.is_match(&actual.to_string()),
        Value::Null => regex.is_match("null"),
        Value::Array(_) | Value::Object(_) => false,
    }
}

impl SubresourceNetworkRecord {
    fn from_staged_lifecycle(
        request: &SubresourceRequestStarted,
        response: Option<&SubresourceResponseStarted>,
        body: &SubresourceBodyFinished,
    ) -> Option<Self> {
        if request.handle() != body.handle()
            || response.is_some_and(|response| response.handle() != request.handle())
        {
            return None;
        }

        match body.result() {
            SubresourceBodyFinishedResult::Ready(response_body) => {
                let response = response?;
                let mut record = Self::success_with_body(
                    request.frame_id.clone(),
                    request.document_url.clone(),
                    request.url.clone(),
                    request.method.clone(),
                    request.request_headers.clone(),
                    request.request_body.clone(),
                    request.resource_type,
                    request.request_cookie_report.clone(),
                    response.redirect_chain.clone(),
                    response.final_url.clone(),
                    response.status,
                    response.response_headers.clone(),
                    response_body.clone(),
                    response.cookie_set_reports.clone(),
                )
                .with_request_handle(request.handle())
                .with_request_body_bytes(request.request_body_bytes.clone())
                .with_request_initiator_type(request.request_initiator_type)
                .with_from_cache(response.from_cache)
                .with_network_request_headers(response.network_request_headers.clone())
                .with_negotiated_http_version(response.negotiated_http_version);
                if let Some(status_text) = response.status_text.clone() {
                    record = record.with_response_status_text(status_text);
                }
                Some(record)
            }
            SubresourceBodyFinishedResult::Failed(error_text)
            | SubresourceBodyFinishedResult::FailedWithPartialBody { error_text, .. } => {
                Some(Self {
                    inner: Arc::new(SubresourceNetworkRecordInner {
                        frame_id: request.frame_id.clone(),
                        document_url: request.document_url.clone(),
                        url: request.url.clone(),
                        request_handle: Some(request.handle()),
                        websocket_socket_id: None,
                        method: request.method.clone(),
                        request_headers: request.request_headers.clone(),
                        request_body: request.request_body.clone(),
                        request_body_bytes: request.request_body_bytes.clone(),
                        resource_type: request.resource_type,
                        request_initiator_type: request.request_initiator_type,
                        request_cookie_report: request.request_cookie_report.clone(),
                        outcome: SubresourceNetworkOutcome::Failure {
                            error_text: error_text.clone(),
                        },
                        cookie_set_reports: response
                            .map(|response| response.cookie_set_reports.clone())
                            .unwrap_or_default(),
                        from_cache: response.is_some_and(|response| response.from_cache),
                        network_request_headers: response
                            .and_then(|response| response.network_request_headers.clone()),
                        negotiated_http_version: response
                            .and_then(|response| response.negotiated_http_version),
                    }),
                })
            }
        }
    }

    pub fn success(
        frame_id: Option<String>,
        document_url: Url,
        url: Url,
        method: String,
        request_headers: moli_fetch::RequestHeaders,
        request_body: Option<String>,
        resource_type: SubresourceResourceType,
        request_cookie_report: Option<StoredCookieQueryReport>,
        redirect_chain: Vec<NavigationRedirect>,
        final_url: Url,
        status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: String,
        cookie_set_reports: Vec<StoredCookieSetReport>,
    ) -> Self {
        Self::success_with_body(
            frame_id,
            document_url,
            url,
            method,
            request_headers,
            request_body,
            resource_type,
            request_cookie_report,
            redirect_chain,
            final_url,
            status,
            response_headers,
            SubresourceResponseBody::from_bytes(response_body.into_bytes()),
            cookie_set_reports,
        )
    }

    pub fn success_with_body(
        frame_id: Option<String>,
        document_url: Url,
        url: Url,
        method: String,
        request_headers: moli_fetch::RequestHeaders,
        request_body: Option<String>,
        resource_type: SubresourceResourceType,
        request_cookie_report: Option<StoredCookieQueryReport>,
        redirect_chain: Vec<NavigationRedirect>,
        final_url: Url,
        status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: SubresourceResponseBody,
        cookie_set_reports: Vec<StoredCookieSetReport>,
    ) -> Self {
        let request_body_bytes = request_body_text_bytes(&request_body);
        Self {
            inner: Arc::new(SubresourceNetworkRecordInner {
                frame_id,
                document_url,
                url,
                request_handle: None,
                websocket_socket_id: None,
                method,
                request_headers,
                request_body,
                request_body_bytes,
                resource_type,
                request_initiator_type: SubresourceRequestInitiatorType::Script,
                request_cookie_report,
                outcome: SubresourceNetworkOutcome::Success {
                    redirect_chain,
                    final_url,
                    status,
                    status_text: None,
                    response_headers,
                    response_body,
                },
                cookie_set_reports,
                from_cache: false,
                network_request_headers: None,
                negotiated_http_version: None,
            }),
        }
    }

    pub fn failure(
        frame_id: Option<String>,
        document_url: Url,
        url: Url,
        method: String,
        request_headers: moli_fetch::RequestHeaders,
        request_body: Option<String>,
        resource_type: SubresourceResourceType,
        error_text: String,
    ) -> Self {
        let request_body_bytes = request_body_text_bytes(&request_body);
        Self {
            inner: Arc::new(SubresourceNetworkRecordInner {
                frame_id,
                document_url,
                url,
                request_handle: None,
                websocket_socket_id: None,
                method,
                request_headers,
                request_body,
                request_body_bytes,
                resource_type,
                request_initiator_type: SubresourceRequestInitiatorType::Script,
                request_cookie_report: None,
                outcome: SubresourceNetworkOutcome::Failure { error_text },
                cookie_set_reports: Vec::new(),
                from_cache: false,
                network_request_headers: None,
                negotiated_http_version: None,
            }),
        }
    }

    pub fn with_websocket_socket_id(mut self, socket_id: u64) -> Self {
        Arc::make_mut(&mut self.inner).websocket_socket_id = Some(socket_id);
        self
    }

    pub fn with_request_handle(mut self, handle: SubresourceNetworkRequestHandle) -> Self {
        Arc::make_mut(&mut self.inner).request_handle = Some(handle);
        self
    }

    pub fn with_request_body_bytes(mut self, request_body_bytes: Option<Vec<u8>>) -> Self {
        let inner = Arc::make_mut(&mut self.inner);
        inner.request_body_bytes =
            request_body_bytes.or_else(|| request_body_text_bytes(&inner.request_body));
        self
    }

    pub fn with_request_initiator_type(
        mut self,
        request_initiator_type: SubresourceRequestInitiatorType,
    ) -> Self {
        Arc::make_mut(&mut self.inner).request_initiator_type = request_initiator_type;
        self
    }

    pub fn with_response_status_text(mut self, status_text: impl Into<String>) -> Self {
        if let SubresourceNetworkOutcome::Success {
            status_text: current,
            ..
        } = &mut Arc::make_mut(&mut self.inner).outcome
        {
            *current = Some(status_text.into());
        }
        self
    }

    pub fn with_from_cache(mut self, from_cache: bool) -> Self {
        Arc::make_mut(&mut self.inner).from_cache = from_cache;
        self
    }

    pub fn with_network_request_headers(
        mut self,
        network_request_headers: Option<Vec<(String, String)>>,
    ) -> Self {
        Arc::make_mut(&mut self.inner).network_request_headers = network_request_headers;
        self
    }

    pub fn with_negotiated_http_version(
        mut self,
        negotiated_http_version: Option<NegotiatedHttpVersion>,
    ) -> Self {
        Arc::make_mut(&mut self.inner).negotiated_http_version = negotiated_http_version;
        self
    }

    pub fn request_handle(&self) -> Option<SubresourceNetworkRequestHandle> {
        self.inner.request_handle
    }

    pub fn websocket_socket_id(&self) -> Option<u64> {
        self.inner.websocket_socket_id
    }

    pub fn url(&self) -> &Url {
        &self.inner.url
    }

    pub fn frame_id(&self) -> Option<&str> {
        self.inner.frame_id.as_deref()
    }

    pub fn document_url(&self) -> &Url {
        &self.inner.document_url
    }

    pub fn method(&self) -> &str {
        &self.inner.method
    }

    pub fn request_headers(&self) -> &moli_fetch::RequestHeaders {
        &self.inner.request_headers
    }

    pub fn request_body(&self) -> Option<&str> {
        self.inner.request_body.as_deref()
    }

    pub fn request_body_bytes(&self) -> Option<&[u8]> {
        self.inner.request_body_bytes.as_deref()
    }

    pub fn resource_type(&self) -> SubresourceResourceType {
        self.inner.resource_type
    }

    pub fn request_initiator_type(&self) -> SubresourceRequestInitiatorType {
        self.inner.request_initiator_type
    }

    pub fn request_cookie_report(&self) -> Option<&StoredCookieQueryReport> {
        self.inner.request_cookie_report.as_ref()
    }

    pub fn outcome(&self) -> &SubresourceNetworkOutcome {
        &self.inner.outcome
    }

    pub fn try_response_body_byte_eq(&self, other: &Self) -> io::Result<bool> {
        match (&self.inner.outcome, &other.inner.outcome) {
            (
                SubresourceNetworkOutcome::Success {
                    response_body: left,
                    ..
                },
                SubresourceNetworkOutcome::Success {
                    response_body: right,
                    ..
                },
            ) => left.try_byte_eq(right),
            _ => Ok(false),
        }
    }

    pub fn diagnostic_response_body_byte_eq(&self, other: &Self) -> bool {
        self.try_response_body_byte_eq(other).unwrap_or(false)
    }

    pub fn cookie_set_reports(&self) -> &[StoredCookieSetReport] {
        &self.inner.cookie_set_reports
    }

    pub fn from_cache(&self) -> bool {
        self.inner.from_cache
    }

    pub fn network_request_headers(&self) -> Option<&[(String, String)]> {
        self.inner.network_request_headers.as_deref()
    }

    pub fn negotiated_http_version(&self) -> Option<NegotiatedHttpVersion> {
        self.inner.negotiated_http_version
    }
}

fn request_body_text_bytes(request_body: &Option<String>) -> Option<Vec<u8>> {
    request_body.as_ref().map(|body| body.as_bytes().to_vec())
}

