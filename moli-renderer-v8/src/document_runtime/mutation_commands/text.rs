impl DocumentRuntime {
    pub(crate) fn set_text_content(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        value: &str,
    ) -> bool {
        self.set_text_content_with_reaction_policy(
            scope,
            host_ptr,
            handle,
            value,
            TextContentReactionPolicy::DispatchNow,
        )
    }

    pub(crate) fn set_text_content_appending_to_current_reaction_queue(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        value: &str,
    ) -> bool {
        self.set_text_content_with_reaction_policy(
            scope,
            host_ptr,
            handle,
            value,
            TextContentReactionPolicy::AppendToCurrentQueue,
        )
    }

    fn set_text_content_with_reaction_policy(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        value: &str,
        reaction_policy: TextContentReactionPolicy,
    ) -> bool {
        let started = dom_binding_timing_started();
        #[cfg(feature = "devtools-protocol")]
        let mut break_after_character_data_change = false;
        #[cfg(feature = "devtools-protocol")]
        let mut prepublished_removals = Vec::new();
        #[cfg(feature = "devtools-protocol")]
        if unsafe { &*host_ptr }.has_dom_debugger_dom_breakpoints() {
            let node_type = self.dom_host.node(handle).map(Node::node_type);
            if node_type.is_some_and(|node_type| {
                matches!(
                    node_type,
                    NodeType::Text
                        | NodeType::CDataSection
                        | NodeType::ProcessingInstruction
                        | NodeType::Comment
                )
            }) {
                break_after_character_data_change =
                    self.dom_host.node(handle).and_then(Node::node_value) != Some(value);
            } else if node_type.is_some_and(|node_type| {
                matches!(node_type, NodeType::Element | NodeType::DocumentFragment)
            }) {
                let children = self.dom_host.child_handles(handle).collect::<Vec<_>>();
                for child in children {
                    prepublished_removals.extend(
                        self.break_on_dom_debugger_before_tree_removal(host_ptr, handle, child),
                    );
                }
                if !value.is_empty() {
                    #[cfg(feature = "devtools-protocol")]
                    unsafe { &mut *host_ptr }.break_on_dom_debugger_will_insert_dom_node(handle);
                }
            }
        }
        let disconnected_lifecycle_roots = self
            .dom_host
            .child_handles(handle)
            .filter(|child| {
                self.dom_host.is_connected(*child)
                    || custom_elements::is_shadow_including_rooted_in_document(
                        &self.dom_host,
                        *child,
                    )
            })
            .collect::<Vec<_>>();
        let effects = self.dom_host.set_text_content_effects(handle, value);
        #[cfg(feature = "devtools-protocol")]
        if break_after_character_data_change && effects.did_change() {
            #[cfg(feature = "devtools-protocol")]
            unsafe { &mut *host_ptr }.break_on_dom_debugger_character_data_modified(handle);
        }
        let changed = self.apply_runtime_mutation_effects_with_prepublished_removals(
            scope,
            host_ptr,
            effects,
            RuntimeMutationOptions::js_dom_api(),
            #[cfg(feature = "devtools-protocol")]
            prepublished_removals,
        );
        if changed {
            self.reset_non_dirty_textarea_selection_after_child_list_change(handle);
            for root in disconnected_lifecycle_roots {
                if self.dom_host.is_connected(root)
                    || custom_elements::is_shadow_including_rooted_in_document(&self.dom_host, root)
                {
                    continue;
                }
                unsafe { &mut *host_ptr }.mark_disconnected_shadow_roots_in_subtree(root);
                match reaction_policy {
                    TextContentReactionPolicy::DispatchNow => {
                        custom_elements::dispatch_disconnected_callbacks_for_subtree(
                            scope, host_ptr, root,
                        );
                    }
                    TextContentReactionPolicy::AppendToCurrentQueue => {
                        custom_elements::enqueue_disconnected_callbacks_for_subtree(
                            scope, host_ptr, root,
                        );
                    }
                }
                JsContextHost::drop_child_browsing_context_subtree_with_window_realm(
                    scope, host_ptr, root,
                );
            }
        }
        record_dom_binding_timing("dom.setTextContent", started);
        changed
    }

    pub(crate) fn queue_character_data_mutation_record(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        old_value: Option<String>,
    ) -> bool {
        let mut effects = DomMutationEffects::default();
        effects.queue_character_data_mutation(handle, old_value);
        self.apply_runtime_mutation_effects(
            scope,
            host_ptr,
            effects,
            RuntimeMutationOptions::js_dom_api(),
        )
    }

    fn reset_non_dirty_textarea_selection_after_child_list_change(&mut self, handle: DomHandle) {
        let should_reset = self
            .dom_host
            .node(handle)
            .and_then(Node::as_element)
            .is_some_and(|element| element.is_html_textarea() && !element.input_value_dirty());
        if should_reset {
            let _ = self.dom_host.set_selection_range(handle, 0, 0);
        }
    }

    pub(crate) fn split_text(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        offset: usize,
        original: &str,
    ) -> Option<DomHandle> {
        let original_units = utf16_units(original);
        let original_len = original_units.len();
        let (left, right) = utf16_split_units_lossy(&original_units, offset);
        let next_sibling = self.dom_host.node(handle).and_then(Node::next_sibling);
        let parent = self.dom_host.node(handle).and_then(Node::parent_node);

        let original_node_type = self.dom_host.node(handle).map(Node::node_type)?;
        let owner_document = self.dom_host.owner_document_handle(handle)?;
        let _ = self.set_text_content(scope, host_ptr, handle, &left);
        let new_text = match original_node_type {
            NodeType::CDataSection => {
                self.create_cdata_section_for_document(owner_document, &right)
            }
            _ => self.create_text_node_for_document(owner_document, &right),
        };
        if let Some(parent) = parent {
            let _ = self.insert_before(scope, host_ptr, parent, new_text, next_sibling);
            context_bootstrap::live_ranges_text_split(
                scope,
                host_ptr,
                handle,
                new_text,
                offset as u32,
            );
        } else {
            context_bootstrap::live_ranges_character_data_edit(
                scope,
                handle,
                offset as u32,
                original_len.saturating_sub(offset) as u32,
                0,
            );
        }
        Some(new_text)
    }

    pub(crate) fn normalize(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
    ) -> bool {
        #[cfg(not(feature = "devtools-protocol"))]
        let effects = self.dom_host.normalize_effects(handle);
        #[cfg(feature = "devtools-protocol")]
        let (effects, prepublished_removals) =
            if unsafe { &*host_ptr }.has_dom_debugger_dom_breakpoints() {
                self.normalize_effects_with_dom_debugger(host_ptr, handle)
            } else {
                (self.dom_host.normalize_effects(handle), Vec::new())
            };
        self.apply_runtime_mutation_effects_with_prepublished_removals(
            scope,
            host_ptr,
            effects,
            RuntimeMutationOptions::js_dom_api(),
            #[cfg(feature = "devtools-protocol")]
            prepublished_removals,
        )
    }

    #[cfg(feature = "devtools-protocol")]
    fn normalize_effects_with_dom_debugger(
        &mut self,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
    ) -> (
        DomMutationEffects,
        Vec<devtools_mutations::DevToolsDomPrepublishedRemoval>,
    ) {
        let mut containers = Vec::new();
        let mut stack = vec![handle];
        while let Some(container) = stack.pop() {
            let Some(node) = self.dom_host.node(container) else {
                continue;
            };
            if !node.can_have_children() {
                continue;
            }
            containers.push(container);
            stack.extend(
                self.dom_host
                    .child_handles_reversed(container)
                    .filter(|child| {
                        self.dom_host
                            .node(*child)
                            .is_some_and(Node::can_have_children)
                    }),
            );
        }

        let mut effects = DomMutationEffects::default();
        #[cfg(feature = "devtools-protocol")]
        let mut prepublished_removals = Vec::new();
        for container in containers.into_iter().rev() {
            let mut child = self.dom_host.node(container).and_then(Node::first_child);
            while let Some(child_handle) = child {
                let next = self
                    .dom_host
                    .node(child_handle)
                    .and_then(Node::next_sibling);
                if self.dom_host.node(child_handle).map(Node::node_type) != Some(NodeType::Text) {
                    child = next;
                    continue;
                }

                let current = self
                    .dom_host
                    .node(child_handle)
                    .and_then(Node::node_value)
                    .unwrap_or_default()
                    .to_owned();
                if current.is_empty() {
                    prepublished_removals.extend(self.break_on_dom_debugger_before_tree_removal(
                        host_ptr,
                        container,
                        child_handle,
                    ));
                    effects.merge(self.dom_host.remove_child_effects(container, child_handle));
                    child = next;
                    continue;
                }

                let mut adjacent = next;
                while let Some(sibling_handle) = adjacent {
                    if self.dom_host.node(sibling_handle).map(Node::node_type)
                        != Some(NodeType::Text)
                    {
                        break;
                    }
                    let sibling_value = self
                        .dom_host
                        .node(sibling_handle)
                        .and_then(Node::node_value)
                        .unwrap_or_default()
                        .to_owned();
                    if !sibling_value.is_empty() {
                        let mut merged = self
                            .dom_host
                            .node(child_handle)
                            .and_then(Node::node_value)
                            .unwrap_or_default()
                            .to_owned();
                        merged.push_str(&sibling_value);
                        let character_effects = self
                            .dom_host
                            .set_text_content_effects(child_handle, &merged);
                        if character_effects.did_change() {
                            unsafe { &mut *host_ptr }
                                .break_on_dom_debugger_character_data_modified(child_handle);
                        }
                        effects.merge(character_effects);
                    }
                    prepublished_removals.extend(self.break_on_dom_debugger_before_tree_removal(
                        host_ptr,
                        container,
                        sibling_handle,
                    ));
                    effects.merge(
                        self.dom_host
                            .remove_child_effects(container, sibling_handle),
                    );
                    adjacent = self
                        .dom_host
                        .node(child_handle)
                        .and_then(Node::next_sibling);
                }
                child = adjacent;
            }
        }
        (effects, prepublished_removals)
    }
}
