/// 参数为作用域、构造器模板及接口名；按源码序列安装成员，无返回值或 Rust 错误，不能改变实例私有状态。
pub(in crate::context_bootstrap) fn install_navigator_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    crate::context_bootstrap::window_runtime::install_navigator_subobject_template_bindings(
        scope,
        template,
        interface_name,
    );
    install_clipboard_template_bindings(scope, template, interface_name);
    install_geolocation_template_bindings(scope, template, interface_name);
    install_navigator_collection_template_bindings(scope, template, interface_name);
    install_media_capabilities_template_bindings(scope, template, interface_name);
    let prototype = template.prototype_template(scope);
    match interface_name {
        "MediaDevices" | "MediaDeviceInfo" | "InputDeviceInfo" => {
            install_media_devices_template_bindings(scope, template, interface_name)
        }
        "Navigator" => {
            NavigatorPrototypeDeclaration::initialize_prototype_template(scope, prototype);
            NavigatorExtraMethodsDeclaration::initialize_prototype_template(scope, prototype);
        }
        "WorkerNavigator" => {
            WorkerNavigatorRuntimeDataPrototypeDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "UserActivation" => {
            UserActivationPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "NetworkInformation" => {
            NetworkInformationPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "Permissions" => {
            PermissionsPrototypeMethodsDeclaration::initialize_prototype_template(scope, prototype);
        }
        "PermissionStatus" => {
            PermissionStatusPrototypeDeclaration::initialize_prototype_template(scope, prototype);
        }
        "NavigatorUAData" => {
            NavigatorUaDataPrototypeMethodsDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "ServiceWorkerContainer" => {
            ServiceWorkerContainerPrototypeDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        _ => {}
    }
}

fn filter_navigator_secure_context_exposure<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    prototype: v8::Local<'s, v8::Object>,
    secure_context: bool,
) -> Result<()> {
    if !secure_context {
        delete_object_property(scope, prototype, "clipboard")?;
        delete_object_property(scope, prototype, "mediaDevices")?;
        delete_object_property(scope, prototype, "storage")?;
        delete_object_property(scope, prototype, "storageBuckets")?;
        delete_object_property(scope, prototype, "serviceWorker")?;
        delete_object_property(scope, prototype, "userAgentData")?;
    }
    Ok(())
}

fn filter_worker_navigator_secure_context_exposure<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    prototype: v8::Local<'s, v8::Object>,
    secure_context: bool,
) -> Result<()> {
    if !secure_context {
        delete_object_property(scope, prototype, "storage")?;
        delete_object_property(scope, prototype, "storageBuckets")?;
        delete_object_property(scope, prototype, "serviceWorker")?;
        for name in ["userAgentData", "gpu", "hid", "usb", "serial", "locks"] { delete_object_property(scope, prototype, name)?; }
    }
    Ok(())
}

fn delete_object_property(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    name: &'static str,
) -> Result<()> {
    object
        .delete(scope, v8str(scope, name).into())
        .unwrap_or(false)
        .then_some(())
        .ok_or_else(|| anyhow!("failed to remove unavailable Navigator.{name} property"))
}

fn build_languages_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    languages: &[String],
) -> Result<v8::Local<'s, v8::Array>> {
    let array = serialize_v8_array(scope, languages)
        .or_else(|| serialize_v8_array(scope, [""]))
        .unwrap_or_else(|| v8::Array::new(scope, 0));
    // Navigator.languages是当前Realm的冻结快照，必须在进入缓存前冻结。
    if array.set_integrity_level(scope, v8::IntegrityLevel::Frozen) != Some(true) {
        return Err(anyhow!("failed to freeze Navigator.languages"));
    }
    Ok(array)
}

fn build_navigator_connection<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Result<v8::Local<'s, v8::Object>> {
    let connection = NavigatorConnectionDeclaration::default()
        .bind(scope)
        .map_err(|error| anyhow!("failed to bind navigator.connection object: {error}"))?;
    if let Some(profile) = crate::fingerprint_profile::profile(scope)
        && let Some(section) = profile.section("connection")
    {
        for (key, slot) in [
            ("type", "__moliNetworkInformationType"),
            ("downlinkMax", "__moliNetworkInformationDownlinkMax"),
            ("effectiveType", "__moliNetworkInformationEffectiveType"),
            ("downlink", "__moliNetworkInformationDownlink"),
            ("rtt", "__moliNetworkInformationRtt"),
        ] {
            if let Some(value) = section.get(key).and_then(|value| crate::fingerprint_profile::value(scope, value)) {
                crate::util::set_private_value(scope, connection, slot, value);
            }
        }
    }
    Ok(connection)
}

