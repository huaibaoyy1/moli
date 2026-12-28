#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Worklet, enumerable, receiver)]
struct WorkletPrototypeDeclaration {
    #[webapi(method = "addModule", length = 1, returns_promise, callback = audio_worklet_add_module_callback)]
    add_module: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "BaseAudioContext", enumerable, receiver = web_api_interfaces::BaseAudioContext::is_instance)]
struct BaseAudioContextSecureAttributes {
    #[webapi(accessor_property = "audioWorklet", getter = audio_worklet_getter)]
    audio_worklet: (),
}

pub(super) fn finalize_base_audio_context_realm_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    prototype: v8::Local<'s, v8::Object>,
) -> Result<()> {
    let global = scope.get_current_context().global(scope);
    if super::runtime_state::window_realm_secure_context_available(scope, global) {
        BaseAudioContextSecureAttributes::default()
            .initialize(scope, prototype)
            .map_err(|error| anyhow!(error))?;
    }
    Ok(())
}

fn audio_worklet_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let context = args.this();
    if let Some(worklet) = web_audio_object_slot(scope, context, AUDIO_CONTEXT_WORKLET_SLOT) {
        rv.set(worklet.into());
        return;
    }
    let Some(realm) = context.get_creation_context(scope) else {
        return;
    };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let Ok(prototype) = ensure_intrinsic_interface_prototype(scope, "AudioWorklet") else {
        return;
    };
    let worklet = AudioWorkletObjectDeclaration::new(prototype, context)
        .bind(scope)
        .expect("AudioWorklet declaration should bind");
    set_private_value(scope, context, AUDIO_CONTEXT_WORKLET_SLOT, worklet.into());
    rv.set(worklet.into());
}

#[derive(Clone, Copy, Default, webidl::WebIdlEnum)]
#[webidl(name = "RequestCredentials", rename_all = "kebab-case")]
enum WorkletCredentials {
    Omit,
    #[default]
    SameOrigin,
    Include,
}

impl WorkletCredentials {
    fn as_str(self) -> &'static str {
        match self {
            Self::Omit => "omit",
            Self::SameOrigin => "same-origin",
            Self::Include => "include",
        }
    }
}

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "WorkletOptions")]
struct WorkletOptions {
    #[webidl(converter = "enum", default = WorkletCredentials::SameOrigin)]
    credentials: WorkletCredentials,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Worklet.addModule")]
struct WorkletAddModuleArgs {
    #[webidl(required, converter = "usv_string")]
    module_url: String,
    #[webidl(dictionary)]
    options: WorkletOptions,
}

fn audio_worklet_add_module_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<WorkletAddModuleArgs>(scope, &args) else {
        return;
    };
    let worklet = args.this();
    let Some(context) = web_audio_object_slot(scope, worklet, AUDIO_WORKLET_CONTEXT_SLOT) else {
        throw_type_error(scope, "AudioWorklet context state is unavailable.");
        return;
    };
    // Argument conversion failures use the method's realm. The operation's
    // Promise, URL resolution and workers use the Worklet's relevant realm.
    let Some(realm) = worklet.get_creation_context(scope) else {
        return;
    };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let promise = resolver.get_promise(scope);
    rv.set(promise.into());
    let Some(module_url) = resolve_audio_worklet_module_url(scope, &parsed.module_url) else {
        let error = new_dom_exception_value(scope, &format!("'{}' is not a valid URL.", parsed.module_url), "SyntaxError");
        let _ = resolver.reject(scope, error);
        return;
    };
    let Some(modules) = web_audio_object_slot(scope, context, AUDIO_CONTEXT_MODULES_SLOT) else {
        let error = moli_v8_util::type_error(
            scope,
            v8str(scope, "AudioWorklet context state is unavailable."),
        );
        let _ = resolver.reject(scope, error);
        return;
    };
    if let Some(module_state) = map_get_object(scope, modules, &module_url) {
        if audio_worklet_module_bool_slot(scope, module_state, AUDIO_WORKLET_MODULE_SETTLED_SLOT) {
            if audio_worklet_module_bool_slot(scope, module_state, AUDIO_WORKLET_MODULE_LOADED_SLOT)
            {
                let _ = resolver.resolve(scope, v8::undefined(scope).into());
            } else if let Some(error) =
                get_private_value(scope, module_state, AUDIO_WORKLET_MODULE_ERROR_SLOT)
            {
                let _ = resolver.reject(scope, error);
            }
        } else if let Some(resolvers) =
            web_audio_array_slot(scope, module_state, AUDIO_WORKLET_MODULE_RESOLVERS_SLOT)
        {
            let key = v8_string(scope, &resolvers.length().to_string()).expect("array index");
            let _ = resolvers.create_data_property(scope, key.into(), resolver.into());
        }
        return;
    }
    let Some(worker) =
        create_audio_worklet_module_worker(scope, &module_url, parsed.options.credentials.as_str())
    else {
        let error = type_error_value(scope, "AudioWorklet module failed.")
            .unwrap_or_else(|| v8::undefined(scope).into());
        let _ = resolver.reject(scope, error);
        return;
    };
    let resolvers = v8::Array::new_with_elements(scope, &[resolver.into()]);
    let module_state =
        AudioWorkletModuleStateDeclaration::new(context, worker, resolvers, false, false)
            .bind(scope)
            .expect("AudioWorklet module state declaration should bind");
    install_audio_worklet_worker_callbacks(scope, worker, module_state);
    let _ = map_set_object(scope, modules, &module_url, module_state);
    if let Some(module_list) = web_audio_array_slot(scope, context, AUDIO_CONTEXT_MODULE_LIST_SLOT)
    {
        let key = v8_string(scope, &module_list.length().to_string()).expect("array index");
        let _ = module_list.create_data_property(scope, key.into(), module_state.into());
    }
}

