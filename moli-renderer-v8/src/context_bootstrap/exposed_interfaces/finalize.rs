use anyhow::{Context, Result, anyhow};

use crate::context_bootstrap::{
    crypto::finalize_crypto_realm_bindings, events::finalize_pointer_event_realm_bindings,
    performance_runtime::finalize_performance_observer_realm_bindings,
    web_audio_runtime::finalize_base_audio_context_realm_bindings,
};
use crate::util::v8str;
use crate::network_host::finalize_xml_http_request_event_target_realm_bindings;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RealmDependentFinalizer {
    NodeMixinUnscopables,
    CryptoSecureContextSurface,
    BaseAudioContextSecureContextSurface,
    XmlHttpRequestEventTargetState,
    PointerEventSecureContextSurface,
    PerformanceObserverSupportedEntryTypes,
    /// Chrome 桌面版没有的 `type`、`downlinkMax`：画像配置了才保留。
    NetworkInformationProfileMembers,
    /// 页面拿得到对象、但全局没有该接口：原型不带 `constructor`，标签换成 Chrome 的内部名。
    HiddenInterface(&'static str),
}

const REALM_DEPENDENT_FINALIZER_ALLOWLIST: &[(&str, RealmDependentFinalizer)] = &[
    // The template creates @@unscopables, but its object needs a realm-local
    // null prototype after materialization.
    ("Document", RealmDependentFinalizer::NodeMixinUnscopables),
    (
        "DocumentFragment",
        RealmDependentFinalizer::NodeMixinUnscopables,
    ),
    ("Element", RealmDependentFinalizer::NodeMixinUnscopables),
    (
        "DocumentType",
        RealmDependentFinalizer::NodeMixinUnscopables,
    ),
    (
        "CharacterData",
        RealmDependentFinalizer::NodeMixinUnscopables,
    ),
    // These entries install private realm state, context-conditional surface,
    // or constructor data whose JavaScript identity must be realm-local.
    (
        "BaseAudioContext",
        RealmDependentFinalizer::BaseAudioContextSecureContextSurface,
    ),
    (
        "Crypto",
        RealmDependentFinalizer::CryptoSecureContextSurface,
    ),
    (
        "XMLHttpRequestEventTarget",
        RealmDependentFinalizer::XmlHttpRequestEventTargetState,
    ),
    (
        "PointerEvent",
        RealmDependentFinalizer::PointerEventSecureContextSurface,
    ),
    (
        "PerformanceObserver",
        RealmDependentFinalizer::PerformanceObserverSupportedEntryTypes,
    ),
    ("NetworkInformation", RealmDependentFinalizer::NetworkInformationProfileMembers),
    ("FileSystem", RealmDependentFinalizer::HiddenInterface("DOMFileSystem")),
    ("FileSystemDirectoryEntry", RealmDependentFinalizer::HiddenInterface("DirectoryEntry")),
    ("FileSystemDirectoryReader", RealmDependentFinalizer::HiddenInterface("DirectoryReader")),
    ("FileSystemEntry", RealmDependentFinalizer::HiddenInterface("Entry")),
    ("FileSystemFileEntry", RealmDependentFinalizer::HiddenInterface("FileEntry")),
];

/// Chrome 在接口建好后才补装部分成员，因此它们排在 `constructor` 之后；值为第一个这样的成员。
const MEMBERS_AFTER_CONSTRUCTOR: &[(&str, &str)] = &[("Document", "fragmentDirective"), ("Navigator", "cpuPerformance"), ("Screen", "onchange"), ("WorkerNavigator", "hid")];

/// Chrome 只在安全上下文提供的原型成员；`Navigator` 的 `bluetooth`、`canShare`、`share` 按规范补入（Linux 版没有）。
const SECURE_CONTEXT_MEMBERS: &[(&str, &[&str])] = &[
    ("BaseAudioContext", &["audioWorklet"]),
    ("Document", &["onpointerrawupdate", "browsingTopics", "hasPrivateToken", "hasRedemptionRecord"]),
    ("Navigator", &[
        "cpuPerformance", "deprecatedRunAdAuctionEnforcesKAnonymity", "protectedAudience", "clipboard", "credentials", "keyboard", "managed", "mediaDevices", "serviceWorker", "virtualKeyboard", "wakeLock", "deviceMemory", "userAgentData", "locks", "storage", "gpu", "login", "devicePosture", "hid", "presentation", "serial", "usb", "xr", "storageBuckets", "adAuctionComponents", "runAdAuction", "canLoadAdAuctionFencedFrame", "clearAppBadge", "getBattery", "getUserMedia", "requestMIDIAccess", "requestMediaKeySystemAccess", "setAppBadge", "webkitGetUserMedia", "clearOriginJoinedAdInterestGroups", "createAuctionNonce", "joinAdInterestGroup", "leaveAdInterestGroup", "updateAdInterestGroups", "deprecatedReplaceInURN", "deprecatedURNToURL", "getInstalledRelatedApps", "getInterestGroupAdAuctionData", "registerProtocolHandler", "unregisterProtocolHandler", "bluetooth", "canShare", "share",
    ]),
    ("Screen", &["onchange", "isExtended"]),
    ("WorkerNavigator", &["storage", "storageBuckets", "userAgentData", "gpu", "hid", "usb", "serial", "locks", "deviceMemory"]),
];

/// 把 `first` 到 `constructor` 之前的成员按原顺序移到末尾；没有 `first` 时不改动。
fn move_members_after_constructor<'s>(scope: &mut v8::PinScope<'s, '_>, prototype: v8::Local<'s, v8::Object>, first: &str) {
    let arguments = v8::GetPropertyNamesArgsBuilder::new().mode(v8::KeyCollectionMode::OwnOnly).property_filter(v8::PropertyFilter::SKIP_SYMBOLS).index_filter(v8::IndexFilter::SkipIndices).build();
    let Some(names) = prototype.get_own_property_names(scope, arguments) else { return };
    let names = (0..names.length()).filter_map(|index| names.get_index(scope, index)).filter_map(|name| v8::Local::<v8::Name>::try_from(name).ok()).collect::<Vec<_>>();
    let members = names.into_iter().skip_while(|name| name.to_rust_string_lossy(scope) != first).take_while(|name| name.to_rust_string_lossy(scope) != "constructor").collect::<Vec<_>>();
    for name in members { crate::util::move_own_property(scope, prototype, prototype, name); }
}

