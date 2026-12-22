fn attach_worker_module_evaluation_reactions(
    scope: &mut v8::PinScope<'_, '_>,
    evaluation_id: WorkerModuleEvaluationId,
    promise: v8::Global<v8::Promise>,
) -> WorkerModuleBootstrapResult<()> {
    let data = WorkerModuleEvaluationReactionDataDeclaration {
        evaluation_id: evaluation_id as f64,
    }
    .bind(scope)
    .expect("worker module evaluation reaction data declaration should bind");
    let on_fulfilled = v8::Function::builder(worker_module_evaluation_fulfilled_callback)
        .data(data.into())
        .build(scope)
        .ok_or_else(|| {
            Box::new(worker_bootstrap_error(
                scope,
                "worker module",
                "failed to create worker module evaluation success reaction",
                WorkerParentErrorEventKind::Event,
            ))
        })?;
    let on_rejected = v8::Function::builder(worker_module_evaluation_rejected_callback)
        .data(data.into())
        .build(scope)
        .ok_or_else(|| {
            Box::new(worker_bootstrap_error(
                scope,
                "worker module",
                "failed to create worker module evaluation failure reaction",
                WorkerParentErrorEventKind::Event,
            ))
        })?;
    let promise = v8::Local::new(scope, &promise);
    promise
        .then2(scope, on_fulfilled, on_rejected)
        .map(|_| ())
        .ok_or_else(|| {
            Box::new(worker_bootstrap_error(
                scope,
                "worker module",
                "failed to attach worker module evaluation reactions",
                WorkerParentErrorEventKind::Event,
            ))
        })
}

type WorkerCompiledModuleRecord = (
    v8::Global<v8::Module>,
    i32,
    Vec<WorkerModuleRequest>,
    Option<WasmModuleRecord>,
    Option<v8::Global<v8::Value>>,
);

/// 在 Worker `scope` 中按 `key` 编译 `source`，错误按加载后的 `source_url` 报告。
/// JSON 在组装图时解析，构建失败不会执行同一图中的其它模块。
fn compile_worker_module_record(
    scope: &mut v8::PinScope<'_, '_>,
    source: &WorkerModuleSource,
    key: &WorkerModuleKey,
    source_url: &Url,
) -> WorkerModuleBootstrapResult<WorkerCompiledModuleRecord> {
    if key.module_type == WorkerModuleType::Json {
        let Some(source) = source.text_source() else {
            return Err(Box::new(worker_bootstrap_error(
                scope,
                source_url.as_str(),
                "JSON module worker source is not text",
                WorkerParentErrorEventKind::Event,
            )));
        };
        return compile_worker_synthetic_module_record(scope, source, source_url);
    }
    if let Some(bytes) = source.binary_source() {
        return compile_worker_wasm_module_record(scope, bytes, source_url);
    }
    let Some(source) = source.text_source() else {
        return Err(Box::new(worker_bootstrap_error(
            scope,
            source_url.as_str(),
            "JavaScript module worker source is not text",
            WorkerParentErrorEventKind::Event,
        )));
    };
    let try_catch = pin!(v8::TryCatch::new(scope));
    let mut scope = try_catch.init();
    let source_str = v8::String::new(&scope, source).expect("v8 string allocation");
    let origin = create_module_script_origin(&mut scope, source_url.as_str());
    let mut compiler_source = v8::script_compiler::Source::new(source_str, Some(&origin));
    let Some(module) = v8::script_compiler::compile_module(&scope, &mut compiler_source) else {
        let exception = scope.exception();
        mark_original_module_error(&mut scope, exception);
        let message = scope.message();
        let stack_trace = scope.stack_trace();
        let report =
            build_event_handler_exception_report(&mut scope, exception, message, stack_trace);
        return Err(Box::new((
            report,
            exception.map(|value| v8::Global::new(&scope, value)),
            WorkerParentErrorEventKind::Event,
        )));
    };
    let requests = collect_worker_module_requests(&mut scope, module)?;
    let identity_hash = module.get_identity_hash().get();
    Ok((
        v8::Global::new(&scope, module),
        identity_hash,
        requests,
        None,
        None,
    ))
}

/// 标记由编译或解析产生的原始异常，动态导入会把同一个对象交给页面。
fn mark_original_module_error<'s>(scope: &mut v8::PinScope<'s, '_>, exception: Option<v8::Local<'s, v8::Value>>) {
    if let Some(object) = exception.and_then(|exception| v8::Local::<v8::Object>::try_from(exception).ok()) {
        let marker = v8::Boolean::new(scope, true);
        set_private_value(scope, object, WORKER_ORIGINAL_MODULE_ERROR_SLOT, marker.into());
    }
}

