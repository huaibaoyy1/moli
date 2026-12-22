fn dynamics_compressor_reduction_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let value = web_audio_number_slot(scope, args.this(), DYNAMICS_COMPRESSOR_REDUCTION_SLOT)
        .unwrap_or(0.0);
    rv.set(v8::Number::new(scope, value).into());
}

pub(in crate::context_bootstrap) fn offline_audio_context_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !args.is_construct_call() {
        throw_type_error(
            scope,
            "Failed to construct 'OfflineAudioContext': Please use the 'new' operator.",
        );
        return;
    }

    const PREFIX: &str = "Failed to construct 'OfflineAudioContext':";
    let (channel_count, length, sample_rate) = match args.length() {
        0 => { throw_type_error(scope, &format!("{PREFIX} 1 argument required, but only 0 present.")); return; }
        1 => {
            let Some(parsed) = webidl::parse_args::<OfflineAudioContextOptionsArgs>(scope, &args) else { return; };
            (parsed.options.number_of_channels, parsed.options.length, f64::from(parsed.options.sample_rate))
        }
        2 => { throw_type_error(scope, &format!("{PREFIX} Overload resolution failed.")); return; }
        _ => {
            let Some(parsed) = webidl::parse_args::<OfflineAudioContextConstructorArgs>(scope, &args) else { return; };
            (parsed.channel_count, parsed.length, f64::from(parsed.sample_rate))
        }
    };
    let error = if !(1..=32).contains(&channel_count) { Some(format!("The number of channels provided ({channel_count}) is outside the range [1, 32].")) }
        else if length == 0 { Some("The number of frames provided (0) is less than the minimum bound (1).".to_owned()) }
        else if !AUDIO_SAMPLE_RATES.contains(&sample_rate) { Some(format!("The sampleRate provided ({sample_rate}) is outside the range [3000, 768000].")) }
        else { None };
    if let Some(error) = error { throw_dom_exception(scope, "NotSupportedError", 9, &format!("{PREFIX} {error}")); return; }
    let (channel_count, length) = (f64::from(channel_count), f64::from(length));

    let context = args.this();
    let destination = audio_destination_node(scope, context);
    let compressors = v8::Array::new(scope, 0);
    let modules = new_web_audio_map_object(scope);
    let module_list = v8::Array::new(scope, 0);
    let processors = new_web_audio_map_object(scope);
    set_private_value(scope, context, AUDIO_CONTEXT_MODULES_SLOT, modules.into());
    set_private_value(
        scope,
        context,
        AUDIO_CONTEXT_MODULE_LIST_SLOT,
        module_list.into(),
    );
    set_private_value(
        scope,
        context,
        AUDIO_CONTEXT_PROCESSORS_SLOT,
        processors.into(),
    );
    OfflineAudioContextObjectDeclaration::new(
        0.0,
        length,
        sample_rate,
        channel_count,
        compressors,
        OFFLINE_AUDIO_LISTENERS_SLOT,
        "suspended",
        destination,
    )
    .initialize(scope, context)
    .expect("OfflineAudioContext declaration should initialize object");
    rv.set(context.into());
}

pub(in crate::context_bootstrap) fn audio_buffer_get_channel_data_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let buffer = args.this();
    let Some(parsed) = webidl::parse_args::<AudioBufferGetChannelDataArgs>(scope, &args) else {
        return;
    };
    let requested_channel = parsed.channel.trunc();
    let Some(channels) = web_audio_array_slot(scope, buffer, OFFLINE_AUDIO_BUFFER_SLOT) else {
        throw_type_error(scope, "Illegal invocation: expected an AudioBuffer.");
        return;
    };
    if !requested_channel.is_finite() || requested_channel < 0.0 || requested_channel >= channels.length() as f64 {
        throw_dom_exception(
            scope,
            "IndexSizeError",
            1,
            &format!("Failed to execute 'getChannelData' on 'AudioBuffer': channel index ({requested_channel}) exceeds number of channels ({})", channels.length()),
        );
        return;
    }
    let Some(data) = channels.get_index(scope, requested_channel as u32) else { rv.set_undefined(); return; };
    rv.set(data.into());
}

fn require_base_audio_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> bool {
    if web_api_interfaces::BaseAudioContext::is_instance(scope, object) {
        return true;
    }
    throw_type_error(scope, "Illegal invocation: expected a BaseAudioContext.");
    false
}

