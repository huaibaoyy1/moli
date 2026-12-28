fn clipboard_read_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !clipboard_receiver_branded(scope, args.this()) {
        let reason = type_error_value(scope, "Illegal invocation");
        set_rejected_promise(scope, &mut rv, reason);
        return;
    }
    let parsed = match try_parse_promise_args::<ClipboardReadArgs>(scope, &args) {
        Ok(parsed) => parsed,
        Err(reason) => {
            set_rejected_promise(scope, &mut rv, reason);
            return;
        }
    };
    let Some(runtime) = clipboard_browser_context(scope, args.this()) else {
        return;
    };
    if let Some(formats) = parsed.formats.unsanitized {
        let message = match formats.as_slice() {
            [] => None,
            [format] if format == "text/html" => None,
            [format] => Some(format!("The unsanitized type {format} is not supported.")),
            _ => Some("Reading multiple unsanitized formats is not supported.".to_owned()),
        };
        if let Some(message) = message {
            let reason = super::super::new_dom_exception_value(
                scope,
                &format!("Failed to execute 'read' on 'Clipboard': {message}"),
                "NotAllowedError",
            );
            set_rejected_promise(scope, &mut rv, reason);
            return;
        }
    }
    if reject_denied_clipboard_access(scope, args.this(), "clipboard-read", &mut rv) {
        return;
    }
    let Some(items) = copy_clipboard_items(scope, &runtime) else {
        let reason = type_error_value(scope, "Failed to read clipboard data.");
        set_rejected_promise(scope, &mut rv, reason);
        return;
    };
    set_resolved_promise(scope, &mut rv, items.into());
}

fn clipboard_read_text_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !clipboard_receiver_branded(scope, args.this()) {
        let reason = type_error_value(scope, "Illegal invocation");
        set_rejected_promise(scope, &mut rv, reason);
        return;
    }
    let Some(runtime) = clipboard_browser_context(scope, args.this()) else {
        return;
    };
    if reject_denied_clipboard_access(scope, args.this(), "clipboard-read", &mut rv) {
        return;
    }
    let bytes = runtime
        .clipboard_data_for_type("text/plain")
        .unwrap_or_default();
    if let Some(text) = v8_string(scope, &String::from_utf8_lossy(&bytes)) {
        set_resolved_promise(scope, &mut rv, text.into());
    }
}

fn clipboard_write_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !clipboard_receiver_branded(scope, args.this()) {
        let reason = type_error_value(scope, "Illegal invocation");
        set_rejected_promise(scope, &mut rv, reason);
        return;
    }
    let parsed = match try_parse_promise_args::<ClipboardWriteArgs<'s>>(scope, &args) {
        Ok(parsed) => parsed,
        Err(reason) => {
            set_rejected_promise(scope, &mut rv, reason);
            return;
        }
    };
    if clipboard_browser_context(scope, args.this()).is_none() {
        return;
    }
    if parsed.data.is_empty() {
        set_resolved_promise(scope, &mut rv, v8::undefined(scope).into());
        return;
    }
    if parsed.data.len() != 1 {
        let reason = super::super::new_dom_exception_value(
            scope,
            "Failed to execute 'write' on 'Clipboard': Support for multiple ClipboardItems is not implemented.",
            "NotAllowedError",
        );
        set_rejected_promise(scope, &mut rv, reason);
        return;
    }
    if reject_denied_clipboard_access(scope, args.this(), "clipboard-write", &mut rv) {
        return;
    }
    let item = parsed.data[0];
    let Some(validation) = clipboard_item_write_validation_promise(scope, item) else {
        let reason = type_error_value(scope, "Failed to validate ClipboardItem data.");
        set_rejected_promise(scope, &mut rv, reason);
        return;
    };
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    let callback_data = v8::Array::new(scope, 3);
    let _ = callback_data.set_index(scope, 0, args.this().into());
    let _ = callback_data.set_index(scope, 1, item.into());
    let _ = callback_data.set_index(scope, 2, resolver.into());
    let Some(store_callback) = v8::Function::builder(clipboard_store_validated_item_callback)
        .data(callback_data.into())
        .build(scope)
    else {
        let reason = type_error_value(scope, "Failed to write ClipboardItem data.");
        set_rejected_promise(scope, &mut rv, reason);
        return;
    };
    let Some(reject_callback) = v8::Function::builder(clipboard_write_rejected_callback)
        .data(callback_data.into())
        .build(scope)
    else {
        let reason = type_error_value(scope, "Failed to write ClipboardItem data.");
        set_rejected_promise(scope, &mut rv, reason);
        return;
    };
    if validation
        .then2(scope, store_callback, reject_callback)
        .is_none()
    {
        let reason = type_error_value(scope, "Failed to write ClipboardItem data.");
        set_rejected_promise(scope, &mut rv, reason);
        return;
    }
    rv.set(resolver.get_promise(scope).into());
}

