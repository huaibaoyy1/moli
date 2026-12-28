pub(super) fn install_classic_worker_dynamic_module_runtime(
    scope: &mut v8::PinScope<'_, '_>,
    referrer_policy: Option<String>,
    evaluation_completion_tx: mpsc::UnboundedSender<WorkerModuleEvaluationCompletion>,
) {
    WorkerModuleRuntime::new(
        RequestCredentialsMode::SameOrigin,
        referrer_policy,
        evaluation_completion_tx,
    )
    .install_context_slot(scope.get_current_context());
}

pub(super) fn run_next_worker_dynamic_module_import(
    scope: &mut v8::PinScope<'_, '_>,
) -> Option<WorkerDynamicModuleImportAdvance> {
    let context = scope.get_current_context();
    let dynamic_imports = context.get_slot::<RefCell<WorkerDynamicModuleResolver>>()?;
    let mut imports = dynamic_imports.borrow_mut();
    let index = imports
        .pending_imports
        .iter()
        .position(|job| matches!(job.state, WorkerDynamicModuleImportJobState::Graph))?;
    let mut job = imports
        .pending_imports
        .remove(index)
        .expect("position came from pending_imports");
    drop(imports);
    match advance_worker_dynamic_module_import(scope, &mut job) {
        Ok(WorkerDynamicModuleImportAdvance::Complete) => {
            resolve_worker_dynamic_module_import(scope, job);
            Some(WorkerDynamicModuleImportAdvance::Complete)
        }
        Ok(WorkerDynamicModuleImportAdvance::NeedFetches(requests)) => {
            job.state = WorkerDynamicModuleImportJobState::Fetch(requests.clone());
            dynamic_imports.borrow_mut().pending_imports.push_back(job);
            Some(WorkerDynamicModuleImportAdvance::NeedFetches(requests))
        }
        Ok(WorkerDynamicModuleImportAdvance::WaitingFetches) => {
            dynamic_imports.borrow_mut().pending_imports.push_back(job);
            Some(WorkerDynamicModuleImportAdvance::WaitingFetches)
        }
        Ok(WorkerDynamicModuleImportAdvance::WaitingEvaluation { evaluation_id }) => {
            job.state = WorkerDynamicModuleImportJobState::Evaluation { evaluation_id };
            dynamic_imports.borrow_mut().pending_imports.push_back(job);
            Some(WorkerDynamicModuleImportAdvance::WaitingEvaluation { evaluation_id })
        }
        Err(error) => {
            finish_failed_worker_dynamic_module_import(scope, job, error);
            Some(WorkerDynamicModuleImportAdvance::Complete)
        }
    }
}

pub(super) fn worker_dynamic_module_import_waits_for_fetch(
    scope: &mut v8::PinScope<'_, '_>,
    fetch_id: WorkerModuleGraphFetchId,
) -> bool {
    let context = scope.get_current_context();
    let Some(dynamic_imports) = context.get_slot::<RefCell<WorkerDynamicModuleResolver>>() else {
        return false;
    };
    dynamic_imports.borrow().pending_imports.iter().any(|job| {
        matches!(
            &job.state,
            WorkerDynamicModuleImportJobState::Fetch(requests) if requests.contains_fetch_id(fetch_id)
        )
    })
}

pub(super) fn worker_has_pending_dynamic_module_imports(scope: &mut v8::PinScope<'_, '_>) -> bool {
    let context = scope.get_current_context();
    let Some(dynamic_imports) = context.get_slot::<RefCell<WorkerDynamicModuleResolver>>() else {
        return false;
    };
    !dynamic_imports.borrow().pending_imports.is_empty()
        || context.get_slot::<RefCell<WorkerModuleGraph>>().is_some_and(|graph| !graph.borrow().pending_fetches.is_empty())
}

pub(super) fn worker_has_runnable_dynamic_module_imports(scope: &mut v8::PinScope<'_, '_>) -> bool {
    let context = scope.get_current_context();
    let Some(dynamic_imports) = context.get_slot::<RefCell<WorkerDynamicModuleResolver>>() else {
        return false;
    };
    dynamic_imports
        .borrow()
        .pending_imports
        .iter()
        .any(|job| matches!(job.state, WorkerDynamicModuleImportJobState::Graph))
}

