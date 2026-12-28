fn build_writable_file_stream<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    locator: StorageBucketLocator,
    lease: StorageOpfsWritableLease,
    mode: FileSystemWritableMode,
    handle_access: OpfsHandleAccess,
) -> Option<v8::Local<'s, v8::Object>> {
    let writer_id = lease.writer_id();
    let registry = ensure_current_opfs_handle_registry(scope)?;
    let access_id = handle_access.map(|access| registry.insert_derived_access(access));
    let state_json = match serde_json::to_string(&FileSystemWritableSinkState {
        locator,
        writer_id: writer_id.get(),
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
    let sink = match FileSystemWritableSinkObjectDeclaration::new(state_json).bind(scope) {
        Ok(sink) => sink,
        Err(_) => {
            if let Some(access_id) = access_id {
                registry.remove_derived_access(access_id);
            }
            return None;
        }
    };
    let stream = match FileSystemWritableFileStreamObjectDeclaration::new(mode.as_str().to_owned())
        .bind(scope)
    {
        Ok(stream) => stream,
        Err(_) => {
            if let Some(access_id) = access_id {
                registry.remove_derived_access(access_id);
            }
            return None;
        }
    };
    initialize_writable_stream_object(scope, stream, Some(sink), 1.0, None);
    let cleanup_registry = registry.clone();
    crate::v8_finalizer::track_context_owned_v8_finalizer(scope, stream, move || {
        if let Some(access_id) = access_id {
            cleanup_registry.remove_derived_access(access_id);
        }
        drop(lease);
    });
    Some(stream)
}

fn writable_stream_is_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    stream: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::FileSystemWritableFileStream::is_instance(scope, stream)
}

fn file_system_writable_mode_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !writable_stream_is_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if let Some(mode) = get_private_value(scope, args.this(), FILE_SYSTEM_WRITABLE_MODE_SLOT) {
        rv.set(mode);
    }
}

fn file_system_writable_write_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    enqueue_file_system_writable_chunk(scope, args.this(), args.get(0), &mut rv);
}

fn file_system_writable_seek_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let command = v8::Object::new(scope);
    let _ = command.set(
        scope,
        v8str(scope, "type").into(),
        v8str(scope, "seek").into(),
    );
    let _ = command.set(scope, v8str(scope, "position").into(), args.get(0));
    enqueue_file_system_writable_chunk(scope, args.this(), command.into(), &mut rv);
}

fn file_system_writable_truncate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let command = v8::Object::new(scope);
    let _ = command.set(
        scope,
        v8str(scope, "type").into(),
        v8str(scope, "truncate").into(),
    );
    let _ = command.set(scope, v8str(scope, "size").into(), args.get(0));
    enqueue_file_system_writable_chunk(scope, args.this(), command.into(), &mut rv);
}

fn enqueue_file_system_writable_chunk<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    stream: v8::Local<'s, v8::Object>,
    chunk: v8::Local<'s, v8::Value>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) {
    if !writable_stream_is_branded(scope, stream) {
        set_rejected_type_error(scope, rv, "Illegal invocation");
        return;
    }
    if writable_stream_locked(scope, stream) {
        set_rejected_type_error(scope, rv, "WritableStream is locked");
        return;
    }
    if let Some(result) = writable_stream_write_internal(scope, stream, chunk) {
        rv.set(result);
    } else {
        set_resolved_promise(scope, rv, v8::undefined(scope).into());
    }
}

fn set_rejected_type_error<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    message: &str,
) {
    let exception = v8::String::new(scope, message)
        .map(|message| moli_v8_util::type_error(scope, message))
        .unwrap_or_else(|| v8::undefined(scope).into());
    if let Some(promise) = rejected_promise_value(scope, exception) {
        rv.set(promise);
    } else {
        rv.set_undefined();
    }
}

fn writable_sink_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    sink: v8::Local<'s, v8::Object>,
) -> Option<FileSystemWritableSinkState> {
    // The sink is an internal record; its private payload carries the writer
    // capability and is not a platform interface brand.
    let json = get_private_value(scope, sink, FILE_SYSTEM_WRITABLE_SINK_STATE_SLOT)?
        .to_string(scope)?
        .to_rust_string_lossy(scope);
    serde_json::from_str(&json).ok()
}

