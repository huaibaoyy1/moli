
pub(crate) fn install_child_window_proxy_access_check_handlers(
    global_template: v8::Local<'_, v8::ObjectTemplate>,
) {
    global_template.set_security_token_access_check_and_handlers(
        window_access_check_callback,
        v8::NamedPropertyHandlerConfiguration::new()
            .getter(child_window_cross_origin_named_getter)
            .setter(child_window_cross_origin_named_setter)
            .query(child_window_cross_origin_named_query)
            .enumerator(child_window_cross_origin_named_enumerator)
            .descriptor(child_window_cross_origin_named_descriptor),
        v8::IndexedPropertyHandlerConfiguration::new()
            .getter(child_window_cross_origin_indexed_getter)
            .setter(child_window_cross_origin_indexed_setter)
            .query(child_window_cross_origin_indexed_query)
            .enumerator(child_window_cross_origin_indexed_enumerator)
            .descriptor(child_window_cross_origin_indexed_descriptor),
    );
}

unsafe extern "C" fn window_access_check_callback(
    accessing_context: v8::Local<'_, v8::Context>,
    accessed_object: v8::Local<'_, v8::Object>,
    _data: v8::Local<'_, v8::Value>,
) -> bool {
    let scope = std::pin::pin!(unsafe { v8::CallbackScope::new(accessing_context) });
    let scope = &mut scope.init();
    let Some(accessed_context) = accessed_object.get_creation_context(scope) else {
        return false;
    };
    contexts_can_script_access(scope, accessing_context, accessed_context)
}

fn contexts_can_script_access<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    accessing_context: v8::Local<'s, v8::Context>,
    accessed_context: v8::Local<'s, v8::Context>,
) -> bool {
    if accessing_context == accessed_context
        || accessing_context
            .get_security_token(scope)
            .strict_equals(accessed_context.get_security_token(scope))
    {
        return true;
    }

    let Some((accessing_host_ptr, accessing_identity)) = (|| {
        let host_ptr = crate::util::context_host_ptr_from_context_slot(accessing_context)?;
        let identity = unsafe { &*host_ptr }
            .window_execution_context_identity_for_access_check(accessing_context);
        Some((host_ptr, identity))
    })() else {
        return false;
    };
    let Some((accessed_host_ptr, accessed_identity)) = (|| {
        let host_ptr = crate::util::context_host_ptr_from_context_slot(accessed_context)?;
        let identity = unsafe { &*host_ptr }
            .window_execution_context_identity_for_access_check(accessed_context)?;
        Some((host_ptr, identity))
    })() else {
        return false;
    };
    let host = unsafe { &*accessing_host_ptr };
    let Some(accessing_identity) = accessing_identity
        .filter(|identity| host.window_execution_context_identity_is_current(*identity))
    else {
        return accessing_context
            .get_slot::<super::super::WindowEnvironmentSettings>()
            .is_some_and(|settings| {
                settings.can_access_current_window(
                    host,
                    unsafe { &*accessed_host_ptr },
                    accessed_identity,
                )
            });
    };
    if accessing_host_ptr != accessed_host_ptr {
        return false;
    }

    host.window_execution_context_can_access(accessing_identity, accessed_identity)
}

fn caller_can_access_window<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    window: v8::Local<'s, v8::Object>,
) -> bool {
    let Some(accessed) = window.get_creation_context(scope) else {
        return false;
    };
    let accessing = cross_origin_accessing_context(scope);
    contexts_can_script_access(scope, accessing, accessed)
}

