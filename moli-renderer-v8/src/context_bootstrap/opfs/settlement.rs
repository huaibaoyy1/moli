fn file_system_file_get_file_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = handle_promise_resolver(scope, &args, &mut rv) else {
        return;
    };
    let Some(state) =
        handle_state(scope, args.this()).filter(|state| state.kind == EntryKind::File)
    else {
        reject_type_error(scope, resolver, "Illegal invocation");
        return;
    };
    let (service, key, path, handle_access) = match service_for_handle(scope, args.this(), &state) {
        Ok(values) => values,
        Err(error) => {
            reject_handle_access_error(scope, resolver, error);
            return;
        }
    };
    dispatch_opfs_task(
        scope,
        resolver,
        state.locator,
        service,
        handle_access,
        move |opfs| {
            let path = path.current();
            let snapshot = opfs.read_file(&key, &path)?;
            Ok(OpfsReadFileResult { path, snapshot })
        },
        move |result| OpfsTaskResult::GetFile(OpfsGetFileTaskResult { result }),
    );
}

pub(crate) fn settle_opfs_task_result<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    locator: &StorageBucketLocator,
    handle_access: Option<&OpfsHandleAccessContext>,
    result: OpfsTaskResult,
) {
    let access_check = match handle_access {
        Some(access) => service_for_locator_with_handle_access(scope, locator, access),
        None => service_for_locator(scope, locator),
    };
    if let Err(error) = access_check {
        reject_handle_access_error(scope, resolver, error);
        return;
    }
    match result {
        OpfsTaskResult::CreateSyncAccessHandle { mode, result } => {
            let Some(lease) = take_opfs_owner_result(
                scope,
                resolver,
                result,
                "The storage owner failed while creating the OPFS sync access session.",
            ) else {
                return;
            };
            let Some(handle) = build_sync_access_handle(
                scope,
                locator.clone(),
                lease,
                mode,
                handle_access.cloned(),
            ) else {
                reject_dom_exception(
                    scope,
                    resolver,
                    "UnknownError",
                    "Failed to create a FileSystemSyncAccessHandle wrapper.",
                );
                return;
            };
            let _ = resolver.resolve(scope, handle.into());
        }
        OpfsTaskResult::CreateWritable { mode, result } => {
            let Some(lease) = take_opfs_owner_result(
                scope,
                resolver,
                result,
                "The storage owner failed while creating the OPFS writer.",
            ) else {
                return;
            };
            let Some(stream) = build_writable_file_stream(
                scope,
                locator.clone(),
                lease,
                FileSystemWritableMode::from(mode),
                handle_access.cloned(),
            ) else {
                reject_dom_exception(
                    scope,
                    resolver,
                    "UnknownError",
                    "Failed to create a FileSystemWritableFileStream wrapper.",
                );
                return;
            };
            let _ = resolver.resolve(scope, stream.into());
        }
        OpfsTaskResult::GetRoot(result) => {
            let Some(path) = take_opfs_owner_result(
                scope,
                resolver,
                result,
                "The storage owner failed while opening the OPFS root.",
            ) else {
                return;
            };
            settle_handle_task_result(
                scope,
                resolver,
                locator,
                &path,
                EntryKind::Directory,
                handle_access.cloned(),
            );
        }
        OpfsTaskResult::GetChild { kind, result } => {
            let Some(path) = take_opfs_owner_result(
                scope,
                resolver,
                result,
                "The storage owner failed while opening the OPFS child entry.",
            ) else {
                return;
            };
            settle_handle_task_result(
                scope,
                resolver,
                locator,
                &path,
                kind,
                handle_access.cloned(),
            );
        }
        OpfsTaskResult::GetFile(result) => {
            settle_get_file_task_result(scope, resolver, locator, result)
        }
        OpfsTaskResult::IsSameEntry(result) => {
            let Some(is_same) = take_opfs_owner_result(
                scope,
                resolver,
                result,
                "The storage owner failed while comparing OPFS handles.",
            ) else {
                return;
            };
            let _ = resolver.resolve(scope, v8::Boolean::new(scope, is_same).into());
        }
        OpfsTaskResult::GetUniqueId(result) => {
            let Some(unique_id) = take_opfs_owner_result(
                scope,
                resolver,
                result,
                "The storage owner failed while getting the OPFS unique ID.",
            ) else {
                return;
            };
            let Some(unique_id) = v8_string(scope, &unique_id) else {
                reject_dom_exception(
                    scope,
                    resolver,
                    "UnknownError",
                    "Failed to create the OPFS unique ID string.",
                );
                return;
            };
            let _ = resolver.resolve(scope, unique_id.into());
        }
        OpfsTaskResult::Move(_) => reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            "The storage owner returned a move result without its handle.",
        ),
        OpfsTaskResult::ReadDirectory(_) => reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            "The storage owner returned a directory iterator result for a Promise task.",
        ),
        OpfsTaskResult::Remove(result) => {
            let Some(mutation_lease) = take_opfs_owner_result(
                scope,
                resolver,
                result,
                "The storage owner failed while removing the OPFS entry.",
            ) else {
                return;
            };
            drop(mutation_lease);
            let _ = resolver.resolve(scope, v8::undefined(scope).into());
        }
        OpfsTaskResult::Resolve(result) => {
            let Some(components) = take_opfs_owner_result(
                scope,
                resolver,
                result,
                "The storage owner failed while resolving the OPFS entry.",
            ) else {
                return;
            };
            let Some(components) = components else {
                let _ = resolver.resolve(scope, v8::null(scope).into());
                return;
            };
            let array = v8::Array::new(scope, components.len() as i32);
            for (index, component) in components.iter().enumerate() {
                if let Some(component) = v8_string(scope, component) {
                    let _ = array.set_index(scope, index as u32, component.into());
                }
            }
            let _ = resolver.resolve(scope, array.into());
        }
        OpfsTaskResult::WritableCommand {
            result,
            mut cleanup,
        } => match result {
            Ok(Ok(())) => {
                cleanup.disarm();
                let _ = resolver.resolve(scope, v8::undefined(scope).into());
            }
            Ok(Err(error)) => {
                if let Some(exception) =
                    writable_error_value(scope, WritableSinkError::Backend(error))
                {
                    let _ = resolver.reject(scope, exception);
                }
            }
            Err(_) => reject_dom_exception(
                scope,
                resolver,
                "UnknownError",
                "The storage owner failed while updating the OPFS writer.",
            ),
        },
    }
}

