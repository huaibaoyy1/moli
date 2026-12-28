//! `AudioWorkletGlobalScope`：渲染线程的全局对象、`AudioWorkletProcessor` 与 `registerProcessor`。
//!
//! 线程沿用专用 Worker 的运行循环，但全局对象是独立接口：不继承 `EventTarget`，没有
//! `self`、定时器与网络接口。与页面之间用内部消息通信，不派发网页可见的事件。
//!
//! shortcut: 没有真实的音频渲染，`process()` 不会被调用，`currentFrame` 恒为 0；需要渲染输出时再驱动处理器。

use std::pin::pin;

use super::bootstrap::PreparedWorkerGlobalScopeTemplates;
use super::*;

/// 音频线程的启动参数。
#[derive(Clone)]
pub(in crate::worker) struct AudioWorkletThread {
    pub(in crate::worker) sample_rate: f64,
    /// 创建它的文档地址，用作模块请求的 `Referer`。
    pub(in crate::worker) document_url: Option<Url>,
}

/// 已登记的处理器构造函数，键为名称。
const PROCESSORS: &str = "__moliAudioWorkletProcessors";
/// 正在创建的处理器将得到的端口；只在构造期间存在。
const PENDING_PORT: &str = "__moliAudioWorkletPendingPort";
/// 创建成功的处理器，渲染线程持有它们直到上下文关闭。
const LIVE_PROCESSORS: &str = "__moliAudioWorkletLiveProcessors";
const PROCESSOR_PORT: &str = "__moliAudioWorkletProcessorPort";
const FLOAT_MAX: f32 = f32::MAX;

/// 内建名字之后的全局成员及其顺序，取自 Chrome 156；不在内建名字和此表中的一律移除。
const OWN_ORDER: &[&str] = &[
    "console", "QuotaExceededError", "WritableStreamDefaultWriter", "WritableStreamDefaultController", "WritableStream", "WorkletGlobalScope",
    "UserActivation", "TransformStreamDefaultController", "TransformStream", "ReadableStreamDefaultReader", "ReadableStreamDefaultController",
    "ReadableStreamBYOBRequest", "ReadableStreamBYOBReader", "ReadableStream", "ReadableByteStreamController", "MessagePort", "MessageEvent",
    "EventTarget", "Event", "CountQueuingStrategy", "ByteLengthQueuingStrategy", "AudioWorkletProcessor", "AudioWorkletGlobalScope",
    "currentFrame", "currentTime", "sampleRate", "registerProcessor", "Temporal", "WebAssembly", "renderQuantumSize",
];

#[derive(Default, WebApiObject)]
#[webapi(plain, enumerable, receiver = web_api_interfaces::AudioWorkletGlobalScope::is_instance)]
struct AudioWorkletGlobalValuesDeclaration {
    #[webapi(accessor_property, getter = global_value_getter, data = v8str(scope, "currentFrame"))]
    current_frame: (),
    #[webapi(accessor_property, getter = global_value_getter, data = v8str(scope, "currentTime"))]
    current_time: (),
    #[webapi(accessor_property, getter = global_value_getter, data = v8str(scope, "sampleRate"))]
    sample_rate: (),
    #[webapi(accessor_property, getter = global_value_getter, data = v8str(scope, "renderQuantumSize"))]
    render_quantum_size: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AudioWorkletProcessor, receiver, enumerable)]
struct AudioWorkletProcessorPrototypeDeclaration {
    #[webapi(accessor_property, getter = processor_port_getter)]
    port: (),
}

/// 当前全局是否为 `AudioWorkletGlobalScope`。
pub(in crate::worker) fn is_audio_worklet(scope: &mut v8::PinScope<'_, '_>) -> bool {
    get_worker_state(scope).is_some_and(|state| state.borrow().audio_worklet.is_some())
}