/// 在当前 Worker `scope` 中解析 `source` 并创建 JSON 模块，失败保留原始异常和 `source_url` 诊断。
fn compile_worker_synthetic_module_record(
    scope: &mut v8::PinScope<'_, '_>,
    source: &str,
    source_url: &Url,
) -> WorkerModuleBootstrapResult<WorkerCompiledModuleRecord> {
    let try_catch = pin!(v8::TryCatch::new(scope));
    let mut scope = try_catch.init();
    let Some(text) = v8::String::new(&scope, source) else {
        return Err(Box::new(worker_bootstrap_error(
            &mut scope,
            source_url.as_str(),
            "failed to allocate JSON module source",
            WorkerParentErrorEventKind::Event,
        )));
    };
    let Some(value) = v8::json::parse(&mut scope, text) else {
        let exception = scope.exception();
        mark_original_module_error(&mut scope, exception);
        let message = scope.message();
        let mut report = build_exception_report_without_stack(&mut scope, exception, message);
        report.source = Some(source_url.as_str().to_owned());
        return Err(Box::new((report, exception.map(|value| v8::Global::new(&scope, value)), WorkerParentErrorEventKind::Event)));
    };
    let module_name = v8::String::new(&scope, source_url.as_str()).expect("v8 string allocation");
    let default_export = v8::String::new(&scope, "default").expect("v8 string allocation");
    let module = v8::Module::create_synthetic_module(
        &scope,
        module_name,
        &[default_export],
        worker_synthetic_module_evaluation_steps,
    );
    let identity_hash = module.get_identity_hash().get();
    Ok((
        v8::Global::new(scope.as_ref(), module),
        identity_hash,
        Vec::new(),
        None,
        Some(v8::Global::new(&scope, value)),
    ))
}

fn compile_worker_wasm_module_record(
    scope: &mut v8::PinScope<'_, '_>,
    bytes: &[u8],
    source_url: &Url,
) -> WorkerModuleBootstrapResult<WorkerCompiledModuleRecord> {
    let try_catch = pin!(v8::TryCatch::new(scope));
    let mut scope = try_catch.init();
    let prepared = prepare_wasm_module_record(&scope, bytes)
        .map_err(|error| {
            Box::new(worker_bootstrap_error(
                &mut scope,
                source_url.as_str(),
                &error.to_string(),
                WorkerParentErrorEventKind::Event,
            ))
        })?
        .ok_or_else(|| {
            let exception = v8_exception_message_or(
                &scope,
                scope.exception(),
                "unknown wasm compile exception",
            );
            Box::new(worker_bootstrap_error(
                &mut scope,
                source_url.as_str(),
                &format!("v8 failed to compile WebAssembly module `{source_url}`: {exception}"),
                WorkerParentErrorEventKind::Event,
            ))
        })?;
    let requests = if prepared.has_reserved_name_link_error {
        Vec::new()
    } else {
        worker_wasm_module_requests_for_imports(prepared.record.imports())
    };
    let module_name = v8_string(&scope, source_url.as_str()).ok_or_else(|| {
        Box::new(worker_bootstrap_error(
            &mut scope,
            source_url.as_str(),
            "failed to allocate WebAssembly synthetic module worker name",
            WorkerParentErrorEventKind::Event,
        ))
    })?;
    let mut export_names = Vec::with_capacity(prepared.record.exports().len());
    for export in prepared.record.exports() {
        let Some(export_name) = v8_string(&scope, export.name()) else {
            return Err(Box::new(worker_bootstrap_error(
                &mut scope,
                source_url.as_str(),
                "failed to allocate WebAssembly synthetic export name",
                WorkerParentErrorEventKind::Event,
            )));
        };
        export_names.push(export_name);
    }
    let module = v8::Module::create_synthetic_module(
        &scope,
        module_name,
        &export_names,
        worker_synthetic_module_evaluation_steps,
    );
    let identity_hash = module.get_identity_hash().get();
    Ok((
        v8::Global::new(&scope, module),
        identity_hash,
        requests,
        Some(prepared.record),
        None,
    ))
}

fn worker_wasm_module_requests_for_imports(
    imports: &[WasmImportRecord],
) -> Vec<WorkerModuleRequest> {
    wasm_evaluation_import_modules(imports)
        .into_iter()
        .map(|module| WorkerModuleRequest {
            specifier: module.to_owned(),
            attributes: ModuleAttributesKey::empty(),
            phase: ModuleImportPhase::Evaluation,
        })
        .collect()
}

