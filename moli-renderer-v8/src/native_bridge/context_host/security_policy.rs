use super::{JsContextHost, OwnerDispatchScope};
use crate::{
    content_security_policy::{
        ContentSecurityPolicyDisposition, ContentSecurityPolicyNonUrlKind, ContentSecurityPolicyRedirectStatus,
        ContentSecurityPolicyScriptElementRequest,
        ContentSecurityPolicyViolationEventFields, TrustedTypesCheck, TrustedTypesForScriptRequirements,
    },
    context_bootstrap::CHILD_BROWSING_CONTEXT_HANDLE_SLOT,
    document_runtime::{
        DocumentContentSecurityPolicyCheck, DocumentContentSecurityPolicyViolation,
        DocumentPolicyContainer, DocumentSubresourceCspKind, DomHandle, EventTargetHandle,
        create_content_security_policy_violation_event,
    },
    native_bridge::{
        active_child_window_handle, active_lightweight_popup_id,
        child_window_handle_from_marker_data, entered_child_window_handle,
    },
    util::get_private_value,
};

#[derive(Debug)]
#[must_use = "the caller must stop a request when CSP blocks it"]
pub(crate) enum DocumentCspOutcome {
    Allowed,
    Blocked(DocumentContentSecurityPolicyViolation),
}

impl DocumentCspOutcome {
    pub(crate) fn is_blocked(&self) -> bool {
        matches!(self, Self::Blocked(_))
    }
}

#[derive(Debug, Clone)]
struct OwnerDocumentPolicySnapshot {
    document_handle: Option<DomHandle>,
    document_url: url::Url,
    policy_container: DocumentPolicyContainer,
}

/// 本地协议新文档从发起方或父文档继承的策略，在发起跳转时取出，之后发起方消失也不受影响。
#[derive(Debug, Clone)]
pub(in crate::native_bridge::context_host) struct InheritableDocumentPolicy {
    referrer_policy: Option<String>,
    enforced: Vec<String>,
    report_only: Vec<String>,
    reporting_endpoints: crate::content_security_policy::ContentSecurityPolicyReportingEndpoints,
    /// 匹配 `'self'` 用的地址。
    self_url: url::Url,
}

const JAVASCRIPT_URL_TRUSTED_TYPES_SINK: &str = "Location href";

fn security_origin_from_serialized(origin: &str) -> url::Origin {
    url::Url::parse(origin).map_or_else(|_| url::Origin::new_opaque(), |url| url.origin())
}

fn policy_child_window_handle(scope: &mut v8::PinScope<'_, '_>) -> Option<DomHandle> {
    if let Some(handle) = active_child_window_handle(scope) {
        return Some(handle);
    }
    let global = scope.get_current_context().global(scope);
    get_private_value(scope, global, CHILD_BROWSING_CONTEXT_HANDLE_SLOT)
        .and_then(|value| child_window_handle_from_marker_data(scope, value))
}

fn policy_owner_dispatch_scope(scope: &mut v8::PinScope<'_, '_>) -> OwnerDispatchScope {
    if let Some(handle) = policy_child_window_handle(scope) {
        return OwnerDispatchScope::Child(handle);
    }
    if let Some(popup_id) = active_lightweight_popup_id(scope) {
        return OwnerDispatchScope::LightweightPopup(popup_id);
    }
    OwnerDispatchScope::Top
}

impl DocumentCspOutcome {
    pub(crate) fn blocks_request(&self) -> bool {
        matches!(self, Self::Blocked(_))
    }

    pub(crate) fn into_blocking_violation(self) -> Option<DocumentContentSecurityPolicyViolation> {
        match self {
            Self::Blocked(violation) => Some(violation),
            Self::Allowed => None,
        }
    }
}

impl JsContextHost {
    fn owner_document_policy_snapshot(
        &self,
        owner: OwnerDispatchScope,
    ) -> Option<OwnerDocumentPolicySnapshot> {
        match owner {
            OwnerDispatchScope::Top => {
                // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
                let runtime = unsafe { &*self.runtime };
                Some(OwnerDocumentPolicySnapshot {
                    document_handle: Some(runtime.document_handle()),
                    document_url: runtime.document_url().clone(),
                    policy_container: runtime.document_policy_container().clone(),
                })
            }
            OwnerDispatchScope::Child(handle) => {
                let policy_container =
                    self.child_browsing_context_policy_container_snapshot(handle)?;
                Some(OwnerDocumentPolicySnapshot {
                    document_handle: self.child_browsing_context_document_handle(handle),
                    document_url: match &policy_container.csp_self_url {
                        Some(url) => url.clone(),
                        None => self.child_browsing_context_current_url(handle)?,
                    },
                    policy_container,
                })
            }
            OwnerDispatchScope::LightweightPopup(popup_id) => Some(OwnerDocumentPolicySnapshot {
                document_handle: self.lightweight_popup_document_handle(popup_id),
                document_url: self.lightweight_popup_document_url(popup_id)?,
                policy_container: self.lightweight_popup_policy_container(popup_id)?.clone(),
            }),
        }
    }

    pub(crate) fn document_policy_container(
        &self,
    ) -> &crate::document_runtime::DocumentPolicyContainer {
        // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
        unsafe { &*self.runtime }.document_policy_container()
    }

    pub(crate) fn document_connect_policy_snapshot_for_owner(
        &self,
        owner: OwnerDispatchScope,
    ) -> Option<crate::document_runtime::DocumentConnectPolicySnapshot> {
        let snapshot = self.owner_document_policy_snapshot(owner)?;
        Some(
            crate::document_runtime::DocumentConnectPolicySnapshot::from_policy_container(
                &snapshot.policy_container,
            ),
        )
    }

    /// 当前 Realm 的文档是否被权限策略禁止使用 `feature`。
    pub(crate) fn permissions_policy_denies(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
        feature: &str,
    ) -> bool {
        self.document_permissions_policy_for_owner(policy_owner_dispatch_scope(scope))
            .is_some_and(|policy| !policy.allows(feature))
    }

    /// 当前 Realm 的文档是否在与顶层页面跨源的框架里；通知与推送据此一律拒绝。
    pub(crate) fn current_document_is_cross_origin_child(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
    ) -> bool {
        matches!(
            policy_owner_dispatch_scope(scope),
            OwnerDispatchScope::Child(handle)
                if !self.child_browsing_context_is_same_origin_with_top(handle)
        )
    }