/// 安装 `AudioWorkletGlobalScope`；状态私有槽须已写入 `global`。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    secure_context: bool,
    cross_origin_isolated: bool,
    templates: Option<&PreparedWorkerGlobalScopeTemplates>,
) -> Result<()> {
    let mut kept = own_names(scope, global);
    // V8 在未隔离时仍带着它，Chrome 的 worklet 里没有。
    if !cross_origin_isolated { kept.remove("SharedArrayBuffer"); }
    web_api_interfaces::initialize(scope, global, "AudioWorkletGlobalScope")?;
    let templates = templates.ok_or_else(|| anyhow!("audio worklet templates were not prepared before context creation"))?;
    let worklet = v8::Local::new(scope, &templates.worker).get_function(scope).ok_or_else(|| anyhow!("failed to instantiate WorkletGlobalScope"))?;
    let audio = v8::Local::new(scope, &templates.specific_worker).get_function(scope).ok_or_else(|| anyhow!("failed to instantiate AudioWorkletGlobalScope"))?;
    let _ = audio.set_prototype(scope, worklet.into());
    let processor = processor_constructor(scope)?;
    for (name, constructor) in [("WorkletGlobalScope", worklet), ("AudioWorkletGlobalScope", audio), ("AudioWorkletProcessor", processor)] {
        let prototype = constructor_prototype(scope, constructor, name)?;
        set_worker_to_string_tag(scope, prototype, name);
        let _ = global.define_own_property(scope, v8str(scope, name).into(), constructor.into(), v8::PropertyAttribute::DONT_ENUM);
    }

    let realm_kind = crate::context_bootstrap::exposed_interfaces::RealmKind::DedicatedWorker;
    crate::context_bootstrap::install_worker_lazy_exposed_interfaces(scope, global, realm_kind, secure_context)?;
    let has_policy = get_worker_state(scope).is_some_and(|state| {
        let state = state.borrow();
        !state.content_security_policies.is_empty() || !state.content_security_report_only_policies.is_empty()
    });
    if has_policy { scope.get_current_context().set_allow_generation_from_strings(false); }
    crate::context_bootstrap::install_webassembly_runtime_state(scope, global)?;
    install_console(scope, global)?;
    AudioWorkletGlobalValuesDeclaration::default().initialize(scope, global)?;
    let register = moli_webapi_declare::__private::build_contextual_function(scope, v8::MapFnTo::map_fn_to(register_processor_callback), 2, None, "AudioWorkletGlobalScope", "registerProcessor", 2)
        .ok_or_else(|| anyhow!("failed to build registerProcessor"))?;
    let _ = global.define_own_property(scope, v8str(scope, "registerProcessor").into(), register.into(), v8::PropertyAttribute::NONE);
    // 内部仍会用到 DOMException 等接口，先登记固有对象再移除全局名字。
    crate::context_bootstrap::exposed_interfaces::capture_eager_intrinsic_interfaces(scope, global, realm_kind)?;

    for name in own_names(scope, global) {
        if kept.contains(&name) || OWN_ORDER.contains(&name.as_str()) { continue; }
        if let Some(key) = v8_string(scope, &name) { let _ = global.delete(scope, key.into()); }
    }
    for name in OWN_ORDER {
        crate::util::move_own_property(scope, global, global, v8str(scope, name).into());
    }
    let (processors, live) = (v8::Map::new(scope), v8::Map::new(scope));
    set_private_value(scope, global, PROCESSORS, processors.into());
    set_private_value(scope, global, LIVE_PROCESSORS, live.into());
    Ok(())
}

/// 对象自有的字符串键，含不可枚举的。
fn own_names<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> HashSet<String> {
    let options = v8::GetPropertyNamesArgs {
        mode: v8::KeyCollectionMode::OwnOnly,
        property_filter: v8::PropertyFilter::SKIP_SYMBOLS,
        index_filter: v8::IndexFilter::SkipIndices,
        key_conversion: v8::KeyConversionMode::ConvertToString,
    };
    let Some(names) = object.get_own_property_names(scope, options) else { return HashSet::new() };
    (0..names.length()).filter_map(|index| Some(names.get_index(scope, index)?.to_rust_string_lossy(scope))).collect()
}

fn processor_constructor<'s>(scope: &mut v8::PinScope<'s, '_>) -> Result<v8::Local<'s, v8::Function>> {
    let template = v8::FunctionTemplate::builder(processor_constructor_callback).length(0).build(scope);
    template.set_class_name(v8str(scope, "AudioWorkletProcessor"));
    template.read_only_prototype();
    let prototype = template.prototype_template(scope);
    AudioWorkletProcessorPrototypeDeclaration::initialize_prototype_template(scope, prototype);
    template.get_function(scope).ok_or_else(|| anyhow!("failed to instantiate AudioWorkletProcessor"))
}

