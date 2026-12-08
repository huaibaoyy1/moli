use super::*;

#[derive(Debug, Default)]
pub struct TargetFetchState {
    pub(super) pending_fetch_request_ids: HashSet<String>,
    pub(super) pending_fetch_navigations: HashMap<String, PendingFetchNavigation>,
    pub(super) pending_fetch_auth_navigations: HashMap<String, PendingFetchAuthNavigation>,
    pub(super) pending_fetch_response_transfers: PausedDocumentTransfers,
    pub(super) pending_subresource_fetches: HashMap<String, PendingSubresourceFetchRequest>,
    pub(super) in_flight_subresource_fetches: HashMap<u64, InFlightSubresourceFetchRequest>,
    pub(super) pending_subresource_fetch_auths: HashMap<String, PendingSubresourceFetchAuthRequest>,
    pub(super) pending_subresource_fetch_responses: HashMap<String, PendingSubresourceFetchResponseRequest>,
}

impl TargetFetchState {
    pub(super) fn take_superseded_document_navigations(
        &mut self,
        current: &DocumentNavigationToken,
    ) -> Vec<(Option<DocumentNavigationToken>, NavigationDispatchState)> {
        let mut retired = Vec::new();
        for (id, pending) in self
            .pending_fetch_navigations
            .extract_if(|_, pending| pending.document_navigation_token.as_ref() != Some(current))
        {
            self.pending_fetch_request_ids.remove(&id);
            retired.push((pending.document_navigation_token, pending.navigation));
        }
        for (id, pending) in self
            .pending_fetch_auth_navigations
            .extract_if(|_, pending| pending.document_navigation_token.as_ref() != Some(current))
        {
            self.pending_fetch_request_ids.remove(&id);
            retired.push((pending.document_navigation_token, pending.navigation));
        }
        for transfer in self
            .pending_fetch_response_transfers
            .drain_superseded(current)
        {
            self.pending_fetch_request_ids
                .remove(transfer.fetch_request_id());
            retired.push(transfer.into_navigation());
        }
        retired
    }

    pub(super) fn pending_action_matches(
        pending: &PendingSubresourceFetchRequest,
        session_id: Option<&str>,
    ) -> bool {
        pending.action_session_id.as_deref() == session_id
    }

    pub(super) fn pending_navigation_action_matches(
        pending: &PendingFetchNavigation,
        session_id: Option<&str>,
    ) -> bool {
        pending.interception_session_id.as_deref() == session_id
    }

    pub(super) fn pending_auth_action_matches(
        pending: &PendingSubresourceFetchAuthRequest,
        session_id: Option<&str>,
    ) -> bool {
        Self::auth_pause_action_matches(
            pending.owner_kind,
            pending.action_session_id.as_deref(),
            session_id,
        )
    }

    pub(super) fn pending_response_action_matches(
        pending: &PendingSubresourceFetchResponseRequest,
        session_id: Option<&str>,
    ) -> bool {
        pending.action_session_id.as_deref() == session_id
    }

    pub(super) fn pending_owner_matches_disable(
        owner_session_id: &Option<String>,
        session_id: Option<&str>,
    ) -> bool {
        owner_session_id.is_none() || owner_session_id.as_deref() == session_id
    }

    pub(super) fn pending_fetch_owner_matches_disable(
        owner_kind: PendingSubresourceFetchOwnerKind,
        owner_session_id: &Option<String>,
        session_id: Option<&str>,
    ) -> bool {
        owner_kind.drains_on_fetch_disable()
            && Self::pending_owner_matches_disable(owner_session_id, session_id)
    }

    pub(super) fn navigation_owner_matches_disable(
        owner_session_id: &Option<String>,
        session_id: Option<&str>,
    ) -> bool {
        session_id.is_none() || Self::pending_owner_matches_disable(owner_session_id, session_id)
    }

    pub(super) fn auth_navigation_owner_matches_disable(
        pending: &PendingFetchAuthNavigation,
        session_id: Option<&str>,
    ) -> bool {
        pending.owner_kind.drains_on_fetch_disable()
            && Self::navigation_owner_matches_disable(&pending.owner_session_id, session_id)
    }

    pub(super) fn auth_navigation_action_matches(
        pending: &PendingFetchAuthNavigation,
        action_session_id: Option<&str>,
    ) -> bool {
        Self::auth_pause_action_matches(
            pending.owner_kind,
            pending.action_session_id.as_deref(),
            action_session_id,
        )
    }

