fn file_system_handle_kind_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(state) = handle_state(scope, args.this()) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let kind = state.kind.to_string();
    if let Some(kind) = v8_string(scope, &kind) {
        rv.set(kind.into());
    }
}

fn file_system_handle_name_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(state) = handle_state(scope, args.this()) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let name = state.path.last().map(String::as_str).unwrap_or("");
    if let Some(name) = v8_string(scope, name) {
        rv.set(name.into());
    }
}

fn file_system_handle_query_permission_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    file_system_handle_permission_callback(scope, args, rv, "queryPermission");
}

fn file_system_handle_request_permission_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    file_system_handle_permission_callback(scope, args, rv, "requestPermission");
}

fn file_system_handle_permission_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    method: &'static str,
) {
    let Some(resolver) = handle_promise_resolver(scope, &args, &mut rv) else {
        return;
    };
    if handle_state(scope, args.this()).is_none() {
        reject_type_error(scope, resolver, "Illegal invocation");
        return;
    }
    let descriptor_object = match webidl::dictionary_arg(
        &args,
        0,
        "FileSystemHandlePermissionDescriptor",
        webidl::Context::argument(
            match method {
                "queryPermission" => "FileSystemHandle.queryPermission",
                _ => "FileSystemHandle.requestPermission",
            },
            1,
        ),
    ) {
        Ok(value) => value,
        Err(error) => {
            reject_type_error(scope, resolver, &error.to_string());
            return;
        }
    };
    let descriptor = match descriptor_object {
        Some(object) => {
            match webidl::parse_dictionary_object::<FileSystemHandlePermissionDescriptor>(
                scope, object,
            ) {
                Ok(descriptor) => descriptor,
                Err(error) if error.is_pending_exception() => return,
                Err(error) => {
                    reject_type_error(scope, resolver, &error.to_string());
                    return;
                }
            }
        }
        None => FileSystemHandlePermissionDescriptor::default(),
    };
    let _mode = descriptor.mode;
    // Chromium gives sandboxed/OPFS handles fixed granted read and write
    // permission objects. Permission queries operate on those grants rather
    // than probing entry or bucket liveness, so a handle whose entry was
    // removed still reports "granted".
    let granted = v8str(scope, "granted");
    let _ = resolver.resolve(scope, granted.into());
}

fn file_system_handle_is_same_entry_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = handle_promise_resolver(scope, &args, &mut rv) else {
        return;
    };
    let Some(left) = handle_state(scope, args.this()) else {
        reject_type_error(scope, resolver, "Illegal invocation");
        return;
    };
    if args.length() < 1 {
        reject_type_error(
            scope,
            resolver,
            "FileSystemHandle.isSameEntry requires a handle.",
        );
        return;
    }
    let Ok(other) = v8::Local::<v8::Object>::try_from(args.get(0)) else {
        reject_type_error(scope, resolver, "The argument is not a FileSystemHandle.");
        return;
    };
    let Some(right) = handle_state(scope, other) else {
        reject_type_error(scope, resolver, "The argument is not a FileSystemHandle.");
        return;
    };
    if left.locator != right.locator {
        let _ = resolver.resolve(scope, v8::Boolean::new(scope, false).into());
        return;
    }
    let (service, _, left_path, handle_access) = match service_for_handle(scope, args.this(), &left)
    {
        Ok(values) => values,
        Err(error) => {
            reject_handle_access_error(scope, resolver, error);
            return;
        }
    };
    let Some(right_path) = handle_path_state(scope, other) else {
        reject_dom_exception(
            scope,
            resolver,
            "InvalidStateError",
            "The compared file system handle is no longer active.",
        );
        return;
    };
    let same_kind = left.kind == right.kind;
    dispatch_opfs_task(
        scope,
        resolver,
        left.locator,
        service,
        handle_access,
        move |_opfs| Ok(same_kind && left_path.current() == right_path.current()),
        OpfsTaskResult::IsSameEntry,
    );
}

