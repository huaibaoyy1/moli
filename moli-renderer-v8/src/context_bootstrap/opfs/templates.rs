#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::FileSystemDirectoryHandle, require_prototype)]
struct FileSystemDirectoryHandleObjectDeclaration {
    #[webapi(slot = FILE_SYSTEM_HANDLE_STATE_SLOT)]
    state_json: String,
    #[webapi(slot = FILE_SYSTEM_HANDLE_ID_SLOT)]
    handle_id: f64,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::FileSystemFileHandle, require_prototype)]
struct FileSystemFileHandleObjectDeclaration {
    #[webapi(slot = FILE_SYSTEM_HANDLE_STATE_SLOT)]
    state_json: String,
    #[webapi(slot = FILE_SYSTEM_HANDLE_ID_SLOT)]
    handle_id: f64,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::FileSystemHandle, enumerable)]
struct FileSystemHandlePrototypeDeclaration {
    #[webapi(accessor_property, getter = file_system_handle_kind_getter_callback)]
    kind: (),
    #[webapi(accessor_property, getter = file_system_handle_name_getter_callback)]
    name: (),
    #[webapi(method, length = 1, callback = file_system_handle_is_same_entry_callback, returns_promise)]
    is_same_entry: (),
    #[webapi(method, length = 0, callback = file_system_handle_query_permission_callback, returns_promise)]
    query_permission: (),
    #[webapi(method, length = 0, callback = file_system_handle_remove_callback, returns_promise)]
    remove: (),
    #[webapi(method, length = 0, callback = file_system_handle_request_permission_callback, returns_promise)]
    request_permission: (),
}

/// Chrome 156 没有该成员，只在测试构建里安装；Chrome 正式提供后去掉条件。
#[cfg(any(test, feature = "test-support"))]
#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::FileSystemHandle)]
struct FileSystemHandleExtraPrototypeDeclaration {
    #[webapi(method, length = 0, callback = file_system_handle_get_unique_id_callback, returns_promise)]
    get_unique_id: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::FileSystemDirectoryHandle, enumerable)]
struct FileSystemDirectoryHandlePrototypeDeclaration {
    #[webapi(method, length = 1, callback = file_system_directory_get_directory_handle_callback, returns_promise)]
    get_directory_handle: (),
    #[webapi(method, length = 1, callback = file_system_directory_get_file_handle_callback, returns_promise)]
    get_file_handle: (),
    #[webapi(method, length = 1, callback = file_system_directory_remove_entry_callback, returns_promise)]
    remove_entry: (),
    #[webapi(method, length = 1, callback = file_system_directory_resolve_callback, returns_promise)]
    resolve: (),
    #[webapi(method, length = 0, callback = file_system_directory_entries_callback)]
    entries: (),
    #[webapi(method, length = 0, callback = file_system_directory_keys_callback)]
    keys: (),
    #[webapi(method, length = 0, callback = file_system_directory_values_callback)]
    values: (),
    #[webapi(alias = "entries", symbol = "asyncIterator")]
    async_iterator: (),
}

/// Chrome 156 没有该成员，只在测试构建里安装；Chrome 正式提供后去掉条件。
#[cfg(any(test, feature = "test-support"))]
#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::FileSystemDirectoryHandle)]
struct FileSystemDirectoryHandleExtraPrototypeDeclaration {
    #[webapi(method, length = 1, callback = file_system_directory_move_callback, returns_promise)]
    move_: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::FileSystemFileHandle, enumerable)]
struct FileSystemFileHandlePrototypeDeclaration {
    #[webapi(method, length = 0, callback = file_system_file_create_writable_callback, returns_promise)]
    create_writable: (),
    #[webapi(method, length = 0, callback = file_system_file_get_file_callback, returns_promise)]
    get_file: (),
    #[webapi(method, length = 1, callback = file_system_file_move_callback, returns_promise)]
    move_: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::FileSystemFileHandle, enumerable)]
struct FileSystemFileHandleSyncPrototypeDeclaration {
    #[webapi(
        method,
        length = 0,
        returns_promise,
        callback = file_system_file_create_sync_access_handle_callback
    )]
    create_sync_access_handle: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::FileSystemWritableFileStream, require_prototype)]
struct FileSystemWritableFileStreamObjectDeclaration {
    #[webapi(slot = FILE_SYSTEM_WRITABLE_MODE_SLOT)]
    mode: String,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::FileSystemWritableFileStream, enumerable)]
