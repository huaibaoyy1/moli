//! Minimal connection/start bookkeeping for the existing audio backend.
//!
//! Reachability can establish silence without pretending to implement DSP. Keep
//! connections in native slots, handle cycles, and snapshot input availability
//! before completion callbacks can disconnect or reconnect nodes.

use super::*;

const CONTEXT: &str = "__moliAudioNodeContext";
const STARTED: &str = "__moliAudioSourceStarted";
const ANALYSERS: &str = "__moliAudioContextActiveAnalysers";
const DESTINATION: &str = "__moliAudioContextDestination";
const INPUTS: &str = "__moliAudioNodeInputs";
/// 源节点的连接表，每项为 `[目标, 输出端口, 输入端口]`；目标是 `AudioParam` 时没有输入端口。
const CONNECTIONS: &str = "__moliAudioNodeConnections";
const INPUT_PORTS: &str = "__moliAudioNodeInputPorts";
const OUTPUT_PORTS: &str = "__moliAudioNodeOutputPorts";
const CHANNEL_COUNT: &str = "__moliAudioNodeChannelCount";
const CHANNEL_COUNT_MODE: &str = "__moliAudioNodeChannelCountMode";
const CHANNEL_INTERPRETATION: &str = "__moliAudioNodeChannelInterpretation";

pub(super) const COUNT_MODES: &[&str] = &["max", "clamped-max", "explicit"];
pub(super) const INTERPRETATIONS: &[&str] = &["speakers", "discrete"];
const START_TIME: &str = "__moliAudioSourceStartTime";
const STOP_TIME: &str = "__moliAudioSourceStopTime";
const RENDERED_INPUT: &str = "__moliAudioNodeRenderedInput";

#[derive(WebApiFunctionTemplate)]
#[webapi(name = "AudioNode", enumerable)]
struct AudioNodePrototypeDeclaration {
    #[webapi(accessor_property, getter = context_getter)]
    context: (),
    #[webapi(accessor_property, getter = node_number_of_inputs_getter)]
    number_of_inputs: (),
    #[webapi(accessor_property, getter = node_number_of_outputs_getter)]
    number_of_outputs: (),
    #[webapi(accessor_property, getter = node_channel_count_getter, setter = node_channel_count_setter)]
    channel_count: (),
    #[webapi(accessor_property = "channelCountMode", getter = node_channel_count_mode_getter, setter = node_channel_count_mode_setter)]
    channel_count_mode: (),
    #[webapi(accessor_property = "channelInterpretation", getter = node_channel_interpretation_getter, setter = node_channel_interpretation_setter)]
    channel_interpretation: (),
    #[webapi(method, length = 1, callback = audio_node_connect_callback)]
    connect: (),
    #[webapi(method, length = 0, callback = audio_node_disconnect_callback)]
    disconnect: (),
}

pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    AudioNodePrototypeDeclaration::initialize_prototype_template(
        scope,
        template.prototype_template(scope),
    );
}

fn context_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(context) = require_node_context(scope, args.this()) {
        rv.set(context.into());
    }
}

/// 节点的接口名；不是音频节点时返回空串。
fn interface<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>) -> &'static str {
    moli_webapi_declare::web_api_object_type(scope, node).map_or("", |interface| interface.name())
}

/// 接口默认的输入端口数、输出端口数、声道数与声道模式。
fn defaults(interface: &str) -> (u32, u32, u32, &'static str) {
    match interface {
        "AudioBufferSourceNode" | "ConstantSourceNode" | "MediaElementAudioSourceNode" | "MediaStreamAudioSourceNode" | "OscillatorNode" => (0, 1, 2, "max"),
        "AudioDestinationNode" | "MediaStreamAudioDestinationNode" => (1, 0, 2, "explicit"),
        "ChannelMergerNode" => (6, 1, 1, "explicit"),
        "ChannelSplitterNode" => (1, 6, 6, "explicit"),
        "ConvolverNode" | "DynamicsCompressorNode" | "PannerNode" | "StereoPannerNode" => (1, 1, 2, "clamped-max"),
        "ScriptProcessorNode" => (1, 1, 2, "explicit"),
        _ => (1, 1, 2, "max"),
    }
}

