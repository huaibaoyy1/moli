use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::pin::pin;
use std::rc::Rc;

use crate::exception_reporting::{
    V8ExceptionReport, build_event_handler_exception_report, build_exception_report_without_stack,
};
use crate::module_runtime::{
    ModuleAttributesKey, ModuleImportPhase, WasmDependencyModuleMessages, WasmImportRecord,
    WasmModuleRecord, ensure_wasm_dependency_module_namespace_ready,
    evaluate_wasm_synthetic_module, preserve_current_v8_module_exception, throw_wasm_link_error,
    throw_wasm_synthetic_module_error, wasm_dependency_export_value,
};
use crate::util::{get_private_value, set_private_value, v8_string, v8str};
use crate::wasm_module_support::{
    prepare_wasm_module_record, v8_exception_message_or, wasm_evaluation_import_modules,
};
use moli_fetch::{BrowserRequestMetadata, RequestCredentialsMode};
use moli_webapi_declare::WebApiObject;
use tokio::sync::mpsc;
use url::Url;

use super::global_scope::worker_current_script_url;
use super::handle::{WorkerParentErrorEventKind, WorkerScriptResource, WorkerScriptResourceKind};
use crate::content_security_policy::ContentSecurityPolicyUrlViolation;

pub(super) type WorkerBootstrapError = (
    V8ExceptionReport,
    Option<v8::Global<v8::Value>>,
    WorkerParentErrorEventKind,
);

pub(super) type WorkerModuleGraphFetchId = u64;
pub(super) type WorkerModuleEvaluationId = u64;

const WORKER_MODULE_EVALUATION_REACTION_ID_SLOT: &str = "workerModuleEvaluationReactionId";
const WORKER_ORIGINAL_MODULE_ERROR_SLOT: &str = "workerOriginalModuleError";

#[derive(WebApiObject)]
#[webapi(plain)]
struct WorkerModuleEvaluationReactionDataDeclaration {
    #[webapi(slot = WORKER_MODULE_EVALUATION_REACTION_ID_SLOT)]
    evaluation_id: f64,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct WorkerImportMetaDeclaration<'scope> {
    #[webapi(data_property, enumerable)]
    url: v8::Local<'scope, v8::String>,

    #[webapi(
        method,
        enumerable,
        callback = worker_import_meta_resolve_callback,
        data = self.url,
        length = 1
    )]
    resolve: (),
}

pub(super) struct WorkerModuleGraphFetchCompletion {
    fetch_id: WorkerModuleGraphFetchId,
    result: Result<WorkerModuleFetchedSource, String>,
    csp_violation: Option<ContentSecurityPolicyUrlViolation>,
    csp_report_only_violation: Option<ContentSecurityPolicyUrlViolation>,
}

pub(super) struct WorkerModuleFetchedSource {
    final_url: Url,
    source: WorkerModuleSource,
    resource: Option<WorkerScriptResource>,
    response_referrer_policy: Option<String>,
}

#[derive(Clone)]
pub(super) enum WorkerModuleSource {
    Text(String),
    Binary(Vec<u8>),
}

pub(super) struct WorkerModuleEvaluationCompletion {
    evaluation_id: WorkerModuleEvaluationId,
    result: Result<(), String>,
}

pub(super) enum WorkerDynamicModuleImportAdvance {
    Complete,
    NeedFetches(WorkerModuleGraphFetchBatch),
    WaitingFetches,
    WaitingEvaluation {
        evaluation_id: WorkerModuleEvaluationId,
    },
}

#[derive(Clone, Copy)]
enum WorkerDynamicModuleImportErrorKind {
    Type,
    Syntax,
}

struct WorkerDynamicModuleImportError {
    message: String,
    kind: WorkerDynamicModuleImportErrorKind,
    rejection: Option<v8::Global<v8::Value>>,
    stage: WorkerDynamicModuleImportErrorStage,
}

type WorkerDynamicModuleImportResult<T> = Result<T, WorkerDynamicModuleImportError>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum WorkerDynamicModuleImportErrorStage {
    Graph,
    Instantiate,
    Evaluate,
}

