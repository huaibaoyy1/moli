use super::media_queries::dispatch_simple_event_target_event;
use super::*;
use crate::native_bridge::throw_dom_exception;
use crate::util::{
    call_object_method, get_private_value, object_string_property, set_private_value,
};
use crate::web_api_interfaces;
use crate::webidl;
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

use audio_param::{audio_param, detune_param};

const AUDIO_CONTEXT_LISTENERS_SLOT: &str = "__moliAudioContextListeners";
const AUDIO_CONTEXT_CURRENT_TIME_SLOT: &str = "__moliAudioContextCurrentTime";
const AUDIO_CONTEXT_STATE_SLOT: &str = "__moliAudioContextState";
const AUDIO_CONTEXT_DESTINATION_SLOT: &str = "__moliAudioContextDestination";
const AUDIO_CONTEXT_LISTENER_SLOT: &str = "__moliAudioContextListener";
const AUDIO_CONTEXT_MODULES_SLOT: &str = "__moliAudioContextModules";
const AUDIO_CONTEXT_MODULE_LIST_SLOT: &str = "__moliAudioContextModuleList";
const AUDIO_CONTEXT_PROCESSORS_SLOT: &str = "__moliAudioContextProcessors";
const AUDIO_CONTEXT_WORKLET_SLOT: &str = "__moliAudioContextWorklet";
const AUDIO_WORKLET_CONTEXT_SLOT: &str = "__moliAudioWorkletContext";
const AUDIO_WORKLET_NODE_PORT_SLOT: &str = "__moliAudioWorkletNodePort";
const AUDIO_WORKLET_MODULE_CONTEXT_SLOT: &str = "__moliAudioWorkletModuleContext";
const AUDIO_WORKLET_MODULE_WORKER_SLOT: &str = "__moliAudioWorkletModuleWorker";
const AUDIO_WORKLET_MODULE_RESOLVERS_SLOT: &str = "__moliAudioWorkletModuleResolvers";
const AUDIO_WORKLET_MODULE_ERROR_SLOT: &str = "__moliAudioWorkletModuleError";
const AUDIO_WORKLET_MODULE_LOADED_SLOT: &str = "__moliAudioWorkletModuleLoaded";
const AUDIO_WORKLET_MODULE_SETTLED_SLOT: &str = "__moliAudioWorkletModuleSettled";
const AUDIO_WORKLET_CALLBACK_MODULE_SLOT: &str = "__moliAudioWorkletCallbackModule";
const OFFLINE_AUDIO_LENGTH_SLOT: &str = "__moliOfflineAudioLength";
const OFFLINE_AUDIO_SAMPLE_RATE_SLOT: &str = "__moliOfflineAudioSampleRate";
const OFFLINE_AUDIO_CHANNEL_COUNT_SLOT: &str = "__moliOfflineAudioChannelCount";
const OFFLINE_AUDIO_COMPLETE_CONTEXT_SLOT: &str = "__moliOfflineAudioCompleteContext";
const OFFLINE_AUDIO_COMPLETE_BUFFER_SLOT: &str = "__moliOfflineAudioCompleteBuffer";
const OFFLINE_AUDIO_COMPRESSORS_SLOT: &str = "__moliOfflineAudioCompressors";
const AUDIO_BUFFER_CHANNEL_COUNT_SLOT: &str = "__moliAudioBufferChannelCount";
const DYNAMICS_COMPRESSOR_REDUCTION_SLOT: &str = "__moliDynamicsCompressorReduction";
const ANALYSER_FFT_SIZE_SLOT: &str = "__moliAnalyserFftSize";
const AUDIO_SOURCE_LOOP_SLOT: &str = "__moliAudioSourceLoop";
const AUDIO_SOURCE_LOOP_START_SLOT: &str = "__moliAudioSourceLoopStart";
const AUDIO_SOURCE_LOOP_END_SLOT: &str = "__moliAudioSourceLoopEnd";
const SCRIPT_PROCESSOR_BUFFER_SIZE_SLOT: &str = "__moliScriptProcessorBufferSize";
const AUDIO_SOURCE_STARTED_SLOT: &str = "__moliAudioSourceStarted";
const AUDIO_SOURCE_BUFFER_SLOT: &str = "__moliAudioSourceBuffer";
const AUDIO_SOURCE_PLAYBACK_RATE_SLOT: &str = "__moliAudioSourcePlaybackRate";
const AUDIO_SOURCE_DETUNE_SLOT: &str = "__moliAudioSourceDetune";
const OFFLINE_AUDIO_ONCOMPLETE_SLOT: &str = "__moliOfflineAudioOncomplete";

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::AudioContext)]
struct AudioContextObjectDeclaration<'scope> {
    #[webapi(slot = AUDIO_CONTEXT_CURRENT_TIME_SLOT)]
    current_time: f64,
    #[webapi(slot = OFFLINE_AUDIO_SAMPLE_RATE_SLOT)]
    sample_rate: f64,
    #[webapi(slot = AUDIO_CONTEXT_STATE_SLOT)]
    state: &'static str,
    #[webapi(slot = AUDIO_CONTEXT_DESTINATION_SLOT)]
    destination: v8::Local<'scope, v8::Object>,
    #[webapi(slot = AUDIO_CONTEXT_LISTENER_SLOT)]
    listener: v8::Local<'scope, v8::Object>,
    #[webapi(slot = SIMPLE_EVENT_TARGET_SLOT, value = AUDIO_CONTEXT_LISTENERS_SLOT)]
    event_target_slot: (),
    #[webapi(slot = AUDIO_CONTEXT_MODULES_SLOT)]
    modules: v8::Local<'scope, v8::Object>,
    #[webapi(slot = AUDIO_CONTEXT_MODULE_LIST_SLOT)]
    module_list: v8::Local<'scope, v8::Array>,
    #[webapi(slot = AUDIO_CONTEXT_PROCESSORS_SLOT)]
    processors: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::AudioWorklet)]
struct AudioWorkletObjectDeclaration<'scope> {
    #[webapi(prototype)]
    prototype: v8::Local<'scope, v8::Object>,
    #[webapi(slot = AUDIO_WORKLET_CONTEXT_SLOT)]
    context: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::AudioWorkletNode)]
struct AudioWorkletNodeObjectDeclaration<'scope> {
    #[webapi(slot = AUDIO_WORKLET_NODE_PORT_SLOT)]
    port: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct AudioWorkletModuleStateDeclaration<'scope> {
    #[webapi(slot = AUDIO_WORKLET_MODULE_CONTEXT_SLOT)]
    context: v8::Local<'scope, v8::Object>,
    #[webapi(slot = AUDIO_WORKLET_MODULE_WORKER_SLOT)]
    worker: v8::Local<'scope, v8::Object>,
    #[webapi(slot = AUDIO_WORKLET_MODULE_RESOLVERS_SLOT)]
    resolvers: v8::Local<'scope, v8::Array>,
    #[webapi(slot = AUDIO_WORKLET_MODULE_LOADED_SLOT)]
    loaded: bool,
    #[webapi(slot = AUDIO_WORKLET_MODULE_SETTLED_SLOT)]
    settled: bool,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct AudioWorkletWorkerCallbackDataDeclaration<'scope> {
    #[webapi(slot = AUDIO_WORKLET_CALLBACK_MODULE_SLOT)]
    module_state: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct AudioWorkletBlobOptionsDeclaration {
    #[webapi(data_property = "type")]
    kind: &'static str,
}

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct AudioWorkletWorkerOptionsDeclaration {
    #[webapi(data_property = "type")]
    kind: &'static str,
    credentials: &'static str,
}

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct AudioWorkletProcessorConstructMessageDeclaration<'scope> {
    #[webapi(data_property = "kind")]
    message_type: &'static str,
    name: v8::Local<'scope, v8::String>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::OfflineAudioContext)]
