impl PageVm {
    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn document_node_snapshot_for_object_id(
        &mut self,
        inspector_session_id: Option<&str>,
        object_id: &str,
        depth: i32,
        pierce: bool,
    ) -> Result<Option<DocumentNodeObjectSnapshot>> {
        let Some(handle) = self
            .vm_mut()
            .live_node_handle_for_runtime_object_id(inspector_session_id, object_id)?
        else {
            return Ok(None);
        };
        let snapshot = self.document_node_snapshot_for_live_handle_for_session(
            inspector_session_id,
            handle,
            depth,
            pierce,
            true,
            self.document_dom_agent_includes_whitespace(inspector_session_id),
        );
        Ok(snapshot)
    }

    pub(crate) fn document_node_exists_for_backend_node_id(
        &mut self,
        backend_node_id: u32,
    ) -> Result<bool> {
        let Some(key) = self.current_renderer_backend_node_key_for_id(backend_node_id) else {
            return Ok(false);
        };
        // The registry has validated physical node lifetime and document ownership.
        // Inspector identities also need their generated representation to exist.
        if key.inspector_identity.is_none() {
            return Ok(true);
        }
        Ok(self
            .document_node_snapshot_for_backend_node_id(backend_node_id, 0, false)?
            .is_some())
    }

    pub(crate) fn document_node_snapshot_for_backend_node_id(
        &mut self,
        backend_node_id: u32,
        depth: i32,
        pierce: bool,
    ) -> Result<Option<DocumentNodeObjectSnapshot>> {
        let Some(key) = self.current_renderer_backend_node_key_for_id(backend_node_id) else {
            return Ok(None);
        };
        let snapshot = match key.inspector_identity {
            None => self.document_node_snapshot_for_live_handle(key.handle, depth, pierce),
            Some(DocumentNodeInspectorIdentity::MarkerPseudoElement) => {
                self.document_marker_pseudo_element_snapshot_for_live_host(None, key.handle)
            }
            Some(identity @ DocumentNodeInspectorIdentity::UserAgentShadowTreeNode { .. }) => self
                .document_user_agent_shadow_node_snapshot_for_live_host(
                    None, key.handle, identity, depth, true,
                ),
        };
        Ok(snapshot)
    }

    pub(crate) fn document_node_snapshot_for_node_in_inspector_session(
        &mut self,
        inspector_session_id: Option<&str>,
        include_whitespace: bool,
        reference: RendererDomNodeReference,
        depth: i32,
        pierce: bool,
    ) -> Result<Option<DocumentNodeObjectSnapshot>> {
        let Some(backend_node_id) = self.backend_node_id_for_document_node_reference(reference)
        else {
            return Ok(None);
        };
        self.configure_document_dom_agent_session(inspector_session_id, include_whitespace);
        // Preserve the inspector identity on the backend key: snapshots also
        // represent pseudo-elements and user-agent shadow nodes.
        self.document_node_snapshot_for_backend_node_id_in_inspector_session(
            inspector_session_id,
            backend_node_id,
            depth,
            pierce,
        )
    }

    pub(crate) fn document_node_snapshot_for_backend_node_id_in_inspector_session(
        &mut self,
        inspector_session_id: Option<&str>,
        backend_node_id: u32,
        depth: i32,
        pierce: bool,
    ) -> Result<Option<DocumentNodeObjectSnapshot>> {
        let Some(key) = self.current_renderer_backend_node_key_for_id(backend_node_id) else {
            return Ok(None);
        };
        let include_whitespace = self.document_dom_agent_includes_whitespace(inspector_session_id);
        let snapshot = match key.inspector_identity {
            None => self.document_node_snapshot_for_live_handle_for_session(
                inspector_session_id,
                key.handle,
                depth,
                pierce,
                true,
                include_whitespace,
            ),
            Some(DocumentNodeInspectorIdentity::MarkerPseudoElement) => self
                .document_marker_pseudo_element_snapshot_for_live_host(
                    inspector_session_id,
                    key.handle,
                ),
            Some(identity @ DocumentNodeInspectorIdentity::UserAgentShadowTreeNode { .. }) => self
                .document_user_agent_shadow_node_snapshot_for_live_host(
                    inspector_session_id,
                    key.handle,
                    identity,
                    depth,
                    include_whitespace,
                ),
        };
        Ok(snapshot)
    }

