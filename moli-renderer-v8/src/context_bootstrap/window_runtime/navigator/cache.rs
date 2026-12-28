fn storage_bucket_cache_match_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_cache_resolver(scope, &args, &mut rv, "match") else {
        return;
    };
    let request = match cache_request_info_argument(scope, &args, 0) {
        Ok(Some(request)) => request,
        Ok(None) => {
            reject_type_error(scope, resolver, "Cache.match requires a request key.");
            return;
        }
        Err(error) => {
            reject_type_error(scope, resolver, &error.to_string());
            return;
        }
    };
    let Some(options) = cache_query_options(scope, &args, 1) else {
        reject_type_error(scope, resolver, "Cache.match options are invalid.");
        return;
    };
    let query = storage_bucket_cache_query(request, &options);
    let Some(handle) = storage_bucket_cache_live_handle(scope, args.this(), resolver, "match")
    else {
        return;
    };
    let matched = with_storage_bucket_store_entry(scope, |store| {
        store
            .match_cache_entries_for_handle_and_identity(
                &handle.bucket.identity,
                &handle.cache_name,
                handle.cache_id,
                &query,
            )
            .map(|matches| matches.into_iter().next().map(|entry| entry.response))
    });
    match matched {
        Some(Some(Some(response))) => {
            let Some(response) = build_storage_bucket_cached_response_object(scope, response)
            else {
                reject_type_error(scope, resolver, "Cache.match failed to build a Response.");
                return;
            };
            let _ = resolver.resolve(scope, response.into());
        }
        Some(Some(None)) => {
            let _ = resolver.resolve(scope, v8::undefined(scope).into());
        }
        Some(None) => reject_storage_bucket_unknown_error(scope, resolver, "cache.match"),
        None => reject_type_error(
            scope,
            resolver,
            "Cache.match storage bucket store is unavailable.",
        ),
    }
}

fn storage_bucket_cache_match_all_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_cache_resolver(scope, &args, &mut rv, "matchAll") else {
        return;
    };
    let request = match cache_request_info_argument(scope, &args, 0) {
        Ok(request) => request,
        Err(error) => {
            reject_type_error(scope, resolver, &error.to_string());
            return;
        }
    };
    let Some(options) = cache_query_options(scope, &args, 1) else {
        reject_type_error(scope, resolver, "Cache.matchAll options are invalid.");
        return;
    };
    let query = request.map(|request| storage_bucket_cache_query(request, &options));
    let Some(handle) = storage_bucket_cache_live_handle(scope, args.this(), resolver, "matchAll")
    else {
        return;
    };
    let matched = with_storage_bucket_store_entry(scope, |store| match query.as_ref() {
        Some(query) => store.match_cache_entries_for_handle_and_identity(
            &handle.bucket.identity,
            &handle.cache_name,
            handle.cache_id,
            query,
        ),
        None => store.cache_entries_for_handle_and_identity(
            &handle.bucket.identity,
            &handle.cache_name,
            handle.cache_id,
        ),
    });
    match matched {
        Some(Some(matches)) => {
            let responses = v8::Array::new(scope, matches.len() as i32);
            for (index, matched) in matches.into_iter().enumerate() {
                let Some(response) =
                    build_storage_bucket_cached_response_object(scope, matched.response)
                else {
                    reject_type_error(
                        scope,
                        resolver,
                        "Cache.matchAll failed to build a Response.",
                    );
                    return;
                };
                if responses.set_index(scope, index as u32, response.into()) != Some(true) {
                    reject_type_error(
                        scope,
                        resolver,
                        "Cache.matchAll failed to build its result.",
                    );
                    return;
                }
            }
            let _ = resolver.resolve(scope, responses.into());
        }
        Some(None) => reject_storage_bucket_unknown_error(scope, resolver, "cache.matchAll"),
        None => reject_type_error(
            scope,
            resolver,
            "Cache.matchAll storage bucket store is unavailable.",
        ),
    }
}

fn storage_bucket_cache_keys_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_cache_resolver(scope, &args, &mut rv, "keys") else {
        return;
    };
    let request = match cache_request_info_argument(scope, &args, 0) {
        Ok(request) => request,
        Err(error) => {
            reject_type_error(scope, resolver, &error.to_string());
            return;
        }
    };
    let Some(options) = cache_query_options(scope, &args, 1) else {
        reject_type_error(scope, resolver, "Cache.keys options are invalid.");
        return;
    };
    let query = request.map(|request| storage_bucket_cache_query(request, &options));
    let Some(handle) = storage_bucket_cache_live_handle(scope, args.this(), resolver, "keys")
    else {
        return;
    };
    let entries = with_storage_bucket_store_entry(scope, |store| match query.as_ref() {
        Some(query) => store.match_cache_entries_for_handle_and_identity(
            &handle.bucket.identity,
            &handle.cache_name,
            handle.cache_id,
            query,
        ),
        None => store.cache_entries_for_handle_and_identity(
            &handle.bucket.identity,
            &handle.cache_name,
            handle.cache_id,
        ),
    });
    match entries {
        Some(Some(entries)) => {
            let Some(requests) = cache_entries_to_request_array(scope, &entries) else {
                reject_type_error(scope, resolver, "Cache.keys failed to build a Request.");
                return;
            };
            let _ = resolver.resolve(scope, requests.into());
        }
        Some(None) => reject_storage_bucket_unknown_error(scope, resolver, "cache.keys"),
        None => reject_type_error(
            scope,
            resolver,
            "Cache.keys storage bucket store is unavailable.",
        ),
    }
}

