
impl RendererOwnerLocalStore {
    pub(super) fn restore_entry_after_command(
        &mut self,
        token: RendererPageToken,
        entry: LivePageEntry,
    ) {
        self.restore_entry_after_command_inner(token, entry);
    }

    fn restore_retiring_entry_after_command(
        &mut self,
        token: RendererPageToken,
        entry: RetiringPageEntry,
    ) {
        let slot_is_retiring = self
            .page_hosts
            .get(&token.local_host_id)
            .and_then(|host| host.pages.get(&token.page_id))
            .is_none_or(|page_slot| page_slot.turn_scheduler.is_retiring());
        assert!(
            slot_is_retiring,
            "renderer page {} must be marked retiring before returning a RetiringPageEntry",
            token.page_id.as_u64()
        );
        self.restore_entry_after_command_inner(token, entry.entry);
    }

    fn restore_entry_after_command_inner(
        &mut self,
        token: RendererPageToken,
        mut entry: LivePageEntry,
    ) {
        // Every bounded owner operation returns through this residence
        // boundary. Retire an old-Document continuation here even when the
        // operation itself did not need mutable access to lifecycle state.
        entry.retire_stale_document_lifecycle_turn();
        let mut restored = false;
        let should_remove_host = if let Some(host) = self.page_hosts.get_mut(&token.local_host_id) {
            let retiring = host
                .pages
                .get(&token.page_id)
                .is_none_or(|page_slot| page_slot.turn_scheduler.is_retiring());
            if retiring {
                entry.close_for_context_teardown();
                entry.slot.remove_from_owner();
                drop(entry);
                host.pages.remove(&token.page_id);
                if let Some(reservations) = host
                    .reserved_renderer_document_isolates
                    .remove(&token.page_id)
                {
                    Self::retire_unattached_renderer_document_isolates(reservations);
                }
            } else {
                let replacement_attachment =
                    Self::consume_entry_renderer_document_isolate_reservation_on_host(
                        host,
                        token,
                        entry.page_vm_mut(),
                    )
                    .expect(
                        "restored renderer page entry should consume its renderer document isolate reservation",
                    );
                let page_slot = host
                    .pages
                    .get_mut(&token.page_id)
                    .expect("restored renderer page entry should retain its stable page slot");
                if let Some(replacement_environment_pin) = replacement_attachment {
                    let previous_environment_pin = std::mem::replace(
                        &mut page_slot.script_environment_pin,
                        replacement_environment_pin,
                    );
                    // A restored entry may represent a same-PageId
                    // cross-document navigation. Release the old host clone
                    // only after the replacement environment is installed.
                    drop(previous_environment_pin);
                }
                debug_assert!(
                    entry
                        .page_vm()
                        .page_task_producer_routes_match(&page_slot.task_sources),
                    "restored PageVm must retain the stable Page producer routes"
                );
                match page_slot.turn_scheduler.restore(entry) {
                    RendererPageEntryRestore::Restored => restored = true,
                    RendererPageEntryRestore::Retire(mut entry) => {
                        entry.close_for_context_teardown();
                        entry.slot.remove_from_owner();
                        drop(entry);
                        host.pages.remove(&token.page_id);
                    }
                    RendererPageEntryRestore::Duplicate(mut duplicate) => {
                        duplicate.close_for_context_teardown();
                        duplicate.slot.remove_from_owner();
                        panic!(
                            "renderer page {} was restored while its stable slot was already resident",
                            token.page_id.as_u64()
                        );
                    }
                }
            }
            Self::host_has_no_page_state(host)
        } else {
            entry.close_for_context_teardown();
            entry.slot.remove_from_owner();
            false
        };
        if restored {
            self.reindex_page_task_for_token(token);
        }
        if should_remove_host {
            let removed = self.page_hosts.remove(&token.local_host_id);
            debug_assert!(
                removed
                    .as_ref()
                    .is_none_or(RendererOwnerLocalStore::host_has_no_page_state),
                "renderer owner local runtime removed non-empty host {} after page turn restore",
                token.local_host_id.as_u64()
            );
        }
    }
}

impl Drop for RendererOwnerLocalStore {
    fn drop(&mut self) {
        self.retire_staged_auxiliary_pages();
        let prepared_documents = std::mem::take(&mut self.prepared_documents);
        for (_, residence) in prepared_documents {
            self.drop_prepared_document_residence(residence);
        }
        for (_, mut host) in self.page_hosts.drain() {
            for (_, mut page_slot) in host.pages.drain() {
                page_slot.owner_slot.remove_from_owner();
                if let Some(mut entry) = page_slot.turn_scheduler.request_retirement() {
                    entry.close_for_context_teardown();
                }
            }
            for (_, reservations) in host.reserved_renderer_document_isolates.drain() {
                Self::retire_unattached_renderer_document_isolates(reservations);
            }
        }
    }
}