fn collect_worker_module_requests(
    scope: &mut v8::PinScope<'_, '_>,
    module: v8::Local<'_, v8::Module>,
) -> WorkerModuleBootstrapResult<Vec<WorkerModuleRequest>> {
    let requests = module.get_module_requests();
    let mut records = Vec::with_capacity(requests.length());
    for index in 0..requests.length() {
        let Some(request_data) = requests.get(scope, index) else {
            continue;
        };
        let Ok(request) = v8::Local::<v8::ModuleRequest>::try_from(request_data) else {
            return Err(Box::new(worker_bootstrap_error(
                scope,
                "worker module",
                "module request entry was not a ModuleRequest",
                WorkerParentErrorEventKind::Event,
            )));
        };
        let attributes = worker_module_request_attributes(scope, request);
        if let Some(invalid_key) = attributes.invalid_import_attribute_key() {
            return Err(Box::new(worker_bootstrap_error(
                scope,
                "worker module",
                &format!("Invalid attribute key \"{invalid_key}\"."),
                WorkerParentErrorEventKind::Event,
            )));
        }
        records.push(WorkerModuleRequest {
            specifier: request.get_specifier().to_rust_string_lossy(scope),
            attributes,
            phase: worker_module_import_phase(request.get_phase()),
        });
    }
    Ok(records)
}

fn worker_module_request_attributes(
    scope: &mut v8::PinScope<'_, '_>,
    request: v8::Local<'_, v8::ModuleRequest>,
) -> ModuleAttributesKey {
    let attributes = request.get_import_attributes();
    let mut pairs = Vec::with_capacity(attributes.length() / 3);
    let mut index = 0;
    while index + 1 < attributes.length() {
        let key = attributes
            .get(scope, index)
            .and_then(|value| v8::Local::<v8::String>::try_from(value).ok())
            .map(|value| value.to_rust_string_lossy(scope));
        let value = attributes
            .get(scope, index + 1)
            .and_then(|value| v8::Local::<v8::String>::try_from(value).ok())
            .map(|value| value.to_rust_string_lossy(scope));
        if let (Some(key), Some(value)) = (key, value) {
            pairs.push((key, value));
        }
        index += 3;
    }
    ModuleAttributesKey::from_pairs(pairs)
}

fn worker_module_import_phase(phase: v8::ModuleImportPhase) -> ModuleImportPhase {
    match phase {
        v8::ModuleImportPhase::kSource => ModuleImportPhase::Source,
        _ => ModuleImportPhase::Evaluation,
    }
}

fn resolve_worker_module_specifier(specifier: &str, base_url: &Url) -> Result<Url, String> {
    moli_import_map::resolve_url_like_module_specifier(specifier, base_url).ok_or_else(|| {
        format!("Failed to resolve module specifier \"{specifier}\". Relative references must start with either \"/\", \"./\", or \"../\".")
    })
}

/// 模块依赖取不到时内部诊断文字的开头；动态导入据此换成 Chrome 的统一文字。
const WORKER_MODULE_LOAD_FAILED: &str = "Failed to load module worker dependency:";

fn load_worker_static_module_dependency(
    dependency_url: Url,
    module_type: WorkerModuleType,
) -> Result<WorkerModuleDependencyLoad, String> {
    match dependency_url.scheme() {
        "data" => {
            let (bytes, mime) = moli_web_mime::data_url_body_and_mime_type(dependency_url.as_str())
                .ok_or_else(|| format!("{WORKER_MODULE_LOAD_FAILED} invalid data URL `{dependency_url}`"))?;
            let source = WorkerModuleSource::from_response_parts(
                module_type,
                &dependency_url,
                &[("content-type".to_owned(), mime.into_bytes())],
                bytes,
            )?;
            Ok(WorkerModuleDependencyLoad::Source {
                url: dependency_url,
                source,
            })
        }
        "blob" => {
            let (bytes, mime) = crate::blob::object_url_bytes_and_type(dependency_url.as_str())
                .ok_or_else(|| format!("{WORKER_MODULE_LOAD_FAILED} blob URL `{dependency_url}` is unavailable"))?;
            let headers = [("content-type".to_owned(), mime.into_bytes())];
            let source = WorkerModuleSource::from_response_parts(module_type, &dependency_url, &headers, bytes)?;
            Ok(WorkerModuleDependencyLoad::Source { url: dependency_url, source })
        }
        "http" | "https" => Ok(WorkerModuleDependencyLoad::NeedFetch(dependency_url)),
        scheme => Err(format!("{WORKER_MODULE_LOAD_FAILED} scheme `{scheme}` is not allowed")),
    }
}

