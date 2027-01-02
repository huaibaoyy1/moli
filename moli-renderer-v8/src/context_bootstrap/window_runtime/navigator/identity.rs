fn reject_illegal_invocation<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    interface: &'static str,
    method: &'static str,
) {
    let message = format!("Failed to execute '{method}' on '{interface}': Illegal invocation");
    reject_type_error(scope, resolver, &message);
}

/// 桶已被删除时结束 Promise；`method` 是 `StorageBucket` 的方法名，或带 `caches.`、`cache.` 前缀的缓存方法名。
///
/// Chrome 对三类对象的处理不同：桶的方法报 `UnknownError`，`Cache` 报 `NotFoundError`，
/// `CacheStorage` 只有 `open` 失败，其余方法按“没有任何缓存”成功返回。
fn reject_storage_bucket_unknown_error<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    method: &str,
) {
    if let Some(method) = method.strip_prefix("cache.") {
        reject_dom_exception(scope, resolver, &format!("Failed to execute '{method}' on 'Cache': Entry was not found."), "NotFoundError");
        return;
    }
    if let Some(method) = method.strip_prefix("caches.") {
        let value: v8::Local<'s, v8::Value> = match method {
            "open" => {
                reject_dom_exception(scope, resolver, "Failed to execute 'open' on 'CacheStorage': Unexpected internal error.", "UnknownError");
                return;
            }
            "keys" => v8::Array::new(scope, 0).into(),
            "match" => v8::undefined(scope).into(),
            _ => v8::Boolean::new(scope, false).into(),
        };
        let _ = resolver.resolve(scope, value);
        return;
    }
    let action = match method {
        // Chrome 的 `persist()` 不检查桶是否还在。
        "persist" => {
            let _ = resolver.resolve(scope, v8::Boolean::new(scope, false).into());
            return;
        }
        "setExpires" => "setting expires".to_owned(),
        _ => format!("getting {method}"),
    };
    reject_dom_exception(scope, resolver, &format!("Unknown error occurred while {action}."), "UnknownError");
}

/// 用 `name` 类型的 `DOMException` 拒绝 Promise；`message` 为完整文字。
fn reject_dom_exception<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    message: &str,
    name: &'static str,
) {
    let error = crate::context_bootstrap::new_dom_exception_value(scope, message, name);
    let _ = resolver.reject(scope, error);
}

/// 存储后端不可用时的拒绝；正常页面不会遇到。
fn reject_storage_internal_error<'s>(scope: &mut v8::PinScope<'s, '_>, resolver: v8::Local<'s, v8::PromiseResolver>) {
    reject_dom_exception(scope, resolver, "Unexpected internal error.", "UnknownError");
}

fn reject_storage_bucket_stale_error<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    method: &str,
    stale_error: StorageBucketStaleError,
) {
    match stale_error {
        StorageBucketStaleError::Unknown => reject_storage_bucket_unknown_error(scope, resolver, method),
        StorageBucketStaleError::InvalidState => reject_dom_exception(
            scope,
            resolver,
            "An operation that depends on state cached in an interface object was made but the state had changed since it was read from disk.",
            "InvalidStateError",
        ),
    }
}

fn reject_storage_bucket_security_error<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    interface: &'static str,
    method: &'static str,
) {
    let message = format!(
        "Failed to execute '{method}' on '{interface}': Access to Storage Buckets API is denied in this context."
    );
    let error = crate::context_bootstrap::new_dom_exception_value(scope, &message, "SecurityError");
    let _ = resolver.reject(scope, error);
}

fn reject_storage_bucket_quota_exceeded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    quota: u64,
    requested: u64,
) {
    let error = crate::context_bootstrap::new_quota_exceeded_error_value(
        scope,
        "StorageBucket quota exceeded.",
        Some(quota as f64),
        Some(requested as f64),
    );
    let _ = resolver.reject(scope, error);
}

fn reject_type_error<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    message: &str,
) {
    let error = v8_string(scope, message)
        .map(|message| moli_v8_util::type_error(scope, message))
        .unwrap_or_else(|| v8::undefined(scope).into());
    let _ = resolver.reject(scope, error);
}

