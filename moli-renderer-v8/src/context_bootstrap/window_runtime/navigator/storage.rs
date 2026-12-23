pub(in crate::context_bootstrap) fn navigator_storage_estimate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_manager_promise_resolver(scope, &args, &mut rv, "estimate") else {
        return;
    };
    let Some(context) = storage_manager_context_or_reject(scope, args.this(), resolver, "estimate")
    else {
        return;
    };
    let usage = storage_manager_usage_bytes(scope, &context);
    let estimate = build_storage_estimate_object_with_quota(
        scope,
        usage.total,
        usage.indexed_db,
        usage.cache_storage,
        usage.opfs,
        usage.quota,
    );
    let _ = resolver.resolve(scope, estimate.into());
}

pub(in crate::context_bootstrap) fn navigator_storage_persisted_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_manager_promise_resolver(scope, &args, &mut rv, "persisted")
    else {
        return;
    };
    let Some(_context) =
        storage_manager_context_or_reject(scope, args.this(), resolver, "persisted")
    else {
        return;
    };
    let _ = resolver.resolve(scope, v8::Boolean::new(scope, false).into());
}

pub(in crate::context_bootstrap) fn navigator_storage_persist_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_manager_promise_resolver(scope, &args, &mut rv, "persist") else {
        return;
    };
    let Some(_context) = storage_manager_context_or_reject(scope, args.this(), resolver, "persist")
    else {
        return;
    };
    let _ = resolver.resolve(scope, v8::Boolean::new(scope, false).into());
}

pub(in crate::context_bootstrap) fn navigator_storage_get_directory_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_manager_promise_resolver(scope, &args, &mut rv, "getDirectory")
    else {
        return;
    };
    let Some(context) = storage_manager_owner_context(scope, args.this()) else {
        reject_storage_bucket_invalid_state(scope, resolver, "getDirectory");
        return;
    };
    if moli_storage_key::serialized_storage_key_has_opaque_origin(&context.storage_key) {
        reject_storage_bucket_security_error(scope, resolver, "StorageManager", "getDirectory");
        return;
    }
    let locator = moli_storage_service::StorageBucketLocator::default_bucket(context.storage_key);
    super::super::opfs::resolve_opfs_root(scope, resolver, locator);
}

fn storage_manager_promise_resolver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    method: &'static str,
) -> Option<v8::Local<'s, v8::PromiseResolver>> {
    branded_promise_resolver(scope, args, rv, "StorageManager", method)
}

fn storage_manager_context_or_reject<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    manager: v8::Local<'s, v8::Object>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    method: &'static str,
) -> Option<StorageManagerOwnerContext> {
    let Some(context) = storage_manager_owner_context(scope, manager) else {
        let message = format!("StorageManager.{method} storage context is unavailable.");
        reject_type_error(scope, resolver, &message);
        return None;
    };
    if moli_storage_key::serialized_storage_key_has_opaque_origin(&context.storage_key) {
        let message = format!("StorageManager.{method} is unavailable in opaque origins.");
        reject_type_error(scope, resolver, &message);
        return None;
    }
    Some(context)
}

fn storage_manager_owner_context<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    manager: v8::Local<'s, v8::Object>,
) -> Option<StorageManagerOwnerContext> {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        let context = {
            let host = unsafe { &mut *host_ptr };
            if let Some(handle) = storage_manager_child_handle(scope, manager) {
                host.storage_context_for_child_browsing_context(handle)?
            } else if let Some(popup_id) = storage_manager_popup_id(scope, manager)
                .or_else(|| crate::native_bridge::active_lightweight_popup_id(scope))
            {
                if storage_manager_popup_id(scope, manager).is_some()
                    && !host.lightweight_popup_is_open(popup_id)
                {
                    return None;
                }
                let storage_context = host.storage_context_for_lightweight_popup(popup_id)?;
                return Some(StorageManagerOwnerContext {
                    storage_key: storage_context.storage_key().serialized_storage_key(),
                    area_key: Some(storage_context.web_storage_area_key().to_owned()),
                    host_ptr: Some(host_ptr),
                    popup_id: Some(popup_id),
                });
            } else {
                host.top_document_storage_context()
            }
        };
        return Some(StorageManagerOwnerContext {
            storage_key: context.storage_key().serialized_storage_key(),
            area_key: Some(context.web_storage_area_key().to_owned()),
            host_ptr: Some(host_ptr),
            popup_id: None,
        });
    }
    let storage_key = crate::worker::worker_storage_key(scope)?;
    let storage_key = storage_key.serialized_storage_key();
    Some(StorageManagerOwnerContext {
        storage_key,
        area_key: None,
        host_ptr: None,
        popup_id: None,
    })
}

