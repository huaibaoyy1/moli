impl DomHost {
    pub fn create_detached_html_document(&mut self) -> DomHandle {
        let url = self
            .dom
            .final_url()
            .cloned()
            .unwrap_or_else(|| Url::parse("about:blank").expect("static about:blank parses"));
        self.create_detached_html_document_with_url(url)
    }

    pub fn create_detached_html_document_with_url(&mut self, url: Url) -> DomHandle {
        self.dom.create_node(
            NodeData::Document(Box::new(Document::new_html(url))),
            None,
            false,
            false,
        )
    }

    pub fn create_detached_xml_document(&mut self) -> DomHandle {
        let url = self
            .dom
            .final_url()
            .cloned()
            .unwrap_or_else(|| Url::parse("about:blank").expect("static about:blank parses"));
        self.create_detached_xml_document_with_url(url)
    }

    pub fn create_detached_xml_document_with_url(&mut self, url: Url) -> DomHandle {
        self.dom.create_node(
            NodeData::Document(Box::new(Document::new_xml(url))),
            None,
            false,
            false,
        )
    }

    pub fn from_dom(dom: NativeDom) -> Self {
        let mut host = Self {
            dom,
            dom_version: Cell::new(0),
            inline_style_mutation: Cell::new(None),
            layout_fallback_version: Cell::new(0),
            query_version: Cell::new(0),
            shadow_root_binding_version: Cell::new(0),
            connected_shadow_roots_version: Cell::new(0),
            document_tree_scope_versions: RefCell::new(HashMap::new()),
            id_index: RefCell::new(None),
            name_index: RefCell::new(None),
            element_query_index: RefCell::new(ElementQueryIndex::default()),
            live_collection_cache: RefCell::new(HashMap::new()),
            shadow_roots_by_host: RefCell::new(HashMap::new()),
            shadow_hosts_by_root: RefCell::new(HashMap::new()),
            shadow_slot_name_indexes: RefCell::new(HashMap::new()),
            #[cfg(test)]
            shadow_slot_name_index_build_count: Cell::new(0),
            connected_shadow_roots_cache: RefCell::new(None),
            manual_slot_assignments: RefCell::new(HashMap::new()),
            child_browsing_context_host_candidates: RefCell::new(Vec::new()),
            shadow_disabled_custom_element_definitions: RefCell::new(HashSet::new()),
            active_element: Cell::new(None),
            hovered_elements: RefCell::new(IndexSet::new()),
            mutation_observer_records_enabled: Cell::new(false),
            devtools_mutation_records_enabled: Cell::new(false),
        };
        host.update_all_document_targets_from_url();
        host.rebuild_child_browsing_context_host_candidates();
        host
    }

    pub fn set_mutation_observer_records_enabled(&self, enabled: bool) {
        self.mutation_observer_records_enabled.set(enabled);
    }

    pub fn set_devtools_mutation_records_enabled(&self, enabled: bool) {
        self.devtools_mutation_records_enabled.set(enabled);
    }

    pub fn devtools_mutation_records_enabled(&self) -> bool {
        self.devtools_mutation_records_enabled.get()
    }

    pub fn mutation_records_enabled(&self) -> bool {
        self.mutation_observer_records_enabled.get() || self.devtools_mutation_records_enabled.get()
    }

    pub fn register_shadow_disabled_custom_element_definition(&self, name: &str) {
        self.shadow_disabled_custom_element_definitions
            .borrow_mut()
            .insert(name.to_owned());
    }

    pub fn custom_element_definition_disables_shadow(&self, name: &str) -> bool {
        self.shadow_disabled_custom_element_definitions
            .borrow()
            .contains(name)
    }

    pub fn into_dom(self) -> NativeDom {
        self.dom
    }

    pub fn document_handle(&self) -> DomHandle {
        self.dom.document_node_id()
    }

    pub fn owner_document_handle(&self, handle: DomHandle) -> Option<DomHandle> {
        let node = self.node(handle)?;
        if node.is_document() {
            Some(handle)
        } else {
            node.owner_document()
        }
    }

    /// Resolves associated trees back to the node whose browsing-context
    /// document identity they share.
    ///
    /// Template contents have a separate inert owner `Document`, while shadow
    /// roots are associated with their host. External document-scoped node-id
    /// registries therefore use the outer host identity rather than treating
    /// either associated tree as a detached document.
    pub fn document_identity_handle(&self, handle: DomHandle) -> Option<DomHandle> {
        self.node(handle)?;
        let mut identity = handle;
        for _ in 0..=self.dom.len() {
            if let Some(host) = self.associated_tree_host_for_node(identity) {
                identity = host;
                continue;
            }
            return Some(identity);
        }
        None
    }

    fn associated_tree_host_for_node(&self, handle: DomHandle) -> Option<DomHandle> {
        let mut root = handle;
        while let Some(parent) = self.node(root).and_then(Node::parent_node) {
            root = parent;
        }
        let root_node = self.node(root)?;
        if !root_node.is_document_fragment() {
            return None;
        }
        if let Some(host) = self.shadow_root_host(root).or_else(|| {
            let owner_document = self
                .owner_document_handle(root)
                .unwrap_or_else(|| self.document_handle());
            let mut stack = vec![owner_document];
            while let Some(candidate) = stack.pop() {
                if self.shadow_root_handle(candidate) == Some(root) {
                    return Some(candidate);
                }
                stack.extend(self.child_handles(candidate));
            }
            None
        }) {
            return Some(host);
        }
        self.dom.nodes().find_map(|candidate| {
            candidate
                .as_element()
                .and_then(Element::template_contents)
                .filter(|contents| *contents == root)
                .map(|_| candidate.id())
        })
    }

    #[inline]
    pub fn node(&self, handle: DomHandle) -> Option<&Node> {
        self.dom.node(handle)
    }

    pub fn node_mut(&mut self, handle: DomHandle) -> Option<&mut Node> {
        self.dom.node_mut(handle)
    }

    pub fn dom(&self) -> &NativeDom {
        &self.dom
    }

    pub fn query_version(&self) -> u64 {
        self.query_version.get()
    }

    pub fn dom_version(&self) -> u64 {
        self.dom_version.get()
    }

    pub fn shadow_root_binding_version(&self) -> u64 {
        self.shadow_root_binding_version.get()
    }

    /// Monotonic version of connected-shadow-root membership.
    ///
    /// Consumers can compare this together with
    /// [`Self::shadow_root_binding_version`] before cloning the cached binding
    /// snapshot. Ordinary DOM mutations that cannot add, remove, connect, or
    /// disconnect a shadow root leave both versions unchanged.
    pub fn connected_shadow_roots_version(&self) -> u64 {
        self.connected_shadow_roots_version.get()
    }

    /// Monotonic identity of one Document's connected ShadowRoot TreeScopes.
    ///
    /// This is deliberately document-local. The page-wide binding counters
    /// exist only to validate the shared connected-root lookup cache.
    pub fn document_tree_scope_version(&self, document: DomHandle) -> u64 {
        self.document_tree_scope_versions
            .borrow()
            .get(&document)
            .copied()
            .unwrap_or(0)
    }

    pub(super) fn record_mutation(&self, scope: MutationScope) {
        self.record_mutation_in_document(scope, None);
    }

    /// 记录已确定归属的变更。未知或跨文档变更传 None，保证现有快照下次完整刷新。
    pub(super) fn record_mutation_in_document(&self, scope: MutationScope, document: Option<DomHandle>) {
        let document = document.and_then(|handle| self.node(handle)).and_then(Node::as_document);
        let version = document.map_or(&self.layout_fallback_version, |document| &document.layout_version);
        version.set(version.get().saturating_add(1));
        self.dom_version
            .set(self.dom_version.get().saturating_add(1));
        if matches!(scope, MutationScope::QueryState) {
            self.query_version
                .set(self.query_version.get().saturating_add(1));
            self.live_collection_cache.borrow_mut().clear();
        }
    }

    /// 返回指定文档的布局输入版本，失效句柄返回 0。读取不创建状态。
    pub fn document_layout_version(&self, document: DomHandle) -> u64 {
        self.node(document).and_then(Node::as_document).map_or(0, |document| document.layout_version.get())
    }

    /// 仅在旧版本之后恰好发生一次内联样式写入时返回目标。溢出或其他变更返回 None。
    pub fn single_inline_style_mutation_since(&self, previous: u64) -> Option<DomHandle> {
        let (version, target) = self.inline_style_mutation.get()?;
        (version != u64::MAX && previous.checked_add(1) == Some(version) && self.dom_version() == version).then_some(target)
    }

    /// 返回无法限定到单个文档的变更版本，用于判定是否需要完整布局。
    pub fn layout_fallback_version(&self) -> u64 { self.layout_fallback_version.get() }

    fn record_shadow_root_binding_mutation(&self) {
        self.shadow_root_binding_version
            .set(self.shadow_root_binding_version.get().saturating_add(1));
        self.connected_shadow_roots_cache.borrow_mut().take();
    }

    fn record_connected_shadow_roots_mutation(&self) {
        self.connected_shadow_roots_version
            .set(self.connected_shadow_roots_version.get().saturating_add(1));
        self.connected_shadow_roots_cache.borrow_mut().take();
    }

    fn record_document_tree_scope_mutation(&self, document: DomHandle) {
        let mut versions = self.document_tree_scope_versions.borrow_mut();
        let version = versions.entry(document).or_default();
        *version = version.saturating_add(1);
    }

    fn record_document_tree_scope_mutations(&self, documents: impl IntoIterator<Item = DomHandle>) {
        let mut seen = HashSet::new();
        for document in documents {
            if seen.insert(document) {
                self.record_document_tree_scope_mutation(document);
            }
        }
    }

    pub(super) fn record_query_index_candidates_in_subtree(&self, root: DomHandle) {
        self.record_query_index_candidates_in_subtrees(std::slice::from_ref(&root));
    }

    pub(super) fn record_query_index_candidates_in_subtrees(&self, roots: &[DomHandle]) {
        if self.id_index.borrow().is_none()
            && self.name_index.borrow().is_none()
            && !self.element_query_index.borrow().has_materialized_index()
        {
            return;
        }
        let mut stack = roots.iter().rev().copied().collect::<Vec<_>>();
        while let Some(handle) = stack.pop() {
            let Some(node) = self.node(handle) else {
                continue;
            };
            self.record_named_index_candidate(handle);
            self.record_element_query_index_candidate(handle);
            let mut child = node.first_child();
            while let Some(handle) = child {
                stack.push(handle);
                child = self.next_sibling(handle);
            }
        }
    }

    pub(super) fn record_named_index_candidate(&self, handle: DomHandle) {
        let Some(element) = self.node(handle).and_then(Node::as_element) else {
            return;
        };
        if let Some(index) = self.id_index.borrow_mut().as_mut() {
            Self::update_named_element_index(index, handle, element.id());
        }
        if let Some(index) = self.name_index.borrow_mut().as_mut() {
            Self::update_named_element_index(index, handle, element.name_attribute());
        }
    }

    fn update_named_element_index(
        index: &mut NamedElementIndex,
        handle: DomHandle,
        current_value: Option<&str>,
    ) {
        if index.value_by_handle.get(&handle).map(AsRef::as_ref) == current_value {
            return;
        }
        if let Some(previous_value) = index.value_by_handle.remove(&handle) {
            let remove_key = index
                .handles_by_value
                .get_mut(&previous_value)
                .is_some_and(|handles| handles.remove(handle));
            if remove_key {
                index.handles_by_value.remove(&previous_value);
            }
        }
        if let Some(current_value) = current_value {
            let entry = index
                .handles_by_value
                .entry(ThinArcStr::from(current_value));
            let canonical_value = entry.key().clone();
            match entry {
                std::collections::hash_map::Entry::Occupied(mut entry) => {
                    entry.get_mut().insert(handle);
                }
                std::collections::hash_map::Entry::Vacant(entry) => {
                    entry.insert(NamedElementHandles::One(handle));
                }
            }
            index.value_by_handle.insert(handle, canonical_value);
        }
    }

    pub(super) fn record_element_query_index_candidate(&self, handle: DomHandle) {
        let Some(element) = self.node(handle).and_then(Node::as_element) else {
            return;
        };
        self.element_query_index
            .borrow_mut()
            .record_materialized(handle, element);
    }

    pub(super) fn rekey_qualified_name_query_index_candidate(
        &self,
        handle: DomHandle,
        previous_qualified_name: &str,
        current_qualified_name: &str,
    ) {
        self.element_query_index.borrow_mut().rekey_qualified_name(
            handle,
            previous_qualified_name,
            current_qualified_name,
        );
    }

    pub fn mark_subtree_connected_preserving_owner_document(&mut self, root: DomHandle) {
        self.record_query_index_candidates_in_subtree(root);
        let mut touched_shadow_root = false;
        let mut touched_documents = HashSet::new();
        let mut stylesheet_owners = Vec::new();
        let mut stack = vec![root];
        while let Some(handle) = stack.pop() {
            let owner_document = self.node(handle).and_then(Node::owner_document);
            if let Some(node) = self.node_mut(handle) {
                node.set_tree_scope(owner_document, true, true);
            }
            if self.shadow_root_handle(handle).is_some() {
                if let Some(document) = self.tree_scope_owner_document_for_shadow_host(handle) {
                    touched_documents.insert(document);
                }
                touched_shadow_root |= self.mark_shadow_tree_scope_for_subtree(
                    handle,
                    self.tree_scope_owner_document_for_shadow_host(handle),
                    true,
                    &mut stylesheet_owners,
                );
            }
            let mut children = self.child_handles(handle).collect::<Vec<_>>();
            children.reverse();
            stack.extend(children);
        }
        if touched_shadow_root {
            self.record_connected_shadow_roots_mutation();
            self.record_document_tree_scope_mutations(touched_documents);
        }
        self.record_mutation(MutationScope::QueryState);
    }

    pub fn mark_subtree_disconnected_preserving_owner_document(&mut self, root: DomHandle) {
        let mut touched_shadow_root = false;
        let mut touched_documents = HashSet::new();
        let mut stylesheet_owners = Vec::new();
        let mut stack = vec![root];
        while let Some(handle) = stack.pop() {
            let owner_document = self.node(handle).and_then(Node::owner_document);
            if let Some(node) = self.node_mut(handle) {
                node.set_tree_scope(owner_document, false, false);
            }
            if self.shadow_root_handle(handle).is_some() {
                if let Some(document) = self.tree_scope_owner_document_for_shadow_host(handle) {
                    touched_documents.insert(document);
                }
                touched_shadow_root |= self.mark_shadow_tree_scope_for_subtree(
                    handle,
                    self.tree_scope_owner_document_for_shadow_host(handle),
                    false,
                    &mut stylesheet_owners,
                );
            }
            let mut children = self.child_handles(handle).collect::<Vec<_>>();
            children.reverse();
            stack.extend(children);
        }
        if touched_shadow_root {
            self.record_connected_shadow_roots_mutation();
            self.record_document_tree_scope_mutations(touched_documents);
        }
        self.record_mutation(MutationScope::QueryState);
    }

    fn tree_scope_owner_document_for_shadow_host(&self, handle: DomHandle) -> Option<DomHandle> {
        self.node(handle).and_then(|node| {
            if node.is_document() {
                Some(handle)
            } else {
                node.owner_document()
            }
        })
    }

    fn ensure_id_index(&self) {
        // Build lazily because most pages never use window named access. Keep
        // every current candidate, including detached nodes; lookup validates
        // current attributes, connectivity, and document order. That lets tree
        // moves and removals retain the index without document-wide rebuilds.
        if self.id_index.borrow().is_some() {
            return;
        }

        let mut index = NamedElementIndex::default();
        for node in self.dom.nodes() {
            let Some(id) = node.as_element().and_then(Element::id) else {
                continue;
            };
            Self::update_named_element_index(&mut index, node.id(), Some(id));
        }
        *self.id_index.borrow_mut() = Some(index);
    }

    fn ensure_name_index(&self) {
        // `name` lookup is separate from `id` so a name-only miss does not build
        // the id candidate index and vice versa.
        if self.name_index.borrow().is_some() {
            return;
        }

        let mut index = NamedElementIndex::default();
        for node in self.dom.nodes() {
            let Some(name) = node.as_element().and_then(Element::name_attribute) else {
                continue;
            };
            Self::update_named_element_index(&mut index, node.id(), Some(name));
        }
        *self.name_index.borrow_mut() = Some(index);
    }

    fn first_current_named_candidate(
        &self,
        candidates: &NamedElementHandles,
        key: &str,
        read_value: impl Fn(&Element) -> Option<&str>,
    ) -> Option<DomHandle> {
        let document_handle = self.document_handle();
        candidates
            .iter()
            .copied()
            .filter(|handle| {
                self.node(*handle).is_some_and(|node| {
                    node.flags().in_document_tree()
                        && node.owner_document() == Some(document_handle)
                        && node
                            .as_element()
                            .and_then(&read_value)
                            .is_some_and(|value| value == key)
                })
            })
            .min_by(|left, right| self.compare_handles_in_document_order(*left, *right))
    }

    pub(super) fn compare_handles_in_document_order(
        &self,
        left: DomHandle,
        right: DomHandle,
    ) -> std::cmp::Ordering {
        let Some(left_node) = self.node(left) else {
            return std::cmp::Ordering::Greater;
        };
        let position = left_node.compare_document_position(&self.dom, right);
        if position & Node::DOCUMENT_POSITION_FOLLOWING != 0 {
            std::cmp::Ordering::Less
        } else if position & Node::DOCUMENT_POSITION_PRECEDING != 0 {
            std::cmp::Ordering::Greater
        } else {
            left.index().cmp(&right.index())
        }
    }

    /// Compare nodes in the order of a traversal that visits shadow children
    /// before light children. Ordinary document-position comparison treats
    /// different shadow trees as disconnected and cannot order these queries.
    pub fn compare_handles_in_shadow_including_tree_order(
        &self,
        left: DomHandle,
        right: DomHandle,
    ) -> std::cmp::Ordering {
        let ancestors = |handle| {
            let mut path = Vec::new();
            let mut current = Some(handle);
            while let Some(handle) = current {
                path.push(handle);
                current = self
                    .parent_node(handle)
                    .or_else(|| self.shadow_root_host(handle));
            }
            path.reverse();
            path
        };
        let left_path = ancestors(left);
        let right_path = ancestors(right);
        let common = left_path
            .iter()
            .zip(&right_path)
            .take_while(|(a, b)| a == b)
            .count();
        if common == 0 {
            return left.index().cmp(&right.index());
        }
        match (left_path.get(common), right_path.get(common)) {
            (Some(left), Some(right)) => {
                if self.is_shadow_root(*left) {
                    std::cmp::Ordering::Less
                } else if self.is_shadow_root(*right) {
                    std::cmp::Ordering::Greater
                } else {
                    self.compare_handles_in_document_order(*left, *right)
                }
            }
            _ => left_path.len().cmp(&right_path.len()),
        }
    }

    pub fn is_connected(&self, handle: DomHandle) -> bool {
        self.node(handle)
            .is_some_and(|node| node.flags().connected())
    }

    pub fn is_connected_to_document(&self, handle: DomHandle) -> bool {
        let Some(mut root) = self.root_node_handle(handle) else {
            return false;
        };
        loop {
            if self.node(root).is_some_and(Node::is_document) {
                return true;
            }
            if !self.is_shadow_root(root) {
                return false;
            }
            let Some(host) = self.shadow_root_host(root) else {
                return false;
            };
            let Some(outer_root) = self.root_node_handle(host) else {
                return false;
            };
            root = outer_root;
        }
    }

    pub fn active_element_handle(&self) -> Option<DomHandle> {
        self.active_element.get().filter(|handle| {
            self.node(*handle)
                .is_some_and(|node| node.is_element() && node.is_connected())
        })
    }

    pub fn set_active_element_handle(&self, handle: Option<DomHandle>) {
        if self.active_element.get() == handle {
            return;
        }
        self.active_element.set(handle);
        self.record_mutation(MutationScope::QueryState);
    }

    pub fn element_matches_focus(&self, handle: DomHandle) -> bool {
        let Some(active) = self.active_element_handle() else {
            return false;
        };
        if active == handle {
            return true;
        }
        let mut current = active;
        while let Some(root) = self.containing_shadow_root(current) {
            let Some(host) = self.shadow_root_host(root) else {
                return false;
            };
            if host == handle {
                return true;
            }
            current = host;
        }
        false
    }

    pub fn element_matches_focus_within(&self, handle: DomHandle) -> bool {
        let Some(active) = self.active_element_handle() else {
            return false;
        };
        let mut current = Some(active);
        while let Some(candidate) = current {
            if candidate == handle {
                return true;
            }
            let Some(parent) = self.node(candidate).and_then(Node::parent_node) else {
                return false;
            };
            current = if self.is_shadow_root(parent) {
                self.shadow_root_host(parent)
            } else {
                Some(parent)
            };
        }
        false
    }

    pub fn hovered_element_handles(&self) -> Vec<DomHandle> {
        self.hovered_elements
            .borrow()
            .iter()
            .copied()
            .filter(|handle| {
                self.node(*handle)
                    .is_some_and(|node| node.is_element() && node.is_connected())
            })
            .collect()
    }

    pub fn set_hovered_element_handles(&self, handles: Vec<DomHandle>) -> bool {
        let next = handles
            .into_iter()
            .filter(|handle| {
                self.node(*handle)
                    .is_some_and(|node| node.is_element() && node.is_connected())
            })
            .collect::<IndexSet<_>>();
        let mut hovered = self.hovered_elements.borrow_mut();
        if *hovered == next {
            return false;
        }
        *hovered = next;
        drop(hovered);
        self.record_mutation(MutationScope::QueryState);
        true
    }

    pub fn clear_hovered_element_handles(&self) {
        if self.hovered_elements.borrow().is_empty() {
            return;
        }
        self.hovered_elements.borrow_mut().clear();
        self.record_mutation(MutationScope::QueryState);
    }

    pub(super) fn prune_disconnected_hovered_elements(&self) {
        self.hovered_elements
            .borrow_mut()
            .retain(|handle| self.is_connected(*handle));
    }

    pub fn element_matches_hover(&self, handle: DomHandle) -> bool {
        self.is_connected(handle) && self.hovered_elements.borrow().contains(&handle)
    }
}
