pub(super) type WorkerExceptionError = Box<(V8ExceptionReport, Option<v8::Global<v8::Value>>)>;

// 开发 V8 允许使用 4 MiB 调用栈，Worker 必须另给 Rust 调用和 RangeError 留余量。
const WORKER_STACK_SIZE: usize = if cfg!(debug_assertions) { crate::v8_platform::V8_OWNER_NATIVE_STACK_BYTES } else { 4 * 1024 * 1024 };

#[derive(Debug, Clone, Copy, PartialEq, Eq, strum::EnumString, crate::webidl::WebIdlEnum)]
#[webidl(name = "WorkerType", parse_with = Self::parse_webidl_token)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum WorkerScriptKind {
    Classic,
    Module,
}

impl WorkerScriptKind {
    fn parse_webidl_token(value: &str) -> Option<Self> {
        value.parse().ok()
    }
}

#[derive(Debug, Clone)]
pub(crate) enum WorkerScriptSource {
    Text(String),
    Binary(Vec<u8>),
}

impl WorkerScriptSource {
    pub(crate) fn text(source: String) -> Self {
        Self::Text(source)
    }

    pub(crate) fn binary(bytes: Vec<u8>) -> Self {
        Self::Binary(bytes)
    }

    fn text_source(&self) -> Option<&str> {
        match self {
            Self::Text(source) => Some(source),
            Self::Binary(_) => None,
        }
    }

    fn module_source(&self) -> WorkerModuleSource {
        match self {
            Self::Text(source) => WorkerModuleSource::text(source.clone()),
            Self::Binary(bytes) => WorkerModuleSource::binary(bytes.clone()),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum WorkerGlobalKind {
    Dedicated {
        name: String,
    },
    Shared {
        name: String,
        storage_key: MoliStorageKey,
    },
    Service {
        registration_id: crate::runtime::ServiceWorkerRegistrationId,
        version_id: crate::runtime::ServiceWorkerVersionId,
        scope_url: url::Url,
    },
}

pub(crate) struct WorkerSpawnOptions {
    pub(crate) page_clock: Option<moli_time::PageClock>,
    pub(crate) fingerprint_profile: Option<Arc<moli_browser_profile::HuaibaoFingerprintProfile>>,
    pub(crate) global_count: Option<u32>,
    pub(crate) init_scripts: crate::worker::init_scripts::WorkerInitScripts,
    pub(crate) canvas_backend: Option<moli_browser_profile::CanvasBackend>,
    pub(crate) rendering: moli_browser_profile::PageRenderingOptions,
    pub(crate) script_source: WorkerScriptSource,
    pub(crate) script_url: String,
    pub(crate) request_client: ResourceRequestClient,
    pub(crate) script_kind: WorkerScriptKind,
    /// AudioWorklet 要加载的模块地址；普通 Worker 为 None。
    pub(crate) audio_worklet_module_url: Option<url::Url>,
    pub(crate) module_static_import_initiator_url: Option<url::Url>,
    pub(crate) module_credentials_mode: RequestCredentialsMode,
    pub(crate) referrer_policy: Option<String>,
    pub(crate) module_static_import_content_security_policies: Vec<String>,
    pub(crate) content_security_policies: Vec<String>,
    pub(crate) content_security_report_only_policies: Vec<String>,
    pub(crate) content_security_reporting_endpoints: ContentSecurityPolicyReportingEndpoints,
    pub(crate) network_policy: WorkerNetworkPolicy,
    pub(crate) policy_context: crate::types::SubresourcePolicyContext,
    pub(crate) worker_context_runtime: RendererWorkerContextRuntime,
    pub(crate) global_kind: WorkerGlobalKind,
    pub(crate) api_storage_key: Option<BroadcastChannelStorageKey>,
    /// Top-level site used only when the worker global storage key cannot be
    /// inherited from an explicit API, creator, or shared-worker instance key.
    pub(crate) broadcast_channel_top_level_site: Option<String>,
    pub(crate) creator_storage_key: Option<MoliStorageKey>,
    pub(crate) service_worker_runtime: Option<ServiceWorkerRuntimeService>,
    pub(crate) reserved_service_worker_client_id: Option<ServiceWorkerClientId>,
    pub(crate) indexed_db_manager: Option<crate::context_bootstrap::WeakIndexedDbManager>,
    pub(crate) storage_bucket_store: Option<crate::context_bootstrap::SharedStorageBucketStore>,
    pub(crate) bootstrap_completion_tx: Option<mpsc::UnboundedSender<WorkerBootstrapCompletion>>,
    #[cfg(feature = "devtools-protocol")]
    pub(crate) pause_evaluation_until_debugger: bool,
    #[cfg(test)]
    test_request_client_owner: Option<ResourceRequestClientOwner>,
}

#[cfg(test)]
pub(crate) enum WorkerTestRequestClient {
    Handle(ResourceRequestClient),
    Owned(ResourceRequestClientOwner),
}

#[cfg(test)]
pub(crate) struct WorkerTestHandle {
    handle: Option<WorkerHandle>,
    _request_client_owner: Option<ResourceRequestClientOwner>,
}

#[cfg(test)]
impl std::ops::Deref for WorkerTestHandle {
    type Target = WorkerHandle;

    fn deref(&self) -> &Self::Target {
        self.handle
            .as_ref()
            .expect("test worker handle was already joined")
    }
}

#[cfg(test)]
impl std::ops::DerefMut for WorkerTestHandle {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.handle
            .as_mut()
            .expect("test worker handle was already joined")
    }
}

#[cfg(test)]
impl WorkerTestHandle {
    pub(crate) fn terminate_and_join(mut self) {
        if let Some(handle) = self.handle.take() {
            handle.terminate_and_join();
        }
    }
}

#[cfg(test)]
impl Drop for WorkerTestHandle {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            handle.terminate_and_join();
        }
    }
}

