impl DomHost {
    pub fn attach_shadow_root(&mut self, host: DomHandle, mode: &str) -> Option<DomHandle> {
        self.attach_shadow_root_with_init(host, ShadowRootInit::new(mode))
    }

    pub fn attach_shadow_root_with_init(
        &mut self,
        host: DomHandle,
        init: ShadowRootInit,
    ) -> Option<DomHandle> {
        self.attach_shadow_root_with_init_internal(host, init, false)
    }

    pub(super) fn attach_declarative_shadow_root_with_init(
        &mut self,
        host: DomHandle,
        init: ShadowRootInit,
    ) -> Option<DomHandle> {
        self.attach_shadow_root_with_init_internal(host, init, true)
    }

    fn attach_shadow_root_with_init_internal(
        &mut self,
        host: DomHandle,
        init: ShadowRootInit,
        declarative: bool,
    ) -> Option<DomHandle> {
        let element = self.node(host).and_then(Node::as_element)?;
        if !can_host_shadow_root(element) {
            return None;
        }
        let existing_shadow_root = {
            self.shadow_roots_by_host
                .borrow()
                .get(&host)
                .map(|state| (state.handle, state.init.clone(), state.declarative))
        };
        if let Some((existing_root, existing_init, existing_declarative)) = existing_shadow_root {
            if !declarative && existing_declarative && existing_init.mode() == init.mode() {
                for child in self.dom.child_ids(existing_root).collect::<Vec<_>>() {
                    let _ = self.remove_child(existing_root, child);
                }
                if let Some(state) = self.shadow_roots_by_host.borrow_mut().get_mut(&host) {
                    state.declarative = false;
                }
                self.record_shadow_root_binding_mutation();
                return Some(existing_root);
            }
            return None;
        }
        let root = self.create_document_fragment();
        self.dom.set_document_fragment_host(root, host);
        let owner_document = self.node(host).and_then(Node::owner_document);
        let connected = self.is_connected(host);
        self.dom.register_stylesheet_candidate_tree_scope(root);
        self.dom
            .mark_subtree_tree_scope(root, owner_document, connected, false);
        self.shadow_roots_by_host.borrow_mut().insert(
            host,
            ShadowRootState {
                handle: root,
                init,
                declarative,
                available_to_element_internals: declarative,
            },
        );
        self.shadow_hosts_by_root.borrow_mut().insert(root, host);
        self.record_shadow_root_binding_mutation();
        if connected && let Some(document) = owner_document {
            self.record_document_tree_scope_mutation(document);
        }
        Some(root)
    }

    pub fn shadow_root_handle(&self, host: DomHandle) -> Option<DomHandle> {
        self.shadow_roots_by_host
            .borrow()
            .get(&host)
            .map(|state| state.handle)
    }

    pub(super) fn sync_shadow_tree_scopes_for_inserted_subtrees(
        &mut self,
        inserted_roots: &[DomHandle],
        shadow_hosts: &[DomHandle],
        departed_connected_document: Option<DomHandle>,
    ) -> Vec<DomStylesheetOwnerChange> {
        // `insertBefore` performs an implicit removal when its child already
        // has a parent. Preserve that pre-splice membership here so one update
        // invalidates both the old and new Document TreeScope universes.
        let mut membership_documents: HashSet<DomHandle> =
            departed_connected_document.into_iter().collect();
        let mut stylesheet_owners = Vec::new();
        for &root in inserted_roots {
            let Some(node) = self.node(root) else {
                continue;
            };
            if self.containing_shadow_root(root).is_some() {
                self.dom.mark_subtree_tree_scope(
                    root,
                    node.owner_document(),
                    node.flags().connected(),
                    false,
                );
            }
        }
        for &host in shadow_hosts {
            let Some(node) = self.node(host) else {
                continue;
            };
            let connected = node.flags().connected();
            let owner_document = node.owner_document();
            let touched = self.mark_shadow_tree_scope_for_host(
                host,
                owner_document,
                connected,
                &mut stylesheet_owners,
            );
            if touched
                && connected
                && let Some(document) = owner_document
            {
                membership_documents.insert(document);
            }
        }
        if !membership_documents.is_empty() {
            self.record_connected_shadow_roots_mutation();
            self.record_document_tree_scope_mutations(membership_documents);
        }
        stylesheet_owners
            .into_iter()
            .map(|owner| {
                DomStylesheetOwnerChange::tree_connection_changed(
                    owner,
                    self.is_connected(owner),
                    self.dom.stylesheet_candidate_tree_scope_for_node(owner),
                )
            })
            .collect()
    }

    pub(super) fn sync_shadow_tree_scopes_for_removed_subtree(
        &mut self,
        shadow_hosts: &[DomHandle],
        was_connected: bool,
    ) -> Vec<DomStylesheetOwnerChange> {
        let mut membership_documents = HashSet::new();
        let mut stylesheet_owners = Vec::new();
        for &host in shadow_hosts {
            let Some(node) = self.node(host) else {
                continue;
            };
            let owner_document = node.owner_document();
            let touched = self.mark_shadow_tree_scope_for_host(
                host,
                owner_document,
                node.flags().connected(),
                &mut stylesheet_owners,
            );
            if touched
                && was_connected
                && let Some(document) = owner_document
            {
                membership_documents.insert(document);
            }
        }
        if !membership_documents.is_empty() {
            self.record_connected_shadow_roots_mutation();
            self.record_document_tree_scope_mutations(membership_documents);
        }
        stylesheet_owners
            .into_iter()
            .map(|owner| {
                DomStylesheetOwnerChange::tree_connection_changed(
                    owner,
                    self.is_connected(owner),
                    self.dom.stylesheet_candidate_tree_scope_for_node(owner),
                )
            })
            .collect()
    }

