#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ServiceWorkerRegistration, enumerable)]
struct ServiceWorkerRegistrationPrototypeDeclaration {
    #[webapi(accessor_property = "installing", getter = service_worker_registration_installing_getter_callback, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance)]
    installing: (),
    #[webapi(accessor_property = "waiting", getter = service_worker_registration_waiting_getter_callback, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance)]
    waiting: (),
    #[webapi(accessor_property = "active", getter = service_worker_registration_active_getter_callback, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance)]
    active: (),
    #[webapi(accessor_property = "navigationPreload", getter = service_worker_value_getter_callback, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, data = crate::util::v8str(scope, "__moliServiceWorkerRegistrationNavigationPreload"))]
    navigation_preload: (),
    #[webapi(accessor_property = "scope", getter = service_worker_value_getter_callback, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, data = crate::util::v8str(scope, "__moliServiceWorkerRegistrationScope"))]
    scope: (),
    #[webapi(accessor_property = "updateViaCache", getter = service_worker_value_getter_callback, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, data = crate::util::v8str(scope, "__moliServiceWorkerRegistrationUpdateViaCache"))]
    update_via_cache: (),
    #[webapi(accessor_property = "onupdatefound", getter = service_worker_handler_getter_callback, setter = service_worker_handler_setter_callback, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, data = crate::util::v8str(scope, "updatefound"))]
    onupdatefound: (),
    #[webapi(method = "unregister", callback = navigator_service_worker_unregister_callback, length = 0, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, returns_promise)]
    unregister: (),
    #[webapi(method = "update", callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, length = 0, data = crate::util::v8str(scope, "ServiceWorkerRegistration"), returns_promise)]
    update: (),
    #[webapi(accessor_property = "paymentManager", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ServiceWorkerRegistration"))]
    payment_manager: (),
    #[webapi(accessor_property = "backgroundFetch", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ServiceWorkerRegistration"))]
    background_fetch: (),
    #[webapi(accessor_property = "periodicSync", getter = service_worker_value_getter_callback, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, data = crate::util::v8str(scope, "__moliServiceWorkerRegistrationPeriodicSync"))]
    periodic_sync: (),
    #[webapi(accessor_property = "sync", getter = service_worker_value_getter_callback, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, data = crate::util::v8str(scope, "__moliServiceWorkerRegistrationSync"))]
    sync: (),
    #[webapi(accessor_property = "cookies", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "ServiceWorkerRegistration"))]
    cookies: (),
    #[webapi(accessor_property = "pushManager", getter = service_worker_value_getter_callback, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, data = crate::util::v8str(scope, "__moliServiceWorkerRegistrationPushManager"))]
    push_manager: (),
    #[webapi(method = "getNotifications", callback = service_worker_registration_get_notifications_callback, length = 0, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, returns_promise)]
    get_notifications: (),
    #[webapi(method = "showNotification", callback = service_worker_registration_show_notification_callback, length = 1, receiver = web_api_interfaces::ServiceWorkerRegistration::is_instance, returns_promise)]
    show_notification: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ServiceWorker, enumerable)]
struct ServiceWorkerPrototypeDeclaration {
    #[webapi(accessor_property = "scriptURL", getter = service_worker_value_getter_callback, receiver = web_api_interfaces::ServiceWorker::is_instance, data = crate::util::v8str(scope, "__moliServiceWorkerScriptURL"))]
    script_url: (),
    #[webapi(accessor_property = "state", getter = service_worker_value_getter_callback, receiver = web_api_interfaces::ServiceWorker::is_instance, data = crate::util::v8str(scope, "__moliServiceWorkerState"))]
    state: (),
    #[webapi(accessor_property = "onstatechange", getter = service_worker_handler_getter_callback, setter = service_worker_handler_setter_callback, receiver = web_api_interfaces::ServiceWorker::is_instance, data = crate::util::v8str(scope, "statechange"))]
    onstatechange: (),
    #[webapi(method = "postMessage", callback = service_worker_post_message_callback, length = 1, receiver = web_api_interfaces::ServiceWorker::is_instance)]
    post_message: (),
    #[webapi(accessor_property = "onerror", getter = service_worker_handler_getter_callback, setter = service_worker_handler_setter_callback, receiver = web_api_interfaces::ServiceWorker::is_instance, data = crate::util::v8str(scope, "error"))]
    onerror: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::SyncManager, enumerable)]
