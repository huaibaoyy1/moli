use super::*;
use crate::context_bootstrap::stream_adapter::{stream_slot_object, writable_stream_abort_promise};
use crate::web_api_interfaces;
use crate::webidl;
use moli_streams::writable::{AcquireWriterPlan, UnlockedCloseEntryPlan, UnlockedEntryPlan};
use moli_webapi_declare::WebApiFunctionTemplate;

pub(super) const TEXT_ENCODER_STREAM_ENCODING_SLOT: &str = "__moliTextEncoderStreamEncoding";
pub(super) const TEXT_DECODER_STREAM_ENCODING_SLOT: &str = "__moliTextDecoderStreamEncoding";
pub(super) const TEXT_DECODER_STREAM_FATAL_SLOT: &str = "__moliTextDecoderStreamFatal";
pub(super) const TEXT_DECODER_STREAM_IGNORE_BOM_SLOT: &str = "__moliTextDecoderStreamIgnoreBOM";

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "WritableStream.abort")]
struct WritableStreamAbortArgs<'s> {
    #[webidl(converter = "raw")]
    reason: Option<v8::Local<'s, v8::Value>>,
}

pub(in crate::context_bootstrap) fn writable_stream_get_writer_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !is_writable_stream_object(scope, args.this()) {
        throw_type_error(
            scope,
            "Illegal invocation",
        );
        return;
    }
    let stream = args.this();
    if writable_stream_snapshot(scope, stream).plan_acquire_writer()
        == AcquireWriterPlan::RejectLocked
    {
        throw_type_error(scope, "Cannot create writer when WritableStream is locked");
        return;
    }
    let Some(writer) = new_writable_stream_writer_object(scope, stream) else {
        rv.set_undefined();
        return;
    };
    rv.set(writer.into());
}

pub(in crate::context_bootstrap) fn writable_stream_abort_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !is_writable_stream_object(scope, args.this()) {
        set_rejected_writable_stream_type_error(
            scope,
            &mut rv,
            "Illegal invocation",
        );
        return;
    }
    let Some(parsed) = webidl::parse_args::<WritableStreamAbortArgs<'s>>(scope, &args) else {
        return;
    };
    if writable_stream_snapshot(scope, args.this()).plan_unlocked_abort_entry()
        == UnlockedEntryPlan::RejectLocked
    {
        let message = v8::String::new(scope, "Failed to execute 'abort' on 'WritableStream': Cannot abort a locked stream").unwrap();
        let error = moli_v8_util::type_error(scope, message);
        if let Some(promise) = rejected_promise_value(scope, error) {
            rv.set(promise);
        }
        return;
    }
    let reason = parsed.reason.unwrap_or_else(|| v8::undefined(scope).into());
    if let Some(promise) = writable_stream_abort_promise(scope, args.this(), reason) {
        rv.set(promise);
    } else {
        rv.set_undefined();
    }
}

pub(in crate::context_bootstrap) fn writable_stream_close_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !is_writable_stream_object(scope, args.this()) {
        set_rejected_writable_stream_type_error(
            scope,
            &mut rv,
            "Illegal invocation",
        );
        return;
    }
    match writable_stream_snapshot(scope, args.this()).plan_unlocked_close_entry() {
        UnlockedCloseEntryPlan::RejectLocked => {
            let message = v8::String::new(scope, "Failed to execute 'close' on 'WritableStream': Cannot close a locked stream").unwrap();
            let error = moli_v8_util::type_error(scope, message);
            if let Some(promise) = rejected_promise_value(scope, error) {
                rv.set(promise);
            }
            return;
        }
        UnlockedCloseEntryPlan::RejectErrored => {
            let message = v8::String::new(scope, "Cannot close a ERRORED writable stream").unwrap();
            let error = moli_v8_util::type_error(scope, message);
            if let Some(promise) = rejected_promise_value(scope, error) {
                rv.set(promise);
            }
            return;
        }
        UnlockedCloseEntryPlan::Continue => {}
    }
    if let Some(close_result) = writable_stream_close_internal(scope, args.this(), "Failed to execute 'close' on 'WritableStream': Cannot close a closed or closing stream") {
        rv.set(close_result);
        return;
    }
    set_resolved_promise(scope, &mut rv, v8::undefined(scope).into());
}