struct OfflineAudioContextObjectDeclaration<'scope> {
    #[webapi(slot = AUDIO_CONTEXT_CURRENT_TIME_SLOT)]
    current_time: f64,
    #[webapi(slot = OFFLINE_AUDIO_LENGTH_SLOT)]
    internal_length: f64,
    #[webapi(slot = OFFLINE_AUDIO_SAMPLE_RATE_SLOT)]
    internal_sample_rate: f64,
    #[webapi(slot = OFFLINE_AUDIO_CHANNEL_COUNT_SLOT)]
    channel_count: f64,
    #[webapi(slot = OFFLINE_AUDIO_COMPRESSORS_SLOT)]
    compressors: v8::Local<'scope, v8::Array>,
    #[webapi(slot = SIMPLE_EVENT_TARGET_SLOT)]
    event_target_slot: &'static str,
    #[webapi(slot = AUDIO_CONTEXT_STATE_SLOT)]
    state: &'static str,
    #[webapi(slot = AUDIO_CONTEXT_DESTINATION_SLOT)]
    destination: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::OscillatorNode)]
struct OscillatorNodeObjectDeclaration<'scope> {
    #[webapi(slot = "type")]
    kind: &'static str,
    #[webapi(slot = "frequency")]
    frequency: v8::Local<'scope, v8::Object>,
    #[webapi(slot = "detune")]
    detune: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::AudioBufferSourceNode)]
struct AudioBufferSourceNodeObjectDeclaration<'scope> {
    #[webapi(slot = AUDIO_SOURCE_BUFFER_SLOT, init = "null")]
    buffer: (),
    #[webapi(slot = AUDIO_SOURCE_PLAYBACK_RATE_SLOT)]
    playback_rate: v8::Local<'scope, v8::Object>,
    #[webapi(slot = AUDIO_SOURCE_DETUNE_SLOT)]
    detune: v8::Local<'scope, v8::Object>,
    #[webapi(slot = AUDIO_SOURCE_LOOP_SLOT)]
    loop_: bool,
    #[webapi(slot = AUDIO_SOURCE_LOOP_START_SLOT)]
    loop_start: f64,
    #[webapi(slot = AUDIO_SOURCE_LOOP_END_SLOT)]
    loop_end: f64,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::GainNode)]
struct GainNodeObjectDeclaration<'scope> {
    #[webapi(slot = "gain")]
    gain: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::ScriptProcessorNode)]
struct ScriptProcessorNodeObjectDeclaration {
    #[webapi(slot = SCRIPT_PROCESSOR_BUFFER_SIZE_SLOT)]
    buffer_size: f64,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::AudioListener)]
struct AudioListenerObjectDeclaration<'scope> {
    #[webapi(slot = "positionX")]
    position_x: v8::Local<'scope, v8::Object>,
    #[webapi(slot = "positionY")]
    position_y: v8::Local<'scope, v8::Object>,
    #[webapi(slot = "positionZ")]
    position_z: v8::Local<'scope, v8::Object>,
    #[webapi(slot = "forwardX")]
    forward_x: v8::Local<'scope, v8::Object>,
    #[webapi(slot = "forwardY")]
    forward_y: v8::Local<'scope, v8::Object>,
    #[webapi(slot = "forwardZ")]
    forward_z: v8::Local<'scope, v8::Object>,
    #[webapi(slot = "upX")]
    up_x: v8::Local<'scope, v8::Object>,
    #[webapi(slot = "upY")]
    up_y: v8::Local<'scope, v8::Object>,
    #[webapi(slot = "upZ")]
    up_z: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::DynamicsCompressorNode)]
struct DynamicsCompressorNodeObjectDeclaration<'scope> {
    #[webapi(slot = "threshold")]
    threshold: v8::Local<'scope, v8::Object>,
    #[webapi(slot = "knee")]
    knee: v8::Local<'scope, v8::Object>,
    #[webapi(slot = "ratio")]
    ratio: v8::Local<'scope, v8::Object>,
    #[webapi(slot = "attack")]
    attack: v8::Local<'scope, v8::Object>,
    #[webapi(slot = "release")]
    release: v8::Local<'scope, v8::Object>,
    #[webapi(slot = DYNAMICS_COMPRESSOR_REDUCTION_SLOT)]
    reduction: f64,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DynamicsCompressorNode, enumerable)]
struct DynamicsCompressorNodePrototypeDeclaration {
    #[webapi(accessor_property, getter = dynamics_threshold_getter)]
    threshold: (),
    #[webapi(accessor_property, getter = dynamics_knee_getter)]
    knee: (),
    #[webapi(accessor_property, getter = dynamics_ratio_getter)]
    ratio: (),
    #[webapi(accessor_property, getter = dynamics_compressor_reduction_getter_callback)]
    reduction: (),
    #[webapi(accessor_property, getter = dynamics_attack_getter)]
    attack: (),
    #[webapi(accessor_property, getter = dynamics_release_getter)]
    release: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::OscillatorNode, enumerable)]
struct OscillatorNodePrototypeDeclaration {
    #[webapi(accessor_property = "type", getter = oscillator_type_getter, setter = oscillator_type_setter)]
    kind: (),
    #[webapi(accessor_property, getter = oscillator_frequency_getter)]
    frequency: (),
    #[webapi(accessor_property, getter = oscillator_detune_getter)]
    detune: (),
    #[webapi(method = "setPeriodicWave", length = 1, callback = audio_shape_empty_method)]
    set_periodic_wave: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AudioDestinationNode, enumerable)]
struct AudioDestinationNodePrototypeDeclaration {
    #[webapi(accessor_property = "maxChannelCount", getter = audio_destination_max_channel_count_getter)]
    max_channel_count: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::AnalyserNode)]
struct AnalyserNodeObjectDeclaration {
    #[webapi(slot = ANALYSER_FFT_SIZE_SLOT)]
    fft_size: f64,
    #[webapi(slot = "minDecibels")]
    min_decibels: f64,
    #[webapi(slot = "maxDecibels")]
    max_decibels: f64,
    #[webapi(slot = "smoothingTimeConstant")]
    smoothing_time_constant: f64,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AnalyserNode, enumerable)]