fn audio_context_create_oscillator_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !require_base_audio_context(scope, args.this()) {
        return;
    }
    let Some(realm) = args.this().get_creation_context(scope) else { return; };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let nyquist = audio_context_sample_rate(scope, args.this()) / 2.0;
    let frequency = audio_param(scope, 440.0, -nyquist, nyquist);
    let detune = detune_param(scope);
    let node = OscillatorNodeObjectDeclaration::new("sine", frequency, detune)
        .bind(scope)
        .expect("OscillatorNode declaration should bind");
    graph::initialize_node(scope, node, args.this());
    graph::initialize_source(scope, node);
    rv.set(node.into());
}

fn audio_context_create_dynamics_compressor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !require_base_audio_context(scope, args.this()) {
        return;
    }
    let Some(realm) = args.this().get_creation_context(scope) else { return; };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let threshold = audio_param(scope, -24.0, -100.0, 0.0);
    let knee = audio_param(scope, 30.0, 0.0, 40.0);
    let ratio = audio_param(scope, 12.0, 1.0, 20.0);
    let attack = audio_param(scope, 0.003, 0.0, 1.0);
    let release = audio_param(scope, 0.25, 0.0, 1.0);
    let node =
        DynamicsCompressorNodeObjectDeclaration::new(threshold, knee, ratio, attack, release, 0.0)
            .bind(scope)
            .expect("DynamicsCompressorNode declaration should bind");
    graph::initialize_node(scope, node, args.this());
    remember_context_compressor(scope, args.this(), node);
    rv.set(node.into());
}

fn audio_context_create_analyser_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !require_base_audio_context(scope, args.this()) {
        return;
    }
    let Some(realm) = args.this().get_creation_context(scope) else { return; };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let node = AnalyserNodeObjectDeclaration::new(2048.0, -100.0, -30.0, 0.8)
        .bind(scope)
        .expect("AnalyserNode declaration should bind");
    graph::initialize_node(scope, node, args.this());
    rv.set(node.into());
}

fn offline_audio_context_start_rendering_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let context = args.this();
    let Some(realm) = context.get_creation_context(scope) else { return; };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let length = web_audio_number_slot(scope, context, OFFLINE_AUDIO_LENGTH_SLOT)
        .and_then(float_to_usize)
        .unwrap_or(44_100);
    let sample_rate =
        web_audio_number_slot(scope, context, OFFLINE_AUDIO_SAMPLE_RATE_SLOT).unwrap_or(44_100.0);
    let channels = web_audio_number_slot(scope, context, OFFLINE_AUDIO_CHANNEL_COUNT_SLOT)
        .and_then(float_to_usize)
        .unwrap_or(1);
    let native = crate::audio_rendering::for_object(scope, context);
    let has_input = native && graph::prepare_offline_render(scope, context, length as f64 / sample_rate);
    let rendered_buffer = build_audio_buffer(scope, channels, length, sample_rate, has_input);
    let closed = v8str(scope, "closed");
    set_private_value(scope, context, AUDIO_CONTEXT_STATE_SLOT, closed.into());

    let payload = OfflineAudioCompletePayloadDeclaration::new(context, rendered_buffer)
        .bind(scope)
        .expect("OfflineAudio complete payload declaration should bind");
    if let Some(callback) = v8::Function::builder(offline_audio_context_complete_microtask_callback)
        .data(payload.into())
        .build(scope)
    {
        scope.enqueue_microtask(callback);
    }

    if let Some(resolver) = v8::PromiseResolver::new(scope) {
        let promise = resolver.get_promise(scope);
        let _ = resolver.resolve(scope, rendered_buffer.into());
        rv.set(promise.into());
        return;
    }
    rv.set(v8::undefined(scope).into());
}

fn offline_audio_context_complete_microtask_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Ok(payload) = v8::Local::<v8::Object>::try_from(args.data()) else {
        return;
    };
    let Some(context) = web_audio_object_slot(scope, payload, OFFLINE_AUDIO_COMPLETE_CONTEXT_SLOT)
    else {
        return;
    };
    let Some(rendered_buffer) =
        web_audio_object_slot(scope, payload, OFFLINE_AUDIO_COMPLETE_BUFFER_SLOT)
    else {
        return;
    };
    if crate::audio_rendering::for_object(scope, context) { mark_context_compressors_rendered(scope, context); }

    let Some(realm) = context.get_creation_context(scope) else {
        return;
    };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let Some(event) = events::audio::new_offline_audio_completion_event(scope, rendered_buffer)
    else {
        return;
    };
    let _ = dispatch_simple_event_target_event(
        scope,
        context,
        OFFLINE_AUDIO_LISTENERS_SLOT,
        "complete",
        event,
    );
}