/// 每个待建处理器只有一个端口：脚本自行 `new` 或在构造函数里再次创建时没有可用端口，按 Chrome 抛错。
fn processor_constructor_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "AudioWorkletProcessor") { return; }
    let global = scope.get_current_context().global(scope);
    let port = get_private_value(scope, global, PENDING_PORT).filter(|port| port.is_object());
    let Some(port) = port else {
        throw_type_error(scope, "Failed to construct 'AudioWorkletProcessor': Illegal invocation of AudioWorkletProcessor constructor.");
        return;
    };
    let undefined = v8::undefined(scope).into();
    set_private_value(scope, global, PENDING_PORT, undefined);
    let processor = args.this();
    if web_api_interfaces::initialize(scope, processor, "AudioWorkletProcessor").is_err() { return; }
    set_private_value(scope, processor, PROCESSOR_PORT, port);
    rv.set(processor.into());
}

fn processor_port_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if let Some(port) = get_private_value(scope, args.this(), PROCESSOR_PORT) { rv.set(port); }
}

fn global_value_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let value = match args.data().to_rust_string_lossy(scope).as_str() {
        "sampleRate" => get_worker_state(scope).and_then(|state| state.borrow().audio_worklet.as_ref().map(|thread| thread.sample_rate)).unwrap_or(0.0),
        "renderQuantumSize" => 128.0,
        _ => 0.0,
    };
    rv.set(v8::Number::new(scope, value).into());
}

/// `AudioParamDescriptor` 转换后的值。
struct ParameterDescriptor {
    name: String,
    default: f32,
    min: f32,
    max: f32,
    k_rate: bool,
}

/// `registerProcessor(name, processorCtor)`；校验顺序与 Chrome 相同，登记后把参数描述发给页面。
fn register_processor_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    use crate::context_bootstrap::throw_dom_exception_value;
    let global = scope.get_current_context().global(scope);
    if !web_api_interfaces::AudioWorkletGlobalScope::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if args.length() < 2 { moli_webapi_declare::__private::throw_missing_arguments(scope, 2, args.length()); return; }
    let Some(key) = args.get(0).to_string(scope) else { return };
    let name = key.to_rust_string_lossy(scope);
    let constructor = v8::Local::<v8::Object>::try_from(args.get(1)).ok().filter(|constructor| constructor.is_callable());
    let Some(constructor) = constructor else { throw_type_error(scope, "parameter 2 is not of type 'Function'."); return };
    if name.is_empty() { throw_dom_exception_value(scope, "The processor name cannot be empty.", "NotSupportedError"); return; }
    let Some(processors) = private_map(scope, global, PROCESSORS) else { return };
    if processors.has(scope, key.into()) == Some(true) {
        throw_dom_exception_value(scope, &format!("An AudioWorkletProcessor with name:\"{name}\" is already registered."), "NotSupportedError");
        return;
    }
    if !constructor.is_constructor() {
        throw_type_error(scope, &format!("The provided class definition of \"{name}\" AudioWorkletProcessor is not a constructor."));
        return;
    }
    let Some(prototype) = constructor.get(scope, v8str(scope, "prototype").into()) else { return };
    if !prototype.is_object() { throw_type_error(scope, "constructor prototype is not an object"); return; }
    let Some(descriptors) = constructor.get(scope, v8str(scope, "parameterDescriptors").into()) else { return };
    let descriptors = match parameter_descriptors(scope, descriptors) {
        Ok(descriptors) => descriptors,
        Err(error) => { webidl::throw_error(scope, &error); return; }
    };
    for (index, descriptor) in descriptors.iter().enumerate() {
        let ParameterDescriptor { name: parameter, default, min, max, .. } = descriptor;
        if descriptors[..index].iter().any(|earlier| earlier.name == *parameter) {
            throw_dom_exception_value(scope, &format!("Found a duplicate name \"{parameter}\" in parameterDescriptors() from the AudioWorkletProcessor definition of \"{name}\"."), "NotSupportedError");
            return;
        }
        if default < min || default > max {
            let [default, min, max] = [default, min, max].map(|value| short_number(f64::from(*value)));
            throw_dom_exception_value(scope, &format!("The default value, {default}, in \"{parameter}\" parameterDescriptors() from the AudioWorkletProcessor is out of the range [{min}, {max}]."), "InvalidStateError");
            return;
        }
    }
    // 转换参数描述会执行脚本，可能已登记同名处理器；后登记的覆盖先登记的。
    let _ = processors.set(scope, key.into(), constructor.into());
    let mut rows = Vec::with_capacity(descriptors.len());
    for descriptor in &descriptors {
        let Some(name) = v8_string(scope, &descriptor.name) else { return };
        let [default, min, max] = [descriptor.default, descriptor.min, descriptor.max].map(|value| v8::Number::new(scope, f64::from(value)).into());
        let k_rate = v8::Boolean::new(scope, descriptor.k_rate).into();
        rows.push(v8::Array::new_with_elements(scope, &[name.into(), default, min, max, k_rate]).into());
    }
    let parameters = v8::Array::new_with_elements(scope, &rows);
    post(scope, "processor-registered", &name, &[("parameters", parameters.into())]);
}

