mod paths;
mod request;
mod service_worker;

pub(crate) use self::paths::fetch_cache_mode;
use self::paths::{
    record_intercepted_fetch, reject_bad_port_fetch, reject_blocked_fetch,
    reject_csp_fetch, reject_offline_fetch, reject_url_policy_fetch, resolve_local_fetch,
    spawn_network_fetch,
};
use self::request::prepare_window_fetch_request;
use self::service_worker::dispatch_service_worker_fetch;
use super::promise::{FAILED_TO_FETCH, make_rejected_promise, make_rejected_promise_with_value};
use super::*;
use crate::native_bridge::abort::abort_error_value;
use crate::structured_clone::V8StructuredClonePayload;
use moli_webapi_declare::{ObjectLiteralDeclaration, WebApiObject};

#[derive(Default, WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct FetchAbortListenerOptionsDeclaration {
    #[webapi(init = true)]
    once: (),
}

fn window_fetch_abort_listener_id(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> Option<u64> {
    if let Ok(value) = v8::Local::<v8::BigInt>::try_from(value) {
        let (internal_id, lossless) = value.u64_value();
        return lossless.then_some(internal_id);
    }
    value
        .number_value(scope)
        .filter(|value| value.is_finite() && *value >= 1.0 && value.fract() == 0.0)
        .map(|value| value as u64)
}

fn window_fetch_abort_signal_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(internal_id) = window_fetch_abort_listener_id(scope, args.data()) else {
        rv.set_undefined();
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set_undefined();
        return;
    };
    let host = unsafe { &mut *host_ptr };
    let reason = Some(args.this())
        .and_then(|signal| host.abort_signal_reason(scope, signal))
        .unwrap_or_else(|| abort_error_value(scope));
    let reason_payload = structured_serialize_fetch_abort_reason(scope, reason);
    let _ = host.abort_fetch_promise(scope, internal_id, reason, reason_payload);
    rv.set_undefined();
}

fn structured_serialize_fetch_abort_reason<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    reason: v8::Local<'s, v8::Value>,
) -> Option<V8StructuredClonePayload> {
    let clone_value = error_name_message_snapshot(scope, reason).unwrap_or(reason);
    crate::context_bootstrap::structured_serialize_value_for_post_message(
        scope,
        clone_value,
        None,
        "AbortSignal",
    )
}

fn error_name_message_snapshot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Value>> {
    let global = scope.get_current_context().global(scope);
    let error_constructor = crate::util::registered_ecmascript_constructor(scope, global, "Error")?;
    if !value.instance_of(scope, error_constructor).unwrap_or(false) {
        return None;
    }
    let object = v8::Local::<v8::Object>::try_from(value).ok()?;
    let snapshot = ObjectLiteralDeclaration::bind(scope);
    for key in ["name", "message"] {
        let key_value = v8str(scope, key);
        if let Some(value) = object.get(scope, key_value.into()) {
            snapshot.set_value_property(scope, key_value.into(), value);
        }
    }
    Some(snapshot.into_value())
}

/// `window.fetch` 的原生入口；`args` 为调用参数，`rv` 返回 Promise。
/// 异常：只有跨源接收者会同步抛 `SecurityError`，其余错误都体现为被拒绝的 Promise。
/// 注意事项：读取已退役 Window 会留下 V8 访问检查异常；已给出 Promise 时丢弃它，避免盖过返回值。
pub(crate) fn window_fetch_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'s, v8::Value>,
) {
    v8::tc_scope!(let scope, scope);
    start_window_fetch(scope, args, rv);
    let returned_promise = rv.get(scope).is_promise();
    #[cfg(test)]
    eprintln!("fetch 诊断 caught={} promise={returned_promise}", scope.has_caught());
    if scope.has_caught() && !returned_promise { scope.rethrow(); }
}

