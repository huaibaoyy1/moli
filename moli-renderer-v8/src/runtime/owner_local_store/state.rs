pub(super) type LivePageEntryCheckout =
    std::result::Result<LivePageEntry, LivePageEntryCheckoutError>;

pub(super) type RendererPageTurnCheckout = std::result::Result<
    (LivePageEntry, PageTurnTrigger, RendererPageScheduledTurn),
    RendererPageTurnCheckoutError,
>;

#[derive(Debug)]
pub(super) enum RendererPageScheduledTurn {
    Ordinary(Box<RendererPageSchedulerTask>),
    DocumentLifecycle {
        displaced_ordinary: RendererDisplacedOrdinaryTurn,
    },
    /// The admitted notification was already spent before arbitration found a
    /// concrete task. It carries no execution authority and can be settled
    /// directly after restoring the Page entry.
    SpentWake,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RendererDisplacedOrdinaryTurn {
    None,
    ReconsiderWhenLifecycleBlocks,
}

impl RendererDisplacedOrdinaryTurn {
    const fn from_ready_source(has_ready_source: bool) -> Self {
        if has_ready_source {
            Self::ReconsiderWhenLifecycleBlocks
        } else {
            Self::None
        }
    }

    pub(super) const fn requires_reconsideration(self) -> bool {
        !matches!(self, Self::None)
    }
}

pub(super) enum LivePageEntryCheckoutError {
    Busy,
    Retired,
    Missing,
}

pub(super) enum RendererPageTurnCheckoutError {
    NotScheduled,
    Busy,
    Retired,
    Missing,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RendererPageTurnAdmission {
    EnqueueOwnerTurn,
    AlreadyScheduled,
    Retired,
    MissingPage,
}

pub(super) struct RendererPendingPageCreation {
    pub(super) token: RendererPageToken,
    navigation_failure_observer: PageCreationNavigationFailureObserver,
    page_context_cancel_tx: RendererPageContextCancelSender,
    pending_download: Option<RendererPendingDownloadActivation>,
    lifecycle_decider: Option<PendingLifecycleDecision>,
}

pub(super) struct RendererPageCreationResolution {
    outcome: PageCreationResolution<RendererPendingPageCreation, RendererAttachedPage>,
    renderer_output: Option<RendererOutputPublication>,
    retire_page_after_publication: bool,
}

impl RendererPageCreationResolution {
    fn without_renderer_output(
        outcome: PageCreationResolution<RendererPendingPageCreation, RendererAttachedPage>,
    ) -> Self {
        Self {
            outcome,
            renderer_output: None,
            retire_page_after_publication: false,
        }
    }

    fn retiring(
        failure: PageCreationRetirement,
        renderer_output: Option<RendererOutputPublication>,
    ) -> Self {
        Self {
            outcome: PageCreationResolution::Retired { failure },
            renderer_output,
            retire_page_after_publication: true,
        }
    }

    pub(super) fn publish_then_resolve(
        self,
        publish: impl FnOnce(RendererOutputPublication),
    ) -> (
        PageCreationResolution<RendererPendingPageCreation, RendererAttachedPage>,
        bool,
    ) {
        if let Some(output) = self.renderer_output {
            publish(output);
        }
        (self.outcome, self.retire_page_after_publication)
    }
}

impl RendererPendingPageCreation {
    pub(super) fn with_pending_download(
        mut self,
        download: RendererPendingDownloadActivation,
    ) -> Self {
        self.pending_download = Some(download);
        self
    }

    pub(super) fn with_lifecycle_decider(
        mut self,
        target_stage: PageVmInitStage,
        decider: Option<RendererLifecycleDecider>,
    ) -> Self {
        self.lifecycle_decider =
            decider.map(|decider| PendingLifecycleDecision::new(target_stage, decider));
        self
    }

    pub(super) fn has_lifecycle_decider(&self) -> bool {
        self.lifecycle_decider.is_some()
    }