impl WorkerDynamicModuleImportError {
    fn type_error(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            kind: WorkerDynamicModuleImportErrorKind::Type,
            rejection: None,
            stage: WorkerDynamicModuleImportErrorStage::Graph,
        }
    }

    fn syntax_error(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            kind: WorkerDynamicModuleImportErrorKind::Syntax,
            rejection: None,
            stage: WorkerDynamicModuleImportErrorStage::Graph,
        }
    }

    fn caught_instantiate_exception(
        scope: &mut v8::PinScope<'_, '_>,
        exception: Option<v8::Local<'_, v8::Value>>,
        fallback: impl Into<String>,
    ) -> Self {
        Self {
            message: fallback.into(),
            kind: WorkerDynamicModuleImportErrorKind::Type,
            rejection: exception.map(|exception| v8::Global::new(scope, exception)),
            stage: WorkerDynamicModuleImportErrorStage::Instantiate,
        }
    }

    fn caught_evaluation_exception(
        scope: &mut v8::PinScope<'_, '_>,
        exception: Option<v8::Local<'_, v8::Value>>,
        fallback: impl Into<String>,
    ) -> Self {
        Self {
            message: fallback.into(),
            kind: WorkerDynamicModuleImportErrorKind::Type,
            rejection: exception.map(|exception| v8::Global::new(scope, exception)),
            stage: WorkerDynamicModuleImportErrorStage::Evaluate,
        }
    }

    fn evaluation_rejection_value(
        scope: &mut v8::PinScope<'_, '_>,
        value: v8::Local<'_, v8::Value>,
        fallback: impl Into<String>,
    ) -> Self {
        Self {
            message: fallback.into(),
            kind: WorkerDynamicModuleImportErrorKind::Type,
            rejection: Some(v8::Global::new(scope, value)),
            stage: WorkerDynamicModuleImportErrorStage::Evaluate,
        }
    }

    /// 将 `error` 作为当前 Worker `scope` 的图加载拒绝。编译与 JSON 解析错误携带原对象，其余图错误沿既有类型交付。
    fn from_graph(scope: &mut v8::PinScope<'_, '_>, error: Box<WorkerBootstrapError>) -> Self {
        let (report, exception, _) = *error;
        let mut error = Self::type_error(report.summary);
        error.rejection = exception.filter(|exception| {
            let value = v8::Local::new(scope, exception);
            v8::Local::<v8::Object>::try_from(value).ok().is_some_and(|object| {
                get_private_value(scope, object, WORKER_ORIGINAL_MODULE_ERROR_SLOT).is_some()
            })
        });
        error
    }

    fn clone_for_scope(&self, scope: &mut v8::PinScope<'_, '_>) -> Self {
        Self {
            message: self.message.clone(),
            kind: self.kind,
            rejection: self
                .rejection
                .as_ref()
                .map(|value| v8::Global::new(scope, v8::Local::new(scope, value))),
            stage: self.stage,
        }
    }
}

impl From<String> for WorkerDynamicModuleImportError {
    fn from(message: String) -> Self {
        Self::type_error(message)
    }
}

impl WorkerModuleGraphFetchCompletion {
    pub(super) fn new(
        fetch_id: WorkerModuleGraphFetchId,
        result: Result<WorkerModuleFetchedSource, String>,
    ) -> Self {
        Self {
            fetch_id,
            result,
            csp_violation: None,
            csp_report_only_violation: None,
        }
    }

    pub(super) fn with_csp_violation(
        mut self,
        violation: ContentSecurityPolicyUrlViolation,
    ) -> Self {
        self.csp_violation = Some(violation);
        self
    }

    pub(super) fn with_csp_report_only_violation(
        mut self,
        violation: ContentSecurityPolicyUrlViolation,
    ) -> Self {
        self.csp_report_only_violation = Some(violation);
        self
    }

    pub(super) fn fetch_id(&self) -> WorkerModuleGraphFetchId {
        self.fetch_id
    }

    pub(super) fn csp_violation(&self) -> Option<&ContentSecurityPolicyUrlViolation> {
        self.csp_violation.as_ref()
    }

    pub(super) fn csp_report_only_violation(&self) -> Option<&ContentSecurityPolicyUrlViolation> {
        self.csp_report_only_violation.as_ref()
    }

    pub(super) fn result(&self) -> Result<&WorkerModuleFetchedSource, &str> {
        self.result.as_ref().map_err(String::as_str)
    }
}

impl WorkerModuleFetchedSource {
    pub(super) fn new(final_url: Url, source: WorkerModuleSource) -> Self {
        Self {
            final_url,
            source,
            resource: None,
            response_referrer_policy: None,
        }
    }

