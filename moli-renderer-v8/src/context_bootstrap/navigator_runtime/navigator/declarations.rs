use super::super::window_runtime::{
    build_legacy_storage_quota_object, build_navigator_ua_data_object,
    install_initial_service_worker_ready_promise, navigator_get_battery_callback,
    navigator_java_enabled_callback, navigator_permissions_query_callback,
    navigator_send_beacon_callback, navigator_service_worker_controller_getter_callback,
    navigator_service_worker_controllerchange_handler_getter_callback,
    navigator_service_worker_controllerchange_handler_setter_callback,
    navigator_service_worker_get_registration_callback,
    navigator_service_worker_get_registrations_callback,
    navigator_service_worker_message_handler_getter_callback,
    navigator_service_worker_message_handler_setter_callback,
    navigator_service_worker_messageerror_handler_getter_callback,
    navigator_service_worker_messageerror_handler_setter_callback,
    navigator_service_worker_register_callback, service_worker_container_ready_getter_callback,
    service_worker_container_start_messages_callback, navigator_storage_estimate_callback,
    navigator_storage_get_directory_callback, navigator_storage_persist_callback,
    navigator_storage_persisted_callback, navigator_ua_data_get_high_entropy_values_callback,
    navigator_ua_data_to_json_callback, navigator_vibrate_callback,
    permission_status_name_getter_callback, permission_status_state_getter_callback,
    service_worker_object_set_owner_scope,
};
use super::super::*;
use super::clipboard::{build_clipboard_object, install_clipboard_template_bindings};
use super::collections::{
    build_navigator_plugin_collections, install_navigator_collection_template_bindings,
};
use super::gamepad::navigator_get_gamepads_callback;
use super::geolocation::{build_geolocation_object, install_geolocation_template_bindings};
use super::media_capabilities::{
    build_media_capabilities_object, install_media_capabilities_template_bindings,
};
use super::media_devices::{build_media_devices_object, install_media_devices_template_bindings};
use super::navigator_subobjects::{NavigatorSubobject, ensure_navigator_subobject};
use crate::document_runtime::DomHandle;
use crate::native_bridge::OwnerDispatchScope;
use crate::util::{
    callback_data_index_value, callback_data_item, get_private_value, serialize_v8_array,
    set_private_value, throw_type_error,
};
use crate::web_api_interfaces;
use moli_browser_profile::{BrowserIdentityProfile, navigator_app_version};
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

const NAVIGATOR_RUNTIME_DATA_KEYS: &[&str] = &[
    "userAgent",
    "appCodeName",
    "appName",
    "appVersion",
    "platform",
    "language",
    "vendor",
    "vendorSub",
    "product",
    "productSub",
    "onLine",
    "hardwareConcurrency",
    "maxTouchPoints",
    "webdriver",
    "languages",
    "mimeTypes",
    "plugins",
    "pdfViewerEnabled",
    "deviceMemory",
    "doNotTrack",
    "connection",
    "userAgentData",
    "permissions",
    "storage",
    "webkitTemporaryStorage",
    "webkitPersistentStorage",
    "mediaDevices",
    "serviceWorker",
    "clipboard",
    "userActivation",
    "storageBuckets",
    "geolocation",
    "mediaCapabilities",
    "gpu",
    "keyboard",
    "locks",
    "mediaSession",
    "scheduling",
    "ink",
    "bluetooth",
    "credentials",
    "wakeLock",
    "virtualKeyboard",
    "devicePosture",
    "hid",
    "usb",
    "serial",
    "xr",
    "presentation",
    "windowControlsOverlay",
    "managed",
    "login",
    "protectedAudience",
];
const WORKER_NAVIGATOR_MATERIALIZING_SLOT: &str = "__moliWorkerNavigatorMaterializing";
const WORKER_NAVIGATOR_USER_AGENT_SEED_SLOT: &str = "__moliWorkerNavigatorUserAgentSeed";
const WORKER_NAVIGATOR_ACCEPT_LANGUAGE_SEED_SLOT: &str = "__moliWorkerNavigatorAcceptLanguageSeed";
const WORKER_NAVIGATOR_BACKING_SLOT: &str = "__moliWorkerNavigatorBacking";

