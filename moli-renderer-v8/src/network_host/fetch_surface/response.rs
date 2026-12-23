#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Response.redirect")]
struct ResponseRedirectArgs {
    #[webidl(required, converter = "usv_string")]
    url: String,
    #[webidl(default = 302)]
    status: u16,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Response.json")]
struct ResponseJsonArgs<'s> {
    #[webidl(required, converter = "raw")]
    data: v8::Local<'s, v8::Value>,
    #[webidl(dictionary)]
    init: ParsedResponseInit,
}

fn response_static_error_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let init = ResponseInitObjectDeclaration::new(None, None, None)
        .bind(scope)
        .expect("Response error init declaration should bind");
    let Some(response) = new_response_instance(scope, v8::null(scope).into(), init.into()) else {
        rv.set_undefined();
        return;
    };
    ResponseErrorStateDeclaration::default()
        .initialize(scope, response)
        .expect("Response error state declaration should initialize");
    if let Some(headers) = response_slot_object(scope, response, RESPONSE_HEADERS_SLOT) {
        mark_headers_immutable(scope, headers);
    }
    rv.set(response.into());
}

pub(crate) fn response_static_redirect_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<ResponseRedirectArgs>(scope, &args) else {
        return;
    };
    let data = args.data();
    let child_handle = callback_child_handle(scope, data);
    let base_url = callback_base_url(scope, data);
    let location_result = if let Some(base_url) = base_url {
        try_resolve_request_constructor_url_for_base(scope, &parsed.url, Some(base_url))
    } else {
        try_resolve_request_constructor_url_for_child(scope, &parsed.url, child_handle)
    };
    let Ok(location) = location_result else {
        throw_type_error(
            scope,
            "Failed to execute 'redirect' on 'Response': Invalid URL",
        );
        return;
    };
    if !matches!(parsed.status, 301 | 302 | 303 | 307 | 308) {
        throw_range_error(
            scope,
            "Failed to execute 'redirect' on 'Response': Invalid status code",
        );
        return;
    }
    let init = build_response_init_object(
        scope,
        ParsedResponseInit {
            status: parsed.status,
            status_text: String::new(),
            headers: Vec::new(),
        },
        &[("Location", location.as_str())],
    );
    let Some(response) = new_response_instance(scope, v8::null(scope).into(), init.into()) else {
        rv.set_undefined();
        return;
    };
    rv.set(response.into());
}

fn callback_base_url(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> Option<url::Url> {
    if !value.is_string() {
        return None;
    }
    value
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
        .and_then(|value| url::Url::parse(&value).ok())
}

fn callback_child_handle(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> Option<crate::document_runtime::DomHandle> {
    if let Ok(big) = v8::Local::<v8::BigInt>::try_from(value) {
        let (index, lossless) = big.u64_value();
        return lossless
            .then_some(index)
            .and_then(|index| usize::try_from(index).ok())
            .map(crate::document_runtime::DomHandle::new);
    }
    value
        .integer_value(scope)
        .filter(|index| *index >= 0)
        .and_then(|index| usize::try_from(index).ok())
        .map(crate::document_runtime::DomHandle::new)
}

fn response_static_json_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<ResponseJsonArgs>(scope, &args) else {
        return;
    };
    let body = match response_json_body(scope, parsed.data) {
        Some(body) => body,
        None => return,
    };
    let init =
        build_response_init_object(scope, parsed.init, &[("Content-Type", "application/json")]);
    let Some(response) = new_response_instance(scope, body, init.into()) else {
        rv.set_undefined();
        return;
    };
    rv.set(response.into());
}

fn response_json_body<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Value>> {
    let result: Result<Option<v8::Global<v8::Value>>, Option<v8::Global<v8::Value>>> = {
        let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
        let scope = try_catch.init();
        match v8::json::stringify(&scope, value) {
            Some(body) => {
                if body.to_rust_string_lossy(&scope) == "undefined" {
                    Ok(None)
                } else {
                    let body: v8::Local<'_, v8::Value> = body.into();
                    Ok(Some(v8::Global::new(&scope, body)))
                }
            }
            None if scope.has_caught() => Err(scope
                .exception()
                .map(|value| v8::Global::new(&scope, value))),
            None => Ok(None),
        }
    };
    match result {
        Ok(Some(body)) => {
            let body = v8::Local::new(scope, body);
            Some(body)
        }
        Ok(None) => {
            throw_type_error(
                scope,
                "Failed to execute 'json' on 'Response': Value is not JSON serializable.",
            );
            None
        }
        Err(Some(exception)) => {
            scope.throw_exception(v8::Local::new(scope, exception));
            None
        }
        Err(None) => {
            throw_type_error(
                scope,
                "Failed to execute 'json' on 'Response': Value is not JSON serializable.",
            );
            None
        }
    }
}

fn build_response_init_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    mut parsed: ParsedResponseInit,
    extra_headers: &[(&str, &str)],
) -> v8::Local<'s, v8::Object> {
    for (name, value) in extra_headers {
        if !parsed
            .headers
            .iter()
            .any(|(entry_name, _): &(String, String)| entry_name.eq_ignore_ascii_case(name))
        {
            parsed
                .headers
                .push((name.to_ascii_lowercase(), (*value).to_owned()));
        }
    }

    ResponseInitObjectDeclaration::new(
        Some(parsed.status as f64),
        (!parsed.status_text.is_empty()).then_some(parsed.status_text),
        if parsed.headers.is_empty() {
            None
        } else {
            Some(build_headers_object(scope, &parsed.headers).into())
        },
    )
    .bind(scope)
    .expect("Response init declaration should bind")
}

