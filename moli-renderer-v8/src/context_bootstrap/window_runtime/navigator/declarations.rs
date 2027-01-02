use super::*;
use crate::web_api_interfaces;
use moli_browser_profile::BrowserIdentityProfile;
use moli_webapi_declare::{ObjectLiteralDeclaration, WebApiFunctionTemplate, WebApiObject};

use crate::context_bootstrap::navigator_runtime::{
    STORAGE_BUCKET_MANAGER_CHILD_HANDLE_SLOT, STORAGE_BUCKET_MANAGER_POPUP_ID_SLOT,
    STORAGE_MANAGER_CHILD_HANDLE_SLOT, STORAGE_MANAGER_POPUP_ID_SLOT,
    current_protocol_user_gesture_activation, navigator_identity_profile,
    navigator_receiver_branded, set_navigator_identity_profile,
};
use crate::context_bootstrap::storage_buckets::{
    IMPLICIT_DEFAULT_BUCKET_INTERNAL_NAME, StorageBucketCacheId, StorageBucketCacheMatch,
    StorageBucketCachePutOutcome, StorageBucketCacheQuery, StorageBucketCachedRequest,
    StorageBucketCachedResponse, StorageBucketDurability, StorageBucketIdentity,
    complete_storage_bucket_deletion_for_context, current_storage_bucket_storage_key,
    current_storage_bucket_store, storage_bucket_origin_allows_storage,
    storage_bucket_quota_owner_for_locator, with_storage_bucket_store_entry,
};
use crate::document_runtime::DomHandle;
use crate::util::{get_private_value, set_private_value};
use crate::webidl;

pub(crate) use legacy_storage_quota::{
    LegacyStorageQuotaCallbackOutcome, LegacyStorageQuotaCallbackTask,
    LegacyStorageQuotaCallbackTaskEffect,
};
pub(in crate::context_bootstrap) use legacy_storage_quota::{
    build_legacy_storage_quota_object,
};

const PERMISSION_STATUS_NAME_SLOT: &str = "__moliPermissionStatusName";
const PERMISSION_STATUS_STATE_SLOT: &str = "__moliPermissionStatusState";
const VIBRATION_PATTERN_LENGTH_MAX: usize = 99;
const VIBRATION_DURATION_MS_MAX: u32 = 10_000;
const STORAGE_BUCKET_CACHES_OBJECT_SLOT: &str = "__moliStorageBucketCachesObject";
const STORAGE_BUCKET_ID_SLOT: &str = "__moliStorageBucketId";
const STORAGE_BUCKET_NAME_SLOT: &str = "__moliStorageBucketName";
const STORAGE_BUCKET_ORIGIN_SLOT: &str = "__moliStorageBucketOrigin";
const STORAGE_BUCKET_STORAGE_KEY_SLOT: &str = "__moliStorageBucketStorageKey";
const STORAGE_BUCKET_CACHE_NAME_SLOT: &str = "__moliStorageBucketCacheName";
const STORAGE_BUCKET_CACHE_ID_SLOT: &str = "__moliStorageBucketCacheId";
const GLOBAL_CACHE_STORAGE_SLOT: &str = "__moliGlobalCacheStorage";
const STORAGE_BUCKET_CACHE_PUT_RESOLVER_SLOT: &str = "__moliStorageBucketCachePutResolver";
const STORAGE_BUCKET_CACHE_PUT_BUCKET_ORIGIN_SLOT: &str = "__moliStorageBucketCachePutBucketOrigin";
const STORAGE_BUCKET_CACHE_PUT_BUCKET_NAME_SLOT: &str = "__moliStorageBucketCachePutBucketName";
const STORAGE_BUCKET_CACHE_PUT_BUCKET_ID_SLOT: &str = "__moliStorageBucketCachePutBucketId";
const STORAGE_BUCKET_CACHE_PUT_BUCKET_STORAGE_KEY_SLOT: &str =
    "__moliStorageBucketCachePutBucketStorageKey";
const STORAGE_BUCKET_CACHE_PUT_CACHE_NAME_SLOT: &str = "__moliStorageBucketCachePutCacheName";
const STORAGE_BUCKET_CACHE_PUT_CACHE_ID_SLOT: &str = "__moliStorageBucketCachePutCacheId";
const STORAGE_BUCKET_CACHE_PUT_REQUEST_KEY_SLOT: &str = "__moliStorageBucketCachePutRequestKey";
const STORAGE_BUCKET_CACHE_PUT_REQUEST_METHOD_SLOT: &str =
    "__moliStorageBucketCachePutRequestMethod";
