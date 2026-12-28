fn file_system_directory_get_file_handle_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    get_child_handle(scope, args, rv, EntryKind::File);
}

fn file_system_directory_get_directory_handle_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    get_child_handle(scope, args, rv, EntryKind::Directory);
}

fn get_child_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    kind: EntryKind,
) {
    let Some(resolver) = handle_promise_resolver(scope, &args, &mut rv) else {
        return;
    };
    let Some(state) = directory_state_or_reject(scope, args.this(), resolver) else {
        return;
    };
    let Some(name) = required_name(scope, &args, resolver) else {
        return;
    };
    let options = match kind {
        EntryKind::Directory => "FileSystemGetDirectoryOptions",
        EntryKind::File => "FileSystemGetFileOptions",
    };
    let Some(create) = boolean_option(scope, &args, 1, options, "create") else {
        return;
    };
    let (service, key, parent, quota, handle_access) =
        match service_for_handle_with_quota(scope, args.this(), &state) {
            Ok(values) => values,
            Err(error) => {
                reject_handle_access_error(scope, resolver, error);
                return;
            }
        };
    let quota_owner = match opfs_quota_owner(scope, &state.locator) {
        Ok(values) => values,
        Err(error) => {
            reject_handle_access_error(scope, resolver, error);
            return;
        }
    };
    dispatch_opfs_quota_mutation_task(
        scope,
        resolver,
        state.locator,
        service,
        quota,
        quota_owner,
        handle_access,
        move |opfs, max_usage| match kind {
            EntryKind::Directory => {
                opfs.get_directory_with_quota(&key, &parent.current(), &name, create, max_usage)
            }
            EntryKind::File => {
                opfs.get_file_with_quota(&key, &parent.current(), &name, create, max_usage)
            }
        },
        move |result| OpfsTaskResult::GetChild { kind, result },
    );
}

fn file_system_directory_remove_entry_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = handle_promise_resolver(scope, &args, &mut rv) else {
        return;
    };
    let Some(state) = directory_state_or_reject(scope, args.this(), resolver) else {
        return;
    };
    let Some(name) = required_name(scope, &args, resolver) else {
        return;
    };
    let Some(recursive) = boolean_option(scope, &args, 1, "FileSystemRemoveOptions", "recursive") else {
        return;
    };
    let (service, key, parent, handle_access) = match service_for_handle(scope, args.this(), &state)
    {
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
            let child = parent.current().child(&name)?;
            opfs.remove_entry_with_mutation_lease(&key, &child, recursive)
                .map(|lease| Some(StorageOpfsMutationLease::new(mutation_lease_service, lease)))
        },
        |result| OpfsTaskResult::Remove { from_directory: true, result },
    );
}

fn file_system_directory_resolve_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = handle_promise_resolver(scope, &args, &mut rv) else {
        return;
    };
    let Some(base_state) = directory_state_or_reject(scope, args.this(), resolver) else {
        return;
    };
    let Ok(target_object) = v8::Local::<v8::Object>::try_from(args.get(0)) else {
        throw_type_error(scope, "parameter 1 is not of type 'FileSystemHandle'.");
        return;
    };
    let Some(target_state) = handle_state(scope, target_object) else {
        throw_type_error(scope, "parameter 1 is not of type 'FileSystemHandle'.");
        return;
    };
    if base_state.locator != target_state.locator {
        let _ = resolver.resolve(scope, v8::null(scope).into());
        return;
    }
    let (service, key, base, handle_access) =
        match service_for_handle(scope, args.this(), &base_state) {
            Ok(values) => values,
            Err(error) => {
                reject_handle_access_error(scope, resolver, error);
                return;
            }
        };
    let Some(target) = handle_path_state(scope, target_object) else {
        reject_dom_exception(
            scope,
            resolver,
            "InvalidStateError",
            "An operation that depends on state cached in an interface object was made but the state had changed since it was read from disk.",
        );
        return;
    };
    dispatch_opfs_task(
        scope,
        resolver,
        base_state.locator,
        service,
        handle_access,
        move |opfs| opfs.resolve(&key, &base.current(), &target.current()),
        OpfsTaskResult::Resolve,
    );
}

fn file_system_directory_entries_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    build_directory_iterator(scope, args.this(), IteratorMode::Entries, &mut rv);
}

fn file_system_directory_keys_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    build_directory_iterator(scope, args.this(), IteratorMode::Keys, &mut rv);
}

fn file_system_directory_values_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    build_directory_iterator(scope, args.this(), IteratorMode::Values, &mut rv);
}

