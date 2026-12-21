use super::backing_store::{attach_canvas_like_context_object, reset_canvas_like_backing_store};
use super::objects::{
    build_offscreen_2d_context_object, build_webgl_context_object, build_webgl2_context_object,
};
use super::*;
use crate::util::{
    callback_data_index_value, callback_data_item, get_private_value, set_private_value, v8str,
};
use crate::web_api_interfaces;
use crate::webidl;
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

const OFFSCREEN_CANVAS_CONTEXT_SLOT: &str = "__moliOffscreenCanvasContext";
const OFFSCREEN_CANVAS_CONTEXT_KIND_SLOT: &str = "__moliOffscreenCanvasContextKind";

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::OffscreenCanvas)]
struct OffscreenCanvasObjectDeclaration {
    #[webapi(slot = OFFSCREEN_CANVAS_WIDTH_SLOT)]
    width: f64,
    #[webapi(slot = OFFSCREEN_CANVAS_HEIGHT_SLOT)]
    height: f64,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::OffscreenCanvas, enumerable)]
struct OffscreenCanvasPrototypeAccessorsDeclaration {
    #[webapi(
        accessor_property,
        getter = offscreen_canvas_attribute_getter_callback,
        setter = offscreen_canvas_attribute_setter_callback,
        data = callback_data_index_value(scope, 0),
        enumerable
    )]
    width: (),
    #[webapi(
        accessor_property,
        getter = offscreen_canvas_attribute_getter_callback,
        setter = offscreen_canvas_attribute_setter_callback,
        data = callback_data_index_value(scope, 1),
        enumerable
    )]
    height: (),

    #[webapi(
        accessor_property,
        getter = offscreen_canvas_event_getter_callback,
        setter = offscreen_canvas_event_setter_callback,
        enumerable
    )]
    oncontextlost: (),

    #[webapi(
        accessor_property,
        getter = offscreen_canvas_event_getter_callback,
        setter = offscreen_canvas_event_setter_callback,
        enumerable
    )]
    oncontextrestored: (),

    #[webapi(method, length = 0, callback = offscreen_canvas_convert_to_blob_callback, returns_promise)]
    convert_to_blob: (),

    #[webapi(method, length = 1, callback = offscreen_canvas_get_context_callback)]
    get_context: (),

    #[webapi(method, length = 0, callback = offscreen_canvas_stub_callback)]
    transfer_to_image_bitmap: (),
}

fn offscreen_canvas_event_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::OffscreenCanvas::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set_null();
}

fn offscreen_canvas_event_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::OffscreenCanvas::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set_undefined();
}

/// 为尚未实现的 transferToImageBitmap 保留合法 receiver 语义。
///
/// 参数 `scope` 为当前 V8 作用域，`args` 提供调用 receiver，`rv` 接收返回值。
/// 返回 `undefined`；receiver 非 OffscreenCanvas 时抛出 `TypeError`。
/// 调用注意事项：该占位不创建 ImageBitmap。
fn offscreen_canvas_stub_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::OffscreenCanvas::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set_undefined();
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "OffscreenCanvas.getContext")]
struct OffscreenCanvasGetContextArgs {
    #[webidl(required, converter = "enum")]
    kind: CanvasContextKind,
}

pub(super) fn install_offscreen_canvas_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    OffscreenCanvasPrototypeAccessorsDeclaration::initialize_prototype_template(scope, prototype);
}

fn offscreen_canvas_attribute_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(slot) = callback_data_item(
        scope,
        &args,
        OFFSCREEN_CANVAS_ATTRIBUTE_SLOTS,
        "OffscreenCanvas attribute slots",
    ) else {
        rv.set_undefined();
        return;
    };
    if !offscreen_canvas_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let value = get_private_value(scope, args.this(), slot)
        .and_then(|value| value.number_value(scope))
        .unwrap_or(0.0) as u32;
    rv.set_uint32(value);
}

fn offscreen_canvas_attribute_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(slot) = callback_data_item(
        scope,
        &args,
        OFFSCREEN_CANVAS_ATTRIBUTE_SLOTS,
        "OffscreenCanvas attribute slots",
    ) else {
        rv.set_undefined();
        return;
    };
    if !offscreen_canvas_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(name) = offscreen_canvas_attribute_name_for_slot(slot) else {
        rv.set_undefined();
        return;
    };
    let value = match webidl::convert::<webidl::EnforceRangeUnsignedLong>(
        scope,
        args.get(0),
        webidl::Context::member("OffscreenCanvas", name),
    ) {
        Ok(value) => value.0,
        Err(error) => {
            webidl::throw_error(scope, &error);
            rv.set_undefined();
            return;
        }
    };
    set_private_value(
        scope,
        args.this(),
        slot,
        v8::Number::new(scope, value as f64).into(),
    );
    reset_canvas_like_backing_store(scope, args.this());
    rv.set_undefined();
}