pub(super) fn resume_worker_dynamic_module_fetch(
    scope: &mut v8::PinScope<'_, '_>,
    completion: &WorkerModuleGraphFetchCompletion,
) -> Option<WorkerDynamicModuleImportAdvance> {
    let context = scope.get_current_context();
    let dynamic_imports = context.get_slot::<RefCell<WorkerDynamicModuleResolver>>()?;
    let mut imports = dynamic_imports.borrow_mut();
    let index = imports.pending_imports.iter().position(|job| {
        matches!(
            &job.state,
            WorkerDynamicModuleImportJobState::Fetch(requests)
                if requests.contains_fetch_id(completion.fetch_id())
        )
    })?;
    let mut job = imports
        .pending_imports
        .remove(index)
        .expect("position came from pending_imports");
    drop(imports);
    let fetch_id = completion.fetch_id();
    let (request, pending_keys) = match &mut job.state {
        WorkerDynamicModuleImportJobState::Fetch(requests) => {
            let request = requests
                .remove_by_fetch_id(fetch_id)
                .expect("position came from matching pending fetch id");
            let pending_keys = requests.pending_keys();
            (request, pending_keys)
        }
        _ => unreachable!(),
    };
    let had_pending_requests = !pending_keys.is_empty();
    match job_resume_fetch_with_pending_keys(scope, &mut job, &request, completion, pending_keys) {
        Ok(WorkerDynamicModuleImportAdvance::Complete) => {
            if had_pending_requests {
                dynamic_imports.borrow_mut().pending_imports.push_back(job);
                return Some(WorkerDynamicModuleImportAdvance::WaitingFetches);
            }
            resolve_worker_dynamic_module_import(scope, job);
            Some(WorkerDynamicModuleImportAdvance::Complete)
        }
        Ok(WorkerDynamicModuleImportAdvance::NeedFetches(requests)) => {
            let new_requests = requests.clone();
            match &mut job.state {
                WorkerDynamicModuleImportJobState::Fetch(pending_requests) => {
                    pending_requests.extend(requests);
                }
                _ => unreachable!(),
            }
            dynamic_imports.borrow_mut().pending_imports.push_back(job);
            Some(WorkerDynamicModuleImportAdvance::NeedFetches(new_requests))
        }
        Ok(WorkerDynamicModuleImportAdvance::WaitingFetches) => {
            dynamic_imports.borrow_mut().pending_imports.push_back(job);
            Some(WorkerDynamicModuleImportAdvance::WaitingFetches)
        }
        Ok(WorkerDynamicModuleImportAdvance::WaitingEvaluation { evaluation_id }) => {
            if had_pending_requests {
                dynamic_imports.borrow_mut().pending_imports.push_back(job);
                return Some(WorkerDynamicModuleImportAdvance::WaitingFetches);
            }
            job.state = WorkerDynamicModuleImportJobState::Evaluation { evaluation_id };
            dynamic_imports.borrow_mut().pending_imports.push_back(job);
            Some(WorkerDynamicModuleImportAdvance::WaitingEvaluation { evaluation_id })
        }
        Err(error) => {
            finish_failed_worker_dynamic_module_import(scope, job, error);
            Some(WorkerDynamicModuleImportAdvance::Complete)
        }
    }
}

pub(super) fn resume_worker_dynamic_module_evaluation(
    scope: &mut v8::PinScope<'_, '_>,
    completion: &WorkerModuleEvaluationCompletion,
) -> bool {
    let context = scope.get_current_context();
    let Some(dynamic_imports) = context.get_slot::<RefCell<WorkerDynamicModuleResolver>>() else {
        return false;
    };
    let mut imports = dynamic_imports.borrow_mut();
    let Some(index) = imports.pending_imports.iter().position(|job| {
        matches!(
            job.state,
            WorkerDynamicModuleImportJobState::Evaluation { evaluation_id }
                if evaluation_id == completion.evaluation_id
        )
    }) else {
        return false;
    };
    let job = imports
        .pending_imports
        .remove(index)
        .expect("position came from pending_imports");
    drop(imports);
    match completion.result() {
        Ok(()) => resolve_worker_dynamic_module_import(scope, job),
        Err(message) => finish_failed_worker_dynamic_module_import(
            scope,
            job,
            WorkerDynamicModuleImportError {
                message: message.to_owned(),
                kind: WorkerDynamicModuleImportErrorKind::Type,
                rejection: None,
                stage: WorkerDynamicModuleImportErrorStage::Evaluate,
            },
        ),
    }
    true
}

