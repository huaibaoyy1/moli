pub(super) struct WorkerModuleBootstrapJob {
    runtime: WorkerModuleRuntime,
    source: WorkerModuleSource,
    root_url: Url,
    static_import_initiator_url: Url,
}

impl WorkerModuleBootstrapJob {
    fn script_url(&self) -> &str {
        self.root_url.as_str()
    }

    fn advance(&mut self, scope: &mut v8::PinScope<'_, '_>) -> WorkerModuleAdvance {
        let root_key = WorkerModuleKey::javascript_or_wasm(self.root_url.clone());
        let root_referrer_policy = self
            .runtime
            .graph
            .borrow()
            .root_referrer_policy()
            .map(str::to_owned);
        let root_entry = match ensure_worker_module_entry(
            scope,
            &self.runtime.graph,
            &self.source,
            root_key,
            self.root_url.clone(),
            root_referrer_policy,
        ) {
            Ok(root_entry) => root_entry,
            Err(error) => return WorkerModuleAdvance::Failed(error),
        };
        match continue_worker_module_graph(
            scope,
            &self.runtime.graph,
            root_entry,
            &self.static_import_initiator_url,
            WorkerModuleGraphFetchCspSource::StaticModuleGraph,
            BrowserRequestMetadata::Fetch,
        ) {
            Ok(WorkerModuleGraphBuild::Ready) => {
                WorkerModuleAdvance::ReadyToInstantiate { root_entry }
            }
            Ok(WorkerModuleGraphBuild::NeedFetches(requests)) => {
                WorkerModuleAdvance::NeedFetches(requests)
            }
            Err(error) => WorkerModuleAdvance::Failed(error),
        }
    }

    fn finish_fetch(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        request: &WorkerModuleGraphFetchRequest,
        completion: &WorkerModuleGraphFetchCompletion,
    ) -> WorkerModuleBootstrapResult<()> {
        let fetched_source = match &completion.result {
            Ok(source) => source,
            Err(message) => {
                return Err(Box::new(worker_bootstrap_error(
                    scope,
                    request.initiator_url.as_str(),
                    message,
                    WorkerParentErrorEventKind::Event,
                )));
            }
        };
        let target_entry = cache_worker_module_fetched_source(scope, &self.runtime.graph, request, fetched_source)?;
        self.runtime.graph.borrow_mut().add_dependency(
            request
                .parent_entry
                .expect("bootstrap graph fetch must have a parent entry"),
            request.specifier.clone(),
            request.attributes.clone(),
            target_entry,
        );
        Ok(())
    }

    fn resume_fetch_with_pending_keys(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        request: &WorkerModuleGraphFetchRequest,
        completion: &WorkerModuleGraphFetchCompletion,
        pending_keys: HashSet<WorkerModuleKey>,
    ) -> WorkerModuleAdvance {
        if let Err(error) = self.finish_fetch(scope, request, completion) {
            return WorkerModuleAdvance::Failed(error);
        }
        let root_key = WorkerModuleKey::javascript_or_wasm(self.root_url.clone());
        let root_entry = match self.runtime.graph.borrow().entry_for_key(&root_key) {
            Some(entry) => entry,
            None => {
                return WorkerModuleAdvance::Failed(Box::new(worker_bootstrap_error(
                    scope,
                    self.root_url.as_str(),
                    "Module worker root disappeared while resuming graph fetch",
                    WorkerParentErrorEventKind::Event,
                )));
            }
        };
        match continue_worker_module_graph_with_pending_keys(
            scope,
            &self.runtime.graph,
            root_entry,
            &self.static_import_initiator_url,
            WorkerModuleGraphFetchCspSource::StaticModuleGraph,
            BrowserRequestMetadata::Fetch,
            pending_keys,
        ) {
            Ok(WorkerModuleGraphBuild::Ready) => {
                WorkerModuleAdvance::ReadyToInstantiate { root_entry }
            }
            Ok(WorkerModuleGraphBuild::NeedFetches(requests)) => {
                WorkerModuleAdvance::NeedFetches(requests)
            }
            Err(error) => WorkerModuleAdvance::Failed(error),
        }
    }
}

