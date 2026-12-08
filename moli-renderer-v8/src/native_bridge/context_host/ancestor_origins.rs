//! Document出生时冻结的公开祖先视图；CSP和SOP继续使用原真实安全记录。
use super::{JsContextHost, OwnerDispatchScope, WindowExecutionContextIdentity};
use super::window_security_tokens::WindowAccessOrigin;
use crate::document_runtime::DomHandle;
use std::sync::{Arc, OnceLock};

#[derive(Debug, Default)]
pub(crate) struct AncestorOriginList { objects: Vec<WindowAccessOrigin> }

impl AncestorOriginList {
    /// 无参数；返回不可变原生空列表共享值，无JS对象、错误或Document反向引用。
    pub(super) fn empty() -> Arc<Self> {
        static EMPTY: OnceLock<Arc<AncestorOriginList>> = OnceLock::new();
        EMPTY.get_or_init(|| Arc::new(Self::default())).clone()
    }

    /// 无参数；返回JS列表需要的origin序列，仅在构建新Document包装时分配，无错误或跨Realm访问。
    pub(crate) fn serialize(&self) -> Vec<String> { self.objects.iter().map(WindowAccessOrigin::serialized_origin).collect() }
}

#[derive(Clone, Debug)]
pub(super) struct AncestorOriginSource {
    parent: WindowAccessOrigin,
    ancestors: Arc<AncestorOriginList>,
    referrer_policy: String,
}

impl AncestorOriginSource {
    /// 按冻结父视图和最终Document origin构建列表；参数为真实子origin，返回不可变列表，无getter属性读取或错误。
    fn create(&self, origin: &WindowAccessOrigin) -> Arc<AncestorOriginList> {
        let mut masked = self.referrer_policy == "no-referrer" || self.referrer_policy == "same-origin" && !same_origin(&self.parent, origin);
        let mut objects = Vec::with_capacity(self.ancestors.objects.len() + 1);
        objects.push(if masked { WindowAccessOrigin::Opaque { identity: None } } else { self.parent.clone() });
        for ancestor in &self.ancestors.objects {
            if masked && same_origin(ancestor, &self.parent) {
                objects.push(WindowAccessOrigin::Opaque { identity: None });
                continue;
            }
            objects.push(ancestor.clone());
            masked = false;
        }
        Arc::new(AncestorOriginList { objects })
    }
}

/// 只比较HTML same-origin；参数为真实origin对象，返回布尔，无domain放宽，未具identity的opaque彼此不同源。
fn same_origin(left: &WindowAccessOrigin, right: &WindowAccessOrigin) -> bool {
    match (left, right) {
        (WindowAccessOrigin::Tuple { serialized_origin: left, .. }, WindowAccessOrigin::Tuple { serialized_origin: right, .. }) => left == right,
        (WindowAccessOrigin::Opaque { identity: Some(left) }, WindowAccessOrigin::Opaque { identity: Some(right) }) => left == right,
        _ => false,
    }
}

impl JsContextHost {
    /// 在导航意图/初始出生时捕获祖先输入；参数为frame容器，返回原生快照，无跨源JS访问，缺失父origin按独立opaque处理。
    pub(in crate::native_bridge::context_host) fn capture_child_ancestor_origin_source(&self, handle: DomHandle) -> AncestorOriginSource {
        let parent = self.child_browsing_context_parent_handle(handle);
        let scope = parent.map(OwnerDispatchScope::Child).unwrap_or_else(|| self.child_browsing_context_popup_owner_id(handle).map_or(OwnerDispatchScope::Top, OwnerDispatchScope::LightweightPopup));
        let parent_origin = self.window_access_origin_for_dispatch_scope(scope).unwrap_or(WindowAccessOrigin::Opaque { identity: None });
        let ancestors = parent.and_then(|parent| self.child_browsing_contexts.get(&parent).map(|entry| entry.ancestor_origins.clone())).unwrap_or_else(AncestorOriginList::empty);
        // 公开祖先遮罩只取容器枚举属性，不能继承请求使用的父Document响应头/meta策略。
        let policy = self.dom_host().get_attribute(handle, "referrerpolicy").as_deref()
            .and_then(|raw| crate::referrer_policy::normalize_referrer_policy(raw).filter(|value| raw.eq_ignore_ascii_case(value))).unwrap_or_default();
        AncestorOriginSource { parent: parent_origin, ancestors, referrer_policy: policy }
    }

