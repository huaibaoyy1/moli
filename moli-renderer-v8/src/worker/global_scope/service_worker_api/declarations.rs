const SERVICE_WORKER_REGISTRATION_SCOPE_SLOT: &str = "__moliServiceWorkerRegistrationScope";

const SERVICE_WORKER_REGISTRATION_ID_SLOT: &str = "__moliServiceWorkerRegistrationId";

pub(super) const SERVICE_WORKER_VERSION_ID_SLOT: &str = "__moliServiceWorkerVersionId";

const SERVICE_WORKER_WORKER_EVENTS_SLOT: &str = "__moliServiceWorkerWorkerEvents";

const SERVICE_WORKER_NAVIGATION_PRELOAD_MANAGER_SCOPE_SLOT: &str =
    "__moliServiceWorkerNavigationPreloadManagerScope";

pub(super) const SERVICE_WORKER_CLIENT_ID_SLOT: &str = "__lmServiceWorkerClientId";
const SERVICE_WORKER_CLIENT_EXPOSED_ID_SLOT: &str = "__lmServiceWorkerClientExposedId";
pub(super) const SERVICE_WORKER_CLIENT_PROTOTYPE_SLOT: &str = "__lmServiceWorkerClientPrototype";
pub(super) const SERVICE_WORKER_WINDOW_CLIENT_PROTOTYPE_SLOT: &str = "__lmServiceWorkerWindowClientPrototype";
const SERVICE_WORKER_CLIENT_URL_SLOT: &str = "__lmServiceWorkerClientUrl";
const SERVICE_WORKER_CLIENT_TYPE_SLOT: &str = "__lmServiceWorkerClientType";
const SERVICE_WORKER_CLIENT_FRAME_TYPE_SLOT: &str = "__lmServiceWorkerClientFrameType";
const SERVICE_WORKER_CLIENT_VISIBILITY_STATE_SLOT: &str = "__lmServiceWorkerClientVisibilityState";
const SERVICE_WORKER_CLIENT_FOCUSED_SLOT: &str = "__lmServiceWorkerClientFocused";
const SERVICE_WORKER_GLOBAL_REGISTRATION_SLOT: &str = "__lmServiceWorkerGlobalRegistration";
const SERVICE_WORKER_GLOBAL_CLIENTS_SLOT: &str = "__lmServiceWorkerGlobalClients";
pub(super) const SERVICE_WORKER_CLIENTS_PROTOTYPE_SLOT: &str = "__lmServiceWorkerClientsPrototype";

#[derive(Default, WebApiObject)]
#[webapi(interface = web_api_interfaces::Clients, prototype = "Object")]
struct ServiceWorkerClientsDeclaration {
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "Clients", enumerable)]
struct WorkerClientsPrototypeDeclaration {
    #[webapi(method = "claim", callback = service_worker_clients_claim_callback, length = 0, receiver = web_api_interfaces::Clients::is_instance, returns_promise)]
    claim: (),
    #[webapi(method = "get", callback = service_worker_clients_get_callback, length = 1, receiver = web_api_interfaces::Clients::is_instance, returns_promise)]
    get: (),
    #[webapi(method = "matchAll", callback = service_worker_clients_match_all_callback, length = 0, receiver = web_api_interfaces::Clients::is_instance, returns_promise)]
    match_all: (),
    #[webapi(method = "openWindow", callback = service_worker_clients_open_window_callback, length = 1, receiver = web_api_interfaces::Clients::is_instance, returns_promise)]
    open_window: (),
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct ServiceWorkerGlobalRuntimeDeclaration<'scope> {
    #[webapi(slot = SERVICE_WORKER_GLOBAL_REGISTRATION_SLOT)]
    registration: v8::Local<'scope, v8::Object>,
    #[webapi(slot = SERVICE_WORKER_GLOBAL_CLIENTS_SLOT)]
    clients: v8::Local<'scope, v8::Object>,
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "ServiceWorkerGlobalScope", enumerable)]
struct WorkerServiceWorkerGlobalScopePrototypeDeclaration {
    #[webapi(accessor_property = "registration", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::ServiceWorkerGlobalScope::is_instance, data = v8str(scope, SERVICE_WORKER_GLOBAL_REGISTRATION_SLOT))]
    registration: (),
    #[webapi(accessor_property = "clients", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::ServiceWorkerGlobalScope::is_instance, data = v8str(scope, SERVICE_WORKER_GLOBAL_CLIENTS_SLOT))]
    clients: (),
    #[webapi(accessor_property = "serviceWorker", getter = service_worker_global_self_getter, receiver = web_api_interfaces::ServiceWorkerGlobalScope::is_instance)]
    service_worker: (),
    #[webapi(accessor_property = "cookieStore", getter = service_worker_global_cookie_store_getter, receiver = web_api_interfaces::ServiceWorkerGlobalScope::is_instance)]
    cookie_store: (),
    #[webapi(method = "skipWaiting", callback = service_worker_skip_waiting_callback, length = 0, receiver = web_api_interfaces::ServiceWorkerGlobalScope::is_instance)]
    skip_waiting: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::ServiceWorkerRegistration,)]