    pub(crate) fn document_node_snapshot_for_document(
        &mut self,
        inspector_session_id: Option<&str>,
        depth: i32,
        pierce: bool,
    ) -> Option<DocumentNodeObjectSnapshot> {
        let handle = self
            .vm()
            .document_runtime
            .dom_host()
            .dom()
            .document_node_id();
        let snapshot = self.document_node_snapshot_for_live_handle_for_session(
            inspector_session_id,
            handle,
            depth,
            pierce,
            true,
            self.document_dom_agent_includes_whitespace(inspector_session_id),
        )?;
        self.mark_document_snapshot_children_requested(
            inspector_session_id,
            &snapshot.snapshot,
            depth,
        );
        Some(snapshot)
    }

    pub(crate) fn document_node_snapshots_for_dom_snapshot(
        &mut self,
        depth: i32,
        pierce: bool,
    ) -> Vec<DocumentNodeObjectSnapshot> {
        let mut snapshots = Vec::new();
        let document_handle = self
            .vm()
            .document_runtime
            .dom_host()
            .dom()
            .document_node_id();
        if let Some(root) = self.document_node_snapshot_for_live_handle_for_session(
            None,
            document_handle,
            depth,
            pierce,
            false,
            true,
        ) {
            snapshots.push(root);
        }

        let child_documents = self.vm().live_child_document_handles_in_snapshot_order();
        for (frame_id, owner_node_id, document_handle) in child_documents {
            if let Some(mut snapshot) = self.document_node_snapshot_for_live_handle_for_session(
                None,
                document_handle,
                depth,
                pierce,
                false,
                true,
            ) {
                snapshot.frame_id = Some(frame_id);
                snapshot.owner_node_id = Some(owner_node_id);
                snapshots.push(snapshot);
            }
        }
        snapshots
    }

    pub(crate) fn document_child_node_snapshot_events_for_live_handles(
        &mut self,
        inspector_session_id: Option<&str>,
        handles: &[DomHandle],
        depth: i32,
        pierce: bool,
    ) -> Option<RendererDocumentChildNodeSnapshotEvents> {
        let top_snapshot_node_id = self
            .vm()
            .document_runtime
            .dom_host()
            .dom()
            .document_node_id();
        let mut events = Vec::with_capacity(handles.len());
        for &handle in handles {
            let parent_backend_node_id = self.renderer_backend_node_id_for_live_handle(handle)?;
            let parent_frontend_node_id = self.document_frontend_node_id_for_backend_node_id(
                inspector_session_id,
                parent_backend_node_id,
            );
            let snapshots = self.live_document_child_node_snapshots_for_handle(
                inspector_session_id,
                handle,
                depth,
                pierce,
            )?;
            let child_count = snapshots.len();
            self.mark_document_node_children_requested(
                inspector_session_id,
                parent_backend_node_id,
                child_count,
            );
            for snapshot in &snapshots {
                self.mark_document_snapshot_children_requested(
                    inspector_session_id,
                    snapshot,
                    depth,
                );
            }
            events.push(RendererDocumentChildNodeSnapshotEvent {
                parent_frontend_node_id,
                snapshots,
            });
        }
        Some(RendererDocumentChildNodeSnapshotEvents {
            top_snapshot_node_id,
            events,
        })
    }

    pub(crate) fn document_child_node_snapshot_events_for_node(
        &mut self,
        inspector_session_id: Option<&str>,
        include_whitespace: bool,
        reference: RendererDomNodeReference,
        depth: i32,
        pierce: bool,
    ) -> Option<RendererDocumentChildNodeSnapshotEvents> {
        let backend_node_id = self.backend_node_id_for_document_node_reference(reference)?;
        self.configure_document_dom_agent_session(inspector_session_id, include_whitespace);
        let handle = self.live_handle_for_backend_node_id(backend_node_id)?;
        self.document_child_node_snapshot_events_for_live_handles(
            inspector_session_id,
            &[handle],
            depth,
            pierce,
        )
    }

