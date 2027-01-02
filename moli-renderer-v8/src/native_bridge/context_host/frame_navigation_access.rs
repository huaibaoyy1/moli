//! 沙箱对表单、弹窗的限制，以及一个框架能否导航另一个框架（Chrome 的 `Frame::CanNavigate`）。

use super::{JsContextHost, OwnerDispatchScope};
use crate::document_runtime::{DocumentSandboxPolicy, DomHandle};

impl JsContextHost {
    /// 指定窗口当前文档的沙箱限制；窗口已不存在时按没有沙箱处理。
    pub(crate) fn sandbox_policy_for_dispatch_scope(
        &self,
        owner: OwnerDispatchScope,
    ) -> DocumentSandboxPolicy {
        match owner {
            OwnerDispatchScope::Top => Some(self.document_policy_container().sandbox),
            OwnerDispatchScope::Child(handle) => self
                .child_browsing_contexts
                .get(&handle)
                .map(|entry| entry.document_sandbox_policy()),
            OwnerDispatchScope::LightweightPopup(popup_id) => self
                .lightweight_popup_policy_container(popup_id)
                .map(|policy| policy.sandbox),
        }
        .unwrap_or_default()
    }

    /// 元素所属文档的沙箱限制。
    pub(crate) fn sandbox_policy_for_node(&self, node: DomHandle) -> DocumentSandboxPolicy {
        self.owner_dispatch_scope_for_node(node)
            .map(|owner| self.sandbox_policy_for_dispatch_scope(owner))
            .unwrap_or_default()
    }

    /// 发起脚本所在的窗口；`location` 等属性会先进入目标窗口的上下文，要看真正的调用方。
    pub(crate) fn incumbent_owner_dispatch_scope(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
    ) -> OwnerDispatchScope {
        scope
            .get_incumbent_context()
            .filter(|context| {
                crate::util::context_host_ptr_from_context_slot(*context)
                    .is_some_and(|host| std::ptr::eq(host, self))
            })
            .and_then(|context| self.window_execution_context_identity_for_access_check(context))
            .map(|identity| identity.dispatch_scope())
            .unwrap_or_else(|| self.entered_owner_dispatch_scope(scope))
    }

    /// `source` 能否让 `target` 跳转。
    ///
    /// 自己与后代总是可以；沙箱框架跳顶层要有对应开关，其余一律不行；没有沙箱时，
    /// 顶层随意，其他框架要求自己与它或它的某个祖先同源。
    ///
    /// shortcut: 没有实现“跨站子框架未经用户点击不能跳走顶层页”的拦截，遇到依赖它的页面时补。
    pub(crate) fn frame_can_navigate(
        &self,
        source: OwnerDispatchScope,
        target: OwnerDispatchScope,
    ) -> bool {
        let OwnerDispatchScope::Child(source_handle) = source else {
            return true;
        };
        if source == target {
            return true;
        }
        let sandbox = self.sandbox_policy_for_dispatch_scope(source);
        let root = self
            .child_browsing_context_popup_owner_id(source_handle)
            .map_or(OwnerDispatchScope::Top, OwnerDispatchScope::LightweightPopup);
        let OwnerDispatchScope::Child(target_handle) = target else {
            return target != root
                || !sandbox.sandboxes_document_domain
                || sandbox.allows_top_navigation
                || (sandbox.allows_top_navigation_by_user_activation
                    && self.has_transient_user_activation());
        };
        let source_origin = (!sandbox.sandboxes_document_domain)
            .then(|| self.window_access_origin_for_dispatch_scope(source))
            .flatten();
        let same_origin = |owner: OwnerDispatchScope| {
            source_origin.as_ref().is_some_and(|origin| {
                self.window_access_origin_for_dispatch_scope(owner)
                    .is_some_and(|target| origin.can_access(&target))
            })
        };
        let mut current = Some(target_handle);
        while let Some(handle) = current {
            if handle == source_handle || same_origin(OwnerDispatchScope::Child(handle)) {
                return true;
            }
            current = self.child_browsing_context_parent_handle(handle);
        }
        same_origin(root)
    }

    /// `window.open`、链接与表单的 `_parent`、`_top` 能否跳转；`to_top` 区分两者。
    pub(crate) fn frame_can_navigate_ancestor(
        &self,
        source: OwnerDispatchScope,
        to_top: bool,
    ) -> bool {
        let OwnerDispatchScope::Child(handle) = source else {
            return true;
        };
        let root = self
            .child_browsing_context_popup_owner_id(handle)
            .map_or(OwnerDispatchScope::Top, OwnerDispatchScope::LightweightPopup);
        let target = match self.child_browsing_context_parent_handle(handle) {
            Some(parent) if !to_top => OwnerDispatchScope::Child(parent),
            _ => root,
        };
        self.frame_can_navigate(source, target)
    }
}
