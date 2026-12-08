//! 无调试协议的 Realm 身份与生命周期；独立于 V8 Inspector。

#[path = "realm/backend.rs"]
mod backend;
#[path = "realm/registration.rs"]
mod registration;

pub(super) use super::inspector_input::{
    current_selection_state, is_space_key, key_target_info, option_is_disabled, radio_group_members,
};
pub(in crate::script_vm) use backend::RendererInspectorIsolateBackend;
pub(crate) use backend::RendererInspectorIsolateBackendHandle;
pub(in crate::script_vm) use backend::finish_page_close_termination;
pub(crate) use backend::{
    PageExecutionInterrupt, RendererEnvironmentOwnerWake, dispatch_environment_owner_wake,
};
pub(in crate::script_vm) use registration::DocumentInspectorContextRegistrationId;

use crate::{document_runtime::DomHandle, frame_owner_model::FrameRealmId};
use anyhow::Result;
use std::{cell::Cell, collections::BTreeMap};

pub(crate) struct DocumentInspectorBinding {
    backend: RendererInspectorIsolateBackendHandle,
    registrations: BTreeMap<DocumentInspectorContextRegistrationId, i64>,
    default_context: Cell<Option<i64>>,
    token: moli_page_types::RendererDevToolsAgentToken,
}

impl std::fmt::Debug for DocumentInspectorBinding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DocumentRealmBinding")
            .field("context_count", &self.registrations.len())
            .finish()
    }
}

impl DocumentInspectorBinding {
    pub(crate) fn agent_token(&self) -> moli_page_types::RendererDevToolsAgentToken {
        self.token
    }
    pub(crate) fn new(backend: RendererInspectorIsolateBackendHandle) -> Self {
        Self {
            backend,
            registrations: BTreeMap::new(),
            default_context: Cell::new(None),
            token: moli_page_types::RendererDevToolsAgentToken::allocate(),
        }
    }
    pub(crate) fn isolate_backend_handle(&self) -> RendererInspectorIsolateBackendHandle {
        self.backend.clone()
    }
    pub(super) fn default_execution_context_id(&self) -> Option<i64> {
        self.default_context.get()
    }
    pub(super) fn initial_default_execution_context_id(&self) -> Option<i64> {
        self.default_context.get()
    }
    pub(super) fn default_execution_context_realm_id(&self) -> Option<String> {
        self.default_context.get().map(|id| format!("realm-{id}"))
    }
    pub(super) fn initial_default_execution_context_realm_id(&self) -> Option<String> {
        self.default_execution_context_realm_id()
    }

    /// 注册默认 context；参数保持宿主构建边界，生成的ID仅用于内部路由；同一binding不可重复注册。
    pub(super) fn attach_context<'s>(
        &mut self,
        _isolate: super::RendererDocumentIsolateHandle,
        backend: &mut RendererInspectorIsolateBackend,
        _context: v8::Local<'s, v8::Context>,
        _default_context: v8::Global<v8::Context>,
        registered: v8::Global<v8::Context>,
        _url: &url::Url,
        _frame: Option<&str>,
    ) {
        self.backend.assert_matches(backend);
        self.backend.bind_execution_context(_context);
        assert!(
            self.default_context.get().is_none(),
            "default Realm already registered"
        );
        let id = self.backend.register(registered);
        let context_id = context_identity(_context, id);
        self.registrations.insert(id, context_id);
        self.default_context.set(Some(context_id));
    }

    /// 注册isolated context并转移旧registration；返回真实Realm身份，旧ID不存在时拒绝替换。
    pub(super) fn attach_isolated_context<'s>(
        &mut self,
        _isolate: super::RendererDocumentIsolateHandle,
        backend: &mut RendererInspectorIsolateBackend,
        _context: v8::Local<'s, v8::Context>,
        registered: v8::Global<v8::Context>,
        replaced: Option<DocumentInspectorContextRegistrationId>,
        _name: &str,
        _access: bool,
        _frame: Option<&str>,
    ) -> Result<
        Option<(
            ReportedExecutionContext,
            DocumentInspectorContextRegistrationId,
        )>,
    > {
        self.backend.assert_matches(backend);
        self.backend.bind_execution_context(_context);
        if let Some(old) = replaced {
            assert!(
                self.destroy_context_registration(old),
                "replaced Realm is no longer registered"
            );
        }
        let id = self.backend.register(registered);
        let context_id = context_identity(_context, id);
        self.registrations.insert(id, context_id);
        Ok(Some((
            ReportedExecutionContext {
                id: context_id,
                unique_id: Some(format!("realm-{context_id}")),
            },
            id,
        )))
    }

    /// 注册child默认Realm；生命周期归该Document所有，无协议事件或远端对象。
    pub(super) fn attach_child_default_context<'s>(
        &mut self,
        isolate: super::RendererDocumentIsolateHandle,
        backend: &mut RendererInspectorIsolateBackend,
        context: v8::Local<'s, v8::Context>,
        registered: v8::Global<v8::Context>,
        url: &url::Url,
        frame: &str,
    ) -> Result<(
        ReportedExecutionContext,
        DocumentInspectorContextRegistrationId,
    )> {
        self.attach_isolated_context(
            isolate,
            backend,
            context,
            registered,
            None,
            url.as_str(),
            false,
            Some(frame),
        )
        .map(|entry| entry.expect("registration always returns its allocated identity"))
    }

    pub(super) fn destroy_context_registration(
        &mut self,
        id: DocumentInspectorContextRegistrationId,
    ) -> bool {
        let Some(context_id) = self.registrations.remove(&id) else {
            return false;
        };
        if self.default_context.get() == Some(context_id) {
            self.default_context.set(None);
        }
        self.backend.unregister(id);
        true
    }

    pub(super) fn destroy_all_context_registrations(&mut self) {
        for (id, _) in std::mem::take(&mut self.registrations) {
            self.backend.unregister(id);
        }
        self.default_context.set(None);
    }

    pub(super) fn detach_default_context_from_backend_if_same(
        &self,
        backend: &RendererInspectorIsolateBackend,
    ) {
        self.backend.assert_matches(backend);
        self.default_context.set(None);
    }
}

impl Drop for DocumentInspectorBinding {
    fn drop(&mut self) {
        self.destroy_all_context_registrations();
    }
}

pub(super) struct ReportedExecutionContext {
    pub(super) id: i64,
    pub(super) unique_id: Option<String>,
}

pub(super) struct ChildFrameRealmRecord {
    pub(super) frame_id: String,
    pub(super) child_handle: DomHandle,
    pub(super) local_window_id: crate::frame_owner_model::LocalWindowId,
    pub(super) owner_realm_id: FrameRealmId,
    pub(super) context: v8::Global<v8::Context>,
    pub(super) _bridge_ref: crate::native_bridge::JsContextHostBridgeRef,
    pub(super) runtime_observable_context_token:
        crate::native_bridge::RuntimeObservableContextToken,
    pub(super) inspector_execution_context_id: i64,
    pub(super) inspector_execution_context_realm_id: Option<String>,
    pub(super) inspector_context_registration_id: DocumentInspectorContextRegistrationId,
}

include!("realm/context_identity.rs");