const STORAGE_BUCKET_CACHE_PUT_REQUEST_HEADERS_SLOT: &str =
    "__moliStorageBucketCachePutRequestHeaders";
const STORAGE_BUCKET_CACHE_PUT_RESPONSE_TYPE_SLOT: &str = "__moliStorageBucketCachePutResponseType";
const STORAGE_BUCKET_CACHE_PUT_RESPONSE_URL_SLOT: &str = "__moliStorageBucketCachePutResponseUrl";
const STORAGE_BUCKET_CACHE_PUT_RESPONSE_REDIRECTED_SLOT: &str =
    "__moliStorageBucketCachePutResponseRedirected";
const STORAGE_BUCKET_CACHE_PUT_RESPONSE_STATUS_SLOT: &str =
    "__moliStorageBucketCachePutResponseStatus";
const STORAGE_BUCKET_CACHE_PUT_RESPONSE_STATUS_TEXT_SLOT: &str =
    "__moliStorageBucketCachePutResponseStatusText";
const STORAGE_BUCKET_CACHE_PUT_RESPONSE_HEADERS_SLOT: &str =
    "__moliStorageBucketCachePutResponseHeaders";
const NAVIGATOR_UA_DATA_USER_AGENT_SLOT: &str = "__moliNavigatorUADataUserAgent";

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::CacheStorage)]
struct StorageBucketCacheStorageObjectDeclaration<'scope> {
    #[webapi(prototype)]
    prototype: v8::Local<'scope, v8::Object>,
}

// These Promise-returning operations share branded_promise_resolver, which
// rejects invalid receivers before conversion in a callee-realm Promise.
#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CacheStorage, enumerable)]
struct CacheStoragePrototypeDeclaration {
    #[webapi(method, returns_promise, callback = storage_bucket_cache_storage_delete_callback, length = 1)]
    delete: (),
    #[webapi(method, returns_promise, callback = storage_bucket_cache_storage_has_callback, length = 1)]
    has: (),
    #[webapi(method, returns_promise, callback = storage_bucket_cache_storage_keys_callback, length = 0)]
    keys: (),
    #[webapi(
        method,
        returns_promise,
        callback = storage_bucket_cache_storage_match_callback,
        length = 1
    )]
    r#match: (),
    #[webapi(
        method,
        returns_promise,
        callback = storage_bucket_cache_storage_open_callback,
        length = 1
    )]
    open: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::Cache)]
struct StorageBucketCacheObjectDeclaration<'scope> {
    #[webapi(prototype)]
    prototype: v8::Local<'scope, v8::Object>,
    #[webapi(slot = STORAGE_BUCKET_CACHE_NAME_SLOT)]
    cache_name: String,
    #[webapi(slot = STORAGE_BUCKET_CACHE_ID_SLOT)]
    cache_id: String,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Cache, enumerable)]
struct CachePrototypeDeclaration {
    #[webapi(method, callback = storage_bucket_cache_add_callback, length = 1, returns_promise)]
    add: (),
    #[webapi(method = "addAll", callback = storage_bucket_cache_add_all_callback, length = 1, returns_promise)]
    add_all: (),
    #[webapi(method, callback = storage_bucket_cache_delete_callback, length = 1, returns_promise)]
    delete: (),
    #[webapi(method, callback = storage_bucket_cache_keys_callback, length = 0, returns_promise)]
    keys: (),
    #[webapi(method, callback = storage_bucket_cache_match_callback, length = 1, returns_promise)]
    r#match: (),
    #[webapi(method = "matchAll", callback = storage_bucket_cache_match_all_callback, length = 0, returns_promise)]
    match_all: (),
    #[webapi(method, callback = storage_bucket_cache_put_callback, length = 2, returns_promise)]
    put: (),
}

pub(in crate::context_bootstrap) fn install_cache_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "CacheStorage" => {
            CacheStoragePrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Cache" => {
            CachePrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        _ => {}
    }
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::PermissionStatus)]
struct PermissionStatusObjectDeclaration {
    #[webapi(slot = PERMISSION_STATUS_NAME_SLOT)]
    name: String,

