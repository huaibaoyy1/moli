use super::request::*;
use super::response::*;
use super::fulfill::*;
use super::super::params::{ErrorReason, ContinueResponseParams};

#[cfg(test)]
mod protocol_neutral_tests {
    use crate::automation::DevToolsRequestFailure;

    #[test]
    fn cdp_abort_reason_is_preserved_as_a_typed_cause() {
        use super::{ErrorReason, navigation_fail_request_failure};
        let failure = navigation_fail_request_failure(Some(ErrorReason::Aborted));
        let error = anyhow::Error::new(failure).context("interception continuation");
        assert!(matches!(
            error.downcast_ref::<DevToolsRequestFailure>(),
            Some(DevToolsRequestFailure::Aborted)
        ));
        assert_eq!(
            navigation_fail_request_failure(Some(ErrorReason::ConnectionAborted)),
            DevToolsRequestFailure::Failed("ConnectionAborted".to_owned()),
        );
    }

    use crate::automation::{AutomationCommand, AutomationEvent, FrontendProtocol};
    use moli_core::page::SubresourceResourceType;
    use serde_json::{Value, json};
    use url::Url;

    use crate::conn::{
        BrowserContext, CapturedBody, CdpConnection, Cmd, PendingSubresourceFetchOwnerKind,
        PendingSubresourceFetchRequest, PendingSubresourceFetchRequestStage,
        PendingSubresourceFetchRequestStageChain, PendingSubresourceFetchResponseRequest,
        PendingSubresourceFetchResponseStage, PendingSubresourceFetchResponseStageChain,
    };

    use super::{
        ContinueResponseParams, build_cdp_continue_intercepted_request_command,
        build_cdp_continue_intercepted_response_command,
        build_cdp_fail_intercepted_request_command, build_cdp_fulfill_intercepted_request_command,
        parsed_continue_request_url, start_devtools_fetch_command,
    };

    #[test]
    fn cdp_continue_request_builds_protocol_neutral_intercepted_request_command() {
        let conn = CdpConnection::new();
        let params = json!({
            "requestId": "interception-job-0",
            "url": "https://example.test/next",
            "method": "POST",
            "postData": "aGVsbG8=",
            "headers": [{"name": "x-test", "value": "1"}],
            "interceptResponse": true,
        });
        let cmd = Cmd::for_test(
            Some(20),
            "Fetch.continueRequest",
            &params,
            Some("SID-0"),
            r#"{"id":20,"method":"Fetch.continueRequest"}"#,
        );
        let params = cmd
            .get_params()
            .expect("continueRequest params should parse")
            .expect("continueRequest params should be present");

        let command = build_cdp_continue_intercepted_request_command(&conn, &cmd, params)
            .expect("continueRequest command should normalize");
        let parsed_url =
            parsed_continue_request_url(&command).expect("continueRequest URL should parse");

        assert_eq!(command.context.protocol, FrontendProtocol::Cdp);
        assert_eq!(
            command.context.session_id.as_ref().map(|id| id.as_str()),
            Some("SID-0")
        );
        assert_eq!(command.context.target_id, None);
        assert_eq!(command.context.browser_context_id, None);
        assert_eq!(command.request_id.as_str(), "interception-job-0");
        assert_eq!(command.url.as_deref(), Some("https://example.test/next"));
        assert_eq!(command.method.as_deref(), Some("POST"));
        assert_eq!(command.post_data.as_deref(), Some("hello"));
        assert_eq!(
            command.headers.map(|headers| headers.to_byte_strings()),
            Some(vec![("x-test".to_owned(), "1".to_owned())])
        );
        assert!(command.intercept_response);
        assert_eq!(
            parsed_url.as_ref().map(|url| url.as_str()),
            Some("https://example.test/next")
        );
    }