fn offscreen_canvas_attribute_name_for_slot(slot: &str) -> Option<&'static str> {
    match slot {
        OFFSCREEN_CANVAS_WIDTH_SLOT => Some("width"),
        OFFSCREEN_CANVAS_HEIGHT_SLOT => Some("height"),
        _ => None,
    }
}

pub(crate) fn offscreen_canvas_get_context_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !offscreen_canvas_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(kind) = webidl::try_parse_args::<OffscreenCanvasGetContextArgs>(scope, &args)
        .ok()
        .map(|parsed| parsed.kind)
    else {
        rv.set_null();
        return;
    };
    if let Some(context) = get_private_value(scope, args.this(), OFFSCREEN_CANVAS_CONTEXT_SLOT) {
        let same_kind = get_private_value(scope, args.this(), OFFSCREEN_CANVAS_CONTEXT_KIND_SLOT)
            .and_then(|value| value.to_string(scope))
            .is_some_and(|value| value.to_rust_string_lossy(scope) == kind.label());
        if same_kind {
            rv.set(context);
        } else {
            rv.set_null();
        }
        return;
    }
    let Some(realm) = args.this().get_creation_context(scope) else { return; };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let context = match kind {
        CanvasContextKind::TwoD => build_offscreen_2d_context_object(scope),
        CanvasContextKind::WebGl => build_webgl_context_object(scope),
        CanvasContextKind::WebGl2 => build_webgl2_context_object(scope),
    };
    let Some(context) = context else {
        rv.set_null();
        return;
    };
    // Reacquiring a context must retain its GL state, and an OffscreenCanvas
    // cannot switch context modes after the first successful acquisition.
    set_private_value(
        scope,
        args.this(),
        OFFSCREEN_CANVAS_CONTEXT_SLOT,
        context.into(),
    );
    let label = v8str(scope, kind.label());
    set_private_value(
        scope,
        args.this(),
        OFFSCREEN_CANVAS_CONTEXT_KIND_SLOT,
        label.into(),
    );
    attach_canvas_like_context_object(scope, args.this(), context);
    if matches!(kind, CanvasContextKind::WebGl | CanvasContextKind::WebGl2) {
        super::initialize_webgl_context_attributes(scope, context, args.get(1));
    }
    rv.set(context.into());
}

/// 将配置URL或显式后端编码为Blob；参数为options与receiver，返回Promise；非法receiver/选项报错，零尺寸拒绝IndexSizeError；不创建像素后备。
pub(crate) fn offscreen_canvas_convert_to_blob_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !offscreen_canvas_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    let promise = resolver.get_promise(scope);
    let canvas=args.this();
    let Some(realm)=canvas.get_creation_context(scope) else { return; };
    let scope=&mut v8::ContextScope::new(scope,realm);
    let mime = if args.get(0).is_null_or_undefined() { None } else if let Ok(options)=v8::Local::<v8::Object>::try_from(args.get(0)) {
        let key=v8str(scope,"type");let Some(value)=options.get(scope,key.into()) else { return; };
        if value.is_undefined() { None } else { let Some(value)=value.to_string(scope) else { return; };Some(value.to_rust_string_lossy(scope).to_ascii_lowercase()) }
    } else { throw_type_error(scope,"Failed to execute 'convertToBlob' on 'OffscreenCanvas': parameter 1 is not of type 'ImageEncodeOptions'.");return; };
    if super::backing_store::canvas_like_dimensions(scope,canvas).is_some_and(|(w,h)|w==0||h==0) {
        let error=crate::context_bootstrap::new_dom_exception_value(scope,"The size of OffscreenCanvas is zero.","IndexSizeError");
        let _=resolver.reject(scope,error);rv.set(promise.into());return;
    }
    let (bytes,mime)=super::blob_output::blob_bytes(scope,canvas,mime.as_deref());
    let value=build_blob_object(scope,bytes,mime).map(Into::into).unwrap_or_else(||v8::undefined(scope).into());
    let _ = resolver.resolve(scope, value);
    rv.set(promise.into());
}

const OFFSCREEN_CANVAS_ATTRIBUTE_SLOTS: &[&str] =
    &[OFFSCREEN_CANVAS_WIDTH_SLOT, OFFSCREEN_CANVAS_HEIGHT_SLOT];

pub(super) fn init_offscreen_canvas_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    width: u32,
    height: u32,
) {
    OffscreenCanvasObjectDeclaration::new(width as f64, height as f64)
        .bind_into(scope, object)
        .expect("OffscreenCanvas declaration should initialize object");
    reset_canvas_like_backing_store(scope, object);
}

pub(super) fn offscreen_canvas_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::OffscreenCanvas::is_instance(scope, receiver)
}
