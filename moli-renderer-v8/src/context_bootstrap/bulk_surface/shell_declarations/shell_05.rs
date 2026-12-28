use crate::web_api_interfaces;
use moli_webapi_declare::{WebApiFunctionTemplate, v8};

/// Chrome 156 支持的 WGSL 语言特性，按其迭代顺序排列。
const WGSL_LANGUAGE_FEATURES: [&str; 13] = [
    "packed_4x8_integer_dot_product", "subgroup_uniformity", "immediate_address_space", "subgroup_id", "linear_indexing",
    "readonly_and_readwrite_storage_textures", "swizzle_assignment", "unrestricted_pointer_parameters", "buffer_view",
    "pointer_composite_access", "texture_and_sampler_let", "texture_formats_tier1", "uniform_buffer_standard_layout",
];
const WGSL_FEATURES_SLOT: &str = "__moliWgslLanguageFeatures";
const WGSL_FEATURE_SET_SLOT: &str = "__moliWgslLanguageFeatureSet";

/// `navigator.gpu.wgslLanguageFeatures`：同一个 `GPU` 对象始终返回同一实例。
pub(super) fn wgsl_language_features<'s>(scope: &mut v8::PinScope<'s, '_>, gpu: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    if let Some(features) = crate::util::get_private_object(scope, gpu, WGSL_FEATURES_SLOT) { return Some(features); }
    let features = crate::context_bootstrap::constructors::data_objects::new_interface_object(scope, "WGSLLanguageFeatures")?;
    let set = v8::Set::new(scope);
    for name in WGSL_LANGUAGE_FEATURES {
        let name = crate::util::v8str(scope, name).into();
        set.add(scope, name)?;
    }
    crate::util::set_private_value(scope, features, WGSL_FEATURE_SET_SLOT, set.into());
    crate::util::set_private_value(scope, gpu, WGSL_FEATURES_SLOT, features.into());
    Some(features)
}

/// `WGSLLanguageFeatures` 的全部成员；`data` 为成员名。
fn wgsl_features_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    use crate::webidl_iterator::{SetlikeWebIdlIteratorKind, SetlikeWebIdlIteratorMethod, call_setlike_webidl_for_each, new_setlike_webidl_iterator};
    let set = web_api_interfaces::WGSLLanguageFeatures::is_instance(scope, args.this())
        .then(|| crate::util::get_private_value(scope, args.this(), WGSL_FEATURE_SET_SLOT))
        .flatten()
        .and_then(|set| v8::Local::<v8::Set>::try_from(set).ok());
    let Some(set) = set else {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return;
    };
    let method = match args.data().to_rust_string_lossy(scope).as_str() {
        "size" => return rv.set_uint32(set.size() as u32),
        "has" => {
            let Some(name) = args.get(0).to_string(scope) else { return };
            return rv.set_bool(set.has(scope, name.into()).unwrap_or(false));
        }
        "forEach" => {
            if let Some(result) = call_setlike_webidl_for_each(scope, set, args.this(), args.get(0), args.get(1), "WGSLLanguageFeatures forEach") { rv.set(result); }
            return;
        }
        "entries" => SetlikeWebIdlIteratorMethod::Entries,
        "keys" => SetlikeWebIdlIteratorMethod::Keys,
        _ => SetlikeWebIdlIteratorMethod::Values,
    };
    if let Some(iterator) = new_setlike_webidl_iterator(scope, set, SetlikeWebIdlIteratorKind::WgslLanguageFeatures, method) { rv.set(iterator.into()); }
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SpeechGrammarList)]
struct SpeechGrammarListSurfaceDeclaration {
    #[webapi(accessor_property, name = "length", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SpeechGrammarList"), enumerable)]
    length: (),
    #[webapi(method, name = "addFromString", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SpeechGrammarList"), enumerable)]
    add_from_string: (),
    #[webapi(method, name = "addFromUri", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SpeechGrammarList"), enumerable)]
    add_from_uri: (),
    #[webapi(method, name = "item", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SpeechGrammarList"), enumerable)]
    item: (),
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoValues, symbol = "iterator")]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SpeechRecognition)]
struct SpeechRecognitionSurfaceDeclaration {
    #[webapi(accessor_property, name = "grammars", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    grammars: (),
    #[webapi(accessor_property, name = "lang", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    lang: (),
    #[webapi(accessor_property, name = "continuous", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    continuous: (),
    #[webapi(accessor_property, name = "interimResults", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    interim_results: (),
    #[webapi(accessor_property, name = "maxAlternatives", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    max_alternatives: (),
    #[webapi(accessor_property, name = "onaudiostart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    onaudiostart: (),
    #[webapi(accessor_property, name = "onsoundstart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    onsoundstart: (),
    #[webapi(accessor_property, name = "onspeechstart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    onspeechstart: (),
    #[webapi(accessor_property, name = "onspeechend", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    onspeechend: (),
    #[webapi(accessor_property, name = "onsoundend", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    onsoundend: (),
    #[webapi(accessor_property, name = "onaudioend", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    onaudioend: (),
    #[webapi(accessor_property, name = "onresult", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    onresult: (),
    #[webapi(accessor_property, name = "onnomatch", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    onnomatch: (),
    #[webapi(accessor_property, name = "onerror", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    onerror: (),
    #[webapi(accessor_property, name = "onstart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    onstart: (),
    #[webapi(accessor_property, name = "onend", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    onend: (),
    #[webapi(method, name = "abort", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    abort: (),
    #[webapi(method, name = "start", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    start: (),
    #[webapi(method, name = "stop", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    stop: (),
    #[webapi(accessor_property, name = "unspokenPunctuation", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    unspoken_punctuation: (),
    #[webapi(accessor_property, name = "quality", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    quality: (),
    #[webapi(accessor_property, name = "processLocally", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    process_locally: (),
    #[webapi(accessor_property, name = "phrases", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "SpeechRecognition"), enumerable)]
    phrases: (),
    #[webapi(static_method, name = "available", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "SpeechRecognition::available"), enumerable, returns_promise)]
    available: (),
    #[webapi(static_method, name = "install", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "SpeechRecognition::install"), enumerable, returns_promise)]
    install: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SpeechRecognitionErrorEvent)]
struct SpeechRecognitionErrorEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "error", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SpeechRecognitionErrorEvent"), enumerable)]
    error: (),
    #[webapi(accessor_property, name = "message", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SpeechRecognitionErrorEvent"), enumerable)]
    message: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SpeechRecognitionEvent)]
struct SpeechRecognitionEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "resultIndex", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SpeechRecognitionEvent"), enumerable)]
    result_index: (),
    #[webapi(accessor_property, name = "results", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SpeechRecognitionEvent"), enumerable)]
    results: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SpeechRecognitionPhrase)]
struct SpeechRecognitionPhraseSurfaceDeclaration {
    #[webapi(accessor_property, name = "phrase", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SpeechRecognitionPhrase"), enumerable)]
    phrase: (),
    #[webapi(accessor_property, name = "boost", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SpeechRecognitionPhrase"), enumerable)]
    boost: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SpeechSynthesisErrorEvent)]
struct SpeechSynthesisErrorEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "error", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SpeechSynthesisErrorEvent"), enumerable)]
    error: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SpeechSynthesisEvent)]
struct SpeechSynthesisEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "utterance", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SpeechSynthesisEvent"), enumerable)]
    utterance: (),
    #[webapi(accessor_property, name = "charIndex", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SpeechSynthesisEvent"), enumerable)]
    char_index: (),
    #[webapi(accessor_property, name = "charLength", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SpeechSynthesisEvent"), enumerable)]
    char_length: (),
    #[webapi(accessor_property, name = "elapsedTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SpeechSynthesisEvent"), enumerable)]
    elapsed_time: (),
    #[webapi(accessor_property, name = "name", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "SpeechSynthesisEvent"), enumerable)]
    name: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::StereoPannerNode)]
struct StereoPannerNodeSurfaceDeclaration {
    #[webapi(accessor_property, name = "pan", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "StereoPannerNode"), enumerable)]
    pan: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Subscriber)]
struct SubscriberSurfaceDeclaration {
    #[webapi(accessor_property, name = "active", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Subscriber"), enumerable)]
    active: (),
    #[webapi(accessor_property, name = "signal", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Subscriber"), enumerable)]
    signal: (),
    #[webapi(method, name = "addTeardown", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Subscriber"), enumerable)]
    add_teardown: (),
    #[webapi(method, name = "complete", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Subscriber"), enumerable)]
    complete: (),
    #[webapi(method, name = "error", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Subscriber"), enumerable)]
    error: (),
    #[webapi(method, name = "next", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Subscriber"), enumerable)]
    next: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Summarizer)]
struct SummarizerSurfaceDeclaration {
    #[webapi(accessor_property, name = "sharedContext", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Summarizer"), enumerable)]
    shared_context: (),
    #[webapi(accessor_property, name = "type", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Summarizer"), enumerable)]
    type_: (),
    #[webapi(accessor_property, name = "format", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Summarizer"), enumerable)]
    format: (),
    #[webapi(accessor_property, name = "length", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Summarizer"), enumerable)]
    length: (),
    #[webapi(accessor_property, name = "expectedInputLanguages", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Summarizer"), enumerable)]
    expected_input_languages: (),
    #[webapi(accessor_property, name = "expectedContextLanguages", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Summarizer"), enumerable)]
    expected_context_languages: (),
    #[webapi(accessor_property, name = "outputLanguage", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Summarizer"), enumerable)]
    output_language: (),
    #[webapi(accessor_property, name = "inputQuota", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Summarizer"), enumerable)]
    input_quota: (),
    #[webapi(method, name = "destroy", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Summarizer"), enumerable)]
    destroy: (),
    #[webapi(method, name = "measureInputUsage", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Summarizer"), enumerable, returns_promise)]
    measure_input_usage: (),
    #[webapi(method, name = "summarize", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Summarizer"), enumerable, returns_promise)]
    summarize: (),
    #[webapi(method, name = "summarizeStreaming", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Summarizer"), enumerable)]
    summarize_streaming: (),
    #[webapi(static_method, name = "availability", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "Summarizer::availability"), enumerable, returns_promise)]
    availability: (),
    #[webapi(static_method, name = "create", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "Summarizer::create"), enumerable, returns_promise)]
    create: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TaskAttributionTiming)]