/// 检查接收者、转换参数并发起请求；结果写入 `rv`，跨源接收者同步抛错。
fn start_window_fetch<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set(make_rejected_promise(scope, "failed to get native bridge").into());
        return;
    };

    let receiver = match crate::native_bridge::WindowOperationReceiver::capture_and_authorize(scope, args.this(), unsafe { &*host_ptr }) {
        Ok(receiver) => receiver,
        Err(crate::native_bridge::WindowOperationReceiverCaptureError::IllegalInvocation) => {
            // Promise-returning WebIDL operations convert callback-time
            // TypeErrors into rejected promises in the current realm. Blink
            // installs ExceptionToRejectPromiseScope before the brand check.
            rv.set(
                make_rejected_promise(
                    scope,
                    "Failed to execute 'fetch' on 'Window': Illegal invocation",
                )
                .into(),
            );
            return;
        }
        Err(crate::native_bridge::WindowOperationReceiverCaptureError::CrossOrigin) => {
            // V8's WindowProxy access check rejects a cross-origin receiver
            // before the operation can switch to its relevant realm.
            crate::native_bridge::throw_cross_origin_location_security_error(scope);
            return;
        }
    };

    // 参数转换在调用方 realm 中进行，缺参与字典错误也属于该 realm；getter 可能执行页面脚本，
    // 因此转换全部结束后才重新确认 receiver 仍然有效，地址则留到确定所属文档后解析。
    let parsed = match convert_fetch_arguments(scope, "Window", |scope| {
        convert_request_arguments(scope, &args, "fetch", |_, input| Ok(input))
    }) {
        Ok(parsed) => parsed,
        Err(exception) => {
            rv.set(make_rejected_promise_with_value(scope, exception).into());
            return;
        }
    };

    let Some(binding) = receiver.resolve_live_binding(unsafe { &*host_ptr }) else {
        // This also catches the subtle generation race where a RequestInit
        // getter navigated the iframe. Never look up the replacement
        // LocalWindow by the stable child handle.
        rv.set(
            make_rejected_promise(
                scope,
                "Failed to execute 'fetch' on 'Window': The global scope is shutting down.",
            )
            .into(),
        );
        return;
    };
    if let Ok(request) = v8::Local::<v8::Object>::try_from(args.get(0)) {
        mark_request_input_body_used_for_fetch(scope, request);
    }
    let fetch_context = crate::native_bridge::WindowFetchContext::from_realm(binding);
    let relevant_context = {
        let context = fetch_context.script_realm().context(scope);
        v8::Global::new(scope, context)
    };
    let relevant_context = v8::Local::new(scope, &relevant_context);
    let scope = &mut v8::ContextScope::new(scope, relevant_context);
    window_fetch_callback_in_relevant_realm(scope, parsed, fetch_context, rv);
}