fn realm_dependent_finalizer(interface_name: &str) -> Option<RealmDependentFinalizer> {
    REALM_DEPENDENT_FINALIZER_ALLOWLIST
        .iter()
        .find_map(|(name, finalizer)| (*name == interface_name).then_some(*finalizer))
}

/// 接口在 Worker 里可用、但这些成员只在窗口出现；第二项为 true 表示静态成员。取自 Chrome 156 的专用 Worker。
const WINDOW_ONLY_MEMBERS: &[(&str, bool, &[&str])] = &[
    ("CSSStyleValue", true, &["parse", "parseAll"]),
    ("CSSNumericValue", true, &["parse"]),
    ("IdleDetector", true, &["requestPermission"]),
    ("Notification", true, &["requestPermission"]),
    ("CropTarget", true, &["fromElement"]),
    ("RestrictionTarget", true, &["fromElement"]),
    ("StorageBucket", false, &["persist"]),
    ("DOMMatrixReadOnly", false, &["toString"]),
    ("DOMMatrix", false, &["setMatrixValue"]),
    ("HID", false, &["requestDevice"]),
    ("USB", false, &["requestDevice"]),
    ("Serial", false, &["requestPort"]),
    ("ServiceWorkerRegistration", false, &["cookies"]),
];

/// Completes bindings on unpublished realm-local objects. Taking the objects
/// directly avoids reentrant lookups of the interface being initialized.
///
/// The dispatch is deliberately interface-local: it must never scan public
/// global constructor properties, because reading one of those properties is
/// itself the lazy-materialization trigger. Context-independent declarations
/// should continue moving to the reusable FunctionTemplate installer.
pub(super) fn finalize_materialized_interface<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    profile: super::metadata::TemplateBuildProfile,
    interface_name: &str,
    constructor: v8::Local<'s, v8::Function>,
    prototype: v8::Local<'s, v8::Object>,
) -> Result<()> {
    if let Some((_, first)) = MEMBERS_AFTER_CONSTRUCTOR.iter().find(|(name, _)| *name == interface_name) { move_members_after_constructor(scope, prototype, first); }
    if let Some((_, members)) = SECURE_CONTEXT_MEMBERS.iter().find(|(name, _)| *name == interface_name) {
        let global = scope.get_current_context().global(scope);
        if !crate::context_bootstrap::runtime_state::window_realm_secure_context_available(scope, global) && !crate::worker::worker_realm_secure_context_available(scope) {
            for name in *members { let _ = prototype.delete(scope, crate::util::v8str(scope, name).into()); }
        }
    }
    if profile == super::metadata::TemplateBuildProfile::DedicatedWorker {
        for (_, on_constructor, members) in WINDOW_ONLY_MEMBERS.iter().filter(|(name, ..)| *name == interface_name) {
            let owner: v8::Local<v8::Object> = if *on_constructor { constructor.into() } else { prototype };
            for name in *members { let _ = owner.delete(scope, crate::util::v8str(scope, name).into()); }
        }
    }
    let Some(finalizer) = realm_dependent_finalizer(interface_name) else {
        return Ok(());
    };
    match finalizer {
        RealmDependentFinalizer::NodeMixinUnscopables => {
            finalize_node_mixin_unscopables(scope, prototype)
        }
        RealmDependentFinalizer::BaseAudioContextSecureContextSurface => {
            finalize_base_audio_context_realm_bindings(scope, prototype)
        }
        RealmDependentFinalizer::CryptoSecureContextSurface => {
            finalize_crypto_realm_bindings(scope, prototype)
        }
        RealmDependentFinalizer::XmlHttpRequestEventTargetState => {
            finalize_xml_http_request_event_target_realm_bindings(scope, prototype)
        }
        RealmDependentFinalizer::PointerEventSecureContextSurface => {
            finalize_pointer_event_realm_bindings(scope, prototype)
        }
        RealmDependentFinalizer::PerformanceObserverSupportedEntryTypes => {
            finalize_performance_observer_realm_bindings(scope, constructor.into())
        }
        RealmDependentFinalizer::NetworkInformationProfileMembers => {
            let profile = crate::fingerprint_profile::profile(scope);
            let section = profile.as_ref().and_then(|profile| profile.section("connection"));
            for name in ["type", "downlinkMax"] {
                if section.is_none_or(|section| section.get(name).is_none()) { let _ = prototype.delete(scope, v8str(scope, name).into()); }
            }
            Ok(())
        }
        RealmDependentFinalizer::HiddenInterface(tag) => finalize_hidden_interface(scope, prototype, tag),
    }
    .with_context(|| format!("failed to finalize intrinsic interface `{interface_name}`"))
}

