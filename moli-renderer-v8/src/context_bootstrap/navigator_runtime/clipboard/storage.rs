fn clipboard_permission_denied<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    clipboard: v8::Local<'s, v8::Object>,
    permission: &str,
) -> bool {
    let Some(context) = clipboard.get_creation_context(scope) else {
        return true;
    };
    let Some(host_ptr) = context_host_ptr_from_context_slot(context) else {
        return true;
    };
    let scope = &mut v8::ContextScope::new(scope, context);
    let host = unsafe { &mut *host_ptr };
    let embedding_origin = moli_url::origin_ascii_serialization(host.document_url());
    let Some(requesting_origin) = host
        .current_runtime_window_execution_context_identity(scope)
        .and_then(|identity| host.storage_context_for_window_execution_context_identity(identity))
        .map(|context| context.storage_key().serialized_storage_key())
        .and_then(|key| moli_storage_key::deserialize_serialized_storage_key(&key))
        .map(|key| key.origin().to_owned())
    else {
        return true;
    };
    host.permission_state_for_origins(permission, &requesting_origin, &embedding_origin) == "denied"
}

fn reject_denied_clipboard_access<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    clipboard: v8::Local<'s, v8::Object>,
    permission: &str,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) -> bool {
    if !clipboard_permission_denied(scope, clipboard, permission) {
        return false;
    }
    let reason = super::super::new_dom_exception_value(
        scope,
        "Clipboard permission denied.",
        "NotAllowedError",
    );
    set_rejected_promise(scope, rv, reason);
    true
}

fn clipboard_browser_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    clipboard: v8::Local<'s, v8::Object>,
) -> Option<crate::runtime::RendererBrowserContextRuntime> {
    let context = clipboard.get_creation_context(scope)?;
    let host_ptr = context_host_ptr_from_context_slot(context)?;
    let scope = &mut v8::ContextScope::new(scope, context);
    let host = unsafe { &*host_ptr };
    // Blink's CreateForRead/Write entry points return an empty Promise for an
    // invalid ScriptState. Check the receiver realm after WebIDL conversion,
    // which can itself detach the document through author code.
    host.current_runtime_window_execution_context_identity(scope)?;
    Some(host.browser_context_runtime())
}

fn copy_clipboard_items<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime: &crate::runtime::RendererBrowserContextRuntime,
) -> Option<v8::Local<'s, v8::Array>> {
    let ClipboardSnapshot {
        presentation_style,
        representations,
    } = runtime.clipboard_snapshot();
    let result = v8::Array::new(scope, i32::from(!representations.is_empty()));
    if !representations.is_empty() {
        let mut entries = Vec::with_capacity(representations.len());
        for (mime_type, bytes) in representations {
            let blob = blob::build_blob_object(scope, bytes, mime_type.clone())?;
            let promise = resolved_promise(scope, blob.into())?;
            entries.push((mime_type, promise));
        }
        let item = build_clipboard_item(scope, entries, presentation_style)?;
        result.set_index(scope, 0, item.into())?;
    }
    Some(result)
}

fn clipboard_item_snapshot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    item: v8::Local<'s, v8::Object>,
) -> Option<ClipboardSnapshot> {
    let style = get_private_value(scope, item, CLIPBOARD_ITEM_PRESENTATION_STYLE_SLOT)?;
    let style = v8::Local::<v8::String>::try_from(style)
        .ok()?
        .to_rust_string_lossy(scope);
    let presentation_style = <PresentationStyle as webidl::WebIdlEnum>::parse_token(&style)?;
    let types = get_private_value(scope, item, CLIPBOARD_ITEM_TYPES_SLOT)
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())?;
    let mut representations = Vec::with_capacity(types.length() as usize);
    for index in 0..types.length() {
        let mime_type = types
            .get_index(scope, index)?
            .to_string(scope)?
            .to_rust_string_lossy(scope);
        let promise = clipboard_item_data_promise(scope, item, &mime_type)?;
        if promise.state() != v8::PromiseState::Fulfilled {
            return None;
        }
        let blob = v8::Local::<v8::Object>::try_from(promise.result(scope)).ok()?;
        representations.push((mime_type, blob::blob_bytes_from_object(scope, blob)?));
    }
    Some(ClipboardSnapshot {
        presentation_style,
        representations,
    })
}