const NAVIGATOR_STORAGE_OWNER_CHILD_HANDLE_SLOT: &str = "__moliNavigatorStorageOwnerChildHandle";
const NAVIGATOR_STORAGE_OWNER_POPUP_ID_SLOT: &str = "__moliNavigatorStorageOwnerPopupId";
const NAVIGATOR_ACCEPT_LANGUAGE_SLOT: &str = "__moliNavigatorAcceptLanguage";
pub(in crate::context_bootstrap) const NAVIGATOR_IDENTITY_PROFILE_SLOT: &str =
    "__moliNavigatorIdentityProfile";
pub(in crate::context_bootstrap) const STORAGE_MANAGER_CHILD_HANDLE_SLOT: &str =
    "__moliStorageManagerChildHandle";
pub(in crate::context_bootstrap) const STORAGE_MANAGER_POPUP_ID_SLOT: &str =
    "__moliStorageManagerPopupId";
pub(in crate::context_bootstrap) const STORAGE_BUCKET_MANAGER_CHILD_HANDLE_SLOT: &str =
    "__moliStorageBucketManagerChildHandle";
pub(in crate::context_bootstrap) const STORAGE_BUCKET_MANAGER_POPUP_ID_SLOT: &str =
    "__moliStorageBucketManagerPopupId";
const SERVICE_WORKER_CONTAINER_LISTENERS_SLOT: &str = "__moliServiceWorkerContainerEvents";
const SERVICE_WORKER_CONTAINER_ONMESSAGE_SLOT: &str = "__moliServiceWorkerContainerOnmessage";
const SERVICE_WORKER_CONTAINER_ONMESSAGEERROR_SLOT: &str =
    "__moliServiceWorkerContainerOnmessageerror";
const SERVICE_WORKER_CONTAINER_ONCONTROLLERCHANGE_SLOT: &str =
    "__moliServiceWorkerContainerOncontrollerchange";
const SERVICE_WORKER_CONTAINER_CONTROLLER_SLOT: &str = "__moliServiceWorkerContainerController";
pub(in crate::context_bootstrap) const SERVICE_WORKER_OWNER_TOKEN_SLOT: &str =
    "__moliServiceWorkerOwner";

#[derive(Default, WebApiObject)]
#[webapi(interface = web_api_interfaces::Permissions)]
struct PermissionsObjectDeclaration {}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Permissions, enumerable)]
struct PermissionsPrototypeMethodsDeclaration {
    #[webapi(method, length = 1, callback = navigator_permissions_query_callback, returns_promise)]
    query: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::Navigator)]