    #[webapi(slot = PERMISSION_STATUS_STATE_SLOT)]
    state: String,

    #[webapi(slot = SIMPLE_EVENT_TARGET_SLOT, value = "__moliPermissionStatusEvents")]
    event_target_slot: (),
}

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "PermissionDescriptor")]
struct PermissionDescriptorMembers {
    #[webidl(required)]
    name: String,
}

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "MidiPermissionDescriptor")]
struct MidiPermissionDescriptorMembers {
    #[webidl(required)]
    name: String,

    #[webidl(default = false)]
    sysex: bool,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct NavigatorUaBrandEntryDeclaration {
    #[webapi(data_property, enumerable)]
    brand: String,

    #[webapi(data_property, enumerable)]
    version: String,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::NavigatorUAData)]
struct NavigatorUaDataObjectDeclaration {
    #[webapi(slot = NAVIGATOR_UA_DATA_USER_AGENT_SLOT)]
    user_agent: String,

    #[webapi(slot = "__moliNavigatorUADataBrands")]
    brands: Vec<NavigatorUaBrandEntryDeclaration>,

    #[webapi(slot = "__moliNavigatorUADataMobile")]
    mobile: bool,

    #[webapi(slot = "__moliNavigatorUADataPlatform")]
    platform: String,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct NavigatorUaDataSnapshotDeclaration {
    #[webapi(data_property, enumerable)]
    brands: Vec<NavigatorUaBrandEntryDeclaration>,

    #[webapi(data_property, enumerable)]
    mobile: bool,

    #[webapi(data_property, enumerable)]
    platform: String,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct NavigatorUaDataHighEntropySnapshotDeclaration {
    #[webapi(data_property, enumerable)]
    architecture: Option<String>,

    #[webapi(data_property, enumerable)]
    bitness: Option<String>,

    #[webapi(data_property, enumerable)]
    brands: Vec<NavigatorUaBrandEntryDeclaration>,

    #[webapi(data_property = "formFactors", enumerable)]
    form_factors: Option<Vec<String>>,

    #[webapi(data_property, enumerable)]
    full_version_list: Option<Vec<NavigatorUaBrandEntryDeclaration>>,

    #[webapi(data_property, enumerable)]
    mobile: bool,

    #[webapi(data_property, enumerable)]
    model: Option<String>,

    #[webapi(data_property, enumerable)]
    platform: String,

    #[webapi(data_property, enumerable)]
    platform_version: Option<String>,

    #[webapi(data_property, enumerable)]
    ua_full_version: Option<String>,

    #[webapi(data_property, enumerable)]
    wow64: Option<bool>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct StorageEstimateObjectDeclaration<'scope> {
    #[webapi(data_property, enumerable)]
    quota: f64,

    #[webapi(data_property, enumerable)]
    usage: f64,

    #[webapi(data_property, enumerable)]
    usage_details: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct StorageUsageDetailsObjectDeclaration {
    #[webapi(data_property = "indexedDB", enumerable)]
    indexed_db: Option<f64>,
    #[webapi(data_property = "caches", enumerable)]
    caches: Option<f64>,
    #[webapi(data_property = "fileSystem", enumerable)]
    file_system: Option<f64>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::BatteryManager)]
struct NavigatorBatteryStatusObjectDeclaration {
    #[webapi(slot = "__moliBatteryManagerCharging")]
    charging: bool,
    #[webapi(slot = "__moliBatteryManagerChargingTime")]
    charging_time: f64,
    #[webapi(slot = "__moliBatteryManagerDischargingTime")]
    discharging_time: f64,
    #[webapi(slot = "__moliBatteryManagerLevel")]
    level: f64,
    #[webapi(slot = SIMPLE_EVENT_TARGET_SLOT, value = "__moliBatteryManagerEvents")]
    event_target_slot: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::BatteryManager, enumerable)]
struct BatteryManagerPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::window_runtime::navigator_subobject_value_getter_callback, receiver = web_api_interfaces::BatteryManager::is_instance, data = crate::util::v8str(scope, "__moliBatteryManagerCharging"))]
    charging: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::window_runtime::navigator_subobject_value_getter_callback, receiver = web_api_interfaces::BatteryManager::is_instance, data = crate::util::v8str(scope, "__moliBatteryManagerChargingTime"))]
    charging_time: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::window_runtime::navigator_subobject_value_getter_callback, receiver = web_api_interfaces::BatteryManager::is_instance, data = crate::util::v8str(scope, "__moliBatteryManagerDischargingTime"))]
    discharging_time: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::window_runtime::navigator_subobject_value_getter_callback, receiver = web_api_interfaces::BatteryManager::is_instance, data = crate::util::v8str(scope, "__moliBatteryManagerLevel"))]
    level: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::window_runtime::navigator_subobject_handler_getter_callback, setter = crate::context_bootstrap::window_runtime::navigator_subobject_handler_setter_callback, receiver = web_api_interfaces::BatteryManager::is_instance, data = crate::util::v8str(scope, "chargingchange"))]
    onchargingchange: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::window_runtime::navigator_subobject_handler_getter_callback, setter = crate::context_bootstrap::window_runtime::navigator_subobject_handler_setter_callback, receiver = web_api_interfaces::BatteryManager::is_instance, data = crate::util::v8str(scope, "chargingtimechange"))]
    onchargingtimechange: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::window_runtime::navigator_subobject_handler_getter_callback, setter = crate::context_bootstrap::window_runtime::navigator_subobject_handler_setter_callback, receiver = web_api_interfaces::BatteryManager::is_instance, data = crate::util::v8str(scope, "dischargingtimechange"))]
    ondischargingtimechange: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::window_runtime::navigator_subobject_handler_getter_callback, setter = crate::context_bootstrap::window_runtime::navigator_subobject_handler_setter_callback, receiver = web_api_interfaces::BatteryManager::is_instance, data = crate::util::v8str(scope, "levelchange"))]
    onlevelchange: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::StorageBucket)]