fn worker_module_key_for_attributes(
    url: &Url,
    attributes: &ModuleAttributesKey,
) -> Result<WorkerModuleKey, String> {
    let Some(module_type) = attributes.module_type() else {
        return Ok(WorkerModuleKey::javascript_or_wasm(url.clone()));
    };
    match module_type {
        "json" => Ok(WorkerModuleKey::json(url.clone(), attributes.clone())),
        other => Err(format!("\"{other}\" is not a valid module type.")),
    }
}

enum WorkerModuleDependencyLoad {
    Source {
        url: Url,
        source: WorkerModuleSource,
    },
    NeedFetch(Url),
}

struct WorkerModuleRuntimeFetchIdSlot {
    next_fetch_id: Rc<RefCell<WorkerModuleGraphFetchId>>,
}

struct WorkerModuleRuntimeEvaluationSlot {
    next_evaluation_id: Rc<RefCell<WorkerModuleEvaluationId>>,
    evaluation_completion_tx: mpsc::UnboundedSender<WorkerModuleEvaluationCompletion>,
}

fn worker_bootstrap_error(
    scope: &mut v8::PinScope<'_, '_>,
    script_url: &str,
    summary: &str,
    event_kind: WorkerParentErrorEventKind,
) -> WorkerBootstrapError {
    let exception =
        v8::String::new(scope, summary).map(|message| v8::Exception::syntax_error(scope, message));
    (
        V8ExceptionReport {
            summary: summary.to_owned(),
            source: Some(script_url.to_owned()),
            line: Some(1),
            column: Some(1),
            source_line: None,
            stack: None,
            callback_context: None,
            exception: None,
        },
        exception.map(|value| v8::Global::new(scope, value)),
        event_kind,
    )
}

/// 把模块求值抛出的 `value` 转成启动错误；文字带 `Uncaught ` 前缀，行列号取自 V8 的异常记录。
fn worker_bootstrap_value_error(
    scope: &mut v8::PinScope<'_, '_>,
    script_url: &str,
    value: v8::Local<'_, v8::Value>,
    event_kind: WorkerParentErrorEventKind,
) -> WorkerBootstrapError {
    let value = v8::Local::new(scope, value);
    let details = v8::Exception::create_message(scope, value);
    let source = details.get_script_resource_name(scope).and_then(|name| name.to_string(scope)).map(|name| name.to_rust_string_lossy(scope)).filter(|name| !name.is_empty());
    let report = V8ExceptionReport {
        summary: details.get(scope).to_rust_string_lossy(scope),
        source: Some(source.unwrap_or_else(|| script_url.to_owned())),
        line: details.get_line_number(scope),
        column: details.get_start_column().checked_add(1),
        source_line: None,
        stack: None,
        callback_context: None,
        exception: None,
    };
    (report, Some(v8::Global::new(scope, value)), event_kind)
}

fn worker_resolve_static_module_callback<'s>(
    context: v8::Local<'s, v8::Context>,
    specifier: v8::Local<'s, v8::String>,
    import_attributes: v8::Local<'s, v8::FixedArray>,
    referrer: v8::Local<'s, v8::Module>,
) -> Option<v8::Local<'s, v8::Module>> {
    v8::callback_scope!(unsafe scope, context);
    let graph = context.get_slot::<RefCell<WorkerModuleGraph>>()?;
    let specifier = specifier.to_rust_string_lossy(scope);
    let attributes = worker_import_attributes_key(scope, import_attributes);
    let graph = graph.borrow();
    let module = graph.resolve_static_dependency(referrer, &specifier, &attributes)?;
    Some(v8::Local::new(scope, module))
}

fn worker_resolve_static_source_callback<'s>(
    context: v8::Local<'s, v8::Context>,
    specifier: v8::Local<'s, v8::String>,
    import_attributes: v8::Local<'s, v8::FixedArray>,
    referrer: v8::Local<'s, v8::Module>,
) -> Option<v8::Local<'s, v8::Object>> {
    v8::callback_scope!(unsafe scope, context);
    let graph = context.get_slot::<RefCell<WorkerModuleGraph>>()?;
    let specifier = specifier.to_rust_string_lossy(scope);
    let attributes = worker_import_attributes_key(scope, import_attributes);
    let graph = graph.borrow();
    let Some(record) = graph.resolve_static_dependency_record(referrer, &specifier, &attributes)
    else {
        return throw_worker_source_phase_syntax_error(
            scope,
            &format!("source-phase module `{specifier}` was not resolved"),
        );
    };
    let Some(wasm_record) = record.wasm_module.as_ref() else {
        return throw_worker_source_phase_syntax_error(
            scope,
            &format!("source-phase module `{specifier}` is not a WebAssembly module"),
        );
    };
    let Some(source) = wasm_record.source_module(scope) else {
        return throw_worker_source_phase_syntax_error(
            scope,
            &format!("failed to materialize WebAssembly source for `{specifier}`"),
        );
    };
    Some(source.into())
}

