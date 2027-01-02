/// Exact PageVm-local identity of one parser-blocking external script created
/// by `document.write()`.
///
/// The main Document owner changes on `document.open()`, while `load_id`
/// distinguishes consecutive loads within the same Document. A stable Page
/// queue adds the root renderer Document token at its envelope boundary, so
/// this target remains exact across both same-PageVm and cross-PageVm
/// replacement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct DocumentWriteExternalScriptFetchTarget {
    task_owner: crate::frame_owner_model::FrameDocumentTaskOwner,
    load_id: u64,
}

impl DocumentWriteExternalScriptFetchTarget {
    pub(crate) fn new(
        task_owner: crate::frame_owner_model::FrameDocumentTaskOwner,
        load_id: u64,
    ) -> Self {
        Self {
            task_owner,
            load_id,
        }
    }

    pub(crate) fn task_owner(self) -> crate::frame_owner_model::FrameDocumentTaskOwner {
        self.task_owner
    }

    #[cfg(test)]
    pub(crate) fn load_id(self) -> u64 {
        self.load_id
    }
}

/// Producer-captured Network attribution for a `document.write()` script.
///
/// This describes protocol output only. It must never participate in
/// executable-owner authorization.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DocumentWriteExternalScriptNetworkAttribution {
    document_url: Url,
    request_url: Url,
}

impl DocumentWriteExternalScriptNetworkAttribution {
    pub(crate) fn new(document_url: Url, request_url: Url) -> Self {
        Self {
            document_url,
            request_url,
        }
    }

    pub(crate) fn document_url(&self) -> &Url {
        &self.document_url
    }

    pub(crate) fn request_url(&self) -> &Url {
        &self.request_url
    }
}

#[derive(Debug)]
pub(super) struct DocumentWriteExternalScriptLoadCompletion {
    target: DocumentWriteExternalScriptFetchTarget,
    result: std::result::Result<String, String>,
    network_result: Option<SharedNavigationResponseResult>,
    network_attribution: DocumentWriteExternalScriptNetworkAttribution,
}

impl DocumentWriteExternalScriptLoadCompletion {
    pub(crate) fn new(
        target: DocumentWriteExternalScriptFetchTarget,
        result: std::result::Result<String, String>,
        network_result: Option<SharedNavigationResponseResult>,
        network_attribution: DocumentWriteExternalScriptNetworkAttribution,
    ) -> Self {
        Self {
            target,
            result,
            network_result,
            network_attribution,
        }
    }

    pub(crate) fn target(&self) -> DocumentWriteExternalScriptFetchTarget {
        self.target
    }

    pub(crate) fn network_result(&self) -> Option<&SharedNavigationResponseResult> {
        self.network_result.as_ref()
    }

    pub(crate) fn network_attribution(&self) -> &DocumentWriteExternalScriptNetworkAttribution {
        &self.network_attribution
    }

    pub(crate) fn into_result(self) -> std::result::Result<String, String> {
        self.result
    }

    #[cfg(test)]
    pub(crate) fn load_id(&self) -> u64 {
        self.target.load_id()
    }

    #[cfg(test)]
    pub(crate) fn for_test(load_id: u64) -> Self {
        let task_owner = crate::frame_owner_model::FrameDocumentTaskOwner::new(
            crate::frame_owner_model::FrameSchedulerLaneId(71),
            crate::frame_owner_model::LocalWindowId(73),
            crate::frame_owner_model::DocumentId(79),
        );
        Self::new(
            DocumentWriteExternalScriptFetchTarget::new(task_owner, load_id),
            Ok("window.documentWriteExternalScriptLoaded = true".to_owned()),
            None,
            DocumentWriteExternalScriptNetworkAttribution::new(
                Url::parse("https://document-write.test/document").unwrap(),
                Url::parse(&format!("https://document-write.test/script-{load_id}.js")).unwrap(),
            ),
        )
    }
}

#[derive(Debug)]
pub(super) struct ChildClassicScriptNetworkAttribution {
    pub(super) frame_id: Option<String>,
    pub(super) document_url: Url,
    pub(super) request_url: Url,
}

#[derive(Debug)]
pub(super) struct ChildClassicScriptLoadCompletion {
    pub(super) owner: crate::frame_owner_model::FrameDocumentTaskOwner,
    pub(super) load_id: u64,
    pub(super) handle: NativeNodeId,
    pub(super) script_handle: NativeNodeId,
    pub(super) result: std::result::Result<String, String>,
    pub(super) network_result: Option<SharedNavigationResponseResult>,
    pub(super) network_attribution: ChildClassicScriptNetworkAttribution,
}