fn storage_manager_child_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    manager: v8::Local<'s, v8::Object>,
) -> Option<DomHandle> {
    get_private_value(scope, manager, STORAGE_MANAGER_CHILD_HANDLE_SLOT)
        .and_then(|value| value.number_value(scope))
        .filter(|value| value.is_finite() && *value >= 0.0 && value.fract() == 0.0)
        .map(|value| DomHandle::new(value as usize))
}

fn storage_manager_popup_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    manager: v8::Local<'s, v8::Object>,
) -> Option<u64> {
    private_popup_id(scope, manager, STORAGE_MANAGER_POPUP_ID_SLOT)
}

fn storage_manager_usage_bytes(
    scope: &mut v8::PinScope<'_, '_>,
    context: &StorageManagerOwnerContext,
) -> StorageUsageSnapshot {
    let web_storage_usage = context
        .host_ptr
        .zip(context.area_key.as_deref())
        .map(|(host_ptr, area_key)| {
            let host = unsafe { &*host_ptr };
            let local_usage = {
                let store = host.web_storage_store();
                store.lock().usage_bytes(area_key)
            };
            let session_usage = if let Some(popup_id) = context.popup_id {
                host.lightweight_popup_session_storage_store(popup_id)
                    .map(|store| store.lock().usage_bytes(area_key))
                    .unwrap_or(0)
            } else {
                let store = host.session_storage_store();
                store.lock().usage_bytes(area_key)
            };
            local_usage.saturating_add(session_usage) as u64
        })
        .unwrap_or(0);
    let locator = moli_storage_service::StorageBucketLocator::default_bucket(&context.storage_key);
    let bucket_usage = storage_bucket_quota_owner_for_locator(scope, &locator)
        .and_then(|owner| owner.usage_snapshot().ok());
    let (quota, indexed_db_usage, cache_storage_usage, opfs_usage) = bucket_usage
        .map(|usage| {
            (
                usage.quota,
                usage.indexed_db,
                usage.cache_storage,
                usage.opfs,
            )
        })
        .unwrap_or_else(|| {
            (
                crate::context_bootstrap::DEFAULT_ORIGIN_STORAGE_QUOTA_BYTES,
                indexed_db_usage_bytes_for_storage_key(scope, &context.storage_key),
                0,
                0,
            )
        });
    let total = web_storage_usage.saturating_add(indexed_db_usage).saturating_add(cache_storage_usage).saturating_add(opfs_usage);
    // Chrome 对外只报告“已用量 + 10 GiB”的固定配额，不透露磁盘大小；这里只改报告值，真实写入限制不变。
    // 站点自己给桶设过配额时如实返回；配置 `storage.quota` 可以指定报告值。
    let quota = if quota == crate::context_bootstrap::DEFAULT_ORIGIN_STORAGE_QUOTA_BYTES {
        crate::fingerprint_profile::profile(scope).and_then(|profile| profile.section("storage")?.get("quota")?.as_u64()).unwrap_or_else(|| total.saturating_add(10 * 1024 * 1024 * 1024))
    } else { quota };
    StorageUsageSnapshot {
        total,
        quota,
        indexed_db: indexed_db_usage,
        cache_storage: cache_storage_usage,
        opfs: opfs_usage,
    }
}

