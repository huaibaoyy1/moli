use super::*;

impl fmt::Debug for StyleNode<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "StyleNode({})", self.data().handle.index())
    }
}

impl fmt::Debug for StyleElement<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "StyleElement({})", self.data().handle.index())
    }
}

impl fmt::Debug for StyleDocument<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "StyleDocument")
    }
}

impl fmt::Debug for StyleShadowRoot<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "StyleShadowRoot({})", self.data().handle.index())
    }
}

impl PartialEq for StyleNode<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.data().state == other.data().state && self.data().handle == other.data().handle
    }
}

impl Eq for StyleNode<'_> {}

impl PartialEq for StyleElement<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.data().state == other.data().state && self.data().handle == other.data().handle
    }
}

impl Eq for StyleElement<'_> {}

impl Hash for StyleElement<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (self.data().state as usize).hash(state);
        self.data().handle.hash(state);
    }
}

impl PartialEq for StyleDocument<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.data().state == other.data().state
    }
}

impl Eq for StyleDocument<'_> {}

impl PartialEq for StyleShadowRoot<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.data().state == other.data().state && self.data().handle == other.data().handle
    }
}

impl Eq for StyleShadowRoot<'_> {}

impl NodeInfo for StyleNode<'_> {
    fn is_element(&self) -> bool {
        self.node().is_some_and(Node::is_element)
    }

    fn is_text_node(&self) -> bool {
        self.node().is_some_and(Node::is_text)
    }
}

impl<'a> TDocument for StyleDocument<'a> {
    type ConcreteNode = StyleNode<'a>;

    fn as_node(&self) -> Self::ConcreteNode {
        StyleNode(
            self.style_state().node_data(self.handle(), self.document()),
            PhantomData,
        )
    }

    fn is_html_document(&self) -> bool {
        self.host()
            .document_element_handle()
            .and_then(|handle| self.host().node(handle))
            .and_then(Node::as_element)
            .is_some_and(|element| element.namespace() == "http://www.w3.org/1999/xhtml")
    }

    fn quirks_mode(&self) -> QuirksMode {
        self.host()
            .node(self.handle())
            .and_then(Node::as_document)
            .map(|document| document.quirks_mode())
            .unwrap_or(QuirksMode::NoQuirks)
    }

    fn shared_lock(&self) -> &SharedRwLock {
        &self.style_state().shared_lock
    }
}

impl<'a> TNode for StyleNode<'a> {
    type ConcreteElement = StyleElement<'a>;
    type ConcreteDocument = StyleDocument<'a>;
    type ConcreteShadowRoot = StyleShadowRoot<'a>;

    fn parent_node(&self) -> Option<Self> {
        self.node().and_then(Node::parent_node).map(|handle| {
            StyleNode(
                self.style_state().node_data(handle, self.document()),
                PhantomData,
            )
        })
    }

    fn first_child(&self) -> Option<Self> {
        self.node().and_then(Node::first_child).map(|handle| {
            StyleNode(
                self.style_state().node_data(handle, self.document()),
                PhantomData,
            )
        })
    }

    fn last_child(&self) -> Option<Self> {
        self.node().and_then(Node::last_child).map(|handle| {
            StyleNode(
                self.style_state().node_data(handle, self.document()),
                PhantomData,
            )
        })
    }

    fn prev_sibling(&self) -> Option<Self> {
        self.node().and_then(Node::prev_sibling).map(|handle| {
            StyleNode(
                self.style_state().node_data(handle, self.document()),
                PhantomData,
            )
        })
    }

    fn next_sibling(&self) -> Option<Self> {
        self.node().and_then(Node::next_sibling).map(|handle| {
            StyleNode(
                self.style_state().node_data(handle, self.document()),
                PhantomData,
            )
        })
    }

    fn owner_doc(&self) -> Self::ConcreteDocument {
        let document = self.document();
        StyleDocument(
            self.style_state().node_data(document, document),
            PhantomData,
        )
    }