struct AnalyserNodePrototypeDeclaration {
    #[webapi(accessor_property = "fftSize", getter = analyser_fft_size_getter_callback, setter = analyser_fft_size_setter_callback)]
    fft_size: (),
    #[webapi(accessor_property = "frequencyBinCount", getter = analyser_frequency_bin_count_getter_callback)]
    frequency_bin_count: (),
    #[webapi(accessor_property, getter = analyser_min_decibels_getter_callback, setter = analyser_min_decibels_setter_callback)]
    min_decibels: (),
    #[webapi(accessor_property, getter = analyser_max_decibels_getter_callback, setter = analyser_max_decibels_setter_callback)]
    max_decibels: (),
    #[webapi(accessor_property, getter = analyser_smoothing_time_constant_getter_callback, setter = analyser_smoothing_time_constant_setter_callback)]
    smoothing_time_constant: (),
    #[webapi(method, length = 1, callback = analyser_get_byte_frequency_data_callback)]
    get_byte_frequency_data: (),
    #[webapi(method, length = 1, callback = analyser_get_byte_time_domain_data_callback)]
    get_byte_time_domain_data: (),
    #[webapi(method, length = 1, callback = analyser_get_float_frequency_data_callback)]
    get_float_frequency_data: (),
    #[webapi(method, length = 1, callback = analyser_get_float_time_domain_data_callback)]
    get_float_time_domain_data: (),
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct OfflineAudioCompletePayloadDeclaration<'scope> {
    #[webapi(slot = OFFLINE_AUDIO_COMPLETE_CONTEXT_SLOT)]
    context: v8::Local<'scope, v8::Object>,
    #[webapi(slot = OFFLINE_AUDIO_COMPLETE_BUFFER_SLOT)]
    rendered_buffer: v8::Local<'scope, v8::Object>,
}

#[derive(Default, WebApiObject)]
#[webapi(interface = web_api_interfaces::AudioDestinationNode)]
struct AudioDestinationNodeObjectDeclaration {}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::AudioBuffer)]
struct AudioBufferObjectDeclaration<'scope> {
    #[webapi(slot = "length")]
    length: f64,
    #[webapi(slot = "sampleRate")]
    sample_rate: f64,
    #[webapi(slot = "duration")]
    duration: f64,
    #[webapi(slot = AUDIO_BUFFER_CHANNEL_COUNT_SLOT)]
    number_of_channels: u32,
    #[webapi(slot = OFFLINE_AUDIO_BUFFER_SLOT)]
    channel_data: v8::Local<'scope, v8::Array>,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AudioBuffer, enumerable)]
struct AudioBufferPrototypeDeclaration {
    #[webapi(accessor_property, getter = audio_buffer_length_getter)]
    length: (),
    #[webapi(accessor_property, getter = audio_buffer_duration_getter)]
    duration: (),
    #[webapi(accessor_property = "sampleRate", getter = audio_buffer_sample_rate_getter)]
    sample_rate: (),
    #[webapi(accessor_property = "numberOfChannels", getter = audio_buffer_number_of_channels_getter)]
    number_of_channels: (),
    #[webapi(method = "copyFromChannel", length = 2, callback = audio_buffer_copy_channel_callback, data = v8::Boolean::new(scope, false))]
    copy_from_channel: (),
    #[webapi(method = "copyToChannel", length = 2, callback = audio_buffer_copy_channel_callback, data = v8::Boolean::new(scope, true))]
    copy_to_channel: (),
    #[webapi(method = "getChannelData", length = 1, callback = audio_buffer_get_channel_data_callback)]
    get_channel_data: (),
}

// Captured from the Chromium-on-Linux baseline we use for Zhihu probe parity.
// If that browser profile changes, update this together with the audio probe
// assertions in `script_vm/tests.rs`.
const TARGET_AUDIO_FINGERPRINT_SUM: f64 = 124.04347527516074;
const SYNTHETIC_COMPRESSOR_REDUCTION: f64 = -82.26815795898438;
const SYNTHETIC_ANALYSER_FREQUENCY_BINS: &[f64] = &[
    -90.25955200195312,
    -90.22233581542969,
    -90.11856842041016,
    -89.96821594238281,
    -89.79446411132812,
    -89.61327362060547,
    -89.42459106445312,
    -89.20698547363281,
    -88.91907501220703,
    -88.51146697998047,
    -87.94953918457031,
    -87.2354736328125,
    -86.41204833984375,
    -85.54572296142578,
    -84.70391082763672,
    -83.94123077392578,
    -83.29612731933594,
    -82.79357147216797,
    -82.4489974975586,
    -82.27188110351562,
    -82.26815795898438,
    -82.4417953491211,
    -82.79552459716797,
    -83.33106231689453,
    -84.04853820800781,
    -84.94512939453125,
    -86.0123062133789,
    -87.2312240600586,
    -88.56591796875,
    -89.95575714111328,
    -91.31378936767578,
    -92.54295349121094,
    -93.5753173828125,
    -94.40994262695312,
    -95.10946655273438,
    -95.75737762451172,
    -96.4164810180664,
    -97.1112060546875,
    -97.82959747314453,
    -98.53618621826172,
    -99.19161987304688,
    -99.77345275878906,
    -100.28733825683594,
    -100.76123046875,
    -101.2282485961914,
    -101.71035766601562,
    -102.21070098876953,
    -102.71531677246094,
    -103.20209503173828,
    -103.65292358398438,
    -104.06330108642578,
    -104.44380950927734,
    -104.81304168701172,
    -105.1873779296875,
    -105.57337951660156,
    -105.9659423828125,
    -106.35223388671875,
    -106.71916961669922,
    -107.06056213378906,
    -107.38026428222656,
    -107.68936920166016,
    -107.99988555908203,
    -108.31855773925781,
    -108.6440658569336,
];

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "OfflineAudioContext")]
struct OfflineAudioContextConstructorArgs {
    #[webidl(required)]
    channel_count: u32,
    #[webidl(required)]
    length: u32,
    #[webidl(required)]
    sample_rate: f32,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "OfflineAudioContext")]
struct OfflineAudioContextOptionsArgs {
    #[webidl(required, dictionary)]
    options: OfflineAudioContextOptions,
}

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "OfflineAudioContextOptions")]
struct OfflineAudioContextOptions {
    #[webidl(required)]
    length: u32,
    #[webidl(name = "numberOfChannels", default = 1)]
    number_of_channels: u32,
    #[webidl(required, name = "sampleRate")]
    sample_rate: f32,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "AudioBuffer.getChannelData")]
struct AudioBufferGetChannelDataArgs {
    #[webidl(required)]
    channel: f64,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "AudioBuffer")]
struct AudioBufferConstructorArgs {
    #[webidl(required, dictionary)]
    options: AudioBufferOptions,
}

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "AudioBufferOptions")]
struct AudioBufferOptions {
    #[webidl(required)]
    length: u32,
    #[webidl(name = "numberOfChannels", default = 1)]
    number_of_channels: u32,
    #[webidl(required, name = "sampleRate")]
    sample_rate: f32,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "AudioContext.createBuffer")]
struct AudioContextCreateBufferArgs {
    #[webidl(required)]
    number_of_channels: u32,
    #[webidl(required)]
    length: u32,
    #[webidl(required)]
    sample_rate: f32,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "AudioParam.setValueAtTime")]
struct AudioParamSetValueAtTimeArgs {
    #[webidl(required)]
    value: f64,
    #[webidl(required)]
    start_time: f64,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "AnalyserNode.fftSize")]
