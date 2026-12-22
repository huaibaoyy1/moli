//! `getContext("bitmaprenderer")`：把 ImageBitmap 的内容转移到画布。

use moli_webapi_declare::v8;

use super::backing_store::{canvas_owner_from_context, with_canvas_like_pixels_mut};
use crate::util::throw_type_error;
use crate::web_api_interfaces;

/// 创建带原生品牌的 ImageBitmapRenderingContext；原型或品牌不可用时返回 None。
pub(crate) fn build_bitmap_renderer_context_object<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<v8::Local<'s, v8::Object>> {
    super::objects::build_branded_object(scope, "ImageBitmapRenderingContext", web_api_interfaces::ImageBitmapRenderingContext::DESCRIPTOR)
}

/// `ImageBitmapRenderingContext.canvas`：返回所属画布；非法 receiver 抛 TypeError。
pub(crate) fn bitmap_renderer_canvas_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::ImageBitmapRenderingContext::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    match canvas_owner_from_context(scope, args.this()) { Some(canvas) => rv.set(canvas.into()), None => rv.set_null() }
}

/// `transferFromImageBitmap(bitmap)`：取走位图内容并分离位图；传 null 清空画布。
///
/// shortcut: 位图比画布大或小时按左上角对齐裁剪，不改变画布输出尺寸；需要按位图尺寸导出时再单独保存位图。
/// 参数类型错误抛 TypeError，已分离的位图抛 InvalidStateError。
pub(crate) fn bitmap_renderer_transfer_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    const PREFIX: &str = "Failed to execute 'transferFromImageBitmap' on 'ImageBitmapRenderingContext':";
    if !web_api_interfaces::ImageBitmapRenderingContext::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    if args.length() == 0 { throw_type_error(scope, &format!("{PREFIX} 1 argument required, but only 0 present.")); return; }
    let Some(canvas) = canvas_owner_from_context(scope, args.this()) else { return; };
    if args.get(0).is_null_or_undefined() {
        with_canvas_like_pixels_mut(scope, canvas, |pixels, _, _| pixels.fill(0));
        return;
    }
    let bitmap = v8::Local::<v8::Object>::try_from(args.get(0)).ok().filter(|value| web_api_interfaces::ImageBitmap::is_instance(scope, *value));
    let Some(bitmap) = bitmap else { throw_type_error(scope, &format!("{PREFIX} parameter 1 is not of type 'ImageBitmap'.")); return; };
    let Some((source, source_width, source_height)) = super::image_bitmap::detach_image_bitmap(scope, bitmap) else {
        let error = crate::context_bootstrap::new_dom_exception_value(scope, &format!("{PREFIX} The input ImageBitmap has been detached"), "InvalidStateError");
        scope.throw_exception(error);
        return;
    };
    with_canvas_like_pixels_mut(scope, canvas, |pixels, width, height| {
        pixels.fill(0);
        let Some(source) = source else { return; };
        let columns = width.min(source_width) as usize * 4;
        for row in 0..height.min(source_height) as usize {
            let (to, from) = (row * width as usize * 4, row * source_width as usize * 4);
            if let (Some(target), Some(line)) = (pixels.get_mut(to..to + columns), source.get(from..from + columns)) { target.copy_from_slice(line); }
        }
    });
}
