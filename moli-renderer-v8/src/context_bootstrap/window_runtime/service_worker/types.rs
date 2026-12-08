use super::*;
use crate::context_bootstrap::navigator_runtime::{
    SERVICE_WORKER_OWNER_TOKEN_SLOT, service_worker_owner_token_value,
};
use crate::document_runtime::DomHandle;
use crate::native_bridge::OwnerDispatchScope;
use crate::service_worker_runtime::{
    ServiceWorkerNavigationPreloadState, ServiceWorkerNavigationPreloadStateError,
    ServiceWorkerRegistrationError, ServiceWorkerUpdateViaCache,
};
use crate::util::{get_private_value, set_private_value};
use crate::web_api_interfaces;
use crate::webidl;
use crate::worker::WorkerScriptKind;
use moli_webapi_declare::{ObjectLiteralDeclaration, WebApiFunctionTemplate, WebApiObject, WebApiObjectDeclaration};

const SERVICE_WORKER_REGISTRATION_SCOPE_SLOT: &str = "__moliServiceWorkerRegistrationScope";
const SERVICE_WORKER_REGISTRATION_EVENTS_SLOT: &str = "__moliServiceWorkerRegistrationEvents";
const SERVICE_WORKER_REGISTRATION_WORKER_SLOT: &str = "__moliServiceWorkerRegistrationWorker";
const SERVICE_WORKER_REGISTRATION_WORKERS_SLOT: &str = "__moliServiceWorkerRegistrationWorkers";
const SERVICE_WORKER_SYNC_MANAGER_SCOPE_SLOT: &str = "__moliServiceWorkerSyncManagerScope";
const SERVICE_WORKER_PERIODIC_SYNC_MANAGER_SCOPE_SLOT: &str =
    "__moliServiceWorkerPeriodicSyncManagerScope";
const SERVICE_WORKER_PUSH_MANAGER_SCOPE_SLOT: &str = "__moliServiceWorkerPushManagerScope";
const SERVICE_WORKER_PUSH_SUBSCRIPTION_SCOPE_SLOT: &str =
    "__moliServiceWorkerPushSubscriptionScope";
const SERVICE_WORKER_NAVIGATION_PRELOAD_MANAGER_SCOPE_SLOT: &str =
    "__moliServiceWorkerNavigationPreloadManagerScope";
const SERVICE_WORKER_WORKER_EVENTS_SLOT: &str = "__moliServiceWorkerEvents";
const SERVICE_WORKER_WORKER_REGISTRATION_SLOT: &str = "__moliServiceWorkerWorkerRegistration";
const SERVICE_WORKER_WORKER_VERSION_ID_SLOT: &str = "__moliServiceWorkerVersionId";
const SERVICE_WORKER_CONTAINER_ONMESSAGE_SLOT: &str = "__moliServiceWorkerContainerOnmessage";
const SERVICE_WORKER_CONTAINER_ONMESSAGEERROR_SLOT: &str =
    "__moliServiceWorkerContainerOnmessageerror";
const SERVICE_WORKER_CONTAINER_ONCONTROLLERCHANGE_SLOT: &str =
    "__moliServiceWorkerContainerOncontrollerchange";
const SERVICE_WORKER_CONTAINER_LISTENERS_SLOT: &str = "__moliServiceWorkerContainerEvents";
const SERVICE_WORKER_CONTAINER_REGISTRATIONS_SLOT: &str =
    "__moliServiceWorkerContainerRegistrations";
const SERVICE_WORKER_CONTAINER_CONTROLLER_SLOT: &str = "__moliServiceWorkerContainerController";
const SERVICE_WORKER_CONTAINER_READY_SLOT: &str = "__moliServiceWorkerContainerReady";

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::ServiceWorkerRegistration)]
struct ServiceWorkerRegistrationObjectDeclaration<'scope> {
    #[webapi(slot = "__moliServiceWorkerRegistrationScope")]
    scope: String,
    #[webapi(slot = "__moliServiceWorkerRegistrationUpdateViaCache")]
    update_via_cache: &'static str,
    #[webapi(slot = "__moliServiceWorkerRegistrationSync")]
    sync: Option<v8::Local<'scope, v8::Object>>,
    #[webapi(slot = "__moliServiceWorkerRegistrationPeriodicSync")]
    periodic_sync: Option<v8::Local<'scope, v8::Object>>,
    #[webapi(slot = "__moliServiceWorkerRegistrationPushManager")]
    push_manager: Option<v8::Local<'scope, v8::Object>>,
    #[webapi(slot = "__moliServiceWorkerRegistrationNavigationPreload")]
    navigation_preload: Option<v8::Local<'scope, v8::Object>>,
    #[webapi(slot = SIMPLE_EVENT_TARGET_ORDERED_HANDLERS_SLOT, init = true)]
    ordered_handlers: (),
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct ServiceWorkerNavigationPreloadStateDeclaration {
    #[webapi(data_property, enumerable)]
    enabled: bool,

    #[webapi(data_property = "headerValue", enumerable)]
    header_value: String,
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
#[webapi(interface = web_api_interfaces::SyncManager)]
struct ServiceWorkerSyncManagerDeclaration {}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::PeriodicSyncManager)]
struct ServiceWorkerPeriodicSyncManagerDeclaration {}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::PushManager)]
struct ServiceWorkerPushManagerDeclaration {}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::NavigationPreloadManager)]
struct ServiceWorkerNavigationPreloadManagerDeclaration {}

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
#[webapi(interface = web_api_interfaces::ServiceWorker)]
struct ServiceWorkerObjectDeclaration {
    #[webapi(slot = "__moliServiceWorkerScriptURL")]
    script_url: String,
    #[webapi(slot = "__moliServiceWorkerState")]
    state: &'static str,
    #[webapi(slot = SIMPLE_EVENT_TARGET_ORDERED_HANDLERS_SLOT, init = true)]
    ordered_handlers: (),
}

fn bind_declared_service_worker_object<'s, D>(
    scope: &mut v8::PinScope<'s, '_>,
    declaration: &D,
) -> v8::Local<'s, v8::Object>
where
    D: WebApiObjectDeclaration<'s>,
{
    match declaration.bind(scope) {
        Ok(object) => object,
        Err(_) => {
            let object = v8::Object::new(scope);
            let _ = declaration.initialize(scope, object);
            object
        }
    }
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

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "RegistrationOptions")]
struct ServiceWorkerRegistrationOptions {
    #[webidl(name = "scope", converter = "usv_string")]
    requested_scope: Option<String>,

    #[webidl(
        name = "type",
        converter = "enum",
        default = WorkerScriptKind::Classic
    )]
    script_kind: WorkerScriptKind,

    #[webidl(
        name = "updateViaCache",
        converter = "enum",
        default = ServiceWorkerUpdateViaCache::Imports
    )]
    update_via_cache: ServiceWorkerUpdateViaCache,
}

impl Default for ServiceWorkerRegistrationOptions {
    fn default() -> Self {
        Self {
            requested_scope: None,
            script_kind: WorkerScriptKind::Classic,
            update_via_cache: ServiceWorkerUpdateViaCache::Imports,
        }
    }
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "ServiceWorkerContainer.getRegistration")]
struct ServiceWorkerGetRegistrationArgs {
    #[webidl(name = "clientURL", converter = "usv_string", default = "")]
    client_url: String,
}

#[derive(Clone, Copy)]
enum ServiceWorkerRegistrationPhase<'a> {
    Snapshot(&'a crate::service_worker_runtime::ServiceWorkerRegistrationSnapshot),
}