fn install_audio_worklet_worker_callbacks<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    worker: v8::Local<'s, v8::Object>,
    module_state: v8::Local<'s, v8::Object>,
) {
    let data = AudioWorkletWorkerCallbackDataDeclaration::new(module_state)
        .bind(scope)
        .expect("AudioWorklet worker callback data declaration should bind");
    if let Some(onmessage) = v8::Function::builder(audio_worklet_worker_message_callback)
        .data(data.into())
        .build(scope)
    {
        let _ = worker.set(scope, v8str(scope, "onmessage").into(), onmessage.into());
    }
    if let Some(onerror) = v8::Function::builder(audio_worklet_worker_error_callback)
        .data(data.into())
        .build(scope)
    {
        let _ = worker.set(scope, v8str(scope, "onerror").into(), onerror.into());
    }
}

fn audio_worklet_worker_message_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(module_state) = audio_worklet_callback_module_state(scope, &args) else {
        return;
    };
    let Ok(event) = v8::Local::<v8::Object>::try_from(args.get(0)) else {
        return;
    };
    let Some(message) = object_property_as_object(scope, event, "data") else {
        return;
    };
    let Some(message_type) = object_string_property(scope, message, "kind")
    else {
        return;
    };
    match message_type.as_str() {
        "processor-registered" => {
            let Some(name) = object_string_property(scope, message, "name") else {
                return;
            };
            let Some(context) =
                web_audio_object_slot(scope, module_state, AUDIO_WORKLET_MODULE_CONTEXT_SLOT)
            else {
                return;
            };
            let Some(processors) =
                web_audio_object_slot(scope, context, AUDIO_CONTEXT_PROCESSORS_SLOT)
            else {
                return;
            };
            let _ = map_set_object(scope, processors, &name, module_state);
        }
        "module-loaded" => settle_audio_worklet_module(scope, module_state, Ok(())),
        "module-failed" => {
            let name = object_string_property(scope, message, "name").unwrap_or_default();
            let text = object_string_property(scope, message, "message").unwrap_or_default();
            let error = if name == "AbortError" {
                Some(new_dom_exception_value(scope, &format!("Failed to load worklet module script: {text} (a dependency or cross-origin script failed to load)"), "AbortError"))
            } else if name == "SyntaxError" {
                v8_string(scope, &text).map(|text| v8::Exception::syntax_error(scope, text))
            } else {
                type_error_value(scope, &text)
            };
            let error = error.unwrap_or_else(|| v8::undefined(scope).into());
            settle_audio_worklet_module(scope, module_state, Err(error));
        }
        "processor-error" => {
            let message = object_string_property(scope, message, "message")
                .unwrap_or_else(|| "AudioWorklet processor failed.".to_owned());
            let error = error_value(scope, &message).unwrap_or_else(|| v8::undefined(scope).into());
            settle_audio_worklet_module(scope, module_state, Err(error));
        }
        _ => {}
    }
}