    pub(super) fn auth_pause_action_matches(
        owner_kind: PendingSubresourceFetchOwnerKind,
        pending_action_session_id: Option<&str>,
        action_session_id: Option<&str>,
    ) -> bool {
        if pending_action_session_id == action_session_id {
            return true;
        }
        // Some Fetch-owned auth pauses are addressed through a target/request-id
        // route instead of a concrete protocol session. Keep strict matching
        // when both sides name sessions, but allow the routed action when either
        // side is target-scoped.
        (pending_action_session_id.is_none() || action_session_id.is_none())
            && matches!(owner_kind, PendingSubresourceFetchOwnerKind::Fetch)
    }

    pub(super) fn drain_pending_fetch_navigations_for_session(
        &mut self,
        session_id: Option<&str>,
    ) -> Vec<PendingFetchNavigation> {
        let request_ids = self
            .pending_fetch_navigations
            .iter()
            .filter(|(_, pending)| {
                Self::navigation_owner_matches_disable(&pending.interception_session_id, session_id)
            })
            .map(|(request_id, _)| request_id.clone())
            .collect::<Vec<_>>();
        let mut drained = Vec::new();
        for request_id in request_ids {
            if let Some(pending) = self.pending_fetch_navigations.remove(&request_id) {
                self.pending_fetch_request_ids.remove(&request_id);
                drained.push(pending);
            }
        }
        drained
    }

    pub(super) fn drain_pending_fetch_auth_navigations_for_session(
        &mut self,
        session_id: Option<&str>,
    ) -> Vec<PendingFetchAuthNavigation> {
        let request_ids = self
            .pending_fetch_auth_navigations
            .iter()
            .filter(|(_, pending)| Self::auth_navigation_owner_matches_disable(pending, session_id))
            .map(|(request_id, _)| request_id.clone())
            .collect::<Vec<_>>();
        let mut drained = Vec::new();
        for request_id in request_ids {
            if let Some(pending) = self.pending_fetch_auth_navigations.remove(&request_id) {
                self.pending_fetch_request_ids.remove(&request_id);
                drained.push(pending);
            }
        }
        drained
    }

    pub(super) fn drain_pending_subresource_fetches_for_session(
        &mut self,
        session_id: Option<&str>,
    ) -> Vec<(String, PendingSubresourceFetchRequest)> {
        let request_ids = self
            .pending_subresource_fetches
            .iter()
            .filter(|(_, pending)| {
                Self::pending_fetch_owner_matches_disable(
                    pending.owner_kind,
                    &pending.owner_session_id,
                    session_id,
                )
            })
            .map(|(request_id, _)| request_id.clone())
            .collect::<Vec<_>>();
        let mut drained = Vec::new();
        for request_id in request_ids {
            if let Some(pending) = self.pending_subresource_fetches.remove(&request_id) {
                self.pending_fetch_request_ids.remove(&request_id);
                drained.push((request_id, pending));
            }
        }
        drained
    }

    pub(super) fn drain_pending_subresource_auths_for_session(
        &mut self,
        session_id: Option<&str>,
    ) -> Vec<(String, PendingSubresourceFetchAuthRequest)> {
        let request_ids = self
            .pending_subresource_fetch_auths
            .iter()
            .filter(|(_, pending)| {
                Self::pending_fetch_owner_matches_disable(
                    pending.owner_kind,
                    &pending.owner_session_id,
                    session_id,
                )
            })
            .map(|(request_id, _)| request_id.clone())
            .collect::<Vec<_>>();
        let mut drained = Vec::new();
        for request_id in request_ids {
            if let Some(pending) = self.pending_subresource_fetch_auths.remove(&request_id) {
                self.pending_fetch_request_ids.remove(&request_id);
                drained.push((request_id, pending));
            }
        }
        drained
    }

    pub(super) fn drain_pending_subresource_responses_for_session(
        &mut self,
        session_id: Option<&str>,
    ) -> Vec<(String, PendingSubresourceFetchResponseRequest)> {
        let request_ids = self
            .pending_subresource_fetch_responses
            .iter()
            .filter(|(_, pending)| {
                Self::pending_fetch_owner_matches_disable(
                    pending.owner_kind,
                    &pending.owner_session_id,
                    session_id,
                )
            })
            .map(|(request_id, _)| request_id.clone())
            .collect::<Vec<_>>();
        let mut drained = Vec::new();
        for request_id in request_ids {
            if let Some(pending) = self.pending_subresource_fetch_responses.remove(&request_id) {
                self.pending_fetch_request_ids.remove(&request_id);
                drained.push((request_id, pending));
            }
        }
        drained
    }