fn strings_to_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    values: &[String],
) -> v8::Local<'s, v8::Array> {
    let mut elements = Vec::with_capacity(values.len());
    for value in values {
        elements.push(
            v8_string(scope, value)
                .expect("storage name should allocate")
                .into(),
        );
    }
    v8::Array::new_with_elements(scope, &elements)
}

pub(in crate::context_bootstrap) fn navigator_ua_data_to_json_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !navigator_ua_data_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let identity = navigator_ua_data_identity(scope, args.this());
    rv.set(build_navigator_ua_data_snapshot(scope, &identity, None).into());
}

pub(in crate::context_bootstrap) fn navigator_ua_data_get_high_entropy_values_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    if !navigator_ua_data_receiver_branded(scope, args.this()) {
        reject_type_error(scope, resolver, "Illegal invocation");
        rv.set(resolver.get_promise(scope).into());
        return;
    }
    let requested = match navigator_ua_data_high_entropy_keys(scope, &args) {
        // 权限策略不允许时照常兑现，但只给低精度的三项。
        // SAFETY: 宿主指针属于当前 Realm，在本次回调内有效且只读。
        Ok(_) if context_host_ptr_from_global_bridge(scope).is_some_and(|host| {
            unsafe { &*host }.permissions_policy_denies(scope, "ch-ua-high-entropy-values")
        }) => std::collections::BTreeSet::new(),
        Ok(requested) => requested,
        Err(exception) => {
            let _ = resolver.reject(scope, exception);
            rv.set(resolver.get_promise(scope).into());
            return;
        }
    };
    let identity = navigator_ua_data_identity(scope, args.this());
    let values = build_navigator_ua_data_snapshot(scope, &identity, Some(&requested));
    let _ = resolver.resolve(scope, values.into());
    rv.set(resolver.get_promise(scope).into());
}

fn navigator_ua_data_high_entropy_keys<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Result<std::collections::BTreeSet<String>, v8::Local<'s, v8::Value>> {
    let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
    let mut conversion_scope = try_catch.init();
    match webidl::try_parse_args::<NavigatorUaDataGetHighEntropyValuesArgs>(
        &mut conversion_scope,
        args,
    ) {
        Ok(parsed) => Ok(parsed.hints.0.into_iter().map(|hint| hint.0).collect()),
        Err(error) => {
            webidl::throw_error(&mut conversion_scope, &error);
            let exception = conversion_scope
                .exception()
                .unwrap_or_else(|| v8::undefined(&conversion_scope).into());
            conversion_scope.reset();
            Err(exception)
        }
    }
}

fn navigator_ua_data_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::NavigatorUAData::is_instance(scope, receiver)
}

pub(in crate::context_bootstrap) fn build_navigator_ua_data_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    identity: &BrowserIdentityProfile,
) -> v8::Local<'s, v8::Object> {
    let brands = build_ua_brand_records(identity.brands());
    let object = NavigatorUaDataObjectDeclaration::new(
        identity.user_agent().to_owned(),
        brands,
        identity.mobile(),
        identity.platform().to_owned(),
    )
    .bind(scope)
    .expect("NavigatorUAData declaration should bind");
    set_navigator_identity_profile(scope, object, identity);
    object
}

fn build_navigator_ua_data_snapshot<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    identity: &BrowserIdentityProfile,
    requested: Option<&std::collections::BTreeSet<String>>,
) -> v8::Local<'s, v8::Object> {
    let brands = build_ua_brand_records(identity.brands());
    if let Some(requested) = requested {
        let requested_key = |key: &str| requested.contains(key);
        return NavigatorUaDataHighEntropySnapshotDeclaration::new(
            requested_key("architecture").then(|| identity.architecture().to_owned()),
            requested_key("bitness").then(|| identity.bitness().to_owned()),
            brands,
            requested_key("formFactors").then(|| identity.form_factors().to_vec()),
            requested_key("fullVersionList")
                .then(|| build_ua_brand_records(identity.full_version_list())),
            identity.mobile(),
            requested_key("model").then(|| identity.model().to_owned()),
            identity.platform().to_owned(),
            requested_key("platformVersion").then(|| identity.platform_version().to_owned()),
            requested_key("uaFullVersion").then(|| identity.full_version().to_owned()),
            requested_key("wow64").then(|| identity.wow64()),
        )
        .bind(scope)
        .expect("NavigatorUAData high entropy snapshot declaration should bind");
    }
    NavigatorUaDataSnapshotDeclaration::new(
        brands,
        identity.mobile(),
        identity.platform().to_owned(),
    )
    .bind(scope)
    .expect("NavigatorUAData snapshot declaration should bind")
}

