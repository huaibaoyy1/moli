use super::*;

#[derive(Debug, Default)]
pub struct TargetFetchOwner {
    pub(super) config: TargetFetchConfig,
    pub(super) pending: TargetFetchState,
}

impl TargetFetchOwner {
    pub(crate) fn pending_state(&self) -> &TargetFetchState {
        &self.pending
    }

    #[cfg(test)]
    pub(crate) fn pending_state_mut(&mut self) -> &mut TargetFetchState {
        &mut self.pending
    }

    pub(crate) fn configure(
        &mut self,
        session_id: Option<String>,
        handle_auth_requests: bool,
        patterns: Vec<FetchInterceptionPattern>,
    ) {
        self.config
            .configure(session_id, handle_auth_requests, patterns);
    }

    pub(crate) fn add_network_intercept(
        &mut self,
        intercept_id: String,
        session_id: Option<String>,
        handle_auth_requests: bool,
        auth_url_patterns: Vec<String>,
        patterns: Vec<FetchInterceptionPattern>,
    ) {
        self.config.add_network_intercept(
            intercept_id,
            session_id,
            handle_auth_requests,
            auth_url_patterns,
            patterns,
        );
    }

    pub(crate) fn remove_network_intercept(&mut self, intercept_id: &str) -> bool {
        self.config.remove_network_intercept(intercept_id)
    }

    #[cfg(test)]
    pub(crate) fn reset_config(&mut self) {
        self.config.reset();
    }

    pub(crate) fn remove_fetch_session(&mut self, session_id: Option<&str>) -> bool {
        self.config.remove_fetch_session(session_id)
    }

    pub(crate) fn config_snapshot(&self) -> TargetFetchConfig {
        self.config.clone()
    }

    #[cfg(test)]
    pub(crate) fn config_snapshot_for_session(
        &self,
        session_id: Option<&str>,
    ) -> TargetFetchConfig {
        self.config.config_snapshot_for_session(session_id)
    }

    #[cfg(test)]
    pub(crate) fn is_enabled(&self) -> bool {
        self.config.is_enabled()
    }

    pub(crate) fn contains_pending_request(&self, request_id: &str) -> bool {
        self.pending.contains_pending_request(request_id)
    }

    pub(crate) fn moli_memory_diagnostics(&self) -> Value {
        json!({
            "enabled": self.config.enabled,
            "patternCount": self.config.patterns.len(),
            "hasSession": self.config.session_id.is_some(),
            "handleAuthRequests": self.config.handle_auth_requests,
            "pending": self.pending.moli_memory_diagnostics(),
        })
    }