struct FileSystemWritableFileStreamPrototypeDeclaration {
    #[webapi(method, length = 1, callback = file_system_writable_seek_callback, returns_promise)]
    seek: (),
    #[webapi(method, length = 1, callback = file_system_writable_truncate_callback, returns_promise)]
    truncate: (),
    #[webapi(method, length = 1, callback = file_system_writable_write_callback, returns_promise)]
    write: (),
    #[webapi(accessor_property, getter = file_system_writable_mode_getter_callback)]
    mode: (),
}

#[derive(WebApiObject)]
// An internal UnderlyingSink record, not a Web IDL interface instance.
#[webapi(plain)]
struct FileSystemWritableSinkObjectDeclaration {
    #[webapi(slot = FILE_SYSTEM_WRITABLE_SINK_STATE_SLOT)]
    state_json: String,
    #[webapi(method, length = 1, callback = file_system_writable_sink_write_callback)]
    write: (),
    #[webapi(method, length = 0, callback = file_system_writable_sink_close_callback)]
    close: (),
    #[webapi(method, length = 1, callback = file_system_writable_sink_abort_callback)]
    abort: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::FileSystemSyncAccessHandle, require_prototype)]
struct FileSystemSyncAccessHandleObjectDeclaration {
    #[webapi(slot = FILE_SYSTEM_SYNC_ACCESS_STATE_SLOT)]
    state_json: String,
    #[webapi(slot, name = FILE_SYSTEM_SYNC_ACCESS_CLOSED_SLOT, constructor_default = false)]
    closed: bool,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::FileSystemSyncAccessHandle, enumerable)]
struct FileSystemSyncAccessHandlePrototypeDeclaration {
    #[webapi(method, length = 0, callback = file_system_sync_access_close_callback)]
    close: (),
    #[webapi(method, length = 0, callback = file_system_sync_access_flush_callback)]
    flush: (),
    #[webapi(method, length = 0, callback = file_system_sync_access_get_size_callback)]
    get_size: (),
    #[webapi(method, length = 1, callback = file_system_sync_access_read_callback)]
    read: (),
    #[webapi(method, length = 1, callback = file_system_sync_access_truncate_callback)]
    truncate: (),
    #[webapi(method, length = 1, callback = file_system_sync_access_write_callback)]
    write: (),
    #[webapi(accessor_property, getter = file_system_sync_access_mode_getter_callback)]
    mode: (),
}

#[derive(WebApiObject)]
#[webapi(
    prototype = "Object",
    interface = web_api_interfaces::FileSystemDirectoryHandleAsyncIterator
)]
struct FileSystemDirectoryIteratorObjectDeclaration {
    #[webapi(slot = FILE_SYSTEM_ITERATOR_ID_SLOT)]
    iterator_id: f64,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(
    interface = web_api_interfaces::FileSystemDirectoryHandleAsyncIterator,
    intrinsic_prototype_parent = v8::Intrinsic::AsyncIteratorPrototype,
    prototype_to_string_tag = "FileSystemDirectoryHandle AsyncIterator",
    readonly_prototype,
    enumerable
)]
struct FileSystemDirectoryIteratorPrototypeDeclaration {
    #[webapi(
        method,
        length = 0,
        returns_promise,
        callback = file_system_directory_iterator_next_callback
    )]
    next: (),
}

