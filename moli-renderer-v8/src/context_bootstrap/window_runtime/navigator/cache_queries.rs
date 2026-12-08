#[derive(Clone, Copy)]
enum StorageBucketStaleError {
    Unknown,
    InvalidState,
}

fn storage_bucket_handle_is_current<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    handle: &StorageBucketHandle,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    method: &'static str,
    stale_error: StorageBucketStaleError,
) -> bool {
    let expired = with_storage_bucket_store_entry(scope, |store| {
        store.delete_bucket_if_expired(
            handle.identity.storage_key(),
            handle.identity.name(),
            storage_bucket_now_ms(),
        )
    });
    match expired {
        Some(Ok(Some(cleanup))) => {
            if let Err(error) = complete_storage_bucket_deletion(scope, &cleanup) {
                reject_type_error(scope, resolver, &error.to_string());
                return false;
            }
            reject_storage_bucket_stale_error(scope, resolver, method, stale_error);
            return false;
        }
        Some(Ok(None)) => {}
        Some(Err(error)) => {
            reject_type_error(scope, resolver, &error.to_string());
            return false;
        }
        None => {
            let message = format!("StorageBucket.{method} storage bucket store is unavailable.");
            reject_type_error(scope, resolver, &message);
            return false;
        }
    }
    match with_storage_bucket_store_entry(scope, |store| {
        store.bucket_identity_is_live(&handle.identity)
    }) {
        Some(true) => true,
        Some(false) => {
            reject_storage_bucket_stale_error(scope, resolver, method, stale_error);
            false
        }
        None => {
            let message = format!("StorageBucket.{method} storage bucket store is unavailable.");
            reject_type_error(scope, resolver, &message);
            false
        }
    }
}

fn storage_bucket_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    bucket: v8::Local<'s, v8::Object>,
) -> Option<StorageBucketHandle> {
    let origin = storage_bucket_origin(scope, bucket)?;
    let name = storage_bucket_name(scope, bucket)?;
    Some(StorageBucketHandle {
        identity: StorageBucketIdentity::new(&origin, &name, storage_bucket_id(scope, bucket)?),
        indexed_db_storage_key: storage_bucket_storage_key(scope, bucket)?,
    })
}

fn storage_bucket_origin<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    bucket: v8::Local<'s, v8::Object>,
) -> Option<String> {
    get_private_value(scope, bucket, STORAGE_BUCKET_ORIGIN_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
}

fn storage_bucket_storage_key<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    bucket: v8::Local<'s, v8::Object>,
) -> Option<String> {
    get_private_value(scope, bucket, STORAGE_BUCKET_STORAGE_KEY_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
}

fn storage_bucket_name<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    bucket: v8::Local<'s, v8::Object>,
) -> Option<String> {
    get_private_value(scope, bucket, STORAGE_BUCKET_NAME_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
}

fn storage_bucket_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    bucket: v8::Local<'s, v8::Object>,
) -> Option<moli_storage_service::StorageBucketId> {
    get_private_value(scope, bucket, STORAGE_BUCKET_ID_SLOT)
        .and_then(|value| value.to_string(scope))
        .and_then(|value| value.to_rust_string_lossy(scope).parse::<u64>().ok())
        .and_then(moli_storage_service::StorageBucketId::new)
}

fn storage_bucket_indexed_db_usage_bytes<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    handle: &StorageBucketHandle,
) -> u64 {
    indexed_db_usage_bytes_for_storage_key(scope, &handle.indexed_db_storage_key)
}

fn storage_bucket_cache_storage_usage_bytes<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    handle: &StorageBucketHandle,
) -> u64 {
    with_storage_bucket_store_entry(scope, |store| {
        store.cache_usage_for_identity(&handle.identity)
    })
    .flatten()
    .unwrap_or(0)
}

fn complete_storage_bucket_deletion(
    scope: &mut v8::PinScope<'_, '_>,
    cleanup: &StorageBucketIdentity,
) -> anyhow::Result<()> {
    complete_storage_bucket_deletion_for_context(scope, cleanup).map(|_| ())
}

fn storage_bucket_now_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs_f64() * 1_000.0)
        .unwrap_or(0.0)
}

