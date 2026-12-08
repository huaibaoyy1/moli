use super::*;

/// 参数为作用域、Worker global、注册 ID、版本 ID 与 scope URL；安装完整本 Realm 回调并绑定运行时对象，返回 Result，分配或绑定失败报错，仅 ServiceWorker Realm 调用。
pub(super) fn install_service_worker_global_runtime<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    registration_id: crate::runtime::ServiceWorkerRegistrationId,
    version_id: crate::runtime::ServiceWorkerVersionId,
    scope_url: &Url,
) -> Result<()> {
    for name in ["ServiceWorkerRegistration", "ServiceWorker", "SyncManager", "PeriodicSyncManager", "PushManager", "NavigationPreloadManager", "PushSubscription", "PushSubscriptionOptions"] { ensure_worker_interface_constructor(scope, name)?; }
    let registration =
        build_service_worker_global_registration(scope, registration_id, version_id, scope_url)?;
    let clients = build_service_worker_clients_object(scope, global)?;
    let global_prototype = global
        .get_prototype(scope)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .ok_or_else(|| anyhow!("ServiceWorkerGlobalScope prototype is unavailable"))?;
    WorkerServiceWorkerGlobalScopePrototypeDeclaration::default()
        .initialize(scope, global_prototype)
        .map_err(|error| anyhow!("failed to install ServiceWorkerGlobalScope members: {error}"))?;
    ServiceWorkerGlobalRuntimeDeclaration::new(registration, clients)
        .initialize(scope, global)
        .map_err(|error| anyhow!("failed to initialize service worker global: {error}"))
}

fn build_service_worker_clients_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) -> Result<v8::Local<'s, v8::Object>> {
    let prototype = if let Some(prototype) = get_private_value(scope, global, SERVICE_WORKER_CLIENTS_PROTOTYPE_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        prototype
    } else {
        let prototype = v8::Object::new(scope);
        WorkerClientsPrototypeDeclaration::default()
            .initialize(scope, prototype)
            .map_err(|error| anyhow!("failed to install Clients prototype: {error}"))?;
        moli_webapi_declare::define_to_string_tag(scope, prototype, "Clients");
        set_private_value(scope, global, SERVICE_WORKER_CLIENTS_PROTOTYPE_SLOT, prototype.into());
        prototype
    };
    let clients = v8::Object::new(scope);
    if clients.set_prototype(scope, prototype.into()) != Some(true) {
        return Err(anyhow!("failed to set Clients prototype"));
    }
    ServiceWorkerClientsDeclaration::default()
        .initialize(scope, clients)
        .map_err(|error| anyhow!("failed to initialize Clients native brand: {error}"))?;
    Ok(clients)
}

fn build_service_worker_global_registration<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    registration_id: crate::runtime::ServiceWorkerRegistrationId,
    version_id: crate::runtime::ServiceWorkerVersionId,
    scope_url: &Url,
) -> Result<v8::Local<'s, v8::Object>> {
    let sync_manager = ServiceWorkerGlobalSyncManagerDeclaration::new()
    .bind(scope)
    .map_err(|error| anyhow!("failed to build service worker sync manager: {error:?}"))?;
    set_service_worker_interface_prototype(scope, sync_manager, "SyncManager")?;
    let periodic_sync_manager = ServiceWorkerGlobalPeriodicSyncManagerDeclaration::new()
    .bind(scope)
    .map_err(|error| anyhow!("failed to build service worker periodic sync manager: {error:?}"))?;
    set_service_worker_interface_prototype(scope, periodic_sync_manager, "PeriodicSyncManager")?;
    let push_manager = ServiceWorkerGlobalPushManagerDeclaration::new()
    .bind(scope)
    .map_err(|error| anyhow!("failed to build service worker push manager: {error:?}"))?;
    set_service_worker_interface_prototype(scope, push_manager, "PushManager")?;
    let navigation_preload =
        build_service_worker_global_navigation_preload_manager(scope, scope_url)?;
    let registration = ServiceWorkerGlobalRegistrationDeclaration::new(scope_url.as_str().to_owned(), sync_manager, periodic_sync_manager, push_manager, navigation_preload)
    .bind(scope)
    .map_err(|error| anyhow!("failed to build service worker registration: {error:?}"))?;
    set_service_worker_interface_prototype(scope, registration, "ServiceWorkerRegistration")?;
    let scope_value = v8_string(scope, scope_url.as_str())
        .ok_or_else(|| anyhow!("failed to allocate service worker registration scope"))?;
    set_private_value(
        scope,
        registration,
        SERVICE_WORKER_REGISTRATION_SCOPE_SLOT,
        scope_value.into(),
    );
    let registration_id_value = v8::BigInt::new_from_u64(scope, registration_id.as_u64());
    set_private_value(
        scope,
        registration,
        SERVICE_WORKER_REGISTRATION_ID_SLOT,
        registration_id_value.into(),
    );
    let version_id_value = v8::BigInt::new_from_u64(scope, version_id.as_u64());
    set_private_value(
        scope,
        registration,
        SERVICE_WORKER_VERSION_ID_SLOT,
        version_id_value.into(),
    );
    Ok(registration)
}