pub(in crate::context_bootstrap) fn install_opfs_constructor_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "FileSystemHandle" => {
            FileSystemHandlePrototypeDeclaration::initialize_prototype_template(scope, prototype);
            #[cfg(any(test, feature = "test-support"))]
            FileSystemHandleExtraPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "FileSystemDirectoryHandle" => {
            FileSystemDirectoryHandlePrototypeDeclaration::initialize_prototype_template(
                scope, prototype,
            );
            #[cfg(any(test, feature = "test-support"))]
            FileSystemDirectoryHandleExtraPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "FileSystemFileHandle" => {
            FileSystemFileHandlePrototypeDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "FileSystemWritableFileStream" => {
            FileSystemWritableFileStreamPrototypeDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "FileSystemSyncAccessHandle" => {
            FileSystemSyncAccessHandlePrototypeDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        _ => {}
    }
}

pub(in crate::context_bootstrap) fn install_file_system_file_handle_sync_template_binding<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    FileSystemFileHandleSyncPrototypeDeclaration::initialize_prototype_template(scope, prototype);
}

pub(in crate::context_bootstrap) fn resolve_opfs_root<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    locator: StorageBucketLocator,
) {
    let (service, key, _) = match service_for_locator(scope, &locator) {
        Ok(values) => values,
        Err(error) => {
            reject_handle_access_error(scope, resolver, error);
            return;
        }
    };
    let handle_access = current_handle_access_context(scope, locator.storage_key());
    dispatch_opfs_task(
        scope,
        resolver,
        locator,
        service,
        handle_access,
        move |opfs| opfs.ensure_root(&key),
        OpfsTaskResult::GetRoot,
    );
}

pub(in crate::context_bootstrap) fn resolve_opfs_root_with_handle_access<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    locator: StorageBucketLocator,
    handle_access: OpfsHandleAccessContext,
) {
    let (service, key, _) =
        match service_for_locator_with_handle_access(scope, &locator, &handle_access) {
            Ok(values) => values,
            Err(error) => {
                reject_handle_access_error(scope, resolver, error);
                return;
            }
        };
    dispatch_opfs_task(
        scope,
        resolver,
        locator,
        service,
        Some(handle_access),
        move |opfs| opfs.ensure_root(&key),
        OpfsTaskResult::GetRoot,
    );
}

fn build_handle_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    locator: &StorageBucketLocator,
    path: &OpfsPath,
    kind: EntryKind,
    handle_access: OpfsHandleAccess,
) -> Option<v8::Local<'s, v8::Object>> {
    let state = FileSystemHandleState::new(locator.clone(), path, kind);
    let state_json = serde_json::to_string(&state).ok()?;
    let registry = ensure_current_opfs_handle_registry(scope)?;
    let handle_id = registry.insert(path.clone(), handle_access);
    let handle = match kind {
        EntryKind::Directory => {
            FileSystemDirectoryHandleObjectDeclaration::new(state_json, handle_id as f64)
                .bind(scope)
                .ok()
        }
        EntryKind::File => FileSystemFileHandleObjectDeclaration::new(state_json, handle_id as f64)
            .bind(scope)
            .ok(),
    };
    let Some(handle) = handle else {
        registry.remove(handle_id);
        return None;
    };
    let cleanup_registry = registry.clone();
    crate::v8_finalizer::track_context_owned_v8_finalizer(scope, handle, move || {
        cleanup_registry.remove(handle_id);
    });
    Some(handle)
}

pub(crate) fn file_system_handle_clone_payload_from_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<FileSystemHandleClonePayload> {
    let state = handle_state(scope, object)?;
    let path = handle_path_state(scope, object)?.current();
    let handle_access = handle_access(scope, object);
    let storage_service = match handle_access.as_ref() {
        Some(access) => {
            service_for_locator_with_handle_access(scope, &state.locator, access)
                .ok()?
                .0
        }
        None => service_for_locator(scope, &state.locator).ok()?.0,
    };
    let source_origin = handle_source_origin(scope, handle_access.as_ref())?;
    Some(FileSystemHandleClonePayload {
        source_origin,
        storage_service: std::sync::Arc::downgrade(&storage_service),
        locator: state.locator,
        path,
        kind: state.kind,
    })
}

pub(crate) fn build_file_system_handle_from_clone_payload<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    payload: &FileSystemHandleClonePayload,
) -> Option<v8::Local<'s, v8::Object>> {
    let receiving_storage_key = current_storage_bucket_storage_key(scope)?;
    if serialized_storage_key_origin(&receiving_storage_key).as_deref()
        != Some(payload.source_origin.as_str())
    {
        return None;
    }
    let receiving_service =
        with_storage_bucket_store_entry(scope, |store| store.storage_service())?;
    let sending_service = payload.storage_service.upgrade()?;
    if !std::sync::Arc::ptr_eq(&receiving_service, &sending_service) {
        return None;
    }
    service_for_locator_with_storage_key(scope, &payload.locator, payload.locator.storage_key())
        .ok()?;
    let handle_access = Some(current_clone_access_context(
        scope,
        payload.locator.storage_key(),
    )?);
    build_handle_object(
        scope,
        &payload.locator,
        &payload.path,
        payload.kind,
        handle_access,
    )
}

