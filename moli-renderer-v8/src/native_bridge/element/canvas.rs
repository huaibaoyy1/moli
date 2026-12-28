use crate::{
    context_bootstrap::{
        CanvasContextKind, attach_canvas_like_context_object, build_bitmap_renderer_context_object,
        build_canvas_rendering_context_2d_object, build_offscreen_canvas_object,
        build_webgl_context_object, build_webgl2_context_object, canvas_like_to_data_url,
    },
    util::{get_private_value, set_private_value, v8_string},
    webidl,
};

use super::super::node::node_runtime_and_handle_from_object_or_detached;
use super::set_reflected_attribute;

const CANVAS_CONTEXT_KIND_SLOT: &str = "__moliCanvasContextKind";
/// 画布已调用过 `transferControlToOffscreen()`。
const CANVAS_TRANSFERRED_SLOT: &str = "__moliCanvasTransferred";
const CANVAS_CONTEXT_2D_SLOT: &str = "__moliCanvasContext2D";
const CANVAS_CONTEXT_WEBGL_SLOT: &str = "__moliCanvasContextWebGL";
const CANVAS_CONTEXT_WEBGL2_SLOT: &str = "__moliCanvasContextWebGL2";
const CANVAS_CONTEXT_BITMAP_SLOT: &str = "__moliCanvasContextBitmapRenderer";

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "HTMLCanvasElement.getContext")]
struct HtmlCanvasGetContextArgs {
    #[webidl(required, converter = "enum")]
    kind: CanvasContextKind,
}

fn canvas_context_slot(kind: CanvasContextKind) -> &'static str {
    match kind {
        CanvasContextKind::TwoD => CANVAS_CONTEXT_2D_SLOT,
        CanvasContextKind::WebGl => CANVAS_CONTEXT_WEBGL_SLOT,
        CanvasContextKind::WebGl2 => CANVAS_CONTEXT_WEBGL2_SLOT,
        CanvasContextKind::BitmapRenderer => CANVAS_CONTEXT_BITMAP_SLOT,
    }
}

pub(crate) fn html_canvas_width_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set_uint32(canvas_dimension_value(scope, args.this(), "width", 300));
}

pub(crate) fn html_canvas_width_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let canvas = args.this();
    let _ = set_canvas_dimension_attribute(
        scope,
        canvas,
        "width",
        args.get(0),
        "HTMLCanvasElement",
        "width",
        300,
    );
    rv.set_undefined();
}

pub(crate) fn html_canvas_height_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set_uint32(canvas_dimension_value(scope, args.this(), "height", 150));
}

pub(crate) fn html_canvas_height_setter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let canvas = args.this();
    let _ = set_canvas_dimension_attribute(
        scope,
        canvas,
        "height",
        args.get(0),
        "HTMLCanvasElement",
        "height",
        150,
    );
    rv.set_undefined();
}

fn set_canvas_dimension_attribute<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    canvas: v8::Local<'s, v8::Object>,
    name: &str,
    value: v8::Local<'s, v8::Value>,
    owner: &'static str,
    property: &'static str,
    default_value: u32,
) -> bool {
    if canvas_is_transferred(scope, canvas) {
        crate::native_bridge::throw_dom_exception(scope, "InvalidStateError", 11, "Cannot resize canvas after call to transferControlToOffscreen().");
        return false;
    }
    let converted = match webidl::convert::<webidl::UnsignedLong>(
        scope,
        value,
        webidl::Context::member(owner, property),
    ) {
        Ok(value) if value.0 <= i32::MAX as u32 => value.0,
        Ok(_) => default_value,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return false;
        }
    };
    let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object_or_detached(scope, canvas)
    else {
        return false;
    };
    set_reflected_attribute(scope, runtime_ptr, handle, name, &converted.to_string());
    true
}

/// 画布元素的内容宽高；不是画布节点时返回默认尺寸。
pub(crate) fn canvas_content_size<'s>(scope: &mut v8::PinScope<'s, '_>, canvas: v8::Local<'s, v8::Object>) -> (u32, u32) {
    (canvas_dimension_value(scope, canvas, "width", 300), canvas_dimension_value(scope, canvas, "height", 150))
}

/// 画布的控制权是否已转移给 OffscreenCanvas。
fn canvas_is_transferred<'s>(scope: &mut v8::PinScope<'s, '_>, canvas: v8::Local<'s, v8::Object>) -> bool {
    get_private_value(scope, canvas, CANVAS_TRANSFERRED_SLOT).is_some()
}

/// 从 `scope` 中 `object` 的原生节点读取 `name` 尺寸，节点无效或值不可用时返回 `default`。
fn canvas_dimension_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &str,
    default: u32,
) -> u32 {
    let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object_or_detached(scope, object)
    else {
        return default;
    };
    canvas_content_dimension(unsafe { &*runtime_ptr }, handle, name, default)
}

/// 仅用 `runtime` 中 `handle` 的无命名空间 `name` 尺寸。在 getter 与 Offscreen 工厂应用同一解析和 `default`，不执行脚本。
fn canvas_content_dimension(runtime: &super::super::JsContextHost, handle: crate::document_runtime::DomHandle, name: &str, default: u32) -> u32 {
    runtime.dom_host().get_attribute_ns(handle, None, name)
        .and_then(|value| parse_unsigned_long_prefix(&value))
        .filter(|value| *value <= i32::MAX as u32)
        .unwrap_or(default)
}