struct NavigatorObjectDeclaration<'scope> {
    #[webapi(slot = NAVIGATOR_RUNTIME_DATA_SLOT)]
    runtime_data: v8::Local<'scope, v8::Object>,
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Navigator, enumerable)]
struct NavigatorPrototypeDeclaration {
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 7))]
    vendor_sub: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 9))]
    product_sub: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 6))]
    vendor: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 12))]
    max_touch_points: (),
    #[webapi(accessor_property = "scheduling", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 37))]
    scheduling: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 29))]
    user_activation: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 31))]
    geolocation: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 19))]
    do_not_track: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 24))]
    webkit_temporary_storage: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 25))]
    webkit_persistent_storage: (),
    #[webapi(accessor_property = "windowControlsOverlay", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 49))]
    window_controls_overlay: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 11))]
    hardware_concurrency: (),
    #[webapi(accessor_property, getter = navigator_cookie_enabled_getter_callback)]
    cookie_enabled: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 1))]
    app_code_name: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 2))]
    app_name: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 3))]
    app_version: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 4))]
    platform: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 8))]
    product: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 0))]
    user_agent: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 5))]
    language: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 14))]
    languages: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 10))]
    on_line: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 13))]
    webdriver: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 16))]
    plugins: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 15))]
    mime_types: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 17))]
    pdf_viewer_enabled: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 20))]
    connection: (),
    #[webapi(method, length = 0, callback = navigator_get_gamepads_callback)]
    get_gamepads: (),
    #[webapi(method, length = 0, callback = navigator_java_enabled_callback)]
    java_enabled: (),
    #[webapi(method, length = 1, callback = navigator_send_beacon_callback)]
    send_beacon: (),
    #[webapi(method, length = 1, callback = navigator_vibrate_callback)]
    vibrate: (),
    #[webapi(accessor_property = "cpuPerformance", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Navigator::cpuPerformance"))]
    cpu_performance: (),
    #[webapi(accessor_property = "deprecatedRunAdAuctionEnforcesKAnonymity", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "Navigator"))]
    deprecated_run_ad_auction_enforces_k_anonymity: (),
    #[webapi(accessor_property = "protectedAudience", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 52))]
    protected_audience: (),
    #[webapi(accessor_property = "bluetooth", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 39))]
    bluetooth: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 28))]
    clipboard: (),
    #[webapi(accessor_property = "credentials", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 40))]
    credentials: (),
    #[webapi(accessor_property = "keyboard", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 34))]
    keyboard: (),
    #[webapi(accessor_property = "managed", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 50))]
    managed: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 26))]
    media_devices: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 27))]
    service_worker: (),
    #[webapi(accessor_property = "virtualKeyboard", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 42))]
    virtual_keyboard: (),
    #[webapi(accessor_property = "wakeLock", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 41))]
    wake_lock: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 18))]
    device_memory: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 21))]
    user_agent_data: (),
    #[webapi(accessor_property = "locks", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 35))]
    locks: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 23))]
    storage: (),
    #[webapi(accessor_property = "gpu", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 33))]
    gpu: (),
    #[webapi(accessor_property = "login", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 51))]
    login: (),
    #[webapi(accessor_property = "ink", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 38))]
    ink: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 32))]
    media_capabilities: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 22))]
    permissions: (),
    #[webapi(accessor_property = "devicePosture", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 43))]
    device_posture: (),
    #[webapi(accessor_property = "hid", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 44))]
    hid: (),
    #[webapi(accessor_property = "mediaSession", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 36))]
    media_session: (),
    #[webapi(accessor_property = "presentation", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 48))]
    presentation: (),
    #[webapi(accessor_property = "serial", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 46))]
    serial: (),
    #[webapi(accessor_property = "usb", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 45))]
    usb: (),
    #[webapi(accessor_property = "xr", getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 47))]
    xr: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 30))]
    storage_buckets: (),
    #[webapi(method = "adAuctionComponents", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator::adAuctionComponents"))]
    ad_auction_components: (),
    #[webapi(method = "runAdAuction", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator::runAdAuction"), returns_promise)]
    run_ad_auction: (),
    #[webapi(method = "canLoadAdAuctionFencedFrame", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator::canLoadAdAuctionFencedFrame"))]
    can_load_ad_auction_fenced_frame: (),
    #[webapi(method = "canShare", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator"))]
    can_share: (),
    #[webapi(method = "share", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator"))]
    share: (),
    #[webapi(method = "clearAppBadge", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator::clearAppBadge"), returns_promise)]
    clear_app_badge: (),
    #[webapi(method, length = 0, callback = navigator_get_battery_callback, returns_promise)]
    get_battery: (),
    #[webapi(method = "getUserMedia", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator"))]
    get_user_media: (),
    #[webapi(method = "requestMIDIAccess", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator::requestMIDIAccess"), returns_promise)]
    request_m_i_d_i_access: (),
    #[webapi(method = "requestMediaKeySystemAccess", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator::requestMediaKeySystemAccess"), returns_promise)]
    request_media_key_system_access: (),
    #[webapi(method = "setAppBadge", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator::setAppBadge"), returns_promise)]
    set_app_badge: (),
    #[webapi(method = "webkitGetUserMedia", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator"))]
    webkit_get_user_media: (),
    #[webapi(method = "clearOriginJoinedAdInterestGroups", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator"), returns_promise)]
    clear_origin_joined_ad_interest_groups: (),
    #[webapi(method = "createAuctionNonce", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator::createAuctionNonce"), returns_promise)]
    create_auction_nonce: (),
    #[webapi(method = "joinAdInterestGroup", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator"), returns_promise)]
    join_ad_interest_group: (),
    #[webapi(method = "leaveAdInterestGroup", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator"), returns_promise)]
    leave_ad_interest_group: (),
    #[webapi(method = "updateAdInterestGroups", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator"))]
    update_ad_interest_groups: (),
    #[webapi(method = "deprecatedReplaceInURN", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator"), returns_promise)]
    deprecated_replace_in_u_r_n: (),
    #[webapi(method = "deprecatedURNToURL", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator"), returns_promise)]
    deprecated_u_r_n_to_u_r_l: (),
    #[webapi(method = "getInstalledRelatedApps", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator::getInstalledRelatedApps"), returns_promise)]
    get_installed_related_apps: (),
    #[webapi(method = "getInterestGroupAdAuctionData", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator"), returns_promise)]
    get_interest_group_ad_auction_data: (),
    #[webapi(method = "registerProtocolHandler", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator"))]
    register_protocol_handler: (),
    #[webapi(method = "unregisterProtocolHandler", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "Navigator"))]
    unregister_protocol_handler: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::WorkerNavigator)]