pub(crate) fn file_system_file_snapshot_clone_payload_from_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<FileSystemFileSnapshotClonePayload> {
    let state = file_system_file_snapshot_state(scope, object)?;
    let storage_service = with_storage_bucket_store_entry(scope, |store| store.storage_service())?;
    Some(FileSystemFileSnapshotClonePayload {
        state,
        storage_service: std::sync::Arc::downgrade(&storage_service),
    })
}

pub(crate) fn attach_file_system_file_snapshot_clone_payload<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    payload: &FileSystemFileSnapshotClonePayload,
) -> Option<()> {
    let receiving_service =
        with_storage_bucket_store_entry(scope, |store| store.storage_service())?;
    let Some(sending_service) = payload.storage_service.upgrade() else {
        return Some(());
    };
    if !std::sync::Arc::ptr_eq(&receiving_service, &sending_service) {
        // The File bytes are still a valid ordinary structured-clone copy.
        // Do not attach a locator which the receiving partition cannot
        // validate against the original storage owner.
        return Some(());
    }
    attach_file_system_file_snapshot_state(scope, object, &payload.state)
}

pub(crate) fn file_system_handle_durable_payload_from_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<FileSystemHandleDurablePayload> {
    let state = handle_state(scope, object)?;
    let path = handle_path_state(scope, object)?.current();
    let authorized_storage_key = match handle_access(scope, object) {
        Some(access) => {
            service_for_locator_with_handle_access(scope, &state.locator, &access).ok()?;
            access.storage_key().to_owned()
        }
        None => {
            service_for_locator(scope, &state.locator).ok()?;
            current_storage_bucket_storage_key(scope)?
        }
    };
    if authorized_storage_key != state.locator.storage_key() {
        return None;
    }
    Some(FileSystemHandleDurablePayload {
        bucket_id: state.locator.bucket_id().map(StorageBucketId::get),
        path: path.components().to_vec(),
        kind: state.kind,
    })
}

pub(crate) fn build_file_system_handle_from_durable_payload<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    payload: &FileSystemHandleDurablePayload,
) -> Option<v8::Local<'s, v8::Object>> {
    let storage_key = current_storage_bucket_storage_key(scope)?;
    let locator = match payload.bucket_id {
        Some(bucket_id) => {
            StorageBucketLocator::named(storage_key, StorageBucketId::new(bucket_id)?)
        }
        None => StorageBucketLocator::default_bucket(storage_key),
    };
    let path = OpfsPath::from_components(payload.path.clone()).ok()?;
    // Chromium can materialize an IndexedDB handle wrapper before an async
    // bucket lookup reports that its persistent bucket was deleted. Keep the
    // old locator on the wrapper; every observable operation rechecks bucket
    // liveness and therefore cannot bind it to a same-name replacement.
    let handle_access = current_handle_access_context(scope, locator.storage_key());
    build_handle_object(scope, &locator, &path, payload.kind, handle_access)
}

fn handle_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<u32> {
    let value =
        get_private_value(scope, object, FILE_SYSTEM_HANDLE_ID_SLOT)?.number_value(scope)?;
    (value.is_finite() && value.fract() == 0.0 && value >= 1.0 && value <= u32::MAX as f64)
        .then_some(value as u32)
}

fn handle_path_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<OpfsHandlePathState> {
    let handle_id = handle_id(scope, object)?;
    current_opfs_handle_registry(scope)?.path_state(handle_id)
}

fn handle_access<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> OpfsHandleAccess {
    let handle_id = handle_id(scope, object)?;
    current_opfs_handle_registry(scope)?.handle_access(handle_id)
}

fn derived_handle_access(
    scope: &mut v8::PinScope<'_, '_>,
    access_id: Option<u32>,
) -> Result<OpfsHandleAccess, HandleAccessError> {
    let Some(access_id) = access_id else {
        return Ok(None);
    };
    current_opfs_handle_registry(scope)
        .and_then(|registry| registry.derived_access(access_id))
        .map(Some)
        .ok_or(HandleAccessError::InvalidState)
}

fn service_for_derived_handle_access(
    scope: &mut v8::PinScope<'_, '_>,
    locator: &StorageBucketLocator,
    access_id: Option<u32>,
) -> Result<(SharedStorageService, OpfsBucketKey, u64, OpfsHandleAccess), HandleAccessError> {
    let handle_access = derived_handle_access(scope, access_id)?;
    let (service, key, quota) = match handle_access.as_ref() {
        Some(access) => service_for_locator_with_handle_access(scope, locator, access)?,
        None => service_for_locator(scope, locator)?,
    };
    Ok((service, key, quota, handle_access))
}

