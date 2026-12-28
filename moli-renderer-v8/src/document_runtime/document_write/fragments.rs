impl DocumentRuntime {
    pub(crate) fn start_root_document_parser_stream(&mut self) {
        debug_assert!(
            self.root_document_parser.is_none(),
            "opening a root document must discard the previous parser stream first"
        );
        let parser = DocumentParserSession::start_open_live_document(
            self.document_url().clone(),
            self.document_handle(),
            self.document_scripting_enabled(),
        );
        self.root_document_parser = Some(parser);
    }

    pub(crate) fn close_root_document_parser_stream(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
    ) -> bool {
        if self.root_document_parser.is_none() {
            return false;
        }
        if self
            .root_document_parser
            .as_ref()
            .is_some_and(|parser| parser.lifetime() != DocumentParserLifetime::Closing)
        {
            let closed = self.document.close_live_document_stream();
            debug_assert!(
                closed,
                "a live root parser must own an open document stream"
            );
            self.root_document_parser
                .as_mut()
                .expect("root document parser existence was checked")
                .request_close();
        }
        let _ = self.finish_root_document_parser_stream_if_ready(scope, host_ptr);
        true
    }

    fn finish_root_document_parser_stream_if_ready(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
    ) -> bool {
        if self
            .root_document_parser
            .as_ref()
            .is_none_or(|parser| parser.lifetime() != DocumentParserLifetime::Closing)
            || self.has_pending_document_write_parser_blocking_work()
            || self
                .root_document_parser
                .as_ref()
                .is_some_and(|parser| !parser.input_is_empty())
        {
            return false;
        }
        let parser = self
            .root_document_parser
            .as_mut()
            .expect("closing root parser existence was checked");
        // This is an actual attempt to end, not merely the earlier close/EOF
        // notification. If it overlaps a pump, suspension, or parser script,
        // retain that fact so the next owner boundary must explicitly admit
        // the delayed finish.
        parser.request_finish();
        let _ = parser.admit_delayed_finish_at_local_owner_boundary();
        if !parser.can_finish_now() {
            return false;
        }
        let Some(mut parser) = self.root_document_parser.take() else {
            return false;
        };
        let finish_signals = self.with_dom_host_parse_step(|runtime| {
            let mut mutation_owner = DocumentWriteParserMutationOwner {
                runtime,
                scope,
                host_ptr,
                target: DocumentWriteParserMutationTarget::LiveDocument,
            };
            parser.finish(&mut mutation_owner)
        });
        custom_elements::apply_parser_created_null_registry_associations(
            host_ptr,
            &finish_signals.parser_created_null_registry_elements,
        );
        self.accept_document_write_parser_modulepreloads(
            scope,
            host_ptr,
            finish_signals
                .discovery_signals
                .modulepreload_link_candidates,
        );
        let completed_stylesheet_clients = self
            .note_discovered_document_owned_blocking_stylesheet_inputs(
                finish_signals
                    .discovery_signals
                    .blocking_stylesheet_inputs
                    .iter(),
            );
        self.settle_stylesheet_link_clients_in_current_scope(
            scope,
            host_ptr,
            completed_stylesheet_clients,
        );
        unsafe { &mut *host_ptr }.resync_child_browsing_contexts(scope);
        self.run_pending_parser_post_step_runtime_work(scope, host_ptr);
        self.style_source_document_sync_pending = true;
        true
    }

    fn frameset_fragment_child_is_ignored(is_frameset_context: bool, child: &Node) -> bool {
        is_frameset_context && child.is_html_element_named("template")
    }

    fn inner_html_document_handle(&self, handle: DomHandle) -> Option<DomHandle> {
        if self.dom_host().node(handle).is_some_and(Node::is_document) {
            Some(handle)
        } else {
            self.dom_host()
                .node(handle)
                .and_then(Node::owner_document)
                .or_else(|| Some(self.dom_host().document_handle()))
        }
    }

    pub(crate) fn fragment_context_custom_element_registry_association(
        &self,
        host_ptr: *mut JsContextHost,
        context_handle: DomHandle,
    ) -> custom_elements::CustomElementRegistryAssociation {
        if self
            .dom_host()
            .node(context_handle)
            .is_some_and(|node| node.is_html_element_named("template"))
        {
            return custom_elements::CustomElementRegistryAssociation::Null;
        }
        unsafe { &*host_ptr }.effective_custom_element_registry_association(context_handle)
    }

    fn set_fragment_root_custom_element_registry_association(
        &mut self,
        host_ptr: *mut JsContextHost,
        root: DomHandle,
        association: custom_elements::CustomElementRegistryAssociation,
    ) {
        if self.dom_host().node(root).is_some_and(|node| {
            node.is_document() || node.is_document_fragment() || node.is_element()
        }) {
            let host = unsafe { &mut *host_ptr };
            if host.effective_custom_element_registry_association(root) != association {
                host.set_custom_element_registry_association(root, association);
            }
        }
    }

    fn build_fragment_from_html_with_context_mode(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        document_handle: DomHandle,
        context_handle: DomHandle,
        html: &str,
        scripts_already_started: bool,
        custom_element_upgrade_timing: HtmlFragmentCustomElementUpgradeTiming,
        context_mode: HtmlFragmentParserContextMode,
        scripting_enabled: bool,
        allow_declarative_shadow_roots: bool,
    ) -> Option<DomHandle> {
        #[cfg(feature = "devtools-protocol")]
        let first_node_index = self.dom_host().dom().len();
        let parser = HtmlParser::with_scripting_enabled(scripting_enabled);
        let context_node = self.dom_host().node(context_handle);
        let context_namespace = context_node
            .and_then(Node::namespace)
            .unwrap_or("http://www.w3.org/1999/xhtml")
            .to_owned();
        let mut context_local_name = context_node
            .and_then(Node::local_name)
            .unwrap_or("body")
            .to_owned();
        if context_mode == HtmlFragmentParserContextMode::RangeCreateContextualFragment
            && context_namespace == "http://www.w3.org/1999/xhtml"
            && context_local_name.eq_ignore_ascii_case("html")
        {
            context_local_name = "body".to_owned();
        }
        let is_frameset_context = context_namespace == "http://www.w3.org/1999/xhtml"
            && context_local_name.eq_ignore_ascii_case("frameset");
        let registry_association =
            self.fragment_context_custom_element_registry_association(host_ptr, context_handle);
        let fragment = self.create_document_fragment_for_document(document_handle);
        let finish_signals = self.with_dom_host_parse_step(|runtime| {
            let mut mutation_owner = DocumentWriteParserMutationOwner {
                runtime,
                scope,
                host_ptr,
                target: DocumentWriteParserMutationTarget::DetachedFragment,
            };
            parser.parse_fragment_into_live_dom(
                mutation_owner.runtime.document_url().clone(),
                fragment,
                document_handle,
                context_handle,
                &context_namespace,
                &context_local_name,
                html,
                &mut mutation_owner,
                allow_declarative_shadow_roots,
            )
        });
        let synthetic_html_root = self.dom_host().child_handles(fragment).find(|child| {
            self.dom_host()
                .node(*child)
                .is_some_and(|node| node.is_html_element_named("html"))
        });
        let source_root = synthetic_html_root.unwrap_or(fragment);
        let source_children = self
            .dom_host()
            .child_handles(source_root)
            .collect::<Vec<_>>();
        let mut fragment_roots = Vec::with_capacity(source_children.len());
        for child in source_children {
            if self.dom_host().node(child).is_some_and(|node| {
                Self::frameset_fragment_child_is_ignored(is_frameset_context, node)
            }) {
                let _ = self.dom_host_mut().remove_child(source_root, child);
                continue;
            }
            if source_root != fragment
                && !self
                    .dom_host_mut()
                    .append_child_without_mutation_effects(fragment, child)
            {
                return None;
            }
            self.set_fragment_root_custom_element_registry_association(
                host_ptr,
                child,
                registry_association,
            );
            self.dom_host_mut()
                .set_subtree_script_already_started(child, scripts_already_started);
            fragment_roots.push(child);
        }
        if source_root != fragment {
            let _ = self.dom_host_mut().remove_child(fragment, source_root);
        }
        custom_elements::apply_parser_created_null_registry_associations(
            host_ptr,
            &finish_signals.parser_created_null_registry_elements,
        );
        if custom_element_upgrade_timing
            == HtmlFragmentCustomElementUpgradeTiming::InReturnedFragment
        {
            let upgraded =
                custom_elements::with_custom_element_reaction_scope(scope, host_ptr, |scope| {
                    for root in fragment_roots {
                        if !custom_elements::upgrade_subtree_if_defined(scope, host_ptr, root) {
                            return false;
                        }
                    }
                    true
                });
            if !upgraded {
                return None;
            }
        }
        #[cfg(feature = "devtools-protocol")]
        unsafe { &mut *host_ptr }.capture_node_creation_stack_traces_since(scope, first_node_index);
        Some(fragment)
    }

    pub(crate) fn build_range_contextual_fragment_from_html(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        document_handle: DomHandle,
        context_handle: DomHandle,
        html: &str,
    ) -> Option<DomHandle> {
        let scripting_enabled = unsafe { &*host_ptr }.document_scripting_enabled(document_handle);
        self.build_fragment_from_html_with_context_mode(
            scope,
            host_ptr,
            document_handle,
            context_handle,
            html,
            false,
            HtmlFragmentCustomElementUpgradeTiming::InReturnedFragment,
            HtmlFragmentParserContextMode::RangeCreateContextualFragment,
            scripting_enabled,
            false,
        )
    }

    pub(crate) fn build_fragment_from_html(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        document_handle: DomHandle,
        context_handle: DomHandle,
        html: &str,
        scripts_already_started: bool,
        custom_element_upgrade_timing: HtmlFragmentCustomElementUpgradeTiming,
    ) -> Option<DomHandle> {
        let scripting_enabled = unsafe { &*host_ptr }.document_scripting_enabled(document_handle);
        self.build_fragment_from_html_with_context_mode(
            scope,
            host_ptr,
            document_handle,
            context_handle,
            html,
            scripts_already_started,
            custom_element_upgrade_timing,
            HtmlFragmentParserContextMode::Standard,
            scripting_enabled,
            false,
        )
    }

    pub(crate) fn build_unsafe_fragment_from_html(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        document_handle: DomHandle,
        context_handle: DomHandle,
        html: &str,
        custom_element_upgrade_timing: HtmlFragmentCustomElementUpgradeTiming,
    ) -> Option<DomHandle> {
        let scripting_enabled = unsafe { &*host_ptr }.document_scripting_enabled(document_handle);
        self.build_fragment_from_html_with_context_mode(
            scope,
            host_ptr,
            document_handle,
            context_handle,
            html,
            true,
            custom_element_upgrade_timing,
            HtmlFragmentParserContextMode::Standard,
            scripting_enabled,
            true,
        )
    }

    fn is_template_contents_fragment(&self, handle: DomHandle) -> bool {
        self.dom_host()
            .node(handle)
            .is_some_and(Node::is_document_fragment)
            && self.dom_host().nodes().iter().any(|node| {
                node.as_element()
                    .and_then(|element| element.template_contents())
                    == Some(handle)
            })
    }

    fn upgrade_inserted_html_fragment_custom_elements(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        insertion_parent: DomHandle,
        roots: &[DomHandle],
    ) -> bool {
        if roots.is_empty()
            || self.is_template_contents_fragment(insertion_parent)
            || unsafe { &*host_ptr }.custom_elements_subtree_lifecycle_quiescent()
        {
            return true;
        }
        for &root in roots {
            custom_elements::enqueue_upgrade_reactions_for_subtree(scope, host_ptr, root);
        }
        true
    }

    pub(crate) fn set_inner_html(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        html: &str,
    ) -> bool {
        let context = handle;
        let target = self
            .dom_host()
            .node(handle)
            .and_then(Node::as_element)
            .and_then(|element| element.template_contents())
            .unwrap_or(handle);
        let Some(document_handle) = self.inner_html_document_handle(target) else {
            return false;
        };
        let existing_children = self
            .dom_host()
            .node(target)
            .map(|node| node.child_ids(self.dom_host().dom()).collect::<Vec<_>>())
            .unwrap_or_default();
        let empty_html_context_creates_document_wrappers = self
            .dom_host()
            .node(context)
            .is_some_and(|node| node.is_html_element_named("html"));
        if html.is_empty()
            && existing_children.is_empty()
            && !empty_html_context_creates_document_wrappers
        {
            return false;
        }
        let Some(fragment) = self.build_fragment_from_html(
            scope,
            host_ptr,
            document_handle,
            context,
            html,
            true,
            HtmlFragmentCustomElementUpgradeTiming::AfterInsertion,
        ) else {
            return false;
        };
        let added_children = self.dom_host().child_handles(fragment).collect::<Vec<_>>();
        let records_enabled = self.dom_host().mutation_records_enabled();
        let removes_existing_children = !existing_children.is_empty();
        for &child in &existing_children {
            let _ = self
                .remove_child_appending_to_current_reaction_queue(scope, host_ptr, target, child);
        }
        let changed = self.append_html_fragment_child_appending_to_current_reaction_queue(
            scope, host_ptr, target, fragment,
        ) || removes_existing_children;
        if changed
            && !self.upgrade_inserted_html_fragment_custom_elements(
                scope,
                host_ptr,
                target,
                &added_children,
            )
        {
            return false;
        }
        if changed && records_enabled {
            crate::observer_runtime::coalesce_child_list_replacement_records(
                host_ptr,
                target,
                &added_children,
                &existing_children,
                None,
                None,
            );
        }
        changed
    }

    /// 用解析出的片段替换 `handle` 的内容；给出 `sanitizer` 时先清洗片段，对应 `setHTML()`。
    pub(crate) fn set_html_unsafe(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        html: &str,
        sanitizer: Option<&crate::html_sanitizer::HtmlSanitizer>,
    ) -> bool {
        let context = handle;
        let target = self
            .dom_host()
            .node(handle)
            .and_then(Node::as_element)
            .and_then(|element| element.template_contents())
            .unwrap_or(handle);
        let Some(document_handle) = self.inner_html_document_handle(target) else {
            return false;
        };
        let Some(fragment) = self.build_unsafe_fragment_from_html(
            scope,
            host_ptr,
            document_handle,
            context,
            html,
            HtmlFragmentCustomElementUpgradeTiming::AfterInsertion,
        ) else {
            return false;
        };
        if let Some(sanitizer) = sanitizer {
            sanitizer.sanitize_children(self.dom_host_mut(), fragment);
        }
        let added_children = self.dom_host().child_handles(fragment).collect::<Vec<_>>();
        let existing_children = self
            .dom_host()
            .node(target)
            .map(|node| node.child_ids(self.dom_host().dom()).collect::<Vec<_>>())
            .unwrap_or_default();
        for child in existing_children {
            let _ = self
                .remove_child_appending_to_current_reaction_queue(scope, host_ptr, target, child);
        }
        let changed = self.append_html_fragment_child_appending_to_current_reaction_queue(
            scope, host_ptr, target, fragment,
        );
        if changed
            && !self.upgrade_inserted_html_fragment_custom_elements(
                scope,
                host_ptr,
                target,
                &added_children,
            )
        {
            return false;
        }
        changed
    }

    pub(crate) fn set_outer_html(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        handle: DomHandle,
        html: &str,
    ) -> bool {
        let Some(parent) = self.dom_host().node(handle).and_then(Node::parent_node) else {
            return false;
        };
        let Some(document_handle) = self.inner_html_document_handle(handle) else {
            return false;
        };
        let previous_sibling = self.dom_host().node(handle).and_then(Node::prev_sibling);
        let next_sibling = self.dom_host().node(handle).and_then(Node::next_sibling);
        let records_enabled = self.dom_host().mutation_records_enabled();
        let removed =
            self.remove_child_appending_to_current_reaction_queue(scope, host_ptr, parent, handle);
        if !removed {
            return false;
        }
        if html.is_empty() {
            return true;
        }
        let Some(fragment) = self.build_fragment_from_html(
            scope,
            host_ptr,
            document_handle,
            parent,
            html,
            true,
            HtmlFragmentCustomElementUpgradeTiming::AfterInsertion,
        ) else {
            return false;
        };
        let added_children = self.dom_host().child_handles(fragment).collect::<Vec<_>>();
        let changed = self.insert_html_fragment_child_appending_to_current_reaction_queue(
            scope,
            host_ptr,
            parent,
            fragment,
            next_sibling,
        );
        if changed
            && !self.upgrade_inserted_html_fragment_custom_elements(
                scope,
                host_ptr,
                parent,
                &added_children,
            )
        {
            return false;
        }
        if changed && records_enabled {
            crate::observer_runtime::coalesce_child_list_replacement_records(
                host_ptr,
                parent,
                &added_children,
                std::slice::from_ref(&handle),
                previous_sibling,
                next_sibling,
            );
        }
        changed
    }

    pub(crate) fn insert_adjacent_html(
        &mut self,
        scope: &mut v8::PinScope<'_, '_>,
        host_ptr: *mut JsContextHost,
        target: DomHandle,
        document_handle: DomHandle,
        context_handle: DomHandle,
        html: &str,
        insert: impl FnOnce(&mut Self, &mut v8::PinScope<'_, '_>, *mut JsContextHost, DomHandle) -> bool,
    ) -> bool {
        let Some(fragment) = self.build_fragment_from_html(
            scope,
            host_ptr,
            document_handle,
            context_handle,
            html,
            true,
            HtmlFragmentCustomElementUpgradeTiming::AfterInsertion,
        ) else {
            return false;
        };
        let added_children = self.dom_host().child_handles(fragment).collect::<Vec<_>>();
        let _ = target;
        let changed = insert(self, scope, host_ptr, fragment);
        if changed
            && !self.upgrade_inserted_html_fragment_custom_elements(
                scope,
                host_ptr,
                context_handle,
                &added_children,
            )
        {
            return false;
        }
        changed
    }
}