    fn mark_shadow_tree_scope_for_host(
        &mut self,
        host: DomHandle,
        owner_document: Option<DomHandle>,
        connected: bool,
        stylesheet_owners: &mut Vec<DomHandle>,
    ) -> bool {
        let Some(shadow_root) = self.shadow_root_handle(host) else {
            return false;
        };
        for owner in self
            .dom
            .mark_subtree_tree_scope_collecting_stylesheet_owners(
                shadow_root,
                owner_document,
                connected,
                false,
            )
        {
            if !stylesheet_owners.contains(&owner) {
                stylesheet_owners.push(owner);
            }
        }
        let _ = self.mark_shadow_tree_scope_for_subtree(
            shadow_root,
            owner_document,
            connected,
            stylesheet_owners,
        );
        true
    }

    fn mark_shadow_tree_scope_for_subtree(
        &mut self,
        root: DomHandle,
        owner_document: Option<DomHandle>,
        connected: bool,
        stylesheet_owners: &mut Vec<DomHandle>,
    ) -> bool {
        let mut touched_shadow_root = false;
        let mut stack = vec![root];
        while let Some(handle) = stack.pop() {
            stack.extend(self.child_handles_reversed(handle));
            if let Some(shadow_root) = self.shadow_root_handle(handle) {
                for owner in self
                    .dom
                    .mark_subtree_tree_scope_collecting_stylesheet_owners(
                        shadow_root,
                        owner_document,
                        connected,
                        false,
                    )
                {
                    if !stylesheet_owners.contains(&owner) {
                        stylesheet_owners.push(owner);
                    }
                }
                touched_shadow_root = true;
                stack.push(shadow_root);
            }
        }
        touched_shadow_root
    }

    pub fn shadow_root_mode(&self, root: DomHandle) -> Option<String> {
        let host = self.shadow_hosts_by_root.borrow().get(&root).copied()?;
        self.shadow_roots_by_host
            .borrow()
            .get(&host)
            .map(|state| state.init.mode().to_owned())
    }

    pub fn shadow_root_delegates_focus(&self, root: DomHandle) -> Option<bool> {
        let host = self.shadow_hosts_by_root.borrow().get(&root).copied()?;
        self.shadow_roots_by_host
            .borrow()
            .get(&host)
            .map(|state| state.init.delegates_focus())
    }

    pub fn shadow_root_slot_assignment(&self, root: DomHandle) -> Option<String> {
        let host = self.shadow_hosts_by_root.borrow().get(&root).copied()?;
        self.shadow_roots_by_host
            .borrow()
            .get(&host)
            .map(|state| state.init.slot_assignment().to_owned())
    }

    pub fn shadow_root_clonable(&self, root: DomHandle) -> Option<bool> {
        let host = self.shadow_hosts_by_root.borrow().get(&root).copied()?;
        self.shadow_roots_by_host
            .borrow()
            .get(&host)
            .map(|state| state.init.clonable())
    }

    pub fn shadow_root_serializable(&self, root: DomHandle) -> Option<bool> {
        let host = self.shadow_hosts_by_root.borrow().get(&root).copied()?;
        self.shadow_roots_by_host
            .borrow()
            .get(&host)
            .map(|state| state.init.serializable())
    }

    pub fn shadow_root_reference_target(&self, root: DomHandle) -> Option<Option<String>> {
        let host = self.shadow_hosts_by_root.borrow().get(&root).copied()?;
        self.shadow_roots_by_host
            .borrow()
            .get(&host)
            .map(|state| state.init.reference_target().map(str::to_owned))
    }

    pub fn shadow_root_adopted_style_sheets(&self, root: DomHandle) -> Option<Option<String>> {
        let host = self.shadow_hosts_by_root.borrow().get(&root).copied()?;
        self.shadow_roots_by_host
            .borrow()
            .get(&host)
            .map(|state| state.init.adopted_style_sheets().map(str::to_owned))
    }

    pub fn shadow_root_uses_null_custom_element_registry(&self, root: DomHandle) -> Option<bool> {
        let host = self.shadow_hosts_by_root.borrow().get(&root).copied()?;
        self.shadow_roots_by_host
            .borrow()
            .get(&host)
            .map(|state| state.init.null_custom_element_registry())
    }

    pub fn shadow_root_is_declarative(&self, root: DomHandle) -> Option<bool> {
        let host = self.shadow_hosts_by_root.borrow().get(&root).copied()?;
        self.shadow_roots_by_host
            .borrow()
            .get(&host)
            .map(|state| state.declarative)
    }

    pub fn shadow_root_available_to_element_internals(&self, root: DomHandle) -> Option<bool> {
        let host = self.shadow_hosts_by_root.borrow().get(&root).copied()?;
        self.shadow_roots_by_host
            .borrow()
            .get(&host)
            .map(|state| state.available_to_element_internals)
    }

    pub fn set_shadow_root_available_to_element_internals(
        &mut self,
        root: DomHandle,
        available: bool,
    ) -> bool {
        let Some(host) = self.shadow_hosts_by_root.borrow().get(&root).copied() else {
            return false;
        };
        let changed = {
            let mut roots = self.shadow_roots_by_host.borrow_mut();
            let Some(state) = roots.get_mut(&host) else {
                return false;
            };
            if state.available_to_element_internals == available {
                return false;
            }
            state.available_to_element_internals = available;
            true
        };
        if changed {
            self.record_shadow_root_binding_mutation();
        }
        changed
    }