    fn document_query_selector_node_path_snapshot_events(
        &mut self,
        inspector_session_id: Option<&str>,
        root: DomHandle,
        result_handles: &[DomHandle],
    ) -> Option<RendererDocumentChildNodeSnapshotEvents> {
        let top_snapshot_node_id = self
            .vm()
            .document_runtime
            .dom_host()
            .dom()
            .document_node_id();
        let mut events = Vec::new();

        for &result_handle in result_handles {
            let path = {
                let dom_host = self.vm().document_runtime.dom_host();
                let mut current = result_handle;
                let mut path = Vec::new();
                while current != root {
                    let parent = dom_host.dom().parent_node(current)?;
                    path.push(parent);
                    current = parent;
                }
                path.reverse();
                path
            };

            // Chromium's PushNodePathToFrontend exposes each previously
            // unrequested ancestor in root-to-leaf order. That guarantees a
            // query result is present in the frontend node map before the
            // command response returns, while shared paths are emitted once.
            for parent in path {
                let parent_backend_node_id =
                    self.renderer_backend_node_id_for_live_handle(parent)?;
                if self
                    .document_node_children_requested(inspector_session_id, parent_backend_node_id)
                {
                    continue;
                }
                let mut parent_events = self.document_child_node_snapshot_events_for_live_handles(
                    inspector_session_id,
                    &[parent],
                    0,
                    false,
                )?;
                events.append(&mut parent_events.events);
            }
        }

        Some(RendererDocumentChildNodeSnapshotEvents {
            top_snapshot_node_id,
            events,
        })
    }

    pub(crate) fn document_query_selector_for_document(
        &mut self,
        inspector_session_id: Option<&str>,
        selector: &str,
        multiple: bool,
    ) -> RendererDocumentQuerySelectorResolution {
        let root = self
            .vm()
            .document_runtime
            .dom_host()
            .dom()
            .document_node_id();
        self.document_query_selector_for_live_root_handle(
            inspector_session_id,
            root,
            selector,
            multiple,
        )
    }

    pub(crate) fn document_query_selector_for_live_root_handle(
        &mut self,
        inspector_session_id: Option<&str>,
        root: DomHandle,
        selector: &str,
        multiple: bool,
    ) -> RendererDocumentQuerySelectorResolution {
        let node_ids = {
            let dom_host = self.vm().document_runtime.dom_host();
            if dom_host.node(root).is_none() {
                return RendererDocumentQuerySelectorResolution::MissingRoot;
            }

            let engine = QueryEngine;
            let result = if root == dom_host.dom().document_node_id() {
                if multiple {
                    engine.query_selector_all_host(dom_host, selector)
                } else {
                    engine
                        .query_selector_host(dom_host, selector)
                        .map(|node_id| node_id.into_iter().collect())
                }
            } else if multiple {
                engine.query_selector_all_in_host(dom_host, root, selector)
            } else {
                engine
                    .query_selector_in_host(dom_host, root, selector)
                    .map(|node_id| node_id.into_iter().collect())
            };

            match result {
                Ok(node_ids) => node_ids,
                Err(error) => {
                    return RendererDocumentQuerySelectorResolution::InvalidSelector(
                        error.to_string(),
                    );
                }
            }
        };

        RendererDocumentQuerySelectorResolution::Found(
            self.query_selector_nodes_for_handles(inspector_session_id, node_ids),
        )
    }

    fn query_selector_nodes_for_handles(
        &mut self,
        inspector_session_id: Option<&str>,
        handles: Vec<DomHandle>,
    ) -> Vec<RendererDocumentQuerySelectorNode> {
        handles
            .into_iter()
            .filter_map(|handle| {
                let backend_node_id = self.renderer_backend_node_id_for_live_handle(handle)?;
                let frontend_node_id = self.document_frontend_node_id_for_backend_node_id(
                    inspector_session_id,
                    backend_node_id,
                );
                Some(RendererDocumentQuerySelectorNode {
                    live_node_id: handle,
                    frontend_node_id,
                    backend_node_id,
                })
            })
            .collect()
    }

    pub(crate) fn document_query_selector_for_node(
        &mut self,
        inspector_session_id: Option<&str>,
        include_whitespace: bool,
        reference: RendererDomNodeReference,
        selector: &str,
        multiple: bool,
    ) -> RendererDocumentQuerySelectorResolution {
        let Some(root_backend_node_id) =
            self.backend_node_id_for_document_node_reference(reference)
        else {
            return RendererDocumentQuerySelectorResolution::MissingRoot;
        };
        self.configure_document_dom_agent_session(inspector_session_id, include_whitespace);
        let Some(root) = self.live_handle_for_backend_node_id(root_backend_node_id) else {
            return RendererDocumentQuerySelectorResolution::MissingRoot;
        };
        self.document_query_selector_for_live_root_handle(
            inspector_session_id,
            root,
            selector,
            multiple,
        )
    }