struct SyncManagerPrototypeDeclaration {
    #[webapi(method = "getTags", callback = service_worker_sync_manager_get_tags_callback, length = 0, receiver = web_api_interfaces::SyncManager::is_instance, returns_promise)]
    get_tags: (),
    #[webapi(method = "register", callback = service_worker_sync_manager_register_callback, length = 1, receiver = web_api_interfaces::SyncManager::is_instance, returns_promise)]
    register: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PeriodicSyncManager, enumerable)]
struct PeriodicSyncManagerPrototypeDeclaration {
    #[webapi(method = "getTags", callback = service_worker_periodic_sync_manager_get_tags_callback, length = 0, receiver = web_api_interfaces::PeriodicSyncManager::is_instance, returns_promise)]
    get_tags: (),
    #[webapi(method = "register", callback = service_worker_periodic_sync_manager_register_callback, length = 1, receiver = web_api_interfaces::PeriodicSyncManager::is_instance, returns_promise)]
    register: (),
    #[webapi(method = "unregister", callback = service_worker_periodic_sync_manager_unregister_callback, length = 1, receiver = web_api_interfaces::PeriodicSyncManager::is_instance, returns_promise)]
    unregister: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PushManager, enumerable)]
struct PushManagerPrototypeDeclaration {
    #[webapi(method = "getSubscription", callback = service_worker_push_manager_get_subscription_callback, length = 0, receiver = web_api_interfaces::PushManager::is_instance, returns_promise)]
    get_subscription: (),
    #[webapi(method = "permissionState", callback = service_worker_push_manager_permission_state_callback, length = 0, receiver = web_api_interfaces::PushManager::is_instance, returns_promise)]
    permission_state: (),
    #[webapi(method = "subscribe", callback = service_worker_push_manager_subscribe_callback, length = 0, receiver = web_api_interfaces::PushManager::is_instance, returns_promise)]
    subscribe: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::NavigationPreloadManager, enumerable)]
struct NavigationPreloadManagerPrototypeDeclaration {
    #[webapi(method = "disable", callback = service_worker_navigation_preload_manager_disable_callback, length = 0, receiver = web_api_interfaces::NavigationPreloadManager::is_instance, returns_promise)]
    disable: (),
    #[webapi(method = "enable", callback = service_worker_navigation_preload_manager_enable_callback, length = 0, receiver = web_api_interfaces::NavigationPreloadManager::is_instance, returns_promise)]
    enable: (),
    #[webapi(method = "getState", callback = service_worker_navigation_preload_manager_get_state_callback, length = 0, receiver = web_api_interfaces::NavigationPreloadManager::is_instance, returns_promise)]
    get_state: (),
    #[webapi(method = "setHeaderValue", callback = service_worker_navigation_preload_manager_set_header_value_callback, length = 1, receiver = web_api_interfaces::NavigationPreloadManager::is_instance, returns_promise)]
    set_header_value: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PushSubscription, enumerable)]
struct PushSubscriptionPrototypeDeclaration {
    #[webapi(accessor_property = "endpoint", getter = service_worker_value_getter_callback, receiver = web_api_interfaces::PushSubscription::is_instance, data = crate::util::v8str(scope, "__moliPushSubscriptionEndpoint"))]
    endpoint: (),
    #[webapi(accessor_property = "expirationTime", getter = service_worker_value_getter_callback, receiver = web_api_interfaces::PushSubscription::is_instance, data = crate::util::v8str(scope, "__moliPushSubscriptionExpirationTime"))]
    expiration_time: (),
    #[webapi(accessor_property = "options", getter = service_worker_value_getter_callback, receiver = web_api_interfaces::PushSubscription::is_instance, data = crate::util::v8str(scope, "__moliPushSubscriptionOptions"))]
    options: (),
    #[webapi(method = "getKey", callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, length = 1, data = crate::util::v8str(scope, "PushSubscription"))]
    get_key: (),
    #[webapi(method = "toJSON", callback = service_worker_push_subscription_to_json_callback, length = 0, receiver = web_api_interfaces::PushSubscription::is_instance)]
    to_json: (),
    #[webapi(method = "unsubscribe", callback = service_worker_push_subscription_unsubscribe_callback, length = 0, receiver = web_api_interfaces::PushSubscription::is_instance, returns_promise)]
    unsubscribe: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::PushSubscriptionOptions, enumerable)]