enum WritableSinkError {
    Type(String),
    Dom { name: &'static str, message: String },
    WebIdl(webidl::WebIdlError),
    Access(HandleAccessError),
    Backend(OpfsError),
}

struct WritableSinkCommand {
    command: WritableCommand,
    snapshot_validation: Option<WritableSnapshotValidation>,
}

struct WritableSnapshotValidation {
    service: SharedStorageService,
    key: OpfsBucketKey,
    path: OpfsPath,
    identity: FileSnapshotIdentity,
}

struct WritableData {
    bytes: Vec<u8>,
    snapshot_validation: Option<WritableSnapshotValidation>,
}

fn file_system_writable_sink_write_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(state) = writable_sink_state(scope, args.this()) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let Some(writer_id) = state.writer_id() else {
        throw_type_error(scope, "The writable stream is in an invalid state.");
        return;
    };
    let command = match writable_command_from_chunk(scope, args.get(0)) {
        Ok(command) => command,
        Err(error) => {
            abort_and_throw_writable_error(scope, writer_id, error);
            return;
        }
    };
    let (service, _, quota, handle_access) =
        match service_for_derived_handle_access(scope, &state.locator, state.access_id) {
            Ok(values) => values,
            Err(error) => {
                abort_and_throw_writable_error(scope, writer_id, WritableSinkError::Access(error));
                return;
            }
        };
    let quota_owner = match opfs_quota_owner(scope, &state.locator) {
        Ok(owner) => owner,
        Err(error) => {
            abort_and_throw_writable_error(scope, writer_id, WritableSinkError::Access(error));
            return;
        }
    };
    if command
        .snapshot_validation
        .as_ref()
        .is_some_and(|validation| !std::sync::Arc::ptr_eq(&service, &validation.service))
    {
        abort_and_throw_writable_error(
            scope,
            writer_id,
            WritableSinkError::Access(HandleAccessError::Security),
        );
        return;
    }
    let Some(resolver) = handle_promise_resolver(scope, &args, &mut rv) else {
        abort_writable_from_context(scope, writer_id);
        return;
    };
    let WritableSinkCommand {
        command,
        snapshot_validation,
    } = command;
    let snapshot_validation = snapshot_validation
        .map(|validation| (validation.key, validation.path, validation.identity));
    let cleanup = StorageOpfsWritableLease::new(service.clone(), writer_id);
    dispatch_opfs_quota_mutation_task(
        scope,
        resolver,
        state.locator,
        service,
        quota,
        quota_owner,
        handle_access,
        move |opfs, max_usage| {
            let result = (|| {
                if let Some((key, path, identity)) = snapshot_validation {
                    opfs.validate_file_snapshot(&key, &path, identity)?;
                }
                opfs.writable_command(writer_id, command, Some(max_usage))
            })();
            if result.is_err() {
                let _ = opfs.abort_writable(writer_id);
            }
            result
        },
        move |result| OpfsTaskResult::WritableCommand { result, cleanup },
    );
}

fn file_system_writable_sink_close_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(state) = writable_sink_state(scope, args.this()) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let Some(writer_id) = state.writer_id() else {
        throw_type_error(scope, "The writable stream is in an invalid state.");
        return;
    };
    let (service, _, quota, handle_access) =
        match service_for_derived_handle_access(scope, &state.locator, state.access_id) {
            Ok(values) => values,
            Err(error) => {
                abort_and_throw_writable_error(scope, writer_id, WritableSinkError::Access(error));
                return;
            }
        };
    let quota_owner = match opfs_quota_owner(scope, &state.locator) {
        Ok(owner) => owner,
        Err(error) => {
            abort_and_throw_writable_error(scope, writer_id, WritableSinkError::Access(error));
            return;
        }
    };
    let Some(resolver) = handle_promise_resolver(scope, &args, &mut rv) else {
        abort_writable_from_context(scope, writer_id);
        return;
    };
    let cleanup = StorageOpfsWritableLease::new(service.clone(), writer_id);
    dispatch_opfs_quota_mutation_task(
        scope,
        resolver,
        state.locator,
        service,
        quota,
        quota_owner,
        handle_access,
        move |opfs, max_usage| {
            let result = opfs.close_writable(writer_id, Some(max_usage));
            if result.is_err() {
                let _ = opfs.abort_writable(writer_id);
            }
            result
        },
        move |result| OpfsTaskResult::WritableCommand { result, cleanup },
    );
}