fn remember_context_compressor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
    node: v8::Local<'s, v8::Object>,
) {
    let Some(compressors) = web_audio_object_slot(scope, context, OFFLINE_AUDIO_COMPRESSORS_SLOT)
    else {
        return;
    };
    let length = compressors
        .get(scope, v8str(scope, "length").into())
        .and_then(|value| value.uint32_value(scope))
        .unwrap_or(0);
    let _ = compressors.set_index(scope, length, node.into());
}

fn mark_context_compressors_rendered<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
) {
    let Some(compressors) = web_audio_object_slot(scope, context, OFFLINE_AUDIO_COMPRESSORS_SLOT)
    else {
        return;
    };
    let length = compressors
        .get(scope, v8str(scope, "length").into())
        .and_then(|value| value.uint32_value(scope))
        .unwrap_or(0);
    for index in 0..length {
        let Some(value) = compressors.get_index(scope, index) else {
            continue;
        };
        let Ok(node) = v8::Local::<v8::Object>::try_from(value) else {
            continue;
        };
        let reduction = if graph::rendered_with_input(scope, node) {
            SYNTHETIC_COMPRESSOR_REDUCTION
        } else {
            0.0
        };
        set_web_audio_number_slot(scope, node, DYNAMICS_COMPRESSOR_REDUCTION_SLOT, reduction);
    }
}

fn audio_node_connect_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(destination) = graph::connect(scope, &args) {
        rv.set(destination.into());
    }
}

fn audio_node_disconnect_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    graph::disconnect(scope, &args);
}

fn analyser_get_float_frequency_data_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    copy_analyser_data(scope, &args, AnalyserData::FloatFrequency);
}

fn analyser_get_float_time_domain_data_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    copy_analyser_data(scope, &args, AnalyserData::FloatTimeDomain);
}

fn analyser_get_byte_frequency_data_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    copy_analyser_data(scope, &args, AnalyserData::ByteFrequency);
}

fn analyser_get_byte_time_domain_data_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    copy_analyser_data(scope, &args, AnalyserData::ByteTimeDomain);
}

fn analyser_fft_size<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<u32> {
    let Some(size) = web_audio_number_slot(scope, object, ANALYSER_FFT_SIZE_SLOT) else {
        throw_type_error(scope, "Illegal invocation: expected an AnalyserNode.");
        return None;
    };
    Some(size as u32)
}

fn analyser_fft_size_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(size) = analyser_fft_size(scope, args.this()) {
        rv.set_uint32(size);
    }
}

fn analyser_fft_size_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    if analyser_fft_size(scope, args.this()).is_none() {
        return;
    }
    let Some(parsed) = webidl::parse_args::<AnalyserFftSizeArgs>(scope, &args) else {
        return;
    };
    if !(32..=32768).contains(&parsed.value) || !parsed.value.is_power_of_two() {
        throw_dom_exception(
            scope,
            "IndexSizeError",
            1,
            "AnalyserNode.fftSize must be a power of two between 32 and 32768.",
        );
        return;
    }
    set_web_audio_number_slot(
        scope,
        args.this(),
        ANALYSER_FFT_SIZE_SLOT,
        parsed.value as f64,
    );
}

fn analyser_frequency_bin_count_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(size) = analyser_fft_size(scope, args.this()) {
        rv.set_uint32(size / 2);
    }
}

fn analyser_metadata_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
    slot: &'static str,
) {
    if let Some(value) = web_audio_number_slot(scope, args.this(), slot) {
        rv.set(v8::Number::new(scope, value).into());
    } else {
        throw_type_error(scope, "Illegal invocation: expected an AnalyserNode.");
    }
}

fn analyser_metadata_setter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    slot: &'static str,
) {
    if web_audio_number_slot(scope, args.this(), slot).is_none() {
        throw_type_error(scope, "Illegal invocation: expected an AnalyserNode.");
        return;
    }
    let Some(value) = args.get(0).number_value(scope) else {
        return;
    };
    if !value.is_finite() {
        throw_range_error(scope, "AnalyserNode metadata must be finite.");
        return;
    }
    set_web_audio_number_slot(scope, args.this(), slot, value);
}

fn analyser_min_decibels_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    analyser_metadata_getter(scope, args, rv, "minDecibels");
}