fn build_service_worker_global_navigation_preload_manager<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    scope_url: &Url,
) -> Result<v8::Local<'s, v8::Object>> {
    ensure_worker_interface_constructor(scope, "NavigationPreloadManager")?;
    let navigation_preload = ServiceWorkerGlobalNavigationPreloadManagerDeclaration::new()
    .bind(scope)
    .map_err(|error| anyhow!("failed to build navigation preload manager: {error:?}"))?;
    set_service_worker_interface_prototype(scope, navigation_preload, "NavigationPreloadManager")?;
    let scope_value = v8_string(scope, scope_url.as_str())
        .ok_or_else(|| anyhow!("failed to allocate navigation preload registration scope"))?;
    set_private_value(
        scope,
        navigation_preload,
        SERVICE_WORKER_NAVIGATION_PRELOAD_MANAGER_SCOPE_SLOT,
        scope_value.into(),
    );
    Ok(navigation_preload)
}

enum ServiceWorkerRegistrationWorkerPhase {
    Installing,
    Waiting,
    Active,
}

pub(super) fn service_worker_registration_installing_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(service_worker_registration_worker_value(
        scope,
        ServiceWorkerRegistrationWorkerPhase::Installing,
    ));
}

pub(super) fn service_worker_registration_waiting_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(service_worker_registration_worker_value(
        scope,
        ServiceWorkerRegistrationWorkerPhase::Waiting,
    ));
}

pub(super) fn service_worker_registration_active_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set(service_worker_registration_worker_value(
        scope,
        ServiceWorkerRegistrationWorkerPhase::Active,
    ));
}

fn service_worker_registration_worker_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    phase: ServiceWorkerRegistrationWorkerPhase,
) -> v8::Local<'s, v8::Value> {
    let Some((registration_id, _, _)) = service_worker_runtime_identity(scope) else {
        return v8::null(scope).into();
    };
    let Some(snapshot) = worker_service_worker_runtime(scope)
        .and_then(|runtime| runtime.registration_snapshot_by_id(registration_id))
    else {
        return v8::null(scope).into();
    };
    let version = match phase {
        ServiceWorkerRegistrationWorkerPhase::Installing => snapshot.installing(),
        ServiceWorkerRegistrationWorkerPhase::Waiting => snapshot.waiting(),
        ServiceWorkerRegistrationWorkerPhase::Active => snapshot.active(),
    };
    version
        .and_then(|version| build_service_worker_global_service_worker(scope, version).ok())
        .map(Into::into)
        .unwrap_or_else(|| v8::null(scope).into())
}

pub(in crate::worker) fn build_service_worker_global_service_worker<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    version: &crate::service_worker_runtime::ServiceWorkerVersionSnapshot,
) -> Result<v8::Local<'s, v8::Object>> {
    ensure_worker_interface_constructor(scope, "ServiceWorker")?;
    let worker = ServiceWorkerGlobalServiceWorkerDeclaration::new(version.script_url().as_str().to_owned(), version.state().to_owned())
    .bind(scope)
    .map_err(|error| anyhow!("failed to build worker ServiceWorker object: {error:?}"))?;
    set_service_worker_interface_prototype(scope, worker, "ServiceWorker")?;
    let version_id_value = v8::BigInt::new_from_u64(scope, version.version_id().as_u64());
    set_private_value(
        scope,
        worker,
        SERVICE_WORKER_VERSION_ID_SLOT,
        version_id_value.into(),
    );
    Ok(worker)
}