    #[test]
    fn cdp_continue_response_builds_protocol_neutral_intercepted_response_command() {
        let conn = CdpConnection::new();
        let params = Value::Null;
        let cmd = Cmd::for_test(
            Some(21),
            "Fetch.continueResponse",
            &params,
            Some("SID-1"),
            r#"{"id":21,"method":"Fetch.continueResponse"}"#,
        );

        let command = build_cdp_continue_intercepted_response_command(
            &conn,
            &cmd,
            "interception-job-1",
            Some(204),
            Some(vec![("x-test".to_owned(), b"1".to_vec())]),
            Some("No Content".to_owned()),
        );

        assert_eq!(command.context.protocol, FrontendProtocol::Cdp);
        assert_eq!(
            command.context.session_id.as_ref().map(|id| id.as_str()),
            Some("SID-1")
        );
        assert_eq!(command.context.target_id, None);
        assert_eq!(command.context.browser_context_id, None);
        assert_eq!(command.request_id.as_str(), "interception-job-1");
        assert_eq!(command.response_code, Some(204));
        assert_eq!(
            command.response_headers,
            Some(vec![("x-test".to_owned(), b"1".to_vec())])
        );
        assert_eq!(command.response_phrase.as_deref(), Some("No Content"));
    }

    #[test]
    fn devtools_fetch_entry_routes_continue_request_command() {
        let mut conn = CdpConnection::new();
        let params = json!({"requestId": "missing-request"});
        let cmd = Cmd::for_test(
            Some(24),
            "Fetch.continueRequest",
            &params,
            Some("SID-4"),
            r#"{"id":24,"method":"Fetch.continueRequest"}"#,
        );
        let params = cmd
            .get_params()
            .expect("continueRequest params should parse")
            .expect("continueRequest params should be present");
        let command = build_cdp_continue_intercepted_request_command(&conn, &cmd, params)
            .expect("continueRequest command should normalize");

        let step = start_devtools_fetch_command(
            &mut conn,
            cmd.id,
            cmd.session_id,
            AutomationCommand::ContinueInterceptedRequest(command),
        );

        let crate::domains::fetch::FetchCommandTaskStep::Complete(plan) = step else {
            panic!("missing continueRequest should complete with a terminal protocol error");
        };
        let mut out = Vec::new();
        plan.emit_into(&mut out, cmd.id, cmd.session_id);
        assert_eq!(out[0]["id"], json!(24));
        assert!(out[0]["error"].is_object());
    }

