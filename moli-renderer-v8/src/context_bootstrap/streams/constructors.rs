use super::*;
use crate::web_api_interfaces;
use crate::{
    util::{get_private_value, set_private_value},
    webidl,
};
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};
use super::writable::{
    TEXT_DECODER_STREAM_ENCODING_SLOT, TEXT_DECODER_STREAM_FATAL_SLOT,
    TEXT_DECODER_STREAM_IGNORE_BOM_SLOT, TEXT_ENCODER_STREAM_ENCODING_SLOT,
};

const COUNT_QUEUING_STRATEGY_SIZE_FUNCTION_SLOT: &str = "__moliCountQueuingStrategySizeFunction";
const BYTE_LENGTH_QUEUING_STRATEGY_SIZE_FUNCTION_SLOT: &str =
    "__moliByteLengthQueuingStrategySizeFunction";
const COUNT_QUEUING_STRATEGY_HIGH_WATER_MARK_SLOT: &str = "__moliCountQueuingStrategyHighWaterMark";
const BYTE_LENGTH_QUEUING_STRATEGY_HIGH_WATER_MARK_SLOT: &str =
    "__moliByteLengthQueuingStrategyHighWaterMark";

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::TextEncoderStream)]
struct TextEncoderStreamObjectDeclaration {
    #[webapi(slot = TEXT_ENCODER_STREAM_ENCODING_SLOT)]
    encoding: &'static str,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::TextDecoderStream)]
struct TextDecoderStreamObjectDeclaration {
    #[webapi(slot = TEXT_DECODER_STREAM_ENCODING_SLOT)]
    encoding: String,
    #[webapi(slot = TEXT_DECODER_STREAM_FATAL_SLOT)]
    fatal: bool,
    #[webapi(slot = TEXT_DECODER_STREAM_IGNORE_BOM_SLOT)]
    ignore_bom: bool,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::CountQueuingStrategy)]
struct CountQueuingStrategyObjectDeclaration {
    #[webapi(slot = COUNT_QUEUING_STRATEGY_HIGH_WATER_MARK_SLOT)]
    high_water_mark: f64,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::ByteLengthQueuingStrategy)]
struct ByteLengthQueuingStrategyObjectDeclaration {
    #[webapi(slot = BYTE_LENGTH_QUEUING_STRATEGY_HIGH_WATER_MARK_SLOT)]
    high_water_mark: f64,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CountQueuingStrategy, enumerable)]
struct CountQueuingStrategyPrototypeDeclaration {
    #[webapi(accessor_property, getter = count_queuing_strategy_high_water_mark_getter)]
    high_water_mark: (),
    #[webapi(accessor_property, getter = count_queuing_strategy_size_getter)]
    size: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ByteLengthQueuingStrategy, enumerable)]
struct ByteLengthQueuingStrategyPrototypeDeclaration {
    #[webapi(accessor_property, getter = byte_length_queuing_strategy_high_water_mark_getter)]
    high_water_mark: (),
    #[webapi(accessor_property, getter = byte_length_queuing_strategy_size_getter)]
    size: (),
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "TextDecoderStream")]
struct TextDecoderStreamConstructorArgs {
    #[webidl(default = "utf-8")]
    label: String,
    #[webidl(index = 1, dictionary)]
    options: TextDecoderStreamOptions,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "CountQueuingStrategy")]
struct CountQueuingStrategyConstructorArgs {
    #[webidl(required, dictionary)]
    init: QueuingStrategyInit,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "ByteLengthQueuingStrategy")]
struct ByteLengthQueuingStrategyConstructorArgs {
    #[webidl(required, dictionary)]
    init: QueuingStrategyInit,
}

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "QueuingStrategyInit")]
struct QueuingStrategyInit {
    #[webidl(required, converter = "unrestricted_double")]
    high_water_mark: f64,
}

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "TextDecoderOptions")]
struct TextDecoderStreamOptions {
    #[webidl(default = false)]
    fatal: bool,
    #[webidl(name = "ignoreBOM", default = false)]
    ignore_bom: bool,
}

