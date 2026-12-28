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
        if audio_worklet_module_bool_slot(scope, module_state, AUDIO_WORKLET_MODULE_LOADED_SLOT) {
            let _ = resolver.resolve(scope, v8::undefined(scope).into());
        } else if let Some(error) = get_private_value(scope, module_state, AUDIO_WORKLET_MODULE_ERROR_SLOT) {
            let _ = resolver.reject(scope, error);
        } else if let Some(resolvers) = web_audio_array_slot(scope, module_state, AUDIO_WORKLET_MODULE_RESOLVERS_SLOT) {
            array_push_value(scope, resolvers, resolver.into());
        }
        return;
    }
    let resolvers = v8::Array::new_with_elements(scope, &[resolver.into()]);
    let module_state = AudioWorkletModuleStateDeclaration::new(resolvers, false, false)
        .bind(scope)
        .expect("AudioWorklet module state declaration should bind");
    let _ = map_set_object(scope, modules, &module_url, module_state);
    let Some(worker) = audio_worklet_worker(scope, context, parsed.options.credentials.as_str()) else {
        let error = type_error_value(scope, "AudioWorklet module failed.").unwrap_or_else(|| v8::undefined(scope).into());
        settle_audio_worklet_module(scope, module_state, Err(error));
        return;
    };
    let url = v8_string(scope, &module_url).unwrap_or_else(|| v8::String::empty(scope));
    let message = audio_worklet_message(scope, "load", &[("url", url.into())]);
    let _ = crate::util::call_native_callback(scope, crate::context_bootstrap::worker_host::worker_post_message_callback, worker, &[message]);
}

/// 与渲染线程之间的内部消息；对象没有原型，网页无法影响读写。
fn audio_worklet_message<'s>(scope: &mut v8::PinScope<'s, '_>, kind: &'static str, members: &[(&'static str, v8::Local<'s, v8::Value>)]) -> v8::Local<'s, v8::Value> {
    let message = moli_v8_util::new_null_prototype_object(scope);
    let _ = message.create_data_property(scope, v8str(scope, "kind").into(), v8str(scope, kind).into());
    for (name, value) in members {
        let _ = message.create_data_property(scope, v8str(scope, name).into(), *value);
    }
    message.into()
}

/// 上下文的渲染线程，首次加载模块时创建；同一上下文的全部模块共用一个 `AudioWorkletGlobalScope`。
///
/// shortcut: 后续 `addModule` 沿用首个模块的 `credentials`；页面对同一上下文混用不同凭据模式时再按模块传递。
fn audio_worklet_worker<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, credentials: &'static str) -> Option<v8::Local<'s, v8::Object>> {
    if let Some(worker) = web_audio_object_slot(scope, context, AUDIO_CONTEXT_WORKLET_WORKER_SLOT) {
        return Some(worker);
    }
    let sample_rate = audio_context_sample_rate(scope, context);
    let worker = create_audio_worklet_worker(scope, sample_rate, credentials)?;
    set_private_value(scope, worker, crate::context_bootstrap::worker_host::WORKER_AUDIO_CONTEXT_SLOT, context.into());
    set_private_value(scope, context, AUDIO_CONTEXT_WORKLET_WORKER_SLOT, worker.into());
    Some(worker)
}

