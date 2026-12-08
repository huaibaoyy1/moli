use super::*;

impl CdpConnection {
    pub async fn continue_pending_subresource_fetch_async(
        &mut self,
        internal_id: u64,
        url: Option<Url>,
        method: Option<String>,
        body: Option<Option<String>>,
        headers: Option<moli_fetch::RequestHeaders>,
        intercept_response: bool,
        handle_auth_requests: bool,
    ) -> Result<PendingSubresourceContinueOutcome, String> {
        self.continue_pending_subresource_fetch_for_session_owner_async(
            None,
            internal_id,
            url,
            method,
            body,
            headers,
            intercept_response,
            handle_auth_requests,
        )
        .await
    }

    pub async fn continue_pending_subresource_fetch_for_session_owner_async(
        &mut self,
        session_id: Option<&str>,
        internal_id: u64,
        url: Option<Url>,
        method: Option<String>,
        body: Option<Option<String>>,
        headers: Option<moli_fetch::RequestHeaders>,
        intercept_response: bool,
        handle_auth_requests: bool,
    ) -> Result<PendingSubresourceContinueOutcome, String> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.continue_pending_subresource_fetch_for_owner_async(
            &owner,
            internal_id,
            url,
            method,
            body,
            headers,
            intercept_response,
            handle_auth_requests,
        )
        .await
    }

    pub(crate) async fn continue_pending_subresource_fetch_for_owner_async(
        &mut self,
        owner: &CommandOwnerScope,
        internal_id: u64,
        url: Option<Url>,
        method: Option<String>,
        body: Option<Option<String>>,
        headers: Option<moli_fetch::RequestHeaders>,
        intercept_response: bool,
        handle_auth_requests: bool,
    ) -> Result<PendingSubresourceContinueOutcome, String> {
        let page = self
            .runtime_session_owner_slot_mut_for_owner(owner)?
            .loaded_page_mut()
            .ok_or_else(|| "NoDocumentLoaded".to_owned())?;
        page.continue_pending_subresource_fetch_async(
            internal_id,
            url,
            method,
            body,
            headers.map(Into::into),
            intercept_response,
            handle_auth_requests,
        )
        .await
        .map_err(|error| format!("subresource fetch continue failed: {error}"))
    }

    pub async fn continue_pending_subresource_auth_async(
        &mut self,
        internal_id: u64,
        auth: SubresourceAuthCredentials,
    ) -> Result<PendingSubresourceContinueOutcome, String> {
        self.continue_pending_subresource_auth_for_session_owner_async(None, internal_id, auth)
            .await
    }

    pub async fn continue_pending_subresource_auth_for_session_owner_async(
        &mut self,
        session_id: Option<&str>,
        internal_id: u64,
        auth: SubresourceAuthCredentials,
    ) -> Result<PendingSubresourceContinueOutcome, String> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.continue_pending_subresource_auth_for_owner_async(&owner, internal_id, auth)
            .await
    }

    pub(crate) async fn continue_pending_subresource_auth_for_owner_async(
        &mut self,
        owner: &CommandOwnerScope,
        internal_id: u64,
        auth: SubresourceAuthCredentials,
    ) -> Result<PendingSubresourceContinueOutcome, String> {
        let page = self
            .runtime_session_owner_slot_mut_for_owner(owner)?
            .loaded_page_mut()
            .ok_or_else(|| "NoDocumentLoaded".to_owned())?;
        page.continue_pending_subresource_auth_async(internal_id, auth)
            .await
            .map_err(|error| format!("subresource auth continue failed: {error}"))
    }

    pub async fn fail_pending_subresource_auth_async(
        &mut self,
        internal_id: u64,
        error_text: String,
    ) -> Result<Option<moli_core::RendererOutputFence>, String> {
        self.fail_pending_subresource_auth_for_session_owner_async(None, internal_id, error_text)
            .await
    }

    pub async fn fail_pending_subresource_auth_for_session_owner_async(
        &mut self,
        session_id: Option<&str>,
        internal_id: u64,
        error_text: String,
    ) -> Result<Option<moli_core::RendererOutputFence>, String> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.fail_pending_subresource_auth_for_owner_async(&owner, internal_id, error_text)
            .await
    }

    pub(crate) async fn fail_pending_subresource_auth_for_owner_async(
        &mut self,
        owner: &CommandOwnerScope,
        internal_id: u64,
        error_text: String,
    ) -> Result<Option<moli_core::RendererOutputFence>, String> {
        let page = self
            .runtime_session_owner_slot_mut_for_owner(owner)?
            .loaded_page_mut()
            .ok_or_else(|| "NoDocumentLoaded".to_owned())?;
        page.fail_pending_subresource_auth_async(internal_id, error_text)
            .await
            .map_err(|error| format!("subresource auth fail failed: {error}"))
    }

    pub async fn fail_pending_subresource_fetch_async(
        &mut self,
        internal_id: u64,
        error_text: String,
    ) -> Result<Option<moli_core::RendererOutputFence>, String> {
        self.fail_pending_subresource_fetch_for_session_owner_async(None, internal_id, error_text)
            .await
    }

    pub async fn fail_pending_subresource_fetch_for_session_owner_async(
        &mut self,
        session_id: Option<&str>,
        internal_id: u64,
        error_text: String,
    ) -> Result<Option<moli_core::RendererOutputFence>, String> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.fail_pending_subresource_fetch_for_owner_async(&owner, internal_id, error_text)
            .await
    }

    pub(crate) async fn fail_pending_subresource_fetch_for_owner_async(
        &mut self,
        owner: &CommandOwnerScope,
        internal_id: u64,
        error_text: String,
    ) -> Result<Option<moli_core::RendererOutputFence>, String> {
        let page = self
            .runtime_session_owner_slot_mut_for_owner(owner)?
            .loaded_page_mut()
            .ok_or_else(|| "NoDocumentLoaded".to_owned())?;
        page.fail_pending_subresource_fetch_async(internal_id, error_text)
            .await
            .map_err(|error| format!("subresource fetch fail failed: {error}"))
    }

    pub async fn fulfill_pending_subresource_fetch_async(
        &mut self,
        internal_id: u64,
        response_code: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: moli_core::page::RendererSyntheticResponseBody,
    ) -> Result<(), String> {
        self.fulfill_pending_subresource_fetch_for_session_owner_async(
            None,
            internal_id,
            response_code,
            response_headers,
            response_body,
        )
        .await
    }

    pub async fn fulfill_pending_subresource_fetch_for_session_owner_async(
        &mut self,
        session_id: Option<&str>,
        internal_id: u64,
        response_code: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: moli_core::page::RendererSyntheticResponseBody,
    ) -> Result<(), String> {
        let page = self
            .runtime_session_owner_slot_mut(session_id)?
            .loaded_page_mut()
            .ok_or_else(|| "NoDocumentLoaded".to_owned())?;
        page.fulfill_pending_subresource_fetch_async(
            internal_id,
            response_code,
            response_headers,
            response_body,
        )
        .await
        .map_err(|error| format!("subresource fetch fulfill failed: {error}"))
    }

    pub async fn continue_pending_subresource_response_async(
        &mut self,
        internal_id: u64,
        response_code: Option<u16>,
        response_headers: Option<Vec<(String, Vec<u8>)>>,
    ) -> Result<(), String> {
        self.continue_pending_subresource_response_for_session_owner_async(
            None,
            internal_id,
            response_code,
            response_headers,
        )
        .await
    }

    pub async fn continue_pending_subresource_response_for_session_owner_async(
        &mut self,
        session_id: Option<&str>,
        internal_id: u64,
        response_code: Option<u16>,
        response_headers: Option<Vec<(String, Vec<u8>)>>,
    ) -> Result<(), String> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.continue_pending_subresource_response_for_owner_async(
            &owner,
            internal_id,
            response_code,
            response_headers,
        )
        .await
    }

    pub(crate) async fn continue_pending_subresource_response_for_owner_async(
        &mut self,
        owner: &CommandOwnerScope,
        internal_id: u64,
        response_code: Option<u16>,
        response_headers: Option<Vec<(String, Vec<u8>)>>,
    ) -> Result<(), String> {
        let page = self
            .runtime_session_owner_slot_mut_for_owner(owner)?
            .loaded_page_mut()
            .ok_or_else(|| "NoDocumentLoaded".to_owned())?;
        page.continue_pending_subresource_response_async(
            internal_id,
            response_code,
            response_headers,
        )
        .await
        .map_err(|error| format!("subresource response continue failed: {error}"))
    }

    pub async fn fail_pending_subresource_response_async(
        &mut self,
        internal_id: u64,
        error_text: String,
    ) -> Result<Option<moli_core::RendererOutputFence>, String> {
        self.fail_pending_subresource_response_for_session_owner_async(
            None,
            internal_id,
            error_text,
        )
        .await
    }

    pub async fn fail_pending_subresource_response_for_session_owner_async(
        &mut self,
        session_id: Option<&str>,
        internal_id: u64,
        error_text: String,
    ) -> Result<Option<moli_core::RendererOutputFence>, String> {
        let owner = CommandOwnerScope::capture(self, session_id);
        self.fail_pending_subresource_response_for_owner_async(&owner, internal_id, error_text)
            .await
    }

    pub(crate) async fn fail_pending_subresource_response_for_owner_async(
        &mut self,
        owner: &CommandOwnerScope,
        internal_id: u64,
        error_text: String,
    ) -> Result<Option<moli_core::RendererOutputFence>, String> {
        let page = self
            .runtime_session_owner_slot_mut_for_owner(owner)?
            .loaded_page_mut()
            .ok_or_else(|| "NoDocumentLoaded".to_owned())?;
        page.fail_pending_subresource_response_async(internal_id, error_text)
            .await
            .map_err(|error| format!("subresource response fail failed: {error}"))
    }

    pub async fn fulfill_pending_subresource_response_async(
        &mut self,
        internal_id: u64,
        response_code: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: moli_core::page::RendererSyntheticResponseBody,
    ) -> Result<(), String> {
        self.fulfill_pending_subresource_response_for_session_owner_async(
            None,
            internal_id,
            response_code,
            response_headers,
            response_body,
        )
        .await
    }

    pub async fn fulfill_pending_subresource_response_for_session_owner_async(
        &mut self,
        session_id: Option<&str>,
        internal_id: u64,
        response_code: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        response_body: moli_core::page::RendererSyntheticResponseBody,
    ) -> Result<(), String> {
        let page = self
            .runtime_session_owner_slot_mut(session_id)?
            .loaded_page_mut()
            .ok_or_else(|| "NoDocumentLoaded".to_owned())?;
        page.fulfill_pending_subresource_response_async(
            internal_id,
            response_code,
            response_headers,
            response_body,
        )
        .await
        .map_err(|error| format!("subresource response fulfill failed: {error}"))
    }

    pub async fn receive_synthetic_websocket_text_async(
        &mut self,
        socket_id: u64,
        data: String,
    ) -> Result<(), String> {
        self.receive_synthetic_websocket_text_for_session_owner_async(None, socket_id, data)
            .await
    }

    pub async fn receive_synthetic_websocket_text_for_session_owner_async(
        &mut self,
        session_id: Option<&str>,
        socket_id: u64,
        data: String,
    ) -> Result<(), String> {
        let page = self
            .runtime_session_owner_slot_mut(session_id)?
            .loaded_page_mut()
            .ok_or_else(|| "NoDocumentLoaded".to_owned())?;
        page.receive_synthetic_websocket_text_async(socket_id, data)
            .await
            .map_err(|error| format!("synthetic websocket text dispatch failed: {error}"))
    }

    pub async fn receive_synthetic_websocket_binary_async(
        &mut self,
        socket_id: u64,
        data: Vec<u8>,
    ) -> Result<(), String> {
        self.receive_synthetic_websocket_binary_for_session_owner_async(None, socket_id, data)
            .await
    }

    pub async fn receive_synthetic_websocket_binary_for_session_owner_async(
        &mut self,
        session_id: Option<&str>,
        socket_id: u64,
        data: Vec<u8>,
    ) -> Result<(), String> {
        let page = self
            .runtime_session_owner_slot_mut(session_id)?
            .loaded_page_mut()
            .ok_or_else(|| "NoDocumentLoaded".to_owned())?;
        page.receive_synthetic_websocket_binary_async(socket_id, data)
            .await
            .map_err(|error| format!("synthetic websocket binary dispatch failed: {error}"))
    }

    pub async fn close_synthetic_websocket_from_server_async(
        &mut self,
        socket_id: u64,
        code: Option<u16>,
        reason: String,
    ) -> Result<(), String> {
        self.close_synthetic_websocket_from_server_for_session_owner_async(
            None, socket_id, code, reason,
        )
        .await
    }

    pub async fn close_synthetic_websocket_from_server_for_session_owner_async(
        &mut self,
        session_id: Option<&str>,
        socket_id: u64,
        code: Option<u16>,
        reason: String,
    ) -> Result<(), String> {
        let page = self
            .runtime_session_owner_slot_mut(session_id)?
            .loaded_page_mut()
            .ok_or_else(|| "NoDocumentLoaded".to_owned())?;
        page.close_synthetic_websocket_from_server_async(socket_id, code, reason)
            .await
            .map_err(|error| format!("synthetic websocket close dispatch failed: {error}"))
    }
}
