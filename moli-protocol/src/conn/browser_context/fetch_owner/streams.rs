use super::*;

pub(super) struct SessionFetchBodyStreamOwner<'a> {
    pub(super) owner_key: String,
    pub(super) fetch_owner: &'a mut TargetFetchOwner,
    pub(super) runtime_slot: &'a mut TargetRuntimeSlot,
}

impl SessionFetchBodyStreamOwner<'_> {
    pub(super) fn open_pending_fetch_response_body_stream(
        &mut self,
        request_id: &str,
    ) -> anyhow::Result<Option<String>> {
        let handle = target_scoped_stream_handle(
            &self.owner_key,
            self.runtime_slot.allocate_io_stream_handle(),
        );
        self.fetch_owner.open_pending_fetch_response_body_stream(
            self.runtime_slot,
            request_id,
            handle,
        )
    }

    pub(super) fn start_pending_fetch_response_body_stream_read(
        &mut self,
        handle: &str,
        offset: Option<usize>,
        size: Option<usize>,
    ) -> PendingFetchResponseBodyStreamReadStart {
        self.fetch_owner
            .start_pending_fetch_response_body_stream_read(handle, offset, size)
    }

    pub(super) fn finish_pending_fetch_response_body_stream_read(
        &mut self,
        completed: CompletedFetchResponseBodyStreamReadDispatch,
    ) -> PendingFetchResponseBodyStreamRead {
        self.fetch_owner
            .finish_pending_fetch_response_body_stream_read(self.runtime_slot, completed)
    }

    pub(super) fn close_pending_fetch_response_body_stream(&mut self, handle: &str) -> bool {
        self.fetch_owner
            .close_pending_fetch_response_body_stream(handle)
    }
}

pub(super) fn fetch_body_stream_owner_for_target_mut<'a>(
    browser_context: &'a mut BrowserContext,
    target_id: &str,
) -> Option<SessionFetchBodyStreamOwner<'a>> {
    let owner_key = fetch_stream_owner_key(&browser_context.id, target_id);
    let active_target = browser_context.page_target_mut(target_id)?;
    Some(SessionFetchBodyStreamOwner {
        owner_key,
        fetch_owner: &mut active_target.fetch_owner,
        runtime_slot: &mut active_target.runtime_slot,
    })
}

pub(super) fn runtime_slot_for_target_scoped_stream_mut<'a>(
    browser_context: &'a mut BrowserContext,
    target_id: &str,
) -> Option<&'a mut TargetRuntimeSlot> {
    browser_context
        .page_target_mut(target_id)
        .map(|target| &mut target.runtime_slot)
}

impl TargetSessionOwnerMut<'_> {
    pub(super) fn open_scoped_io_stream_body_source(&mut self, body: CapturedBody) -> Result<String, String> {
        let owner_key = fetch_stream_owner_key(&self.browser_context.id, &self.target_id);
        let Some(target) = self.browser_context.page_target_mut(&self.target_id) else {
            return Err("NoDocumentLoaded".to_owned());
        };
        let handle = target_scoped_stream_handle(
            &owner_key,
            target.runtime_slot.allocate_io_stream_handle(),
        );
        target
            .runtime_slot
            .insert_io_stream_body_source(handle.clone(), body, 0);
        Ok(handle)
    }
}

pub(super) fn fetch_stream_owner_key(browser_context_id: &str, target_id: &str) -> String {
    format!("{browser_context_id}:{target_id}")
}

pub(super) fn target_scoped_stream_handle(owner_key: &str, handle: String) -> String {
    format!("{owner_key}:{handle}")
}

#[derive(Debug)]
pub(super) struct TargetScopedStreamOwner {
    pub(super) browser_context_id: String,
    pub(super) target_id: String,
}

pub(super) fn target_scoped_stream_owner_from_handle(handle: &str) -> Option<TargetScopedStreamOwner> {
    let (owner_key, stream_id) = handle.rsplit_once(':')?;
    if stream_id.is_empty() {
        return None;
    }
    let (browser_context_id, target_id) = owner_key.split_once(':')?;
    if browser_context_id.is_empty() || target_id.is_empty() {
        return None;
    }
    Some(TargetScopedStreamOwner {
        browser_context_id: browser_context_id.to_owned(),
        target_id: target_id.to_owned(),
    })
}

pub(super) fn target_scoped_stream_owner_matches_session(
    conn: &CdpConnection,
    session_id: Option<&str>,
    owner: &TargetScopedStreamOwner,
) -> bool {
    let Some((browser_context_id, target_id)) = conn.target_owner_identity_for_session(session_id)
    else {
        return false;
    };
    if browser_context_id != owner.browser_context_id {
        return false;
    }
    target_id.unwrap_or_else(|| "active".to_owned()) == owner.target_id
}