fn analyser_min_decibels_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    analyser_metadata_setter(scope, args, "minDecibels");
}

fn analyser_max_decibels_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    analyser_metadata_getter(scope, args, rv, "maxDecibels");
}

fn analyser_max_decibels_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    analyser_metadata_setter(scope, args, "maxDecibels");
}

fn analyser_smoothing_time_constant_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    analyser_metadata_getter(scope, args, rv, "smoothingTimeConstant");
}

fn analyser_smoothing_time_constant_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'s, v8::Value>,
) {
    analyser_metadata_setter(scope, args, "smoothingTimeConstant");
}

enum AnalyserData {
    FloatFrequency,
    FloatTimeDomain,
    ByteFrequency,
    ByteTimeDomain,
}

fn copy_analyser_data<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    kind: AnalyserData,
) {
    let Some(fft_size) = analyser_fft_size(scope, args.this()) else {
        return;
    };
    let array: Option<v8::Local<v8::TypedArray>> = match kind {
        AnalyserData::FloatFrequency | AnalyserData::FloatTimeDomain => {
            v8::Local::<v8::Float32Array>::try_from(args.get(0))
                .ok()
                .map(Into::into)
        }
        AnalyserData::ByteFrequency | AnalyserData::ByteTimeDomain => {
            v8::Local::<v8::Uint8Array>::try_from(args.get(0))
                .ok()
                .map(Into::into)
        }
    };
    let Some(array) = array else {
        let message = match kind {
            AnalyserData::FloatFrequency | AnalyserData::FloatTimeDomain => {
                "AnalyserNode data argument must be a Float32Array."
            }
            AnalyserData::ByteFrequency | AnalyserData::ByteTimeDomain => {
                "AnalyserNode data argument must be a Uint8Array."
            }
        };
        throw_type_error(scope, message);
        return;
    };
    if let Some(store) = array.get_backing_store()
        && (store.is_shared() || store.is_resizable_by_user_javascript())
    {
        throw_type_error(
            scope,
            "AnalyserNode data requires a non-shared, fixed-length buffer.",
        );
        return;
    }
    let Some(realm) = args.this().get_creation_context(scope) else { return; };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let source_length = match kind {
        AnalyserData::FloatFrequency | AnalyserData::ByteFrequency => fft_size / 2,
        AnalyserData::FloatTimeDomain | AnalyserData::ByteTimeDomain => fft_size,
    };
    // Use the intrinsic view length, not a user-overridable JS property. The
    // validated fftSize bounds the work, and excess destination entries stay intact.
    let length = array.length().min(source_length as usize);
    let native = crate::audio_rendering::for_object(scope, args.this());
    let has_input = native && graph::rendered_with_input(scope, args.this());
    let profile_values = profile::values(profile::cap_value(scope, "audio", &["analyser"]));
    for index in 0..length {
        // The existing connected-input profile is still synthetic, not an FFT.
        // Never expose it before rendering or for a graph with no started source.
        let profile_fill = profile_values
            .as_ref()
            .and_then(|values| values.get(index).copied());
        let fill = match kind {
            _ if profile_fill.is_some() => profile_fill.unwrap_or(0.0),
            _ if !native => 0.0,
            AnalyserData::FloatFrequency if !has_input => f64::NEG_INFINITY,
            AnalyserData::FloatFrequency => SYNTHETIC_ANALYSER_FREQUENCY_BINS
                .get(index)
                .or_else(|| SYNTHETIC_ANALYSER_FREQUENCY_BINS.last())
                .copied()
                .unwrap_or(-100.0),
            AnalyserData::FloatTimeDomain | AnalyserData::ByteFrequency => 0.0,
            AnalyserData::ByteTimeDomain => 128.0,
        };
        let value = v8::Number::new(scope, fill);
        if array.set_index(scope, index as u32, value.into()).is_none() {
            return;
        }
    }
}

fn audio_param_set_value_at_time_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let param = args.this();
    let Some(parsed) = webidl::parse_args::<AudioParamSetValueAtTimeArgs>(scope, &args) else {
        return;
    };
    let _ = parsed.start_time;
    audio_param::set_value(scope, param, parsed.value);
    rv.set(param.into());
}

fn audio_context_sample_rate<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
) -> f64 {
    // Realtime contexts currently have a fixed 44.1 kHz sample rate. Do not
    // consult an overridable JS property when constructing native parameters.
    web_audio_number_slot(scope, context, OFFLINE_AUDIO_SAMPLE_RATE_SLOT).unwrap_or(44_100.0)
}