struct PushSubscriptionOptionsPrototypeDeclaration {
    #[webapi(accessor_property = "userVisibleOnly", getter = service_worker_value_getter_callback, receiver = web_api_interfaces::PushSubscriptionOptions::is_instance, data = crate::util::v8str(scope, "__moliPushSubscriptionOptionsUserVisibleOnly"))]
    user_visible_only: (),
    #[webapi(accessor_property = "applicationServerKey", getter = service_worker_value_getter_callback, receiver = web_api_interfaces::PushSubscriptionOptions::is_instance, data = crate::util::v8str(scope, "__moliPushSubscriptionOptionsApplicationServerKey"))]
    application_server_key: (),
}

/// 参数为模板作用域、构造器及接口名；直接安装完整 ServiceWorker 原型，无返回值或 Rust 错误，实例状态保留在私有槽。
pub(in crate::context_bootstrap) fn install_service_worker_template_bindings<'s>(scope: &mut v8::PinScope<'s, '_, ()>, template: v8::Local<'s, v8::FunctionTemplate>, name: &str) {
    let prototype = template.prototype_template(scope);
    match name {
        "ServiceWorkerRegistration" => ServiceWorkerRegistrationPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "ServiceWorker" => ServiceWorkerPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "SyncManager" => SyncManagerPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "PeriodicSyncManager" => PeriodicSyncManagerPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "PushManager" => PushManagerPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "NavigationPreloadManager" => NavigationPreloadManagerPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "PushSubscription" => PushSubscriptionPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "PushSubscriptionOptions" => PushSubscriptionOptionsPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        _ => return,
    }
    if name == "PushManager" {
        let getter = v8::FunctionTemplate::builder(crate::context_bootstrap::bulk_surface::frozen_strings_getter_callback).data(v8str(scope, "aes128gcm,aesgcm").into()).length(0).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope);
        getter.set_class_name(v8str(scope, "get supportedContentEncodings"));
        template.set_accessor_property(v8str(scope, "supportedContentEncodings").into(), Some(getter), None, v8::PropertyAttribute::NONE);
    }
}

/// 参数为作用域、槽名 data 的合法 receiver 与返回句柄；返回私有状态或 undefined，无 Rust 错误，receiver 由声明校验。
fn service_worker_value_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let key = args.data().to_rust_string_lossy(scope);
    rv.set(get_private_value(scope, args.this(), &key).unwrap_or_else(|| v8::undefined(scope).into()));
}

/// 参数为内部事件名；返回事件处理器静态槽，未知事件返回 None，仅用于 ServiceWorker 原型回调。
fn service_worker_handler_slot(event: &str) -> Option<&'static str> {
    match event { "updatefound" => Some("__moliServiceWorkerOnUpdateFound"), "statechange" => Some("__moliServiceWorkerOnStateChange"), "error" => Some("__moliServiceWorkerOnError"), _ => None }
}

/// 参数为作用域、事件名 data 的合法 receiver 与返回句柄；返回处理器或 null，无 Rust 错误，保留实例处理器身份。
fn service_worker_handler_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let event = args.data().to_rust_string_lossy(scope);
    let Some(key) = service_worker_handler_slot(&event) else { return; };
    rv.set(get_private_value(scope, args.this(), key).unwrap_or_else(|| v8::null(scope).into()));
}

/// 参数为作用域、事件名 data 的合法 receiver 与返回句柄；保存处理器及派发顺序，无返回值或 Rust 错误，使用现有监听器槽。
fn service_worker_handler_setter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let event = args.data().to_rust_string_lossy(scope);
    let Some(key) = service_worker_handler_slot(&event) else { return; };
    let value = if args.get(0).is_object() { args.get(0) } else { v8::null(scope).into() };
    set_private_value(scope, args.this(), key, value);
    let slot = if event == "updatefound" { SERVICE_WORKER_REGISTRATION_EVENTS_SLOT } else { SERVICE_WORKER_WORKER_EVENTS_SLOT };
    simple_object_event_set_ordered_handler(scope, args.this(), slot, &event, key, value.is_object());
}