impl Clone for WorkerModuleRuntime {
    fn clone(&self) -> Self {
        Self {
            graph: Rc::clone(&self.graph),
            next_fetch_id: Rc::clone(&self.next_fetch_id),
            next_evaluation_id: Rc::clone(&self.next_evaluation_id),
            dynamic_imports: Rc::clone(&self.dynamic_imports),
            evaluation_completion_tx: self.evaluation_completion_tx.clone(),
        }
    }
}

#[derive(Default)]
struct WorkerDynamicModuleResolver {
    pending_imports: VecDeque<WorkerDynamicModuleImportJob>,
}

impl WorkerDynamicModuleResolver {
    fn queue_import(
        &mut self,
        context: v8::Global<v8::Context>,
        resolver: v8::Global<v8::PromiseResolver>,
        specifier: String,
        base_url: Url,
        fetch_initiator_url: Url,
        attributes: ModuleAttributesKey,
        phase: ModuleImportPhase,
        audio_worklet_document_url: Option<Url>,
    ) {
        self.pending_imports
            .push_back(WorkerDynamicModuleImportJob::new(
                context,
                resolver,
                specifier,
                base_url,
                fetch_initiator_url,
                attributes,
                phase,
                audio_worklet_document_url,
            ));
    }

    fn root_import_in_flight(&self, key: &WorkerModuleKey) -> bool {
        self.pending_imports.iter().any(|job| {
            job.root_key.as_ref() == Some(key)
                && !matches!(
                    job.state,
                    WorkerDynamicModuleImportJobState::JoinedRoot { .. }
                )
        })
    }

    fn take_joined_root_imports(
        &mut self,
        key: &WorkerModuleKey,
        phase: Option<ModuleImportPhase>,
    ) -> Vec<WorkerDynamicModuleImportJob> {
        let mut joined = Vec::new();
        let mut remaining = VecDeque::with_capacity(self.pending_imports.len());
        while let Some(job) = self.pending_imports.pop_front() {
            if matches!(
                &job.state,
                WorkerDynamicModuleImportJobState::JoinedRoot { key: joined_key }
                    if joined_key == key
            ) && phase.is_none_or(|phase| job.phase == phase)
            {
                joined.push(job);
            } else {
                remaining.push_back(job);
            }
        }
        self.pending_imports = remaining;
        joined
    }
}

struct WorkerDynamicModuleImportJob {
    context: v8::Global<v8::Context>,
    resolver: v8::Global<v8::PromiseResolver>,
    specifier: String,
    // Referencing module URL used only for specifier resolution.
    base_url: Url,
    // Worker inside-settings URL used for fetch security checks.
    fetch_initiator_url: Url,
    attributes: ModuleAttributesKey,
    phase: ModuleImportPhase,
    /// AudioWorklet 引导导入时为创建它的文档地址，同时用作根模块的 `Referer`；普通导入为 None。
    audio_worklet_document_url: Option<Url>,
    root_key: Option<WorkerModuleKey>,
    resolved_entry: Option<usize>,
    state: WorkerDynamicModuleImportJobState,
}

enum WorkerDynamicModuleImportJobState {
    Graph,
    JoinedRoot {
        key: WorkerModuleKey,
    },
    Fetch(WorkerModuleGraphFetchBatch),
    Evaluation {
        evaluation_id: WorkerModuleEvaluationId,
    },
}

impl WorkerDynamicModuleImportJob {
    fn new(
        context: v8::Global<v8::Context>,
        resolver: v8::Global<v8::PromiseResolver>,
        specifier: String,
        base_url: Url,
        fetch_initiator_url: Url,
        attributes: ModuleAttributesKey,
        phase: ModuleImportPhase,
        audio_worklet_document_url: Option<Url>,
    ) -> Self {
        Self {
            context,
            resolver,
            specifier,
            base_url,
            fetch_initiator_url,
            attributes,
            phase,
            audio_worklet_document_url,
            root_key: None,
            resolved_entry: None,
            state: WorkerDynamicModuleImportJobState::Graph,
        }
    }

