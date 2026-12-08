use super::*;
use crate::page_task_queue::RendererPageModuleReactionEvent;

fn slotchange_microtask_callback(
    scope: &mut v8::PinScope<'_, '_>,
    _args: v8::FunctionCallbackArguments<'_>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(host_ptr) = crate::util::context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    crate::observer_runtime::flush_slotchange_microtask(scope, host_ptr);
}

impl JsContextHost {
    pub(crate) fn mark_main_document_initial_empty(&mut self) {
        assert!(moli_url::is_about_blank(self.document_url()));
        self.initial_empty_main_document = true;
    }

    pub(crate) fn main_document_is_initial_empty(&self) -> bool {
        self.initial_empty_main_document
    }

    pub(crate) fn rebind_initial_main_document_senders(
        &mut self,
        resource: RendererResourceCompletionSender,
        navigation: crate::page_task_queue::RendererTopLevelNavigationHandoffSender,
        service_worker: crate::page_task_queue::RendererPageServiceWorkerTaskSender,
    ) {
        self.resource_completion_tx = resource;
        self.top_level_navigation_handoff_tx = navigation;
        self.service_worker_task_tx = service_worker;
        self.page_task_capabilities
            .take()
            .expect("a reused Window must have its previous complete Page task capabilities");
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn rebind_initial_window_debugger(
        &mut self,
        scheduler: crate::script_vm::RendererDomDebuggerPauseScheduler,
    ) {
        self.dom_debugger_state.rebind_pause_scheduler(scheduler);
    }

    pub(crate) fn main_document_local_window_transition_for_commit(
        &self,
        origin: &str,
        inherited_opaque_origin_matches: bool,
        policy: &crate::document_runtime::DocumentPolicyContainer,
    ) -> crate::frame_owner_model::FrameDocumentLocalWindowTransition {
        let same_origin = self.document_domain_override.is_none()
            && (inherited_opaque_origin_matches
                || moli_url::WebOrigin::from_serialized(&self.main_document_security_origin())
                    .same_origin(&moli_url::WebOrigin::from_serialized(origin)));
        crate::frame_owner_model::FrameDocumentLocalWindowTransition::for_document_commit(
            self.initial_empty_main_document,
            same_origin,
            self.document_policy_container(),
            policy,
        )
    }

    pub(crate) fn prepare_initial_main_document_owner_transition(
        &mut self,
    ) -> Option<crate::frame_owner_model::MainDocumentOwnerTransition> {
        assert!(self.initial_empty_main_document);
        self.frame_owner_store
            .prepare_initial_main_document_owner_transition()
    }

    pub(crate) fn commit_initial_main_document_in_current_window(
        &mut self,
        transition: crate::frame_owner_model::MainDocumentOwnerTransition,
        document_handle: DomHandle,
        url: Url,
    ) -> Option<crate::frame_owner_model::MainDocumentOwnerTransition> {
        assert!(self.initial_empty_main_document);
        let transition = self.frame_owner_store.replace_initial_main_document(
            transition,
            document_handle,
            url.clone(),
            url,
        )?;
        self.initial_empty_main_document = false;
        #[cfg(feature = "devtools-protocol")]
        self.rebind_runtime_binding_document_owner(
            transition.retired_owner(),
            transition.current_owner(),
        );
        self.dom_agent_state
            .reset_for_document_replacement(transition.current_owner().document_id);
        self.style_engine
            .clear_for_document_replacement(document_handle);
        self.reset_document_layout_state();
        Some(transition)
    }

    pub(crate) fn bind_page_script_environment(
        &mut self,
        environment: &crate::script_vm::RendererPageScriptEnvironment,
    ) {
        environment
            .bind_window_identity(self.browsing_context_name.clone(), self.auxiliary_window());
        self.page_script_environment = Some(environment.downgrade());
    }

    pub(crate) fn page_script_environment(
        &self,
    ) -> Option<crate::script_vm::RendererPageScriptEnvironment> {
        if self.context_host_lifecycle.get() != crate::util::ContextHostLifecycle::Active {
            return None;
        }
        self.page_script_environment.as_ref()?.upgrade()
    }

    pub(crate) fn bind_auxiliary_window(
        &mut self,
        window: Option<crate::runtime::RendererAuxiliaryWindow>,
    ) {
        self.auxiliary_window = window;
    }

    pub(crate) fn auxiliary_window(&self) -> Option<crate::runtime::RendererAuxiliaryWindow> {
        self.auxiliary_window.clone()
    }

    pub(crate) fn browsing_context_is_closed(&self) -> bool {
        self.auxiliary_window
            .as_ref()
            .is_some_and(|window| window.is_closed())
            || self
                .page_script_environment
                .as_ref()
                .is_some_and(|environment| {
                    environment
                        .upgrade()
                        .is_none_or(|environment| environment.browsing_context_is_closed())
                })
    }

    pub(crate) fn request_auxiliary_window_close(
        &mut self,
        window: crate::runtime::RendererAuxiliaryWindow,
    ) {
        if window.close() {
            self.append_live_turn_items(vec![crate::runtime::RendererOutputItem::OwnerAction(
                crate::runtime::RendererOwnerAction::CloseAuxiliaryWindow(window),
            )]);
        }
    }

    pub(crate) fn browsing_context_name(&self) -> &crate::runtime::RendererBrowsingContextName {
        &self.browsing_context_name
    }

    pub(crate) fn bind_browsing_context_name(
        &mut self,
        name: crate::runtime::RendererBrowsingContextName,
    ) {
        self.browsing_context_name = name;
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn capture_node_creation_stack_trace(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
    ) {
        if !self.dom_agent_state.has_node_stack_trace_capture_interest() {
            return;
        }
        let Some(document_id) = self.document_id_for_backend_node_identity_handle(handle) else {
            return;
        };
        let Some(stack) = v8::StackTrace::current_stack_trace(scope, 32) else {
            return;
        };
        let mut call_frames = Vec::with_capacity(stack.get_frame_count());
        for index in 0..stack.get_frame_count() {
            let Some(frame) = stack.get_frame(scope, index) else {
                continue;
            };
            let function_name = frame
                .get_function_name(scope)
                .map(|name| name.to_rust_string_lossy(scope))
                .unwrap_or_default();
            let url = frame
                .get_script_name_or_source_url(scope)
                .map(|name| name.to_rust_string_lossy(scope))
                .unwrap_or_default();
            let script_id = frame.get_script_id().to_string();
            let line_number = u64::try_from(frame.get_line_number())
                .unwrap_or_default()
                .saturating_sub(1);
            let column_number = u64::try_from(frame.get_column())
                .unwrap_or_default()
                .saturating_sub(1);
            call_frames.push(crate::RendererDomNodeCreationStackFrame {
                function_name,
                script_id,
                url,
                line_number,
                column_number,
            });
        }
        if call_frames.is_empty() {
            return;
        }
        self.dom_agent_state.record_node_creation_stack_trace(
            document_id,
            handle,
            crate::RendererDomNodeCreationStackTrace { call_frames },
        );
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn capture_node_creation_stack_traces_since(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        first_node_index: usize,
    ) {
        let node_count = self.dom_host().dom().len();
        for index in first_node_index..node_count {
            self.capture_node_creation_stack_trace(scope, DomHandle::new(index));
        }
    }

    pub(crate) fn install_page_default_context(
        &mut self,
        scope: &mut v8::PinScope<'_, '_, ()>,
        context: v8::Local<'_, v8::Context>,
    ) {
        self.page_default_context = Some(v8::Weak::new(scope, context));
        context.set_slot(std::rc::Rc::new(crate::util::MainDefaultWindowContext));
    }

    pub(crate) fn page_default_context<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
    ) -> Option<v8::Local<'s, v8::Context>> {
        self.page_default_context
            .as_ref()
            .and_then(|context| context.to_local(scope))
    }

    pub(crate) fn initialize_new_native_node_owner_document(
        &mut self,
        document_handle: DomHandle,
        handle: DomHandle,
    ) -> Option<DomHandle> {
        // This is creation-time owner assignment for a freshly created native
        // node. User-visible adoption must go through DocumentRuntime::adopt_node(...),
        // which snapshots registry/adoptedCallback side effects before mutating.
        self.dom_host_mut().adopt_node(document_handle, handle)
    }

    pub(crate) fn set_popover_focus_restore_target(
        &mut self,
        popover: DomHandle,
        target: Option<DomHandle>,
    ) {
        self.popover_focus_restore_targets.insert(popover, target);
    }

    pub(crate) fn take_popover_focus_restore_target(
        &mut self,
        popover: DomHandle,
    ) -> Option<DomHandle> {
        self.popover_focus_restore_targets
            .remove(&popover)
            .flatten()
    }

    pub(crate) fn focus_change_epoch(&self) -> u64 {
        self.focus_change_epoch
    }

    pub(crate) fn mark_focus_changed(&mut self) {
        self.focus_change_epoch = self.focus_change_epoch.wrapping_add(1);
    }
}

impl JsContextHost {
    /// 校验目标文档owner仍为当前Realm；owner为待执行任务归属，返回是否存活；无错误，正常任务不能依赖调试binding表。
    pub(crate) fn document_task_owner_is_current(
        &self,
        owner: crate::frame_owner_model::FrameDocumentTaskOwner,
    ) -> bool {
        self.frame_owner_store.document_task_owner_is_current(owner)
    }
}