struct WorkerNavigatorObjectDeclaration<'scope> {
    #[webapi(slot = NAVIGATOR_RUNTIME_DATA_SLOT)]
    runtime_data: v8::Local<'scope, v8::Object>,
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WorkerNavigator, enumerable)]
struct WorkerNavigatorRuntimeDataPrototypeDeclaration {
    // 顺序与真 Chrome 154 的专用 Worker 一致；vendor、vendorSub、productSub 只在 Window 暴露。
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 11))]
    hardware_concurrency: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 1))]
    app_code_name: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 2))]
    app_name: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 3))]
    app_version: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 4))]
    platform: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 8))]
    product: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 0))]
    user_agent: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 5))]
    language: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 14))]
    languages: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 10))]
    on_line: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 20))]
    connection: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 44))]
    hid: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 32))]
    media_capabilities: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 22))]
    permissions: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 46))]
    serial: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 45))]
    usb: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 18))]
    device_memory: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 21))]
    user_agent_data: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 35))]
    locks: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 23))]
    storage: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 33))]
    gpu: (),
    #[webapi(accessor_property, getter = navigator_runtime_data_getter_callback, data = callback_data_index_value(scope, 30))]
    storage_buckets: (),
    #[webapi(method = "clearAppBadge", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WorkerNavigator"), returns_promise)]
    clear_app_badge: (),
    #[webapi(method = "setAppBadge", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WorkerNavigator"), returns_promise)]
    set_app_badge: (),
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PermissionStatus, enumerable)]
struct PermissionStatusPrototypeDeclaration {
    #[webapi(accessor_property, getter = permission_status_name_getter_callback)]
    name: (),
    #[webapi(accessor_property, getter = permission_status_state_getter_callback)]
    state: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::window_runtime::navigator_subobject_handler_getter_callback, setter = crate::context_bootstrap::window_runtime::navigator_subobject_handler_setter_callback, receiver = web_api_interfaces::PermissionStatus::is_instance, data = crate::util::v8str(scope, "change"))]
    onchange: (),
}

