use super::*;

pub(crate) fn canvas_context_create_image_data_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if args.length() == 1 && !v8::Local::<v8::Object>::try_from(args.get(0)).is_ok_and(|object| crate::web_api_interfaces::ImageData::is_instance(scope, object)) {
        crate::util::throw_type_error(scope, "parameter 1 is not of type 'ImageData'.");
        return;
    }
    let dimensions = if let Ok(object) = v8::Local::<v8::Object>::try_from(args.get(0)) {
        image_data_dimensions_from_object(scope, object)
            .or_else(|| image_data_width_height_from_webidl_args(scope, &args))
    } else {
        image_data_width_height_from_webidl_args(scope, &args)
    };
    let Some((width, height)) = dimensions else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    if let Some(image_data) = build_image_data_object(scope, width, height) {
        rv.set(image_data.into());
    } else {
        rv.set(v8::undefined(scope).into());
    }
}

pub(crate) fn canvas_context_put_image_data_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(canvas) = canvas_owner_from_context(scope, args.this()) else {
        return;
    };
    let (image_data, dx, dy, dirty_rect) = if args.length() >= 7 {
        let Some(parsed) = webidl::parse_args::<CanvasContextPutImageDataDirtyArgs>(scope, &args)
        else {
            return;
        };
        let Some(dirty_rect) = normalized_image_data_dirty_rect(
            scope,
            parsed.dirty_x,
            parsed.dirty_y,
            parsed.dirty_width,
            parsed.dirty_height,
        ) else {
            return;
        };
        (parsed.image_data, parsed.dx, parsed.dy, Some(dirty_rect))
    } else {
        let Some(parsed) = webidl::parse_args::<CanvasContextPutImageDataArgs>(scope, &args) else {
            return;
        };
        (parsed.image_data, parsed.dx, parsed.dy, None)
    };
    let Some((source_width, source_height)) = image_data_dimensions_from_object(scope, image_data)
    else {
        throw_type_error(
            scope,
            "CanvasRenderingContext2D.putImageData: argument 1 is not an ImageData object.",
        );
        return;
    };
    let Some(bytes) = image_data_bytes_from_object(scope, image_data) else {
        return;
    };

    let (dirty_x, dirty_y, dirty_width, dirty_height) = if args.length() >= 7 {
        dirty_rect.unwrap_or((0, 0, 0, 0))
    } else {
        (0, 0, source_width as i32, source_height as i32)
    };

    let _ = with_canvas_like_pixels_mut(scope, canvas, |pixels, width, height| {
        blit_image_data(
            pixels,
            width,
            height,
            &bytes,
            source_width,
            source_height,
            dx,
            dy,
            dirty_x,
            dirty_y,
            dirty_width,
            dirty_height,
        );
    });
}

pub(crate) fn canvas_context_get_image_data_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<CanvasContextGetImageDataArgs>(scope, &args) else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    let Some(width) = image_data_dimension_from_long(scope, parsed.sw, "The source width is 0.") else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    let Some(height) = image_data_dimension_from_long(scope, parsed.sh, "The source height is 0.") else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    if byte_len(width, height).is_none() {
        crate::util::throw_range_error(scope, "Out of memory at ImageData creation");
        rv.set(v8::undefined(scope).into());
        return;
    }
    let source_x = parsed.sx.saturating_add(parsed.sw.min(0));
    let source_y = parsed.sy.saturating_add(parsed.sh.min(0));
    let use_profile = canvas_owner_from_context(scope, args.this())
        .is_none_or(|canvas| crate::canvas_backend::profile_only(scope, canvas) || !web_api_interfaces::OffscreenCanvas::is_instance(scope, canvas));
    let bytes = if use_profile
        && let Some(bytes) = profile_image_data_bytes(scope, args.this(), source_x, source_y, width, height)
    {
        bytes
    } else if let Some(canvas) = canvas_owner_from_context(scope, args.this()) {
        canvas_like_pixels_copy(scope, canvas)
            .map(|(pixels, canvas_width, canvas_height)| {
                extract_image_data(
                    &pixels,
                    canvas_width,
                    canvas_height,
                    source_x,
                    source_y,
                    width,
                    height,
                )
            })
            .unwrap_or_else(|| blank_image_data(width, height))
    } else {
        blank_image_data(width, height)
    };
    let Some(image_data) = build_image_data_object_with_bytes(scope, width, height, bytes)
        .or_else(|| build_image_data_object(scope, width, height))
    else {
        rv.set(v8::undefined(scope).into());
        return;
    };
    rv.set(image_data.into());
}

/// 为当前 CanvasRenderingContext2D 读取匹配的 shape ImageData 行。
///
/// 参数为当前作用域、receiver context 和请求矩形；返回校验后的 RGBA8 字节，profile 行缺失或格式错误时返回 `None`。本函数不抛错误，调用方随后使用原 backing store 算法。
fn profile_image_data_bytes<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    context: v8::Local<'s, v8::Object>,
    source_x: i32,
    source_y: i32,
    width: u32,
    height: u32,
) -> Option<Vec<u8>> {
    let profile = crate::fingerprint_profile::for_object(scope, context)?;
    profile.section("canvas")?;
    let expected = byte_len(width, height)?;
    let fill_text = get_private_value(
        scope,
        context,
        super::CANVAS_CONTEXT_FILL_TEXT_SLOT,
    )
    .and_then(|value| value.to_string(scope))
    .map(|value| value.to_rust_string_lossy(scope))
    .unwrap_or_default();
    let table = profile.cap_value("canvas", "ImageData")?;
    let key = format!("{fill_text}{source_x},{source_y},{width},{height}");
    let data = table.get(&key)
        .or_else(|| (width == 5 && height == 5).then(|| table.get("0,0,5,5")).flatten())?
        .as_str()?;
    let bytes = data.split(',').map(str::parse::<u8>).collect::<Result<Vec<_>, _>>().ok()?;
    (bytes.len() == expected).then_some(bytes)
}