struct ServiceWorkerGlobalRegistrationDeclaration<'scope> {
    #[webapi(slot = "__moliServiceWorkerRegistrationScope")]
    scope: String,
    #[webapi(slot = "__moliServiceWorkerRegistrationSync")]
    sync: v8::Local<'scope, v8::Object>,
    #[webapi(slot = "__moliServiceWorkerRegistrationPeriodicSync")]
    periodic_sync: v8::Local<'scope, v8::Object>,
    #[webapi(slot = "__moliServiceWorkerRegistrationPushManager")]
    push_manager: v8::Local<'scope, v8::Object>,
    #[webapi(slot = "__moliServiceWorkerRegistrationNavigationPreload")]
    navigation_preload: v8::Local<'scope, v8::Object>,
    #[webapi(slot = crate::context_bootstrap::SIMPLE_EVENT_TARGET_SLOT, value = "__moliServiceWorkerRegistrationEvents")]
    event_target_slot: (),
    #[webapi(slot = crate::context_bootstrap::SIMPLE_EVENT_TARGET_ORDERED_HANDLERS_SLOT, init = true)]
    ordered_handlers: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::ServiceWorker,)]
struct ServiceWorkerGlobalServiceWorkerDeclaration {
    #[webapi(slot = "__moliServiceWorkerScriptURL")]
    script_url: String,
    #[webapi(slot = "__moliServiceWorkerState")]
    state: String,
    #[webapi(slot = crate::context_bootstrap::SIMPLE_EVENT_TARGET_SLOT, value = "__moliServiceWorkerWorkerEvents")]
    event_target_slot: (),
    #[webapi(slot = crate::context_bootstrap::SIMPLE_EVENT_TARGET_ORDERED_HANDLERS_SLOT, init = true)]
    ordered_handlers: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::SyncManager)]
struct ServiceWorkerGlobalSyncManagerDeclaration {}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::PeriodicSyncManager)]
struct ServiceWorkerGlobalPeriodicSyncManagerDeclaration {}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::PushManager)]
struct ServiceWorkerGlobalPushManagerDeclaration {}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::NavigationPreloadManager)]
struct ServiceWorkerGlobalNavigationPreloadManagerDeclaration {}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::PushSubscription)]
struct ServiceWorkerPushSubscriptionDeclaration<'scope> {
    #[webapi(slot = "__moliPushSubscriptionEndpoint")]
    endpoint: String,
    #[webapi(slot = "__moliPushSubscriptionExpirationTime")]
    expiration_time: v8::Local<'scope, v8::Value>,
    #[webapi(slot = "__moliPushSubscriptionOptions")]
    options: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::PushSubscriptionOptions)]
struct ServiceWorkerPushSubscriptionOptionsDeclaration<'scope> {
    #[webapi(slot = "__moliPushSubscriptionOptionsUserVisibleOnly")]
    user_visible_only: bool,
    #[webapi(slot = "__moliPushSubscriptionOptionsApplicationServerKey")]
    application_server_key: v8::Local<'scope, v8::Value>,
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct WorkerNavigationPreloadStateDeclaration {
    #[webapi(data_property, enumerable)]
    enabled: bool,

    #[webapi(data_property = "headerValue", enumerable)]
    header_value: String,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::Client)]