fn audio_worklet_worker_error_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(module_state) = audio_worklet_callback_module_state(scope, &args) else {
        return;
    };
    let message = v8::Local::<v8::Object>::try_from(args.get(0))
        .ok()
        .and_then(|event| {
            crate::context_bootstrap::event_attribute(scope, event, "message")
                .and_then(|value| value.to_string(scope))
                .map(|value| value.to_rust_string_lossy(scope))
        })
        .unwrap_or_else(|| "AudioWorklet module failed.".to_owned());
    let error = error_value(scope, &message).unwrap_or_else(|| v8::undefined(scope).into());
    settle_audio_worklet_module(scope, module_state, Err(error));
    // This internal worker failure is reported through addModule's Promise.
    // Cancel the handled error instead of reporting it again on Window.
    rv.set_bool(false);
}

fn audio_worklet_node_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "AudioWorkletNode") { return; }
    let Ok(context) = v8::Local::<v8::Object>::try_from(args.get(0)) else {
        throw_type_error(scope, "parameter 1 is not of type 'BaseAudioContext'.");
        return;
    };
    let Some(processors) = web_audio_object_slot(scope, context, AUDIO_CONTEXT_PROCESSORS_SLOT)
    else {
        throw_type_error(scope, "parameter 1 is not of type 'BaseAudioContext'.");
        return;
    };
    let name = args
        .get(1)
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_default();
    let module_state = map_get_object(scope, processors, &name).filter(|module| audio_worklet_module_bool_slot(scope, *module, AUDIO_WORKLET_MODULE_LOADED_SLOT));
    let Some(module_state) = module_state else {
        let loaded = audio_worklet_has_loaded_module(scope, context);
        let message = if loaded { format!("AudioWorkletNode cannot be created: The node name '{name}' is not defined in AudioWorkletGlobalScope.") }
            else { "AudioWorkletNode cannot be created: AudioWorklet does not have a valid AudioWorkletGlobalScope. Load a script via audioWorklet.addModule() first.".to_owned() };
        crate::context_bootstrap::throw_dom_exception_value(scope, &message, "InvalidStateError");
        return;
    };
    let Some((port1, port2)) = new_message_channel_ports(scope) else {
        rv.set_undefined();
        return;
    };

    let node = args.this();
    AudioWorkletNodeObjectDeclaration::new(port1)
        .initialize(scope, node)
        .expect("AudioWorkletNode declaration should initialize object");
    graph::initialize_node(scope, node, context);
    if let Some(worker) =
        web_audio_object_slot(scope, module_state, AUDIO_WORKLET_MODULE_WORKER_SLOT)
    {
        let name_value = v8_string(scope, &name).unwrap_or_else(|| v8::String::empty(scope));
        let message =
            AudioWorkletProcessorConstructMessageDeclaration::new("construct", name_value)
                .bind(scope)
                .expect("AudioWorklet processor construct message declaration should bind");
        let transfer = v8::Array::new(scope, 1);
        let _ = transfer.set_index(scope, 0, port2.into());
        let _ = call_object_method(
            scope,
            worker,
            "postMessage",
            &[message.into(), transfer.into()],
        );
    }
    rv.set(node.into());
}

fn resolved_undefined_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Promise>> {
    let resolver = v8::PromiseResolver::new(scope)?;
    let promise = resolver.get_promise(scope);
    let _ = resolver.resolve(scope, v8::undefined(scope).into());
    Some(promise)
}

fn type_error_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    message: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    Some(moli_v8_util::type_error(scope, v8_string(scope, message)?))
}