struct StorageBucketObjectDeclaration {}

#[derive(Debug)]
struct StorageBucketHandle {
    identity: StorageBucketIdentity,
    indexed_db_storage_key: String,
}

#[derive(Debug)]
struct StorageBucketCacheHandle {
    bucket: StorageBucketHandle,
    cache_name: String,
    cache_id: StorageBucketCacheId,
}

#[derive(Debug)]
struct CacheRequestInfo {
    url: String,
    method: String,
    headers: Vec<(String, String)>,
}

#[derive(Debug, Default)]
struct CacheQueryOptions {
    ignore_search: bool,
    ignore_method: bool,
    ignore_vary: bool,
    cache_name: Option<String>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct StorageBucketCachePutPendingDataDeclaration<'scope> {
    #[webapi(slot = STORAGE_BUCKET_CACHE_PUT_RESOLVER_SLOT)]
    resolver: v8::Local<'scope, v8::PromiseResolver>,

    #[webapi(slot = STORAGE_BUCKET_CACHE_PUT_BUCKET_ORIGIN_SLOT)]
    bucket_origin: String,

    #[webapi(slot = STORAGE_BUCKET_CACHE_PUT_BUCKET_NAME_SLOT)]
    bucket_name: String,

    #[webapi(slot = STORAGE_BUCKET_CACHE_PUT_BUCKET_ID_SLOT)]
    bucket_id: String,

    #[webapi(slot = STORAGE_BUCKET_CACHE_PUT_BUCKET_STORAGE_KEY_SLOT)]
    bucket_storage_key: String,

    #[webapi(slot = STORAGE_BUCKET_CACHE_PUT_CACHE_NAME_SLOT)]
    cache_name: String,

    #[webapi(slot = STORAGE_BUCKET_CACHE_PUT_CACHE_ID_SLOT)]
    cache_id: String,

    #[webapi(slot = STORAGE_BUCKET_CACHE_PUT_REQUEST_KEY_SLOT)]
    request_key: String,

    #[webapi(slot = STORAGE_BUCKET_CACHE_PUT_REQUEST_METHOD_SLOT)]
    request_method: String,

    #[webapi(slot = STORAGE_BUCKET_CACHE_PUT_REQUEST_HEADERS_SLOT)]
    request_headers_json: String,

    #[webapi(slot = STORAGE_BUCKET_CACHE_PUT_RESPONSE_TYPE_SLOT)]
    response_type: String,