fn new_response_instance<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    body: v8::Local<'s, v8::Value>,
    init: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Object>> {
    let global = scope.get_current_context().global(scope);
    let ctor = global
        .get(scope, v8str(scope, "Response").into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())?;
    ctor.new_instance(scope, &[body, init])
}

/// `Request.clone()`：复制请求并让两边都能独立读取正文。
///
/// 复用构造流程复制全部字段；构造流程会把输入标为已使用，这里在确认原请求可用后恢复。
/// 正文来自页面流时先分叉，原请求改用其中一支；正文已读或被锁时抛 `TypeError`。
pub(in crate::network_host) fn request_clone_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(this) = require_request_receiver(scope, args.this()) else {
        return;
    };
    let stream = body_stream_object(scope, this);
    if body_already_used(scope, this, REQUEST_BODY_USED_SLOT)
        || stream.is_some_and(|stream| readable_body_stream_unusable(scope, stream))
    {
        throw_type_error(scope, "Failed to execute 'clone' on 'Request': Request body is already used");
        return;
    }
    let buffered = matches!(try_network_body_bytes_from_object(scope, this), Ok(Some(_)));
    let original_branch = match stream.filter(|_| !buffered) {
        Some(stream) => {
            let Some((original, cloned)) = tee_body_stream(scope, stream) else {
                throw_type_error(scope, "Failed to execute 'clone' on 'Request': Request body is already used");
                return;
            };
            set_request_slot_value(scope, this, REQUEST_BODY_SLOT, cloned);
            Some(original)
        }
        None => None,
    };
    let clone = crate::context_bootstrap::ensure_intrinsic_interface_constructor(scope, "Request")
        .ok()
        .and_then(|constructor| constructor.new_instance(scope, &[this.into()]));
    if let Some(original) = original_branch { set_request_slot_value(scope, this, REQUEST_BODY_SLOT, original); }
    set_request_slot_bool(scope, this, REQUEST_BODY_USED_SLOT, false);
    if let Some(clone) = clone { rv.set(clone.into()); }
}

pub(in crate::network_host) fn response_clone_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(this) = require_response_receiver(scope, args.this()) else {
        return;
    };
    if body_already_used(scope, this, RESPONSE_BODY_USED_SLOT)
        || body_stream_object(scope, this)
            .is_some_and(|stream| readable_body_stream_unusable(scope, stream))
    {
        throw_type_error(
            scope,
            "Failed to execute 'clone' on 'Response': Response body is already used",
        );
        return;
    }
    let Some(realm) = this.get_creation_context(scope) else {
        return;
    };
    // 取接收者所在 Realm 的原始构造函数；页面覆盖 window.Response 不影响克隆。
    let constructor = {
        let scope = &mut v8::ContextScope::new(scope, realm);
        crate::context_bootstrap::ensure_intrinsic_interface_constructor(scope, "Response").ok().map(|constructor| v8::Global::new(scope, constructor))
    };
    let Some(ctor) = constructor.map(|constructor| v8::Local::new(scope, constructor)) else {
        return;
    };

    let init = ResponseInitObjectDeclaration::new(
        response_slot_number(scope, this, RESPONSE_STATUS_SLOT),
        response_slot_string(scope, this, RESPONSE_STATUS_TEXT_SLOT),
        response_slot_value(scope, this, RESPONSE_HEADERS_SLOT),
    )
    .bind(scope)
    .expect("Response clone init declaration should bind");

    if let Some(source) = network_body_source_from_object(scope, this) {
        let clone = ResponseCloneShellDeclaration::new(None)
            .bind(scope)
            .expect("Response clone shell declaration should bind");
        copy_response_surface_slots(scope, this, clone);
        if let Some(stream) = clone_pending_network_body_stream(scope, source, clone) {
            set_response_slot_value(scope, clone, RESPONSE_BODY_SLOT, stream.into());
            mark_response_object(scope, clone);
            rv.set(clone.into());
            return;
        }
    }

    if response_slot_number(scope, this, RESPONSE_STATUS_SLOT) == Some(0.0) {
        let clone = ResponseCloneShellDeclaration::new(Some(v8::null(scope).into()))
            .bind(scope)
            .expect("Response error clone shell declaration should bind");
        copy_response_surface_slots(scope, this, clone);
        clone_filtered_response_internal_body_source(scope, this, clone);
        mark_response_object(scope, clone);
        rv.set(clone.into());
        return;
    }

    let body = match try_network_body_value_from_object(scope, this) {
        Ok(Some(body)) => body,
        Ok(None) => match clone_response_readable_stream_body(scope, this) {
            Ok(Some(body)) => body,
            Ok(None) => v8::undefined(scope).into(),
            Err(()) => {
                throw_type_error(
                    scope,
                    "Failed to execute 'clone' on 'Response': Response body is already used",
                );
                return;
            }
        },
        Err(_) => {
            throw_type_error(scope, "Failed to materialize response body");
            return;
        }
    };
    if let Some(clone) = ctor.new_instance(scope, &[body, init.into()]) {
        if let Some(url) = response_slot_value(scope, this, RESPONSE_URL_SLOT) {
            set_response_slot_value(scope, clone, RESPONSE_URL_SLOT, url);
        }
        rv.set(clone.into());
    } else {
        rv.set_undefined();
    }
}