    #[test]
    fn cdp_continue_request_repauses_next_matching_fetch_session() {
        let mut conn = CdpConnection::new();
        let mut browser_context = BrowserContext::new("BID-chain".to_owned());
        browser_context.set_active_target_id("TID-chain".to_owned());
        browser_context.attach_active_session("SID-primary".to_owned());
        assert!(
            browser_context
                .assign_attached_session_to_target("TID-chain", "SID-attached".to_owned())
        );
        browser_context
            .active_page_target_mut()
            .runtime_slot
            .set_page_attachment_id_for_test(1);
        conn.install_browser_context_fixture_for_test(browser_context);

        let page_owner = conn
            .target_page_residence_identity_for_session(Some("SID-primary"))
            .expect("test target should expose a Page residence identity");
        let pending = PendingSubresourceFetchRequest {
            residence: crate::conn::PendingSubresourceFetchResidence::InstalledPage(page_owner),
            owner_session_id: Some("SID-primary".to_owned()),
            action_session_id: Some("SID-primary".to_owned()),
            owner_kind: PendingSubresourceFetchOwnerKind::Fetch,
            internal_id: 77,
            network_request_id: "NETWORK-77".to_owned(),
            network_request_handle: None,
            frame_id: "FRAME-77".to_owned(),
            document_url: Url::parse("https://example.test/page").unwrap(),
            resource_type: SubresourceResourceType::Fetch,
            websocket_socket_id: None,
            request_stage_chain: Some(Box::new(PendingSubresourceFetchRequestStageChain {
                header_override: None,
                url: Url::parse("https://example.test/api").unwrap(),
                method: "GET".to_owned(),
                headers: vec![("x-old".to_owned(), "1".to_owned())].into(),
                body: None,
                request_cookie_report: None,
                remaining_sessions: vec![PendingSubresourceFetchRequestStage {
                    session_id: Some("SID-attached".to_owned()),
                    owner_kind: PendingSubresourceFetchOwnerKind::Fetch,
                    request_id: "FETCH-aux".to_owned(),
                    blocked_intercepts: Vec::new(),
                }],
            })),
        };
        assert!(
            conn.register_pending_subresource_fetch_request_for_session_owner(
                Some("SID-primary"),
                "FETCH-primary".to_owned(),
                pending,
            )
        );

        let params = json!({
            "requestId": "FETCH-primary",
            "url": "https://example.test/rewritten",
            "method": "POST",
            "postData": "Ym9keQ==",
            "headers": [{"name": "x-new", "value": "2"}],
        });
        let cmd = Cmd::for_test(
            Some(31),
            "Fetch.continueRequest",
            &params,
            Some("SID-primary"),
            r#"{"id":31,"method":"Fetch.continueRequest"}"#,
        );
        let params = cmd
            .get_params()
            .expect("continueRequest params should parse")
            .expect("continueRequest params should be present");
        let command = build_cdp_continue_intercepted_request_command(&conn, &cmd, params)
            .expect("continueRequest command should normalize");

        let step = start_devtools_fetch_command(
            &mut conn,
            cmd.id,
            cmd.session_id,
            AutomationCommand::ContinueInterceptedRequest(command),
        );

        let crate::domains::fetch::FetchCommandTaskStep::Complete(plan) = step else {
            panic!("chained continueRequest should complete without a page command");
        };
        let events = plan.into_background_events(cmd.id, cmd.session_id);
        assert_eq!(events.len(), 2);
        let (paused_message, paused_sidecar) = events[1].clone().into_parts();
        let Some(AutomationEvent::RequestPaused(paused_sidecar)) = paused_sidecar else {
            panic!("chained request pause should carry a typed automation sidecar");
        };
        assert_eq!(paused_sidecar.request_id.as_str(), "FETCH-aux");
        assert_eq!(
            paused_sidecar.blocked_intercepts,
            Vec::<crate::automation::DevToolsNetworkInterceptId>::new()
        );
        assert_eq!(
            paused_sidecar.network_id.as_ref().map(|id| id.as_str()),
            Some("NETWORK-77")
        );
        let out = events
            .into_iter()
            .map(crate::conn::BackgroundProtocolEvent::into_protocol_message)
            .collect::<Vec<_>>();
        assert_eq!(out.len(), 2);
        assert_eq!(out[0]["id"], json!(31));
        assert_eq!(out[0]["sessionId"], json!("SID-primary"));
        assert_eq!(out[1]["method"], json!("Fetch.requestPaused"));
        assert_eq!(paused_message, out[1]);
        assert_eq!(out[1]["sessionId"], json!("SID-attached"));
        assert_eq!(out[1]["params"]["requestId"], json!("FETCH-aux"));
        assert_eq!(out[1]["params"]["networkId"], json!("NETWORK-77"));
        assert_eq!(
            out[1]["params"]["request"]["url"],
            json!("https://example.test/rewritten")
        );
        assert_eq!(out[1]["params"]["request"]["method"], json!("POST"));
        assert_eq!(out[1]["params"]["request"]["postData"], json!("body"));
        assert_eq!(out[1]["params"]["request"]["headers"]["x-new"], json!("2"));

        assert!(
            conn.take_pending_subresource_fetch_request_for_session_owner(
                Some("SID-primary"),
                "FETCH-aux",
            )
            .is_none(),
            "old owner must not be able to consume the chained request"
        );
        let chained = conn
            .take_pending_subresource_fetch_request_for_session_owner(
                Some("SID-attached"),
                "FETCH-aux",
            )
            .expect("next Fetch session should own the chained request");
        let (url, method, body, headers) =
            chained.accumulated_request_stage_continue_modifications();
        assert_eq!(
            url.as_ref().map(|url| url.as_str()),
            Some("https://example.test/rewritten")
        );
        assert_eq!(method.as_deref(), Some("POST"));
        assert_eq!(body, Some(Some("body".to_owned())));
        assert_eq!(
            headers.map(|headers| headers.headers().to_byte_strings()),
            Some(vec![("x-new".to_owned(), "2".to_owned())])
        );
    }