fn throw_worker_source_phase_syntax_error<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    message: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    let message = v8_string(scope, message)?;
    let exception = v8::Exception::syntax_error(scope, message);
    scope.throw_exception(exception);
    None
}

fn worker_module_evaluation_fulfilled_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(evaluation_id) = worker_module_evaluation_reaction_id(scope, args.data()) else {
        return;
    };
    let context = scope.get_current_context();
    let Some(slot) = context.get_slot::<WorkerModuleRuntimeEvaluationSlot>() else {
        return;
    };
    let _ = slot
        .evaluation_completion_tx
        .send(WorkerModuleEvaluationCompletion::new(evaluation_id, Ok(())));
}

fn worker_module_evaluation_rejected_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(evaluation_id) = worker_module_evaluation_reaction_id(scope, args.data()) else {
        return;
    };
    let reason = args
        .get(0)
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_else(|| "unknown module worker top-level await rejection".to_owned());
    let context = scope.get_current_context();
    let Some(slot) = context.get_slot::<WorkerModuleRuntimeEvaluationSlot>() else {
        return;
    };
    let _ = slot
        .evaluation_completion_tx
        .send(WorkerModuleEvaluationCompletion::new(
            evaluation_id,
            Err(reason),
        ));
}

fn worker_module_evaluation_reaction_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    data: v8::Local<'s, v8::Value>,
) -> Option<WorkerModuleEvaluationId> {
    let data = v8::Local::<v8::Object>::try_from(data).ok()?;
    get_private_value(scope, data, WORKER_MODULE_EVALUATION_REACTION_ID_SLOT)?
        .number_value(scope)
        .map(|value| value as WorkerModuleEvaluationId)
}

pub(super) unsafe extern "C" fn worker_initialize_import_meta_object_callback(
    context: v8::Local<'_, v8::Context>,
    module: v8::Local<'_, v8::Module>,
    meta: v8::Local<'_, v8::Object>,
) {
    v8::callback_scope!(unsafe scope, context);
    let module_url = context
        .get_slot::<RefCell<WorkerModuleGraph>>()
        .and_then(|graph| graph.borrow().module_url_for(module))
        .or_else(|| worker_current_script_url(scope));
    let Some(module_url) = module_url else { return };
    let Some(value) = v8::String::new(scope, module_url.as_str()) else {
        return;
    };
    let _ = WorkerImportMetaDeclaration::new(value).initialize(scope, meta);
}

pub(crate) fn worker_wasm_instance_for_namespace<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    namespace: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    let graph = scope
        .get_current_context()
        .get_slot::<RefCell<WorkerModuleGraph>>()?;
    graph.borrow().wasm_instance_for_namespace(scope, namespace)
}

fn worker_import_meta_resolve_callback(
    scope: &mut v8::PinScope<'_, '_>,
    args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let specifier = args.get(0);
    let Some(specifier) = specifier.to_string(scope) else {
        return;
    };
    let specifier = specifier.to_rust_string_lossy(scope);
    let Some(base_url) = v8::Local::<v8::String>::try_from(args.data())
        .ok()
        .and_then(|value| Url::parse(&value.to_rust_string_lossy(scope)).ok())
    else {
        throw_worker_import_meta_resolve_type_error(scope, "Module base URL is invalid.");
        return;
    };
    match resolve_worker_module_specifier(&specifier, &base_url) {
        Ok(url) => {
            let Some(value) = v8::String::new(scope, url.as_str()) else {
                throw_worker_import_meta_resolve_type_error(
                    scope,
                    "Failed to allocate resolved module URL.",
                );
                return;
            };
            rv.set(value.into());
        }
        Err(_) => {
            throw_worker_import_meta_resolve_type_error(scope, &crate::script_exception::import_meta_resolve_message(&specifier));
        }
    }
}

fn throw_worker_import_meta_resolve_type_error(scope: &mut v8::PinScope<'_, '_>, message: &str) {
    let exception = v8::String::new(scope, message)
        .map(|message| moli_v8_util::type_error(scope, message))
        .unwrap_or_else(|| v8::undefined(scope).into());
    scope.throw_exception(exception);
}