fn image_data_width_height_from_webidl_args<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<(u32, u32)> {
    let parsed = webidl::parse_args::<CanvasContextCreateImageDataSizeArgs>(scope, args)?;
    let width = image_data_dimension_from_long(scope, parsed.sw, "The source width is zero or not a number.")?;
    let height = image_data_dimension_from_long(scope, parsed.sh, "The source height is zero or not a number.")?;
    if byte_len(width, height).is_none() {
        // Blink 在长度溢出 32 位与分配失败时用两条只差句点的文案。
        let overflowed = u128::from(width) * u128::from(height) * 4 > u128::from(u32::MAX);
        crate::util::throw_range_error(scope, if overflowed { "Out of memory at ImageData creation." } else { "Out of memory at ImageData creation" });
        return None;
    }
    Some((width, height))
}

/// 校验 `getImageData`/`createImageData` 的边长并取绝对值（负值表示反向取区域）；`zero_message` 为边长为 0 时的正文。
fn image_data_dimension_from_long(scope: &mut v8::PinScope<'_, '_>, value: i32, zero_message: &str) -> Option<u32> {
    if value == 0 { webidl::throw_dom_exception(scope, "IndexSizeError", zero_message); return None; }
    Some(value.unsigned_abs())
}

fn normalized_image_data_dirty_rect(
    scope: &mut v8::PinScope<'_, '_>,
    dirty_x: i32,
    dirty_y: i32,
    dirty_width: i32,
    dirty_height: i32,
) -> Option<(i32, i32, i32, i32)> {
    let (dirty_x, dirty_width) = normalized_dirty_axis(scope, dirty_x, dirty_width)?;
    let (dirty_y, dirty_height) = normalized_dirty_axis(scope, dirty_y, dirty_height)?;
    Some((dirty_x, dirty_y, dirty_width, dirty_height))
}

fn normalized_dirty_axis(
    scope: &mut v8::PinScope<'_, '_>,
    start: i32,
    span: i32,
) -> Option<(i32, i32)> {
    if span >= 0 {
        return Some((start, span));
    }
    if span == i32::MIN {
        webidl::throw_index_size_error(scope);
        return None;
    }
    let start = start.checked_add(span).or_else(|| {
        webidl::throw_index_size_error(scope);
        None
    })?;
    Some((start, -span))
}

    pub(super) fn normalized_rect<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    prefix: &'static str,
) -> Option<(i32, i32, i32, i32)> {
    canvas_normalize_rect(
        canvas_unrestricted_double_arg(scope, args, 0, prefix)?,
        canvas_unrestricted_double_arg(scope, args, 1, prefix)?,
        canvas_unrestricted_double_arg(scope, args, 2, prefix)?,
        canvas_unrestricted_double_arg(scope, args, 3, prefix)?,
    )
}

pub(super) fn normalized_draw_image_args<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    source_width: f64,
    source_height: f64,
) -> Option<DrawImageBlit> {
    if args.length() >= 9 {
        return DrawImageBlit::new(
            canvas_unrestricted_double_arg(scope, args, 1, "CanvasRenderingContext2D.drawImage")?,
            canvas_unrestricted_double_arg(scope, args, 2, "CanvasRenderingContext2D.drawImage")?,
            canvas_unrestricted_double_arg(scope, args, 3, "CanvasRenderingContext2D.drawImage")?,
            canvas_unrestricted_double_arg(scope, args, 4, "CanvasRenderingContext2D.drawImage")?,
            canvas_unrestricted_double_arg(scope, args, 5, "CanvasRenderingContext2D.drawImage")?,
            canvas_unrestricted_double_arg(scope, args, 6, "CanvasRenderingContext2D.drawImage")?,
            canvas_unrestricted_double_arg(scope, args, 7, "CanvasRenderingContext2D.drawImage")?,
            canvas_unrestricted_double_arg(scope, args, 8, "CanvasRenderingContext2D.drawImage")?,
        );
    }
    if args.length() >= 5 {
        return DrawImageBlit::new(
            0.0,
            0.0,
            source_width,
            source_height,
            canvas_unrestricted_double_arg(scope, args, 1, "CanvasRenderingContext2D.drawImage")?,
            canvas_unrestricted_double_arg(scope, args, 2, "CanvasRenderingContext2D.drawImage")?,
            canvas_unrestricted_double_arg(scope, args, 3, "CanvasRenderingContext2D.drawImage")?,
            canvas_unrestricted_double_arg(scope, args, 4, "CanvasRenderingContext2D.drawImage")?,
        );
    }
    if args.length() >= 3 {
        return DrawImageBlit::new(
            0.0,
            0.0,
            source_width,
            source_height,
            canvas_unrestricted_double_arg(scope, args, 1, "CanvasRenderingContext2D.drawImage")?,
            canvas_unrestricted_double_arg(scope, args, 2, "CanvasRenderingContext2D.drawImage")?,
            source_width,
            source_height,
        );
    }
    None
}

fn blank_image_data(width: u32, height: u32) -> Vec<u8> {
    vec![0; byte_len(width, height).unwrap_or(0)]
}