struct TaskAttributionTimingSurfaceDeclaration {
    #[webapi(accessor_property, name = "containerType", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TaskAttributionTiming"), enumerable)]
    container_type: (),
    #[webapi(accessor_property, name = "containerSrc", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TaskAttributionTiming"), enumerable)]
    container_src: (),
    #[webapi(accessor_property, name = "containerId", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TaskAttributionTiming"), enumerable)]
    container_id: (),
    #[webapi(accessor_property, name = "containerName", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TaskAttributionTiming"), enumerable)]
    container_name: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "TaskAttributionTiming"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TaskController)]
struct TaskControllerSurfaceDeclaration {
    #[webapi(method, name = "setPriority", length = 1, callback = crate::context_bootstrap::window_members::task_signal::set_priority_callback, enumerable)]
    set_priority: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TaskPriorityChangeEvent)]
struct TaskPriorityChangeEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "previousPriority", getter = crate::context_bootstrap::window_members::task_signal::previous_priority_getter, enumerable)]
    previous_priority: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TaskSignal)]
struct TaskSignalSurfaceDeclaration {
    #[webapi(accessor_property, name = "priority", getter = crate::context_bootstrap::window_members::task_signal::priority_getter, enumerable)]
    priority: (),
    #[webapi(accessor_property, name = "onprioritychange", getter = crate::context_bootstrap::abort_signal_events::onprioritychange_getter, setter = crate::context_bootstrap::abort_signal_events::onprioritychange_setter, enumerable)]
    onprioritychange: (),
    #[webapi(static_method, name = "any", length = 1, callback = crate::context_bootstrap::window_members::task_signal::any_callback, enumerable)]
    any: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TextFormat)]
struct TextFormatSurfaceDeclaration {
    #[webapi(accessor_property, name = "rangeStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TextFormat"), enumerable)]
    range_start: (),
    #[webapi(accessor_property, name = "rangeEnd", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TextFormat"), enumerable)]
    range_end: (),
    #[webapi(accessor_property, name = "underlineStyle", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TextFormat"), enumerable)]
    underline_style: (),
    #[webapi(accessor_property, name = "underlineThickness", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TextFormat"), enumerable)]
    underline_thickness: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TextFormatUpdateEvent)]
struct TextFormatUpdateEventSurfaceDeclaration {
    #[webapi(method, name = "getTextFormats", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "TextFormatUpdateEvent"), enumerable)]
    get_text_formats: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TextUpdateEvent)]
struct TextUpdateEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "updateRangeStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TextUpdateEvent"), enumerable)]
    update_range_start: (),
    #[webapi(accessor_property, name = "updateRangeEnd", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TextUpdateEvent"), enumerable)]
    update_range_end: (),
    #[webapi(accessor_property, name = "text", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TextUpdateEvent"), enumerable)]
    text: (),
    #[webapi(accessor_property, name = "selectionStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TextUpdateEvent"), enumerable)]
    selection_start: (),
    #[webapi(accessor_property, name = "selectionEnd", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TextUpdateEvent"), enumerable)]
    selection_end: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TimelineTrigger)]
struct TimelineTriggerSurfaceDeclaration {
    #[webapi(accessor_property, name = "ranges", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TimelineTrigger"), enumerable)]
    ranges: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TimelineTriggerRange)]
struct TimelineTriggerRangeSurfaceDeclaration {
    #[webapi(accessor_property, name = "timeline", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TimelineTriggerRange"), enumerable)]
    timeline: (),
    #[webapi(accessor_property, name = "activationRangeStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TimelineTriggerRange"), enumerable)]
    activation_range_start: (),
    #[webapi(accessor_property, name = "activationRangeEnd", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TimelineTriggerRange"), enumerable)]
    activation_range_end: (),
    #[webapi(accessor_property, name = "activeRangeStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TimelineTriggerRange"), enumerable)]
    active_range_start: (),
    #[webapi(accessor_property, name = "activeRangeEnd", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TimelineTriggerRange"), enumerable)]
    active_range_end: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TimelineTriggerRangeList)]
struct TimelineTriggerRangeListSurfaceDeclaration {
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoEntries, name = "entries", enumerable)]
    entries: (),
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoKeys, name = "keys", enumerable)]
    keys: (),
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoValues, name = "values", enumerable)]
    values: (),
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoForEach, name = "forEach", enumerable)]
    for_each: (),
    #[webapi(accessor_property, name = "length", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "TimelineTriggerRangeList"), enumerable)]
    length: (),
    #[webapi(method, name = "item", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "TimelineTriggerRangeList"), enumerable)]
    item: (),
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoValues, symbol = "iterator")]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Translator)]
struct TranslatorSurfaceDeclaration {
    #[webapi(accessor_property, name = "inputQuota", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Translator"), enumerable)]
    input_quota: (),
    #[webapi(accessor_property, name = "sourceLanguage", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Translator"), enumerable)]
    source_language: (),
    #[webapi(accessor_property, name = "targetLanguage", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Translator"), enumerable)]
    target_language: (),
    #[webapi(method, name = "destroy", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Translator"), enumerable)]
    destroy: (),
    #[webapi(method, name = "measureInputUsage", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Translator"), enumerable, returns_promise)]
    measure_input_usage: (),
    #[webapi(method, name = "translate", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Translator"), enumerable, returns_promise)]
    translate: (),
    #[webapi(method, name = "translateStreaming", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Translator"), enumerable)]
    translate_streaming: (),
    #[webapi(static_method, name = "availability", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "Translator::availability"), enumerable, returns_promise)]
    availability: (),
    #[webapi(static_method, name = "create", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "Translator::create"), enumerable, returns_promise)]
    create: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::USB)]