    #[webapi(slot = STORAGE_BUCKET_CACHE_PUT_RESPONSE_URL_SLOT)]
    response_url: String,

    #[webapi(slot = STORAGE_BUCKET_CACHE_PUT_RESPONSE_REDIRECTED_SLOT)]
    response_redirected: bool,

    #[webapi(slot = STORAGE_BUCKET_CACHE_PUT_RESPONSE_STATUS_SLOT)]
    response_status: f64,

    #[webapi(slot = STORAGE_BUCKET_CACHE_PUT_RESPONSE_STATUS_TEXT_SLOT)]
    response_status_text: String,

    #[webapi(slot = STORAGE_BUCKET_CACHE_PUT_RESPONSE_HEADERS_SLOT)]
    response_headers_json: String,
}

enum StorageBucketCachedResponseMaterialization<'scope> {
    Ready(StorageBucketCachedResponse),
    Pending {
        head: crate::network_host::MaterializedResponseHead,
        promise: v8::Local<'scope, v8::Promise>,
    },
}

struct StorageManagerOwnerContext {
    storage_key: String,
    area_key: Option<String>,
    host_ptr: Option<*mut crate::native_bridge::JsContextHost>,
    popup_id: Option<u64>,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Navigator.vibrate")]
struct NavigatorVibrateArgs {
    #[webidl(required, with = navigator_vibration_pattern_arg)]
    pattern: Vec<u32>,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "NavigatorUAData.getHighEntropyValues")]
struct NavigatorUaDataGetHighEntropyValuesArgs {
    #[webidl(required, with = navigator_ua_data_high_entropy_hints_arg)]
    hints: webidl::Sequence<webidl::DomString>,
}

fn navigator_ua_data_high_entropy_hints_arg<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
) -> Result<webidl::Sequence<webidl::DomString>, webidl::WebIdlError> {
    if args.length() <= index {
        return Err(webidl::WebIdlError::custom_message(
            "Failed to execute 'getHighEntropyValues' on 'NavigatorUAData': 1 argument required, but only 0 present.",
        ));
    }
    webidl::convert(
        scope,
        args.get(index),
        webidl::Context::argument("NavigatorUAData.getHighEntropyValues", (index + 1) as usize),
    )
}

#[derive(Default)]
struct StorageBucketOpenOptions {
    expires: Option<f64>,
    durability: Option<StorageBucketDurability>,
    quota: Option<u64>,
    persisted: Option<bool>,
}


pub(in crate::context_bootstrap) fn navigator_send_beacon_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !navigator_receiver_branded(scope, args.this()) {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return;
    }
    crate::network_host::navigator_send_beacon_callback(scope, args, rv);
}

pub(in crate::context_bootstrap) fn navigator_java_enabled_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !navigator_receiver_branded(scope, args.this()) {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(v8::Boolean::new(scope, false).into());
}

fn navigator_vibration_pattern_arg<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    index: i32,
) -> Result<Vec<u32>, webidl::WebIdlError> {
    if args.length() <= index {
        return Err(webidl::WebIdlError::custom_message(
            "Failed to execute 'vibrate' on 'Navigator': 1 argument required, but only 0 present.",
        ));
    }
    let value = args.get(index);
    let context = webidl::Context::argument("Navigator.vibrate", (index + 1) as usize);
    if let Some(sequence) =
        webidl::convert_optional_sequence::<webidl::UnsignedLong>(scope, value, context, &())?
    {
        return Ok(sequence.0.into_iter().map(|value| value.0).collect());
    }
    webidl::convert::<webidl::UnsignedLong>(scope, value, context).map(|value| vec![value.0])
}

fn normalize_vibration_pattern(pattern: &mut Vec<u32>) {
    pattern.truncate(VIBRATION_PATTERN_LENGTH_MAX);
    for duration in pattern.iter_mut() {
        *duration = (*duration).min(VIBRATION_DURATION_MS_MAX);
    }
    if pattern.len().is_multiple_of(2) {
        pattern.pop();
    }
}

pub(in crate::context_bootstrap) fn navigator_vibrate_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !navigator_receiver_branded(scope, args.this()) {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(mut parsed) = webidl::parse_args::<NavigatorVibrateArgs>(scope, &args) else {
        return;
    };
    if !current_protocol_user_gesture_activation(scope) {
        rv.set_bool(false);
        return;
    }
    normalize_vibration_pattern(&mut parsed.pattern);
    // Headless Moli has no vibration device. A valid, activated request
    // is therefore a successful no-op, as required for unavailable hardware.
    rv.set_bool(true);
}