pub(in crate::worker) struct ServiceWorkerBaseClientDeclaration<'scope> {
    #[webapi(slot = SERVICE_WORKER_CLIENT_EXPOSED_ID_SLOT)]
    id: String,

    #[webapi(slot = SERVICE_WORKER_CLIENT_URL_SLOT)]
    url: v8::Local<'scope, v8::String>,

    #[webapi(slot = SERVICE_WORKER_CLIENT_TYPE_SLOT)]
    client_type: &'static str,

    #[webapi(slot = SERVICE_WORKER_CLIENT_FRAME_TYPE_SLOT)]
    frame_type: &'static str,
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::WindowClient)]
pub(in crate::worker) struct ServiceWorkerWindowClientDeclaration<'scope> {
    #[webapi(slot = SERVICE_WORKER_CLIENT_EXPOSED_ID_SLOT)]
    id: String,

    #[webapi(slot = SERVICE_WORKER_CLIENT_URL_SLOT)]
    url: v8::Local<'scope, v8::String>,

    #[webapi(slot = SERVICE_WORKER_CLIENT_TYPE_SLOT)]
    client_type: &'static str,

    #[webapi(slot = SERVICE_WORKER_CLIENT_FRAME_TYPE_SLOT)]
    frame_type: &'static str,

    #[webapi(slot = SERVICE_WORKER_CLIENT_VISIBILITY_STATE_SLOT)]
    visibility_state: &'static str,

    #[webapi(slot = SERVICE_WORKER_CLIENT_FOCUSED_SLOT)]
    focused: bool,
}

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "BackgroundSyncOptions")]
struct BackgroundSyncOptions {
    #[webidl(
        name = "minInterval",
        converter = "enforce_range_unsigned_long_long",
        default = 0
    )]
    min_interval: u64,
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "ServiceWorkerRegistration", enumerable)]
struct WorkerServiceWorkerRegistrationPrototypeDeclaration {
    #[webapi(accessor_property = "installing", getter = service_worker_registration_installing_getter, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance)]
    installing: (),
    #[webapi(accessor_property = "waiting", getter = service_worker_registration_waiting_getter, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance)]
    waiting: (),
    #[webapi(accessor_property = "active", getter = service_worker_registration_active_getter, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance)]
    active: (),
    #[webapi(accessor_property = "navigationPreload", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, data = v8str(scope, "__moliServiceWorkerRegistrationNavigationPreload"))]
    navigation_preload: (),
    #[webapi(accessor_property = "scope", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, data = v8str(scope, "__moliServiceWorkerRegistrationScope"))]
    scope: (),
    #[webapi(accessor_property = "updateViaCache", getter = worker_service_worker_update_via_cache_getter, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance)]
    update_via_cache: (),
    #[webapi(accessor_property = "onupdatefound", getter = worker_service_worker_handler_getter, setter = worker_service_worker_handler_setter, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, data = v8str(scope, "updatefound"))]
    onupdatefound: (),
    #[webapi(method = "unregister", callback = service_worker_registration_unregister_callback, length = 0, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, returns_promise)]
    unregister: (),
    #[webapi(method = "update", callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, length = 0, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, returns_promise, data = v8str(scope, "ServiceWorkerRegistration"))]
    update: (),
    #[webapi(accessor_property = "paymentManager", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "ServiceWorkerRegistration"))]
    payment_manager: (),
    #[webapi(accessor_property = "backgroundFetch", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "ServiceWorkerRegistration"))]
    background_fetch: (),
    #[webapi(accessor_property = "periodicSync", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, data = v8str(scope, "__moliServiceWorkerRegistrationPeriodicSync"))]
    periodic_sync: (),
    #[webapi(accessor_property = "sync", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, data = v8str(scope, "__moliServiceWorkerRegistrationSync"))]
    sync: (),
    #[webapi(accessor_property = "cookies", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = v8str(scope, "ServiceWorkerRegistration"))]
    cookies: (),
    #[webapi(accessor_property = "pushManager", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, data = v8str(scope, "__moliServiceWorkerRegistrationPushManager"))]
    push_manager: (),
    #[webapi(method = "getNotifications", callback = service_worker_registration_get_notifications_callback, length = 0, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, returns_promise)]
    get_notifications: (),
    #[webapi(method = "showNotification", callback = service_worker_registration_show_notification_callback, length = 1, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, returns_promise)]
    show_notification: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "ServiceWorker", enumerable)]