/// 处理渲染线程发回的内部消息；`context` 为所属音频上下文。
pub(in crate::context_bootstrap) fn handle_audio_worklet_message<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, data: v8::Local<'s, v8::Value>) {
    let Ok(message) = v8::Local::<v8::Object>::try_from(data) else { return };
    let kind = object_string_property(scope, message, "kind").unwrap_or_default();
    let name = object_string_property(scope, message, "name").unwrap_or_default();
    match kind.as_str() {
        "processor-registered" => {
            let Some(processors) = web_audio_object_slot(scope, context, AUDIO_CONTEXT_PROCESSORS_SLOT) else { return };
            let Some(parameters) = object_property_as_object(scope, message, "parameters") else { return };
            let _ = map_set_object(scope, processors, &name, parameters);
        }
        "module-loaded" | "module-failed" => {
            let url = object_string_property(scope, message, "url").unwrap_or_default();
            let Some(module_state) = web_audio_object_slot(scope, context, AUDIO_CONTEXT_MODULES_SLOT).and_then(|modules| map_get_object(scope, modules, &url)) else { return };
            if kind == "module-loaded" { return settle_audio_worklet_module(scope, module_state, Ok(())); }
            let text = object_string_property(scope, message, "message").unwrap_or_default();
            let error = match name.as_str() {
                "AbortError" => Some(new_dom_exception_value(scope, &text, "AbortError")),
                "SyntaxError" => v8_string(scope, &text).map(|text| v8::Exception::syntax_error(scope, text)),
                _ => type_error_value(scope, &text),
            };
            let error = error.unwrap_or_else(|| v8::undefined(scope).into());
            settle_audio_worklet_module(scope, module_state, Err(error));
        }
        "processor-constructed" | "processor-error" => {
            let id = object_string_property(scope, message, "id").unwrap_or_default();
            let Some(nodes) = web_audio_map_slot(scope, context, AUDIO_CONTEXT_PENDING_NODES_SLOT) else { return };
            let Some(id) = v8_string(scope, &id) else { return };
            let node = nodes.get(scope, id.into()).and_then(|node| v8::Local::<v8::Object>::try_from(node).ok());
            let _ = nodes.delete(scope, id.into());
            let Some(node) = node.filter(|_| kind == "processor-error") else { return };
            let none = v8::null(scope).into();
            let text = format!("{name} invoking user-supplied constructor failed");
            let Some(event) = crate::context_bootstrap::construct_original_error_event(scope, &text, "", 0, 0, none) else { return };
            crate::context_bootstrap::mark_event_trusted(scope, event);
            if let Some(slot) = crate::context_bootstrap::ensure_simple_event_target_slot(scope, node) {
                // 与 Chrome 相同：监听名为 `processorerror`，事件自身的 `type` 是 `error`。
                dispatch_simple_event_target_event(scope, node, &slot, "processorerror", event);
            }
        }
        _ => {}
    }
}

/// 渲染线程启动失败：以 `message` 拒绝全部未完成的模块。
pub(in crate::context_bootstrap) fn handle_audio_worklet_error<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, message: &str) {
    let error = error_value(scope, message).unwrap_or_else(|| v8::undefined(scope).into());
    for module_state in audio_worklet_module_states(scope, context) {
        settle_audio_worklet_module(scope, module_state, Err(error));
    }
}

/// `AudioWorkletNodeOptions` 中除声道选项外的成员。
struct AudioWorkletNodeOptions<'s> {
    inputs: u32,
    outputs: u32,
    output_channels: Option<Vec<u32>>,
    parameters: Vec<(String, f64)>,
    processor: Option<v8::Local<'s, v8::Value>>,
}

fn audio_worklet_node_options<'s>(scope: &mut v8::PinScope<'s, '_>, options: Option<v8::Local<'s, v8::Object>>) -> Result<AudioWorkletNodeOptions<'s>, webidl::WebIdlError> {
    const DICTIONARY: &str = "AudioWorkletNodeOptions";
    use nodes::option;
    let inputs = option::<webidl::UnsignedLong>(scope, options, DICTIONARY, "numberOfInputs")?.map_or(1, |count| count.0);
    let outputs = option::<webidl::UnsignedLong>(scope, options, DICTIONARY, "numberOfOutputs")?.map_or(1, |count| count.0);
    let output_channels = option::<webidl::Sequence<webidl::UnsignedLong>>(scope, options, DICTIONARY, "outputChannelCount")?.map(|counts| counts.0.into_iter().map(|count| count.0).collect());
    let parameters = option::<webidl::Record<webidl::DomString, webidl::Double>>(scope, options, DICTIONARY, "parameterData")?
        .map(|record| record.0.into_iter().map(|(name, value)| (name.0, value.0)).collect()).unwrap_or_default();
    let processor = option::<v8::Local<'s, v8::Value>>(scope, options, DICTIONARY, "processorOptions")?;
    if processor.is_some_and(|value| !value.is_object()) {
        return Err(webidl::WebIdlError::custom_message("Failed to read the 'processorOptions' property from 'AudioWorkletNodeOptions': The provided value is not of type 'object'."));
    }
    Ok(AudioWorkletNodeOptions { inputs, outputs, output_channels, parameters, processor })
}