pub(in crate::context_bootstrap) fn writable_stream_locked_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !is_writable_stream_object(scope, args.this()) {
        throw_type_error(
            scope,
            "Illegal invocation",
        );
        return;
    }
    let locked = writable_stream_snapshot(scope, args.this()).locked();
    rv.set(v8::Boolean::new(scope, locked).into());
}

fn transform_stream_readable_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(readable) = stream_slot_object(scope, args.this(), TRANSFORM_STREAM_READABLE_SLOT)
    else {
        throw_type_error(
            scope,
            "Illegal invocation",
        );
        return;
    };
    rv.set(readable.into());
}

fn transform_stream_writable_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(writable) = stream_slot_object(scope, args.this(), TRANSFORM_STREAM_WRITABLE_SLOT)
    else {
        throw_type_error(
            scope,
            "Illegal invocation",
        );
        return;
    };
    rv.set(writable.into());
}

fn set_rejected_writable_stream_type_error(
    scope: &mut v8::PinScope<'_, '_>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    message: &'static str,
) {
    let error = moli_v8_util::type_error(scope, v8str(scope, message));
    if let Some(promise) = rejected_promise_value(scope, error) {
        rv.set(promise);
    }
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TransformStream, enumerable)]
struct TransformStreamPrototypeAttributesDeclaration {
    #[webapi(accessor_property, getter = transform_stream_readable_getter_callback)]
    readable: (),

    #[webapi(accessor_property, getter = transform_stream_writable_getter_callback)]
    writable: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TextEncoderStream, enumerable)]
struct TextEncoderStreamPrototypeAttributesDeclaration {
    #[webapi(accessor_property, getter = text_encoder_stream_encoding_getter)]
    encoding: (),
    #[webapi(accessor_property, getter = transform_stream_readable_getter_callback)]
    readable: (),

    #[webapi(accessor_property, getter = transform_stream_writable_getter_callback)]
    writable: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TextDecoderStream)]
struct TextDecoderStreamPrototypeAttributesDeclaration {
    #[webapi(enumerable, accessor_property, getter = text_decoder_stream_encoding_getter_callback)]
    encoding: (),
    #[webapi(enumerable, accessor_property, getter = text_decoder_stream_fatal_getter_callback)]
    fatal: (),
    #[webapi(enumerable, accessor_property = "ignoreBOM", getter = text_decoder_stream_ignore_bom_getter_callback)]
    ignore_bom: (),
    #[webapi(enumerable, accessor_property, getter = transform_stream_readable_getter_callback)]
    readable: (),
    #[webapi(enumerable, accessor_property, getter = transform_stream_writable_getter_callback)]
    writable: (),
}

fn stream_slot_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    slot: &str,
) -> Option<v8::Local<'s, v8::Value>> {
    get_private_value(scope, args.this(), slot).or_else(|| {
        throw_type_error(scope, "Illegal invocation");
        None
    })
}

fn text_encoder_stream_encoding_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if let Some(value) = stream_slot_getter(scope, args, TEXT_ENCODER_STREAM_ENCODING_SLOT) {
        rv.set(value);
    }
}

fn text_decoder_stream_encoding_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if let Some(value) = stream_slot_getter(scope, args, TEXT_DECODER_STREAM_ENCODING_SLOT) {
        rv.set(value);
    }
}

fn text_decoder_stream_fatal_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if let Some(value) = stream_slot_getter(scope, args, TEXT_DECODER_STREAM_FATAL_SLOT) {
        rv.set(value);
    }
}

fn text_decoder_stream_ignore_bom_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if let Some(value) = stream_slot_getter(scope, args, TEXT_DECODER_STREAM_IGNORE_BOM_SLOT) {
        rv.set(value);
    }
}

pub(super) fn install_transform_stream_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
    interface_name: &str,
) {
    match interface_name {
        "TransformStream" => {
            TransformStreamPrototypeAttributesDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "TextEncoderStream" => {
            TextEncoderStreamPrototypeAttributesDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "TextDecoderStream" => {
            TextDecoderStreamPrototypeAttributesDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        _ => {}
    }
}