fn error_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    message: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    Some(v8::Exception::error(scope, v8_string(scope, message)?))
}

fn new_web_audio_map_object<'s>(scope: &mut v8::PinScope<'s, '_>) -> v8::Local<'s, v8::Object> {
    v8::Map::new(scope).into()
}

/// 上下文是否已有模块加载成功，即 `AudioWorkletGlobalScope` 已可用。
fn audio_worklet_has_loaded_module<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>) -> bool {
    let modules = web_audio_object_slot(scope, context, AUDIO_CONTEXT_MODULES_SLOT).and_then(|modules| v8::Local::<v8::Map>::try_from(v8::Local::<v8::Value>::from(modules)).ok());
    let Some(entries) = modules.map(|modules| modules.as_array(scope)) else { return false };
    (0..entries.length()).skip(1).step_by(2).any(|index| {
        let module = entries.get_index(scope, index).and_then(|module| v8::Local::<v8::Object>::try_from(module).ok());
        module.is_some_and(|module| audio_worklet_module_bool_slot(scope, module, AUDIO_WORKLET_MODULE_LOADED_SLOT))
    })
}

fn map_get_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    map: v8::Local<'s, v8::Object>,
    key: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    let map = v8::Local::<v8::Map>::try_from(v8::Local::<v8::Value>::from(map)).ok()?;
    let key = v8_string(scope, key)?;
    map.get(scope, key.into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

fn map_set_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    map: v8::Local<'s, v8::Object>,
    key: &str,
    value: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Value>> {
    let map = v8::Local::<v8::Map>::try_from(v8::Local::<v8::Value>::from(map)).ok()?;
    let key = v8_string(scope, key)?;
    map.set(scope, key.into(), value.into())
        .map(Into::<v8::Local<'s, v8::Value>>::into)
}

fn resolve_audio_worklet_module_url(
    scope: &mut v8::PinScope<'_, '_>,
    input: &str,
) -> Option<String> {
    use crate::native_bridge::OwnerDispatchScope;

    let host_ptr = context_host_ptr_from_global_bridge(scope)?;
    // SAFETY: the bridge owns the host for the lifetime of the callback.
    let host = unsafe { &*host_ptr };
    let global = scope.get_current_context().global(scope);
    let document = match super::navigation_window::runtime_window_dispatch_scope(scope, global)? {
        OwnerDispatchScope::Top => host.document_handle(),
        OwnerDispatchScope::Child(handle) => host.child_browsing_context_document_handle(handle)?,
        OwnerDispatchScope::LightweightPopup(id) => host.lightweight_popup_document_handle(id)?,
    };
    host.document_base_url_for_handle(document)
        .join(input)
        .ok()
        .map(|url| url.to_string())
}

fn create_audio_worklet_module_worker<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    module_url: &str,
    credentials: &'static str,
) -> Option<v8::Local<'s, v8::Object>> {
    let worker_source = audio_worklet_worker_bootstrap_source(module_url);
    let blob = create_text_javascript_blob(scope, &worker_source)?;
    let object_url = create_object_url(scope, blob)?;
    let worker = construct_module_worker(scope, object_url, module_url, credentials);
    revoke_object_url(scope, object_url);
    worker
}

fn create_text_javascript_blob<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    source: &str,
) -> Option<v8::Local<'s, v8::Object>> {
    let global = scope.get_current_context().global(scope);
    let blob_constructor = global
        .get(scope, v8str(scope, "Blob").into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())?;
    let source = v8_string(scope, source)?;
    let parts = v8::Array::new(scope, 1);
    let _ = parts.set_index(scope, 0, source.into());
    let options = AudioWorkletBlobOptionsDeclaration::new("text/javascript")
        .bind(scope)
        .expect("AudioWorklet Blob options declaration should bind");
    blob_constructor.new_instance(scope, &[parts.into(), options.into()])
}

fn create_object_url<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    blob: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Value>> {
    let url_constructor = scope
        .get_current_context()
        .global(scope)
        .get(scope, v8str(scope, "URL").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())?;
    call_object_method(scope, url_constructor, "createObjectURL", &[blob.into()])
}