pub(in crate::context_bootstrap) fn navigator_get_battery_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    if !navigator_receiver_branded(scope, args.this()) {
        reject_type_error(scope, resolver, "Illegal invocation");
        rv.set(resolver.get_promise(scope).into());
        return;
    }
    let battery = NavigatorBatteryStatusObjectDeclaration::new(true, 0.0, f64::INFINITY, 1.0)
        .bind(scope)
        .expect("Navigator battery status declaration should bind");
    let _ = resolver.resolve(scope, battery.into());
    rv.set(resolver.get_promise(scope).into());
}

fn battery_event_target_noop_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !battery_status_receiver_branded(scope, args.this()) {
        crate::util::throw_type_error(scope, "Illegal invocation");
    }
}

fn battery_dispatch_event_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !battery_status_receiver_branded(scope, args.this()) {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(v8::Boolean::new(scope, true).into());
}

fn battery_status_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::BatteryManager::is_instance(scope, receiver)
}

pub(in crate::context_bootstrap) fn navigator_permissions_query_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(resolver) = v8::PromiseResolver::new(scope) else {
        return;
    };
    if !permissions_receiver_branded(scope, args.this()) {
        reject_type_error(scope, resolver, "Illegal invocation");
        rv.set(resolver.get_promise(scope).into());
        return;
    }
    let permission_name = match permission_query_name(scope, args.get(0)) {
        Ok(permission_name) => permission_name,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    if permission_name == PUSH_WITHOUT_USER_VISIBLE {
        let error = crate::context_bootstrap::new_dom_exception_value(scope, "Failed to execute 'query' on 'Permissions': Push Permission without userVisibleOnly:true isn't supported yet.", "NotSupportedError");
        let _ = resolver.reject(scope, error);
        rv.set(resolver.get_promise(scope).into());
        return;
    }
    if let Some(message) = permission_unavailable_message(&permission_name) {
        let message = format!("Failed to execute 'query' on 'Permissions': {message}");
        let error = v8_string(scope, &message).map(|message| moli_v8_util::type_error(scope, message)).unwrap_or_else(|| v8::undefined(scope).into());
        let _ = resolver.reject(scope, error);
        rv.set(resolver.get_promise(scope).into());
        return;
    }
    // SAFETY: 宿主指针属于当前 Realm，在本次回调内有效且只读；Worker 没有页面宿主。
    let host = context_host_ptr_from_global_bridge(scope).map(|host| unsafe { &*host });
    // 权限策略不允许或框架跨源时一律拒绝，授权和画像配置都不能放开。
    if let Some(host) = host && permission_is_denied_to_document(scope, host, &permission_name) {
        let status = build_permission_status_object(scope, &permission_name, "denied").into();
        let _ = resolver.resolve(scope, status);
        rv.set(resolver.get_promise(scope).into());
        return;
    }
    // 运行期明确授权优先于画像配置，画像配置优先于 Chrome 默认值。
    // shortcut: 运行期授权不传给 Worker；页面在 Worker 内核对动态授权时再随 Worker 启动参数传入。
    let configured = (!host.is_some_and(|host| host.has_permission_override(&permission_name))).then(|| crate::fingerprint_profile::profile(scope)).flatten()
        .and_then(|profile| profile.section("permissions")?.get(&permission_name)?.as_str().map(str::to_owned))
        .filter(|state| matches!(state.as_str(), "granted" | "denied" | "prompt"));
    let state = configured.unwrap_or_else(|| host.map_or_else(|| crate::native_bridge::default_permission_state(&permission_name), |host| host.permission_state(&permission_name)).to_owned());
    let status = build_permission_status_object(scope, &permission_name, &state).into();
    let _ = resolver.resolve(scope, status);
    rv.set(resolver.get_promise(scope).into());
}

/// 受权限策略控制的权限名，与策略里的功能同名；Chrome 实测传感器、后台同步等不受影响。
const POLICY_CONTROLLED_PERMISSIONS: &[&str] = &["camera", "captured-surface-control", "clipboard-read", "clipboard-write", "display-capture", "geolocation", "idle-detection", "local-fonts", "local-network", "local-network-access", "loopback-network", "microphone", "midi", "screen-wake-lock", "storage-access", "window-management"];