fn file_system_writable_sink_abort_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(state) = writable_sink_state(scope, args.this()) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let Some(writer_id) = state.writer_id() else {
        throw_type_error(scope, "The writable stream is in an invalid state.");
        return;
    };
    abort_writable_from_context(scope, writer_id);
    rv.set_undefined();
}

fn writable_command_from_chunk<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    chunk: v8::Local<'s, v8::Value>,
) -> Result<WritableSinkCommand, WritableSinkError> {
    if chunk.is_null() {
        return Err(WritableSinkError::Type(
            "Failed to execute 'write' on 'FileSystemWritableFileStream': The provided value is not of type 'WriteParams'.".to_owned(),
        ));
    }
    if let Ok(object) = v8::Local::<v8::Object>::try_from(chunk) {
        if blob::is_blob_object(scope, object) {
            let data = writable_data_bytes(scope, chunk)?;
            return Ok(WritableSinkCommand {
                command: WritableCommand::Write {
                    data: data.bytes,
                    position: None,
                },
                snapshot_validation: data.snapshot_validation,
            });
        }
        if let Some(bytes) = blob::buffer_source_bytes_from_value(scope, chunk) {
            return Ok(WritableSinkCommand {
                command: WritableCommand::Write {
                    data: bytes,
                    position: None,
                },
                snapshot_validation: None,
            });
        }
        let params = webidl::parse_dictionary_object::<FileSystemWriteParams<'_>>(scope, object)
            .map_err(WritableSinkError::WebIdl)?;
        return writable_command_from_params(scope, params);
    }
    let data = writable_data_bytes(scope, chunk)?;
    Ok(WritableSinkCommand {
        command: WritableCommand::Write {
            data: data.bytes,
            position: None,
        },
        snapshot_validation: data.snapshot_validation,
    })
}

fn writable_command_from_params<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    params: FileSystemWriteParams<'s>,
) -> Result<WritableSinkCommand, WritableSinkError> {
    match params.command_type {
        FileSystemWriteCommandType::Truncate => params
            .size
            .map(|size| WritableSinkCommand {
                command: WritableCommand::Truncate(size),
                snapshot_validation: None,
            })
            .ok_or_else(|| WritableSinkError::Dom {
                name: "SyntaxError",
                message: "Failed to execute 'write' on 'FileSystemWritableFileStream': Invalid params passed. truncate requires a size argument".to_owned(),
            }),
        FileSystemWriteCommandType::Seek => params
            .position
            .map(|position| WritableSinkCommand {
                command: WritableCommand::Seek(position),
                snapshot_validation: None,
            })
            .ok_or_else(|| WritableSinkError::Dom {
                name: "SyntaxError",
                message: "Failed to execute 'write' on 'FileSystemWritableFileStream': Invalid params passed. seek requires a position argument".to_owned(),
            }),
        FileSystemWriteCommandType::Write => {
            let Some(data) = params.data else {
                return Err(WritableSinkError::Dom {
                    name: "SyntaxError",
                    message: "Failed to execute 'write' on 'FileSystemWritableFileStream': Invalid params passed. write requires a data argument".to_owned(),
                });
            };
            if data.is_null() {
                return Err(WritableSinkError::Type(
                    "Failed to execute 'write' on 'FileSystemWritableFileStream': Invalid params passed. write requires a non-null data".to_owned(),
                ));
            }
            let data = writable_data_bytes(scope, data)?;
            Ok(WritableSinkCommand {
                command: WritableCommand::Write {
                    data: data.bytes,
                    position: params.position,
                },
                snapshot_validation: data.snapshot_validation,
            })
        }
    }
}

