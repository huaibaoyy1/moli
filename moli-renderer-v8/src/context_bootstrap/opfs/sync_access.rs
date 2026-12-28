fn file_system_file_create_sync_access_handle_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = handle_promise_resolver(scope, &args, &mut rv) else {
        return;
    };
    let Some(state) = file_state_or_reject(scope, args.this(), resolver) else {
        return;
    };
    let options_object = match webidl::dictionary_arg(
        &args,
        0,
        "FileSystemCreateSyncAccessHandleOptions",
        webidl::Context::argument("FileSystemFileHandle.createSyncAccessHandle", 1),
    ) {
        Ok(value) => value,
        Err(error) => {
            reject_type_error(scope, resolver, &error.to_string());
            return;
        }
    };
    let options = match options_object {
        Some(options) => match webidl::parse_dictionary_object::<
            FileSystemCreateSyncAccessHandleOptions,
        >(scope, options)
        {
            Ok(options) => options,
            Err(error) if error.is_pending_exception() => return,
            Err(error) => {
                reject_type_error(scope, resolver, &error.to_string());
                return;
            }
        },
        None => FileSystemCreateSyncAccessHandleOptions::default(),
    };
    let (service, key, path, handle_access) = match service_for_handle(scope, args.this(), &state) {
        Ok(values) => values,
        Err(error) => {
            reject_handle_access_error(scope, resolver, error);
            return;
        }
    };
    let mode = SyncAccessMode::from(options.mode);
    let web_mode = options.mode.as_str().to_owned();
    let lease_service = service.clone();
    dispatch_opfs_task(
        scope,
        resolver,
        state.locator,
        service,
        handle_access,
        move |opfs| {
            let handle_id = opfs.create_sync_access_handle(&key, &path.current(), mode)?;
            Ok(StorageOpfsSyncAccessLease::new(lease_service, handle_id))
        },
        move |result| OpfsTaskResult::CreateSyncAccessHandle {
            mode: web_mode,
            result,
        },
    );
}

fn build_sync_access_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    locator: StorageBucketLocator,
    lease: StorageOpfsSyncAccessLease,
    mode: String,
    handle_access: OpfsHandleAccess,
) -> Option<v8::Local<'s, v8::Object>> {
    let handle_id = lease.handle_id();
    let registry = ensure_current_opfs_handle_registry(scope)?;
    let access_id = handle_access.map(|access| registry.insert_derived_access(access));
    let state_json = match serde_json::to_string(&FileSystemSyncAccessHandleState {
        locator,
        handle_id: handle_id.get(),
        mode,
        access_id,
    }) {
        Ok(state_json) => state_json,
        Err(_) => {
            if let Some(access_id) = access_id {
                registry.remove_derived_access(access_id);
            }
            return None;
        }
    };
    let handle = match FileSystemSyncAccessHandleObjectDeclaration::new(state_json).bind(scope) {
        Ok(handle) => handle,
        Err(_) => {
            if let Some(access_id) = access_id {
                registry.remove_derived_access(access_id);
            }
            return None;
        }
    };
    let cleanup_registry = registry.clone();
    crate::v8_finalizer::track_context_owned_v8_finalizer(scope, handle, move || {
        if let Some(access_id) = access_id {
            cleanup_registry.remove_derived_access(access_id);
        }
        drop(lease);
    });
    Some(handle)
}

fn sync_access_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<FileSystemSyncAccessHandleState> {
    if !web_api_interfaces::FileSystemSyncAccessHandle::is_instance(scope, object) {
        return None;
    }
    let json = get_private_value(scope, object, FILE_SYSTEM_SYNC_ACCESS_STATE_SLOT)?
        .to_string(scope)?
        .to_rust_string_lossy(scope);
    serde_json::from_str(&json).ok()
}

fn sync_access_is_closed<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> bool {
    get_private_value(scope, object, FILE_SYSTEM_SYNC_ACCESS_CLOSED_SLOT)
        .is_some_and(|value| value.boolean_value(scope))
}