fn stored_number<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, slot: &'static str) -> Option<u32> {
    web_audio_number_slot(scope, node, slot).map(|value| value as u32)
}

fn stored_text<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, slot: &'static str) -> Option<String> {
    get_private_value(scope, node, slot).map(|value| value.to_rust_string_lossy(scope))
}

/// 节点的输入与输出端口数。
fn ports<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>) -> (u32, u32) {
    let (inputs, outputs, ..) = defaults(interface(scope, node));
    (stored_number(scope, node, INPUT_PORTS).unwrap_or(inputs), stored_number(scope, node, OUTPUT_PORTS).unwrap_or(outputs))
}

/// 指定分离、合并节点的端口数；分离节点的声道数与输出端口数相同。
pub(super) fn set_ports(scope: &mut v8::PinScope<'_, '_>, node: v8::Local<'_, v8::Object>, inputs: Option<u32>, outputs: Option<u32>) {
    if let Some(inputs) = inputs { set_web_audio_number_slot(scope, node, INPUT_PORTS, f64::from(inputs)); }
    if let Some(outputs) = outputs {
        set_web_audio_number_slot(scope, node, OUTPUT_PORTS, f64::from(outputs));
        force_channel_count(scope, node, outputs);
    }
}

/// 不经校验写入声道数，供创建节点时使用。
pub(super) fn force_channel_count(scope: &mut v8::PinScope<'_, '_>, node: v8::Local<'_, v8::Object>, count: u32) {
    set_web_audio_number_slot(scope, node, CHANNEL_COUNT, f64::from(count));
}

fn channel_count<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>) -> u32 {
    let (_, _, count, _) = defaults(interface(scope, node));
    stored_number(scope, node, CHANNEL_COUNT).unwrap_or(count)
}

fn channel_count_mode<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>) -> String {
    let (_, _, _, mode) = defaults(interface(scope, node));
    stored_text(scope, node, CHANNEL_COUNT_MODE).unwrap_or_else(|| mode.to_owned())
}

/// 设置声道数；节点不允许该值时抛异常并返回 `None`。
pub(super) fn set_channel_count<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, count: u32) -> Option<()> {
    let current = channel_count(scope, node);
    let error = match interface(scope, node) {
        "ChannelSplitterNode" => (count != current).then(|| ("InvalidStateError", 11, format!("ChannelSplitter: channelCount cannot be changed from {current}"))),
        "ChannelMergerNode" => (count != current).then(|| ("InvalidStateError", 11, format!("ChannelMerger: channelCount cannot be changed from {current}"))),
        "ScriptProcessorNode" => (count != current).then(|| ("NotSupportedError", 9, format!("channelCount cannot be changed from {current} to {count}"))),
        "ConvolverNode" | "DynamicsCompressorNode" | "PannerNode" | "StereoPannerNode" => (!(1..=2).contains(&count)).then(|| ("NotSupportedError", 9, format!("The channelCount provided ({count}) is outside the range [1, 2]."))),
        // 只有实时上下文受输出设备限制，离线上下文按普通节点的范围检查。
        "AudioDestinationNode" if !is_offline_destination(scope, node) => {
            let maximum = max_channel_count(scope, node);
            if count == 0 { Some(("NotSupportedError", 9, "The channel count cannot be set to 0.".to_owned())) }
            else { (count > maximum).then(|| ("IndexSizeError", 1, format!("The channel count provided ({count}) is outside the range [1, {maximum}]."))) }
        }
        _ => (!(1..=32).contains(&count)).then(|| ("NotSupportedError", 9, format!("The channel count provided ({count}) is outside the range [1, 32]."))),
    };
    if let Some((name, code, message)) = error { throw_dom_exception(scope, name, code, &message); return None; }
    force_channel_count(scope, node, count);
    Some(())
}