    pub(super) fn with_resource(mut self, resource: WorkerScriptResource) -> Self {
        self.resource = Some(resource);
        self
    }

    pub(super) fn with_response_referrer_policy(
        mut self,
        response_referrer_policy: Option<String>,
    ) -> Self {
        self.response_referrer_policy = response_referrer_policy;
        self
    }

    pub(super) fn final_url(&self) -> &Url {
        &self.final_url
    }

    pub(super) fn source(&self) -> &WorkerModuleSource {
        &self.source
    }

    pub(super) fn resource(&self) -> Option<&WorkerScriptResource> {
        self.resource.as_ref()
    }

    fn effective_referrer_policy(&self, inherited_referrer_policy: Option<&str>) -> Option<String> {
        self.response_referrer_policy
            .clone()
            .or_else(|| inherited_referrer_policy.map(str::to_owned))
    }
}

impl WorkerModuleSource {
    pub(super) fn from_response_parts(
        module_type: WorkerModuleType,
        url: &Url,
        headers: &[(String, Vec<u8>)],
        bytes: Vec<u8>,
    ) -> Result<Self, String> {
        let kind = module_type.response_kind(url, headers, &bytes)?;
        Ok(Self::from_bytes(kind, bytes))
    }

    pub(super) fn from_bytes(kind: WorkerScriptResourceKind, bytes: Vec<u8>) -> Self {
        if kind == WorkerScriptResourceKind::WebAssemblyModule {
            Self::binary(bytes)
        } else {
            Self::text(moli_encoding::decode_utf8(&bytes))
        }
    }

    pub(super) fn text(source: String) -> Self {
        Self::Text(source)
    }

    pub(super) fn binary(bytes: Vec<u8>) -> Self {
        Self::Binary(bytes)
    }

    fn text_source(&self) -> Option<&str> {
        match self {
            Self::Text(source) => Some(source),
            Self::Binary(_) => None,
        }
    }

    fn binary_source(&self) -> Option<&[u8]> {
        match self {
            Self::Text(_) => None,
            Self::Binary(bytes) => Some(bytes),
        }
    }
}

impl WorkerModuleEvaluationCompletion {
    fn new(evaluation_id: WorkerModuleEvaluationId, result: Result<(), String>) -> Self {
        Self {
            evaluation_id,
            result,
        }
    }

    pub(super) fn evaluation_id(&self) -> WorkerModuleEvaluationId {
        self.evaluation_id
    }

    pub(super) fn result(&self) -> Result<(), &str> {
        self.result.as_ref().map(|_| ()).map_err(String::as_str)
    }
}

pub(super) fn evaluate_module_worker_bootstrap_source(
    scope: &mut v8::PinScope<'_, '_>,
    source: WorkerModuleSource,
    script_url: &str,
    static_import_initiator_url: Option<Url>,
    credentials_mode: RequestCredentialsMode,
    referrer_policy: Option<String>,
    evaluation_completion_tx: mpsc::UnboundedSender<WorkerModuleEvaluationCompletion>,
) -> WorkerModuleBootstrapStart {
    let try_catch = pin!(v8::TryCatch::new(scope));
    let mut scope = try_catch.init();
    let root_url = match Url::parse(script_url) {
        Ok(url) => url,
        Err(_) => {
            return WorkerModuleBootstrapStart::Failed(Box::new(worker_bootstrap_error(
                &mut scope,
                script_url,
                "Module worker script URL is invalid",
                WorkerParentErrorEventKind::Event,
            )));
        }
    };
    let static_import_initiator_url =
        static_import_initiator_url.unwrap_or_else(|| root_url.clone());
    let runtime =
        WorkerModuleRuntime::new(credentials_mode, referrer_policy, evaluation_completion_tx);
    runtime.install_context_slot(scope.get_current_context());
    let mut bootstrap = runtime.start_bootstrap(source, root_url, static_import_initiator_url);
    match bootstrap.advance(&mut scope) {
        WorkerModuleAdvance::ReadyToInstantiate { root_entry } => {
            match finish_worker_module_bootstrap(
                &mut scope,
                &bootstrap.runtime,
                root_entry,
                script_url,
            ) {
                Ok(WorkerModuleFinish::Complete) => WorkerModuleBootstrapStart::Complete,
                Ok(WorkerModuleFinish::PendingEvaluation { evaluation_id }) => {
                    WorkerModuleBootstrapStart::Pending(Box::new(
                        WorkerModulePendingBootstrap::new_evaluation(bootstrap, evaluation_id),
                    ))
                }
                Err(error) => WorkerModuleBootstrapStart::Failed(error),
            }
        }
        WorkerModuleAdvance::NeedFetches(requests) => {
            WorkerModuleBootstrapStart::Pending(Box::new(
                WorkerModulePendingBootstrap::new_fetches(bootstrap, requests),
            ))
        }
        WorkerModuleAdvance::Failed(error) => WorkerModuleBootstrapStart::Failed(error),
    }
}