    fn is_in_document(&self) -> bool {
        self.node()
            .is_some_and(|node| node.flags().in_document_tree())
    }

    fn traversal_parent(&self) -> Option<Self::ConcreteElement> {
        let parent = self.parent_node()?;
        if let Some(element) = parent.as_element() {
            return Some(element);
        }
        parent.as_shadow_root().map(|root| root.host())
    }

    fn opaque(&self) -> OpaqueNode {
        OpaqueNode(self.handle().index())
    }

    fn debug_id(self) -> usize {
        self.handle().index()
    }

    fn as_element(&self) -> Option<Self::ConcreteElement> {
        self.node()?.as_element()?;
        Some(StyleElement(self.0, PhantomData))
    }

    fn as_document(&self) -> Option<Self::ConcreteDocument> {
        self.node()?.as_document()?;
        Some(StyleDocument(self.0, PhantomData))
    }

    fn as_shadow_root(&self) -> Option<Self::ConcreteShadowRoot> {
        self.host()
            .is_shadow_root(self.handle())
            .then_some(StyleShadowRoot(self.0, PhantomData))
    }
}

impl<'a> TShadowRoot for StyleShadowRoot<'a> {
    type ConcreteNode = StyleNode<'a>;

    fn as_node(&self) -> Self::ConcreteNode {
        StyleNode(self.0, PhantomData)
    }

    fn host(&self) -> <Self::ConcreteNode as TNode>::ConcreteElement {
        let host = self
            .host_dom()
            .shadow_root_host(self.handle())
            .expect("shadow root should have a host");
        StyleElement(
            self.style_state().node_data(host, self.document()),
            PhantomData,
        )
    }

    fn style_data<'b>(&self) -> Option<&'b style::stylist::CascadeData>
    where
        Self: 'b,
    {
        self.style_state().shadow_cascade_data(self.handle())
    }
}

impl<'a> TElement for StyleElement<'a> {
    type ConcreteNode = StyleNode<'a>;
    type TraversalChildrenIterator = vec::IntoIter<StyleNode<'a>>;

    fn get_attr(&self, attr: &LocalName, namespace: &Namespace) -> Option<String> {
        self.as_query().get_attr(attr, namespace)
    }

    fn as_node(&self) -> Self::ConcreteNode {
        StyleNode(self.0, PhantomData)
    }

    fn traversal_children(&self) -> LayoutIterator<Self::TraversalChildrenIterator> {
        let children = self
            .host()
            .child_handles(self.handle())
            .map(|handle| {
                StyleNode(
                    self.style_state().node_data(handle, self.document()),
                    PhantomData,
                )
            })
            .collect::<Vec<_>>();
        LayoutIterator(children.into_iter())
    }

    fn is_html_element(&self) -> bool {
        self.element().namespace() == "http://www.w3.org/1999/xhtml"
    }

    fn is_mathml_element(&self) -> bool {
        self.element().namespace() == "http://www.w3.org/1998/Math/MathML"
    }

    fn is_svg_element(&self) -> bool {
        self.element().namespace() == "http://www.w3.org/2000/svg"
    }