struct USBSurfaceDeclaration {
    #[webapi(accessor_property, name = "onconnect", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "USB::onconnect"), enumerable)]
    onconnect: (),
    #[webapi(accessor_property, name = "ondisconnect", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "USB::ondisconnect"), enumerable)]
    ondisconnect: (),
    #[webapi(method, name = "getDevices", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USB::getDevices"), enumerable, returns_promise)]
    get_devices: (),
    #[webapi(method, name = "requestDevice", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USB::requestDevice"), enumerable, returns_promise)]
    request_device: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::USBAlternateInterface)]
struct USBAlternateInterfaceSurfaceDeclaration {
    #[webapi(accessor_property, name = "alternateSetting", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBAlternateInterface"), enumerable)]
    alternate_setting: (),
    #[webapi(accessor_property, name = "interfaceClass", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBAlternateInterface"), enumerable)]
    interface_class: (),
    #[webapi(accessor_property, name = "interfaceSubclass", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBAlternateInterface"), enumerable)]
    interface_subclass: (),
    #[webapi(accessor_property, name = "interfaceProtocol", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBAlternateInterface"), enumerable)]
    interface_protocol: (),
    #[webapi(accessor_property, name = "interfaceName", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBAlternateInterface"), enumerable)]
    interface_name: (),
    #[webapi(accessor_property, name = "endpoints", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBAlternateInterface"), enumerable)]
    endpoints: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::USBConfiguration)]
struct USBConfigurationSurfaceDeclaration {
    #[webapi(accessor_property, name = "configurationValue", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBConfiguration"), enumerable)]
    configuration_value: (),
    #[webapi(accessor_property, name = "configurationName", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBConfiguration"), enumerable)]
    configuration_name: (),
    #[webapi(accessor_property, name = "interfaces", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBConfiguration"), enumerable)]
    interfaces: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::USBConnectionEvent)]
struct USBConnectionEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "device", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBConnectionEvent"), enumerable)]
    device: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::USBDevice)]
struct USBDeviceSurfaceDeclaration {
    #[webapi(accessor_property, name = "usbVersionMajor", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    usb_version_major: (),
    #[webapi(accessor_property, name = "usbVersionMinor", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    usb_version_minor: (),
    #[webapi(accessor_property, name = "usbVersionSubminor", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    usb_version_subminor: (),
    #[webapi(accessor_property, name = "deviceClass", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    device_class: (),
    #[webapi(accessor_property, name = "deviceSubclass", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    device_subclass: (),
    #[webapi(accessor_property, name = "deviceProtocol", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    device_protocol: (),
    #[webapi(accessor_property, name = "vendorId", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    vendor_id: (),
    #[webapi(accessor_property, name = "productId", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    product_id: (),
    #[webapi(accessor_property, name = "deviceVersionMajor", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    device_version_major: (),
    #[webapi(accessor_property, name = "deviceVersionMinor", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    device_version_minor: (),
    #[webapi(accessor_property, name = "deviceVersionSubminor", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    device_version_subminor: (),
    #[webapi(accessor_property, name = "manufacturerName", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    manufacturer_name: (),
    #[webapi(accessor_property, name = "productName", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    product_name: (),
    #[webapi(accessor_property, name = "serialNumber", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    serial_number: (),
    #[webapi(accessor_property, name = "configuration", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    configuration: (),
    #[webapi(accessor_property, name = "configurations", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    configurations: (),
    #[webapi(accessor_property, name = "opened", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable)]
    opened: (),
    #[webapi(method, name = "claimInterface", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable, returns_promise)]
    claim_interface: (),
    #[webapi(method, name = "clearHalt", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable, returns_promise)]
    clear_halt: (),
    #[webapi(method, name = "close", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable, returns_promise)]
    close: (),
    #[webapi(method, name = "controlTransferIn", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable, returns_promise)]
    control_transfer_in: (),
    #[webapi(method, name = "controlTransferOut", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable, returns_promise)]
    control_transfer_out: (),
    #[webapi(method, name = "forget", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable, returns_promise)]
    forget: (),
    #[webapi(method, name = "isochronousTransferIn", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable, returns_promise)]
    isochronous_transfer_in: (),
    #[webapi(method, name = "isochronousTransferOut", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable, returns_promise)]
    isochronous_transfer_out: (),
    #[webapi(method, name = "open", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable, returns_promise)]
    open: (),
    #[webapi(method, name = "releaseInterface", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable, returns_promise)]
    release_interface: (),
    #[webapi(method, name = "reset", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable, returns_promise)]
    reset: (),
    #[webapi(method, name = "selectAlternateInterface", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable, returns_promise)]
    select_alternate_interface: (),
    #[webapi(method, name = "selectConfiguration", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable, returns_promise)]
    select_configuration: (),
    #[webapi(method, name = "transferIn", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable, returns_promise)]
    transfer_in: (),
    #[webapi(method, name = "transferOut", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "USBDevice"), enumerable, returns_promise)]
    transfer_out: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::USBEndpoint)]