    pub(crate) fn document_query_selector_for_child_frame_node(
        &mut self,
        inspector_session_id: Option<&str>,
        include_whitespace: bool,
        frame_id: &str,
        reference: RendererDomNodeReference,
        selector: &str,
        multiple: bool,
    ) -> RendererDocumentQuerySelectorResolution {
        let Some(root_backend_node_id) =
            self.backend_node_id_for_document_node_reference(reference)
        else {
            return RendererDocumentQuerySelectorResolution::MissingRoot;
        };
        self.configure_document_dom_agent_session(inspector_session_id, include_whitespace);
        let Some(document_handle) = self
            .vm()
            .child_browsing_context_document_handle_by_frame_id(frame_id)
        else {
            return RendererDocumentQuerySelectorResolution::MissingRoot;
        };
        let Some(root) = self.live_handle_for_backend_node_id(root_backend_node_id) else {
            return RendererDocumentQuerySelectorResolution::MissingRoot;
        };
        if !child_frame_document_contains_live_handle(
            self.vm().document_runtime.dom_host(),
            document_handle,
            root,
        ) {
            return RendererDocumentQuerySelectorResolution::MissingRoot;
        }

        self.document_query_selector_for_live_root_handle(
            inspector_session_id,
            root,
            selector,
            multiple,
        )
    }

    pub(crate) fn document_query_selector_with_child_node_snapshot_events_for_live_root_handle(
        &mut self,
        inspector_session_id: Option<&str>,
        root: DomHandle,
        selector: &str,
        multiple: bool,
    ) -> RendererDocumentQuerySelectorWithChildNodeSnapshotEvents {
        let query_selector_resolution = self.document_query_selector_for_live_root_handle(
            inspector_session_id,
            root,
            selector,
            multiple,
        );
        let result_handles = match &query_selector_resolution {
            RendererDocumentQuerySelectorResolution::Found(nodes) => nodes
                .iter()
                .map(|node| node.live_node_id)
                .collect::<Vec<_>>(),
            RendererDocumentQuerySelectorResolution::MissingRoot
            | RendererDocumentQuerySelectorResolution::InvalidSelector(_) => Vec::new(),
        };
        let child_node_snapshot_events = self.document_query_selector_node_path_snapshot_events(
            inspector_session_id,
            root,
            &result_handles,
        );
        RendererDocumentQuerySelectorWithChildNodeSnapshotEvents {
            child_node_snapshot_events,
            query_selector_resolution,
        }
    }

    pub(crate) fn document_query_selector_with_child_node_snapshot_events_for_node(
        &mut self,
        inspector_session_id: Option<&str>,
        include_whitespace: bool,
        reference: RendererDomNodeReference,
        selector: &str,
        multiple: bool,
    ) -> RendererDocumentQuerySelectorWithChildNodeSnapshotEvents {
        let Some(root_backend_node_id) =
            self.backend_node_id_for_document_node_reference(reference)
        else {
            return RendererDocumentQuerySelectorWithChildNodeSnapshotEvents {
                child_node_snapshot_events: None,
                query_selector_resolution: RendererDocumentQuerySelectorResolution::MissingRoot,
            };
        };
        self.configure_document_dom_agent_session(inspector_session_id, include_whitespace);
        let Some(root) = self.live_handle_for_backend_node_id(root_backend_node_id) else {
            return RendererDocumentQuerySelectorWithChildNodeSnapshotEvents {
                child_node_snapshot_events: None,
                query_selector_resolution: RendererDocumentQuerySelectorResolution::MissingRoot,
            };
        };
        self.document_query_selector_with_child_node_snapshot_events_for_live_root_handle(
            inspector_session_id,
            root,
            selector,
            multiple,
        )
    }

    fn live_document_child_node_snapshots_for_handle(
        &mut self,
        inspector_session_id: Option<&str>,
        handle: DomHandle,
        depth: i32,
        pierce: bool,
    ) -> Option<Vec<DocumentNodeSnapshot>> {
        let include_whitespace = self.document_dom_agent_includes_whitespace(inspector_session_id);
        let child_handles = {
            let dom_host = self.vm().document_runtime.dom_host();
            dom_host.node(handle)?;
            dom_host
                .child_handles(handle)
                .filter(|child| {
                    include_whitespace || !inspector_whitespace_text_node(dom_host, *child)
                })
                .collect::<Vec<_>>()
        };
        let mut snapshots = Vec::with_capacity(child_handles.len());
        for child_handle in child_handles {
            if let Some(mut snapshot) = live_inspector_document_node_snapshot(
                self.vm().document_runtime.dom_host(),
                child_handle,
                depth,
                Some(handle),
                pierce,
                include_whitespace,
            ) {
                self.project_generated_user_agent_shadow_roots(
                    &mut snapshot,
                    depth,
                    pierce,
                    include_whitespace,
                );
                self.project_generated_pseudo_elements(&mut snapshot);
                self.assign_renderer_dom_agent_ids_to_snapshot(
                    inspector_session_id,
                    &mut snapshot,
                    include_whitespace,
                );
                snapshots.push(snapshot);
            }
        }
        Some(snapshots)
    }