fn clipboard_write_text_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !clipboard_receiver_branded(scope, args.this()) {
        let reason = type_error_value(scope, "Illegal invocation");
        set_rejected_promise(scope, &mut rv, reason);
        return;
    }
    let parsed = match try_parse_promise_args::<ClipboardWriteTextArgs>(scope, &args) {
        Ok(parsed) => parsed,
        Err(reason) => {
            set_rejected_promise(scope, &mut rv, reason);
            return;
        }
    };
    let Some(runtime) = clipboard_browser_context(scope, args.this()) else {
        return;
    };
    if reject_denied_clipboard_access(scope, args.this(), "clipboard-write", &mut rv) {
        return;
    }
    runtime.set_clipboard_snapshot(ClipboardSnapshot {
        representations: vec![("text/plain".to_owned(), parsed.data.into_bytes())],
    });
    set_resolved_promise(scope, &mut rv, v8::undefined(scope).into());
}

fn clipboard_item_write_validation_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    item: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Promise>> {
    let types = get_private_value(scope, item, CLIPBOARD_ITEM_TYPES_SLOT)
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())?;
    let mut custom_format_count = 0_u32;
    let mut entries = Vec::with_capacity(types.length() as usize);
    for index in 0..types.length() {
        let key = types.get_index(scope, index)?;
        let mime_type = key.to_string(scope)?.to_rust_string_lossy(scope);
        if mime_type.starts_with("web ") {
            custom_format_count += 1;
        }
        let raw = clipboard_item_raw_data_promise(scope, item, &mime_type)?;
        let normalized = clipboard_item_data_promise(scope, item, &mime_type)?;
        let validation_data = v8::Array::new(scope, 2);
        let _ = validation_data.set_index(scope, 0, key);
        let _ = validation_data.set_index(scope, 1, normalized.into());
        entries.push((validation_data, raw));
    }
    if custom_format_count > 100 {
        let reason = super::super::new_dom_exception_value(
            scope,
            "Number of custom formats exceeds the max limit which is set to 100.",
            "NotAllowedError",
        );
        return rejected_promise(scope, reason);
    }
    if entries.is_empty() {
        return resolved_promise(scope, v8::undefined(scope).into());
    }

    let resolver = v8::PromiseResolver::new(scope)?;
    let promise = resolver.get_promise(scope);
    let state = v8::Array::new(scope, 3);
    let _ = state.set_index(scope, 0, resolver.into());
    let _ = state.set_index(
        scope,
        1,
        v8::Integer::new_from_unsigned(scope, entries.len() as u32).into(),
    );
    let _ = state.set_index(scope, 2, v8::Boolean::new(scope, false).into());

    for (validation_data, raw) in entries {
        let validator = v8::Function::builder(clipboard_validate_write_entry_callback)
            .data(validation_data.into())
            .build(scope)?;
        let validated = raw.then(scope, validator)?;
        let on_fulfilled = v8::Function::builder(clipboard_validation_fulfilled_callback)
            .data(state.into())
            .build(scope)?;
        let on_rejected = v8::Function::builder(clipboard_validation_rejected_callback)
            .data(state.into())
            .build(scope)?;
        validated.then2(scope, on_fulfilled, on_rejected)?;
    }
    Some(promise)
}

fn clipboard_validate_write_entry_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok(data) = v8::Local::<v8::Array>::try_from(args.data()) else {
        throw_type_error(scope, "Failed to validate ClipboardItem data.");
        return;
    };
    let mime_type = data
        .get_index(scope, 0)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_default();
    if !clipboard_item_type_supported(&mime_type) {
        throw_dom_exception(
            scope,
            &format!("Failed to execute 'write' on 'Clipboard': Type {mime_type} not supported on write."),
            "NotAllowedError",
        );
        return;
    }
    // Await the representation's normalization as well as its raw type
    // validation before committing a byte snapshot to the shared clipboard.
    if let Some(normalized) = data.get_index(scope, 1) {
        rv.set(normalized);
    }
    let value = args.get(0);
    let Ok(object) = v8::Local::<v8::Object>::try_from(value) else {
        if mime_type == "image/png" {
            throw_type_error(
                scope,
                "The image/png clipboard representation must be a Blob.",
            );
        }
        return;
    };
    if !blob::is_blob_object(scope, object) {
        if mime_type == "image/png" {
            throw_type_error(
                scope,
                "The image/png clipboard representation must be a Blob.",
            );
        }
        return;
    }
    if blob::blob_mime_type_from_object(scope, object).as_deref() != Some(mime_type.as_str()) {
        let actual = blob::blob_mime_type_from_object(scope, object).unwrap_or_default();
        throw_dom_exception(
            scope,
            &format!("Type {mime_type} does not match the blob's type {actual}"),
            "NotAllowedError",
        );
    }
}

