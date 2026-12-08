impl JsContextHost {
    pub(crate) fn custom_element_registry_association(
        &self,
        handle: DomHandle,
    ) -> Option<CustomElementRegistryAssociation> {
        self.custom_element_registry_associations
            .get(&handle)
            .copied()
    }

    pub(crate) fn custom_element_registry_associations_in_order(
        &self,
    ) -> impl Iterator<Item = (DomHandle, CustomElementRegistryAssociation)> + '_ {
        self.custom_element_registry_associations
            .iter()
            .map(|(handle, association)| (*handle, *association))
    }

    pub(crate) fn clear_custom_element_registry_associations_for_child_context(
        &mut self,
        child_handle: DomHandle,
    ) {
        let document_handle = self
            .child_browsing_context_document_handles
            .get(&child_handle)
            .copied();
        let stale_handles = self
            .custom_element_registry_associations
            .iter()
            .filter_map(|(associated_handle, association)| {
                let registry_matches_child = matches!(
                    association,
                    CustomElementRegistryAssociation::Registry(CustomElementRegistryKey::Child(
                        handle
                    )) if *handle == child_handle
                );
                let document_matches_child = document_handle.is_some_and(|document_handle| {
                    *associated_handle == document_handle
                        || self.dom_host().owner_document_handle(*associated_handle)
                            == Some(document_handle)
                });
                if *associated_handle == child_handle
                    || registry_matches_child
                    || document_matches_child
                {
                    Some(*associated_handle)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        for handle in stale_handles {
            self.custom_element_registry_associations.remove(&handle);
        }
    }

    pub(crate) fn clear_custom_element_registry_associations_for_document(
        &mut self,
        document_handle: DomHandle,
    ) {
        let stale_handles = self
            .custom_element_registry_associations
            .keys()
            .copied()
            .filter(|associated_handle| {
                *associated_handle == document_handle
                    || self.dom_host().owner_document_handle(*associated_handle)
                        == Some(document_handle)
            })
            .collect::<Vec<_>>();
        for handle in stale_handles {
            self.custom_element_registry_associations.remove(&handle);
        }
    }

    pub(crate) fn effective_custom_element_registry_association(
        &self,
        handle: DomHandle,
    ) -> CustomElementRegistryAssociation {
        self.custom_element_registry_association(handle)
            .map(|association| {
                self.normalize_explicit_custom_element_registry_association(handle, association)
            })
            .unwrap_or_else(|| self.inferred_custom_element_registry_association(handle))
    }

    pub(crate) fn should_serialize_shadow_root_registry_attribute(
        &self,
        shadow_root: DomHandle,
    ) -> bool {
        let document_registry = self
            .dom_host()
            .owner_document_handle(shadow_root)
            .map(|document| self.effective_custom_element_registry_association(document))
            .unwrap_or(CustomElementRegistryAssociation::Null);
        let shadow_registry = self.effective_custom_element_registry_association(shadow_root);
        match (document_registry, shadow_registry) {
            (CustomElementRegistryAssociation::Null, CustomElementRegistryAssociation::Null) => {
                false
            }
            (
                CustomElementRegistryAssociation::Registry(document_key),
                CustomElementRegistryAssociation::Registry(shadow_key),
            ) if document_key == shadow_key && document_key.is_document_default_backed() => false,
            _ => true,
        }
    }

    fn inferred_custom_element_registry_association(
        &self,
        handle: DomHandle,
    ) -> CustomElementRegistryAssociation {
        if let Some(association) = self.inherited_custom_element_registry_association(handle) {
            return association;
        }
        let Some(document_handle) = self.dom_host().owner_document_handle(handle) else {
            return CustomElementRegistryAssociation::Null;
        };
        if let Some(child_handle) =
            self.child_browsing_context_host_for_document_handle(document_handle)
        {
            return CustomElementRegistryAssociation::Registry(CustomElementRegistryKey::Child(
                child_handle,
            ));
        }
        if document_handle == self.dom_host().document_handle() {
            return CustomElementRegistryAssociation::Registry(CustomElementRegistryKey::Global);
        }
        CustomElementRegistryAssociation::Null
    }

    fn normalize_explicit_custom_element_registry_association(
        &self,
        handle: DomHandle,
        association: CustomElementRegistryAssociation,
    ) -> CustomElementRegistryAssociation {
        match association {
            CustomElementRegistryAssociation::Registry(CustomElementRegistryKey::Global) => {}
            CustomElementRegistryAssociation::Registry(CustomElementRegistryKey::Child(_)) => {
                return association;
            }
            CustomElementRegistryAssociation::Registry(CustomElementRegistryKey::Scoped(_))
            | CustomElementRegistryAssociation::Null => return association,
        }
        let Some(document_handle) = self.dom_host().owner_document_handle(handle) else {
            return association;
        };
        let owner_default =
            self.default_custom_element_registry_association_for_document(document_handle);
        if owner_default
            == CustomElementRegistryAssociation::Registry(CustomElementRegistryKey::Global)
        {
            association
        } else {
            owner_default
        }
    }

    pub(crate) fn default_custom_element_registry_association_for_document(
        &self,
        document_handle: DomHandle,
    ) -> CustomElementRegistryAssociation {
        if let Some(child_handle) =
            self.child_browsing_context_host_for_document_handle(document_handle)
        {
            return CustomElementRegistryAssociation::Registry(CustomElementRegistryKey::Child(
                child_handle,
            ));
        }
        if document_handle == self.dom_host().document_handle() {
            return CustomElementRegistryAssociation::Registry(CustomElementRegistryKey::Global);
        }
        CustomElementRegistryAssociation::Null
    }

    fn inherited_custom_element_registry_association(
        &self,
        handle: DomHandle,
    ) -> Option<CustomElementRegistryAssociation> {
        let mut current = Some(handle);
        while let Some(candidate) = current {
            if candidate != handle
                && let Some(association) = self.custom_element_registry_association(candidate)
            {
                return Some(association);
            }
            if self
                .dom_host()
                .shadow_root_uses_null_custom_element_registry(candidate)
                .unwrap_or(false)
            {
                return Some(CustomElementRegistryAssociation::Null);
            }
            current = self
                .dom_host()
                .node(candidate)
                .and_then(|node| node.parent_node())
                .or_else(|| self.dom_host().shadow_root_host(candidate));
        }
        None
    }

    pub(crate) fn custom_element_registry_value_for_handle<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Value>> {
        match self.effective_custom_element_registry_association(handle) {
            CustomElementRegistryAssociation::Null => Some(v8::null(scope).into()),
            CustomElementRegistryAssociation::Registry(key) => self
                .custom_element_registry_object_for_key(scope, key)
                .map(Into::into),
        }
    }

    pub(crate) fn custom_element_registry_object_for_key<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        key: CustomElementRegistryKey,
    ) -> Option<v8::Local<'s, v8::Object>> {
        match key {
            CustomElementRegistryKey::Global => {
                let global = scope.get_current_context().global(scope);
                global
                    .get(scope, crate::util::v8str(scope, "customElements").into())
                    .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
            }
            CustomElementRegistryKey::Child(handle) => {
                let window = self
                    .child_browsing_context_window_wrapper(scope, handle)
                    .or_else(|| self.cached_detached_iframe_content_window(scope, handle))?;
                window
                    .get(scope, crate::util::v8str(scope, "customElements").into())
                    .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
            }
            CustomElementRegistryKey::Scoped(id) => {
                let registry = self
                    .scoped_custom_element_registry_wrappers
                    .get(&id)
                    .and_then(|registry| registry.to_local(scope));
                if registry.is_none() {
                    self.remove_scoped_custom_element_registry(id);
                }
                registry
            }
        }
    }

    pub(crate) fn child_browsing_context_constructor_prototype<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        child_handle: DomHandle,
        prototype_name: &str,
    ) -> Option<v8::Local<'s, v8::Value>> {
        let window = self.existing_child_browsing_context_window_wrapper(scope, child_handle)?;
        let constructor =
            window.get(scope, crate::util::v8_string(scope, prototype_name)?.into())?;
        let constructor = v8::Local::<v8::Object>::try_from(constructor).ok()?;
        constructor.get(scope, crate::util::v8str(scope, "prototype").into())
    }

    pub(crate) fn child_browsing_context_relevant_context<'s>(
        &self,
        scope: &mut v8::PinScope<'s, '_>,
        child_handle: DomHandle,
    ) -> Option<v8::Local<'s, v8::Context>> {
        let window = self.existing_child_browsing_context_window_wrapper(scope, child_handle)?;
        window.get_creation_context(scope)
    }

    pub(crate) fn custom_elements_for_registry_key(
        &self,
        key: CustomElementRegistryKey,
    ) -> Option<&CustomElementStore> {
        match key {
            CustomElementRegistryKey::Global => Some(&self.custom_elements),
            CustomElementRegistryKey::Child(handle) => self.child_custom_elements.get(&handle),
            CustomElementRegistryKey::Scoped(id) => self.scoped_custom_elements.get(&id),
        }
    }

    pub(crate) fn custom_elements_mut_for_registry_key(
        &mut self,
        key: CustomElementRegistryKey,
    ) -> &mut CustomElementStore {
        match key {
            CustomElementRegistryKey::Global => &mut self.custom_elements,
            CustomElementRegistryKey::Child(handle) => {
                self.child_custom_elements.entry(handle).or_default()
            }
            CustomElementRegistryKey::Scoped(id) => {
                self.scoped_custom_elements.entry(id).or_default()
            }
        }
    }

    pub(crate) fn custom_element_reactions_mut(&mut self) -> &mut CustomElementReactionCoordinator {
        &mut self.custom_element_reactions
    }

    pub(crate) fn custom_element_reactions(&self) -> &CustomElementReactionCoordinator {
        &self.custom_element_reactions
    }

    pub(crate) fn enter_parser_pause(&mut self) -> crate::document_runtime::ParserPauseGuard {
        unsafe { &mut *self.runtime }.enter_parser_pause()
    }

    pub(crate) fn should_checkpoint_before_parser_custom_element_constructor(&self) -> bool {
        unsafe { &*self.runtime }.should_checkpoint_before_parser_custom_element_constructor()
    }

    pub(crate) fn custom_elements_for_node_handle(
        &self,
        handle: DomHandle,
    ) -> Option<&CustomElementStore> {
        if self.custom_elements.owns_custom_element_handle(handle) {
            return Some(&self.custom_elements);
        }
        if let Some((_, store)) = self
            .child_custom_elements
            .iter()
            .find(|(_, store)| store.owns_custom_element_handle(handle))
        {
            return Some(store);
        }
        if let Some((_, store)) = self
            .scoped_custom_elements
            .iter()
            .find(|(_, store)| store.owns_custom_element_handle(handle))
        {
            return Some(store);
        }
        match self.effective_custom_element_registry_association(handle) {
            CustomElementRegistryAssociation::Null => None,
            CustomElementRegistryAssociation::Registry(key) => {
                self.custom_elements_for_registry_key(key)
            }
        }
    }

    pub(crate) fn custom_element_registry_key_for_owned_handle(
        &self,
        handle: DomHandle,
    ) -> Option<CustomElementRegistryKey> {
        if self.custom_elements.owns_custom_element_handle(handle) {
            return Some(CustomElementRegistryKey::Global);
        }
        if let Some(child_handle) =
            self.child_custom_elements
                .iter()
                .find_map(|(child_handle, store)| {
                    store
                        .owns_custom_element_handle(handle)
                        .then_some(*child_handle)
                })
        {
            return Some(CustomElementRegistryKey::Child(child_handle));
        }
        if let Some(scoped_id) =
            self.scoped_custom_elements
                .iter()
                .find_map(|(scoped_id, store)| {
                    store
                        .owns_custom_element_handle(handle)
                        .then_some(*scoped_id)
                })
        {
            return Some(CustomElementRegistryKey::Scoped(scoped_id));
        }
        match self.effective_custom_element_registry_association(handle) {
            CustomElementRegistryAssociation::Null => None,
            CustomElementRegistryAssociation::Registry(key) => Some(key),
        }
    }

    pub(crate) fn custom_elements_mut_for_node_handle(
        &mut self,
        handle: DomHandle,
    ) -> &mut CustomElementStore {
        if self.custom_elements.owns_custom_element_handle(handle) {
            return &mut self.custom_elements;
        }
        if let Some(child_handle) =
            self.child_custom_elements
                .iter()
                .find_map(|(child_handle, store)| {
                    store
                        .owns_custom_element_handle(handle)
                        .then_some(*child_handle)
                })
        {
            return self
                .child_custom_elements
                .get_mut(&child_handle)
                .expect("child custom element store disappeared");
        }
        if let Some(scoped_id) =
            self.scoped_custom_elements
                .iter()
                .find_map(|(scoped_id, store)| {
                    store
                        .owns_custom_element_handle(handle)
                        .then_some(*scoped_id)
                })
        {
            return self
                .scoped_custom_elements
                .get_mut(&scoped_id)
                .expect("scoped custom element store disappeared");
        }
        match self.effective_custom_element_registry_association(handle) {
            CustomElementRegistryAssociation::Null => &mut self.custom_elements,
            CustomElementRegistryAssociation::Registry(key) => {
                self.custom_elements_mut_for_registry_key(key)
            }
        }
    }

    pub(crate) fn custom_elements_subtree_lifecycle_quiescent(&self) -> bool {
        self.custom_elements.is_subtree_lifecycle_quiescent()
            && self
                .child_custom_elements
                .values()
                .all(CustomElementStore::is_subtree_lifecycle_quiescent)
            && self
                .scoped_custom_elements
                .values()
                .all(CustomElementStore::is_subtree_lifecycle_quiescent)
    }

    pub(crate) fn note_parser_defined_autonomous_custom_element(&mut self, name: &str) {
        if self
            .parser_defined_autonomous_custom_elements
            .iter()
            .any(|existing| existing == name)
        {
            return;
        }
        self.parser_defined_autonomous_custom_elements
            .push_back(name.to_owned());
    }

    pub(crate) fn drain_parser_defined_autonomous_custom_elements(&mut self) -> Vec<String> {
        self.parser_defined_autonomous_custom_elements
            .drain(..)
            .collect()
    }

    pub(crate) fn note_parser_custom_element_handoff_replacement(
        &mut self,
        placeholder: DomHandle,
        constructed: DomHandle,
    ) {
        self.parser_custom_element_handoff_replacements
            .insert(placeholder, constructed);
    }

    pub(crate) fn parser_custom_element_handoff_replacements_snapshot(
        &self,
    ) -> Vec<(DomHandle, DomHandle)> {
        self.parser_custom_element_handoff_replacements
            .iter()
            .map(|(placeholder, constructed)| (*placeholder, *constructed))
            .collect()
    }

    pub(crate) fn compact_parser_custom_element_handoff_replacements(&mut self) {
        let stale = self
            .parser_custom_element_handoff_replacements
            .iter()
            .filter_map(|(placeholder, constructed)| {
                let placeholder_alive = self.dom_host().node(*placeholder).is_some();
                let constructed_alive = self.dom_host().node(*constructed).is_some();
                (!placeholder_alive || !constructed_alive).then_some(*placeholder)
            })
            .collect::<Vec<_>>();
        for placeholder in stale {
            self.parser_custom_element_handoff_replacements
                .remove(&placeholder);
        }
    }

    pub(crate) fn take_pending_custom_element_wrapper_for<'s>(
        &mut self,
        scope: &mut v8::PinScope<'s, '_>,
        new_target: v8::Local<'_, v8::Function>,
    ) -> Option<crate::custom_elements::PendingCustomElementConstruction<'s>> {
        self.custom_elements
            .take_pending_wrapper_for(scope, new_target)
            .or_else(|| {
                self.child_custom_elements
                    .values_mut()
                    .find_map(|store| store.take_pending_wrapper_for(scope, new_target))
            })
            .or_else(|| {
                self.scoped_custom_elements
                    .values_mut()
                    .find_map(|store| store.take_pending_wrapper_for(scope, new_target))
            })
    }

    pub(crate) fn has_pending_custom_element_construction_for(
        &self,
        scope: &mut v8::PinScope<'_, '_>,
        new_target: v8::Local<'_, v8::Function>,
    ) -> bool {
        if self
            .custom_elements
            .has_pending_wrapper_for(scope, new_target)
        {
            return true;
        }
        for store in self.child_custom_elements.values() {
            if store.has_pending_wrapper_for(scope, new_target) {
                return true;
            }
        }
        for store in self.scoped_custom_elements.values() {
            if store.has_pending_wrapper_for(scope, new_target) {
                return true;
            }
        }
        false
    }

    pub(crate) fn text_codecs_mut(&mut self) -> &mut TextCodecStore {
        &mut self.text_codecs
    }

    pub(crate) fn renderer_backend_node_id_for_live_handle(
        &mut self,
        handle: DomHandle,
    ) -> Option<u32> {
        let identity_handle = self.dom_host().document_identity_handle(handle)?;
        let document_id = self.document_id_for_backend_node_identity_handle(identity_handle)?;
        Some(
            self.backend_node_registry
                .borrow_mut()
                .id_for_node(document_id, handle),
        )
    }

    pub(crate) fn renderer_dom_agent_state(&self) -> crate::runtime::RendererDomAgentState {
        self.dom_agent_state.clone()
    }

    pub(crate) fn document_id_for_backend_node_identity_handle(
        &self,
        handle: DomHandle,
    ) -> Option<crate::frame_owner_model::DocumentId> {
        let document_handle = self.dom_host().owner_document_handle(handle)?;
        if document_handle == self.dom_host().document_handle() {
            return self
                .current_main_document_task_owner()
                .map(|owner| owner.document_id);
        }
        let child_handle = self.child_browsing_context_host_for_document_handle(document_handle)?;
        self.frame_owner_current_child_snapshot(child_handle)
            .map(|snapshot| snapshot.document_id)
    }
}
