impl JsContextHost {
    pub(crate) fn documents_with_adopted_style_sheets(&self) -> Vec<DomHandle> {
        self.style_engine.documents_with_adopted_style_sheets()
    }

    pub(crate) fn create_live_stylesheet(
        &self,
        document: DomHandle,
        css_text: &str,
        base_url: url::Url,
        allow_import_rules: style::stylesheets::AllowImportRules,
    ) -> crate::live_stylesheet::LiveStylesheetRef {
        let quirks_mode = self
            .dom_host()
            .node(document)
            .and_then(crate::dom::native::Node::as_document)
            .map(|document| document.quirks_mode())
            .unwrap_or(style::context::QuirksMode::NoQuirks);
        self.live_stylesheets.create(
            css_text,
            base_url,
            quirks_mode,
            allow_import_rules,
            self.style_engine.author_shared_lock(),
        )
    }

    fn create_inline_live_stylesheet_with_shared_initial_contents(
        &self,
        document: DomHandle,
        css_text: &str,
        base_url: url::Url,
    ) -> crate::live_stylesheet::LiveStylesheetRef {
        let quirks_mode = self
            .dom_host()
            .node(document)
            .and_then(crate::dom::native::Node::as_document)
            .map(|document| document.quirks_mode())
            .unwrap_or(style::context::QuirksMode::NoQuirks);
        self.live_stylesheets
            .create_inline_with_shared_initial_contents(
                css_text,
                base_url,
                quirks_mode,
                self.style_engine.author_shared_lock(),
            )
    }

    fn create_linked_live_stylesheet_template(
        &self,
        document: DomHandle,
        css_text: &str,
        base_url: url::Url,
    ) -> crate::live_stylesheet::LiveStylesheetRef {
        let quirks_mode = self
            .dom_host()
            .node(document)
            .and_then(crate::dom::native::Node::as_document)
            .map(|document| document.quirks_mode())
            .unwrap_or(style::context::QuirksMode::NoQuirks);
        self.live_stylesheets
            .create_linked_resource_template_with_shared_initial_contents(
                css_text,
                base_url,
                quirks_mode,
                self.style_engine.author_shared_lock(),
            )
    }

    fn create_live_stylesheet_from_shared_initial_contents(
        &self,
        shared_contents: std::sync::Arc<crate::live_stylesheet::SharedStylesheetContents>,
    ) -> crate::live_stylesheet::LiveStylesheetRef {
        self.live_stylesheets.create_from_shared_initial_contents(
            shared_contents,
            self.style_engine.author_shared_lock(),
        )
    }

    fn create_live_stylesheet_from_parsed_source(
        &self,
        document: DomHandle,
        source: &crate::style_engine::StyloStylesheetSource,
    ) -> Option<crate::live_stylesheet::LiveStylesheetRef> {
        let parsed_stylesheet = source.parsed_stylesheet()?;
        let quirks_mode = self
            .dom_host()
            .node(document)
            .and_then(crate::dom::native::Node::as_document)
            .map(|document| document.quirks_mode())
            .unwrap_or(style::context::QuirksMode::NoQuirks);
        Some(self.live_stylesheets.create_from_parsed_stylesheet(
            &parsed_stylesheet,
            source.base_url().clone(),
            quirks_mode,
            style::stylesheets::AllowImportRules::Yes,
        ))
    }

    pub(crate) fn prepare_linked_stylesheet_resource(
        &self,
        owner: DomHandle,
        css_text: &str,
        base_url: url::Url,
        sheet_url: url::Url,
        origin_clean: bool,
    ) -> Option<crate::document_runtime::PreparedLinkedStylesheetResource> {
        let document = self.dom_host().owner_document_handle(owner)?;
        let template =
            self.create_linked_live_stylesheet_template(document, css_text, base_url.clone());
        let (has_import_rules, import_urls) = template.top_level_import_state();
        if !has_import_rules {
            template.share_initial_contents();
        }
        let source = crate::style_engine::StyloStylesheetSource::from_live_stylesheet(&template)
            .with_sheet_url(sheet_url)
            .with_origin_clean(origin_clean);
        Some(
            crate::document_runtime::PreparedLinkedStylesheetResource::new(
                source,
                import_urls,
                has_import_rules,
            ),
        )
    }