fn open_sync_access_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<(FileSystemSyncAccessHandleState, OpfsSyncAccessHandleId)> {
    let Some(state) = sync_access_state(scope, object) else {
        throw_type_error(scope, "Illegal invocation");
        return None;
    };
    if sync_access_is_closed(scope, object) {
        throw_sync_access_closed(scope);
        return None;
    }
    let Some(handle_id) = state.handle_id() else {
        throw_sync_access_closed(scope);
        return None;
    };
    Some((state, handle_id))
}

fn file_system_sync_access_mode_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(state) = sync_access_state(scope, args.this()) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    if let Some(mode) = v8_string(scope, &state.mode) {
        rv.set(mode.into());
    }
}

fn file_system_sync_access_close_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(state) = sync_access_state(scope, args.this()) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    if sync_access_is_closed(scope, args.this()) {
        rv.set_undefined();
        return;
    }
    set_private_value(
        scope,
        args.this(),
        FILE_SYSTEM_SYNC_ACCESS_CLOSED_SLOT,
        v8::Boolean::new(scope, true).into(),
    );
    if let Some(handle_id) = state.handle_id() {
        match service_for_derived_handle_access(scope, &state.locator, state.access_id) {
            Ok((service, _, quota, _)) => {
                let quota_owner = match opfs_quota_owner(scope, &state.locator) {
                    Ok(owner) => owner,
                    Err(error) => {
                        throw_handle_access_error(scope, error);
                        return;
                    }
                };
                if let Err(error) = with_opfs_quota_mutation(
                    &service,
                    &state.locator,
                    quota,
                    quota_owner,
                    move |opfs, max_usage| opfs.close_sync(handle_id, Some(max_usage)),
                ) {
                    throw_opfs_error(scope, error);
                    return;
                }
            }
            Err(_) => {
                if let Some(service) =
                    with_storage_bucket_store_entry(scope, |store| store.storage_service())
                {
                    let _ = service.with_opfs(|opfs| opfs.close_sync(handle_id, None));
                }
            }
        }
    }
    rv.set_undefined();
}

fn file_system_sync_access_flush_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((state, handle_id)) = open_sync_access_state(scope, args.this()) else {
        return;
    };
    let (service, _, quota, _) =
        match service_for_derived_handle_access(scope, &state.locator, state.access_id) {
            Ok(values) => values,
            Err(error) => {
                throw_handle_access_error(scope, error);
                return;
            }
        };
    let quota_owner = match opfs_quota_owner(scope, &state.locator) {
        Ok(owner) => owner,
        Err(error) => {
            throw_handle_access_error(scope, error);
            return;
        }
    };
    match with_opfs_quota_mutation(
        &service,
        &state.locator,
        quota,
        quota_owner,
        move |opfs, max_usage| opfs.flush_sync(handle_id, Some(max_usage)),
    ) {
        Ok(()) => rv.set_undefined(),
        Err(error) => throw_opfs_error(scope, error),
    }
}

fn file_system_sync_access_get_size_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((state, handle_id)) = open_sync_access_state(scope, args.this()) else {
        return;
    };
    let (service, _, _, _) =
        match service_for_derived_handle_access(scope, &state.locator, state.access_id) {
            Ok(values) => values,
            Err(error) => {
                throw_handle_access_error(scope, error);
                return;
            }
        };
    match service.with_opfs(|opfs| opfs.sync_size(handle_id)) {
        Ok(size) => rv.set(v8::Number::new(scope, size as f64).into()),
        Err(error) => throw_opfs_error(scope, error),
    }
}

fn file_system_sync_access_truncate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((state, handle_id)) = open_sync_access_state(scope, args.this()) else {
        return;
    };
    let Some(parsed) = webidl::parse_args::<FileSystemSyncAccessHandleTruncateArgs>(scope, &args)
    else {
        return;
    };
    if parsed.size > MAX_SYNC_ACCESS_FILE_OFFSET {
        throw_type_error(scope, "Cannot truncate file to given length");
        return;
    }
    let (service, _, quota, _) =
        match service_for_derived_handle_access(scope, &state.locator, state.access_id) {
            Ok(values) => values,
            Err(error) => {
                throw_handle_access_error(scope, error);
                return;
            }
        };
    let quota_owner = match opfs_quota_owner(scope, &state.locator) {
        Ok(owner) => owner,
        Err(error) => {
            throw_handle_access_error(scope, error);
            return;
        }
    };
    match with_opfs_quota_mutation(
        &service,
        &state.locator,
        quota,
        quota_owner,
        move |opfs, max_usage| opfs.sync_truncate(handle_id, parsed.size, Some(max_usage)),
    ) {
        Ok(()) => rv.set_undefined(),
        Err(error) => throw_opfs_error(scope, error),
    }
}

