struct DocumentWriteParserPumpStep {
    outcome: ParserPumpOutcome,
}

enum DocumentWriteParserPumpInput<'a> {
    Inserted(&'a str),
    Ordinary(&'a str),
    QueuedOrBuffered,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum HtmlFragmentParserContextMode {
    Standard,
    RangeCreateContextualFragment,
}

struct DocumentWriteParserMutationOwner<'a, 'scope, 'pin> {
    runtime: &'a mut DocumentRuntime,
    scope: &'a mut v8::PinScope<'scope, 'pin>,
    host_ptr: *mut JsContextHost,
    target: DocumentWriteParserMutationTarget,
}

#[derive(Clone, Copy)]
enum DocumentWriteParserMutationTarget {
    LiveDocument,
    DetachedFragment,
}

impl DocumentWriteParserMutationOwner<'_, '_, '_> {
    fn targets_live_document(&self) -> bool {
        matches!(self.target, DocumentWriteParserMutationTarget::LiveDocument)
    }
}

impl LiveDocumentParserOwner for DocumentWriteParserMutationOwner<'_, '_, '_> {}

impl ParserMutationEffectConsumer for DocumentWriteParserMutationOwner<'_, '_, '_> {
    fn consume_parser_mutation_effects(&mut self, effects: DomMutationEffects) {
        if !self.targets_live_document() {
            return;
        }
        self.runtime
            .apply_parser_stream_mutation_effects_to_live_dom_host(
                self.scope,
                self.host_ptr,
                effects,
            );
    }
    fn finish_parser_dom_mutations(&mut self) -> std::ops::ControlFlow<()> {
        if self.targets_live_document() {
            self.runtime
                .run_pending_parser_post_step_runtime_work(self.scope, self.host_ptr);
        }
        std::ops::ControlFlow::Continue(())
    }
}

impl ParserDomReadConsumer for DocumentWriteParserMutationOwner<'_, '_, '_> {
    fn node_exists(&mut self, node_id: DomHandle) -> bool {
        self.runtime.parser_runtime_dom_node_exists(node_id)
    }

    fn is_connected(&mut self, node_id: DomHandle) -> bool {
        self.runtime.parser_runtime_dom_is_connected(node_id)
    }

    fn is_text_node(&mut self, node_id: DomHandle) -> bool {
        self.runtime.parser_runtime_dom_is_text_node(node_id)
    }

    fn owner_document(&mut self, node_id: DomHandle) -> Option<DomHandle> {
        self.runtime.parser_runtime_dom_owner_document(node_id)
    }

    fn parent_node(&mut self, node_id: DomHandle) -> Option<DomHandle> {
        self.runtime.parser_runtime_dom_parent_node(node_id)
    }

    fn previous_sibling(&mut self, node_id: DomHandle) -> Option<DomHandle> {
        self.runtime.parser_runtime_dom_previous_sibling(node_id)
    }

    fn last_child(&mut self, node_id: DomHandle) -> Option<DomHandle> {
        self.runtime.parser_runtime_dom_last_child(node_id)
    }

    fn child_handles(&mut self, node_id: DomHandle) -> Vec<DomHandle> {
        self.runtime.parser_runtime_dom_child_handles(node_id)
    }

    fn document_order_script_handles(&mut self, document_handle: DomHandle) -> Vec<DomHandle> {
        self.runtime
            .parser_runtime_dom_document_order_script_handles(document_handle)
    }

    fn document_order_stylesheet_candidate_handles_before(
        &mut self,
        document_handle: DomHandle,
        stop_at: Option<DomHandle>,
    ) -> Vec<DomHandle> {
        self.runtime
            .parser_runtime_dom_document_order_stylesheet_candidate_handles_before(
                document_handle,
                stop_at,
            )
    }

    fn document_body_handle_for_document(
        &mut self,
        document_handle: DomHandle,
    ) -> Option<DomHandle> {
        self.runtime
            .parser_runtime_dom_document_body_handle_for_document(document_handle)
    }

    fn document_base_url(&mut self, document_handle: DomHandle) -> Option<url::Url> {
        self.runtime
            .parser_runtime_dom_document_base_url(document_handle)
    }

    fn template_contents_handle(&mut self, node_id: DomHandle) -> Option<DomHandle> {
        self.runtime
            .parser_runtime_dom_template_contents_handle(node_id)
    }

    fn is_html_element_named(&mut self, node_id: DomHandle, local_name: &str) -> bool {
        self.runtime
            .parser_runtime_dom_is_html_element_named(node_id, local_name)
    }

    fn is_external_async_classic_candidate(&mut self, node_id: DomHandle) -> bool {
        self.runtime
            .parser_runtime_dom_is_external_async_classic_candidate(node_id)
    }

    fn parser_script_read(&mut self, node_id: DomHandle) -> Option<crate::ParserScriptRead> {
        self.runtime.parser_runtime_dom_parser_script_read(node_id)
    }

    fn stylesheet_element(&mut self, node_id: DomHandle) -> Option<crate::StylesheetElementRead> {
        self.runtime.parser_runtime_dom_stylesheet_element(node_id)
    }

    fn text_content(&mut self, node_id: DomHandle) -> Option<String> {
        self.runtime.parser_runtime_dom_text_content(node_id)
    }
}