/// 当前文档所处的框架是否使该权限必定被拒绝。
fn permission_is_denied_to_document(scope: &mut v8::PinScope<'_, '_>, host: &crate::native_bridge::JsContextHost, name: &str) -> bool {
    match name {
        "notifications" | "push" => host.current_document_is_cross_origin_child(scope),
        _ => POLICY_CONTROLLED_PERMISSIONS.contains(&name) && host.permissions_policy_denies(scope, name),
    }
}

/// Chrome 154 认识但默认未开放的权限名对应的报错正文；其余名称返回 None。
fn permission_unavailable_message(name: &str) -> Option<&'static str> {
    Some(match name {
        "ambient-light-sensor" => "GenericSensorExtraClasses flag is not enabled.",
        "nfc" => "Web NFC is not enabled.",
        "speaker-selection" => "The Speaker Selection API is not enabled.",
        "fullscreen" => "Fullscreen Permission only supports allowWithoutGesture:true.",
        "web-app-installation" => "The Web App Install API is not enabled.",
        "system-wake-lock" => "System Wake Lock is not enabled.",
        _ => return None,
    })
}

/// Chrome 154 的 `PermissionName` 枚举；不在表中的名称按 WebIDL 枚举错误拒绝。
const PERMISSION_NAMES: &[&str] = &["accelerometer", "ambient-light-sensor", "background-fetch", "background-sync", "camera", "captured-surface-control", "clipboard-read", "clipboard-write", "display-capture", "fullscreen", "geolocation", "gyroscope", "idle-detection", "keyboard-lock", "local-fonts", "local-network", "local-network-access", "loopback-network", "magnetometer", "microphone", "midi", "nfc", "notifications", "payment-handler", "periodic-background-sync", "persistent-storage", "pointer-lock", "push", "screen-wake-lock", "speaker-selection", "storage-access", "system-wake-lock", "top-level-storage-access", "web-app-installation", "window-management"];

/// `push` 查询缺少 `userVisibleOnly: true` 时的内部标记；不是合法权限名，不会与页面输入冲突。
const PUSH_WITHOUT_USER_VISIBLE: &str = "push:not-user-visible";

fn permission_query_name<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Result<String, webidl::WebIdlError> {
    let descriptor_object = webidl::convert::<v8::Local<'s, v8::Object>>(
        scope,
        value,
        webidl::Context::argument("Permissions.query", 1),
    )?;
    let descriptor =
        webidl::parse_dictionary_object::<PermissionDescriptorMembers>(scope, descriptor_object)?;

    if !PERMISSION_NAMES.contains(&descriptor.name.as_str()) {
        let message = format!("Failed to execute 'query' on 'Permissions': Failed to read the 'name' property from 'PermissionDescriptor': The provided value '{}' is not a valid enum value of type PermissionName.", descriptor.name);
        throw_type_error(scope, &message);
        return Err(webidl::WebIdlError::pending_exception(webidl::Context::argument("Permissions.query", 1)));
    }

    if descriptor.name == "midi" {
        // Permissions first converts the raw object to PermissionDescriptor,
        // then converts that same object to the permission-specific derived
        // dictionary. Both conversions are observable through getters.
        let midi = webidl::parse_dictionary_object::<MidiPermissionDescriptorMembers>(
            scope,
            descriptor_object,
        )?;
        let _ = (midi.name, midi.sysex);
    }

    if descriptor.name == "push" {
        let visible = webidl::property_result(scope, descriptor_object, "userVisibleOnly", webidl::Context::member("PushPermissionDescriptor", "userVisibleOnly"))?;
        if !visible.is_some_and(|visible| visible.boolean_value(scope)) { return Ok(PUSH_WITHOUT_USER_VISIBLE.to_owned()); }
    }

    Ok(descriptor.name)
}

fn permissions_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::Permissions::is_instance(scope, receiver)
}