enum WorkerModuleAdvance {
    ReadyToInstantiate { root_entry: usize },
    NeedFetches(WorkerModuleGraphFetchBatch),
    Failed(Box<WorkerBootstrapError>),
}

#[derive(Clone)]
pub(super) struct WorkerModuleGraphFetchRequest {
    fetch_id: WorkerModuleGraphFetchId,
    key: WorkerModuleKey,
    initiator_url: Url,
    csp_source: WorkerModuleGraphFetchCspSource,
    parent_entry: Option<usize>,
    specifier: String,
    attributes: ModuleAttributesKey,
    credentials_mode: RequestCredentialsMode,
    referrer_policy: Option<String>,
    browser_request_metadata: BrowserRequestMetadata,
}

#[derive(Clone)]
pub(super) struct WorkerModuleGraphFetchBatch {
    requests: Vec<WorkerModuleGraphFetchRequest>,
}

impl WorkerModuleGraphFetchBatch {
    fn new(requests: Vec<WorkerModuleGraphFetchRequest>) -> Self {
        debug_assert!(
            !requests.is_empty(),
            "worker module graph fetch batch should not be empty"
        );
        Self { requests }
    }

    fn single(request: WorkerModuleGraphFetchRequest) -> Self {
        Self::new(vec![request])
    }

    fn is_empty(&self) -> bool {
        self.requests.is_empty()
    }

    pub(super) fn contains_fetch_id(&self, fetch_id: WorkerModuleGraphFetchId) -> bool {
        self.requests
            .iter()
            .any(|request| request.fetch_id == fetch_id)
    }

    fn remove_by_fetch_id(
        &mut self,
        fetch_id: WorkerModuleGraphFetchId,
    ) -> Option<WorkerModuleGraphFetchRequest> {
        let index = self
            .requests
            .iter()
            .position(|request| request.fetch_id == fetch_id)?;
        Some(self.requests.remove(index))
    }

    fn extend(&mut self, other: WorkerModuleGraphFetchBatch) {
        self.requests.extend(other.requests);
    }