pub(in crate::context_bootstrap) fn storage_bucket_manager_open_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_manager_resolver(scope, &args, &mut rv, "open") else {
        return;
    };
    let Some(name) = required_dom_string_argument(scope, &args, 0, "open", "StorageBucketManager")
    else {
        reject_type_error(
            scope,
            resolver,
            "StorageBucketManager.open requires a bucket name.",
        );
        return;
    };
    if !valid_storage_bucket_name(&name) {
        let message = format!("The bucket name '{name}' is not a valid name.");
        reject_type_error(scope, resolver, &message);
        return;
    }
    let Some(options) = storage_bucket_open_options(scope, &args, resolver) else {
        return;
    };
    let now_ms = storage_bucket_now_ms();
    if options.expires.is_some_and(|expires| expires <= now_ms) {
        reject_type_error(
            scope,
            resolver,
            "StorageBucketManager.open options.expires must be in the future.",
        );
        return;
    }
    let Some(storage_key) =
        storage_bucket_manager_storage_key_or_reject(scope, args.this(), resolver, "open")
    else {
        return;
    };
    let expired = with_storage_bucket_store_entry(scope, |store| {
        store.delete_bucket_if_expired(&storage_key, &name, now_ms)
    });
    match expired {
        Some(Ok(Some(cleanup))) => {
            if let Err(error) = complete_storage_bucket_deletion(scope, &cleanup) {
                reject_type_error(scope, resolver, &error.to_string());
                return;
            }
        }
        Some(Ok(None)) => {}
        Some(Err(error)) => {
            reject_type_error(scope, resolver, &error.to_string());
            return;
        }
        None => {
            reject_type_error(
                scope,
                resolver,
                "StorageBucketManager.open storage bucket store is unavailable.",
            );
            return;
        }
    }
    let opened = with_storage_bucket_store_entry(scope, |store| {
        store.open_bucket_with_options(
            &storage_key,
            &name,
            options.expires,
            options.durability,
            options.quota,
            options.persisted,
        )
    });
    let identity = match opened {
        Some(Ok(opened)) => opened,
        Some(Err(error)) => {
            reject_type_error(scope, resolver, &error.to_string());
            return;
        }
        None => {
            reject_type_error(
                scope,
                resolver,
                "StorageBucketManager.open storage bucket store is unavailable.",
            );
            return;
        }
    };
    let bucket = build_storage_bucket_object(scope, identity);
    let _ = resolver.resolve(scope, bucket.into());
}

pub(in crate::context_bootstrap) fn storage_bucket_manager_keys_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_manager_resolver(scope, &args, &mut rv, "keys") else {
        return;
    };
    let Some(storage_key) =
        storage_bucket_manager_storage_key_or_reject(scope, args.this(), resolver, "keys")
    else {
        return;
    };
    let expired = with_storage_bucket_store_entry(scope, |store| {
        store.delete_expired_buckets(&storage_key, storage_bucket_now_ms())
    });
    match expired {
        Some(Ok(expired)) => {
            for cleanup in expired {
                if let Err(error) = complete_storage_bucket_deletion(scope, &cleanup) {
                    reject_type_error(scope, resolver, &error.to_string());
                    return;
                }
            }
        }
        Some(Err(error)) => {
            reject_type_error(scope, resolver, &error.to_string());
            return;
        }
        None => {
            reject_type_error(
                scope,
                resolver,
                "StorageBucketManager.keys storage bucket store is unavailable.",
            );
            return;
        }
    }
    let Some(names) = with_storage_bucket_store_entry(scope, |store| store.keys(&storage_key))
    else {
        reject_type_error(
            scope,
            resolver,
            "StorageBucketManager.keys storage bucket store is unavailable.",
        );
        return;
    };
    let array = strings_to_array(scope, &names);
    let _ = resolver.resolve(scope, array.into());
}