fn build_service_worker_container<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner_child: Option<DomHandle>,
    owner_popup: Option<u64>,
) -> Result<v8::Local<'s, v8::Object>> {
    let service_worker = ServiceWorkerContainerDeclaration::default()
        .bind(scope)
        .map_err(|error| anyhow!("failed to bind navigator.serviceWorker object: {error}"))?;
    let owner = owner_child
        .map(OwnerDispatchScope::Child)
        .or_else(|| owner_popup.map(OwnerDispatchScope::LightweightPopup))
        .unwrap_or(OwnerDispatchScope::Top);
    service_worker_object_set_owner_scope(scope, service_worker, owner);
    install_initial_service_worker_ready_promise(scope, service_worker);
    Ok(service_worker)
}

pub(in crate::context_bootstrap) fn service_worker_owner_token_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner: OwnerDispatchScope,
) -> v8::Local<'s, v8::Value> {
    let token = match owner {
        OwnerDispatchScope::Top => None,
        OwnerDispatchScope::Child(handle) => Some(format!("child:{}", handle.index())),
        OwnerDispatchScope::LightweightPopup(popup_id) => Some(format!("popup:{popup_id}")),
    };
    token
        .and_then(|token| v8_string(scope, &token))
        .map(v8::Local::into)
        .unwrap_or_else(|| v8::undefined(scope).into())
}

fn build_user_activation<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Result<v8::Local<'s, v8::Object>> {
    UserActivationObjectDeclaration::default()
        .bind(scope)
        .map_err(|error| anyhow!("failed to bind UserActivation object: {error}"))
}

fn build_navigator_plugin_collection_subobject<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    backing: v8::Local<'s, v8::Object>,
    requested: NavigatorSubobject,
) -> Result<v8::Local<'s, v8::Value>> {
    let collections = build_navigator_plugin_collections(scope)
        .ok_or_else(|| anyhow!("failed to build navigator plugin collections"))?;
    let mime_types: v8::Local<'s, v8::Value> = collections.mime_types.into();
    let plugins: v8::Local<'s, v8::Value> = collections.plugins.into();
    if backing.set(scope, v8str(scope, "mimeTypes").into(), mime_types) != Some(true)
        || backing.set(scope, v8str(scope, "plugins").into(), plugins) != Some(true)
    {
        return Err(anyhow!("failed to cache navigator plugin collections"));
    }
    match requested {
        NavigatorSubobject::MimeTypes => Ok(mime_types),
        NavigatorSubobject::Plugins => Ok(plugins),
        _ => Err(anyhow!(
            "navigator plugin collection builder received an unrelated subobject"
        )),
    }
}

/// 在当前所属Realm创建Navigator子对象；参数scope/backing/subobject为作用域、内部数据和目标类型，返回原生对象或数据；绑定失败返回错误，须由ensure_navigator_subobject统一缓存。
pub(super) fn build_lazy_navigator_subobject_in_current_realm<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    backing: v8::Local<'s, v8::Object>,
    subobject: NavigatorSubobject,
) -> Result<v8::Local<'s, v8::Value>> {
    let (owner_child, owner_popup) = navigator_backing_owner(scope, backing);
    let value: v8::Local<'s, v8::Value> = match subobject {
        NavigatorSubobject::Languages => {
            let languages = effective_navigator_languages(scope, backing);
            build_languages_array(scope, &languages)?.into()
        }
        NavigatorSubobject::MimeTypes | NavigatorSubobject::Plugins => {
            build_navigator_plugin_collection_subobject(scope, backing, subobject)?
        }
        NavigatorSubobject::Connection => build_navigator_connection(scope)?.into(),
        NavigatorSubobject::UserAgentData => {
            let identity = navigator_identity_from_backing(scope, backing);
            build_navigator_ua_data_object(scope, &identity).into()
        }
        NavigatorSubobject::Permissions => PermissionsObjectDeclaration::default()
            .bind(scope)
            .map_err(|error| anyhow!("failed to bind Permissions object: {error}"))?
            .into(),
        NavigatorSubobject::Storage => {
            build_storage_manager(scope, owner_child, owner_popup)?.into()
        }
        NavigatorSubobject::WebkitTemporaryStorage
        | NavigatorSubobject::WebkitPersistentStorage => {
            build_legacy_storage_quota_object(scope)?.into()
        }
        NavigatorSubobject::MediaDevices => build_media_devices_object(scope)
            .ok_or_else(|| anyhow!("failed to bind MediaDevices object"))?
            .into(),
        NavigatorSubobject::ServiceWorker => {
            build_service_worker_container(scope, owner_child, owner_popup)?.into()
        }
        NavigatorSubobject::Clipboard => build_clipboard_object(scope)?.into(),
        NavigatorSubobject::UserActivation => build_user_activation(scope)?.into(),
        NavigatorSubobject::StorageBuckets => {
            build_storage_bucket_manager(scope, owner_child, owner_popup)?.into()
        }
        NavigatorSubobject::Geolocation => {
            let secure_context =
                navigator_geolocation_secure_context_available(scope, owner_child, owner_popup);
            build_geolocation_object(scope, secure_context, owner_child)?.into()
        }
        NavigatorSubobject::MediaCapabilities => {
            let worker = get_private_value(scope, backing, WORKER_NAVIGATOR_BACKING_SLOT)
                .is_some_and(|value| value.boolean_value(scope));
            let secure_context = worker
                || navigator_geolocation_secure_context_available(scope, owner_child, owner_popup);
            build_media_capabilities_object(scope, secure_context, worker)?.into()
        }
        platform => build_navigator_platform_object(scope, platform.key())?.into(),
    };
    Ok(value)
}