    fn style_attribute(&self) -> Option<ArcBorrow<'_, Locked<PropertyDeclarationBlock>>> {
        self.style_state()
            .element_data
            .borrow_inline_style_for_document(self.document(), self.handle())
    }

    fn slotted_nodes(&self) -> &[Self::ConcreteNode] {
        if !self.is_html_slot_element()
            || self.host().containing_shadow_root(self.handle()).is_none()
        {
            return &[];
        }
        self.style_state()
            .slotted_nodes_for_slot(self.handle(), self.document())
    }

    fn animation_rule(
        &self,
        _: &SharedStyleContext,
    ) -> Option<Arc<Locked<PropertyDeclarationBlock>>> {
        None
    }

    fn transition_rule(
        &self,
        _: &SharedStyleContext,
    ) -> Option<Arc<Locked<PropertyDeclarationBlock>>> {
        None
    }

    fn state(&self) -> ElementState {
        self.as_query().computed_state()
    }

    fn has_part_attr(&self) -> bool {
        self.element().has_attribute("part")
    }

    fn exports_any_part(&self) -> bool {
        self.element().has_attribute("exportparts")
    }

    fn id(&self) -> Option<&Atom> {
        self.element()
            .id()
            .map(|id| self.style_state().atom_cache.atom(id))
    }

    fn each_class<F>(&self, callback: F)
    where
        F: FnMut(&AtomIdent),
    {
        self.as_query().each_class(callback);
    }

    fn each_part<F>(&self, callback: F)
    where
        F: FnMut(&AtomIdent),
    {
        self.as_query().each_part(callback);
    }

    fn each_exported_part<F>(&self, name: &AtomIdent, callback: F)
    where
        F: FnMut(&AtomIdent),
    {
        self.as_query().each_exported_part(name, callback);
    }

    fn each_custom_state<F>(&self, callback: F)
    where
        F: FnMut(&AtomIdent),
    {
        self.as_query().each_custom_state(callback);
    }

    fn each_attr_name<F>(&self, callback: F)
    where
        F: FnMut(&LocalName),
    {
        self.as_query().each_attr_name(callback);
    }

    fn has_dirty_descendants(&self) -> bool {
        self.style_state()
            .element_data
            .has_dirty_descendants_for_document(self.document(), self.handle())
    }

    fn has_snapshot(&self) -> bool {
        self.style_state().has_snapshot(self.handle())
    }

    fn handled_snapshot(&self) -> bool {
        true
    }

    unsafe fn set_handled_snapshot(&self) {}

    unsafe fn set_dirty_descendants(&self) {
        self.style_state()
            .element_data
            .set_dirty_descendants_for_document(self.document(), self.handle());
    }

    unsafe fn unset_dirty_descendants(&self) {
        self.style_state()
            .element_data
            .unset_dirty_descendants_for_document(self.document(), self.handle());
    }

    fn store_children_to_process(&self, _n: isize) {}

    fn did_process_child(&self) -> isize {
        0
    }

    unsafe fn ensure_data(&self) -> ElementDataMut<'_> {
        self.style_state()
            .element_data
            .ensure_for_document(self.document(), self.handle())
    }

    unsafe fn clear_data(&self) {
        self.style_state()
            .element_data
            .clear_for_document(self.document(), self.handle());
    }

    fn has_data(&self) -> bool {
        self.style_state()
            .element_data
            .has_for_document(self.document(), self.handle())
    }

    fn borrow_data(&self) -> Option<ElementDataRef<'_>> {
        self.style_state()
            .element_data
            .borrow_for_document(self.document(), self.handle())
    }

    fn mutate_data(&self) -> Option<ElementDataMut<'_>> {
        self.style_state()
            .element_data
            .mutate_for_document(self.document(), self.handle())
    }

    fn skip_item_display_fixup(&self) -> bool {
        false
    }

    fn may_have_animations(&self) -> bool {
        false
    }

    fn has_animations(&self, _: &SharedStyleContext) -> bool {
        false
    }

    fn has_css_animations(&self, _: &SharedStyleContext, _: Option<PseudoElement>) -> bool {
        false
    }

    fn has_css_transitions(&self, _: &SharedStyleContext, _: Option<PseudoElement>) -> bool {
        false
    }

    fn shadow_root(&self) -> Option<<Self::ConcreteNode as TNode>::ConcreteShadowRoot> {
        self.host().shadow_root_handle(self.handle()).map(|handle| {
            StyleShadowRoot(
                self.style_state().node_data(handle, self.document()),
                PhantomData,
            )
        })
    }

    fn containing_shadow(&self) -> Option<<Self::ConcreteNode as TNode>::ConcreteShadowRoot> {
        self.host()
            .containing_shadow_root(self.handle())
            .map(|handle| {
                StyleShadowRoot(
                    self.style_state().node_data(handle, self.document()),
                    PhantomData,
                )
            })
    }

    fn lang_attr(&self) -> Option<SelectorAttrValue> {
        self.as_query().lang_attr()
    }

    fn match_element_lang(
        &self,
        override_lang: Option<Option<SelectorAttrValue>>,
        value: &Lang,
    ) -> bool {
        self.as_query().match_element_lang(override_lang, value)
    }

    fn is_html_document_body_element(&self) -> bool {
        self.host().document_body_handle() == Some(self.handle())
    }

    fn synthesize_presentational_hints_for_legacy_attributes<V>(
        &self,
        _: VisitedHandlingMode,
        hints: &mut V,
    ) where
        V: selectors::sink::Push<style::applicable_declarations::ApplicableDeclarationBlock>,
    {
        self.synthesize_presentational_hints(hints);
    }

    fn local_name(&self) -> &<SelectorImpl as selectors::parser::SelectorImpl>::BorrowedLocalName {
        self.style_state()
            .atom_cache
            .local_name(self.element().local_name())
    }

    fn namespace(
        &self,
    ) -> &<SelectorImpl as selectors::parser::SelectorImpl>::BorrowedNamespaceUrl {
        self.style_state()
            .atom_cache
            .namespace(self.element().namespace())
    }

    fn query_container_size(&self, _: &Display) -> Size2D<Option<Au>> {
        inline_container_size(self.host(), self.handle())
    }

    fn has_selector_flags(&self, flags: ElementSelectorFlags) -> bool {
        self.style_state()
            .element_data
            .has_selector_flags_for_document(self.document(), self.handle(), flags)
    }

    fn relative_selector_search_direction(&self) -> ElementSelectorFlags {
        self.style_state()
            .element_data
            .relative_selector_search_direction_for_document(self.document(), self.handle())
    }
}