pub(in crate::context_bootstrap) fn storage_bucket_manager_delete_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_manager_resolver(scope, &args, &mut rv, "delete") else {
        return;
    };
    let Some(name) =
        required_dom_string_argument(scope, &args, 0, "delete", "StorageBucketManager")
    else {
        reject_type_error(
            scope,
            resolver,
            "StorageBucketManager.delete requires a bucket name.",
        );
        return;
    };
    if !valid_storage_bucket_name(&name) {
        let message = format!("The bucket name '{name}' is not a valid name.");
        reject_type_error(scope, resolver, &message);
        return;
    }
    let Some(storage_key) =
        storage_bucket_manager_storage_key_or_reject(scope, args.this(), resolver, "delete")
    else {
        return;
    };
    let deleted =
        with_storage_bucket_store_entry(scope, |store| store.delete_bucket(&storage_key, &name));
    let cleanup = match deleted {
        Some(Ok(cleanup)) => cleanup,
        Some(Err(error)) => {
            reject_type_error(scope, resolver, &error.to_string());
            return;
        }
        None => {
            reject_type_error(
                scope,
                resolver,
                "StorageBucketManager.delete storage bucket store is unavailable.",
            );
            return;
        }
    };
    if let Some(cleanup) = cleanup
        && let Err(error) = complete_storage_bucket_deletion(scope, &cleanup)
    {
        reject_type_error(scope, resolver, &error.to_string());
        return;
    }
    let _ = resolver.resolve(scope, v8::undefined(scope).into());
}

fn storage_bucket_manager_resolver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    method: &'static str,
) -> Option<v8::Local<'s, v8::PromiseResolver>> {
    let resolver = branded_promise_resolver(scope, args, rv, "StorageBucketManager", method)?;
    if !storage_bucket_manager_owner_is_live(scope, args.this()) {
        reject_illegal_invocation(scope, resolver, "StorageBucketManager", method);
        return None;
    }
    Some(resolver)
}

fn storage_bucket_manager_storage_key_or_reject<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    manager: v8::Local<'s, v8::Object>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    method: &'static str,
) -> Option<String> {
    let storage_key = storage_bucket_manager_storage_key(scope, manager);
    let Some(storage_key) = storage_key else {
        reject_type_error(
            scope,
            resolver,
            "StorageBucketManager storage bucket storage key is unavailable.",
        );
        return None;
    };
    if !storage_bucket_origin_allows_storage(&storage_key) {
        reject_storage_bucket_security_error(scope, resolver, "StorageBucketManager", method);
        return None;
    }
    Some(storage_key)
}

fn storage_bucket_manager_storage_key<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    manager: v8::Local<'s, v8::Object>,
) -> Option<String> {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        let host = unsafe { &mut *host_ptr };
        let context = if let Some(handle) = storage_bucket_manager_child_handle(scope, manager) {
            host.storage_context_for_child_browsing_context(handle)?
        } else if let Some(popup_id) = storage_bucket_manager_popup_id(scope, manager)
            .or_else(|| crate::native_bridge::active_lightweight_popup_id(scope))
        {
            host.storage_context_for_lightweight_popup(popup_id)?
        } else {
            host.top_document_storage_context()
        };
        return Some(context.storage_key().serialized_storage_key());
    }
    current_storage_bucket_storage_key(scope)
}

fn storage_bucket_manager_owner_is_live<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    manager: v8::Local<'s, v8::Object>,
) -> bool {
    if let Some(popup_id) = storage_bucket_manager_popup_id(scope, manager) {
        return context_host_ptr_from_global_bridge(scope).is_some_and(|host_ptr| {
            // SAFETY: the current V8 context owns a bridge ref for this host pointer.
            // Lightweight popups still share the opener's concrete realm, so
            // their explicit popup owner remains authoritative until P2 gives
            // them an independent execution context.
            unsafe { (&*host_ptr).lightweight_popup_is_open(popup_id) }
        });
    }
    if !storage_bucket_receiver_execution_context_is_live(scope, manager) {
        return false;
    }
    if let Some(handle) = storage_bucket_manager_child_handle(scope, manager) {
        return context_host_ptr_from_global_bridge(scope).is_some_and(|host_ptr| {
            // SAFETY: context_host_ptr_from_global_bridge returns the live
            // JsContextHost pointer owned by the current V8 context.
            unsafe { (&*host_ptr).child_browsing_context_is_live(handle) }
        });
    }
    true
}