fn build_directory_iterator<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    mode: IteratorMode,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) {
    let Some(state) =
        handle_state(scope, receiver).filter(|state| state.kind == EntryKind::Directory)
    else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    let Some(state_json) = serde_json::to_string(&state).ok() else {
        throw_type_error(scope, "Failed to serialize directory iterator state");
        return;
    };
    let handle_access = handle_id(scope, receiver)
        .and_then(|handle_id| current_opfs_handle_registry(scope)?.handle_access(handle_id));
    let Some(registry) = ensure_current_opfs_directory_iterator_registry(scope) else {
        throw_type_error(scope, UNKNOWN_FAILURE);
        return;
    };
    let iterator_id = registry.insert(OpfsDirectoryIteratorDescriptor {
        state_json,
        mode: mode.as_str().to_owned(),
        handle_access,
    });
    match FileSystemDirectoryIteratorObjectDeclaration::new(iterator_id as f64).bind(scope) {
        Ok(iterator) => {
            let Some(prototype) = file_system_directory_iterator_prototype(scope) else {
                registry.remove(iterator_id);
                throw_type_error(scope, "Failed to create directory iterator prototype");
                return;
            };
            if iterator.set_prototype(scope, prototype.into()) != Some(true) {
                registry.remove(iterator_id);
                throw_type_error(scope, "Failed to bind directory iterator prototype");
                return;
            }
            let cleanup_registry = registry.clone();
            crate::v8_finalizer::track_context_owned_v8_finalizer(scope, iterator, move || {
                cleanup_registry.remove(iterator_id);
            });
            rv.set(iterator.into());
        }
        Err(_) => {
            registry.remove(iterator_id);
            throw_type_error(scope, "Failed to create directory iterator");
        }
    }
}

fn file_system_directory_iterator_prototype<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Object>> {
    let global = scope.get_current_context().global(scope);
    if let Some(existing) = get_private_value(scope, global, FILE_SYSTEM_ITERATOR_PROTOTYPE_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        return Some(existing);
    }
    let template = FileSystemDirectoryIteratorPrototypeDeclaration::build(scope);
    let prototype = materialize_hidden_function_template_prototype(scope, template)?;
    set_private_value(
        scope,
        global,
        FILE_SYSTEM_ITERATOR_PROTOTYPE_SLOT,
        prototype.into(),
    );
    Some(prototype)
}

fn file_system_directory_iterator_next_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    rv.set(resolver.get_promise(scope).into());
    if !web_api_interfaces::FileSystemDirectoryHandleAsyncIterator::is_instance(scope, args.this())
    {
        reject_type_error(scope, resolver, "Illegal invocation");
        return;
    }
    let Some(iterator_id) = directory_iterator_id(scope, args.this()) else {
        reject_type_error(scope, resolver, UNKNOWN_FAILURE);
        return;
    };
    let Some(registry) = current_opfs_directory_iterator_registry(scope) else {
        reject_dom_exception(
            scope,
            resolver,
            "InvalidStateError",
            "An operation that depends on state cached in an interface object was made but the state had changed since it was read from disk.",
        );
        return;
    };
    let Some(descriptor) = registry.descriptor(iterator_id) else {
        reject_dom_exception(
            scope,
            resolver,
            "InvalidStateError",
            "An operation that depends on state cached in an interface object was made but the state had changed since it was read from disk.",
        );
        return;
    };
    let Ok(state) = serde_json::from_str::<FileSystemHandleState>(&descriptor.state_json) else {
        reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            UNKNOWN_FAILURE,
        );
        return;
    };
    let (service, key, directory) = match service_for_state_with_handle_access(
        scope,
        &state,
        descriptor.handle_access.as_ref(),
    ) {
        Ok(values) => values,
        Err(error) => {
            reject_handle_access_error(scope, resolver, error);
            return;
        }
    };
    let action = registry.enqueue_next(iterator_id, v8::Global::new(scope, resolver));
    match action {
        Some(OpfsDirectoryIteratorNextAction::Cached { descriptor, entry }) => {
            settle_directory_iterator_next(scope, resolver, descriptor, entry);
            return;
        }
        Some(OpfsDirectoryIteratorNextAction::Queued) => return,
        Some(OpfsDirectoryIteratorNextAction::StartLoad) => {}
        None => {
            reject_dom_exception(
                scope,
                resolver,
                "InvalidStateError",
                "An operation that depends on state cached in an interface object was made but the state had changed since it was read from disk.",
            );
            return;
        }
    }

    let locator = state.locator;
    let Some(registered) = register_opfs_iterator_task(
        scope,
        args.this(),
        locator.clone(),
        registry.clone(),
        iterator_id,
        descriptor.handle_access.clone(),
    ) else {
        let result = service.with_opfs(|opfs| opfs.read_directory(&key, &directory));
        settle_opfs_directory_iterator_task_result(
            scope,
            &registry,
            iterator_id,
            &locator,
            descriptor.handle_access.as_ref(),
            OpfsTaskResult::ReadDirectory(Ok(result)),
        );
        return;
    };

    let (cancellation, completion_sink) = registered.into_parts();
    let dispatch = service.dispatch_opfs(
        move |opfs| opfs.read_directory(&key, &directory),
        move |result| {
            completion_sink.send(OpfsTaskResult::ReadDirectory(result));
        },
    );
    if dispatch.is_err() {
        cancel_registered_opfs_task(scope, cancellation);
        let exception = crate::context_bootstrap::new_dom_exception_value(
            scope,
            UNKNOWN_FAILURE,
            "UnknownError",
        );
        reject_directory_iterator_load(scope, &registry, iterator_id, exception);
    }
}