/// 设置声道模式；`mode` 须是合法枚举值，节点不允许该值时抛异常并返回 `None`。
pub(super) fn set_channel_count_mode<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, mode: &str) -> Option<()> {
    let error = match interface(scope, node) {
        "ChannelSplitterNode" if mode != "explicit" => Some(("InvalidStateError", 11, "ChannelSplitter: channelCountMode cannot be changed from 'explicit'".to_owned())),
        "ChannelMergerNode" if mode != "explicit" => Some(("InvalidStateError", 11, "ChannelMerger: channelCountMode cannot be changed from 'explicit'".to_owned())),
        "ScriptProcessorNode" if mode != "explicit" => Some(("NotSupportedError", 9, format!("channelCountMode cannot be changed from 'explicit' to '{mode}'"))),
        "DynamicsCompressorNode" if mode == "max" => Some(("NotSupportedError", 9, "The provided value 'max' is not an allowed value for ChannelCountMode".to_owned())),
        "PannerNode" if mode == "max" => Some(("NotSupportedError", 9, "Panner: 'max' is not allowed".to_owned())),
        "StereoPannerNode" if mode == "max" => Some(("NotSupportedError", 9, "StereoPanner: 'max' is not allowed".to_owned())),
        "ConvolverNode" if mode == "max" => Some(("NotSupportedError", 9, "ConvolverNode: channelCountMode cannot be changed to 'max'".to_owned())),
        _ => None,
    };
    if let Some((name, code, message)) = error { throw_dom_exception(scope, name, code, &message); return None; }
    let mode = v8_string(scope, mode)?;
    set_private_value(scope, node, CHANNEL_COUNT_MODE, mode.into());
    Some(())
}

/// 设置声道解释方式；分离节点固定为 `discrete`。
pub(super) fn set_channel_interpretation<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, interpretation: &str) -> Option<()> {
    if interpretation != "discrete" && interface(scope, node) == "ChannelSplitterNode" {
        throw_dom_exception(scope, "InvalidStateError", 11, "ChannelSplitter: channelInterpretation cannot be changed from 'discrete'");
        return None;
    }
    let interpretation = v8_string(scope, interpretation)?;
    set_private_value(scope, node, CHANNEL_INTERPRETATION, interpretation.into());
    Some(())
}

/// 目标节点是否属于离线上下文。
fn is_offline_destination<'s>(scope: &mut v8::PinScope<'s, '_>, destination: v8::Local<'s, v8::Object>) -> bool {
    web_audio_object_slot(scope, destination, CONTEXT).is_some_and(|context| web_audio_number_slot(scope, context, OFFLINE_AUDIO_CHANNEL_COUNT_SLOT).is_some())
}

/// 目标节点可用的最大声道数：离线上下文为渲染声道数，实时上下文按双声道设备处理。
pub(super) fn max_channel_count<'s>(scope: &mut v8::PinScope<'s, '_>, destination: v8::Local<'s, v8::Object>) -> u32 {
    let context = web_audio_object_slot(scope, destination, CONTEXT);
    context.and_then(|context| web_audio_number_slot(scope, context, OFFLINE_AUDIO_CHANNEL_COUNT_SLOT)).map_or(2, |count| count as u32)
}

fn node_number_of_inputs_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if require_node_context(scope, args.this()).is_some() { rv.set_uint32(ports(scope, args.this()).0); }
}

fn node_number_of_outputs_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if require_node_context(scope, args.this()).is_some() { rv.set_uint32(ports(scope, args.this()).1); }
}

fn node_channel_count_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if require_node_context(scope, args.this()).is_some() { rv.set_uint32(channel_count(scope, args.this())); }
}

fn node_channel_count_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if require_node_context(scope, args.this()).is_none() { return; }
    if let Some(count) = args.get(0).uint32_value(scope) { let _ = set_channel_count(scope, args.this(), count); }
}

fn node_channel_count_mode_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if require_node_context(scope, args.this()).is_none() { return; }
    let mode = channel_count_mode(scope, args.this());
    if let Some(mode) = v8_string(scope, &mode) { rv.set(mode.into()); }
}