impl JsContextHost {
    pub(in crate::native_bridge::context_host) fn refresh_child_window_access_surfaces_after_origin_mutation(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
    ) {
        let handles = self.child_browsing_context_handles_in_document_order();
        for handle in handles {
            let dispatch_scope = super::super::OwnerDispatchScope::Child(handle);
            let Some(owner) = self.current_window_execution_context_owner(dispatch_scope) else {
                continue;
            };
            let Some((_, context)) = self.window_execution_context(scope, owner, dispatch_scope)
            else {
                continue;
            };
            let context = v8::Global::new(scope, context);
            let child_context = v8::Local::new(scope, &context);
            let child_scope = &mut v8::ContextScope::new(scope, child_context);
            let Some(window) = self
                .child_window_proxy_records
                .live_window(child_scope, handle)
            else {
                continue;
            };
            self.sync_child_browsing_context_window_parent_top_slots(child_scope, handle, window);
        }
    }
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Location.replace")]
struct CrossOriginLocationReplaceArgs {
    #[webidl(required, converter = "usv_string")]
    url: String,
}

#[derive(Default, WebApiObject)]
#[webapi(plain)]
struct CrossOriginWindowMethodsDeclaration {
    #[webapi(
        method,
        length = 1,
        callback = window_host::window_post_message_callback,
        readonly,
        dont_delete
    )]
    post_message: (),
    #[webapi(method, callback = cross_origin_window_noop_callback, readonly, dont_delete)]
    blur: (),
    #[webapi(method, callback = cross_origin_window_noop_callback, readonly, dont_delete)]
    close: (),
    #[webapi(method, callback = cross_origin_window_noop_callback, readonly, dont_delete)]
    focus: (),
}

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct CrossOriginPropertyDescriptorDeclaration<'scope> {
    value: v8::Local<'scope, v8::Value>,
    writable: bool,
    enumerable: bool,
    configurable: bool,
}

#[derive(Default, WebApiObject)]
#[webapi(plain)]
struct CrossOriginLocationMethodsDeclaration {
    #[webapi(
        method,
        length = 1,
        callback = cross_origin_location_replace_callback,
        readonly,
        dont_delete
    )]
    replace: (),
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct CrossOriginLocationProxyHandlerDeclaration {
    #[webapi(method, length = 3, callback = cross_origin_location_proxy_get_callback)]
    get: (),
    #[webapi(method, length = 4, callback = cross_origin_location_proxy_set_callback)]
    set: (),
    #[webapi(method, length = 2, callback = cross_origin_location_proxy_descriptor_callback)]
    get_own_property_descriptor: (),
    #[webapi(method, length = 2, callback = cross_origin_window_denied_callback)]
    delete_property: (),
    #[webapi(method, length = 3, callback = cross_origin_window_denied_callback)]
    define_property: (),
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct CrossOriginWindowProxyHandlerDeclaration {
    #[webapi(method, length = 2, callback = cross_origin_window_proxy_has_callback)]
    has: (),
    #[webapi(method, length = 2, callback = cross_origin_window_denied_callback)]
    delete_property: (),
    #[webapi(method, length = 3, callback = cross_origin_window_denied_callback)]
    define_property: (),
}

#[derive(Default, WebApiObject)]
#[webapi(plain)]
struct CrossOriginWindowLiveAccessorsDeclaration {
    #[webapi(
        accessor_property,
        dont_delete,
        getter = cross_origin_window_length_getter_callback,
        setter = cross_origin_window_denied_callback
    )]
    length: (),
    #[webapi(
        accessor_property,
        dont_delete,
        getter = cross_origin_window_location_getter_callback,
        setter = cross_origin_location_navigate_setter_callback
    )]
    location: (),
}

#[derive(Default, WebApiObject)]
#[webapi(plain)]
struct CrossOriginWindowLocationAccessorDeclaration {
    #[webapi(
        accessor_property,
        dont_delete,
        getter = cross_origin_window_location_getter_callback,
        setter = cross_origin_location_navigate_setter_callback
    )]
    location: (),
}

impl JsContextHost {
    #[cfg(feature = "devtools-protocol")]
    pub(in crate::native_bridge::context_host) fn install_default_world_state_for_child_window(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        handle: DomHandle,
        window: v8::Local<'_, v8::Object>,
        document: v8::Local<'_, v8::Object>,
    ) {
        let _ = document;
        #[cfg(feature = "devtools-protocol")]
        self.install_default_runtime_bindings_for_child_window(scope, handle, window);
    }

    pub(crate) fn request_child_frame_realm_materialization(&mut self, handle: DomHandle) {
        let Some(owner) = self
            .frame_owner_store
            .current_child_document_task_owner(handle)
        else {
            return;
        };
        let _ = self.request_child_frame_realm_materialization_for_owner(handle, owner);
    }