fn worker_synthetic_module_evaluation_steps<'s>(
    context: v8::Local<'s, v8::Context>,
    module: v8::Local<'s, v8::Module>,
) -> Option<v8::Local<'s, v8::Value>> {
    v8::callback_scope!(unsafe scope, context);
    let synthetic = context
        .get_slot::<RefCell<WorkerModuleGraph>>()
        .and_then(|graph| graph.borrow().synthetic_module_record_for(module))?;
    match synthetic {
        WorkerSyntheticModuleRecord::Json(value) => {
            let value = v8::Local::new(scope, &value);
            set_worker_synthetic_default_export(scope, module, value)
        }
        WorkerSyntheticModuleRecord::WebAssembly(wasm_record) => {
            evaluate_wasm_synthetic_module(scope, module, &wasm_record, |scope, import| {
                worker_wasm_import_value(scope, module, import)
            })
        }
    }
}

fn set_worker_synthetic_default_export<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    module: v8::Local<'s, v8::Module>,
    value: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Value>> {
    let export_name = v8::String::new(scope, "default")?;
    if module
        .set_synthetic_module_export(scope, export_name, value)
        .is_none_or(|ok| !ok)
    {
        return throw_worker_synthetic_module_error(
            scope,
            "failed to set worker synthetic module default export",
        );
    }
    Some(v8::undefined(scope).into())
}

fn worker_wasm_import_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    referrer: v8::Local<'s, v8::Module>,
    import: &WasmImportRecord,
) -> Option<v8::Local<'s, v8::Value>> {
    let Some(graph) = scope
        .get_current_context()
        .get_slot::<RefCell<WorkerModuleGraph>>()
    else {
        return throw_wasm_link_error(scope, "worker wasm import graph is not available");
    };
    let attributes = ModuleAttributesKey::empty();
    let (dependency_module, dependency_wasm_record) = {
        let graph = graph.borrow();
        let Some(entry) =
            graph.resolve_static_dependency_entry(referrer, import.module(), &attributes)
        else {
            return throw_wasm_link_error(scope, "worker wasm import dependency is not available");
        };
        (
            graph.records[entry].module.clone(),
            graph.records[entry].wasm_module.clone(),
        )
    };
    let dependency = v8::Local::new(scope, &dependency_module);
    ensure_worker_dependency_module_namespace_ready(scope, &graph, dependency)?;
    wasm_dependency_export_value(
        scope,
        dependency,
        dependency_wasm_record.as_ref(),
        import.name(),
        "failed to allocate worker wasm import export name",
        "worker wasm import export is not available",
    )
}

fn ensure_worker_dependency_module_namespace_ready<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    graph: &RefCell<WorkerModuleGraph>,
    module: v8::Local<'s, v8::Module>,
) -> Option<()> {
    let mut dependency_modules_for =
        |_: &mut v8::PinScope<'s, '_>, dependency: v8::Local<'s, v8::Module>| {
            let graph = graph.borrow();
            let entry = graph.entry_for_module(dependency)?;
            graph.records[entry]
                .requests
                .iter()
                .filter(|request| request.phase == ModuleImportPhase::Evaluation)
                .map(|request| {
                    graph
                        .resolve_static_dependency(
                            dependency,
                            &request.specifier,
                            &request.attributes,
                        )
                        .cloned()
                })
                .collect::<Option<Vec<_>>>()
        };
    ensure_wasm_dependency_module_namespace_ready(
        scope,
        module,
        |scope: &mut v8::PinScope<'s, '_>, module: v8::Local<'s, v8::Module>| match module
            .instantiate_module2(
                scope,
                worker_resolve_static_module_callback,
                worker_resolve_static_source_callback,
            ) {
            Some(true) => Some(()),
            Some(false) => {
                throw_wasm_synthetic_module_error(
                    scope,
                    "worker module dependency instantiate returned false",
                );
                None
            }
            None => {
                preserve_current_v8_module_exception(scope);
                None
            }
        },
        &mut dependency_modules_for,
        |scope| {
            scope.perform_microtask_checkpoint();
            crate::context_bootstrap::run_end_of_microtask_checkpoint_tasks(scope);
            Some(())
        },
        WasmDependencyModuleMessages {
            instantiating: "worker module dependency is still instantiating",
            already_failed: "worker module dependency already failed",
            evaluation_failed: "worker module dependency evaluation failed",
            not_instantiated: "worker module dependency is not instantiated",
            cyclic: "cyclic worker WebAssembly module evaluation through JavaScript dependencies is not supported yet",
            graph_unavailable: "worker module dependency graph is not available",
            pending: "worker module dependency evaluation is pending",
        },
    )
}