struct WorkerServiceWorkerPrototypeDeclaration {
    #[webapi(accessor_property = "scriptURL", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::ServiceWorker::is_instance, data = v8str(scope, "__moliServiceWorkerScriptURL"))]
    script_url: (),
    #[webapi(accessor_property = "state", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::ServiceWorker::is_instance, data = v8str(scope, "__moliServiceWorkerState"))]
    state: (),
    #[webapi(accessor_property = "onstatechange", getter = worker_service_worker_handler_getter, setter = worker_service_worker_handler_setter, receiver = web_api_interfaces::ServiceWorker::is_instance, data = v8str(scope, "statechange"))]
    onstatechange: (),
    #[webapi(method = "postMessage", callback = service_worker_worker_post_message_callback, length = 1, receiver = web_api_interfaces::ServiceWorker::is_instance)]
    post_message: (),
    #[webapi(accessor_property = "onerror", getter = worker_service_worker_handler_getter, setter = worker_service_worker_handler_setter, receiver = web_api_interfaces::ServiceWorker::is_instance, data = v8str(scope, "error"))]
    onerror: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "Client", enumerable)]
struct WorkerClientPrototypeDeclaration {
    #[webapi(accessor_property = "url", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::Client::is_instance, data = v8str(scope, SERVICE_WORKER_CLIENT_URL_SLOT))]
    url: (),
    #[webapi(accessor_property = "id", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::Client::is_instance, data = v8str(scope, SERVICE_WORKER_CLIENT_EXPOSED_ID_SLOT))]
    id: (),
    #[webapi(accessor_property = "type", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::Client::is_instance, data = v8str(scope, SERVICE_WORKER_CLIENT_TYPE_SLOT))]
    client_type: (),
    #[webapi(accessor_property = "frameType", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::Client::is_instance, data = v8str(scope, SERVICE_WORKER_CLIENT_FRAME_TYPE_SLOT))]
    frame_type: (),
    #[webapi(method = "postMessage", callback = service_worker_client_post_message_callback, length = 1, receiver = web_api_interfaces::Client::is_instance)]
    post_message: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "WindowClient", enumerable)]
struct WorkerWindowClientPrototypeDeclaration {
    #[webapi(accessor_property = "visibilityState", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::WindowClient::is_instance, data = v8str(scope, SERVICE_WORKER_CLIENT_VISIBILITY_STATE_SLOT))]
    visibility_state: (),
    #[webapi(accessor_property = "focused", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::WindowClient::is_instance, data = v8str(scope, SERVICE_WORKER_CLIENT_FOCUSED_SLOT))]
    focused: (),
    #[webapi(method = "focus", callback = service_worker_window_client_focus_callback, length = 0, receiver = web_api_interfaces::WindowClient::is_instance, returns_promise)]
    focus: (),
    #[webapi(method = "navigate", callback = service_worker_window_client_navigate_callback, length = 1, receiver = web_api_interfaces::WindowClient::is_instance, returns_promise)]
    navigate: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "SyncManager", enumerable)]
struct WorkerSyncManagerPrototypeDeclaration {
    #[webapi(method = "getTags", callback = service_worker_sync_manager_get_tags_callback, length = 0, receiver = web_api_interfaces::SyncManager::is_instance, returns_promise)]
    get_tags: (),
    #[webapi(method = "register", callback = service_worker_sync_manager_register_callback, length = 1, receiver = web_api_interfaces::SyncManager::is_instance, returns_promise)]
    register: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "PeriodicSyncManager", enumerable)]