fn audio_worklet_node_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "AudioWorkletNode") { return; }
    if args.length() < 2 { throw_type_error(scope, &format!("2 arguments required, but only {} present.", args.length())); return; }
    let context = v8::Local::<v8::Object>::try_from(args.get(0)).ok()
        .and_then(|context| Some((context, web_audio_object_slot(scope, context, AUDIO_CONTEXT_PROCESSORS_SLOT)?)));
    let Some((context, processors)) = context else { throw_type_error(scope, "parameter 1 is not of type 'BaseAudioContext'."); return };
    let Some(name) = args.get(1).to_string(scope).map(|name| name.to_rust_string_lossy(scope)) else { return };
    let parsed = webidl::dictionary_value(args.get(2), "AudioWorkletNodeOptions", webidl::Context::argument("", 3)).and_then(|options| {
        let channels = nodes::channel_options(scope, options)?;
        Ok((channels, audio_worklet_node_options(scope, options)?))
    });
    let (channels, options) = match parsed {
        Ok(parsed) => parsed,
        Err(error) => { webidl::throw_error(scope, &error); return; }
    };
    let fail = |scope: &mut v8::PinScope<'s, '_>, text: &str, name: &str| crate::context_bootstrap::throw_dom_exception_value(scope, &format!("AudioWorkletNode cannot be created: {text}"), name);
    if options.inputs == 0 && options.outputs == 0 { fail(scope, "Number of inputs and number of outputs cannot be both zero.", "NotSupportedError"); return; }
    if let Some(counts) = &options.output_channels {
        if counts.len() != options.outputs as usize {
            fail(scope, &format!("Length of specified 'outputChannelCount' ({}) does not match the given number of outputs ({}).", counts.len(), options.outputs), "IndexSizeError");
            return;
        }
        if let Some(count) = counts.iter().find(|count| !(1..=32).contains(*count)) {
            fail(scope, &format!("The channel count ({count}) must be between 1 and 32."), "NotSupportedError");
            return;
        }
    }
    let Some(descriptors) = map_get_object(scope, processors, &name) else {
        let text = if audio_worklet_has_loaded_module(scope, context) { format!("The node name '{name}' is not defined in AudioWorkletGlobalScope.") }
            else { "AudioWorklet does not have a valid AudioWorkletGlobalScope. Load a script via audioWorklet.addModule() first.".to_owned() };
        fail(scope, &text, "InvalidStateError");
        return;
    };
    let Some((port1, port2)) = new_message_channel_ports(scope) else { return };
    let node = args.this();
    AudioWorkletNodeObjectDeclaration::new(port1)
        .initialize(scope, node)
        .expect("AudioWorkletNode declaration should initialize object");
    graph::initialize_node(scope, node, context);
    graph::set_ports(scope, node, Some(options.inputs), Some(options.outputs));
    if nodes::apply_channel_options(scope, node, channels).is_none() { return; }
    let Some(parameters) = audio_worklet_parameters(scope, context, descriptors, &options.parameters) else { return };
    set_private_value(scope, node, AUDIO_WORKLET_NODE_PARAMETERS_SLOT, parameters.into());
    rv.set(node.into());
    if let Some(worker) = web_audio_object_slot(scope, context, AUDIO_CONTEXT_WORKLET_WORKER_SLOT) {
        start_audio_worklet_processor(scope, context, worker, node, &name, &options, port2);
    }
}