fn storage_bucket_cache_delete_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_cache_resolver(scope, &args, &mut rv, "delete") else {
        return;
    };
    let request = match cache_request_info_argument(scope, &args, 0) {
        Ok(Some(request)) => request,
        Ok(None) => {
            reject_type_error(scope, resolver, "Cache.delete requires a request key.");
            return;
        }
        Err(error) => {
            reject_type_error(scope, resolver, &error.to_string());
            return;
        }
    };
    let Some(options) = cache_query_options(scope, &args, 1) else {
        reject_type_error(scope, resolver, "Cache.delete options are invalid.");
        return;
    };
    let query = storage_bucket_cache_query(request, &options);
    let Some(handle) = storage_bucket_cache_live_handle(scope, args.this(), resolver, "delete")
    else {
        return;
    };
    let deleted = with_storage_bucket_store_entry(scope, |store| {
        store.delete_cache_entries_for_handle_and_identity(
            &handle.bucket.identity,
            &handle.cache_name,
            handle.cache_id,
            &query,
        )
    });
    match deleted {
        Some(Ok(Some(deleted))) => {
            let _ = resolver.resolve(scope, v8::Boolean::new(scope, deleted).into());
        }
        Some(Ok(None)) => reject_storage_bucket_unknown_error(scope, resolver, "cache.delete"),
        Some(Err(error)) => reject_type_error(scope, resolver, &error.to_string()),
        None => reject_type_error(
            scope,
            resolver,
            "Cache.delete storage bucket store is unavailable.",
        ),
    }
}

#[cfg_attr(not(any(test, feature = "test-support")), allow(dead_code))]
pub(in crate::context_bootstrap) fn storage_bucket_durability_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_resolver(scope, &args, &mut rv, "durability") else {
        return;
    };
    let Some(handle) = storage_bucket_live_handle(
        scope,
        args.this(),
        resolver,
        "durability",
        StorageBucketStaleError::Unknown,
    ) else {
        return;
    };
    let durability = with_storage_bucket_store_entry(scope, |store| {
        store.bucket_durability_for_identity(&handle.identity)
    });
    let value = match durability {
        Some(Some(durability)) => v8str(scope, durability.as_str()).into(),
        Some(None) => {
            reject_storage_bucket_unknown_error(scope, resolver, "durability");
            return;
        }
        None => {
            reject_type_error(
                scope,
                resolver,
                "StorageBucket.durability storage bucket store is unavailable.",
            );
            return;
        }
    };
    let _ = resolver.resolve(scope, value);
}

pub(in crate::context_bootstrap) fn storage_bucket_set_expires_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_resolver(scope, &args, &mut rv, "setExpires") else {
        return;
    };
    let expires_arg = args.get(0);
    let expires = if expires_arg.is_null() {
        None
    } else {
        let expires = expires_arg.number_value(scope).unwrap_or(f64::NAN);
        if !expires.is_finite() {
            reject_type_error(
                scope,
                resolver,
                "StorageBucket.setExpires requires a finite timestamp.",
            );
            return;
        }
        Some(expires)
    };
    let Some(handle) = storage_bucket_live_handle(
        scope,
        args.this(),
        resolver,
        "setExpires",
        StorageBucketStaleError::Unknown,
    ) else {
        return;
    };
    let result = with_storage_bucket_store_entry(scope, |store| {
        store.set_bucket_expires_for_identity(&handle.identity, expires)
    });
    match result {
        Some(Ok(true)) => {}
        Some(Ok(false)) => {
            reject_storage_bucket_unknown_error(scope, resolver, "setExpires");
            return;
        }
        Some(Err(error)) => {
            reject_type_error(scope, resolver, &error.to_string());
            return;
        }
        None => {
            reject_type_error(
                scope,
                resolver,
                "StorageBucket.setExpires storage bucket store is unavailable.",
            );
            return;
        }
    }
    let _ = resolver.resolve(scope, v8::undefined(scope).into());
}

