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
#[webidl(prefix = "ReadableStream")]
struct ReadableStreamConstructorArgs<'s> {
    #[webidl(index = 0)]
    source: Option<v8::Local<'s, v8::Object>>,
    #[webidl(index = 1, dictionary)]
    strategy: QueuingStrategyMembers,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "WritableStream")]
struct WritableStreamConstructorArgs<'s> {
    #[webidl(index = 0)]
    sink: Option<v8::Local<'s, v8::Object>>,
    #[webidl(index = 1, dictionary)]
    strategy: QueuingStrategyMembers,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "TransformStream")]
struct TransformStreamConstructorArgs<'s> {
    #[webidl(index = 0)]
    transformer: Option<v8::Local<'s, v8::Object>>,
    #[webidl(index = 1, dictionary)]
    writable_strategy: QueuingStrategyMembers,
}

// Writable strategy conversion and validation must finish before reading the
// readable strategy. Keep this second conversion stage ahead of transformer reads.
#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "TransformStream")]
struct TransformStreamReadableStrategyArgs {
    #[webidl(index = 2, dictionary)]
    readable_strategy: QueuingStrategyMembers,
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

pub(in crate::context_bootstrap) fn readable_stream_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if moli_webapi_declare::throw_constructor_misuse(scope, &args, "ReadableStream") { return; }
    let Some(parsed) = webidl::parse_args::<ReadableStreamConstructorArgs<'s>>(scope, &args) else {
        return;
    };
    let strategy =
        match parsed
            .strategy
            .resolve(scope, webidl::Context::argument("ReadableStream", 2), 1.0)
        {
            Ok(strategy) => strategy,
            Err(error) => {
                webidl::throw_error(scope, &error);
                return;
            }
        };
    let source = match parsed
        .source
        .map(|source| parse_readable_stream_source_object(scope, source))
        .transpose()
    {
        Ok(source) => source,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    let byte_stream = source.as_ref().is_some_and(|source| source.byte_stream);
    if byte_stream && strategy.size.is_some() {
        throw_range_error(
            scope,
            "A byte ReadableStream cannot use a queuing strategy size function",
        );
        return;
    }
    if byte_stream
        && source
            .as_ref()
            .and_then(|source| source.auto_allocate_chunk_size)
            == Some(0)
    {
        throw_type_error(scope, "autoAllocateChunkSize must be greater than zero");
        return;
    }
    let high_water_mark = if byte_stream && !strategy.high_water_mark_provided {
        0.0
    } else {
        strategy.high_water_mark
    };
    initialize_webidl_readable_stream_object(
        scope,
        args.this(),
        source,
        byte_stream,
        high_water_mark,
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
    let Some(parsed) = webidl::parse_args::<WritableStreamConstructorArgs<'s>>(scope, &args) else {
        return;
    };
    let strategy =
        match parsed
            .strategy
            .resolve(scope, webidl::Context::argument("WritableStream", 2), 1.0)
        {
            Ok(strategy) => strategy,
            Err(error) => {
                webidl::throw_error(scope, &error);
                return;
            }
        };
    let sink = match parsed
        .sink
        .map(|sink| parse_writable_stream_sink_object(scope, sink))
        .transpose()
    {
        Ok(sink) => sink,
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
    let Some(parsed) = webidl::parse_args::<TransformStreamConstructorArgs<'s>>(scope, &args)
    else {
        return;
    };
    let writable_strategy = match parsed.writable_strategy.resolve(
        scope,
        webidl::Context::argument("TransformStream", 2),
        1.0,
    ) {
        Ok(strategy) => strategy,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    let Some(readable) = webidl::parse_args::<TransformStreamReadableStrategyArgs>(scope, &args)
    else {
        return;
    };
    let readable_strategy = match readable.readable_strategy.resolve(
        scope,
        webidl::Context::argument("TransformStream", 3),
        0.0,
    ) {
        Ok(strategy) => strategy,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    let transformer = match parsed
        .transformer
        .map(|transformer| parse_transform_stream_transformer_object(scope, transformer))
        .transpose()
    {
        Ok(transformer) => transformer,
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
    if let Some(writable) = object_property_as_object(scope, stream, "writable") {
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
    let writable = object_property_as_object(scope, decoder, "writable")?;
    let readable = object_property_as_object(scope, decoder, "readable")?;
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
            "CountQueuingStrategy.size called on incompatible receiver",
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
            "ByteLengthQueuingStrategy.size called on incompatible receiver",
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
            "CountQueuingStrategy.highWaterMark called on incompatible receiver",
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
            "ByteLengthQueuingStrategy.highWaterMark called on incompatible receiver",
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
