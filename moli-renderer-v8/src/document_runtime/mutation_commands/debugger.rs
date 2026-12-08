struct DomDebuggerTreeInsertionEffects {
    effects: DomMutationEffects,
    prepublished_removals: Vec<devtools_mutations::DevToolsDomPrepublishedRemoval>,
}

impl DocumentRuntime {
    fn tree_insertion_effects_with_dom_debugger(
        &mut self,
        host_ptr: *mut JsContextHost,
        parent: DomHandle,
        child: DomHandle,
        insertion_roots: &[DomHandle],
        reference_child: Option<DomHandle>,
    ) -> Option<DomDebuggerTreeInsertionEffects> {
        let host = unsafe { &mut *host_ptr };
        if !host.has_dom_debugger_dom_breakpoints() {
            return None;
        }

        // Blink's API insertion algorithm removes every target from its old
        // parent before the single WillInsertDOMNode probe. Keep the low-level
        // tree commits on those same sides of the synchronous debugger pauses,
        // while retaining the existing combined-effects fast path when no DOM
        // breakpoint is installed.
        if insertion_roots.is_empty() {
            return Some(DomDebuggerTreeInsertionEffects {
                effects: self.insert_before_effects_in_structural_scope(
                    parent,
                    child,
                    reference_child,
                ),
                prepublished_removals: Vec::new(),
            });
        }

        let lifecycle_connected_before = insertion_roots
            .iter()
            .copied()
            .filter(|root| {
                self.dom_host.is_connected(*root)
                    || crate::custom_elements::is_shadow_including_rooted_in_document(
                        &self.dom_host,
                        *root,
                    )
            })
            .collect::<Vec<_>>();
        let mut effects = DomMutationEffects::default();
        let mut prepublished_removals = Vec::new();
        if !self.remove_tree_insertion_roots_with_dom_debugger(
            host_ptr,
            insertion_roots,
            &mut effects,
            &mut prepublished_removals,
        ) {
            return Some(DomDebuggerTreeInsertionEffects {
                effects,
                prepublished_removals,
            });
        }

        unsafe { &mut *host_ptr }.break_on_dom_debugger_will_insert_dom_node(parent);
        for &root in insertion_roots {
            let inserted =
                self.insert_before_effects_in_structural_scope(parent, root, reference_child);
            if !inserted.did_change() {
                return Some(DomDebuggerTreeInsertionEffects {
                    effects,
                    prepublished_removals,
                });
            }
            effects.merge(inserted);
        }

        self.finish_split_tree_insertion_effects(
            parent,
            child,
            insertion_roots,
            &lifecycle_connected_before,
            &mut effects,
        );
        Some(DomDebuggerTreeInsertionEffects {
            effects,
            prepublished_removals,
        })
    }

    fn remove_tree_insertion_roots_with_dom_debugger(
        &mut self,
        host_ptr: *mut JsContextHost,
        insertion_roots: &[DomHandle],
        effects: &mut DomMutationEffects,
        prepublished_removals: &mut Vec<devtools_mutations::DevToolsDomPrepublishedRemoval>,
    ) -> bool {
        for &root in insertion_roots {
            let Some(old_parent) = self.dom_host.parent_node(root) else {
                continue;
            };
            prepublished_removals
                .extend(unsafe { &mut *host_ptr }.break_on_dom_debugger_will_remove_dom_node(root));
            let removed = self.remove_child_effects_in_structural_scope(old_parent, root);
            if !removed.did_change() {
                return false;
            }
            effects.merge(removed);
        }
        true
    }

    fn finish_split_tree_insertion_effects(
        &self,
        parent: DomHandle,
        child: DomHandle,
        insertion_roots: &[DomHandle],
        lifecycle_connected_before: &[DomHandle],
        effects: &mut DomMutationEffects,
    ) {
        let intermediate_disconnections = insertion_roots
            .iter()
            .copied()
            .filter(|root| {
                !lifecycle_connected_before.contains(root)
                    || self.dom_host.is_connected(*root)
                    || crate::custom_elements::is_shadow_including_rooted_in_document(
                        &self.dom_host,
                        *root,
                    )
            })
            .collect::<Vec<_>>();
        effects.suppress_intermediate_disconnections(&intermediate_disconnections);

        if !self.dom_host.mutation_records_enabled()
            || !self
                .dom_host
                .node(child)
                .is_some_and(Node::is_document_fragment)
        {
            return;
        }
        effects.coalesce_child_list_removals(child, insertion_roots);
        let previous_sibling = insertion_roots
            .first()
            .and_then(|root| self.dom_host.node(*root).and_then(Node::prev_sibling));
        let next_sibling = insertion_roots
            .last()
            .and_then(|root| self.dom_host.node(*root).and_then(Node::next_sibling));
        effects.coalesce_child_list_additions(
            parent,
            insertion_roots,
            previous_sibling,
            next_sibling,
        );
    }

    fn break_on_dom_debugger_before_tree_removal(
        &self,
        host_ptr: *mut JsContextHost,
        parent: DomHandle,
        child: DomHandle,
    ) -> Vec<devtools_mutations::DevToolsDomPrepublishedRemoval> {
        if self.dom_host.parent_node(child) != Some(parent) {
            return Vec::new();
        }
        let host = unsafe { &mut *host_ptr };
        if host.has_dom_debugger_dom_breakpoints() {
            return host.break_on_dom_debugger_will_remove_dom_node(child);
        }
        Vec::new()
    }
}
