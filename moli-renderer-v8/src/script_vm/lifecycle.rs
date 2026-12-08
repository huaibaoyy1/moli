impl ScriptVm {
    fn retain_native_hosts_in_scope(&self, scope: &mut v8::PinScope<'_, '_, ()>) {
        crate::util::retain_context_host_for_document_realm(
            v8::Local::new(scope, &self.page_default_context),
            self._context_host.clone(),
            self.renderer_document_isolate
                .deferred_context_host_release_queue(),
        );
        for child in self
            .prebootstrapped_child_default_contexts
            .borrow()
            .values()
        {
            crate::util::retain_context_host_for_document_realm(
                v8::Local::new(scope, &child.context),
                self._context_host.clone(),
                self.renderer_document_isolate
                    .deferred_context_host_release_queue(),
            );
        }
    }

    pub(crate) fn current_main_document_resource_loader(&self) -> Option<DocumentResourceLoader> {
        self._context_host
            .borrow()
            .current_main_document_resource_loader()
    }

    #[cfg(test)]
    pub(crate) fn resource_completion_sender_for_test(
        &self,
    ) -> crate::page_task_queue::RendererResourceCompletionSender {
        self._context_host.borrow().resource_completion_sender()
    }

    #[cfg(test)]
    pub(crate) fn websocket_sender_for_test(
        &self,
    ) -> crate::page_task_queue::RendererPageWebSocketSender {
        self._context_host.borrow().page_websocket_sender().clone()
    }

    #[cfg(test)]
    pub(crate) fn worker_host_bridge_sender_for_test(
        &self,
    ) -> crate::page_task_queue::RendererWorkerHostBridgeEventSender {
        self._context_host
            .borrow()
            .page_worker_host_bridge_event_sender()
            .clone()
    }

    pub(crate) fn page_context_cancel_sender(&self) -> RendererPageContextCancelSender {
        self.page_context_cancel_tx.clone()
    }

    pub(crate) fn cancel_page_context(&self, reason: RendererPageContextCancelReason) {
        self.page_context_cancel_tx.cancel(reason);
    }

    pub(super) fn close_page_context_resources_for_context_teardown(&mut self) {
        let _subframe_loading_disabler = self
            ._context_host
            .borrow()
            .disable_subframe_loading_for_document_subtree(self.document_runtime.document_handle());
        self.clear_context_wrapper_caches_for_context_teardown();
        clear_promise_rejection_dispatch_state(&self.promise_reject_dispatch);
        self._context_host
            .borrow_mut()
            .close_page_context_resources_for_teardown();
    }

    fn clear_context_wrapper_caches_for_context_teardown(&mut self) {
        // A contentWindow can be exposed before its owner turn promotes the
        // realm into child_frame_realm_store. Retire these contexts too: their
        // intrinsic Global handles otherwise keep the Context and native host
        // alive after the Document is replaced.
        let prebootstrapped_contexts =
            std::mem::take(&mut *self.prebootstrapped_child_default_contexts.borrow_mut());
        let mut context_ptrs: Vec<*const v8::Global<v8::Context>> = Vec::with_capacity(
            1 + self.page_isolated_world_contexts.len()
                + self.child_frame_realm_store.len()
                + prebootstrapped_contexts.len(),
        );
        context_ptrs.push(&self.page_default_context as *const _);
        context_ptrs.extend(
            self.page_isolated_world_contexts
                .contexts()
                .map(|world| &world.context as *const _),
        );
        context_ptrs.extend(
            self.child_frame_realm_store
                .values()
                .map(|world| &world.context as *const _),
        );
        context_ptrs.extend(
            prebootstrapped_contexts
                .values()
                .map(|world| &world.context as *const _),
        );

        for (index, context_ptr) in context_ptrs.into_iter().enumerate() {
            self.clear_context_wrapper_cache_for_context_ptr(context_ptr, index == 0);
        }
    }

    fn clear_context_wrapper_cache_for_context_ptr(
        &mut self,
        context_ptr: *const v8::Global<v8::Context>,
        include_shared_default_world: bool,
    ) {
        let _ = self
            .renderer_document_isolate
            .with_entered_renderer_document_isolate(|isolate| {
                let scope = pin!(v8::HandleScope::new(isolate));
                let scope = &mut scope.init();
                let context = unsafe { v8::Local::new(scope, &*context_ptr) };
                let scope = &mut v8::ContextScope::new(scope, context);
                if include_shared_default_world {
                    crate::context_bootstrap::huaibao::retire_file_checksum(scope);
                }
                crate::native_bridge::clear_context_wrapper_cache_for_teardown(
                    scope,
                    include_shared_default_world,
                );
                Ok(())
            });
    }

    pub(super) fn detach_default_inspector_context_for_context_teardown(&mut self) {
        self.renderer_document_isolate
            .with_renderer_document_isolate_and_inspector_mut(|_isolate, inspector| {
                self.page_inspector
                    .detach_default_context_from_backend_if_same(inspector);
            });
        // `reset_context_group` synchronously emits the old document's
        // Runtime.executionContextsCleared notification. Preserve that event,
        // then sever this backend's route before any later teardown work can
        // target a replacement PageVM that reuses the target registry.
        #[cfg(feature = "devtools-protocol")]
        self.page_inspector
            .deactivate_page_vm_binding_for_teardown();
    }

    pub(super) fn prepare_main_window_proxy_navigation_commit(
        &mut self,
        page_id: u64,
    ) -> Result<MainWindowProxyNavigationCommit> {
        let environment = self
            .renderer_page_script_environment
            .as_ref()
            .ok_or_else(|| anyhow!("main navigation requires a page script environment"))?
            .clone();
        if environment.page_id() != page_id {
            return Err(anyhow!(
                "main navigation crossed page script environment ownership"
            ));
        }
        let context_ptr: *const v8::Global<v8::Context> = &self.page_default_context;
        let context = self
            .renderer_document_isolate
            .with_entered_renderer_document_isolate(|isolate| {
                let scope = pin!(v8::HandleScope::new(isolate));
                let scope = &mut scope.init();
                let context = unsafe { v8::Local::new(scope, &*context_ptr) };
                let global_proxy = context.global(scope);
                let is_stable_proxy = environment.with_main_window_proxy(|stable_proxy| {
                    v8::Local::new(scope, stable_proxy).strict_equals(global_proxy.into())
                })?;
                if !is_stable_proxy {
                    return Err(anyhow!(
                        "main context global does not match its page-owned WindowProxy"
                    ));
                }
                Ok(v8::Global::new(scope, context))
            })?;
        Ok(MainWindowProxyNavigationCommit {
            context,
            renderer_document_isolate: self.renderer_document_isolate.clone(),
            page_id,
        })
    }

    pub(super) fn sync_live_document_style_sources_if_pending(&mut self) {
        if self
            .document_runtime
            .take_style_source_document_sync_pending()
        {
            self.sync_live_document_style_sources();
        }
    }

    pub(super) fn requires_deferred_lifo_drop(&self) -> bool {
        self.renderer_document_isolate_teardown
            .requires_deferred_lifo_script_vm_drop()
    }

    pub(super) fn unregister_document_isolate_platform_for_context_teardown(&self) {
        self.renderer_document_isolate_teardown
            .unregister_platform_on_context_teardown(&self.renderer_document_isolate);
    }
}