fn inline_container_size(host: &DomHost, handle: NodeId) -> Size2D<Option<Au>> {
    let Some(style) = host.get_attribute_ns(handle, None, "style") else {
        return Size2D::new(None, None);
    };
    let mut width = None;
    let mut height = None;
    for declaration in moli_css_parse::parse_declaration_list(
        &style,
        moli_css_parse::DeclarationParseOptions {
            canonicalize_property_name: true,
            unescape_value_semicolons: false,
            preserve_empty_values: false,
        },
    ) {
        let parsed = moli_css_parse::parse_px_length(
            &declaration.value,
            moli_css_parse::UnitlessLength::ZeroOnly,
        )
        .map(|px| Au::from_f32_px(px.max(0.0) as f32));
        match declaration.name.as_str() {
            "width" => width = parsed,
            "height" => height = parsed,
            _ => {}
        }
    }
    Size2D::new(width, height)
}

impl SelectorsElement for StyleElement<'_> {
    type Impl = SelectorImpl;

    fn opaque(&self) -> OpaqueElement {
        self.as_query().opaque()
    }

    fn parent_element(&self) -> Option<Self> {
        let parent = self.node().parent_node()?;
        Self::from_handle(self.style_state(), parent)
    }

    fn parent_node_is_shadow_root(&self) -> bool {
        self.node()
            .parent_node()
            .is_some_and(|parent| self.host().is_shadow_root(parent))
    }

    fn containing_shadow_host(&self) -> Option<Self> {
        let root = self.host().containing_shadow_root(self.handle())?;
        let host = self.host().shadow_root_host(root)?;
        Self::from_handle(self.style_state(), host)
    }

    fn is_pseudo_element(&self) -> bool {
        false
    }

    fn prev_sibling_element(&self) -> Option<Self> {
        self.node()
            .previous_element_sibling(self.host().dom())
            .and_then(|handle| Self::from_handle(self.style_state(), handle))
    }

    fn next_sibling_element(&self) -> Option<Self> {
        self.node()
            .next_element_sibling(self.host().dom())
            .and_then(|handle| Self::from_handle(self.style_state(), handle))
    }

    fn first_element_child(&self) -> Option<Self> {
        self.node()
            .first_element_child(self.host().dom())
            .and_then(|handle| Self::from_handle(self.style_state(), handle))
    }

    fn first_element_child_for_featureless_host_has(&self) -> Option<Self> {
        let shadow_root = self.host().shadow_root_handle(self.handle())?;
        self.host()
            .node(shadow_root)?
            .first_element_child(self.host().dom())
            .and_then(|handle| Self::from_handle(self.style_state(), handle))
    }

    fn is_html_element_in_html_document(&self) -> bool {
        self.as_query().is_html_element_in_html_document()
    }

    fn has_local_name(
        &self,
        local_name: &<Self::Impl as selectors::parser::SelectorImpl>::BorrowedLocalName,
    ) -> bool {
        self.element().local_name() == local_name.as_ref()
    }

    fn has_namespace(
        &self,
        ns: &<Self::Impl as selectors::parser::SelectorImpl>::BorrowedNamespaceUrl,
    ) -> bool {
        self.element().namespace() == ns.as_ref()
    }

    fn is_same_type(&self, other: &Self) -> bool {
        self.element().local_name() == other.element().local_name()
            && self.element().namespace() == other.element().namespace()
    }

    fn attr_matches(
        &self,
        ns: &NamespaceConstraint<&<Self::Impl as selectors::parser::SelectorImpl>::NamespaceUrl>,
        local_name: &<Self::Impl as selectors::parser::SelectorImpl>::LocalName,
        operation: &AttrSelectorOperation<
            &<Self::Impl as selectors::parser::SelectorImpl>::AttrValue,
        >,
    ) -> bool {
        self.as_query().attr_matches(ns, local_name, operation)
    }

    fn match_non_ts_pseudo_class(
        &self,
        pc: &<Self::Impl as selectors::parser::SelectorImpl>::NonTSPseudoClass,
        context: &mut MatchingContext<Self::Impl>,
    ) -> bool {
        self.as_query().match_non_ts_pseudo_class(pc, context)
    }

    fn match_pseudo_element(
        &self,
        pseudo_element: &<Self::Impl as selectors::parser::SelectorImpl>::PseudoElement,
        context: &mut MatchingContext<Self::Impl>,
    ) -> bool {
        self.as_query()
            .match_pseudo_element(pseudo_element, context)
    }

    fn apply_selector_flags(&self, flags: ElementSelectorFlags) {
        self.style_state()
            .element_data
            .apply_selector_flags_for_document(self.host(), self.document(), self.handle(), flags);
    }

    fn is_link(&self) -> bool {
        self.as_query().is_link()
    }

    fn is_html_slot_element(&self) -> bool {
        self.element().is_html_element("slot")
    }

    fn assigned_slot(&self) -> Option<Self> {
        self.host()
            .assigned_slot_for_node(self.handle())
            .and_then(|handle| {
                Self::from_handle_in_document(self.style_state(), self.document(), handle)
            })
    }

    fn has_id(
        &self,
        id: &<Self::Impl as selectors::parser::SelectorImpl>::Identifier,
        case_sensitivity: CaseSensitivity,
    ) -> bool {
        self.as_query().has_id(id, case_sensitivity)
    }

    fn has_class(
        &self,
        name: &<Self::Impl as selectors::parser::SelectorImpl>::Identifier,
        case_sensitivity: CaseSensitivity,
    ) -> bool {
        self.as_query().has_class(name, case_sensitivity)
    }

    fn has_custom_state(
        &self,
        state: &<Self::Impl as selectors::parser::SelectorImpl>::Identifier,
    ) -> bool {
        self.as_query().has_custom_state(state)
    }

    fn imported_part(
        &self,
        name: &<Self::Impl as selectors::parser::SelectorImpl>::Identifier,
    ) -> Option<<Self::Impl as selectors::parser::SelectorImpl>::Identifier> {
        self.as_query().imported_part(name)
    }

    fn is_part(&self, name: &<Self::Impl as selectors::parser::SelectorImpl>::Identifier) -> bool {
        self.as_query().is_part(name)
    }

    fn is_empty(&self) -> bool {
        self.as_query().is_empty()
    }

    fn is_root(&self) -> bool {
        self.node()
            .parent_node()
            .and_then(|parent| self.host().node(parent))
            .is_some_and(Node::is_document)
    }

    fn add_element_unique_hashes(&self, filter: &mut BloomFilter) -> bool {
        self.as_query().add_element_unique_hashes(filter)
    }
}