fn node_channel_count_mode_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if require_node_context(scope, args.this()).is_none() { return; }
    let Some(mode) = args.get(0).to_string(scope).map(|mode| mode.to_rust_string_lossy(scope)) else { return };
    // 赋非法枚举值静默忽略。
    if COUNT_MODES.contains(&mode.as_str()) { let _ = set_channel_count_mode(scope, args.this(), &mode); }
}

fn node_channel_interpretation_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if require_node_context(scope, args.this()).is_none() { return; }
    let default = if interface(scope, args.this()) == "ChannelSplitterNode" { "discrete" } else { "speakers" };
    let interpretation = get_private_value(scope, args.this(), CHANNEL_INTERPRETATION).unwrap_or_else(|| v8str(scope, default).into());
    rv.set(interpretation);
}

fn node_channel_interpretation_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if require_node_context(scope, args.this()).is_none() { return; }
    let Some(interpretation) = args.get(0).to_string(scope).map(|value| value.to_rust_string_lossy(scope)) else { return };
    if INTERPRETATIONS.contains(&interpretation.as_str()) { let _ = set_channel_interpretation(scope, args.this(), &interpretation); }
}

pub(super) fn initialize_node<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    node: v8::Local<'s, v8::Object>,
    context: v8::Local<'s, v8::Object>,
) {
    set_private_value(scope, node, CONTEXT, context.into());
    let inputs = v8::Array::new(scope, 0);
    set_private_value(scope, node, INPUTS, inputs.into());
}

pub(super) fn initialize_source<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    node: v8::Local<'s, v8::Object>,
) {
    set_web_audio_number_slot(scope, node, START_TIME, f64::INFINITY);
}

pub(super) fn set_destination<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
    node: v8::Local<'s, v8::Object>,
) {
    set_private_value(scope, context, DESTINATION, node.into());
}

/// 返回节点所属的音频上下文；不是音频节点时返回 `None`。
pub(super) fn node_context<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    web_audio_object_slot(scope, node, CONTEXT)
}

fn require_node_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    node: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    let context = web_audio_object_slot(scope, node, CONTEXT);
    if context.is_none() {
        throw_type_error(scope, "Illegal invocation");
    }
    context
}

fn objects<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Vec<v8::Local<'s, v8::Object>> {
    let Some(array) = web_audio_array_slot(scope, owner, slot) else {
        return Vec::new();
    };
    (0..array.length())
        .filter_map(|index| {
            array
                .get_index(scope, index)
                .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        })
        .collect()
}

fn add_edge<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    node: v8::Local<'s, v8::Object>,
    slot: &'static str,
    other: v8::Local<'s, v8::Object>,
) {
    if objects(scope, node, slot).contains(&other) {
        return;
    }
    let array = web_audio_array_slot(scope, node, slot).unwrap_or_else(|| {
        let array = v8::Array::new(scope, 0);
        set_private_value(scope, node, slot, array.into());
        array
    });
    let _ = array.set_own_index(scope, array.length(), other.into());
}

fn remove_edge<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    node: v8::Local<'s, v8::Object>,
    slot: &'static str,
    other: v8::Local<'s, v8::Object>,
) {
    let values: Vec<v8::Local<v8::Value>> = objects(scope, node, slot)
        .into_iter()
        .filter(|value| *value != other)
        .map(Into::into)
        .collect();
    let array = v8::Array::new_with_elements(scope, &values);
    set_private_value(scope, node, slot, array.into());
}

/// 源节点的一条连接。
struct Connection<'s> {
    target: v8::Local<'s, v8::Object>,
    output: u32,
    /// 目标节点的输入端口；目标是 `AudioParam` 时为 `None`。
    input: Option<u32>,
}

fn connections<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>) -> Vec<Connection<'s>> {
    let Some(entries) = web_audio_array_slot(scope, node, CONNECTIONS) else { return Vec::new() };
    let mut connections = Vec::with_capacity(entries.length() as usize);
    for index in 0..entries.length() {
        let Some(entry) = entries.get_index(scope, index).and_then(|entry| v8::Local::<v8::Array>::try_from(entry).ok()) else { continue };
        let Some(target) = entry.get_index(scope, 0).and_then(|target| v8::Local::<v8::Object>::try_from(target).ok()) else { continue };
        let port = |index| entry.get_index(scope, index).filter(|port| port.is_uint32()).and_then(|port| port.uint32_value(scope));
        let (output, input) = (port(1).unwrap_or(0), port(2));
        connections.push(Connection { target, output, input });
    }
    connections
}

