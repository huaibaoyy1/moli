use crate::{
    context_bootstrap::{new_dom_exception_value, queue_file_reading_task},
    page_task_queue::RendererPageFileReadingTaskKind,
    util::v8_string,
};

use super::{array_buffer_from_bytes, blob_bytes_from_object, new_uint8_array_from_bytes};

#[repr(u32)]
pub(super) enum ReadMode {
    Text,
    ArrayBuffer,
    Bytes,
}

/// 为经过 WebIDL 校验的 `blob` 建立 `mode` 对应的读取，并将 Promise 写入 `rv`。
/// Promise 使用方法所在 Realm，队列使用 Blob 所属 Realm。无可用队列时拒绝 Promise。
pub(super) fn queue_read<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    blob: v8::Local<'s, v8::Object>,
    mode: ReadMode,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    rv.set(resolver.get_promise(scope).into());
    let target = moli_webapi_declare::web_api_object_target(scope, blob);
    if let Some(blob) = target
        && let Some(owner) = blob.get_creation_context(scope)
    {
        // 任务保留 Blob 句柄，等到被选中再复制结果字节。
        let format = v8::Integer::new_from_unsigned(scope, mode as u32);
        let data =
            v8::Array::new_with_elements(scope, &[resolver.into(), blob.into(), format.into()]);
        if let Some(callback) = v8::Function::builder(complete)
            .data(data.into())
            .build(scope)
        {
            let owner_scope = &mut v8::ContextScope::new(scope, owner);
            if queue_file_reading_task(
                owner_scope,
                RendererPageFileReadingTaskKind::BlobRead,
                callback,
            ) {
                return;
            }
        }
    }
    let error = new_dom_exception_value(
        scope,
        "Blob read has no live execution owner",
        "NotReadableError",
    );
    let _ = resolver.reject(scope, error);
}

/// 在 Promise 的 Realm 按 `args` 内部数据结清读取。结果或 Blob 缺失时拒绝 Promise。
/// `rv` 不承载结果，任务只能由所属 FileReading owner 执行。
fn complete<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let data = v8::Local::<v8::Array>::try_from(args.data()).expect("Blob read task data");
    let resolver = data
        .get_index(scope, 0)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .expect("Blob read resolver");
    // 只有原生提交函数能写入该参数，且值由 PromiseResolver::new 创建。
    let resolver = unsafe { v8::Local::<v8::PromiseResolver>::cast_unchecked(resolver) };
    let blob = data
        .get_index(scope, 1)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .expect("Blob read source");
    let mode = data
        .get_index(scope, 2)
        .and_then(|value| value.uint32_value(scope))
        .expect("Blob read mode");
    let Some(bytes) = blob_bytes_from_object(scope, blob) else {
        let error =
            new_dom_exception_value(scope, "Blob data is no longer readable", "NotReadableError");
        let _ = resolver.reject(scope, error);
        return;
    };
    let scope = std::pin::pin!(v8::TryCatch::new(scope));
    let scope = &mut scope.init();
    let value = match mode {
        0 => v8_string(scope, &moli_encoding::decode_utf8(&bytes)).map(Into::into),
        1 => array_buffer_from_bytes(scope, bytes).map(Into::into),
        2 => new_uint8_array_from_bytes(scope, bytes).map(Into::into),
        _ => unreachable!("invalid Blob read mode"),
    };
    if let Some(value) = value {
        let _ = resolver.resolve(scope, value);
    } else if !scope.is_execution_terminating() {
        let error = scope.exception().unwrap_or_else(|| {
            let message = v8_string(scope, "Could not allocate Blob read result")
                .unwrap_or_else(|| v8::String::empty(scope));
            v8::Exception::error(scope, message)
        });
        scope.reset();
        let _ = resolver.reject(scope, error);
    }
}