fn clipboard_item_data_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    item: v8::Local<'s, v8::Object>,
    mime_type: &str,
) -> Option<v8::Local<'s, v8::Promise>> {
    let data = get_private_value(scope, item, CLIPBOARD_ITEM_DATA_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())?;
    let key = v8_string(scope, mime_type)?;
    data.get(scope, key.into())
        .and_then(|value| v8::Local::<v8::Promise>::try_from(value).ok())
}

fn clipboard_item_raw_data_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    item: v8::Local<'s, v8::Object>,
    mime_type: &str,
) -> Option<v8::Local<'s, v8::Promise>> {
    let data = get_private_value(scope, item, CLIPBOARD_ITEM_RAW_DATA_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())?;
    let key = v8_string(scope, mime_type)?;
    data.get(scope, key.into())
        .and_then(|value| v8::Local::<v8::Promise>::try_from(value).ok())
}

fn try_parse_promise_args<'s, T>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> std::result::Result<T, v8::Local<'s, v8::Value>>
where
    T: webidl::WebIdlArguments<'s>,
{
    let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
    let mut scope = try_catch.init();
    match webidl::try_parse_args::<T>(&mut scope, args) {
        Ok(parsed) => Ok(parsed),
        Err(error) if error.is_pending_exception() => Err(scope
            .exception()
            .unwrap_or_else(|| v8::undefined(&scope).into())),
        Err(error) => Err(type_error_value(&mut scope, &error.to_string())),
    }
}

fn type_error_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    message: &str,
) -> v8::Local<'s, v8::Value> {
    let message = v8_string(scope, message).unwrap_or_else(|| v8::String::empty(scope));
    v8::Exception::type_error(scope, message)
}

fn resolved_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Promise>> {
    let resolver = v8::PromiseResolver::new(scope)?;
    let promise = resolver.get_promise(scope);
    (resolver.resolve(scope, value) == Some(true)).then_some(promise)
}

fn rejected_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    reason: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Promise>> {
    let resolver = v8::PromiseResolver::new(scope)?;
    let promise = resolver.get_promise(scope);
    (resolver.reject(scope, reason) == Some(true)).then_some(promise)
}

fn set_resolved_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    value: v8::Local<'s, v8::Value>,
) {
    if let Some(promise) = resolved_promise(scope, value) {
        rv.set(promise.into());
    } else {
        rv.set_undefined();
    }
}

fn set_rejected_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    reason: v8::Local<'s, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        rv.set_undefined();
        return;
    };
    let promise = resolver.get_promise(scope);
    let _ = resolver.reject(scope, reason);
    rv.set(promise.into());
}

#[cfg(test)]
mod tests {
    use super::{clipboard_item_type_supported, valid_mime_type};

    #[test]
    fn clipboard_item_supports_standard_and_web_custom_types() {
        for mime_type in [
            "text/plain",
            "text/html",
            "image/png",
            "text/uri-list",
            "image/svg+xml",
            "web foo/bar",
            "web text/html",
        ] {
            assert!(clipboard_item_type_supported(mime_type), "{mime_type}");
        }
        for mime_type in [
            "web ",
            "web",
            "web foo",
            "foo/bar",
            "weB text/html",
            " web text/html",
            "not a/real type",
            "",
            " ",
        ] {
            assert!(!clipboard_item_type_supported(mime_type), "{mime_type}");
        }
        assert!(valid_mime_type("application/x.example+json"));
        assert!(!valid_mime_type("application//json"));
    }
}
