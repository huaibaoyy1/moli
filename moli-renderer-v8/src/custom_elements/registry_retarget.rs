use super::registry::{CustomElementRegistryAssociation, RegistryAssociationRetarget};
use crate::{document_runtime::DomHandle, dom::native::DomHost, native_bridge::JsContextHost};

/// 在结点仍相连时为 host 的 root 子树收集需保留的注册表关联，返回有序快照，无副作用。
pub(crate) fn registry_association_retargets_before_removal(
    host_ptr: *mut JsContextHost,
    root: DomHandle,
) -> Vec<RegistryAssociationRetarget> {
    let host = unsafe { &*host_ptr };
    let dom = host.dom_host();
    if !host.has_explicit_custom_element_registry_associations() && !dom.has_shadow_roots() {
        return Vec::new();
    }
    let mut retargets = Vec::new();
    for handle in dom.shadow_including_subtree(root) {
        if !should_record_import_clone_registry_association(dom, handle) {
            continue;
        }
        let Some(document) = dom.owner_document_handle(handle) else {
            continue;
        };
        let current = host.effective_custom_element_registry_association(handle);
        // 普通后代也可能继承显式祖先的关联；仅当当前结点已有显式关联时免查文档默认值。
        if host.custom_element_registry_association(handle).is_some()
            || current != host.default_custom_element_registry_association_for_document(document)
        {
            retargets.push(RegistryAssociationRetarget {
                handle,
                association: current,
            });
        }
    }
    retargets
}

pub(super) fn should_record_import_clone_registry_association(
    host: &DomHost,
    handle: DomHandle,
) -> bool {
    host.node(handle)
        .is_some_and(|node| node.is_document() || node.is_document_fragment() || node.is_element())
}

pub(crate) fn apply_registry_association_retargets(
    host_ptr: *mut JsContextHost,
    retargets: &[RegistryAssociationRetarget],
) {
    unsafe { &mut *host_ptr }.apply_custom_element_registry_association_retargets(retargets);
}

/// 为 host 本次解析产生的节点和声明式根设置注册表关联；已有根关联优先，无返回值。
pub(crate) fn apply_parser_created_null_registry_associations(
    host_ptr: *mut JsContextHost,
    handles: &[DomHandle],
) {
    let host = unsafe { &mut *host_ptr };
    for &handle in handles {
        if should_record_import_clone_registry_association(host.dom_host(), handle) {
            host.set_custom_element_registry_association(
                handle,
                CustomElementRegistryAssociation::Null,
            );
        }
    }
    let associations = host
        .dom_host()
        .declarative_shadow_roots_with_document_registry()
        .into_iter()
        .filter_map(|root| {
            if host.custom_element_registry_association(root).is_some() {
                return None;
            }
            let document = host.dom_host().owner_document_handle(root)?;
            Some((root, host.effective_custom_element_registry_association(document)))
        })
        .collect::<Vec<_>>();
    for (root, association) in associations {
        host.set_custom_element_registry_association(root, association);
    }
}