struct AnalyserFftSizeArgs {
    #[webidl(required)]
    value: u32,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(
    interface = web_api_interfaces::AudioContext,
    constructor_callback = audio_context_constructor_callback,
    constructor_length = 0,
    enumerable
)]
struct AudioContextTemplateDeclaration {
    #[webapi(accessor_property = "baseLatency", getter = base_audio_context_empty_getter)]
    base_latency: (),
    #[webapi(accessor_property = "outputLatency", getter = base_audio_context_empty_getter)]
    output_latency: (),
    #[webapi(accessor_property = "onerror", getter = base_audio_context_empty_getter, setter = base_audio_context_empty_setter)]
    onerror: (),
    #[webapi(method = "close", length = 0, callback = audio_context_close_callback, returns_promise)]
    close: (),
    #[webapi(method = "createMediaElementSource", length = 1, callback = base_audio_context_empty_method)]
    create_media_element_source: (),
    #[webapi(method = "createMediaStreamDestination", length = 0, callback = base_audio_context_empty_method)]
    create_media_stream_destination: (),
    #[webapi(method = "createMediaStreamSource", length = 1, callback = base_audio_context_empty_method)]
    create_media_stream_source: (),
    #[webapi(method = "getOutputTimestamp", length = 0, callback = base_audio_context_empty_method)]
    get_output_timestamp: (),
    #[webapi(method = "resume", length = 0, callback = base_audio_context_empty_method, returns_promise)]
    resume: (),
    #[webapi(method = "suspend", length = 0, callback = base_audio_context_empty_method, returns_promise)]
    suspend: (),
    #[webapi(accessor_property = "playbackStats", getter = base_audio_context_empty_getter)]
    playback_stats: (),
    #[webapi(accessor_property = "sinkId", getter = base_audio_context_empty_getter)]
    sink_id: (),
    #[webapi(accessor_property = "onsinkchange", getter = base_audio_context_empty_getter, setter = base_audio_context_empty_setter)]
    onsinkchange: (),
    #[webapi(method = "setSinkId", length = 1, callback = base_audio_context_empty_method, returns_promise)]
    set_sink_id: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(
    interface = web_api_interfaces::AudioWorkletNode,
    constructor_callback = audio_worklet_node_constructor_callback,
    constructor_length = 2,
    enumerable
)]
struct AudioWorkletNodeTemplateDeclaration {
    #[webapi(accessor_property = "parameters", getter = audio_shape_empty_getter)]
    parameters: (),
    #[webapi(accessor_property, getter = audio_worklet_node_port_getter)]
    port: (),
    #[webapi(accessor_property = "onprocessorerror", getter = audio_shape_empty_getter, setter = audio_shape_empty_setter)]
    onprocessorerror: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BaseAudioContext, enumerable)]
struct BaseAudioContextPrototypeDeclaration {
    #[webapi(accessor_property, getter = base_audio_context_destination_getter)]
    destination: (),
    #[webapi(accessor_property, getter = base_audio_context_sample_rate_getter)]
    sample_rate: (),
    #[webapi(accessor_property, getter = base_audio_context_current_time_getter)]
    current_time: (),
    #[webapi(accessor_property, getter = base_audio_context_listener_getter)]
    listener: (),
    #[webapi(accessor_property, getter = base_audio_context_state_getter)]
    state: (),
    #[webapi(accessor_property = "onstatechange", getter = base_audio_context_empty_getter, setter = base_audio_context_empty_setter)]
    onstatechange: (),
    #[webapi(
        method = "createAnalyser",
        length = 0,
        callback = audio_context_create_analyser_callback
    )]
    create_analyser: (),
    #[webapi(method = "createBiquadFilter", length = 0, callback = biquad::create_biquad_filter)]
    create_biquad_filter: (),
    #[webapi(method = "createBuffer", length = 3, callback = audio_context_create_buffer_callback)]
    create_buffer: (),
    #[webapi(method = "createBufferSource", length = 0, callback = audio_context_create_buffer_source_callback)]
    create_buffer_source: (),
    #[webapi(method = "createChannelMerger", length = 0, callback = base_audio_context_empty_method)]
    create_channel_merger: (),
    #[webapi(method = "createChannelSplitter", length = 0, callback = base_audio_context_empty_method)]
    create_channel_splitter: (),
    #[webapi(method = "createConstantSource", length = 0, callback = base_audio_context_empty_method)]
    create_constant_source: (),
    #[webapi(method = "createConvolver", length = 0, callback = base_audio_context_empty_method)]
    create_convolver: (),
    #[webapi(method = "createDelay", length = 0, callback = base_audio_context_empty_method)]
    create_delay: (),
    #[webapi(
        method = "createDynamicsCompressor",
        length = 0,
        callback = audio_context_create_dynamics_compressor_callback
    )]
    create_dynamics_compressor: (),
    #[webapi(method = "createGain", length = 0, callback = audio_context_create_gain_callback)]
    create_gain: (),
    #[webapi(method = "createIIRFilter", length = 2, callback = base_audio_context_empty_method)]
    create_iir_filter: (),
    #[webapi(
        method = "createOscillator",
        length = 0,
        callback = audio_context_create_oscillator_callback
    )]
    create_oscillator: (),
    #[webapi(method = "createPanner", length = 0, callback = base_audio_context_empty_method)]
    create_panner: (),
    #[webapi(method = "createPeriodicWave", length = 2, callback = base_audio_context_empty_method)]
    create_periodic_wave: (),
    #[webapi(method = "createScriptProcessor", length = 0, callback = audio_context_create_script_processor_callback)]
    create_script_processor: (),
    #[webapi(method = "createStereoPanner", length = 0, callback = base_audio_context_empty_method)]
    create_stereo_panner: (),
    #[webapi(method = "createWaveShaper", length = 0, callback = base_audio_context_empty_method)]
    create_wave_shaper: (),
    #[webapi(method = "decodeAudioData", length = 1, callback = base_audio_context_empty_method, returns_promise)]
    decode_audio_data: (),
    #[webapi(accessor_property = "renderQuantumSize", getter = base_audio_context_empty_getter)]
    render_quantum_size: (),
    #[webapi(accessor_property = "audioWorklet", getter = base_audio_context_empty_getter)]
    audio_worklet: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::OfflineAudioContext, enumerable)]
struct OfflineAudioContextPrototypeDeclaration {
    #[webapi(accessor_property = "oncomplete", getter = offline_audio_context_oncomplete_getter, setter = offline_audio_context_oncomplete_setter)]
    oncomplete: (),
    #[webapi(accessor_property, getter = offline_audio_context_length_getter)]
    length: (),
    #[webapi(method, length = 0, callback = audio_shape_empty_method, returns_promise)]
    resume: (),
    #[webapi(
        method = "startRendering",
        length = 0,
        returns_promise,
        callback = offline_audio_context_start_rendering_callback
    )]
    start_rendering: (),
    #[webapi(method, length = 1, callback = audio_shape_empty_method, returns_promise)]
    suspend: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AudioBufferSourceNode, enumerable)]