fn map_child_viewport_point_to_parent_content(
    point: moli_layout::LayoutPoint,
    child_viewport: moli_layout::LayoutViewport,
    parent_content: moli_layout::LayoutQuad,
) -> moli_layout::LayoutPoint {
    let [origin, x_corner, _, y_corner] = parent_content.points;
    let u = if child_viewport.css_width == 0 {
        0.0
    } else {
        f64::from(point.x) / f64::from(child_viewport.css_width)
    };
    let v = if child_viewport.css_height == 0 {
        0.0
    } else {
        f64::from(point.y) / f64::from(child_viewport.css_height)
    };
    moli_layout::LayoutPoint::new(
        (f64::from(origin.x)
            + f64::from(x_corner.x - origin.x) * u
            + f64::from(y_corner.x - origin.x) * v) as f32,
        (f64::from(origin.y)
            + f64::from(x_corner.y - origin.y) * u
            + f64::from(y_corner.y - origin.y) * v) as f32,
    )
}

fn module_script_source_for_execution(
    script_url: &Url,
    source: &str,
    source_bytes: Option<&[u8]>,
) -> std::result::Result<ModuleSource, String> {
    if script_url.path().to_ascii_lowercase().ends_with(".wasm") {
        let bytes = source_bytes.ok_or_else(|| {
            format!("WebAssembly module script `{script_url}` did not retain binary source")
        })?;
        return Ok(ModuleSource::binary(bytes.to_vec()));
    }
    Ok(ModuleSource::text(source.to_owned()))
}

pub(crate) fn prepared_script_uses_external_module_graph(script: &PreparedScript) -> bool {
    script.kind == ScriptKind::Module
        && script.source_kind == ScriptSourceKind::External
        && script.url.scheme() != "data"
        && matches!(script.source, crate::planning::ScriptSource::External)
}

#[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum SerializedJsValue {
    Undefined,
    Null,
    Boolean { value: bool },
    Number { value: f64 },
    String { value: String },
    Unsupported { value: String },
}

#[cfg(any(test, feature = "test-support", feature = "devtools-protocol"))]
impl SerializedJsValue {
    fn into_snapshot(self) -> JsValueSnapshot {
        match self {
            Self::Undefined => JsValueSnapshot::Undefined,
            Self::Null => JsValueSnapshot::Null,
            Self::Boolean { value } => JsValueSnapshot::Bool(value),
            Self::Number { value } => JsValueSnapshot::Number(value),
            Self::String { value } => JsValueSnapshot::String(value),
            Self::Unsupported { value } => JsValueSnapshot::Unsupported(value),
        }
    }
}