struct USBEndpointSurfaceDeclaration {
    #[webapi(accessor_property, name = "endpointNumber", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBEndpoint"), enumerable)]
    endpoint_number: (),
    #[webapi(accessor_property, name = "direction", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBEndpoint"), enumerable)]
    direction: (),
    #[webapi(accessor_property, name = "type", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBEndpoint"), enumerable)]
    type_: (),
    #[webapi(accessor_property, name = "packetSize", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBEndpoint"), enumerable)]
    packet_size: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::USBInTransferResult)]
struct USBInTransferResultSurfaceDeclaration {
    #[webapi(accessor_property, name = "data", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBInTransferResult"), enumerable)]
    data: (),
    #[webapi(accessor_property, name = "status", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBInTransferResult"), enumerable)]
    status: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::USBInterface)]
struct USBInterfaceSurfaceDeclaration {
    #[webapi(accessor_property, name = "interfaceNumber", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBInterface"), enumerable)]
    interface_number: (),
    #[webapi(accessor_property, name = "alternate", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBInterface"), enumerable)]
    alternate: (),
    #[webapi(accessor_property, name = "alternates", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBInterface"), enumerable)]
    alternates: (),
    #[webapi(accessor_property, name = "claimed", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBInterface"), enumerable)]
    claimed: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::USBIsochronousInTransferPacket)]
struct USBIsochronousInTransferPacketSurfaceDeclaration {
    #[webapi(accessor_property, name = "status", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBIsochronousInTransferPacket"), enumerable)]
    status: (),
    #[webapi(accessor_property, name = "data", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBIsochronousInTransferPacket"), enumerable)]
    data: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::USBIsochronousInTransferResult)]
struct USBIsochronousInTransferResultSurfaceDeclaration {
    #[webapi(accessor_property, name = "data", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBIsochronousInTransferResult"), enumerable)]
    data: (),
    #[webapi(accessor_property, name = "packets", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBIsochronousInTransferResult"), enumerable)]
    packets: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::USBIsochronousOutTransferPacket)]
struct USBIsochronousOutTransferPacketSurfaceDeclaration {
    #[webapi(accessor_property, name = "bytesWritten", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBIsochronousOutTransferPacket"), enumerable)]
    bytes_written: (),
    #[webapi(accessor_property, name = "status", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBIsochronousOutTransferPacket"), enumerable)]
    status: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::USBIsochronousOutTransferResult)]
struct USBIsochronousOutTransferResultSurfaceDeclaration {
    #[webapi(accessor_property, name = "packets", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBIsochronousOutTransferResult"), enumerable)]
    packets: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::USBOutTransferResult)]
struct USBOutTransferResultSurfaceDeclaration {
    #[webapi(accessor_property, name = "bytesWritten", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBOutTransferResult"), enumerable)]
    bytes_written: (),
    #[webapi(accessor_property, name = "status", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "USBOutTransferResult"), enumerable)]
    status: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::VideoColorSpace)]
struct VideoColorSpaceSurfaceDeclaration {
    #[webapi(accessor_property, name = "primaries", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoColorSpace"), enumerable)]
    primaries: (),
    #[webapi(accessor_property, name = "transfer", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoColorSpace"), enumerable)]
    transfer: (),
    #[webapi(accessor_property, name = "matrix", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoColorSpace"), enumerable)]
    matrix: (),
    #[webapi(accessor_property, name = "fullRange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoColorSpace"), enumerable)]
    full_range: (),
    #[webapi(method, name = "toJSON", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VideoColorSpace"), enumerable)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::VideoDecoder)]
struct VideoDecoderSurfaceDeclaration {
    #[webapi(accessor_property, name = "decodeQueueSize", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoDecoder"), enumerable)]
    decode_queue_size: (),
    #[webapi(accessor_property, name = "ondequeue", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "VideoDecoder"), enumerable)]
    ondequeue: (),
    #[webapi(accessor_property, name = "state", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoDecoder"), enumerable)]
    state: (),
    #[webapi(method, name = "close", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VideoDecoder"), enumerable)]
    close: (),
    #[webapi(method, name = "configure", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VideoDecoder"), enumerable)]
    configure: (),
    #[webapi(method, name = "decode", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VideoDecoder"), enumerable)]
    decode: (),
    #[webapi(method, name = "flush", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VideoDecoder"), enumerable, returns_promise)]
    flush: (),
    #[webapi(method, name = "reset", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VideoDecoder"), enumerable)]
    reset: (),
    #[webapi(static_method, name = "isConfigSupported", length = 1, callback = crate::context_bootstrap::webcodecs_support::is_config_supported_callback, data = crate::util::v8str(scope, "VideoDecoder"), enumerable, returns_promise)]
    is_config_supported: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::VideoEncoder)]
