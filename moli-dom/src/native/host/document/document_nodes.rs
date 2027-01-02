impl DomHost {
    pub fn resolve_node(&self, node_id: NodeId) -> Option<DomHandle> {
        self.node(node_id).map(|_| node_id)
    }

    pub fn document_element_handle(&self) -> Option<DomHandle> {
        self.dom.document_element_handle()
    }

    pub fn document_head_handle(&self) -> Option<DomHandle> {
        self.dom.document_head_handle()
    }

    pub fn document_head_handle_for_document(
        &self,
        document_handle: DomHandle,
    ) -> Option<DomHandle> {
        self.dom.document_head_handle_for_document(document_handle)
    }

    /// 当前文档的 body 或 frameset。
    pub fn document_body_or_frameset_handle(&self) -> Option<DomHandle> {
        self.dom.document_body_or_frameset_handle()
    }

    pub fn document_body_handle(&self) -> Option<DomHandle> {
        self.dom.document_body_handle()
    }

    pub fn document_body_handle_for_document(
        &self,
        document_handle: DomHandle,
    ) -> Option<DomHandle> {
        self.dom
            .node(document_handle)?
            .as_document()?
            .body_handle(&self.dom, document_handle)
    }

    pub fn child_handles(&self, handle: DomHandle) -> impl Iterator<Item = DomHandle> + '_ {
        self.dom.child_ids(handle)
    }

    pub fn child_handles_reversed(
        &self,
        handle: DomHandle,
    ) -> impl Iterator<Item = DomHandle> + '_ {
        self.dom.child_ids_reversed(handle)
    }

    pub fn find_child(
        &self,
        handle: DomHandle,
        predicate: impl FnMut(DomHandle) -> bool,
    ) -> Option<DomHandle> {
        self.dom.find_child(handle, predicate)
    }

    pub fn nth_child(&self, handle: DomHandle, index: usize) -> Option<DomHandle> {
        self.child_handles(handle).nth(index)
    }

    pub fn child_index(&self, parent: DomHandle, child: DomHandle) -> Option<usize> {
        self.dom.child_index(parent, child)
    }

    pub fn first_child(&self, handle: DomHandle) -> Option<DomHandle> {
        self.dom.first_child(handle)
    }

    pub fn next_sibling(&self, handle: DomHandle) -> Option<DomHandle> {
        self.dom.next_sibling(handle)
    }

    pub fn clear_document_contents(&mut self) {
        let document_children = self
            .child_handles(self.document_handle())
            .collect::<Vec<_>>();
        for child in document_children {
            self.dom.detach_from_parent(child);
        }
        self.update_document_target_from_url(self.document_handle());
    }

    pub fn reset_html_document_shell(&mut self) {
        // A document-stream replacement removes the old document element from
        // the Document, but it does not dismantle that detached subtree. Old
        // node wrappers must continue to observe their original parent/child
        // relationships, as in Blink's Document::open/SetContent path.
        self.clear_document_contents();

        let document_element = self.create_element("html");
        let head = self.create_element("head");
        let body = self.create_element("body");

        let _ = self.append_child(self.document_handle(), document_element);
        let _ = self.append_child(document_element, head);
        let _ = self.append_child(document_element, body);
    }

    pub fn ensure_html_document_shell(&mut self) -> Option<DomHandle> {
        let document_element = match self.document_element_handle() {
            Some(document_element) => document_element,
            None => {
                let html = self
                    .create_element_ns(Some("http://www.w3.org/1999/xhtml"), "html")
                    .expect("valid HTML element");
                let head = self
                    .create_element_ns(Some("http://www.w3.org/1999/xhtml"), "head")
                    .expect("valid HTML element");
                let body = self
                    .create_element_ns(Some("http://www.w3.org/1999/xhtml"), "body")
                    .expect("valid HTML element");
                let _ = self.append_child(self.document_handle(), html);
                let _ = self.append_child(html, head);
                let _ = self.append_child(html, body);
                return Some(body);
            }
        };

        if !self.is_html_element_named(document_element, "html") {
            return None;
        }

        let body = self.ensure_html_document_body()?;
        if self.document_head_handle().is_none() {
            let head = self
                .create_element_ns(Some("http://www.w3.org/1999/xhtml"), "head")
                .expect("valid HTML element");
            let _ = self.insert_before(document_element, head, Some(body));
        }
        Some(body)
    }

    pub fn ensure_html_document_body(&mut self) -> Option<DomHandle> {
        if let Some(body) = self.document_body_handle() {
            return Some(body);
        }
        let document_element = self.document_element_handle()?;
        if !self.is_html_element_named(document_element, "html") {
            return None;
        }
        if self
            .child_handles(document_element)
            .any(|child| self.is_html_element_named(child, "frameset"))
        {
            return None;
        }

        let body = self
            .create_element_ns(Some("http://www.w3.org/1999/xhtml"), "body")
            .expect("valid HTML element");
        let _ = self.append_child(document_element, body);
        Some(body)
    }

    pub fn element_by_id(&self, id: &str) -> Option<HostElementSnapshot> {
        let handle = self.element_handle_by_id(id)?;
        let NodeData::Element(_) = self.node(handle)?.data() else {
            return None;
        };
        Some(HostElementSnapshot {
            text_content: self.text_content(handle).unwrap_or_default(),
        })
    }

    pub fn element_handle_by_id(&self, id: &str) -> Option<DomHandle> {
        self.ensure_id_index();
        self.id_index
            .borrow()
            .as_ref()
            .and_then(|index| index.handles_by_value.get(id))
            .and_then(|handles| self.first_current_named_candidate(handles, id, Element::id))
    }

    /// 取 `root`（Document 或 ShadowRoot）这棵树里 id 等于 `id` 的元素，按树顺序排列，不含下级 shadow 树。
    ///
    /// 同名候选（含其他树和离树节点）超过 `limit` 个时返回 `None`：逐个回溯祖先会比遍历整棵树更慢，
    /// 由调用方改走整树匹配。
    pub fn elements_with_id_in_tree(
        &self,
        root: DomHandle,
        id: &str,
        limit: usize,
    ) -> Option<Vec<DomHandle>> {
        self.ensure_id_index();
        let index = self.id_index.borrow();
        let Some(candidates) = index
            .as_ref()
            .and_then(|index| index.handles_by_value.get(id))
        else {
            return Some(Vec::new());
        };
        if candidates.iter().count() > limit {
            return None;
        }
        let mut handles = candidates
            .iter()
            .copied()
            .filter(|handle| {
                self.node(*handle)
                    .and_then(Node::as_element)
                    .is_some_and(|element| element.id() == Some(id))
                    && self.root_node_handle(*handle) == Some(root)
            })
            .collect();
        self.sort_handles_in_tree_order(root, &mut handles);
        Some(handles)
    }

    pub fn element_handle_by_name(&self, name: &str) -> Option<DomHandle> {
        self.ensure_name_index();
        self.name_index
            .borrow()
            .as_ref()
            .and_then(|index| index.handles_by_value.get(name))
            .and_then(|handles| {
                self.first_current_named_candidate(handles, name, Element::name_attribute)
            })
    }

    /// Whether any current element can match this legacy named-property key.
    ///
    /// This is deliberately independent of connectivity and document/tree scope:
    /// callers may use a miss to avoid a traversal, but must still validate the
    /// owner and scope on a hit. Reuse the incrementally maintained named indexes
    /// rather than caching misses (custom-element upgrades can change eligibility
    /// without changing an element's id or name).
    pub fn has_element_with_named_item_key(&self, key: &str) -> bool {
        self.visit_element_candidates_by_id_or_name(key, |handle| {
            if self
                .node(handle)
                .and_then(Node::as_element)
                .is_some_and(|element| element.matches_named_item_key(key))
            {
                std::ops::ControlFlow::Break(())
            } else {
                std::ops::ControlFlow::Continue(())
            }
        })
        .is_break()
    }

    /// Visit current id/name candidates once each, without restricting document,
    /// connectivity, or tree scope. Callers supply their eligibility rules and
    /// sort accepted nodes if needed. Breaking avoids building a result list or
    /// inspecting the remaining candidates for existence-only queries.
    pub fn visit_element_candidates_by_id_or_name<B>(
        &self,
        key: &str,
        mut visit: impl FnMut(DomHandle) -> std::ops::ControlFlow<B>,
    ) -> std::ops::ControlFlow<B> {
        if key.is_empty() {
            return std::ops::ControlFlow::Continue(());
        }
        self.ensure_id_index();
        self.ensure_name_index();
        let ids = self.id_index.borrow();
        let names = self.name_index.borrow();
        let ids = ids
            .as_ref()
            .and_then(|index| index.handles_by_value.get(key));
        let names = names
            .as_ref()
            .and_then(|index| index.handles_by_value.get(key));
        let candidates = ids.into_iter().flat_map(NamedElementHandles::iter).chain(
            names
                .into_iter()
                .flat_map(NamedElementHandles::iter)
                .filter(|handle| ids.is_none_or(|ids| !ids.contains(handle))),
        );
        for &handle in candidates {
            if self
                .node(handle)
                .and_then(Node::as_element)
                .is_some_and(|element| {
                    element.id() == Some(key) || element.name_attribute() == Some(key)
                })
            {
                visit(handle)?;
            }
        }
        std::ops::ControlFlow::Continue(())
    }

    pub fn element_handles_by_id_or_name_matching(
        &self,
        key: &str,
        mut accepts_name: impl FnMut(DomHandle) -> bool,
    ) -> Vec<DomHandle> {
        let document_handle = self.document_handle();
        let mut matches = Vec::new();
        let _ = self.visit_element_candidates_by_id_or_name(key, |handle| {
            if self.node(handle).is_some_and(|node| {
                node.flags().in_document_tree()
                    && node.owner_document() == Some(document_handle)
                    && node.as_element().is_some_and(|element| {
                        element.id() == Some(key)
                            || (element.name_attribute() == Some(key) && accepts_name(handle))
                    })
            }) {
                matches.push(handle);
            }
            std::ops::ControlFlow::<()>::Continue(())
        });
        matches.sort_by(|left, right| self.compare_handles_in_document_order(*left, *right));
        matches
    }

    pub fn element_handles_by_id_or_name_matching_in_subtree(
        &self,
        root: DomHandle,
        key: &str,
        mut accepts_name: impl FnMut(DomHandle) -> bool,
    ) -> Vec<DomHandle> {
        if root == self.document_handle() {
            return self.element_handles_by_id_or_name_matching(key, accepts_name);
        }

        let mut matches = Vec::new();
        let mut stack = vec![root];
        while let Some(handle) = stack.pop() {
            if self
                .node(handle)
                .and_then(Node::as_element)
                .is_some_and(|element| {
                    element.id() == Some(key)
                        || (element.name_attribute() == Some(key) && accepts_name(handle))
                })
            {
                matches.push(handle);
            }
            let children = self.child_handles(handle).collect::<Vec<_>>();
            stack.extend(children.into_iter().rev());
        }
        matches
    }

    /// 在指定文档的文档树（不含 shadow tree）中查 id 或 name 等于 `key` 的元素，按文档顺序返回。
    /// 走全局 id/name 索引，主文档和同一 DomHost 内的子文档都不遍历整棵树；未命中时只有两次哈希查找。
    /// `accepts(handle, by_id, by_name, has_name)` 决定是否收录：by_id/by_name 表示哪个属性等于 key，
    /// has_name 表示元素带非空 name 属性（HTML 规则中 img 仅在带 name 时按 id 暴露）。
    pub fn element_handles_by_id_or_name_in_document(
        &self,
        document: DomHandle,
        key: &str,
        mut accepts: impl FnMut(DomHandle, bool, bool, bool) -> bool,
    ) -> Vec<DomHandle> {
        let mut matches = Vec::new();
        let _ = self.visit_element_candidates_by_id_or_name(key, |handle| {
            let accepted = self.node(handle).is_some_and(|node| {
                node.flags().in_document_tree()
                    && node.owner_document() == Some(document)
                    && node.as_element().is_some_and(|element| {
                        let name = element.name_attribute();
                        accepts(
                            handle,
                            element.id() == Some(key),
                            name == Some(key),
                            name.is_some_and(|name| !name.is_empty()),
                        )
                    })
            });
            if accepted {
                matches.push(handle);
            }
            std::ops::ControlFlow::<()>::Continue(())
        });
        matches.sort_by(|left, right| self.compare_handles_in_document_order(*left, *right));
        matches
    }

    /// 按文档顺序列出指定文档树中元素贡献的 id/name 键（去重，保留首次出现）。
    /// `accepts(handle, by_id, by_name, has_name)` 与 [`Self::element_handles_by_id_or_name_in_document`] 含义相同，
    /// 每个键单独询问一次（按 name 询问时 by_name=true，按 id 询问时 by_id=true）。
    /// 调用注意：会遍历整棵文档树，只用于枚举（如 `Object.keys(document)`），不要放在取值路径上。
    pub fn element_id_or_name_keys_in_document(
        &self,
        document: DomHandle,
        mut accepts: impl FnMut(DomHandle, bool, bool, bool) -> bool,
    ) -> Vec<String> {
        let mut keys = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let mut stack = vec![document];
        while let Some(handle) = stack.pop() {
            if let Some(element) = self.node(handle).and_then(Node::as_element) {
                let name = element.name_attribute().filter(|name| !name.is_empty());
                let has_name = name.is_some();
                if let Some(name) = name
                    && accepts(handle, false, true, has_name)
                    && seen.insert(name.to_owned())
                {
                    keys.push(name.to_owned());
                }
                if let Some(id) = element.id().filter(|id| !id.is_empty())
                    && accepts(handle, true, false, has_name)
                    && seen.insert(id.to_owned())
                {
                    keys.push(id.to_owned());
                }
            }
            let children = self.child_handles(handle).collect::<Vec<_>>();
            stack.extend(children.into_iter().rev());
        }
        keys
    }

    pub fn element_handle_by_id_in_subtree(&self, root: DomHandle, id: &str) -> Option<DomHandle> {
        if root == self.document_handle() {
            return self.element_handle_by_id(id);
        }
        self.element_handle_in_subtree(root, |element| element.id() == Some(id))
    }

    pub fn element_handle_by_name_in_subtree(
        &self,
        root: DomHandle,
        name: &str,
    ) -> Option<DomHandle> {
        if root == self.document_handle() {
            return self.element_handle_by_name(name);
        }
        self.element_handle_in_subtree(root, |element| element.attribute("name") == Some(name))
    }

    fn element_handle_in_subtree(
        &self,
        root: DomHandle,
        mut matches: impl FnMut(&Element) -> bool,
    ) -> Option<DomHandle> {
        let mut stack = vec![root];
        while let Some(handle) = stack.pop() {
            if self
                .node(handle)
                .and_then(Node::as_element)
                .is_some_and(&mut matches)
            {
                return Some(handle);
            }
            let children = self.child_handles(handle).collect::<Vec<_>>();
            stack.extend(children.into_iter().rev());
        }
        None
    }

    pub fn document_url(&self) -> Option<&Url> {
        self.document_url_for_handle(self.document_handle())
    }

    pub fn document_url_for_handle(&self, document_handle: DomHandle) -> Option<&Url> {
        self.node(document_handle)
            .and_then(Node::as_document)
            .map(|document| document.url())
    }

    pub fn document_content_type_for_handle(&self, document_handle: DomHandle) -> Option<&str> {
        self.node(document_handle)
            .and_then(Node::as_document)
            .map(|document| document.content_type())
    }

    pub fn document_quirks_mode_for_handle(
        &self,
        document_handle: DomHandle,
    ) -> Option<selectors::matching::QuirksMode> {
        self.node(document_handle)
            .and_then(Node::as_document)
            .map(Document::quirks_mode)
    }

    pub fn document_design_mode_enabled_for_handle(
        &self,
        document_handle: DomHandle,
    ) -> Option<bool> {
        self.node(document_handle)
            .and_then(Node::as_document)
            .map(Document::design_mode_enabled)
    }

    pub fn set_document_design_mode_enabled_for_handle(
        &mut self,
        document_handle: DomHandle,
        design_mode_enabled: bool,
    ) -> bool {
        let Some(document) = self
            .node_mut(document_handle)
            .and_then(|node| node.data_mut().as_document_mut())
        else {
            return false;
        };
        if document.design_mode_enabled() == design_mode_enabled {
            return false;
        }
        document.set_design_mode_enabled(design_mode_enabled);
        self.record_mutation(MutationScope::QueryState);
        true
    }

    pub fn document_base_url(&self) -> Option<Url> {
        self.document_base_url_for_handle(self.document_handle())
    }

    pub fn document_base_url_for_handle(&self, document_handle: DomHandle) -> Option<Url> {
        self.node(document_handle)
            .and_then(Node::as_document)
            .map(|document| document.base_url().clone())
    }

    pub fn document_base_target_for_handle(&self, document_handle: DomHandle) -> Option<&str> {
        self.node(document_handle)
            .and_then(Node::as_document)
            .and_then(Document::base_target)
    }

    pub fn document_base_target(&self) -> Option<&str> {
        self.document_base_target_for_handle(self.document_handle())
    }

    pub fn document_ready_state(&self) -> Option<DocumentReadyState> {
        self.document_ready_state_for_handle(self.document_handle())
    }

    pub fn document_ready_state_for_handle(
        &self,
        document_handle: DomHandle,
    ) -> Option<DocumentReadyState> {
        self.node(document_handle)
            .and_then(Node::as_document)
            .map(|document| document.ready_state())
    }

    pub fn document_default_language_for_handle(&self, document_handle: DomHandle) -> Option<&str> {
        self.node(document_handle)
            .and_then(Node::as_document)
            .and_then(|document| document.default_language())
    }

    pub fn document_source_last_modified_for_handle(
        &self,
        document_handle: DomHandle,
    ) -> Option<f64> {
        self.node(document_handle)
            .and_then(Node::as_document)
            .and_then(Document::source_last_modified_ms)
    }

    pub fn document_default_language_for_node(&self, handle: DomHandle) -> Option<String> {
        let document_handle = self.owner_document_handle(handle)?;
        self.document_meta_default_language_for_handle(document_handle)
            .or_else(|| {
                self.document_default_language_for_handle(document_handle)
                    .map(str::to_owned)
            })
    }

    fn document_meta_default_language_for_handle(
        &self,
        document_handle: DomHandle,
    ) -> Option<String> {
        let head = self
            .node(document_handle)
            .and_then(Node::as_document)
            .and_then(|document| document.head_handle(self.dom(), document_handle))?;
        for child in self.child_handles(head) {
            let Some(element) = self.node(child).and_then(Node::as_element) else {
                continue;
            };
            if !element.is_html_element("meta") {
                continue;
            }
            let Some(http_equiv) = element.attribute("http-equiv") else {
                continue;
            };
            if !http_equiv.eq_ignore_ascii_case("content-language") {
                continue;
            }
            let Some(content) = element.attribute("content") else {
                continue;
            };
            if let Some(language) = Self::single_content_language_value(content) {
                return Some(language);
            }
        }
        None
    }

    fn single_content_language_value(value: &str) -> Option<String> {
        let value = value.trim();
        if value.is_empty() || value.contains(',') {
            return None;
        }
        value
            .split('-')
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_alphanumeric()))
            .then(|| value.to_ascii_lowercase())
    }

    pub fn set_document_url(&mut self, url: Url) -> bool {
        self.set_document_url_for_handle(self.document_handle(), url)
    }

    pub fn set_document_url_for_handle(&mut self, document_handle: DomHandle, url: Url) -> bool {
        let Some(document) = self
            .node_mut(document_handle)
            .and_then(|node| node.data_mut().as_document_mut())
        else {
            return false;
        };
        if document.url() == &url {
            return false;
        }
        document.set_url(url);
        self.dom.process_base_element(document_handle, true);
        self.record_mutation(MutationScope::LocalState);
        self.update_document_target_from_url(document_handle);
        true
    }

    pub fn set_document_fallback_base_url_for_handle(
        &mut self,
        document_handle: DomHandle,
        fallback_base_url: Option<Url>,
    ) -> bool {
        let Some(document) = self
            .node_mut(document_handle)
            .and_then(|node| node.data_mut().as_document_mut())
        else {
            return false;
        };
        if !document.set_fallback_base_url(fallback_base_url) {
            return false;
        }
        self.dom.process_base_element(document_handle, true);
        self.record_mutation(MutationScope::LocalState);
        true
    }

    pub fn set_document_content_type_for_handle(
        &mut self,
        document_handle: DomHandle,
        content_type: impl Into<String>,
    ) -> bool {
        let Some(document) = self
            .node_mut(document_handle)
            .and_then(|node| node.data_mut().as_document_mut())
        else {
            return false;
        };
        let content_type = content_type.into();
        if document.content_type() == content_type {
            return false;
        }
        document.set_content_type(content_type);
        self.record_mutation(MutationScope::LocalState);
        true
    }

    pub fn set_document_default_language_for_handle(
        &mut self,
        document_handle: DomHandle,
        language: Option<String>,
    ) -> bool {
        let Some(document) = self
            .node_mut(document_handle)
            .and_then(|node| node.data_mut().as_document_mut())
        else {
            return false;
        };
        if document.default_language() == language.as_deref() {
            return false;
        }
        document.set_default_language(language);
        self.record_mutation(MutationScope::QueryState);
        true
    }

    pub fn set_document_source_last_modified_for_handle(
        &mut self,
        document_handle: DomHandle,
        timestamp_ms: Option<f64>,
    ) -> bool {
        let Some(document) = self
            .node_mut(document_handle)
            .and_then(|node| node.data_mut().as_document_mut())
        else {
            return false;
        };
        if document.source_last_modified_ms() == timestamp_ms {
            return false;
        }
        document.set_source_last_modified_ms(timestamp_ms);
        self.record_mutation(MutationScope::QueryState);
        true
    }

    pub fn document_target_element(&self, document_handle: DomHandle) -> Option<DomHandle> {
        let target = self
            .node(document_handle)
            .and_then(Node::as_document)
            .and_then(Document::css_target)?;
        let target_node = self.node(target)?;
        (target_node.is_element() && target_node.owner_document() == Some(document_handle))
            .then_some(target)
    }

    pub fn set_document_target_element(
        &mut self,
        document_handle: DomHandle,
        target: Option<DomHandle>,
    ) -> bool {
        let target = target.filter(|handle| {
            self.node(*handle).is_some_and(|node| {
                node.is_element() && node.owner_document() == Some(document_handle)
            })
        });
        let Some(document) = self
            .node_mut(document_handle)
            .and_then(|node| node.data_mut().as_document_mut())
        else {
            return false;
        };
        let changed = document.set_css_target(target);
        if changed {
            self.record_mutation(MutationScope::QueryState);
        }
        changed
    }

    pub fn element_matches_target(&self, handle: DomHandle) -> bool {
        let Some(node) = self.node(handle).filter(|node| node.is_element()) else {
            return false;
        };
        let Some(document_handle) = node.owner_document() else {
            return false;
        };
        self.document_target_element(document_handle) == Some(handle)
    }

    pub fn update_document_target_from_url(&mut self, document_handle: DomHandle) -> bool {
        let target = self.resolve_document_target_from_url(document_handle);
        self.set_document_target_element(document_handle, target)
    }

    pub fn update_all_document_targets_from_url(&mut self) {
        let documents: Vec<_> = self
            .dom
            .nodes()
            .iter()
            .filter(|node| node.is_document())
            .map(Node::id)
            .collect();
        for document in documents {
            self.update_document_target_from_url(document);
        }
    }

    fn update_owner_document_target_for_node(&mut self, handle: DomHandle) {
        if let Some(document_handle) = self.owner_document_handle(handle) {
            self.update_document_target_from_url(document_handle);
        }
    }

    pub(super) fn update_target_after_indicated_part_mutation(&mut self, handle: DomHandle) {
        self.update_owner_document_target_for_node(handle);
    }

    fn resolve_document_target_from_url(&self, document_handle: DomHandle) -> Option<DomHandle> {
        let fragment = self
            .node(document_handle)
            .and_then(Node::as_document)
            .and_then(|document| document.url().fragment())?;
        if fragment.is_empty() {
            return None;
        }
        if let Some(target) = self.find_document_anchor(document_handle, fragment) {
            return Some(target);
        }
        let decoded = percent_decode_str(fragment)
            .decode_utf8_lossy()
            .into_owned();
        if decoded.eq_ignore_ascii_case("top") {
            return None;
        }
        self.find_document_anchor(document_handle, &decoded)
    }

    fn find_document_anchor(&self, document_handle: DomHandle, name: &str) -> Option<DomHandle> {
        if name.is_empty() || !self.node(document_handle).is_some_and(Node::is_document) {
            return None;
        }
        let elements = self.collect_matching_elements(document_handle, false, |_| true);
        if let Some(handle) = elements.iter().copied().find(|handle| {
            self.node(*handle)
                .and_then(Node::as_element)
                .and_then(Element::id)
                .is_some_and(|id| id == name)
        }) {
            return Some(handle);
        }
        elements.into_iter().find(|handle| {
            self.node(*handle)
                .and_then(Node::as_element)
                .is_some_and(|element| {
                    element.is_html_element("a") && element.name_attribute() == Some(name)
                })
        })
    }

    pub fn set_document_ready_state(&mut self, state: DocumentReadyState) -> bool {
        self.set_document_ready_state_for_handle(self.document_handle(), state)
    }

    pub fn set_document_ready_state_for_handle(
        &mut self,
        document_handle: DomHandle,
        state: DocumentReadyState,
    ) -> bool {
        let Some(document) = self
            .node_mut(document_handle)
            .and_then(|node| node.data_mut().as_document_mut())
        else {
            return false;
        };
        if document.ready_state() == state {
            return false;
        }
        document.set_ready_state(state);
        self.record_mutation(MutationScope::LocalState);
        true
    }

    pub fn child_nodes(&self, handle: DomHandle) -> Option<Vec<DomHandle>> {
        self.node(handle)?;
        Some(self.child_handles(handle).collect())
    }

    pub fn create_element_without_attributes_for_document(
        &mut self,
        document_handle: DomHandle,
        local_name: String,
        namespace: String,
        prefix: Option<String>,
    ) -> DomHandle {
        self.allocate_element_for_document(document_handle, local_name, namespace, prefix, false)
    }

    pub(super) fn allocate_element_for_document(
        &mut self,
        document_handle: DomHandle,
        local_name: String,
        namespace: String,
        prefix: Option<String>,
        parser_created: bool,
    ) -> DomHandle {
        let is_template = namespace == "http://www.w3.org/1999/xhtml" && local_name == "template";
        let is_child_browsing_context_host_candidate =
            is_html_frame_owner_candidate(&local_name, &namespace);
        let element = if parser_created {
            Element::new_parser_created(local_name, namespace, prefix, Vec::new())
        } else {
            Element::new(local_name, namespace, prefix, Vec::new())
        };
        let node_id = self.dom.create_node(
            NodeData::Element(element),
            Some(document_handle),
            false,
            false,
        );
        if let Some(node) = self.node_mut(node_id) {
            node.set_parser_created(parser_created);
        }
        self.record_element_query_index_candidate(node_id);
        if is_child_browsing_context_host_candidate {
            let mut candidates = self.child_browsing_context_host_candidates.borrow_mut();
            if !candidates.contains(&node_id) {
                candidates.push(node_id);
            }
        }

        if is_template {
            let template_contents = self
                .dom
                .create_template_contents_fragment_for_document(document_handle, Some(node_id));
            if let Some(element) = self
                .node_mut(node_id)
                .and_then(|node| node.data_mut().as_element_mut())
            {
                element.set_template_contents(Some(template_contents));
            }
        }

        node_id
    }

    pub fn create_element(&mut self, local_name: &str) -> DomHandle {
        let handle = self.dom.create_element(local_name);
        self.record_element_query_index_candidate(handle);
        self.record_child_browsing_context_host_candidate_if_needed(handle, local_name, "");
        handle
    }

    pub fn create_element_ns(
        &mut self,
        namespace: Option<&str>,
        qualified_name: &str,
    ) -> Option<DomHandle> {
        let handle = self.dom.create_element_ns(namespace, qualified_name)?;
        self.record_element_query_index_candidate(handle);
        let (_, local_name) = super::super::split_qualified_name(qualified_name)?;
        self.record_child_browsing_context_host_candidate_if_needed(
            handle,
            local_name,
            namespace.unwrap_or_default(),
        );
        Some(handle)
    }

    pub fn create_element_with_parts(
        &mut self,
        namespace: Option<&str>,
        prefix: Option<&str>,
        local_name: &str,
    ) -> DomHandle {
        let handle = self
            .dom
            .create_element_with_parts(namespace, prefix, local_name);
        self.record_element_query_index_candidate(handle);
        self.record_child_browsing_context_host_candidate_if_needed(
            handle,
            local_name,
            namespace.unwrap_or_default(),
        );
        handle
    }

    pub fn child_browsing_context_host_candidate_handles(&self) -> Vec<DomHandle> {
        self.child_browsing_context_host_candidates
            .borrow()
            .iter()
            .copied()
            .filter(|handle| self.node(*handle).is_some())
            .collect()
    }

    pub fn child_browsing_context_host_candidate_handles_in_subtree_in_document_order(
        &self,
        root: DomHandle,
    ) -> Vec<DomHandle> {
        let Some(root_node) = self.node(root) else {
            return Vec::new();
        };
        let mut handles = self
            .child_browsing_context_host_candidates
            .borrow()
            .iter()
            .copied()
            .filter(|handle| {
                self.is_child_browsing_context_host_candidate(*handle)
                    && root_node.contains(&self.dom, *handle)
            })
            .collect::<Vec<_>>();
        handles.sort_unstable_by(|left, right| {
            let Some(left_node) = self.node(*left) else {
                return std::cmp::Ordering::Greater;
            };
            let position = left_node.compare_document_position(&self.dom, *right);
            if position & Node::DOCUMENT_POSITION_FOLLOWING != 0 {
                std::cmp::Ordering::Less
            } else if position & Node::DOCUMENT_POSITION_PRECEDING != 0 {
                std::cmp::Ordering::Greater
            } else {
                left.index().cmp(&right.index())
            }
        });
        handles.dedup();
        handles
    }

    pub fn compact_child_browsing_context_host_candidates(&self) {
        let mut seen = std::collections::HashSet::new();
        self.child_browsing_context_host_candidates
            .borrow_mut()
            .retain(|handle| {
                self.is_connected(*handle)
                    && self.is_child_browsing_context_host_candidate(*handle)
                    && seen.insert(*handle)
            });
    }

    fn rebuild_child_browsing_context_host_candidates(&self) {
        *self.child_browsing_context_host_candidates.borrow_mut() = self
            .dom
            .nodes()
            .iter()
            .map(Node::id)
            .filter(|handle| self.is_child_browsing_context_host_candidate(*handle))
            .collect();
    }

    pub(super) fn record_child_browsing_context_host_candidate_if_needed(
        &self,
        handle: DomHandle,
        local_name: &str,
        namespace: &str,
    ) {
        if is_html_frame_owner_candidate(local_name, namespace) {
            let mut candidates = self.child_browsing_context_host_candidates.borrow_mut();
            if !candidates.contains(&handle) {
                candidates.push(handle);
            }
        }
    }

    pub(super) fn record_inserted_subtree_candidates_in_subtrees(
        &self,
        roots: &[DomHandle],
    ) -> Vec<DomHandle> {
        let record_query_candidates = self.id_index.borrow().is_some()
            || self.name_index.borrow().is_some()
            || self.element_query_index.borrow().has_materialized_index();
        let mut shadow_hosts = Vec::new();
        let mut stack = roots.iter().rev().copied().collect::<Vec<_>>();
        while let Some(handle) = stack.pop() {
            if record_query_candidates {
                self.record_named_index_candidate(handle);
                self.record_element_query_index_candidate(handle);
            }
            if let Some(element) = self.node(handle).and_then(Node::as_element) {
                self.record_child_browsing_context_host_candidate_if_needed(
                    handle,
                    element.local_name(),
                    element.namespace(),
                );
            }
            if self.shadow_root_handle(handle).is_some() {
                shadow_hosts.push(handle);
            }
            let mut child = self.first_child(handle);
            while let Some(handle) = child {
                stack.push(handle);
                child = self.next_sibling(handle);
            }
        }
        shadow_hosts
    }

    fn is_child_browsing_context_host_candidate(&self, handle: DomHandle) -> bool {
        self.node(handle)
            .and_then(Node::as_element)
            .is_some_and(|element| {
                is_html_frame_owner_candidate(element.local_name(), element.namespace())
            })
    }

    pub fn create_text_node(&mut self, data: &str) -> DomHandle {
        self.dom.create_text_node(data)
    }

    pub fn create_text_node_for_document(
        &mut self,
        document_handle: DomHandle,
        data: &str,
    ) -> DomHandle {
        self.dom
            .create_text_node_for_document(document_handle, data)
    }

    pub fn create_cdata_section(&mut self, data: &str) -> DomHandle {
        self.dom.create_cdata_section(data)
    }

    pub fn create_cdata_section_for_document(
        &mut self,
        document_handle: DomHandle,
        data: &str,
    ) -> DomHandle {
        self.dom
            .create_cdata_section_for_document(document_handle, data)
    }

    pub fn create_comment(&mut self, data: &str) -> DomHandle {
        self.dom.create_comment(data)
    }

    pub fn create_comment_for_document(
        &mut self,
        document_handle: DomHandle,
        data: &str,
    ) -> DomHandle {
        self.dom.create_comment_for_document(document_handle, data)
    }

    pub fn create_document_type(
        &mut self,
        name: &str,
        public_id: &str,
        system_id: &str,
    ) -> DomHandle {
        self.dom
            .create_document_type(name.to_owned(), public_id.to_owned(), system_id.to_owned())
    }

    pub fn create_document_type_for_document(
        &mut self,
        document_handle: DomHandle,
        name: &str,
        public_id: &str,
        system_id: &str,
    ) -> DomHandle {
        self.dom.create_document_type_for_document(
            document_handle,
            name.to_owned(),
            public_id.to_owned(),
            system_id.to_owned(),
        )
    }

    pub fn create_document(&mut self, url: url::Url) -> DomHandle {
        self.dom.create_document(url)
    }

    /// Keep the retired Document and its nodes addressable while admitting a
    /// fresh main Document into the same LocalWindow's DOM arena.
    pub fn replace_main_document(&mut self, document: &Document) -> DomHandle {
        self.active_element.set(None);
        self.hovered_elements.borrow_mut().clear();
        let handle = self.dom.replace_main_document(document);
        self.record_mutation(MutationScope::QueryState);
        handle
    }

    pub fn create_document_fragment(&mut self) -> DomHandle {
        self.dom.create_document_fragment()
    }

    pub fn create_document_fragment_for_document(
        &mut self,
        document_handle: DomHandle,
    ) -> DomHandle {
        self.dom
            .create_document_fragment_for_document(document_handle)
    }

    pub fn create_processing_instruction_for_document(
        &mut self,
        document_handle: DomHandle,
        target: &str,
        data: &str,
    ) -> DomHandle {
        self.dom
            .create_processing_instruction_for_document(document_handle, target, data)
    }

    pub fn create_processing_instruction(&mut self, target: &str, data: &str) -> DomHandle {
        self.dom.create_processing_instruction(target, data)
    }
}
