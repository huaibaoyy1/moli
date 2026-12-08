fn storage_bucket_cache_storage_open_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_cache_storage_resolver(scope, &args, &mut rv, "open")
    else {
        return;
    };
    let Some(cache_name) = required_dom_string_argument(scope, &args, 0, "open", "CacheStorage")
    else {
        reject_type_error(scope, resolver, "CacheStorage.open requires a cache name.");
        return;
    };
    let Some(handle) =
        storage_bucket_cache_storage_live_handle(scope, args.this(), resolver, "open")
    else {
        return;
    };
    let opened = with_storage_bucket_store_entry(scope, |store| {
        store.open_cache_handle_for_identity(&handle.identity, &cache_name)
    });
    match opened {
        Some(Ok(Some(cache_id))) => {
            let cache = build_storage_bucket_cache_object(scope, &handle, &cache_name, cache_id);
            let _ = resolver.resolve(scope, cache.into());
        }
        Some(Ok(None)) => reject_storage_bucket_unknown_error(scope, resolver, "caches.open"),
        Some(Err(error)) => {
            reject_type_error(scope, resolver, &error.to_string());
        }
        None => reject_type_error(
            scope,
            resolver,
            "CacheStorage.open storage bucket store is unavailable.",
        ),
    }
}

fn storage_bucket_cache_storage_match_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_cache_storage_resolver(scope, &args, &mut rv, "match")
    else {
        return;
    };
    let request = match cache_request_info_argument(scope, &args, 0) {
        Ok(Some(request)) => request,
        Ok(None) => {
            reject_type_error(
                scope,
                resolver,
                "CacheStorage.match requires a request key.",
            );
            return;
        }
        Err(error) => {
            reject_type_error(scope, resolver, &error.to_string());
            return;
        }
    };
    let Some(options) = cache_query_options(scope, &args, 1) else {
        reject_type_error(scope, resolver, "CacheStorage.match options are invalid.");
        return;
    };
    let query = storage_bucket_cache_query(request, &options);
    let Some(handle) =
        storage_bucket_cache_storage_live_handle(scope, args.this(), resolver, "match")
    else {
        return;
    };
    let matched = with_storage_bucket_store_entry(scope, |store| {
        let cache_names = match options.cache_name.as_ref() {
            Some(cache_name) => vec![cache_name.clone()],
            None => store.cache_names_for_identity(&handle.identity)?,
        };
        for cache_name in cache_names {
            if let Some(response) = store
                .match_cache_entries_for_identity(&handle.identity, &cache_name, &query)?
                .into_iter()
                .next()
                .map(|entry| entry.response)
            {
                return Some(Some(response));
            }
        }
        Some(None)
    });
    match matched {
        Some(Some(Some(response))) => {
            let Some(response) = build_storage_bucket_cached_response_object(scope, response)
            else {
                reject_type_error(
                    scope,
                    resolver,
                    "CacheStorage.match failed to build a Response.",
                );
                return;
            };
            let _ = resolver.resolve(scope, response.into());
        }
        Some(Some(None)) => {
            let _ = resolver.resolve(scope, v8::undefined(scope).into());
        }
        Some(None) => reject_storage_bucket_unknown_error(scope, resolver, "caches.match"),
        None => reject_type_error(
            scope,
            resolver,
            "CacheStorage.match storage bucket store is unavailable.",
        ),
    }
}

fn storage_bucket_cache_storage_has_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_cache_storage_resolver(scope, &args, &mut rv, "has") else {
        return;
    };
    let Some(cache_name) = required_dom_string_argument(scope, &args, 0, "has", "CacheStorage")
    else {
        reject_type_error(scope, resolver, "CacheStorage.has requires a cache name.");
        return;
    };
    let Some(handle) =
        storage_bucket_cache_storage_live_handle(scope, args.this(), resolver, "has")
    else {
        return;
    };
    let names = with_storage_bucket_store_entry(scope, |store| {
        store.cache_names_for_identity(&handle.identity)
    });
    match names {
        Some(Some(names)) => {
            let exists = names.iter().any(|name| name == &cache_name);
            let _ = resolver.resolve(scope, v8::Boolean::new(scope, exists).into());
        }
        Some(None) => reject_storage_bucket_unknown_error(scope, resolver, "caches.has"),
        None => reject_type_error(
            scope,
            resolver,
            "CacheStorage.has storage bucket store is unavailable.",
        ),
    }
}