fn parameter_descriptors<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Result<Vec<ParameterDescriptor>, webidl::WebIdlError> {
    const DICTIONARY: &str = "AudioParamDescriptor";
    if value.is_undefined() { return Ok(Vec::new()); }
    let items = webidl::convert::<webidl::Sequence<v8::Local<'s, v8::Value>>>(scope, value, webidl::Context::argument("", 0))?;
    let mut descriptors = Vec::with_capacity(items.0.len());
    for item in items.0 {
        let item = webidl::dictionary_value(item, DICTIONARY, webidl::Context::argument("", 0))?;
        let member = |scope: &mut v8::PinScope<'s, '_>, name: &'static str| -> Result<Option<v8::Local<'s, v8::Value>>, webidl::WebIdlError> {
            let Some(item) = item else { return Ok(None) };
            let value = item.get(scope, v8str(scope, name).into()).ok_or_else(|| webidl::WebIdlError::pending_exception(webidl::Context::member(DICTIONARY, name)))?;
            Ok((!value.is_undefined()).then_some(value))
        };
        let k_rate = match member(scope, "automationRate")? {
            None => false,
            Some(rate) => match webidl::convert::<webidl::DomString>(scope, rate, webidl::Context::member(DICTIONARY, "automationRate"))?.0 {
                rate if rate == "a-rate" => false,
                rate if rate == "k-rate" => true,
                value => return Err(webidl::WebIdlError::new(webidl::Context::member(DICTIONARY, "automationRate"), webidl::WebIdlErrorKind::InvalidEnum { kind: "AutomationRate", value })),
            },
        };
        let number = |scope: &mut v8::PinScope<'s, '_>, name: &'static str, default: f32| -> Result<f32, webidl::WebIdlError> {
            match member(scope, name)? {
                None => Ok(default),
                Some(value) => Ok(webidl::convert::<webidl::Float>(scope, value, webidl::Context::member(DICTIONARY, name))?.0),
            }
        };
        let default = number(scope, "defaultValue", 0.0)?;
        let max = number(scope, "maxValue", FLOAT_MAX)?;
        let min = number(scope, "minValue", -FLOAT_MAX)?;
        let context = webidl::Context::member(DICTIONARY, "name");
        let name = member(scope, "name")?.ok_or_else(|| webidl::WebIdlError::new(context, webidl::WebIdlErrorKind::MissingRequired))?;
        let name = webidl::convert::<webidl::DomString>(scope, name, context)?.0;
        descriptors.push(ParameterDescriptor { name, default, min, max, k_rate });
    }
    Ok(descriptors)
}

/// 按 C 的 `%g`（6 位有效数字）格式化，与 Chrome 报错里的数字写法相同。
fn short_number(value: f64) -> String {
    if value == 0.0 || !value.is_finite() { return value.to_string(); }
    let scientific = format!("{value:.5e}");
    let Some((digits, exponent)) = scientific.split_once('e') else { return scientific };
    let trim = |text: &str| if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_owned() } else { text.to_owned() };
    let exponent: i32 = exponent.parse().unwrap_or(0);
    if (-4..6).contains(&exponent) { return trim(&format!("{value:.*}", (5 - exponent) as usize)); }
    format!("{}e{}{:02}", trim(digits), if exponent < 0 { '-' } else { '+' }, exponent.abs())
}

fn private_map<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, slot: &str) -> Option<v8::Local<'s, v8::Map>> {
    get_private_value(scope, object, slot).and_then(|value| v8::Local::<v8::Map>::try_from(value).ok())
}