/// 查询名对应的 `PermissionStatus.name`；Chrome 154 对多数权限返回内部名称而不是查询名。
fn permission_status_name(name: &str) -> &str {
    match name {
        "accelerometer" | "gyroscope" | "magnetometer" => "sensors",
        "background-fetch" => "background_fetch",
        "background-sync" => "background_sync",
        "camera" => "video_capture",
        "clipboard-read" => "clipboard_read",
        "clipboard-write" => "clipboard_write",
        "display-capture" => "display_capture",
        "idle-detection" => "idle_detection",
        "local-fonts" => "local_fonts",
        "microphone" => "audio_capture",
        "payment-handler" => "payment_handler",
        "periodic-background-sync" => "periodic_background_sync",
        "persistent-storage" => "durable_storage",
        "push" => "notifications",
        "screen-wake-lock" => "screen_wake_lock",
        _ => name,
    }
}

fn build_permission_status_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    name: &str,
    state: &str,
) -> v8::Local<'s, v8::Object> {
    PermissionStatusObjectDeclaration::new(permission_status_name(name).to_owned(), state.to_owned())
        .bind(scope)
        .expect("PermissionStatus declaration should bind")
}

pub(in crate::context_bootstrap) fn permission_status_name_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(value) = get_private_value(scope, args.this(), PERMISSION_STATUS_NAME_SLOT) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    rv.set(value);
}

pub(in crate::context_bootstrap) fn permission_status_state_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(value) = get_private_value(scope, args.this(), PERMISSION_STATUS_STATE_SLOT) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    rv.set(value);
}


/// 参数为模板作用域、构造器和接口名；安装电池原型，无返回值或 Rust 错误，状态仍保存在实例私有槽。
pub(in crate::context_bootstrap) fn install_navigator_subobject_template_bindings<'s>(scope: &mut v8::PinScope<'s, '_, ()>, template: v8::Local<'s, v8::FunctionTemplate>, name: &str) {
    if name == "BatteryManager" {
        let prototype = template.prototype_template(scope);
        BatteryManagerPrototypeDeclaration::initialize_prototype_template(scope, prototype);
    }
}

/// 参数为作用域、带槽名 data 的调用与返回句柄；返回实例私有值，缺槽抛 TypeError，调用方必须先校验 receiver。
pub(in crate::context_bootstrap) fn navigator_subobject_value_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let key = args.data().to_rust_string_lossy(scope);
    let Some(value) = get_private_value(scope, args.this(), &key) else { throw_type_error(scope, "Illegal invocation"); return; };
    rv.set(value);
}

/// 参数为作用域、事件名 data 的调用与返回句柄；返回已存处理器或 null，无 Rust 错误，调用方必须先校验 receiver。
pub(in crate::context_bootstrap) fn navigator_subobject_handler_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let event = args.data().to_rust_string_lossy(scope);
    let Some(key) = navigator_handler_slot(&event) else { return; };
    rv.set(get_private_value(scope, args.this(), key).unwrap_or_else(|| v8::null(scope).into()));
}

/// 参数为作用域、事件名 data 的调用与返回句柄；存储处理器并保留事件顺序，无返回值或 Rust 错误，调用方必须先校验 receiver。
pub(in crate::context_bootstrap) fn navigator_subobject_handler_setter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let event = args.data().to_rust_string_lossy(scope);
    let Some(key) = navigator_handler_slot(&event) else { return; };
    let value = if args.get(0).is_object() { args.get(0) } else { v8::null(scope).into() };
    set_private_value(scope, args.this(), key, value);
    let slot = get_private_value(scope, args.this(), SIMPLE_EVENT_TARGET_SLOT).and_then(|value| value.to_string(scope)).map(|value| value.to_rust_string_lossy(scope));
    if let Some(slot) = slot { simple_object_event_set_ordered_handler(scope, args.this(), &slot, &event, key, value.is_object()); }
}

/// 参数为内部事件名；返回静态处理器槽，未知事件返回 None，供已校验 receiver 的 setter 保留有序派发。
fn navigator_handler_slot(event: &str) -> Option<&'static str> {
    match event { "change" => Some("__moliNavigatorHandlerChange"), "chargingchange" => Some("__moliNavigatorHandlerChargingChange"), "chargingtimechange" => Some("__moliNavigatorHandlerChargingTimeChange"), "dischargingtimechange" => Some("__moliNavigatorHandlerDischargingTimeChange"), "levelchange" => Some("__moliNavigatorHandlerLevelChange"), _ => None }
}