pub(crate) fn settle_opfs_move_task_result<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    handle: v8::Local<'s, v8::Object>,
    locator: &StorageBucketLocator,
    handle_access: Option<&OpfsHandleAccessContext>,
    result: OpfsTaskResult,
) {
    let access_check = match handle_access {
        Some(access) => service_for_locator_with_handle_access(scope, locator, access),
        None => service_for_locator(scope, locator),
    };
    if let Err(error) = access_check {
        reject_handle_access_error(scope, resolver, error);
        return;
    }
    let OpfsTaskResult::Move(result) = result else {
        reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            "The storage owner returned an invalid move result.",
        );
        return;
    };
    let Some((destination, mutation_lease)) = take_opfs_owner_result(
        scope,
        resolver,
        result,
        "The storage owner failed while moving the OPFS entry.",
    ) else {
        return;
    };
    let Some(mut state) = handle_state(scope, handle).filter(|state| &state.locator == locator)
    else {
        reject_dom_exception(
            scope,
            resolver,
            "InvalidStateError",
            "The moved handle is no longer active.",
        );
        return;
    };
    if handle_path_state(scope, handle).is_none() {
        reject_dom_exception(
            scope,
            resolver,
            "InvalidStateError",
            "The moved handle state is no longer active.",
        );
        return;
    }
    state.path = destination.components().to_vec();
    let Ok(state_json) = serde_json::to_string(&state) else {
        reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            "Failed to update the moved handle.",
        );
        return;
    };
    let Some(state_json) = v8_string(scope, &state_json) else {
        reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            "Failed to update the moved handle.",
        );
        return;
    };
    set_private_value(
        scope,
        handle,
        FILE_SYSTEM_HANDLE_STATE_SLOT,
        state_json.into(),
    );
    drop(mutation_lease);
    let _ = resolver.resolve(scope, v8::undefined(scope).into());
}