struct VideoEncoderSurfaceDeclaration {
    #[webapi(accessor_property, name = "encodeQueueSize", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoEncoder"), enumerable)]
    encode_queue_size: (),
    #[webapi(accessor_property, name = "ondequeue", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "VideoEncoder"), enumerable)]
    ondequeue: (),
    #[webapi(accessor_property, name = "state", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoEncoder"), enumerable)]
    state: (),
    #[webapi(method, name = "close", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VideoEncoder"), enumerable)]
    close: (),
    #[webapi(method, name = "configure", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VideoEncoder"), enumerable)]
    configure: (),
    #[webapi(method, name = "encode", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VideoEncoder"), enumerable)]
    encode: (),
    #[webapi(method, name = "flush", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VideoEncoder"), enumerable, returns_promise)]
    flush: (),
    #[webapi(method, name = "reset", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VideoEncoder"), enumerable)]
    reset: (),
    #[webapi(static_method, name = "isConfigSupported", length = 1, callback = crate::context_bootstrap::webcodecs_support::is_config_supported_callback, data = crate::util::v8str(scope, "VideoEncoder"), enumerable, returns_promise)]
    is_config_supported: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::VideoFrame)]
struct VideoFrameSurfaceDeclaration {
    #[webapi(accessor_property, name = "format", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable)]
    format: (),
    #[webapi(accessor_property, name = "timestamp", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable)]
    timestamp: (),
    #[webapi(accessor_property, name = "duration", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable)]
    duration: (),
    #[webapi(accessor_property, name = "codedWidth", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable)]
    coded_width: (),
    #[webapi(accessor_property, name = "codedHeight", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable)]
    coded_height: (),
    #[webapi(accessor_property, name = "codedRect", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable)]
    coded_rect: (),
    #[webapi(accessor_property, name = "visibleRect", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable)]
    visible_rect: (),
    #[webapi(accessor_property, name = "rotation", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable)]
    rotation: (),
    #[webapi(accessor_property, name = "flip", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable)]
    flip: (),
    #[webapi(accessor_property, name = "displayWidth", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable)]
    display_width: (),
    #[webapi(accessor_property, name = "displayHeight", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable)]
    display_height: (),
    #[webapi(accessor_property, name = "colorSpace", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable)]
    color_space: (),
    #[webapi(method, name = "allocationSize", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable)]
    allocation_size: (),
    #[webapi(method, name = "clone", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable)]
    clone: (),
    #[webapi(method, name = "close", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable)]
    close: (),
    #[webapi(method, name = "copyTo", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable, returns_promise)]
    copy_to: (),
    #[webapi(method, name = "metadata", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VideoFrame"), enumerable)]
    metadata: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ViewTimeline)]
struct ViewTimelineSurfaceDeclaration {
    #[webapi(accessor_property, name = "subject", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ViewTimeline"), enumerable)]
    subject: (),
    #[webapi(accessor_property, name = "startOffset", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ViewTimeline"), enumerable)]
    start_offset: (),
    #[webapi(accessor_property, name = "endOffset", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ViewTimeline"), enumerable)]
    end_offset: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Viewport)]
struct ViewportSurfaceDeclaration {
    #[webapi(accessor_property, name = "segments", getter = crate::context_bootstrap::window_members::viewport_segments_getter, enumerable)]
    segments: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::VirtualKeyboard)]
struct VirtualKeyboardSurfaceDeclaration {
    #[webapi(accessor_property, name = "boundingRect", getter = virtual_keyboard_bounding_rect_getter, enumerable)]
    bounding_rect: (),
    #[webapi(accessor_property, name = "overlaysContent", getter = virtual_keyboard_overlays_getter, setter = virtual_keyboard_overlays_setter, enumerable)]
    overlays_content: (),
    #[webapi(accessor_property, name = "ongeometrychange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "VirtualKeyboard::ongeometrychange"), enumerable)]
    ongeometrychange: (),
    #[webapi(method, name = "hide", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VirtualKeyboard"), enumerable)]
    hide: (),
    #[webapi(method, name = "show", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "VirtualKeyboard"), enumerable)]
    show: (),
}