    pub fn reference_target_forwarded_handle(&self, host: DomHandle) -> Option<Option<DomHandle>> {
        let root = self.shadow_root_handle(host)?;
        let reference_target = self.shadow_root_reference_target(root)?;
        let Some(reference_target) = reference_target else {
            return Some(Some(host));
        };
        if reference_target.is_empty() {
            return Some(None);
        }
        Some(self.element_handle_by_id_in_subtree(root, &reference_target))
    }

    pub fn resolve_reference_target_chain(&self, handle: DomHandle) -> Option<DomHandle> {
        let mut current = Some(handle);
        for _ in 0..32 {
            let candidate = current?;
            match self.reference_target_forwarded_handle(candidate) {
                Some(Some(forwarded)) if forwarded != candidate => current = Some(forwarded),
                Some(Some(forwarded)) => return Some(forwarded),
                Some(None) => return None,
                None => return Some(candidate),
            }
        }
        None
    }

    pub fn set_shadow_root_reference_target(
        &mut self,
        root: DomHandle,
        reference_target: Option<String>,
    ) -> bool {
        let Some(host) = self.shadow_hosts_by_root.borrow().get(&root).copied() else {
            return false;
        };
        let changed = {
            let mut roots = self.shadow_roots_by_host.borrow_mut();
            let Some(state) = roots.get_mut(&host) else {
                return false;
            };
            if state.init.reference_target() == reference_target.as_deref() {
                return false;
            }
            state.init.set_reference_target(reference_target);
            true
        };
        if changed {
            // Reference-target forwarding changes live `labels` and form-control
            // resolution even though it is neither a tree nor an attribute
            // mutation. Keep it in the same query-version invalidation domain.
            self.record_mutation(MutationScope::QueryState);
        }
        changed
    }

    pub fn shadow_root_host(&self, root: DomHandle) -> Option<DomHandle> {
        self.shadow_hosts_by_root.borrow().get(&root).copied()
    }

    /// 查询宿主是否登记了任意 Shadow Root，包含脱离文档的根。
    #[doc(hidden)]
    pub fn has_shadow_roots(&self) -> bool {
        !self.shadow_hosts_by_root.borrow().is_empty()
    }

    pub fn is_shadow_root(&self, handle: DomHandle) -> bool {
        self.shadow_hosts_by_root.borrow().contains_key(&handle)
    }

    /// 返回全部登记了 Shadow Root 的宿主，含离树宿主，顺序不定。
    pub fn shadow_host_handles(&self) -> Vec<DomHandle> {
        self.shadow_roots_by_host.borrow().keys().copied().collect()
    }

    /// 返回继承所属文档注册表的声明式根句柄。结果不借用宿主，无需复制根初始化数据。
    pub fn declarative_shadow_roots_with_document_registry(&self) -> Vec<DomHandle> {
        self.shadow_roots_by_host
            .borrow()
            .values()
            .filter(|state| state.declarative && !state.init.null_custom_element_registry())
            .map(|state| state.handle)
            .collect()
    }

    pub fn snapshot_shadow_root_bindings(&self) -> Vec<ShadowRootBindingSnapshot> {
        self.shadow_roots_by_host
            .borrow()
            .iter()
            .map(|(&host, state)| ShadowRootBindingSnapshot {
                host,
                root: state.handle,
                init: state.init.clone(),
                declarative: state.declarative,
                available_to_element_internals: state.available_to_element_internals,
            })
            .collect()
    }

    pub fn snapshot_connected_shadow_root_bindings(&self) -> Vec<ConnectedShadowRootSnapshot> {
        let shadow_root_binding_version = self.shadow_root_binding_version.get();
        let connected_shadow_roots_version = self.connected_shadow_roots_version.get();
        if let Some(cache) = self.current_connected_shadow_roots_cache(
            shadow_root_binding_version,
            connected_shadow_roots_version,
        ) {
            return cache.bindings.clone();
        }
        let bindings = self
            .shadow_roots_by_host
            .borrow()
            .iter()
            .filter_map(|(&host, state)| {
                self.is_connected(host)
                    .then_some(ConnectedShadowRootSnapshot {
                        host,
                        root: state.handle,
                    })
            })
            .collect::<Vec<_>>();
        let bindings_by_host = bindings
            .iter()
            .map(|binding| (binding.host, binding.clone()))
            .collect();
        *self.connected_shadow_roots_cache.borrow_mut() = Some(CachedConnectedShadowRoots {
            shadow_root_binding_version,
            connected_shadow_roots_version,
            bindings: bindings.clone(),
            bindings_by_host,
        });
        bindings
    }

    pub fn snapshot_connected_shadow_root_bindings_related_to_light_tree_handle(
        &self,
        handle: DomHandle,
    ) -> Vec<ConnectedShadowRootSnapshot> {
        if handle == self.document_handle() {
            return self.snapshot_connected_shadow_root_bindings();
        }
        if self.node(handle).is_none() || self.containing_shadow_root(handle).is_some() {
            return Vec::new();
        }
        // A related binding can only come from a registered shadow root host.
        // Keep the common no-shadow-DOM case O(1): walking `handle`'s light
        // subtree here otherwise turns an unrelated style mutation at body or
        // document scope into a full DOM scan.
        if self.shadow_roots_by_host.borrow().is_empty() {
            return Vec::new();
        }

        let mut bindings = Vec::new();
        let mut seen_hosts = HashSet::new();
        let mut current = Some(handle);
        while let Some(candidate) = current {
            self.push_connected_shadow_root_binding_for_host(
                candidate,
                &mut bindings,
                &mut seen_hosts,
            );
            current = self.parent_node(candidate);
        }

        let mut stack = vec![handle];
        while let Some(candidate) = stack.pop() {
            self.push_connected_shadow_root_binding_for_host(
                candidate,
                &mut bindings,
                &mut seen_hosts,
            );
            let mut child = self.first_child(candidate);
            while let Some(current) = child {
                stack.push(current);
                child = self.next_sibling(current);
            }
        }

        bindings
    }