#[derive(Default, WebApiObject)]
#[webapi(interface = web_api_interfaces::NetworkInformation)]
struct NavigatorConnectionDeclaration {
    #[webapi(slot = SIMPLE_EVENT_TARGET_SLOT, value = "__moliNetworkInformationEvents")]
    event_target_slot: (),
    #[webapi(slot = SIMPLE_EVENT_TARGET_ORDERED_HANDLERS_SLOT, init = true)]
    ordered_handlers: (),
    #[webapi(slot = "__moliNetworkInformationEffectiveType", value = DEFAULT_CONNECTION_EFFECTIVE_TYPE)]
    effective_type: (),
    #[webapi(slot = "__moliNetworkInformationDownlink", value = DEFAULT_CONNECTION_DOWNLINK)]
    downlink: (),
    #[webapi(slot = "__moliNetworkInformationRtt", value = DEFAULT_CONNECTION_RTT)]
    rtt: (),
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::NetworkInformation, enumerable)]
struct NetworkInformationPrototypeDeclaration {
    #[webapi(accessor_property = "type", getter = crate::context_bootstrap::window_runtime::navigator_subobject_value_getter_callback, receiver = web_api_interfaces::NetworkInformation::is_instance, data = crate::util::v8str(scope, "__moliNetworkInformationType"))]
    connection_type: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::window_runtime::navigator_subobject_value_getter_callback, receiver = web_api_interfaces::NetworkInformation::is_instance, data = crate::util::v8str(scope, "__moliNetworkInformationDownlinkMax"))]
    downlink_max: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::window_runtime::navigator_subobject_handler_getter_callback, setter = crate::context_bootstrap::window_runtime::navigator_subobject_handler_setter_callback, receiver = web_api_interfaces::NetworkInformation::is_instance, data = crate::util::v8str(scope, "change"))]
    onchange: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::window_runtime::navigator_subobject_value_getter_callback, receiver = web_api_interfaces::NetworkInformation::is_instance, data = crate::util::v8str(scope, "__moliNetworkInformationEffectiveType"))]
    effective_type: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::window_runtime::navigator_subobject_value_getter_callback, receiver = web_api_interfaces::NetworkInformation::is_instance, data = crate::util::v8str(scope, "__moliNetworkInformationRtt"))]
    rtt: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::window_runtime::navigator_subobject_value_getter_callback, receiver = web_api_interfaces::NetworkInformation::is_instance, data = crate::util::v8str(scope, "__moliNetworkInformationDownlink"))]
    downlink: (),
    #[webapi(accessor_property, getter = navigator_connection_save_data_getter_callback)]
    save_data: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::StorageManager)]
struct StorageManagerObjectDeclaration {}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::StorageManager, enumerable)]
struct StorageManagerTemplateMethodsDeclaration {
    #[webapi(method, length = 0, callback = navigator_storage_estimate_callback, returns_promise)]
    estimate: (),

    #[webapi(method, length = 0, callback = navigator_storage_persisted_callback, returns_promise)]
    persisted: (),

    #[webapi(method, length = 0, callback = navigator_storage_get_directory_callback, returns_promise)]
    get_directory: (),

    #[webapi(method, length = 0, callback = navigator_storage_persist_callback, returns_promise)]
    persist: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::StorageManager, enumerable)]
struct StorageManagerWorkerTemplateMethodsDeclaration {
    #[webapi(method, length = 0, callback = navigator_storage_estimate_callback, returns_promise)]
    estimate: (),

    #[webapi(method, length = 0, callback = navigator_storage_persisted_callback, returns_promise)]
    persisted: (),

    #[webapi(method, length = 0, callback = navigator_storage_get_directory_callback, returns_promise)]
    get_directory: (),
}

/// 参数为模板作用域；返回 Worker 允许的 StorageManager 模板，无 Rust 错误，不能添加仅 Window 暴露的 persist。
pub(in crate::context_bootstrap) fn build_storage_manager_worker_template<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
) -> v8::Local<'s, v8::FunctionTemplate> {
    StorageManagerWorkerTemplateMethodsDeclaration::build(scope)
}

/// 参数为作用域、模板及 persist 暴露标记；按源码序列安装，无返回值或 Rust 错误，保留 Window/Worker 暴露差异。
pub(in crate::context_bootstrap) fn install_storage_manager_constructor_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    include_persist: bool,
) {
    let prototype = template.prototype_template(scope);
    if include_persist {
        StorageManagerTemplateMethodsDeclaration::initialize_prototype_template(scope, prototype);
    } else {
        StorageManagerWorkerTemplateMethodsDeclaration::initialize_prototype_template(
            scope, prototype,
        );
    }
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::StorageBucketManager)]
struct StorageBucketManagerObjectDeclaration {}

