impl DocumentRuntime {
    pub(crate) fn set_attribute(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
        value: &str,
    ) -> bool {
        self.set_attribute_with_reaction_policy(
            scope,
            host_ptr,
            handle,
            name,
            value,
            AttributeChangedReactionPolicy::DispatchNow,
        )
    }

    pub(crate) fn set_attribute_appending_to_current_reaction_queue(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
        value: &str,
    ) -> bool {
        self.set_attribute_appending_with_match(scope, host_ptr, handle, name, value, false)
    }

    /// `match_content` 让反射写入仅匹配空命名空间，同时沿用原有资源、样式和自定义元素反应。
    /// `handle` 必须属于 `host_ptr`，返回属性值是否发生变更。
    pub(crate) fn set_attribute_appending_with_match(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
        value: &str,
        match_content: bool,
    ) -> bool {
        self.set_attribute_with_reaction_policy_and_options(
            scope,
            host_ptr,
            handle,
            name,
            value,
            AttributeChangedReactionPolicy::EnqueueInCurrentQueue,
            RuntimeMutationOptions::js_dom_api(),
            match_content,
        )
    }

    fn set_attribute_with_reaction_policy(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
        value: &str,
        reaction_policy: AttributeChangedReactionPolicy,
    ) -> bool {
        self.set_attribute_with_reaction_policy_and_options(
            scope,
            host_ptr,
            handle,
            name,
            value,
            reaction_policy,
            RuntimeMutationOptions::js_dom_api(),
            false,
        )
    }