#[derive(Debug)]
pub(super) struct ChildBlockingStylesheetNetworkResult {
    pub(super) frame_id: Option<String>,
    pub(super) document_url: Url,
    pub(super) request_url: Url,
    pub(super) initiator_type: SubresourceRequestInitiatorType,
    pub(super) terminal: crate::stylesheet_blocking::StylesheetFetchTerminal,
}

#[derive(Debug)]
pub(super) struct ChildBlockingStylesheetLoadCompletion {
    pub(super) child_handle: NativeNodeId,
    pub(super) owner: crate::frame_owner_model::FrameDocumentTaskOwner,
    pub(super) signature: crate::DocumentBlockingStylesheetSignature,
    pub(super) network_results: Vec<ChildBlockingStylesheetNetworkResult>,
}

impl ChildBlockingStylesheetLoadCompletion {
    pub(super) fn successful(&self) -> bool {
        self.network_results
            .iter()
            .all(|result| result.terminal.is_ready())
    }
}

/// Immutable protocol/network attribution captured before an async child
/// module fetch starts.
///
/// This record deliberately contains no executable child/document/realm
/// identity. Authorization belongs exclusively to
/// `ChildDocumentModuleFetchTarget`.
#[derive(Clone, Debug)]
pub(super) struct ChildModuleFetchNetworkAttribution {
    frame_id: Option<String>,
    document_url: Url,
    request_url: Url,
    initiator_type: SubresourceRequestInitiatorType,
}

impl ChildModuleFetchNetworkAttribution {
    pub(super) fn parser(frame_id: Option<String>, document_url: Url, request_url: Url) -> Self {
        Self {
            frame_id,
            document_url,
            request_url,
            initiator_type: SubresourceRequestInitiatorType::Parser,
        }
    }

    pub(super) fn dynamic_import(
        frame_id: Option<String>,
        document_url: Url,
        request_url: Url,
    ) -> Self {
        Self {
            frame_id,
            document_url,
            request_url,
            initiator_type: SubresourceRequestInitiatorType::Script,
        }
    }

    pub(super) fn frame_id(&self) -> Option<&str> {
        self.frame_id.as_deref()
    }

    pub(super) fn document_url(&self) -> &Url {
        &self.document_url
    }

    pub(super) fn request_url(&self) -> &Url {
        &self.request_url
    }

    pub(super) fn initiator_type(&self) -> SubresourceRequestInitiatorType {
        self.initiator_type
    }
}

#[derive(Debug)]
pub(super) struct ChildParserModuleRootFetchCompletion {
    target: crate::frame_owner_model::ChildDocumentModuleFetchTarget,
    request_id: crate::frame_owner_model::FrameRequestId,
    request_key: crate::module_runtime::ModuleMapKey,
    result: std::result::Result<crate::module_runtime::ModuleGraphFetchedSource, String>,
    network_result: Option<SharedNavigationResponseResult>,
    network_attribution: ChildModuleFetchNetworkAttribution,
}

impl ChildParserModuleRootFetchCompletion {
    pub(super) fn new(
        target: crate::frame_owner_model::ChildDocumentModuleFetchTarget,
        request_id: crate::frame_owner_model::FrameRequestId,
        request_key: crate::module_runtime::ModuleMapKey,
        result: std::result::Result<crate::module_runtime::ModuleGraphFetchedSource, String>,
        network_result: Option<SharedNavigationResponseResult>,
        network_attribution: ChildModuleFetchNetworkAttribution,
    ) -> Self {
        Self {
            target,
            request_id,
            request_key,
            result,
            network_result,
            network_attribution,
        }
    }

    pub(super) fn target(&self) -> crate::frame_owner_model::ChildDocumentModuleFetchTarget {
        self.target
    }

    pub(super) fn request_id(&self) -> crate::frame_owner_model::FrameRequestId {
        self.request_id
    }

    pub(super) fn network_result(&self) -> Option<&SharedNavigationResponseResult> {
        self.network_result.as_ref()
    }

    pub(super) fn network_attribution(&self) -> &ChildModuleFetchNetworkAttribution {
        &self.network_attribution
    }