#[cfg(test)]
mod element_data_store_tests {
    use super::*;

    fn empty_inline_style() -> Arc<Locked<PropertyDeclarationBlock>> {
        let lock = SharedRwLock::read_only();
        Arc::new(lock.wrap(PropertyDeclarationBlock::new()))
    }

    #[test]
    fn targeted_element_data_cleanup_is_linear_in_removed_handles() {
        const HANDLE_COUNT: usize = 4_096;
        let store = StyloElementDataStore::default();
        let document = NodeId::new(0);
        let handles = (1..=HANDLE_COUNT).map(NodeId::new).collect::<Vec<_>>();

        for &handle in &handles {
            drop(store.ensure_for_document(document, handle));
        }
        assert_eq!(store.len(), HANDLE_COUNT);
        assert_eq!(store.handle_documents.borrow().len(), HANDLE_COUNT);

        store.targeted_owner_membership_checks.set(0);
        store.fallback_document_scans.set(0);
        for &handle in &handles {
            store.clear_for_document(document, handle);
        }

        assert_eq!(store.targeted_owner_membership_checks.get(), HANDLE_COUNT);
        assert_eq!(store.fallback_document_scans.get(), 0);
        assert_eq!(store.len(), 0);
        assert!(store.handle_documents.borrow().is_empty());
        assert!(store.documents.borrow().is_empty());
    }