pub(super) enum WorkerModuleBootstrapStart {
    Complete,
    Pending(Box<WorkerModulePendingBootstrap>),
    Failed(Box<WorkerBootstrapError>),
}

pub(super) enum WorkerModuleBootstrapResume {
    Complete,
    NeedFetches(WorkerModuleGraphFetchBatch),
    WaitingFetches,
    WaitingEvaluation,
    Failed(Box<WorkerBootstrapError>),
}

pub(super) struct WorkerModulePendingBootstrap {
    job: WorkerModuleBootstrapJob,
    state: WorkerModulePendingBootstrapState,
}

enum WorkerModulePendingBootstrapState {
    Fetch(WorkerModuleGraphFetchBatch),
    Evaluation {
        evaluation_id: WorkerModuleEvaluationId,
    },
}

impl WorkerModulePendingBootstrap {
    fn new_fetches(
        job: WorkerModuleBootstrapJob,
        pending_requests: WorkerModuleGraphFetchBatch,
    ) -> Self {
        Self {
            job,
            state: WorkerModulePendingBootstrapState::Fetch(pending_requests),
        }
    }

    fn new_evaluation(
        job: WorkerModuleBootstrapJob,
        evaluation_id: WorkerModuleEvaluationId,
    ) -> Self {
        Self {
            job,
            state: WorkerModulePendingBootstrapState::Evaluation { evaluation_id },
        }
    }

    pub(super) fn pending_requests(&self) -> Option<&WorkerModuleGraphFetchBatch> {
        match &self.state {
            WorkerModulePendingBootstrapState::Fetch(requests) => Some(requests),
            WorkerModulePendingBootstrapState::Evaluation { .. } => None,
        }
    }

    pub(super) fn resume(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        completion: &WorkerModuleGraphFetchCompletion,
    ) -> WorkerModuleBootstrapResume {
        let fetch_id = completion.fetch_id();
        let WorkerModulePendingBootstrapState::Fetch(pending_requests) = &mut self.state else {
            return WorkerModuleBootstrapResume::Failed(Box::new(worker_bootstrap_error(
                scope,
                self.job.script_url(),
                "Module worker graph fetch completion arrived while waiting for evaluation",
                WorkerParentErrorEventKind::Event,
            )));
        };
        let Some(pending_request) = pending_requests.remove_by_fetch_id(fetch_id) else {
            return WorkerModuleBootstrapResume::Failed(Box::new(worker_bootstrap_error(
                scope,
                self.job.script_url(),
                &format!(
                    "Module worker graph fetch completion id {fetch_id} did not match any pending id"
                ),
                WorkerParentErrorEventKind::Event,
            )));
        };
        let pending_keys = pending_requests.pending_keys();
        match self.job.resume_fetch_with_pending_keys(
            scope,
            &pending_request,
            completion,
            pending_keys,
        ) {
            WorkerModuleAdvance::ReadyToInstantiate { root_entry } => {
                if !pending_requests.is_empty() {
                    return WorkerModuleBootstrapResume::WaitingFetches;
                }
                match finish_worker_module_bootstrap(
                    scope,
                    &self.job.runtime,
                    root_entry,
                    self.job.script_url(),
                ) {
                    Ok(WorkerModuleFinish::Complete) => WorkerModuleBootstrapResume::Complete,
                    Ok(WorkerModuleFinish::PendingEvaluation { evaluation_id }) => {
                        self.state =
                            WorkerModulePendingBootstrapState::Evaluation { evaluation_id };
                        WorkerModuleBootstrapResume::WaitingEvaluation
                    }
                    Err(error) => WorkerModuleBootstrapResume::Failed(error),
                }
            }
            WorkerModuleAdvance::NeedFetches(requests) => {
                let new_requests = requests.clone();
                pending_requests.extend(requests);
                WorkerModuleBootstrapResume::NeedFetches(new_requests)
            }
            WorkerModuleAdvance::Failed(error) => WorkerModuleBootstrapResume::Failed(error),
        }
    }