    pub(crate) fn live_stylesheet(
        &self,
        id: crate::live_stylesheet::StylesheetId,
    ) -> Option<crate::live_stylesheet::LiveStylesheetRef> {
        self.live_stylesheets.get(id)
    }

    pub(crate) fn create_live_stylesheet_wrapper_lease(
        &self,
        stylesheet: crate::live_stylesheet::LiveStylesheetRef,
    ) -> (
        crate::live_stylesheet::StylesheetWrapperLeaseId,
        crate::live_stylesheet::StylesheetWrapperLease,
    ) {
        self.live_stylesheets.create_wrapper_lease(stylesheet)
    }

    pub(crate) fn replace_live_stylesheet_wrapper_lease(
        &self,
        id: crate::live_stylesheet::StylesheetWrapperLeaseId,
        stylesheet: Option<crate::live_stylesheet::LiveStylesheetRef>,
    ) -> bool {
        self.live_stylesheets.replace_wrapper_lease(id, stylesheet)
    }

    pub(crate) fn bind_live_stylesheet_rule_wrapper(
        &self,
        existing_id: Option<crate::live_stylesheet::StylesheetRuleWrapperLeaseId>,
        stylesheet: &crate::live_stylesheet::LiveStylesheetRef,
        path: Vec<usize>,
    ) -> Option<(
        crate::live_stylesheet::StylesheetRuleWrapperLeaseId,
        Option<crate::live_stylesheet::StylesheetRuleWrapperLease>,
    )> {
        self.live_stylesheets
            .bind_rule_wrapper(existing_id, stylesheet, path)
    }

    pub(crate) fn release_live_stylesheet_rule_wrapper(
        &self,
        id: crate::live_stylesheet::StylesheetRuleWrapperLeaseId,
    ) -> bool {
        self.live_stylesheets.release_rule_wrapper(id)
    }

    pub(crate) fn retained_live_stylesheet_rule_wrapper_snapshot_for_detach(
        &self,
        id: crate::live_stylesheet::StylesheetRuleWrapperLeaseId,
    ) -> Option<moli_css_parse::CssRuleSnapshot> {
        self.live_stylesheets
            .retained_rule_wrapper_snapshot_for_detach(id)
    }

    pub(crate) fn with_attached_live_stylesheet_rule_wrapper<R>(
        &self,
        id: crate::live_stylesheet::StylesheetRuleWrapperLeaseId,
        expected_stylesheet_id: crate::live_stylesheet::StylesheetId,
        read: impl FnOnce(&crate::live_stylesheet::StylesheetRuleWrapperBinding) -> R,
    ) -> Option<R> {
        self.live_stylesheets
            .with_attached_rule_wrapper(id, expected_stylesheet_id, read)
    }

    pub(crate) fn attached_live_stylesheet_rule_wrapper_path(
        &self,
        id: crate::live_stylesheet::StylesheetRuleWrapperLeaseId,
        expected_stylesheet_id: crate::live_stylesheet::StylesheetId,
    ) -> Option<Vec<usize>> {
        self.live_stylesheets
            .attached_rule_wrapper_path(id, expected_stylesheet_id)
    }

    pub(crate) fn imported_live_stylesheet_for_rule_wrapper(
        &self,
        id: crate::live_stylesheet::StylesheetRuleWrapperLeaseId,
        expected_stylesheet_id: crate::live_stylesheet::StylesheetId,
    ) -> Option<crate::live_stylesheet::LiveStylesheetRef> {
        self.live_stylesheets
            .imported_stylesheet_for_rule_wrapper(id, expected_stylesheet_id)
    }