fn service_for_handle_with_quota<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    state: &FileSystemHandleState,
) -> Result<
    (
        SharedStorageService,
        OpfsBucketKey,
        OpfsHandlePathState,
        u64,
        OpfsHandleAccess,
    ),
    HandleAccessError,
> {
    let handle_access = handle_access(scope, object);
    let (service, key, quota) = match handle_access.as_ref() {
        Some(access) => service_for_locator_with_handle_access(scope, &state.locator, access)?,
        None => service_for_locator(scope, &state.locator)?,
    };
    let path = handle_path_state(scope, object).ok_or(HandleAccessError::InvalidState)?;
    Ok((service, key, path, quota, handle_access))
}

fn service_for_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    state: &FileSystemHandleState,
) -> Result<
    (
        SharedStorageService,
        OpfsBucketKey,
        OpfsHandlePathState,
        OpfsHandleAccess,
    ),
    HandleAccessError,
> {
    let (service, key, path, _, handle_access) =
        service_for_handle_with_quota(scope, object, state)?;
    Ok((service, key, path, handle_access))
}

fn handle_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<FileSystemHandleState> {
    let branded = web_api_interfaces::FileSystemHandle::is_instance(scope, object);
    if !branded {
        return None;
    }
    let json = get_private_value(scope, object, FILE_SYSTEM_HANDLE_STATE_SLOT)?
        .to_string(scope)?
        .to_rust_string_lossy(scope);
    serde_json::from_str(&json).ok()
}

fn file_system_file_snapshot_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<FileSystemFileSnapshotState> {
    let json = get_private_value(scope, object, FILE_SYSTEM_FILE_SNAPSHOT_STATE_SLOT)?
        .to_string(scope)?
        .to_rust_string_lossy(scope);
    serde_json::from_str(&json).ok()
}

fn attach_file_system_file_snapshot_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    state: &FileSystemFileSnapshotState,
) -> Option<()> {
    let state_json = serde_json::to_string(state).ok()?;
    let state_json = v8_string(scope, &state_json)?;
    set_private_value(
        scope,
        object,
        FILE_SYSTEM_FILE_SNAPSHOT_STATE_SLOT,
        state_json.into(),
    );
    Some(())
}

fn service_for_state_with_handle_access(
    scope: &mut v8::PinScope<'_, '_>,
    state: &FileSystemHandleState,
    handle_access: Option<&OpfsHandleAccessContext>,
) -> Result<(SharedStorageService, OpfsBucketKey, OpfsPath), HandleAccessError> {
    let (service, key, _) = match handle_access {
        Some(access) => service_for_locator_with_handle_access(scope, &state.locator, access)?,
        None => service_for_locator(scope, &state.locator)?,
    };
    let path = state.opfs_path().map_err(HandleAccessError::Backend)?;
    Ok((service, key, path))
}

fn service_for_file_snapshot_state(
    scope: &mut v8::PinScope<'_, '_>,
    state: &FileSystemFileSnapshotState,
) -> Result<(SharedStorageService, OpfsBucketKey, OpfsPath), HandleAccessError> {
    // Snapshot state is a private, trusted attachment. Unlike a handle, a
    // structured-cloned File is data and may cross origins. Validation only
    // checks its original backing identity; it does not expose namespace data
    // or create a handle in the receiving realm.
    let (service, live) = with_storage_bucket_store_entry(scope, |store| {
        (
            store.storage_service(),
            store.bucket_locator_is_live(&state.locator),
        )
    })
    .ok_or(HandleAccessError::InvalidState)?;
    if !live {
        return Err(HandleAccessError::Stale);
    }
    let key =
        StorageService::opfs_bucket_key(&state.locator).map_err(HandleAccessError::Backend)?;
    let path = state.opfs_path().map_err(HandleAccessError::Backend)?;
    Ok((service, key, path))
}

fn service_for_locator(
    scope: &mut v8::PinScope<'_, '_>,
    locator: &StorageBucketLocator,
) -> Result<(SharedStorageService, OpfsBucketKey, u64), HandleAccessError> {
    let current_storage_key =
        current_storage_bucket_storage_key(scope).ok_or(HandleAccessError::InvalidState)?;
    service_for_locator_with_storage_key(scope, locator, &current_storage_key)
}