    pub(crate) fn document_permissions_policy_for_owner(
        &self,
        owner: OwnerDispatchScope,
    ) -> Option<crate::permissions_policy::DocumentPermissionsPolicy> {
        match owner {
            OwnerDispatchScope::Top => {
                Some(self.document_policy_container().permissions_policy.clone())
            }
            OwnerDispatchScope::Child(handle) => self
                .frame_owner_current_child_snapshot(handle)
                .map(|snapshot| {
                    snapshot
                        .settings
                        .document_policy_container
                        .permissions_policy
                }),
            OwnerDispatchScope::LightweightPopup(popup_id) => self
                .lightweight_popup_policy_container(popup_id)
                .map(|policy| policy.permissions_policy.clone()),
        }
    }

    pub(crate) fn document_permissions_policy_for_document_handle(
        &self,
        document: DomHandle,
    ) -> Option<crate::permissions_policy::DocumentPermissionsPolicy> {
        if document == self.document_handle() {
            return Some(self.document_policy_container().permissions_policy.clone());
        }
        if let Some(popup_id) = self.lightweight_popup_id_for_document_handle(document) {
            return self
                .lightweight_popup_policy_container(popup_id)
                .map(|policy| policy.permissions_policy.clone());
        }
        let child_handle = self.child_browsing_context_host_for_document_handle(document)?;
        let snapshot = self.frame_owner_current_child_snapshot(child_handle)?;
        (snapshot.document_handle == document).then_some(
            snapshot
                .settings
                .document_policy_container
                .permissions_policy,
        )
    }

    // Read the committed owner's security origin, including inherited blank
    // documents and sandboxing. A pending navigation's URL is not authority.
    pub(crate) fn document_security_origin(&self, document: DomHandle) -> url::Origin {
        if document == self.document_handle() && self.document_sandbox_policy().forces_opaque_origin
        {
            return url::Origin::new_opaque();
        }
        if let Some(child) = self.child_browsing_context_host_for_document_handle(document) {
            return self
                .child_document_security_origin(child)
                .unwrap_or_else(url::Origin::new_opaque);
        }
        let serialized = (document == self.document_handle())
            .then(|| {
                self.frame_owner_store
                    .current_main_owner_snapshot()
                    .map(|owner| owner.settings.origin)
            })
            .flatten()
            .or_else(|| {
                self.lightweight_popup_id_for_document_handle(document)
                    .and_then(|popup| self.lightweight_popup_origin(popup))
            });
        serialized.map_or_else(
            || self.document_url_for_handle(document).origin(),
            |origin| security_origin_from_serialized(&origin),
        )
    }

    // Commit observers run before the adapter updates its Document-handle map.
    pub(crate) fn child_document_security_origin(&self, child: DomHandle) -> Option<url::Origin> {
        let owner = self.frame_owner_store.current_child_owner_snapshot(child)?;
        Some(
            if owner
                .settings
                .document_policy_container
                .sandbox
                .forces_opaque_origin
            {
                url::Origin::new_opaque()
            } else {
                security_origin_from_serialized(&owner.settings.origin)
            },
        )
    }

    pub(crate) fn trusted_types_for_script_requirements_for_owner(
        &self,
        owner: OwnerDispatchScope,
    ) -> Option<TrustedTypesForScriptRequirements> {
        // 每次写 `src`、`on*` 等属性都会查询，顶层文档直接借用策略，不复制整份快照。
        if matches!(owner, OwnerDispatchScope::Top) {
            let runtime = unsafe { &*self.runtime };
            let policies = runtime.document_policy_container();
            return Some(runtime.trusted_types_for_script_requirements_for_document(
                Some(runtime.document_handle()),
                &policies.response_content_security_policies,
                &policies.response_content_security_report_only_policies,
                &policies.content_security_reporting_endpoints,
            ));
        }
        let snapshot = self.owner_document_policy_snapshot(owner)?;
        // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
        Some(
            unsafe { &*self.runtime }.trusted_types_for_script_requirements_for_document(
                snapshot.document_handle,
                &snapshot.policy_container.response_content_security_policies,
                &snapshot
                    .policy_container
                    .response_content_security_report_only_policies,
                &snapshot
                    .policy_container
                    .content_security_reporting_endpoints,
            ),
        )
    }

    fn trusted_types_csp_violations_for_owner(
        &self,
        owner: OwnerDispatchScope,
        check: TrustedTypesCheck<'_>,
    ) -> Vec<DocumentContentSecurityPolicyViolation> {
        let Some(snapshot) = self.owner_document_policy_snapshot(owner) else {
            return Vec::new();
        };
        // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
        unsafe { &*self.runtime }.trusted_types_csp_violations_for_document(
            snapshot.document_handle,
            &snapshot.document_url,
            &snapshot.policy_container.response_content_security_policies,
            &snapshot
                .policy_container
                .response_content_security_report_only_policies,
            &snapshot
                .policy_container
                .content_security_reporting_endpoints,
            check,
        )
    }