    pub(crate) fn set_style_attribute_from_cssom_appending_to_current_reaction_queue(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        value: &str,
    ) -> bool {
        self.set_attribute_with_reaction_policy_and_options(
            scope,
            host_ptr,
            handle,
            "style",
            value,
            AttributeChangedReactionPolicy::EnqueueInCurrentQueue,
            RuntimeMutationOptions::js_dom_api().with_inline_style_csp_check(false),
            true,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn set_attribute_with_reaction_policy_and_options(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
        value: &str,
        reaction_policy: AttributeChangedReactionPolicy,
        mutation_options: RuntimeMutationOptions,
        match_content: bool,
    ) -> bool {
        if !match_content
            && let Some(namespace) = self.foreign_style_attribute_namespace(handle, name)
        {
            return self.set_attribute_ns_with_reaction_policy(
                scope, host_ptr, handle, Some(&namespace), None, name, name, value, reaction_policy,
            );
        }
        let started = dom_binding_timing_started();
        #[cfg(feature = "devtools-protocol")]
        #[cfg(feature = "devtools-protocol")]
        unsafe { &mut *host_ptr }.break_on_dom_debugger_will_modify_dom_attribute(handle);
        trace_resource_dom_mutation(
            &self.dom_host,
            "setAttribute",
            handle,
            Some(name),
            Some(value),
        );
        let style_impact = StyleAttributeImpact::for_attribute_name(name);
        let state = style_state_impact_for_attribute_mutation(&self.dom_host, handle, None, name);
        let old_style_state = self.retained_old_style_state_for_impact(host_ptr, handle, state);
        let derived_old_style_states = self.retained_derived_old_style_states_for_attribute_impact(
            host_ptr, handle, None, name, state,
        );
        let outcome = if match_content {
            self.dom_host.set_content_attribute_mutation_outcome(handle, name, value)
        } else {
            self.dom_host.set_attribute_mutation_outcome(handle, name, value)
        };
        let (effects, old_value) = outcome.into_parts();
        if style_impact.affects_layout_metric() && old_value.as_deref() != Some(value) {
            self.note_attribute_layout_activity(host_ptr, handle, name);
        }
        let changed =
            self.apply_runtime_mutation_effects(scope, host_ptr, effects, mutation_options);
        if changed {
            self.handle_details_attribute_change(
                scope,
                host_ptr,
                handle,
                None,
                name,
                old_value.as_deref(),
                Some(value),
                reaction_policy,
            );
            self.note_attribute_state_style_activity_if_needed(
                host_ptr,
                handle,
                state,
                old_style_state,
            );
            self.note_derived_element_state_style_activity(host_ptr, &derived_old_style_states);
            if name.eq_ignore_ascii_case("style") {
                unsafe { &mut *host_ptr }.clear_element_inline_style_declaration_state(handle);
            }
        }
        if should_dispatch_attribute_changed_for_set(changed, old_value.as_deref(), value) {
            self.apply_attribute_changed_reaction_policy(
                scope,
                host_ptr,
                handle,
                name,
                None,
                old_value.as_deref(),
                Some(value),
                reaction_policy,
            );
        }
        if changed {
            self.dispatch_custom_element_form_state_attribute_change(scope, host_ptr, handle, name);
        }
        if changed && name == "disabled" && self.dom_host.is_html_element_named(handle, "link") {
            let _ = self.dom_host.set_link_explicitly_enabled(handle, false);
        }
        if changed
            && !Self::apply_frame_owner_attribute_mutation_followup(
                scope, host_ptr, handle, name, false,
            )
        {
            return changed;
        }
        record_dom_binding_timing(
            attribute_operation_for_handle(&self.dom_host, "dom.setAttribute", handle, name),
            started,
        );
        changed
    }

    /// 识别普通属性操作命中的外来 style；使用真实命名空间进入 mutation/CSP 分派。
    fn foreign_style_attribute_namespace(&self, handle: DomHandle, name: &str) -> Option<String> {
        if name != "style" { return None; }
        let element = self.dom_host.node(handle).and_then(Node::as_element)?;
        let attribute = element.attributes().iter().find(|attribute| attribute.name_matches(name))?;
        (!attribute.namespace().is_empty()).then(|| attribute.namespace().to_owned())
    }

    /// Applies frame-owner element semantics after an accepted attribute mutation. Returns false
    /// only when a `srcdoc` navigate event canceled the navigation.
    fn apply_frame_owner_attribute_mutation_followup(
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
        removed: bool,
    ) -> bool {
        if !unsafe { &*host_ptr }.frame_owner_attribute_requires_child_refresh(handle, name) {
            return true;
        }
        let is_srcdoc = name.eq_ignore_ascii_case("srcdoc");
        if is_srcdoc
            && !removed
            && !Self::dispatch_child_srcdoc_navigation_event(scope, host_ptr, handle)
        {
            unsafe { &mut *host_ptr }.cancel_child_browsing_context_attribute_navigation(handle);
            return false;
        }
        let runtime = unsafe { &mut *host_ptr };
        let is_navigation_attribute =
            runtime.frame_owner_navigation_attribute_matches(handle, name);
        if is_srcdoc {
            runtime.clear_child_browsing_context_cached_snapshot_for_navigation(handle);
        }
        runtime.refresh_child_browsing_context_and_queue_ready_work(scope, handle);
        if is_srcdoc {
            runtime.sync_existing_child_browsing_context_window_state(scope, handle);
        } else if is_navigation_attribute
            && (removed
                || !runtime.child_browsing_context_attribute_bootstrap_requires_async_load(handle))
        {
            runtime.sync_existing_child_browsing_context_runtime_surface_from_seed(scope, handle);
        }
        true
    }

    fn dispatch_child_srcdoc_navigation_event(
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
    ) -> bool {
        let child_window = {
            unsafe { &mut *host_ptr }.existing_child_browsing_context_window_wrapper(scope, handle)
        };
        let Some(child_window) = child_window else {
            return true;
        };
        context_bootstrap::dispatch_srcdoc_navigation_navigate_event_for_window(scope, child_window)
    }

    pub(crate) fn remove_attribute(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
    ) -> bool {
        self.remove_attribute_with_reaction_policy(
            scope,
            host_ptr,
            handle,
            name,
            AttributeChangedReactionPolicy::DispatchNow,
        )
    }

    pub(crate) fn remove_attribute_appending_to_current_reaction_queue(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
    ) -> bool {
        self.remove_attribute_appending_with_match(scope, host_ptr, handle, name, false)
    }

    /// 根据 `match_content` 选择空命名空间或限定名，返回 `handle` 上的属性是否已删除。
    pub(crate) fn remove_attribute_appending_with_match(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
        match_content: bool,
    ) -> bool {
        self.remove_attribute_with_match(
            scope,
            host_ptr,
            handle,
            name,
            AttributeChangedReactionPolicy::EnqueueInCurrentQueue,
            match_content,
        )
    }

    fn remove_attribute_with_reaction_policy(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
        reaction_policy: AttributeChangedReactionPolicy,
    ) -> bool {
        self.remove_attribute_with_match(scope, host_ptr, handle, name, reaction_policy, false)
    }

    fn remove_attribute_with_match(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
        reaction_policy: AttributeChangedReactionPolicy,
        match_content: bool,
    ) -> bool {
        if !match_content
            && let Some(namespace) = self.foreign_style_attribute_namespace(handle, name)
        {
            return self.remove_attribute_ns_with_reaction_policy(
                scope, host_ptr, handle, Some(&namespace), name, reaction_policy,
            );
        }
        let started = dom_binding_timing_started();
        let present = if match_content {
            self.dom_host.has_attribute_ns(handle, None, name)
        } else {
            self.dom_host.node(handle).and_then(Node::as_element).is_some_and(|element| element.has_attribute(name))
        };
        if present {
            #[cfg(feature = "devtools-protocol")]
            #[cfg(feature = "devtools-protocol")]
            unsafe { &mut *host_ptr }.break_on_dom_debugger_will_modify_dom_attribute(handle);
        }
        let style_impact = StyleAttributeImpact::for_attribute_name(name);
        let state = style_state_impact_for_attribute_mutation(&self.dom_host, handle, None, name);
        let old_style_state = self.retained_old_style_state_for_impact(host_ptr, handle, state);
        let derived_old_style_states = self.retained_derived_old_style_states_for_attribute_impact(
            host_ptr, handle, None, name, state,
        );
        let outcome = if match_content {
            self.dom_host.remove_content_attribute_mutation_outcome(handle, name)
        } else {
            self.dom_host.remove_attribute_mutation_outcome(handle, name)
        };
        let (effects, old_value) = outcome.into_parts();
        if old_value.is_some() && style_impact.affects_layout_metric() {
            self.note_attribute_layout_activity(host_ptr, handle, name);
        }
        let changed = self.apply_runtime_mutation_effects(
            scope,
            host_ptr,
            effects,
            RuntimeMutationOptions::js_dom_api(),
        );
        if changed {
            self.handle_details_attribute_change(
                scope,
                host_ptr,
                handle,
                None,
                name,
                old_value.as_deref(),
                None,
                reaction_policy,
            );
            self.note_attribute_state_style_activity_if_needed(
                host_ptr,
                handle,
                state,
                old_style_state,
            );
            self.note_derived_element_state_style_activity(host_ptr, &derived_old_style_states);
            if name.eq_ignore_ascii_case("style") {
                let runtime = unsafe { &mut *host_ptr };
                runtime.clear_element_inline_style_base_url(handle);
                runtime.clear_element_inline_style_declaration_state(handle);
            }
        }
        if changed {
            self.apply_attribute_changed_reaction_policy(
                scope,
                host_ptr,
                handle,
                name,
                None,
                old_value.as_deref(),
                None,
                reaction_policy,
            );
        }
        if changed && name == "disabled" && self.dom_host.is_html_element_named(handle, "link") {
            let _ = self.dom_host.set_link_explicitly_enabled(handle, true);
        }
        if changed {
            self.dispatch_custom_element_form_state_attribute_change(scope, host_ptr, handle, name);
        }
        if changed
            && !Self::apply_frame_owner_attribute_mutation_followup(
                scope, host_ptr, handle, name, true,
            )
        {
            return changed;
        }
        record_dom_binding_timing("dom.removeAttribute", started);
        changed
    }

    fn dispatch_custom_element_form_state_attribute_change(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
    ) {
        if name.eq_ignore_ascii_case("form") {
            custom_elements::dispatch_form_association_callback_if_needed(scope, host_ptr, handle);
        }
        if name.eq_ignore_ascii_case("id") && self.dom_host.is_html_element_named(handle, "form") {
            custom_elements::dispatch_form_association_callbacks_for_all(scope, host_ptr);
        }
        if name.eq_ignore_ascii_case("disabled") {
            custom_elements::dispatch_form_disabled_callbacks_in_subtree(scope, host_ptr, handle);
        }
    }

    pub(crate) fn remove_attribute_ns_appending_to_current_reaction_queue(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        namespace: Option<&str>,
        local_name: &str,
    ) -> bool {
        self.remove_attribute_ns_with_reaction_policy(
            scope,
            host_ptr,
            handle,
            namespace,
            local_name,
            AttributeChangedReactionPolicy::EnqueueInCurrentQueue,
        )
    }

    fn remove_attribute_ns_with_reaction_policy(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        namespace: Option<&str>,
        local_name: &str,
        reaction_policy: AttributeChangedReactionPolicy,
    ) -> bool {
        let started = dom_binding_timing_started();
        if self
            .dom_host
            .node(handle)
            .and_then(Node::as_element)
            .is_some_and(|element| {
                element
                    .attribute_ns(namespace.unwrap_or_default(), local_name)
                    .is_some()
            })
        {
            #[cfg(feature = "devtools-protocol")]
            #[cfg(feature = "devtools-protocol")]
            unsafe { &mut *host_ptr }.break_on_dom_debugger_will_modify_dom_attribute(handle);
        }
        let style_impact = StyleAttributeImpact::for_attribute_name(local_name);
        let state = style_state_impact_for_attribute_mutation(
            &self.dom_host,
            handle,
            namespace,
            local_name,
        );
        let old_style_state = self.retained_old_style_state_for_impact(host_ptr, handle, state);
        let derived_old_style_states = self.retained_derived_old_style_states_for_attribute_impact(
            host_ptr, handle, namespace, local_name, state,
        );
        let (effects, old_value) = self
            .dom_host
            .remove_attribute_ns_mutation_outcome(handle, namespace, local_name)
            .into_parts();
        if old_value.is_some() && style_impact.affects_layout_metric() {
            self.note_attribute_layout_activity(host_ptr, handle, local_name);
        }
        let changed = self.apply_runtime_mutation_effects(
            scope,
            host_ptr,
            effects,
            RuntimeMutationOptions::js_dom_api(),
        );
        if changed {
            self.handle_details_attribute_change(
                scope,
                host_ptr,
                handle,
                namespace,
                local_name,
                old_value.as_deref(),
                None,
                reaction_policy,
            );
            self.note_attribute_state_style_activity_if_needed(
                host_ptr,
                handle,
                state,
                old_style_state,
            );
            self.note_derived_element_state_style_activity(host_ptr, &derived_old_style_states);
            if namespace.is_none() && local_name.eq_ignore_ascii_case("style") {
                let runtime = unsafe { &mut *host_ptr };
                runtime.clear_element_inline_style_base_url(handle);
                runtime.clear_element_inline_style_declaration_state(handle);
            }
        }
        if changed {
            self.apply_attribute_changed_reaction_policy(
                scope,
                host_ptr,
                handle,
                local_name,
                namespace,
                old_value.as_deref(),
                None,
                reaction_policy,
            );
        }
        if changed
            && namespace.is_none()
            && local_name == "disabled"
            && self.dom_host.is_html_element_named(handle, "link")
        {
            let _ = self.dom_host.set_link_explicitly_enabled(handle, true);
        }
        record_dom_binding_timing("dom.removeAttributeNS", started);
        changed
    }

    pub(crate) fn set_attribute_ns(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        namespace: Option<&str>,
        prefix: Option<&str>,
        local_name: &str,
        qualified_name: &str,
        value: &str,
    ) -> bool {
        self.set_attribute_ns_with_reaction_policy(
            scope,
            host_ptr,
            handle,
            namespace,
            prefix,
            local_name,
            qualified_name,
            value,
            AttributeChangedReactionPolicy::DispatchNow,
        )
    }

    pub(crate) fn set_attribute_ns_appending_to_current_reaction_queue(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        namespace: Option<&str>,
        prefix: Option<&str>,
        local_name: &str,
        qualified_name: &str,
        value: &str,
    ) -> bool {
        self.set_attribute_ns_with_reaction_policy(
            scope,
            host_ptr,
            handle,
            namespace,
            prefix,
            local_name,
            qualified_name,
            value,
            AttributeChangedReactionPolicy::EnqueueInCurrentQueue,
        )
    }

    fn set_attribute_ns_with_reaction_policy(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        namespace: Option<&str>,
        prefix: Option<&str>,
        local_name: &str,
        qualified_name: &str,
        value: &str,
        reaction_policy: AttributeChangedReactionPolicy,
    ) -> bool {
        let started = dom_binding_timing_started();
        #[cfg(feature = "devtools-protocol")]
        #[cfg(feature = "devtools-protocol")]
        unsafe { &mut *host_ptr }.break_on_dom_debugger_will_modify_dom_attribute(handle);
        trace_resource_dom_mutation(
            &self.dom_host,
            "setAttributeNS",
            handle,
            Some(qualified_name),
            Some(value),
        );
        let style_impact = StyleAttributeImpact::for_attribute_name(local_name);
        let state = style_state_impact_for_attribute_mutation(
            &self.dom_host,
            handle,
            namespace,
            local_name,
        );
        let old_style_state = self.retained_old_style_state_for_impact(host_ptr, handle, state);
        let derived_old_style_states = self.retained_derived_old_style_states_for_attribute_impact(
            host_ptr, handle, namespace, local_name, state,
        );
        let (effects, old_value) = self
            .dom_host
            .set_attribute_ns_mutation_outcome(handle, namespace, prefix, local_name, value)
            .into_parts();
        if style_impact.affects_layout_metric() && old_value.as_deref() != Some(value) {
            self.note_attribute_layout_activity(host_ptr, handle, local_name);
        }
        let changed = self.apply_runtime_mutation_effects(
            scope,
            host_ptr,
            effects,
            RuntimeMutationOptions::js_dom_api(),
        );
        if changed {
            self.handle_details_attribute_change(
                scope,
                host_ptr,
                handle,
                namespace,
                local_name,
                old_value.as_deref(),
                Some(value),
                reaction_policy,
            );
            self.note_attribute_state_style_activity_if_needed(
                host_ptr,
                handle,
                state,
                old_style_state,
            );
            self.note_derived_element_state_style_activity(host_ptr, &derived_old_style_states);
            if namespace.is_none() && local_name.eq_ignore_ascii_case("style") {
                unsafe { &mut *host_ptr }.clear_element_inline_style_declaration_state(handle);
            }
        }
        if should_dispatch_attribute_changed_for_set(changed, old_value.as_deref(), value) {
            self.apply_attribute_changed_reaction_policy(
                scope,
                host_ptr,
                handle,
                local_name,
                namespace,
                old_value.as_deref(),
                Some(value),
                reaction_policy,
            );
        }
        if changed
            && namespace.is_none()
            && local_name == "disabled"
            && self.dom_host.is_html_element_named(handle, "link")
        {
            let _ = self.dom_host.set_link_explicitly_enabled(handle, false);
        }
        record_dom_binding_timing(
            attribute_operation_for_handle(
                &self.dom_host,
                "dom.setAttributeNS",
                handle,
                local_name,
            ),
            started,
        );
        changed
    }

    pub(crate) fn set_parser_custom_element_token_attribute(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        attribute: &crate::dom::native::Attribute,
    ) -> bool {
        let namespace = (!attribute.namespace().is_empty()).then_some(attribute.namespace());
        if namespace.is_none() && attribute.prefix().is_none() {
            self.set_attribute_with_reaction_policy(
                scope,
                host_ptr,
                handle,
                attribute.local_name(),
                attribute.value(),
                AttributeChangedReactionPolicy::EnqueueInCurrentQueue,
            )
        } else {
            let qualified_name = attribute.name();
            self.set_attribute_ns_with_reaction_policy(
                scope,
                host_ptr,
                handle,
                namespace,
                attribute.prefix(),
                attribute.local_name(),
                &qualified_name,
                attribute.value(),
                AttributeChangedReactionPolicy::EnqueueInCurrentQueue,
            )
        }
    }

    pub(crate) fn set_boolean_attribute(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
        enabled: bool,
    ) -> bool {
        self.set_boolean_attribute_with_reaction_policy(
            scope,
            host_ptr,
            handle,
            name,
            enabled,
            AttributeChangedReactionPolicy::DispatchNow,
            false,
        )
    }

    pub(crate) fn set_boolean_attribute_appending_to_current_reaction_queue(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
        enabled: bool,
    ) -> bool {
        self.set_boolean_attribute_appending_with_match(scope, host_ptr, handle, name, enabled, false)
    }

    /// 布尔反射根据 `enabled` 添加或移除属性，`match_content` 限制为无命名空间；返回是否发生变更。
    pub(crate) fn set_boolean_attribute_appending_with_match(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
        enabled: bool,
        match_content: bool,
    ) -> bool {
        self.set_boolean_attribute_with_reaction_policy(
            scope,
            host_ptr,
            handle,
            name,
            enabled,
            AttributeChangedReactionPolicy::EnqueueInCurrentQueue,
            match_content,
        )
    }

    fn set_boolean_attribute_with_reaction_policy(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
        enabled: bool,
        reaction_policy: AttributeChangedReactionPolicy,
        match_content: bool,
    ) -> bool {
        if enabled {
            self.set_attribute_with_reaction_policy_and_options(
                scope,
                host_ptr,
                handle,
                name,
                "",
                reaction_policy,
                RuntimeMutationOptions::js_dom_api(),
                match_content,
            )
        } else {
            self.remove_attribute_with_match(
                scope,
                host_ptr,
                handle,
                name,
                reaction_policy,
                match_content,
            )
        }
    }

    fn note_attribute_state_style_activity_if_needed(
        &self,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        state: StyloElementState,
        old_style_state: Option<StyloElementState>,
    ) {
        if !state.is_empty() {
            unsafe { &mut *host_ptr }.note_element_state_style_activity_with_old_state(
                handle,
                state,
                old_style_state,
            );
        }
    }

    fn apply_attribute_changed_reaction_policy(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        name: &str,
        namespace: Option<&str>,
        old_value: Option<&str>,
        new_value: Option<&str>,
        policy: AttributeChangedReactionPolicy,
    ) {
        let retired_event_callback = self.sync_body_window_messageerror_content_attribute(
            handle,
            name,
            namespace,
            new_value.is_some(),
        );
        if let Some(callback_id) = retired_event_callback {
            unsafe { &mut *host_ptr }.release_event_callback(callback_id);
        }
        match policy {
            AttributeChangedReactionPolicy::DispatchNow => {
                custom_elements::dispatch_attribute_changed_callback(
                    scope, host_ptr, handle, name, namespace, old_value, new_value,
                );
            }
            AttributeChangedReactionPolicy::EnqueueInCurrentQueue => {
                custom_elements::enqueue_attribute_changed_callback(
                    scope, host_ptr, handle, name, namespace, old_value, new_value,
                );
            }
        }
    }

    fn retained_old_style_state_for_impact(
        &self,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        state: StyloElementState,
    ) -> Option<StyloElementState> {
        (!state.is_empty())
            .then(|| unsafe { &*host_ptr }.retained_current_element_state(handle))
            .flatten()
    }

    fn retained_derived_old_style_states_for_attribute_impact(
        &self,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        namespace: Option<&str>,
        name: &str,
        state: StyloElementState,
    ) -> Vec<(DomHandle, StyloElementState, Option<StyloElementState>)> {
        if namespace.is_some() || state.is_empty() {
            return Vec::new();
        }
        let normalized_name =
            style_engine::normalized_style_attribute_name(&self.dom_host, handle, name);
        self.derived_state_impacts_for_element_state(handle, &normalized_name, state)
            .into_iter()
            .map(|(derived_handle, derived_state)| {
                let old_state = self.retained_old_style_state_for_impact(
                    host_ptr,
                    derived_handle,
                    derived_state,
                );
                (derived_handle, derived_state, old_state)
            })
            .collect()
    }

    fn derived_state_impacts_for_element_state(
        &self,
        handle: DomHandle,
        attribute_name: &str,
        state: StyloElementState,
    ) -> Vec<(DomHandle, StyloElementState)> {
        let mut impacts = Vec::new();
        if state.intersects(StyloElementState::VALIDITY_STATES) {
            self.push_validity_container_impacts(handle, &mut impacts);
        }
        if attribute_name == "disabled"
            && state.intersects(StyloElementState::DISABLED | StyloElementState::ENABLED)
        {
            for descendant in self.disabled_state_descendant_impacts(handle) {
                push_state_impact(
                    &mut impacts,
                    descendant,
                    StyloElementState::DISABLED
                        | StyloElementState::ENABLED
                        | StyloElementState::VALIDITY_STATES,
                );
                self.push_validity_container_impacts(descendant, &mut impacts);
            }
        }
        impacts
    }

    fn push_validity_container_impacts(
        &self,
        handle: DomHandle,
        impacts: &mut Vec<(DomHandle, StyloElementState)>,
    ) {
        if let Some(form) = self.dom_host.form_control_owner(handle) {
            push_state_impact(impacts, form, StyloElementState::VALIDITY_STATES);
        }
        let mut current = self.dom_host.parent_node(handle);
        while let Some(parent) = current {
            if self.dom_host.is_html_element_named(parent, "form")
                || self.dom_host.is_html_element_named(parent, "fieldset")
            {
                push_state_impact(impacts, parent, StyloElementState::VALIDITY_STATES);
            }
            current = self.dom_host.parent_node(parent);
        }
    }

    fn disabled_state_descendant_impacts(&self, handle: DomHandle) -> Vec<DomHandle> {
        let Some(element) = self.dom_host.node(handle).and_then(Node::as_element) else {
            return Vec::new();
        };
        let include = match element.local_name() {
            "fieldset" => is_disableable_descendant_for_fieldset,
            "select" => is_disableable_descendant_for_select,
            "optgroup" => is_disableable_descendant_for_optgroup,
            _ => return Vec::new(),
        };
        let mut out = Vec::new();
        let mut stack = self
            .dom_host
            .child_handles_reversed(handle)
            .collect::<Vec<_>>();
        while let Some(candidate) = stack.pop() {
            if let Some(candidate_element) =
                self.dom_host.node(candidate).and_then(Node::as_element)
            {
                if include(candidate_element) {
                    out.push(candidate);
                }
                stack.extend(self.dom_host.child_handles_reversed(candidate));
            }
        }
        out
    }

    fn note_derived_element_state_style_activity(
        &self,
        host_ptr: *mut JsContextHost,
        derived_old_style_states: &[(DomHandle, StyloElementState, Option<StyloElementState>)],
    ) {
        let runtime = unsafe { &mut *host_ptr };
        for (handle, state, old_state) in derived_old_style_states {
            runtime.note_element_state_style_activity_with_old_state(*handle, *state, *old_state);
        }
    }

    pub(crate) fn set_input_value(&mut self, handle: DomHandle, value: &str) -> bool {
        self.dom_host.set_input_value(handle, value)
    }

    pub(crate) fn set_input_value_with_dirty(
        &mut self,
        handle: DomHandle,
        value: &str,
        dirty: bool,
    ) -> bool {
        self.dom_host
            .set_input_value_with_dirty(handle, value, dirty)
    }

    pub(crate) fn set_input_value_from_user_edit(
        &mut self,
        handle: DomHandle,
        value: &str,
    ) -> bool {
        self.dom_host.set_input_value_from_user_edit(handle, value)
    }

    pub(crate) fn set_autofilled(&mut self, handle: DomHandle, autofilled: bool) -> bool {
        self.dom_host.set_autofilled_state(handle, autofilled)
    }

    pub(crate) fn set_web_mcp_activity(
        &mut self,
        handle: DomHandle,
        form: bool,
        submit: bool,
    ) -> bool {
        self.dom_host.set_web_mcp_activity(handle, form, submit)
    }

    pub(crate) fn set_input_files(
        &mut self,
        handle: DomHandle,
        files: Vec<crate::dom::native::SelectedFile>,
    ) -> bool {
        self.dom_host.set_input_files(handle, files)
    }

    pub(crate) fn set_selection_range(&mut self, handle: DomHandle, start: u32, end: u32) -> bool {
        self.dom_host.set_selection_range(handle, start, end)
    }

    pub(crate) fn set_selection_range_with_direction(
        &mut self,
        handle: DomHandle,
        start: u32,
        end: u32,
        direction: &str,
    ) -> bool {
        self.dom_host
            .set_selection_range_with_direction(handle, start, end, direction)
    }

    pub(crate) fn set_selection_start(&mut self, handle: DomHandle, start: u32) -> bool {
        self.dom_host.set_selection_start(handle, start)
    }

    pub(crate) fn set_selection_end(&mut self, handle: DomHandle, end: u32) -> bool {
        self.dom_host.set_selection_end(handle, end)
    }

    pub(crate) fn set_selection_direction(&mut self, handle: DomHandle, direction: &str) -> bool {
        self.dom_host.set_selection_direction(handle, direction)
    }

    pub(crate) fn set_media_paused(&mut self, handle: DomHandle, paused: bool) -> bool {
        self.dom_host.set_media_paused(handle, paused)
    }

    pub(crate) fn set_media_volume(&mut self, handle: DomHandle, volume: f64) -> bool {
        self.dom_host.set_media_volume(handle, volume)
    }

    pub(crate) fn set_media_muted(&mut self, handle: DomHandle, muted: bool) -> bool {
        self.dom_host.set_media_muted(handle, muted)
    }

    pub(crate) fn set_media_seeking(&mut self, handle: DomHandle, seeking: bool) -> bool {
        self.dom_host.set_media_seeking(handle, seeking)
    }

    pub(crate) fn set_media_playback_rate(&mut self, handle: DomHandle, rate: f64) -> bool {
        self.dom_host.set_media_playback_rate(handle, rate)
    }

    pub(crate) fn set_media_current_time(&mut self, handle: DomHandle, current_time: f64) -> bool {
        self.dom_host.set_media_current_time(handle, current_time)
    }

    pub(crate) fn set_media_ready_state(&mut self, handle: DomHandle, ready_state: u32) -> bool {
        self.dom_host.set_media_ready_state(handle, ready_state)
    }

    pub(crate) fn set_media_network_state(
        &mut self,
        handle: DomHandle,
        network_state: u32,
    ) -> bool {
        self.dom_host.set_media_network_state(handle, network_state)
    }

    pub(crate) fn set_media_error_code(
        &mut self,
        handle: DomHandle,
        error_code: Option<u32>,
    ) -> bool {
        self.dom_host.set_media_error_code(handle, error_code)
    }

    pub(crate) fn set_checked_state_with_old_states(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        checked: bool,
        old_states: &[(DomHandle, StyloElementState)],
    ) -> bool {
        let _ = scope;
        let changed_handles = self
            .dom_host
            .set_checked_state_changed_handles(handle, checked);
        if !changed_handles.is_empty() {
            let runtime = unsafe { &mut *host_ptr };
            for changed_handle in &changed_handles {
                runtime.note_element_state_style_activity_with_old_state(
                    *changed_handle,
                    StyloElementState::CHECKED
                        | StyloElementState::INDETERMINATE
                        | StyloElementState::VALIDITY_STATES,
                    retained_old_state_for_handle(old_states, *changed_handle),
                );
            }
        }
        !changed_handles.is_empty()
    }

    pub(crate) fn set_checked_state_with_dirty_and_old_states(
        &mut self,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        checked: bool,
        dirty: bool,
        old_states: &[(DomHandle, StyloElementState)],
    ) -> bool {
        let changed_handles = self
            .dom_host
            .set_checked_state_with_dirty_changed_handles(handle, checked, dirty);
        if !changed_handles.is_empty() {
            let runtime = unsafe { &mut *host_ptr };
            for changed_handle in &changed_handles {
                runtime.note_element_state_style_activity_with_old_state(
                    *changed_handle,
                    StyloElementState::CHECKED
                        | StyloElementState::INDETERMINATE
                        | StyloElementState::VALIDITY_STATES,
                    retained_old_state_for_handle(old_states, *changed_handle),
                );
            }
        }
        !changed_handles.is_empty()
    }

    pub(crate) fn set_selected_state(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        selected: bool,
    ) -> bool {
        let _ = scope;
        let old_state = unsafe { &*host_ptr }.retained_current_element_state(handle);
        let changed = self.dom_host.set_selected_state(handle, selected);
        if changed {
            unsafe { &mut *host_ptr }.note_element_state_style_activity_with_old_state(
                handle,
                StyloElementState::CHECKED | StyloElementState::VALIDITY_STATES,
                old_state,
            );
        }
        changed
    }

    pub(crate) fn set_selected_state_with_dirty(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        selected: bool,
        dirty: bool,
    ) -> bool {
        let _ = scope;
        let old_state = unsafe { &*host_ptr }.retained_current_element_state(handle);
        let changed = self
            .dom_host
            .set_selected_state_with_dirty(handle, selected, dirty);
        if changed {
            unsafe { &mut *host_ptr }.note_element_state_style_activity_with_old_state(
                handle,
                StyloElementState::CHECKED | StyloElementState::VALIDITY_STATES,
                old_state,
            );
        }
        changed
    }

    pub(crate) fn set_indeterminate_state(
        &mut self,
        _scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        indeterminate: bool,
    ) -> bool {
        let old_state = unsafe { &*host_ptr }.retained_current_element_state(handle);
        let changed = self.dom_host.set_indeterminate_state(handle, indeterminate);
        if changed {
            unsafe { &mut *host_ptr }.note_element_state_style_activity_with_old_state(
                handle,
                StyloElementState::INDETERMINATE,
                old_state,
            );
        }
        changed
    }

    pub(crate) fn set_select_explicit_none(
        &mut self,
        _scope: &mut v8::PinScope<'_, '_>,
        _host_ptr: *mut JsContextHost,
        handle: DomHandle,
        explicit_none: bool,
    ) -> bool {
        self.dom_host
            .set_select_explicit_none_state(handle, explicit_none)
    }

    pub(crate) fn set_select_value(&mut self, handle: DomHandle, value: &str) -> bool {
        self.dom_host.set_select_value(handle, value)
    }

    pub(crate) fn set_script_async(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        is_async: bool,
    ) -> bool {
        let state_changed = self.dom_host.set_script_force_async(handle, is_async);
        let attribute_changed =
            self.set_boolean_attribute(scope, host_ptr, handle, "async", is_async);
        state_changed || attribute_changed
    }

    pub(super) fn apply_runtime_mutation_effects(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        effects: DomMutationEffects,
        options: RuntimeMutationOptions,
    ) -> bool {
        self.apply_runtime_mutation_effects_with_prepublished_removals(
            scope,
            host_ptr,
            effects,
            options,
            #[cfg(feature = "devtools-protocol")]
            Vec::new(),
        )
    }

    fn apply_runtime_mutation_effects_with_prepublished_removals(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        effects: DomMutationEffects,
        options: RuntimeMutationOptions,
        #[cfg(feature = "devtools-protocol")] _prepublished_removals: Vec<
            devtools_mutations::DevToolsDomPrepublishedRemoval,
        >,
    ) -> bool {
        let result = apply_runtime_mutation_effects_to_dom_host(
            &mut self.mutations,
            &self.document,
            self.script_lifecycle.scripts_mut(),
            &mut self.events,
            scope,
            host_ptr,
            &mut self.dom_host,
            effects,
            options,
        );
        #[cfg(feature = "devtools-protocol")]
        let mut result = result;
        #[cfg(feature = "devtools-protocol")]
        devtools_mutations::attach_prepublished_removals(
            &mut result.devtools_dom_mutations,
            _prepublished_removals,
        );
        finish_runtime_mutation_effects(self, scope, host_ptr, result)
    }
}