/// 通知渲染线程创建处理器；`options` 无法克隆时留下 `DataCloneError`。
fn start_audio_worklet_processor<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, worker: v8::Local<'s, v8::Object>, node: v8::Local<'s, v8::Object>, name: &str, options: &AudioWorkletNodeOptions<'s>, port: v8::Local<'s, v8::Object>) {
    // 成员顺序与 Chrome 传给处理器构造函数的对象相同；未给出的成员不出现。
    let payload = v8::Object::new(scope);
    let set = |scope: &mut v8::PinScope<'s, '_>, name: &'static str, value: v8::Local<'s, v8::Value>| { let _ = payload.create_data_property(scope, v8str(scope, name).into(), value); };
    let inputs = v8::Integer::new_from_unsigned(scope, options.inputs).into();
    set(scope, "numberOfInputs", inputs);
    let outputs = v8::Integer::new_from_unsigned(scope, options.outputs).into();
    set(scope, "numberOfOutputs", outputs);
    if let Some(counts) = &options.output_channels {
        let counts: Vec<v8::Local<'s, v8::Value>> = counts.iter().map(|count| v8::Integer::new_from_unsigned(scope, *count).into()).collect();
        let counts = v8::Array::new_with_elements(scope, &counts).into();
        set(scope, "outputChannelCount", counts);
    }
    let data = v8::Object::new(scope);
    for (name, value) in &options.parameters {
        let Some(name) = v8_string(scope, name) else { continue };
        let value = v8::Number::new(scope, *value).into();
        let _ = data.create_data_property(scope, name.into(), value);
    }
    set(scope, "parameterData", data.into());
    if let Some(processor) = options.processor { set(scope, "processorOptions", processor); }

    let nodes = web_audio_map_slot(scope, context, AUDIO_CONTEXT_PENDING_NODES_SLOT).unwrap_or_else(|| {
        let nodes = v8::Map::new(scope);
        set_private_value(scope, context, AUDIO_CONTEXT_PENDING_NODES_SLOT, nodes.into());
        nodes
    });
    let id = web_audio_number_slot(scope, context, AUDIO_CONTEXT_NEXT_NODE_SLOT).unwrap_or(1.0);
    set_web_audio_number_slot(scope, context, AUDIO_CONTEXT_NEXT_NODE_SLOT, id + 1.0);
    let (Some(id), Some(name)) = (v8_string(scope, &id.to_string()), v8_string(scope, name)) else { return };
    let message = audio_worklet_message(scope, "construct", &[("name", name.into()), ("id", id.into()), ("options", payload.into())]);
    let transfer = v8::Array::new_with_elements(scope, &[port.into()]);
    // 处理器创建有结果之前保持节点存活，以便派发 `processorerror`。
    let _ = nodes.set(scope, id.into(), node.into());
    if crate::util::call_native_callback(scope, crate::context_bootstrap::worker_host::worker_post_message_callback, worker, &[message, transfer.into()]).is_none() {
        let _ = nodes.delete(scope, id.into());
    }
}

/// 按处理器登记的参数描述建 `AudioParamMap`；`given` 为 `parameterData` 的初始值。
fn audio_worklet_parameters<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, descriptors: v8::Local<'s, v8::Object>, given: &[(String, f64)]) -> Option<v8::Local<'s, v8::Object>> {
    let descriptors = v8::Local::<v8::Array>::try_from(descriptors).ok()?;
    let mut entries = Vec::with_capacity(descriptors.length() as usize);
    for index in 0..descriptors.length() {
        let item = v8::Local::<v8::Array>::try_from(descriptors.get_index(scope, index)?).ok()?;
        let name = item.get_index(scope, 0)?.to_string(scope)?;
        let [default, min, max] = [1, 2, 3].map(|index| item.get_index(scope, index).and_then(|value| value.number_value(scope)).unwrap_or(0.0));
        let param = audio_param(scope, default, min, max);
        audio_param::attach(scope, param, context, None);
        if item.get_index(scope, 4)?.is_true() { audio_param::set_k_rate(scope, param); }
        let text = name.to_rust_string_lossy(scope);
        if let Some((_, value)) = given.iter().find(|(given, _)| *given == text) { audio_param::set_value(scope, param, *value); }
        entries.push((name, param.into()));
    }
    crate::context_bootstrap::readonly_maplike::new_maplike(scope, "AudioParamMap", &entries)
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
    audio_worklet_module_states(scope, context).into_iter().any(|module| audio_worklet_module_bool_slot(scope, module, AUDIO_WORKLET_MODULE_LOADED_SLOT))
}