fn settle_directory_iterator_next<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    descriptor: OpfsDirectoryIteratorDescriptor,
    entry: Option<DirectoryEntry>,
) {
    let Some(entry) = entry else {
        let result = ObjectLiteralDeclaration::bind(scope);
        result.set_string_property(scope, "value", v8::undefined(scope).into());
        result.set_string_property(scope, "done", v8::Boolean::new(scope, true).into());
        let _ = resolver.resolve(scope, result.into_value());
        return;
    };
    let Ok(state) = serde_json::from_str::<FileSystemHandleState>(&descriptor.state_json) else {
        reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            UNKNOWN_FAILURE,
        );
        return;
    };
    let Some(mode) = IteratorMode::parse(&descriptor.mode) else {
        reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            UNKNOWN_FAILURE,
        );
        return;
    };
    let directory = match state.opfs_path() {
        Ok(path) => path,
        Err(error) => {
            reject_opfs_error(scope, resolver, error);
            return;
        }
    };
    let child_path = match directory.child(&entry.name) {
        Ok(path) => path,
        Err(error) => {
            reject_opfs_error(scope, resolver, error);
            return;
        }
    };
    let Some(handle) = build_handle_object(
        scope,
        &state.locator,
        &child_path,
        entry.kind,
        descriptor.handle_access,
    ) else {
        reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            UNKNOWN_FAILURE,
        );
        return;
    };
    let value: v8::Local<'s, v8::Value> = match mode {
        IteratorMode::Entries => {
            let pair = v8::Array::new(scope, 2);
            if let Some(name) = v8_string(scope, &entry.name) {
                let _ = pair.set_own_index(scope, 0, name.into());
            }
            let _ = pair.set_own_index(scope, 1, handle.into());
            pair.into()
        }
        IteratorMode::Keys => v8_string(scope, &entry.name)
            .map(Into::into)
            .unwrap_or_else(|| v8::undefined(scope).into()),
        IteratorMode::Values => handle.into(),
    };
    let result = ObjectLiteralDeclaration::bind(scope);
    result.set_string_property(scope, "value", value);
    result.set_string_property(scope, "done", v8::Boolean::new(scope, false).into());
    let _ = resolver.resolve(scope, result.into_value());
}

fn directory_iterator_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    iterator: v8::Local<'s, v8::Object>,
) -> Option<u32> {
    let value =
        get_private_value(scope, iterator, FILE_SYSTEM_ITERATOR_ID_SLOT)?.number_value(scope)?;
    (value.is_finite() && value.fract() == 0.0 && value >= 1.0 && value <= u32::MAX as f64)
        .then_some(value as u32)
}

fn file_system_file_create_writable_callback<'s>(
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
        "FileSystemCreateWritableOptions",
        webidl::Context::argument("FileSystemFileHandle.createWritable", 1),
    ) {
        Ok(value) => value,
        Err(error) => {
            reject_type_error(scope, resolver, &error.to_string());
            return;
        }
    };
    let options = match options_object {
        Some(options) => {
            match webidl::parse_dictionary_object::<FileSystemCreateWritableOptions>(scope, options)
            {
                Ok(options) => options,
                Err(error) if error.is_pending_exception() => return,
                Err(error) => {
                    reject_type_error(scope, resolver, &error.to_string());
                    return;
                }
            }
        }
        None => FileSystemCreateWritableOptions {
            keep_existing_data: false,
            mode: FileSystemWritableMode::Siloed,
        },
    };
    let (service, key, path, handle_access) = match service_for_handle(scope, args.this(), &state) {
        Ok(values) => values,
        Err(error) => {
            reject_handle_access_error(scope, resolver, error);
            return;
        }
    };
    let mode = WritableMode::from(options.mode);
    let lease_service = service.clone();
    dispatch_opfs_task(
        scope,
        resolver,
        state.locator,
        service,
        handle_access,
        move |opfs| {
            let writer_id =
                opfs.create_writable(&key, &path.current(), options.keep_existing_data, mode)?;
            Ok(StorageOpfsWritableLease::new(lease_service, writer_id))
        },
        move |result| OpfsTaskResult::CreateWritable { mode, result },
    );
}

