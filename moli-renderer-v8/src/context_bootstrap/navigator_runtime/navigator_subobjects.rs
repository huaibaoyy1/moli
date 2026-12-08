use super::navigator::build_lazy_navigator_subobject_in_current_realm;
use crate::util::{get_private_value, set_private_value, v8str};
use anyhow::{Result, anyhow};

const MATERIALIZING_SLOT: &str = "__moliNavigatorSubobjectMaterializing";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum NavigatorSubobject {
    Languages,
    MimeTypes,
    Plugins,
    Connection,
    UserAgentData,
    Permissions,
    Storage,
    WebkitTemporaryStorage,
    WebkitPersistentStorage,
    MediaDevices,
    ServiceWorker,
    Clipboard,
    UserActivation,
    StorageBuckets,
    Geolocation,
    MediaCapabilities,
    Gpu,
    Keyboard,
    Locks,
    MediaSession,
    Scheduling,
    Ink,
    Bluetooth,
    Credentials,
    WakeLock,
    VirtualKeyboard,
    DevicePosture,
    Hid,
    Usb,
    Serial,
    Xr,
    Presentation,
    WindowControlsOverlay,
    Managed,
    Login,
    ProtectedAudience,
}

impl NavigatorSubobject {
    #[cfg(test)]
    pub(super) const ALL: [Self; 36] = [
        Self::Languages,
        Self::MimeTypes,
        Self::Plugins,
        Self::Connection,
        Self::UserAgentData,
        Self::Permissions,
        Self::Storage,
        Self::WebkitTemporaryStorage,
        Self::WebkitPersistentStorage,
        Self::MediaDevices,
        Self::ServiceWorker,
        Self::Clipboard,
        Self::UserActivation,
        Self::StorageBuckets,
        Self::Geolocation,
        Self::MediaCapabilities,
        Self::Gpu,
        Self::Keyboard,
        Self::Locks,
        Self::MediaSession,
        Self::Scheduling,
        Self::Ink,
        Self::Bluetooth,
        Self::Credentials,
        Self::WakeLock,
        Self::VirtualKeyboard,
        Self::DevicePosture,
        Self::Hid,
        Self::Usb,
        Self::Serial,
        Self::Xr,
        Self::Presentation,
        Self::WindowControlsOverlay,
        Self::Managed,
        Self::Login,
        Self::ProtectedAudience,
    ];

    /// 将属性名映射到缓存对象类型；参数key为内部属性名，返回可识别类型或None，无错误；只参与已声明属性的延迟创建。
    pub(super) fn from_key(key: &str) -> Option<Self> {
        match key {
            "languages" => Some(Self::Languages),
            "mimeTypes" => Some(Self::MimeTypes),
            "plugins" => Some(Self::Plugins),
            "connection" => Some(Self::Connection),
            "userAgentData" => Some(Self::UserAgentData),
            "permissions" => Some(Self::Permissions),
            "storage" => Some(Self::Storage),
            "webkitTemporaryStorage" => Some(Self::WebkitTemporaryStorage),
            "webkitPersistentStorage" => Some(Self::WebkitPersistentStorage),
            "mediaDevices" => Some(Self::MediaDevices),
            "serviceWorker" => Some(Self::ServiceWorker),
            "clipboard" => Some(Self::Clipboard),
            "userActivation" => Some(Self::UserActivation),
            "storageBuckets" => Some(Self::StorageBuckets),
            "geolocation" => Some(Self::Geolocation),
            "mediaCapabilities" => Some(Self::MediaCapabilities),
            "gpu" => Some(Self::Gpu),
            "keyboard" => Some(Self::Keyboard),
            "locks" => Some(Self::Locks),
            "mediaSession" => Some(Self::MediaSession),
            "scheduling" => Some(Self::Scheduling),
            "ink" => Some(Self::Ink),
            "bluetooth" => Some(Self::Bluetooth),
            "credentials" => Some(Self::Credentials),
            "wakeLock" => Some(Self::WakeLock),
            "virtualKeyboard" => Some(Self::VirtualKeyboard),
            "devicePosture" => Some(Self::DevicePosture),
            "hid" => Some(Self::Hid),
            "usb" => Some(Self::Usb),
            "serial" => Some(Self::Serial),
            "xr" => Some(Self::Xr),
            "presentation" => Some(Self::Presentation),
            "windowControlsOverlay" => Some(Self::WindowControlsOverlay),
            "managed" => Some(Self::Managed),
            "login" => Some(Self::Login),
            "protectedAudience" => Some(Self::ProtectedAudience),
            _ => None,
        }
    }