fn file_system_sync_access_read_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((state, handle_id)) = open_sync_access_state(scope, args.this()) else {
        return;
    };
    let buffer = args.get(0);
    let Some(length) = sync_buffer_source_length(scope, &args, buffer) else {
        return;
    };
    let Some(options) = sync_read_write_options(scope, &args) else {
        return;
    };
    if options
        .at
        .is_some_and(|offset| offset > MAX_SYNC_ACCESS_FILE_OFFSET)
    {
        throw_type_error(scope, "Cannot read at given offset");
        return;
    }
    let (service, _, _, _) =
        match service_for_derived_handle_access(scope, &state.locator, state.access_id) {
            Ok(values) => values,
            Err(error) => {
                throw_handle_access_error(scope, error);
                return;
            }
        };
    let bytes = match service.with_opfs(|opfs| opfs.sync_read(handle_id, length, options.at)) {
        Ok(bytes) => bytes,
        Err(error) => {
            throw_opfs_error(scope, error);
            return;
        }
    };
    if !copy_sync_bytes_to_buffer_source(scope, buffer, &bytes) {
        return;
    }
    rv.set(v8::Number::new(scope, bytes.len() as f64).into());
}

fn file_system_sync_access_write_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some((state, handle_id)) = open_sync_access_state(scope, args.this()) else {
        return;
    };
    if args.length() < 1 {
        throw_type_error(
            scope,
            "parameter 1 is not of type 'ArrayBuffer'.",
        );
        return;
    }
    let buffer = args.get(0);
    let Some(bytes) = blob::buffer_source_bytes_from_value(scope, buffer) else {
        throw_type_error(
            scope,
            "parameter 1 is not of type 'ArrayBuffer'.",
        );
        return;
    };
    if blob::buffer_source_has_shared_or_resizable_backing_store(buffer)
        && buffer_source_is_resizable(buffer)
    {
        throw_type_error(
            scope,
            "FileSystemSyncAccessHandle.write does not accept a resizable BufferSource.",
        );
        return;
    }
    if bytes.len() > MAX_SYNC_ACCESS_WRITE_SIZE {
        throw_type_error(scope, "Cannot write more than 2GB");
        return;
    }
    let Some(options) = sync_read_write_options(scope, &args) else {
        return;
    };
    if options
        .at
        .is_some_and(|offset| offset > MAX_SYNC_ACCESS_FILE_OFFSET)
    {
        throw_type_error(scope, "Cannot write at given offset");
        return;
    }
    if options.at.is_some_and(|offset| {
        offset
            .checked_add(u64::try_from(bytes.len()).unwrap_or(u64::MAX))
            .is_none_or(|end| end > MAX_SYNC_ACCESS_FILE_OFFSET)
    }) {
        let error = crate::context_bootstrap::new_quota_exceeded_error_value(
            scope,
            "No capacity available for this operation",
            None,
            None,
        );
        scope.throw_exception(error);
        return;
    }
    let (service, _, quota, _) =
        match service_for_derived_handle_access(scope, &state.locator, state.access_id) {
            Ok(values) => values,
            Err(error) => {
                throw_handle_access_error(scope, error);
                return;
            }
        };
    let quota_owner = match opfs_quota_owner(scope, &state.locator) {
        Ok(owner) => owner,
        Err(error) => {
            throw_handle_access_error(scope, error);
            return;
        }
    };
    match with_opfs_quota_mutation(
        &service,
        &state.locator,
        quota,
        quota_owner,
        move |opfs, max_usage| opfs.sync_write(handle_id, &bytes, options.at, Some(max_usage)),
    ) {
        Ok(written) => rv.set(v8::Number::new(scope, written as f64).into()),
        Err(error) => throw_opfs_error(scope, error),
    }
}