    /// Run the target Document checks immediately before a `javascript:` URL
    /// executes. Source-context admission checks may already have happened at
    /// the navigation API boundary; this is the Chromium-style target check
    /// shared by top-level, child-frame, and lightweight-popup executors.
    pub(crate) fn prepare_javascript_url_source_for_execution<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        owner: OwnerDispatchScope,
        source: &str,
    ) -> Option<String> {
        let csp_source = format!("javascript:{source}");
        if !self.allows_inline_javascript_navigation_by_csp(scope, owner, &csp_source) {
            return None;
        }

        let requirements = self.trusted_types_for_script_requirements_for_owner(owner)?;
        let check = crate::context_bootstrap::check_javascript_url_trusted_types(
            scope,
            source,
            requirements,
        );
        if check.violated {
            let host_ptr: *mut JsContextHost = self;
            self.dispatch_trusted_types_sink_csp_violation_event_for_owner_without_stack_best_effort(
                scope,
                host_ptr,
                owner,
                JAVASCRIPT_URL_TRUSTED_TYPES_SINK,
                source,
            );
        }
        check.source
    }

    pub(crate) fn cross_origin_embedder_policy(
        &self,
    ) -> crate::cross_origin_isolation::CrossOriginEmbedderPolicy {
        // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
        unsafe { &*self.runtime }.cross_origin_embedder_policy()
    }

    pub(crate) fn document_isolation_policy(
        &self,
    ) -> crate::cross_origin_isolation::DocumentIsolationPolicy {
        // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
        unsafe { &*self.runtime }.document_isolation_policy()
    }

    pub(crate) fn cross_origin_isolated(&self) -> bool {
        // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
        unsafe { &*self.runtime }.cross_origin_isolated()
    }

    /// 元素发起的图片、媒体请求按元素所属文档的策略检查，并派发违规事件。
    pub(crate) fn check_document_subresource_csp<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        element: DomHandle,
        request_url: &url::Url,
        kind: DocumentSubresourceCspKind,
    ) -> DocumentCspOutcome {
        let owner = self
            .owner_dispatch_scope_for_node(element)
            .unwrap_or_else(|| policy_owner_dispatch_scope(scope));
        let check = self.with_document_csp_context(owner, |runtime, context| {
            runtime.document_subresource_csp_check_in(context, request_url, kind)
        });
        let Some((report_only_violation, enforced_violation)) =
            check.map(DocumentContentSecurityPolicyCheck::into_violations)
        else {
            return DocumentCspOutcome::Allowed;
        };
        let host_ptr: *mut JsContextHost = self;
        if let Some(violation) = report_only_violation {
            self.dispatch_content_security_policy_violation_event_for_owner_best_effort(
                scope, host_ptr, owner, &violation,
            );
        }
        let Some(violation) = enforced_violation else {
            return DocumentCspOutcome::Allowed;
        };
        self.dispatch_content_security_policy_violation_event_for_owner_best_effort(
            scope, host_ptr, owner, &violation,
        );
        DocumentCspOutcome::Blocked(violation)
    }

    /// 借用 `owner` 文档的策略执行一次检查，不复制策略内容。文档不存在时返回 `None`。
    pub(crate) fn with_document_csp_context<R>(
        &self,
        owner: OwnerDispatchScope,
        check: impl FnOnce(
            &crate::document_runtime::DocumentRuntime,
            crate::document_runtime::DocumentCspContext<'_>,
        ) -> R,
    ) -> Option<R> {
        // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
        let runtime = unsafe { &*self.runtime };
        let (document_handle, document_url, policy_container) = match owner {
            OwnerDispatchScope::Top => {
                return Some(check(runtime, runtime.main_csp_context()));
            }
            OwnerDispatchScope::Child(handle) => (
                self.child_browsing_context_document_handle(handle),
                self.child_browsing_context_current_url(handle)?,
                self.child_browsing_contexts
                    .get(&handle)?
                    .document_policy_container(),
            ),
            OwnerDispatchScope::LightweightPopup(popup_id) => (
                self.lightweight_popup_document_handle(popup_id),
                self.lightweight_popup_document_url(popup_id)?,
                self.lightweight_popup_policy_container(popup_id)?,
            ),
        };
        let context = crate::document_runtime::DocumentCspContext::new(
            document_handle,
            policy_container.csp_self_url.as_ref().unwrap_or(&document_url),
            policy_container,
        );
        Some(check(runtime, context))
    }

    /// 子文档外链脚本（含模块）发请求前的 `script-src` 检查。返回 `false` 表示不能请求，违规事件已排队。
    ///
    /// shortcut: 不检查重定向后的地址，遇到依赖它的页面时在脚本完成处补一次。
    pub(crate) fn child_script_request_allowed_by_csp(
        &mut self,
        child_handle: DomHandle,
        request_url: &url::Url,
        request: ContentSecurityPolicyScriptElementRequest<'_>,
    ) -> bool {
        let Some((report_only_violation, enforced_violation)) = self
            .with_document_csp_context(OwnerDispatchScope::Child(child_handle), |runtime, context| {
                runtime.script_element_csp_check_in(context, request_url, request)
            })
            .map(DocumentContentSecurityPolicyCheck::into_violations)
        else {
            return true;
        };
        for violation in report_only_violation.iter().chain(&enforced_violation) {
            self.queue_child_csp_violation(child_handle, None, violation, true);
        }
        enforced_violation.is_none()
    }

    /// 收集 `owner` 文档可被本地协议（`about:`、`data:` 等）新文档继承的策略，含 `<meta>` 声明的部分。
    pub(in crate::native_bridge::context_host) fn inheritable_document_policy(
        &self,
        owner: OwnerDispatchScope,
    ) -> Option<InheritableDocumentPolicy> {
        let source = self.owner_document_policy_snapshot(owner)?;
        let inherited = source.policy_container;
        let mut enforced = inherited.response_content_security_policies;
        enforced.extend(self.document_meta_content_security_policies(source.document_handle));
        Some(InheritableDocumentPolicy {
            referrer_policy: inherited.referrer_policy,
            enforced,
            report_only: inherited.response_content_security_report_only_policies,
            reporting_endpoints: inherited.content_security_reporting_endpoints,
            self_url: source.document_url,
        })
    }

    /// 文档用 `<meta>` 声明的内容安全策略；它们记在文档上，不在策略容器里。
    pub(in crate::native_bridge::context_host) fn document_meta_content_security_policies(
        &self,
        document: Option<DomHandle>,
    ) -> Vec<String> {
        document
            .map(|document| {
                // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
                unsafe { &*self.runtime }.meta_content_security_policy_strings_for_document(document)
            })
            .unwrap_or_default()
    }

    /// 让子框架 `handle` 的本地协议新文档继承策略：`initiator` 为发起跳转的文档的策略，
    /// 为 `None` 时继承父文档。继承的排在自己的策略之前；之后来源文档再加 `<meta>` 不影响它。
    pub(in crate::native_bridge::context_host) fn inherit_content_security_policy(
        &self,
        handle: DomHandle,
        initiator: Option<InheritableDocumentPolicy>,
        policy: &mut crate::document_runtime::DocumentPolicyContainer,
    ) {
        let Some(inherited) = initiator.or_else(|| {
            self.inheritable_document_policy(
                self.owner_dispatch_scope_for_node(handle)
                    .unwrap_or(OwnerDispatchScope::Top),
            )
        }) else {
            return;
        };
        if policy.referrer_policy.is_none() {
            policy.referrer_policy = inherited.referrer_policy;
        }
        if self.bypass_content_security_policy() {
            return;
        }
        if policy.response_content_security_policies.is_empty()
            && policy
                .response_content_security_report_only_policies
                .is_empty()
        {
            policy.content_security_reporting_endpoints = inherited.reporting_endpoints;
        }
        let mut enforced = inherited.enforced;
        enforced.append(&mut policy.response_content_security_policies);
        policy.document_content_security_policies = enforced.clone();
        policy.response_content_security_policies = enforced;
        let mut report_only = inherited.report_only;
        report_only.append(&mut policy.response_content_security_report_only_policies);
        policy.response_content_security_report_only_policies = report_only;
        policy.csp_self_url = Some(inherited.self_url);
    }

    /// 本次导航要求子文档遵守的策略：iframe 的 `csp` 属性；没写、不合法，
    /// 或比父文档自己被要求的更宽时，沿用父文档的要求。
    pub(in crate::native_bridge::context_host) fn child_navigation_required_csp(
        &self,
        handle: DomHandle,
    ) -> Option<String> {
        if self.bypass_content_security_policy() {
            return None;
        }
        let parent = self.child_browsing_context_parent_handle(handle);
        let inherited = parent
            .and_then(|parent| self.child_browsing_contexts.get(&parent))
            .and_then(|entry| entry.document_policy_container().required_csp.clone());
        let own = self
            .dom_host()
            .node(handle)
            .and_then(crate::dom::native::Node::as_element)
            .filter(|element| element.local_name() == "iframe")
            .and_then(|element| element.attribute("csp"))
            .and_then(crate::content_security_policy::valid_required_csp);
        match (own, inherited) {
            (Some(own), Some(inherited)) => {
                let parent_url = self.document_url_for_child_context(handle);
                let narrower = crate::content_security_policy::required_csp_subsumes(
                    &inherited,
                    std::slice::from_ref(&own),
                    &parent_url,
                );
                Some(if narrower { own } else { inherited })
            }
            (own, inherited) => own.or(inherited),
        }
    }

    pub(crate) fn owner_dispatch_scope_for_node(
        &self,
        handle: DomHandle,
    ) -> Option<OwnerDispatchScope> {
        if let Some(popup_id) = self.lightweight_popup_id_for_node_owner_document(handle) {
            return Some(OwnerDispatchScope::LightweightPopup(popup_id));
        }
        let node = self.dom_host().node(handle)?;
        let owner_document = if node.is_document() {
            handle
        } else {
            node.owner_document()?
        };
        if owner_document == self.document_handle() {
            return Some(OwnerDispatchScope::Top);
        }
        self.child_browsing_context_host_for_document_handle(owner_document)
            .map(OwnerDispatchScope::Child)
    }

    pub(crate) fn allows_inline_event_handler_by_csp<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        owner: OwnerDispatchScope,
        source: &str,
    ) -> bool {
        self.allows_inline_source_by_csp(
            scope,
            owner,
            ContentSecurityPolicyNonUrlKind::DocumentInlineEventHandler,
            source,
        )
    }

    pub(crate) fn allows_inline_script_element_by_csp<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        owner: OwnerDispatchScope,
        script: DomHandle,
        source: &str,
        request: ContentSecurityPolicyScriptElementRequest<'_>,
    ) -> bool {
        let Some(check) = self.inline_script_element_csp_check_for_owner(owner, source, request)
        else {
            return true;
        };
        let (mut report_only_violation, mut enforced_violation) = check.into_violations();
        if owner == OwnerDispatchScope::Top
            && let Some(position) = unsafe { &*self.runtime }.parser_script_start_position(script)
        {
            let line = i32::try_from(position.line).unwrap_or(i32::MAX);
            let column = i32::try_from(position.column).unwrap_or(i32::MAX);
            if let Some(violation) = report_only_violation.as_mut() {
                violation.line_number = line;
                violation.column_number = column;
            }
            if let Some(violation) = enforced_violation.as_mut() {
                violation.line_number = line;
                violation.column_number = column;
            }
        }
        let host_ptr: *mut JsContextHost = self;
        if let Some(violation) = report_only_violation {
            self.dispatch_content_security_policy_violation_event_for_element_owner_best_effort(
                scope, host_ptr, owner, script, &violation,
            );
        }
        let Some(violation) = enforced_violation else {
            return true;
        };
        self.dispatch_content_security_policy_violation_event_for_element_owner_best_effort(
            scope, host_ptr, owner, script, &violation,
        );
        false
    }

    pub(crate) fn allows_inline_javascript_navigation_by_csp<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        owner: OwnerDispatchScope,
        source: &str,
    ) -> bool {
        // 沙箱里来源为 `null` 的文档不执行 `javascript:` 地址；`data:` 页自己跳则会执行（Chrome 实测）。
        if self
            .sandbox_policy_for_dispatch_scope(owner)
            .forces_opaque_origin
        {
            return false;
        }
        self.allows_inline_source_by_csp(
            scope,
            owner,
            ContentSecurityPolicyNonUrlKind::DocumentInlineNavigation,
            source,
        )
    }

    fn allows_inline_source_by_csp<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        owner: OwnerDispatchScope,
        kind: ContentSecurityPolicyNonUrlKind,
        source: &str,
    ) -> bool {
        let Some(check) = self.inline_source_csp_check_for_owner(owner, kind, source) else {
            // Deliberately fail open only while a child or lightweight popup
            // has no active document URL/policy context (for example during a
            // navigation swap). CSP is document-scoped: applying the top-level
            // or the previous document's policy here would enforce the wrong
            // owner. Committed documents must always produce a check.
            return true;
        };
        let (report_only_violation, enforced_violation) = check.into_violations();
        let host_ptr: *mut JsContextHost = self;
        if let Some(violation) = report_only_violation {
            self.dispatch_content_security_policy_violation_event_for_owner_best_effort(
                scope, host_ptr, owner, &violation,
            );
        }
        let Some(violation) = enforced_violation else {
            return true;
        };
        self.dispatch_content_security_policy_violation_event_for_owner_best_effort(
            scope, host_ptr, owner, &violation,
        );
        false
    }

    fn inline_source_csp_check_for_owner(
        &self,
        owner: OwnerDispatchScope,
        kind: ContentSecurityPolicyNonUrlKind,
        source: &str,
    ) -> Option<DocumentContentSecurityPolicyCheck> {
        let snapshot = self.owner_document_policy_snapshot(owner)?;
        // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
        Some(
            unsafe { &*self.runtime }.inline_source_csp_check_for_document(
                snapshot.document_handle,
                &snapshot.document_url,
                &snapshot.policy_container.response_content_security_policies,
                &snapshot
                    .policy_container
                    .response_content_security_report_only_policies,
                &snapshot
                    .policy_container
                    .content_security_reporting_endpoints,
                kind,
                source,
            ),
        )
    }

    fn inline_script_element_csp_check_for_owner(
        &self,
        owner: OwnerDispatchScope,
        source: &str,
        request: ContentSecurityPolicyScriptElementRequest<'_>,
    ) -> Option<DocumentContentSecurityPolicyCheck> {
        let snapshot = self.owner_document_policy_snapshot(owner)?;
        // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
        Some(
            unsafe { &*self.runtime }.inline_script_element_csp_check_for_document(
                snapshot.document_handle,
                &snapshot.document_url,
                &snapshot.policy_container.response_content_security_policies,
                &snapshot
                    .policy_container
                    .response_content_security_report_only_policies,
                &snapshot
                    .policy_container
                    .content_security_reporting_endpoints,
                source,
                request,
            ),
        )
    }

    pub(crate) fn entered_owner_dispatch_scope(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
    ) -> OwnerDispatchScope {
        if let Some(handle) = entered_child_window_handle(scope) {
            return OwnerDispatchScope::Child(handle);
        }
        if let Some(popup_id) = active_lightweight_popup_id(scope) {
            return OwnerDispatchScope::LightweightPopup(popup_id);
        }
        OwnerDispatchScope::Top
    }

    /// 检查 `new Worker` 的脚本地址并派发违规事件；`creator_origin` 供 `about:` 文档匹配 `'self'`。
    pub(crate) fn check_worker_script_csp_for_owner(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        owner: OwnerDispatchScope,
        creator_origin: Option<url::Url>,
        script_url: &url::Url,
    ) -> DocumentCspOutcome {
        let Some(document) = self.owner_document_policy_snapshot(owner) else {
            return DocumentCspOutcome::Allowed;
        };
        // shortcut: about: 文档的违规事件里 documentURI 因此是创建者来源而非 "about"，有页面依赖时再把两者分开传。
        let protected_url = match creator_origin {
            Some(origin) if document.document_url.scheme() == "about" => origin,
            _ => document.document_url,
        };
        // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
        let (report_only_violation, enforced_violation) = unsafe { &*self.runtime }
            .worker_script_csp_check_for_document(
                document.document_handle,
                &protected_url,
                &document.policy_container,
                script_url,
            )
            .into_violations();
        let host_ptr: *mut JsContextHost = self;
        if let Some(violation) = report_only_violation {
            self.dispatch_content_security_policy_violation_event_for_owner_best_effort(
                scope, host_ptr, owner, &violation,
            );
        }
        let Some(violation) = enforced_violation else {
            return DocumentCspOutcome::Allowed;
        };
        self.dispatch_content_security_policy_violation_event_for_owner_best_effort(
            scope, host_ptr, owner, &violation,
        );
        DocumentCspOutcome::Blocked(violation)
    }

    pub(crate) fn check_document_connect_csp_for_owner<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        owner: OwnerDispatchScope,
        document_url: &url::Url,
        request_url: &url::Url,
    ) -> DocumentCspOutcome {
        self.check_document_connect_csp_for_owner_with_redirect_status(
            scope,
            owner,
            document_url,
            request_url,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
        )
    }

    pub(crate) fn check_document_connect_csp_for_owner_with_redirect_status<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        owner: OwnerDispatchScope,
        document_url: &url::Url,
        request_url: &url::Url,
        redirect_status: ContentSecurityPolicyRedirectStatus,
    ) -> DocumentCspOutcome {
        let Some(check) = self.document_connect_csp_check_for_owner_with_redirect_status(
            owner,
            document_url,
            request_url,
            redirect_status,
        ) else {
            return DocumentCspOutcome::Allowed;
        };
        let (report_only_violation, enforced_violation) = check.into_violations();
        let host_ptr: *mut JsContextHost = self;
        if let Some(violation) = report_only_violation {
            self.dispatch_content_security_policy_violation_event_for_owner_best_effort(
                scope, host_ptr, owner, &violation,
            );
        }
        let Some(violation) = enforced_violation else {
            return DocumentCspOutcome::Allowed;
        };
        self.dispatch_content_security_policy_violation_event_for_owner_best_effort(
            scope, host_ptr, owner, &violation,
        );
        DocumentCspOutcome::Blocked(violation)
    }

    fn document_connect_csp_check_for_owner_with_redirect_status(
        &self,
        owner: OwnerDispatchScope,
        document_url: &url::Url,
        request_url: &url::Url,
        redirect_status: ContentSecurityPolicyRedirectStatus,
    ) -> Option<DocumentContentSecurityPolicyCheck> {
        match owner {
            OwnerDispatchScope::Top => {
                // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
                Some(
                    unsafe { &*self.runtime }.document_connect_csp_check_with_redirect_status(
                        request_url,
                        redirect_status,
                    ),
                )
            }
            OwnerDispatchScope::Child(handle) => Some(
                self.document_connect_csp_check_for_child_document_with_redirect_status(
                    handle,
                    document_url,
                    request_url,
                    redirect_status,
                ),
            ),
            OwnerDispatchScope::LightweightPopup(popup_id) => self
                .document_connect_csp_check_for_lightweight_popup_with_redirect_status(
                    popup_id,
                    document_url,
                    request_url,
                    redirect_status,
                ),
        }
    }

    pub(crate) fn document_connect_csp_allows_for_owner(
        &self,
        owner: OwnerDispatchScope,
        document_url: &url::Url,
        request_url: &url::Url,
    ) -> bool {
        self.document_connect_csp_check_for_owner_with_redirect_status(
            owner,
            document_url,
            request_url,
            ContentSecurityPolicyRedirectStatus::NoRedirect,
        )
        .map(|check| check.into_violations().1.is_none())
        .unwrap_or(true)
    }

    fn document_connect_csp_check_for_lightweight_popup_with_redirect_status(
        &self,
        popup_id: u64,
        document_url: &url::Url,
        request_url: &url::Url,
        redirect_status: ContentSecurityPolicyRedirectStatus,
    ) -> Option<DocumentContentSecurityPolicyCheck> {
        let policy_container = self.lightweight_popup_policy_container(popup_id)?;
        // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
        Some(
            unsafe { &*self.runtime }.document_connect_csp_check_for_document_with_redirect_status(
                self.lightweight_popup_document_handle(popup_id),
                document_url,
                &policy_container.response_content_security_policies,
                &policy_container.response_content_security_report_only_policies,
                &policy_container.content_security_reporting_endpoints,
                request_url,
                redirect_status,
            ),
        )
    }

    fn document_connect_csp_check_for_child_document_with_redirect_status(
        &self,
        handle: DomHandle,
        document_url: &url::Url,
        request_url: &url::Url,
        redirect_status: ContentSecurityPolicyRedirectStatus,
    ) -> DocumentContentSecurityPolicyCheck {
        let Some(policy_container) = self
            .child_browsing_contexts
            .get(&handle)
            .map(|entry| entry.document_policy_container())
        else {
            return DocumentContentSecurityPolicyCheck::default();
        };
        // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
        unsafe { &*self.runtime }.document_connect_csp_check_for_document_with_redirect_status(
            self.child_browsing_context_document_handle(handle),
            policy_container.csp_self_url.as_ref().unwrap_or(document_url),
            &policy_container.response_content_security_policies,
            &policy_container.response_content_security_report_only_policies,
            &policy_container.content_security_reporting_endpoints,
            request_url,
            redirect_status,
        )
    }

    /// 框架导航前按所属文档的策略检查，返回（仅报告，强制）两种违规。
    /// `<object>`、`<embed>` 先查 `object-src`，通过后与 `<iframe>` 一样查 `frame-src`。
    pub(crate) fn frame_navigation_csp_violations(
        &self,
        frame_handle: DomHandle,
        request_url: &url::Url,
    ) -> Option<(
        Option<DocumentContentSecurityPolicyViolation>,
        Option<DocumentContentSecurityPolicyViolation>,
    )> {
        let owner = self.owner_dispatch_scope_for_node(frame_handle)?;
        let is_object = self
            .dom_host()
            .node(frame_handle)
            .and_then(crate::dom::native::Node::as_element)
            .is_some_and(|element| matches!(element.local_name(), "object" | "embed"));
        self.with_document_csp_context(owner, |runtime, context| {
            if is_object {
                let violations = runtime
                    .document_subresource_csp_check_in(
                        context,
                        request_url,
                        DocumentSubresourceCspKind::Object,
                    )
                    .into_violations();
                if violations.0.is_some() || violations.1.is_some() {
                    return violations;
                }
            }
            runtime
                .document_subresource_csp_check_in(
                    context,
                    request_url,
                    DocumentSubresourceCspKind::Frame,
                )
                .into_violations()
        })
        .map(|(mut report_only, mut enforced)| {
            let same_origin = self
                .window_access_origin_for_dispatch_scope(owner)
                .is_some_and(|origin| {
                    origin.serialized_origin() == moli_url::origin_ascii_serialization(request_url)
                });
            if !same_origin {
                // 框架导航的违规不向嵌入方透露跨源地址的路径；`data:` 没有来源，报空串。
                let blocked = match moli_url::origin_ascii_serialization(request_url) {
                    origin if origin == "null" => String::new(),
                    origin => origin,
                };
                for violation in report_only
                    .iter_mut()
                    .chain(enforced.iter_mut())
                    .filter(|violation| violation.effective_directive == "frame-src")
                {
                    violation.blocked_uri = blocked.clone();
                }
            }
            (report_only, enforced)
        })
    }

    /// 检查字符串代码能否执行并派发违规事件；被拦下时返回拦下它的那条策略原文。
    pub(crate) fn check_eval_code_generation_by_csp<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        allow_trusted_types_eval: bool,
        source: Option<&str>,
    ) -> bool {
        let owner = policy_owner_dispatch_scope(scope);
        let Some(check) = self.non_url_csp_check_for_owner(
            owner,
            if allow_trusted_types_eval {
                ContentSecurityPolicyNonUrlKind::TrustedTypesEval
            } else {
                ContentSecurityPolicyNonUrlKind::Eval
            },
            source,
        ) else {
            return true;
        };
        self.apply_code_generation_csp_check(scope, owner, check, true)
    }

    pub(crate) fn allows_wasm_code_generation_by_csp<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
    ) -> bool {
        let owner = policy_owner_dispatch_scope(scope);
        let Some(check) = self.non_url_csp_check_for_owner(
            owner,
            ContentSecurityPolicyNonUrlKind::WasmEval,
            None,
        ) else {
            return true;
        };
        self.apply_code_generation_csp_check(scope, owner, check, false)
    }

    fn non_url_csp_check_for_owner(
        &self,
        owner: OwnerDispatchScope,
        kind: ContentSecurityPolicyNonUrlKind,
        source: Option<&str>,
    ) -> Option<DocumentContentSecurityPolicyCheck> {
        let snapshot = self.owner_document_policy_snapshot(owner)?;
        // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
        Some(
            unsafe { &*self.runtime }.non_url_csp_check_for_document(
                snapshot.document_handle,
                &snapshot.document_url,
                &snapshot.policy_container.response_content_security_policies,
                &snapshot
                    .policy_container
                    .response_content_security_report_only_policies,
                &snapshot
                    .policy_container
                    .content_security_reporting_endpoints,
                kind,
                source,
            ),
        )
    }

    fn apply_code_generation_csp_check<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        owner: OwnerDispatchScope,
        check: DocumentContentSecurityPolicyCheck,
        include_call_location: bool,
    ) -> bool {
        let (mut report_only_violation, mut enforced_violation) = check.into_violations();
        if report_only_violation.is_none() && enforced_violation.is_none() {
            return true;
        }
        if include_call_location
            && let Some((source_file, line_number, column_number)) =
                crate::content_security_policy::current_script_violation_location(scope)
        {
            for violation in [&mut report_only_violation, &mut enforced_violation]
                .into_iter()
                .flatten()
            {
                violation.source_file = source_file.clone();
                violation.line_number = line_number;
                violation.column_number = column_number;
            }
        }
        let host_ptr: *mut JsContextHost = self;
        if let Some(violation) = report_only_violation {
            self.dispatch_content_security_policy_violation_event_for_owner_best_effort(
                scope, host_ptr, owner, &violation,
            );
        }
        let Some(violation) = enforced_violation else {
            return true;
        };
        self.dispatch_content_security_policy_violation_event_for_owner_best_effort(
            scope, host_ptr, owner, &violation,
        );
        false
    }

    pub(crate) fn child_wasm_eval_csp_violation(
        &self,
        handle: DomHandle,
    ) -> Option<DocumentContentSecurityPolicyViolation> {
        self.non_url_csp_check_for_owner(
            OwnerDispatchScope::Child(handle),
            ContentSecurityPolicyNonUrlKind::WasmEval,
            None,
        )?
        .into_violations()
        .1
    }

    /// 按 `trusted-types` 指令检查能否创建策略，并派发违规事件；仅报告的策略不阻止创建。
    pub(crate) fn check_trusted_type_policy_creation(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        name: &str,
        duplicate: bool,
    ) -> bool {
        !self.dispatch_trusted_types_csp_violation_events_with_location_best_effort(
            scope, host_ptr, TrustedTypesCheck::PolicyCreation { name, duplicate }, true,
        )
    }

    pub(crate) fn requires_trusted_types_for_script(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
    ) -> bool {
        self.trusted_types_for_script_requirements(scope)
            .is_enforced()
    }

    pub(crate) fn trusted_types_for_script_requirements(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
    ) -> TrustedTypesForScriptRequirements {
        self.trusted_types_for_script_requirements_for_owner(policy_owner_dispatch_scope(scope))
            .unwrap_or_default()
    }

    /// 写入某个节点时的 Trusted Types 要求。
    ///
    /// 与 Chrome 一致：看节点当前所在的文档，不看方法取自哪个窗口；否则借用父页的 `setAttribute`
    /// 就能绕过子页的限制。节点的文档没有窗口（如 `DOMParser` 的结果）时按当前环境。
    pub(crate) fn trusted_types_requirements_for_node(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
    ) -> TrustedTypesForScriptRequirements {
        let current = policy_owner_dispatch_scope(scope);
        let owner = self.owner_dispatch_scope_for_node(handle).unwrap_or(current);
        let requirements = self
            .trusted_types_for_script_requirements_for_owner(owner)
            .unwrap_or_default();
        if owner == current {
            requirements
        } else {
            requirements.for_node_owner(owner)
        }
    }

    /// 当前文档拦下字符串代码时 `EvalError` 的文字；没有策略限制它时返回 None。
    pub(crate) fn string_code_generation_disabled_message(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
    ) -> Option<String> {
        let snapshot = self.owner_document_policy_snapshot(policy_owner_dispatch_scope(scope))?;
        // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
        unsafe { &*self.runtime }.string_code_generation_disabled_message_for_document(
            snapshot.document_handle,
            &snapshot.policy_container.response_content_security_policies,
            &snapshot
                .policy_container
                .response_content_security_report_only_policies,
            &snapshot
                .policy_container
                .content_security_reporting_endpoints,
        )
    }

    pub(crate) fn allows_trusted_types_eval(&self, scope: &mut v8::PinScope<'_, '_>) -> bool {
        let Some(snapshot) =
            self.owner_document_policy_snapshot(policy_owner_dispatch_scope(scope))
        else {
            return false;
        };
        // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
        unsafe { &*self.runtime }.allows_trusted_types_eval_for_document(
            snapshot.document_handle,
            &snapshot.policy_container.response_content_security_policies,
            &snapshot
                .policy_container
                .content_security_reporting_endpoints,
        )
    }

    pub(crate) fn dispatch_content_security_policy_violation_event_best_effort<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        violation: &DocumentContentSecurityPolicyViolation,
    ) {
        let owner = policy_owner_dispatch_scope(scope);
        self.dispatch_content_security_policy_violation_event_for_owner_best_effort(
            scope, host_ptr, owner, violation,
        );
    }

    pub(crate) fn dispatch_trusted_types_sink_csp_violation_event_best_effort<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        sink: &str,
        sample: &str,
    ) {
        self.dispatch_trusted_types_csp_violation_events_with_location_best_effort(
            scope, host_ptr, TrustedTypesCheck::Sink { sink, sample }, true,
        );
    }

    /// Dispatches a script-execution sink violation from outside regular JS
    /// execution. V8 can expose a current `StackFrame` in this state while its
    /// source-location accessors are invalid, so this path must not probe it.
    pub(crate) fn dispatch_trusted_types_sink_csp_violation_event_without_stack_best_effort<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        sink: &str,
        sample: &str,
    ) {
        self.dispatch_trusted_types_csp_violation_events_with_location_best_effort(
            scope, host_ptr, TrustedTypesCheck::Sink { sink, sample }, false,
        );
    }

    pub(crate) fn dispatch_trusted_types_sink_csp_violation_event_for_owner_without_stack_best_effort<
        's,
    >(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        owner: OwnerDispatchScope,
        sink: &str,
        sample: &str,
    ) {
        for violation in self.trusted_types_csp_violations_for_owner(owner, TrustedTypesCheck::Sink { sink, sample }) {
            self.dispatch_content_security_policy_violation_event_for_owner_best_effort(
                scope, host_ptr, owner, &violation,
            );
        }
    }

    /// 派发该检查的全部违规事件；返回是否有强制执行的策略拦下了它。
    fn dispatch_trusted_types_csp_violation_events_with_location_best_effort<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        check: TrustedTypesCheck<'_>,
        capture_current_script_location: bool,
    ) -> bool {
        let owner = policy_owner_dispatch_scope(scope);
        let violations = self.trusted_types_csp_violations_for_owner(owner, check);
        if violations.is_empty() {
            return false;
        }
        let blocked = violations.iter().any(|violation| matches!(violation.disposition, ContentSecurityPolicyDisposition::Enforce));
        let source_location = (capture_current_script_location && !self.active_inspector_dispatch)
            .then(|| v8::StackTrace::current_stack_trace(scope, 1))
            .flatten()
            // 栈为空时取第 0 帧会让进程崩溃。
            .filter(|stack| stack.get_frame_count() > 0)
            .and_then(|stack| stack.get_frame(scope, 0))
            .map(|frame| {
                let source_file = frame
                    .get_script_name_or_source_url(scope)
                    .map(|source| source.to_rust_string_lossy(scope))
                    .map(|source| {
                        crate::content_security_policy::content_security_policy_source_file_for_report(
                            &source,
                        )
                    })
                    .unwrap_or_default();
                let line_number = i32::try_from(frame.get_line_number())
                    .unwrap_or_default()
                    .max(0);
                let column_number =
                    i32::try_from(frame.get_column()).unwrap_or_default().max(0);
                (source_file, line_number, column_number)
            });
        for mut violation in violations {
            if let Some((source_file, line_number, column_number)) = &source_location {
                violation.source_file.clone_from(source_file);
                violation.line_number = *line_number;
                violation.column_number = *column_number;
            }
            self.dispatch_content_security_policy_violation_event_for_owner_best_effort(
                scope, host_ptr, owner, &violation,
            );
        }
        blocked
    }

    pub(crate) fn dispatch_document_connect_csp_violation_event_for_exact_owner_without_report_best_effort<
        's,
    >(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        identity: crate::native_bridge::WindowDocumentNetworkRequestIdentity,
        violation: &DocumentContentSecurityPolicyViolation,
    ) {
        if !self.window_document_owner_is_current_for_dispatch_scope(
            identity.owner(),
            identity.dispatch_scope(),
        ) {
            tracing::debug!(
                document_owner = ?identity.owner(),
                dispatch_scope = ?identity.dispatch_scope(),
                blocked_uri = violation.blocked_uri.as_str(),
                "skipped securitypolicyviolation event for retired source document"
            );
            return;
        }
        match identity.dispatch_scope() {
            OwnerDispatchScope::Top => {
                // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
                unsafe { &mut *self.runtime }
                    .queue_content_security_policy_violation_event_without_report_best_effort(
                        scope, host_ptr, violation,
                    );
            }
            OwnerDispatchScope::Child(handle) => {
                self.queue_child_csp_violation(handle, None, violation, false);
            }
            OwnerDispatchScope::LightweightPopup(popup_id) => self
                .dispatch_lightweight_popup_content_security_policy_violation_event_without_report_best_effort(
                    scope, popup_id, violation,
                ),
        }
    }

    fn dispatch_content_security_policy_violation_event_for_owner_best_effort<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        owner: OwnerDispatchScope,
        violation: &DocumentContentSecurityPolicyViolation,
    ) {
        self.dispatch_content_security_policy_violation_event_for_owner_with_target_best_effort(
            scope, host_ptr, owner, None, violation,
        );
    }

    pub(crate) fn dispatch_content_security_policy_violation_event_for_element_owner_best_effort<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        owner: OwnerDispatchScope,
        target: DomHandle,
        violation: &DocumentContentSecurityPolicyViolation,
    ) {
        self.dispatch_content_security_policy_violation_event_for_owner_with_target_best_effort(
            scope,
            host_ptr,
            owner,
            Some(target),
            violation,
        );
    }

    fn dispatch_content_security_policy_violation_event_for_owner_with_target_best_effort<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        host_ptr: *mut JsContextHost,
        owner: OwnerDispatchScope,
        target: Option<DomHandle>,
        violation: &DocumentContentSecurityPolicyViolation,
    ) {
        match owner {
            OwnerDispatchScope::Top => {
                // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
                let runtime = unsafe { &mut *self.runtime };
                if let Some(target) = target {
                    runtime.queue_content_security_policy_violation_event_for_element_best_effort(
                        scope, host_ptr, target, violation,
                    );
                } else {
                    runtime.queue_content_security_policy_violation_event_best_effort(
                        scope, host_ptr, violation,
                    );
                }
            }
            OwnerDispatchScope::Child(handle) => {
                // Child documents share this renderer PageVM and its Audits
                // issue storage even though their DOM event targets differ.
                #[cfg(feature = "devtools-protocol")]
                unsafe { &mut *self.runtime }
                    .record_content_security_policy_inspector_issue(target, violation);
                self.dispatch_child_content_security_policy_violation_event_best_effort(
                    scope, handle, target, violation,
                );
            }
            OwnerDispatchScope::LightweightPopup(popup_id) => {
                // A lightweight popup shares this renderer owner only until it
                // is projected as its own DevTools target. Publishing through
                // the opener PageVM would leak the popup issue to the wrong
                // target; popup-owned Audits delivery needs an explicit owner
                // handoff alongside popup activation.
                self.dispatch_lightweight_popup_content_security_policy_violation_event_best_effort(
                    scope, popup_id, violation,
                );
            }
        }
    }

    pub(crate) fn dispatch_frame_navigation_csp_violation_event_best_effort<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        frame_handle: DomHandle,
        violation: &DocumentContentSecurityPolicyViolation,
    ) {
        match self.owner_dispatch_scope_for_node(frame_handle) {
            Some(OwnerDispatchScope::Child(source_child)) => {
                self.dispatch_child_content_security_policy_violation_event_best_effort(
                    scope,
                    source_child,
                    None,
                    violation,
                );
            }
            Some(OwnerDispatchScope::Top) => {
                let host_ptr: *mut JsContextHost = self;
                // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
                unsafe { &mut *self.runtime }
                    .queue_content_security_policy_violation_event_best_effort(
                        scope, host_ptr, violation,
                    );
            }
            Some(OwnerDispatchScope::LightweightPopup(popup_id)) => {
                self.dispatch_lightweight_popup_content_security_policy_violation_event_best_effort(
                    scope, popup_id, violation,
                );
            }
            None => {
                tracing::error!(
                    blocked_uri = violation.blocked_uri.as_str(),
                    "frame navigation CSP violation had no source document"
                );
            }
        }
    }

    /// 立即上报子文档的违规，并把事件排进该文档的任务队列。
    pub(crate) fn dispatch_child_content_security_policy_violation_event_best_effort(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
        element: Option<DomHandle>,
        violation: &DocumentContentSecurityPolicyViolation,
    ) {
        if let Some(document_owner) = self.current_child_document_task_owner(handle) {
            crate::network_host::send_content_security_policy_reports_for_window(
                scope,
                self,
                document_owner,
                Some(handle),
                &ContentSecurityPolicyViolationEventFields::from(violation),
                &violation.report_uri_endpoints,
                &violation.report_to_endpoints,
            );
        }
        self.queue_child_csp_violation(handle, element, violation, false);
    }

    /// 在子文档自己的窗口里派发一条排队的违规事件；触发元素已离开该文档时派发到文档。
    #[allow(clippy::too_many_arguments)]
    pub(in crate::native_bridge::context_host) fn dispatch_queued_child_csp_violation(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        owner: OwnerDispatchScope,
        document_handle: DomHandle,
        element: Option<DomHandle>,
        violation: &DocumentContentSecurityPolicyViolation,
        send_report: bool,
    ) {
        let OwnerDispatchScope::Child(handle) = owner else {
            return;
        };
        if send_report && let Some(document_owner) = self.current_child_document_task_owner(handle)
        {
            crate::network_host::send_content_security_policy_reports_for_window(
                scope,
                self,
                document_owner,
                Some(handle),
                &ContentSecurityPolicyViolationEventFields::from(violation),
                &violation.report_uri_endpoints,
                &violation.report_to_endpoints,
            );
        }
        let target = element
            .filter(|element| {
                self.dom_host().is_connected(*element)
                    && self.dom_host().owner_document_handle(*element) == Some(document_handle)
            })
            .unwrap_or(document_handle);
        let Some(target_value) = self
            .native_bridge_mut()
            .wrap_handle(scope, host_ptr, target)
        else {
            return;
        };
        match create_content_security_policy_violation_event(
            scope,
            target_value.into(),
            target_value.into(),
            violation,
        ) {
            Ok(event) => {
                // SAFETY: JsContextHost is owned by the ScriptVm that owns this DocumentRuntime.
                let _ = unsafe { &mut *self.runtime }.dispatch_public_event_best_effort(
                    scope,
                    host_ptr,
                    EventTargetHandle::Node(target),
                    event,
                    "child securitypolicyviolation",
                );
            }
            Err(error) => tracing::error!(
                blocked_uri = violation.blocked_uri.as_str(),
                message = error.to_string().as_str(),
                "child securitypolicyviolation dispatch failed"
            ),
        }
    }
}