    pub(super) fn into_module_terminal_parts(
        self,
    ) -> (
        crate::frame_owner_model::ChildDocumentModuleFetchTarget,
        crate::module_runtime::ModuleMapKey,
        std::result::Result<crate::module_runtime::ModuleGraphFetchedSource, String>,
    ) {
        (self.target, self.request_key, self.result)
    }
}

#[derive(Debug)]
pub(super) struct ChildModuleDependencyFetchCompletion {
    target: crate::frame_owner_model::ChildDocumentModuleFetchTarget,
    request_id: crate::frame_owner_model::FrameRequestId,
    task: crate::frame_owner_model::FrameDocumentModuleDependencyFetchTask,
    result: std::result::Result<crate::module_runtime::ModuleGraphFetchedSource, String>,
    network_result: Option<SharedNavigationResponseResult>,
    network_attribution: ChildModuleFetchNetworkAttribution,
}

impl ChildModuleDependencyFetchCompletion {
    pub(super) fn new(
        child_handle: crate::dom::native::NativeNodeId,
        request_id: crate::frame_owner_model::FrameRequestId,
        task: crate::frame_owner_model::FrameDocumentModuleDependencyFetchTask,
        result: std::result::Result<crate::module_runtime::ModuleGraphFetchedSource, String>,
        network_result: Option<SharedNavigationResponseResult>,
        network_attribution: ChildModuleFetchNetworkAttribution,
    ) -> Self {
        let target = crate::frame_owner_model::ChildDocumentModuleFetchTarget::new(
            child_handle,
            task.owner(),
            task.realm_id(),
        );
        Self {
            target,
            request_id,
            task,
            result,
            network_result,
            network_attribution,
        }
    }

    pub(super) fn target(&self) -> crate::frame_owner_model::ChildDocumentModuleFetchTarget {
        self.target
    }

    pub(super) fn request_id(&self) -> crate::frame_owner_model::FrameRequestId {
        self.request_id
    }

    pub(super) fn network_result(&self) -> Option<&SharedNavigationResponseResult> {
        self.network_result.as_ref()
    }

    pub(super) fn network_attribution(&self) -> &ChildModuleFetchNetworkAttribution {
        &self.network_attribution
    }

    pub(super) fn into_module_terminal_parts(
        self,
    ) -> (
        crate::frame_owner_model::FrameDocumentModuleDependencyFetchTask,
        std::result::Result<crate::module_runtime::ModuleGraphFetchedSource, String>,
    ) {
        (self.task, self.result)
    }
}

/// Completion of one child-document dynamic-import fetch.
///
/// The executable target and protocol attribution are captured independently
/// before the native fetch starts. The stable Page queue adds the root
/// `RendererDocumentToken`; this payload supplies the exact PageVm-local
/// child/document/realm target.
#[derive(Debug)]
pub(super) struct ChildDynamicImportFetchCompletion {
    target: crate::frame_owner_model::ChildDocumentModuleFetchTarget,
    load_id: u64,
    result: std::result::Result<crate::module_runtime::ModuleGraphFetchedSource, String>,
    network_result: Option<SharedNavigationResponseResult>,
    network_attribution: ChildModuleFetchNetworkAttribution,
}

impl ChildDynamicImportFetchCompletion {
    pub(super) fn new(
        target: crate::frame_owner_model::ChildDocumentModuleFetchTarget,
        load_id: u64,
        result: std::result::Result<crate::module_runtime::ModuleGraphFetchedSource, String>,
        network_result: Option<SharedNavigationResponseResult>,
        network_attribution: ChildModuleFetchNetworkAttribution,
    ) -> Self {
        Self {
            target,
            load_id,
            result,
            network_result,
            network_attribution,
        }
    }

    pub(super) fn target(&self) -> crate::frame_owner_model::ChildDocumentModuleFetchTarget {
        self.target
    }

    pub(super) fn network_result(&self) -> Option<&SharedNavigationResponseResult> {
        self.network_result.as_ref()
    }

    pub(super) fn network_attribution(&self) -> &ChildModuleFetchNetworkAttribution {
        &self.network_attribution
    }

    pub(super) fn into_terminal_parts(
        self,
    ) -> (
        crate::frame_owner_model::ChildDocumentModuleFetchTarget,
        u64,
        std::result::Result<crate::module_runtime::ModuleGraphFetchedSource, String>,
    ) {
        (self.target, self.load_id, self.result)
    }
}

