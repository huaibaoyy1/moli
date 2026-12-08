impl RendererOwnerLocalStore {
    pub(super) fn reserve_live_page_replacement(
        &mut self,
        token: RendererPageToken,
        reservation_nonce: u64,
    ) -> Result<RendererPageReservationToken> {
        let page = self
            .page_hosts
            .get(&token.local_host_id)
            .and_then(|host| host.pages.get(&token.page_id))
            .ok_or_else(|| anyhow!("replacement Page no longer exists"))?;
        let current = page.owner_slot.entry();
        ensure!(current.is_active(), "replacement Page is retired");
        let reservation = RendererPageReservationToken::for_replacement(
            token,
            current.vm_creation_id(),
            reservation_nonce,
        );
        if let Some(previous) = self
            .page_replacement_reservations
            .insert(token, reservation)
        {
            self.cancel_prepared_document(previous);
        }
        Ok(reservation)
    }

    pub(super) fn store_prepared_document(
        &mut self,
        token: RendererPageReservationToken,
        residence: RendererPreparedDocumentResidence,
    ) -> Result<()> {
        if token.replacement.is_some()
            && let Err(error) = self.validate_live_page_replacement_reservation(token)
        {
            self.drop_prepared_document_residence(residence);
            return Err(error);
        }
        match self.prepared_documents.entry(token) {
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(residence);
                Ok(())
            }
            std::collections::hash_map::Entry::Occupied(_) => Err(anyhow!(
                "renderer owner already tracks prepared document for page {}",
                token.page_id().as_u64()
            )),
        }
    }

    pub(super) fn take_prepared_document(
        &mut self,
        token: RendererPageReservationToken,
    ) -> Result<RendererPreparedDocumentResidence> {
        if token.replacement.is_some() {
            let page = self.validate_live_page_replacement_reservation(token)?;
            self.page_replacement_reservations.remove(&page);
        }
        self.prepared_documents.remove(&token).ok_or_else(|| {
            anyhow!(
                "renderer owner no longer tracks prepared document for page {}",
                token.page_id().as_u64()
            )
        })
    }

    pub(super) fn update_prepared_document_commit_configuration(
        &mut self,
        token: RendererPageReservationToken,
        configuration: crate::runtime::RendererPreparedDocumentCommitConfiguration,
    ) -> Result<()> {
        let residence = self.prepared_documents.get_mut(&token).ok_or_else(|| {
            anyhow!(
                "renderer owner no longer tracks prepared document for page {}",
                token.page_id().as_u64()
            )
        })?;
        macro_rules! apply_configuration {
            ($request:expr) => {{
                let request = $request;
                request.web_mcp_invocation = configuration.web_mcp_invocation;
                request.document_start_scripts = configuration.document_start_scripts;
                #[cfg(feature = "devtools-protocol")]
                { request.runtime_bindings = configuration.runtime_bindings; }
                #[cfg(feature = "devtools-protocol")]
                { request.runtime_inspector_session_restore_snapshots =
                    configuration.runtime_inspector_session_restore_snapshots; }
                request.runtime_isolated_worlds = configuration.runtime_isolated_worlds;
                request.permission_overrides = configuration.permission_overrides;
                request.extra_http_headers = configuration.extra_http_headers;
                request.document_settings = configuration.document_settings;
                request
                    .loader
                    .replace_browser_resource_runtime(configuration.browser_resource_runtime);
                request.navigator_identity = configuration.navigator_identity;
                request.network_offline = configuration.network_offline;
                request
                    .loader
                    .set_bypass_service_worker(configuration.bypass_service_worker);
                request
                    .loader
                    .set_cache_disabled(configuration.cache_disabled);
                request.blocked_url_patterns = configuration.blocked_url_patterns;
                request.fetch_subresource_interception_enabled =
                    configuration.fetch_subresource_interception_enabled;
                request.fetch_subresource_interception_resource_type =
                    configuration.fetch_subresource_interception_resource_type;
            }};
        }
        apply_configuration!(&mut residence.request);
        Ok(())
    }

    pub(super) fn cancel_live_page_replacement_reservation(
        &mut self,
        token: RendererPageToken,
        reservation_nonce: u64,
    ) {
        let current = self
            .page_replacement_reservations
            .get(&token)
            .copied()
            .filter(|reservation| {
                reservation
                    .replacement
                    .is_some_and(|admission| admission.reservation_nonce == reservation_nonce)
            });
        if let Some(current) = current {
            self.cancel_prepared_document(current);
        }
    }

    pub(super) fn cancel_prepared_document(&mut self, token: RendererPageReservationToken) {
        self.page_replacement_reservations
            .retain(|_, current| *current != token);
        if let Some(residence) = self.prepared_documents.remove(&token) {
            self.drop_prepared_document_residence(residence);
        }
    }

    pub(super) fn validate_live_page_replacement_reservation(
        &self,
        reservation: RendererPageReservationToken,
    ) -> Result<RendererPageToken> {
        let admission = reservation
            .replacement
            .ok_or_else(|| anyhow!("an initial Page reservation cannot replace a Document"))?;
        let token = RendererPageToken {
            local_host_id: reservation.local_host_id,
            page_id: reservation.page_id,
            #[cfg(debug_assertions)]
            local_thread_id: std::thread::current().id(),
        };
        ensure!(
            self.page_replacement_reservations.get(&token) == Some(&reservation),
            "Page Document replacement reservation has been superseded or canceled"
        );
        let page = self
            .page_hosts
            .get(&token.local_host_id)
            .and_then(|host| host.pages.get(&token.page_id))
            .ok_or_else(|| anyhow!("replacement Page no longer exists"))?;
        let current = page.owner_slot.entry();
        ensure!(current.is_active(), "replacement Page is retired");
        ensure!(
            current.vm_creation_id() == admission.expected_vm_creation_id,
            "stale prepared replacement expected PageVm {}, current PageVm {}",
            admission.expected_vm_creation_id,
            current.vm_creation_id()
        );
        Ok(token)
    }

    fn drop_prepared_document_residence(&mut self, residence: RendererPreparedDocumentResidence) {
        let reservation_token = residence.isolate_reservation.token();
        let reservation_id = residence.isolate_reservation.reservation_id();
        self.remove_reserved_renderer_document_isolate(reservation_token, reservation_id);
        residence.isolate_reservation.disarm_for_attach();
        drop(residence);
    }

    fn publish_page_navigation_failure(
        &mut self,
        token: RendererPageToken,
        failure: PageNavigationOwnerFailure,
    ) -> Result<PageCreationNavigationFailurePublication> {
        #[cfg(debug_assertions)]
        Self::ensure_token_thread(&token)?;
        let page_slot = self
            .page_hosts
            .get_mut(&token.local_host_id)
            .and_then(|host| host.pages.get_mut(&token.page_id))
            .ok_or_else(|| {
                anyhow!(
                    "renderer local host no longer tracks page {}",
                    token.page_id.as_u64()
                )
            })?;
        Ok(page_slot
            .page_creation_navigation_failure_publisher
            .publish(failure))
    }

    fn resolve_pending_page_creation(
        &mut self,
        pending: RendererPendingPageCreation,
        document: RendererDocumentLifecycleIdentity,
        target_stage: PageVmInitStage,
        navigation_reply_policy: NavigationReplyPolicy,
    ) -> RendererPageCreationResolution {
        // Failure selection and lifecycle entry checkout are one owner-local
        // operation. The creation observer was registered before this Page
        // could run navigation work, so a concrete navigation terminal must
        // win before its generic lifecycle wait resumes.
        let token = pending.token;
        let mut entry = match self.take_entry_for_command(token) {
            Ok(entry) => entry,
            Err(error) => {
                return RendererPageCreationResolution::without_renderer_output(
                    PageCreationResolution::EntryUnavailable { error },
                );
            }
        };
        if let Some(failure) = pending.navigation_failure_observer.failure() {
            let renderer_output = entry.page_vm_mut().settle_renderer_output_publication();
            self.restore_entry_after_command(token, entry);
            return RendererPageCreationResolution::retiring(
                PageCreationRetirement::NavigationFailed(failure),
                renderer_output,
            );
        }
        let observation = observe_document_lifecycle_on_entry(&mut entry, document, target_stage);
        // A load handler can enqueue a same-Document navigation in the turn
        // that reaches the requested milestone. Page creation with
        // `FollowBeforeReply` must observe that navigation before publishing
        // the old Document; generic lifecycle observers still treat the
        // milestone itself as reached.
        let observation = bound::reconcile_page_creation_lifecycle_observation(
            observation,
            entry.page_vm().vm().has_pending_location_navigation(),
        );
        match observation {
            DocumentLifecycleObserverOutcome::Reached => {
                self.commit_observed_page_creation(pending, entry)
            }
            DocumentLifecycleObserverOutcome::NavigationPending
                if navigation_reply_policy.returns_with_pending_navigation() =>
            {
                self.commit_observed_page_creation(pending, entry)
            }
            DocumentLifecycleObserverOutcome::Pending
            | DocumentLifecycleObserverOutcome::NavigationPending => {
                self.restore_entry_after_command(token, entry);
                RendererPageCreationResolution::without_renderer_output(
                    PageCreationResolution::Waiting { pending, document },
                )
            }
            DocumentLifecycleObserverOutcome::DocumentReplaced { document } => {
                self.restore_entry_after_command(token, entry);
                RendererPageCreationResolution::without_renderer_output(
                    PageCreationResolution::Waiting { pending, document },
                )
            }
            DocumentLifecycleObserverOutcome::Interrupted(termination) => self
                .retire_checked_out_page_creation(
                    token,
                    entry,
                    PageCreationRetirement::LifecycleInterrupted {
                        target_stage,
                        termination,
                    },
                ),
            DocumentLifecycleObserverOutcome::MissingResident => self
                .retire_checked_out_page_creation(
                    token,
                    entry,
                    PageCreationRetirement::MissingLifecycleResident {
                        target_stage,
                        document,
                    },
                ),
        }
    }

    fn host_for_id(
        &mut self,
        owner_key: RendererOwnerLocalHostId,
    ) -> &mut RendererOwnerLocalPageHost {
        if !self.page_hosts.contains_key(&owner_key) {
            let host = RendererOwnerLocalPageHost {
                pages: HashMap::new(),
                reserved_renderer_document_isolates: HashMap::new(),
                instance_key: self.next_host_instance_key,
            };
            self.next_host_instance_key = self.next_host_instance_key.saturating_add(1);
            self.page_hosts.insert(owner_key, host);
        }
        self.page_hosts
            .get_mut(&owner_key)
            .expect("renderer owner local runtime should retain host after insertion")
    }

    fn host_by_id_mut(
        &mut self,
        host_id: RendererOwnerLocalHostId,
    ) -> Result<&mut RendererOwnerLocalPageHost> {
        self.page_hosts.get_mut(&host_id).ok_or_else(|| {
            anyhow!(
                "renderer owner local runtime no longer tracks host {}",
                host_id.as_u64()
            )
        })
    }

    fn reserve_renderer_document_isolate_for_owner(
        &mut self,
        owner: &RendererOwnerLocalContext,
        page_id: PageId,
        page_runtime_task_source: crate::page_task_queue::PageRuntimeTaskSource,
    ) -> Result<(
        RendererDocumentIsolateBootstrap,
        RendererDocumentIsolateReservation,
    )> {
        debug_assert!(
            is_on_named_owner_execution_lane_for(&owner.owner_state.local_executor),
            "renderer document isolate reservation must execute on the matching named owner lane"
        );
        let token = renderer_page_token_for_owner_context(owner, page_id);
        #[cfg(debug_assertions)]
        Self::ensure_token_thread(&token)?;
        if let Some(environment) = self
            .page_hosts
            .get(&owner.local_host_id)
            .and_then(|host| host.pages.get(&page_id))
            .map(|page| page.script_environment_pin.environment.clone())
        {
            let bootstrap = environment.bootstrap_replacement_document_isolate()?;
            let reservation_id = self.next_renderer_document_isolate_reservation_id;
            self.next_renderer_document_isolate_reservation_id = reservation_id
                .checked_add(1)
                .expect("renderer Document reservation identities must not wrap");
            self.host_for_id(owner.local_host_id)
                .reserved_renderer_document_isolates
                .entry(page_id)
                .or_default()
                .push(RendererDocumentIsolateReservationEntry {
                    id: reservation_id,
                    handle: bootstrap.clone_renderer_document_isolate_handle_for_owner_retention(),
                    output_journal: environment.output_journal(),
                    retire_output_journal_on_drop: false,
                    initial_task_sources: None,
                    _accounting: RendererDocumentIsolateReservationAccounting::new(),
                });
            return Ok((
                bootstrap,
                RendererDocumentIsolateReservation {
                    inner: Rc::new(RendererDocumentIsolateReservationState {
                        token,
                        reservation_id,
                        active: std::cell::Cell::new(true),
                    }),
                },
            ));
        }
        let existing_page_routes = self
            .page_hosts
            .get(&owner.local_host_id)
            .and_then(|host| host.pages.get(&page_id))
            .map(|page_slot| page_slot.task_sources.producer_routes());
        let (runtime_wake, owner_wake) = page_runtime_task_source
            .owner_attached_page_source_wakes()
            .ok_or_else(|| anyhow!("owner-reserved Page sources require a stable owner wake"))?;
        let (initial_task_sources, producer_routes) = match existing_page_routes {
            Some(producer_routes) => (None, producer_routes),
            None => {
                let (task_sources, producer_routes) =
                    RendererPageOwnedTaskSources::new(runtime_wake, owner_wake);
                (Some(task_sources), producer_routes)
            }
        };
        page_runtime_task_source.bind_page_task_producer_routes(producer_routes)?;
        let v8_foreground_task_sender = page_runtime_task_source
            .v8_foreground_task_sender()
            .ok_or_else(|| anyhow!("owner-reserved Page is missing its V8 foreground source"))?;
        let bootstrap = RendererDocumentIsolateHandle::new_owner_reserved_page(
            v8_foreground_task_sender,
            &owner.owner_state.devtools_target_shutdown_registry,
            owner.owner_state.inspector_io_wake_tx.clone(),
        )?;
        let host_handle = bootstrap.clone_renderer_document_isolate_handle_for_owner_retention();
        let reservation_id = self.next_renderer_document_isolate_reservation_id;
        self.next_renderer_document_isolate_reservation_id = self
            .next_renderer_document_isolate_reservation_id
            .saturating_add(1);
        let page_inspector =
            DocumentInspectorBinding::new(bootstrap.inspector_isolate_backend_handle());
        let output_stream = RendererOutputStreamIdentity::new_page(
            owner.local_host_id,
            page_id,
            page_inspector.agent_token(),
        );
        let output_journal = match owner
            .owner_state
            .browser_context_runtime
            .renderer_output_transport_sender()
        {
            Some(transport) => {
                RendererTurnOutputJournal::new_with_transport(output_stream, transport)
            }
            None => RendererTurnOutputJournal::new(output_stream),
        };
        #[cfg(feature = "devtools-protocol")]
        let page_inspector = page_inspector.with_output_journal(output_journal.clone());
        let page_script_environment = RendererPageScriptEnvironment::new(
            page_id.as_u64(),
            host_handle.clone(),
            bootstrap.inspector_isolate_backend_handle(),
            page_runtime_task_source,
            output_journal.clone(),
        );
        page_script_environment
            .bind_auxiliary_allocator(RendererAuxiliaryPageAllocator::new(owner.clone(), page_id));
        let host = self.host_for_id(owner.local_host_id);
        host.reserved_renderer_document_isolates
            .entry(page_id)
            .or_default()
            .push(RendererDocumentIsolateReservationEntry {
                id: reservation_id,
                handle: host_handle,
                output_journal,
                retire_output_journal_on_drop: true,
                initial_task_sources,
                _accounting: RendererDocumentIsolateReservationAccounting::new(),
            });
        Ok((
            bootstrap
                .with_page_inspector(page_inspector)
                .with_renderer_page_script_environment(page_script_environment),
            RendererDocumentIsolateReservation {
                inner: Rc::new(RendererDocumentIsolateReservationState {
                    token,
                    reservation_id,
                    active: std::cell::Cell::new(true),
                }),
            },
        ))
    }

    fn host_has_no_page_state(host: &RendererOwnerLocalPageHost) -> bool {
        host.pages.is_empty() && host.reserved_renderer_document_isolates.is_empty()
    }

    fn remove_reserved_renderer_document_isolate(
        &mut self,
        token: RendererPageToken,
        reservation_id: u64,
    ) {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                Self::ensure_token_thread(&token).is_ok(),
                "renderer document isolate reservation for page {} dropped on a different thread than its owner-local host",
                token.page_id.as_u64()
            );
            if Self::ensure_token_thread(&token).is_err() {
                return;
            }
        }
        let mut removed_reservation = None;
        let should_remove_host = if let Ok(host) = self.host_by_id_mut(token.local_host_id) {
            if let Some(entries) = host
                .reserved_renderer_document_isolates
                .get_mut(&token.page_id)
            {
                if let Some(index) = entries.iter().position(|entry| entry.id == reservation_id) {
                    removed_reservation = Some(entries.swap_remove(index));
                }
                if entries.is_empty() {
                    host.reserved_renderer_document_isolates
                        .remove(&token.page_id);
                }
            }
            Self::host_has_no_page_state(host)
        } else {
            false
        };
        if should_remove_host {
            let removed = self.page_hosts.remove(&token.local_host_id);
            debug_assert!(
                removed
                    .as_ref()
                    .is_none_or(|host| { Self::host_has_no_page_state(host) }),
                "renderer owner local runtime removed non-empty host {}",
                token.local_host_id.as_u64()
            );
        }
        if let Some(reservation) = removed_reservation {
            Self::retire_unattached_renderer_document_isolates([reservation]);
        }
    }

    fn retire_unattached_renderer_document_isolates(
        reservations: impl IntoIterator<Item = RendererDocumentIsolateReservationEntry>,
    ) {
        for reservation in reservations {
            if reservation.retire_output_journal_on_drop {
                reservation
                    .output_journal
                    .retire(RendererOutputStreamCloseReason::ResidenceRetired);
            }
        }
    }

    fn take_entry_for_command(&mut self, token: RendererPageToken) -> Result<LivePageEntry> {
        match self.checkout_entry_for_owner_turn(token) {
            Ok(entry) => Ok(entry),
            Err(LivePageEntryCheckoutError::Busy) => Err(anyhow!(
                "renderer local host page {} is already running an owner turn",
                token.page_id.as_u64()
            )),
            Err(LivePageEntryCheckoutError::Retired) => Err(anyhow!(
                "renderer local host page {} is retiring",
                token.page_id.as_u64()
            )),
            Err(LivePageEntryCheckoutError::Missing) => Err(anyhow!(
                "renderer local host no longer tracks page {}",
                token.page_id.as_u64()
            )),
        }
    }

    pub(super) fn page_uncommitted_vm_creation_id(&self, token: RendererPageToken) -> Option<u64> {
        self.page_hosts
            .get(&token.local_host_id)
            .and_then(|host| host.pages.get(&token.page_id))
            .and_then(RendererOwnerLocalPageSlot::resident_entry)
            .and_then(LivePageEntry::uncommitted_page_vm_creation_id)
    }

    fn checkout_entry_for_owner_turn(&mut self, token: RendererPageToken) -> LivePageEntryCheckout {
        #[cfg(debug_assertions)]
        assert_eq!(
            token.local_thread_id,
            std::thread::current().id(),
            "renderer page entry checkout must run on its owner thread"
        );
        let checkout = match self
            .page_hosts
            .get_mut(&token.local_host_id)
            .and_then(|host| host.pages.get_mut(&token.page_id))
        {
            Some(page_slot) => match page_slot.turn_scheduler.checkout() {
                RendererPageEntryCheckout::Entry(entry) => Ok(entry),
                RendererPageEntryCheckout::Busy => Err(LivePageEntryCheckoutError::Busy),
                RendererPageEntryCheckout::Retired => Err(LivePageEntryCheckoutError::Retired),
            },
            None => Err(LivePageEntryCheckoutError::Missing),
        };
        if checkout.is_ok() {
            self.page_task_deadline_index.remove(token);
        }
        #[cfg(debug_assertions)]
        self.debug_assert_page_task_deadline_index_consistent_for_token(token);
        checkout
    }

    fn schedule_page_turn(
        &mut self,
        token: RendererPageToken,
        trigger: PageTurnTrigger,
    ) -> RendererPageTurnAdmission {
        #[cfg(debug_assertions)]
        assert_eq!(
            token.local_thread_id,
            std::thread::current().id(),
            "renderer page wake must be scheduled on its owner thread"
        );
        let Some(page_slot) = self
            .page_hosts
            .get_mut(&token.local_host_id)
            .and_then(|host| host.pages.get_mut(&token.page_id))
        else {
            return RendererPageTurnAdmission::MissingPage;
        };
        let admission = page_slot.turn_scheduler.admit_turn(trigger);
        match admission {
            PageTurnAdmission::EnqueueOwnerTurn => RendererPageTurnAdmission::EnqueueOwnerTurn,
            PageTurnAdmission::AlreadyScheduled => RendererPageTurnAdmission::AlreadyScheduled,
            PageTurnAdmission::Retired => RendererPageTurnAdmission::Retired,
        }
    }

    fn release_post_response_document_lifecycle(
        &mut self,
        token: RendererPageToken,
        document: RendererDocumentLifecycleIdentity,
    ) -> bool {
        #[cfg(debug_assertions)]
        assert_eq!(
            token.local_thread_id,
            std::thread::current().id(),
            "post-response continuation must be released on its owner thread"
        );
        self.page_hosts
            .get_mut(&token.local_host_id)
            .and_then(|host| host.pages.get_mut(&token.page_id))
            .and_then(RendererOwnerLocalPageSlot::resident_entry_mut)
            .is_some_and(|entry| entry.release_document_lifecycle_after_response(document))
    }

    fn release_lifecycle_gate(
        &mut self,
        token: RendererPageToken,
    ) -> Result<ReleasedLifecycleGate> {
        #[cfg(debug_assertions)]
        Self::ensure_token_thread(&token)?;
        let gate = self
            .page_hosts
            .get_mut(&token.local_host_id)
            .and_then(|host| host.pages.get_mut(&token.page_id))
            .and_then(|slot| slot.lifecycle_gate.take())
            .with_context(|| {
                anyhow!(
                    "renderer page {} has no page-creation lifecycle-target gate",
                    token.page_id.as_u64()
                )
            })?;
        Ok(ReleasedLifecycleGate {
            target_stage: gate.target_stage,
            resume_parked_page_turn: gate.parked_admitted_wake,
        })
    }

    fn checkout_scheduled_page_turn(
        &mut self,
        token: RendererPageToken,
    ) -> RendererPageTurnCheckout {
        #[cfg(debug_assertions)]
        assert_eq!(
            token.local_thread_id,
            std::thread::current().id(),
            "renderer page turn must run on its owner thread"
        );
        let checkout = match self
            .page_hosts
            .get_mut(&token.local_host_id)
            .and_then(|host| host.pages.get_mut(&token.page_id))
        {
            Some(page_slot) => {
                let RendererOwnerLocalPageSlot {
                    turn_scheduler,
                    task_sources,
                    lifecycle_gate,
                    ..
                } = page_slot;
                match turn_scheduler.checkout_scheduled_turn() {
                    ScheduledPageTurnCheckout::Turn { mut entry, trigger } => {
                        let scheduled_turn = bound::select_page_scheduler_turn(
                            turn_scheduler,
                            &mut entry,
                            task_sources,
                            lifecycle_gate,
                            trigger,
                        );
                        Ok((entry, trigger, scheduled_turn))
                    }
                    ScheduledPageTurnCheckout::NotScheduled => {
                        Err(RendererPageTurnCheckoutError::NotScheduled)
                    }
                    ScheduledPageTurnCheckout::Busy => Err(RendererPageTurnCheckoutError::Busy),
                    ScheduledPageTurnCheckout::Retired => {
                        Err(RendererPageTurnCheckoutError::Retired)
                    }
                }
            }
            None => Err(RendererPageTurnCheckoutError::Missing),
        };
        if checkout.is_ok() {
            self.page_task_deadline_index.remove(token);
        }
        #[cfg(debug_assertions)]
        self.debug_assert_page_task_deadline_index_consistent_for_token(token);
        checkout
    }

    fn has_ready_page_networking_task(
        &mut self,
        token: RendererPageToken,
        current_document: RendererDocumentToken,
    ) -> bool {
        #[cfg(debug_assertions)]
        assert_eq!(
            token.local_thread_id,
            std::thread::current().id(),
            "Page networking readiness must be queried on its owner thread"
        );
        let Some(host) = self.page_hosts.get_mut(&token.local_host_id) else {
            return false;
        };
        if let Some(page_slot) = host.pages.get_mut(&token.page_id) {
            return page_slot
                .task_sources
                .has_ready_networking_task_for(current_document);
        }
        host.reserved_renderer_document_isolates
            .get_mut(&token.page_id)
            .is_some_and(|reservations| {
                reservations.iter_mut().any(|reservation| {
                    reservation
                        .initial_task_sources
                        .as_mut()
                        .is_some_and(|sources| {
                            sources.has_ready_networking_task_for(current_document)
                        })
                })
            })
    }

    fn pending_phase_one_admission_after_restore(
        &mut self,
        token: RendererPageToken,
    ) -> PhaseOneResidenceAdmission {
        #[cfg(debug_assertions)]
        assert_eq!(
            token.local_thread_id,
            std::thread::current().id(),
            "phase-one admission must be reconciled on its owner thread"
        );
        let page_slot = self
            .page_hosts
            .get_mut(&token.local_host_id)
            .and_then(|host| host.pages.get_mut(&token.page_id))
            .expect("phase-one admission requires a live Page slot");
        let RendererOwnerLocalPageSlot {
            turn_scheduler,
            task_sources,
            ..
        } = page_slot;
        let entry = turn_scheduler
            .resident_mut()
            .expect("phase-one admission requires a restored Page entry");
        let restore_requirement = {
            let pending = entry
                .pending_phase_one_navigation
                .as_ref()
                .expect("phase-one admission requires a resident continuation");
            pending.phase_one_restore_requirement()
        };
        let streaming_input_ready = entry.pending_phase_one_navigation_has_ready_streaming_input();
        let page_turn_is_runnable = !bound::page_ready_descriptor_snapshot(entry, task_sources)
            .eligible
            .is_empty();

        PhaseOneResidenceAdmission::after_stable_restore(
            restore_requirement,
            page_turn_is_runnable,
            streaming_input_ready,
        )
    }

    fn page_turn_readiness_after_restore(
        &mut self,
        token: RendererPageToken,
    ) -> Option<PageOwnerTurnReadiness> {
        #[cfg(debug_assertions)]
        assert_eq!(
            token.local_thread_id,
            std::thread::current().id(),
            "Page turn readiness must be settled on its owner thread"
        );
        let page_slot = self
            .page_hosts
            .get_mut(&token.local_host_id)?
            .pages
            .get_mut(&token.page_id)?;
        if page_slot.turn_scheduler.is_retiring() {
            return None;
        }
        let RendererOwnerLocalPageSlot {
            turn_scheduler,
            task_sources,
            ..
        } = page_slot;
        let entry = turn_scheduler.resident_mut()?;
        let snapshot = bound::page_ready_descriptor_snapshot(entry, task_sources);
        if !snapshot.eligible.is_empty() {
            return Some(PageOwnerTurnReadiness::Runnable);
        }
        if snapshot.stable_source_was_ready {
            return Some(PageOwnerTurnReadiness::Blocked {
                reason: PageOwnerBlockedReason::NoEligibleSource,
                deadline: entry.page_vm().vm().next_timeout_deadline(),
            });
        }
        Some(PageOwnerTurnReadiness::Idle)
    }

    fn next_page_task_deadline(&self) -> Option<std::time::Instant> {
        #[cfg(debug_assertions)]
        self.debug_assert_page_task_deadline_index_consistent();
        self.page_task_deadline_index.next_deadline()
    }

    fn snapshot_due_page_task_tokens(
        &self,
        due_at_or_before: std::time::Instant,
    ) -> Vec<RendererPageToken> {
        #[cfg(debug_assertions)]
        self.debug_assert_page_task_deadline_index_consistent();
        self.page_task_deadline_index
            .snapshot_due_tokens(due_at_or_before)
    }

    fn next_owner_maintenance_deadline(&self) -> Option<std::time::Instant> {
        #[cfg(debug_assertions)]
        self.debug_assert_owner_maintenance_deadline_index_consistent();
        self.owner_maintenance_deadline_index.next_deadline()
    }

    fn claim_due_owner_maintenance_task(
        &mut self,
        now: std::time::Instant,
    ) -> Option<RendererOwnerMaintenanceTask> {
        #[cfg(debug_assertions)]
        self.debug_assert_owner_maintenance_deadline_index_consistent();
        let token = self
            .owner_maintenance_deadline_index
            .snapshot_due_tokens(now)
            .into_iter()
            .next()?;
        self.owner_maintenance_deadline_index.remove(token);
        let task = self
            .page_hosts
            .get_mut(&token.local_host_id)
            .and_then(|host| host.pages.get_mut(&token.page_id))
            .and_then(|page_slot| page_slot.owner_maintenance.claim_if_due(token, now))
            .expect("due owner-maintenance index entry must retain a claimable Page residence");
        #[cfg(debug_assertions)]
        self.debug_assert_owner_maintenance_deadline_index_consistent_for_token(token);
        Some(task)
    }

    fn settle_owner_maintenance_task(
        &mut self,
        task: RendererOwnerMaintenanceTask,
        now: std::time::Instant,
    ) -> Result<()> {
        let token = task.token();
        let page_slot = self
            .page_hosts
            .get_mut(&token.local_host_id)
            .and_then(|host| host.pages.get_mut(&token.page_id))
            .ok_or_else(|| {
                anyhow!(
                    "checked-out owner-maintenance Page {} lost its stable slot before settlement",
                    token.page_id.as_u64()
                )
            })?;
        page_slot.owner_maintenance.settle(task, now)?;
        self.reindex_owner_maintenance_for_token(token);
        Ok(())
    }

    fn install_page_vm_for_owner(
        &mut self,
        owner: &RendererOwnerLocalContext,
        requested_url: Url,
        navigation_initiator_url: Option<Url>,
        navigation_redirected: bool,
        navigation_redirect_count: usize,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        mut vm: PageVm,
        pending_download: Option<RendererPendingDownloadActivation>,
        lifecycle_gate: Option<PageVmInitStage>,
    ) -> Result<RendererPendingPageCreation> {
        debug_assert!(
            is_on_named_owner_execution_lane_for(&owner.owner_state.local_executor),
            "page installation must execute on the matching named owner lane"
        );
        let state_capture = vm.capture_page_state_on_named_owner_lane()?;
        let page_state = RendererPageState::from_vm_state_capture(
            requested_url,
            navigation_initiator_url,
            navigation_redirected,
            navigation_redirect_count,
            response_status,
            response_headers,
            state_capture,
        );
        let slot = Self::create_initial_slot_for_vm(owner, &vm, page_state);
        let page_context_cancel_tx = slot.page_context_cancel_sender();
        let entry = LivePageEntry::new(slot.clone(), vm)?;
        let (navigation_failure_publisher, navigation_failure_observer) =
            page_creation_navigation_failure_scope();
        let token = self.attach_page_entry_for_owner(
            owner,
            slot,
            entry,
            lifecycle_gate,
            navigation_failure_publisher,
        )?;
        Ok(self.prepare_pending_page_creation(
            token,
            navigation_failure_observer,
            page_context_cancel_tx,
            pending_download,
        ))
    }

}