    pub(crate) fn request_child_frame_realm_materialization_for_owner(
        &mut self,
        handle: DomHandle,
        owner: crate::frame_owner_model::FrameDocumentTaskOwner,
    ) -> Option<crate::frame_owner_model::FrameRealmMaterializationRequest> {
        if self
            .frame_owner_store
            .current_child_document_task_owner(handle)
            != Some(owner)
        {
            return None;
        }
        self.frame_owner_store.ensure_child_realm(handle)?;
        if let Some(realm_id) = self
            .frame_owner_store
            .current_reserved_realm_id_for_document_task_owner(owner)
        {
            self.bind_pending_child_modulepreload_work_to_first_realm(handle, owner, realm_id);
        }
        let request = self
            .frame_owner_store
            .request_child_realm_materialization(handle, owner)?;
        if !matches!(
            request,
            crate::frame_owner_model::FrameRealmMaterializationRequest::NewlyQueued { .. }
        ) {
            return Some(request);
        }
        let target =
            crate::page_task_queue::RendererPageChildRealmMaterializationTarget::new(handle, owner);
        if self
            .page_child_frame_task_sender()
            .send_realm_materialization(target)
            .is_err()
        {
            let _ = self
                .frame_owner_store
                .rollback_child_realm_materialization_request(handle, owner, request.realm_id());
            return None;
        }
        Some(request)
    }

    // This is a property of the committed Document, independent of its URL or
    // history entries. Same-document URL updates preserve the creation kind;
    // a later navigation to about:blank installs a non-initial Document.
    pub(crate) fn child_current_document_is_initial_empty(&self, handle: DomHandle) -> bool {
        self.frame_owner_store
            .current_child_document_creation_kind(handle)
            .is_some_and(crate::frame_owner_model::DocumentCreationKind::is_initial_empty)
    }

    pub(crate) fn child_initial_empty_has_pending_attribute_navigation(
        &self,
        handle: DomHandle,
    ) -> bool {
        self.child_current_document_is_initial_empty(handle)
            && self
                .child_browsing_contexts
                .get(&handle)
                .is_some_and(|entry| entry.pending_attribute_bootstrap_commit())
    }

    pub(crate) fn retire_child_frame_realm_materialization_request(
        &mut self,
        handle: DomHandle,
        owner: crate::frame_owner_model::FrameDocumentTaskOwner,
    ) -> bool {
        let retired = self
            .frame_owner_store
            .retire_child_realm_materialization_request(handle, owner);
        if retired {
            self.signal_page_child_realm_materialization_reconsideration_if_installed();
        }
        retired
    }

    pub(crate) fn has_child_frame_realm_materialization_request(
        &self,
        handle: DomHandle,
        owner: crate::frame_owner_model::FrameDocumentTaskOwner,
    ) -> bool {
        self.frame_owner_store
            .child_realm_materialization_is_queued(handle, owner)
    }

    pub(crate) fn has_pending_child_frame_realm_materialization(&self) -> bool {
        self.frame_owner_store
            .has_queued_child_realm_materialization()
    }

    pub(crate) fn fail_child_frame_realm_materialization(
        &mut self,
        handle: DomHandle,
        owner: crate::frame_owner_model::FrameDocumentTaskOwner,
    ) -> bool {
        let failed = self
            .frame_owner_store
            .fail_child_realm_materialization(handle, owner);
        if failed {
            self.child_window_proxy_records
                .clear_default_execution_context_id(handle);
        }
        failed
    }

    pub(in crate::native_bridge::context_host) fn clear_live_child_window_proxy_records(
        &mut self,
        handle: DomHandle,
    ) {
        self.child_window_proxy_records.clear_live_records(handle);
    }

    /// Only navigation within the same browsing context reuses its proxy.
    /// A removed/reinserted iframe element can have the same DOM handle while
    /// exposing an entirely new browsing context and WindowProxy.
    pub(crate) fn child_window_proxy_frame_is_current(
        &self,
        handle: DomHandle,
        frame_id: &str,
    ) -> bool {
        self.frame_owner_frame_id_for_child_handle(handle)
            .is_some_and(|current| current.0 == frame_id)
    }