#[cfg(test)]
impl From<ResourceRequestClient> for WorkerTestRequestClient {
    fn from(client: ResourceRequestClient) -> Self {
        Self::Handle(client)
    }
}

#[cfg(test)]
impl From<ResourceRequestClientOwner> for WorkerTestRequestClient {
    fn from(owner: ResourceRequestClientOwner) -> Self {
        Self::Owned(owner)
    }
}

impl WorkerSpawnOptions {
    #[cfg(test)]
    pub(crate) fn new(script_source: String, script_url: String) -> Self {
        Self::with_source(WorkerScriptSource::text(script_source), script_url)
    }

    #[cfg(test)]
    pub(crate) fn with_source(script_source: WorkerScriptSource, script_url: String) -> Self {
        let request_client_owner = worker_test_request_client();
        let mut options = Self::with_source_and_request_client(
            script_source,
            script_url,
            request_client_owner.handle(),
        );
        options.test_request_client_owner = Some(request_client_owner);
        options
    }

    pub(crate) fn new_with_request_client(
        script_source: String,
        script_url: String,
        request_client: ResourceRequestClient,
    ) -> Self {
        Self::with_source_and_request_client(
            WorkerScriptSource::text(script_source),
            script_url,
            request_client,
        )
    }

    /// 创建尚未绑定指纹的启动参数；参数为脚本/URL及请求句柄，返回独立options，无错误；调用者按真实创建者显式选择快照，Shared/Service默认不继承连接页面。
    pub(crate) fn with_source_and_request_client(
        script_source: WorkerScriptSource,
        script_url: String,
        request_client: ResourceRequestClient,
    ) -> Self {
        Self {
            page_clock: moli_v8_platform::current_clock(),
            fingerprint_profile: None,
            global_count: None,
            init_scripts: Vec::new(),
            canvas_backend: None,
            rendering: Default::default(),
            script_source,
            script_url,
            request_client,
            script_kind: WorkerScriptKind::Classic,
            audio_worklet_module_url: None,
            module_static_import_initiator_url: None,
            module_credentials_mode: RequestCredentialsMode::SameOrigin,
            referrer_policy: None,
            module_static_import_content_security_policies: Vec::new(),
            content_security_policies: Vec::new(),
            content_security_report_only_policies: Vec::new(),
            content_security_reporting_endpoints: ContentSecurityPolicyReportingEndpoints::default(
            ),
            network_policy: WorkerNetworkPolicy::default(),
            policy_context: Default::default(),
            worker_context_runtime: RendererWorkerContextRuntime::new(
                crate::message_port_runtime::new_message_port_registry(),
                crate::broadcast_channel_runtime::new_broadcast_channel_registry(),
            ),
            global_kind: WorkerGlobalKind::Dedicated {
                name: String::new(),
            },
            api_storage_key: None,
            broadcast_channel_top_level_site: None,
            creator_storage_key: None,
            service_worker_runtime: None,
            reserved_service_worker_client_id: None,
            indexed_db_manager: None,
            storage_bucket_store: None,
            bootstrap_completion_tx: None,
            #[cfg(feature = "devtools-protocol")]
            pause_evaluation_until_debugger: false,
            #[cfg(test)]
            test_request_client_owner: None,
        }
    }