/// `navigator.userAgentData.brands`：每次读取都返回新的冻结数组，元素对象是同一批。
fn navigator_ua_data_brands_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let brands = crate::util::get_private_value(scope, args.this(), "__moliNavigatorUADataBrands").and_then(|brands| v8::Local::<v8::Array>::try_from(brands).ok());
    let brands = brands.map_or_else(Vec::new, |brands| (0..brands.length()).filter_map(|index| brands.get_index(scope, index)).collect::<Vec<_>>());
    let list = v8::Array::new_with_elements(scope, &brands);
    let _ = list.set_integrity_level(scope, v8::IntegrityLevel::Frozen);
    rv.set(list.into());
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::NavigatorUAData, enumerable)]
struct NavigatorUaDataPrototypeMethodsDeclaration {
    #[webapi(accessor_property, getter = navigator_ua_data_brands_getter, receiver = web_api_interfaces::NavigatorUAData::is_instance)]
    brands: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::window_runtime::navigator_subobject_value_getter_callback, receiver = web_api_interfaces::NavigatorUAData::is_instance, data = crate::util::v8str(scope, "__moliNavigatorUADataMobile"))]
    mobile: (),
    #[webapi(accessor_property, getter = crate::context_bootstrap::window_runtime::navigator_subobject_value_getter_callback, receiver = web_api_interfaces::NavigatorUAData::is_instance, data = crate::util::v8str(scope, "__moliNavigatorUADataPlatform"))]
    platform: (),
    #[webapi(method, length = 1, callback = navigator_ua_data_get_high_entropy_values_callback, returns_promise)]
    get_high_entropy_values: (),

    #[webapi(method, name = "toJSON", length = 0, callback = navigator_ua_data_to_json_callback)]
    to_json: (),
}

#[derive(Default, WebApiObject)]
#[webapi(interface = web_api_interfaces::ServiceWorkerContainer)]
struct ServiceWorkerContainerDeclaration {
    #[webapi(slot = SIMPLE_EVENT_TARGET_SLOT, value = SERVICE_WORKER_CONTAINER_LISTENERS_SLOT)]
    event_target_slot: (),

    #[webapi(slot = SIMPLE_EVENT_TARGET_ORDERED_HANDLERS_SLOT, init = true)]
    ordered_handlers: (),

    #[webapi(slot = SERVICE_WORKER_CONTAINER_ONMESSAGE_SLOT, init = "null")]
    _onmessage: (),

    #[webapi(slot = SERVICE_WORKER_CONTAINER_ONMESSAGEERROR_SLOT, init = "null")]
    _onmessageerror: (),

    #[webapi(slot = SERVICE_WORKER_CONTAINER_ONCONTROLLERCHANGE_SLOT, init = "null")]
    _oncontrollerchange: (),

    #[webapi(slot = SERVICE_WORKER_CONTAINER_CONTROLLER_SLOT, init = "null")]
    _controller: (),

}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ServiceWorkerContainer, enumerable)]
struct ServiceWorkerContainerPrototypeDeclaration {
    #[webapi(accessor_property, getter = navigator_service_worker_controller_getter_callback, receiver = web_api_interfaces::ServiceWorkerContainer::is_instance, enumerable)]
    controller: (),
    #[webapi(accessor_property, getter = service_worker_container_ready_getter_callback, receiver = web_api_interfaces::ServiceWorkerContainer::is_instance, enumerable, returns_promise)]
    ready: (),
    #[webapi(accessor_property, getter = navigator_service_worker_controllerchange_handler_getter_callback, setter = navigator_service_worker_controllerchange_handler_setter_callback, receiver = web_api_interfaces::ServiceWorkerContainer::is_instance, enumerable)]
    oncontrollerchange: (),
    #[webapi(accessor_property, getter = navigator_service_worker_message_handler_getter_callback, setter = navigator_service_worker_message_handler_setter_callback, receiver = web_api_interfaces::ServiceWorkerContainer::is_instance, enumerable)]
    onmessage: (),
    #[webapi(accessor_property, getter = navigator_service_worker_messageerror_handler_getter_callback, setter = navigator_service_worker_messageerror_handler_setter_callback, receiver = web_api_interfaces::ServiceWorkerContainer::is_instance, enumerable)]
    onmessageerror: (),
    #[webapi(method, length = 0, callback = navigator_service_worker_get_registration_callback, receiver = web_api_interfaces::ServiceWorkerContainer::is_instance, returns_promise, enumerable)]
    get_registration: (),
    #[webapi(method, length = 0, callback = navigator_service_worker_get_registrations_callback, receiver = web_api_interfaces::ServiceWorkerContainer::is_instance, returns_promise, enumerable)]
    get_registrations: (),
    #[webapi(method, length = 1, callback = navigator_service_worker_register_callback, receiver = web_api_interfaces::ServiceWorkerContainer::is_instance, returns_promise, enumerable)]
    register: (),
    #[webapi(method, length = 0, callback = service_worker_container_start_messages_callback, receiver = web_api_interfaces::ServiceWorkerContainer::is_instance, enumerable)]
    start_messages: (),
}

