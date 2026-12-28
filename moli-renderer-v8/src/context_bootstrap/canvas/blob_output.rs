//! Canvas配置URL到Blob的输出路径；不经过像素绘制，回调使用原生Blob任务而非Window timer。
use super::*;
use super::backing_store::{canvas_like_dimensions, canvas_like_to_data_url};

/// 从合法Canvas读取Blob内容；mime是请求类型，返回配置URL的原始字节或空Blob内容，不命中profile模式不编码。
/// Data URL格式错误按缺配置处理；只分配最终输出需要的字节，不建立像素后备。
pub(super) fn blob_bytes<'s>(scope: &mut v8::PinScope<'s, '_>, canvas: v8::Local<'s, v8::Object>, mime: Option<&str>) -> (Vec<u8>, String) {
    let fallback = mime.filter(|value|matches!(*value,"image/png"|"image/jpeg"|"image/webp")).unwrap_or("image/png").to_owned();
    let Some(value) = canvas_like_to_data_url(scope, canvas, mime) else { return (Vec::new(), fallback); };
    let Ok(url) = data_url::DataUrl::process(&value) else { return (Vec::new(), fallback); };
    let Ok((bytes, _)) = url.decode_to_vec() else { return (Vec::new(), fallback); };
    if bytes.is_empty() { return (bytes, fallback); }
    (bytes, url.mime_type().to_string())
}

/// HTMLCanvasElement.toBlob的原生实现；校验callback/类型并投递Blob异步任务，返回undefined。
/// 非Canvas receiver及非法callback抛TypeError，退役Document不交付回调；零尺寸按标准交付null。
pub(super) fn to_blob_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    if !web_api_interfaces::HTMLCanvasElement::is_instance(scope, args.this()) { throw_type_error(scope,"Illegal invocation"); return; }
    if args.length() < 1 { throw_type_error(scope,"Failed to execute 'toBlob' on 'HTMLCanvasElement': 1 argument required, but only 0 present."); return; }
    let Ok(callback) = v8::Local::<v8::Function>::try_from(args.get(0)) else { throw_type_error(scope,"Failed to execute 'toBlob' on 'HTMLCanvasElement': parameter 1 is not of type 'Function'."); return; };
    let mime = if args.get(1).is_undefined() { None } else { let Some(value)=args.get(1).to_string(scope) else { return; }; Some(value.to_rust_string_lossy(scope).to_ascii_lowercase()) };
    let canvas=args.this(); let Some(realm)=canvas.get_creation_context(scope) else { return; }; let scope=&mut v8::ContextScope::new(scope,realm);
    let value = if canvas_like_dimensions(scope,canvas).is_some_and(|(w,h)|w==0||h==0) { v8::null(scope).into() } else { let (bytes,mime)=blob_bytes(scope,canvas,mime.as_deref()); let Some(blob)=build_blob_object(scope,bytes,mime) else { return; }; blob.into() };
    let data=v8::Array::new(scope,2);let _=data.set_own_index(scope,0,callback.into());let _=data.set_own_index(scope,1,value);
    let Some(task)=v8::Function::builder(deliver_blob).data(data.into()).build(scope) else { return; };
    let _=super::super::file_api::queue_file_reading_task(scope,crate::page_task_queue::RendererPageFileReadingTaskKind::BlobRead,task);
}

/// 交付当前Document的Blob回调；参数来自内部任务data，返回undefined；用户异常交给已有任务错误边界处理。
fn deliver_blob<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(data)=v8::Local::<v8::Array>::try_from(args.data()) else { return; };let Some(value)=data.get_index(scope,0) else { return; };let Ok(callback)=v8::Local::<v8::Function>::try_from(value) else { return; };let Some(blob)=data.get_index(scope,1) else { return; };let receiver=v8::undefined(scope).into();let _=callback.call(scope,receiver,&[blob]);
}
