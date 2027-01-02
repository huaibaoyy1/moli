//! 子框架导航的发起方：决定请求的 `Referer`、`Sec-Fetch-Site` 与新文档的 `document.referrer`。

use super::{
    ChildBrowsingContextBootstrap, JsContextHost, OwnerDispatchScope,
    child_frames::PendingNavigationInitiator,
    window_security_tokens::WindowAccessOrigin,
};
use crate::{
    document_runtime::DomHandle, dom::native::Node, runtime::RendererNavigationInitiator,
};

/// 发起 `javascript:` 导航前的检查结果。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum JavascriptUrlNavigationCheck {
    Allowed,
    /// 发起方与目标不同源。
    CrossOrigin,
    /// 发起方自己的内容安全策略不允许，违规事件已派发。
    BlockedByPolicy,
}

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
        let is_iframe = dom.is_html_element_named(element, "iframe");
        let suppressed = !is_iframe
            && dom.get_attribute(element, "rel").is_some_and(|rel| {
                rel.split_ascii_whitespace()
                    .any(|token| token.eq_ignore_ascii_case("noreferrer"))
            });
        let policy = if suppressed {
            Some("no-referrer".to_owned())
        } else {
            // 与 Chrome 一致，`<frame>`、`<object>`、`<embed>`、`<form>` 没有 `referrerpolicy` 属性。
            (is_iframe || ["a", "area"].iter().any(|name| dom.is_html_element_named(element, name)))
                .then(|| dom.get_attribute(element, "referrerpolicy"))
                .flatten()
                .as_deref()
                .and_then(moli_fetch::html_referrer_policy)
                .map(str::to_owned)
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

    /// `source` 的文档能否让子框架 `frame` 执行 `javascript:` 地址：两者须同域，`document.domain`
    /// 放宽后按放宽的结果判断。
    ///
    /// shortcut: 两边都是不透明来源时视为同一来源（自己跳自己、`data:` 页里的空白框架），
    /// 不区分两个互不相干的 `data:` 页；遇到依赖它的页面时比较来源标识。
    fn javascript_url_scope_can_access(&self, source: OwnerDispatchScope, frame: DomHandle) -> bool {
        match (
            self.window_access_origin_for_dispatch_scope(source),
            self.child_window_access_origin(frame),
        ) {
            (Some(WindowAccessOrigin::Opaque { .. }), Some(WindowAccessOrigin::Opaque { .. })) => {
                true
            }
            (Some(source), Some(target)) => source.can_access(&target),
            _ => false,
        }
    }

    /// 当前脚本让子框架 `frame` 跳到 `javascript:` 地址前的检查；同源但被发起方的内容安全策略
    /// 拦下时，违规事件发给发起方。自己跳自己由执行前的检查负责。
    pub(crate) fn check_script_javascript_url_navigation(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        frame: DomHandle,
        url: &url::Url,
    ) -> JavascriptUrlNavigationCheck {
        let source = self.incumbent_owner_dispatch_scope(scope);
        if source == OwnerDispatchScope::Child(frame) {
            return JavascriptUrlNavigationCheck::Allowed;
        }
        self.check_javascript_url_navigation_from(scope, source, frame, url)
    }

    /// 由框架元素的 `src` 触发的 `javascript:` 导航，发起方是元素所在文档。
    pub(in crate::native_bridge::context_host) fn check_embedder_javascript_url_navigation(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        frame: DomHandle,
        url: &url::Url,
    ) -> JavascriptUrlNavigationCheck {
        let source = self
            .owner_dispatch_scope_for_node(frame)
            .unwrap_or(OwnerDispatchScope::Top);
        self.check_javascript_url_navigation_from(scope, source, frame, url)
    }

    fn check_javascript_url_navigation_from(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        source: OwnerDispatchScope,
        frame: DomHandle,
        url: &url::Url,
    ) -> JavascriptUrlNavigationCheck {
        if !self.javascript_url_scope_can_access(source, frame) {
            return JavascriptUrlNavigationCheck::CrossOrigin;
        }
        let csp_source = crate::javascript_url::csp_source(url);
        if self.allows_inline_javascript_navigation_by_csp(scope, source, &csp_source) {
            JavascriptUrlNavigationCheck::Allowed
        } else {
            JavascriptUrlNavigationCheck::BlockedByPolicy
        }
    }

    fn dispatch_scope_document(&self, scope: OwnerDispatchScope) -> Option<DomHandle> {
        match scope {
            OwnerDispatchScope::Top => Some(self.document_handle()),
            OwnerDispatchScope::Child(child) => self.child_browsing_context_document_handle(child),
            OwnerDispatchScope::LightweightPopup(popup) => {
                self.lightweight_popup_document_handle(popup)
            }
        }
    }

    /// 把 `frame` 已排队的导航记为当前脚本所在窗口发起。
    pub(crate) fn record_script_navigation_initiator(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        frame: DomHandle,
    ) {
        let source = self.incumbent_owner_dispatch_scope(scope);
        if let Some(document) = self.dispatch_scope_document(source) {
            let initiator = self.document_navigation_initiator(document, None);
            self.set_pending_navigation_initiator(frame, source, initiator);
        }
    }

    /// 把 `frame` 已排队的导航记为 `element`（链接或表单）发起。
    pub(crate) fn record_element_navigation_initiator(
        &mut self,
        element: DomHandle,
        frame: DomHandle,
    ) {
        let initiator = self.element_navigation_initiator(element);
        let source = self
            .owner_dispatch_scope_for_node(element)
            .unwrap_or(OwnerDispatchScope::Top);
        self.set_pending_navigation_initiator(frame, source, initiator);
    }

    fn set_pending_navigation_initiator(
        &mut self,
        frame: DomHandle,
        source: OwnerDispatchScope,
        initiator: RendererNavigationInitiator,
    ) {
        let allows_javascript_url = self.javascript_url_scope_can_access(source, frame);
        let parent = self
            .owner_dispatch_scope_for_node(frame)
            .unwrap_or(OwnerDispatchScope::Top);
        let policy = (source != parent)
            .then(|| self.inheritable_document_policy(source))
            .flatten()
            .map(Box::new);
        if let Some(entry) = self.child_browsing_contexts.get_mut(&frame) {
            entry.pending_navigation_initiator = Some(PendingNavigationInitiator {
                initiator,
                allows_javascript_url,
                policy,
            });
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