#[cfg_attr(not(any(test, feature = "test-support")), allow(dead_code))]
fn file_system_handle_get_unique_id_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = handle_promise_resolver(scope, &args, &mut rv) else {
        return;
    };
    let Some(state) = handle_state(scope, args.this()) else {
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
    let mut random_bytes = [0_u8; 16];
    if let Err(error) = fill_secure_random(&mut random_bytes) {
        reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            &format!("Failed to generate an OPFS unique ID: {error}"),
        );
        return;
    }
    let candidate = UuidBuilder::from_random_bytes(random_bytes)
        .into_uuid()
        .to_string();
    let unique_id_service = service.clone();
    let locator = state.locator;
    let kind = state.kind;
    dispatch_opfs_task(
        scope,
        resolver,
        locator,
        service,
        handle_access,
        move |_opfs| {
            Ok(unique_id_service.opfs_unique_id_or_insert(key, path.current(), kind, candidate))
        },
        OpfsTaskResult::GetUniqueId,
    );
}

fn file_system_handle_remove_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = handle_promise_resolver(scope, &args, &mut rv) else {
        return;
    };
    let Some(state) = handle_state(scope, args.this()) else {
        reject_type_error(scope, resolver, "Illegal invocation");
        return;
    };
    let Some(recursive) = boolean_option(scope, &args, 0, "recursive", resolver) else {
        return;
    };
    let (service, key, path, handle_access) = match service_for_handle(scope, args.this(), &state) {
        Ok(values) => values,
        Err(error) => {
            reject_handle_access_error(scope, resolver, error);
            return;
        }
    };
    let mutation_lease_service = service.clone();
    dispatch_opfs_task(
        scope,
        resolver,
        state.locator,
        service,
        handle_access,
        move |opfs| {
            let path = path.current();
            if path.is_root() {
                opfs.clear_bucket(&key)?;
                Ok(None)
            } else {
                opfs.remove_entry_with_mutation_lease(&key, &path, recursive)
                    .map(|lease| Some(StorageOpfsMutationLease::new(mutation_lease_service, lease)))
            }
        },
        OpfsTaskResult::Remove,
    );
}

fn file_system_file_move_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    file_system_handle_move_callback(scope, args, rv, EntryKind::File);
}

#[cfg_attr(not(any(test, feature = "test-support")), allow(dead_code))]
fn file_system_directory_move_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    file_system_handle_move_callback(scope, args, rv, EntryKind::Directory);
}

enum FileSystemHandleMoveTarget {
    Rename(String),
    Reparent {
        destination_parent: OpfsPath,
        new_name: Option<String>,
    },
}