    fn pending_keys(&self) -> HashSet<WorkerModuleKey> {
        self.requests
            .iter()
            .map(|request| request.key.clone())
            .collect()
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = &WorkerModuleGraphFetchRequest> {
        self.requests.iter()
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) enum WorkerModuleGraphFetchCspSource {
    StaticModuleGraph,
    DynamicImportGraph,
}

#[derive(Eq, Hash, PartialEq)]
struct WorkerModuleFetchKey {
    module: WorkerModuleKey,
    initiator_url: Url,
    csp_source: WorkerModuleGraphFetchCspSource,
    credentials_mode: RequestCredentialsMode,
    referrer_policy: Option<String>,
    metadata: std::mem::Discriminant<BrowserRequestMetadata>,
}

impl WorkerModuleGraphFetchRequest {
    fn new(
        fetch_id: WorkerModuleGraphFetchId,
        key: WorkerModuleKey,
        initiator_url: Url,
        csp_source: WorkerModuleGraphFetchCspSource,
        parent_entry: Option<usize>,
        specifier: String,
        attributes: ModuleAttributesKey,
        credentials_mode: RequestCredentialsMode,
        referrer_policy: Option<String>,
        browser_request_metadata: BrowserRequestMetadata,
    ) -> Self {
        Self {
            fetch_id,
            key,
            initiator_url,
            csp_source,
            parent_entry,
            specifier,
            attributes,
            credentials_mode,
            referrer_policy,
            browser_request_metadata,
        }
    }

    pub(super) fn fetch_id(&self) -> WorkerModuleGraphFetchId {
        self.fetch_id
    }

    pub(super) fn url(&self) -> &Url {
        &self.key.url
    }

    pub(super) fn initiator_url(&self) -> &Url {
        &self.initiator_url
    }

    pub(super) fn csp_source(&self) -> WorkerModuleGraphFetchCspSource {
        self.csp_source
    }

    pub(super) fn module_type(&self) -> WorkerModuleType {
        self.key.module_type
    }

    pub(super) fn credentials_mode(&self) -> RequestCredentialsMode {
        self.credentials_mode
    }

    pub(super) fn referrer_policy(&self) -> Option<&str> {
        self.referrer_policy.as_deref()
    }

    pub(super) fn browser_request_metadata(&self) -> BrowserRequestMetadata {
        worker_module_browser_request_metadata(self.key.module_type, self.browser_request_metadata)
    }

    fn graph_browser_request_metadata(&self) -> BrowserRequestMetadata {
        self.browser_request_metadata
    }

    /// 返回代表本请求网络语义的共享键。同模块的请求仍需分别通过不同的 CSP、凭证或来源约束。
    fn fetch_key(&self) -> WorkerModuleFetchKey {
        WorkerModuleFetchKey {
            module: self.key.clone(),
            initiator_url: self.initiator_url.clone(),
            csp_source: self.csp_source,
            credentials_mode: self.credentials_mode,
            referrer_policy: self.referrer_policy.clone(),
            metadata: std::mem::discriminant(&self.browser_request_metadata()),
        }
    }
}

fn worker_module_browser_request_metadata(
    module_type: WorkerModuleType,
    graph_metadata: BrowserRequestMetadata,
) -> BrowserRequestMetadata {
    match module_type {
        WorkerModuleType::Json => BrowserRequestMetadata::JsonModule,
        WorkerModuleType::JavaScriptOrWebAssembly => graph_metadata,
    }
}

struct WorkerModuleGraph {
    credentials_mode: RequestCredentialsMode,
    root_referrer_policy: Option<String>,
    failed_compiles: HashMap<WorkerModuleKey, WorkerBootstrapError>,
    // 由图持有完成所有权，单个导入失败不会丢弃其它已经在途的请求。
    pending_fetches: HashMap<WorkerModuleGraphFetchId, WorkerModuleGraphFetchRequest>,
    pending_fetch_ids: HashMap<WorkerModuleFetchKey, WorkerModuleGraphFetchId>,
    records: Vec<WorkerModuleRecord>,
    entries_by_key: HashMap<WorkerModuleKey, usize>,
    module_to_entries: HashMap<i32, Vec<usize>>,
}

struct WorkerModuleRecord {
    key: WorkerModuleKey,
    source_url: Url,
    json_value: Option<v8::Global<v8::Value>>,
    module: v8::Global<v8::Module>,
    requests: Vec<WorkerModuleRequest>,
    dependencies: Vec<WorkerModuleDependency>,
    wasm_module: Option<WasmModuleRecord>,
    referrer_policy: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct WorkerModuleKey {
    url: Url,
    module_type: WorkerModuleType,
    attributes: ModuleAttributesKey,
}

impl WorkerModuleKey {
    fn javascript_or_wasm(url: Url) -> Self {
        Self {
            url,
            module_type: WorkerModuleType::JavaScriptOrWebAssembly,
            attributes: ModuleAttributesKey::empty(),
        }
    }

    fn json(url: Url, attributes: ModuleAttributesKey) -> Self {
        Self {
            url,
            module_type: WorkerModuleType::Json,
            attributes,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum WorkerModuleType {
    // HTML keys the module map by the requested type. JavaScript and Wasm
    // share this entry; the fetched MIME type selects the compiled record.
    JavaScriptOrWebAssembly,
    Json,
}

impl WorkerModuleType {
    pub(super) fn response_kind(
        self,
        url: &Url,
        headers: &[(String, Vec<u8>)],
        bytes: &[u8],
    ) -> Result<WorkerScriptResourceKind, String> {
        match self {
            Self::Json => {
                super::module_mime::ensure_worker_json_module_mime_from_headers(headers)?;
                Ok(WorkerScriptResourceKind::JsonModule)
            }
            Self::JavaScriptOrWebAssembly => {
                if super::worker_response_has_webassembly_mime(headers) {
                    return Ok(WorkerScriptResourceKind::WebAssemblyModule);
                }
                super::ensure_worker_script_mime_acceptable(url, headers, bytes).map_err(
                    |error| {
                        error.replace(
                            "unsupported script MIME type",
                            "unsupported module script MIME type",
                        )
                    },
                )?;
                Ok(WorkerScriptResourceKind::JavaScript)
            }
        }
    }
}

#[derive(Clone)]
struct WorkerModuleRequest {
    specifier: String,
    attributes: ModuleAttributesKey,
    phase: ModuleImportPhase,
}

struct WorkerModuleDependency {
    specifier: String,
    attributes: ModuleAttributesKey,
    target_entry: usize,
}

enum WorkerSyntheticModuleRecord {
    Json(v8::Global<v8::Value>),
    WebAssembly(WasmModuleRecord),
}

impl WorkerModuleGraph {
    fn new(credentials_mode: RequestCredentialsMode, root_referrer_policy: Option<String>) -> Self {
        Self {
            credentials_mode,
            root_referrer_policy,
            failed_compiles: HashMap::new(),
            pending_fetches: HashMap::new(),
            pending_fetch_ids: HashMap::new(),
            records: Vec::new(),
            entries_by_key: HashMap::new(),
            module_to_entries: HashMap::new(),
        }
    }

    fn credentials_mode(&self) -> RequestCredentialsMode {
        self.credentials_mode
    }

    fn root_referrer_policy(&self) -> Option<&str> {
        self.root_referrer_policy.as_deref()
    }

    fn referrer_policy(&self, entry: usize) -> Option<&str> {
        self.records[entry].referrer_policy.as_deref()
    }

    fn referrer_policy_for_url(&self, url: &Url) -> Option<String> {
        self.records
            .iter()
            .find(|record| record.key.url == *url || record.source_url == *url)
            .and_then(|record| record.referrer_policy.clone())
            .or_else(|| self.root_referrer_policy.clone())
    }

    fn entry_for_key(&self, key: &WorkerModuleKey) -> Option<usize> {
        self.entries_by_key.get(key).copied()
    }

    /// 返回 `key` 对应的已缓存编译错误，保留原 V8 异常对象；网络错误不进入此映射。
    fn compile_error(&self, key: &WorkerModuleKey) -> Option<Box<WorkerBootstrapError>> {
        self.failed_compiles.get(key).map(clone_worker_compile_error)
    }

    /// 相同网络请求仍在途时复用它的 ID，保留每个等待者自己的图关联信息。
    fn reuse_fetch(&self, mut request: WorkerModuleGraphFetchRequest) -> WorkerModuleGraphFetchRequest {
        if let Some(fetch_id) = self.pending_fetch_ids.get(&request.fetch_key()) {
            request.fetch_id = *fetch_id;
        }
        request
    }

    fn insert(
        &mut self,
        key: WorkerModuleKey,
        source_url: Url,
        json_value: Option<v8::Global<v8::Value>>,
        module: v8::Global<v8::Module>,
        identity_hash: i32,
        requests: Vec<WorkerModuleRequest>,
        wasm_module: Option<WasmModuleRecord>,
        referrer_policy: Option<String>,
    ) -> usize {
        let entry = self.records.len();
        self.records.push(WorkerModuleRecord {
            key: key.clone(),
            source_url,
            json_value,
            module,
            requests,
            dependencies: Vec::new(),
            wasm_module,
            referrer_policy,
        });
        self.entries_by_key.insert(key, entry);
        self.module_to_entries
            .entry(identity_hash)
            .or_default()
            .push(entry);
        entry
    }

    fn module(&self, entry: usize) -> &v8::Global<v8::Module> {
        &self.records[entry].module
    }

    fn has_top_level_await(&self, scope: &mut v8::PinScope<'_, '_>, root_entry: usize) -> bool {
        let mut pending = vec![root_entry];
        let mut seen = HashSet::new();
        while let Some(entry) = pending.pop() {
            if !seen.insert(entry) {
                continue;
            }
            let module = v8::Local::new(scope, self.module(entry));
            if module.has_top_level_await() {
                return true;
            }
            for request in &self.records[entry].requests {
                if request.phase == ModuleImportPhase::Evaluation
                    && let Some(dependency) = self.resolve_static_dependency_entry(
                        module,
                        &request.specifier,
                        &request.attributes,
                    )
                {
                    pending.push(dependency);
                }
            }
        }
        false
    }

    fn requests(&self, entry: usize) -> Vec<WorkerModuleRequest> {
        self.records[entry].requests.clone()
    }

    fn add_dependency(
        &mut self,
        entry: usize,
        specifier: String,
        attributes: ModuleAttributesKey,
        target_entry: usize,
    ) {
        self.records[entry]
            .dependencies
            .push(WorkerModuleDependency {
                specifier,
                attributes,
                target_entry,
            });
    }

    fn url(&self, entry: usize) -> &Url {
        &self.records[entry].source_url
    }

    fn dependency_entry(
        &self,
        entry: usize,
        specifier: &str,
        attributes: &ModuleAttributesKey,
    ) -> Option<usize> {
        self.records[entry]
            .dependencies
            .iter()
            .find(|dependency| {
                dependency.specifier == specifier && dependency.attributes == *attributes
            })
            .map(|dependency| dependency.target_entry)
    }

    fn module_url_for(&self, module: v8::Local<'_, v8::Module>) -> Option<Url> {
        let entry = self.entry_for_module(module)?;
        Some(self.records[entry].source_url.clone())
    }

    fn wasm_instance_for_namespace<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
        namespace: v8::Local<'s, v8::Object>,
    ) -> Option<v8::Local<'s, v8::Object>> {
        for record in &self.records {
            let Some(wasm_record) = record.wasm_module.as_ref() else {
                continue;
            };
            let module = v8::Local::new(scope, &record.module);
            if !matches!(
                module.get_status(),
                v8::ModuleStatus::Instantiated
                    | v8::ModuleStatus::Evaluating
                    | v8::ModuleStatus::Evaluated
            ) {
                continue;
            }
            let candidate = module.get_module_namespace();
            if namespace.strict_equals(candidate) {
                return wasm_record.instance(scope);
            }
        }
        None
    }

    fn synthetic_module_record_for(
        &self,
        module: v8::Local<'_, v8::Module>,
    ) -> Option<WorkerSyntheticModuleRecord> {
        let entry = self.entry_for_module(module)?;
        let record = &self.records[entry];
        if let Some(wasm) = &record.wasm_module {
            return Some(WorkerSyntheticModuleRecord::WebAssembly(wasm.clone()));
        }
        match record.key.module_type {
            WorkerModuleType::Json => record
                .json_value
                .clone()
                .map(WorkerSyntheticModuleRecord::Json),
            WorkerModuleType::JavaScriptOrWebAssembly => None,
        }
    }

    fn resolve_static_dependency_entry(
        &self,
        referrer: v8::Local<'_, v8::Module>,
        specifier: &str,
        attributes: &ModuleAttributesKey,
    ) -> Option<usize> {
        let referrer_entry = self.entry_for_module(referrer)?;
        self.dependency_entry(referrer_entry, specifier, attributes)
    }

    fn resolve_static_dependency_record(
        &self,
        referrer: v8::Local<'_, v8::Module>,
        specifier: &str,
        attributes: &ModuleAttributesKey,
    ) -> Option<&WorkerModuleRecord> {
        let dependency_entry =
            self.resolve_static_dependency_entry(referrer, specifier, attributes)?;
        Some(&self.records[dependency_entry])
    }

    fn resolve_static_dependency(
        &self,
        referrer: v8::Local<'_, v8::Module>,
        specifier: &str,
        attributes: &ModuleAttributesKey,
    ) -> Option<&v8::Global<v8::Module>> {
        Some(
            &self
                .resolve_static_dependency_record(referrer, specifier, attributes)?
                .module,
        )
    }

    fn entry_for_module(&self, module: v8::Local<'_, v8::Module>) -> Option<usize> {
        let identity_hash = module.get_identity_hash().get();
        self.module_to_entries
            .get(&identity_hash)?
            .iter()
            .copied()
            .find(|entry| module == self.records[*entry].module)
    }
}

type WorkerModuleBootstrapResult<T> = Result<T, Box<WorkerBootstrapError>>;

/// 复制 `error` 的诊断以便再次交付，V8 全局句柄仍指向原对象，不触发 JS。
fn clone_worker_compile_error(error: &WorkerBootstrapError) -> Box<WorkerBootstrapError> {
    let (report, exception, kind) = error;
    Box::new((
        V8ExceptionReport {
            summary: report.summary.clone(),
            source: report.source.clone(),
            line: report.line,
            column: report.column,
            source_line: report.source_line.clone(),
            stack: report.stack.clone(),
            callback_context: report.callback_context.clone(),
            exception: report.exception.clone(),
        },
        exception.clone(),
        *kind,
    ))
}

enum WorkerModuleGraphBuild {
    Ready,
    NeedFetches(WorkerModuleGraphFetchBatch),
}

/// 在当前 Worker `scope` 登记 `request` 的完成所有权。返回是否需要发起网络请求，已登记的 ID 保持原 owner。
pub(super) fn register_worker_module_graph_fetch(
    scope: &mut v8::PinScope<'_, '_>,
    request: &WorkerModuleGraphFetchRequest,
) -> bool {
    let context = scope.get_current_context();
    let graph = context.get_slot::<RefCell<WorkerModuleGraph>>()
        .expect("worker module graph is installed before scheduling fetches");
    let mut graph = graph.borrow_mut();
    if graph.pending_fetches.contains_key(&request.fetch_id) {
        return false;
    }
    let previous = graph.pending_fetch_ids.insert(request.fetch_key(), request.fetch_id);
    debug_assert!(previous.is_none(), "equivalent requests must reuse the registered fetch id");
    graph.pending_fetches.insert(request.fetch_id, request.clone());
    true
}

/// 在当前 Worker 消费 `completion` 的所有权。成功请求的模块记录独立于等待者，网络错误只交付当前完成。
pub(super) fn complete_worker_module_graph_fetch(
    scope: &mut v8::PinScope<'_, '_>,
    completion: &WorkerModuleGraphFetchCompletion,
) -> bool {
    let context = scope.get_current_context();
    let Some(graph) = context.get_slot::<RefCell<WorkerModuleGraph>>() else { return false; };
    let Some(request) = graph.borrow_mut().pending_fetches.remove(&completion.fetch_id()) else { return false; };
    graph.borrow_mut().pending_fetch_ids.remove(&request.fetch_key());
    if let Ok(source) = completion.result() {
        // 即使原导入已失败，也保留完成记录或它确定的编译错误。
        let _ = cache_worker_module_fetched_source(scope, &graph, &request, source);
    }
    true
}

/// 按 `request` 的模块键和 `source` 的最终 URL 缓存编译结果。失败保留原编译错误供等待者重放。
fn cache_worker_module_fetched_source(
    scope: &mut v8::PinScope<'_, '_>,
    graph: &Rc<RefCell<WorkerModuleGraph>>,
    request: &WorkerModuleGraphFetchRequest,
    source: &WorkerModuleFetchedSource,
) -> WorkerModuleBootstrapResult<usize> {
    let referrer_policy = source.effective_referrer_policy(request.referrer_policy());
    ensure_worker_module_entry(scope, graph, source.source(), request.key.clone(), source.final_url().clone(), referrer_policy)
}

fn ensure_worker_module_entry(
    scope: &mut v8::PinScope<'_, '_>,
    graph: &Rc<RefCell<WorkerModuleGraph>>,
    source: &WorkerModuleSource,
    key: WorkerModuleKey,
    source_url: Url,
    referrer_policy: Option<String>,
) -> WorkerModuleBootstrapResult<usize> {
    if let Some(error) = graph.borrow().compile_error(&key) {
        return Err(error);
    }
    let existing_entry = graph.borrow().entry_for_key(&key);
    if let Some(entry) = existing_entry {
        return Ok(entry);
    }
    let (module, identity_hash, requests, wasm_module, json_value) =
        compile_worker_module_record(scope, source, &key, &source_url).inspect_err(|error| {
            graph.borrow_mut().failed_compiles.insert(key.clone(), *clone_worker_compile_error(error));
        })?;
    Ok(graph.borrow_mut().insert(
        key,
        source_url,
        json_value,
        module,
        identity_hash,
        requests,
        wasm_module,
        referrer_policy,
    ))
}

fn continue_worker_module_graph(
    scope: &mut v8::PinScope<'_, '_>,
    graph: &Rc<RefCell<WorkerModuleGraph>>,
    root_entry: usize,
    fetch_initiator_url: &Url,
    csp_source: WorkerModuleGraphFetchCspSource,
    browser_request_metadata: BrowserRequestMetadata,
) -> WorkerModuleBootstrapResult<WorkerModuleGraphBuild> {
    continue_worker_module_graph_with_pending_keys(
        scope,
        graph,
        root_entry,
        fetch_initiator_url,
        csp_source,
        browser_request_metadata,
        HashSet::new(),
    )
}

fn continue_worker_module_graph_with_pending_keys(
    scope: &mut v8::PinScope<'_, '_>,
    graph: &Rc<RefCell<WorkerModuleGraph>>,
    root_entry: usize,
    fetch_initiator_url: &Url,
    csp_source: WorkerModuleGraphFetchCspSource,
    browser_request_metadata: BrowserRequestMetadata,
    mut pending_keys: HashSet<WorkerModuleKey>,
) -> WorkerModuleBootstrapResult<WorkerModuleGraphBuild> {
    // The module map also contains source-only and unrelated dynamic imports.
    // Expand only evaluation edges reachable from this job's root.
    let mut pending_entries = vec![root_entry];
    let mut visited = HashSet::new();
    let mut pending_requests = Vec::new();
    while let Some(entry) = pending_entries.pop() {
        if !visited.insert(entry) {
            continue;
        }
        let url = graph.borrow().url(entry).clone();
        let requests = graph.borrow().requests(entry);
        for request in requests {
            if graph
                .borrow()
                .dependency_entry(entry, &request.specifier, &request.attributes)
                .is_none()
            {
                match resolve_worker_module_dependency(
                    scope,
                    graph,
                    entry,
                    &url,
                    fetch_initiator_url,
                    csp_source,
                    browser_request_metadata,
                    &request,
                    &mut pending_keys,
                )? {
                    WorkerModuleGraphBuild::Ready => {}
                    WorkerModuleGraphBuild::NeedFetches(requests) => {
                        pending_requests.extend(requests.requests);
                    }
                }
            }
            if request.phase == ModuleImportPhase::Evaluation
                && let Some(dependency) =
                    graph
                        .borrow()
                        .dependency_entry(entry, &request.specifier, &request.attributes)
            {
                pending_entries.push(dependency);
            }
        }
    }
    if !pending_requests.is_empty() {
        return Ok(WorkerModuleGraphBuild::NeedFetches(
            WorkerModuleGraphFetchBatch::new(pending_requests),
        ));
    }
    Ok(WorkerModuleGraphBuild::Ready)
}

fn resolve_worker_module_dependency(
    scope: &mut v8::PinScope<'_, '_>,
    graph: &Rc<RefCell<WorkerModuleGraph>>,
    entry: usize,
    url: &Url,
    fetch_initiator_url: &Url,
    csp_source: WorkerModuleGraphFetchCspSource,
    browser_request_metadata: BrowserRequestMetadata,
    request: &WorkerModuleRequest,
    pending_keys: &mut HashSet<WorkerModuleKey>,
) -> WorkerModuleBootstrapResult<WorkerModuleGraphBuild> {
    let dependency_url =
        resolve_worker_module_specifier(&request.specifier, url).map_err(|error| {
            Box::new(worker_bootstrap_error(
                scope,
                url.as_str(),
                &format!(
                    "Failed to resolve module worker dependency `{}`: {error}",
                    request.specifier
                ),
                WorkerParentErrorEventKind::Event,
            ))
        })?;
    let dependency_key = worker_module_key_for_attributes(&dependency_url, &request.attributes)
        .map_err(|message| {
            Box::new(worker_bootstrap_error(
                scope,
                url.as_str(),
                &format!("{message} for import `{}`", request.specifier),
                WorkerParentErrorEventKind::Event,
            ))
        })?;
    if let Some(error) = graph.borrow().compile_error(&dependency_key) {
        return Err(error);
    }
    let (dependency_key, dependency_source) =
        match load_worker_static_module_dependency(dependency_url, dependency_key.module_type)
            .map_err(|message| {
                Box::new(worker_bootstrap_error(
                    scope,
                    url.as_str(),
                    &message,
                    WorkerParentErrorEventKind::Event,
                ))
            })? {
            WorkerModuleDependencyLoad::Source { url, source } => {
                let dependency_key = worker_module_key_for_attributes(&url, &request.attributes)
                    .map_err(|message| {
                        Box::new(worker_bootstrap_error(
                            scope,
                            url.as_str(),
                            &format!("{message} for import `{}`", request.specifier),
                            WorkerParentErrorEventKind::Event,
                        ))
                    })?;
                (dependency_key, source)
            }
            WorkerModuleDependencyLoad::NeedFetch(dependency_url) => {
                let dependency_key =
                    worker_module_key_for_attributes(&dependency_url, &request.attributes)
                        .map_err(|message| {
                            Box::new(worker_bootstrap_error(
                                scope,
                                url.as_str(),
                                &format!("{message} for import `{}`", request.specifier),
                                WorkerParentErrorEventKind::Event,
                            ))
                        })?;
                let existing_entry = graph.borrow().entry_for_key(&dependency_key);
                if let Some(target_entry) = existing_entry {
                    graph.borrow_mut().add_dependency(
                        entry,
                        request.specifier.clone(),
                        request.attributes.clone(),
                        target_entry,
                    );
                    return Ok(WorkerModuleGraphBuild::Ready);
                }
                if !pending_keys.insert(dependency_key.clone()) {
                    return Ok(WorkerModuleGraphBuild::Ready);
                }
                let fetch_id = reserve_worker_module_graph_fetch_id(scope);
                let referrer_policy = graph.borrow().referrer_policy(entry).map(str::to_owned);
                return Ok(WorkerModuleGraphBuild::NeedFetches(
                    WorkerModuleGraphFetchBatch::single(graph.borrow().reuse_fetch(WorkerModuleGraphFetchRequest::new(
                        fetch_id,
                        dependency_key,
                        fetch_initiator_url.clone(),
                        csp_source,
                        Some(entry),
                        request.specifier.clone(),
                        request.attributes.clone(),
                        graph.borrow().credentials_mode(),
                        referrer_policy,
                        browser_request_metadata,
                    ))),
                ));
            }
        };
    let referrer_policy = graph.borrow().referrer_policy(entry).map(str::to_owned);
    let target_entry = ensure_worker_module_entry(
        scope,
        graph,
        &dependency_source,
        dependency_key.clone(),
        dependency_key.url.clone(),
        referrer_policy,
    )?;
    graph.borrow_mut().add_dependency(
        entry,
        request.specifier.clone(),
        request.attributes.clone(),
        target_entry,
    );
    Ok(WorkerModuleGraphBuild::Ready)
}

fn reserve_worker_module_graph_fetch_id(
    scope: &mut v8::PinScope<'_, '_>,
) -> WorkerModuleGraphFetchId {
    let slot = scope
        .get_current_context()
        .get_slot::<WorkerModuleRuntimeFetchIdSlot>()
        .expect("worker module runtime fetch id slot should be installed");
    let mut next_fetch_id = slot.next_fetch_id.borrow_mut();
    let fetch_id = *next_fetch_id;
    *next_fetch_id = next_fetch_id
        .checked_add(1)
        .expect("worker module graph fetch id space exhausted");
    fetch_id
}

fn reserve_worker_module_evaluation_id(
    scope: &mut v8::PinScope<'_, '_>,
) -> Result<WorkerModuleEvaluationId, String> {
    let slot = scope
        .get_current_context()
        .get_slot::<WorkerModuleRuntimeEvaluationSlot>()
        .ok_or_else(|| "worker module runtime evaluation slot is not installed".to_owned())?;
    let mut next_evaluation_id = slot.next_evaluation_id.borrow_mut();
    let evaluation_id = *next_evaluation_id;
    *next_evaluation_id += 1;
    Ok(evaluation_id)
}