fn storage_bucket_cached_response_from_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
) -> Option<StorageBucketCachedResponseMaterialization<'s>> {
    let (head, response) =
        match crate::network_host::materialize_response_object_head(scope, value, "Cache.put") {
            Ok(result) => result,
            Err(error) => {
                reject_type_error(scope, resolver, &error);
                return None;
            }
        };
    let body =
        match crate::network_host::materialize_response_object_body(scope, response, "Cache.put") {
            crate::network_host::MaterializedResponseBody::Ready(body) => body,
            crate::network_host::MaterializedResponseBody::Pending(promise) => {
                return Some(StorageBucketCachedResponseMaterialization::Pending { head, promise });
            }
            crate::network_host::MaterializedResponseBody::Failure(error) => {
                reject_type_error(scope, resolver, &error);
                return None;
            }
        };
    Some(StorageBucketCachedResponseMaterialization::Ready(
        storage_bucket_cached_response_from_head_body(head, body),
    ))
}

fn storage_bucket_cached_response_from_head_body(
    head: crate::network_host::MaterializedResponseHead,
    body: Vec<u8>,
) -> StorageBucketCachedResponse {
    StorageBucketCachedResponse {
        response_type: head.response_type,
        url: head
            .final_url
            .map(|url| url.to_string())
            .unwrap_or_default(),
        redirected: head.redirected,
        status: head.status,
        status_text: head.status_text,
        headers: head.headers,
        body,
    }
}

fn cache_request_info_argument<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
) -> Result<Option<CacheRequestInfo>, crate::network_host::RequestUrlError> {
    if args.length() <= index {
        return Ok(None);
    }
    let value = args.get(index);
    if let Ok(object) = v8::Local::<v8::Object>::try_from(value)
        && crate::network_host::is_branded_request_object(scope, object)
        && let Some(url) = crate::network_host::request_slot_string(
            scope,
            object,
            crate::network_host::REQUEST_URL_SLOT,
        )
    {
        let method = crate::network_host::request_method(scope, object);
        let headers = crate::network_host::request_headers_entries(scope, object);
        return Ok(Some(CacheRequestInfo {
            url,
            method,
            headers,
        }));
    }
    let Some(input) = value
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
    else {
        return Ok(None);
    };
    crate::network_host::try_resolve_request_constructor_url(scope, &input).map(|url| {
        Some(CacheRequestInfo {
            url,
            method: "GET".to_owned(),
            headers: Vec::new(),
        })
    })
}

fn cache_query_options<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
) -> Option<CacheQueryOptions> {
    if args.length() <= index || args.get(index).is_null_or_undefined() {
        return Some(CacheQueryOptions::default());
    }
    let options = args.get(index).to_object(scope)?;
    let cache_name = cache_query_cache_name_option(scope, options)?;
    let ignore_method = cache_query_boolean_option(scope, options, "ignoreMethod")?;
    let ignore_search = cache_query_boolean_option(scope, options, "ignoreSearch")?;
    let ignore_vary = cache_query_boolean_option(scope, options, "ignoreVary")?;
    Some(CacheQueryOptions {
        ignore_search,
        ignore_method,
        ignore_vary,
        cache_name,
    })
}

fn cache_query_boolean_option(
    scope: &mut v8::PinScope<'_, '_>,
    options: v8::Local<'_, v8::Object>,
    name: &str,
) -> Option<bool> {
    options
        .get(scope, v8_string(scope, name)?.into())
        .map(|value| value.boolean_value(scope))
}

fn cache_query_cache_name_option(
    scope: &mut v8::PinScope<'_, '_>,
    options: v8::Local<'_, v8::Object>,
) -> Option<Option<String>> {
    let value = options.get(scope, v8str(scope, "cacheName").into())?;
    if value.is_undefined() {
        return Some(None);
    }
    value
        .to_string(scope)
        .map(|value| Some(value.to_rust_string_lossy(scope)))
}

fn storage_bucket_cache_query(
    request: CacheRequestInfo,
    options: &CacheQueryOptions,
) -> StorageBucketCacheQuery {
    StorageBucketCacheQuery {
        request_url: request.url,
        method: request.method,
        headers: request.headers,
        ignore_search: options.ignore_search,
        ignore_method: options.ignore_method,
        ignore_vary: options.ignore_vary,
    }
}