    #[test]
    fn cdp_continue_response_repauses_next_matching_fetch_session() {
        let mut conn = CdpConnection::new();
        let mut browser_context = BrowserContext::new("BID-response-chain".to_owned());
        browser_context.set_active_target_id("TID-response-chain".to_owned());
        browser_context.attach_active_session("SID-primary".to_owned());
        assert!(
            browser_context
                .assign_attached_session_to_target("TID-response-chain", "SID-attached".to_owned())
        );
        browser_context
            .active_page_target_mut()
            .runtime_slot
            .set_page_attachment_id_for_test(1);
        conn.install_browser_context_fixture_for_test(browser_context);

        let page_owner = conn
            .target_page_residence_identity_for_session(Some("SID-primary"))
            .expect("test target should expose a Page residence identity");
        let pending = PendingSubresourceFetchResponseRequest {
            residence: crate::conn::PendingSubresourceFetchResidence::InstalledPage(page_owner),
            owner_session_id: Some("SID-primary".to_owned()),
            action_session_id: Some("SID-primary".to_owned()),
            owner_kind: PendingSubresourceFetchOwnerKind::Fetch,
            internal_id: 79,
            network_request_id: "NETWORK-79".to_owned(),
            network_request_handle: None,
            frame_id: "FRAME-79".to_owned(),
            document_url: Url::parse("https://example.test/page").unwrap(),
            resource_type: SubresourceResourceType::Fetch,
            websocket_socket_id: None,
            url: Url::parse("https://example.test/api").unwrap(),
            method: "GET".to_owned(),
            request_headers: vec![("accept".to_owned(), "application/json".to_owned())].into(),
            request_body: None,
            request_cookie_report: None,
            response_status: 200,
            response_headers: vec![("content-type".to_owned(), b"application/json".to_vec())],
            response_head_overridden: false,
            response_body_taken_as_stream: false,
            response_body: CapturedBody::from_bytes(br#"{"ok":true}"#.to_vec()),
            response_stage_chain: Some(Box::new(PendingSubresourceFetchResponseStageChain {
                remaining_sessions: vec![PendingSubresourceFetchResponseStage {
                    session_id: Some("SID-attached".to_owned()),
                    owner_kind: PendingSubresourceFetchOwnerKind::Fetch,
                    request_id: "FETCH-response-aux".to_owned(),
                    blocked_intercepts: Vec::new(),
                }],
            })),
        };
        assert!(
            conn.register_pending_subresource_fetch_response_request_for_session_owner(
                Some("SID-primary"),
                "FETCH-response-primary".to_owned(),
                pending,
            )
        );

        let params = json!({"requestId": "FETCH-response-primary"});
        let cmd = Cmd::for_test(
            Some(33),
            "Fetch.continueResponse",
            &params,
            Some("SID-primary"),
            r#"{"id":33,"method":"Fetch.continueResponse"}"#,
        );
        let params: ContinueResponseParams = cmd
            .get_params()
            .expect("continueResponse params should parse")
            .expect("continueResponse params should be present");
        let command = build_cdp_continue_intercepted_response_command(
            &conn,
            &cmd,
            params.request_id.as_ref(),
            None,
            None,
            None,
        );

        let step = start_devtools_fetch_command(
            &mut conn,
            cmd.id,
            cmd.session_id,
            AutomationCommand::ContinueInterceptedResponse(command),
        );

        let crate::domains::fetch::FetchCommandTaskStep::Complete(plan) = step else {
            panic!("chained continueResponse should complete without a page command");
        };
        let events = plan.into_background_events(cmd.id, cmd.session_id);
        assert_eq!(events.len(), 2);
        let (paused_message, paused_sidecar) = events[1].clone().into_parts();
        let Some(AutomationEvent::RequestPaused(paused_sidecar)) = paused_sidecar else {
            panic!("chained response pause should carry a typed automation sidecar");
        };
        assert_eq!(paused_sidecar.request_id.as_str(), "FETCH-response-aux");
        assert_eq!(paused_sidecar.status, Some(200));
        assert_eq!(
            paused_sidecar.network_id.as_ref().map(|id| id.as_str()),
            Some("NETWORK-79")
        );
        let out = events
            .into_iter()
            .map(crate::conn::BackgroundProtocolEvent::into_protocol_message)
            .collect::<Vec<_>>();
        assert_eq!(out.len(), 2);
        assert_eq!(out[0]["id"], json!(33));
        assert_eq!(out[0]["sessionId"], json!("SID-primary"));
        assert_eq!(out[1]["method"], json!("Fetch.requestPaused"));
        assert_eq!(paused_message, out[1]);
        assert_eq!(out[1]["sessionId"], json!("SID-attached"));
        assert_eq!(out[1]["params"]["requestId"], json!("FETCH-response-aux"));
        assert_eq!(out[1]["params"]["networkId"], json!("NETWORK-79"));
        assert_eq!(out[1]["params"]["responseStatusCode"], json!(200));
        assert_eq!(
            out[1]["params"]["responseHeaders"][0],
            json!({"name": "content-type", "value": "application/json"})
        );

        assert!(
            conn.take_pending_subresource_fetch_response_request_for_owner(
                &crate::conn::CommandOwnerScope::for_session("SID-primary"),
                Some("SID-primary"),
                "FETCH-response-aux",
            )
            .is_none(),
            "old owner action session must not be able to resolve the chained response"
        );
        let chained = conn
            .take_pending_subresource_fetch_response_request_for_owner(
                &crate::conn::CommandOwnerScope::for_session("SID-attached"),
                Some("SID-attached"),
                "FETCH-response-aux",
            )
            .expect("next Fetch session should own the chained response");
        assert_eq!(chained.owner_session_id.as_deref(), Some("SID-attached"));
        assert_eq!(chained.action_session_id.as_deref(), Some("SID-attached"));
        assert_eq!(chained.response_status, 200);
    }

    #[test]
    fn cdp_continue_request_repauses_network_or_bidi_stage_on_target_owner_route() {
        let mut conn = CdpConnection::new();
        let mut browser_context = BrowserContext::new("BID-chain-bidi".to_owned());
        browser_context.set_active_target_id("TID-chain-bidi".to_owned());
        browser_context.attach_active_session("SID-primary".to_owned());
        browser_context
            .active_page_target_mut()
            .runtime_slot
            .set_page_attachment_id_for_test(1);
        conn.install_browser_context_fixture_for_test(browser_context);

        let page_owner = conn
            .target_page_residence_identity_for_session(Some("SID-primary"))
            .expect("test target should expose a Page residence identity");
        let pending = PendingSubresourceFetchRequest {
            residence: crate::conn::PendingSubresourceFetchResidence::InstalledPage(page_owner),
            owner_session_id: Some("SID-primary".to_owned()),
            action_session_id: Some("SID-primary".to_owned()),
            owner_kind: PendingSubresourceFetchOwnerKind::Fetch,
            internal_id: 88,
            network_request_id: "NETWORK-88".to_owned(),
            network_request_handle: None,
            frame_id: "FRAME-88".to_owned(),
            document_url: Url::parse("https://example.test/page").unwrap(),
            resource_type: SubresourceResourceType::Fetch,
            websocket_socket_id: None,
            request_stage_chain: Some(Box::new(PendingSubresourceFetchRequestStageChain {
                header_override: None,
                url: Url::parse("https://example.test/api").unwrap(),
                method: "GET".to_owned(),
                headers: Vec::new().into(),
                body: None,
                request_cookie_report: None,
                remaining_sessions: vec![PendingSubresourceFetchRequestStage {
                    session_id: Some("BIDI-SID".to_owned()),
                    owner_kind: PendingSubresourceFetchOwnerKind::NetworkOrBidi,
                    request_id: "FETCH-bidi".to_owned(),
                    blocked_intercepts: Vec::new(),
                }],
            })),
        };
        assert!(
            conn.register_pending_subresource_fetch_request_for_session_owner(
                Some("SID-primary"),
                "FETCH-primary".to_owned(),
                pending,
            )
        );

        let params = json!({
            "requestId": "FETCH-primary",
            "url": "https://example.test/rewritten",
        });
        let cmd = Cmd::for_test(
            Some(32),
            "Fetch.continueRequest",
            &params,
            Some("SID-primary"),
            r#"{"id":32,"method":"Fetch.continueRequest"}"#,
        );
        let params = cmd
            .get_params()
            .expect("continueRequest params should parse")
            .expect("continueRequest params should be present");
        let command = build_cdp_continue_intercepted_request_command(&conn, &cmd, params)
            .expect("continueRequest command should normalize");

        let step = start_devtools_fetch_command(
            &mut conn,
            cmd.id,
            cmd.session_id,
            AutomationCommand::ContinueInterceptedRequest(command),
        );

        let crate::domains::fetch::FetchCommandTaskStep::Complete(plan) = step else {
            panic!("chained Network/BiDi continueRequest should complete without a page command");
        };
        let mut out = Vec::new();
        plan.emit_into(&mut out, cmd.id, cmd.session_id);
        assert_eq!(out.len(), 2);
        assert_eq!(out[1]["method"], json!("Fetch.requestPaused"));
        assert_eq!(out[1]["sessionId"], json!("BIDI-SID"));
        assert_eq!(out[1]["params"]["requestId"], json!("FETCH-bidi"));
        assert_eq!(out[1]["params"]["networkId"], json!("NETWORK-88"));

        assert!(
            conn.take_pending_subresource_fetch_request_for_session_owner(
                Some("BIDI-SID"),
                "FETCH-bidi",
            )
            .is_none(),
            "BiDi-only session id has no CDP route and must not own the stored pending request"
        );
        let chained = conn
            .take_pending_subresource_fetch_request_for_owner(
                &crate::conn::CommandOwnerScope::for_session("SID-primary"),
                Some("BIDI-SID"),
                "FETCH-bidi",
            )
            .expect("target owner route should retain the chained Network/BiDi pending request");
        assert_eq!(
            chained.owner_session_id.as_deref(),
            Some("SID-primary"),
            "stored owner remains routable even though the protocol event targets BIDI-SID"
        );
        assert_eq!(
            chained.action_session_id.as_deref(),
            Some("BIDI-SID"),
            "BiDi event session is the session allowed to resolve the chained request"
        );
        assert_eq!(
            chained.owner_kind,
            PendingSubresourceFetchOwnerKind::NetworkOrBidi
        );
    }

    #[test]
    fn cdp_fail_request_builds_protocol_neutral_intercepted_request_command() {
        let conn = CdpConnection::new();
        let params = Value::Null;
        let cmd = Cmd::for_test(
            Some(22),
            "Fetch.failRequest",
            &params,
            Some("SID-2"),
            r#"{"id":22,"method":"Fetch.failRequest"}"#,
        );

        let command = build_cdp_fail_intercepted_request_command(
            &conn,
            &cmd,
            "interception-job-2".to_owned(),
            DevToolsRequestFailure::Failed("net::ERR_BLOCKED_BY_CLIENT".to_owned()),
        );

        assert_eq!(command.context.protocol, FrontendProtocol::Cdp);
        assert_eq!(
            command.context.session_id.as_ref().map(|id| id.as_str()),
            Some("SID-2")
        );
        assert_eq!(command.context.target_id, None);
        assert_eq!(command.context.browser_context_id, None);
        assert_eq!(command.request_id.as_str(), "interception-job-2");
        assert_eq!(
            command.failure,
            DevToolsRequestFailure::Failed("net::ERR_BLOCKED_BY_CLIENT".to_owned())
        );
    }

    #[test]
    fn cdp_fulfill_request_builds_protocol_neutral_intercepted_request_command() {
        let conn = CdpConnection::new();
        let params = Value::Null;
        let cmd = Cmd::for_test(
            Some(23),
            "Fetch.fulfillRequest",
            &params,
            Some("SID-3"),
            r#"{"id":23,"method":"Fetch.fulfillRequest"}"#,
        );

        let command = build_cdp_fulfill_intercepted_request_command(
            &conn,
            &cmd,
            "interception-job-3".to_owned(),
            204,
            vec![("x-test".to_owned(), b"yes".to_vec())],
            Some(vec![1, 2, 3]),
            Some("No Content".to_owned()),
        );

        assert_eq!(command.context.protocol, FrontendProtocol::Cdp);
        assert_eq!(
            command.context.session_id.as_ref().map(|id| id.as_str()),
            Some("SID-3")
        );
        assert_eq!(command.context.target_id, None);
        assert_eq!(command.context.browser_context_id, None);
        assert_eq!(command.request_id.as_str(), "interception-job-3");
        assert_eq!(command.response_code, 204);
        assert_eq!(
            command.response_headers,
            vec![("x-test".to_owned(), b"yes".to_vec())]
        );
        assert_eq!(command.body, Some(vec![1, 2, 3]));
        assert_eq!(command.response_phrase.as_deref(), Some("No Content"));
    }
}