    #[cfg(test)]
    pub(crate) fn with_request_client(
        mut self,
        request_client: impl Into<WorkerTestRequestClient>,
    ) -> Self {
        match request_client.into() {
            WorkerTestRequestClient::Handle(request_client) => {
                self.request_client = request_client;
                self.test_request_client_owner = None;
            }
            WorkerTestRequestClient::Owned(owner) => {
                self.request_client = owner.handle();
                self.test_request_client_owner = Some(owner);
            }
        }
        self
    }

    /// 保存创建者的只读指纹快照；参数为可选Arc，返回启动参数，无错误；只增加引用计数，不跨线程传V8句柄或复制像素表。
    pub(crate) fn with_fingerprint_profile(mut self, profile: Option<Arc<moli_browser_profile::HuaibaoFingerprintProfile>>) -> Self {
        self.fingerprint_profile = profile;
        self
    }

    /// 捕获创建者的计数目标；count为可选初始化数量，返回启动参数，无错误；不向Shared/Service隐式继承。
    pub(crate) fn with_global_count(mut self, count: Option<u32>) -> Self { self.global_count = count; self }

    /// 附带在 Worker 原脚本之前执行的宿主脚本；参数为共享文本列表，返回启动参数，无错误。
    pub(crate) fn with_init_scripts(mut self, scripts: crate::worker::init_scripts::WorkerInitScripts) -> Self { self.init_scripts = scripts; self }

    /// 继承创建者后端；backend为已解析值，返回更新参数，无错误；只传纯Rust值，不传Realm句柄。
    /// 继承创建者计算开关；value为纯Rust配置，返回自身，无错误；须在用户Worker脚本前安装。
    pub(crate) fn with_rendering(mut self,value:moli_browser_profile::PageRenderingOptions)->Self{self.rendering=value;self}
    pub(crate) fn with_canvas_backend(mut self, backend: moli_browser_profile::CanvasBackend) -> Self { self.canvas_backend = Some(backend); self }

    pub(crate) fn with_script_kind(mut self, script_kind: WorkerScriptKind) -> Self {
        self.script_kind = script_kind;
        self
    }

    /// 标记为 AudioWorklet 的载体；`url` 是唯一允许动态导入的模块，None 表示普通 Worker。
    pub(crate) fn with_audio_worklet_module_url(mut self, url: Option<url::Url>) -> Self { self.audio_worklet_module_url = url; self }

    pub(crate) fn with_module_credentials_mode(
        mut self,
        credentials_mode: RequestCredentialsMode,
    ) -> Self {
        self.module_credentials_mode = credentials_mode;
        self
    }

    pub(crate) fn with_module_static_import_initiator_url(mut self, url: url::Url) -> Self {
        self.module_static_import_initiator_url = Some(url);
        self
    }

    pub(crate) fn with_referrer_policy(mut self, referrer_policy: Option<String>) -> Self {
        self.referrer_policy = referrer_policy;
        self
    }

    pub(crate) fn with_content_security_policies(mut self, policies: Vec<String>) -> Self {
        self.content_security_policies = policies;
        self
    }

    pub(crate) fn with_module_static_import_content_security_policies(
        mut self,
        policies: Vec<String>,
    ) -> Self {
        self.module_static_import_content_security_policies = policies;
        self
    }

    pub(crate) fn with_content_security_report_only_policies(
        mut self,
        policies: Vec<String>,
    ) -> Self {
        self.content_security_report_only_policies = policies;
        self
    }