fn build_storage_bucket_cached_response_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    response: StorageBucketCachedResponse,
) -> Option<v8::Local<'s, v8::Object>> {
    if matches!(response.response_type.as_str(), "opaque" | "opaqueredirect") {
        return crate::network_host::build_filtered_cached_response_object(
            scope,
            &response.response_type,
            &response.url,
            response.body,
        );
    }
    let body: v8::Local<'s, v8::Value> = if matches!(response.status, 204 | 205 | 304) {
        v8::null(scope).into()
    } else {
        crate::blob::array_buffer_from_bytes(scope, response.body)?.into()
    };
    let init = ObjectLiteralDeclaration::bind(scope);
    init.set_string_property(
        scope,
        "status",
        v8::Integer::new(scope, response.status as i32).into(),
    );
    let status_text = v8_string(scope, &response.status_text)?;
    init.set_string_property(scope, "statusText", status_text.into());
    let headers = headers_entries_to_init_array(
        scope,
        &moli_fetch::headers_to_byte_strings(&response.headers),
    );
    init.set_string_property(scope, "headers", headers.into());
    let global = scope.get_current_context().global(scope);
    let constructor = global
        .get(scope, v8str(scope, "Response").into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())?;
    let response_obj = constructor.new_instance(scope, &[body, init.into_value()])?;
    crate::network_host::set_response_slot_string(
        scope,
        response_obj,
        crate::network_host::RESPONSE_TYPE_SLOT,
        &response.response_type,
    );
    crate::network_host::set_response_slot_string(
        scope,
        response_obj,
        crate::network_host::RESPONSE_URL_SLOT,
        &response.url,
    );
    crate::network_host::set_response_slot_bool(
        scope,
        response_obj,
        crate::network_host::RESPONSE_REDIRECTED_SLOT,
        response.redirected,
    );
    Some(response_obj)
}

fn cache_entries_to_request_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    entries: &[StorageBucketCacheMatch],
) -> Option<v8::Local<'s, v8::Array>> {
    let global = scope.get_current_context().global(scope);
    let constructor = global
        .get(scope, v8str(scope, "Request").into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())?;
    let requests = v8::Array::new(scope, entries.len() as i32);
    for (index, entry) in entries.iter().enumerate() {
        let request_url = v8_string(scope, &entry.request_url)?;
        let init = ObjectLiteralDeclaration::bind(scope);
        let method = v8_string(scope, &entry.request.method)?;
        init.set_string_property(scope, "method", method.into());
        let headers = headers_entries_to_init_array(scope, &entry.request.headers);
        init.set_string_property(scope, "headers", headers.into());
        let request = constructor.new_instance(scope, &[request_url.into(), init.into_value()])?;
        if requests.set_index(scope, index as u32, request.into()) != Some(true) {
            return None;
        }
    }
    Some(requests)
}

fn headers_entries_to_init_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    entries: &[(String, String)],
) -> v8::Local<'s, v8::Array> {
    let array = v8::Array::new(scope, entries.len() as i32);
    for (index, (name, value)) in entries.iter().enumerate() {
        let pair = v8::Array::new(scope, 2);
        if let Some(name) = v8_string(scope, name) {
            let _ = pair.set_index(scope, 0, name.into());
        }
        if let Some(value) = v8_string(scope, value) {
            let _ = pair.set_index(scope, 1, value.into());
        }
        let _ = array.set_index(scope, index as u32, pair.into());
    }
    array
}

fn cache_entry_usage_bytes(
    request: &CacheRequestInfo,
    response: &StorageBucketCachedResponse,
) -> u64 {
    (request.url.len() as u64)
        .saturating_add(request.method.len() as u64)
        .saturating_add(
            request
                .headers
                .iter()
                .map(|(name, value)| name.len().saturating_add(value.len()) as u64)
                .fold(0u64, |total, bytes| total.saturating_add(bytes)),
        )
        .saturating_add(response.body.len() as u64)
        .saturating_add(
            response
                .headers
                .iter()
                .map(|(name, value)| name.len().saturating_add(value.len()) as u64)
                .fold(0u64, |total, bytes| total.saturating_add(bytes)),
        )
        .saturating_add(1)
}

fn required_dom_string_argument<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
    _method: &'static str,
    _interface: &'static str,
) -> Option<String> {
    if args.length() <= index {
        return None;
    }
    args.get(index)
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
}