fn storage_bucket_manager_child_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    manager: v8::Local<'s, v8::Object>,
) -> Option<DomHandle> {
    get_private_value(scope, manager, STORAGE_BUCKET_MANAGER_CHILD_HANDLE_SLOT)
        .and_then(|value| value.number_value(scope))
        .filter(|value| value.is_finite() && *value >= 0.0 && value.fract() == 0.0)
        .map(|value| DomHandle::new(value as usize))
}

fn storage_bucket_manager_popup_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    manager: v8::Local<'s, v8::Object>,
) -> Option<u64> {
    private_popup_id(scope, manager, STORAGE_BUCKET_MANAGER_POPUP_ID_SLOT)
}

fn private_popup_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &str,
) -> Option<u64> {
    get_private_value(scope, object, slot)
        .and_then(|value| v8::Local::<v8::BigInt>::try_from(value).ok())
        .and_then(|value| {
            let (popup_id, lossless) = value.u64_value();
            (lossless && popup_id != 0).then_some(popup_id)
        })
}

pub(in crate::context_bootstrap) fn storage_bucket_name_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !storage_bucket_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let value = get_private_value(scope, args.this(), STORAGE_BUCKET_NAME_SLOT)
        .unwrap_or_else(|| v8str(scope, "").into());
    rv.set(value);
}

pub(in crate::context_bootstrap) fn storage_bucket_indexed_db_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !storage_bucket_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(handle) = storage_bucket_handle(scope, args.this()) else {
        rv.set_undefined();
        return;
    };
    let value = scoped_storage_bucket_indexed_db_factory(scope, &handle.identity)
        .map(Into::into)
        .unwrap_or_else(|| v8::undefined(scope).into());
    rv.set(value);
}

pub(in crate::context_bootstrap) fn storage_bucket_caches_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !storage_bucket_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if let Some(value) = get_private_value(scope, args.this(), STORAGE_BUCKET_CACHES_OBJECT_SLOT) {
        rv.set(value);
        return;
    }
    let Some(handle) = storage_bucket_handle(scope, args.this()) else {
        rv.set_undefined();
        return;
    };
    let cache_storage = build_storage_bucket_cache_storage_object(scope, &handle);
    set_private_value(
        scope,
        args.this(),
        STORAGE_BUCKET_CACHES_OBJECT_SLOT,
        cache_storage.into(),
    );
    rv.set(cache_storage.into());
}

pub(in crate::context_bootstrap) fn global_caches_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let global = scope.get_current_context().global(scope);
    if !args.this().strict_equals(global.into()) && !crate::context_bootstrap::window_receiver::is_window_receiver(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if let Some(value) = get_private_value(scope, args.this(), GLOBAL_CACHE_STORAGE_SLOT) {
        rv.set(value);
        return;
    }
    let Some(storage_key) = current_storage_bucket_storage_key(scope) else {
        rv.set_undefined();
        return;
    };
    if !storage_bucket_origin_allows_storage(&storage_key) {
        rv.set_undefined();
        return;
    }
    let opened = with_storage_bucket_store_entry(scope, |store| {
        store.open_bucket(&storage_key, IMPLICIT_DEFAULT_BUCKET_INTERNAL_NAME)
    });
    let identity = match opened {
        Some(Ok(opened)) => opened,
        Some(Err(_)) | None => {
            rv.set_undefined();
            return;
        }
    };
    let handle = StorageBucketHandle {
        indexed_db_storage_key: identity.indexed_db_storage_key(),
        identity,
    };
    let cache_storage = build_storage_bucket_cache_storage_object(scope, &handle);
    set_private_value(
        scope,
        args.this(),
        GLOBAL_CACHE_STORAGE_SLOT,
        cache_storage.into(),
    );
    rv.set(cache_storage.into());
}

