mod binary;
mod text_json;

use super::super::fetch_surface::{
    is_branded_request_object, is_branded_response_object, request_clone_callback,
    response_clone_callback, REQUEST_BODY_USED_SLOT, REQUEST_HEADERS_SLOT,
    RESPONSE_BODY_USED_SLOT, RESPONSE_HEADERS_SLOT,
};
use super::*;
use moli_web_mime::{
    extract_response_mime_type, is_form_urlencoded_mime, multipart_form_data_boundary,
};

use self::binary::{
    response_array_buffer_callback, response_blob_callback, response_bytes_callback,
};
use self::text_json::{response_json_callback, response_text_callback};
use moli_webapi_declare::WebApiFunctionTemplate;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = crate::web_api_interfaces::Request, enumerable)]
struct RequestBodyTemplateMethodsDeclaration {
    #[webapi(method = "arrayBuffer", length = 0, callback = response_array_buffer_callback, returns_promise)]
    array_buffer: (),
    #[webapi(method = "blob", length = 0, callback = response_blob_callback, returns_promise)]
    blob: (),
    #[webapi(method = "clone", length = 0, callback = request_clone_callback)]
    clone: (),
    #[webapi(method = "formData", length = 0, callback = response_form_data_callback, returns_promise)]
    form_data: (),
    #[webapi(method = "json", length = 0, callback = response_json_callback, returns_promise)]
    json: (),
    #[webapi(method = "text", length = 0, callback = response_text_callback, returns_promise)]
    text: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = crate::web_api_interfaces::Request, enumerable)]
struct RequestBodyTailTemplateMethodsDeclaration {
    #[webapi(method = "bytes", length = 0, callback = response_bytes_callback, returns_promise)]
    bytes: (),
    #[webapi(method = "textStream", length = 0, callback = response_text_stream_callback)]
    text_stream: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = crate::web_api_interfaces::Response, enumerable)]
struct ResponseBodyTemplateMethodsDeclaration {
    #[webapi(method = "arrayBuffer", length = 0, callback = response_array_buffer_callback, returns_promise)]
    array_buffer: (),
    #[webapi(method = "blob", length = 0, callback = response_blob_callback, returns_promise)]
    blob: (),
    #[webapi(method = "clone", length = 0, callback = response_clone_callback)]
    clone: (),
    #[webapi(method = "formData", length = 0, callback = response_form_data_callback, returns_promise)]
    form_data: (),
    #[webapi(method = "json", length = 0, callback = response_json_callback, returns_promise)]
    json: (),
    #[webapi(method = "text", length = 0, callback = response_text_callback, returns_promise)]
    text: (),
    #[webapi(method = "bytes", length = 0, callback = response_bytes_callback, returns_promise)]
    bytes: (),
    #[webapi(method = "textStream", length = 0, callback = response_text_stream_callback)]
    text_stream: (),
}

/// `Request`/`Response.textStream()`：占用正文并返回 UTF-8 解码后的可读流；正文已读或被锁定时同步抛 `TypeError`，空正文得到已关闭的流。
fn response_text_stream_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(receiver) = body_receiver(scope, args.this()) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    if !begin_body_consumption(scope, args.this(), receiver) {
        throw_type_error(scope, "body stream already read");
        return;
    }
    let source = body_stream_object(scope, args.this()).or_else(|| {
        let buffer = v8::ArrayBuffer::new(scope, 0);
        crate::context_bootstrap::new_readable_stream_from_array_buffer(scope, buffer, 0)
    });
    if let Some(stream) = source.and_then(|source| crate::context_bootstrap::decoded_text_stream(scope, source)) {
        rv.set(stream.into());
    }
}

/// 为 Request/Response 共用的 Body 算法安装所属接口的 Promise 操作。
///
/// 参数：`scope` 为当前作用域；`prototype` 为待安装模板；`request` 表示所属接口为 Request。
/// 返回值：无。异常：无额外异常，安装失败沿用原声明层处理。
/// 注意事项：接口在安装时静态选定，不能从 this 的可变原型推断，确保错误文本和品牌均正确。
pub(in crate::network_host) fn install_response_body_methods<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
    request: bool,
) {
    if request {
        RequestBodyTemplateMethodsDeclaration::initialize_prototype_template(scope, prototype);
    } else {
        ResponseBodyTemplateMethodsDeclaration::initialize_prototype_template(scope, prototype);
    }
}

pub(crate) fn install_request_body_tail_methods<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
) {
    RequestBodyTailTemplateMethodsDeclaration::initialize_prototype_template(scope, prototype);
}

fn response_form_data_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(consumption) = begin_body_consumption_promise(scope, &args, &mut rv) else {
        return;
    };

    let content_type = body_mime_type(scope, &consumption);
    let multipart_boundary = multipart_form_data_boundary(&content_type);
    if !is_urlencoded_content_type(&content_type)
        && multipart_boundary.is_none()
        && !network_body_value_is_pending_stream(scope, consumption.object)
    {
        reject_body_form_data(
            scope,
            consumption.resolver,
            BODY_FORM_DATA_UNSUPPORTED_CONTENT_TYPE_ERROR_TEXT,
        );
        rv.set(consumption.promise.into());
        return;
    }

    finish_body_consumption(
        scope,
        &mut rv,
        consumption,
        NetworkBodyConsumptionKind::FormData { content_type },
    );
}