    /// 返回缓存使用的属性名；无额外参数，返回静态字符串，无错误；必须与Navigator数据键和from_key保持一致。
    pub(super) const fn key(self) -> &'static str {
        match self {
            Self::Languages => "languages",
            Self::MimeTypes => "mimeTypes",
            Self::Plugins => "plugins",
            Self::Connection => "connection",
            Self::UserAgentData => "userAgentData",
            Self::Permissions => "permissions",
            Self::Storage => "storage",
            Self::WebkitTemporaryStorage => "webkitTemporaryStorage",
            Self::WebkitPersistentStorage => "webkitPersistentStorage",
            Self::MediaDevices => "mediaDevices",
            Self::ServiceWorker => "serviceWorker",
            Self::Clipboard => "clipboard",
            Self::UserActivation => "userActivation",
            Self::StorageBuckets => "storageBuckets",
            Self::Geolocation => "geolocation",
            Self::MediaCapabilities => "mediaCapabilities",
            Self::Gpu => "gpu",
            Self::Keyboard => "keyboard",
            Self::Locks => "locks",
            Self::MediaSession => "mediaSession",
            Self::Scheduling => "scheduling",
            Self::Ink => "ink",
            Self::Bluetooth => "bluetooth",
            Self::Credentials => "credentials",
            Self::WakeLock => "wakeLock",
            Self::VirtualKeyboard => "virtualKeyboard",
            Self::DevicePosture => "devicePosture",
            Self::Hid => "hid",
            Self::Usb => "usb",
            Self::Serial => "serial",
            Self::Xr => "xr",
            Self::Presentation => "presentation",
            Self::WindowControlsOverlay => "windowControlsOverlay",
            Self::Managed => "managed",
            Self::Login => "login",
            Self::ProtectedAudience => "protectedAudience",
        }
    }
}

/// 在所属Realm复用平台对象，避免重复分配和跨页面共享；参数scope/backing/subobject为作用域、Navigator内部数据和目标类型，返回缓存对象；创建、缓存或重入失败返回错误，调用方须传播。
pub(super) fn ensure_navigator_subobject<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    backing: v8::Local<'s, v8::Object>,
    subobject: NavigatorSubobject,
) -> Result<v8::Local<'s, v8::Value>> {
    if let Some(value) = cached_value(scope, backing, subobject) {
        return Ok(value);
    }
    let relevant_context = backing
        .get_creation_context(scope)
        .ok_or_else(|| anyhow!("Navigator backing has no creation context"))?;
    if relevant_context == scope.get_current_context() {
        return build_and_cache_in_current_realm(scope, backing, subobject);
    }

    let backing = v8::Global::new(scope, backing);
    let value = {
        let target_scope = &mut v8::ContextScope::new(scope, relevant_context);
        let target_backing = v8::Local::new(target_scope, &backing);
        let value = build_and_cache_in_current_realm(target_scope, target_backing, subobject)?;
        v8::Global::new(target_scope, value)
    };
    Ok(v8::Local::new(scope, &value))
}

fn build_and_cache_in_current_realm<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    backing: v8::Local<'s, v8::Object>,
    subobject: NavigatorSubobject,
) -> Result<v8::Local<'s, v8::Value>> {
    if let Some(active) = get_private_value(scope, backing, MATERIALIZING_SLOT) {
        let active = active
            .to_string(scope)
            .map(|value| value.to_rust_string_lossy(scope))
            .unwrap_or_else(|| "unknown".to_owned());
        return Err(anyhow!(
            "reentrant navigator.{} materialization while building navigator.{active}",
            subobject.key()
        ));
    }
    set_private_value(
        scope,
        backing,
        MATERIALIZING_SLOT,
        v8str(scope, subobject.key()).into(),
    );
    let result = build_lazy_navigator_subobject_in_current_realm(scope, backing, subobject);
    set_private_value(
        scope,
        backing,
        MATERIALIZING_SLOT,
        v8::undefined(scope).into(),
    );
    let value = result?;
    if backing.set(scope, v8str(scope, subobject.key()).into(), value) != Some(true) {
        return Err(anyhow!(
            "failed to cache navigator.{} SameObject",
            subobject.key()
        ));
    }
    Ok(value)
}

fn cached_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    backing: v8::Local<'s, v8::Object>,
    subobject: NavigatorSubobject,
) -> Option<v8::Local<'s, v8::Value>> {
    backing
        .get(scope, v8str(scope, subobject.key()).into())
        .filter(|value| !value.is_undefined())
}
