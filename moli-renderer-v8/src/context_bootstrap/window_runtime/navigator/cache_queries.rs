#[derive(Clone, Copy)]
enum StorageBucketStaleError {
    Unknown,
    InvalidState,
}

fn storage_bucket_handle_is_current<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    handle: &StorageBucketHandle,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    method: &str,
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
            if let Err(_) = complete_storage_bucket_deletion(scope, &cleanup) {
                reject_storage_internal_error(scope, resolver);
                return false;
            }
            reject_storage_bucket_stale_error(scope, resolver, method, stale_error);
            return false;
        }
        Some(Ok(None)) => {}
        Some(Err(_)) => {
            reject_storage_internal_error(scope, resolver);
            return false;
        }
        None => {
            reject_storage_internal_error(scope, resolver);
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
            reject_storage_internal_error(scope, resolver);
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
            Err(_) => {
                reject_type_error(scope, resolver, "Failed to fetch");
                return None;
            }
        };
    let body =
        match crate::network_host::materialize_response_object_body(scope, response, "Cache.put") {
            crate::network_host::MaterializedResponseBody::Ready(body) => body,
            crate::network_host::MaterializedResponseBody::Pending(promise) => {
                return Some(StorageBucketCachedResponseMaterialization::Pending { head, promise });
            }
            crate::network_host::MaterializedResponseBody::Failure(_) => {
                reject_type_error(scope, resolver, "Failed to fetch");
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
    cache_request_info(scope, args.get(index))
}

/// 把一个 `RequestInfo` 值转换为缓存键；字符串转换抛出异常时返回 `Ok(None)`。
fn cache_request_info<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Result<Option<CacheRequestInfo>, crate::network_host::RequestUrlError> {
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

/// 把 `cache_request_info_argument` 的地址错误抛成 `TypeError`；转换过程已有异常时保留原异常。
fn throw_cache_request_error(scope: &mut v8::PinScope<'_, '_>, error: &crate::network_host::RequestUrlError) {
    throw_type_error(scope, &error.to_string());
}

/// 检查缓存键能否写入：协议必须是 http(s)、方法必须是 GET；不合法时返回报错正文。
fn validate_cache_request(request: &CacheRequestInfo) -> Result<(), String> {
    let scheme = request.url.split(':').next().unwrap_or_default();
    if !matches!(scheme, "http" | "https") {
        return Err(format!("Request scheme '{scheme}' is unsupported"));
    }
    if !request.method.eq_ignore_ascii_case("GET") {
        return Err(format!("Request method '{}' is unsupported", request.method));
    }
    Ok(())
}

/// `CacheQueryOptions` 的成员，按名称顺序读取。
#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "CacheQueryOptions")]
struct CacheQueryOptionsInit {
    #[webidl(default = false)]
    ignore_method: bool,
    #[webidl(default = false)]
    ignore_search: bool,
    #[webidl(default = false)]
    ignore_vary: bool,
}

/// `MultiCacheQueryOptions` 自己的成员。
#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "MultiCacheQueryOptions")]
struct MultiCacheQueryOptionsInit {
    cache_name: Option<String>,
}

/// 读取第 `index` 个参数的查询选项；`dictionary` 为字典名，只有 `MultiCacheQueryOptions` 带 `cacheName`。
/// 转换失败时抛出异常并返回 `None`。
fn cache_query_options<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
    dictionary: &'static str,
) -> Option<CacheQueryOptions> {
    let parsed = (|| {
        let context = webidl::Context::argument("Cache", (index + 1) as usize);
        let Some(options) = webidl::dictionary_arg(args, index, dictionary, context)? else {
            return Ok(CacheQueryOptions::default());
        };
        let members = webidl::parse_dictionary_object::<CacheQueryOptionsInit>(scope, options)?;
        let cache_name = if dictionary == "MultiCacheQueryOptions" {
            webidl::parse_dictionary_object::<MultiCacheQueryOptionsInit>(scope, options)?.cache_name
        } else {
            None
        };
        Ok(CacheQueryOptions {
            ignore_search: members.ignore_search,
            ignore_method: members.ignore_method,
            ignore_vary: members.ignore_vary,
            cache_name,
        })
    })();
    match parsed {
        Ok(options) => Some(options),
        Err(error) => {
            let error: webidl::WebIdlError = error;
            webidl::throw_error(scope, &error);
            None
        }
    }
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

/// `StorageBucketOptions` 的成员，按名称顺序读取。
#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "StorageBucketOptions")]
struct StorageBucketOptionsInit {
    #[webidl(nullable, converter = "double")]
    expires: Option<f64>,
    #[webidl(converter = "boolean")]
    persisted: Option<bool>,
    #[webidl(converter = "enforce_range_unsigned_long_long")]
    quota: Option<u64>,
}

/// 读取 `StorageBucketManager.open()` 的选项；转换失败时抛出异常并返回 `None`。
fn storage_bucket_open_options<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<StorageBucketOpenOptions> {
    let context = webidl::Context::argument("StorageBucketManager.open", 2);
    let parsed = match webidl::dictionary_arg(args, 1, "StorageBucketOptions", context) {
        Ok(None) => return Some(StorageBucketOpenOptions::default()),
        Ok(Some(options)) => webidl::parse_dictionary_object::<StorageBucketOptionsInit>(scope, options).map(|members| (options, members)),
        Err(error) => Err(error),
    };
    let (options, members) = match parsed {
        Ok(parsed) => parsed,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return None;
        }
    };
    if members.quota == Some(0) {
        throw_unprefixed_type_error(scope, "The bucket's quota cannot equal zero.");
        return None;
    }
    if members.expires.is_some_and(|expires| expires <= storage_bucket_now_ms()) {
        throw_unprefixed_type_error(scope, "The bucket expiration is invalid.");
        return None;
    }
    Some(StorageBucketOpenOptions {
        expires: members.expires,
        durability: storage_bucket_open_durability_option(scope, options),
        quota: members.quota,
        persisted: members.persisted,
    })
}

/// 抛出不带“Failed to execute”前缀的 `TypeError`，对应 Chrome 异步校验产生的错误。
fn throw_unprefixed_type_error(scope: &mut v8::PinScope<'_, '_>, message: &str) {
    let message = v8_string(scope, message).unwrap_or_else(|| v8::String::empty(scope));
    let error = moli_v8_util::type_error(scope, message);
    scope.throw_exception(error);
}

/// Chrome 156 没有 `durability` 选项，正式构建不读取它；内部测试用它检查桶元数据。
#[cfg(any(test, feature = "test-support"))]
fn storage_bucket_open_durability_option<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Object>) -> Option<StorageBucketDurability> {
    let value = options.get(scope, v8str(scope, "durability").into())?;
    match value.to_rust_string_lossy(scope).as_str() {
        "relaxed" => Some(StorageBucketDurability::Relaxed),
        "strict" => Some(StorageBucketDurability::Strict),
        _ => None,
    }
}

#[cfg(not(any(test, feature = "test-support")))]
fn storage_bucket_open_durability_option<'s>(_scope: &mut v8::PinScope<'s, '_>, _options: v8::Local<'s, v8::Object>) -> Option<StorageBucketDurability> {
    None
}