/// Completion of one child-document `modulepreload` fetch.
///
/// The executable target and protocol attribution are captured independently
/// before the native fetch starts. The stable Page queue adds the root
/// `RendererDocumentToken`; this payload supplies the exact PageVm-local
/// child/document/realm target.
#[derive(Debug)]
pub(super) struct ChildModulepreloadFetchCompletion {
    target: crate::frame_owner_model::ChildDocumentModuleFetchTarget,
    load_id: u64,
    result: std::result::Result<crate::module_runtime::ModuleGraphFetchedSource, String>,
    network_result: Option<SharedNavigationResponseResult>,
    network_attribution: ChildModuleFetchNetworkAttribution,
}

impl ChildModulepreloadFetchCompletion {
    pub(super) fn new(
        target: crate::frame_owner_model::ChildDocumentModuleFetchTarget,
        load_id: u64,
        result: std::result::Result<crate::module_runtime::ModuleGraphFetchedSource, String>,
        network_result: Option<SharedNavigationResponseResult>,
        network_attribution: ChildModuleFetchNetworkAttribution,
    ) -> Self {
        Self {
            target,
            load_id,
            result,
            network_result,
            network_attribution,
        }
    }

    pub(super) fn target(&self) -> crate::frame_owner_model::ChildDocumentModuleFetchTarget {
        self.target
    }

    pub(super) fn network_result(&self) -> Option<&SharedNavigationResponseResult> {
        self.network_result.as_ref()
    }

    pub(super) fn network_attribution(&self) -> &ChildModuleFetchNetworkAttribution {
        &self.network_attribution
    }

    pub(super) fn into_module_terminal_parts(
        self,
    ) -> (
        crate::frame_owner_model::ChildDocumentModuleFetchTarget,
        u64,
        std::result::Result<crate::module_runtime::ModuleGraphFetchedSource, String>,
    ) {
        (self.target, self.load_id, self.result)
    }
}

#[derive(Debug)]
pub(super) struct LoadedChildDocument {
    pub(super) final_url: Url,
    pub(super) policy_container: DocumentPolicyContainer,
    pub(super) content_type: Option<String>,
    pub(super) character_set: String,
    pub(super) markup: String,
    /// 响应头 `X-Frame-Options` 对嵌入方的要求；有 `frame-ancestors` 时不生效。
    pub(super) frame_options: FrameOptions,
    pub(super) document_network: Option<crate::protocol_types::ChildFrameDocumentNetworkSnapshot>,
}

impl LoadedChildDocument {
    /// 按 iframe 的 `csp` 要求处理响应：响应用 `Allow-CSP-From` 同意时直接附加该策略，
    /// 否则响应自己的策略必须不宽于它。返回 `false` 表示不能加载。
    pub(super) fn accept_required_csp(
        &mut self,
        required: &str,
        embedder: &moli_url::WebOrigin,
    ) -> bool {
        use crate::content_security_policy::{allow_csp_from_matches, required_csp_subsumes};
        if self
            .document_network
            .as_ref()
            .is_some_and(|network| allow_csp_from_matches(&network.response_headers, embedder))
        {
            self.policy_container.enforce_required_csp(required);
        } else if !required_csp_subsumes(
            required,
            &self.policy_container.response_content_security_policies,
            &self.final_url,
        ) {
            return false;
        }
        self.policy_container.required_csp = Some(required.to_owned());
        true
    }
}

/// `X-Frame-Options` 的判定结果。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum FrameOptions {
    #[default]
    Allow,
    SameOrigin,
    Deny,
}