fn clipboard_validation_fulfilled_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((state, resolver)) = clipboard_validation_state(scope, args.data()) else {
        return;
    };
    if state
        .get_index(scope, 2)
        .is_some_and(|value| value.boolean_value(scope))
    {
        return;
    }
    let remaining = state
        .get_index(scope, 1)
        .and_then(|value| value.uint32_value(scope))
        .unwrap_or(1);
    if remaining <= 1 {
        let _ = state.set_index(scope, 2, v8::Boolean::new(scope, true).into());
        let _ = resolver.resolve(scope, v8::undefined(scope).into());
    } else {
        let _ = state.set_index(
            scope,
            1,
            v8::Integer::new_from_unsigned(scope, remaining - 1).into(),
        );
    }
}

fn clipboard_validation_rejected_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((state, resolver)) = clipboard_validation_state(scope, args.data()) else {
        return;
    };
    if state
        .get_index(scope, 2)
        .is_some_and(|value| value.boolean_value(scope))
    {
        return;
    }
    let _ = state.set_index(scope, 2, v8::Boolean::new(scope, true).into());
    let _ = resolver.reject(scope, args.get(0));
}

fn clipboard_validation_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<(v8::Local<'s, v8::Array>, v8::Local<'s, v8::PromiseResolver>)> {
    let state = v8::Local::<v8::Array>::try_from(value).ok()?;
    let resolver = state
        .get_index(scope, 0)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .map(|object| unsafe { v8::Local::<v8::PromiseResolver>::cast_unchecked(object) })?;
    Some((state, resolver))
}

fn clipboard_store_validated_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((clipboard, item, resolver)) = clipboard_write_callback_state(scope, args.data())
    else {
        return;
    };
    // Like Chromium's ScriptPromiseResolver, do not settle a write after its
    // realm is retired. Each live write still commits independently.
    let Some(runtime) = clipboard_browser_context(scope, clipboard) else {
        return;
    };
    if clipboard_permission_denied(scope, clipboard, "clipboard-write") {
        let reason = super::super::new_dom_exception_value(
            scope,
            "Write permission denied.",
            "NotAllowedError",
        );
        let _ = resolver.reject(scope, reason);
        return;
    }
    let Some(snapshot) = clipboard_item_snapshot(scope, item) else {
        let reason = type_error_value(scope, "Failed to read validated ClipboardItem data.");
        let _ = resolver.reject(scope, reason);
        return;
    };
    runtime.set_clipboard_snapshot(snapshot);
    let _ = resolver.resolve(scope, v8::undefined(scope).into());
}

fn clipboard_write_rejected_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((clipboard, _item, resolver)) = clipboard_write_callback_state(scope, args.data())
    else {
        return;
    };
    if clipboard_browser_context(scope, clipboard).is_some() {
        let _ = resolver.reject(scope, args.get(0));
    }
}

fn clipboard_write_callback_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<(
    v8::Local<'s, v8::Object>,
    v8::Local<'s, v8::Object>,
    v8::Local<'s, v8::PromiseResolver>,
)> {
    let data = v8::Local::<v8::Array>::try_from(value).ok()?;
    let clipboard = v8::Local::<v8::Object>::try_from(data.get_index(scope, 0)?).ok()?;
    let item = v8::Local::<v8::Object>::try_from(data.get_index(scope, 1)?).ok()?;
    let resolver = v8::Local::<v8::Object>::try_from(data.get_index(scope, 2)?).ok()?;
    // This callback data is created only by clipboard_write_callback.
    let resolver = unsafe { v8::Local::<v8::PromiseResolver>::cast_unchecked(resolver) };
    Some((clipboard, item, resolver))
}

fn throw_dom_exception(scope: &mut v8::PinScope<'_, '_>, message: &str, name: &str) {
    let exception = super::super::new_dom_exception_value(scope, message, name);
    scope.throw_exception(exception);
}