    fn push_connected_shadow_root_binding_for_host(
        &self,
        host: DomHandle,
        bindings: &mut Vec<ConnectedShadowRootSnapshot>,
        seen_hosts: &mut HashSet<DomHandle>,
    ) {
        if !seen_hosts.insert(host) {
            return;
        }
        if let Some(binding) = self.connected_shadow_root_binding_for_host(host) {
            bindings.push(binding);
        }
    }

    fn connected_shadow_root_binding_for_host(
        &self,
        host: DomHandle,
    ) -> Option<ConnectedShadowRootSnapshot> {
        let shadow_root_binding_version = self.shadow_root_binding_version.get();
        let connected_shadow_roots_version = self.connected_shadow_roots_version.get();
        if let Some(cache) = self.current_connected_shadow_roots_cache(
            shadow_root_binding_version,
            connected_shadow_roots_version,
        ) {
            return cache.bindings_by_host.get(&host).cloned();
        }
        self.is_connected(host)
            .then(|| self.shadow_root_handle(host))
            .flatten()
            .map(|root| ConnectedShadowRootSnapshot { host, root })
    }

    fn current_connected_shadow_roots_cache(
        &self,
        shadow_root_binding_version: u64,
        connected_shadow_roots_version: u64,
    ) -> Option<std::cell::Ref<'_, CachedConnectedShadowRoots>> {
        std::cell::Ref::filter_map(self.connected_shadow_roots_cache.borrow(), |cache| {
            cache.as_ref().filter(|cache| {
                cache.shadow_root_binding_version == shadow_root_binding_version
                    && cache.connected_shadow_roots_version == connected_shadow_roots_version
            })
        })
        .ok()
    }

    pub fn snapshot_connected_shadow_roots(&self) -> Vec<DomHandle> {
        let bindings = self.snapshot_connected_shadow_root_bindings();
        bindings.into_iter().map(|binding| binding.root).collect()
    }

    #[cfg(test)]
    pub fn snapshot_connected_shadow_root_bindings_for_test(
        &self,
    ) -> Vec<ConnectedShadowRootSnapshot> {
        let mut bindings = self.snapshot_connected_shadow_root_bindings();
        bindings.sort_by_key(|binding| binding.root.index());
        bindings
    }

    #[cfg(test)]
    pub fn snapshot_connected_shadow_roots_for_test(&self) -> Vec<DomHandle> {
        let mut roots = self.snapshot_connected_shadow_roots();
        roots.sort_by_key(|root| root.index());
        roots
    }

    #[cfg(test)]
    pub fn snapshot_connected_shadow_root_bindings_related_to_light_tree_handle_for_test(
        &self,
        handle: DomHandle,
    ) -> Vec<ConnectedShadowRootSnapshot> {
        let mut bindings =
            self.snapshot_connected_shadow_root_bindings_related_to_light_tree_handle(handle);
        bindings.sort_by_key(|binding| binding.root.index());
        bindings
    }

    #[cfg(test)]
    pub fn connected_shadow_roots_cache_versions_for_test(&self) -> Option<(u64, u64)> {
        self.connected_shadow_roots_cache
            .borrow()
            .as_ref()
            .map(|cache| {
                (
                    cache.shadow_root_binding_version,
                    cache.connected_shadow_roots_version,
                )
            })
    }

    #[cfg(test)]
    pub fn connected_shadow_roots_cache_binding_counts_for_test(&self) -> Option<(usize, usize)> {
        self.connected_shadow_roots_cache
            .borrow()
            .as_ref()
            .map(|cache| (cache.bindings.len(), cache.bindings_by_host.len()))
    }

    pub fn restore_shadow_root_bindings(&mut self, bindings: Vec<ShadowRootBindingSnapshot>) {
        let mut restored = false;
        let mut membership_documents = HashSet::new();
        for binding in bindings {
            let host = binding.host;
            let root = binding.root;
            let host_exists = self.node(host).and_then(Node::as_element).is_some();
            let root_exists = self.node(root).is_some_and(Node::is_document_fragment);
            if !host_exists || !root_exists {
                continue;
            }
            self.dom.register_stylesheet_candidate_tree_scope(root);
            self.dom.set_document_fragment_host(root, host);
            self.shadow_roots_by_host.borrow_mut().insert(
                host,
                ShadowRootState {
                    handle: root,
                    init: binding.init,
                    declarative: binding.declarative,
                    available_to_element_internals: binding.available_to_element_internals,
                },
            );
            self.shadow_hosts_by_root.borrow_mut().insert(root, host);
            if self.is_connected(host)
                && let Some(document) = self.owner_document_handle(host)
            {
                membership_documents.insert(document);
            }
            restored = true;
        }
        if restored {
            self.record_shadow_root_binding_mutation();
            self.record_document_tree_scope_mutations(membership_documents);
        }
    }

    /// 返回 handle 所在的 Shadow Root；找不到时返回 None，无副作用。
    pub fn containing_shadow_root(&self, handle: DomHandle) -> Option<DomHandle> {
        // 根登记表为空时，任何祖先链都不可能命中 Shadow Root。
        if self.shadow_hosts_by_root.borrow().is_empty() {
            return None;
        }
        let mut current = Some(handle);
        while let Some(candidate) = current {
            if self.is_shadow_root(candidate) {
                return Some(candidate);
            }
            current = self.node(candidate).and_then(Node::parent_node);
        }
        None
    }

    pub fn root_node_handle(&self, handle: DomHandle) -> Option<DomHandle> {
        self.node(handle)?;
        let mut current = handle;
        loop {
            if self.is_shadow_root(current) {
                return Some(current);
            }
            let Some(parent) = self.node(current).and_then(Node::parent_node) else {
                return Some(current);
            };
            current = parent;
        }
    }

    fn ensure_shadow_slot_name_index(&self, shadow_root: DomHandle) -> bool {
        if self
            .shadow_slot_name_indexes
            .borrow()
            .contains_key(&shadow_root)
        {
            return true;
        }
        if !self.is_shadow_root(shadow_root) {
            return false;
        }

        let slots_in_tree_order = self.collect_matching_elements(shadow_root, false, |candidate| {
            self.is_html_element_named(candidate, "slot")
        });
        let mut slots_by_name = HashMap::<String, Vec<DomHandle>>::new();
        for &slot in &slots_in_tree_order {
            slots_by_name
                .entry(self.slot_element_name(slot))
                .or_default()
                .push(slot);
        }
        self.shadow_slot_name_indexes.borrow_mut().insert(
            shadow_root,
            ShadowSlotNameIndex {
                slots_in_tree_order,
                slots_by_name,
            },
        );
        #[cfg(test)]
        self.shadow_slot_name_index_build_count.set(
            self.shadow_slot_name_index_build_count
                .get()
                .saturating_add(1),
        );
        true
    }

    fn shadow_slots_with_name(&self, shadow_root: DomHandle, slot_name: &str) -> Vec<DomHandle> {
        if !self.ensure_shadow_slot_name_index(shadow_root) {
            return Vec::new();
        }
        self.shadow_slot_name_indexes
            .borrow()
            .get(&shadow_root)
            .and_then(|index| index.slots_by_name.get(slot_name))
            .cloned()
            .unwrap_or_default()
    }

    fn first_shadow_slot_with_name(
        &self,
        shadow_root: DomHandle,
        slot_name: &str,
    ) -> Option<DomHandle> {
        if !self.ensure_shadow_slot_name_index(shadow_root) {
            return None;
        }
        self.shadow_slot_name_indexes
            .borrow()
            .get(&shadow_root)
            .and_then(|index| index.slots_by_name.get(slot_name))
            .and_then(|slots| slots.first())
            .copied()
    }

    fn shadow_slots_in_tree_order(&self, shadow_root: DomHandle) -> Vec<DomHandle> {
        if !self.ensure_shadow_slot_name_index(shadow_root) {
            return Vec::new();
        }
        self.shadow_slot_name_indexes
            .borrow()
            .get(&shadow_root)
            .map(|index| index.slots_in_tree_order.clone())
            .unwrap_or_default()
    }

    pub(super) fn invalidate_shadow_slot_name_index(&self, shadow_root: DomHandle) {
        self.shadow_slot_name_indexes
            .borrow_mut()
            .remove(&shadow_root);
    }

    pub(super) fn invalidate_shadow_slot_name_index_for_tree_parent(&self, parent: DomHandle) {
        let shadow_root = self
            .is_shadow_root(parent)
            .then_some(parent)
            .or_else(|| self.containing_shadow_root(parent));
        if let Some(shadow_root) = shadow_root {
            self.invalidate_shadow_slot_name_index(shadow_root);
        }
    }

    pub(super) fn invalidate_shadow_slot_name_index_for_attribute(
        &self,
        handle: DomHandle,
        namespace: Option<&str>,
        local_name: &str,
    ) {
        if namespace.is_some_and(|namespace| !namespace.is_empty())
            || !local_name.eq_ignore_ascii_case("name")
            || !self.is_html_element_named(handle, "slot")
        {
            return;
        }
        if let Some(shadow_root) = self.containing_shadow_root(handle) {
            self.invalidate_shadow_slot_name_index(shadow_root);
        }
    }

    #[cfg(test)]
    pub fn shadow_slot_name_index_build_count_for_test(&self) -> u64 {
        self.shadow_slot_name_index_build_count.get()
    }

    pub fn assigned_nodes_for_slot_with_options(
        &self,
        slot_handle: DomHandle,
        flatten: bool,
    ) -> Vec<DomHandle> {
        let mut visiting = Vec::new();
        self.assigned_nodes_for_slot_internal(slot_handle, flatten, &mut visiting)
    }

    fn assigned_nodes_for_slot_internal(
        &self,
        slot_handle: DomHandle,
        flatten: bool,
        visiting: &mut Vec<DomHandle>,
    ) -> Vec<DomHandle> {
        if !self.is_html_element_named(slot_handle, "slot") {
            return Vec::new();
        }
        let Some(shadow_root) = self.containing_shadow_root(slot_handle) else {
            return Vec::new();
        };
        let Some(host) = self.shadow_root_host(shadow_root) else {
            return Vec::new();
        };
        if self.shadow_root_slot_assignment(shadow_root).as_deref() == Some("manual") {
            let assigned = self.manual_assigned_nodes_for_slot(slot_handle, host);
            return self.flatten_slot_assignment(slot_handle, assigned, flatten, visiting);
        }
        let slot_name = self.slot_element_name(slot_handle);

        let is_first_matching_slot =
            self.first_shadow_slot_with_name(shadow_root, &slot_name) == Some(slot_handle);
        let assigned = if is_first_matching_slot {
            self.child_handles(host)
                .filter(|child| {
                    self.node(*child).is_some_and(Node::is_slottable)
                        && self.slot_name_for_node(*child) == slot_name
                })
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };

        self.flatten_slot_assignment(slot_handle, assigned, flatten, visiting)
    }

    fn flatten_slot_assignment(
        &self,
        slot_handle: DomHandle,
        assigned: Vec<DomHandle>,
        flatten: bool,
        visiting: &mut Vec<DomHandle>,
    ) -> Vec<DomHandle> {
        if !flatten {
            return assigned;
        }
        if visiting.contains(&slot_handle) {
            return assigned;
        }
        visiting.push(slot_handle);

        let nodes = if assigned.is_empty() {
            self.child_handles(slot_handle)
                .filter(|&child| self.node(child).is_some_and(Node::is_slottable))
                .collect()
        } else {
            assigned
        };

        let mut flattened = Vec::new();
        for node in nodes {
            if self.is_html_element_named(node, "slot")
                && self.containing_shadow_root(node).is_some()
            {
                flattened.extend(self.assigned_nodes_for_slot_internal(node, true, visiting));
            } else {
                flattened.push(node);
            }
        }

        visiting.pop();
        flattened
    }

    fn manual_assigned_nodes_for_slot(
        &self,
        slot_handle: DomHandle,
        host: DomHandle,
    ) -> Vec<DomHandle> {
        self.manual_slot_assignments
            .borrow()
            .get(&slot_handle)
            .into_iter()
            .flatten()
            .copied()
            .filter(|node| self.is_slotable_host_child(*node, host))
            .collect()
    }

    fn is_slotable_host_child(&self, handle: DomHandle, host: DomHandle) -> bool {
        self.node(handle)
            .is_some_and(|node| node.is_slottable() && node.parent_node() == Some(host))
    }

    pub fn assigned_slot_for_node(&self, handle: DomHandle) -> Option<DomHandle> {
        let parent = self.node(handle).filter(|node| node.is_slottable()).and_then(Node::parent_node)?;
        let shadow_root = self.shadow_root_handle(parent)?;
        if self.shadow_root_slot_assignment(shadow_root).as_deref() == Some("manual") {
            return self
                .manual_slot_assignments
                .borrow()
                .iter()
                .find_map(|(&slot, assigned)| {
                    if assigned.contains(&handle)
                        && self.containing_shadow_root(slot) == Some(shadow_root)
                    {
                        Some(slot)
                    } else {
                        None
                    }
                });
        }
        let slot_name = self.slot_name_for_node(handle);
        self.first_shadow_slot_with_name(shadow_root, &slot_name)
    }

    pub fn assign_nodes_to_slot(
        &self,
        slot_handle: DomHandle,
        nodes: Vec<DomHandle>,
    ) -> Vec<DomSlotAssignmentChange> {
        if !self.is_html_element_named(slot_handle, "slot") {
            return Vec::new();
        }
        let deduped = nodes.into_iter().collect::<IndexSet<_>>();
        let mut impacted_slots = IndexSet::from([slot_handle]);
        {
            let assignments = self.manual_slot_assignments.borrow();
            for (&assigned_slot, assigned_nodes) in assignments.iter() {
                if assigned_nodes.iter().any(|node| deduped.contains(node)) {
                    impacted_slots.insert(assigned_slot);
                }
            }
        }
        let before = impacted_slots
            .iter()
            .map(|&slot| (slot, self.assigned_nodes_for_slot_with_options(slot, false)))
            .collect::<Vec<_>>();

        let mut assignments = self.manual_slot_assignments.borrow_mut();
        for assigned in assignments.values_mut() {
            assigned.retain(|node| !deduped.contains(node));
        }
        assignments.insert(slot_handle, deduped.into_iter().collect());
        drop(assignments);

        let changes = before
            .into_iter()
            .filter_map(|(slot, previous)| {
                let assigned = self.assigned_nodes_for_slot_with_options(slot, false);
                (previous != assigned)
                    .then(|| DomSlotAssignmentChange::new(slot, previous, assigned))
            })
            .collect::<Vec<_>>();
        let changed_slots = changes
            .iter()
            .map(DomSlotAssignmentChange::slot)
            .collect::<Vec<_>>();
        self.slots_in_tree_order(&changed_slots)
            .into_iter()
            .filter_map(|slot| changes.iter().find(|change| change.slot() == slot).cloned())
            .collect()
    }

    pub fn slots_in_tree_order(&self, slots: &[DomHandle]) -> Vec<DomHandle> {
        let mut roots = Vec::new();
        for &slot in slots {
            if let Some(root) = self
                .containing_shadow_root(slot)
                .or_else(|| self.root_node_handle(slot))
                && !roots.contains(&root)
            {
                roots.push(root);
            }
        }

        let mut ordered = Vec::new();
        for root in roots {
            let root_slots = if self.is_shadow_root(root) {
                self.shadow_slots_in_tree_order(root)
            } else {
                self.collect_matching_elements(root, false, |candidate| {
                    self.is_html_element_named(candidate, "slot")
                })
            };
            for slot in root_slots {
                if !slots.contains(&slot) {
                    continue;
                }
                if !ordered.contains(&slot) {
                    ordered.push(slot);
                }
            }
        }
        for &slot in slots {
            if !ordered.contains(&slot) {
                ordered.push(slot);
            }
        }
        ordered
    }

    fn matching_slots_for_host_child_with_name(
        &self,
        host: DomHandle,
        slot_name: &str,
    ) -> Vec<DomHandle> {
        let Some(shadow_root) = self.shadow_root_handle(host) else {
            return Vec::new();
        };
        self.shadow_slots_with_name(shadow_root, slot_name)
    }

    pub(super) fn subtree_removal_context(&self, root: DomHandle) -> SubtreeRemovalContext {
        let mut context = SubtreeRemovalContext::default();
        let mut stack = vec![root];
        while let Some(handle) = stack.pop() {
            if let Some(element) = self.node(handle).and_then(Node::as_element) {
                if element.popover_open() {
                    context.open_popovers.push(handle);
                }
                if element.is_html_element("slot")
                    && let Some(shadow_root) = self.containing_shadow_root(handle)
                {
                    context.shadow_slots.push((
                        shadow_root,
                        handle,
                        self.slot_element_name(handle),
                        self.assigned_nodes_for_slot_with_options(handle, false),
                    ));
                }
            }
            if self.shadow_root_handle(handle).is_some() {
                context.shadow_hosts.push(handle);
            }
            stack.extend(self.child_handles_reversed(handle));
        }
        context
    }

    fn shadow_tree_slots_in_subtrees(&self, roots: &[DomHandle]) -> Vec<ShadowTreeSlotSnapshot> {
        let mut stack = roots.iter().rev().copied().collect::<Vec<_>>();
        let mut slots = Vec::new();
        while let Some(handle) = stack.pop() {
            if self.is_html_element_named(handle, "slot")
                && let Some(shadow_root) = self.containing_shadow_root(handle)
            {
                slots.push((
                    shadow_root,
                    handle,
                    self.slot_element_name(handle),
                    self.assigned_nodes_for_slot_with_options(handle, false),
                ));
            }
            stack.extend(self.child_handles_reversed(handle));
        }
        slots
    }

    pub(super) fn slot_assignment_snapshots_for_host_child_names(
        &self,
        host: DomHandle,
        child: DomHandle,
        slot_names: &[&str],
    ) -> Vec<(DomHandle, Vec<DomHandle>)> {
        if !self.node(child).is_some_and(Node::is_slottable) {
            return Vec::new();
        }
        let Some(shadow_root) = self.shadow_root_handle(host) else {
            return Vec::new();
        };
        if self.shadow_root_slot_assignment(shadow_root).as_deref() == Some("manual") {
            return self
                .manual_slot_assignments
                .borrow()
                .iter()
                .filter(|&(&slot, assigned_nodes)| {
                    self.containing_shadow_root(slot) == Some(shadow_root)
                        && assigned_nodes.contains(&child)
                })
                .map(|(&slot, _assigned_nodes)| {
                    (slot, self.assigned_nodes_for_slot_with_options(slot, false))
                })
                .collect();
        }

        let mut slots = Vec::new();
        let mut seen_slots = HashSet::new();
        for &slot_name in slot_names {
            for slot in self.matching_slots_for_host_child_with_name(host, slot_name) {
                if seen_slots.insert(slot) {
                    slots.push(slot);
                }
            }
        }
        slots
            .into_iter()
            .map(|slot| (slot, self.assigned_nodes_for_slot_with_options(slot, false)))
            .collect()
    }

    pub(super) fn slot_assignment_snapshots_for_shadow_slot_names(
        &self,
        shadow_root: DomHandle,
        slot_names: &[&str],
    ) -> Vec<(DomHandle, Vec<DomHandle>)> {
        let mut slots = Vec::new();
        let mut seen_slots = HashSet::new();
        for &slot_name in slot_names {
            for slot in self.shadow_slots_with_name(shadow_root, slot_name) {
                if seen_slots.insert(slot) {
                    slots.push(slot);
                }
            }
        }
        slots
            .into_iter()
            .map(|slot| (slot, self.assigned_nodes_for_slot_with_options(slot, false)))
            .collect()
    }

    pub(super) fn slot_assignment_snapshots_for_inserted_shadow_tree_slots(
        &self,
        parent: DomHandle,
        inserted_roots: &[DomHandle],
    ) -> Vec<(DomHandle, Vec<DomHandle>)> {
        let shadow_root = if self.is_shadow_root(parent) {
            Some(parent)
        } else {
            self.containing_shadow_root(parent)
        };
        let Some(shadow_root) = shadow_root else {
            return Vec::new();
        };
        let mut slot_names = Vec::new();
        let mut seen_slot_names = HashSet::new();
        for &root in inserted_roots {
            for slot in self.collect_matching_elements(root, true, |candidate| {
                self.is_html_element_named(candidate, "slot")
            }) {
                let name = self.slot_element_name(slot);
                if !seen_slot_names.contains(name.as_str()) {
                    seen_slot_names.insert(name.clone());
                    slot_names.push(name);
                }
            }
        }
        let slot_names = slot_names.iter().map(String::as_str).collect::<Vec<_>>();
        self.slot_assignment_snapshots_for_shadow_slot_names(shadow_root, &slot_names)
    }

    pub(super) fn slot_assignment_snapshots_for_removed_shadow_tree_slots(
        &self,
        removed_slots: &[ShadowTreeSlotSnapshot],
    ) -> Vec<(DomHandle, Vec<DomHandle>)> {
        let mut snapshots = Vec::new();
        let mut seen = HashSet::new();
        for &(shadow_root, _slot, ref slot_name, _) in removed_slots {
            if !seen.insert((shadow_root, slot_name.as_str())) {
                continue;
            }
            snapshots.extend(
                self.slot_assignment_snapshots_for_shadow_slot_names(shadow_root, &[slot_name]),
            );
        }
        snapshots
    }

    pub(super) fn record_slot_assignment_changes_from_snapshots(
        &self,
        effects: &mut DomMutationEffects,
        snapshots: Vec<(DomHandle, Vec<DomHandle>)>,
    ) {
        for (slot, previous_assigned_nodes) in snapshots {
            let assigned_nodes = self.assigned_nodes_for_slot_with_options(slot, false);
            effects.mark_slot_assignment_change(slot, previous_assigned_nodes, assigned_nodes);
        }
    }

    pub(super) fn record_host_child_slot_changes_from_snapshots(
        &self,
        effects: &mut DomMutationEffects,
        mut snapshots: Vec<(DomHandle, Vec<DomHandle>)>,
    ) {
        // Preserve the existing slotchange order: slots whose concrete
        // assignment changed are recorded first, followed by every matching
        // slot in the original name/tree-order snapshot.
        for (slot, previous_assigned_nodes) in &mut snapshots {
            let assigned_nodes = self.assigned_nodes_for_slot_with_options(*slot, false);
            effects.mark_slot_assignment_change(
                *slot,
                std::mem::take(previous_assigned_nodes),
                assigned_nodes,
            );
        }
        for (slot, _) in snapshots {
            effects.mark_changed_slot(slot);
        }
    }

    pub(super) fn record_slot_changes_for_inserted_shadow_tree_slots_in_subtrees(
        &self,
        effects: &mut DomMutationEffects,
        inserted_roots: &[DomHandle],
    ) {
        if inserted_roots
            .iter()
            .all(|root| !self.is_shadow_root(*root) && self.containing_shadow_root(*root).is_none())
        {
            return;
        }
        for (shadow_root, slot, slot_name, assigned_nodes) in
            self.shadow_tree_slots_in_subtrees(inserted_roots)
        {
            effects.mark_slot_assignment_change(slot, Vec::new(), assigned_nodes);
            self.record_non_empty_slot_changes_for_shadow_tree_slot_name(
                effects,
                shadow_root,
                &slot_name,
            );
        }
    }

    pub(super) fn record_slot_changes_for_removed_shadow_tree_slots(
        &self,
        effects: &mut DomMutationEffects,
        removed_slots: &[ShadowTreeSlotSnapshot],
    ) {
        for &(shadow_root, slot, ref slot_name, ref previous_assigned_nodes) in removed_slots {
            effects.mark_slot_assignment_change(slot, previous_assigned_nodes.clone(), Vec::new());
            self.record_non_empty_slot_changes_for_shadow_tree_slot_name(
                effects,
                shadow_root,
                slot_name,
            );
        }
    }

    pub(super) fn shadow_tree_slot_name_change(
        &self,
        handle: DomHandle,
        attribute_name: &str,
    ) -> Option<(DomHandle, String, Vec<DomHandle>)> {
        if !attribute_name.eq_ignore_ascii_case("name")
            || !self.is_html_element_named(handle, "slot")
        {
            return None;
        }
        let shadow_root = self.containing_shadow_root(handle)?;
        Some((
            shadow_root,
            self.slot_element_name(handle),
            self.assigned_nodes_for_slot_with_options(handle, false),
        ))
    }

    pub(super) fn record_slot_changes_for_shadow_tree_slot_name_change(
        &self,
        effects: &mut DomMutationEffects,
        shadow_root: DomHandle,
        slot: DomHandle,
        prior_name: &str,
        prior_assigned_nodes: &[DomHandle],
    ) {
        let current_name = self.slot_element_name(slot);
        if current_name == prior_name {
            return;
        }
        effects.mark_slot_assignment_change(
            slot,
            prior_assigned_nodes.to_vec(),
            self.assigned_nodes_for_slot_with_options(slot, false),
        );
        self.record_non_empty_slot_changes_for_shadow_tree_slot_name(
            effects,
            shadow_root,
            prior_name,
        );
        self.record_non_empty_slot_changes_for_shadow_tree_slot_name(
            effects,
            shadow_root,
            &current_name,
        );
    }

    fn record_non_empty_slot_changes_for_shadow_tree_slot_name(
        &self,
        effects: &mut DomMutationEffects,
        shadow_root: DomHandle,
        slot_name: &str,
    ) {
        for slot in self.shadow_slots_with_name(shadow_root, slot_name) {
            if !self
                .assigned_nodes_for_slot_with_options(slot, false)
                .is_empty()
            {
                effects.mark_changed_slot(slot);
            }
        }
    }

    pub(super) fn record_slot_fallback_child_change(
        &self,
        effects: &mut DomMutationEffects,
        parent: DomHandle,
    ) {
        if self.is_html_element_named(parent, "slot")
            && self.containing_shadow_root(parent).is_some()
        {
            effects.mark_changed_slot(parent);
        }
    }

    pub(super) fn slot_name_for_node(&self, handle: DomHandle) -> String {
        self.dom.get_attribute_ns(handle, None, "slot").unwrap_or_default()
    }

    fn slot_element_name(&self, handle: DomHandle) -> String {
        self.dom.get_attribute_ns(handle, None, "name").unwrap_or_default()
    }
}

fn can_host_shadow_root(element: &Element) -> bool {
    if element.namespace() != "http://www.w3.org/1999/xhtml" {
        return false;
    }
    if element.local_name().contains('-') {
        return true;
    }
    matches!(
        element.local_name(),
        "article"
            | "aside"
            | "blockquote"
            | "body"
            | "div"
            | "footer"
            | "h1"
            | "h2"
            | "h3"
            | "h4"
            | "h5"
            | "h6"
            | "header"
            | "main"
            | "nav"
            | "p"
            | "section"
            | "span"
    )
}