pub(crate) fn settle_opfs_directory_iterator_task_result<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registry: &OpfsDirectoryIteratorRegistry,
    iterator_id: u32,
    locator: &StorageBucketLocator,
    handle_access: Option<&OpfsHandleAccessContext>,
    result: OpfsTaskResult,
) {
    let access_check = match handle_access {
        Some(access) => service_for_locator_with_handle_access(scope, locator, access),
        None => service_for_locator(scope, locator),
    };
    if let Err(error) = access_check {
        let exception = handle_access_error_value(scope, error);
        reject_directory_iterator_load(scope, registry, iterator_id, exception);
        return;
    }
    let OpfsTaskResult::ReadDirectory(result) = result else {
        let exception = crate::context_bootstrap::new_dom_exception_value(
            scope,
            "The storage owner returned an invalid directory iterator result.",
            "UnknownError",
        );
        reject_directory_iterator_load(scope, registry, iterator_id, exception);
        return;
    };
    let entries = match result {
        Ok(Ok(entries)) => entries,
        Ok(Err(error)) => {
            let exception = opfs_error_value(scope, error);
            reject_directory_iterator_load(scope, registry, iterator_id, exception);
            return;
        }
        Err(_) => {
            let exception = crate::context_bootstrap::new_dom_exception_value(
                scope,
                "The storage owner failed while reading the OPFS directory.",
                "UnknownError",
            );
            reject_directory_iterator_load(scope, registry, iterator_id, exception);
            return;
        }
    };
    for settlement in registry.complete_load(iterator_id, entries) {
        settle_opfs_directory_iterator_settlement(scope, settlement);
    }
}

fn settle_opfs_directory_iterator_settlement<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    settlement: OpfsDirectoryIteratorSettlement,
) {
    let resolver = v8::Local::new(scope, &settlement.resolver);
    settle_directory_iterator_next(scope, resolver, settlement.descriptor, settlement.entry);
}

fn reject_directory_iterator_load<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registry: &OpfsDirectoryIteratorRegistry,
    iterator_id: u32,
    exception: v8::Local<'s, v8::Value>,
) {
    for resolver in registry.fail_load(iterator_id) {
        let resolver = v8::Local::new(scope, &resolver);
        let _ = resolver.reject(scope, exception);
    }
}

fn take_opfs_owner_result<'s, T>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    result: Result<OpfsResult<T>, StorageServiceTaskError>,
    task_failure_message: &'static str,
) -> Option<T> {
    match result {
        Ok(Ok(value)) => Some(value),
        Ok(Err(error)) => {
            reject_opfs_error(scope, resolver, error);
            None
        }
        Err(_) => {
            reject_dom_exception(scope, resolver, "UnknownError", task_failure_message);
            None
        }
    }
}

fn settle_handle_task_result<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    locator: &StorageBucketLocator,
    path: &OpfsPath,
    kind: EntryKind,
    handle_access: OpfsHandleAccess,
) {
    match build_handle_object(scope, locator, path, kind, handle_access) {
        Some(handle) => {
            let _ = resolver.resolve(scope, handle.into());
        }
        None => reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            "Failed to create a file system handle wrapper.",
        ),
    }
}

fn settle_get_file_task_result<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    locator: &StorageBucketLocator,
    result: OpfsGetFileTaskResult,
) {
    let Some(result) = take_opfs_owner_result(
        scope,
        resolver,
        result.result,
        "The storage owner failed while reading the OPFS file.",
    ) else {
        return;
    };
    let snapshot = result.snapshot;
    let snapshot_state =
        FileSystemFileSnapshotState::new(locator.clone(), &result.path, snapshot.identity);
    let file = SelectedFile {
        bytes: snapshot.bytes,
        mime_type: String::new(),
        name: snapshot.name,
        last_modified: snapshot.modified_ms as f64,
    };
    match build_file_object(scope, &file) {
        Some(file) => {
            if attach_file_system_file_snapshot_state(scope, file, &snapshot_state).is_none() {
                reject_dom_exception(
                    scope,
                    resolver,
                    "UnknownError",
                    "Failed to attach the File snapshot backing state.",
                );
                return;
            }
            let _ = resolver.resolve(scope, file.into());
        }
        None => reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            "Failed to create a File snapshot.",
        ),
    }
}

fn directory_state_or_reject<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
) -> Option<FileSystemHandleState> {
    match handle_state(scope, object) {
        Some(state) if state.kind == EntryKind::Directory => Some(state),
        _ => {
            reject_type_error(scope, resolver, "Illegal invocation");
            None
        }
    }
}

fn file_state_or_reject<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
) -> Option<FileSystemHandleState> {
    match handle_state(scope, object) {
        Some(state) if state.kind == EntryKind::File => Some(state),
        _ => {
            reject_type_error(scope, resolver, "Illegal invocation");
            None
        }
    }
}

fn handle_promise_resolver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) -> Option<v8::Local<'s, v8::PromiseResolver>> {
    let resolver = v8::PromiseResolver::new(scope)?;
    rv.set(resolver.get_promise(scope).into());
    Some(resolver)
}

fn required_name<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
) -> Option<String> {
    name_argument(scope, args, 0, resolver)
}