struct AudioBufferSourceNodePrototypeDeclaration {
    #[webapi(accessor_property, getter = audio_buffer_source_buffer_getter, setter = audio_buffer_source_buffer_setter)]
    buffer: (),
    #[webapi(accessor_property, name = "playbackRate", getter = audio_buffer_source_playback_rate_getter)]
    playback_rate: (),
    #[webapi(accessor_property, getter = audio_buffer_source_detune_getter)]
    detune: (),
    #[webapi(accessor_property, getter = audio_buffer_source_loop_getter, setter = audio_buffer_source_loop_setter)]
    loop_: (),
    #[webapi(accessor_property, name = "loopStart", getter = audio_buffer_source_loop_start_getter, setter = audio_buffer_source_loop_start_setter)]
    loop_start: (),
    #[webapi(accessor_property, name = "loopEnd", getter = audio_buffer_source_loop_end_getter, setter = audio_buffer_source_loop_end_setter)]
    loop_end: (),
    #[webapi(method, name = "start", length = 0, callback = audio_buffer_source_start_callback)]
    start: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::AudioListener, enumerable)]
struct AudioListenerPrototypeDeclaration {
    #[webapi(accessor_property = "positionX", getter = audio_listener_position_x_getter)]
    position_x: (),
    #[webapi(accessor_property = "positionY", getter = audio_listener_position_y_getter)]
    position_y: (),
    #[webapi(accessor_property = "positionZ", getter = audio_listener_position_z_getter)]
    position_z: (),
    #[webapi(accessor_property = "forwardX", getter = audio_listener_forward_x_getter)]
    forward_x: (),
    #[webapi(accessor_property = "forwardY", getter = audio_listener_forward_y_getter)]
    forward_y: (),
    #[webapi(accessor_property = "forwardZ", getter = audio_listener_forward_z_getter)]
    forward_z: (),
    #[webapi(accessor_property = "upX", getter = audio_listener_up_x_getter)]
    up_x: (),
    #[webapi(accessor_property = "upY", getter = audio_listener_up_y_getter)]
    up_y: (),
    #[webapi(accessor_property = "upZ", getter = audio_listener_up_z_getter)]
    up_z: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::GainNode, enumerable)]
struct GainNodePrototypeDeclaration {
    #[webapi(accessor_property = "gain", getter = gain_node_gain_getter)]
    gain: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ScriptProcessorNode, enumerable)]
struct ScriptProcessorNodePrototypeDeclaration {
    #[webapi(accessor_property = "bufferSize", getter = script_processor_buffer_size_getter)]
    buffer_size: (),
}

pub(in crate::context_bootstrap) fn build_audio_context_constructor_template<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
) -> v8::Local<'s, v8::FunctionTemplate> {
    AudioContextTemplateDeclaration::build(scope)
}

pub(in crate::context_bootstrap) fn build_audio_worklet_node_constructor_template<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
) -> v8::Local<'s, v8::FunctionTemplate> {
    AudioWorkletNodeTemplateDeclaration::build(scope)
}

pub(in crate::context_bootstrap) fn install_web_audio_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    if interface_name == "AudioNode" {
        graph::install(scope, template);
    }
    match interface_name {
        "Worklet" => WorkletPrototypeDeclaration::initialize_prototype_template(
            scope,
            template.prototype_template(scope),
        ),
        "AudioParam" => audio_param::install(scope, template),
        "BiquadFilterNode" => biquad::install(scope, template),
        "BaseAudioContext" => {
            BaseAudioContextPrototypeDeclaration::initialize_prototype_template(
                scope,
                template.prototype_template(scope),
            );
        }
        "OfflineAudioContext" => {
            OfflineAudioContextPrototypeDeclaration::initialize_prototype_template(
                scope,
                template.prototype_template(scope),
            );
        }
        "AudioBufferSourceNode" => {
            AudioBufferSourceNodePrototypeDeclaration::initialize_prototype_template(
                scope,
                template.prototype_template(scope),
            );
        }
        "AudioListener" => {
            AudioListenerPrototypeDeclaration::initialize_prototype_template(
                scope,
                template.prototype_template(scope),
            );
        }
        "GainNode" => {
            GainNodePrototypeDeclaration::initialize_prototype_template(
                scope,
                template.prototype_template(scope),
            );
        }
        "ScriptProcessorNode" => {
            ScriptProcessorNodePrototypeDeclaration::initialize_prototype_template(
                scope,
                template.prototype_template(scope),
            );
        }
        "AnalyserNode" => {
            AnalyserNodePrototypeDeclaration::initialize_prototype_template(
                scope,
                template.prototype_template(scope),
            );
        }
        "OscillatorNode" => {
            OscillatorNodePrototypeDeclaration::initialize_prototype_template(
                scope,
                template.prototype_template(scope),
            );
        }
        "AudioDestinationNode" => {
            AudioDestinationNodePrototypeDeclaration::initialize_prototype_template(
                scope,
                template.prototype_template(scope),
            );
        }
        "AudioBuffer" => {
            AudioBufferPrototypeDeclaration::initialize_prototype_template(
                scope,
                template.prototype_template(scope),
            );
        }
        "DynamicsCompressorNode" => {
            DynamicsCompressorNodePrototypeDeclaration::initialize_prototype_template(
                scope,
                template.prototype_template(scope),
            );
        }
        _ => {}
    }
}

/// 解析 `AudioContextOptions` 并返回采样率，缺省 44100；不合法时抛出 Chrome 同文异常并返回 None。
fn audio_context_requested_sample_rate<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<f64> {
    const PREFIX: &str = "Failed to construct 'AudioContext':";
    if value.is_null_or_undefined() { return Some(44_100.0); }
    let Ok(options) = v8::Local::<v8::Object>::try_from(value) else { throw_type_error(scope, &format!("{PREFIX} The provided value is not of type 'AudioContextOptions'.")); return None; };
    let hint = options.get(scope, v8str(scope, "latencyHint").into())?;
    if !hint.is_undefined() && !hint.is_number() {
        let hint = hint.to_string(scope)?.to_rust_string_lossy(scope);
        if !matches!(hint.as_str(), "balanced" | "interactive" | "playback") {
            throw_type_error(scope, &format!("{PREFIX} Failed to read the 'latencyHint' property from 'AudioContextOptions': The provided value '{hint}' is not a valid enum value of type AudioContextLatencyCategory."));
            return None;
        }
    }
    let rate = options.get(scope, v8str(scope, "sampleRate").into())?;
    if rate.is_undefined() { return Some(44_100.0); }
    let rate = f64::from(rate.number_value(scope)? as f32);
    if !rate.is_finite() { throw_type_error(scope, &format!("{PREFIX} Failed to read the 'sampleRate' property from 'AudioContextOptions': The provided float value is non-finite.")); return None; }
    if !AUDIO_SAMPLE_RATES.contains(&rate) { throw_dom_exception(scope, "NotSupportedError", 9, &format!("{PREFIX} The hardware sample rate provided ({rate}) is outside the range [3000, 768000].")); return None; }
    Some(rate)
}