    pub(in crate::native_bridge::context_host) fn retain_live_child_window_proxy_records(
        &mut self,
        live_handles: &HashSet<DomHandle>,
    ) {
        self.child_window_proxy_records
            .retain_live_records(live_handles);
    }

    pub(crate) fn take_child_window_proxy_shell_for_realm<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_, ()>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        let shell = self.child_window_proxy_records.shell(scope, handle)?;
        if let Some(context) = self.child_window_proxy_records.take_facade_context(handle) {
            v8::Local::new(scope, &context).detach_global();
        }
        Some(shell)
    }

    pub(crate) fn promote_child_window_proxy_shell_to_realm<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
        shell: v8::Local<'s, v8::Object>,
    ) {
        self.child_window_proxy_records
            .promote_shell_to_live(scope, handle, shell);
    }

    pub(crate) fn preserve_child_window_proxy_between_realms<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_, ()>,
        handle: DomHandle,
    ) -> bool {
        // A same-origin caller can retain functions from the retired inner
        // global. Keep that proxy detached until the replacement LocalWindow
        // takes it over so those closures continue to resolve against their
        // old inner global. Cross-origin callers can observe only the stable
        // WindowProxy whitelist, so park that proxy on a restricted facade.
        if self.top_window_can_access_child(handle) {
            return true;
        }
        let Some(window_proxy) = self.child_window_proxy_records.live_window(scope, handle) else {
            return false;
        };
        let Some(context) = self
            .bridge
            .bindings
            .attach_window_proxy_shell_to_facade(scope, window_proxy)
        else {
            return false;
        };
        crate::util::install_context_host_pointer_slot(
            context,
            self as *mut Self,
            self.context_host_lifecycle_handle(),
        );
        let previous = context.set_slot(Rc::new(ChildWindowProxyFacadeContextHandle(handle)));
        debug_assert!(previous.is_none());
        // Keep V8's unique default security token. A facade is not a real
        // LocalWindow realm, so no external context may bypass the access
        // handlers merely because it shares the pending document's origin.
        let facade_context = v8::Global::new(scope, context);
        let child_frame_count = self.child_browsing_context_child_frame_count(handle);
        let named_indices = self.child_browsing_context_child_frame_named_indices(handle);
        let parent = self
            .child_window_proxy_records
            .browsing_context_parent(scope, handle)
            .unwrap_or(window_proxy);
        let top = self
            .child_window_proxy_records
            .browsing_context_top(scope, handle)
            .unwrap_or(parent);

        let facade_scope = &mut v8::ContextScope::new(scope, context);
        let window_proxy = context.global(facade_scope);
        install_live_cross_origin_child_window_surface(
            facade_scope,
            window_proxy,
            handle,
            parent,
            top,
            window_proxy,
            child_frame_count,
            &named_indices,
        );
        let access_surface = new_null_prototype_object(facade_scope);
        install_live_cross_origin_child_window_surface(
            facade_scope,
            access_surface,
            handle,
            parent,
            top,
            window_proxy,
            child_frame_count,
            &named_indices,
        );
        self.child_window_proxy_records
            .set_cross_origin_access_surface(facade_scope, handle, access_surface);
        self.child_window_proxy_records
            .set_facade_context(handle, facade_context);
        true
    }

    pub(crate) fn child_window_proxy_shell_is_exposed(&self, handle: DomHandle) -> bool {
        self.child_window_proxy_records
            .live_window_exposed_to_top(handle)
    }

    pub(crate) fn install_child_window_proxy_cross_origin_access_surface<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
        window_proxy: v8::Local<'s, v8::Object>,
        realm_parent: v8::Local<'s, v8::Object>,
        realm_top: v8::Local<'s, v8::Object>,
    ) {
        // parent/top on a WindowProxy are browsing-context identities. Do not
        // replace them with the caller-specific projections installed on a
        // replacement inner global.
        let parent = self
            .child_window_proxy_records
            .browsing_context_parent(scope, handle)
            .unwrap_or(realm_parent);
        let top = self
            .child_window_proxy_records
            .browsing_context_top(scope, handle)
            .unwrap_or(realm_top);
        let surface = new_null_prototype_object(scope);
        let child_frame_count = self.child_browsing_context_child_frame_count(handle);
        let named_indices = self.child_browsing_context_child_frame_named_indices(handle);
        install_live_cross_origin_child_window_surface(
            scope,
            surface,
            handle,
            parent,
            top,
            window_proxy,
            child_frame_count,
            &named_indices,
        );
        self.child_window_proxy_records
            .set_cross_origin_access_surface(scope, handle, surface);
    }

    pub(crate) fn child_browsing_context_window_proxy_for_top<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        if self.child_browsing_context_is_same_origin_with_top(handle) {
            return self.child_browsing_context_window_wrapper(scope, handle);
        }
        if let Some(proxy) = self.child_window_proxy_records.live_window(scope, handle) {
            return Some(proxy);
        }
        if self
            .child_window_proxy_records
            .live_window_exposed_to_top(handle)
            && let Some(proxy) = self.ensure_top_exposed_cross_origin_window_proxy(scope, handle)
        {
            return Some(proxy);
        }
        self.child_browsing_context_cross_origin_window_proxy(scope, handle)
    }

    pub(crate) fn mark_child_browsing_context_window_wrapper_exposed_to_top(
        &mut self,
        handle: DomHandle,
    ) {
        self.child_window_proxy_records
            .mark_live_window_exposed_to_top(handle);
    }

    pub(crate) fn child_browsing_context_cross_origin_window_proxy<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        if let Some(work) = self.refresh_child_browsing_context(scope, handle) {
            self.push_child_document_script_ready_input(work);
        }
        let child_frame_count = self.child_browsing_context_child_frame_count(handle);
        if let Some(proxy) = self
            .child_window_proxy_records
            .cross_origin_proxy(scope, handle)
        {
            let top = Self::child_window_object_slot(scope, proxy, "top")
                .unwrap_or_else(|| scope.get_current_context().global(scope));
            install_cross_origin_window_index_slots(scope, proxy, child_frame_count, proxy, top);
            let named_indices = self.child_browsing_context_child_frame_named_indices(handle);
            install_cross_origin_window_named_slots(scope, proxy, &named_indices, proxy, top);
            return Some(proxy);
        }
        if !self.child_browsing_contexts.contains_key(&handle) {
            return None;
        }

        let (proxy, facade_context) = self.bridge.bindings.instantiate_window_proxy_shell(scope);
        self.child_window_proxy_records
            .set_facade_context(handle, facade_context);
        set_null_prototype(scope, proxy);
        let global = scope.get_current_context().global(scope);
        let top = self.child_browsing_context_root_window(scope, handle, global);
        let parent = self.child_browsing_context_parent_window(scope, handle, top);
        self.child_window_proxy_records
            .set_browsing_context_parent_top(scope, handle, parent, top);
        let named_indices = self.child_browsing_context_child_frame_named_indices(handle);
        install_live_cross_origin_child_window_surface(
            scope,
            proxy,
            handle,
            parent,
            top,
            proxy,
            child_frame_count,
            &named_indices,
        );
        self.child_window_proxy_records
            .set_cross_origin_proxy(scope, handle, proxy);
        self.child_window_proxy_records
            .cross_origin_proxy(scope, handle)
    }

    pub(crate) fn ensure_top_exposed_cross_origin_window_proxy<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        if let Some(proxy) = self.child_window_proxy_records.live_window(scope, handle) {
            return Some(proxy);
        }
        self.child_browsing_context_cross_origin_window_proxy(scope, handle)
    }

    pub(crate) fn child_browsing_context_window_wrapper<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        let (wrapper, ready_work) =
            self.child_browsing_context_window_wrapper_with_ready_work(scope, handle);
        for work in ready_work {
            self.push_child_document_script_ready_input(work);
        }
        wrapper
    }

    pub(crate) fn child_browsing_context_window_wrapper_with_ready_work<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> (
        Option<v8::Local<'s, v8::Object>>,
        Vec<FrameDocumentClassicScriptSchedulerWork>,
    ) {
        let mut ready_work = self
            .refresh_child_browsing_context(scope, handle)
            .into_iter()
            .collect::<Vec<_>>();
        if self.child_window_proxy_records.has_live_window(handle) {
            if self.child_default_execution_context_id(handle).is_none()
                && let Err(error) = self.ensure_prebootstrapped_child_default_context(scope, handle)
            {
                tracing::warn!(
                    %error,
                    child_handle = handle.index(),
                    "failed to attach the stable child WindowProxy to its current LocalWindow"
                );
                return (None, ready_work);
            }
            let (_, document_ready_work) =
                self.child_browsing_context_document_wrapper_with_ready_work(scope, handle);
            ready_work.extend(document_ready_work);
            let Some(wrapper) = self.child_window_proxy_records.live_window(scope, handle) else {
                return (None, ready_work);
            };
            self.sync_child_browsing_context_window_parent_top_slots(scope, handle, wrapper);
            bind_materialized_child_window_indexed_db_factory(scope, wrapper, handle);
            return (Some(wrapper), ready_work);
        }
        if self
            .child_window_proxy_records
            .has_cross_origin_proxy(handle)
            && !self.child_browsing_context_is_same_origin_with_top(handle)
        {
            return (
                self.child_window_proxy_records
                    .cross_origin_proxy(scope, handle),
                ready_work,
            );
        }
        if !self.child_browsing_contexts.contains_key(&handle) {
            return (None, ready_work);
        }

        if let Err(error) = self.ensure_prebootstrapped_child_default_context(scope, handle) {
            tracing::warn!(
                %error,
                child_handle = handle.index(),
                "failed to bootstrap child LocalWindow context"
            );
            return (None, ready_work);
        }
        let (_, document_ready_work) =
            self.child_browsing_context_document_wrapper_with_ready_work(scope, handle);
        ready_work.extend(document_ready_work);
        let Some(wrapper) = self.child_window_proxy_records.live_window(scope, handle) else {
            return (None, ready_work);
        };
        self.sync_child_browsing_context_window_parent_top_slots(scope, handle, wrapper);
        bind_materialized_child_window_indexed_db_factory(scope, wrapper, handle);
        (Some(wrapper), ready_work)
    }

    pub(crate) fn existing_child_browsing_context_window_wrapper<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        self.child_window_proxy_records.live_window(scope, handle)
    }

    pub(crate) fn child_browsing_context_top_window_for_current_realm<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        self.child_window_proxy_records.realm_top(scope, handle)
    }

    pub(in crate::native_bridge::context_host) fn child_browsing_context_parent_window<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
        top: v8::Local<'s, v8::Object>,
    ) -> v8::Local<'s, v8::Object> {
        if let Some(window) =
            self.child_browsing_context_popup_owner_window_for_realm(scope, handle)
        {
            return window;
        }
        self.child_browsing_context_parent_handle(handle)
            .and_then(|parent| self.existing_child_browsing_context_window_wrapper(scope, parent))
            .unwrap_or(top)
    }

    pub(in crate::native_bridge::context_host) fn sync_child_browsing_context_window_parent_top_slots<
        's,
    >(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
        window: v8::Local<'s, v8::Object>,
    ) {
        let global = scope.get_current_context().global(scope);
        let same_origin_with_top = self.child_browsing_context_is_same_origin_with_top(handle);
        let existing_parent =
            Self::child_window_non_cross_origin_object_slot(scope, window, "__moliWindowParent");
        let existing_top =
            Self::child_window_non_cross_origin_object_slot(scope, window, "__moliWindowTop");
        let stable_parent = self
            .child_window_proxy_records
            .browsing_context_parent(scope, handle);
        let stable_top = self
            .child_window_proxy_records
            .browsing_context_top(scope, handle);
        let root = stable_top
            .or(existing_top)
            .filter(|top| !is_cross_origin_window_proxy(scope, *top))
            .unwrap_or_else(|| self.child_browsing_context_root_window(scope, handle, global));
        let popup_owner = self.child_browsing_context_popup_owner_window_for_realm(scope, handle);
        let top = if let Some(window) = popup_owner {
            window
        } else if same_origin_with_top {
            root
        } else {
            self.cross_origin_window_endpoint_projection_for_child(
                scope,
                handle,
                PendingWindowMessageEndpoint::TopWindow,
            )
            .unwrap_or(window)
        };
        let parent = if let Some(window) = popup_owner {
            window
        } else if same_origin_with_top {
            stable_parent
                .or(existing_parent)
                .unwrap_or_else(|| self.child_browsing_context_parent_window(scope, handle, top))
        } else {
            self.child_browsing_context_parent_window(scope, handle, top)
        };
        set_private_value(scope, window, "__moliWindowParent", parent.into());
        set_private_value(scope, window, "__moliWindowTop", top.into());
    }

    pub(in crate::native_bridge::context_host) fn child_window_object_slot<'s>(
        scope: &mut v8::PinScope<'s, '_>,
        window: v8::Local<'s, v8::Object>,
        name: &str,
    ) -> Option<v8::Local<'s, v8::Object>> {
        if name.starts_with("__moliWindow") {
            return get_private_value(scope, window, name)
                .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok());
        }
        let key = v8_string(scope, name)?;
        window
            .get(scope, key.into())
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
    }

    pub(in crate::native_bridge::context_host) fn child_window_non_cross_origin_object_slot<'s>(
        scope: &mut v8::PinScope<'s, '_>,
        window: v8::Local<'s, v8::Object>,
        name: &str,
    ) -> Option<v8::Local<'s, v8::Object>> {
        let object = Self::child_window_object_slot(scope, window, name)?;
        (!is_cross_origin_window_proxy(scope, object)).then_some(object)
    }

    pub(in crate::native_bridge::context_host) fn child_browsing_context_parent_top_for_realm_global<
        's,
    >(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
        global: v8::Local<'s, v8::Object>,
    ) -> (v8::Local<'s, v8::Object>, v8::Local<'s, v8::Object>) {
        let Some(window) = self.existing_child_browsing_context_window_wrapper(scope, handle)
        else {
            let top = self
                .child_window_proxy_records
                .browsing_context_top(scope, handle)
                .unwrap_or_else(|| self.child_browsing_context_root_window(scope, handle, global));
            let parent = self
                .child_window_proxy_records
                .browsing_context_parent(scope, handle)
                .unwrap_or_else(|| self.child_browsing_context_parent_window(scope, handle, top));
            return (parent, top);
        };

        if let Some(popup_owner) =
            self.child_browsing_context_popup_owner_window_for_realm(scope, handle)
        {
            return (popup_owner, popup_owner);
        }

        if self.child_browsing_context_is_same_origin_with_top(handle) {
            let top = self
                .child_window_proxy_records
                .browsing_context_top(scope, handle)
                .or_else(|| {
                    Self::child_window_non_cross_origin_object_slot(
                        scope,
                        window,
                        "__moliWindowTop",
                    )
                })
                .unwrap_or_else(|| self.child_browsing_context_root_window(scope, handle, global));
            let parent = self
                .child_window_proxy_records
                .browsing_context_parent(scope, handle)
                .or_else(|| {
                    Self::child_window_non_cross_origin_object_slot(
                        scope,
                        window,
                        "__moliWindowParent",
                    )
                })
                .unwrap_or_else(|| self.child_browsing_context_parent_window(scope, handle, top));
            return (parent, top);
        }

        let existing_top = Self::child_window_object_slot(scope, window, "__moliWindowTop");
        let top = existing_top
            .filter(|top| is_cross_origin_window_proxy(scope, *top))
            .or_else(|| {
                self.cross_origin_window_endpoint_projection_for_child(
                    scope,
                    handle,
                    PendingWindowMessageEndpoint::TopWindow,
                )
            })
            .unwrap_or(global);
        let parent = self.child_browsing_context_parent_window(scope, handle, top);
        (parent, top)
    }

    pub(in crate::native_bridge::context_host) fn child_browsing_context_root_window<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
        fallback: v8::Local<'s, v8::Object>,
    ) -> v8::Local<'s, v8::Object> {
        if let Some(window) =
            self.child_browsing_context_popup_owner_window_for_realm(scope, handle)
        {
            return window;
        }
        if let Some(parent_handle) = self.child_browsing_context_parent_handle(handle)
            && let Some(parent_top) = self
                .child_window_proxy_records
                .browsing_context_top(scope, parent_handle)
        {
            return parent_top;
        }
        let top_scope = super::super::OwnerDispatchScope::Top;
        if let Some(top_owner) = self.current_window_execution_context_owner(top_scope)
            && let Some((_, top_context)) =
                self.window_execution_context(scope, top_owner, top_scope)
        {
            return top_context.global(scope);
        }
        fallback
    }

    fn child_browsing_context_popup_owner_window_for_realm<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Object>> {
        let popup_id = self.child_browsing_context_popup_owner_id(handle)?;
        if self.child_window_can_access_lightweight_popup(handle, popup_id) {
            return self.lightweight_popup_window(scope, popup_id);
        }
        self.cross_origin_window_endpoint_projection_for_child(
            scope,
            handle,
            PendingWindowMessageEndpoint::LightweightPopup(popup_id),
        )
    }

    fn cross_origin_window_endpoint_projection_for_child<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        accessing_handle: DomHandle,
        endpoint: PendingWindowMessageEndpoint,
    ) -> Option<v8::Local<'s, v8::Object>> {
        if let Some(projection) = self
            .child_window_proxy_records
            .cross_origin_endpoint_projection(scope, accessing_handle, endpoint)
        {
            return Some(projection);
        }
        match endpoint {
            PendingWindowMessageEndpoint::TopWindow => {
                let projection = build_cross_origin_top_window_proxy(scope);
                self.child_window_proxy_records
                    .set_cross_origin_endpoint_projection(
                        scope,
                        accessing_handle,
                        endpoint,
                        projection,
                    );
                let storage = cross_origin_proxy_storage_object(scope, projection);
                set_cross_origin_object_slot(scope, storage, "opener", v8::null(scope).into());
                Some(projection)
            }
            PendingWindowMessageEndpoint::ChildWindow(handle) => {
                self.child_browsing_context_cross_origin_window_proxy(scope, handle)
            }
            PendingWindowMessageEndpoint::LightweightPopup(popup_id) => {
                let projection = build_cross_origin_popup_window_proxy(scope, popup_id);
                self.child_window_proxy_records
                    .set_cross_origin_endpoint_projection(
                        scope,
                        accessing_handle,
                        endpoint,
                        projection,
                    );
                let opener = if let Some(opener_endpoint) =
                    self.lightweight_popup_opener_endpoint(popup_id)
                    && opener_endpoint != endpoint
                {
                    self.cross_origin_window_endpoint_projection_for_child(
                        scope,
                        accessing_handle,
                        opener_endpoint,
                    )
                    .map(v8::Local::<v8::Value>::from)
                    .unwrap_or_else(|| v8::null(scope).into())
                } else {
                    v8::null(scope).into()
                };
                let storage = cross_origin_proxy_storage_object(scope, projection);
                set_cross_origin_object_slot(scope, storage, "opener", opener);
                Some(projection)
            }
        }
    }
}

impl JsContextHost {
    pub(crate) fn child_performance_navigation_type(&self, handle: DomHandle) -> String {
        self.child_browsing_contexts
            .get(&handle)
            .map(|entry| entry.performance_navigation_type())
            .unwrap_or("navigate")
            .to_owned()
    }

    pub(crate) fn child_performance_time_origin(&self, handle: DomHandle) -> moli_time::PerformanceTimeOrigin {
        self.child_browsing_contexts
            .get(&handle)
            .map(|entry| entry.performance_time_origin().native_origin())
            .unwrap_or_else(|| self.page_script_environment().map(|environment| environment.page_clock().performance_time_origin()).unwrap_or_else(moli_time::PerformanceTimeOrigin::now))
    }
}