    #[test]
    fn owner_mapping_survives_until_every_handle_payload_is_removed() {
        let store = StyloElementDataStore::default();
        let document = NodeId::new(0);
        let handle = NodeId::new(1);

        drop(store.ensure_for_document(document, handle));
        store.set_inline_style_for_indexed_handle(handle, empty_inline_style());
        store
            .documents
            .borrow_mut()
            .get_mut(&document)
            .unwrap()
            .selector_flags
            .insert(handle, ElementSelectorFlags::HAS_SLOW_SELECTOR);

        store.clear_for_document(document, handle);
        assert_eq!(store.document_for_handle(handle), Some(document));
        assert!(store.borrow_inline_style(handle).is_some());

        store.clear_inline_style(handle);
        assert_eq!(store.document_for_handle(handle), Some(document));
        assert!(
            store
                .documents
                .borrow()
                .get(&document)
                .unwrap()
                .selector_flags
                .contains_key(&handle)
        );

        store.clear_selector_flags(handle);
        assert_eq!(store.document_for_handle(handle), None);
        assert!(store.documents.borrow().is_empty());
    }

    #[test]
    fn moving_a_handle_preserves_new_owner_during_old_document_cleanup() {
        let store = StyloElementDataStore::default();
        let old_document = NodeId::new(0);
        let new_document = NodeId::new(1);
        let handle = NodeId::new(2);

        drop(store.ensure_for_document(old_document, handle));
        store.set_inline_style_for_indexed_handle(handle, empty_inline_style());
        store
            .documents
            .borrow_mut()
            .get_mut(&old_document)
            .unwrap()
            .selector_flags
            .insert(handle, ElementSelectorFlags::HAS_SLOW_SELECTOR);

        store.note_owner_document(handle, new_document);
        assert_eq!(store.document_for_handle(handle), Some(new_document));
        assert!(!store.has_for_document(old_document, handle));
        assert!(store.has_for_document(new_document, handle));
        assert!(!store.documents.borrow().contains_key(&old_document));

        store.clear_for_document(old_document, handle);
        assert_eq!(store.document_for_handle(handle), Some(new_document));
        assert!(store.has_for_document(new_document, handle));

        store.clear_style_values(handle);
        assert_eq!(store.document_for_handle(handle), Some(new_document));
        store.clear_selector_flags(handle);
        assert_eq!(store.document_for_handle(handle), None);
        assert!(store.documents.borrow().is_empty());
    }