struct BodyConsumptionPromise<'scope> {
    object: v8::Local<'scope, v8::Object>,
    receiver: BodyReceiver,
    resolver: v8::Local<'scope, v8::PromiseResolver>,
    promise: v8::Local<'scope, v8::Promise>,
}

#[derive(Clone, Copy)]
enum BodyReceiver {
    Request,
    Response,
}

fn begin_body_consumption_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) -> Option<BodyConsumptionPromise<'s>> {
    let object = args.this();
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        rv.set_undefined();
        return None;
    };
    let promise = resolver.get_promise(scope);
    let Some(receiver) = body_receiver(scope, object) else {
        reject_body_illegal_receiver(scope, resolver);
        rv.set(promise.into());
        return None;
    };
    if !begin_body_consumption(scope, object, receiver) {
        // 由 Promise 适配器转成拒绝并补上所属接口与成员名。
        throw_type_error(scope, "body stream already read");
        return None;
    }
    Some(BodyConsumptionPromise {
        object,
        receiver,
        resolver,
        promise,
    })
}

fn finish_body_consumption<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    consumption: BodyConsumptionPromise<'s>,
    kind: NetworkBodyConsumptionKind,
) {
    match consume_network_body_value_from_object(scope, consumption.object, kind) {
        NetworkBodyConsumption::Ready(value) => {
            let _ = consumption.resolver.resolve(scope, value);
        }
        NetworkBodyConsumption::Rejected(error) => {
            let _ = consumption.resolver.reject(scope, error);
        }
        NetworkBodyConsumption::Pending(pending) => {
            rv.set(pending.into());
            return;
        }
        NetworkBodyConsumption::Failed => {
            reject_body_materialization_failure(scope, consumption.resolver);
        }
    }
    rv.set(consumption.promise.into());
}

fn reject_body_form_data<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    message: &str,
) {
    reject_body_type_error(scope, resolver, message);
}

fn body_headers<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    receiver: BodyReceiver,
) -> Option<Vec<(String, Vec<u8>)>> {
    match receiver {
        BodyReceiver::Response => response_slot_object(scope, object, RESPONSE_HEADERS_SLOT)
            .map(|headers| headers_entries(scope, headers)),
        BodyReceiver::Request => request_slot_object(scope, object, REQUEST_HEADERS_SLOT)
            .map(|headers| headers_entries(scope, headers)),
    }
    .map(|headers| {
        moli_fetch::headers_from_byte_strings(&headers).expect("Headers contain ByteStrings")
    })
}

fn is_urlencoded_content_type(content_type: &str) -> bool {
    is_form_urlencoded_mime(content_type)
}

fn body_mime_type<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    consumption: &BodyConsumptionPromise<'s>,
) -> String {
    body_headers(scope, consumption.object, consumption.receiver)
        .as_deref()
        .and_then(extract_response_mime_type)
        .map(|mime| mime.to_string())
        .unwrap_or_default()
}

/// `blob()` 结果的类型：直接取合并后的 Content-Type 原文并转小写，不做 MIME 规范化；含非可打印 ASCII 时为空，与 Blob 构造相同。
fn body_blob_type<'s>(scope: &mut v8::PinScope<'s, '_>, consumption: &BodyConsumptionPromise<'s>) -> String {
    let headers = body_headers(scope, consumption.object, consumption.receiver).unwrap_or_default();
    let combined = moli_web_mime::response_header_values(&headers, "content-type").join(", ").to_ascii_lowercase();
    if combined.bytes().all(|byte| (0x20..=0x7e).contains(&byte)) { combined } else { String::new() }
}

fn begin_body_consumption<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    receiver: BodyReceiver,
) -> bool {
    let Some(body) = body_stream_object(scope, object) else {
        // Consuming a null body performs the empty conversion without disturbing it.
        return true;
    };
    if readable_body_stream_unusable(scope, body) {
        return false;
    }
    match receiver {
        BodyReceiver::Response => {
            if response_slot_bool(scope, object, RESPONSE_BODY_USED_SLOT) {
                return false;
            }
            set_response_slot_bool(scope, object, RESPONSE_BODY_USED_SLOT, true);
            true
        }
        BodyReceiver::Request => {
            if request_slot_bool(scope, object, REQUEST_BODY_USED_SLOT) {
                return false;
            }
            set_request_slot_bool(scope, object, REQUEST_BODY_USED_SLOT, true);
            true
        }
    }
}

fn body_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<BodyReceiver> {
    if is_branded_response_object(scope, object) {
        return Some(BodyReceiver::Response);
    }
    if is_branded_request_object(scope, object) {
        return Some(BodyReceiver::Request);
    }
    None
}

fn reject_body_materialization_failure<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
) {
    reject_body_type_error(scope, resolver, "Failed to materialize response body");
}

fn reject_body_type_error<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    message: &str,
) {
    let error = v8_string(scope, message)
        .map(|message| moli_v8_util::type_error(scope, message))
        .unwrap_or_else(|| v8::undefined(scope).into());
    let _ = resolver.reject(scope, error);
}

fn reject_body_illegal_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
) {
    reject_body_type_error(scope, resolver, "Illegal invocation");
}