fn throw_worker_synthetic_module_error<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    message: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    let exception = v8::String::new(scope, message)
        .map(|message| moli_v8_util::type_error(scope, message))
        .unwrap_or_else(|| v8::undefined(scope).into());
    scope.throw_exception(exception);
    None
}

fn worker_import_attributes_key(
    scope: &mut v8::PinScope<'_, '_>,
    attributes: v8::Local<'_, v8::FixedArray>,
) -> ModuleAttributesKey {
    let mut pairs = Vec::with_capacity(attributes.length() / 2);
    let mut index = 0;
    while index + 1 < attributes.length() {
        let key = attributes
            .get(scope, index)
            .and_then(|value| v8::Local::<v8::String>::try_from(value).ok())
            .map(|value| value.to_rust_string_lossy(scope));
        let value = attributes
            .get(scope, index + 1)
            .and_then(|value| v8::Local::<v8::String>::try_from(value).ok())
            .map(|value| value.to_rust_string_lossy(scope));
        if let (Some(key), Some(value)) = (key, value) {
            pairs.push((key, value));
        }
        index += 2;
    }
    ModuleAttributesKey::from_pairs(pairs)
}

pub(super) fn worker_dynamic_import_callback<'s, 'i>(
    scope: &mut v8::PinScope<'s, 'i>,
    _host_defined_options: v8::Local<'s, v8::Data>,
    resource_name: v8::Local<'s, v8::Value>,
    specifier: v8::Local<'s, v8::String>,
    import_attributes: v8::Local<'s, v8::FixedArray>,
) -> Option<v8::Local<'s, v8::Promise>> {
    queue_worker_dynamic_import(
        scope,
        resource_name,
        specifier,
        import_attributes,
        ModuleImportPhase::Evaluation,
    )
}

fn queue_worker_dynamic_import<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resource_name: v8::Local<'s, v8::Value>,
    specifier: v8::Local<'s, v8::String>,
    import_attributes: v8::Local<'s, v8::FixedArray>,
    phase: ModuleImportPhase,
) -> Option<v8::Local<'s, v8::Promise>> {
    let resolver = v8::PromiseResolver::new(scope)?;
    let promise = resolver.get_promise(scope);
    // HostLoadImportedModule forbids dynamic imports in service workers,
    // including modules already present in the static graph. Reject before
    // resolving the specifier or scheduling any graph fetch.
    if super::global_scope::get_worker_state(scope).is_some_and(|state| {
        matches!(
            state.borrow().global_kind,
            super::thread::WorkerGlobalKind::Service { .. }
        )
    }) {
        reject_worker_dynamic_import_resolver(
            scope,
            resolver,
            "import() is disallowed on ServiceWorkerGlobalScope.",
        );
        return Some(promise);
    }
    let context = scope.get_current_context();
    let specifier = specifier.to_rust_string_lossy(scope);
    let attributes = worker_import_attributes_key(scope, import_attributes);
    if let Some(invalid_key) = attributes.invalid_import_attribute_key() {
        reject_worker_dynamic_import_resolver(
            scope,
            resolver,
            &format!("Invalid attribute key \"{invalid_key}\"."),
        );
        return Some(promise);
    }
    let resource_url = resource_name
        .to_string(scope)
        .and_then(|value| Url::parse(&value.to_rust_string_lossy(scope)).ok())
        .or_else(|| worker_current_script_url(scope));
    let audio_worklet_import =
        audio_worklet_dynamic_import(scope, resource_url.as_ref(), &specifier);
    if audio_worklet_import == AudioWorkletDynamicImport::Forbidden {
        reject_worker_dynamic_import_resolver(
            scope,
            resolver,
            "import() is disallowed on WorkletGlobalScope.",
        );
        return Some(promise);
    }
    let base_url = resource_url;
    let Some(base_url) = base_url else {
        reject_worker_dynamic_import_resolver(
            scope,
            resolver,
            "dynamic import in module worker has no base URL",
        );
        return Some(promise);
    };
    let fetch_initiator_url = worker_current_script_url(scope).unwrap_or_else(|| base_url.clone());
    let Some(dynamic_imports) = context.get_slot::<RefCell<WorkerDynamicModuleResolver>>() else {
        reject_worker_dynamic_import_resolver(
            scope,
            resolver,
            "worker dynamic import resolver is not installed",
        );
        return Some(promise);
    };
    dynamic_imports.borrow_mut().queue_import(
        v8::Global::new(scope, context),
        v8::Global::new(scope, resolver),
        specifier,
        base_url,
        fetch_initiator_url,
        attributes,
        phase,
        audio_worklet_import == AudioWorkletDynamicImport::Bootstrap,
    );
    Some(promise)
}