#[derive(Default, WebApiObject)]
#[webapi(interface = web_api_interfaces::UserActivation)]
struct UserActivationObjectDeclaration {}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::UserActivation, enumerable)]
struct UserActivationPrototypeDeclaration {
    #[webapi(accessor_property, getter = navigator_user_activation_has_been_active_getter_callback)]
    has_been_active: (),
    #[webapi(accessor_property, getter = navigator_user_activation_is_active_getter_callback)]
    is_active: (),
}

#[derive(WebApiObject)]
#[webapi(plain, scope_lifetime = 'scope)]
struct WindowNavigatorBackingDeclaration<'scope, 'profile> {
    #[webapi(data_property, enumerable)]
    user_agent: &'profile str,

    #[webapi(data_property, enumerable)]
    app_code_name: &'static str,

    #[webapi(data_property, enumerable)]
    app_name: &'static str,

    #[webapi(data_property, enumerable)]
    app_version: &'profile str,

    #[webapi(data_property, enumerable)]
    platform: &'profile str,

    #[webapi(data_property, enumerable)]
    language: &'profile str,

    #[webapi(data_property, enumerable)]
    vendor: &'static str,

    #[webapi(data_property, enumerable)]
    vendor_sub: &'static str,

    #[webapi(data_property, enumerable)]
    product: &'static str,

    #[webapi(data_property, enumerable)]
    product_sub: &'static str,

    #[webapi(data_property, enumerable)]
    on_line: bool,

    #[webapi(data_property, enumerable)]
    hardware_concurrency: f64,

    #[webapi(data_property, enumerable)]
    max_touch_points: f64,

    #[webapi(data_property, enumerable)]
    webdriver: bool,

    #[webapi(data_property, enumerable)]
    languages: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    mime_types: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    plugins: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    pdf_viewer_enabled: bool,

    #[webapi(data_property, enumerable)]
    device_memory: f64,

    #[webapi(data_property, enumerable)]
    do_not_track: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    connection: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    user_agent_data: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    permissions: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    storage: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    webkit_temporary_storage: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    webkit_persistent_storage: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    media_devices: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    service_worker: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    clipboard: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    user_activation: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    storage_buckets: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    geolocation: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    media_capabilities: v8::Local<'scope, v8::Value>,
}

#[derive(WebApiObject)]
#[webapi(plain, scope_lifetime = 'scope)]
struct WorkerNavigatorBackingDeclaration<'scope, 'profile> {
    #[webapi(data_property, enumerable)]
    user_agent: &'profile str,

    #[webapi(data_property, enumerable)]
    app_code_name: &'static str,

    #[webapi(data_property, enumerable)]
    app_name: &'static str,

    #[webapi(data_property, enumerable)]
    app_version: &'profile str,

    #[webapi(data_property, enumerable)]
    platform: &'profile str,

    #[webapi(data_property, enumerable)]
    language: &'profile str,

    #[webapi(data_property, enumerable)]
    vendor: &'static str,

    #[webapi(data_property, enumerable)]
    vendor_sub: &'static str,

    #[webapi(data_property, enumerable)]
    product: &'static str,

    #[webapi(data_property, enumerable)]
    product_sub: &'static str,

    #[webapi(data_property, enumerable)]
    on_line: bool,

    #[webapi(data_property, enumerable)]
    hardware_concurrency: f64,

    #[webapi(data_property, enumerable)]
    device_memory: f64,

    #[webapi(data_property, enumerable)]
    languages: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    user_agent_data: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    storage: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    storage_buckets: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    service_worker: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    media_capabilities: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    permissions: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    gpu: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    hid: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    usb: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    serial: v8::Local<'scope, v8::Value>,

    #[webapi(data_property, enumerable)]
    locks: v8::Local<'scope, v8::Value>,
}