fn storage_bucket_cache_storage_keys_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_cache_storage_resolver(scope, &args, &mut rv, "keys")
    else {
        return;
    };
    let Some(handle) =
        storage_bucket_cache_storage_live_handle(scope, args.this(), resolver, "keys")
    else {
        return;
    };
    let names = with_storage_bucket_store_entry(scope, |store| {
        store.cache_names_for_identity(&handle.identity)
    });
    match names {
        Some(Some(names)) => {
            let array = strings_to_array(scope, &names);
            let _ = resolver.resolve(scope, array.into());
        }
        Some(None) => reject_storage_bucket_unknown_error(scope, resolver, "caches.keys"),
        None => reject_type_error(
            scope,
            resolver,
            "CacheStorage.keys storage bucket store is unavailable.",
        ),
    }
}

fn storage_bucket_cache_storage_delete_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_cache_storage_resolver(scope, &args, &mut rv, "delete")
    else {
        return;
    };
    let Some(cache_name) = required_dom_string_argument(scope, &args, 0, "delete", "CacheStorage")
    else {
        reject_type_error(
            scope,
            resolver,
            "CacheStorage.delete requires a cache name.",
        );
        return;
    };
    let Some(handle) =
        storage_bucket_cache_storage_live_handle(scope, args.this(), resolver, "delete")
    else {
        return;
    };
    let deleted = with_storage_bucket_store_entry(scope, |store| {
        store.delete_cache_for_identity(&handle.identity, &cache_name)
    });
    match deleted {
        Some(Ok(Some(deleted))) => {
            let _ = resolver.resolve(scope, v8::Boolean::new(scope, deleted).into());
        }
        Some(Ok(None)) => reject_storage_bucket_unknown_error(scope, resolver, "caches.delete"),
        Some(Err(error)) => {
            reject_type_error(scope, resolver, &error.to_string());
        }
        None => reject_type_error(
            scope,
            resolver,
            "CacheStorage.delete storage bucket store is unavailable.",
        ),
    }
}

fn storage_bucket_cache_put_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = storage_bucket_cache_resolver(scope, &args, &mut rv, "put") else {
        return;
    };
    let request = match cache_request_info_argument(scope, &args, 0) {
        Ok(Some(request)) => request,
        Ok(None) => {
            reject_type_error(scope, resolver, "Cache.put requires a request key.");
            return;
        }
        Err(error) => {
            reject_type_error(scope, resolver, &error.to_string());
            return;
        }
    };
    if !request.method.eq_ignore_ascii_case("GET") {
        reject_type_error(scope, resolver, "Cache.put only accepts GET requests.");
        return;
    }
    if args.length() <= 1 || args.get(1).is_null_or_undefined() {
        reject_type_error(scope, resolver, "Cache.put requires a response.");
        return;
    }
    let Some(response) = storage_bucket_cached_response_from_value(scope, args.get(1), resolver)
    else {
        return;
    };
    let Some(handle) = storage_bucket_cache_live_handle(scope, args.this(), resolver, "put") else {
        return;
    };
    match response {
        StorageBucketCachedResponseMaterialization::Ready(response) => {
            storage_bucket_cache_put_store_response(scope, resolver, handle, request, response);
        }
        StorageBucketCachedResponseMaterialization::Pending { head, promise } => {
            storage_bucket_cache_put_pending_body(scope, resolver, handle, request, head, promise);
        }
    }
}

fn storage_bucket_cache_put_store_response<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    handle: StorageBucketCacheHandle,
    request: CacheRequestInfo,
    response: StorageBucketCachedResponse,
) {
    let usage_bytes = cache_entry_usage_bytes(&request, &response);
    let locator = if handle.bucket.identity.name() == IMPLICIT_DEFAULT_BUCKET_INTERNAL_NAME {
        Some(moli_storage_service::StorageBucketLocator::default_bucket(
            handle.bucket.identity.storage_key(),
        ))
    } else {
        with_storage_bucket_store_entry(scope, |store| {
            store.bucket_locator_for_identity(&handle.bucket.identity)
        })
        .flatten()
    };
    let Some(quota_owner) = locator
        .as_ref()
        .and_then(|locator| storage_bucket_quota_owner_for_locator(scope, locator))
    else {
        reject_storage_bucket_unknown_error(scope, resolver, "cache.put");
        return;
    };
    let _quota_reservation = quota_owner.reserve_commit();
    let (_, non_cache_usage) = match quota_owner.quota_and_non_cache_usage() {
        Ok(usage) => usage,
        Err(error) => {
            reject_type_error(scope, resolver, &error.to_string());
            return;
        }
    };
    let stored = with_storage_bucket_store_entry(scope, |store| {
        store.put_cache_entry_with_request_for_handle_and_identity(
            &handle.bucket.identity,
            &handle.cache_name,
            handle.cache_id,
            &request.url,
            StorageBucketCachedRequest {
                method: request.method,
                headers: request.headers,
            },
            response,
            usage_bytes,
            non_cache_usage,
        )
    });
    match stored {
        Some(Ok(StorageBucketCachePutOutcome::Stored)) => {
            let _ = resolver.resolve(scope, v8::undefined(scope).into());
        }
        Some(Ok(StorageBucketCachePutOutcome::Stale)) => {
            reject_storage_bucket_unknown_error(scope, resolver, "cache.put");
        }
        Some(Ok(StorageBucketCachePutOutcome::QuotaExceeded { quota, requested })) => {
            reject_storage_bucket_quota_exceeded(scope, resolver, quota, requested);
        }
        Some(Err(error)) => {
            reject_type_error(scope, resolver, &error.to_string());
        }
        None => reject_type_error(
            scope,
            resolver,
            "Cache.put storage bucket store is unavailable.",
        ),
    }
}

