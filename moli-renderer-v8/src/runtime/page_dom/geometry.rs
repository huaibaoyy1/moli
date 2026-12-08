impl PageVm {
    pub(crate) fn accessibility_tree_payloads_for_live_handle(
        &mut self,
        root_handle: DomHandle,
        max_depth: Option<i32>,
    ) -> Option<Vec<serde_json::Value>> {
        let backend_node_ids = self.renderer_backend_node_id_map_for_owner_document(root_handle)?;
        let payloads = {
            let mut backend_node_id_for_node = |node_id| backend_node_ids.get(&node_id).copied();
            let document = self.vm().document_runtime.dom_host().dom();
            document.node(root_handle)?;
            moli_dom::accessibility::accessibility_tree_payloads_for_document_with_backend_node_ids(
                document,
                root_handle,
                max_depth,
                &mut backend_node_id_for_node,
            )
        }?;
        Some(payloads)
    }

    pub(crate) fn accessibility_tree_payloads_for_document(
        &mut self,
        max_depth: Option<i32>,
    ) -> Option<Vec<serde_json::Value>> {
        let root_node_id = self
            .vm()
            .document_runtime
            .dom_host()
            .dom()
            .document_node_id();
        self.accessibility_tree_payloads_for_live_handle(root_node_id, max_depth)
    }

    pub(crate) fn accessibility_node_payload_for_live_handle(
        &mut self,
        handle: DomHandle,
    ) -> Option<serde_json::Value> {
        let backend_node_ids = self.renderer_backend_node_id_map_for_owner_document(handle)?;
        let payload = {
            let mut backend_node_id_for_node = |node_id| backend_node_ids.get(&node_id).copied();
            let document = self.vm().document_runtime.dom_host().dom();
            moli_dom::accessibility::accessibility_node_payload_for_document_with_backend_node_ids(
                document,
                handle,
                &mut backend_node_id_for_node,
            )?
        };
        Some(payload)
    }

    pub(crate) fn accessibility_node_payload_for_document(&mut self) -> Option<serde_json::Value> {
        let node_id = self
            .vm()
            .document_runtime
            .dom_host()
            .dom()
            .document_node_id();
        self.accessibility_node_payload_for_live_handle(node_id)
    }

    pub(crate) fn accessibility_tree_payloads_for_node(
        &mut self,
        reference: RendererDomNodeReference,
        max_depth: Option<i32>,
    ) -> Option<RendererAccessibilityPayloadsForObjectId> {
        self.accessibility_payloads_for_node(reference, |document, node_id, backend_node_ids| {
            document.node(node_id)?;
            let mut backend_node_id_for_node = |node_id| backend_node_ids.get(&node_id).copied();
            moli_dom::accessibility::accessibility_tree_payloads_for_document_with_backend_node_ids(
                document,
                node_id,
                max_depth,
                &mut backend_node_id_for_node,
            )
        })
    }

    pub(crate) fn accessibility_node_payload_for_node(
        &mut self,
        reference: RendererDomNodeReference,
    ) -> Option<RendererAccessibilityPayloadsForObjectId> {
        self.accessibility_payloads_for_node(reference, |document, node_id, backend_node_ids| {
            let mut backend_node_id_for_node = |node_id| backend_node_ids.get(&node_id).copied();
            moli_dom::accessibility::accessibility_node_payload_for_document_with_backend_node_ids(
                document,
                node_id,
                &mut backend_node_id_for_node,
            )
            .map(|payload| vec![payload])
        })
    }

    pub(crate) fn accessibility_node_and_ancestor_payloads_for_node(
        &mut self,
        reference: RendererDomNodeReference,
    ) -> Option<RendererAccessibilityPayloadsForObjectId> {
        self.accessibility_payloads_for_node(
            reference,
            |document, node_id, backend_node_ids| {
                document.node(node_id)?;
                let mut backend_node_id_for_node =
                    |node_id| backend_node_ids.get(&node_id).copied();
                moli_dom::accessibility::accessibility_node_and_ancestor_payloads_for_document_with_backend_node_ids(
                    document,
                    node_id,
                    &mut backend_node_id_for_node,
                )
            },
        )
    }

    pub(crate) fn accessibility_child_node_payloads_for_node(
        &mut self,
        reference: RendererDomNodeReference,
    ) -> Option<RendererAccessibilityPayloadsForObjectId> {
        self.accessibility_payloads_for_node(
            reference,
            |document, node_id, backend_node_ids| {
                document.node(node_id)?;
                let mut backend_node_id_for_node =
                    |node_id| backend_node_ids.get(&node_id).copied();
                moli_dom::accessibility::accessibility_child_node_payloads_for_document_with_backend_node_ids(
                    document,
                    node_id,
                    &mut backend_node_id_for_node,
                )
            },
        )
    }

    pub(crate) fn accessibility_partial_tree_payloads_for_node(
        &mut self,
        reference: RendererDomNodeReference,
        fetch_relatives: bool,
    ) -> Option<RendererAccessibilityPayloadsForObjectId> {
        self.accessibility_payloads_for_node(
            reference,
            |document, node_id, backend_node_ids| {
                let mut backend_node_id_for_node =
                    |node_id| backend_node_ids.get(&node_id).copied();
                moli_dom::accessibility::accessibility_partial_tree_payloads_for_document_with_backend_node_ids(
                    document,
                    node_id,
                    fetch_relatives,
                    &mut backend_node_id_for_node,
                )
            },
        )
    }

    fn accessibility_payloads_for_node(
        &mut self,
        reference: RendererDomNodeReference,
        build_payloads: impl FnOnce(
            &crate::dom::native::NativeDom,
            DomHandle,
            &HashMap<DomHandle, u32>,
        ) -> Option<Vec<serde_json::Value>>,
    ) -> Option<RendererAccessibilityPayloadsForObjectId> {
        let handle = self.live_handle_for_document_node_reference(reference)?;
        self.accessibility_payloads_for_live_handle(handle, build_payloads)
    }

    pub(crate) fn accessibility_tree_payloads_for_child_frame(
        &mut self,
        frame_id: &str,
        max_depth: Option<i32>,
    ) -> Option<RendererAccessibilityPayloadsForObjectId> {
        let document_handle = self
            .vm()
            .child_browsing_context_document_handle_by_frame_id(frame_id)?;
        let backend_node_ids =
            self.renderer_backend_node_id_map_for_document_handle(document_handle)?;
        let payloads = {
            let mut backend_node_id_for_node = |node_id| backend_node_ids.get(&node_id).copied();
            let document = self.vm().document_runtime.dom_host().dom();
            document.node(document_handle)?;
            moli_dom::accessibility::accessibility_tree_payloads_for_document_with_backend_node_ids(
                document,
                document_handle,
                max_depth,
                &mut backend_node_id_for_node,
            )
        };
        Some(RendererAccessibilityPayloadsForObjectId {
            frame_id: Some(frame_id.to_owned()),
            payloads,
        })
    }

    pub(crate) fn accessibility_node_payload_for_child_frame(
        &mut self,
        frame_id: &str,
    ) -> Option<RendererAccessibilityPayloadsForObjectId> {
        let document_handle = self
            .vm()
            .child_browsing_context_document_handle_by_frame_id(frame_id)?;
        let backend_node_ids =
            self.renderer_backend_node_id_map_for_document_handle(document_handle)?;
        let payload = {
            let mut backend_node_id_for_node = |node_id| backend_node_ids.get(&node_id).copied();
            let document = self.vm().document_runtime.dom_host().dom();
            moli_dom::accessibility::accessibility_node_payload_for_document_with_backend_node_ids(
                document,
                document_handle,
                &mut backend_node_id_for_node,
            )
        };
        let payloads = payload.map(|payload| vec![payload]);
        Some(RendererAccessibilityPayloadsForObjectId {
            frame_id: Some(frame_id.to_owned()),
            payloads,
        })
    }

    fn accessibility_payloads_for_live_handle(
        &mut self,
        handle: DomHandle,
        build_payloads: impl FnOnce(
            &crate::dom::native::NativeDom,
            DomHandle,
            &HashMap<DomHandle, u32>,
        ) -> Option<Vec<serde_json::Value>>,
    ) -> Option<RendererAccessibilityPayloadsForObjectId> {
        let frame_id = self.vm().child_frame_id_for_live_node_handle(handle);
        let backend_node_ids = self.renderer_backend_node_id_map_for_owner_document(handle)?;
        let payloads = {
            let document = self.vm().document_runtime.dom_host().dom();
            build_payloads(document, handle, &backend_node_ids)?
        };
        Some(RendererAccessibilityPayloadsForObjectId {
            frame_id,
            payloads: Some(payloads),
        })
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn accessibility_tree_payloads_for_object_id(
        &mut self,
        inspector_session_id: Option<&str>,
        object_id: &str,
    ) -> Result<Option<RendererAccessibilityPayloadsForObjectId>> {
        self.accessibility_payloads_for_object_id(
            inspector_session_id,
            object_id,
            |document, node_id, backend_node_ids| {
                document.node(node_id)?;
                let mut backend_node_id_for_node =
                    |node_id| backend_node_ids.get(&node_id).copied();
                moli_dom::accessibility::accessibility_tree_payloads_for_document_with_backend_node_ids(
                    document,
                    node_id,
                    None,
                    &mut backend_node_id_for_node,
                )
            },
        )
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn accessibility_node_and_ancestor_payloads_for_object_id(
        &mut self,
        inspector_session_id: Option<&str>,
        object_id: &str,
    ) -> Result<Option<RendererAccessibilityPayloadsForObjectId>> {
        self.accessibility_payloads_for_object_id(
            inspector_session_id,
            object_id,
            |document, node_id, backend_node_ids| {
                document.node(node_id)?;
                let mut backend_node_id_for_node =
                    |node_id| backend_node_ids.get(&node_id).copied();
                moli_dom::accessibility::accessibility_node_and_ancestor_payloads_for_document_with_backend_node_ids(
                    document,
                    node_id,
                    &mut backend_node_id_for_node,
                )
            },
        )
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn accessibility_partial_tree_payloads_for_object_id(
        &mut self,
        inspector_session_id: Option<&str>,
        object_id: &str,
        fetch_relatives: bool,
    ) -> Result<Option<RendererAccessibilityPayloadsForObjectId>> {
        self.accessibility_payloads_for_object_id(
            inspector_session_id,
            object_id,
            |document, node_id, backend_node_ids| {
                let mut backend_node_id_for_node =
                    |node_id| backend_node_ids.get(&node_id).copied();
                moli_dom::accessibility::accessibility_partial_tree_payloads_for_document_with_backend_node_ids(
                    document,
                    node_id,
                    fetch_relatives,
                    &mut backend_node_id_for_node,
                )
            },
        )
    }

    #[cfg(feature = "devtools-protocol")]
    fn accessibility_payloads_for_object_id(
        &mut self,
        inspector_session_id: Option<&str>,
        object_id: &str,
        build_payloads: impl FnOnce(
            &crate::dom::native::NativeDom,
            DomHandle,
            &HashMap<DomHandle, u32>,
        ) -> Option<Vec<serde_json::Value>>,
    ) -> Result<Option<RendererAccessibilityPayloadsForObjectId>> {
        let Some(handle) = self
            .vm_mut()
            .live_node_handle_for_runtime_object_id(inspector_session_id, object_id)?
        else {
            return Ok(None);
        };
        Ok(self.accessibility_payloads_for_live_handle(handle, build_payloads))
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn outer_html_for_object_id(
        &mut self,
        inspector_session_id: Option<&str>,
        object_id: &str,
        include_shadow_dom: bool,
    ) -> Result<Option<String>> {
        let Some(handle) = self
            .vm_mut()
            .live_node_handle_for_runtime_object_id(inspector_session_id, object_id)?
        else {
            return Ok(None);
        };
        Ok(self.outer_html_for_live_handle(handle, include_shadow_dom))
    }

    pub(crate) fn outer_html_for_node(
        &mut self,
        reference: RendererDomNodeReference,
        include_shadow_dom: bool,
    ) -> Result<Option<String>> {
        let Some(handle) = self.live_handle_for_document_node_reference(reference) else {
            return Ok(None);
        };
        Ok(self.outer_html_for_live_handle(handle, include_shadow_dom))
    }

    pub(crate) fn outer_html_for_document(&self, include_shadow_dom: bool) -> Option<String> {
        let handle = self.vm().document_runtime.dom_host().document_handle();
        self.outer_html_for_live_handle(handle, include_shadow_dom)
    }

    fn outer_html_for_live_handle(
        &self,
        handle: DomHandle,
        include_shadow_dom: bool,
    ) -> Option<String> {
        self.vm()
            .outer_html_for_live_node_handle(handle, include_shadow_dom)
    }

    pub(crate) fn serialize_html(&self) -> String {
        self.vm()
            .document_runtime
            .dom_host()
            .dom()
            .serialize_document()
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn client_rect_for_object_id(
        &mut self,
        inspector_session_id: Option<&str>,
        object_id: &str,
    ) -> Result<Option<RendererDocumentNodeClientRect>> {
        let Some(handle) = self
            .vm_mut()
            .live_node_handle_for_runtime_object_id(inspector_session_id, object_id)?
        else {
            return Ok(None);
        };
        self.client_rect_for_live_node_handle(handle)
    }

    pub(crate) fn client_rect_for_backend_node_id(
        &mut self,
        backend_node_id: u32,
    ) -> Result<Option<RendererDocumentNodeClientRect>> {
        let Some(handle) = self.live_handle_for_backend_node_id(backend_node_id) else {
            return Ok(None);
        };
        self.client_rect_for_live_node_handle(handle)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn document_geometry_for_object_id(
        &mut self,
        inspector_session_id: Option<&str>,
        object_id: &str,
    ) -> Result<Option<RendererDocumentNodeGeometry>> {
        let Some(handle) = self
            .vm_mut()
            .live_node_handle_for_runtime_object_id(inspector_session_id, object_id)?
        else {
            return Ok(None);
        };
        self.document_geometry_for_live_node_handle(handle)
            .map(Some)
    }

    pub(crate) fn document_geometry_for_node(
        &mut self,
        reference: RendererDomNodeReference,
    ) -> Result<Option<RendererDocumentNodeGeometry>> {
        let Some(handle) = self.live_handle_for_document_node_reference(reference) else {
            return Ok(None);
        };
        self.document_geometry_for_live_node_handle(handle)
            .map(Some)
    }

    fn document_geometry_for_live_node_handle(
        &mut self,
        handle: DomHandle,
    ) -> Result<RendererDocumentNodeGeometry> {
        let (is_element, is_text, document) = {
            let host = self.vm().document_runtime.dom_host();
            let Some(node) = host.node(handle) else {
                return Ok(RendererDocumentNodeGeometry::NoLayoutObject);
            };
            let Some(document) = host.owner_document_handle(handle) else {
                return Ok(RendererDocumentNodeGeometry::NoLayoutObject);
            };
            (node.is_element(), node.is_text(), document)
        };
        if !is_element && !is_text {
            return Ok(RendererDocumentNodeGeometry::NotElement);
        }

        let answers = self
            .vm_mut()
            .observable_geometry_batch_for_document(
                document,
                &moli_layout::LayoutQueryBatch::new(vec![
                    moli_layout::LayoutQuery::BoxModel { source: handle },
                    moli_layout::LayoutQuery::ContentQuads { source: handle },
                    moli_layout::LayoutQuery::ElementMetrics { source: handle },
                ]),
            )
            .map_err(|error| anyhow::anyhow!("failed to resolve document geometry: {error}"))?;
        let mut answers = answers.answers.into_iter();
        let Some(moli_layout::LayoutQueryAnswer::BoxModel(box_model)) = answers.next() else {
            return Err(anyhow::anyhow!(
                "geometry provider returned a mismatched box-model answer"
            ));
        };
        let Some(moli_layout::LayoutQueryAnswer::ContentQuads(content_quads)) = answers.next()
        else {
            return Err(anyhow::anyhow!(
                "geometry provider returned a mismatched content-quads answer"
            ));
        };
        let Some(moli_layout::LayoutQueryAnswer::ElementMetrics(element_metrics)) = answers.next()
        else {
            return Err(anyhow::anyhow!(
                "geometry provider returned a mismatched element-metrics answer"
            ));
        };
        let mut composed_quads = Vec::new();
        if let Some(model) = box_model {
            composed_quads.extend([model.content, model.padding, model.border, model.margin]);
        }
        let model_quad_count = composed_quads.len();
        composed_quads.extend(content_quads);
        self.vm_mut()
            .compose_layout_quads_to_top(document, &mut composed_quads)
            .map_err(|error| anyhow::anyhow!("failed to compose frame geometry: {error}"))?;
        let content_quads = composed_quads[model_quad_count..]
            .iter()
            .copied()
            .map(renderer_geometry_quad)
            .collect();

        if !is_element {
            return Ok(RendererDocumentNodeGeometry::FoundNonElement { content_quads });
        }
        let (Some(_), Some(element_metrics)) = (box_model, element_metrics) else {
            return Ok(RendererDocumentNodeGeometry::NoLayoutObject);
        };
        let [content, padding, border, margin] = composed_quads[..model_quad_count] else {
            return Err(anyhow::anyhow!(
                "geometry provider returned an incomplete box model"
            ));
        };
        Ok(RendererDocumentNodeGeometry::FoundElement {
            box_model: Box::new(RendererDocumentBoxModel {
                content: renderer_geometry_quad(content),
                padding: renderer_geometry_quad(padding),
                border: renderer_geometry_quad(border),
                margin: renderer_geometry_quad(margin),
                width: rounded_css_integer(element_metrics.offset_size.width),
                height: rounded_css_integer(element_metrics.offset_size.height),
            }),
            content_quads,
        })
    }

    pub(crate) fn document_hit_test(
        &mut self,
        inspector_session_id: Option<&str>,
        x: f64,
        y: f64,
        include_user_agent_shadow_dom: bool,
        ignore_pointer_events_none: bool,
    ) -> Result<Option<RendererDocumentHitTestResult>> {
        // Generated UA shadow nodes are inspector projections rather than
        // layout sources, so their layout hit is already the live host.
        let _ = include_user_agent_shadow_dom;
        let hit = self
            .vm_mut()
            .observable_deep_hit_test_for_current_document(
                moli_layout::LayoutPoint::new(x as f32, y as f32),
                ignore_pointer_events_none,
            )
            .map_err(|error| anyhow::anyhow!("failed to hit test document: {error}"))?;
        let Some(mut handle) = hit else {
            return Ok(None);
        };
        loop {
            let Some(node) = self.vm().document_runtime.dom_host().node(handle) else {
                return Ok(None);
            };
            if node.is_element() {
                break;
            }
            let Some(parent) = node.parent_node() else {
                return Ok(None);
            };
            handle = parent;
        }
        let frame_id = self.vm().child_frame_id_for_live_node_handle(handle);
        let Some(node) = self.document_node_reference_for_live_handle(inspector_session_id, handle)
        else {
            return Ok(None);
        };
        Ok(Some(RendererDocumentHitTestResult { node, frame_id }))
    }

    fn client_rect_for_live_node_handle(
        &mut self,
        handle: DomHandle,
    ) -> Result<Option<RendererDocumentNodeClientRect>> {
        let Some((is_element, is_text)) = self
            .vm()
            .document_runtime
            .dom_host()
            .node(handle)
            .map(|node| (node.is_element(), node.is_text()))
        else {
            return Ok(None);
        };
        let rect = self
            .vm_mut()
            .client_rect_for_live_node_handle(handle)
            .map_err(|error| anyhow::anyhow!("failed to resolve client rect: {error}"))?;
        if is_element {
            Ok(rect.map(RendererDocumentNodeClientRect::Found))
        } else if is_text {
            Ok(rect.map(RendererDocumentNodeClientRect::FoundNonElement))
        } else {
            Ok(Some(RendererDocumentNodeClientRect::NotElement))
        }
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn node_has_geometry_for_object_id(
        &mut self,
        inspector_session_id: Option<&str>,
        object_id: &str,
    ) -> Result<Option<bool>> {
        let Some(handle) = self
            .vm_mut()
            .live_node_handle_for_runtime_object_id(inspector_session_id, object_id)?
        else {
            return Ok(None);
        };
        self.node_has_geometry_for_live_node_handle(handle)
    }

    pub(crate) fn node_has_geometry_for_backend_node_id(
        &mut self,
        backend_node_id: u32,
    ) -> Result<Option<bool>> {
        let Some(handle) = self.live_handle_for_backend_node_id(backend_node_id) else {
            return Ok(None);
        };
        self.node_has_geometry_for_live_node_handle(handle)
    }

    #[cfg(feature = "devtools-protocol")]
    pub(crate) fn scroll_node_into_view_if_needed_for_object_id(
        &mut self,
        inspector_session_id: Option<&str>,
        object_id: &str,
        rect: Option<moli_page_types::DomScrollIntoViewRect>,
    ) -> Result<RendererScrollIntoViewResult> {
        let Some(handle) = self
            .vm_mut()
            .live_node_handle_for_runtime_object_id(inspector_session_id, object_id)?
        else {
            return Ok(RendererScrollIntoViewResult::NodeNotFound);
        };
        self.vm_mut()
            .scroll_live_node_handle_into_view_if_needed(handle, rect)
    }

    pub(crate) fn scroll_node_into_view_if_needed(
        &mut self,
        reference: RendererDomNodeReference,
        rect: Option<moli_page_types::DomScrollIntoViewRect>,
    ) -> Result<RendererScrollIntoViewResult> {
        let Some(handle) = self.live_handle_for_document_node_reference(reference) else {
            return Ok(RendererScrollIntoViewResult::NodeNotFound);
        };
        self.vm_mut()
            .scroll_live_node_handle_into_view_if_needed(handle, rect)
    }

    fn node_has_geometry_for_live_node_handle(
        &mut self,
        handle: DomHandle,
    ) -> Result<Option<bool>> {
        let Some((is_document, is_geometry_node, document)) = self
            .vm()
            .document_runtime
            .dom_host()
            .node(handle)
            .and_then(|node| {
                Some((
                    node.is_document(),
                    node.is_element() || node.is_text(),
                    self.vm()
                        .document_runtime
                        .dom_host()
                        .owner_document_handle(handle)?,
                ))
            })
        else {
            return Ok(None);
        };
        if is_document {
            return Ok(Some(true));
        }
        if !is_geometry_node {
            return Ok(Some(false));
        }
        let answer = self
            .vm()
            .observable_geometry_query_for_document(
                document,
                &moli_layout::LayoutQuery::ClientRects { source: handle },
            )
            .map_err(|error| anyhow::anyhow!("failed to test node geometry: {error}"))?;
        let moli_layout::LayoutQueryAnswer::ClientRects(rects) = answer else {
            return Err(anyhow::anyhow!(
                "geometry provider returned a mismatched client-rects answer"
            ));
        };
        Ok(Some(!rects.is_empty()))
    }

    pub(crate) fn document_frontend_node_ids_for_backend_node_ids(
        &mut self,
        inspector_session_id: Option<&str>,
        backend_node_ids: &[u32],
    ) -> RendererDocumentFrontendNodeIdsResolution {
        let include_whitespace = self.document_dom_agent_includes_whitespace(inspector_session_id);
        let document_handle = self
            .vm()
            .document_runtime
            .dom_host()
            .dom()
            .document_node_id();
        let Some(document_backend_node_id) =
            self.renderer_backend_node_id_for_live_handle(document_handle)
        else {
            return RendererDocumentFrontendNodeIdsResolution::DocumentNotBound;
        };
        if !self.document_has_frontend_node_id_for_backend_node_id(
            inspector_session_id,
            document_backend_node_id,
        ) {
            return RendererDocumentFrontendNodeIdsResolution::DocumentNotBound;
        }

        RendererDocumentFrontendNodeIdsResolution::Found(
            backend_node_ids
                .iter()
                .map(|backend_node_id| {
                    let handle = self.live_handle_for_backend_node_id(*backend_node_id)?;
                    let backend_node_id = self.renderer_backend_node_id_for_live_handle(handle)?;
                    let is_whitespace_text = inspector_whitespace_text_node(
                        self.vm().document_runtime.dom_host(),
                        handle,
                    );
                    Some(self
                        .document_frontend_node_id_for_backend_node_id_in_whitespace_projection(
                            inspector_session_id,
                            backend_node_id,
                            include_whitespace,
                            is_whitespace_text,
                        ))
                })
                .collect(),
        )
    }

    pub(crate) fn child_frame_owner_node_reference_by_frame_id(
        &mut self,
        inspector_session_id: Option<&str>,
        frame_id: &str,
    ) -> Option<RendererDocumentNodeReference> {
        let handle = self
            .vm()
            .child_browsing_context_owner_node_id_by_frame_id(frame_id)?;
        self.document_node_reference_for_live_handle(inspector_session_id, handle)
    }

    pub(crate) fn child_frame_document_root_node_reference_by_frame_id(
        &mut self,
        inspector_session_id: Option<&str>,
        frame_id: &str,
    ) -> Option<RendererDocumentNodeReference> {
        let handle = self
            .vm()
            .child_browsing_context_document_handle_by_frame_id(frame_id)?;
        self.document_node_reference_for_live_handle(inspector_session_id, handle)
    }

    fn document_node_reference_for_live_handle(
        &mut self,
        inspector_session_id: Option<&str>,
        handle: DomHandle,
    ) -> Option<RendererDocumentNodeReference> {
        let backend_node_id = self.renderer_backend_node_id_for_live_handle(handle)?;
        let node_id = self
            .document_frontend_node_id_for_backend_node_id(inspector_session_id, backend_node_id);
        Some(RendererDocumentNodeReference {
            node_id,
            backend_node_id,
        })
    }

    pub(super) fn live_handle_for_backend_node_id(
        &mut self,
        backend_node_id: u32,
    ) -> Option<DomHandle> {
        self.live_handle_for_renderer_backend_node_id(backend_node_id)
    }
}