    #[test]
    fn dirty_descendant_breadcrumb_moves_and_retires_with_its_owner() {
        let store = StyloElementDataStore::default();
        let old_document = NodeId::new(0);
        let new_document = NodeId::new(1);
        let handle = NodeId::new(2);

        store.set_dirty_descendants_for_document(old_document, handle);
        assert!(store.has_dirty_descendants_for_document(old_document, handle));
        assert_eq!(store.document_for_handle(handle), Some(old_document));

        store.note_owner_document(handle, new_document);
        assert!(!store.has_dirty_descendants_for_document(old_document, handle));
        assert!(store.has_dirty_descendants_for_document(new_document, handle));
        assert_eq!(store.document_for_handle(handle), Some(new_document));

        store.unset_dirty_descendants_for_document(new_document, handle);
        assert_eq!(store.document_for_handle(handle), None);
        assert!(store.documents.borrow().is_empty());
    }

    #[test]
    fn document_bulk_cleanup_updates_only_affected_owner_entries() {
        let store = StyloElementDataStore::default();
        let document = NodeId::new(0);
        let data_and_inline = NodeId::new(1);
        let data_only = NodeId::new(2);
        let inline_only = NodeId::new(3);
        let flags_only = NodeId::new(4);

        drop(store.ensure_for_document(document, data_and_inline));
        drop(store.ensure_for_document(document, data_only));
        store.note_owner_document(inline_only, document);
        store.note_owner_document(flags_only, document);
        store.set_inline_style_for_indexed_handle(data_and_inline, empty_inline_style());
        store.set_inline_style_for_indexed_handle(inline_only, empty_inline_style());
        store
            .documents
            .borrow_mut()
            .get_mut(&document)
            .unwrap()
            .selector_flags
            .insert(flags_only, ElementSelectorFlags::HAS_SLOW_SELECTOR);

        store.targeted_owner_membership_checks.set(0);
        store.clear_data_for_document(document);
        assert_eq!(store.targeted_owner_membership_checks.get(), 3);
        assert_eq!(store.document_for_handle(data_and_inline), Some(document));
        assert_eq!(store.document_for_handle(data_only), None);
        assert_eq!(store.document_for_handle(inline_only), Some(document));
        assert_eq!(store.document_for_handle(flags_only), None);

        store.clear_inline_styles_for_document(document);
        assert_eq!(store.targeted_owner_membership_checks.get(), 5);
        assert!(store.handle_documents.borrow().is_empty());
        assert!(store.documents.borrow().is_empty());
    }

    #[test]
    fn missing_owner_fallback_repairs_a_surviving_payload_owner() {
        let store = StyloElementDataStore::default();
        let document = NodeId::new(0);
        let handle = NodeId::new(1);
        store
            .documents
            .borrow_mut()
            .entry(document)
            .or_default()
            .selector_flags
            .insert(handle, ElementSelectorFlags::HAS_SLOW_SELECTOR);

        store.clear(handle);
        assert_eq!(store.fallback_document_scans.get(), 1);
        assert_eq!(store.document_for_handle(handle), Some(document));

        store.clear_selector_flags(handle);
        assert_eq!(store.targeted_owner_membership_checks.get(), 1);
        assert!(store.handle_documents.borrow().is_empty());
        assert!(store.documents.borrow().is_empty());
    }
}