fn audio_context_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "AudioContext") { return; }

    let Some(sample_rate) = audio_context_requested_sample_rate(scope, args.get(0)) else { return; };
    let context = args.this();
    let destination = audio_destination_node(scope, context);
    let modules = new_web_audio_map_object(scope);
    let listener = audio_listener(scope);
    let module_list = v8::Array::new(scope, 0);
    let processors = new_web_audio_map_object(scope);

    AudioContextObjectDeclaration::new(
        0.0,
        sample_rate,
        "running",
        destination,
        listener,
        modules,
        module_list,
        processors,
    )
    .initialize(scope, context)
    .expect("AudioContext declaration should initialize object");
    rv.set(context.into());
}

pub(in crate::context_bootstrap) fn is_audio_context_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::AudioContext::is_instance(scope, object)
}

fn base_audio_context_empty_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !(web_api_interfaces::BaseAudioContext::is_instance(scope, args.this()) || web_api_interfaces::AudioContext::is_instance(scope, args.this())) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(v8::undefined(scope).into());
}

/// 读取 BaseAudioContext 私有字段；参数为 Realm、receiver、返回槽和 private key；返回字段原值；非法 receiver 抛 TypeError；仅用于原型 getter。
fn base_audio_context_slot_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>, slot: &'static str) {
    if !web_api_interfaces::BaseAudioContext::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if let Some(value) = get_private_value(scope, args.this(), slot) { rv.set(value); }
}

/// 返回当前 destination；参数为 Realm、receiver 与返回槽；返回同一音频节点；非法 receiver 抛 TypeError；不复制对象。
fn base_audio_context_destination_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { base_audio_context_slot_getter(scope, args, rv, AUDIO_CONTEXT_DESTINATION_SLOT); }
/// 返回 sampleRate；参数为 Realm、receiver 与返回槽；返回构造时数值；非法 receiver 抛 TypeError；不查询可覆写 JS 字段。
fn base_audio_context_sample_rate_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { base_audio_context_slot_getter(scope, args, rv, OFFLINE_AUDIO_SAMPLE_RATE_SLOT); }
/// 返回 currentTime；参数为 Realm、receiver 与返回槽；返回当前时间数值；非法 receiver 抛 TypeError；使用原生状态槽。
fn base_audio_context_current_time_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { base_audio_context_slot_getter(scope, args, rv, AUDIO_CONTEXT_CURRENT_TIME_SLOT); }
/// 返回 listener；参数为 Realm、receiver 与返回槽；返回同一 AudioListener；非法 receiver 抛 TypeError；保留对象 identity。
fn base_audio_context_listener_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { base_audio_context_slot_getter(scope, args, rv, AUDIO_CONTEXT_LISTENER_SLOT); }
/// 返回上下文 state；参数为 Realm、receiver 与返回槽；返回状态字符串；非法 receiver 抛 TypeError；所有状态更新必须写入同一槽。
fn base_audio_context_state_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { base_audio_context_slot_getter(scope, args, rv, AUDIO_CONTEXT_STATE_SLOT); }

/// 返回 OfflineAudioContext.length；参数为 Realm、receiver 与返回槽；返回帧数；非法 receiver 抛 TypeError；不在实例写入只读属性。
fn offline_audio_context_length_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::OfflineAudioContext::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if let Some(value) = web_audio_number_slot(scope, args.this(), OFFLINE_AUDIO_LENGTH_SLOT) { rv.set(v8::Number::new(scope, value).into()); }
}

fn audio_destination_max_channel_count_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::AudioDestinationNode::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set_uint32(2);
}

fn oscillator_type_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if let Some(value) = get_private_value(scope, args.this(), "type") { rv.set(value); } else { throw_type_error(scope, "Illegal invocation"); }
}

fn oscillator_type_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::OscillatorNode::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if let Some(value) = args.get(0).to_string(scope) { set_private_value(scope, args.this(), "type", value.into()); }
}

fn audio_param_object_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: &mut v8::ReturnValue<'s, v8::Value>, key: &str, valid: bool) { if !valid { throw_type_error(scope, "Illegal invocation"); return; } if let Some(value) = get_private_value(scope, args.this(), key) { rv.set(value); } }
fn oscillator_frequency_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { let valid = web_api_interfaces::OscillatorNode::is_instance(scope, args.this()); audio_param_object_getter(scope, args, &mut rv, "frequency", valid); }
fn oscillator_detune_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { let valid = web_api_interfaces::OscillatorNode::is_instance(scope, args.this()); audio_param_object_getter(scope, args, &mut rv, "detune", valid); }
fn dynamics_threshold_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { let valid = web_api_interfaces::DynamicsCompressorNode::is_instance(scope, args.this()); audio_param_object_getter(scope, args, &mut rv, "threshold", valid); }
fn dynamics_knee_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { let valid = web_api_interfaces::DynamicsCompressorNode::is_instance(scope, args.this()); audio_param_object_getter(scope, args, &mut rv, "knee", valid); }
fn dynamics_ratio_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { let valid = web_api_interfaces::DynamicsCompressorNode::is_instance(scope, args.this()); audio_param_object_getter(scope, args, &mut rv, "ratio", valid); }
fn dynamics_attack_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { let valid = web_api_interfaces::DynamicsCompressorNode::is_instance(scope, args.this()); audio_param_object_getter(scope, args, &mut rv, "attack", valid); }
fn dynamics_release_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { let valid = web_api_interfaces::DynamicsCompressorNode::is_instance(scope, args.this()); audio_param_object_getter(scope, args, &mut rv, "release", valid); }

fn base_audio_context_empty_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::BaseAudioContext::is_instance(scope, args.this()) && !web_api_interfaces::AudioContext::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); }
}

fn base_audio_context_empty_method<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if web_api_interfaces::BaseAudioContext::is_instance(scope, args.this()) || web_api_interfaces::AudioContext::is_instance(scope, args.this()) { rv.set(v8::undefined(scope).into()); } else { throw_type_error(scope, "Illegal invocation"); }
}

fn audio_context_create_buffer_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !require_base_audio_context(scope, args.this()) { return; }
    let Some(realm)=args.this().get_creation_context(scope) else { return; };let scope=&mut v8::ContextScope::new(scope,realm);
    let Some(parsed) = webidl::parse_args::<AudioContextCreateBufferArgs>(scope, &args) else { return; };
    if let Some(error) = audio_buffer_dimension_error(parsed.number_of_channels, parsed.length, f64::from(parsed.sample_rate)) { throw_dom_exception(scope, "NotSupportedError", 9, &format!("Failed to execute 'createBuffer' on 'BaseAudioContext': {error}")); return; }
    rv.set(build_audio_buffer(scope, parsed.number_of_channels as usize, parsed.length as usize, f64::from(parsed.sample_rate), false).into());
}

fn audio_context_create_buffer_source_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !require_base_audio_context(scope, args.this()) { return; }
    let Some(realm)=args.this().get_creation_context(scope) else { return; };let scope=&mut v8::ContextScope::new(scope,realm);
    let playback_rate = audio_param(scope, 1.0, 0.0, f64::MAX);
    let detune = detune_param(scope);
    let node = AudioBufferSourceNodeObjectDeclaration::new(playback_rate, detune, false, 0.0, 0.0).bind(scope).expect("AudioBufferSourceNode declaration should bind");
    graph::initialize_node(scope, node, args.this()); graph::initialize_source(scope, node); rv.set(node.into());
}