    fn browser_request_metadata(&self) -> BrowserRequestMetadata {
        if self.audio_worklet_document_url.is_some() {
            BrowserRequestMetadata::AudioWorklet
        } else {
            BrowserRequestMetadata::Script
        }
    }
}

fn advance_worker_dynamic_module_import(
    scope: &mut v8::PinScope<'_, '_>,
    job: &mut WorkerDynamicModuleImportJob,
) -> WorkerDynamicModuleImportResult<WorkerDynamicModuleImportAdvance> {
    let context = scope.get_current_context();
    let graph = context
        .get_slot::<RefCell<WorkerModuleGraph>>()
        .ok_or_else(|| "worker module graph is not available".to_owned())?;
    let module_url = resolve_worker_module_specifier(&job.specifier, &job.base_url).map_err(|_| crate::script_exception::dynamic_import_resolve_message(&job.specifier))?;
    let root_url = module_url.clone();
    let module_key = worker_module_key_for_attributes(&module_url, &job.attributes)?;
    if let Some(error) = graph.borrow().compile_error(&module_key) {
        return Err(WorkerDynamicModuleImportError::from_graph(scope, error));
    }
    let existing_root_entry = graph.borrow().entry_for_key(&module_key);
    if job.phase == ModuleImportPhase::Source && existing_root_entry.is_some() {
        // A compiled source is available even while another job is loading or
        // evaluating its dependencies. This job does not own that root's waiters.
        job.resolved_entry = existing_root_entry;
        return Ok(WorkerDynamicModuleImportAdvance::Complete);
    }
    job.root_key = Some(module_key.clone());
    if context
        .get_slot::<RefCell<WorkerDynamicModuleResolver>>()
        .is_some_and(|dynamic_imports| dynamic_imports.borrow().root_import_in_flight(&module_key))
    {
        job.state = WorkerDynamicModuleImportJobState::JoinedRoot { key: module_key };
        return Ok(WorkerDynamicModuleImportAdvance::WaitingFetches);
    }
    let inherited_referrer_policy = graph.borrow().referrer_policy_for_url(&job.base_url);
    let root_entry = match existing_root_entry {
        Some(entry) => entry,
        None => match load_worker_static_module_dependency(module_url, module_key.module_type).map_err(|_| crate::script_exception::dynamic_import_fetch_message(&root_url))? {
            WorkerModuleDependencyLoad::Source { url, source } => {
                let key =
                    worker_module_key_for_attributes(&url, &job.attributes)?;
                ensure_worker_module_entry(
                    scope,
                    &graph,
                    &source,
                    key,
                    url,
                    inherited_referrer_policy.clone(),
                )
                .map_err(|error| WorkerDynamicModuleImportError::from_graph(scope, error))?
            }
            WorkerModuleDependencyLoad::NeedFetch(_) => {
                let fetch_id = reserve_worker_module_graph_fetch_id(scope);
                return Ok(WorkerDynamicModuleImportAdvance::NeedFetches(
                    WorkerModuleGraphFetchBatch::single(graph.borrow().reuse_fetch(WorkerModuleGraphFetchRequest::new(
                        fetch_id,
                        module_key,
                        job.fetch_initiator_url.clone(),
                        job.audio_worklet_document_url.as_ref().unwrap_or(&job.base_url).clone(),
                        WorkerModuleGraphFetchCspSource::DynamicImportGraph,
                        None,
                        job.specifier.clone(),
                        job.attributes.clone(),
                        graph.borrow().credentials_mode(),
                        inherited_referrer_policy,
                        job.browser_request_metadata(),
                    ))),
                ));
            }
        },
    };
    job.resolved_entry = Some(root_entry);
    if job.phase == ModuleImportPhase::Source {
        return Ok(WorkerDynamicModuleImportAdvance::Complete);
    }
    match continue_worker_module_graph(
        scope,
        &graph,
        root_entry,
        &job.fetch_initiator_url,
        WorkerModuleGraphFetchCspSource::DynamicImportGraph,
        job.browser_request_metadata(),
    )
    .map_err(|error| WorkerDynamicModuleImportError::from_graph(scope, error))?
    {
        WorkerModuleGraphBuild::Ready => {
            finish_worker_dynamic_module_import_evaluation(scope, root_entry)
        }
        WorkerModuleGraphBuild::NeedFetches(requests) => {
            Ok(WorkerDynamicModuleImportAdvance::NeedFetches(requests))
        }
    }
}