    pub(super) fn resume_evaluation(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        completion: WorkerModuleEvaluationCompletion,
    ) -> WorkerModuleBootstrapResume {
        let WorkerModulePendingBootstrapState::Evaluation { evaluation_id } = self.state else {
            return WorkerModuleBootstrapResume::Failed(Box::new(worker_bootstrap_error(
                scope,
                self.job.script_url(),
                "Module worker evaluation completion arrived while waiting for graph fetch",
                WorkerParentErrorEventKind::Event,
            )));
        };
        if completion.evaluation_id != evaluation_id {
            return WorkerModuleBootstrapResume::Failed(Box::new(worker_bootstrap_error(
                scope,
                self.job.script_url(),
                &format!(
                    "Module worker evaluation completion id {} did not match pending id {evaluation_id}",
                    completion.evaluation_id
                ),
                WorkerParentErrorEventKind::Event,
            )));
        }
        match completion.result {
            Ok(()) => WorkerModuleBootstrapResume::Complete,
            Err(message) => WorkerModuleBootstrapResume::Failed(Box::new(worker_bootstrap_error(
                scope,
                self.job.script_url(),
                &message,
                WorkerParentErrorEventKind::ErrorEvent,
            ))),
        }
    }
}

enum WorkerModuleFinish {
    Complete,
    PendingEvaluation {
        evaluation_id: WorkerModuleEvaluationId,
    },
}

/// 在 `scope` 中完成 `runtime` 的根模块 `root_entry` 求值。返回完成或待续状态，失败按 `script_url` 交付启动错误。
/// 调用方须进入 Worker Realm，宿主内部 Promise 在检查微任务前由宿主接管。
fn finish_worker_module_bootstrap(
    scope: &mut v8::PinScope<'_, '_>,
    runtime: &WorkerModuleRuntime,
    root_entry: usize,
    script_url: &str,
) -> WorkerModuleBootstrapResult<WorkerModuleFinish> {
    let try_catch = pin!(v8::TryCatch::new(scope));
    let mut scope = try_catch.init();
    let scope = &mut scope;
    let root_module_global = runtime.graph.borrow().module(root_entry).clone();
    let root_module = v8::Local::new(scope, &root_module_global);

    // Include dependencies of synthetic Wasm modules, which V8's IsGraphAsync
    // cannot see, while excluding dependencies reached only by import source.
    // Reject before instantiation or evaluation can execute any module code.
    if super::global_scope::get_worker_state(scope).is_some_and(|state| {
        matches!(
            state.borrow().global_kind,
            super::thread::WorkerGlobalKind::Service { .. }
        )
    }) && runtime
        .graph
        .borrow()
        .has_top_level_await(scope, root_entry)
    {
        let message = v8str(scope, "Top-level await is not allowed in service workers.");
        let exception = moli_v8_util::type_error(scope, message);
        return Err(Box::new(worker_bootstrap_value_error(
            scope,
            script_url,
            exception,
            WorkerParentErrorEventKind::Event,
        )));
    }

    match root_module.instantiate_module2(
        scope,
        worker_resolve_static_module_callback,
        worker_resolve_static_source_callback,
    ) {
        Some(true) => {}
        Some(false) => {
            return Err(Box::new(worker_bootstrap_error(
                scope,
                script_url,
                "v8 reported module worker instantiate failure",
                WorkerParentErrorEventKind::Event,
            )));
        }
        None => {
            let exception = scope.exception();
            let message = scope.message();
            let stack_trace = scope.stack_trace();
            let report =
                build_event_handler_exception_report(scope, exception, message, stack_trace);
            return Err(Box::new((
                report,
                exception.map(|value| v8::Global::new(scope, value)),
                WorkerParentErrorEventKind::Event,
            )));
        }
    }

    let Some(value) = crate::script_execution::evaluate_module(scope, root_module) else {
        let exception = scope.exception();
        let message = scope.message();
        let stack_trace = scope.stack_trace();
        let report = build_event_handler_exception_report(scope, exception, message, stack_trace);
        return Err(Box::new((
            report,
            exception.map(|value| v8::Global::new(scope, value)),
            WorkerParentErrorEventKind::ErrorEvent,
        )));
    };
    let evaluation_promise = v8::Local::<v8::Promise>::try_from(value).ok();
    if let Some(promise) = evaluation_promise {
        // 启动失败由宿主交付，避免同一次求值又触发 unhandledrejection。
        promise.mark_as_handled();
    }
    scope.perform_microtask_checkpoint();
    crate::context_bootstrap::run_end_of_microtask_checkpoint_tasks(scope);
    if root_module.get_status() == v8::ModuleStatus::Errored {
        return Err(Box::new(worker_bootstrap_value_error(
            scope,
            script_url,
            root_module.get_exception(),
            WorkerParentErrorEventKind::ErrorEvent,
        )));
    }
    if let Some(promise) = evaluation_promise {
        match promise.state() {
            v8::PromiseState::Fulfilled => return Ok(WorkerModuleFinish::Complete),
            v8::PromiseState::Rejected => {
                let reason = promise.result(scope);
                return Err(Box::new(worker_bootstrap_value_error(
                    scope,
                    script_url,
                    reason,
                    WorkerParentErrorEventKind::ErrorEvent,
                )));
            }
            v8::PromiseState::Pending => {
                let evaluation_id = runtime.reserve_evaluation_id();
                let promise = v8::Global::new(scope, promise);
                attach_worker_module_evaluation_reactions(scope, evaluation_id, promise)?;
                return Ok(WorkerModuleFinish::PendingEvaluation { evaluation_id });
            }
        }
    }

    Ok(WorkerModuleFinish::Complete)
}