/// 为已存在的接口绑定原生身份，避免调用页面可改写的公开构造器；参数scope/key为所属Realm作用域和Navigator属性名，返回带接口原型的对象；未知类型、品牌或原型绑定失败返回错误，不创建下级成员。
fn build_navigator_platform_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    key: &str,
) -> Result<v8::Local<'s, v8::Object>> {
    let interface = match key {
        "gpu" => web_api_interfaces::GPU::DESCRIPTOR,
        "keyboard" => web_api_interfaces::Keyboard::DESCRIPTOR,
        "locks" => web_api_interfaces::LockManager::DESCRIPTOR,
        "mediaSession" => web_api_interfaces::MediaSession::DESCRIPTOR,
        "scheduling" => web_api_interfaces::Scheduling::DESCRIPTOR,
        "ink" => web_api_interfaces::Ink::DESCRIPTOR,
        "bluetooth" => web_api_interfaces::Bluetooth::DESCRIPTOR,
        "credentials" => web_api_interfaces::CredentialsContainer::DESCRIPTOR,
        "wakeLock" => web_api_interfaces::WakeLock::DESCRIPTOR,
        "virtualKeyboard" => web_api_interfaces::VirtualKeyboard::DESCRIPTOR,
        "devicePosture" => web_api_interfaces::DevicePosture::DESCRIPTOR,
        "hid" => web_api_interfaces::HID::DESCRIPTOR,
        "usb" => web_api_interfaces::USB::DESCRIPTOR,
        "serial" => web_api_interfaces::Serial::DESCRIPTOR,
        "xr" => web_api_interfaces::XRSystem::DESCRIPTOR,
        "presentation" => web_api_interfaces::Presentation::DESCRIPTOR,
        "windowControlsOverlay" => web_api_interfaces::WindowControlsOverlay::DESCRIPTOR,
        "managed" => web_api_interfaces::NavigatorManagedData::DESCRIPTOR,
        "login" => web_api_interfaces::NavigatorLogin::DESCRIPTOR,
        "protectedAudience" => web_api_interfaces::ProtectedAudience::DESCRIPTOR,
        _ => return Err(anyhow!("unknown Navigator platform object: {key}")),
    };
    let object = v8::Object::new(scope);
    interface
        .initialize(scope, object)
        .map_err(|error| anyhow!("failed to bind navigator.{key} identity: {error}"))?;
    moli_webapi_declare::set_required_interface_prototype(scope, object, interface.name())
        .map_err(|error| anyhow!("failed to bind navigator.{key} prototype: {error}"))?;
    Ok(object)
}

fn navigator_backing_owner<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    backing: v8::Local<'s, v8::Object>,
) -> (Option<DomHandle>, Option<u64>) {
    let owner_child = get_private_value(scope, backing, NAVIGATOR_STORAGE_OWNER_CHILD_HANDLE_SLOT)
        .and_then(|value| value.number_value(scope))
        .filter(|value| value.is_finite() && *value >= 0.0 && value.fract() == 0.0)
        .map(|value| DomHandle::new(value as usize));
    let owner_popup = get_private_value(scope, backing, NAVIGATOR_STORAGE_OWNER_POPUP_ID_SLOT)
        .and_then(|value| v8::Local::<v8::BigInt>::try_from(value).ok())
        .and_then(|value| {
            let (popup_id, lossless) = value.u64_value();
            (lossless && popup_id != 0).then_some(popup_id)
        });
    (owner_child, owner_popup)
}