    pub(super) fn clear_in_flight_response_stage_for_session(&mut self, session_id: Option<&str>) {
        for in_flight in self.in_flight_subresource_fetches.values_mut() {
            if !Self::pending_fetch_owner_matches_disable(
                in_flight.pending.owner_kind,
                &in_flight.pending.owner_session_id,
                session_id,
            ) {
                continue;
            }
            if let Some(request_id) = in_flight.request_id.take() {
                self.pending_fetch_request_ids.remove(&request_id);
            }
            in_flight.response_stage_url_match_policy = ResponseStageUrlMatchPolicy::AlreadyMatched;
            in_flight.response_stage_blocked_intercepts.clear();
        }
    }

    pub(super) fn prune_request_stage_chains_for_session(&mut self, session_id: Option<&str>) {
        for pending in self.pending_subresource_fetches.values_mut() {
            if let Some(chain) = pending.request_stage_chain.as_mut() {
                chain.remaining_sessions.retain(|stage| {
                    !stage.owner_kind.drains_on_fetch_disable()
                        || stage.session_id.as_deref() != session_id
                });
            }
        }
    }

    pub(super) fn prune_response_stage_chains_for_session(&mut self, session_id: Option<&str>) {
        for pending in self.pending_subresource_fetch_responses.values_mut() {
            if let Some(chain) = pending.response_stage_chain.as_mut() {
                chain
                    .remaining_sessions
                    .retain(|stage| stage.session_id.as_deref() != session_id);
            }
        }
    }

    pub(super) fn prune_auth_stage_chains_for_session(&mut self, session_id: Option<&str>) {
        for pending in self.pending_fetch_auth_navigations.values_mut() {
            if let Some(chain) = pending.auth_stage_chain.as_mut() {
                chain
                    .remaining_sessions
                    .retain(|stage| stage.session_id.as_deref() != session_id);
            }
        }
        for pending in self.pending_subresource_fetch_auths.values_mut() {
            if let Some(chain) = pending.auth_stage_chain.as_mut() {
                chain
                    .remaining_sessions
                    .retain(|stage| stage.session_id.as_deref() != session_id);
            }
        }
    }

    pub(super) fn request_id_has_pending_bucket(&self, request_id: &str) -> bool {
        self.pending_fetch_navigations.contains_key(request_id)
            || self.pending_fetch_auth_navigations.contains_key(request_id)
            || self
                .pending_fetch_response_transfers
                .contains_request(request_id)
            || self.pending_subresource_fetches.contains_key(request_id)
            || self
                .pending_subresource_fetch_auths
                .contains_key(request_id)
            || self
                .pending_subresource_fetch_responses
                .contains_key(request_id)
            || self
                .in_flight_subresource_fetches
                .values()
                .any(|in_flight| in_flight.request_id.as_deref() == Some(request_id))
    }

    pub(super) fn clear_orphan_pending_request_ids_for_disable(&mut self, session_id: Option<&str>) {
        if session_id.is_some() {
            return;
        }
        let orphan_request_ids = self
            .pending_fetch_request_ids
            .iter()
            .filter(|request_id| !self.request_id_has_pending_bucket(request_id))
            .cloned()
            .collect::<Vec<_>>();
        for request_id in orphan_request_ids {
            self.pending_fetch_request_ids.remove(&request_id);
        }
    }