/// 读取顺序与 Chrome 一致：策略成员 → `type` → 策略校验 → 底层源回调。
fn parse_readable_stream_arguments<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Result<(Option<WebIdlReadableStreamSource<'s>>, StreamQueuingStrategy), webidl::WebIdlError> {
    let source = stream_argument_object(scope, args.get(0))?;
    let strategy = QueuingStrategyValues::read(scope, args.get(1))?;
    let byte_stream = match source {
        Some(source) => read_readable_stream_type(scope, source)?,
        None => false,
    };
    if !byte_stream {
        let strategy = strategy.resolve(scope, 1.0)?;
        let source = source.map(|source| parse_readable_stream_source_object(scope, source, false)).transpose()?;
        return Ok((source, strategy));
    }
    let source = source.map(|source| parse_readable_stream_source_object(scope, source, true)).transpose()?;
    if strategy.has_size() {
        throw_range_error(scope, "Cannot create byte stream with size() defined on the strategy");
        return Err(webidl::WebIdlError::pending_exception(webidl::Context::argument("ReadableStream", 2)));
    }
    let strategy = strategy.resolve(scope, 0.0)?;
    if source.as_ref().and_then(|source| source.auto_allocate_chunk_size) == Some(0) {
        return Err(webidl::WebIdlError::custom_message("autoAllocateChunkSize cannot be 0"));
    }
    Ok((source, strategy))
}

/// 策略成员 → `type` → 策略校验 → 底层接收端回调。
fn parse_writable_stream_arguments<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Result<(Option<WebIdlWritableStreamSink<'s>>, StreamQueuingStrategy), webidl::WebIdlError> {
    let sink = stream_argument_object(scope, args.get(0))?;
    let strategy = QueuingStrategyValues::read(scope, args.get(1))?;
    if let Some(sink) = sink { reject_reserved_stream_type(scope, sink, "type")?; }
    let strategy = strategy.resolve(scope, 1.0)?;
    let sink = sink.map(|sink| parse_writable_stream_sink_object(scope, sink)).transpose()?;
    Ok((sink, strategy))
}

/// 两个策略都读完并校验后，才读取转换器的保留类型与回调。
#[allow(clippy::type_complexity)]
fn parse_transform_stream_arguments<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Result<(Option<WebIdlTransformStreamTransformer<'s>>, StreamQueuingStrategy, StreamQueuingStrategy), webidl::WebIdlError> {
    let transformer = stream_argument_object(scope, args.get(0))?;
    let writable = QueuingStrategyValues::read(scope, args.get(1))?;
    let readable = QueuingStrategyValues::read(scope, args.get(2))?;
    let writable = writable.resolve(scope, 1.0)?;
    let readable = readable.resolve(scope, 0.0)?;
    if let Some(transformer) = transformer {
        reject_reserved_stream_type(scope, transformer, "writableType")?;
        reject_reserved_stream_type(scope, transformer, "readableType")?;
    }
    let transformer = transformer.map(|value| parse_transform_stream_transformer_object(scope, value)).transpose()?;
    Ok((transformer, writable, readable))
}

pub(in crate::context_bootstrap) fn readable_stream_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "ReadableStream") { return; }
    let result = parse_readable_stream_arguments(scope, &args);
    let (source, strategy) = match result {
        Ok(parsed) => parsed,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    let byte_stream = source.as_ref().is_some_and(|source| source.byte_stream);
    initialize_webidl_readable_stream_object(
        scope,
        args.this(),
        source,
        byte_stream,
        strategy.high_water_mark,
        strategy.size,
    );
    rv.set(args.this().into());
}

pub(in crate::context_bootstrap) fn writable_stream_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "WritableStream") { return; }
    let (sink, strategy) = match parse_writable_stream_arguments(scope, &args) {
        Ok(parsed) => parsed,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    initialize_webidl_writable_stream_object(
        scope,
        args.this(),
        sink,
        strategy.high_water_mark,
        strategy.size,
    );
    rv.set(args.this().into());
}

pub(in crate::context_bootstrap) fn transform_stream_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "TransformStream") { return; }
    let (transformer, writable_strategy, readable_strategy) = match parse_transform_stream_arguments(scope, &args) {
        Ok(parsed) => parsed,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    initialize_webidl_transform_stream_object(
        scope,
        args.this(),
        transformer,
        None,
        writable_strategy.high_water_mark,
        writable_strategy.size,
        readable_strategy.high_water_mark,
        readable_strategy.size,
    );
    rv.set(args.this().into());
}