fn revoke_object_url<'s>(scope: &mut v8::PinScope<'s, '_>, object_url: v8::Local<'s, v8::Value>) {
    let Some(url_constructor) = scope
        .get_current_context()
        .global(scope)
        .get(scope, v8str(scope, "URL").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    else {
        return;
    };
    let _ = call_object_method(scope, url_constructor, "revokeObjectURL", &[object_url]);
}

fn construct_module_worker<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    script_url: v8::Local<'s, v8::Value>,
    module_url: &str,
    credentials: &'static str,
) -> Option<v8::Local<'s, v8::Object>> {
    let global = scope.get_current_context().global(scope);
    let worker_constructor = global
        .get(scope, v8str(scope, "Worker").into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())?;
    let options = AudioWorkletWorkerOptionsDeclaration::new("module", credentials)
        .bind(scope)
        .expect("AudioWorklet Worker options declaration should bind");
    let module_url = v8_string(scope, module_url)?;
    crate::util::set_private_value(scope, options, crate::context_bootstrap::worker_host::WORKER_OPTIONS_AUDIO_WORKLET_SLOT, module_url.into());
    worker_constructor.new_instance(scope, &[script_url, options.into()])
}

/// 生成加载 `module_url` 的 Worker 启动脚本。
///
/// 只有取不到脚本、说明符无法解析、模块类型无效和语法错误会让 `addModule` 失败；模块顶层抛错仍算加载成功。
/// shortcut: 顶层主动抛出 `SyntaxError` 会被当成语法错误，等 `import()` 能区分编译与执行阶段时再改。
fn audio_worklet_worker_bootstrap_source(module_url: &str) -> String {
    let module_url_literal =
        serde_json::to_string(module_url).unwrap_or_else(|_| "\"about:blank\"".to_owned());
    format!(
        r#"
const processors = new Map();
const liveProcessors = [];
const registerProcessorEntry = processors.set.bind(processors);
const lookupProcessorEntry = processors.get.bind(processors);
const retainLiveProcessor = liveProcessors.push.bind(liveProcessors);
const AudioWorkletTypeError = TypeError;
const AudioWorkletSyntaxError = SyntaxError;
const stringifyAudioWorkletError = String;
const startsWith = Function.prototype.call.bind(String.prototype.startsWith);
const endsWith = Function.prototype.call.bind(String.prototype.endsWith);
let currentAudioWorkletPort = null;
class AudioWorkletProcessor {{
  constructor() {{
    this.port = currentAudioWorkletPort;
  }}
}}
Object.defineProperty(globalThis, "AudioWorkletProcessor", {{
  value: AudioWorkletProcessor,
  configurable: true,
  writable: true
}});
Object.defineProperty(globalThis, "registerProcessor", {{
  value(name, processorCtor) {{
    if (typeof name !== "string" || name === "") {{
      throw new AudioWorkletTypeError("AudioWorklet processor name must be a non-empty string.");
    }}
    if (typeof processorCtor !== "function") {{
      throw new AudioWorkletTypeError("AudioWorklet processor constructor must be a function.");
    }}
    registerProcessorEntry(name, processorCtor);
    postMessage({{ kind: "processor-registered", name }});
  }},
  configurable: true,
  writable: true
}});
onmessage = (event) => {{
  const message = event.data || {{}};
  if (message.kind !== "construct") {{
    return;
  }}
  const Processor = lookupProcessorEntry(message.name);
  const port = event.ports && event.ports[0];
  if (!Processor || !port) {{
    postMessage({{
      kind: "processor-error",
      name: message.name,
      message: "AudioWorklet processor is not registered."
    }});
    return;
  }}
  const previousAudioWorkletPort = currentAudioWorkletPort;
  try {{
    currentAudioWorkletPort = port;
    const processor = new Processor();
    retainLiveProcessor(processor);
    if (typeof port.start === "function") {{
      port.start();
    }}
    postMessage({{ kind: "processor-constructed", name: message.name }});
  }} catch (error) {{
    postMessage({{
      kind: "processor-error",
      name: message.name,
      message: stringifyAudioWorkletError(error && error.message || error)
    }});
  }} finally {{
    currentAudioWorkletPort = previousAudioWorkletPort;
  }}
}};
let audioWorkletModuleFailure = null;
try {{
  await import({module_url_literal});
}} catch (error) {{
  const message = stringifyAudioWorkletError(error && error.message);
  if (error instanceof AudioWorkletSyntaxError) {{
    audioWorkletModuleFailure = {{ kind: "module-failed", name: "SyntaxError", message }};
  }} else if (error instanceof AudioWorkletTypeError && startsWith(message, "Failed to fetch dynamically imported module")) {{
    audioWorkletModuleFailure = {{ kind: "module-failed", name: "AbortError", message: {module_url_literal} }};
  }} else if (error instanceof AudioWorkletTypeError && (startsWith(message, "Failed to resolve module specifier") || endsWith(message, "is not a valid module type."))) {{
    audioWorkletModuleFailure = {{ kind: "module-failed", name: "TypeError", message }};
  }}
}}
postMessage(audioWorkletModuleFailure || {{ kind: "module-loaded", url: {module_url_literal} }});
"#
    )
}