/// 去掉隐藏接口原型上的 `constructor` 并替换标签；两者都由模板装成可配置属性。
fn finalize_hidden_interface(scope: &mut v8::PinScope<'_, '_>, prototype: v8::Local<'_, v8::Object>, tag: &'static str) -> Result<()> {
    let tag_key = v8::Symbol::get_to_string_tag(scope);
    for key in [v8str(scope, "constructor").into(), tag_key.into()] { anyhow::ensure!(prototype.delete(scope, key) == Some(true), "隐藏接口的原型属性不可删除"); }
    let installed = prototype.define_own_property(scope, tag_key.into(), v8str(scope, tag).into(), v8::PropertyAttribute::DONT_ENUM | v8::PropertyAttribute::READ_ONLY);
    anyhow::ensure!(installed == Some(true), "隐藏接口的标签安装失败");
    Ok(())
}

fn finalize_node_mixin_unscopables(
    scope: &mut v8::PinScope<'_, '_>,
    prototype: v8::Local<'_, v8::Object>,
) -> Result<()> {
    let unscopables = prototype
        .get(scope, v8::Symbol::get_unscopables(scope).into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .ok_or_else(|| anyhow!("intrinsic @@unscopables object is unavailable"))?;
    if unscopables.set_prototype(scope, v8::null(scope).into()) != Some(true) {
        return Err(anyhow!(
            "failed to set intrinsic @@unscopables null prototype"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn realm_dependent_finalizer_allowlist_excludes_static_member_owners() {
        let names = REALM_DEPENDENT_FINALIZER_ALLOWLIST
            .iter()
            .map(|(name, _)| *name)
            .collect::<Vec<_>>();
        assert_eq!(
            names,
            vec![
                "Document",
                "DocumentFragment",
                "Element",
                "DocumentType",
                "CharacterData",
                "BaseAudioContext",
                "Crypto",
                "XMLHttpRequestEventTarget",
                "PointerEvent",
                "PerformanceObserver",
                "NetworkInformation",
                "FileSystem",
                "FileSystemDirectoryEntry",
                "FileSystemDirectoryReader",
                "FileSystemEntry",
                "FileSystemFileEntry",
            ]
        );
        for static_owner in [
            "EventTarget",
            "Node",
            "HTMLAnchorElement",
            "HTMLAreaElement",
            "ElementInternals",
            "NavigationTransition",
            "XMLHttpRequest",
        ] {
            assert_eq!(realm_dependent_finalizer(static_owner), None);
        }
    }
}