fn writable_data_bytes<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Result<WritableData, WritableSinkError> {
    if value.is_null() {
        return Err(WritableSinkError::Type(
            "Writable data must not be null.".to_owned(),
        ));
    }
    if let Ok(object) = v8::Local::<v8::Object>::try_from(value)
        && blob::is_blob_object(scope, object)
    {
        let snapshot_validation = opfs_file_snapshot_validation(scope, object)?;
        let bytes =
            blob::blob_bytes_from_object(scope, object).ok_or_else(|| WritableSinkError::Dom {
                name: "NotFoundError",
                message: "The Blob backing data is no longer available.".to_owned(),
            })?;
        return Ok(WritableData {
            bytes,
            snapshot_validation,
        });
    }
    if let Some(bytes) = blob::buffer_source_bytes_from_value(scope, value) {
        return Ok(WritableData {
            bytes,
            snapshot_validation: None,
        });
    }
    webidl::convert::<webidl::UsvString>(
        scope,
        value,
        webidl::Context::member("WriteParams", "data"),
    )
    .map(|value| WritableData {
        bytes: value.0.into_bytes(),
        snapshot_validation: None,
    })
    .map_err(WritableSinkError::WebIdl)
}

fn opfs_file_snapshot_validation<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Result<Option<WritableSnapshotValidation>, WritableSinkError> {
    let Some(value) = get_private_value(scope, object, FILE_SYSTEM_FILE_SNAPSHOT_STATE_SLOT) else {
        return Ok(None);
    };
    let json = value
        .to_string(scope)
        .ok_or_else(|| WritableSinkError::Type("Invalid OPFS File snapshot state.".to_owned()))?
        .to_rust_string_lossy(scope);
    let state = serde_json::from_str::<FileSystemFileSnapshotState>(&json)
        .map_err(|_| WritableSinkError::Type("Invalid OPFS File snapshot state.".to_owned()))?;
    let identity = state
        .identity()
        .ok_or_else(|| WritableSinkError::Type("Invalid OPFS File snapshot state.".to_owned()))?;
    let (service, key, path) =
        service_for_file_snapshot_state(scope, &state).map_err(WritableSinkError::Access)?;
    Ok(Some(WritableSnapshotValidation {
        service,
        key,
        path,
        identity,
    }))
}

fn abort_and_throw_writable_error(
    scope: &mut v8::PinScope<'_, '_>,
    writer_id: OpfsWritableId,
    error: WritableSinkError,
) {
    abort_writable_from_context(scope, writer_id);
    throw_writable_error(scope, error);
}

fn abort_writable_from_context(scope: &mut v8::PinScope<'_, '_>, writer_id: OpfsWritableId) {
    let service = with_storage_bucket_store_entry(scope, |store| store.storage_service());
    if let Some(service) = service {
        drop(StorageOpfsWritableLease::new(service, writer_id));
    }
}

fn throw_writable_error(scope: &mut v8::PinScope<'_, '_>, error: WritableSinkError) {
    if let Some(exception) = writable_error_value(scope, error) {
        scope.throw_exception(exception);
    }
}

fn writable_error_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    error: WritableSinkError,
) -> Option<v8::Local<'s, v8::Value>> {
    match error {
        WritableSinkError::Type(message) => v8::String::new(scope, &message)
            .map(|message| moli_v8_util::type_error(scope, message)),
        WritableSinkError::Dom { name, message } => Some(
            crate::context_bootstrap::new_dom_exception_value(scope, &message, name),
        ),
        WritableSinkError::WebIdl(error) if error.is_pending_exception() => None,
        WritableSinkError::WebIdl(error) => v8::String::new(scope, &error.to_string())
            .map(|message| moli_v8_util::type_error(scope, message)),
        WritableSinkError::Access(error) => Some(handle_access_error_value(scope, error)),
        WritableSinkError::Backend(OpfsError::InvalidState) => {
            v8::String::new(scope, "The writable stream is closed or errored.")
                .map(|message| moli_v8_util::type_error(scope, message))
        }
        WritableSinkError::Backend(error) => Some(opfs_error_value(scope, error)),
    }
}