struct WorkerPeriodicSyncManagerPrototypeDeclaration {
    #[webapi(method = "getTags", callback = service_worker_periodic_sync_manager_get_tags_callback, length = 0, receiver = web_api_interfaces::PeriodicSyncManager::is_instance, returns_promise)]
    get_tags: (),
    #[webapi(method = "register", callback = service_worker_periodic_sync_manager_register_callback, length = 1, receiver = web_api_interfaces::PeriodicSyncManager::is_instance, returns_promise)]
    register: (),
    #[webapi(method = "unregister", callback = service_worker_periodic_sync_manager_unregister_callback, length = 1, receiver = web_api_interfaces::PeriodicSyncManager::is_instance, returns_promise)]
    unregister: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "PushManager", enumerable)]
struct WorkerPushManagerPrototypeDeclaration {
    #[webapi(method = "getSubscription", callback = service_worker_push_manager_get_subscription_callback, length = 0, receiver = web_api_interfaces::PushManager::is_instance, returns_promise)]
    get_subscription: (),
    #[webapi(method = "permissionState", callback = service_worker_push_manager_permission_state_callback, length = 0, receiver = web_api_interfaces::PushManager::is_instance, returns_promise)]
    permission_state: (),
    #[webapi(method = "subscribe", callback = service_worker_push_manager_subscribe_callback, length = 0, receiver = web_api_interfaces::PushManager::is_instance, returns_promise)]
    subscribe: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "NavigationPreloadManager", enumerable)]
struct WorkerNavigationPreloadManagerPrototypeDeclaration {
    #[webapi(method = "disable", callback = service_worker_navigation_preload_manager_disable_callback, length = 0, receiver = web_api_interfaces::NavigationPreloadManager::is_instance, returns_promise)]
    disable: (),
    #[webapi(method = "enable", callback = service_worker_navigation_preload_manager_enable_callback, length = 0, receiver = web_api_interfaces::NavigationPreloadManager::is_instance, returns_promise)]
    enable: (),
    #[webapi(method = "getState", callback = service_worker_navigation_preload_manager_get_state_callback, length = 0, receiver = web_api_interfaces::NavigationPreloadManager::is_instance, returns_promise)]
    get_state: (),
    #[webapi(method = "setHeaderValue", callback = service_worker_navigation_preload_manager_set_header_value_callback, length = 1, receiver = web_api_interfaces::NavigationPreloadManager::is_instance, returns_promise)]
    set_header_value: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "PushSubscription", enumerable)]
struct WorkerPushSubscriptionPrototypeDeclaration {
    #[webapi(accessor_property = "endpoint", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::PushSubscription::is_instance, data = v8str(scope, "__moliPushSubscriptionEndpoint"))]
    endpoint: (),
    #[webapi(accessor_property = "expirationTime", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::PushSubscription::is_instance, data = v8str(scope, "__moliPushSubscriptionExpirationTime"))]
    expiration_time: (),
    #[webapi(accessor_property = "options", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::PushSubscription::is_instance, data = v8str(scope, "__moliPushSubscriptionOptions"))]
    options: (),
    #[webapi(method = "getKey", callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, length = 1, data = v8str(scope, "PushSubscription"))]
    get_key: (),
    #[webapi(method = "toJSON", callback = service_worker_push_subscription_to_json_callback, length = 0, receiver = web_api_interfaces::PushSubscription::is_instance)]
    to_json: (),
    #[webapi(method = "unsubscribe", callback = service_worker_push_subscription_unsubscribe_callback, length = 0, receiver = web_api_interfaces::PushSubscription::is_instance, returns_promise)]
    unsubscribe: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "PushSubscriptionOptions", enumerable)]
struct WorkerPushSubscriptionOptionsPrototypeDeclaration {
    #[webapi(accessor_property = "userVisibleOnly", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::PushSubscriptionOptions::is_instance, data = v8str(scope, "__moliPushSubscriptionOptionsUserVisibleOnly"))]
    user_visible_only: (),
    #[webapi(accessor_property = "applicationServerKey", getter = worker_service_worker_value_getter, receiver = web_api_interfaces::PushSubscriptionOptions::is_instance, data = v8str(scope, "__moliPushSubscriptionOptionsApplicationServerKey"))]
    application_server_key: (),
}

#[derive(Default, WebApiObject)]
#[webapi(fragment, prototype = "Function", enumerable)]
struct WorkerPushManagerConstructorDeclaration {
    #[webapi(accessor_property = "supportedContentEncodings", getter = crate::context_bootstrap::bulk_surface::frozen_strings_getter_callback, data = v8str(scope, "aes128gcm,aesgcm"))]
    supported_content_encodings: (),
}