struct WorkerModuleRuntime {
    graph: Rc<RefCell<WorkerModuleGraph>>,
    next_fetch_id: Rc<RefCell<WorkerModuleGraphFetchId>>,
    next_evaluation_id: Rc<RefCell<WorkerModuleEvaluationId>>,
    dynamic_imports: Rc<RefCell<WorkerDynamicModuleResolver>>,
    evaluation_completion_tx: mpsc::UnboundedSender<WorkerModuleEvaluationCompletion>,
}

impl WorkerModuleRuntime {
    fn new(
        credentials_mode: RequestCredentialsMode,
        referrer_policy: Option<String>,
        evaluation_completion_tx: mpsc::UnboundedSender<WorkerModuleEvaluationCompletion>,
    ) -> Self {
        Self {
            graph: Rc::new(RefCell::new(WorkerModuleGraph::new(
                credentials_mode,
                referrer_policy,
            ))),
            next_fetch_id: Rc::new(RefCell::new(0)),
            next_evaluation_id: Rc::new(RefCell::new(0)),
            dynamic_imports: Rc::new(RefCell::new(WorkerDynamicModuleResolver::default())),
            evaluation_completion_tx,
        }
    }

    fn install_context_slot(&self, context: v8::Local<'_, v8::Context>) {
        let _previous_graph = context.set_slot(self.graph.clone());
        let _previous_fetch_id = context.set_slot(Rc::new(WorkerModuleRuntimeFetchIdSlot {
            next_fetch_id: Rc::clone(&self.next_fetch_id),
        }));
        let _previous_evaluation = context.set_slot(Rc::new(WorkerModuleRuntimeEvaluationSlot {
            next_evaluation_id: Rc::clone(&self.next_evaluation_id),
            evaluation_completion_tx: self.evaluation_completion_tx.clone(),
        }));
        let _previous_dynamic_imports = context.set_slot(self.dynamic_imports.clone());
    }

    fn start_bootstrap(
        &self,
        source: WorkerModuleSource,
        root_url: Url,
        static_import_initiator_url: Url,
    ) -> WorkerModuleBootstrapJob {
        WorkerModuleBootstrapJob {
            runtime: self.clone(),
            source,
            root_url,
            static_import_initiator_url,
        }
    }

    fn reserve_evaluation_id(&self) -> WorkerModuleEvaluationId {
        let mut next_evaluation_id = self.next_evaluation_id.borrow_mut();
        let evaluation_id = *next_evaluation_id;
        *next_evaluation_id += 1;
        evaluation_id
    }
}