/// 上下文登记过的全部模块状态，按加载顺序。
fn audio_worklet_module_states<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>) -> Vec<v8::Local<'s, v8::Object>> {
    let Some(entries) = web_audio_map_slot(scope, context, AUDIO_CONTEXT_MODULES_SLOT).map(|modules| modules.as_array(scope)) else { return Vec::new() };
    (0..entries.length()).skip(1).step_by(2).filter_map(|index| entries.get_index(scope, index).and_then(|module| v8::Local::<v8::Object>::try_from(module).ok())).collect()
}

fn web_audio_map_slot<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, slot: &'static str) -> Option<v8::Local<'s, v8::Map>> {
    get_private_value(scope, object, slot).and_then(|value| v8::Local::<v8::Map>::try_from(value).ok())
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

/// 建承载 `AudioWorkletGlobalScope` 的线程；启动脚本为空，模块由后续 `load` 消息加载。
fn create_audio_worklet_worker<'s>(scope: &mut v8::PinScope<'s, '_>, sample_rate: f64, credentials: &'static str) -> Option<v8::Local<'s, v8::Object>> {
    let blob_constructor = crate::context_bootstrap::native_interface_constructor(scope, "Blob")?;
    let parts = v8::Array::new(scope, 0);
    let options = AudioWorkletBlobOptionsDeclaration::new("text/javascript").bind(scope).expect("AudioWorklet Blob options declaration should bind");
    let blob = blob_constructor.new_instance(scope, &[parts.into(), options.into()])?;
    // 直接操作 Blob 存储，页面改写 URL.createObjectURL 看不到这次内部调用。
    let storage_key = crate::context_bootstrap::url_form::current_object_url_storage_key(scope)?;
    let object_url = crate::blob::create_object_url_for_object(scope, blob, storage_key.clone())?;
    let script_url = v8_string(scope, &object_url)?;
    let options = AudioWorkletWorkerOptionsDeclaration::new("module", credentials).bind(scope).expect("AudioWorklet Worker options declaration should bind");
    let sample_rate = v8::Number::new(scope, sample_rate);
    set_private_value(scope, options, crate::context_bootstrap::worker_host::WORKER_OPTIONS_AUDIO_WORKLET_SLOT, sample_rate.into());
    let worker = crate::context_bootstrap::native_interface_constructor(scope, "Worker")?.new_instance(scope, &[script_url.into(), options.into()]);
    crate::blob::revoke_object_url(scope, &object_url, storage_key);
    worker
}

fn new_message_channel_ports<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<(v8::Local<'s, v8::Object>, v8::Local<'s, v8::Object>)> {
    let constructor = crate::context_bootstrap::native_interface_constructor(scope, "MessageChannel")?;
    let channel = constructor.new_instance(scope, &[])?;
    let port1 = v8::Local::<v8::Object>::try_from(get_private_value(scope, channel, MESSAGE_CHANNEL_PORT1_SLOT)?).ok()?;
    let port2 = v8::Local::<v8::Object>::try_from(get_private_value(scope, channel, MESSAGE_CHANNEL_PORT2_SLOT)?).ok()?;
    Some((port1, port2))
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