fn navigator_geolocation_secure_context_available(
    scope: &mut v8::PinScope<'_, '_>,
    owner_child: Option<DomHandle>,
    owner_popup: Option<u64>,
) -> bool {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return false;
    };
    let host = unsafe { &*host_ptr };
    let url = if let Some(owner_child) = owner_child {
        host.child_browsing_context_secure_context_url(owner_child)
    } else if let Some(owner_popup) = owner_popup {
        host.lightweight_popup_document_url(owner_popup)
            .or_else(|| Some(host.document_url().clone()))
    } else {
        Some(host.document_url().clone())
    };
    url.is_some_and(|url| moli_url::is_potentially_trustworthy_url(&url))
}

fn effective_navigator_languages<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    backing: v8::Local<'s, v8::Object>,
) -> Vec<String> {
    navigator_identity_from_backing(scope, backing)
        .languages()
        .to_vec()
}

fn navigator_identity_from_backing<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    backing: v8::Local<'s, v8::Object>,
) -> BrowserIdentityProfile {
    if let Some(identity) = worker_navigator_identity(scope, backing) {
        return identity;
    }
    if let Some(identity) = navigator_identity_profile(scope, backing) {
        return identity;
    }
    let user_agent = backing
        .get(scope, v8str(scope, "userAgent").into())
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_else(|| moli_browser_profile::DEFAULT_USER_AGENT.to_owned());
    let accept_language = get_private_value(scope, backing, NAVIGATOR_ACCEPT_LANGUAGE_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_else(|| moli_browser_profile::DEFAULT_ACCEPT_LANGUAGE.to_owned());
    BrowserIdentityProfile::new(user_agent, accept_language)
}

fn worker_navigator_identity<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    backing: v8::Local<'s, v8::Object>,
) -> Option<BrowserIdentityProfile> {
    if !get_private_value(scope, backing, WORKER_NAVIGATOR_BACKING_SLOT)
        .is_some_and(|value| value.boolean_value(scope))
    {
        return None;
    }
    let base = navigator_identity_profile(scope, backing)?;
    #[cfg(not(feature = "devtools-protocol"))]
    { return Some(base); }
    #[cfg(feature = "devtools-protocol")]
    {
        let value = scope
            .get_slot::<std::rc::Rc<std::cell::RefCell<moli_page_types::NavigatorEmulationSessions>>>()
            .and_then(|sessions| sessions.borrow().effective_user_agent_override());
        Some(match value {
            Some(value) => BrowserIdentityProfile::from_devtools_override(
                &base,
                // WorkerGlobalScope falls back to its creation metadata when the
                // active UA override has no metadata. Its UA/appVersion/platform
                // getters themselves continue to use the creation-time backing.
                if value.user_agent_metadata.is_some() {
                    value.user_agent
                } else {
                    String::new()
                },
                value.accept_language,
                None,
                value.user_agent_metadata,
            ),
            None => base,
        })
    }
}

pub(in crate::context_bootstrap) fn set_navigator_identity_profile<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    identity: &BrowserIdentityProfile,
) {
    let Ok(serialized) = serde_json::to_string(identity) else {
        return;
    };
    let Some(value) = v8_string(scope, &serialized) else {
        return;
    };
    set_private_value(scope, object, NAVIGATOR_IDENTITY_PROFILE_SLOT, value.into());
}

pub(in crate::context_bootstrap) fn navigator_identity_profile<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<BrowserIdentityProfile> {
    let serialized = get_private_value(scope, object, NAVIGATOR_IDENTITY_PROFILE_SLOT)?
        .to_string(scope)?
        .to_rust_string_lossy(scope);
    serde_json::from_str(&serialized).ok()
}

/// 读取当前Realm的Navigator数字配置；key为共有字段名，fallback为原始平台值，返回有限非负数，无错误；Window和Worker共用校验与缺失回退。
fn navigator_profile_number(scope: &mut v8::PinScope<'_, '_>, key: &str, fallback: f64) -> f64 {
    crate::fingerprint_profile::profile(scope).as_ref().and_then(|profile| profile.section("navigator")).and_then(|section| section.get(key)).and_then(serde_json::Value::as_f64).filter(|value| value.is_finite() && *value >= 0.0).unwrap_or(fallback)
}