pub(super) fn worker_dynamic_import_with_phase_callback<'s, 'i>(
    scope: &mut v8::PinScope<'s, 'i>,
    host_defined_options: v8::Local<'s, v8::Data>,
    resource_name: v8::Local<'s, v8::Value>,
    specifier: v8::Local<'s, v8::String>,
    phase: v8::ModuleImportPhase,
    import_attributes: v8::Local<'s, v8::FixedArray>,
) -> Option<v8::Local<'s, v8::Promise>> {
    match phase {
        v8::ModuleImportPhase::kEvaluation => worker_dynamic_import_callback(
            scope,
            host_defined_options,
            resource_name,
            specifier,
            import_attributes,
        ),
        v8::ModuleImportPhase::kSource => {
            if audio_worklet_dynamic_import(scope, None, "") == AudioWorkletDynamicImport::Forbidden
            {
                return reject_audio_worklet_dynamic_import(scope);
            }
            queue_worker_dynamic_import(
                scope,
                resource_name,
                specifier,
                import_attributes,
                ModuleImportPhase::Source,
            )
        }
        v8::ModuleImportPhase::kDefer => reject_unsupported_worker_dynamic_import_phase(
            scope,
            "defer-phase dynamic import is not supported yet",
        ),
    }
}

fn reject_worker_dynamic_import_resolver(
    scope: &mut v8::PinScope<'_, '_>,
    resolver: v8::Local<'_, v8::PromiseResolver>,
    message: &str,
) {
    let exception = v8::String::new(scope, message)
        .map(|message| moli_v8_util::type_error(scope, message))
        .unwrap_or_else(|| v8::undefined(scope).into());
    let _ = resolver.reject(scope, exception);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AudioWorkletDynamicImport {
    None,
    Bootstrap,
    Forbidden,
}

fn audio_worklet_dynamic_import(
    scope: &mut v8::PinScope<'_, '_>,
    resource_url: Option<&Url>,
    specifier: &str,
) -> AudioWorkletDynamicImport {
    let Some(bootstrap_url) = audio_worklet_bootstrap_module_url(scope) else {
        return AudioWorkletDynamicImport::None;
    };
    let Some(resource_url) = resource_url else {
        return AudioWorkletDynamicImport::Forbidden;
    };
    let is_bootstrap_import = worker_current_script_url(scope)
        .as_ref()
        .is_some_and(|current_url| resource_url == current_url)
        && resource_url.join(specifier).ok().as_ref() == Some(&bootstrap_url);
    if is_bootstrap_import {
        AudioWorkletDynamicImport::Bootstrap
    } else {
        AudioWorkletDynamicImport::Forbidden
    }
}

fn audio_worklet_bootstrap_module_url(scope: &mut v8::PinScope<'_, '_>) -> Option<Url> {
    let global = scope.get_current_context().global(scope);
    global
        .get(
            scope,
            v8str(scope, "__moliAudioWorkletBootstrapModuleUrl").into(),
        )
        .and_then(|value| value.to_string(scope))
        .and_then(|value| Url::parse(&value.to_rust_string_lossy(scope)).ok())
}

fn reject_audio_worklet_dynamic_import<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Promise>> {
    let resolver = v8::PromiseResolver::new(scope)?;
    let promise = resolver.get_promise(scope);
    let exception = v8::String::new(scope, "import() is disallowed on WorkletGlobalScope.")
        .map(|message| moli_v8_util::type_error(scope, message))
        .unwrap_or_else(|| v8::undefined(scope).into());
    let _ = resolver.reject(scope, exception);
    Some(promise)
}

fn reject_unsupported_worker_dynamic_import_phase<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    message: &str,
) -> Option<v8::Local<'s, v8::Promise>> {
    let resolver = v8::PromiseResolver::new(scope)?;
    let promise = resolver.get_promise(scope);
    let exception = v8::String::new(scope, message)
        .map(|message| v8::Exception::syntax_error(scope, message))
        .unwrap_or_else(|| v8::undefined(scope).into());
    let _ = resolver.reject(scope, exception);
    Some(promise)
}

fn create_module_script_origin<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    url: &str,
) -> v8::ScriptOrigin<'s> {
    let name = v8::String::new(scope, url).expect("v8 string allocation");
    v8::ScriptOrigin::new(
        scope,
        name.into(),
        0,
        0,
        false,
        -1,
        None,
        false,
        false,
        true,
        None,
    )
}