    fn document_node_snapshot_for_live_handle(
        &mut self,
        handle: DomHandle,
        depth: i32,
        pierce: bool,
    ) -> Option<DocumentNodeObjectSnapshot> {
        self.document_node_snapshot_for_live_handle_for_session(
            None, handle, depth, pierce, true, true,
        )
    }

    fn document_node_snapshot_for_live_handle_for_session(
        &mut self,
        inspector_session_id: Option<&str>,
        handle: DomHandle,
        depth: i32,
        pierce: bool,
        include_generated_user_agent_shadow_roots: bool,
        include_whitespace: bool,
    ) -> Option<DocumentNodeObjectSnapshot> {
        let frame_id = self.vm().child_frame_id_for_live_node_handle(handle);
        let node_path =
            live_document_node_path_for_handle(self.vm().document_runtime.dom_host(), handle);
        let mut snapshot = live_inspector_document_node_snapshot(
            self.vm().document_runtime.dom_host(),
            handle,
            depth,
            None,
            pierce,
            include_whitespace,
        );
        if let Some(snapshot) = snapshot.as_mut() {
            self.project_child_frame_content_documents(snapshot, depth, pierce, include_whitespace);
            if include_generated_user_agent_shadow_roots {
                self.project_generated_user_agent_shadow_roots(
                    snapshot,
                    depth,
                    pierce,
                    include_whitespace,
                );
            }
            self.project_generated_pseudo_elements(snapshot);
            self.assign_renderer_dom_agent_ids_to_snapshot(
                inspector_session_id,
                snapshot,
                include_whitespace,
            );
        }
        snapshot.map(|snapshot| DocumentNodeObjectSnapshot {
            frame_id,
            owner_node_id: None,
            node_path,
            snapshot,
        })
    }

    fn document_marker_pseudo_element_snapshot_for_live_host(
        &mut self,
        inspector_session_id: Option<&str>,
        host: DomHandle,
    ) -> Option<DocumentNodeObjectSnapshot> {
        if !self
            .vm()
            .marker_pseudo_element_is_generated_for_document_snapshot(host)
        {
            return None;
        }
        let frame_id = self.vm().child_frame_id_for_live_node_handle(host);
        let originating_element = live_document_node_snapshot(
            self.vm().document_runtime.dom_host(),
            host,
            0,
            None,
            false,
        )?;
        let mut snapshot = marker_pseudo_element_snapshot(&originating_element);
        self.assign_renderer_dom_agent_ids_to_snapshot(inspector_session_id, &mut snapshot, true);
        Some(DocumentNodeObjectSnapshot {
            frame_id,
            owner_node_id: None,
            node_path: None,
            snapshot,
        })
    }

    fn document_user_agent_shadow_node_snapshot_for_live_host(
        &mut self,
        inspector_session_id: Option<&str>,
        host: DomHandle,
        identity: DocumentNodeInspectorIdentity,
        depth: i32,
        include_whitespace: bool,
    ) -> Option<DocumentNodeObjectSnapshot> {
        let frame_id = self.vm().child_frame_id_for_live_node_handle(host);
        let originating_element = live_document_node_snapshot(
            self.vm().document_runtime.dom_host(),
            host,
            0,
            None,
            false,
        )?;
        let mut snapshot = user_agent_shadow_node_snapshot(
            self.vm().document_runtime.dom_host(),
            &originating_element,
            identity,
            depth,
            include_whitespace,
        )?;
        self.assign_renderer_dom_agent_ids_to_snapshot(
            inspector_session_id,
            &mut snapshot,
            include_whitespace,
        );
        Some(DocumentNodeObjectSnapshot {
            frame_id,
            owner_node_id: None,
            node_path: None,
            snapshot,
        })
    }