/// 读取合法 UAData 实例持有的原生身份；参数为作用域和 receiver，返回 BrowserIdentity，无 fingerprint 兜底和外部 IO。
fn navigator_ua_data_identity<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> BrowserIdentityProfile {
    if let Some(identity) = navigator_identity_profile(scope, object) {
        return identity;
    }
    get_private_value(scope, object, NAVIGATOR_UA_DATA_USER_AGENT_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .map(|user_agent| {
            BrowserIdentityProfile::new(user_agent, moli_browser_profile::DEFAULT_ACCEPT_LANGUAGE)
        })
        .unwrap_or_default()
}

fn build_ua_brand_records(
    brands: &[moli_browser_profile::BrowserBrandVersion],
) -> Vec<NavigatorUaBrandEntryDeclaration> {
    brands
        .iter()
        .map(|entry| {
            NavigatorUaBrandEntryDeclaration::new(entry.brand.clone(), entry.version.clone())
        })
        .collect()
}

struct StorageUsageSnapshot {
    total: u64,
    quota: u64,
    indexed_db: u64,
    cache_storage: u64,
    opfs: u64,
}

fn build_storage_estimate_object_with_quota<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    usage: u64,
    indexed_db_usage: u64,
    cache_storage_usage: u64,
    opfs_usage: u64,
    quota: u64,
) -> v8::Local<'s, v8::Object> {
    let usage_details = build_storage_usage_details_object(
        scope,
        indexed_db_usage,
        cache_storage_usage,
        opfs_usage,
    );
    StorageEstimateObjectDeclaration::new(quota as f64, usage as f64, usage_details)
        .bind(scope)
        .expect("StorageEstimate declaration should bind")
}

fn build_storage_usage_details_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    indexed_db_usage: u64,
    cache_storage_usage: u64,
    opfs_usage: u64,
) -> v8::Local<'s, v8::Object> {
    StorageUsageDetailsObjectDeclaration::new(
        (indexed_db_usage > 0).then_some(indexed_db_usage as f64),
        (cache_storage_usage > 0).then_some(cache_storage_usage as f64),
        (opfs_usage > 0).then_some(opfs_usage as f64),
    )
    .bind(scope)
    .expect("StorageUsageDetails declaration should bind")
}

pub(in crate::context_bootstrap) fn navigator_media_devices_get_user_media_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    if !media_devices_receiver_branded(scope, args.this()) {
        reject_type_error(scope, resolver, "Illegal invocation");
        rv.set(resolver.get_promise(scope).into());
        return;
    }
    const PREFIX: &str = "Failed to execute 'getUserMedia' on 'MediaDevices':";
    let constraints = v8::Local::<v8::Object>::try_from(args.get(0)).ok();
    if constraints.is_none() && !args.get(0).is_null_or_undefined() {
        reject_type_error(scope, resolver, &format!("{PREFIX} The provided value is not of type 'UserMediaStreamConstraints'."));
        rv.set(resolver.get_promise(scope).into());
        return;
    }
    let mut requested = false;
    for name in ["audio", "video"] {
        let Some(constraints) = constraints else { break; };
        let key = v8str(scope, name);
        let Some(value) = constraints.get(scope, key.into()) else { return; };
        requested |= value.boolean_value(scope);
    }
    if !requested {
        reject_type_error(scope, resolver, &format!("{PREFIX} At least one of audio and video must be requested"));
        rv.set(resolver.get_promise(scope).into());
        return;
    }
    let error = crate::context_bootstrap::new_dom_exception_value(scope, "Requested device not found", "NotFoundError");
    let _ = resolver.reject(scope, error);
    rv.set(resolver.get_promise(scope).into());
}

fn media_devices_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::MediaDevices::is_instance(scope, receiver)
}