/// 参数为作用域、原 Realm 构造器和接口名；按完整声明安装 Worker 回调，返回 Result，绑定失败报错，每个原型只安装一次。
pub(super) fn install_worker_service_worker_prototype<'s>(scope: &mut v8::PinScope<'s, '_>, constructor: v8::Local<'s, v8::Object>, name: &str) -> Result<()> {
    if !matches!(name, "ServiceWorkerRegistration" | "ServiceWorker" | "SyncManager" | "PeriodicSyncManager" | "PushManager" | "NavigationPreloadManager" | "PushSubscription" | "PushSubscriptionOptions" | "Clients" | "Client" | "WindowClient") { return Ok(()); }
    let prototype = constructor.get(scope, v8str(scope, "prototype").into()).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()).ok_or_else(|| anyhow!("{name} constructor prototype missing"))?;
    if matches!(name, "ServiceWorkerRegistration" | "ServiceWorker") {
        let event_target_constructor = global_constructor_object(scope, "EventTarget")
            .ok_or_else(|| anyhow!("EventTarget constructor is unavailable in Worker Realm"))?;
        let event_target_prototype = global_constructor_prototype(scope, "EventTarget")
            .ok_or_else(|| anyhow!("EventTarget prototype is unavailable in Worker Realm"))?;
        if constructor.set_prototype(scope, event_target_constructor.into()) != Some(true)
            || prototype.set_prototype(scope, event_target_prototype.into()) != Some(true)
        {
            return Err(anyhow!("failed to install {name} EventTarget inheritance"));
        }
    }
    crate::util::seal_constructor_prototype(scope, constructor, prototype);
    if let Some(slot) = service_worker_interface_prototype_slot(name) {
        let global = scope.get_current_context().global(scope);
        set_private_value(scope, global, slot, prototype.into());
    }
    if get_private_value(scope, prototype, "__moliWorkerServiceWorkerBindings").is_some() { return Ok(()); }
    match name {
        "ServiceWorkerRegistration" => WorkerServiceWorkerRegistrationPrototypeDeclaration::default().initialize(scope, prototype)?,
        "ServiceWorker" => WorkerServiceWorkerPrototypeDeclaration::default().initialize(scope, prototype)?,
        "SyncManager" => WorkerSyncManagerPrototypeDeclaration::default().initialize(scope, prototype)?,
        "PeriodicSyncManager" => WorkerPeriodicSyncManagerPrototypeDeclaration::default().initialize(scope, prototype)?,
        "PushManager" => WorkerPushManagerPrototypeDeclaration::default().initialize(scope, prototype)?,
        "NavigationPreloadManager" => WorkerNavigationPreloadManagerPrototypeDeclaration::default().initialize(scope, prototype)?,
        "PushSubscription" => WorkerPushSubscriptionPrototypeDeclaration::default().initialize(scope, prototype)?,
        "PushSubscriptionOptions" => WorkerPushSubscriptionOptionsPrototypeDeclaration::default().initialize(scope, prototype)?,
        "Clients" => WorkerClientsPrototypeDeclaration::default().initialize(scope, prototype)?,
        "Client" => WorkerClientPrototypeDeclaration::default().initialize(scope, prototype)?,
        "WindowClient" => WorkerWindowClientPrototypeDeclaration::default().initialize(scope, prototype)?,
        _ => return Ok(()),
    }
    if name == "PushManager" { WorkerPushManagerConstructorDeclaration::default().initialize(scope, constructor)?; }
    crate::context_bootstrap::exposed_interfaces::settle_member_order(scope, prototype, name);
    set_private_value(scope, prototype, "__moliWorkerServiceWorkerBindings", v8::Boolean::new(scope, true).into());
    Ok(())
}