fn web_audio_number_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Option<f64> {
    get_private_value(scope, object, slot).and_then(|value| value.number_value(scope))
}

fn web_audio_object_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Option<v8::Local<'s, v8::Object>> {
    get_private_value(scope, object, slot)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

fn web_audio_array_slot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Option<v8::Local<'s, v8::Array>> {
    get_private_value(scope, object, slot)
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
}

fn set_web_audio_number_slot(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    slot: &'static str,
    value: f64,
) {
    let value = v8::Number::new(scope, value);
    set_private_value(scope, object, slot, value.into());
}

fn audio_destination_node<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Object> {
    let node = AudioDestinationNodeObjectDeclaration::default()
        .bind(scope)
        .expect("AudioDestinationNode declaration should bind");
    graph::initialize_node(scope, node, context);
    graph::set_destination(scope, context, node);
    node
}

fn build_audio_buffer<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    channel_count: usize,
    length: usize,
    sample_rate: f64,
    has_input: bool,
) -> v8::Local<'s, v8::Object> {
    let channel_data = v8::Array::new(scope, channel_count as i32);
    for channel in 0..channel_count {
        let data = build_channel_data_view(scope, length, has_input && channel == 0, channel == 0);
        let _ = channel_data.set_index(scope, channel as u32, data.into());
    }
    AudioBufferObjectDeclaration::new(
        length as f64,
        sample_rate,
        (length as f64) / sample_rate.max(1.0),
        channel_count as u32,
        channel_data,
    )
    .bind(scope)
    .expect("AudioBuffer declaration should bind")
}

/// 构造标准 AudioBuffer；参数为当前Realm、new receiver和AudioBufferOptions字典；返回带原生brand的AudioBuffer；必需字段缺失抛TypeError，尺寸/采样率越界抛NotSupportedError；每个声道返回独立Float32Array。
pub(in crate::context_bootstrap) fn audio_buffer_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !args.is_construct_call() { throw_type_error(scope, "Failed to construct 'AudioBuffer': Please use the 'new' operator."); return; }
    let Some(parsed) = webidl::parse_args::<AudioBufferConstructorArgs>(scope, &args) else { return; };
    let options = parsed.options;
    if let Some(error) = audio_buffer_dimension_error(options.number_of_channels, options.length, f64::from(options.sample_rate)) {
        throw_dom_exception(scope, "NotSupportedError", 9, &format!("Failed to construct 'AudioBuffer': {error}"));
        return;
    }
    let buffer = build_audio_buffer(scope, options.number_of_channels as usize, options.length as usize, f64::from(options.sample_rate), false);
    let Some(prototype) = args.this().get_prototype(scope) else { return; };
    if buffer.set_prototype(scope, prototype) != Some(true) { return; }
    rv.set(buffer.into());
}

/// 音频接口接受的采样率范围，与 Chrome 154 一致。
const AUDIO_SAMPLE_RATES: std::ops::RangeInclusive<f64> = 3_000.0..=768_000.0;

/// 检查 AudioBuffer 尺寸；不合法时返回与 Chrome 相同的说明，调用方补上接口前缀。
fn audio_buffer_dimension_error(number_of_channels: u32, length: u32, sample_rate: f64) -> Option<String> {
    if !(1..=32).contains(&number_of_channels) { return Some(format!("The number of channels provided ({number_of_channels}) is outside the range [1, 32].")); }
    if !AUDIO_SAMPLE_RATES.contains(&sample_rate) { return Some(format!("The sample rate provided ({sample_rate}) is outside the range [3000, 768000].")); }
    (length == 0).then(|| "The number of frames provided (0) is less than or equal to the minimum bound (0).".to_owned())
}