    fn project_child_frame_content_documents(
        &self,
        snapshot: &mut DocumentNodeSnapshot,
        depth: i32,
        pierce: bool,
        include_whitespace: bool,
    ) {
        if !pierce || depth == 0 {
            return;
        }
        let child_documents = self
            .vm()
            .live_child_document_handles_in_snapshot_order()
            .into_iter()
            .filter(|(_, owner_node_id, _)| {
                let vm = self.vm();
                let Some(child_document_url) =
                    vm.child_browsing_context_current_url(*owner_node_id)
                else {
                    return false;
                };
                child_content_document_belongs_to_top_target(
                    vm.document_runtime.document_url(),
                    &child_document_url,
                    vm.child_browsing_context_is_same_origin_with_top(*owner_node_id),
                    vm.child_browsing_context_has_opaque_origin(*owner_node_id),
                )
            })
            .map(|(_, owner_node_id, document_handle)| (owner_node_id, document_handle))
            .collect::<HashMap<_, _>>();
        if child_documents.is_empty() {
            return;
        }

        let dom_host = self.vm().document_runtime.dom_host();
        let mut stack = vec![(snapshot, depth)];
        while let Some((snapshot, depth)) = stack.pop() {
            let next_depth = if depth > 0 { depth - 1 } else { depth };
            if depth != 0
                && snapshot.is_element
                && snapshot.inspector_identity.is_none()
                && let Some(document_handle) = child_documents.get(&snapshot.node_id)
            {
                snapshot.associated = live_inspector_document_node_snapshot(
                    dom_host,
                    *document_handle,
                    next_depth,
                    None,
                    pierce,
                    include_whitespace,
                )
                .map(DocumentNodeAssociatedSnapshot::ContentDocument)
                .map(Box::new);
            }
            for pseudo_element in snapshot.pseudo_elements.iter_mut().rev() {
                stack.push((pseudo_element, next_depth));
            }
            for shadow_root in snapshot.shadow_roots.iter_mut().rev() {
                stack.push((shadow_root, next_depth));
            }
            if let Some(associated) = snapshot.associated.as_deref_mut() {
                stack.push((associated.node_mut(), next_depth));
            }
            for child in snapshot.children.iter_mut().rev() {
                stack.push((child, next_depth));
            }
        }
    }

    fn project_generated_user_agent_shadow_roots(
        &self,
        snapshot: &mut DocumentNodeSnapshot,
        depth: i32,
        pierce: bool,
        include_whitespace: bool,
    ) {
        let mut stack = vec![(snapshot, depth)];
        while let Some((snapshot, depth)) = stack.pop() {
            let next_depth = if depth > 0 { depth - 1 } else { depth };
            if snapshot.is_element
                && snapshot.inspector_identity.is_none()
                && let Some(shadow_root) = user_agent_shadow_root_snapshot(
                    self.vm().document_runtime.dom_host(),
                    snapshot,
                    if pierce && depth != 0 { next_depth } else { 0 },
                    include_whitespace,
                )
            {
                snapshot.shadow_roots.push(shadow_root);
            }
            for pseudo_element in snapshot.pseudo_elements.iter_mut().rev() {
                stack.push((pseudo_element, next_depth));
            }
            for shadow_root in snapshot.shadow_roots.iter_mut().rev() {
                stack.push((shadow_root, next_depth));
            }
            if let Some(associated) = snapshot.associated.as_deref_mut() {
                stack.push((associated.node_mut(), next_depth));
            }
            for child in snapshot.children.iter_mut().rev() {
                stack.push((child, next_depth));
            }
        }
    }

    fn project_generated_pseudo_elements(&self, snapshot: &mut DocumentNodeSnapshot) {
        let mut stack = vec![snapshot];
        while let Some(snapshot) = stack.pop() {
            if snapshot.is_element
                && snapshot.inspector_identity.is_none()
                && self
                    .vm()
                    .marker_pseudo_element_is_generated_for_document_snapshot(snapshot.node_id)
            {
                snapshot
                    .pseudo_elements
                    .push(marker_pseudo_element_snapshot(snapshot));
            }
            for pseudo_element in snapshot.pseudo_elements.iter_mut().rev() {
                stack.push(pseudo_element);
            }
            for shadow_root in snapshot.shadow_roots.iter_mut().rev() {
                stack.push(shadow_root);
            }
            if let Some(associated) = snapshot.associated.as_deref_mut() {
                stack.push(associated.node_mut());
            }
            for child in snapshot.children.iter_mut().rev() {
                stack.push(child);
            }
        }
    }