/// 创建Window Navigator私有数据；参数指定Realm、子窗口/弹窗owner及身份覆盖，返回原生backing；绑定失败返回错误，动态profile字段由getter按receiver读取。
fn build_window_navigator_backing_for_owner<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner_child: Option<DomHandle>,
    owner_popup: Option<u64>,
    identity_override: Option<&BrowserIdentityProfile>,
) -> Result<v8::Local<'s, v8::Object>> {
    let surface = &DEFAULT_WINDOW_SURFACE_PROFILE;
    let identity = identity_override.cloned().unwrap_or_default();
    let user_agent = identity.user_agent();
    let do_not_track = v8::null(scope).into();
    let languages = crate::fingerprint_profile::field(scope, "navigator", "languages")
        .unwrap_or_else(|| v8::undefined(scope).into());

    WindowNavigatorBackingDeclaration {
        user_agent,
        app_code_name: DEFAULT_NAVIGATOR_APP_CODE_NAME,
        app_name: DEFAULT_NAVIGATOR_APP_NAME,
        app_version: navigator_app_version(user_agent),
        platform: identity.navigator_platform(),
        language: identity.language(),
        vendor: DEFAULT_NAVIGATOR_VENDOR,
        vendor_sub: DEFAULT_NAVIGATOR_VENDOR_SUB,
        product: DEFAULT_NAVIGATOR_PRODUCT,
        product_sub: DEFAULT_NAVIGATOR_PRODUCT_SUB,
        on_line: DEFAULT_NAVIGATOR_ONLINE,
        hardware_concurrency: navigator_profile_number(scope, "hardwareConcurrency", surface.hardware_concurrency),
        max_touch_points: surface.max_touch_points,
        webdriver: DEFAULT_NAVIGATOR_WEBDRIVER,
        languages,
        mime_types: v8::undefined(scope).into(),
        plugins: v8::undefined(scope).into(),
        pdf_viewer_enabled: DEFAULT_NAVIGATOR_PDF_VIEWER_ENABLED,
        device_memory: navigator_profile_number(scope, "deviceMemory", DEFAULT_NAVIGATOR_DEVICE_MEMORY),
        do_not_track,
        connection: v8::undefined(scope).into(),
        user_agent_data: v8::undefined(scope).into(),
        permissions: v8::undefined(scope).into(),
        storage: v8::undefined(scope).into(),
        webkit_temporary_storage: v8::undefined(scope).into(),
        webkit_persistent_storage: v8::undefined(scope).into(),
        media_devices: v8::undefined(scope).into(),
        service_worker: v8::undefined(scope).into(),
        clipboard: v8::undefined(scope).into(),
        user_activation: v8::undefined(scope).into(),
        storage_buckets: v8::undefined(scope).into(),
        geolocation: v8::undefined(scope).into(),
        media_capabilities: v8::undefined(scope).into(),
    }
    .bind(scope)
    .map_err(|error| anyhow!("failed to bind Navigator backing object: {error}"))
    .inspect(|&backing| {
        set_navigator_identity_profile(scope, backing, &identity);
        set_navigator_storage_owner(scope, backing, owner_child, owner_popup);
        if let Some(accept_language) = v8_string(scope, identity.accept_language()) {
            set_private_value(
                scope,
                backing,
                NAVIGATOR_ACCEPT_LANGUAGE_SLOT,
                accept_language.into(),
            );
        }
    })
}

pub(super) fn build_window_navigator_object_for_owner<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner_child: Option<DomHandle>,
    identity: Option<&BrowserIdentityProfile>,
    storage_apis_available: bool,
) -> Result<v8::Local<'s, v8::Object>> {
    let backing = build_window_navigator_backing_for_owner(scope, owner_child, None, identity)?;
    let navigator = NavigatorObjectDeclaration::new(backing)
        .bind(scope)
        .map_err(|error| anyhow!("failed to bind Navigator object: {error}"))?;
    if let Some(prototype) = global_constructor_prototype(scope, "Navigator") {
        filter_navigator_secure_context_exposure(scope, prototype, storage_apis_available)?;
    }
    Ok(navigator)
}

pub(super) fn update_window_navigator_identity<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    navigator: v8::Local<'s, v8::Object>,
    identity: &BrowserIdentityProfile,
) -> Result<()> {
    let Some(backing) = navigator_runtime_data_object(scope, navigator) else {
        return Ok(());
    };
    let user_agent_value = v8_string(scope, identity.user_agent())
        .ok_or_else(|| anyhow!("failed to allocate navigator.userAgent string"))?;
    let _ = backing.set(
        scope,
        v8str(scope, "userAgent").into(),
        user_agent_value.into(),
    );
    let Some(app_version) = v8_string(scope, navigator_app_version(identity.user_agent())) else {
        return Err(anyhow!("failed to allocate navigator.appVersion string"));
    };
    let _ = backing.set(scope, v8str(scope, "appVersion").into(), app_version.into());
    let platform = v8_string(scope, identity.navigator_platform())
        .ok_or_else(|| anyhow!("failed to allocate navigator.platform string"))?;
    let _ = backing.set(scope, v8str(scope, "platform").into(), platform.into());
    let language = v8_string(scope, identity.language())
        .ok_or_else(|| anyhow!("failed to allocate navigator.language string"))?;
    let _ = backing.set(scope, v8str(scope, "language").into(), language.into());
    let accept_language = v8_string(scope, identity.accept_language())
        .ok_or_else(|| anyhow!("failed to allocate navigator Accept-Language seed"))?;
    set_private_value(
        scope,
        backing,
        NAVIGATOR_ACCEPT_LANGUAGE_SLOT,
        accept_language.into(),
    );
    let _ = backing.set(
        scope,
        v8str(scope, "languages").into(),
        v8::undefined(scope).into(),
    );
    let _ = backing.set(
        scope,
        v8str(scope, "userAgentData").into(),
        v8::undefined(scope).into(),
    );
    set_navigator_identity_profile(scope, backing, identity);
    Ok(())
}