    pub(super) fn take_lifecycle_decider(
        &mut self,
    ) -> Option<(PageVmInitStage, RendererLifecycleDecider)> {
        self.lifecycle_decider
            .take()
            .map(PendingLifecycleDecision::into_parts)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LifecycleGateTurnPolicy {
    Normal,
    Drive { reconsider_displaced_ordinary: bool },
    Park,
}

#[derive(Debug)]
struct LifecycleGate {
    target_stage: PageVmInitStage,
    parked_admitted_wake: bool,
    reconsider_ordinary_on_next_turn: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct ReleasedLifecycleGate {
    pub(super) target_stage: PageVmInitStage,
    pub(super) resume_parked_page_turn: bool,
}

impl LifecycleGate {
    fn new(target_stage: PageVmInitStage) -> Self {
        Self {
            target_stage,
            parked_admitted_wake: false,
            reconsider_ordinary_on_next_turn: false,
        }
    }

    fn turn_policy(
        &mut self,
        entry: &mut LivePageEntry,
        has_eligible_ordinary_source: bool,
    ) -> LifecycleGateTurnPolicy {
        if entry.page_vm().vm().has_pending_location_navigation() {
            self.reconsider_ordinary_on_next_turn = false;
            return LifecycleGateTurnPolicy::Normal;
        }
        match entry.page_vm().document_lifecycle_wait_outcome(
            renderer_document_lifecycle_milestone_for_stage(self.target_stage),
        ) {
            RendererDocumentLifecycleWaitOutcome::Reached(_)
            | RendererDocumentLifecycleWaitOutcome::Interrupted(_) => {
                self.parked_admitted_wake = true;
                LifecycleGateTurnPolicy::Park
            }
            RendererDocumentLifecycleWaitOutcome::Pending
                if matches!(self.target_stage, PageVmInitStage::Load) =>
            {
                self.reconsider_ordinary_on_next_turn = false;
                LifecycleGateTurnPolicy::Normal
            }
            RendererDocumentLifecycleWaitOutcome::Pending
                if entry.pending_document_lifecycle_identity().is_some() =>
            {
                let reconsider_displaced_ordinary =
                    self.reconsider_ordinary_on_next_turn && has_eligible_ordinary_source;
                self.reconsider_ordinary_on_next_turn = false;
                LifecycleGateTurnPolicy::Drive {
                    reconsider_displaced_ordinary,
                }
            }
            RendererDocumentLifecycleWaitOutcome::Pending => {
                self.reconsider_ordinary_on_next_turn = false;
                LifecycleGateTurnPolicy::Normal
            }
        }
    }

    fn settle_lifecycle_turn(&mut self, reconsider_displaced_ordinary: bool) {
        // A lifecycle turn that remains runnable owns the next bounded action:
        // in particular, the interactive transition and DOMContentLoaded stay
        // in the same lifecycle chain. Ordinary work is reconsidered only
        // after the lifecycle reports that it cannot currently progress.
        self.reconsider_ordinary_on_next_turn = reconsider_displaced_ordinary;
    }
}

pub(super) struct RendererFinalizedPageCreation {
    pub(super) attached_page: RendererAttachedPage,
    pub(super) resume_parked_page_turn: bool,
}

pub(super) struct RendererPageCreationCommit {
    finalized: Result<RendererFinalizedPageCreation>,
    renderer_output: Option<RendererOutputPublication>,
}

impl RendererPageCreationCommit {
    pub(super) fn publish_then_finalize(
        self,
        publish: impl FnOnce(RendererOutputPublication),
    ) -> Result<RendererFinalizedPageCreation> {
        if let Some(output) = self.renderer_output {
            publish(output);
        }
        self.finalized
    }
}

pub(super) type NavigationReplyPolicy = RendererNavigationReplyPolicy;

pub(super) enum NavigationInitiatorMetadata {
    Preserve,
    Replace(Option<Url>),
}

pub(super) enum LivePagePendingNavigationCompletion {
    Background,
    PublishedPageCreation {
        navigation_reply_policy: NavigationReplyPolicy,
    },
    CompletePageReplacement {
        navigation_reply_policy: NavigationReplyPolicy,
    },
    CompletePageCreation {
        pending: RendererPendingPageCreation,
        navigation_reply_policy: NavigationReplyPolicy,
    },
    ReplyWithSnapshot {
        reply: Box<RendererPageReply>,
        capture_policy: super::RendererPageStateCapturePolicy,
    },
    ContinueNetworkIdle {
        deadline: std::time::Instant,
        loader: ResourceRequestClient,
    },
    ContinueDomStable {
        deadline: std::time::Instant,
        loader: ResourceRequestClient,
    },
    ContinueSubresourceResponse {
        criteria: SubresourceResponseWaitCriteria,
        deadline: std::time::Instant,
        loader: ResourceRequestClient,
        capture_policy: super::RendererPageStateCapturePolicy,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum LivePageNavigationFailureRecipient {
    Initiator,
    PageCreationObserver,
    Background,
}

impl LivePagePendingNavigationCompletion {
    pub(super) fn continues_committed_document_parser_prefix(&self) -> bool {
        matches!(self, Self::PublishedPageCreation { .. })
    }

    pub(super) fn chain_limit_error_context(&self) -> &'static str {
        match self {
            Self::Background | Self::PublishedPageCreation { .. } => {
                "running background navigation"
            }
            Self::CompletePageCreation { .. } => "creating page",
            Self::CompletePageReplacement { .. } => "replacing page Document",
            Self::ReplyWithSnapshot { .. } => "refreshing page",
            Self::ContinueNetworkIdle { .. } => "waiting for networkidle",
            Self::ContinueDomStable { .. } => "waiting for domstable",
            Self::ContinueSubresourceResponse { .. } => "waiting for subresource response",
        }
    }

    pub(super) fn retires_page_on_navigation_failure(&self) -> bool {
        matches!(
            self,
            Self::CompletePageCreation { .. } | Self::CompletePageReplacement { .. }
        )
    }

    pub(super) fn failure_recipient(&self) -> LivePageNavigationFailureRecipient {
        match self {
            Self::Background => LivePageNavigationFailureRecipient::PageCreationObserver,
            Self::PublishedPageCreation { .. } => LivePageNavigationFailureRecipient::Background,
            Self::CompletePageCreation { .. }
            | Self::CompletePageReplacement { .. }
            | Self::ReplyWithSnapshot { .. }
            | Self::ContinueNetworkIdle { .. }
            | Self::ContinueDomStable { .. }
            | Self::ContinueSubresourceResponse { .. } => {
                LivePageNavigationFailureRecipient::Initiator
            }
        }
    }

    pub(super) fn returns_with_pending_location_navigation(&self) -> bool {
        match self {
            Self::PublishedPageCreation {
                navigation_reply_policy,
            }
            | Self::CompletePageCreation {
                navigation_reply_policy,
                ..
            }
            | Self::CompletePageReplacement {
                navigation_reply_policy,
            } => navigation_reply_policy.returns_with_pending_navigation(),
            Self::Background
            | Self::ReplyWithSnapshot { .. }
            | Self::ContinueNetworkIdle { .. }
            | Self::ContinueDomStable { .. }
            | Self::ContinueSubresourceResponse { .. } => false,
        }
    }

    pub(super) fn detach_command_observer(self) -> (Self, bool) {
        match self {
            Self::CompletePageCreation { .. } | Self::CompletePageReplacement { .. } => {
                (self, false)
            }
            Self::Background
            | Self::PublishedPageCreation { .. }
            | Self::ReplyWithSnapshot { .. }
            | Self::ContinueNetworkIdle { .. }
            | Self::ContinueDomStable { .. }
            | Self::ContinueSubresourceResponse { .. } => (Self::Background, true),
        }
    }
}

pub(super) struct RendererOwnerLocalContext {
    pub(super) owner_state: Arc<RendererOwnerState>,
    pub(super) render_runtime: crate::render_runtime::RenderRuntimeHandle,
    pub(super) local_host_id: RendererOwnerLocalHostId,
    #[cfg(debug_assertions)]
    pub(super) local_thread_id: ThreadId,
}

impl Clone for RendererOwnerLocalContext {
    fn clone(&self) -> Self {
        Self {
            owner_state: self.owner_state.clone(),
            render_runtime: self.render_runtime.clone(),
            local_host_id: self.local_host_id,
            #[cfg(debug_assertions)]
            local_thread_id: self.local_thread_id,
        }
    }
}

#[derive(Default)]
pub(super) struct RendererOwnerLocalStore {
    page_hosts: HashMap<RendererOwnerLocalHostId, RendererOwnerLocalPageHost>,
    prepared_documents: HashMap<RendererPageReservationToken, RendererPreparedDocumentResidence>,
    staged_auxiliary_pages: HashMap<RendererPageReservationToken, PageVm>,
    captured_document_environments:
        HashMap<u64, crate::script_vm::ScriptVmCapturedDocumentEnvironment>,
    page_replacement_reservations: HashMap<RendererPageToken, RendererPageReservationToken>,
    page_task_deadline_index: OwnerDeadlineIndex<RendererPageToken>,
    owner_maintenance_deadline_index: OwnerDeadlineIndex<RendererPageToken>,
    next_host_instance_key: usize,
    next_renderer_document_isolate_reservation_id: u64,
}

pub(super) struct RendererPreparedDocumentResidence {
    pub(super) request: RendererCreateStreamingRawPageRequest,
    pub(super) isolate_allocator: RendererDocumentIsolateAllocator,
    pub(super) isolate_bootstrap: RendererDocumentIsolateBootstrap,
    pub(super) isolate_reservation: RendererDocumentIsolateReservation,
}

pub(super) struct RendererOwnerLocalStoreSession<'a> {
    store: &'a mut RendererOwnerLocalStore,
}

thread_local! {
    static CURRENT_RENDER_RUNTIME_OWNER_LOCAL_STORE: RefCell<Option<NonNull<RendererOwnerLocalStore>>> =
        const { RefCell::new(None) };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(hidden)]
pub struct RendererPageToken {
    pub(super) local_host_id: RendererOwnerLocalHostId,
    #[cfg(debug_assertions)]
    pub(super) local_thread_id: ThreadId,
    pub(super) page_id: PageId,
}

impl RendererPageToken {
    pub(crate) const fn local_host_id(self) -> RendererOwnerLocalHostId {
        self.local_host_id
    }

    pub(crate) const fn page_id(self) -> PageId {
        self.page_id
    }
}

#[cfg(test)]
impl RendererPageToken {
    pub(crate) fn new_for_testing(page_id: PageId) -> Self {
        Self {
            local_host_id: RendererOwnerLocalHostId::new_for_testing(0),
            #[cfg(debug_assertions)]
            local_thread_id: std::thread::current().id(),
            page_id,
        }
    }
}

#[derive(Debug)]
struct RendererOwnerLocalPageHost {
    pages: HashMap<PageId, RendererOwnerLocalPageSlot>,
    reserved_renderer_document_isolates:
        HashMap<PageId, Vec<RendererDocumentIsolateReservationEntry>>,
    instance_key: usize,
}

#[derive(Debug)]
struct RendererPageScriptEnvironmentPin {
    environment: RendererPageScriptEnvironment,
}

impl RendererPageScriptEnvironmentPin {
    fn new(environment: RendererPageScriptEnvironment) -> Self {
        Self { environment }
    }

    fn identity_key(&self) -> usize {
        self.environment.isolate_identity_key()
    }

    fn clear_page_runtime_tasks(&self) {
        self.environment.clear_page_runtime_tasks();
    }
}

#[derive(Debug)]
struct RendererOwnerLocalPageSlot {
    owner_slot: RendererPageSlotHandle,
    turn_scheduler: PageTurnScheduler<LivePageEntry>,
    owner_maintenance: RendererPageOwnerMaintenanceResidence,
    task_sources: RendererPageOwnedTaskSources,
    lifecycle_gate: Option<LifecycleGate>,
    page_creation_navigation_failure_publisher: PageCreationNavigationFailurePublisher,
    script_environment_pin: RendererPageScriptEnvironmentPin,
}

impl RendererOwnerLocalPageSlot {
    fn new(
        owner_slot: RendererPageSlotHandle,
        entry: LivePageEntry,
        task_sources: RendererPageOwnedTaskSources,
        lifecycle_gate: Option<PageVmInitStage>,
        page_creation_navigation_failure_publisher: PageCreationNavigationFailurePublisher,
        script_environment_pin: RendererPageScriptEnvironmentPin,
    ) -> Self {
        Self {
            owner_slot,
            turn_scheduler: PageTurnScheduler::new(entry),
            owner_maintenance: RendererPageOwnerMaintenanceResidence::new(std::time::Instant::now()),
            task_sources,
            lifecycle_gate: lifecycle_gate.map(LifecycleGate::new),
            page_creation_navigation_failure_publisher,
            script_environment_pin,
        }
    }

    fn resident_entry(&self) -> Option<&LivePageEntry> {
        self.turn_scheduler.resident()
    }

    fn resident_entry_mut(&mut self) -> Option<&mut LivePageEntry> {
        self.turn_scheduler.resident_mut()
    }

    fn indexed_owner_maintenance_deadline(&self) -> Option<std::time::Instant> {
        self.owner_maintenance.indexed_deadline()
    }

    fn next_page_task_deadline(&mut self) -> Option<std::time::Instant> {
        let Self {
            turn_scheduler,
            task_sources,
            ..
        } = self;
        let entry = turn_scheduler.resident()?;
        if entry.page_vm().vm().page_clock().is_host_paused() { return None; }
        let timer_deadline = entry.next_javascript_timer_deadline();
        let action_window_deadline = entry.page_vm().next_action_window_deadline();
        let internal_loading_deadline = task_sources
            .next_internal_loading_deadline(entry.page_vm().current_page_internal_loading_owner());
        earliest_deadline(
            earliest_deadline(timer_deadline, action_window_deadline),
            internal_loading_deadline,
        )
    }

    #[cfg(debug_assertions)]
    fn local_page_task_deadline(&self) -> Option<std::time::Instant> {
        let entry = self.turn_scheduler.resident()?;
        if entry.page_vm().vm().page_clock().is_host_paused() { return None; }
        let timer_deadline = entry.next_javascript_timer_deadline();
        let action_window_deadline = entry.page_vm().next_action_window_deadline();
        let internal_loading_deadline = self
            .task_sources
            .local_internal_loading_deadline(entry.page_vm().current_page_internal_loading_owner());
        earliest_deadline(
            earliest_deadline(timer_deadline, action_window_deadline),
            internal_loading_deadline,
        )
    }
}

fn earliest_deadline(
    left: Option<std::time::Instant>,
    right: Option<std::time::Instant>,
) -> Option<std::time::Instant> {
    match (left, right) {
        (Some(left), Some(right)) => Some(left.min(right)),
        (Some(deadline), None) | (None, Some(deadline)) => Some(deadline),
        (None, None) => None,
    }
}

impl Drop for RendererOwnerLocalPageSlot {
    fn drop(&mut self) {
        // This is the stable Page lifetime boundary. A replacement PageVm
        // drops only Document-owned queues; retiring the slot also discards
        // V8 foreground work and typed Page source payloads.
        self.task_sources.clear();
        self.script_environment_pin
            .environment
            .retire_output_stream();
        self.script_environment_pin.clear_page_runtime_tasks();
    }
}

#[derive(Debug)]
struct RendererDocumentIsolateReservationEntry {
    id: u64,
    handle: RendererDocumentIsolateHandle,
    /// The stream opens together with the isolate reservation, before that
    /// isolate is attached to a stable Page slot. Until attachment transfers
    /// lifetime ownership to `RendererPageScriptEnvironmentPin`, this entry
    /// must close the stream on every cancellation/failure path.
    output_journal: RendererTurnOutputJournal,
    retire_output_journal_on_drop: bool,
    /// Initial page creation owns the not-yet-attached consumer set here.
    /// A same-Page replacement reservation reuses the live slot's producer
    /// routes and therefore must not manufacture a second consumer set.
    initial_task_sources: Option<RendererPageOwnedTaskSources>,
    _accounting: RendererDocumentIsolateReservationAccounting,
}

#[derive(Clone)]
pub(crate) struct RendererDocumentIsolateAllocator {
    owner: RendererOwnerLocalContext,
    page_id: PageId,
}

#[derive(Clone)]
pub(crate) struct RendererDocumentIsolateReservation {
    inner: Rc<RendererDocumentIsolateReservationState>,
}

struct RendererDocumentIsolateReservationState {
    token: RendererPageToken,
    reservation_id: u64,
    active: std::cell::Cell<bool>,
}

impl RendererDocumentIsolateAllocator {
    pub(super) fn new(owner: RendererOwnerLocalContext, page_id: PageId) -> Self {
        Self { owner, page_id }
    }

    pub(crate) fn reserve_renderer_document_isolate(
        &self,
        page_runtime_task_source: crate::page_task_queue::PageRuntimeTaskSource,
    ) -> Result<(
        RendererDocumentIsolateBootstrap,
        RendererDocumentIsolateReservation,
    )> {
        bound::reserve_renderer_document_isolate_on_bound_owner_local_store(
            &self.owner,
            self.page_id,
            page_runtime_task_source,
        )
    }
}

impl RendererDocumentIsolateReservation {
    fn token(&self) -> RendererPageToken {
        self.inner.token
    }

    fn reservation_id(&self) -> u64 {
        self.inner.reservation_id
    }

    fn disarm_for_attach(&self) {
        self.inner.active.set(false);
    }

    pub(crate) fn is_active(&self) -> bool {
        self.inner.active.get()
    }
}

impl std::fmt::Debug for RendererDocumentIsolateReservation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RendererDocumentIsolateReservation")
            .field("token", &self.inner.token)
            .field("reservation_id", &self.inner.reservation_id)
            .field("active", &self.inner.active.get())
            .finish()
    }
}

impl Drop for RendererDocumentIsolateReservationState {
    fn drop(&mut self) {
        if self.active.get() && has_current_render_runtime_owner_local_store() {
            bound::remove_reserved_renderer_document_isolate_on_bound_owner_local_store(
                self.token,
                self.reservation_id,
            );
            self.active.set(false);
        }
    }
}

