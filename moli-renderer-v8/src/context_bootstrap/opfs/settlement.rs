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
                "Failed to execute 'createSyncAccessHandle' on 'FileSystemFileHandle': Access Handles cannot be created if there is another open Access Handle or Writable stream associated with the same file.",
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
                    UNKNOWN_FAILURE,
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
                "Failed to execute 'createWritable' on 'FileSystemFileHandle': An attempt was made to modify an object where modifications are not allowed.",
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
                    UNKNOWN_FAILURE,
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
                NO_MODIFICATION_ALLOWED,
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
                NO_MODIFICATION_ALLOWED,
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
                NO_MODIFICATION_ALLOWED,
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
                NO_MODIFICATION_ALLOWED,
            ) else {
                return;
            };
            let Some(unique_id) = v8_string(scope, &unique_id) else {
                reject_dom_exception(
                    scope,
                    resolver,
                    "UnknownError",
                    UNKNOWN_FAILURE,
                );
                return;
            };
            let _ = resolver.resolve(scope, unique_id.into());
        }
        OpfsTaskResult::Move(_) => reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            UNKNOWN_FAILURE,
        ),
        OpfsTaskResult::ReadDirectory(_) => reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            UNKNOWN_FAILURE,
        ),
        OpfsTaskResult::Remove { from_directory, result } => {
            let target = if from_directory { "'removeEntry' on 'FileSystemDirectoryHandle'" } else { "'remove' on 'FileSystemHandle'" };
            let locked = format!("Failed to execute {target}: {NO_MODIFICATION_ALLOWED}");
            let Some(mutation_lease) = take_opfs_owner_result(
                scope,
                resolver,
                result,
                &locked,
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
                NO_MODIFICATION_ALLOWED,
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
                    let _ = array.set_own_index(scope, index as u32, component.into());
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
                UNKNOWN_FAILURE,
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
            UNKNOWN_FAILURE,
        );
        return;
    };
    let locked = handle_state(scope, handle).and_then(|state| state.path.last().cloned()).unwrap_or_default();
    let locked = format!("Failed to execute 'move' on 'FileSystemFileHandle': Failed to move {locked}. A FileSystemHandle cannot be moved while it is locked.");
    let Some((destination, mutation_lease)) = take_opfs_owner_result(
        scope,
        resolver,
        result,
        &locked,
    ) else {
        return;
    };
    let Some(mut state) = handle_state(scope, handle).filter(|state| &state.locator == locator)
    else {
        reject_dom_exception(
            scope,
            resolver,
            "InvalidStateError",
            "An operation that depends on state cached in an interface object was made but the state had changed since it was read from disk.",
        );
        return;
    };
    if handle_path_state(scope, handle).is_none() {
        reject_dom_exception(
            scope,
            resolver,
            "InvalidStateError",
            "An operation that depends on state cached in an interface object was made but the state had changed since it was read from disk.",
        );
        return;
    }
    state.path = destination.components().to_vec();
    let Ok(state_json) = serde_json::to_string(&state) else {
        reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            UNKNOWN_FAILURE,
        );
        return;
    };
    let Some(state_json) = v8_string(scope, &state_json) else {
        reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            UNKNOWN_FAILURE,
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
            UNKNOWN_FAILURE,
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
                UNKNOWN_FAILURE,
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

/// 内部通道失败时给页面的通用正文，不透露实现细节。
const UNKNOWN_FAILURE: &str = "The operation failed for an unknown transient reason (e.g. out of memory).";
/// 目标被其他句柄占用时的通用正文。
const NO_MODIFICATION_ALLOWED: &str = "An attempt was made to modify an object where modifications are not allowed.";

/// 取出任务结果；失败时拒绝并返回 `None`。`locked_message` 是目标被占用时的完整报错。
fn take_opfs_owner_result<'s, T>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    result: Result<OpfsResult<T>, StorageServiceTaskError>,
    locked_message: &str,
) -> Option<T> {
    match result {
        Ok(Ok(value)) => Some(value),
        Ok(Err(OpfsError::NoModificationAllowed(_))) => {
            reject_dom_exception(scope, resolver, "NoModificationAllowedError", locked_message);
            None
        }
        Ok(Err(error)) => {
            reject_opfs_error(scope, resolver, error);
            None
        }
        Err(_) => {
            reject_dom_exception(scope, resolver, "UnknownError", UNKNOWN_FAILURE);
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
            UNKNOWN_FAILURE,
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
        NO_MODIFICATION_ALLOWED,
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
                    UNKNOWN_FAILURE,
                );
                return;
            }
            let _ = resolver.resolve(scope, file.into());
        }
        None => reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            UNKNOWN_FAILURE,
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
    name_argument(scope, args, 0, resolver, false)
}