    pub(super) fn drain_pending_request_maps(
        &mut self,
        clear_in_flight: bool,
    ) -> (
        Vec<PendingFetchNavigation>,
        Vec<PendingFetchAuthNavigation>,
        Vec<PausedDocumentTransfer>,
        Vec<(String, PendingSubresourceFetchRequest)>,
        Vec<(String, PendingSubresourceFetchAuthRequest)>,
        Vec<(String, PendingSubresourceFetchResponseRequest)>,
    ) {
        let pending_navigations = std::mem::take(&mut self.pending_fetch_navigations)
            .into_values()
            .collect::<Vec<_>>();
        let pending_auth_navigations = std::mem::take(&mut self.pending_fetch_auth_navigations)
            .into_values()
            .collect::<Vec<_>>();
        let pending_response_navigations = self
            .pending_fetch_response_transfers
            .drain_pending_transfers();
        let pending_subresource_fetches = std::mem::take(&mut self.pending_subresource_fetches)
            .into_iter()
            .collect::<Vec<_>>();
        let pending_subresource_auths = std::mem::take(&mut self.pending_subresource_fetch_auths)
            .into_iter()
            .collect::<Vec<_>>();
        let pending_subresource_responses =
            std::mem::take(&mut self.pending_subresource_fetch_responses)
                .into_iter()
                .collect::<Vec<_>>();
        if clear_in_flight {
            self.in_flight_subresource_fetches.clear();
        }
        for fetch_request_id in pending_navigations
            .iter()
            .map(|pending| pending.fetch_request_id.as_str())
            .chain(
                pending_auth_navigations
                    .iter()
                    .map(|pending| pending.fetch_request_id.as_str()),
            )
            .chain(
                pending_response_navigations
                    .iter()
                    .map(|pending| pending.fetch_request_id()),
            )
            .chain(
                pending_subresource_fetches
                    .iter()
                    .map(|(request_id, _)| request_id.as_str()),
            )
            .chain(
                pending_subresource_auths
                    .iter()
                    .map(|(request_id, _)| request_id.as_str()),
            )
            .chain(
                pending_subresource_responses
                    .iter()
                    .map(|(request_id, _)| request_id.as_str()),
            )
        {
            self.pending_fetch_request_ids.remove(fetch_request_id);
        }
        (
            pending_navigations,
            pending_auth_navigations,
            pending_response_navigations,
            pending_subresource_fetches,
            pending_subresource_auths,
            pending_subresource_responses,
        )
    }

    pub(crate) fn register_pending_fetch_navigation_request(
        &mut self,
        pending: PendingFetchNavigation,
    ) {
        self.pending_fetch_request_ids
            .insert(pending.fetch_request_id.clone());
        self.pending_fetch_navigations
            .insert(pending.fetch_request_id.clone(), pending);
    }

    #[cfg(test)]
    pub(crate) fn has_pending_fetch_navigation(&self) -> bool {
        !self.pending_fetch_navigations.is_empty()
    }

    pub(crate) fn pending_subresource_fetch_response_request(
        &self,
        request_id: &str,
        session_id: Option<&str>,
    ) -> Option<&PendingSubresourceFetchResponseRequest> {
        let pending = self.pending_subresource_fetch_responses.get(request_id)?;
        Self::pending_response_action_matches(pending, session_id).then_some(pending)
    }

    pub(crate) fn mark_pending_subresource_fetch_response_body_taken_as_stream(
        &mut self,
        request_id: &str,
        session_id: Option<&str>,
    ) -> bool {
        let Some(pending) = self.pending_subresource_fetch_responses.get_mut(request_id) else {
            return false;
        };
        if !Self::pending_response_action_matches(pending, session_id) {
            return false;
        }
        pending.response_body_taken_as_stream = true;
        true
    }