    pub(crate) fn with_content_security_reporting_endpoints(
        mut self,
        endpoints: ContentSecurityPolicyReportingEndpoints,
    ) -> Self {
        self.content_security_reporting_endpoints = endpoints;
        self
    }

    pub(crate) fn with_network_policy(mut self, network_policy: WorkerNetworkPolicy) -> Self {
        self.network_policy = network_policy;
        self
    }

    pub(crate) fn with_policy_context(
        mut self,
        policy_context: crate::types::SubresourcePolicyContext,
    ) -> Self {
        self.policy_context = policy_context;
        self
    }

    pub(crate) fn with_worker_context_runtime(
        mut self,
        runtime: RendererWorkerContextRuntime,
    ) -> Self {
        self.worker_context_runtime = runtime;
        self
    }

    pub(crate) fn with_global_kind(mut self, global_kind: WorkerGlobalKind) -> Self {
        self.global_kind = global_kind;
        self
    }

    pub(crate) fn with_storage_key_top_level_site(self, top_level_site: Option<String>) -> Self {
        self.with_broadcast_channel_top_level_site(top_level_site)
    }

    pub(crate) fn with_api_storage_key(
        mut self,
        storage_key: Option<BroadcastChannelStorageKey>,
    ) -> Self {
        self.api_storage_key = storage_key;
        self
    }

    pub(crate) fn with_broadcast_channel_top_level_site(
        mut self,
        top_level_site: Option<String>,
    ) -> Self {
        self.broadcast_channel_top_level_site = top_level_site;
        self
    }

    pub(crate) fn with_creator_storage_key(mut self, storage_key: MoliStorageKey) -> Self {
        self.creator_storage_key = Some(storage_key);
        self
    }

    pub(crate) fn with_service_worker_runtime(
        mut self,
        runtime: ServiceWorkerRuntimeService,
    ) -> Self {
        self.service_worker_runtime = Some(runtime);
        self
    }

    pub(crate) fn with_reserved_service_worker_client_id(
        mut self,
        client_id: ServiceWorkerClientId,
    ) -> Self {
        self.reserved_service_worker_client_id = Some(client_id);
        self
    }

    pub(crate) fn with_indexed_db_manager(
        mut self,
        indexed_db_manager: Option<crate::context_bootstrap::WeakIndexedDbManager>,
    ) -> Self {
        self.indexed_db_manager = indexed_db_manager;
        self
    }

    pub(crate) fn with_storage_bucket_store(
        mut self,
        storage_bucket_store: Option<crate::context_bootstrap::SharedStorageBucketStore>,
    ) -> Self {
        self.storage_bucket_store = storage_bucket_store;
        self
    }

    pub(crate) fn with_bootstrap_completion_sender(
        mut self,
        sender: mpsc::UnboundedSender<WorkerBootstrapCompletion>,
    ) -> Self {
        self.bootstrap_completion_tx = Some(sender);
        self
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn with_pause_evaluation_until_debugger(mut self, pause: bool) -> Self {
        self.pause_evaluation_until_debugger = pause;
        self
    }
}

#[cfg(test)]
mod worker_script_kind_tests {
    use super::WorkerScriptKind;
    use std::str::FromStr;

    #[test]
    fn worker_script_kind_parses_worker_options_type_tokens() {
        assert_eq!(
            WorkerScriptKind::from_str("classic"),
            Ok(WorkerScriptKind::Classic)
        );
        assert_eq!(
            WorkerScriptKind::from_str("module"),
            Ok(WorkerScriptKind::Module)
        );
        assert!(WorkerScriptKind::from_str("Module").is_err());
        assert!(WorkerScriptKind::from_str("shared").is_err());
    }
}

pub(super) struct ActiveTimer {
    id: u32,
    callback: super::timer_callback::WorkerTimerCallback,
    delay: Duration,
    is_interval: bool,
    /// 嵌套层级，每次 setInterval 重复后更新；内部任务为 `None`。
    html_timer: Option<crate::html_timer::HtmlTimerTask>,
    extra_args: Vec<v8::Global<v8::Value>>,
    next_fire: std::time::Instant,
}