/// 向页面侧发送内部消息；`name` 为处理器名或错误类型，总会写入，接收方不会读到原型上的同名成员。
fn post<'s>(scope: &mut v8::PinScope<'s, '_>, kind: &'static str, name: &str, members: &[(&'static str, v8::Local<'s, v8::Value>)]) {
    let Some(name) = v8_string(scope, name) else { return };
    let message = moli_v8_util::new_null_prototype_object(scope);
    let _ = message.create_data_property(scope, v8str(scope, "kind").into(), v8str(scope, kind).into());
    let _ = message.create_data_property(scope, v8str(scope, "name").into(), name.into());
    for (name, value) in members {
        let _ = message.create_data_property(scope, v8str(scope, name).into(), *value);
    }
    let payload = crate::context_bootstrap::structured_serialize_value_for_post_message(scope, message.into(), None, "AudioWorkletGlobalScope");
    if let (Some(payload), Some(state)) = (payload, get_worker_state(scope)) { messaging::post_to_parent(&state, payload); }
}

/// 上报模块加载结果；失败时为错误类型名与正文。
pub(in crate::worker) fn report_module(scope: &mut v8::PinScope<'_, '_>, url: &str, result: Result<(), (&str, &str)>) {
    let Some(url) = v8_string(scope, url) else { return };
    match result {
        Ok(()) => post(scope, "module-loaded", "", &[("url", url.into())]),
        Err((name, message)) => {
            let Some(message) = v8_string(scope, message) else { return };
            post(scope, "module-failed", name, &[("url", url.into()), ("message", message.into())]);
        }
    }
}

/// 处理页面侧发来的内部消息：加载模块，或创建处理器。
pub(in crate::worker) fn handle_message<'s>(scope: &mut v8::PinScope<'s, '_>, data: v8::Local<'s, v8::Value>, ports: v8::Local<'s, v8::Array>) {
    let Ok(message) = v8::Local::<v8::Object>::try_from(data) else { return };
    // 只读取发送方必定写入的自有成员。
    let text = |scope: &mut v8::PinScope<'s, '_>, name: &'static str| message.get(scope, v8str(scope, name).into()).map(|value| value.to_rust_string_lossy(scope)).unwrap_or_default();
    if text(scope, "kind") == "load" {
        let url = text(scope, "url");
        crate::worker::module_runtime::queue_audio_worklet_module(scope, url);
        return;
    }
    let (name, id) = (text(scope, "name"), text(scope, "id"));
    let Some(options) = message.get(scope, v8str(scope, "options").into()) else { return };
    let Some(port) = ports.get_index(scope, 0) else { return };
    let constructed = construct_processor(scope, &name, &id, port, options).is_some();
    let Some(id) = v8_string(scope, &id) else { return };
    post(scope, if constructed { "processor-constructed" } else { "processor-error" }, &name, &[("id", id.into())]);
}

/// 用登记的构造函数创建处理器；抛错或结果不是 `AudioWorkletProcessor` 时返回 None。
fn construct_processor<'s>(scope: &mut v8::PinScope<'s, '_>, name: &str, id: &str, port: v8::Local<'s, v8::Value>, options: v8::Local<'s, v8::Value>) -> Option<()> {
    let global = scope.get_current_context().global(scope);
    let (key, id) = (v8_string(scope, name)?, v8_string(scope, id)?);
    let constructor = private_map(scope, global, PROCESSORS)?.get(scope, key.into())?;
    let constructor = v8::Local::<v8::Function>::try_from(constructor).ok()?;
    set_private_value(scope, global, PENDING_PORT, port);
    let processor = {
        let guard = pin!(v8::TryCatch::new(scope));
        let scope = &mut guard.init();
        constructor.new_instance(scope, &[options])
    };
    let undefined = v8::undefined(scope).into();
    set_private_value(scope, global, PENDING_PORT, undefined);
    let processor = processor.filter(|processor| web_api_interfaces::AudioWorkletProcessor::is_instance(scope, *processor))?;
    private_map(scope, global, LIVE_PROCESSORS)?.set(scope, id.into(), processor.into())?;
    Some(())
}

#[cfg(test)]
mod tests {
    use super::short_number;

    #[test]
    fn short_number_matches_printf_g() {
        for (value, text) in [(5.0, "5"), (0.0, "0"), (-3.4028234663852886e38, "-3.40282e+38"), (0.25, "0.25"), (1234567.0, "1.23457e+06"), (0.00001, "1e-05"), (123456.0, "123456")] {
            assert_eq!(short_number(value), text);
        }
    }
}
