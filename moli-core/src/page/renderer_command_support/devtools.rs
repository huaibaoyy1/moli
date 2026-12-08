use super::*;

impl Page {
    pub fn start_node_has_geometry_for_object_id_in_inspector_session(
        &self,
        inspector_session_id: Option<String>,
        object_id: &str,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::node_has_geometry_for_object_id(
            inspector_session_id,
            object_id.to_owned(),
        ))
    }

    pub fn start_scroll_node_into_view_if_needed_for_object_id_in_inspector_session(
        &self,
        inspector_session_id: Option<String>,
        object_id: &str,
        rect: Option<moli_page_types::DomScrollIntoViewRect>,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::scroll_object_node_into_view_if_needed(
            inspector_session_id,
            object_id.to_owned(),
            rect,
        ))
    }

    pub fn finish_node_has_geometry_for_object_id(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<bool>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "node has geometry object id page command",
            "an optional bool reply",
            RendererPageReply::OptionalBool(has_geometry) => Ok(has_geometry),
        )
    }

    pub fn start_client_rect_for_object_id_in_inspector_session(
        &self,
        inspector_session_id: Option<String>,
        object_id: &str,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::client_rect_for_object_id(
            inspector_session_id,
            object_id.to_owned(),
        ))
    }

    pub fn finish_client_rect_for_object_id(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<DocumentNodeClientRectResolution>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "client rect object id page command",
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

    pub fn start_document_geometry_for_object_id_in_inspector_session(
        &self,
        inspector_session_id: Option<String>,
        object_id: &str,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::document_geometry_for_object_id(
            inspector_session_id,
            object_id.to_owned(),
        ))
    }

    pub fn finish_document_geometry_for_object_id(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<RendererDocumentNodeGeometry>> {
        self.finish_document_geometry(completion, "document geometry object id page command")
    }

    pub fn start_focus_document_node_for_object_id(
        &self,
        inspector_session_id: Option<String>,
        object_id: String,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::focus_document_node_for_object_id(
            inspector_session_id,
            object_id,
        ))
    }

    pub fn start_set_file_input_files_for_object_id_in_inspector_session(
        &self,
        inspector_session_id: Option<String>,
        object_id: &str,
        files: Vec<super::super::SelectedFile>,
        append: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::set_file_input_files_for_object_id(
            inspector_session_id,
            object_id.to_owned(),
            files,
            append,
        ))
    }

    pub fn finish_set_file_input_files_for_object_id(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<bool>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "set file input files object id page command",
            "an optional bool reply",
            RendererPageReply::OptionalBool(value) => Ok(value),
        )
    }

    pub fn start_document_node_snapshot_for_object_id_in_inspector_session(
        &self,
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        object_id: &str,
        depth: i32,
        pierce: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::document_node_snapshot_for_object_id(
            inspector_session_id,
            include_whitespace,
            object_id.to_owned(),
            depth,
            pierce,
        ))
    }

    pub fn finish_document_node_snapshot_for_object_id(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<DocumentNodeObjectSnapshot>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "describe node object id page command",
            "an optional document node object snapshot reply",
            RendererPageReply::OptionalDocumentNodeObjectSnapshot(snapshot) => Ok(*snapshot),
        )
    }

    pub fn start_document_node_snapshot_for_node_in_inspector_session(
        &self,
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        reference: RendererDomNodeReference,
        depth: i32,
        pierce: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(
            RendererPageCommand::DocumentNodeSnapshotForNodeInInspectorSession {
                inspector_session_id,
                include_whitespace,
                reference,
                depth,
                pierce,
            },
        )
    }

    pub fn start_document_node_snapshot_for_backend_node_id_in_inspector_session(
        &self,
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        backend_node_id: u32,
        depth: i32,
        pierce: bool,
    ) -> Result<PendingPageCommand> {
        self.start_document_node_snapshot_for_node_in_inspector_session(
            inspector_session_id,
            include_whitespace,
            RendererDomNodeReference::BackendNodeId(backend_node_id),
            depth,
            pierce,
        )
    }

    pub fn start_discard_dom_agent_frontend_bindings(
        &self,
        inspector_session_id: Option<String>,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DiscardDomAgentFrontendBindings {
            inspector_session_id,
        })
    }

    pub fn finish_discard_dom_agent_frontend_bindings(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<()> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "discard DOM agent frontend bindings page command",
            "a unit reply",
            RendererPageReply::Unit => Ok(()),
        )
    }

    pub fn start_document_query_selector_for_document_in_inspector_session(
        &self,
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        selector: String,
        multiple: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentQuerySelectorForDocument {
            inspector_session_id,
            include_whitespace,
            selector,
            multiple,
        })
    }

    pub fn start_document_query_selector_for_node_in_inspector_session(
        &self,
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        root: RendererDomNodeReference,
        selector: String,
        multiple: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentQuerySelectorForNode {
            inspector_session_id,
            include_whitespace,
            root,
            selector,
            multiple,
        })
    }

    pub fn start_document_query_selector_for_backend_node_id_in_inspector_session(
        &self,
        inspector_session_id: Option<String>,
        include_whitespace: bool,
        root_backend_node_id: u32,
        selector: String,
        multiple: bool,
    ) -> Result<PendingPageCommand> {
        self.start_document_query_selector_for_node_in_inspector_session(
            inspector_session_id,
            include_whitespace,
            RendererDomNodeReference::BackendNodeId(root_backend_node_id),
            selector,
            multiple,
        )
    }

    pub fn start_document_perform_search(
        &self,
        inspector_session_id: Option<String>,
        query: String,
        include_user_agent_shadow_dom: bool,
        include_whitespace: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentPerformSearch {
            inspector_session_id,
            query,
            include_user_agent_shadow_dom,
            include_whitespace,
        })
    }

    pub fn finish_document_perform_search(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererDomSearchRegistration> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "document perform search page command",
            "a document search registration reply",
            RendererPageReply::DocumentPerformSearch(result) => Ok(result),
        )
    }

    pub fn start_document_search_results(
        &self,
        inspector_session_id: Option<String>,
        search_id: String,
        from_index: usize,
        to_index: usize,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentGetSearchResults {
            inspector_session_id,
            search_id,
            from_index,
            to_index,
        })
    }

    pub fn finish_document_search_results(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererDomSearchResultsResolution> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "document search results page command",
            "a document search results resolution",
            RendererPageReply::DocumentSearchResults(result) => Ok(result),
        )
    }

    pub fn start_discard_document_search_results(
        &self,
        inspector_session_id: Option<String>,
        search_id: String,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentDiscardSearchResults {
            inspector_session_id,
            search_id,
        })
    }

    pub fn finish_discard_document_search_results(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<()> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "document discard search results page command",
            "a document search results discarded reply",
            RendererPageReply::DocumentSearchResultsDiscarded => Ok(()),
        )
    }

    pub fn start_set_document_node_stack_traces_enabled(
        &self,
        inspector_session_id: Option<String>,
        enabled: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentSetNodeStackTracesEnabled {
            inspector_session_id,
            enabled,
        })
    }

    pub fn finish_set_document_node_stack_traces_enabled(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<()> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "set document node stack traces enabled page command",
            "a document node stack traces enabled reply",
            RendererPageReply::DocumentNodeStackTracesEnabled => Ok(()),
        )
    }

    pub fn start_document_node_stack_trace(
        &self,
        inspector_session_id: Option<String>,
        frontend_node_id: u32,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentNodeStackTrace {
            inspector_session_id,
            frontend_node_id,
        })
    }

    pub fn finish_document_node_stack_trace(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererDomNodeStackTraceResolution> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "document node stack trace page command",
            "a document node stack trace resolution",
            RendererPageReply::DocumentNodeStackTrace(result) => Ok(result),
        )
    }

    pub fn start_document_frontend_node_binding(
        &self,
        inspector_session_id: Option<String>,
        frontend_node_id: u32,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentFrontendNodeBinding {
            inspector_session_id,
            frontend_node_id,
        })
    }

    pub fn finish_document_frontend_node_binding(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererDomFrontendNodeBindingResolution> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "document frontend node binding page command",
            "a document frontend node binding resolution",
            RendererPageReply::DocumentFrontendNodeBinding(result) => Ok(result),
        )
    }

    pub fn start_register_document_bidi_node_binding(
        &self,
        inspector_session_id: Option<String>,
        shared_id: String,
        backend_node_id: u32,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::RegisterDocumentBidiNodeBinding {
            inspector_session_id,
            shared_id,
            backend_node_id,
        })
    }

    pub fn finish_register_document_bidi_node_binding(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<()> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "document BiDi node binding registration page command",
            "a document BiDi node binding registered reply",
            RendererPageReply::DocumentBidiNodeBindingRegistered => Ok(()),
        )
    }

    pub fn start_document_bidi_node_binding(
        &self,
        inspector_session_id: Option<String>,
        shared_id: String,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::DocumentBidiNodeBinding {
            inspector_session_id,
            shared_id,
        })
    }

    pub fn finish_document_bidi_node_binding(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererDomBidiNodeBindingResolution> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "document BiDi node binding page command",
            "a document BiDi node binding resolution",
            RendererPageReply::DocumentBidiNodeBinding(result) => Ok(result),
        )
    }

    pub fn start_document_bidi_node_shared_id_for_backend_node_id(
        &self,
        inspector_session_id: Option<String>,
        backend_node_id: u32,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(
            RendererPageCommand::DocumentBidiNodeSharedIdForBackendNodeId {
                inspector_session_id,
                backend_node_id,
            },
        )
    }

    pub fn finish_document_bidi_node_shared_id_for_backend_node_id(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererDomBidiNodeSharedIdResolution> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "document BiDi node shared id page command",
            "a document BiDi node shared id resolution",
            RendererPageReply::DocumentBidiNodeSharedId(result) => Ok(result),
        )
    }

    pub fn start_outer_html_for_object_id_in_inspector_session(
        &self,
        inspector_session_id: Option<String>,
        object_id: &str,
        include_shadow_dom: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::outer_html_for_object_id(
            inspector_session_id,
            object_id.to_owned(),
            include_shadow_dom,
        ))
    }

    pub fn finish_outer_html_for_object_id(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<String>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "outerHTML object id page command",
            "an optional string reply",
            RendererPageReply::OptionalString(outer_html) => Ok(outer_html),
        )
    }

    pub fn start_resolve_runtime_object_for_backend_node_id_in_inspector_session(
        &self,
        inspector_session_id: Option<String>,
        backend_node_id: u32,
        execution_context_id: Option<i64>,
        object_group: Option<&str>,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(
            RendererPageCommand::resolve_runtime_object_for_backend_node_id(
                inspector_session_id,
                backend_node_id,
                execution_context_id,
                object_group.map(str::to_owned),
            ),
        )
    }

    pub fn finish_resolve_runtime_object_for_backend_node_id(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<DocumentNodeRuntimeObjectResolution> {
        self.finish_runtime_remote_object_resolution(
            completion,
            "resolve backend node runtime object page command",
        )
    }

    pub fn start_resolve_blob_object_in_inspector_session(
        &self,
        inspector_session_id: Option<String>,
        object_id: String,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::resolve_blob_object(
            inspector_session_id,
            object_id,
        ))
    }

    pub fn start_resolve_bidi_window(&self, session_id: Option<String>, object_id: String, target_context: String) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::resolve_bidi_window(session_id, object_id, target_context))
    }

    pub fn finish_resolve_bidi_window(&mut self, completion: CompletedPageCommand) -> Result<Option<String>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(reply, "resolve BiDi Window page command", "an optional context id", RendererPageReply::OptionalString(context) => Ok(context))
    }

    pub fn start_document_frontend_node_ids_for_backend_node_ids(
        &self,
        inspector_session_id: Option<String>,
        backend_node_ids: Vec<u32>,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(
            RendererPageCommand::DocumentFrontendNodeIdsForBackendNodeIds {
                inspector_session_id,
                backend_node_ids,
            },
        )
    }

    pub fn finish_document_frontend_node_ids_for_backend_node_ids(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererDocumentFrontendNodeIdsResolution> {
        expect_page_reply!(
            self.finish_page_command(completion),
            "document frontend node ids for backend node ids page command",
            "frontend node ids resolution reply",
            RendererPageReply::DocumentFrontendNodeIds(resolution) => Ok(resolution),
        )
    }

    /// Admit a frontend terminal, distinct from an internal renderer query.
    /// The returned guard must live with the adapter continuation until the
    /// producer has settled; dropping it earlier cancels the publication.
    pub fn start_cdp_call(
        &self,
        command_id: u64,
        frontend_session_id: Option<&str>,
        operation: crate::RendererNativeOperation,
    ) -> Result<(
        PendingPageCommand,
        crate::RendererNativeCommandResponseGuard,
    )> {
        let attachment = self.renderer_agent_attachment_id.ok_or_else(|| {
            anyhow::anyhow!("native frontend command requires a renderer attachment")
        })?;
        let (command, guard) = crate::RendererCdpCall::new(
            moli_page_types::FrontendCommandId::new(command_id),
            moli_page_types::DevToolsSessionKey::from_wire_session_id(frontend_session_id),
            attachment,
            operation,
        );
        Ok((
            self.start_page_command(RendererPageCommand::Native(command))?,
            guard,
        ))
    }
    pub fn finish_resolve_blob_object(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<String> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "resolve Blob object page command",
            "a Blob UUID reply",
            RendererPageReply::BlobUuid(uuid) => Ok(uuid),
        )
    }

    pub fn start_blob_bytes_for_uuid(&self, uuid: String) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::BlobBytesForUuid { uuid })
    }

    pub fn finish_blob_bytes_for_uuid(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<Option<Arc<[u8]>>> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "read Blob backing page command",
            "optional Blob bytes",
            RendererPageReply::OptionalBlobBytes(bytes) => Ok(bytes),
        )
    }

    fn finish_runtime_remote_object_resolution(
        &mut self,
        completion: CompletedPageCommand,
        command_name: &'static str,
    ) -> Result<DocumentNodeRuntimeObjectResolution> {
        let reply = self.finish_page_command(completion);
        let resolution = expect_page_reply!(
            reply,
            command_name,
            "a runtime remote object resolution reply",
            RendererPageReply::RuntimeRemoteObjectResolution(resolution) => Ok(resolution),
        )?;
        match resolution {
            crate::renderer::RendererRuntimeRemoteObjectResolution::Found(remote_object) => {
                Ok(DocumentNodeRuntimeObjectResolution::Found(remote_object))
            }
            crate::renderer::RendererRuntimeRemoteObjectResolution::MissingContext => {
                Ok(DocumentNodeRuntimeObjectResolution::MissingContext)
            }
            crate::renderer::RendererRuntimeRemoteObjectResolution::MissingNode => {
                Ok(DocumentNodeRuntimeObjectResolution::MissingNode)
            }
        }
    }
}