fn job_finish_fetch(
    scope: &mut v8::PinScope<'_, '_>,
    job: &mut WorkerDynamicModuleImportJob,
    request: &WorkerModuleGraphFetchRequest,
    completion: &WorkerModuleGraphFetchCompletion,
) -> WorkerDynamicModuleImportResult<()> {
    let context = scope.get_current_context();
    let graph = context
        .get_slot::<RefCell<WorkerModuleGraph>>()
        .ok_or_else(|| "worker module graph is not available".to_owned())?;
    let fetched_source = match &completion.result {
        Ok(source) => source,
        Err(message) => {
            tracing::debug!(url = %request.url(), %message, "worker dynamic import fetch failed");
            if job.audio_worklet_document_url.is_some() {
                // 根模块失败时附状态码；依赖取不到时只报告根模块地址。
                let status = failed_http_status(message).filter(|_| request.parent_entry.is_none()).map_or_else(String::new, |status| format!(" (HTTP status: {status})"));
                return Err(format!("{AUDIO_WORKLET_LOAD_FAILED} {}{status}", job.specifier).into());
            }
            // 依赖取不到时也报告根模块地址。
            let root_url = job.root_key.as_ref().map_or_else(|| request.url(), |key| &key.url);
            return Err(crate::script_exception::dynamic_import_fetch_message(root_url).into());
        }
    };
    let target_entry = cache_worker_module_fetched_source(scope, &graph, request, fetched_source)
        .map_err(|error| WorkerDynamicModuleImportError::from_graph(scope, error))?;
    if let Some(parent_entry) = request.parent_entry {
        graph.borrow_mut().add_dependency(
            parent_entry,
            request.specifier.clone(),
            request.attributes.clone(),
            target_entry,
        );
    } else {
        job.resolved_entry = Some(target_entry);
        // Source imports only share the root fetch, not dependency loading or
        // evaluation. Wake them before either of those steps can wait or fail.
        if let Some(imports) = context.get_slot::<RefCell<WorkerDynamicModuleResolver>>() {
            let mut imports = imports.borrow_mut();
            let sources =
                imports.take_joined_root_imports(&request.key, Some(ModuleImportPhase::Source));
            for mut source in sources {
                source.root_key = None;
                source.state = WorkerDynamicModuleImportJobState::Graph;
                imports.pending_imports.push_back(source);
            }
        }
    }
    Ok(())
}

fn job_resume_fetch_with_pending_keys(
    scope: &mut v8::PinScope<'_, '_>,
    job: &mut WorkerDynamicModuleImportJob,
    request: &WorkerModuleGraphFetchRequest,
    completion: &WorkerModuleGraphFetchCompletion,
    pending_keys: HashSet<WorkerModuleKey>,
) -> WorkerDynamicModuleImportResult<WorkerDynamicModuleImportAdvance> {
    let has_pending_requests = !pending_keys.is_empty();
    let context = scope.get_current_context();
    let graph = context
        .get_slot::<RefCell<WorkerModuleGraph>>()
        .ok_or_else(|| "worker module graph is not available".to_owned())?;
    job_finish_fetch(scope, job, request, completion)?;
    let root_entry = job
        .resolved_entry
        .ok_or_else(|| "dynamic import root module is not compiled".to_owned())?;
    if job.phase == ModuleImportPhase::Source {
        return Ok(WorkerDynamicModuleImportAdvance::Complete);
    }
    match continue_worker_module_graph_with_pending_keys(
        scope,
        &graph,
        root_entry,
        &request.initiator_url,
        request.csp_source(),
        request.graph_browser_request_metadata(),
        pending_keys,
    )
    .map_err(|error| WorkerDynamicModuleImportError::from_graph(scope, error))?
    {
        WorkerModuleGraphBuild::Ready => {
            if has_pending_requests {
                return Ok(WorkerDynamicModuleImportAdvance::WaitingFetches);
            }
            finish_worker_dynamic_module_import_evaluation(scope, root_entry)
        }
        WorkerModuleGraphBuild::NeedFetches(requests) => {
            Ok(WorkerDynamicModuleImportAdvance::NeedFetches(requests))
        }
    }
}

