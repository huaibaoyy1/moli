use super::*;

impl Page {
    pub fn finish_computed_style_properties(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<Vec<(String, String)>>> {
        expect_page_reply!(
            self.finish_page_command(completion),
            "computed style page command",
            "computed style properties",
            RendererPageReply::ComputedStyleProperties(properties) => Ok(properties),
        )
    }

    pub fn start_scroll_node_into_view_if_needed(
        &self,
        reference: RendererDomNodeReference,
        rect: Option<moli_page_types::DomScrollIntoViewRect>,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::ScrollNodeIntoViewIfNeeded { reference, rect })
    }

    pub fn start_scroll_backend_node_into_view_if_needed(
        &self,
        backend_node_id: u32,
        rect: Option<moli_page_types::DomScrollIntoViewRect>,
    ) -> Result<PendingPageCommand> {
        self.start_scroll_node_into_view_if_needed(
            RendererDomNodeReference::BackendNodeId(backend_node_id),
            rect,
        )
    }

    pub fn start_node_has_geometry_for_backend_node_id(
        &self,
        backend_node_id: u32,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::NodeHasGeometryForBackendNodeId {
            backend_node_id,
        })
    }

    pub fn finish_node_has_geometry_for_backend_node_id(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<bool>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "node has geometry backend node id page command",
            "an optional bool reply",
            RendererPageReply::OptionalBool(has_geometry) => Ok(has_geometry),
        )
    }

    pub fn finish_scroll_node_into_view_if_needed(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<super::super::RendererScrollIntoViewResult> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "scroll document node into view page command",
            "a scroll-into-view reply",
            RendererPageReply::ScrollIntoViewResult(result) => Ok(result),
        )
    }

    pub fn start_client_rect_for_backend_node_id(
        &self,
        backend_node_id: u32,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::ClientRectForBackendNodeId { backend_node_id })
    }

    pub fn finish_client_rect_for_backend_node_id(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<DocumentNodeClientRectResolution>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "client rect backend node id page command",
            "an optional document node client rect reply",
            RendererPageReply::OptionalDocumentNodeClientRect(rect) => Ok(rect.map(|rect| match rect {
                RendererDocumentNodeClientRect::Found(rect) => {
                    DocumentNodeClientRectResolution::Found(rect.into())
                }
                RendererDocumentNodeClientRect::FoundNonElement(rect) => {
                    DocumentNodeClientRectResolution::FoundNonElement(rect.into())
                }
                RendererDocumentNodeClientRect::NotElement => {
                    DocumentNodeClientRectResolution::NotElement
                }
            })),
        )
    }

    pub fn start_document_geometry_for_node(
        &self,
        reference: RendererDomNodeReference,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentGeometryForNode { reference })
    }

    pub fn start_document_geometry_for_backend_node_id(
        &self,
        backend_node_id: u32,
    ) -> Result<PendingPageCommand> {
        self.start_document_geometry_for_node(RendererDomNodeReference::BackendNodeId(
            backend_node_id,
        ))
    }

    pub fn finish_document_geometry_for_backend_node_id(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<RendererDocumentNodeGeometry>> {
        self.finish_document_geometry_for_node(completion)
    }

    pub fn finish_document_geometry_for_node(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<RendererDocumentNodeGeometry>> {
        self.finish_document_geometry(completion, "document geometry node page command")
    }

    /// 结算本页几何命令；completion携带原结果，operation标记错误上下文，返回可选几何；命令或解码失败向外传播，仅同组命令调用。
    pub(super) fn finish_document_geometry(
        &mut self,
        completion: CompletedPageCommand,
        operation: &str,
    ) -> Result<Option<RendererDocumentNodeGeometry>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            operation,
            "an optional document node geometry reply",
            RendererPageReply::OptionalDocumentNodeGeometry(geometry) => Ok(geometry),
        )
    }

    pub fn start_document_hit_test(
        &self,
        inspector_session_id: Option<String>,
        x: f64,
        y: f64,
        include_user_agent_shadow_dom: bool,
        ignore_pointer_events_none: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentHitTest {
            inspector_session_id,
            x,
            y,
            include_user_agent_shadow_dom,
            ignore_pointer_events_none,
        })
    }

    pub fn finish_document_hit_test(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<RendererDocumentHitTestResult>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "document hit-test page command",
            "an optional document hit-test reply",
            RendererPageReply::OptionalDocumentHitTest(hit) => Ok(hit),
        )
    }

    pub fn start_remove_document_node(
        &self,
        reference: RendererDomNodeReference,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::RemoveDocumentNode { reference })
    }

    pub fn start_remove_document_backend_node_id(
        &self,
        backend_node_id: u32,
    ) -> Result<PendingPageCommand> {
        self.start_remove_document_node(RendererDomNodeReference::BackendNodeId(backend_node_id))
    }

    pub fn finish_remove_document_node(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<bool> {
        self.finish_remove_document_node_reference(completion)
            .map(|removed| removed.unwrap_or(false))
    }

    pub fn finish_remove_document_node_reference(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<bool>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "remove document node page command",
            "an optional bool reply",
            RendererPageReply::OptionalBool(value) => Ok(value),
        )
    }

    pub fn start_mutate_document_node_attribute(
        &self,
        reference: RendererDomNodeReference,
        mutation: RendererDomAttributeMutation,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::MutateDocumentNodeAttribute {
            reference,
            mutation,
        })
    }

    pub fn start_mutate_document_backend_node_attribute(
        &self,
        backend_node_id: u32,
        mutation: RendererDomAttributeMutation,
    ) -> Result<PendingPageCommand> {
        self.start_mutate_document_node_attribute(
            RendererDomNodeReference::BackendNodeId(backend_node_id),
            mutation,
        )
    }

    pub fn finish_mutate_document_node_attribute(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererDomAttributeMutationOutcome> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "mutate document node attribute page command",
            "a DOM attribute mutation outcome reply",
            RendererPageReply::DomAttributeMutationOutcome(outcome) => Ok(outcome),
        )
    }

    pub fn start_edit_document_node(
        &self,
        inspector_session_id: Option<String>,
        edit: RendererDomEdit,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::EditDocumentNode {
            inspector_session_id,
            edit,
        })
    }

    pub fn finish_edit_document_node(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererDomEditOutcome> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "edit document node page command",
            "a DOM edit outcome reply",
            RendererPageReply::DomEditOutcome(outcome) => Ok(outcome),
        )
    }

    pub fn start_focus_document_node(
        &self,
        reference: RendererDomNodeReference,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::FocusDocumentNode { reference })
    }

    pub fn start_focus_document_backend_node_id(
        &self,
        backend_node_id: u32,
    ) -> Result<PendingPageCommand> {
        self.start_focus_document_node(RendererDomNodeReference::BackendNodeId(backend_node_id))
    }

    pub fn finish_focus_document_node_id(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererDomFocusOutcome> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "focus document node page command",
            "a DOM focus outcome reply",
            RendererPageReply::DomFocusOutcome(outcome) => Ok(outcome),
        )
    }

    pub fn start_autofill_trigger(
        &self,
        request: RendererAutofillTriggerRequest,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::TriggerAutofill(request))
    }

    pub fn finish_autofill_trigger(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererAutofillTriggerOutcome> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "autofill trigger page command",
            "an Autofill trigger outcome reply",
            RendererPageReply::AutofillTriggerOutcome(outcome) => Ok(outcome),
        )
    }

    pub fn start_set_file_input_files_for_backend_node_id(
        &self,
        backend_node_id: u32,
        files: Vec<super::super::SelectedFile>,
        append: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::SetFileInputFilesForBackendNodeId {
            backend_node_id,
            files,
            append,
        })
    }

    pub fn finish_set_file_input_files(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<bool>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "set file input files page command",
            "an optional bool reply",
            RendererPageReply::OptionalBool(value) => Ok(value),
        )
    }

    pub fn start_document_node_exists_for_backend_node_id(
        &self,
        backend_node_id: u32,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentNodeExistsForBackendNodeId {
            backend_node_id,
        })
    }

    pub fn finish_document_node_exists(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<bool> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(reply, "document node presence page command", "a bool reply", RendererPageReply::Bool(exists) => Ok(exists),)
    }

    pub fn start_document_node_snapshot_for_backend_node_id(
        &self,
        backend_node_id: u32,
        depth: i32,
        pierce: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentNodeSnapshotForBackendNodeId {
            backend_node_id,
            depth,
            pierce,
        })
    }

    pub fn finish_document_node_snapshot_for_backend_node_id(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<DocumentNodeObjectSnapshot>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "backend document node snapshot page command",
            "an optional document node object snapshot reply",
            RendererPageReply::OptionalDocumentNodeObjectSnapshot(snapshot) => Ok(*snapshot),
        )
    }

    pub fn start_document_node_snapshot_for_document(
        &self,
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        depth: i32,
        pierce: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentNodeSnapshotForDocument {
            inspector_session_id,
            include_whitespace,
            depth,
            pierce,
        })
    }

    pub fn finish_document_node_snapshot_for_document(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<DocumentNodeObjectSnapshot>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "document snapshot page command",
            "an optional document node object snapshot reply",
            RendererPageReply::OptionalDocumentNodeObjectSnapshot(snapshot) => Ok(*snapshot),
        )
    }

    pub fn start_dom_snapshot_capture(
        &self,
        top_frame_id: String,
        options: RendererDomSnapshotCaptureOptions,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DomSnapshotCapture {
            top_frame_id,
            options,
        })
    }

    pub fn finish_dom_snapshot_capture(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<RendererDomSnapshotCapturePayload>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "DOMSnapshot capture page command",
            "an optional DOMSnapshot capture payload",
            RendererPageReply::OptionalDomSnapshotCapturePayload(payload) => Ok(payload),
        )
    }

    pub fn start_document_child_node_snapshot_events_for_node(
        &self,
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        reference: RendererDomNodeReference,
        depth: i32,
        pierce: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(
            RendererPageCommand::DocumentChildNodeSnapshotEventsForNode {
                inspector_session_id,
                include_whitespace,
                reference,
                depth,
                pierce,
            },
        )
    }

    pub fn start_document_child_node_snapshot_events_for_backend_node_id(
        &self,
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        backend_node_id: u32,
        depth: i32,
        pierce: bool,
    ) -> Result<PendingPageCommand> {
        self.start_document_child_node_snapshot_events_for_node(
            inspector_session_id,
            include_whitespace,
            RendererDomNodeReference::BackendNodeId(backend_node_id),
            depth,
            pierce,
        )
    }

    pub fn finish_document_child_node_snapshot_events(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<RendererDocumentChildNodeSnapshotEvents>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "document child node snapshot events page command",
            "optional document child node snapshot events",
            RendererPageReply::OptionalDocumentChildNodeSnapshotEvents(events) => Ok(events),
        )
    }

    pub fn start_document_query_selector_for_document(
        &self,
        selector: String,
        multiple: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentQuerySelectorForDocument { inspector_session_id: None, include_whitespace: false, selector, multiple })
    }

    pub fn start_document_query_selector_for_backend_node_id(
        &self,
        root_backend_node_id: u32,
        selector: String,
        multiple: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentQuerySelectorForNode { inspector_session_id: None, include_whitespace: false, root: RendererDomNodeReference::BackendNodeId(root_backend_node_id), selector, multiple })
    }

    pub fn start_child_frame_document_query_selector_for_node(
        &self,
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        frame_id: String,
        root: RendererDomNodeReference,
        selector: String,
        multiple: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(
            RendererPageCommand::DocumentQuerySelectorForChildFrameNode {
                inspector_session_id,
                include_whitespace,
                frame_id,
                root,
                selector,
                multiple,
            },
        )
    }

    pub fn start_child_frame_document_query_selector_for_backend_node_id(
        &self,
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        frame_id: String,
        root_backend_node_id: u32,
        selector: String,
        multiple: bool,
    ) -> Result<PendingPageCommand> {
        self.start_child_frame_document_query_selector_for_node(
            inspector_session_id,
            include_whitespace,
            frame_id,
            RendererDomNodeReference::BackendNodeId(root_backend_node_id),
            selector,
            multiple,
        )
    }

    pub fn finish_document_query_selector(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererDocumentQuerySelectorResolution> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "document query selector page command",
            "a document query selector resolution",
            RendererPageReply::DocumentQuerySelectorResolution(resolution) => Ok(resolution),
        )
    }

    pub fn start_document_query_selector_with_child_node_snapshot_events_for_node(
        &self,
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        root: RendererDomNodeReference,
        selector: String,
        multiple: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(
            RendererPageCommand::DocumentQuerySelectorWithChildNodeSnapshotEventsForNode {
                inspector_session_id,
                include_whitespace,
                root,
                selector,
                multiple,
            },
        )
    }

    pub fn start_document_query_selector_with_child_node_snapshot_events_for_backend_node_id(
        &self,
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        root_backend_node_id: u32,
        selector: String,
        multiple: bool,
    ) -> Result<PendingPageCommand> {
        self.start_document_query_selector_with_child_node_snapshot_events_for_node(
            inspector_session_id,
            include_whitespace,
            RendererDomNodeReference::BackendNodeId(root_backend_node_id),
            selector,
            multiple,
        )
    }

    pub fn finish_document_query_selector_with_child_node_snapshot_events(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererDocumentQuerySelectorWithChildNodeSnapshotEvents> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "document query selector with child node snapshot events page command",
            "a document query selector with child node snapshot events reply",
            RendererPageReply::DocumentQuerySelectorWithChildNodeSnapshotEvents(result) => Ok(result),
        )
    }

    /// Resolve the native reference and read attributes in one renderer turn.
    pub fn start_document_node_attributes(
        &self,
        reference: RendererDomNodeReference,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentNodeAttributes { reference })
    }

    pub fn start_document_node_attributes_for_backend_node_id(
        &self,
        backend_node_id: u32,
    ) -> Result<PendingPageCommand> {
        self.start_document_node_attributes(RendererDomNodeReference::BackendNodeId(
            backend_node_id,
        ))
    }

    pub fn finish_document_node_attributes(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererDocumentNodeAttributesResolution> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "document node attributes page command",
            "a document node attributes resolution",
            RendererPageReply::DocumentNodeAttributesResolution(resolution) => Ok(resolution),
        )
    }

    pub fn start_document_node_text(
        &self,
        reference: RendererDomNodeReference,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentNodeText { reference })
    }

    pub fn start_document_node_text_for_backend_node_id(
        &self,
        backend_node_id: u32,
    ) -> Result<PendingPageCommand> {
        self.start_document_node_text(RendererDomNodeReference::BackendNodeId(backend_node_id))
    }

    pub fn finish_document_node_text(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererDocumentNodeTextResolution> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "document node text page command",
            "a document node text resolution",
            RendererPageReply::DocumentNodeTextResolution(resolution) => Ok(resolution),
        )
    }

    pub fn start_document_node_property(
        &self,
        reference: RendererDomNodeReference,
        name: &str,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentNodeProperty {
            reference,
            name: name.to_owned(),
        })
    }

    pub fn start_document_node_property_for_backend_node_id(
        &self,
        backend_node_id: u32,
        name: &str,
    ) -> Result<PendingPageCommand> {
        self.start_document_node_property(
            RendererDomNodeReference::BackendNodeId(backend_node_id),
            name,
        )
    }

    pub fn finish_document_node_property(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererDocumentNodePropertyResolution> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "document node property page command",
            "a document node property resolution",
            RendererPageReply::DocumentNodePropertyResolution(resolution) => Ok(resolution),
        )
    }

    pub fn start_outer_html_for_document(
        &self,
        include_shadow_dom: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::OuterHtmlForDocument { include_shadow_dom })
    }

    pub fn finish_outer_html_for_document(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<String> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "outerHTML document page command",
            "a string reply",
            RendererPageReply::OptionalString(Some(outer_html)) => Ok(outer_html),
        )
    }

    pub fn start_outer_html_for_node(
        &self,
        reference: RendererDomNodeReference,
        include_shadow_dom: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::OuterHtmlForNode {
            reference,
            include_shadow_dom,
        })
    }

    pub fn start_outer_html_for_backend_node_id(
        &self,
        backend_node_id: u32,
        include_shadow_dom: bool,
    ) -> Result<PendingPageCommand> {
        self.start_outer_html_for_node(
            RendererDomNodeReference::BackendNodeId(backend_node_id),
            include_shadow_dom,
        )
    }

    pub fn finish_outer_html_for_node(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<String>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "outerHTML node page command",
            "an optional string reply",
            RendererPageReply::OptionalString(outer_html) => Ok(outer_html),
        )
    }

    pub fn finish_outer_html_for_backend_node_id(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<String>> {
        self.finish_outer_html_for_node(completion)
    }

    pub async fn child_frame_tree_snapshot_async(&mut self) -> Result<Vec<ChildFrameTreeSnapshot>> {
        let pending = self.start_child_frame_tree_snapshot()?;
        let completion = pending.wait().await?;
        self.finish_child_frame_tree_snapshot(completion)
    }

    pub async fn document_storage_key_snapshot_async(&mut self) -> Result<String> {
        let pending = self.start_document_storage_key_snapshot()?;
        self.finish_document_storage_key_snapshot(pending.wait().await?)
    }

    pub fn start_document_storage_key_snapshot(&self) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentStorageKeySnapshot)
    }

    pub fn finish_document_storage_key_snapshot(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<String> {
        expect_page_reply!(
            self.finish_page_command(completion),
            "document storage key snapshot page command",
            "a document storage key reply",
            RendererPageReply::DocumentStorageKey(storage_key) => Ok(storage_key),
        )
    }

    pub fn start_child_frame_tree_snapshot(&self) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::ChildFrameTreeSnapshot)
    }

    pub fn finish_child_frame_tree_snapshot(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Vec<ChildFrameTreeSnapshot>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "child frame tree snapshot page command",
            "child frame tree snapshots",
            RendererPageReply::ChildFrameTreeSnapshots(snapshots) => Ok(snapshots),
        )
    }

    pub async fn child_frame_owner_node_reference_async(
        &mut self,
        frame_id: &str,
        inspector_session_id: Option<String>,
    ) -> Result<Option<RendererDocumentNodeReference>> {
        let pending =
            self.start_child_frame_owner_node_reference(frame_id, inspector_session_id)?;
        let completion = pending.wait().await?;
        self.finish_document_node_reference(completion)
    }

    pub fn start_child_frame_owner_node_reference(
        &self,
        frame_id: &str,
        inspector_session_id: Option<String>,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::ChildFrameOwnerNodeReference {
            inspector_session_id,
            frame_id: frame_id.to_owned(),
        })
    }

    pub async fn child_frame_document_root_node_reference_async(
        &mut self,
        frame_id: &str,
        inspector_session_id: Option<String>,
    ) -> Result<Option<RendererDocumentNodeReference>> {
        let pending =
            self.start_child_frame_document_root_node_reference(frame_id, inspector_session_id)?;
        let completion = pending.wait().await?;
        self.finish_document_node_reference(completion)
    }

    pub fn start_child_frame_document_root_node_reference(
        &self,
        frame_id: &str,
        inspector_session_id: Option<String>,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::ChildFrameDocumentRootNodeReference {
            inspector_session_id,
            frame_id: frame_id.to_owned(),
        })
    }

    pub fn finish_document_node_reference(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<RendererDocumentNodeReference>> {
        expect_page_reply!(
            self.finish_page_command(completion),
            "document node reference page command",
            "an optional document node reference reply",
            RendererPageReply::OptionalDocumentNodeReference(reference) => Ok(reference),
        )
    }
}