fn storage_bucket_cache_put_pending_body<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    handle: StorageBucketCacheHandle,
    request: CacheRequestInfo,
    head: crate::network_host::MaterializedResponseHead,
    promise: v8::Local<'s, v8::Promise>,
) {
    let data = StorageBucketCachePutPendingDataDeclaration {
        resolver,
        bucket_origin: handle.bucket.identity.storage_key().to_owned(),
        bucket_name: handle.bucket.identity.name().to_owned(),
        bucket_id: handle.bucket.identity.bucket_id().get().to_string(),
        bucket_storage_key: handle.bucket.indexed_db_storage_key,
        cache_name: handle.cache_name,
        cache_id: handle.cache_id.get().to_string(),
        request_key: request.url,
        request_method: request.method,
        request_headers_json: serde_json::to_string(&request.headers)
            .unwrap_or_else(|_| "[]".to_owned()),
        response_type: head.response_type,
        response_url: head
            .final_url
            .map(|url| url.to_string())
            .unwrap_or_default(),
        response_redirected: head.redirected,
        response_status: f64::from(head.status),
        response_status_text: head.status_text,
        response_headers_json: serde_json::to_string(&head.headers)
            .unwrap_or_else(|_| "[]".to_owned()),
    }
    .bind(scope)
    .expect("Cache.put pending body data should bind");
    let Some(on_fulfilled) =
        v8::Function::builder(storage_bucket_cache_put_body_fulfilled_callback)
            .data(data.into())
            .build(scope)
    else {
        reject_type_error(
            scope,
            resolver,
            "Cache.put failed to attach response body reactions.",
        );
        return;
    };
    let Some(on_rejected) = v8::Function::builder(storage_bucket_cache_put_body_rejected_callback)
        .data(data.into())
        .build(scope)
    else {
        reject_type_error(
            scope,
            resolver,
            "Cache.put failed to attach response body reactions.",
        );
        return;
    };
    if promise.then2(scope, on_fulfilled, on_rejected).is_none() {
        reject_type_error(
            scope,
            resolver,
            "Cache.put failed to attach response body reactions.",
        );
    }
}

fn storage_bucket_cache_put_body_fulfilled_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Ok(data) = v8::Local::<v8::Object>::try_from(args.data()) else {
        return;
    };
    if !storage_bucket_receiver_execution_context_is_live(scope, data) {
        return;
    }
    let Some(pending) = storage_bucket_cache_put_pending_data(scope, args.data()) else {
        return;
    };
    let body = match crate::network_host::materialized_body_bytes_from_value(scope, args.get(0)) {
        Ok(body) => body,
        Err(error) => {
            reject_type_error(scope, pending.resolver, &format!("Cache.put {error}"));
            return;
        }
    };
    let response = StorageBucketCachedResponse {
        response_type: pending.response_type,
        url: pending.response_url,
        redirected: pending.response_redirected,
        status: pending.response_status,
        status_text: pending.response_status_text,
        headers: pending.response_headers,
        body,
    };
    storage_bucket_cache_put_store_response(
        scope,
        pending.resolver,
        pending.handle,
        pending.request,
        response,
    );
}

fn storage_bucket_cache_put_body_rejected_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(pending) = storage_bucket_cache_put_pending_data(scope, args.data()) else {
        return;
    };
    let reason = args
        .get(0)
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unknown rejection".to_owned());
    reject_type_error(
        scope,
        pending.resolver,
        &format!("Cache.put failed to materialize Response body: {reason}"),
    );
}