fn name_argument<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    moving: bool,
) -> Option<String> {
    let name = match webidl::convert::<webidl::DomString>(scope, args.get(index), webidl::Context::argument("FileSystemHandle", index as usize + 1)) {
        Ok(name) => name.0,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return None;
        }
    };
    if OpfsPath::root().child(&name).is_err() {
        // `move()` 的非法名字在 Chrome 里没有正文，只有外层前缀。
        if moving {
            reject_type_error(scope, resolver, "Failed to execute 'move' on 'FileSystemFileHandle'");
        } else {
            throw_type_error(scope, "Name is not allowed.");
        }
        return None;
    }
    Some(name)
}

/// 读取选项字典 `dictionary` 的一个布尔成员；转换失败时抛出异常并返回 `None`。
fn boolean_option<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
    dictionary: &'static str,
    property: &'static str,
) -> Option<bool> {
    match webidl::dictionary_arg(args, index, dictionary, webidl::Context::argument("FileSystemHandle", index as usize + 1)) {
        Ok(None) => Some(false),
        Ok(Some(options)) => options.get(scope, v8str(scope, property).into()).map(|value| value.boolean_value(scope)),
        Err(error) => {
            webidl::throw_error(scope, &error);
            None
        }
    }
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
            "Storage directory access is denied.",
            "SecurityError",
        ),
        HandleAccessError::InvalidState => crate::context_bootstrap::new_dom_exception_value(
            scope,
            "An operation that depends on state cached in an interface object was made but the state had changed since it was read from disk.",
            "InvalidStateError",
        ),
        HandleAccessError::Stale => crate::context_bootstrap::new_dom_exception_value(
            scope,
            "A requested file or directory could not be found at the time an operation was processed.",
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
    // 后端错误自带路径与实现细节，页面只看到 Chrome 的固定正文。
    let message = match &error {
        OpfsError::InvalidName(_) => "Name is not allowed.",
        OpfsError::NotFound(_) => "A requested file or directory could not be found at the time an operation was processed.",
        OpfsError::TypeMismatch { .. } => "The path supplied exists, but was not an entry of requested type.",
        OpfsError::DirectoryNotEmpty(_) | OpfsError::InvalidModification(_) => "The object can not be modified in this way.",
        OpfsError::NoModificationAllowed(_) => NO_MODIFICATION_ALLOWED,
        OpfsError::InvalidState => "An operation that depends on state cached in an interface object was made but the state had changed since it was read from disk.",
        _ => UNKNOWN_FAILURE,
    };
    match error {
        OpfsError::InvalidName(_) => v8::String::new(scope, message)
            .map(|message| moli_v8_util::type_error(scope, message))
            .unwrap_or_else(|| v8::undefined(scope).into()),
        OpfsError::NotFound(_) => {
            crate::context_bootstrap::new_dom_exception_value(scope, message, "NotFoundError")
        }
        OpfsError::TypeMismatch { .. } => {
            crate::context_bootstrap::new_dom_exception_value(scope, message, "TypeMismatchError")
        }
        OpfsError::DirectoryNotEmpty(_) | OpfsError::InvalidModification(_) => {
            crate::context_bootstrap::new_dom_exception_value(
                scope,
                message,
                "InvalidModificationError",
            )
        }
        OpfsError::NoModificationAllowed(_) => crate::context_bootstrap::new_dom_exception_value(
            scope,
            message,
            "NoModificationAllowedError",
        ),
        OpfsError::InvalidState => {
            crate::context_bootstrap::new_dom_exception_value(scope, message, "InvalidStateError")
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
            crate::context_bootstrap::new_dom_exception_value(scope, message, "UnknownError")
        }
    }
}

fn reject_type_error<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    message: &str,
) {
    let exception = v8::String::new(scope, message)
        .map(|message| moli_v8_util::type_error(scope, message))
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