fn new_message_channel_ports<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<(v8::Local<'s, v8::Object>, v8::Local<'s, v8::Object>)> {
    let global = scope.get_current_context().global(scope);
    let constructor = global
        .get(scope, v8str(scope, "MessageChannel").into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())?;
    let channel = constructor.new_instance(scope, &[])?;
    let port1 = object_property_as_object(scope, channel, "port1")?;
    let port2 = object_property_as_object(scope, channel, "port2")?;
    Some((port1, port2))
}

fn audio_worklet_callback_module_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<v8::Local<'s, v8::Object>> {
    let data = v8::Local::<v8::Object>::try_from(args.data()).ok()?;
    web_audio_object_slot(scope, data, AUDIO_WORKLET_CALLBACK_MODULE_SLOT)
}

fn settle_audio_worklet_module<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    module_state: v8::Local<'s, v8::Object>,
    result: Result<(), v8::Local<'s, v8::Value>>,
) {
    if audio_worklet_module_bool_slot(scope, module_state, AUDIO_WORKLET_MODULE_SETTLED_SLOT) {
        return;
    }
    set_audio_worklet_module_bool_slot(
        scope,
        module_state,
        AUDIO_WORKLET_MODULE_SETTLED_SLOT,
        true,
    );
    set_audio_worklet_module_bool_slot(
        scope,
        module_state,
        AUDIO_WORKLET_MODULE_LOADED_SLOT,
        result.is_ok(),
    );
    if let Err(error) = result {
        set_private_value(scope, module_state, AUDIO_WORKLET_MODULE_ERROR_SLOT, error);
    }
    let Some(resolvers) =
        web_audio_array_slot(scope, module_state, AUDIO_WORKLET_MODULE_RESOLVERS_SLOT)
    else {
        return;
    };
    // Drop the state's references before settling, and never invoke author
    // Promise.then / constructor properties to join a module response.
    set_private_value(
        scope,
        module_state,
        AUDIO_WORKLET_MODULE_RESOLVERS_SLOT,
        v8::undefined(scope).into(),
    );
    for index in 0..resolvers.length() {
        let Some(value) = resolvers.get_index(scope, index) else {
            continue;
        };
        let Ok(object) = v8::Local::<v8::Object>::try_from(value) else {
            continue;
        };
        // Only native PromiseResolvers are written to this private array.
        let resolver = unsafe { v8::Local::<v8::PromiseResolver>::cast_unchecked(object) };
        match result {
            Ok(()) => {
                let _ = resolver.resolve(scope, v8::undefined(scope).into());
            }
            Err(error) => {
                let _ = resolver.reject(scope, error);
            }
        }
    }
}

fn audio_worklet_module_bool_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> bool {
    get_private_value(scope, object, slot)
        .map(|value| value.boolean_value(scope))
        .unwrap_or(false)
}

fn set_audio_worklet_module_bool_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
    value: bool,
) {
    let value = v8::Boolean::new(scope, value);
    set_private_value(scope, object, slot, value.into());
}