fn audio_context_create_gain_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !require_base_audio_context(scope, args.this()) { return; }
    if let Some(node) = construct::create_audio_node(scope, args.this(), "GainNode") { rv.set(node.into()); }
}

fn audio_context_create_script_processor_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !require_base_audio_context(scope, args.this()) { return; }
    let Some(realm)=args.this().get_creation_context(scope) else { return; };let scope=&mut v8::ContextScope::new(scope,realm);
    let size = args.get(0).uint32_value(scope).unwrap_or(4096) as f64;
    let node = ScriptProcessorNodeObjectDeclaration::new(size).bind(scope).expect("ScriptProcessorNode declaration should bind"); graph::initialize_node(scope, node, args.this()); rv.set(node.into());
}

fn audio_listener<'s>(scope: &mut v8::PinScope<'s, '_>) -> v8::Local<'s, v8::Object> {
    let mut zero = || audio_param(scope, 0.0, -f64::MAX, f64::MAX);
    AudioListenerObjectDeclaration::new(zero(), zero(), zero(), zero(), zero(), zero(), zero(), zero(), zero()).bind(scope).expect("AudioListener declaration should bind")
}

pub(in crate::context_bootstrap) fn audio_buffer_source_start_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::AudioBufferSourceNode::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if get_private_value(scope, args.this(), AUDIO_SOURCE_STARTED_SLOT).map(|value| value.boolean_value(scope)).unwrap_or(false) { throw_dom_exception(scope, "InvalidStateError", 11, "Failed to execute 'start' on 'AudioBufferSourceNode': cannot call start more than once."); return; }
    if graph::scheduled_time(scope, args.get(0), "start", "AudioBufferSourceNode").is_none() { return; }
    set_private_value(scope, args.this(), AUDIO_SOURCE_STARTED_SLOT, v8::Boolean::new(scope, true).into());
    rv.set_undefined();
}

/// 从共享原型启动 oscillator 或 buffer source；参数为 Realm、receiver、start 参数和返回槽；返回 undefined；非法 receiver 抛 TypeError；各节点复用原有一次性状态。
pub(in crate::context_bootstrap) fn audio_scheduled_source_start_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) {
    if web_api_interfaces::OscillatorNode::is_instance(scope, args.this()) { graph::start_source(scope, &args); }
    else if web_api_interfaces::AudioBufferSourceNode::is_instance(scope, args.this()) { audio_buffer_source_start_callback(scope, args, rv); }
    else { throw_type_error(scope, "Illegal invocation"); }
}

/// 停止 oscillator 或 buffer source；尚未启动抛 InvalidStateError，时间非法抛 TypeError 或 RangeError。
/// shortcut: 只记录停止时间并让它参与“是否有声音”的判断，不在停止后派发 `ended`；页面依赖该事件时再接入音频时钟。
pub(in crate::context_bootstrap) fn audio_scheduled_source_stop_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let buffer_source = web_api_interfaces::AudioBufferSourceNode::is_instance(scope, args.this());
    if !buffer_source && !web_api_interfaces::OscillatorNode::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let started = if buffer_source { get_private_value(scope, args.this(), AUDIO_SOURCE_STARTED_SLOT).is_some_and(|value| value.boolean_value(scope)) } else { graph::source_started(scope, args.this()) };
    if !started { throw_dom_exception(scope, "InvalidStateError", 11, "Failed to execute 'stop' on 'AudioScheduledSourceNode': cannot call stop without calling start first."); return; }
    graph::stop_source(scope, &args);
}

/// 映射固定属性到对应私有槽；参数为编译期 WebIDL 属性名；返回槽名；未知名触发不可达分支；调用方仅传已声明键。
fn audio_source_property_slot(key: &'static str) -> &'static str { match key { "buffer" => AUDIO_SOURCE_BUFFER_SLOT, "playbackRate" => AUDIO_SOURCE_PLAYBACK_RATE_SLOT, "detune" => AUDIO_SOURCE_DETUNE_SLOT, "loop" => AUDIO_SOURCE_LOOP_SLOT, "loopStart" => AUDIO_SOURCE_LOOP_START_SLOT, "loopEnd" => AUDIO_SOURCE_LOOP_END_SLOT, _ => unreachable!("known AudioBufferSourceNode property") } }
/// 读取 AudioBufferSourceNode 私有属性；参数为 Realm、receiver、返回槽和固定属性名；返回属性原值；非法 receiver 抛 TypeError；不克隆AudioParam/Buffer。
fn audio_source_property_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>, key: &'static str) { if !web_api_interfaces::AudioBufferSourceNode::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; } if let Some(value) = get_private_value(scope, args.this(), audio_source_property_slot(key)) { rv.set(value); } }
/// 更新 AudioBufferSourceNode 私有属性；参数为 Realm、receiver、固定属性名和值；无返回值；非法 receiver 抛 TypeError；只由原型setter调用。
fn audio_source_property_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, key: &'static str) { if !web_api_interfaces::AudioBufferSourceNode::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; } set_private_value(scope, args.this(), audio_source_property_slot(key), args.get(0)); }
/// 读取 buffer 引用；参数为 Realm、receiver 与返回槽；返回原 AudioBuffer 或 null；非法 receiver 抛 TypeError；保持对象 identity。
pub(in crate::context_bootstrap) fn audio_buffer_source_buffer_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_source_property_getter(scope, args, rv, "buffer"); }
/// 保存 buffer 引用；参数为 Realm、receiver 和待存值；无返回值；非法 receiver 抛 TypeError；保留原对象而不包装。
pub(in crate::context_bootstrap) fn audio_buffer_source_buffer_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) { audio_source_property_setter(scope, args, "buffer"); }
pub(in crate::context_bootstrap) fn audio_buffer_source_playback_rate_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_source_property_getter(scope, args, rv, "playbackRate"); }
pub(in crate::context_bootstrap) fn audio_buffer_source_detune_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_source_property_getter(scope, args, rv, "detune"); }
pub(in crate::context_bootstrap) fn audio_buffer_source_loop_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_source_property_getter(scope, args, rv, "loop"); }
pub(in crate::context_bootstrap) fn audio_buffer_source_loop_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) { audio_source_property_setter(scope, args, "loop"); }
pub(in crate::context_bootstrap) fn audio_buffer_source_loop_start_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_source_property_getter(scope, args, rv, "loopStart"); }
pub(in crate::context_bootstrap) fn audio_buffer_source_loop_start_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) { audio_source_property_setter(scope, args, "loopStart"); }
pub(in crate::context_bootstrap) fn audio_buffer_source_loop_end_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_source_property_getter(scope, args, rv, "loopEnd"); }
pub(in crate::context_bootstrap) fn audio_buffer_source_loop_end_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) { audio_source_property_setter(scope, args, "loopEnd"); }

fn offline_audio_context_oncomplete_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::OfflineAudioContext::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    rv.set(get_private_value(scope, args.this(), OFFLINE_AUDIO_ONCOMPLETE_SLOT).unwrap_or_else(|| v8::null(scope).into()));
}