pub(in crate::context_bootstrap) fn storage_bucket_persist_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_resolver(scope, &args, &mut rv, "persist") else {
        return;
    };
    let Some(handle) = storage_bucket_live_handle(
        scope,
        args.this(),
        resolver,
        "persist",
        StorageBucketStaleError::Unknown,
    ) else {
        return;
    };
    let Some(persisted) = storage_bucket_persisted_value(scope, &handle, resolver, "persist")
    else {
        return;
    };
    let _ = resolver.resolve(scope, v8::Boolean::new(scope, persisted).into());
}

pub(in crate::context_bootstrap) fn storage_bucket_persisted_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_resolver(scope, &args, &mut rv, "persisted") else {
        return;
    };
    let Some(handle) = storage_bucket_live_handle(
        scope,
        args.this(),
        resolver,
        "persisted",
        StorageBucketStaleError::Unknown,
    ) else {
        return;
    };
    let Some(persisted) = storage_bucket_persisted_value(scope, &handle, resolver, "persisted")
    else {
        return;
    };
    let _ = resolver.resolve(scope, v8::Boolean::new(scope, persisted).into());
}

fn storage_bucket_persisted_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    handle: &StorageBucketHandle,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    method: &'static str,
) -> Option<bool> {
    let persisted = with_storage_bucket_store_entry(scope, |store| {
        store.bucket_persisted_for_identity(&handle.identity)
    });
    match persisted {
        Some(Some(persisted)) => Some(persisted),
        Some(None) => {
            reject_storage_bucket_unknown_error(scope, resolver, method);
            None
        }
        None => {
            let message = format!("StorageBucket.{method} storage bucket store is unavailable.");
            reject_type_error(scope, resolver, &message);
            None
        }
    }
}

pub(in crate::context_bootstrap) fn storage_bucket_estimate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_resolver(scope, &args, &mut rv, "estimate") else {
        return;
    };
    let Some(handle) = storage_bucket_live_handle(
        scope,
        args.this(),
        resolver,
        "estimate",
        StorageBucketStaleError::Unknown,
    ) else {
        return;
    };
    let indexed_db_usage = storage_bucket_indexed_db_usage_bytes(scope, &handle);
    let cache_storage_usage = storage_bucket_cache_storage_usage_bytes(scope, &handle);
    let opfs_owner = with_storage_bucket_store_entry(scope, |store| {
        (
            store.bucket_locator_for_identity(&handle.identity),
            store.storage_service(),
        )
    });
    let opfs_usage = match opfs_owner {
        Some((Some(locator), storage_service)) => match storage_service.opfs_usage(&locator) {
            Ok(usage) => usage,
            Err(error) => {
                reject_type_error(scope, resolver, &error.to_string());
                return;
            }
        },
        Some((None, _)) => {
            reject_storage_bucket_unknown_error(scope, resolver, "estimate");
            return;
        }
        None => {
            reject_type_error(
                scope,
                resolver,
                "StorageBucket.estimate storage bucket store is unavailable.",
            );
            return;
        }
    };
    let usage = indexed_db_usage
        .saturating_add(cache_storage_usage)
        .saturating_add(opfs_usage);
    let quota = with_storage_bucket_store_entry(scope, |store| {
        store.bucket_quota_for_identity(&handle.identity)
    });
    let quota = match quota {
        Some(Some(quota)) => {
            // 未自定配额的桶与 `navigator.storage.estimate()` 一样只报告“已用量 + 10 GiB”。
            quota.unwrap_or_else(|| usage.saturating_add(10 * 1024 * 1024 * 1024))
        }
        Some(None) => {
            reject_storage_bucket_unknown_error(scope, resolver, "estimate");
            return;
        }
        None => {
            reject_type_error(
                scope,
                resolver,
                "StorageBucket.estimate storage bucket store is unavailable.",
            );
            return;
        }
    };
    let estimate = build_storage_estimate_object_with_quota(
        scope,
        usage,
        indexed_db_usage,
        cache_storage_usage,
        opfs_usage,
        quota,
    );
    let _ = resolver.resolve(scope, estimate.into());
}

