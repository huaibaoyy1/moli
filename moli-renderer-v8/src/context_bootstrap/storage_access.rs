//! `document.requestStorageAccess(types)`：Chrome 只校验请求并授予访问，不返回 `StorageAccessHandle`。

use crate::native_bridge::OwnerDispatchScope;
use crate::util::{context_host_ptr_from_global_bridge, v8_string};
use crate::webidl;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StorageAccessPermissionState {
    Granted,
    Denied,
    Prompt,
}

impl StorageAccessPermissionState {
    fn from_label(label: &str) -> Self {
        match label {
            "granted" => Self::Granted,
            "denied" => Self::Denied,
            _ => Self::Prompt,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct StorageAccessRequestPolicy {
    outermost: bool,
    third_party_partitioned: bool,
    permission: StorageAccessPermissionState,
    transient_user_activation: bool,
}

impl StorageAccessRequestPolicy {
    fn allows_request(self) -> bool {
        if self.outermost {
            return true;
        }
        match self.permission {
            StorageAccessPermissionState::Granted => true,
            StorageAccessPermissionState::Denied => false,
            StorageAccessPermissionState::Prompt => {
                !self.third_party_partitioned || self.transient_user_activation
            }
        }
    }
}

struct StorageAccessRequestContext {
    ambient_storage_key: String,
    policy: StorageAccessRequestPolicy,
}

/// 请求的存储类型；成员按 IDL 名称排序，与读取顺序一致。
#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "StorageAccessTypes")]
struct StorageAccessTypes {
    #[webidl(name = "BroadcastChannel", default = false)]
    broadcast_channel: bool,
    #[webidl(name = "SharedWorker", default = false)]
    shared_worker: bool,
    #[webidl(default = false)]
    all: bool,
    #[webidl(default = false)]
    caches: bool,
    #[webidl(default = false)]
    cookies: bool,
    #[webidl(name = "createObjectURL", default = false)]
    create_object_url: bool,
    #[webidl(default = false)]
    estimate: bool,
    #[webidl(name = "getDirectory", default = false)]
    get_directory: bool,
    #[webidl(name = "indexedDB", default = false)]
    indexed_db: bool,
    #[webidl(name = "localStorage", default = false)]
    local_storage: bool,
    #[webidl(default = false)]
    locks: bool,
    #[webidl(name = "revokeObjectURL", default = false)]
    revoke_object_url: bool,
    #[webidl(name = "sessionStorage", default = false)]
    session_storage: bool,
}

impl StorageAccessTypes {
    fn requests_any_access(&self) -> bool {
        self.all
            || self.cookies
            || self.session_storage
            || self.local_storage
            || self.indexed_db
            || self.locks
            || self.caches
            || self.get_directory
            || self.estimate
            || self.create_object_url
            || self.revoke_object_url
            || self.broadcast_channel
            || self.shared_worker
    }
}

/// Implements the options overload of `Document.requestStorageAccess()`.
///
/// The no-argument cookie overload remains owned by `Document`; this function
/// is called only when script supplied a `StorageAccessTypes` dictionary.
pub(crate) fn request_storage_access_with_types<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
) {
    let types = match webidl::parse_dictionary::<StorageAccessTypes>(
        scope,
        args.get(0),
        webidl::Context::argument("Document.requestStorageAccess", 1),
    ) {
        Ok(Some(types)) => types,
        Ok(None) => StorageAccessTypes::default(),
        Err(error) => {
            reject_type_error(scope, resolver, &error.to_string());
            return;
        }
    };
    if !types.requests_any_access() {
        reject_dom_exception(
            scope,
            resolver,
            "SecurityError",
            "You must request access for at least one storage/communication medium.",
        );
        return;
    }
    let Some(request_context) = current_window_storage_access_request_context(scope) else {
        reject_dom_exception(
            scope,
            resolver,
            "InvalidStateError",
            "The document storage context is unavailable.",
        );
        return;
    };
    if !has_tuple_origin(&request_context.ambient_storage_key) {
        reject_dom_exception(
            scope,
            resolver,
            "NotAllowedError",
            "Storage access is unavailable for an opaque origin.",
        );
        return;
    };
    if !request_context.policy.allows_request() {
        reject_dom_exception(
            scope,
            resolver,
            "NotAllowedError",
            "Storage access requires permission and transient user activation.",
        );
        return;
    }
    let _ = resolver.resolve(scope, v8::undefined(scope).into());
}

fn current_window_storage_access_request_context(
    scope: &mut v8::PinScope<'_, '_>,
) -> Option<StorageAccessRequestContext> {
    let host_ptr = context_host_ptr_from_global_bridge(scope)?;
    // SAFETY: the global bridge owns the host for each live Window realm in
    // this isolate. Identity, storage context, permission state, and protocol
    // activation are copied while the current V8 context is entered.
    let host = unsafe { &mut *host_ptr };
    let identity = host.current_runtime_window_execution_context_identity(scope)?;
    let ambient_storage_key = host
        .storage_context_for_window_execution_context_identity(identity)?
        .storage_key()
        .serialized_storage_key();
    let storage_key = moli_storage_key::deserialize_serialized_storage_key(&ambient_storage_key)?;
    let embedding_origin = moli_url::origin_ascii_serialization(host.document_url());
    let permission = StorageAccessPermissionState::from_label(host.permission_state_for_origins(
        "storage-access",
        storage_key.origin(),
        &embedding_origin,
    ));
    let outermost = matches!(
        identity.dispatch_scope(),
        OwnerDispatchScope::Top | OwnerDispatchScope::LightweightPopup(_)
    );
    Some(StorageAccessRequestContext {
        ambient_storage_key,
        policy: StorageAccessRequestPolicy {
            outermost,
            third_party_partitioned: storage_key.is_third_party_partitioned(),
            permission,
            transient_user_activation: host.protocol_user_gesture_activation(),
        },
    })
}

/// 存储键属于有来源的文档；不透明来源没有可授予的存储。
fn has_tuple_origin(ambient_storage_key: &str) -> bool {
    moli_storage_key::deserialize_serialized_storage_key(ambient_storage_key).is_some_and(|storage_key| storage_key.origin() != "null")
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

fn reject_dom_exception<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    name: &str,
    message: &str,
) {
    let error = crate::context_bootstrap::new_dom_exception_value(scope, message, name);
    let _ = resolver.reject(scope, error);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy(
        outermost: bool,
        third_party_partitioned: bool,
        permission: StorageAccessPermissionState,
        transient_user_activation: bool,
    ) -> StorageAccessRequestPolicy {
        StorageAccessRequestPolicy {
            outermost,
            third_party_partitioned,
            permission,
            transient_user_activation,
        }
    }

    #[test]
    fn storage_access_key_rejects_opaque_origins() {
        let opaque = moli_storage_key::MoliStorageKey::new(
            "null".to_owned(),
            "https://top.test".to_owned(),
            Some(moli_storage_key::OpaqueOriginNonce::new(7)),
            moli_storage_key::StoragePartitionRelation::Unknown,
        )
        .serialized_storage_key();
        assert!(!has_tuple_origin(&opaque));
        assert!(has_tuple_origin(&moli_storage_key::partitioned_storage_key("https://embedded.test", "https://top.test")));
    }

    #[test]
    fn outermost_storage_access_does_not_require_permission_or_activation() {
        assert!(policy(true, false, StorageAccessPermissionState::Denied, false).allows_request());
    }

    #[test]
    fn same_site_and_aba_storage_access_can_use_autogrant() {
        let aba_key = moli_storage_key::MoliStorageKey::first_party_from_url(
            &url::Url::parse("https://top.test/inner").expect("ABA URL"),
            None,
        )
        .with_cross_site_ancestor();
        assert!(!aba_key.is_third_party_partitioned());
        assert!(aba_key.has_cross_site_ancestor());
        assert!(
            policy(
                false,
                aba_key.is_third_party_partitioned(),
                StorageAccessPermissionState::Prompt,
                false,
            )
            .allows_request()
        );
    }

    #[test]
    fn third_party_prompt_requires_transient_user_activation() {
        assert!(!policy(false, true, StorageAccessPermissionState::Prompt, false).allows_request());
        assert!(policy(false, true, StorageAccessPermissionState::Prompt, true).allows_request());
    }

    #[test]
    fn existing_storage_access_grant_does_not_require_activation() {
        assert!(
            policy(false, true, StorageAccessPermissionState::Granted, false,).allows_request()
        );
    }

    #[test]
    fn denied_storage_access_rejects_even_with_activation() {
        assert!(!policy(false, true, StorageAccessPermissionState::Denied, true).allows_request());
    }
}