impl CdpConnection {
    #[cfg(test)]
    pub(crate) fn open_io_stream_for_session_owner(
        &mut self,
        session_id: Option<&str>,
        bytes: Vec<u8>,
    ) -> Result<String, String> {
        self.open_io_stream_body_source_for_session_owner(
            session_id,
            CapturedBody::from_bytes_spooled(bytes),
        )
    }
    pub(crate) fn open_io_stream_body_source_for_session_owner(
        &mut self,
        session_id: Option<&str>,
        body: CapturedBody,
    ) -> Result<String, String> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.open_io_stream_body_source_for_owner(&owner, body)
    }
    pub(crate) fn open_io_stream_body_source_for_owner(
        &mut self,
        owner: &CommandOwnerScope,
        body: CapturedBody,
    ) -> Result<String, String> {
        let Some(mut owner) = self.target_session_owner_mut_for_owner(owner) else {
            return Err("NoDocumentLoaded".to_owned());
        };
        owner.open_scoped_io_stream_body_source(body)
    }
    pub(crate) fn read_io_stream_for_stream_owner(
        &mut self,
        session_id: Option<&str>,
        handle: &str,
        offset: Option<usize>,
        size: Option<usize>,
    ) -> Option<TargetIoStreamRead> {
        let Some(owner) = target_scoped_stream_owner_from_handle(handle) else {
            return self
                .runtime_session_owner_slot_mut(session_id)
                .ok()
                .and_then(|runtime_slot| runtime_slot.read_io_stream(handle, offset, size));
        };
        if !target_scoped_stream_owner_matches_session(self, session_id, &owner) {
            return None;
        }
        let browser_context = self.browser_context_by_id_mut(&owner.browser_context_id)?;
        runtime_slot_for_target_scoped_stream_mut(browser_context, &owner.target_id)?
            .read_io_stream(handle, offset, size)
    }
    pub(crate) fn open_pending_fetch_response_body_stream_for_session_owner(
        &mut self,
        session_id: Option<&str>,
        request_id: &str,
    ) -> anyhow::Result<Option<String>> {
        let Some(mut owner) = self.target_session_owner_mut(session_id) else {
            return Ok(None);
        };
        owner.open_pending_fetch_response_body_stream(request_id)
    }
    pub(crate) fn start_pending_fetch_response_body_stream_read_for_session_owner(
        &mut self,
        session_id: Option<&str>,
        handle: &str,
        offset: Option<usize>,
        size: Option<usize>,
    ) -> PendingFetchResponseBodyStreamReadStart {
        let Some(mut owner) = self.target_session_owner_mut(session_id) else {
            return PendingFetchResponseBodyStreamReadStart::NotFound;
        };
        owner.start_pending_fetch_response_body_stream_read(handle, offset, size)
    }
    pub(crate) fn start_pending_fetch_response_body_stream_read_for_stream_owner(
        &mut self,
        session_id: Option<&str>,
        handle: &str,
        offset: Option<usize>,
        size: Option<usize>,
    ) -> PendingFetchResponseBodyStreamReadStart {
        let Some(stream_owner) = target_scoped_stream_owner_from_handle(handle) else {
            return self.start_pending_fetch_response_body_stream_read_for_session_owner(
                session_id, handle, offset, size,
            );
        };
        if !target_scoped_stream_owner_matches_session(self, session_id, &stream_owner) {
            return PendingFetchResponseBodyStreamReadStart::NotFound;
        }
        let Some(browser_context) =
            self.browser_context_by_id_mut(&stream_owner.browser_context_id)
        else {
            return PendingFetchResponseBodyStreamReadStart::NotFound;
        };
        let Some(mut owner) =
            fetch_body_stream_owner_for_target_mut(browser_context, &stream_owner.target_id)
        else {
            return PendingFetchResponseBodyStreamReadStart::NotFound;
        };
        owner.start_pending_fetch_response_body_stream_read(handle, offset, size)
    }
    pub(crate) fn finish_pending_fetch_response_body_stream_read_for_session_owner(
        &mut self,
        session_id: Option<&str>,
        completed: CompletedFetchResponseBodyStreamReadDispatch,
    ) -> PendingFetchResponseBodyStreamRead {
        let Some(mut owner) = self.target_session_owner_mut(session_id) else {
            return PendingFetchResponseBodyStreamRead::NotFound;
        };
        owner.finish_pending_fetch_response_body_stream_read(completed)
    }
    pub(crate) fn finish_pending_fetch_response_body_stream_read_for_stream_owner(
        &mut self,
        session_id: Option<&str>,
        completed: CompletedFetchResponseBodyStreamReadDispatch,
    ) -> PendingFetchResponseBodyStreamRead {
        let stream_owner = target_scoped_stream_owner_from_handle(&completed.handle);
        let Some(stream_owner) = stream_owner else {
            return self.finish_pending_fetch_response_body_stream_read_for_session_owner(
                session_id, completed,
            );
        };
        if !target_scoped_stream_owner_matches_session(self, session_id, &stream_owner) {
            return PendingFetchResponseBodyStreamRead::NotFound;
        }
        let Some(browser_context) =
            self.browser_context_by_id_mut(&stream_owner.browser_context_id)
        else {
            return PendingFetchResponseBodyStreamRead::NotFound;
        };
        let Some(mut owner) =
            fetch_body_stream_owner_for_target_mut(browser_context, &stream_owner.target_id)
        else {
            return PendingFetchResponseBodyStreamRead::NotFound;
        };
        owner.finish_pending_fetch_response_body_stream_read(completed)
    }
    pub(crate) fn close_pending_fetch_response_body_stream_for_session_owner(
        &mut self,
        session_id: Option<&str>,
        handle: &str,
    ) -> bool {
        self.target_session_owner_mut(session_id)
            .is_some_and(|mut owner| owner.close_pending_fetch_response_body_stream(handle))
    }
    pub(crate) fn close_pending_fetch_response_body_stream_for_stream_owner(
        &mut self,
        session_id: Option<&str>,
        handle: &str,
    ) -> bool {
        let Some(stream_owner) = target_scoped_stream_owner_from_handle(handle) else {
            return self
                .close_pending_fetch_response_body_stream_for_session_owner(session_id, handle);
        };
        if !target_scoped_stream_owner_matches_session(self, session_id, &stream_owner) {
            return false;
        }
        let Some(browser_context) =
            self.browser_context_by_id_mut(&stream_owner.browser_context_id)
        else {
            return false;
        };
        fetch_body_stream_owner_for_target_mut(browser_context, &stream_owner.target_id)
            .is_some_and(|mut owner| owner.close_pending_fetch_response_body_stream(handle))
    }
    pub(crate) fn close_io_stream_for_stream_owner(
        &mut self,
        session_id: Option<&str>,
        handle: &str,
    ) -> bool {
        let Some(stream_owner) = target_scoped_stream_owner_from_handle(handle) else {
            return self
                .runtime_session_owner_slot_mut(session_id)
                .is_ok_and(|runtime_slot| runtime_slot.close_io_stream(handle));
        };
        if !target_scoped_stream_owner_matches_session(self, session_id, &stream_owner) {
            return false;
        }
        let Some(browser_context) =
            self.browser_context_by_id_mut(&stream_owner.browser_context_id)
        else {
            return false;
        };
        runtime_slot_for_target_scoped_stream_mut(browser_context, &stream_owner.target_id)
            .is_some_and(|runtime_slot| runtime_slot.close_io_stream(handle))
    }
}