    pub(super) fn assign_renderer_dom_agent_ids_to_snapshot(
        &mut self,
        inspector_session_id: Option<&str>,
        snapshot: &mut DocumentNodeSnapshot,
        include_whitespace: bool,
    ) {
        let mut stack = vec![snapshot];
        while let Some(snapshot) = stack.pop() {
            let backend_node_id = if let Some(inspector_identity) = snapshot.inspector_identity {
                self.renderer_backend_node_id_for_inspector_node(
                    snapshot.node_id,
                    inspector_identity,
                )
            } else {
                self.renderer_backend_node_id_for_live_handle(snapshot.node_id)
            };
            if let Some(backend_node_id) = backend_node_id {
                let frontend_node_id = self
                    .document_frontend_node_id_for_backend_node_id_in_whitespace_projection(
                        inspector_session_id,
                        backend_node_id,
                        include_whitespace,
                        inspector_whitespace_text_snapshot(snapshot),
                    );
                snapshot.backend_node_id = Some(backend_node_id);
                snapshot.frontend_node_id = Some(frontend_node_id);
            }
            snapshot.frame_id = self
                .vm()
                .child_browsing_context_frame_id_by_owner_node_id(snapshot.node_id);
            snapshot.parent_frontend_node_id = if let Some(parent_identity) =
                snapshot.inspector_parent_identity
            {
                self.renderer_backend_node_id_for_inspector_node(snapshot.node_id, parent_identity)
                    .map(|parent_backend_node_id| {
                        self.document_frontend_node_id_for_backend_node_id(
                            inspector_session_id,
                            parent_backend_node_id,
                        )
                    })
            } else {
                snapshot.parent_id.and_then(|parent_id| {
                    self.renderer_backend_node_id_for_live_handle(parent_id)
                        .map(|parent_backend_node_id| {
                            self.document_frontend_node_id_for_backend_node_id(
                                inspector_session_id,
                                parent_backend_node_id,
                            )
                        })
                })
            };
            for pseudo_element in snapshot.pseudo_elements.iter_mut().rev() {
                stack.push(pseudo_element);
            }
            for shadow_root in snapshot.shadow_roots.iter_mut().rev() {
                stack.push(shadow_root);
            }
            if let Some(associated) = snapshot.associated.as_deref_mut() {
                stack.push(associated.node_mut());
            }
            for child in snapshot.children.iter_mut().rev() {
                stack.push(child);
            }
        }
    }

    pub(crate) fn backend_node_id_for_document_node_reference(
        &mut self,
        reference: RendererDomNodeReference,
    ) -> Option<u32> {
        let backend_node_id = match reference {
            RendererDomNodeReference::BackendNodeId(id) => id,
            RendererDomNodeReference::FrontendNodeId {
                inspector_session_id,
                frontend_node_id,
            } => match self
                .document_frontend_node_binding(inspector_session_id.as_deref(), frontend_node_id)
            {
                RendererDomFrontendNodeBindingResolution::BackendNodeId(id) => id,
                RendererDomFrontendNodeBindingResolution::NotFound => {
                    return None;
                }
            },
        };
        Some(backend_node_id)
    }

    pub(crate) fn live_handle_for_document_node_reference(
        &mut self,
        reference: RendererDomNodeReference,
    ) -> Option<DomHandle> {
        let backend_node_id = self.backend_node_id_for_document_node_reference(reference)?;
        self.live_handle_for_backend_node_id(backend_node_id)
    }

    pub(crate) fn document_node_attributes(
        &mut self,
        reference: RendererDomNodeReference,
    ) -> RendererDocumentNodeAttributesResolution {
        let Some(handle) = self.live_handle_for_document_node_reference(reference) else {
            return RendererDocumentNodeAttributesResolution::MissingNode;
        };
        let document = self.vm().document_runtime.dom_host().dom();
        let Some(node) = document.node(handle) else {
            return RendererDocumentNodeAttributesResolution::MissingNode;
        };
        let Some(element) = node.as_element() else {
            return RendererDocumentNodeAttributesResolution::NotElement;
        };
        let attributes = element
            .attributes()
            .iter()
            .map(|attribute| (attribute.name(), attribute.value().to_owned()))
            .collect();
        RendererDocumentNodeAttributesResolution::Found(attributes)
    }

