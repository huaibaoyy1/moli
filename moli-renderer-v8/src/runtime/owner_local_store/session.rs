impl RendererOwnerLocalStoreSession<'_> {
    fn reserve_renderer_document_isolate(
        &mut self,
        owner: &RendererOwnerLocalContext,
        page_id: PageId,
        page_runtime_task_source: crate::page_task_queue::PageRuntimeTaskSource,
    ) -> Result<(
        RendererDocumentIsolateBootstrap,
        RendererDocumentIsolateReservation,
    )> {
        self.store.reserve_renderer_document_isolate_for_owner(
            owner,
            page_id,
            page_runtime_task_source,
        )
    }

    fn remove_reserved_renderer_document_isolate(
        &mut self,
        token: RendererPageToken,
        reservation_id: u64,
    ) {
        self.store
            .remove_reserved_renderer_document_isolate(token, reservation_id)
    }

    fn install_page_vm(
        &mut self,
        owner: &RendererOwnerLocalContext,
        requested_url: Url,
        navigation_initiator_url: Option<Url>,
        navigation_redirected: bool,
        navigation_redirect_count: usize,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        vm: PageVm,
        pending_download: Option<RendererPendingDownloadActivation>,
        lifecycle_gate: Option<PageVmInitStage>,
    ) -> Result<RendererPendingPageCreation> {
        self.store.install_page_vm_for_owner(
            owner,
            requested_url,
            navigation_initiator_url,
            navigation_redirected,
            navigation_redirect_count,
            response_status,
            response_headers,
            vm,
            pending_download,
            lifecycle_gate,
        )
    }

    fn install_phase_one_blocked_page_for_owner(
        &mut self,
        owner: &RendererOwnerLocalContext,
        requested_url: Url,
        navigation_initiator_url: Option<Url>,
        navigation_redirected: bool,
        navigation_redirect_count: usize,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        pending_navigation: PageVmPendingPhaseOneNavigation,
        lifecycle_gate: Option<PageVmInitStage>,
    ) -> Result<RendererPendingPageCreation> {
        self.store.install_phase_one_blocked_page_for_owner(
            owner,
            requested_url,
            navigation_initiator_url,
            navigation_redirected,
            navigation_redirect_count,
            response_status,
            response_headers,
            pending_navigation,
            lifecycle_gate,
        )
    }

    fn finalize_pending_page_creation(
        &mut self,
        pending: RendererPendingPageCreation,
    ) -> RendererPageCreationCommit {
        self.store.finalize_pending_page_creation(pending)
    }

    fn take_entry_for_command(&mut self, token: RendererPageToken) -> Result<LivePageEntry> {
        self.store.take_entry_for_command(token)
    }

    fn checkout_entry_for_owner_turn(&mut self, token: RendererPageToken) -> LivePageEntryCheckout {
        self.store.checkout_entry_for_owner_turn(token)
    }

    fn remove_page(&mut self, token: RendererPageToken) {
        self.store.remove_page(token)
    }

    fn restore_entry_after_command(&mut self, token: RendererPageToken, entry: LivePageEntry) {
        self.store.restore_entry_after_command(token, entry);
    }

    fn restore_retiring_entry_after_command(
        &mut self,
        token: RendererPageToken,
        entry: RetiringPageEntry,
    ) {
        self.store
            .restore_retiring_entry_after_command(token, entry);
    }

    pub(super) fn current_page_state_for_testing(
        &mut self,
        token: RendererPageToken,
    ) -> Result<Arc<RendererPageState>> {
        self.store.current_page_state_for_testing(token)
    }

    pub(super) fn renderer_page_view_for_testing(
        &mut self,
        token: RendererPageToken,
    ) -> Result<RendererPageView> {
        self.store.renderer_page_view_for_testing(token)
    }

    pub(super) fn owner_slot_for_testing(
        &mut self,
        token: RendererPageToken,
    ) -> Result<RendererPageSlotHandle> {
        self.store.owner_slot_for_testing(token)
    }

    pub(super) fn host_instance_key_for_testing(
        &mut self,
        token: RendererPageToken,
    ) -> Result<usize> {
        self.store.host_instance_key_for_testing(token)
    }

    pub(super) fn host_unique_document_isolate_count_for_testing(
        &mut self,
        token: RendererPageToken,
    ) -> Result<usize> {
        self.store
            .host_unique_document_isolate_count_for_testing(token)
    }
}