fn file_system_handle_move_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    expected_kind: EntryKind,
) {
    let Some(resolver) = handle_promise_resolver(scope, &args, &mut rv) else {
        return;
    };
    let state = match handle_state(scope, args.this()) {
        Some(state) if state.kind == expected_kind => state,
        _ => {
            reject_type_error(scope, resolver, "Illegal invocation");
            return;
        }
    };
    if args.length() < 1 {
        reject_type_error(
            scope,
            resolver,
            "FileSystemHandle.move requires a name or destination directory.",
        );
        return;
    }

    let destination_state = v8::Local::<v8::Object>::try_from(args.get(0))
        .ok()
        .and_then(|object| handle_state(scope, object))
        .filter(|state| state.kind == EntryKind::Directory);
    let (service, key, source, quota, handle_access) =
        match service_for_handle_with_quota(scope, args.this(), &state) {
            Ok(values) => values,
            Err(error) => {
                reject_handle_access_error(scope, resolver, error);
                return;
            }
        };
    let quota_owner = match opfs_quota_owner(scope, &state.locator) {
        Ok(owner) => owner,
        Err(error) => {
            reject_handle_access_error(scope, resolver, error);
            return;
        }
    };
    let target = if args.length() >= 2 {
        let Some(destination_state) = destination_state else {
            reject_type_error(
                scope,
                resolver,
                "FileSystemHandle.move destination must be a directory handle.",
            );
            return;
        };
        if destination_state.locator != state.locator {
            reject_dom_exception(
                scope,
                resolver,
                "InvalidModificationError",
                "An entry cannot be moved between different file systems.",
            );
            return;
        }
        let Some(new_name) = name_argument(scope, &args, 1, resolver) else {
            return;
        };
        let destination_parent = match destination_state.opfs_path() {
            Ok(path) => path,
            Err(error) => {
                reject_opfs_error(scope, resolver, error);
                return;
            }
        };
        FileSystemHandleMoveTarget::Reparent {
            destination_parent,
            new_name: Some(new_name),
        }
    } else if let Some(destination_state) = destination_state {
        if destination_state.locator != state.locator {
            reject_dom_exception(
                scope,
                resolver,
                "InvalidModificationError",
                "An entry cannot be moved between different file systems.",
            );
            return;
        }
        let destination_parent = match destination_state.opfs_path() {
            Ok(path) => path,
            Err(error) => {
                reject_opfs_error(scope, resolver, error);
                return;
            }
        };
        FileSystemHandleMoveTarget::Reparent {
            destination_parent,
            new_name: None,
        }
    } else {
        let Some(new_name) = name_argument(scope, &args, 0, resolver) else {
            return;
        };
        FileSystemHandleMoveTarget::Rename(new_name)
    };

    let locator = state.locator;
    let Some(mutation) = source.try_begin_mutation() else {
        reject_dom_exception(
            scope,
            resolver,
            "NoModificationAllowedError",
            "The file system handle already has a pending mutation.",
        );
        return;
    };
    let operation_source = source.clone();
    let mutation_lease_service = service.clone();
    let operation = move |opfs: &Opfs, max_usage: u64| {
        let source_path = operation_source.current();
        let (destination_parent, new_name) = match target {
            FileSystemHandleMoveTarget::Rename(new_name) => {
                let destination_parent = source_path.parent().ok_or_else(|| {
                    OpfsError::InvalidModification("the OPFS root cannot be moved".to_owned())
                })?;
                (destination_parent, new_name)
            }
            FileSystemHandleMoveTarget::Reparent {
                destination_parent,
                new_name,
            } => {
                let new_name = new_name.unwrap_or_else(|| source_path.name().to_owned());
                if new_name.is_empty() {
                    return Err(OpfsError::InvalidModification(
                        "the OPFS root cannot be moved".to_owned(),
                    ));
                }
                (destination_parent, new_name)
            }
        };
        let (destination, mutation_lease) = opfs.move_entry_with_mutation_lease(
            &key,
            &source_path,
            expected_kind,
            &destination_parent,
            &new_name,
            Some(max_usage),
        )?;
        operation_source.replace(destination.clone());
        Ok((
            destination,
            StorageOpfsMutationLease::new(mutation_lease_service, mutation_lease),
        ))
    };
    let Some(registered) = register_opfs_move_task(
        scope,
        resolver,
        args.this(),
        mutation,
        locator.clone(),
        handle_access.clone(),
    ) else {
        let result = Ok(with_opfs_quota_mutation(
            &service,
            &locator,
            quota,
            quota_owner,
            operation,
        ));
        settle_opfs_move_task_result(
            scope,
            resolver,
            args.this(),
            &locator,
            handle_access.as_ref(),
            OpfsTaskResult::Move(result),
        );
        return;
    };
    let (cancellation, completion_sink) = registered.into_parts();
    let dispatch = if let Some(owner) = quota_owner {
        service.dispatch_opfs_quota_commit(
            locator,
            move |opfs| {
                let max_usage = opfs_max_usage(&owner)?;
                operation(opfs, max_usage)
            },
            move |result| {
                completion_sink.send(OpfsTaskResult::Move(result));
            },
        )
    } else {
        service.dispatch_opfs(
            move |opfs| operation(opfs, quota),
            move |result| {
                completion_sink.send(OpfsTaskResult::Move(result));
            },
        )
    };
    if dispatch.is_err() {
        cancel_registered_opfs_task(scope, cancellation);
        reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            "Failed to dispatch the OPFS move to the storage owner.",
        );
    }
}