    pub(crate) fn install_live_stylesheet_import_graph(
        &self,
        root: crate::document_runtime::ConnectedStyleImportRoot,
        responses: &[crate::live_stylesheet::LiveStylesheetImportResponse],
    ) -> Option<bool> {
        self.live_stylesheets.install_import_graph(
            root.stylesheet_id,
            root.contents_revision,
            root.import_generation,
            responses,
            root.root_resource_url.as_ref(),
        )
    }

    pub(crate) fn refresh_live_stylesheet_after_import_graph(
        &mut self,
        owner: DomHandle,
        stylesheet_id: crate::live_stylesheet::StylesheetId,
    ) -> bool {
        let dom_host = self.dom_host() as *const _;
        let refreshed = self.style_engine.refresh_owner_live_stylesheet_with_host(
            unsafe { &*dom_host },
            owner,
            stylesheet_id,
        ) || self.style_engine.refresh_linked_live_stylesheet_with_host(
            unsafe { &*dom_host },
            owner,
            stylesheet_id,
        );
        if refreshed {
            self.clear_layout_rect_cache();
            self.queue_stylesheet_source_css_projection(owner);
        }
        refreshed
    }

    fn install_owner_live_stylesheet(&mut self, owner: DomHandle) {
        let dom_host: *const crate::dom::native::DomHost = self.dom_host();
        if self
            .style_engine
            .owner_live_stylesheet_with_host(unsafe { &*dom_host }, owner)
            .is_some()
        {
            return;
        }
        let Some(source) = self.style_engine.owner_style_sheet_processing_source(owner) else {
            return;
        };
        let Some(document) = unsafe { &*dom_host }.owner_document_handle(owner) else {
            return;
        };
        let stylesheet = self.create_inline_live_stylesheet_with_shared_initial_contents(
            document,
            source.css_text(),
            source.parser_base().clone(),
        );
        let media = unsafe { &*dom_host }
            .get_attribute(owner, "media")
            .unwrap_or_default();
        stylesheet.set_media_text(&media);
        self.style_engine.install_owner_live_stylesheet_with_host(
            unsafe { &*dom_host },
            owner,
            stylesheet,
        );
    }

    fn refresh_owner_live_stylesheet_attributes(&mut self, owner: DomHandle) {
        let Some(stylesheet) = self.owner_live_stylesheet(owner) else {
            return;
        };
        let dom_host: *const crate::dom::native::DomHost = self.dom_host();
        let media = unsafe { &*dom_host }
            .get_attribute(owner, "media")
            .unwrap_or_default();
        stylesheet.set_media_text(&media);
        self.style_engine.refresh_owner_live_stylesheet_with_host(
            unsafe { &*dom_host },
            owner,
            stylesheet.id(),
        );
    }

    fn refresh_linked_live_stylesheet_attributes(&mut self, owner: DomHandle) {
        let Some(stylesheet) = self.linked_live_stylesheet(owner) else {
            return;
        };
        let media = self
            .dom_host()
            .get_attribute(owner, "media")
            .unwrap_or_default();
        let media_changed = stylesheet.set_media_text(&media).affects_cascade();
        let disabled_changed = stylesheet
            .set_disabled(self.dom_host().get_attribute(owner, "disabled").is_some())
            .affects_cascade();
        if !(media_changed || disabled_changed) {
            return;
        }
        let dom_host = self.dom_host() as *const _;
        self.style_engine.refresh_linked_live_stylesheet_with_host(
            unsafe { &*dom_host },
            owner,
            stylesheet.id(),
        );
        self.clear_layout_rect_cache();
    }

    fn apply_page_network_policy_to_document_loader(&self, loader: &DocumentResourceLoader) {
        loader
            .request_client()
            .set_extra_http_headers(&self.extra_http_headers);
        loader
            .request_client()
            .set_network_offline(self.network_offline);
        loader
            .request_client()
            .set_blocked_url_patterns(&self.blocked_url_patterns);
    }
}