fn service_worker_interface_prototype_slot(name: &str) -> Option<&'static str> {
    match name {
        "ServiceWorkerRegistration" => Some("__lmWorkerServiceWorkerRegistrationPrototype"),
        "ServiceWorker" => Some("__lmWorkerServiceWorkerPrototype"),
        "SyncManager" => Some("__lmWorkerSyncManagerPrototype"),
        "PeriodicSyncManager" => Some("__lmWorkerPeriodicSyncManagerPrototype"),
        "PushManager" => Some("__lmWorkerPushManagerPrototype"),
        "NavigationPreloadManager" => Some("__lmWorkerNavigationPreloadManagerPrototype"),
        "PushSubscription" => Some("__lmWorkerPushSubscriptionPrototype"),
        "PushSubscriptionOptions" => Some("__lmWorkerPushSubscriptionOptionsPrototype"),
        "Clients" => Some(SERVICE_WORKER_CLIENTS_PROTOTYPE_SLOT),
        "Client" => Some(SERVICE_WORKER_CLIENT_PROTOTYPE_SLOT),
        "WindowClient" => Some(SERVICE_WORKER_WINDOW_CLIENT_PROTOTYPE_SLOT),
        _ => None,
    }
}

fn set_service_worker_interface_prototype<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    name: &str,
) -> Result<()> {
    let slot = service_worker_interface_prototype_slot(name)
        .ok_or_else(|| anyhow!("unknown Worker interface prototype `{name}`"))?;
    let global = scope.get_current_context().global(scope);
    let prototype = get_private_value(scope, global, slot)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .ok_or_else(|| anyhow!("Worker interface prototype `{name}` was not cached"))?;
    if object.set_prototype(scope, prototype.into()) != Some(true) {
        return Err(anyhow!("failed to set Worker interface prototype `{name}`"));
    }
    Ok(())
}

/// 参数为作用域、槽名 data 的合法 receiver 与返回句柄；返回实例私有值，缺槽抛 TypeError，不能使用 Window host 回调。
fn worker_service_worker_value_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let key = args.data().to_rust_string_lossy(scope);
    let Some(value) = get_private_value(scope, args.this(), &key) else { throw_type_error(scope, "Illegal invocation"); return; };
    rv.set(value);
}

/// 参数为作用域、合法 registration receiver 与返回句柄；读取本 Worker 注册快照，缺 runtime 返回默认 imports，无 Rust 错误。
fn worker_service_worker_update_via_cache_getter<'s>(scope: &mut v8::PinScope<'s, '_>, _args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let value = service_worker_runtime_identity(scope).and_then(|(id, _, _)| worker_service_worker_runtime(scope).and_then(|runtime| runtime.registration_snapshot_by_id(id))).map(|snapshot| snapshot.update_via_cache().as_str()).unwrap_or("imports");
    rv.set(v8str(scope, value).into());
}

/// 参数为内部事件名；返回静态处理器槽，未知事件返回 None，供 Worker 有序事件派发使用。
fn worker_service_worker_handler_slot(event: &str) -> Option<&'static str> {
    match event { "updatefound" => Some("__moliServiceWorkerOnUpdateFound"), "statechange" => Some("__moliServiceWorkerOnStateChange"), "error" => Some("__moliServiceWorkerOnError"), _ => None }
}

/// 参数为作用域、事件名 data 的合法 receiver 与返回句柄；返回处理器或 null，无 Rust 错误，保留实例处理器身份。
fn worker_service_worker_handler_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let event = args.data().to_rust_string_lossy(scope);
    let Some(key) = worker_service_worker_handler_slot(&event) else { return; };
    rv.set(get_private_value(scope, args.this(), key).unwrap_or_else(|| v8::null(scope).into()));
}

/// 参数为作用域、事件名 data 的合法 receiver 与返回句柄；保存处理器及派发顺序，无返回值或 Rust 错误，使用原 Worker 监听器槽。
fn worker_service_worker_handler_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let event = args.data().to_rust_string_lossy(scope);
    let Some(key) = worker_service_worker_handler_slot(&event) else { return; };
    let value = if args.get(0).is_object() { args.get(0) } else { v8::null(scope).into() };
    set_private_value(scope, args.this(), key, value);
    let slot = if event == "updatefound" { "__moliServiceWorkerRegistrationEvents" } else { SERVICE_WORKER_WORKER_EVENTS_SLOT };
    simple_object_event_set_ordered_handler(scope, args.this(), slot, &event, key, value.is_object());
}