const VIRTUAL_KEYBOARD_OVERLAYS_SLOT: &str = "__moliVirtualKeyboardOverlays";
const VIRTUAL_KEYBOARD_RECT_SLOT: &str = "__moliVirtualKeyboardRect";
fn virtual_keyboard_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> bool {
    if web_api_interfaces::VirtualKeyboard::is_instance(scope, args.this()) {
        true
    } else {
        crate::util::throw_type_error(scope, "Illegal invocation");
        false
    }
}
fn virtual_keyboard_bounding_rect_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !virtual_keyboard_receiver(scope, &args) {
        return;
    }
    let rect = crate::util::get_private_value(scope, args.this(), VIRTUAL_KEYBOARD_RECT_SLOT)
        .unwrap_or_else(|| {
            let value: v8::Local<'s, v8::Value> = crate::context_bootstrap::dom_rect::build_dom_rect_object(scope, 0.0, 0.0, 0.0, 0.0).into();
            crate::util::set_private_value(scope, args.this(), VIRTUAL_KEYBOARD_RECT_SLOT, value);
            value
        });
    rv.set(rect);
}
fn virtual_keyboard_overlays_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !virtual_keyboard_receiver(scope, &args) {
        return;
    }
    rv.set(
        crate::util::get_private_value(scope, args.this(), VIRTUAL_KEYBOARD_OVERLAYS_SLOT)
            .unwrap_or_else(|| v8::Boolean::new(scope, false).into()),
    );
}
fn virtual_keyboard_overlays_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !virtual_keyboard_receiver(scope, &args) {
        return;
    }
    crate::util::set_private_value(
        scope,
        args.this(),
        VIRTUAL_KEYBOARD_OVERLAYS_SLOT,
        v8::Boolean::new(scope, args.get(0).boolean_value(scope)).into(),
    );
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WGSLLanguageFeatures)]
struct WGSLLanguageFeaturesSurfaceDeclaration {
    #[webapi(accessor_property, name = "size", getter = wgsl_features_callback, data = crate::util::v8str(scope, "size"), enumerable)]
    size: (),
    #[webapi(method, name = "entries", length = 0, callback = wgsl_features_callback, data = crate::util::v8str(scope, "entries"), enumerable)]
    entries: (),
    #[webapi(method, name = "forEach", length = 1, callback = wgsl_features_callback, data = crate::util::v8str(scope, "forEach"), enumerable)]
    for_each: (),
    #[webapi(method, name = "has", length = 1, callback = wgsl_features_callback, data = crate::util::v8str(scope, "has"), enumerable)]
    has: (),
    #[webapi(method, name = "keys", length = 0, callback = wgsl_features_callback, data = crate::util::v8str(scope, "keys"), enumerable)]
    keys: (),
    #[webapi(method, name = "values", length = 0, callback = wgsl_features_callback, data = crate::util::v8str(scope, "values"), enumerable)]
    values: (),
    #[webapi(alias = "values", symbol = "iterator")]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WakeLock)]
struct WakeLockSurfaceDeclaration {
    #[webapi(method, name = "request", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WakeLock::request"), enumerable, returns_promise)]
    request: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WakeLockSentinel)]
struct WakeLockSentinelSurfaceDeclaration {
    #[webapi(accessor_property, name = "onrelease", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "WakeLockSentinel::onrelease"), enumerable)]
    onrelease: (),
    #[webapi(accessor_property, name = "released", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WakeLockSentinel::released"), enumerable)]
    released: (),
    #[webapi(accessor_property, name = "type", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WakeLockSentinel::type"), enumerable)]
    type_: (),
    #[webapi(method, name = "release", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WakeLockSentinel::release"), enumerable, returns_promise)]
    release: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WaveShaperNode)]
struct WaveShaperNodeSurfaceDeclaration {
    #[webapi(accessor_property, name = "curve", getter = crate::context_bootstrap::web_audio_runtime::nodes::wave_shaper_curve_getter, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "WaveShaperNode"), enumerable)]
    curve: (),
    #[webapi(accessor_property, name = "oversample", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "WaveShaperNode"), enumerable)]
    oversample: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WebMCPEvent)]
struct WebMCPEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "toolName", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebMCPEvent"), enumerable)]
    tool_name: (),
}