struct StorageBucketCachePutPendingData<'scope> {
    resolver: v8::Local<'scope, v8::PromiseResolver>,
    handle: StorageBucketCacheHandle,
    request: CacheRequestInfo,
    response_type: String,
    response_url: String,
    response_redirected: bool,
    response_status: u16,
    response_status_text: String,
    response_headers: Vec<(String, Vec<u8>)>,
}

fn storage_bucket_cache_put_pending_data<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<StorageBucketCachePutPendingData<'s>> {
    let data = v8::Local::<v8::Object>::try_from(value).ok()?;
    let resolver = get_private_value(scope, data, STORAGE_BUCKET_CACHE_PUT_RESOLVER_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .map(|object| unsafe { v8::Local::<v8::PromiseResolver>::cast_unchecked(object) })?;
    let bucket_origin =
        data_private_string(scope, data, STORAGE_BUCKET_CACHE_PUT_BUCKET_ORIGIN_SLOT)?;
    let bucket_name = data_private_string(scope, data, STORAGE_BUCKET_CACHE_PUT_BUCKET_NAME_SLOT)?;
    let bucket_id = data_private_string(scope, data, STORAGE_BUCKET_CACHE_PUT_BUCKET_ID_SLOT)?
        .parse::<u64>()
        .ok()
        .and_then(moli_storage_service::StorageBucketId::new)?;
    let bucket_storage_key = data_private_string(
        scope,
        data,
        STORAGE_BUCKET_CACHE_PUT_BUCKET_STORAGE_KEY_SLOT,
    )?;
    let cache_name = data_private_string(scope, data, STORAGE_BUCKET_CACHE_PUT_CACHE_NAME_SLOT)?;
    let cache_id = data_private_string(scope, data, STORAGE_BUCKET_CACHE_PUT_CACHE_ID_SLOT)?
        .parse::<u64>()
        .ok()
        .map(StorageBucketCacheId::from_raw)?;
    let request_key = data_private_string(scope, data, STORAGE_BUCKET_CACHE_PUT_REQUEST_KEY_SLOT)?;
    let request_method =
        data_private_string(scope, data, STORAGE_BUCKET_CACHE_PUT_REQUEST_METHOD_SLOT)?;
    let request_headers_json =
        data_private_string(scope, data, STORAGE_BUCKET_CACHE_PUT_REQUEST_HEADERS_SLOT)?;
    let request_headers =
        serde_json::from_str::<Vec<(String, String)>>(&request_headers_json).unwrap_or_default();
    let response_type =
        data_private_string(scope, data, STORAGE_BUCKET_CACHE_PUT_RESPONSE_TYPE_SLOT)?;
    let response_url =
        data_private_string(scope, data, STORAGE_BUCKET_CACHE_PUT_RESPONSE_URL_SLOT)?;
    let response_redirected = data_private_bool(
        scope,
        data,
        STORAGE_BUCKET_CACHE_PUT_RESPONSE_REDIRECTED_SLOT,
    );
    let response_status =
        get_private_value(scope, data, STORAGE_BUCKET_CACHE_PUT_RESPONSE_STATUS_SLOT)
            .and_then(|value| value.number_value(scope))
            .map(|value| value as u16)?;
    let response_status_text = data_private_string(
        scope,
        data,
        STORAGE_BUCKET_CACHE_PUT_RESPONSE_STATUS_TEXT_SLOT,
    )?;
    let response_headers_json =
        data_private_string(scope, data, STORAGE_BUCKET_CACHE_PUT_RESPONSE_HEADERS_SLOT)?;
    let response_headers =
        serde_json::from_str::<Vec<(String, Vec<u8>)>>(&response_headers_json).unwrap_or_default();
    let bucket = StorageBucketHandle {
        identity: StorageBucketIdentity::new(&bucket_origin, &bucket_name, bucket_id),
        indexed_db_storage_key: bucket_storage_key,
    };
    Some(StorageBucketCachePutPendingData {
        resolver,
        handle: StorageBucketCacheHandle {
            bucket,
            cache_name,
            cache_id,
        },
        request: CacheRequestInfo {
            url: request_key,
            method: request_method,
            headers: request_headers,
        },
        response_type,
        response_url,
        response_redirected,
        response_status,
        response_status_text,
        response_headers,
    })
}

fn data_private_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    data: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> Option<String> {
    get_private_value(scope, data, slot)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
}

fn data_private_bool<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    data: v8::Local<'s, v8::Object>,
    slot: &'static str,
) -> bool {
    get_private_value(scope, data, slot).is_some_and(|value| value.boolean_value(scope))
}