fn offline_audio_context_oncomplete_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::OfflineAudioContext::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    set_private_value(scope, args.this(), OFFLINE_AUDIO_ONCOMPLETE_SLOT, args.get(0));
}

fn audio_listener_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>, key: &'static str) {
    if !web_api_interfaces::AudioListener::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if let Some(value) = get_private_value(scope, args.this(), key) { rv.set(value); } else { rv.set_undefined(); }
}
pub(in crate::context_bootstrap) fn audio_listener_position_x_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_listener_getter(scope, args, rv, "positionX"); }
pub(in crate::context_bootstrap) fn audio_listener_position_y_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_listener_getter(scope, args, rv, "positionY"); }
pub(in crate::context_bootstrap) fn audio_listener_position_z_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_listener_getter(scope, args, rv, "positionZ"); }
pub(in crate::context_bootstrap) fn audio_listener_forward_x_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_listener_getter(scope, args, rv, "forwardX"); }
pub(in crate::context_bootstrap) fn audio_listener_forward_y_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_listener_getter(scope, args, rv, "forwardY"); }
pub(in crate::context_bootstrap) fn audio_listener_forward_z_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_listener_getter(scope, args, rv, "forwardZ"); }
pub(in crate::context_bootstrap) fn audio_listener_up_x_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_listener_getter(scope, args, rv, "upX"); }
pub(in crate::context_bootstrap) fn audio_listener_up_y_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_listener_getter(scope, args, rv, "upY"); }
pub(in crate::context_bootstrap) fn audio_listener_up_z_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_listener_getter(scope, args, rv, "upZ"); }

/// 读取 AudioBuffer 元数据 private slot；参数为 Realm、receiver、返回槽和固定字段名；返回构造值；非法 receiver 抛 TypeError；字段保持只读。
fn audio_buffer_property_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>, key: &'static str) {
    if !web_api_interfaces::AudioBuffer::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if let Some(value) = get_private_value(scope, args.this(), key) { rv.set(value); }
}

/// 返回 AudioBuffer.length；参数为 Realm、receiver 与返回槽；返回帧数；非法 receiver 抛 TypeError；读取 private backing。
fn audio_buffer_length_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_buffer_property_getter(scope, args, rv, "length"); }
/// 返回 AudioBuffer.sampleRate；参数为 Realm、receiver 与返回槽；返回采样率；非法 receiver 抛 TypeError；读取 private backing。
fn audio_buffer_sample_rate_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_buffer_property_getter(scope, args, rv, "sampleRate"); }
/// 返回 AudioBuffer.duration；参数为 Realm、receiver 与返回槽；返回秒数；非法 receiver 抛 TypeError；读取 private backing。
fn audio_buffer_duration_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, rv: v8::ReturnValue<'s, v8::Value>) { audio_buffer_property_getter(scope, args, rv, "duration"); }
/// 返回 AudioBuffer.numberOfChannels；参数为Realm、brand receiver和返回槽；返回声道数；非法receiver抛TypeError；值来自private backing。
fn audio_buffer_number_of_channels_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::AudioBuffer::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if let Some(value) = get_private_value(scope, args.this(), AUDIO_BUFFER_CHANNEL_COUNT_SLOT).and_then(|value| value.uint32_value(scope)) { rv.set_uint32(value); }
}

/// 返回 AudioWorkletNode.port；参数为 Realm、receiver 与返回槽；返回原 MessagePort；非法 receiver 抛 TypeError；保持 port identity。
fn audio_worklet_node_port_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::AudioWorkletNode::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if let Some(value) = get_private_value(scope, args.this(), AUDIO_WORKLET_NODE_PORT_SLOT) { rv.set(value); }
}

pub(in crate::context_bootstrap) fn gain_node_gain_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { if !web_api_interfaces::GainNode::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; } if let Some(value) = get_private_value(scope, args.this(), "gain") { rv.set(value); } }
pub(in crate::context_bootstrap) fn script_processor_buffer_size_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) { if !web_api_interfaces::ScriptProcessorNode::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; } if let Some(value) = get_private_value(scope, args.this(), SCRIPT_PROCESSOR_BUFFER_SIZE_SLOT) { rv.set(value); } else { rv.set_uint32(0); } }

pub(in crate::context_bootstrap) fn audio_param_map_values_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::AudioParamMap::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let array = v8::Array::new(scope, 0);
    if let Some(iterator) = call_object_method(scope, array.into(), "values", &[]) { rv.set(iterator.into()); } else { rv.set(v8::undefined(scope).into()); }
}

fn audio_shape_empty_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if web_api_interfaces::AudioNode::is_instance(scope, args.this()) { rv.set(v8::undefined(scope).into()); } else { throw_type_error(scope, "Illegal invocation"); }
}

fn audio_shape_empty_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::AudioNode::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); }
}

fn audio_shape_empty_method<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if web_api_interfaces::AudioNode::is_instance(scope, args.this()) { rv.set(v8::undefined(scope).into()); } else { throw_type_error(scope, "Illegal invocation"); }
}

fn audio_context_close_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let context = args.this();
    if !web_api_interfaces::AudioContext::is_instance(scope, context) { throw_type_error(scope, "Illegal invocation"); return; }
    if let Some(module_list) = web_audio_array_slot(scope, context, AUDIO_CONTEXT_MODULE_LIST_SLOT)
    {
        let length = module_list
            .get(scope, v8str(scope, "length").into())
            .and_then(|value| value.uint32_value(scope))
            .unwrap_or(0);
        for index in 0..length {
            let Some(value) = module_list.get_index(scope, index) else {
                continue;
            };
            let Ok(module_state) = v8::Local::<v8::Object>::try_from(value) else {
                continue;
            };
            if !audio_worklet_module_bool_slot(
                scope,
                module_state,
                AUDIO_WORKLET_MODULE_SETTLED_SLOT,
            ) {
                let error = new_dom_exception_value(
                    scope,
                    "AudioWorklet module loading was aborted.",
                    "AbortError",
                );
                settle_audio_worklet_module(scope, module_state, Err(error));
            }
            if let Some(worker) =
                web_audio_object_slot(scope, module_state, AUDIO_WORKLET_MODULE_WORKER_SLOT)
            {
                let _ = call_object_method(scope, worker, "terminate", &[]);
            }
        }
    }

    let modules = new_web_audio_map_object(scope);
    set_private_value(scope, context, AUDIO_CONTEXT_MODULES_SLOT, modules.into());
    let module_list = v8::Array::new(scope, 0);
    set_private_value(
        scope,
        context,
        AUDIO_CONTEXT_MODULE_LIST_SLOT,
        module_list.into(),
    );
    let processors = new_web_audio_map_object(scope);
    set_private_value(
        scope,
        context,
        AUDIO_CONTEXT_PROCESSORS_SLOT,
        processors.into(),
    );
    set_private_value(scope, context, AUDIO_CONTEXT_STATE_SLOT, v8str(scope, "closed").into());

    if let Some(promise) = resolved_undefined_promise(scope) {
        rv.set(promise.into());
    } else {
        rv.set(v8::undefined(scope).into());
    }
}