    /// 将已捕获输入绑定到刚提交Document；参数为frame与快照，返回空，无错误，缺失frame时不触及替代Document。
    pub(in crate::native_bridge::context_host) fn commit_child_ancestor_origins(&mut self, handle: DomHandle, source: AncestorOriginSource) {
        let origin = self.window_access_origin_for_dispatch_scope(OwnerDispatchScope::Child(handle)).unwrap_or(WindowAccessOrigin::Opaque { identity: None });
        let origins = source.create(&origin);
        if let Some(entry) = self.child_browsing_contexts.get_mut(&handle) { entry.ancestor_origins = origins; }
    }

    /// 读取Location原Realm仍关联的Document；参数为已捕获原生身份，返回Document键与不可变列表，失活时None，不跨越SOP取父Realm。
    pub(crate) fn location_ancestor_origins_for_context(&self, identity: WindowExecutionContextIdentity) -> Option<(u64, Arc<AncestorOriginList>)> {
        if !self.window_execution_context_identity_is_current(identity) { return None; }
        match identity.dispatch_scope() {
            OwnerDispatchScope::Top => Some((self.document_handle().index() as u64, AncestorOriginList::empty())),
            OwnerDispatchScope::Child(handle) => {
                if !self.child_browsing_context_is_live(handle) { return None; }
                let document = self.child_browsing_context_document_handle(handle)?.index() as u64;
                Some((document, self.child_browsing_contexts.get(&handle)?.ancestor_origins.clone()))
            }
            OwnerDispatchScope::LightweightPopup(popup) => Some((self.lightweight_popup_document_handle(popup)?.index() as u64, AncestorOriginList::empty())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 参数为规范化tuple origin；返回测试原生对象，静态URL无解析错误，不使用document.domain放宽。
    fn origin(value: &str) -> WindowAccessOrigin {
        WindowAccessOrigin::from_serialized_origin(value.to_owned(), None).expect("static tuple origin")
    }

    /// 无参数；断言遮罩只延续到首个不同源祖先，失败时panic，不运行V8或网络。
    #[test]
    fn masking_stops_at_distinct_origin_and_keeps_existing_masks() {
        let source = AncestorOriginSource {
            parent: origin("https://a.test"),
            ancestors: Arc::new(AncestorOriginList { objects: vec![origin("https://a.test"), origin("https://b.test"), WindowAccessOrigin::Opaque { identity: None }] }),
            referrer_policy: "no-referrer".to_owned(),
        };
        assert_eq!(source.create(&origin("https://a.test")).serialize(), ["null", "null", "https://b.test", "null"]);
    }

    /// 无参数；断言same-origin策略按最终目标origin判定，失败时panic，不根据初始请求URL判定。
    #[test]
    fn same_origin_policy_uses_final_document_origin() {
        let source = AncestorOriginSource { parent: origin("https://a.test"), ancestors: AncestorOriginList::empty(), referrer_policy: "same-origin".to_owned() };
        assert_eq!(source.create(&origin("https://a.test")).serialize(), ["https://a.test"]);
        assert_eq!(source.create(&origin("https://b.test")).serialize(), ["null"]);
    }

    /// 无参数；断言公开遮罩不使用domain放宽或opaque序列化碰撞，失败时panic，无JS对象访问。
    #[test]
    fn mask_comparison_rejects_domain_and_null_shortcuts() {
        let left = WindowAccessOrigin::from_serialized_origin("https://a.test".to_owned(), Some("test".to_owned())).unwrap();
        let right = WindowAccessOrigin::from_serialized_origin("https://b.test".to_owned(), Some("test".to_owned())).unwrap();
        assert!(left.can_access(&right));
        assert!(!same_origin(&left, &right));
        assert!(!same_origin(&WindowAccessOrigin::Opaque { identity: None }, &WindowAccessOrigin::Opaque { identity: None }));
    }
}