/// 参数为作用域、模板和接口名；按固定源码序列安装纯占位成员，无返回值或 Rust 错误；只在模板创建时调用，不排序 Realm 对象。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "SpeechGrammarList" => {
            SpeechGrammarListSurfaceDeclaration::initialize_template(scope, template);
            SpeechGrammarListSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SpeechRecognition" => {
            SpeechRecognitionSurfaceDeclaration::initialize_template(scope, template);
            SpeechRecognitionSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "SpeechRecognitionErrorEvent" => {
            SpeechRecognitionErrorEventSurfaceDeclaration::initialize_template(scope, template);
            SpeechRecognitionErrorEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "SpeechRecognitionEvent" => {
            SpeechRecognitionEventSurfaceDeclaration::initialize_template(scope, template);
            SpeechRecognitionEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "SpeechRecognitionPhrase" => {
            SpeechRecognitionPhraseSurfaceDeclaration::initialize_template(scope, template);
            SpeechRecognitionPhraseSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "SpeechSynthesisErrorEvent" => {
            SpeechSynthesisErrorEventSurfaceDeclaration::initialize_template(scope, template);
            SpeechSynthesisErrorEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "SpeechSynthesisEvent" => {
            SpeechSynthesisEventSurfaceDeclaration::initialize_template(scope, template);
            SpeechSynthesisEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "StereoPannerNode" => {
            StereoPannerNodeSurfaceDeclaration::initialize_template(scope, template);
            StereoPannerNodeSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Subscriber" => {
            SubscriberSurfaceDeclaration::initialize_template(scope, template);
            SubscriberSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Summarizer" => {
            SummarizerSurfaceDeclaration::initialize_template(scope, template);
            SummarizerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "TaskAttributionTiming" => {
            TaskAttributionTimingSurfaceDeclaration::initialize_template(scope, template);
            TaskAttributionTimingSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "TaskController" => {
            TaskControllerSurfaceDeclaration::initialize_template(scope, template);
            TaskControllerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "TaskPriorityChangeEvent" => {
            TaskPriorityChangeEventSurfaceDeclaration::initialize_template(scope, template);
            TaskPriorityChangeEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "TaskSignal" => {
            TaskSignalSurfaceDeclaration::initialize_template(scope, template);
            TaskSignalSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "TextFormat" => {
            TextFormatSurfaceDeclaration::initialize_template(scope, template);
            TextFormatSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "TextFormatUpdateEvent" => {
            TextFormatUpdateEventSurfaceDeclaration::initialize_template(scope, template);
            TextFormatUpdateEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "TextUpdateEvent" => {
            TextUpdateEventSurfaceDeclaration::initialize_template(scope, template);
            TextUpdateEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "TimelineTrigger" => {
            TimelineTriggerSurfaceDeclaration::initialize_template(scope, template);
            TimelineTriggerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "TimelineTriggerRange" => {
            TimelineTriggerRangeSurfaceDeclaration::initialize_template(scope, template);
            TimelineTriggerRangeSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "TimelineTriggerRangeList" => {
            TimelineTriggerRangeListSurfaceDeclaration::initialize_template(scope, template);
            TimelineTriggerRangeListSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "Translator" => {
            TranslatorSurfaceDeclaration::initialize_template(scope, template);
            TranslatorSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "USB" => {
            USBSurfaceDeclaration::initialize_template(scope, template);
            USBSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "USBAlternateInterface" => {
            USBAlternateInterfaceSurfaceDeclaration::initialize_template(scope, template);
            USBAlternateInterfaceSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "USBConfiguration" => {
            USBConfigurationSurfaceDeclaration::initialize_template(scope, template);
            USBConfigurationSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "USBConnectionEvent" => {
            USBConnectionEventSurfaceDeclaration::initialize_template(scope, template);
            USBConnectionEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "USBDevice" => {
            USBDeviceSurfaceDeclaration::initialize_template(scope, template);
            USBDeviceSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "USBEndpoint" => {
            USBEndpointSurfaceDeclaration::initialize_template(scope, template);
            USBEndpointSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "USBInTransferResult" => {
            USBInTransferResultSurfaceDeclaration::initialize_template(scope, template);
            USBInTransferResultSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "USBInterface" => {
            USBInterfaceSurfaceDeclaration::initialize_template(scope, template);
            USBInterfaceSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "USBIsochronousInTransferPacket" => {
            USBIsochronousInTransferPacketSurfaceDeclaration::initialize_template(scope, template);
            USBIsochronousInTransferPacketSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "USBIsochronousInTransferResult" => {
            USBIsochronousInTransferResultSurfaceDeclaration::initialize_template(scope, template);
            USBIsochronousInTransferResultSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "USBIsochronousOutTransferPacket" => {
            USBIsochronousOutTransferPacketSurfaceDeclaration::initialize_template(scope, template);
            USBIsochronousOutTransferPacketSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "USBIsochronousOutTransferResult" => {
            USBIsochronousOutTransferResultSurfaceDeclaration::initialize_template(scope, template);
            USBIsochronousOutTransferResultSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "USBOutTransferResult" => {
            USBOutTransferResultSurfaceDeclaration::initialize_template(scope, template);
            USBOutTransferResultSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "VideoColorSpace" => {
            VideoColorSpaceSurfaceDeclaration::initialize_template(scope, template);
            VideoColorSpaceSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "VideoDecoder" => {
            VideoDecoderSurfaceDeclaration::initialize_template(scope, template);
            VideoDecoderSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "VideoEncoder" => {
            VideoEncoderSurfaceDeclaration::initialize_template(scope, template);
            VideoEncoderSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "VideoFrame" => {
            VideoFrameSurfaceDeclaration::initialize_template(scope, template);
            VideoFrameSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "ViewTimeline" => {
            ViewTimelineSurfaceDeclaration::initialize_template(scope, template);
            ViewTimelineSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Viewport" => {
            ViewportSurfaceDeclaration::initialize_template(scope, template);
            ViewportSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "VirtualKeyboard" => {
            VirtualKeyboardSurfaceDeclaration::initialize_template(scope, template);
            VirtualKeyboardSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "WGSLLanguageFeatures" => {
            WGSLLanguageFeaturesSurfaceDeclaration::initialize_template(scope, template);
            WGSLLanguageFeaturesSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "WakeLock" => {
            WakeLockSurfaceDeclaration::initialize_template(scope, template);
            WakeLockSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "WakeLockSentinel" => {
            WakeLockSentinelSurfaceDeclaration::initialize_template(scope, template);
            WakeLockSentinelSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "WaveShaperNode" => {
            WaveShaperNodeSurfaceDeclaration::initialize_template(scope, template);
            WaveShaperNodeSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "WebMCPEvent" => {
            WebMCPEventSurfaceDeclaration::initialize_template(scope, template);
            WebMCPEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        _ => {}
    }
}