pub(in crate::context_bootstrap) fn storage_bucket_expires_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_resolver(scope, &args, &mut rv, "expires") else {
        return;
    };
    let Some(handle) = storage_bucket_live_handle(
        scope,
        args.this(),
        resolver,
        "expires",
        StorageBucketStaleError::Unknown,
    ) else {
        return;
    };
    let expires = with_storage_bucket_store_entry(scope, |store| {
        store.bucket_expires_for_identity(&handle.identity)
    });
    let value = match expires {
        Some(Some(expires)) => expires
            .map(|expires| v8::Number::new(scope, expires).into())
            .unwrap_or_else(|| v8::null(scope).into()),
        Some(None) => {
            reject_storage_bucket_unknown_error(scope, resolver, "expires");
            return;
        }
        None => {
            reject_type_error(
                scope,
                resolver,
                "StorageBucket.expires storage bucket store is unavailable.",
            );
            return;
        }
    };
    let _ = resolver.resolve(scope, value);
}

pub(in crate::context_bootstrap) fn storage_bucket_get_directory_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_resolver(scope, &args, &mut rv, "getDirectory") else {
        return;
    };
    let Some(handle) = storage_bucket_live_handle(
        scope,
        args.this(),
        resolver,
        "getDirectory",
        StorageBucketStaleError::InvalidState,
    ) else {
        return;
    };
    let locator = with_storage_bucket_store_entry(scope, |store| {
        store.bucket_locator_for_identity(&handle.identity)
    })
    .flatten();
    let Some(locator) = locator else {
        reject_storage_bucket_unknown_error(scope, resolver, "getDirectory");
        return;
    };
    super::super::opfs::resolve_opfs_root(scope, resolver, locator);
}

fn storage_bucket_resolver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    method: &'static str,
) -> Option<v8::Local<'s, v8::PromiseResolver>> {
    let resolver = branded_promise_resolver(scope, args, rv, "StorageBucket", method)?;
    if !storage_bucket_receiver_execution_context_is_live(scope, args.this()) {
        reject_storage_bucket_invalid_state(scope, resolver, method);
        return None;
    }
    Some(resolver)
}

fn storage_bucket_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::StorageBucket::is_instance(scope, receiver)
}

fn build_storage_bucket_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    identity: StorageBucketIdentity,
) -> v8::Local<'s, v8::Object> {
    let bucket = StorageBucketObjectDeclaration::new()
        .bind(scope)
        .expect("StorageBucket declaration should bind");
    let handle = StorageBucketHandle {
        indexed_db_storage_key: identity.indexed_db_storage_key(),
        identity,
    };
    set_storage_bucket_handle_slots(scope, bucket, &handle);
    bucket
}

fn build_storage_bucket_cache_storage_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    handle: &StorageBucketHandle,
) -> v8::Local<'s, v8::Object> {
    let prototype =
        crate::context_bootstrap::ensure_intrinsic_interface_prototype(scope, "CacheStorage")
            .expect("CacheStorage intrinsic prototype should be available");
    let object = StorageBucketCacheStorageObjectDeclaration::new(prototype)
        .bind(scope)
        .expect("CacheStorage declaration should bind");
    set_storage_bucket_handle_slots(scope, object, handle);
    object
}

fn build_storage_bucket_cache_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    bucket: &StorageBucketHandle,
    cache_name: &str,
    cache_id: StorageBucketCacheId,
) -> v8::Local<'s, v8::Object> {
    let prototype = crate::context_bootstrap::ensure_intrinsic_interface_prototype(scope, "Cache")
        .expect("Cache intrinsic prototype should be available");
    let object = StorageBucketCacheObjectDeclaration::new(
        prototype,
        cache_name.to_owned(),
        cache_id.get().to_string(),
    )
    .bind(scope)
    .expect("Cache declaration should bind");
    set_storage_bucket_handle_slots(scope, object, bucket);
    if let Some(store) = current_storage_bucket_store(scope) {
        let identity = bucket.identity.clone();
        crate::v8_finalizer::track_context_owned_v8_finalizer(scope, object, move || {
            store
                .lock()
                .release_cache_handle_for_identity(&identity, cache_id);
        });
    }
    object
}

fn set_storage_bucket_handle_slots<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    handle: &StorageBucketHandle,
) {
    let origin =
        v8_string(scope, handle.identity.storage_key()).unwrap_or_else(|| v8str(scope, ""));
    set_private_value(scope, object, STORAGE_BUCKET_ORIGIN_SLOT, origin.into());
    let storage_key =
        v8_string(scope, &handle.indexed_db_storage_key).unwrap_or_else(|| v8str(scope, ""));
    set_private_value(
        scope,
        object,
        STORAGE_BUCKET_STORAGE_KEY_SLOT,
        storage_key.into(),
    );
    let name = v8_string(scope, handle.identity.name()).unwrap_or_else(|| v8str(scope, ""));
    set_private_value(scope, object, STORAGE_BUCKET_NAME_SLOT, name.into());
    let bucket_id = v8_string(scope, &handle.identity.bucket_id().get().to_string())
        .unwrap_or_else(|| v8str(scope, "0"));
    set_private_value(scope, object, STORAGE_BUCKET_ID_SLOT, bucket_id.into());
}