fn store_connections<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>, connections: &[Connection<'s>]) {
    let mut entries: Vec<v8::Local<v8::Value>> = Vec::with_capacity(connections.len());
    for connection in connections {
        let output = v8::Integer::new_from_unsigned(scope, connection.output).into();
        let input = connection.input.map_or_else(|| v8::null(scope).into(), |input| v8::Integer::new_from_unsigned(scope, input).into());
        entries.push(v8::Array::new_with_elements(scope, &[connection.target.into(), output, input]).into());
    }
    let entries = v8::Array::new_with_elements(scope, &entries);
    set_private_value(scope, node, CONNECTIONS, entries.into());
}

/// `connect()` 与 `disconnect()` 的目标。
#[derive(Clone, Copy)]
enum Target<'s> {
    Node(v8::Local<'s, v8::Object>),
    Param(v8::Local<'s, v8::Object>),
}

fn target<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<Target<'s>> {
    let object = v8::Local::<v8::Object>::try_from(value).ok()?;
    if node_context(scope, object).is_some() { return Some(Target::Node(object)); }
    web_api_interfaces::AudioParam::is_instance(scope, object).then_some(Target::Param(object))
}

/// `connect(node[, output[, input]])` 与 `connect(param[, output])`；连到节点时返回目标节点。
pub(super) fn connect<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<v8::Local<'s, v8::Object>> {
    let source = args.this();
    let context = require_node_context(scope, source)?;
    if args.length() == 0 { throw_type_error(scope, "1 argument required, but only 0 present."); return None; }
    let Some(target) = target(scope, args.get(0)) else {
        throw_type_error(scope, if args.length() > 2 { "parameter 1 is not of type 'AudioNode'." } else { "Overload resolution failed." });
        return None;
    };
    if matches!(target, Target::Param(_)) && args.length() > 2 { throw_type_error(scope, "parameter 1 is not of type 'AudioNode'."); return None; }
    let output = if args.length() > 1 { args.get(1).uint32_value(scope)? } else { 0 };
    let input = if args.length() > 2 { args.get(2).uint32_value(scope)? } else { 0 };
    let outputs = ports(scope, source).1;
    if output >= outputs {
        throw_dom_exception(scope, "IndexSizeError", 1, &format!("output index ({output}) exceeds number of outputs ({outputs})."));
        return None;
    }
    let (object, kind, target_context) = match target {
        Target::Node(node) => {
            let inputs = ports(scope, node).0;
            if input >= inputs {
                throw_dom_exception(scope, "IndexSizeError", 1, &format!("input index ({input}) exceeds number of inputs ({inputs})."));
                return None;
            }
            (node, "AudioNode", node_context(scope, node))
        }
        Target::Param(param) => (param, "AudioParam", audio_param::context(scope, param)),
    };
    if target_context != Some(context) {
        throw_dom_exception(scope, "InvalidAccessError", 15, &format!("cannot connect to an {kind} belonging to a different audio context."));
        return None;
    }
    let input = matches!(target, Target::Node(_)).then_some(input);
    let mut existing = connections(scope, source);
    if !existing.iter().any(|connection| connection.target == object && connection.output == output && connection.input == input) {
        existing.push(Connection { target: object, output, input });
        store_connections(scope, source, &existing);
    }
    let Target::Node(destination) = target else { return None };
    add_edge(scope, destination, INPUTS, source);
    if web_api_interfaces::AnalyserNode::is_instance(scope, destination) {
        // Track candidates for offline automatic pull: analysers with input
        // can process even without an output connection.
        add_edge(scope, context, ANALYSERS, destination);
    }
    Some(destination)
}