/// 在 `scope` 的 Worker Realm 中完成动态导入根模块 `root_entry` 的求值。
/// 返回完成或待续状态，异常交由既有 resolver 拒绝公开 Promise。
fn finish_worker_dynamic_module_import_evaluation(
    scope: &mut v8::PinScope<'_, '_>,
    root_entry: usize,
) -> WorkerDynamicModuleImportResult<WorkerDynamicModuleImportAdvance> {
    let try_catch = pin!(v8::TryCatch::new(scope));
    let mut scope = try_catch.init();
    let scope = &mut scope;
    let context = scope.get_current_context();
    let graph = context
        .get_slot::<RefCell<WorkerModuleGraph>>()
        .ok_or_else(|| "worker module graph is not available".to_owned())?;
    let root_module_global = graph.borrow().module(root_entry).clone();
    let root_module = v8::Local::new(scope, &root_module_global);
    if root_module.get_status() == v8::ModuleStatus::Uninstantiated {
        match root_module.instantiate_module2(
            scope,
            worker_resolve_static_module_callback,
            worker_resolve_static_source_callback,
        ) {
            Some(true) => {}
            Some(false) => {
                return Err(WorkerDynamicModuleImportError::type_error(
                    "v8 reported dynamic import instantiate failure",
                ));
            }
            None => {
                let exception = scope.exception();
                return Err(
                    WorkerDynamicModuleImportError::caught_instantiate_exception(
                        scope,
                        exception,
                        "dynamic import instantiate threw an exception",
                    ),
                );
            }
        }
    } else if root_module.get_status() == v8::ModuleStatus::Evaluated {
        return Ok(WorkerDynamicModuleImportAdvance::Complete);
    } else if root_module.get_status() == v8::ModuleStatus::Errored {
        return Err(WorkerDynamicModuleImportError::evaluation_rejection_value(
            scope,
            root_module.get_exception(),
            "dynamic import module evaluation failed",
        ));
    }
    let Some(value) = crate::script_execution::evaluate_module(scope, root_module) else {
        let exception = scope.exception();
        return Err(WorkerDynamicModuleImportError::caught_evaluation_exception(
            scope,
            exception,
            "dynamic import evaluation threw an exception",
        ));
    };
    let evaluation_promise = v8::Local::<v8::Promise>::try_from(value).ok();
    scope.perform_microtask_checkpoint();
    crate::context_bootstrap::run_end_of_microtask_checkpoint_tasks(scope);
    if root_module.get_status() == v8::ModuleStatus::Errored {
        return Err(WorkerDynamicModuleImportError::evaluation_rejection_value(
            scope,
            root_module.get_exception(),
            "dynamic import module evaluation failed",
        ));
    }
    if let Some(promise) = evaluation_promise {
        match promise.state() {
            v8::PromiseState::Fulfilled => Ok(WorkerDynamicModuleImportAdvance::Complete),
            v8::PromiseState::Rejected => {
                let reason = promise.result(scope);
                Err(WorkerDynamicModuleImportError::evaluation_rejection_value(
                    scope,
                    reason,
                    "dynamic import module evaluation rejected",
                ))
            }
            v8::PromiseState::Pending => {
                let evaluation_id = reserve_worker_module_evaluation_id(scope)?;
                let promise = v8::Global::new(scope, promise);
                attach_worker_module_evaluation_reactions(scope, evaluation_id, promise)
                    .map_err(|error| error.0.summary)?;
                Ok(WorkerDynamicModuleImportAdvance::WaitingEvaluation { evaluation_id })
            }
        }
    } else {
        Ok(WorkerDynamicModuleImportAdvance::Complete)
    }
}

fn resolve_worker_dynamic_module_import(
    scope: &mut v8::PinScope<'_, '_>,
    job: WorkerDynamicModuleImportJob,
) {
    let resolved_entry = job.resolved_entry;
    let phase = job.phase;
    let joined_imports = take_worker_dynamic_module_imports_joined_to_root(scope, &job);
    resolve_single_worker_dynamic_module_import(scope, job);
    for mut joined_job in joined_imports {
        joined_job.resolved_entry = resolved_entry;
        if phase == ModuleImportPhase::Source && joined_job.phase == ModuleImportPhase::Evaluation {
            // Sharing a source fetch does not link or evaluate the module. Resume
            // evaluation jobs from the cached root instead of reading its namespace.
            let context = v8::Local::new(scope, &joined_job.context);
            let imports = context
                .get_slot::<RefCell<WorkerDynamicModuleResolver>>()
                .expect("dynamic import resolver should be installed");
            joined_job.root_key = None;
            joined_job.state = WorkerDynamicModuleImportJobState::Graph;
            imports.borrow_mut().pending_imports.push_back(joined_job);
            continue;
        }
        resolve_single_worker_dynamic_module_import(scope, joined_job);
    }
}