fn storage_bucket_live_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    bucket: v8::Local<'s, v8::Object>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    method: &'static str,
    stale_error: StorageBucketStaleError,
) -> Option<StorageBucketHandle> {
    let Some(handle) = storage_bucket_handle(scope, bucket) else {
        let message = format!("StorageBucket.{method} bucket handle is unavailable.");
        reject_type_error(scope, resolver, &message);
        return None;
    };
    if !storage_bucket_handle_is_current(scope, &handle, resolver, method, stale_error) {
        return None;
    }
    Some(handle)
}

fn storage_bucket_cache_storage_resolver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    method: &'static str,
) -> Option<v8::Local<'s, v8::PromiseResolver>> {
    let resolver = branded_promise_resolver(scope, args, rv, "CacheStorage", method)?;
    if !storage_bucket_receiver_execution_context_is_live(scope, args.this()) {
        reject_storage_bucket_invalid_state(scope, resolver, method);
        return None;
    }
    Some(resolver)
}

fn storage_bucket_cache_resolver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    method: &'static str,
) -> Option<v8::Local<'s, v8::PromiseResolver>> {
    let resolver = branded_promise_resolver(scope, args, rv, "Cache", method)?;
    if !storage_bucket_receiver_execution_context_is_live(scope, args.this()) {
        reject_storage_bucket_invalid_state(scope, resolver, method);
        return None;
    }
    Some(resolver)
}

fn storage_bucket_receiver_execution_context_is_live<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        // Worker StorageBucket objects have no Window execution-context registry.
        return true;
    };
    let Some(relevant_context) = receiver.get_creation_context(scope) else {
        return false;
    };
    // SAFETY: the current V8 context owns a bridge ref for this host pointer.
    let host = unsafe { &*host_ptr };
    host.window_execution_context_identity_for_v8_context(scope, relevant_context)
        .is_some_and(|identity| host.window_execution_context_identity_is_current(identity))
}

fn branded_promise_resolver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
    interface: &'static str,
    method: &'static str,
) -> Option<v8::Local<'s, v8::PromiseResolver>> {
    let resolver = v8::PromiseResolver::new(scope)?;
    rv.set(resolver.get_promise(scope).into());
    if !web_api_interfaces::descriptor(interface)
        .is_some_and(|interface| interface.is_instance(scope, args.this()))
    {
        reject_illegal_invocation(scope, resolver, interface, method);
        return None;
    }
    Some(resolver)
}

fn storage_bucket_cache_storage_live_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    cache_storage: v8::Local<'s, v8::Object>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    method: &'static str,
) -> Option<StorageBucketHandle> {
    let Some(handle) = storage_bucket_handle(scope, cache_storage) else {
        let message = format!("CacheStorage.{method} bucket handle is unavailable.");
        reject_type_error(scope, resolver, &message);
        return None;
    };
    if !storage_bucket_handle_is_current(
        scope,
        &handle,
        resolver,
        method,
        StorageBucketStaleError::Unknown,
    ) {
        return None;
    }
    Some(handle)
}

fn storage_bucket_cache_live_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    cache: v8::Local<'s, v8::Object>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    method: &'static str,
) -> Option<StorageBucketCacheHandle> {
    let Some(bucket) = storage_bucket_handle(scope, cache) else {
        let message = format!("Cache.{method} bucket handle is unavailable.");
        reject_type_error(scope, resolver, &message);
        return None;
    };
    let Some(cache_name) = get_private_value(scope, cache, STORAGE_BUCKET_CACHE_NAME_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
    else {
        let message = format!("Cache.{method} cache name is unavailable.");
        reject_type_error(scope, resolver, &message);
        return None;
    };
    let Some(cache_id) = get_private_value(scope, cache, STORAGE_BUCKET_CACHE_ID_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .and_then(|value| value.parse::<u64>().ok())
        .map(StorageBucketCacheId::from_raw)
    else {
        let message = format!("Cache.{method} cache identity is unavailable.");
        reject_type_error(scope, resolver, &message);
        return None;
    };
    if !storage_bucket_handle_is_current(
        scope,
        &bucket,
        resolver,
        method,
        StorageBucketStaleError::Unknown,
    ) {
        return None;
    }
    Some(StorageBucketCacheHandle {
        bucket,
        cache_name,
        cache_id,
    })
}

