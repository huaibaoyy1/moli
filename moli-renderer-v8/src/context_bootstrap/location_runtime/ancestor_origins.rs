//! Location只投影所属Document的祖先快照；不从当前JS Realm或父Window属性推算。
use crate::context_bootstrap::{WINDOW_LOCATION_HREF_SLOT, indexed_db::new_idb_dom_string_list};
use crate::util::{get_private_value, set_private_value};

const LIST_SLOT: &str = "__moliLocationAncestorOrigins";
const DOCUMENT_SLOT: &str = "__moliLocationAncestorOriginsDocument";
const EMPTY_SLOT: &str = "__moliLocationInactiveAncestorOrigins";

/// 返回Location所属Document的原生DOMStringList；参数共享同一PinScope生命周期，非法receiver沿原校验抛错，失活返回独立稳定空列表。
pub(super) fn for_location<'s>(scope: &mut v8::PinScope<'s, '_>, location: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    if get_private_value(scope, location, WINDOW_LOCATION_HREF_SLOT).is_none() {
        let _ = super::helpers::require_location_href_slot(scope, location);
        return None;
    }
    let context = location.get_creation_context(scope)?;
    let entry = scope.get_entered_or_microtask_context();
    let relevant_document = crate::util::context_host_ptr_from_context_slot(context).and_then(|host_ptr| {
        let host = unsafe { &*host_ptr };
        let identity = host.window_execution_context_identity_for_access_check(context)?;
        let document = host.location_ancestor_origins_for_context(identity)?;
        let allowed = crate::util::context_host_ptr_from_context_slot(entry) == Some(host_ptr) && host.window_execution_context_identity_for_access_check(entry)
            .is_some_and(|accessing| host.window_execution_context_can_access_dispatch_scope(accessing, identity.dispatch_scope()));
        Some((document, allowed))
    });
    if relevant_document.as_ref().is_some_and(|(_, allowed)| !allowed) {
        crate::native_bridge::throw_cross_origin_location_security_error(scope);
        return None;
    }
    let scope = &mut v8::ContextScope::new(scope, context);
    let Some(((document, origins), _)) = relevant_document else {
        if let Some(list) = get_private_value(scope, location, EMPTY_SLOT).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()) { return Some(list); }
        let list = new_idb_dom_string_list(scope, &[]);
        set_private_value(scope, location, EMPTY_SLOT, list.into());
        return Some(list);
    };
    let current = get_private_value(scope, location, DOCUMENT_SLOT).and_then(|value| v8::Local::<v8::BigInt>::try_from(value).ok()).map(|value| value.u64_value().0);
    if current == Some(document)
        && let Some(list) = get_private_value(scope, location, LIST_SLOT).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    {
        return Some(list);
    }
    let values = origins.serialize();
    let list = new_idb_dom_string_list(scope, &values);
    let document = v8::BigInt::new_from_u64(scope, document);
    set_private_value(scope, location, DOCUMENT_SLOT, document.into());
    set_private_value(scope, location, LIST_SLOT, list.into());
    Some(list)
}