fn resolve_single_worker_dynamic_module_import(
    scope: &mut v8::PinScope<'_, '_>,
    job: WorkerDynamicModuleImportJob,
) {
    let context = v8::Local::new(scope, &job.context);
    let scope = &mut v8::ContextScope::new(scope, context);
    let Some(graph) = context.get_slot::<RefCell<WorkerModuleGraph>>() else {
        reject_worker_dynamic_module_import(
            scope,
            job,
            WorkerDynamicModuleImportError::type_error("worker module graph is not available"),
        );
        return;
    };
    let Some(entry) = job.resolved_entry else {
        reject_worker_dynamic_module_import(
            scope,
            job,
            WorkerDynamicModuleImportError::type_error("dynamic import module is not compiled"),
        );
        return;
    };
    if job.audio_worklet_document_url.is_some() {
        super::global_scope::audio_worklet::report_module(scope, &job.specifier, Ok(()));
        return;
    }
    let resolver = v8::Local::new(scope, &job.resolver);
    let resolved_value = {
        let graph = graph.borrow();
        let record = &graph.records[entry];
        match job.phase {
            ModuleImportPhase::Evaluation => {
                let module = v8::Local::new(scope, &record.module);
                Ok(Some(module.get_module_namespace()))
            }
            ModuleImportPhase::Source => record
                .wasm_module
                .as_ref()
                .ok_or_else(|| {
                    WorkerDynamicModuleImportError::syntax_error(
                        "source-phase dynamic import did not resolve to a WebAssembly module",
                    )
                })
                .map(|wasm_record| {
                    wasm_record
                        .source_module(scope)
                        .map(v8::Local::<v8::Value>::from)
                }),
        }
    };
    let resolved_value = match resolved_value {
        Ok(value) => value,
        Err(error) => {
            reject_worker_dynamic_module_import(scope, job, error);
            return;
        }
    };
    let Some(resolved_value) = resolved_value else {
        reject_worker_dynamic_module_import(
            scope,
            job,
            WorkerDynamicModuleImportError::type_error(
                "failed to materialize WebAssembly source for dynamic import",
            ),
        );
        return;
    };
    let _ = resolver.resolve(scope, resolved_value);
    scope.perform_microtask_checkpoint();
    crate::context_bootstrap::run_end_of_microtask_checkpoint_tasks(scope);
}

fn take_worker_dynamic_module_imports_joined_to_root(
    scope: &mut v8::PinScope<'_, '_>,
    job: &WorkerDynamicModuleImportJob,
) -> Vec<WorkerDynamicModuleImportJob> {
    let Some(root_key) = job.root_key.as_ref() else {
        return Vec::new();
    };
    let context = v8::Local::new(scope, &job.context);
    let Some(dynamic_imports) = context.get_slot::<RefCell<WorkerDynamicModuleResolver>>() else {
        return Vec::new();
    };
    dynamic_imports
        .borrow_mut()
        .take_joined_root_imports(root_key, None)
}

const AUDIO_WORKLET_LOAD_FAILED: &str = "Failed to load worklet module script:";