fn valid_storage_bucket_name(name: &str) -> bool {
    if name.is_empty() || name.len() >= 64 || !name.is_ascii() {
        return false;
    }
    name.bytes().enumerate().all(|(index, byte)| {
        byte.is_ascii_lowercase()
            || byte.is_ascii_digit()
            || (index != 0 && matches!(byte, b'-' | b'_'))
    })
}

fn storage_bucket_open_options<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
) -> Option<StorageBucketOpenOptions> {
    if args.length() <= 1 || args.get(1).is_null_or_undefined() {
        return Some(StorageBucketOpenOptions::default());
    }
    let Some(options) = args.get(1).to_object(scope) else {
        reject_type_error(
            scope,
            resolver,
            "StorageBucketManager.open options must be an object.",
        );
        return None;
    };
    Some(StorageBucketOpenOptions {
        expires: storage_bucket_open_expires_option(scope, options, resolver)?,
        durability: storage_bucket_open_durability_option(scope, options, resolver)?,
        quota: storage_bucket_open_quota_option(scope, options, resolver)?,
        persisted: storage_bucket_open_persisted_option(scope, options, resolver)?,
    })
}

fn storage_bucket_open_expires_option<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    options: v8::Local<'s, v8::Object>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
) -> Option<Option<f64>> {
    let Some(expires) = options.get(scope, v8str(scope, "expires").into()) else {
        reject_type_error(
            scope,
            resolver,
            "StorageBucketManager.open could not read options.expires.",
        );
        return None;
    };
    if expires.is_undefined() || expires.is_null() {
        return Some(None);
    }
    let expires = expires.number_value(scope).unwrap_or(f64::NAN);
    if !expires.is_finite() {
        reject_type_error(
            scope,
            resolver,
            "StorageBucketManager.open options.expires must be a finite timestamp.",
        );
        return None;
    }
    Some(Some(expires))
}

fn storage_bucket_open_durability_option<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    options: v8::Local<'s, v8::Object>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
) -> Option<Option<StorageBucketDurability>> {
    let Some(durability) = options.get(scope, v8str(scope, "durability").into()) else {
        reject_type_error(
            scope,
            resolver,
            "StorageBucketManager.open could not read options.durability.",
        );
        return None;
    };
    if durability.is_undefined() {
        return Some(None);
    }
    let Some(durability) = durability.to_string(scope) else {
        reject_type_error(
            scope,
            resolver,
            "StorageBucketManager.open options.durability must be a string.",
        );
        return None;
    };
    match durability.to_rust_string_lossy(scope).as_str() {
        "relaxed" => Some(Some(StorageBucketDurability::Relaxed)),
        "strict" => Some(Some(StorageBucketDurability::Strict)),
        _ => {
            reject_type_error(
                scope,
                resolver,
                "StorageBucketManager.open options.durability must be 'strict' or 'relaxed'.",
            );
            None
        }
    }
}

fn storage_bucket_open_quota_option<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    options: v8::Local<'s, v8::Object>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
) -> Option<Option<u64>> {
    let Some(quota) = options.get(scope, v8str(scope, "quota").into()) else {
        reject_type_error(
            scope,
            resolver,
            "StorageBucketManager.open could not read options.quota.",
        );
        return None;
    };
    if quota.is_undefined() {
        return Some(None);
    }
    let quota = quota.number_value(scope).unwrap_or(f64::NAN);
    if !quota.is_finite() || !(1.0..=MAX_STORAGE_BUCKET_QUOTA_BYTES).contains(&quota) {
        reject_type_error(
            scope,
            resolver,
            "StorageBucketManager.open options.quota must be between 1 and Number.MAX_SAFE_INTEGER.",
        );
        return None;
    }
    Some(Some(quota.floor() as u64))
}

fn storage_bucket_open_persisted_option<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    options: v8::Local<'s, v8::Object>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
) -> Option<Option<bool>> {
    let Some(persisted) = options.get(scope, v8str(scope, "persisted").into()) else {
        reject_type_error(
            scope,
            resolver,
            "StorageBucketManager.open could not read options.persisted.",
        );
        return None;
    };
    if persisted.is_undefined() {
        return Some(None);
    }
    Some(Some(persisted.boolean_value(scope)))
}