/// `copyFromChannel` / `copyToChannel`：在声道数据与目标数组之间复制重叠部分；回调数据为真表示写入声道。
fn audio_buffer_copy_channel_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let to_channel = args.data().is_true();
    let prefix = format!("Failed to execute '{}' on 'AudioBuffer':", if to_channel { "copyToChannel" } else { "copyFromChannel" });
    let Some(channels) = web_audio_array_slot(scope, args.this(), OFFLINE_AUDIO_BUFFER_SLOT) else { throw_type_error(scope, "Illegal invocation"); return; };
    if args.length() < 2 { throw_type_error(scope, &format!("{prefix} 2 arguments required, but only {} present.", args.length())); return; }
    let Ok(array) = v8::Local::<v8::Float32Array>::try_from(args.get(0)) else { throw_type_error(scope, &format!("{prefix} parameter 1 is not of type 'Float32Array'.")); return; };
    let (Some(channel), Some(start)) = (args.get(1).int32_value(scope), args.get(2).uint32_value(scope)) else { return; };
    let data = u32::try_from(channel).ok().filter(|channel| *channel < channels.length()).and_then(|channel| channels.get_index(scope, channel)).and_then(|data| v8::Local::<v8::Float32Array>::try_from(data).ok());
    let Some(data) = data else {
        throw_dom_exception(scope, "IndexSizeError", 1, &format!("{prefix} The channelNumber provided ({channel}) is outside the range [0, {}].", channels.length().saturating_sub(1)));
        return;
    };
    let offset = (start as usize).saturating_mul(4).min(data.byte_length());
    let (source, target, from, to) = if to_channel { (array, data, 0, offset) } else { (data, array, offset, 0) };
    let mut bytes = vec![0; source.byte_length()];
    source.copy_contents(&mut bytes);
    let length = (bytes.len() - from).min(target.byte_length() - to);
    let pointer = target.data();
    if length == 0 || pointer.is_null() { return; }
    // SAFETY: `pointer` 指向目标视图起始处，`to + length` 不超过其字节长度；源数据已先复制到独立缓冲，不存在重叠。
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr().add(from), pointer.cast::<u8>().add(to), length); }
}

fn build_channel_data_view<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    length: usize,
    has_input: bool,
    apply_profile: bool,
) -> v8::Local<'s, v8::Object> {
    let owner = scope.get_current_context().global(scope);
    let native = crate::audio_rendering::for_object(scope, owner);
    let mut bytes = if native && has_input {
        synthetic_audio_samples(length).into_iter().flat_map(f32::to_le_bytes).collect::<Vec<_>>()
    } else { vec![0; length * std::mem::size_of::<f32>()] };
    if apply_profile && let Some(values) = profile::values(profile::cap_value(scope, "audio", &["offline"]))
        .or_else(|| profile::values(profile::cap_value(scope, "audio", &["readings"])))
        .or_else(|| profile::values(profile::cap_value(scope, "canvas", &["Audioredings"])))
    {
        // 未计算区间维持零；只写配置覆盖部分，避免先生成整段波形再复制为字节。
        if values.len() > 1 {
            for (index, sample) in values.into_iter().take(length).enumerate() {
                let sample = if sample.is_nan() { f32::from_bits(0xffc0_0000) } else { sample as f32 };
                bytes[index * 4..index * 4 + 4].copy_from_slice(&sample.to_le_bytes());
            }
        } else if let Some(sample) = values.first().copied().filter(|value| value.is_finite()) {
            if length > 4500 { bytes[4500 * 4..4501 * 4].copy_from_slice(&(sample as f32).to_le_bytes()); }
        }
    }
    let backing_store = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
    let buffer = v8::ArrayBuffer::with_backing_store(scope, &backing_store);
    let view = v8::Float32Array::new(scope, buffer, 0, length)
        .expect("Float32Array construction should succeed");
    view.into()
}

fn synthetic_audio_samples(length: usize) -> Vec<f32> {
    let mut samples = vec![0.0_f32; length];
    let (start, end) = if length >= 5_000 {
        (4_500, 5_000)
    } else {
        (0, length)
    };
    let window_len = end.saturating_sub(start);
    if window_len == 0 {
        return samples;
    }

    let mut weights = Vec::with_capacity(window_len);
    for index in 0..window_len {
        let x = index as f64;
        let weight = (x * 0.137).sin().abs() + 0.31 * (x * 0.053).cos().abs() + 0.07;
        weights.push(weight);
    }
    let total = weights.iter().sum::<f64>().max(f64::EPSILON);
    let target_sum = TARGET_AUDIO_FINGERPRINT_SUM * (window_len as f64 / 500.0).min(1.0);
    let scale = target_sum / total;
    for (index, weight) in weights.into_iter().enumerate() {
        let signed = if index % 2 == 0 { weight } else { -weight };
        samples[start + index] = (signed * scale) as f32;
    }
    samples
}

fn float_to_usize(value: f64) -> Option<usize> {
    if !value.is_finite() || value < 0.0 || value.fract() != 0.0 {
        return None;
    }
    usize::try_from(value as u64).ok()
}