/// `addModule` 失败时的错误类型与正文，文字取自 Chrome 156。
fn audio_worklet_module_error(scope: &mut v8::PinScope<'_, '_>, job: &WorkerDynamicModuleImportJob, error: &WorkerDynamicModuleImportError) -> (String, String) {
    if let Some(value) = &error.rejection {
        let value = v8::Local::new(scope, value);
        let message = v8::Exception::create_message(scope, value);
        let text = message.get(scope).to_rust_string_lossy(scope);
        let text = text.strip_prefix("Uncaught ").unwrap_or(&text);
        let (name, body) = text.split_once(": ").unwrap_or(("TypeError", text));
        // 语法错误的正文后附出错位置。
        let origin = message.get_script_resource_name(scope).filter(|origin| name == "SyntaxError" && origin.is_string()).map(|origin| origin.to_rust_string_lossy(scope));
        let line = message.get_line_number(scope).unwrap_or(1);
        return (name.to_owned(), origin.map_or_else(|| body.to_owned(), |origin| format!("{body} (at {origin}:{line})")));
    }
    if error.message.starts_with(AUDIO_WORKLET_LOAD_FAILED) { return ("AbortError".to_owned(), error.message.clone()); }
    if error.message.starts_with(WORKER_MODULE_LOAD_FAILED) || error.message.starts_with(crate::script_exception::DYNAMIC_IMPORT_FETCH_FAILED) {
        return ("AbortError".to_owned(), format!("{AUDIO_WORKLET_LOAD_FAILED} {}", job.specifier));
    }
    let name = match error.kind { WorkerDynamicModuleImportErrorKind::Type => "TypeError", WorkerDynamicModuleImportErrorKind::Syntax => "SyntaxError" };
    (name.to_owned(), error.message.clone())
}

/// 从取数失败的说明里取 HTTP 状态码。
fn failed_http_status(message: &str) -> Option<&str> {
    let (_, status) = message.split_once("` returned ")?;
    status.get(..3).filter(|status| status.bytes().all(|byte| byte.is_ascii_digit()))
}

fn reject_worker_dynamic_module_import(
    scope: &mut v8::PinScope<'_, '_>,
    job: WorkerDynamicModuleImportJob,
    error: WorkerDynamicModuleImportError,
) {
    let context = v8::Local::new(scope, &job.context);
    let scope = &mut v8::ContextScope::new(scope, context);
    if job.audio_worklet_document_url.is_some() {
        let (name, message) = audio_worklet_module_error(scope, &job, &error);
        super::global_scope::audio_worklet::report_module(scope, &job.specifier, Err((&name, &message)));
        return;
    }
    let resolver = v8::Local::new(scope, &job.resolver);
    let message = match &job.root_key {
        Some(key) if error.message.starts_with(WORKER_MODULE_LOAD_FAILED) => crate::script_exception::dynamic_import_fetch_message(&key.url),
        _ => error.message,
    };
    let rejection = match error.rejection {
        Some(value) => v8::Local::new(scope, value),
        None => v8::String::new(scope, &message)
            .map(|message| match error.kind {
                WorkerDynamicModuleImportErrorKind::Type => {
                    moli_v8_util::type_error(scope, message)
                }
                WorkerDynamicModuleImportErrorKind::Syntax => {
                    v8::Exception::syntax_error(scope, message)
                }
            })
            .unwrap_or_else(|| v8::undefined(scope).into()),
    };
    let _ = resolver.reject(scope, rejection);
    scope.perform_microtask_checkpoint();
    crate::context_bootstrap::run_end_of_microtask_checkpoint_tasks(scope);
}

fn finish_failed_worker_dynamic_module_import(
    scope: &mut v8::PinScope<'_, '_>,
    job: WorkerDynamicModuleImportJob,
    error: WorkerDynamicModuleImportError,
) {
    let resolved_entry = job.resolved_entry;
    let joined_imports = take_worker_dynamic_module_imports_joined_to_root(scope, &job);
    let joined_errors = joined_imports
        .iter()
        .map(|_| error.clone_for_scope(scope))
        .collect::<Vec<_>>();
    finish_failed_single_worker_dynamic_module_import(scope, job, error);
    for (mut joined_job, joined_error) in joined_imports.into_iter().zip(joined_errors) {
        joined_job.resolved_entry = resolved_entry;
        finish_failed_single_worker_dynamic_module_import(scope, joined_job, joined_error);
    }
}

fn finish_failed_single_worker_dynamic_module_import(
    scope: &mut v8::PinScope<'_, '_>,
    job: WorkerDynamicModuleImportJob,
    error: WorkerDynamicModuleImportError,
) {
    if job.audio_worklet_document_url.is_some() && error.stage == WorkerDynamicModuleImportErrorStage::Evaluate {
        resolve_worker_dynamic_module_import(scope, job);
    } else {
        reject_worker_dynamic_module_import(scope, job, error);
    }
}