pub(in crate::context_bootstrap) fn text_encoder_stream_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "TextEncoderStream") { return; }
    initialize_transform_stream_object(
        scope,
        args.this(),
        None,
        Some("text-encoder"),
        1.0,
        None,
        0.0,
        None,
    );
    TextEncoderStreamObjectDeclaration::new("utf-8")
        .initialize(scope, args.this())
        .expect("TextEncoderStream declaration should initialize object");
    rv.set(args.this().into());
}

pub(in crate::context_bootstrap) fn text_decoder_stream_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "TextDecoderStream") { return; }

    let Some(parsed) = webidl::parse_args::<TextDecoderStreamConstructorArgs>(scope, &args) else {
        return;
    };
    let label = parsed.label.trim().to_ascii_lowercase();
    let Some(encoding) = super::super::text_decoder_encoding_for_label(&label) else {
        throw_range_error(
            scope,
            &format!(
                "Failed to construct 'TextDecoderStream': The encoding label provided ('{}') is invalid.",
                parsed.label
            ),
        );
        return;
    };
    let fatal = parsed.options.fatal;
    let ignore_bom = parsed.options.ignore_bom;

    initialize_text_decoder_stream(scope, args.this(), encoding, fatal, ignore_bom);
    rv.set(args.this().into());
}

/// 把 `stream` 初始化为 `TextDecoderStream`；其余参数为编码、遇错是否抛出、是否保留 BOM。无返回值，绑定失败属于内部错误。
fn initialize_text_decoder_stream<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    stream: v8::Local<'s, v8::Object>,
    encoding: &'static encoding_rs::Encoding,
    fatal: bool,
    ignore_bom: bool,
) {
    initialize_transform_stream_object(scope, stream, None, Some("text-decoder"), 1.0, None, 0.0, None);
    if let Some(writable) = stream_slot_object(scope, stream, TRANSFORM_STREAM_WRITABLE_SLOT) {
        crate::context_bootstrap::constructors::init_text_decoder_state(scope, writable, encoding, fatal, ignore_bom);
    }
    let encoding_name = super::super::canonical_text_decoder_encoding_name(encoding);
    TextDecoderStreamObjectDeclaration::new(encoding_name, fatal, ignore_bom)
        .initialize(scope, stream)
        .expect("TextDecoderStream declaration should initialize object");
}

/// `textStream()` 的公共部分：把字节流接到 UTF-8 解码流并返回可读端，读取错误沿可读端传出。
///
/// 参数 `source` 为尚未锁定的字节流；内部对象创建失败时返回 `None`。调用后 `source` 处于锁定并已读状态。
pub(crate) fn decoded_text_stream<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    source: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    let decoder = crate::context_bootstrap::constructors::new_interface_object(scope, "TextDecoderStream")?;
    initialize_text_decoder_stream(scope, decoder, encoding_rs::UTF_8, false, false);
    let writable = stream_slot_object(scope, decoder, TRANSFORM_STREAM_WRITABLE_SLOT)?;
    let readable = stream_slot_object(scope, decoder, TRANSFORM_STREAM_READABLE_SLOT)?;
    if let Some(promise) = super::readable::start_internal_readable_stream_pipe_to(scope, source, writable) {
        crate::context_bootstrap::stream_adapter::suppress_promise_unhandled_rejection(scope, promise);
    }
    Some(readable)
}

pub(in crate::context_bootstrap) fn count_queuing_strategy_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "CountQueuingStrategy") { return; }
    let Some(parsed) = webidl::parse_args::<CountQueuingStrategyConstructorArgs>(scope, &args)
    else {
        return;
    };
    CountQueuingStrategyObjectDeclaration::new(parsed.init.high_water_mark)
        .initialize(scope, args.this())
        .expect("CountQueuingStrategy declaration should initialize object");
    rv.set(args.this().into());
}