impl FrameOptions {
    /// 按“取值、解码、拆分”算法解析响应头。多个不同的值里只要有一个有效就视为冲突并拒绝；
    /// 单个无效值（含 `ALLOWALL`、`ALLOW-FROM`）放行。
    pub(super) fn from_response_headers(headers: &[(String, Vec<u8>)]) -> Self {
        let values = headers
            .iter()
            .filter(|(name, _)| name.eq_ignore_ascii_case("x-frame-options"))
            .flat_map(|(_, value)| {
                String::from_utf8_lossy(value)
                    .split(',')
                    .map(|token| {
                        token
                            .trim_matches([' ', '\t', '\r', '\n'])
                            .to_ascii_lowercase()
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<std::collections::BTreeSet<_>>();
        let conflict = values.len() > 1
            && values
                .iter()
                .any(|value| matches!(value.as_str(), "deny" | "allowall" | "sameorigin"));
        if conflict || (values.len() == 1 && values.contains("deny")) {
            Self::Deny
        } else if values.len() == 1 && values.contains("sameorigin") {
            Self::SameOrigin
        } else {
            Self::Allow
        }
    }

    /// 所有祖先框架的来源是否满足要求；`None` 表示不透明来源。
    pub(super) fn allows(self, url: &Url, ancestor_origins: &[Option<Url>]) -> bool {
        match self {
            Self::Allow => true,
            Self::Deny => false,
            Self::SameOrigin => ancestor_origins.iter().all(|ancestor| {
                ancestor
                    .as_ref()
                    .is_some_and(|ancestor| ancestor.origin() == url.origin())
            }),
        }
    }
}

#[derive(Debug)]
pub(super) enum ChildDocumentLoadOutcome {
    Loaded(Box<LoadedChildDocument>),
    IgnoredNavigation,
}

/// Immutable frame/protocol attribution captured before a child-document
/// navigation fetch starts.
///
/// This record is intentionally separate from the executable navigation
/// target. It remains valid when the initiating Document is replaced, but none
/// of its fields may authorize a commit into the then-current PageVm.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ChildDocumentLoadNetworkAttribution {
    frame_id: String,
    parent_frame_id: Option<String>,
    loader_id: String,
}

impl ChildDocumentLoadNetworkAttribution {
    pub(super) fn new(
        frame_id: String,
        parent_frame_id: Option<String>,
        loader_id: String,
    ) -> Self {
        Self {
            frame_id,
            parent_frame_id,
            loader_id,
        }
    }

    pub(super) fn frame_id(&self) -> &str {
        &self.frame_id
    }

    pub(super) fn parent_frame_id(&self) -> Option<&str> {
        self.parent_frame_id.as_deref()
    }

    pub(super) fn loader_id(&self) -> &str {
        &self.loader_id
    }
}

#[derive(Debug)]
pub(super) struct ChildDocumentLoadCompletion {
    target: crate::frame_owner_model::ChildDocumentNavigationFetchTarget,
    network_attribution: ChildDocumentLoadNetworkAttribution,
    result: std::result::Result<ChildDocumentLoadOutcome, String>,
}

impl ChildDocumentLoadCompletion {
    pub(super) fn new(
        target: crate::frame_owner_model::ChildDocumentNavigationFetchTarget,
        network_attribution: ChildDocumentLoadNetworkAttribution,
        result: std::result::Result<ChildDocumentLoadOutcome, String>,
    ) -> Self {
        Self {
            target,
            network_attribution,
            result,
        }
    }

    pub(super) fn target(&self) -> crate::frame_owner_model::ChildDocumentNavigationFetchTarget {
        self.target
    }

    #[cfg(test)]
    pub(super) fn load_id(&self) -> u64 {
        self.target.load_id()
    }

    pub(super) fn network_attribution(&self) -> &ChildDocumentLoadNetworkAttribution {
        &self.network_attribution
    }

    pub(super) fn document_network(
        &self,
    ) -> Option<&crate::protocol_types::ChildFrameDocumentNetworkSnapshot> {
        match &self.result {
            Ok(ChildDocumentLoadOutcome::Loaded(loaded)) => loaded.document_network.as_ref(),
            Ok(ChildDocumentLoadOutcome::IgnoredNavigation) | Err(_) => None,
        }
    }

    pub(super) fn into_application_parts(
        self,
    ) -> (
        crate::frame_owner_model::ChildDocumentNavigationFetchTarget,
        ChildDocumentLoadNetworkAttribution,
        std::result::Result<ChildDocumentLoadOutcome, String>,
    ) {
        (self.target, self.network_attribution, self.result)
    }

    #[cfg(test)]
    pub(super) fn for_test(
        load_id: u64,
        child_handle: NativeNodeId,
        result: std::result::Result<ChildDocumentLoadOutcome, String>,
    ) -> Self {
        use crate::frame_owner_model::{
            ChildDocumentNavigationFetchTarget, DocumentId, FrameDocumentTaskOwner, FrameRequestId,
            FrameSchedulerLaneId, LocalWindowId,
        };

        let target = ChildDocumentNavigationFetchTarget::for_test(
            child_handle,
            FrameDocumentTaskOwner::new(
                FrameSchedulerLaneId(load_id),
                LocalWindowId(load_id),
                DocumentId(load_id),
            ),
            load_id,
            FrameRequestId(load_id),
        );
        Self::new(
            target,
            ChildDocumentLoadNetworkAttribution::new(
                format!("TEST-CHILD-FRAME-{load_id}"),
                None,
                format!("TEST-CHILD-LOADER-{load_id}"),
            ),
            result,
        )
    }
}

#[derive(Debug)]
pub(super) struct PopupDocumentLoadCompletion {
    target: crate::native_bridge::LightweightPopupDocumentFetchTarget,
    pub(super) result: std::result::Result<PopupDocumentLoadOutcome, String>,
}

impl PopupDocumentLoadCompletion {
    pub(crate) fn new(
        target: crate::native_bridge::LightweightPopupDocumentFetchTarget,
        result: std::result::Result<PopupDocumentLoadOutcome, String>,
    ) -> Self {
        Self { target, result }
    }

    pub(crate) fn target(&self) -> crate::native_bridge::LightweightPopupDocumentFetchTarget {
        self.target
    }
}

#[derive(Debug)]
pub(super) struct PopupClassicScriptLoadCompletion {
    target: crate::native_bridge::LightweightPopupClassicScriptFetchTarget,
    pub(super) result: std::result::Result<LoadedChildScriptSource, String>,
}

impl PopupClassicScriptLoadCompletion {
    pub(crate) fn new(
        target: crate::native_bridge::LightweightPopupClassicScriptFetchTarget,
        result: std::result::Result<LoadedChildScriptSource, String>,
    ) -> Self {
        Self { target, result }
    }

    pub(crate) fn target(&self) -> crate::native_bridge::LightweightPopupClassicScriptFetchTarget {
        self.target
    }
}

#[derive(Debug)]
pub(super) enum PopupDocumentLoadOutcome {
    Loaded(Box<LoadedChildDocument>),
    IgnoredNavigation,
}

#[derive(Debug, Clone)]
pub(super) struct LoadedChildScriptSource {
    pub(super) final_url: Url,
    pub(super) redirected: bool,
    pub(super) source: String,
}

#[cfg(test)]
#[derive(Debug)]
pub(super) struct ModuleGraphFetchCompletion {
    pub(super) load_id: u64,
    pub(super) requester: ModuleGraphFetchRequester,
    pub(super) ordering: ModuleGraphFetchOrdering,
    pub(super) request_url: Url,
    pub(super) result: std::result::Result<crate::module_runtime::ModuleGraphFetchedSource, String>,
    pub(super) network_result: Option<SharedNavigationResponseResult>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ModuleGraphFetchRequester {
    ParserOwnedModuleScript,
    RuntimeOwnedModuleScript,
    DynamicImport,
    ModulePreload,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ModuleGraphFetchOrdering {
    DclCritical,
    Runtime,
    BackgroundPreload,
}

#[cfg(test)]
mod frame_options_tests {
    use super::*;

    fn parse(values: &[&str]) -> FrameOptions {
        let headers = values
            .iter()
            .map(|value| ("X-Frame-Options".to_owned(), value.as_bytes().to_vec()))
            .collect::<Vec<_>>();
        FrameOptions::from_response_headers(&headers)
    }

    #[test]
    fn frame_options_follow_get_decode_and_split() {
        use FrameOptions::{Allow, Deny, SameOrigin};
        for (values, expected) in [
            (vec![], Allow),
            (vec!["deny"], Deny),
            (vec![" SAMEORIGIN "], SameOrigin),
            (vec!["SAMEORIGIN", "sameOrigin"], SameOrigin),
            (vec!["SAMEORIGIN, DENY"], Deny),
            (vec!["SAMEORIGIN", "INVALID"], Deny),
            (vec!["ALLOWALL", "INVALID"], Deny),
            (vec!["ALLOWALL"], Allow),
            (vec!["ALLOW-FROM https://a.test/"], Allow),
            (vec!["INVALID", ""], Allow),
            (vec!["\u{b}DENY"], Allow),
        ] {
            assert_eq!(parse(&values), expected, "{values:?}");
        }
    }

    #[test]
    fn same_origin_requires_every_ancestor_to_match() {
        let url = Url::parse("https://a.test/x").unwrap();
        let same = Some(Url::parse("https://a.test").unwrap());
        let other = Some(Url::parse("https://b.test").unwrap());
        assert!(FrameOptions::SameOrigin.allows(&url, &[same.clone(), same.clone()]));
        assert!(!FrameOptions::SameOrigin.allows(&url, &[same.clone(), other]));
        assert!(!FrameOptions::SameOrigin.allows(&url, &[same, None]));
    }
}