fn parse_unsigned_long_prefix(value: &str) -> Option<u32> {
    let value = value.trim_start_matches(|ch: char| ch.is_ascii_whitespace());
    let (value, negative) = if let Some(value) = value.strip_prefix('+') {
        (value, false)
    } else if let Some(value) = value.strip_prefix('-') {
        (value, true)
    } else {
        (value, false)
    };
    let digits = value
        .chars()
        .take_while(|ch| ch.is_ascii_digit())
        .collect::<String>();
    if digits.is_empty() {
        return None;
    }
    let value = digits.parse::<u32>().ok()?;
    if negative && value != 0 {
        return None;
    }
    Some(value)
}

pub(crate) fn canvas_get_context_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(kind) = webidl::try_parse_args::<HtmlCanvasGetContextArgs>(scope, &args)
        .ok()
        .map(|parsed| parsed.kind)
    else {
        rv.set_null();
        return;
    };
    let canvas = args.this();
    if canvas_is_transferred(scope, canvas) {
        crate::native_bridge::throw_dom_exception(scope, "InvalidStateError", 11, "Cannot get context from a canvas that has transferred its control to offscreen.");
        return;
    }
    if let Some(existing_kind) =
        get_private_value(scope, canvas, CANVAS_CONTEXT_KIND_SLOT)
            .and_then(|value| CanvasContextKind::parse(&value.to_rust_string_lossy(scope)))
    {
        if existing_kind != kind {
            rv.set_null();
            return;
        }
        let slot = canvas_context_slot(kind);
        if let Some(existing) = get_private_value(scope, canvas, slot) {
            rv.set(existing);
            return;
        }
    }

    let Some(realm) = canvas.get_creation_context(scope) else { return; };
    let scope = &mut v8::ContextScope::new(scope, realm);
    let Some(value) = (match kind {
        CanvasContextKind::TwoD => build_canvas_rendering_context_2d_object(scope).map(Into::into),
        CanvasContextKind::WebGl => build_webgl_context_object(scope).map(Into::into),
        CanvasContextKind::WebGl2 => build_webgl2_context_object(scope).map(Into::into),
        CanvasContextKind::BitmapRenderer => build_bitmap_renderer_context_object(scope).map(Into::into),
    }) else {
        rv.set_null();
        return;
    };
    if kind == CanvasContextKind::TwoD
        && let Ok(context) = v8::Local::<v8::Object>::try_from(value)
        && !crate::context_bootstrap::initialize_2d_context_attributes(scope, context, args.get(1), "HTMLCanvasElement")
    {
        return;
    }
    let Some(kind_value) = v8_string(scope, kind.label()) else {
        rv.set_null();
        return;
    };
    set_private_value(scope, canvas, CANVAS_CONTEXT_KIND_SLOT, kind_value.into());
    set_private_value(scope, canvas, canvas_context_slot(kind), value);
    if let Ok(context) = v8::Local::<v8::Object>::try_from(value)
    {
        attach_canvas_like_context_object(scope, canvas, context);
        if matches!(kind, CanvasContextKind::WebGl | CanvasContextKind::WebGl2) {
            crate::context_bootstrap::initialize_webgl_context_attributes(scope, context, args.get(1));
        }
    }
    rv.set(value);
}

/// 用 `scope` 按 `args` 对应 Canvas 的内容尺寸创建 OffscreenCanvas 并写入 `rv`，节点或创建失败时返回 null。
pub(crate) fn canvas_transfer_control_to_offscreen_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok((runtime_ptr, handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        rv.set_null();
        return;
    };
    let canvas = args.this();
    if canvas_is_transferred(scope, canvas) {
        crate::native_bridge::throw_dom_exception(scope, "InvalidStateError", 11, "Cannot transfer control from a canvas for more than one time.");
        return;
    }
    if get_private_value(scope, canvas, CANVAS_CONTEXT_KIND_SLOT).is_some() {
        crate::native_bridge::throw_dom_exception(scope, "InvalidStateError", 11, "Cannot transfer control from a canvas that has a rendering context.");
        return;
    }
    let transferred = v8::Boolean::new(scope, true).into();
    set_private_value(scope, canvas, CANVAS_TRANSFERRED_SLOT, transferred);
    let runtime = unsafe { &*runtime_ptr };
    let width = canvas_content_dimension(runtime, handle, "width", 300);
    let height = canvas_content_dimension(runtime, handle, "height", 150);
    let value = build_offscreen_canvas_object(scope, width, height)
        .map(Into::into)
        .unwrap_or_else(|| v8::null(scope).into());
    rv.set(value);
}

pub(crate) fn canvas_to_data_url_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Ok((_runtime_ptr, _handle)) =
        node_runtime_and_handle_from_object_or_detached(scope, args.this())
    else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    let mime_type = (args.length() > 0 && !args.get(0).is_null_or_undefined())
        .then(|| args.get(0).to_string(scope))
        .flatten()
        .map(|value| value.to_rust_string_lossy(scope).to_ascii_lowercase());
    let Some(data_url) = canvas_like_to_data_url(scope, args.this(), mime_type.as_deref()) else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    if let Some(value) = v8_string(scope, &data_url) {
        rv.set(value.into());
    } else {
        rv.set(v8::undefined(scope).into());
    }
}