impl TargetSessionOwnerMut<'_> {
    pub(super) fn fetch_body_stream_owner_mut(&mut self) -> Option<SessionFetchBodyStreamOwner<'_>> {
        fetch_body_stream_owner_for_target_mut(self.browser_context, &self.target_id)
    }
    pub(super) fn open_pending_fetch_response_body_stream(
        &mut self,
        request_id: &str,
    ) -> anyhow::Result<Option<String>> {
        let Some(mut owner) = self.fetch_body_stream_owner_mut() else {
            return Ok(None);
        };
        owner.open_pending_fetch_response_body_stream(request_id)
    }
    pub(super) fn start_pending_fetch_response_body_stream_read(
        &mut self,
        handle: &str,
        offset: Option<usize>,
        size: Option<usize>,
    ) -> PendingFetchResponseBodyStreamReadStart {
        let Some(mut owner) = self.fetch_body_stream_owner_mut() else {
            return PendingFetchResponseBodyStreamReadStart::NotFound;
        };
        owner.start_pending_fetch_response_body_stream_read(handle, offset, size)
    }
    pub(super) fn finish_pending_fetch_response_body_stream_read(
        &mut self,
        completed: CompletedFetchResponseBodyStreamReadDispatch,
    ) -> PendingFetchResponseBodyStreamRead {
        let Some(mut owner) = self.fetch_body_stream_owner_mut() else {
            return PendingFetchResponseBodyStreamRead::NotFound;
        };
        owner.finish_pending_fetch_response_body_stream_read(completed)
    }
    pub(super) fn close_pending_fetch_response_body_stream(&mut self, handle: &str) -> bool {
        self.fetch_body_stream_owner_mut()
            .is_some_and(|mut owner| owner.close_pending_fetch_response_body_stream(handle))
    }
}