pub(crate) fn build_lightweight_popup_window_navigator_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner_popup: u64,
) -> Result<v8::Local<'s, v8::Object>> {
    let backing = build_window_navigator_backing_for_owner(scope, None, Some(owner_popup), None)?;
    NavigatorObjectDeclaration::new(backing)
        .bind(scope)
        .map_err(|error| anyhow!("failed to bind lightweight popup Navigator object: {error}"))
}

/// 创建WorkerNavigator私有数据；scope含创建时profile快照，identity是原生身份，返回backing，V8绑定失败报错；共有数字与Window同规则，Worker不新增Window专有成员。
fn build_worker_navigator_backing<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    identity: &BrowserIdentityProfile,
) -> Result<v8::Local<'s, v8::Object>> {
    let profile = &DEFAULT_WINDOW_SURFACE_PROFILE;
    let user_agent = identity.user_agent();
    let backing = WorkerNavigatorBackingDeclaration {
        user_agent,
        app_code_name: DEFAULT_NAVIGATOR_APP_CODE_NAME,
        app_name: DEFAULT_NAVIGATOR_APP_NAME,
        app_version: navigator_app_version(user_agent),
        platform: identity.navigator_platform(),
        language: identity.language(),
        vendor: DEFAULT_NAVIGATOR_VENDOR,
        vendor_sub: DEFAULT_NAVIGATOR_VENDOR_SUB,
        product: DEFAULT_NAVIGATOR_PRODUCT,
        product_sub: DEFAULT_NAVIGATOR_PRODUCT_SUB,
        on_line: DEFAULT_NAVIGATOR_ONLINE,
        hardware_concurrency: navigator_profile_number(scope, "hardwareConcurrency", profile.hardware_concurrency),
        device_memory: navigator_profile_number(scope, "deviceMemory", DEFAULT_NAVIGATOR_DEVICE_MEMORY),
        languages: v8::undefined(scope).into(),
        user_agent_data: v8::undefined(scope).into(),
        storage: v8::undefined(scope).into(),
        storage_buckets: v8::undefined(scope).into(),
        service_worker: v8::undefined(scope).into(),
        media_capabilities: v8::undefined(scope).into(),
        permissions: v8::undefined(scope).into(),
        gpu: v8::undefined(scope).into(),
        hid: v8::undefined(scope).into(),
        usb: v8::undefined(scope).into(),
        serial: v8::undefined(scope).into(),
        locks: v8::undefined(scope).into(),
    }
    .bind(scope)
    .map_err(|error| anyhow!("failed to bind WorkerNavigator backing object: {error}"))?;
    set_private_value(
        scope,
        backing,
        WORKER_NAVIGATOR_BACKING_SLOT,
        v8::Boolean::new(scope, true).into(),
    );
    let accept_language = v8_string(scope, identity.accept_language())
        .ok_or_else(|| anyhow!("failed to allocate WorkerNavigator Accept-Language seed"))?;
    set_private_value(
        scope,
        backing,
        NAVIGATOR_ACCEPT_LANGUAGE_SLOT,
        accept_language.into(),
    );
    set_navigator_identity_profile(scope, backing, identity);
    Ok(backing)
}

fn set_navigator_storage_owner(
    scope: &mut v8::PinScope<'_, '_>,
    backing: v8::Local<'_, v8::Object>,
    owner_child: Option<DomHandle>,
    owner_popup: Option<u64>,
) {
    if let Some(owner_child) = owner_child {
        let value = v8::Number::new(scope, owner_child.index() as f64);
        set_private_value(
            scope,
            backing,
            NAVIGATOR_STORAGE_OWNER_CHILD_HANDLE_SLOT,
            value.into(),
        );
    }
    if let Some(owner_popup) = owner_popup {
        let value = v8::BigInt::new_from_u64(scope, owner_popup);
        set_private_value(
            scope,
            backing,
            NAVIGATOR_STORAGE_OWNER_POPUP_ID_SLOT,
            value.into(),
        );
    }
}