/// `disconnect([output])`、`disconnect(node[, output[, input]])` 与 `disconnect(param[, output])`。
pub(super) fn disconnect<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) {
    let source = args.this();
    let Some(context) = require_node_context(scope, source) else {
        return;
    };
    let target = target(scope, args.get(0));
    // 两个参数时可以是节点或参数，三个参数只剩节点这一种重载。
    if target.is_none() && args.length() >= 2 {
        throw_type_error(scope, if args.length() == 2 { "Overload resolution failed." } else { "parameter 1 is not of type 'AudioNode'." });
        return;
    }
    // 首个实参不是节点或参数时，它就是输出端口。
    let output_index = if target.is_some() { 1 } else { 0 };
    let port = |index: i32| if args.length() > index { args.get(index).uint32_value(scope).map(Some) } else { Some(None) };
    let Some(output) = port(output_index) else { return };
    let Some(input) = (if matches!(target, Some(Target::Node(_))) { port(2) } else { Some(None) }) else { return };
    let outputs = ports(scope, source).1;
    if let Some(output) = output && output >= outputs {
        throw_dom_exception(scope, "IndexSizeError", 1, &format!("The output index provided ({output}) is outside the range [0, {}].", outputs.wrapping_sub(1)));
        return;
    }
    if let (Some(Target::Node(node)), Some(input)) = (target, input) {
        let inputs = ports(scope, node).0;
        if input >= inputs {
            throw_dom_exception(scope, "IndexSizeError", 1, &format!("The input index provided ({input}) is outside the range [0, {}].", inputs.wrapping_sub(1)));
            return;
        }
    }
    let other_context = match target {
        Some(Target::Node(node)) => node_context(scope, node) != Some(context),
        Some(Target::Param(param)) => audio_param::context(scope, param) != Some(context),
        None => false,
    };
    if other_context {
        let kind = if matches!(target, Some(Target::Param(_))) { "AudioParam" } else { "AudioNode" };
        throw_dom_exception(scope, "InvalidAccessError", 15, &format!("cannot disconnect from an {kind} belonging to a different audio context."));
        return;
    }
    let selected = match target { Some(Target::Node(object) | Target::Param(object)) => Some(object), None => None };
    let (removed, kept): (Vec<_>, Vec<_>) = connections(scope, source).into_iter().partition(|connection| {
        selected.is_none_or(|selected| connection.target == selected)
            && output.is_none_or(|output| connection.output == output)
            && input.is_none_or(|input| connection.input == Some(input))
    });
    if removed.is_empty() && let Some(target) = target {
        let message = match (target, output, input) {
            (Target::Node(_), None, _) => "the given destination is not connected.".to_owned(),
            (Target::Node(_), Some(output), None) => format!("output ({output}) is not connected to the given destination."),
            (Target::Node(_), Some(output), Some(input)) => format!("output ({output}) is not connected to the input ({input}) of the destination."),
            (Target::Param(_), None, _) => "the given AudioParam is not connected.".to_owned(),
            (Target::Param(_), Some(output), _) => format!("specified destination AudioParam and node output ({output}) are not connected."),
        };
        throw_dom_exception(scope, "InvalidAccessError", 15, &message);
        return;
    }
    store_connections(scope, source, &kept);
    for connection in removed {
        // 同一目标还有其他端口连着时，图上的边保留。
        if connection.input.is_none() || kept.iter().any(|kept| kept.target == connection.target) { continue; }
        remove_edge(scope, connection.target, INPUTS, source);
        if web_api_interfaces::AnalyserNode::is_instance(scope, connection.target) && objects(scope, connection.target, INPUTS).is_empty() {
            remove_edge(scope, context, ANALYSERS, connection.target);
        }
    }
}

/// 依次转换 `start`/`stop` 的时间参数，省略时为 `defaults` 中的值；非有限数抛 TypeError 并返回 `None`。
fn time_arguments<'s, const N: usize>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, defaults: [f64; N]) -> Option<[f64; N]> {
    let mut times = defaults;
    for (index, time) in times.iter_mut().enumerate() {
        let value = args.get(index as i32);
        if value.is_undefined() { continue; }
        match webidl::convert::<webidl::Double>(scope, value, webidl::Context::argument("", index + 1)) {
            Ok(value) => *time = value.0,
            Err(error) => { webidl::throw_error(scope, &error); return None; }
        }
    }
    Some(times)
}