impl ParserDomMutationConsumer for DocumentWriteParserMutationOwner<'_, '_, '_> {
    fn apply_parser_dom_mutation(&mut self, mutation: ParserDomMutation) {
        if !self.targets_live_document() {
            let _ = mutation
                .apply_to_detached_dom_host(self.runtime.dom_host_mut_for_active_parser_step());
            return;
        }
        self.runtime.apply_parser_dom_mutation_to_live_dom_host(
            self.scope,
            self.host_ptr,
            mutation,
        );
    }

    fn create_element_for_document_without_attributes(
        &mut self,
        document_handle: DomHandle,
        local_name: String,
        namespace: String,
        prefix: Option<String>,
    ) -> DomHandle {
        self.runtime
            .create_element_for_document_without_attributes_in_live_dom_host(
                document_handle,
                local_name,
                namespace,
                prefix,
            )
    }

    fn create_parser_element_for_document_without_attributes(
        &mut self,
        construction: &moli_dom::native::ParserConstruction,
        document_handle: DomHandle,
        local_name: String,
        namespace: String,
        prefix: Option<String>,
    ) -> DomHandle {
        self.runtime
            .create_parser_element_for_document_without_attributes_in_live_dom_host(
                construction,
                document_handle,
                local_name,
                namespace,
                prefix,
            )
    }

    fn add_attrs_if_missing_for_parser(
        &mut self,
        node_id: DomHandle,
        attrs: Vec<crate::dom::native::Attribute>,
    ) {
        self.runtime
            .add_attrs_if_missing_for_parser_in_live_dom_host(node_id, attrs);
    }

    fn create_text_node(&mut self, document_handle: DomHandle, text: String) -> DomHandle {
        self.runtime
            .dom_host_mut_for_active_parser_step()
            .create_text_node_for_document(document_handle, &text)
    }

    fn create_comment(&mut self, document_handle: DomHandle, text: String) -> DomHandle {
        self.runtime
            .dom_host_mut_for_active_parser_step()
            .create_comment_for_document(document_handle, &text)
    }

    fn create_processing_instruction(
        &mut self,
        document_handle: DomHandle,
        target: String,
        data: String,
    ) -> DomHandle {
        self.runtime
            .dom_host_mut_for_active_parser_step()
            .create_processing_instruction_for_document(document_handle, &target, &data)
    }

    fn create_cdata_section(&mut self, document_handle: DomHandle, data: String) -> DomHandle {
        self.runtime
            .dom_host_mut_for_active_parser_step()
            .create_cdata_section_for_document(document_handle, &data)
    }

    fn create_document_type(
        &mut self,
        document_handle: DomHandle,
        name: String,
        public_id: String,
        system_id: String,
    ) -> DomHandle {
        self.runtime
            .dom_host_mut_for_active_parser_step()
            .create_document_type_for_document(document_handle, &name, &public_id, &system_id)
    }

    fn prepend_text_to_text_node(
        &mut self,
        node_id: DomHandle,
        text: String,
    ) -> DomMutationEffects {
        self.runtime
            .prepend_text_to_text_node_in_live_dom_host(node_id, text)
    }

    fn append_text_to_text_node(&mut self, node_id: DomHandle, text: String) -> DomMutationEffects {
        self.runtime
            .append_text_to_text_node_in_live_dom_host(node_id, text)
    }

    fn push_parse_error(&mut self, error: String) {
        if self.targets_live_document() {
            self.runtime.push_parse_error_in_live_dom_host(error);
        }
    }

    fn set_html_quirks_mode_for_parser(&mut self, quirks_mode: QuirksMode) {
        if self.targets_live_document() {
            self.runtime
                .set_html_quirks_mode_for_parser_in_live_dom_host(quirks_mode);
        }
    }

    fn mark_script_already_started_for_parser(&mut self, node_id: DomHandle) {
        self.runtime
            .mark_script_already_started_for_parser_in_live_dom_host(node_id);
    }

    fn finish_parsing_children(
        &mut self,
        construction: &moli_dom::native::ParserConstruction,
        node_id: DomHandle,
    ) {
        let effects = construction.finish_children(self.runtime.dom_host_mut(), node_id);
        self.consume_parser_mutation_effects(effects);
    }

    fn attach_declarative_shadow_for_parser(
        &mut self,
        host_id: DomHandle,
        template_id: DomHandle,
        attrs: Vec<crate::dom::native::Attribute>,
    ) -> bool {
        self.runtime
            .attach_declarative_shadow_for_parser_in_live_dom_host(host_id, template_id, attrs)
    }

    fn associate_parser_form_owner(&mut self, target: DomHandle, form: DomHandle) -> bool {
        self.runtime
            .associate_parser_form_owner_in_live_dom_host(target, form)
    }
}

impl ParserElementCreationConsumer for DocumentWriteParserMutationOwner<'_, '_, '_> {
    fn create_parser_element(
        &mut self,
        request: ParserElementCreationRequest<'_>,
    ) -> Option<DomHandle> {
        let runtime = &mut *self.runtime;
        custom_elements::create_and_construct_parser_custom_element_direct_for_document(
            self.scope,
            self.host_ptr,
            request.document_handle,
            request.local_name,
            request.namespace,
            request.prefix,
            request.attributes,
            request.intended_parent,
            |document_handle, local_name, namespace, prefix| {
                runtime.create_parser_element_for_document_without_attributes_in_live_dom_host(
                    request.construction,
                    document_handle,
                    local_name,
                    namespace,
                    prefix,
                )
            },
        )
    }
}

// This slice groups the HTML-fragment and document.write-adjacent paths.
//
// The reason to isolate it as one unit is that these entrypoints all sit at the boundary between:
// - parsing HTML into a parser-owned fragment or document.write stream
// - applying produced nodes through the runtime mutation owner
// - running the follow-up effects that fragment insertion or document.write can trigger
//
// It is still intentionally *not* the general DOM-mutation facade. Plain append/insert/remove
// commands stay in `document_runtime.rs` for now. This keeps the file boundary aligned with
// "HTML string -> parser output -> document.write/fragment effects" rather than mixing two different
// mutation models in one refactor slice.