    #[cfg(test)]
    pub(crate) fn event_session_id<'a>(
        &'a self,
        default_session_id: Option<&'a str>,
    ) -> Option<&'a str> {
        self.config.session_id().or(default_session_id)
    }

    #[cfg(test)]
    pub(crate) fn handle_auth_requests(&self) -> bool {
        self.config.handle_auth_requests()
    }

    #[cfg(test)]
    pub(crate) fn subresource_interception_snapshot(
        &self,
    ) -> TargetFetchSubresourceInterceptionSnapshot {
        self.config.subresource_interception_snapshot()
    }

    pub(crate) fn subresource_interception_config(
        &self,
    ) -> (bool, Option<moli_core::page::SubresourceResourceType>) {
        self.config.subresource_interception_config()
    }

    #[cfg(test)]
    pub(crate) fn matching_document_request_stage(&self, url: &Url) -> Option<FetchRequestStage> {
        self.config.matching_document_request_stage(url)
    }

    pub(crate) fn register_pending_fetch_navigation_request(
        &mut self,
        pending: PendingFetchNavigation,
    ) {
        self.pending
            .register_pending_fetch_navigation_request(pending);
    }

    pub(crate) fn drop_active_fetch_response_body_streams(&mut self) {
        for request_id in self
            .pending
            .pending_fetch_response_transfers
            .drop_active_body_streams()
        {
            self.pending.pending_fetch_request_ids.remove(&request_id);
        }
    }

    pub(crate) fn take_superseded_document_navigations(
        &mut self,
        current: &DocumentNavigationToken,
    ) -> Vec<(Option<DocumentNavigationToken>, NavigationDispatchState)> {
        self.pending.take_superseded_document_navigations(current)
    }

    pub(crate) fn consume_pending_request_action(
        &mut self,
        request_id: &str,
    ) -> Result<(), &'static str> {
        self.pending.consume_pending_request_action(request_id)
    }

    pub(crate) fn take_pending_fetch_navigation_for_action_session(
        &mut self,
        request_id: &str,
        action_session_id: Option<&str>,
    ) -> Option<PendingFetchNavigation> {
        self.pending
            .take_pending_fetch_navigation_for_action_session(request_id, action_session_id)
    }

    pub(crate) fn take_pending_fetch_auth_navigation_for_action_session(
        &mut self,
        request_id: &str,
        action_session_id: Option<&str>,
    ) -> Option<PendingFetchAuthNavigation> {
        self.pending
            .take_pending_fetch_auth_navigation_for_action_session(request_id, action_session_id)
    }

    pub(crate) fn register_pending_fetch_auth_navigation(
        &mut self,
        request_id: String,
        pending: PendingFetchAuthNavigation,
    ) {
        self.pending
            .register_pending_fetch_auth_navigation(request_id, pending);
    }

    pub(crate) fn register_pending_fetch_response_navigation(
        &mut self,
        request_id: String,
        document_navigation_token: Option<crate::conn::state::DocumentNavigationToken>,
        navigation: NavigationDispatchState,
        body: DocumentBodySource,
    ) {
        self.pending.register_pending_fetch_response_navigation(
            request_id,
            document_navigation_token,
            navigation,
            body,
        );
    }

    pub(crate) fn take_fetch_response_transfer_for_cancellation(
        &mut self,
        request_id: &str,
    ) -> Option<PausedDocumentTransfer> {
        self.pending
            .take_fetch_response_transfer_for_cancellation(request_id)
    }

    pub(crate) fn take_available_fetch_response_transfer(
        &mut self,
        request_id: &str,
    ) -> Option<PausedDocumentTransfer> {
        self.pending
            .take_available_fetch_response_transfer(request_id)
    }

    pub(crate) fn register_pending_fetch_response_transfer(
        &mut self,
        request_id: String,
        transfer: PausedDocumentTransfer,
    ) {
        self.pending
            .register_pending_fetch_response_transfer(request_id, transfer);
    }

    pub(crate) fn pending_subresource_fetch_response_request(
        &self,
        request_id: &str,
        session_id: Option<&str>,
    ) -> Option<&PendingSubresourceFetchResponseRequest> {
        self.pending
            .pending_subresource_fetch_response_request(request_id, session_id)
    }

    pub(crate) fn mark_pending_subresource_fetch_response_body_taken_as_stream(
        &mut self,
        request_id: &str,
        session_id: Option<&str>,
    ) -> bool {
        self.pending
            .mark_pending_subresource_fetch_response_body_taken_as_stream(request_id, session_id)
    }

    pub(crate) fn take_pending_subresource_fetch_request(
        &mut self,
        request_id: &str,
        session_id: Option<&str>,
    ) -> Option<PendingSubresourceFetchRequest> {
        self.pending
            .take_pending_subresource_fetch_request(request_id, session_id)
    }

    pub(crate) fn take_pending_subresource_fetch_auth_request(
        &mut self,
        request_id: &str,
        session_id: Option<&str>,
    ) -> Option<PendingSubresourceFetchAuthRequest> {
        self.pending
            .take_pending_subresource_fetch_auth_request(request_id, session_id)
    }

    pub(crate) fn take_pending_subresource_fetch_response_request(
        &mut self,
        request_id: &str,
        session_id: Option<&str>,
    ) -> Option<PendingSubresourceFetchResponseRequest> {
        self.pending
            .take_pending_subresource_fetch_response_request(request_id, session_id)
    }

    pub(crate) fn take_in_flight_subresource_fetch_request(
        &mut self,
        internal_id: u64,
    ) -> Option<InFlightSubresourceFetchRequest> {
        self.pending
            .take_in_flight_subresource_fetch_request(internal_id)
    }

    pub(crate) fn claim_subresource_continue_request(
        &mut self,
        expected_page_owner: &crate::conn::state::TargetPageResidenceIdentity,
        internal_id: u64,
        session_id: Option<&str>,
        allow_pending_completion: bool,
    ) -> Option<ClaimedSubresourceContinueRequest> {
        self.pending.claim_subresource_continue_request(
            expected_page_owner,
            internal_id,
            session_id,
            allow_pending_completion,
        )
    }

    pub(crate) fn in_flight_subresource_fetch_request_id(&self, internal_id: u64) -> Option<&str> {
        self.pending
            .in_flight_subresource_fetch_request_id(internal_id)
    }

    pub(crate) fn in_flight_subresource_fetch_request_page_owner(
        &self,
        internal_id: u64,
    ) -> Option<&crate::conn::state::TargetPageResidenceIdentity> {
        self.pending
            .in_flight_subresource_fetch_request_page_owner(internal_id)
    }

    pub(crate) fn register_pending_subresource_fetch_request(
        &mut self,
        request_id: String,
        pending: PendingSubresourceFetchRequest,
    ) {
        self.pending
            .register_pending_subresource_fetch_request(request_id, pending);
    }

    pub(crate) fn register_in_flight_subresource_fetch_request(
        &mut self,
        request_id: Option<String>,
        pending: PendingSubresourceFetchRequest,
    ) {
        self.pending
            .register_in_flight_subresource_fetch_request(request_id, pending);
    }

    pub(crate) fn register_in_flight_response_stage_subresource_fetch_request(
        &mut self,
        request_id: Option<String>,
        pending: PendingSubresourceFetchRequest,
        response_stage_blocked_intercepts: Vec<DevToolsNetworkInterceptId>,
    ) {
        self.pending
            .register_in_flight_response_stage_subresource_fetch_request(
                request_id,
                pending,
                response_stage_blocked_intercepts,
            );
    }

    pub(crate) fn register_in_flight_subresource_fetch_request_with_response_match_policy(
        &mut self,
        request_id: Option<String>,
        pending: PendingSubresourceFetchRequest,
        response_stage_url_match_policy: ResponseStageUrlMatchPolicy,
    ) {
        self.pending
            .register_in_flight_subresource_fetch_request_with_response_match_policy(
                request_id,
                pending,
                response_stage_url_match_policy,
            );
    }

    pub(crate) fn register_pending_subresource_fetch_auth_request(
        &mut self,
        request_id: String,
        pending: PendingSubresourceFetchAuthRequest,
    ) {
        self.pending
            .register_pending_subresource_fetch_auth_request(request_id, pending);
    }

    pub(crate) fn register_pending_subresource_fetch_response_request(
        &mut self,
        request_id: String,
        pending: PendingSubresourceFetchResponseRequest,
    ) {
        self.pending
            .register_pending_subresource_fetch_response_request(request_id, pending);
    }

    pub(crate) fn open_pending_fetch_response_body_stream(
        &mut self,
        runtime_slot: &mut TargetRuntimeSlot,
        request_id: &str,
        handle: String,
    ) -> anyhow::Result<Option<String>> {
        self.pending
            .open_pending_fetch_response_body_stream(runtime_slot, request_id, handle)
    }

    pub(crate) fn start_pending_fetch_response_body_stream_read(
        &mut self,
        handle: &str,
        offset: Option<usize>,
        size: Option<usize>,
    ) -> PendingFetchResponseBodyStreamReadStart {
        self.pending
            .start_pending_fetch_response_body_stream_read(handle, offset, size)
    }

    pub(crate) fn start_pending_fetch_response_body_read(
        &mut self,
        request_id: &str,
    ) -> Option<PendingDocumentBodyRead> {
        self.pending
            .start_pending_fetch_response_body_read(request_id)
    }

    pub(crate) fn finish_pending_fetch_response_body_read<T>(
        &mut self,
        completed: CompletedDocumentBodyRead<T>,
    ) -> Option<anyhow::Result<T>> {
        self.pending
            .finish_pending_fetch_response_body_read(completed)
    }

    pub(crate) fn finish_pending_fetch_response_body_stream_read(
        &mut self,
        runtime_slot: &mut TargetRuntimeSlot,
        completed: crate::conn::fetch_support::CompletedFetchResponseBodyStreamReadDispatch,
    ) -> PendingFetchResponseBodyStreamRead {
        self.pending
            .finish_pending_fetch_response_body_stream_read(runtime_slot, completed)
    }

    pub(crate) fn close_pending_fetch_response_body_stream(&mut self, handle: &str) -> bool {
        self.pending
            .close_pending_fetch_response_body_stream(handle)
    }

    #[cfg(test)]
    pub(crate) fn has_in_flight_subresource_fetches_for_test(&self) -> bool {
        !self.pending.in_flight_subresource_fetches.is_empty()
    }

    #[cfg(test)]
    pub(crate) fn has_pending_subresource_fetch_for_test(&self, request_id: &str) -> bool {
        self.pending
            .pending_subresource_fetches
            .contains_key(request_id)
    }

    #[cfg(test)]
    pub(crate) fn has_pending_fetch_navigation_for_test(&self, request_id: &str) -> bool {
        self.pending
            .pending_fetch_navigations
            .contains_key(request_id)
    }

    #[cfg(test)]
    pub(crate) fn has_pending_fetch_request_id_for_test(&self, request_id: &str) -> bool {
        self.pending.pending_fetch_request_ids.contains(request_id)
    }

    #[cfg(test)]
    pub(crate) fn register_pending_fetch_request_id_for_test(&mut self, request_id: String) {
        self.pending.pending_fetch_request_ids.insert(request_id);
    }

    #[cfg(test)]
    pub(crate) fn has_pending_fetch_auth_navigation_for_test(&self, request_id: &str) -> bool {
        self.pending
            .pending_fetch_auth_navigations
            .contains_key(request_id)
    }

    #[cfg(test)]
    pub(crate) fn has_pending_fetch_state_for_test(&self) -> bool {
        !self.pending.pending_fetch_request_ids.is_empty()
            || !self.pending.pending_fetch_navigations.is_empty()
            || !self.pending.pending_fetch_auth_navigations.is_empty()
            || !self.pending.pending_subresource_fetches.is_empty()
            || !self.pending.pending_subresource_fetch_auths.is_empty()
            || !self.pending.pending_subresource_fetch_responses.is_empty()
            || !self.pending.pending_fetch_response_transfers.is_empty()
            || !self.pending.in_flight_subresource_fetches.is_empty()
    }

    #[cfg(test)]
    pub(crate) fn pending_fetch_response_transfer_is_pending_for_test(
        &self,
        request_id: &str,
    ) -> bool {
        self.pending
            .pending_fetch_response_transfers
            .get(request_id)
            .is_some_and(PausedDocumentTransfer::is_pending)
    }

    #[cfg(test)]
    pub(crate) fn active_fetch_response_body_stream_request_id_for_test(
        &self,
        handle: &str,
    ) -> Option<&str> {
        self.pending
            .pending_fetch_response_transfers
            .active_body_stream_request_id(handle)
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
        self.pending.drain_pending_requests()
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
        self.pending
            .drain_pending_requests_for_disable_session(session_id)
    }

    pub(crate) fn clear_pending(&mut self) {
        self.pending.clear();
    }
}