/// 时间参数不能为负；为负时抛 RangeError 并返回 `None`。
fn require_non_negative(scope: &mut v8::PinScope<'_, '_>, name: &str, time: f64) -> Option<()> {
    if time >= 0.0 { return Some(()); }
    throw_range_error(scope, &format!("The {name} provided ({time}) is less than the minimum bound (0)."));
    None
}

fn source_started<'s>(scope: &mut v8::PinScope<'s, '_>, node: v8::Local<'s, v8::Object>) -> bool {
    get_private_value(scope, node, STARTED).is_some()
}

/// 启动音源节点；重复启动抛 InvalidStateError。`AudioBufferSourceNode` 另有偏移与时长参数。
///
/// 只有振荡器参与“渲染结果是否有声音”的判断，其余音源按静音处理。
pub(super) fn start_source<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, with_offset: bool) -> Option<()> {
    let node = args.this();
    let [when, offset, duration] = if with_offset { time_arguments(scope, args, [0.0; 3])? } else { let [when] = time_arguments(scope, args, [0.0])?; [when, 0.0, 0.0] };
    if source_started(scope, node) {
        throw_dom_exception(scope, "InvalidStateError", 11, "cannot call start more than once.");
        return None;
    }
    for (name, time) in [("start time", when), ("offset", offset), ("duration", duration)] { require_non_negative(scope, name, time)?; }
    let started = v8::Boolean::new(scope, true).into();
    set_private_value(scope, node, STARTED, started);
    if web_api_interfaces::OscillatorNode::is_instance(scope, node) { set_web_audio_number_slot(scope, node, START_TIME, when); }
    Some(())
}

/// 记录停止时间，再次调用以最后一次为准；尚未启动抛 InvalidStateError。
pub(super) fn stop_source<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    let [when] = time_arguments(scope, args, [0.0])?;
    if !source_started(scope, args.this()) {
        throw_dom_exception(scope, "InvalidStateError", 11, "cannot call stop without calling start first.");
        return None;
    }
    require_non_negative(scope, "stop time", when)?;
    set_web_audio_number_slot(scope, args.this(), STOP_TIME, when);
    Some(())
}

fn has_started_source<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    node: v8::Local<'s, v8::Object>,
    end_time: f64,
) -> bool {
    let mut pending = vec![node];
    let mut visited = Vec::new();
    while let Some(node) = pending.pop() {
        if visited.contains(&node) {
            continue;
        }
        visited.push(node);
        let stop = web_audio_number_slot(scope, node, STOP_TIME).unwrap_or(f64::INFINITY);
        if web_audio_number_slot(scope, node, START_TIME).is_some_and(|start| start < end_time && start < stop) {
            return true;
        }
        pending.extend(objects(scope, node, INPUTS));
    }
    false
}

pub(super) fn prepare_offline_render<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
    end_time: f64,
) -> bool {
    let destination = web_audio_object_slot(scope, context, DESTINATION);
    let mut pending: Vec<_> = objects(scope, context, ANALYSERS)
        .into_iter()
        .filter(|node| connections(scope, *node).is_empty())
        .collect();
    pending.extend(destination);
    let mut visited = Vec::new();
    while let Some(node) = pending.pop() {
        if visited.contains(&node) {
            continue;
        }
        visited.push(node);
        pending.extend(objects(scope, node, INPUTS));
        nodes::settle_params(scope, node, end_time);
        let has_input = has_started_source(scope, node, end_time);
        let flag = v8::Boolean::new(scope, has_input);
        set_private_value(scope, node, RENDERED_INPUT, flag.into());
    }
    destination.is_some_and(|node| rendered_with_input(scope, node))
}

pub(super) fn rendered_with_input<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    node: v8::Local<'s, v8::Object>,
) -> bool {
    get_private_value(scope, node, RENDERED_INPUT).is_some_and(|value| value.boolean_value(scope))
}