fn copy_response_surface_slots<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    from: v8::Local<'s, v8::Object>,
    to: v8::Local<'s, v8::Object>,
) {
    for slot in [
        RESPONSE_STATUS_SLOT,
        RESPONSE_STATUS_TEXT_SLOT,
        RESPONSE_OK_SLOT,
        RESPONSE_URL_SLOT,
        RESPONSE_INTERNAL_URL_SLOT,
        RESPONSE_INTERNAL_STATUS_SLOT,
        RESPONSE_INTERNAL_STATUS_TEXT_SLOT,
        RESPONSE_INTERNAL_HEADERS_SLOT,
        RESPONSE_REDIRECTED_SLOT,
        RESPONSE_TYPE_SLOT,
        RESPONSE_HEADERS_SLOT,
    ] {
        if let Some(value) = response_slot_value(scope, from, slot) {
            set_response_slot_value(scope, to, slot, value);
        }
    }
}

fn clone_response_readable_stream_body<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    response: v8::Local<'s, v8::Object>,
) -> Result<Option<v8::Local<'s, v8::Value>>, ()> {
    let Some(value) = response_slot_value(scope, response, RESPONSE_BODY_SLOT) else {
        return Ok(None);
    };
    if value.is_null_or_undefined() {
        return Ok(None);
    }
    let Ok(stream) = v8::Local::<v8::Object>::try_from(value) else {
        return Ok(None);
    };
    if !web_api_interfaces::ReadableStream::is_instance(scope, stream) {
        return Ok(None);
    }
    if readable_stream_locked(scope, stream) {
        return Err(());
    }
    let (original_branch, clone_branch) = tee_body_stream(scope, stream).ok_or(())?;
    set_response_slot_value(scope, response, RESPONSE_BODY_SLOT, original_branch);
    Ok(Some(clone_branch))
}

/// 用不受页面改写影响的内部函数分叉正文流；返回（留给原对象的一支，给克隆的一支），流不可用时返回空。
fn tee_body_stream<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    stream: v8::Local<'s, v8::Object>,
) -> Option<(v8::Local<'s, v8::Value>, v8::Local<'s, v8::Value>)> {
    let global = scope.get_current_context().global(scope);
    let tee = crate::util::get_private_value(scope, global, crate::network_host::BODY_STREAM_TEE_SLOT)
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())?;
    let branches = tee.call(scope, v8::undefined(scope).into(), &[stream.into()])?;
    let branches = v8::Local::<v8::Object>::try_from(branches).ok()?;
    Some((branches.get_index(scope, 0)?, branches.get_index(scope, 1)?))
}

fn readable_stream_locked(
    scope: &mut v8::PinScope<'_, '_>,
    stream: v8::Local<'_, v8::Object>,
) -> bool {
    stream
        .get(scope, v8str(scope, "locked").into())
        .map(|value| value.boolean_value(scope))
        .unwrap_or(false)
}

pub(in crate::network_host) fn new_abort_signal_for_request<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Value>> {
    let ctor =
        crate::context_bootstrap::ensure_intrinsic_interface_constructor(scope, "AbortController")
            .ok()?;
    let controller = ctor.new_instance(scope, &[])?;
    controller.get(scope, v8str(scope, "signal").into())
}

pub(in crate::network_host) fn new_abort_signal_for_request_with_source<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    source: Option<v8::Local<'s, v8::Object>>,
) -> Option<v8::Local<'s, v8::Value>> {
    let Some(source) = source else {
        return new_abort_signal_for_request(scope);
    };
    let abort_signal_ctor =
        crate::context_bootstrap::ensure_intrinsic_interface_constructor(scope, "AbortSignal")
            .ok()?;
    let any = abort_signal_ctor
        .get(scope, v8str(scope, "any").into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())?;
    let signals = v8::Array::new(scope, 1);
    let _ = signals.set_index(scope, 0, source.into());
    any.call(scope, abort_signal_ctor.into(), &[signals.into()])
}

