//! 子框架导航的发起方：决定请求的 `Referer`、`Sec-Fetch-Site` 与新文档的 `document.referrer`。

use super::{ChildBrowsingContextBootstrap, JsContextHost, OwnerDispatchScope};
use crate::{
    document_runtime::DomHandle, dom::native::Node, runtime::RendererNavigationInitiator,
};

impl JsContextHost {
    /// 由框架元素的属性（`src`、`srcdoc`）触发的导航，发起方是元素所在文档。
    pub(in crate::native_bridge::context_host) fn embedder_navigation_initiator(
        &self,
        frame: DomHandle,
    ) -> RendererNavigationInitiator {
        self.element_navigation_initiator(frame)
    }

    /// 由元素（框架、链接、表单）触发的导航；元素上的 `referrerpolicy` 与 `rel=noreferrer` 优先于文档策略。
    fn element_navigation_initiator(&self, element: DomHandle) -> RendererNavigationInitiator {
        let dom = self.dom_host();
        let document = dom
            .node(element)
            .and_then(Node::owner_document)
            .unwrap_or_else(|| self.document_handle());
        let suppressed = !dom.is_html_element_named(element, "iframe")
            && dom.get_attribute(element, "rel").is_some_and(|rel| {
                rel.split_ascii_whitespace()
                    .any(|token| token.eq_ignore_ascii_case("noreferrer"))
            });
        let policy = if suppressed {
            Some("no-referrer".to_owned())
        } else {
            dom.get_attribute(element, "referrerpolicy")
                .as_deref()
                .and_then(crate::referrer_policy::normalize_referrer_policy)
        };
        self.document_navigation_initiator(document, policy)
    }

    fn document_navigation_initiator(
        &self,
        document: DomHandle,
        policy: Option<String>,
    ) -> RendererNavigationInitiator {
        let url = self
            .owner_dispatch_scope_for_node(document)
            .and_then(|scope| self.document_referrer_source_url_for_dispatch_scope(scope))
            .unwrap_or_else(|| self.document_url_for_handle(document));
        let origin = moli_url::WebOrigin::from_serialized(
            &self.document_security_origin(document).ascii_serialization(),
        );
        let policy = policy.or_else(|| {
            crate::context_bootstrap::document_referrer_policy_for_native_document(self, document)
        });
        RendererNavigationInitiator::new(url, origin, policy)
    }

    /// 把 `frame` 已排队的导航记为当前脚本所在窗口发起。
    pub(crate) fn record_script_navigation_initiator(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        frame: DomHandle,
    ) {
        let document = match self.incumbent_owner_dispatch_scope(scope) {
            OwnerDispatchScope::Top => Some(self.document_handle()),
            OwnerDispatchScope::Child(child) => self.child_browsing_context_document_handle(child),
            OwnerDispatchScope::LightweightPopup(popup) => {
                self.lightweight_popup_document_handle(popup)
            }
        };
        if let Some(document) = document {
            let initiator = self.document_navigation_initiator(document, None);
            self.set_pending_navigation_initiator(frame, initiator);
        }
    }

    /// 把 `frame` 已排队的导航记为 `element`（链接或表单）发起。
    pub(crate) fn record_element_navigation_initiator(
        &mut self,
        element: DomHandle,
        frame: DomHandle,
    ) {
        let initiator = self.element_navigation_initiator(element);
        self.set_pending_navigation_initiator(frame, initiator);
    }

    fn set_pending_navigation_initiator(
        &mut self,
        frame: DomHandle,
        initiator: RendererNavigationInitiator,
    ) {
        if let Some(entry) = self.child_browsing_contexts.get_mut(&frame) {
            entry.pending_navigation_initiator = Some(initiator);
        }
    }

    /// 本地协议（`srcdoc`、`about:`、`blob:`、`data:`）新文档的 `document.referrer`。
    ///
    /// 与 Chrome 实测一致：`about:blank#x` 这类地址没有来源，其余按普通导航的策略计算。
    pub(in crate::native_bridge::context_host) fn local_document_referrer(
        initiator: &RendererNavigationInitiator,
        bootstrap: &ChildBrowsingContextBootstrap,
    ) -> String {
        let url = match bootstrap {
            ChildBrowsingContextBootstrap::Srcdoc { .. } => url::Url::parse("about:srcdoc").ok(),
            _ => Self::child_browsing_context_bootstrap_url(bootstrap),
        };
        let Some(url) = url else {
            return String::new();
        };
        let plain_about = matches!(url.as_str(), "about:blank" | "about:srcdoc");
        if url.scheme() == "about" && !plain_about {
            return String::new();
        }
        initiator.document_referrer(&url)
    }
}