fn name_argument<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
    resolver: v8::Local<'s, v8::PromiseResolver>,
) -> Option<String> {
    if args.length() <= index || args.get(index).is_symbol() {
        reject_type_error(scope, resolver, "A file system entry name is required.");
        return None;
    }
    let Some(value) = args.get(index).to_string(scope) else {
        reject_type_error(scope, resolver, "The file system entry name is invalid.");
        return None;
    };
    let name = value.to_rust_string_lossy(scope);
    if let Err(error) = OpfsPath::root().child(&name) {
        reject_opfs_error(scope, resolver, error);
        return None;
    }
    Some(name)
}

fn boolean_option<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
    property: &'static str,
    resolver: v8::Local<'s, v8::PromiseResolver>,
) -> Option<bool> {
    if args.length() <= index || args.get(index).is_null_or_undefined() {
        return Some(false);
    }
    let Some(options) = args.get(index).to_object(scope) else {
        reject_type_error(
            scope,
            resolver,
            "File system handle options must be an object.",
        );
        return None;
    };
    let Some(value) = options.get(scope, v8str(scope, property).into()) else {
        reject_type_error(
            scope,
            resolver,
            "Failed to read file system handle options.",
        );
        return None;
    };
    Some(value.boolean_value(scope))
}

fn reject_handle_access_error<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    error: HandleAccessError,
) {
    let exception = handle_access_error_value(scope, error);
    let _ = resolver.reject(scope, exception);
}

fn handle_access_error_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    error: HandleAccessError,
) -> v8::Local<'s, v8::Value> {
    match error {
        HandleAccessError::Security => crate::context_bootstrap::new_dom_exception_value(
            scope,
            "The handle is not authorized for this storage context.",
            "SecurityError",
        ),
        HandleAccessError::InvalidState => crate::context_bootstrap::new_dom_exception_value(
            scope,
            "The file system handle execution context is unavailable.",
            "InvalidStateError",
        ),
        HandleAccessError::Stale => crate::context_bootstrap::new_dom_exception_value(
            scope,
            "The storage bucket that owns this handle no longer exists.",
            "NotFoundError",
        ),
        HandleAccessError::Backend(error) => opfs_error_value(scope, error),
    }
}

fn reject_opfs_error<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    error: OpfsError,
) {
    let exception = opfs_error_value(scope, error);
    let _ = resolver.reject(scope, exception);
}

fn opfs_error_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    error: OpfsError,
) -> v8::Local<'s, v8::Value> {
    let message = error.to_string();
    match error {
        OpfsError::InvalidName(_) => v8::String::new(scope, &message)
            .map(|message| v8::Exception::type_error(scope, message))
            .unwrap_or_else(|| v8::undefined(scope).into()),
        OpfsError::NotFound(_) => {
            crate::context_bootstrap::new_dom_exception_value(scope, &message, "NotFoundError")
        }
        OpfsError::TypeMismatch { .. } => {
            crate::context_bootstrap::new_dom_exception_value(scope, &message, "TypeMismatchError")
        }
        OpfsError::DirectoryNotEmpty(_) | OpfsError::InvalidModification(_) => {
            crate::context_bootstrap::new_dom_exception_value(
                scope,
                &message,
                "InvalidModificationError",
            )
        }
        OpfsError::NoModificationAllowed(_) => crate::context_bootstrap::new_dom_exception_value(
            scope,
            &message,
            "NoModificationAllowedError",
        ),
        OpfsError::InvalidState => {
            crate::context_bootstrap::new_dom_exception_value(scope, &message, "InvalidStateError")
        }
        OpfsError::QuotaExceeded { .. } => {
            crate::context_bootstrap::new_quota_exceeded_error_value(
                scope,
                "The operation failed because it would cause the application to exceed its storage quota.",
                None,
                None,
            )
        }
        OpfsError::CorruptCatalog(_) | OpfsError::CatalogJson(_) | OpfsError::Io { .. } => {
            crate::context_bootstrap::new_dom_exception_value(scope, &message, "UnknownError")
        }
    }
}

fn reject_type_error<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    message: &str,
) {
    let exception = v8::String::new(scope, message)
        .map(|message| v8::Exception::type_error(scope, message))
        .unwrap_or_else(|| v8::undefined(scope).into());
    let _ = resolver.reject(scope, exception);
}

fn reject_dom_exception<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    name: &str,
    message: &str,
) {
    let exception = crate::context_bootstrap::new_dom_exception_value(scope, message, name);
    let _ = resolver.reject(scope, exception);
}