fn sync_buffer_source_length<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    value: v8::Local<'s, v8::Value>,
) -> Option<usize> {
    if args.length() < 1 {
        throw_type_error(
            scope,
            "The provided value is not of type '([AllowShared] ArrayBuffer or [AllowShared] ArrayBufferView)'.",
        );
        return None;
    }
    if let Ok(buffer) = v8::Local::<v8::ArrayBuffer>::try_from(value) {
        if buffer.was_detached() || buffer.get_backing_store().is_resizable_by_user_javascript() {
            throw_type_error(
                scope,
                "FileSystemSyncAccessHandle.read requires a fixed, attached BufferSource.",
            );
            return None;
        }
        return Some(buffer.byte_length());
    }
    if let Ok(view) = v8::Local::<v8::ArrayBufferView>::try_from(value) {
        let Some(backing_store) = view.get_backing_store() else {
            throw_type_error(
                scope,
                "FileSystemSyncAccessHandle.read received a detached view.",
            );
            return None;
        };
        if backing_store.is_resizable_by_user_javascript() {
            throw_type_error(
                scope,
                "The provided ArrayBufferView value must not be resizable.",
            );
            return None;
        }
        return Some(view.byte_length());
    }
    throw_type_error(
        scope,
        "The provided value is not of type '([AllowShared] ArrayBuffer or [AllowShared] ArrayBufferView)'.",
    );
    None
}

fn buffer_source_is_resizable(value: v8::Local<'_, v8::Value>) -> bool {
    if let Ok(buffer) = v8::Local::<v8::ArrayBuffer>::try_from(value) {
        return buffer.get_backing_store().is_resizable_by_user_javascript();
    }
    v8::Local::<v8::ArrayBufferView>::try_from(value)
        .ok()
        .and_then(|view| view.get_backing_store())
        .is_some_and(|backing_store| backing_store.is_resizable_by_user_javascript())
}

fn copy_sync_bytes_to_buffer_source(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
    bytes: &[u8],
) -> bool {
    if bytes.is_empty() {
        return true;
    }
    let target = if let Ok(buffer) = v8::Local::<v8::ArrayBuffer>::try_from(value) {
        buffer.get_backing_store().data().map(|data| data.as_ptr())
    } else if let Ok(view) = v8::Local::<v8::ArrayBufferView>::try_from(value) {
        let data = view.data();
        (!data.is_null()).then_some(data)
    } else {
        None
    };
    let Some(target) = target else {
        throw_type_error(
            scope,
            "FileSystemSyncAccessHandle.read received a detached BufferSource.",
        );
        return false;
    };
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), target.cast::<u8>(), bytes.len());
    }
    true
}

fn sync_read_write_options<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<FileSystemReadWriteOptions> {
    let object = match webidl::dictionary_arg(
        args,
        1,
        "FileSystemReadWriteOptions",
        webidl::Context::argument("FileSystemSyncAccessHandle.read/write", 2),
    ) {
        Ok(value) => value,
        Err(error) => {
            throw_type_error(scope, &error.to_string());
            return None;
        }
    };
    match object {
        Some(object) => {
            match webidl::parse_dictionary_object::<FileSystemReadWriteOptions>(scope, object) {
                Ok(options) => Some(options),
                Err(error) if error.is_pending_exception() => None,
                Err(error) => {
                    throw_type_error(scope, &error.to_string());
                    None
                }
            }
        }
        None => Some(FileSystemReadWriteOptions::default()),
    }
}

fn throw_sync_access_closed(scope: &mut v8::PinScope<'_, '_>) {
    crate::context_bootstrap::throw_dom_exception_value(scope, "The access handle was already closed.", "InvalidStateError");
}

fn throw_handle_access_error(scope: &mut v8::PinScope<'_, '_>, error: HandleAccessError) {
    let error = handle_access_error_value(scope, error);
    scope.throw_exception(error);
}

fn throw_opfs_error(scope: &mut v8::PinScope<'_, '_>, error: OpfsError) {
    let error = opfs_error_value(scope, error);
    scope.throw_exception(error);
}