fn build_storage_bucket_manager<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner_child: Option<DomHandle>,
    owner_popup: Option<u64>,
) -> Result<v8::Local<'s, v8::Object>> {
    let manager = StorageBucketManagerObjectDeclaration::new()
        .bind(scope)
        .map_err(|error| anyhow!("failed to bind StorageBucketManager object: {error}"))?;
    let child_value: v8::Local<'s, v8::Value> = owner_child
        .map(|handle| v8::Number::new(scope, handle.index() as f64).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(
        scope,
        manager,
        STORAGE_BUCKET_MANAGER_CHILD_HANDLE_SLOT,
        child_value,
    );
    let popup_value: v8::Local<'s, v8::Value> = owner_popup
        .map(|popup_id| v8::BigInt::new_from_u64(scope, popup_id).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(
        scope,
        manager,
        STORAGE_BUCKET_MANAGER_POPUP_ID_SLOT,
        popup_value,
    );
    Ok(manager)
}

fn build_storage_manager<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    owner_child: Option<DomHandle>,
    owner_popup: Option<u64>,
) -> Result<v8::Local<'s, v8::Object>> {
    let manager = StorageManagerObjectDeclaration::new()
        .bind(scope)
        .map_err(|error| anyhow!("failed to bind StorageManager object: {error}"))?;
    let child_value: v8::Local<'s, v8::Value> = owner_child
        .map(|handle| v8::Number::new(scope, handle.index() as f64).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(
        scope,
        manager,
        STORAGE_MANAGER_CHILD_HANDLE_SLOT,
        child_value,
    );
    let popup_value: v8::Local<'s, v8::Value> = owner_popup
        .map(|popup_id| v8::BigInt::new_from_u64(scope, popup_id).into())
        .unwrap_or_else(|| v8::undefined(scope).into());
    set_private_value(scope, manager, STORAGE_MANAGER_POPUP_ID_SLOT, popup_value);
    Ok(manager)
}

pub(crate) fn install_worker_navigator_runtime_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
    storage_apis_available: bool,
    identity: &BrowserIdentityProfile,
) -> Result<()> {
    let user_agent = v8_string(scope, identity.user_agent())
        .ok_or_else(|| anyhow!("failed to allocate WorkerNavigator user-agent seed"))?;
    set_private_value(
        scope,
        global,
        WORKER_NAVIGATOR_USER_AGENT_SEED_SLOT,
        user_agent.into(),
    );
    let accept_language = v8_string(scope, identity.accept_language())
        .ok_or_else(|| anyhow!("failed to allocate WorkerNavigator Accept-Language seed"))?;
    set_private_value(
        scope,
        global,
        WORKER_NAVIGATOR_ACCEPT_LANGUAGE_SEED_SLOT,
        accept_language.into(),
    );
    set_navigator_identity_profile(scope, global, identity);
    set_private_value(
        scope,
        global,
        WORKER_NAVIGATOR_STORAGE_APIS_AVAILABLE_SLOT,
        v8::Boolean::new(scope, storage_apis_available).into(),
    );
    if get_private_value(scope, global, WORKER_NAVIGATOR_INSTALLED_SLOT).is_some() {
        return Ok(());
    }
    global
        .set_lazy_data_property_with_configuration(
            scope,
            v8str(scope, "navigator").into(),
            v8::LazyDataPropertyConfiguration::new(worker_navigator_lazy_getter)
                .property_attribute(v8::PropertyAttribute::DONT_ENUM),
        )
        .unwrap_or(false)
        .then_some(())
        .ok_or_else(|| anyhow!("failed to install lazy worker navigator"))?;
    set_private_value(
        scope,
        global,
        WORKER_NAVIGATOR_INSTALLED_SLOT,
        v8::Boolean::new(scope, true).into(),
    );
    Ok(())
}

fn worker_navigator_lazy_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _name: v8::Local<'s, v8::Name>,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(relevant_context) = args.holder().get_creation_context(scope) else {
        throw_error(scope, "Worker navigator holder has no creation context.");
        return;
    };
    let target_scope = &mut v8::ContextScope::new(scope, relevant_context);
    match ensure_worker_navigator_in_current_realm(target_scope) {
        Ok(navigator) => rv.set(navigator.into()),
        Err(error) => throw_error(
            target_scope,
            &format!("Failed to materialize WorkerNavigator: {error}"),
        ),
    }
}