fn window_fetch_callback_in_relevant_realm<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    mut parsed: RequestConstructionState,
    fetch_context: crate::native_bridge::WindowFetchContext,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set(make_rejected_promise(scope, "failed to get native bridge").into());
        return;
    };

    let host = unsafe { &mut *host_ptr };
    let signal = parsed.signal.take().map(|signal| v8::Local::new(scope, signal));
    let body_is_stream = parsed.body_stream.is_some();
    let prepared = match prepare_window_fetch_request(scope, parsed, fetch_context, host) {
        Ok(prepared) => prepared,
        Err(error) => {
            let exception = convert_fetch_arguments::<()>(scope, "Window", |_| Err(error.into_webidl_error())).unwrap_err();
            rv.set(make_rejected_promise_with_value(scope, exception).into());
            return;
        }
    };
    #[cfg(feature = "devtools-protocol")]
    host.break_on_dom_debugger_xhr_or_fetch_network_request(prepared.resolved_url.as_str());
    if let Some(signal) = signal
        && host.abort_signal_aborted(scope, signal)
    {
        let reason = host
            .abort_signal_reason(scope, signal)
            .unwrap_or_else(|| abort_error_value(scope));
        rv.set(make_rejected_promise_with_value(scope, reason).into());
        return;
    }

    let owner = prepared.request_scope();
    if let Some(violation) = host
        .check_document_connect_csp_for_owner(
            scope,
            owner,
            &prepared.document_url,
            &prepared.resolved_url,
        )
        .into_blocking_violation()
    {
        let message = crate::document_runtime::document_content_security_policy_error_message(
            &violation, "fetch",
        );
        reject_csp_fetch(host, prepared, message);
        rv.set(make_rejected_promise(scope, FAILED_TO_FETCH).into());
        return;
    }

    if let Err(error) = moli_url_policy::route_fetch_url(&prepared.resolved_url) {
        reject_url_policy_fetch(host, prepared, error.to_string());
        rv.set(make_rejected_promise(scope, FAILED_TO_FETCH).into());
        return;
    }

    if moli_fetch::should_request_be_blocked_due_to_bad_port(&prepared.resolved_url) {
        reject_bad_port_fetch(host, prepared);
        rv.set(make_rejected_promise(scope, FAILED_TO_FETCH).into());
        return;
    }

    if moli_fetch::FetchUrlList::new(&prepared.resolved_url, &[])
        .validate_request_mode(prepared.request_mode, &prepared.request_origin)
        .is_err()
    {
        rv.set(make_rejected_promise(scope, FAILED_TO_FETCH).into());
        return;
    }

    if let Err(error) = validate_no_cors_http_redirect_mode(
        &prepared.request_origin,
        &prepared.resolved_url,
        prepared.request_mode,
        prepared.redirect_mode,
    ) {
        reject_url_policy_fetch(host, prepared, error.to_string());
        rv.set(make_rejected_promise(scope, FAILED_TO_FETCH).into());
        return;
    }

    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        rv.set_undefined();
        return;
    };
    let promise = resolver.get_promise(scope);

    if host.is_url_blocked(&prepared.resolved_url) {
        reject_blocked_fetch(host, prepared);
        rv.set(make_rejected_promise(scope, FAILED_TO_FETCH).into());
        return;
    }

    // Renderer-owned URLs, including local errors, bypass network interception.
    match resolve_local_fetch(host, &prepared) {
        Ok(Some(response)) => {
            let response_obj = build_fetch_response_object_for_request_mode(
                scope,
                &prepared.request_origin,
                FetchResponseRequest {
                    method: &prepared.method,
                    mode: prepared.request_mode,
                },
                response,
            );
            resolver.resolve(scope, response_obj.into());
            rv.set(promise.into());
            return;
        }
        Ok(None) => {}
        Err(_) => {
            rv.set(make_rejected_promise(scope, FAILED_TO_FETCH).into());
            return;
        }
    }

    if host.should_intercept_subresource(SubresourceResourceType::Fetch) {
        record_intercepted_fetch(scope, host, resolver, prepared);
        rv.set(promise.into());
        return;
    }

    if body_is_stream {
        // shortcut: 流式正文需要 HTTP/2 双工上传，这里按 HTTP/1.1 上的浏览器行为拒绝；接入流式上传后移除。
        reject_url_policy_fetch(host, prepared, "streaming request bodies require HTTP/2".to_owned());
        rv.set(make_rejected_promise(scope, FAILED_TO_FETCH).into());
        return;
    }

    if host.network_offline() {
        reject_offline_fetch(host, prepared);
        rv.set(make_rejected_promise(scope, FAILED_TO_FETCH).into());
        return;
    }

    if let Some(internal_id) = dispatch_service_worker_fetch(scope, host, resolver, &prepared) {
        if let Some(signal) = signal {
            install_window_fetch_abort_listener(scope, signal, internal_id);
        }
        rv.set(promise.into());
        return;
    }

    let internal_id = spawn_network_fetch(scope, host, resolver, prepared);
    if let Some(signal) = signal {
        install_window_fetch_abort_listener(scope, signal, internal_id);
    }
    rv.set(promise.into());
}

fn install_window_fetch_abort_listener<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    signal: v8::Local<'s, v8::Object>,
    internal_id: u64,
) {
    let Some(listener) = v8::Function::builder(window_fetch_abort_signal_callback)
        .data(v8::BigInt::new_from_u64(scope, internal_id).into())
        .length(1)
        .build(scope)
    else {
        return;
    };
    let Some(add_event_listener) = signal
        .get(scope, v8str(scope, "addEventListener").into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
    else {
        return;
    };
    let options = FetchAbortListenerOptionsDeclaration::default()
        .bind(scope)
        .expect("fetch abort listener options declaration should bind");
    let _ = add_event_listener.call(
        scope,
        signal.into(),
        &[
            v8str(scope, "abort").into(),
            listener.into(),
            options.into(),
        ],
    );
}