    pub(crate) fn consume_pending_request_action(
        &mut self,
        request_id: &str,
    ) -> Result<(), &'static str> {
        // These buckets own request ids that must be completed through a
        // more specific Fetch command path. Keep the internal error string
        // aligned with the Fetch domain wire error for wrong-action ids.
        if self
            .pending_fetch_response_transfers
            .contains_request(request_id)
            || self.pending_fetch_navigations.contains_key(request_id)
            || self.pending_fetch_auth_navigations.contains_key(request_id)
            || self.pending_subresource_fetches.contains_key(request_id)
            || self
                .pending_subresource_fetch_auths
                .contains_key(request_id)
            || self
                .pending_subresource_fetch_responses
                .contains_key(request_id)
        {
            return Err("RequestNotFound");
        }
        if !self.pending_fetch_request_ids.remove(request_id) {
            return Err("RequestNotFound");
        }
        Ok(())
    }

    pub(crate) fn contains_pending_request(&self, request_id: &str) -> bool {
        self.pending_fetch_request_ids.contains(request_id)
    }

    pub(crate) fn take_pending_fetch_navigation(
        &mut self,
        request_id: &str,
    ) -> Option<PendingFetchNavigation> {
        let pending = self.pending_fetch_navigations.remove(request_id)?;
        self.pending_fetch_request_ids.remove(request_id);
        Some(pending)
    }

    pub(crate) fn take_pending_fetch_navigation_for_action_session(
        &mut self,
        request_id: &str,
        action_session_id: Option<&str>,
    ) -> Option<PendingFetchNavigation> {
        let pending = self.pending_fetch_navigations.get(request_id)?;
        if !Self::pending_navigation_action_matches(pending, action_session_id) {
            return None;
        }
        self.take_pending_fetch_navigation(request_id)
    }

    pub(crate) fn take_pending_fetch_auth_navigation(
        &mut self,
        request_id: &str,
    ) -> Option<PendingFetchAuthNavigation> {
        let pending = self.pending_fetch_auth_navigations.remove(request_id)?;
        self.pending_fetch_request_ids.remove(request_id);
        Some(pending)
    }

    pub(crate) fn take_pending_fetch_auth_navigation_for_action_session(
        &mut self,
        request_id: &str,
        action_session_id: Option<&str>,
    ) -> Option<PendingFetchAuthNavigation> {
        let pending = self.pending_fetch_auth_navigations.get(request_id)?;
        if !Self::auth_navigation_action_matches(pending, action_session_id) {
            return None;
        }
        self.take_pending_fetch_auth_navigation(request_id)
    }

    pub(crate) fn register_pending_fetch_auth_navigation(
        &mut self,
        request_id: String,
        pending: PendingFetchAuthNavigation,
    ) {
        self.pending_fetch_request_ids.insert(request_id.clone());
        self.pending_fetch_auth_navigations
            .insert(request_id, pending);
    }

    pub(crate) fn register_pending_fetch_response_navigation(
        &mut self,
        request_id: String,
        document_navigation_token: Option<crate::conn::state::DocumentNavigationToken>,
        navigation: NavigationDispatchState,
        body: DocumentBodySource,
    ) {
        self.pending_fetch_request_ids.insert(request_id.clone());
        self.pending_fetch_response_transfers
            .register_pending_navigation(request_id, document_navigation_token, navigation, body);
    }

    pub(crate) fn take_fetch_response_transfer_for_cancellation(
        &mut self,
        request_id: &str,
    ) -> Option<PausedDocumentTransfer> {
        let transfer = self.pending_fetch_response_transfers.take(request_id)?;
        self.pending_fetch_request_ids.remove(request_id);
        Some(transfer)
    }

    pub(crate) fn take_available_fetch_response_transfer(
        &mut self,
        request_id: &str,
    ) -> Option<PausedDocumentTransfer> {
        let transfer = self
            .pending_fetch_response_transfers
            .take_available(request_id)?;
        self.pending_fetch_request_ids.remove(request_id);
        Some(transfer)
    }

    pub(crate) fn register_pending_fetch_response_transfer(
        &mut self,
        request_id: String,
        transfer: PausedDocumentTransfer,
    ) {
        self.pending_fetch_request_ids.insert(request_id.clone());
        self.pending_fetch_response_transfers
            .register(request_id, transfer);
    }

    pub(crate) fn take_pending_fetch_response_body_stream_by_handle(
        &mut self,
        handle: &str,
    ) -> Option<(String, PausedDocumentTransfer)> {
        self.pending_fetch_response_transfers
            .take_body_stream_by_handle(handle)
    }

    pub(crate) fn open_pending_fetch_response_body_stream(
        &mut self,
        runtime_slot: &mut TargetRuntimeSlot,
        request_id: &str,
        handle: String,
    ) -> anyhow::Result<Option<String>> {
        let Some(transfer) = self.take_available_fetch_response_transfer(request_id) else {
            return Ok(None);
        };
        let opened = match transfer.open_body_stream(handle) {
            Ok(opened) => opened,
            Err(OpenBodyStreamError::NotOpenable(transfer)) => {
                self.register_pending_fetch_response_transfer(request_id.to_owned(), *transfer);
                return Ok(None);
            }
            Err(OpenBodyStreamError::Failed { transfer, error }) => {
                self.register_pending_fetch_response_transfer(request_id.to_owned(), *transfer);
                return Err(error);
            }
        };

        let handle = opened.handle;
        let buffered_bytes = opened.buffered_bytes;
        self.register_pending_fetch_response_transfer(request_id.to_owned(), opened.transfer);
        if let Some(bytes) = buffered_bytes {
            runtime_slot.insert_io_stream(handle.clone(), bytes, 0);
        }

        Ok(Some(handle))
    }

    pub(crate) fn start_pending_fetch_response_body_read(
        &mut self,
        request_id: &str,
    ) -> Option<PendingDocumentBodyRead> {
        self.pending_fetch_response_transfers
            .start_body_read(request_id)
    }

    pub(crate) fn finish_pending_fetch_response_body_read<T>(
        &mut self,
        completed: CompletedDocumentBodyRead<T>,
    ) -> Option<anyhow::Result<T>> {
        self.pending_fetch_response_transfers
            .finish_body_read(completed)
    }

    pub(crate) fn start_pending_fetch_response_body_stream_read(
        &mut self,
        handle: &str,
        offset: Option<usize>,
        size: Option<usize>,
    ) -> PendingFetchResponseBodyStreamReadStart {
        self.pending_fetch_response_transfers
            .start_body_stream_read(handle, offset, size)
    }

    pub(crate) fn finish_pending_fetch_response_body_stream_read(
        &mut self,
        runtime_slot: &mut TargetRuntimeSlot,
        completed: crate::conn::fetch_support::CompletedFetchResponseBodyStreamReadDispatch,
    ) -> PendingFetchResponseBodyStreamRead {
        let Some(result) = self.finish_pending_fetch_response_body_read(completed.completed) else {
            return PendingFetchResponseBodyStreamRead::NotFound;
        };
        match result {
            Ok((bytes, eof)) => {
                if eof {
                    runtime_slot.insert_io_stream(completed.handle, Vec::new(), 0);
                }
                PendingFetchResponseBodyStreamRead::Read { bytes, eof }
            }
            Err(error) => PendingFetchResponseBodyStreamRead::Failed(error),
        }
    }

    pub(crate) fn close_pending_fetch_response_body_stream(&mut self, handle: &str) -> bool {
        let Some((request_id, _)) = self.take_pending_fetch_response_body_stream_by_handle(handle)
        else {
            return false;
        };
        self.pending_fetch_request_ids.remove(&request_id);
        true
    }

    pub(crate) fn take_pending_subresource_fetch_request(
        &mut self,
        request_id: &str,
        session_id: Option<&str>,
    ) -> Option<PendingSubresourceFetchRequest> {
        let pending = self.pending_subresource_fetches.get(request_id)?;
        if !Self::pending_action_matches(pending, session_id) {
            return None;
        }
        let pending = self.pending_subresource_fetches.remove(request_id)?;
        self.pending_fetch_request_ids.remove(request_id);
        Some(pending)
    }

    pub(crate) fn take_in_flight_subresource_fetch_request(
        &mut self,
        internal_id: u64,
    ) -> Option<InFlightSubresourceFetchRequest> {
        self.in_flight_subresource_fetches.remove(&internal_id)
    }

    /// Atomically authorize and remove the protocol state correlated with one
    /// renderer continuation.
    ///
    /// The registry can still contain entries owned by a retired loaded-Page
    /// generation. Those entries must remain resident when a continuation for
    /// a replacement Page reuses the same renderer-local `internal_id`;
    /// removing first and validating later silently loses the old paused
    /// request. Matching the exact owner while the maps are borrowed makes
    /// owner mismatch a non-consuming observation.
    pub(crate) fn claim_subresource_continue_request(
        &mut self,
        expected_page_owner: &crate::conn::state::TargetPageResidenceIdentity,
        internal_id: u64,
        session_id: Option<&str>,
        allow_pending_completion: bool,
    ) -> Option<ClaimedSubresourceContinueRequest> {
        let in_flight_matches = self
            .in_flight_subresource_fetches
            .get(&internal_id)
            .and_then(|in_flight| in_flight.pending.installed_page_owner())
            == Some(expected_page_owner);
        if in_flight_matches {
            return self
                .in_flight_subresource_fetches
                .remove(&internal_id)
                .map(ClaimedSubresourceContinueRequest::InFlight);
        }
        if !allow_pending_completion {
            return None;
        }

        let request_id =
            self.pending_subresource_fetches
                .iter()
                .find_map(|(request_id, pending)| {
                    (pending.internal_id == internal_id
                        && Self::pending_action_matches(pending, session_id)
                        && pending.installed_page_owner() == Some(expected_page_owner))
                    .then(|| request_id.clone())
                })?;
        self.take_pending_subresource_fetch_request(&request_id, session_id)
            .map(ClaimedSubresourceContinueRequest::PendingCompletion)
    }

    pub(crate) fn in_flight_subresource_fetch_request_id(&self, internal_id: u64) -> Option<&str> {
        self.in_flight_subresource_fetches
            .get(&internal_id)?
            .request_id
            .as_deref()
    }

    pub(crate) fn in_flight_subresource_fetch_request_page_owner(
        &self,
        internal_id: u64,
    ) -> Option<&crate::conn::state::TargetPageResidenceIdentity> {
        self.in_flight_subresource_fetches
            .get(&internal_id)?
            .pending
            .installed_page_owner()
    }

    pub(crate) fn register_pending_subresource_fetch_request(
        &mut self,
        request_id: String,
        pending: PendingSubresourceFetchRequest,
    ) {
        self.pending_fetch_request_ids.insert(request_id.clone());
        self.pending_subresource_fetches.insert(request_id, pending);
    }

    pub(crate) fn register_in_flight_subresource_fetch_request(
        &mut self,
        request_id: Option<String>,
        pending: PendingSubresourceFetchRequest,
    ) {
        self.register_in_flight_subresource_fetch_request_with_response_match_policy_and_intercepts(
            request_id,
            pending,
            ResponseStageUrlMatchPolicy::AlreadyMatched,
            Vec::new(),
        );
    }

    pub(crate) fn register_in_flight_subresource_fetch_request_with_response_match_policy(
        &mut self,
        request_id: Option<String>,
        pending: PendingSubresourceFetchRequest,
        response_stage_url_match_policy: ResponseStageUrlMatchPolicy,
    ) {
        self.register_in_flight_subresource_fetch_request_with_response_match_policy_and_intercepts(
            request_id,
            pending,
            response_stage_url_match_policy,
            Vec::new(),
        );
    }

    pub(crate) fn register_in_flight_response_stage_subresource_fetch_request(
        &mut self,
        request_id: Option<String>,
        pending: PendingSubresourceFetchRequest,
        response_stage_blocked_intercepts: Vec<DevToolsNetworkInterceptId>,
    ) {
        self.register_in_flight_subresource_fetch_request_with_response_match_policy_and_intercepts(
            request_id,
            pending,
            ResponseStageUrlMatchPolicy::AlreadyMatched,
            response_stage_blocked_intercepts,
        );
    }

    pub(super) fn register_in_flight_subresource_fetch_request_with_response_match_policy_and_intercepts(
        &mut self,
        request_id: Option<String>,
        pending: PendingSubresourceFetchRequest,
        response_stage_url_match_policy: ResponseStageUrlMatchPolicy,
        response_stage_blocked_intercepts: Vec<DevToolsNetworkInterceptId>,
    ) {
        self.in_flight_subresource_fetches.insert(
            pending.internal_id,
            InFlightSubresourceFetchRequest {
                request_id,
                pending,
                response_stage_url_match_policy,
                response_stage_blocked_intercepts,
            },
        );
    }

    pub(crate) fn register_pending_subresource_fetch_auth_request(
        &mut self,
        request_id: String,
        pending: PendingSubresourceFetchAuthRequest,
    ) {
        self.pending_fetch_request_ids.insert(request_id.clone());
        self.pending_subresource_fetch_auths
            .insert(request_id, pending);
    }

    pub(crate) fn register_pending_subresource_fetch_response_request(
        &mut self,
        request_id: String,
        pending: PendingSubresourceFetchResponseRequest,
    ) {
        self.pending_fetch_request_ids.insert(request_id.clone());
        self.pending_subresource_fetch_responses
            .insert(request_id, pending);
    }

    pub(crate) fn take_pending_subresource_fetch_auth_request(
        &mut self,
        request_id: &str,
        session_id: Option<&str>,
    ) -> Option<PendingSubresourceFetchAuthRequest> {
        let pending = self.pending_subresource_fetch_auths.get(request_id)?;
        if !Self::pending_auth_action_matches(pending, session_id) {
            return None;
        }
        let pending = self.pending_subresource_fetch_auths.remove(request_id)?;
        self.pending_fetch_request_ids.remove(request_id);
        Some(pending)
    }

    pub(crate) fn take_pending_subresource_fetch_response_request(
        &mut self,
        request_id: &str,
        session_id: Option<&str>,
    ) -> Option<PendingSubresourceFetchResponseRequest> {
        let pending = self.pending_subresource_fetch_responses.get(request_id)?;
        if !Self::pending_response_action_matches(pending, session_id) {
            return None;
        }
        let pending = self
            .pending_subresource_fetch_responses
            .remove(request_id)?;
        self.pending_fetch_request_ids.remove(request_id);
        Some(pending)
    }

    pub(crate) fn drain_pending_requests(
        &mut self,
    ) -> (
        Vec<PendingFetchNavigation>,
        Vec<PendingFetchAuthNavigation>,
        Vec<PausedDocumentTransfer>,
        Vec<(String, PendingSubresourceFetchRequest)>,
        Vec<(String, PendingSubresourceFetchAuthRequest)>,
        Vec<(String, PendingSubresourceFetchResponseRequest)>,
    ) {
        self.drain_pending_request_maps(true)
    }

    pub(crate) fn drain_pending_requests_for_disable_session(
        &mut self,
        session_id: Option<&str>,
    ) -> (
        Vec<PendingFetchNavigation>,
        Vec<PendingFetchAuthNavigation>,
        Vec<PausedDocumentTransfer>,
        Vec<(String, PendingSubresourceFetchRequest)>,
        Vec<(String, PendingSubresourceFetchAuthRequest)>,
        Vec<(String, PendingSubresourceFetchResponseRequest)>,
    ) {
        let pending_navigations = self.drain_pending_fetch_navigations_for_session(session_id);
        let pending_auth_navigations =
            self.drain_pending_fetch_auth_navigations_for_session(session_id);
        let pending_response_navigations = self
            .pending_fetch_response_transfers
            .drain_pending_transfers_for_session(session_id);
        for pending in &pending_response_navigations {
            self.pending_fetch_request_ids
                .remove(pending.fetch_request_id());
        }
        let pending_subresource_fetches =
            self.drain_pending_subresource_fetches_for_session(session_id);
        let pending_subresource_auths =
            self.drain_pending_subresource_auths_for_session(session_id);
        let pending_subresource_responses =
            self.drain_pending_subresource_responses_for_session(session_id);

        self.clear_in_flight_response_stage_for_session(session_id);
        self.prune_request_stage_chains_for_session(session_id);
        self.prune_response_stage_chains_for_session(session_id);
        self.prune_auth_stage_chains_for_session(session_id);
        self.clear_orphan_pending_request_ids_for_disable(session_id);

        (
            pending_navigations,
            pending_auth_navigations,
            pending_response_navigations,
            pending_subresource_fetches,
            pending_subresource_auths,
            pending_subresource_responses,
        )
    }

    pub(crate) fn clear(&mut self) {
        self.pending_fetch_request_ids.clear();
        self.pending_fetch_navigations.clear();
        self.pending_fetch_auth_navigations.clear();
        self.pending_fetch_response_transfers.clear();
        self.pending_subresource_fetches.clear();
        self.in_flight_subresource_fetches.clear();
        self.pending_subresource_fetch_auths.clear();
        self.pending_subresource_fetch_responses.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.pending_fetch_request_ids.is_empty()
            && self.pending_fetch_navigations.is_empty()
            && self.pending_fetch_auth_navigations.is_empty()
            && self.pending_fetch_response_transfers.is_empty()
            && self.pending_subresource_fetches.is_empty()
            && self.in_flight_subresource_fetches.is_empty()
            && self.pending_subresource_fetch_auths.is_empty()
            && self.pending_subresource_fetch_responses.is_empty()
    }

    pub(crate) fn moli_memory_diagnostics(&self) -> Value {
        json!({
            "pendingFetchRequestIdCount": self.pending_fetch_request_ids.len(),
            "pendingFetchNavigationCount": self.pending_fetch_navigations.len(),
            "pendingFetchAuthNavigationCount": self.pending_fetch_auth_navigations.len(),
            "pendingFetchResponseTransferPresent": !self.pending_fetch_response_transfers.is_empty(),
            "pendingSubresourceFetchCount": self.pending_subresource_fetches.len(),
            "inFlightSubresourceFetchCount": self.in_flight_subresource_fetches.len(),
            "pendingSubresourceFetchAuthCount": self.pending_subresource_fetch_auths.len(),
            "pendingSubresourceFetchResponseCount": self.pending_subresource_fetch_responses.len(),
            "empty": self.is_empty(),
        })
    }

    #[cfg(test)]
    pub(crate) fn insert_pending_fetch_request_id_for_test(&mut self, request_id: String) {
        self.pending_fetch_request_ids.insert(request_id);
    }

    #[cfg(test)]
    pub(crate) fn has_pending_fetch_request_id_for_test(&self, request_id: &str) -> bool {
        self.pending_fetch_request_ids.contains(request_id)
    }

    #[cfg(test)]
    pub(crate) fn has_pending_fetch_navigation_for_test(&self, request_id: &str) -> bool {
        self.pending_fetch_navigations.contains_key(request_id)
    }

    #[cfg(test)]
    pub(crate) fn has_pending_fetch_auth_navigation_for_test(&self, request_id: &str) -> bool {
        self.pending_fetch_auth_navigations.contains_key(request_id)
    }

    #[cfg(test)]
    pub(crate) fn has_pending_subresource_fetch_for_test(&self, request_id: &str) -> bool {
        self.pending_subresource_fetches.contains_key(request_id)
    }
}