    pub(crate) fn document_node_text_for_live_handle(
        &self,
        handle: DomHandle,
    ) -> RendererDocumentNodeTextResolution {
        let document = self.vm().document_runtime.dom_host().dom();
        match document.text_content(handle) {
            Some(text) => RendererDocumentNodeTextResolution::Found(text),
            None => RendererDocumentNodeTextResolution::MissingNode,
        }
    }

    pub(crate) fn document_node_text(
        &mut self,
        reference: RendererDomNodeReference,
    ) -> RendererDocumentNodeTextResolution {
        let Some(handle) = self.live_handle_for_document_node_reference(reference) else {
            return RendererDocumentNodeTextResolution::MissingNode;
        };
        self.document_node_text_for_live_handle(handle)
    }

    pub(crate) fn document_node_property_for_live_handle(
        &self,
        handle: DomHandle,
        name: &str,
    ) -> RendererDocumentNodePropertyResolution {
        let document = self.vm().document_runtime.dom_host().dom();
        let Some(node) = document.node(handle) else {
            return RendererDocumentNodePropertyResolution::MissingNode;
        };
        let Some(element) = node.as_element() else {
            return RendererDocumentNodePropertyResolution::NotElement;
        };

        let value = match name {
            "tagName" => json!(element.node_name()),
            "nodeName" => json!(node.node_name()),
            "localName" => json!(element.local_name()),
            "namespaceURI" => json!(element.namespace()),
            "id" => json!(element.attribute("id").unwrap_or_default()),
            "className" => json!(element.attribute("class").unwrap_or_default()),
            "name" => json!(element.attribute("name").unwrap_or_default()),
            "title" => json!(element.attribute("title").unwrap_or_default()),
            "role" => json!(element.attribute("role").unwrap_or_default()),
            "textContent" | "innerText" => json!(document.text_content(handle).unwrap_or_default()),
            "innerHTML" => json!(document.inner_html(handle).unwrap_or_default()),
            "outerHTML" => json!(document.outer_html(handle).unwrap_or_default()),
            "value" if element.is_html_input() || element.is_html_textarea() => {
                json!(element.input_value())
            }
            "value" if element.is_html_option() => json!(element.option_value(document, handle)),
            "value" if element.is_html_select() => json!(
                document
                    .select_selected_option_elements(handle)
                    .into_iter()
                    .next()
                    .and_then(|option_id| document
                        .node(option_id)
                        .and_then(|node| node.as_element())
                        .map(|option| option.option_value(document, option_id)))
                    .unwrap_or_default()
            ),
            "checked" if element.is_html_input() => json!(element.checked()),
            "selected" if element.is_html_option() => {
                json!(document.option_effectively_selected(handle))
            }
            "disabled" => json!(element.has_attribute("disabled")),
            "readOnly" => json!(element.has_attribute("readonly")),
            "multiple" => json!(element.has_attribute("multiple")),
            "href" | "src" | "type" | "alt" | "placeholder" => {
                json!(element.attribute(name).unwrap_or_default())
            }
            "htmlFor" => json!(element.attribute("for").unwrap_or_default()),
            _ => Value::Null,
        };

        RendererDocumentNodePropertyResolution::Found(value)
    }

    pub(crate) fn document_node_property(
        &mut self,
        reference: RendererDomNodeReference,
        name: &str,
    ) -> RendererDocumentNodePropertyResolution {
        let Some(handle) = self.live_handle_for_document_node_reference(reference) else {
            return RendererDocumentNodePropertyResolution::MissingNode;
        };
        self.document_node_property_for_live_handle(handle, name)
    }

    fn renderer_backend_node_id_map_for_document_handle(
        &mut self,
        document_handle: DomHandle,
    ) -> Option<HashMap<DomHandle, u32>> {
        let handles = {
            let dom_host = self.vm().document_runtime.dom_host();
            collect_shadow_including_document_handles(dom_host, document_handle)
        };
        Some(
            handles
                .into_iter()
                .filter_map(|handle| {
                    self.renderer_backend_node_id_for_live_handle(handle)
                        .map(|backend_node_id| (handle, backend_node_id))
                })
                .collect(),
        )
    }

    fn renderer_backend_node_id_map_for_owner_document(
        &mut self,
        handle: DomHandle,
    ) -> Option<HashMap<DomHandle, u32>> {
        let document_handle = {
            let dom_host = self.vm().document_runtime.dom_host();
            let handle = live_shadow_root_host_for_handle(dom_host, handle).unwrap_or(handle);
            dom_host.owner_document_handle(handle)?
        };
        self.renderer_backend_node_id_map_for_document_handle(document_handle)
    }
}