fn current_handle_access_context(
    scope: &mut v8::PinScope<'_, '_>,
    storage_key: &str,
) -> Option<OpfsHandleAccessContext> {
    let host_ptr = context_host_ptr_from_global_bridge(scope)?;
    // SAFETY: handle construction runs synchronously in the current live V8
    // context and stores only a copyable execution-context identity.
    let identity =
        unsafe { &*host_ptr }.current_runtime_window_execution_context_identity(scope)?;
    Some(OpfsHandleAccessContext::window(
        identity,
        storage_key.to_owned(),
    ))
}

fn current_clone_access_context(
    scope: &mut v8::PinScope<'_, '_>,
    storage_key: &str,
) -> Option<OpfsHandleAccessContext> {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        // SAFETY: clone deserialization runs synchronously in the receiving
        // live V8 context and stores only its execution-context identity.
        let identity =
            unsafe { &*host_ptr }.current_runtime_window_execution_context_identity(scope)?;
        return Some(OpfsHandleAccessContext::window(
            identity,
            storage_key.to_owned(),
        ));
    }
    crate::worker::worker_storage_key(scope)?;
    Some(OpfsHandleAccessContext::worker(storage_key.to_owned()))
}

fn serialized_storage_key_origin(storage_key: &str) -> Option<String> {
    moli_storage_key::deserialize_serialized_storage_key(storage_key)
        .map(|key| key.origin().to_owned())
}

fn handle_source_origin(
    scope: &mut v8::PinScope<'_, '_>,
    handle_access: Option<&OpfsHandleAccessContext>,
) -> Option<String> {
    if let Some(identity) = handle_access.and_then(OpfsHandleAccessContext::window_identity) {
        let host_ptr = context_host_ptr_from_global_bridge(scope)?;
        // SAFETY: the context-owned handle registry keeps the exact live
        // wrapper realm identity. Do not use the ambient active child here:
        // a prior cross-realm message may leave a different child selected
        // while the sender serializes its next handle.
        let host = unsafe { &mut *host_ptr };
        let source_storage_key = host
            .storage_context_for_window_execution_context_identity(identity)?
            .storage_key()
            .serialized_storage_key();
        return serialized_storage_key_origin(&source_storage_key);
    }
    if let Some(access) = handle_access {
        return serialized_storage_key_origin(access.storage_key());
    }
    let source_storage_key = current_storage_bucket_storage_key(scope)?;
    serialized_storage_key_origin(&source_storage_key)
}

fn service_for_locator_with_handle_access(
    scope: &mut v8::PinScope<'_, '_>,
    locator: &StorageBucketLocator,
    access: &OpfsHandleAccessContext,
) -> Result<(SharedStorageService, OpfsBucketKey, u64), HandleAccessError> {
    ensure_handle_access_is_current(scope, access)?;
    service_for_locator_with_storage_key(scope, locator, access.storage_key())
}

fn ensure_handle_access_is_current(
    scope: &mut v8::PinScope<'_, '_>,
    access: &OpfsHandleAccessContext,
) -> Result<(), HandleAccessError> {
    match (
        context_host_ptr_from_global_bridge(scope),
        access.window_identity(),
    ) {
        (Some(host_ptr), Some(identity)) => {
            let host = unsafe { &mut *host_ptr };
            if !host.window_execution_context_identity_is_current(identity) {
                return Err(HandleAccessError::InvalidState);
            }
        }
        (None, None) if crate::worker::worker_storage_key(scope).is_some() => {}
        _ => return Err(HandleAccessError::InvalidState),
    }
    Ok(())
}

fn service_for_locator_with_storage_key(
    scope: &mut v8::PinScope<'_, '_>,
    locator: &StorageBucketLocator,
    current_storage_key: &str,
) -> Result<(SharedStorageService, OpfsBucketKey, u64), HandleAccessError> {
    if current_storage_key != locator.storage_key() {
        return Err(HandleAccessError::Security);
    }
    let (service, live, quota) = with_storage_bucket_store_entry(scope, |store| {
        (
            store.storage_service(),
            store.bucket_locator_is_live(locator),
            store.opfs_quota_for_locator(locator),
        )
    })
    .ok_or(HandleAccessError::InvalidState)?;
    if !live {
        return Err(HandleAccessError::Stale);
    }
    let quota = quota.ok_or(HandleAccessError::Stale)?;
    let key = StorageService::opfs_bucket_key(locator).map_err(HandleAccessError::Backend)?;
    Ok((service, key, quota))
}