pub(in crate::context_bootstrap) fn byte_length_queuing_strategy_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "ByteLengthQueuingStrategy") { return; }
    let Some(parsed) = webidl::parse_args::<ByteLengthQueuingStrategyConstructorArgs>(scope, &args)
    else {
        return;
    };
    ByteLengthQueuingStrategyObjectDeclaration::new(parsed.init.high_water_mark)
        .initialize(scope, args.this())
        .expect("ByteLengthQueuingStrategy declaration should initialize object");
    rv.set(args.this().into());
}

pub(super) fn install_queuing_strategy_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
    interface_name: &str,
) {
    match interface_name {
        "CountQueuingStrategy" => {
            CountQueuingStrategyPrototypeDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "ByteLengthQueuingStrategy" => {
            ByteLengthQueuingStrategyPrototypeDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        _ => {}
    }
}

fn count_queuing_strategy_size_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if get_private_value(
        scope,
        args.this(),
        COUNT_QUEUING_STRATEGY_HIGH_WATER_MARK_SLOT,
    )
    .is_none()
    {
        throw_type_error(
            scope,
            "Illegal invocation",
        );
        return;
    }
    if let Some(function) = cached_count_queuing_strategy_size_function(scope) {
        rv.set(function.into());
        return;
    }
    rv.set_undefined();
}

fn byte_length_queuing_strategy_size_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if get_private_value(
        scope,
        args.this(),
        BYTE_LENGTH_QUEUING_STRATEGY_HIGH_WATER_MARK_SLOT,
    )
    .is_none()
    {
        throw_type_error(
            scope,
            "Illegal invocation",
        );
        return;
    }
    if let Some(function) = cached_byte_length_queuing_strategy_size_function(scope) {
        rv.set(function.into());
        return;
    }
    rv.set_undefined();
}

fn count_queuing_strategy_high_water_mark_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(value) = get_private_value(
        scope,
        args.this(),
        COUNT_QUEUING_STRATEGY_HIGH_WATER_MARK_SLOT,
    ) else {
        throw_type_error(
            scope,
            "Illegal invocation",
        );
        return;
    };
    rv.set(value);
}

fn byte_length_queuing_strategy_high_water_mark_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(value) = get_private_value(
        scope,
        args.this(),
        BYTE_LENGTH_QUEUING_STRATEGY_HIGH_WATER_MARK_SLOT,
    ) else {
        throw_type_error(
            scope,
            "Illegal invocation",
        );
        return;
    };
    rv.set(value);
}

fn cached_count_queuing_strategy_size_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Function>> {
    let global = scope.get_current_context().global(scope);
    if let Some(function) =
        get_private_value(scope, global, COUNT_QUEUING_STRATEGY_SIZE_FUNCTION_SLOT)
            .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
    {
        return Some(function);
    }
    let function = v8::Function::builder(count_queuing_strategy_size_callback)
        .length(0)
        .constructor_behavior(v8::ConstructorBehavior::Throw)
        .build(scope)?;
    function.set_name(v8str(scope, "size"));
    set_private_value(
        scope,
        global,
        COUNT_QUEUING_STRATEGY_SIZE_FUNCTION_SLOT,
        function.into(),
    );
    Some(function)
}

fn cached_byte_length_queuing_strategy_size_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Function>> {
    let global = scope.get_current_context().global(scope);
    if let Some(function) = get_private_value(
        scope,
        global,
        BYTE_LENGTH_QUEUING_STRATEGY_SIZE_FUNCTION_SLOT,
    )
    .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
    {
        return Some(function);
    }
    let function = v8::Function::builder(byte_length_queuing_strategy_size_callback)
        .length(1)
        .constructor_behavior(v8::ConstructorBehavior::Throw)
        .build(scope)?;
    function.set_name(v8str(scope, "size"));
    set_private_value(
        scope,
        global,
        BYTE_LENGTH_QUEUING_STRATEGY_SIZE_FUNCTION_SLOT,
        function.into(),
    );
    Some(function)
}

fn count_queuing_strategy_size_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(v8::Number::new(scope, 1.0).into());
}

fn byte_length_queuing_strategy_size_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(chunk) = args.get(0).to_object(scope) else {
        return;
    };
    let Some(byte_length) = chunk.get(scope, v8str(scope, "byteLength").into()) else {
        rv.set_undefined();
        return;
    };
    rv.set(byte_length);
}
