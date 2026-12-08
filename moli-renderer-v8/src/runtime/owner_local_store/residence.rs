impl RendererOwnerLocalStore {
    fn install_phase_one_blocked_page_for_owner(
        &mut self,
        owner: &RendererOwnerLocalContext,
        requested_url: Url,
        navigation_initiator_url: Option<Url>,
        navigation_redirected: bool,
        navigation_redirect_count: usize,
        response_status: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        mut pending_navigation: PageVmPendingPhaseOneNavigation,
        lifecycle_gate: Option<PageVmInitStage>,
    ) -> Result<RendererPendingPageCreation> {
        debug_assert!(
            is_on_named_owner_execution_lane_for(&owner.owner_state.local_executor),
            "phase-one-blocked page installation must execute on the matching named owner lane"
        );
        // Bind the committed response before the first snapshot, just as for
        // replacement Documents. A suspended parser must retain the full
        // redirect chain, not only the count passed to the Page state.
        pending_navigation.attach_committed_response();
        let page_vm = pending_navigation.page_vm_mut();
        let state_capture = page_vm.capture_page_state_on_named_owner_lane()?;
        let page_state = RendererPageState::from_vm_state_capture(
            requested_url,
            navigation_initiator_url,
            navigation_redirected,
            navigation_redirect_count,
            response_status,
            response_headers,
            state_capture,
        );
        let slot = Self::create_initial_slot_for_vm(owner, page_vm, page_state);
        let page_context_cancel_tx = slot.page_context_cancel_sender();
        let entry =
            LivePageEntry::new_with_pending_phase_one_navigation(slot.clone(), pending_navigation)?;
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
            None,
        ))
    }

    fn prepare_pending_page_creation(
        &mut self,
        token: RendererPageToken,
        navigation_failure_observer: PageCreationNavigationFailureObserver,
        page_context_cancel_tx: RendererPageContextCancelSender,
        pending_download: Option<RendererPendingDownloadActivation>,
    ) -> RendererPendingPageCreation {
        self.reindex_page_task_for_token(token);
        self.reindex_owner_maintenance_for_token(token);
        RendererPendingPageCreation {
            token,
            navigation_failure_observer,
            page_context_cancel_tx,
            pending_download,
            lifecycle_decider: None,
        }
    }

    fn finalize_pending_page_creation(
        &mut self,
        pending: RendererPendingPageCreation,
    ) -> RendererPageCreationCommit {
        let token = pending.token;
        let entry = match self.checkout_entry_for_owner_turn(token) {
            Ok(entry) => entry,
            Err(LivePageEntryCheckoutError::Busy) => {
                return RendererPageCreationCommit {
                    finalized: Err(anyhow!(
                        "renderer page {} remained checked out while finalizing page creation",
                        token.page_id.as_u64()
                    )),
                    renderer_output: None,
                };
            }
            Err(LivePageEntryCheckoutError::Retired | LivePageEntryCheckoutError::Missing) => {
                return RendererPageCreationCommit {
                    finalized: Err(anyhow!(
                        "renderer page {} was retired before page creation completed",
                        token.page_id.as_u64()
                    )),
                    renderer_output: None,
                };
            }
        };
        self.commit_page_creation_reply(pending, entry)
    }

    fn commit_observed_page_creation(
        &mut self,
        pending: RendererPendingPageCreation,
        entry: LivePageEntry,
    ) -> RendererPageCreationResolution {
        if pending.has_lifecycle_decider() {
            self.restore_entry_after_command(pending.token, entry);
            return RendererPageCreationResolution::without_renderer_output(
                PageCreationResolution::LifecycleDecisionRequired { pending },
            );
        }
        let commit = self.commit_page_creation_reply(pending, entry);
        match commit.finalized {
            Ok(finalized) => RendererPageCreationResolution {
                outcome: PageCreationResolution::Finalized {
                    attached: finalized.attached_page,
                    resume_parked_page_turn: finalized.resume_parked_page_turn,
                },
                renderer_output: commit.renderer_output,
                retire_page_after_publication: false,
            },
            Err(error) => RendererPageCreationResolution::retiring(
                PageCreationRetirement::PageStateFailed(error),
                commit.renderer_output,
            ),
        }
    }

    fn retire_checked_out_page_creation(
        &mut self,
        token: RendererPageToken,
        mut entry: LivePageEntry,
        failure: PageCreationRetirement,
    ) -> RendererPageCreationResolution {
        let renderer_output = entry.page_vm_mut().settle_renderer_output_publication();
        self.restore_entry_after_command(token, entry);
        RendererPageCreationResolution::retiring(failure, renderer_output)
    }

    fn commit_page_creation_reply(
        &mut self,
        pending: RendererPendingPageCreation,
        mut entry: LivePageEntry,
    ) -> RendererPageCreationCommit {
        let RendererPendingPageCreation {
            token,
            navigation_failure_observer: _,
            page_context_cancel_tx,
            pending_download,
            lifecycle_decider,
        } = pending;
        debug_assert_eq!(entry.slot.page_id(), token.page_id);
        let result = (|| -> Result<_> {
            ensure!(
                lifecycle_decider.is_none(),
                "renderer page {} tried to reply before its lifecycle decider ran",
                token.page_id.as_u64()
            );
            if matches!(
                entry.top_level_navigation_dispatch(),
                RendererTopLevelNavigationDispatch::DelegateToBrowser
            ) {
                entry
                    .page_vm_mut()
                    .vm_mut()
                    .publish_pending_document_location_navigation()?;
            }
            let javascript_dialog_broker = entry.page_vm().javascript_dialog_broker();
            #[cfg(feature = "devtools-protocol")]
            let isolate_control = entry.page_vm().devtools_target();
            #[cfg(not(feature = "devtools-protocol"))]
            let isolate_control = entry.page_vm().execution_interrupt();
            let script_execution_control = entry.slot.script_execution_control();
            let page_state = Self::commit_current_vm_page_state_on_entry(&mut entry)?;
            let initial_runtime_realms = entry.page_vm_mut().vm_mut().runtime_realm_inventory();
            let devtools_agent_token = entry.page_vm().devtools_agent_token();
            let creation_diagnostics = RendererPageCreationDiagnostics {
                initial_runtime_realms,
                renderer_output_predecessor: None,
            };
            let creation_artifacts = entry.page_vm_mut().take_page_creation_artifacts();
            Ok((
                javascript_dialog_broker,
                isolate_control,
                script_execution_control,
                page_state,
                devtools_agent_token,
                creation_diagnostics,
                creation_artifacts,
            ))
        })();
        let lifecycle_gate = self
            .page_hosts
            .get_mut(&token.local_host_id)
            .and_then(|host| host.pages.get_mut(&token.page_id))
            .and_then(|page_slot| page_slot.lifecycle_gate.take());
        let resume_parked_page_turn = lifecycle_gate.is_some_and(|gate| gate.parked_admitted_wake);
        let renderer_output = entry.page_vm_mut().settle_renderer_output_publication();
        // Page creation can span several admitted owner turns. Earlier turns
        // may already have settled Runtime/lifecycle observations before the
        // final lifecycle target is reached, so the commit fence is the
        // complete stream tail rather than only the optional batch settled by
        // this final action.
        let renderer_output_fence = entry
            .page_vm()
            .renderer_output_tail_cursor()
            .map(|cursor| entry.page_vm().declare_renderer_output_fence(cursor));
        let vm_creation_id = entry.page_vm().creation_id;
        self.restore_entry_after_command(token, entry);
        let finalized = result.map(
            |(
                javascript_dialog_broker,
                isolate_control,
                script_execution_control,
                page_state,
                devtools_agent_token,
                mut creation_diagnostics,
                creation_artifacts,
            )| {
                creation_diagnostics.renderer_output_predecessor = renderer_output_fence;
                RendererFinalizedPageCreation {
                    attached_page: RendererAttachedPage {
                        vm_creation_id,
                        token,
                        devtools_agent_token,
                        page_context_cancel_tx,
                        javascript_dialog_broker,
                        #[cfg(feature = "devtools-protocol")]
                        devtools_target: isolate_control,
                        #[cfg(not(feature = "devtools-protocol"))]
                        execution_interrupt: isolate_control,
                        script_execution_control,
                        page_state,
                        creation_diagnostics,
                        creation_artifacts,
                        pending_download,
                        committed_document_post_response_continuation: None,
                    },
                    resume_parked_page_turn,
                }
            },
        );
        RendererPageCreationCommit {
            finalized,
            renderer_output,
        }
    }

    fn remove_page(&mut self, token: RendererPageToken) {
        #[cfg(debug_assertions)]
        {
            debug_assert!(
                Self::ensure_token_thread(&token).is_ok(),
                "renderer page handle for page {} dropped on a different thread than its owner-local host",
                token.page_id.as_u64()
            );
            if Self::ensure_token_thread(&token).is_err() {
                return;
            }
        }
        if let Some(reservation) = self.page_replacement_reservations.remove(&token) {
            self.cancel_prepared_document(reservation);
        }
        self.page_task_deadline_index.remove(token);
        self.owner_maintenance_deadline_index.remove(token);
        let should_remove_host = if let Ok(host) = self.host_by_id_mut(token.local_host_id) {
            let removed_reserved_isolates = host
                .reserved_renderer_document_isolates
                .remove(&token.page_id);
            let resident_entry = host.pages.get_mut(&token.page_id).and_then(|page_slot| {
                page_slot
                    .script_environment_pin
                    .environment
                    .close_browsing_context();
                page_slot.owner_slot.remove_from_owner();
                page_slot.owner_maintenance.retire();
                page_slot.turn_scheduler.request_retirement()
            });
            if let Some(mut entry) = resident_entry {
                let removed_page_slot = host
                    .pages
                    .remove(&token.page_id)
                    .expect("resident retiring page should retain its owner-local slot");
                entry.close_for_context_teardown();
                // PageVm owns document contexts and isolate-local inspector
                // bindings. It must finish teardown before the stable slot can
                // release the page script environment.
                drop(entry);
                drop(removed_page_slot);
            }
            if let Some(reservations) = removed_reserved_isolates {
                Self::retire_unattached_renderer_document_isolates(reservations);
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
        #[cfg(debug_assertions)]
        {
            self.debug_assert_page_task_deadline_index_consistent_for_token(token);
            self.debug_assert_owner_maintenance_deadline_index_consistent_for_token(token);
        }
    }

    fn reindex_page_task_for_token(&mut self, token: RendererPageToken) {
        self.page_task_deadline_index.remove(token);
        let deadline = self
            .page_hosts
            .get_mut(&token.local_host_id)
            .and_then(|host| host.pages.get_mut(&token.page_id))
            .and_then(RendererOwnerLocalPageSlot::next_page_task_deadline);
        let Some(deadline) = deadline else {
            #[cfg(debug_assertions)]
            self.debug_assert_page_task_deadline_index_consistent_for_token(token);
            return;
        };
        self.page_task_deadline_index.insert(token, deadline);
        #[cfg(debug_assertions)]
        self.debug_assert_page_task_deadline_index_consistent_for_token(token);
    }

    fn reindex_owner_maintenance_for_token(&mut self, token: RendererPageToken) {
        self.owner_maintenance_deadline_index.remove(token);
        let Some(deadline) = self
            .page_hosts
            .get(&token.local_host_id)
            .and_then(|host| host.pages.get(&token.page_id))
            .and_then(RendererOwnerLocalPageSlot::indexed_owner_maintenance_deadline)
        else {
            #[cfg(debug_assertions)]
            self.debug_assert_owner_maintenance_deadline_index_consistent_for_token(token);
            return;
        };
        self.owner_maintenance_deadline_index
            .insert(token, deadline);
        #[cfg(debug_assertions)]
        self.debug_assert_owner_maintenance_deadline_index_consistent_for_token(token);
    }

    #[cfg(debug_assertions)]
    fn debug_assert_page_task_deadline_index_consistent_for_token(&self, token: RendererPageToken) {
        let resident_deadline = self
            .page_hosts
            .get(&token.local_host_id)
            .and_then(|host| host.pages.get(&token.page_id))
            .and_then(RendererOwnerLocalPageSlot::local_page_task_deadline);
        debug_assert_eq!(
            resident_deadline,
            self.page_task_deadline_index.deadline_for(token),
            "resident Page task deadline and owner deadline index diverged for page {}",
            token.page_id.as_u64()
        );
    }

    #[cfg(debug_assertions)]
    fn debug_assert_page_task_deadline_index_consistent(&self) {
        for token in self.page_task_deadline_index.indexed_tokens() {
            self.debug_assert_page_task_deadline_index_consistent_for_token(token);
        }
        for (local_host_id, host) in &self.page_hosts {
            for page_id in host.pages.keys() {
                self.debug_assert_page_task_deadline_index_consistent_for_token(
                    RendererPageToken {
                        local_host_id: *local_host_id,
                        local_thread_id: std::thread::current().id(),
                        page_id: *page_id,
                    },
                );
            }
        }
    }

    #[cfg(debug_assertions)]
    fn debug_assert_owner_maintenance_deadline_index_consistent_for_token(
        &self,
        token: RendererPageToken,
    ) {
        let resident_deadline = self
            .page_hosts
            .get(&token.local_host_id)
            .and_then(|host| host.pages.get(&token.page_id))
            .and_then(RendererOwnerLocalPageSlot::indexed_owner_maintenance_deadline);
        debug_assert_eq!(
            resident_deadline,
            self.owner_maintenance_deadline_index.deadline_for(token),
            "Page owner-maintenance residence and deadline index diverged for page {}",
            token.page_id.as_u64()
        );
    }

    #[cfg(debug_assertions)]
    fn debug_assert_owner_maintenance_deadline_index_consistent(&self) {
        for token in self.owner_maintenance_deadline_index.indexed_tokens() {
            self.debug_assert_owner_maintenance_deadline_index_consistent_for_token(token);
        }
        for (local_host_id, host) in &self.page_hosts {
            for page_id in host.pages.keys() {
                self.debug_assert_owner_maintenance_deadline_index_consistent_for_token(
                    RendererPageToken {
                        local_host_id: *local_host_id,
                        #[cfg(debug_assertions)]
                        local_thread_id: std::thread::current().id(),
                        page_id: *page_id,
                    },
                );
            }
        }
    }

    fn current_page_state_for_testing(
        &mut self,
        token: RendererPageToken,
    ) -> Result<Arc<RendererPageState>> {
        #[cfg(debug_assertions)]
        Self::ensure_token_thread(&token)?;
        let host = self.page_hosts.get(&token.local_host_id).ok_or_else(|| {
            anyhow!(
                "renderer owner local runtime no longer tracks host {}",
                token.local_host_id.as_u64()
            )
        })?;
        Self::current_page_state_for_testing_on_host(host, token.page_id)
    }

    fn renderer_page_view_for_testing(
        &mut self,
        token: RendererPageToken,
    ) -> Result<RendererPageView> {
        #[cfg(debug_assertions)]
        Self::ensure_token_thread(&token)?;
        let host = self.page_hosts.get(&token.local_host_id).ok_or_else(|| {
            anyhow!(
                "renderer owner local runtime no longer tracks host {}",
                token.local_host_id.as_u64()
            )
        })?;
        Self::renderer_page_view_for_testing_on_host(host, token.page_id)
    }

    fn owner_slot_for_testing(
        &mut self,
        token: RendererPageToken,
    ) -> Result<RendererPageSlotHandle> {
        #[cfg(debug_assertions)]
        Self::ensure_token_thread(&token)?;
        let host = self.page_hosts.get(&token.local_host_id).ok_or_else(|| {
            anyhow!(
                "renderer owner local runtime no longer tracks host {}",
                token.local_host_id.as_u64()
            )
        })?;
        Self::owner_slot_for_testing_on_host(host, token.page_id)
    }

    fn host_instance_key_for_testing(&mut self, token: RendererPageToken) -> Result<usize> {
        #[cfg(debug_assertions)]
        Self::ensure_token_thread(&token)?;
        let host = self.page_hosts.get(&token.local_host_id).ok_or_else(|| {
            anyhow!(
                "renderer owner local runtime no longer tracks host {}",
                token.local_host_id.as_u64()
            )
        })?;
        Ok(host.instance_key)
    }

    fn host_unique_document_isolate_count_for_testing(
        &mut self,
        token: RendererPageToken,
    ) -> Result<usize> {
        #[cfg(debug_assertions)]
        Self::ensure_token_thread(&token)?;
        let host = self.page_hosts.get(&token.local_host_id).ok_or_else(|| {
            anyhow!(
                "renderer owner local runtime no longer tracks host {}",
                token.local_host_id.as_u64()
            )
        })?;
        // Count unique holder identities rather than assuming one pin per
        // page. This catches accidental isolate reuse as well as missing pins.
        let mut isolate_keys = HashSet::new();
        for page_slot in host.pages.values() {
            isolate_keys.insert(page_slot.script_environment_pin.identity_key());
        }
        Ok(isolate_keys.len())
    }

    #[cfg(debug_assertions)]
    fn ensure_token_thread(token: &RendererPageToken) -> Result<()> {
        let current_thread_id = std::thread::current().id();
        ensure!(
            current_thread_id == token.local_thread_id,
            "renderer page token for page {} was used on a different thread than its owner-local host",
            token.page_id.as_u64()
        );
        Ok(())
    }

    fn create_initial_slot_for_vm(
        owner: &RendererOwnerLocalContext,
        vm: &PageVm,
        page_state: Arc<RendererPageState>,
    ) -> RendererPageSlotHandle {
        debug_assert!(
            is_on_named_owner_execution_lane_for(&owner.owner_state.local_executor),
            "initial page-slot registration must execute on the matching named owner lane"
        );
        let page_id = vm.page_id;
        RendererPageSlotHandle::new(
            Arc::downgrade(&owner.owner_state),
            RendererPageEntry::active(page_id, vm.creation_id, 0, 0, page_state),
            vm.vm().page_context_cancel_sender(),
            vm.script_execution_control(),
        )
    }

    fn attach_page_entry_for_owner(
        &mut self,
        owner: &RendererOwnerLocalContext,
        slot: RendererPageSlotHandle,
        mut entry: LivePageEntry,
        lifecycle_gate: Option<PageVmInitStage>,
        page_creation_navigation_failure_publisher: PageCreationNavigationFailurePublisher,
    ) -> Result<RendererPageToken> {
        let page_id = slot.page_id();
        let Some(reservation) = entry
            .page_vm_mut()
            .take_renderer_document_isolate_reservation_for_attach()
        else {
            entry.close_for_context_teardown();
            return Err(anyhow!(
                "renderer owner local host cannot attach page {} without a renderer document isolate reservation",
                page_id.as_u64()
            ));
        };
        let reservation_token = reservation.token();
        let reservation_id = reservation.reservation_id();
        let preflight = (|| {
            ensure!(
                reservation_token.local_host_id == owner.local_host_id
                    && reservation_token.page_id == page_id,
                "renderer owner local host received renderer document isolate reservation for a different page"
            );
            #[cfg(debug_assertions)]
            ensure!(
                reservation_token.local_thread_id == owner.local_thread_id,
                "renderer owner local host received renderer document isolate reservation for a different owner-local thread"
            );
            ensure!(
                !owner.owner_state.page_table.contains_page(page_id),
                "renderer owner already has a stable slot for new page {}",
                page_id.as_u64()
            );
            let host = self.page_hosts.get(&owner.local_host_id).ok_or_else(|| {
                anyhow!(
                    "renderer owner local runtime no longer tracks host {}",
                    owner.local_host_id.as_u64()
                )
            })?;
            ensure!(
                !host.pages.contains_key(&page_id),
                "renderer owner local host already has a stable slot for new page {}",
                page_id.as_u64()
            );
            let page_script_environment = entry
                .page_vm()
                .renderer_page_script_environment()
                .ok_or_else(|| {
                    anyhow!(
                        "renderer owner local host cannot attach page {} without a page script environment",
                        page_id.as_u64()
                    )
                })?;
            let reserved_isolate =
                Self::reserved_renderer_document_isolate_on_host(host, page_id, reservation_id)?;
            ensure!(
                reserved_isolate.handle.identity_key()
                    == page_script_environment.isolate_identity_key(),
                "renderer page script environment does not match its isolate reservation"
            );
            let task_sources = reserved_isolate
                .initial_task_sources
                .as_ref()
                .ok_or_else(|| {
                    anyhow!(
                        "initial renderer page reservation {} unexpectedly reused live Page sources",
                        reservation_id
                    )
                })?;
            ensure!(
                page_script_environment
                    .page_runtime_task_source()
                    .page_task_producer_routes_match(task_sources),
                "renderer page script environment producer routes do not match its stable Page sources"
            );
            Ok(page_script_environment)
        })();
        let page_script_environment = match preflight {
            Ok(page_script_environment) => page_script_environment,
            Err(error) => {
                self.remove_reserved_renderer_document_isolate(reservation_token, reservation_id);
                reservation.disarm_for_attach();
                entry.close_for_context_teardown();
                return Err(error);
            }
        };
        let script_environment_pin = RendererPageScriptEnvironmentPin::new(page_script_environment);
        let host = self
            .page_hosts
            .get_mut(&owner.local_host_id)
            .expect("renderer page attach preflight must retain its owner-local host");
        let reserved_isolate =
            Self::take_reserved_renderer_document_isolate_on_host(host, page_id, reservation_id)
                .expect("renderer page attach preflight must retain its isolate reservation");
        debug_assert_eq!(
            reserved_isolate.handle.identity_key(),
            script_environment_pin.identity_key(),
            "renderer page attach commit must preserve the preflighted isolate identity"
        );
        let RendererDocumentIsolateReservationEntry {
            initial_task_sources,
            handle: _,
            output_journal: _,
            retire_output_journal_on_drop: _,
            id: _,
            _accounting: _,
        } = reserved_isolate;
        let task_sources = initial_task_sources
            .expect("initial renderer page attach must own its reserved Page task sources");
        reservation.disarm_for_attach();
        let previous_page = host.pages.insert(
            page_id,
            RendererOwnerLocalPageSlot::new(
                slot.clone(),
                entry,
                task_sources,
                lifecycle_gate,
                page_creation_navigation_failure_publisher,
                script_environment_pin,
            ),
        );
        debug_assert!(
            previous_page.is_none(),
            "renderer owner local host should not replace page entry {}",
            page_id.as_u64()
        );
        if let Err(error) = owner.owner_state.page_table.insert_new_slot(page_id, slot) {
            let rejected_page = host
                .pages
                .remove(&page_id)
                .expect("terminal Page attach must remove its owner-local slot");
            drop(rejected_page);
            return Err(error);
        }
        let attached_page = host
            .pages
            .get_mut(&page_id)
            .expect("new renderer page must retain its stable slot after attach commit");
        let has_page_task_source = attached_page.task_sources.has_resident_task();
        let attached_entry = attached_page
            .resident_entry_mut()
            .expect("new renderer page must be resident after attach commit");
        #[cfg(feature = "devtools-protocol")]
        {
        let devtools_target = attached_entry.page_vm().devtools_target();
        devtools_target.pause_ref().configure_page_route(
            attached_entry
                .page_vm()
                .renderer_page_script_environment()
                .expect("an attached Page must own a renderer script environment")
                .output_journal(),
        );
        devtools_target
            .main_ref()
            .configure_owner_wake(owner.render_runtime.clone());
        devtools_target
            .io_ref()
            .configure_owner_wake(owner.owner_state.inspector_io_wake_tx.clone());
        }
        let _ = attached_entry
            .page_vm_mut()
            .replay_pending_owner_wakes_after_attach(has_page_task_source);
        Ok(RendererPageToken {
            local_host_id: owner.local_host_id,
            #[cfg(debug_assertions)]
            local_thread_id: owner.local_thread_id,
            page_id,
        })
    }

    fn reserved_renderer_document_isolate_on_host(
        host: &RendererOwnerLocalPageHost,
        page_id: PageId,
        reservation_id: u64,
    ) -> Result<&RendererDocumentIsolateReservationEntry> {
        host.reserved_renderer_document_isolates
            .get(&page_id)
            .and_then(|entries| entries.iter().find(|entry| entry.id == reservation_id))
            .ok_or_else(|| {
                anyhow!(
                    "renderer owner local host is missing renderer document isolate reservation {} for page {}",
                    reservation_id,
                    page_id.as_u64()
                )
            })
    }

    fn take_reserved_renderer_document_isolate_on_host(
        host: &mut RendererOwnerLocalPageHost,
        page_id: PageId,
        reservation_id: u64,
    ) -> Result<RendererDocumentIsolateReservationEntry> {
        let entries = host
            .reserved_renderer_document_isolates
            .get_mut(&page_id)
            .ok_or_else(|| {
                anyhow!(
                    "renderer owner local host is missing reserved renderer document isolate for page {}",
                    page_id.as_u64()
                )
            })?;
        let index = entries
            .iter()
            .position(|entry| entry.id == reservation_id)
            .ok_or_else(|| {
                anyhow!(
                    "renderer owner local host is missing renderer document isolate reservation {} for page {}",
                    reservation_id,
                    page_id.as_u64()
                )
            })?;
        let entry = entries.swap_remove(index);
        if entries.is_empty() {
            host.reserved_renderer_document_isolates.remove(&page_id);
        }
        Ok(entry)
    }

    fn consume_entry_renderer_document_isolate_reservation_on_host(
        host: &mut RendererOwnerLocalPageHost,
        token: RendererPageToken,
        vm: &mut PageVm,
    ) -> Result<Option<RendererPageScriptEnvironmentPin>> {
        let Some(reservation) = vm.take_renderer_document_isolate_reservation_for_attach() else {
            return Ok(None);
        };
        let reservation_token = reservation.token();
        let reservation_id = reservation.reservation_id();
        ensure!(
            reservation_token.local_host_id == token.local_host_id
                && reservation_token.page_id == token.page_id,
            "renderer owner local host received renderer document isolate reservation for a different restored page"
        );
        #[cfg(debug_assertions)]
        ensure!(
            reservation_token.local_thread_id == token.local_thread_id,
            "renderer owner local host received renderer document isolate reservation for a different restored owner-local thread"
        );
        let page_script_environment = vm
            .renderer_page_script_environment()
            .ok_or_else(|| anyhow!("restored page is missing its page script environment"))?;
        let reserved_isolate =
            Self::reserved_renderer_document_isolate_on_host(host, token.page_id, reservation_id)?;
        ensure!(
            reserved_isolate.handle.identity_key()
                == page_script_environment.isolate_identity_key(),
            "restored page script environment does not match its isolate reservation"
        );
        ensure!(
            reserved_isolate.initial_task_sources.is_none(),
            "replacement renderer isolate reservation unexpectedly owns a second Page consumer set"
        );
        let page_task_sources = &host
            .pages
            .get(&token.page_id)
            .ok_or_else(|| anyhow!("restored page is missing its stable Page slot"))?
            .task_sources;
        ensure!(
            page_script_environment
                .page_runtime_task_source()
                .page_task_producer_routes_match(page_task_sources),
            "restored page producer routes do not match its stable Page sources"
        );
        let reserved_isolate = Self::take_reserved_renderer_document_isolate_on_host(
            host,
            token.page_id,
            reservation_id,
        )
        .expect("restored page preflight must retain its isolate reservation");
        let RendererDocumentIsolateReservationEntry {
            initial_task_sources,
            handle: _,
            output_journal: _,
            retire_output_journal_on_drop: _,
            id: _,
            _accounting: _,
        } = reserved_isolate;
        debug_assert!(initial_task_sources.is_none());
        reservation.disarm_for_attach();
        Ok(Some(RendererPageScriptEnvironmentPin::new(
            page_script_environment,
        )))
    }

    fn view_generation(entry: &LivePageEntry) -> u64 {
        entry.slot.entry().view_generation
    }

    fn prepare_next_view_generation(entry: &LivePageEntry) -> u64 {
        Self::view_generation(entry).saturating_add(1)
    }

    fn advance_command_epoch(entry: &LivePageEntry) -> u64 {
        entry.slot.entry().command_epoch().saturating_add(1)
    }

    fn current_view_for_testing_on_entry(entry: &LivePageEntry) -> Result<RendererPageView> {
        let page_vm = entry.page_vm();
        let stable_entry = entry.slot.entry();
        debug_assert_eq!(entry.slot.page_id().as_u64(), page_vm.page_id.as_u64());
        ensure!(
            stable_entry.vm_creation_id() == page_vm.creation_id,
            "renderer testing view observed active PageVm {} behind stable PageVm {}",
            page_vm.creation_id,
            stable_entry.vm_creation_id()
        );
        Ok(RendererPageView {
            page_id: entry.slot.page_id(),
            vm_creation_id: stable_entry.vm_creation_id(),
            view_generation: stable_entry.view_generation,
            page_state: entry.slot.active_page_state()?,
        })
    }

    fn refresh_view_on_entry(entry: &LivePageEntry, view: RendererPageView) -> Result<()> {
        entry.slot.refresh_owned_view(view)
    }

    fn commit_next_page_state_on_entry(
        entry: &LivePageEntry,
        vm_creation_id: u64,
        page_state: Arc<RendererPageState>,
    ) -> Result<()> {
        Self::refresh_view_on_entry(
            entry,
            RendererPageView {
                page_id: entry.slot.page_id(),
                vm_creation_id,
                view_generation: Self::prepare_next_view_generation(entry),
                page_state,
            },
        )
    }

    fn commit_vm_state_capture_as_page_state_on_entry(
        entry: &LivePageEntry,
        state_capture: PageVmStateCapture,
    ) -> Result<()> {
        let current_page_state = entry.slot.active_page_state()?;
        let page_state = RendererPageState::from_vm_state_capture(
            current_page_state.requested_url.clone(),
            current_page_state.navigation_initiator_url.clone(),
            current_page_state.navigation_redirected,
            current_page_state.navigation_redirect_count,
            current_page_state.status,
            current_page_state.headers.clone(),
            state_capture,
        );
        Self::commit_next_page_state_on_entry(entry, entry.page_vm().creation_id, page_state)
    }

    fn commit_replacement_vm_page_state_on_entry(
        entry: &mut LivePageEntry,
        navigation_initiator_url: Option<Url>,
    ) -> Result<Arc<RendererPageState>> {
        let current = entry.slot.active_page_state()?;
        let state_capture = entry
            .page_vm_mut()
            .capture_page_state_on_named_owner_lane_with_policy(
                super::RendererPageStateCapturePolicy::FullReport,
            )?;
        let page_state = RendererPageState::from_vm_state_capture(
            current.requested_url.clone(),
            navigation_initiator_url,
            current.navigation_redirected,
            current.navigation_redirect_count,
            current.status,
            current.headers.clone(),
            state_capture,
        );
        Self::commit_next_page_state_on_entry(entry, entry.page_vm().creation_id, page_state)?;
        entry.slot.active_page_state()
    }

    fn commit_active_vm_page_state_on_entry(
        entry: &mut LivePageEntry,
    ) -> Result<Arc<RendererPageState>> {
        Self::commit_active_vm_page_state_on_entry_with_policy(
            entry,
            super::RendererPageStateCapturePolicy::FullReport,
        )
    }

    fn commit_active_vm_page_state_on_entry_with_policy(
        entry: &mut LivePageEntry,
        capture_policy: super::RendererPageStateCapturePolicy,
    ) -> Result<Arc<RendererPageState>> {
        debug_assert_eq!(
            entry.slot.page_id().as_u64(),
            entry.page_vm().page_id.as_u64()
        );
        let state_capture = entry
            .page_vm_mut()
            .capture_page_state_on_named_owner_lane_with_policy(capture_policy)?;
        Self::commit_vm_state_capture_as_page_state_on_entry(entry, state_capture)?;
        entry.slot.active_page_state()
    }

    fn commit_current_vm_page_state_on_entry(
        entry: &mut LivePageEntry,
    ) -> Result<Arc<RendererPageState>> {
        Self::commit_current_vm_page_state_on_entry_with_policy(
            entry,
            super::RendererPageStateCapturePolicy::FullReport,
        )
    }

    fn commit_current_vm_page_state_on_entry_with_policy(
        entry: &mut LivePageEntry,
        capture_policy: super::RendererPageStateCapturePolicy,
    ) -> Result<Arc<RendererPageState>> {
        let stable_vm_creation_id = entry.slot.entry().vm_creation_id();
        let active_vm_creation_id = entry.page_vm().creation_id;
        ensure!(
            stable_vm_creation_id == active_vm_creation_id,
            "cross-Document PageVm publication requires the typed replacement commit boundary (stable {stable_vm_creation_id}, active {active_vm_creation_id})"
        );
        Self::commit_active_vm_page_state_on_entry_with_policy(entry, capture_policy)
    }

    async fn dispatch_async_on_entry(
        entry: &mut LivePageEntry,
        command: RendererPageCommand,
    ) -> Result<RendererPageCommandDispatch> {
        let directly_delegates_location_navigation = matches!(
            &command,
            RendererPageCommand::EvaluateExpression { .. }
                | RendererPageCommand::EvaluateExpressionByValue { .. }
                | RendererPageCommand::EvaluateExpressionInExecutionContext { .. }
        );
        // Every bounded Page command owns the concrete records produced while
        // it executes. Keeping this universal avoids a fragile allowlist where
        // a newly added mutating command (for example history traversal)
        // silently writes into the asynchronous Page journal and lets its
        // response overtake the resulting protocol fact.
        let command_turn_output_scope = entry.page_vm_mut().begin_command_turn_output_scope()?;
        let replacement_lifecycle_snapshot = entry
            .page_vm()
            .document_replacement_lifecycle_action_snapshot();
        let command_epoch = Self::advance_command_epoch(entry);
        let slot = entry.slot.clone();
        #[cfg(feature = "devtools-protocol")]
        let _nested_main_page = super::nested_main::bind_active_nested_main_page(entry);
        let mut reply = slot
            .dispatch_async_owned(command_epoch, entry.page_vm_mut(), command)
            .await;
        let replacement_lifecycle = {
            let (page_vm, pending_document_lifecycle_turn) =
                entry.page_vm_and_document_lifecycle_turn_mut();
            page_vm
                .reconcile_document_replacement_lifecycle_after_owner_action(
                    replacement_lifecycle_snapshot,
                    pending_document_lifecycle_turn,
                )
                .await
        };
        #[cfg(feature = "devtools-protocol")]
        let runtime_command_completion = if replacement_lifecycle.is_ok()
            && entry.page_vm().has_pending_runtime_command_lifecycle()
        {
            // Chromium replies to Runtime.evaluate/callFunctionOn at the
            // command boundary. A synchronous document.open/write/close may
            // admit later parser/module/DCL/load turns, but those are
            // page-source work and must not hold the protocol response.
            entry
                .page_vm_mut()
                .complete_pending_runtime_command_lifecycle()
        } else {
            Ok(())
        };
        #[cfg(not(feature = "devtools-protocol"))]
        let runtime_command_completion: Result<()> = Ok(());
        // Input handlers and their completed microtask checkpoint may request
        // navigation without running a click default action (pointerdown,
        // mousemove, focus, etc.). Publish that real pending navigation at this
        // input task's completion, not as a side effect of a later Runtime
        // command. Preserve the action-specific download/file-chooser result.
        if let Ok(reply) = &mut reply
            && let Some(outcome) = reply.input_dispatch_outcome_mut()
        {
            outcome.triggered_top_level_navigation |=
                entry.page_vm().vm().has_pending_location_navigation();
        }
        let input_triggered_top_level_navigation = reply.as_ref().is_ok_and(|reply| {
            reply
                .input_dispatch_outcome()
                .is_some_and(|outcome| outcome.triggered_top_level_navigation)
        });
        let should_delegate_location_navigation = replacement_lifecycle.is_ok()
            && runtime_command_completion.is_ok()
            && reply.is_ok()
            && matches!(
                entry.top_level_navigation_dispatch(),
                RendererTopLevelNavigationDispatch::DelegateToBrowser
            )
            && (directly_delegates_location_navigation
                || input_triggered_top_level_navigation
                || entry
                    .page_vm()
                    .vm()
                    .pending_location_navigation_runtime_command_cause()
                    .is_some());
        let location_navigation_publication = if should_delegate_location_navigation {
            entry
                .page_vm_mut()
                .vm_mut()
                .publish_pending_document_location_navigation()
                .map(|_| ())
        } else {
            Ok(())
        };
        let turn_records = entry
            .page_vm_mut()
            .finish_command_turn_output_scope(command_turn_output_scope);
        let replacement_lifecycle = replacement_lifecycle?;
        runtime_command_completion?;
        location_navigation_publication?;
        Ok(RendererPageCommandDispatch {
            reply: reply?,
            replacement_lifecycle,
            turn_records,
        })
    }

    fn current_page_state_for_testing_on_host(
        host: &RendererOwnerLocalPageHost,
        page_id: PageId,
    ) -> Result<Arc<RendererPageState>> {
        let page_slot = host.pages.get(&page_id).ok_or_else(|| {
            anyhow!(
                "renderer local host no longer tracks page {}",
                page_id.as_u64()
            )
        })?;
        let entry = page_slot.resident_entry().ok_or_else(|| {
            anyhow!(
                "renderer local host page {} is not resident",
                page_id.as_u64()
            )
        })?;
        (|| {
            Self::refresh_view_on_entry(entry, Self::current_view_for_testing_on_entry(entry)?)?;
            entry.slot.active_page_state()
        })()
        .map_err(|error| anyhow!("failed to refresh renderer owner page view: {error}"))
    }

    fn renderer_page_view_for_testing_on_host(
        host: &RendererOwnerLocalPageHost,
        page_id: PageId,
    ) -> Result<RendererPageView> {
        let page_slot = host.pages.get(&page_id).ok_or_else(|| {
            anyhow!(
                "renderer local host no longer tracks page {}",
                page_id.as_u64()
            )
        })?;
        let entry = page_slot.resident_entry().ok_or_else(|| {
            anyhow!(
                "renderer local host page {} is not resident",
                page_id.as_u64()
            )
        })?;
        Self::current_view_for_testing_on_entry(entry)
    }

    fn owner_slot_for_testing_on_host(
        host: &RendererOwnerLocalPageHost,
        page_id: PageId,
    ) -> Result<RendererPageSlotHandle> {
        let page_slot = host.pages.get(&page_id).ok_or_else(|| {
            anyhow!(
                "renderer local host no longer tracks page {}",
                page_id.as_u64()
            )
        })?;
        Ok(page_slot.owner_slot.clone())
    }
}