fn ensure_worker_navigator_in_current_realm<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Result<v8::Local<'s, v8::Object>> {
    let global = scope.get_current_context().global(scope);
    if let Some(navigator) = get_private_value(scope, global, WINDOW_NAVIGATOR_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        return Ok(navigator);
    }
    if get_private_value(scope, global, WORKER_NAVIGATOR_MATERIALIZING_SLOT).is_some() {
        return Err(anyhow!("reentrant WorkerNavigator materialization"));
    }
    set_private_value(
        scope,
        global,
        WORKER_NAVIGATOR_MATERIALIZING_SLOT,
        v8::Boolean::new(scope, true).into(),
    );
    let result = build_worker_navigator_in_current_realm(scope, global);
    set_private_value(
        scope,
        global,
        WORKER_NAVIGATOR_MATERIALIZING_SLOT,
        v8::undefined(scope).into(),
    );
    result
}

fn build_worker_navigator_in_current_realm<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) -> Result<v8::Local<'s, v8::Object>> {
    let user_agent = get_private_value(scope, global, WORKER_NAVIGATOR_USER_AGENT_SEED_SLOT)
        .and_then(|value| value.to_string(scope))
        .map(|value| value.to_rust_string_lossy(scope))
        .ok_or_else(|| anyhow!("WorkerNavigator user-agent seed is missing"))?;
    let accept_language =
        get_private_value(scope, global, WORKER_NAVIGATOR_ACCEPT_LANGUAGE_SEED_SLOT)
            .and_then(|value| value.to_string(scope))
            .map(|value| value.to_rust_string_lossy(scope))
            .ok_or_else(|| anyhow!("WorkerNavigator Accept-Language seed is missing"))?;
    let storage_apis_available =
        get_private_value(scope, global, WORKER_NAVIGATOR_STORAGE_APIS_AVAILABLE_SLOT)
            .is_some_and(|value| value.boolean_value(scope));
    let identity = navigator_identity_profile(scope, global)
        .unwrap_or_else(|| BrowserIdentityProfile::new(user_agent, accept_language));
    let backing = build_worker_navigator_backing(scope, &identity)?;
    if let Some(prototype) = global_constructor_prototype(scope, "WorkerNavigator") {
        filter_worker_navigator_secure_context_exposure(scope, prototype, storage_apis_available)?;
    }
    let navigator = WorkerNavigatorObjectDeclaration::new(backing)
        .bind(scope)
        .map_err(|error| anyhow!("failed to bind WorkerNavigator object: {error}"))?;
    set_private_value(scope, global, WINDOW_NAVIGATOR_SLOT, navigator.into());
    Ok(navigator)
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct NavigatorStorageWrapperDiagnostics {
    pub(crate) navigator_materialized: bool,
    pub(crate) storage_manager_materialized: bool,
    pub(crate) storage_bucket_manager_materialized: bool,
}

#[cfg(test)]
pub(crate) fn navigator_storage_wrapper_diagnostics(
    scope: &mut v8::PinScope<'_, '_>,
) -> Option<NavigatorStorageWrapperDiagnostics> {
    let Some(navigator) = navigator_for_diagnostics(scope) else {
        return Some(NavigatorStorageWrapperDiagnostics {
            navigator_materialized: false,
            storage_manager_materialized: false,
            storage_bucket_manager_materialized: false,
        });
    };
    let backing = navigator_runtime_data_object(scope, navigator)?;
    let materialized = |scope: &mut v8::PinScope<'_, '_>, key: &'static str| {
        backing
            .get(scope, v8str(scope, key).into())
            .is_some_and(|value| !value.is_undefined())
    };
    Some(NavigatorStorageWrapperDiagnostics {
        navigator_materialized: true,
        storage_manager_materialized: materialized(scope, "storage"),
        storage_bucket_manager_materialized: materialized(scope, "storageBuckets"),
    })
}

#[cfg(test)]
pub(crate) fn materialized_navigator_subobject_keys(
    scope: &mut v8::PinScope<'_, '_>,
) -> Vec<&'static str> {
    let Some(navigator) = navigator_for_diagnostics(scope) else {
        return Vec::new();
    };
    let Some(backing) = navigator_runtime_data_object(scope, navigator) else {
        return Vec::new();
    };
    NavigatorSubobject::ALL
        .into_iter()
        .filter_map(|subobject| {
            backing
                .get(scope, v8str(scope, subobject.key()).into())
                .is_some_and(|value| !value.is_undefined())
                .then_some(subobject.key())
        })
        .collect()
}

#[cfg(test)]
fn navigator_for_diagnostics<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Option<v8::Local<'s, v8::Object>> {
    let global = scope.get_current_context().global(scope);
    get_private_value(scope, global, WINDOW_NAVIGATOR_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

fn navigator_runtime_data_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    navigator: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    get_private_value(scope, navigator, NAVIGATOR_RUNTIME_DATA_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}
