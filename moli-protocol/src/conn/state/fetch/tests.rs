use super::*;
mod supersession;
use crate::conn::{
    CapturedBody, FetchAuthChallenge, NavigationResultProjection,
    PendingSubresourceFetchAuthStage, PendingSubresourceFetchAuthStageChain,
    PendingSubresourceFetchRequestStage, PendingSubresourceFetchRequestStageChain,
};
use moli_core::page::SubresourceResourceType;

fn test_url(path: &str) -> Url {
    Url::parse(&format!("https://example.test/{path}")).unwrap()
}

fn test_page_owner() -> crate::conn::TargetPageResidenceIdentity {
    crate::conn::TargetPageResidenceIdentity::new_for_test(
        "BID-fetch-state".to_owned(),
        Some("TID-fetch-state".to_owned()),
        1,
    )
}

fn pending_subresource_fetch(
    internal_id: u64,
    owner_session_id: Option<&str>,
) -> PendingSubresourceFetchRequest {
    pending_subresource_fetch_with_owner_kind(
        internal_id,
        owner_session_id,
        PendingSubresourceFetchOwnerKind::Fetch,
    )
}

fn pending_subresource_fetch_with_owner_kind(
    internal_id: u64,
    owner_session_id: Option<&str>,
    owner_kind: PendingSubresourceFetchOwnerKind,
) -> PendingSubresourceFetchRequest {
    PendingSubresourceFetchRequest {
        residence: crate::conn::PendingSubresourceFetchResidence::InstalledPage(
            test_page_owner(),
        ),
        owner_session_id: owner_session_id.map(str::to_owned),
        action_session_id: owner_session_id.map(str::to_owned),
        owner_kind,
        internal_id,
        network_request_id: format!("NETWORK-{internal_id}"),
        network_request_handle: None,
        frame_id: "FRAME-1".to_owned(),
        document_url: test_url("page"),
        resource_type: SubresourceResourceType::Fetch,
        websocket_socket_id: None,
        request_stage_chain: None,
    }
}

fn pending_subresource_auth(
    internal_id: u64,
    owner_session_id: Option<&str>,
) -> PendingSubresourceFetchAuthRequest {
    pending_subresource_auth_with_owner_kind(
        internal_id,
        owner_session_id,
        PendingSubresourceFetchOwnerKind::Fetch,
    )
}

fn pending_subresource_auth_with_owner_kind(
    internal_id: u64,
    owner_session_id: Option<&str>,
    owner_kind: PendingSubresourceFetchOwnerKind,
) -> PendingSubresourceFetchAuthRequest {
    PendingSubresourceFetchAuthRequest {
        page_owner: test_page_owner(),
        owner_session_id: owner_session_id.map(str::to_owned),
        action_session_id: owner_session_id.map(str::to_owned),
        owner_kind,
        internal_id,
        network_request_id: format!("NETWORK-AUTH-{internal_id}"),
        network_request_handle: None,
        frame_id: "FRAME-1".to_owned(),
        document_url: test_url("page"),
        resource_type: SubresourceResourceType::Fetch,
        websocket_socket_id: None,
        url: test_url("auth"),
        method: "GET".to_owned(),
        request_headers: Vec::new().into(),
        request_body: None,
        request_cookie_report: None,
        challenge: FetchAuthChallenge {
            origin: "https://example.test".to_owned(),
            source: "Server".to_owned(),
            scheme: "basic".to_owned(),
            realm: "test".to_owned(),
        },
        intercept_response: false,
        auth_stage_chain: None,
    }
}

fn pending_subresource_response(
    internal_id: u64,
    owner_session_id: Option<&str>,
) -> PendingSubresourceFetchResponseRequest {
    pending_subresource_response_with_owner_kind(
        internal_id,
        owner_session_id,
        PendingSubresourceFetchOwnerKind::Fetch,
    )
}

fn pending_subresource_response_with_owner_kind(
    internal_id: u64,
    owner_session_id: Option<&str>,
    owner_kind: PendingSubresourceFetchOwnerKind,
) -> PendingSubresourceFetchResponseRequest {
    PendingSubresourceFetchResponseRequest {
        residence: crate::conn::PendingSubresourceFetchResidence::InstalledPage(test_page_owner()),
        owner_session_id: owner_session_id.map(str::to_owned),
        action_session_id: owner_session_id.map(str::to_owned),
        owner_kind,
        internal_id,
        network_request_id: format!("NETWORK-RESP-{internal_id}"),
        network_request_handle: None,
        frame_id: "FRAME-1".to_owned(),
        document_url: test_url("page"),
        resource_type: SubresourceResourceType::Fetch,
        websocket_socket_id: None,
        url: test_url("response"),
        method: "GET".to_owned(),
        request_headers: Vec::new().into(),
        request_body: None,
        request_cookie_report: None,
        response_status: 200,
        response_headers: Vec::new(),
        response_head_overridden: false,
        response_body_taken_as_stream: false,
        response_body: CapturedBody::from_bytes(Vec::new()),
        response_stage_chain: None,
    }
}

fn pending_fetch_auth_navigation(
    request_id: &str,
    owner_session_id: Option<&str>,
) -> PendingFetchAuthNavigation {
    PendingFetchAuthNavigation {
        owner_session_id: owner_session_id.map(str::to_owned),
        action_session_id: owner_session_id.map(str::to_owned),
        interception_session_id: owner_session_id.map(str::to_owned),
        owner_kind: PendingSubresourceFetchOwnerKind::Fetch,
        fetch_request_id: request_id.to_owned(),
        response_stage_request_id: request_id.to_owned(),
        document_navigation_token: None,
        navigation: NavigationDispatchState {
            web_mcp_invocation: None,
            navigation_initiator: None,
            initial_document_environment: None,
            auxiliary_document_response: None,
            redirect_chain: Vec::new(),
            redirect_headers: None,
            navigate_id: Some(1),
            owner: owner_session_id
                .map(crate::conn::CommandOwnerScope::for_session)
                .unwrap_or_else(|| {
                    crate::conn::CommandOwnerScope::for_route(
                        crate::conn::CdpSessionRoute::Browser,
                    )
                }),
            result_projection: NavigationResultProjection::Cdp(
                json!({"frameId": "FRAME-1", "loaderId": "LOADER-1"}),
            ),
            frame_id: "FRAME-1".to_owned(),
            session_id: owner_session_id.map(str::to_owned),
            request_id: Some(format!("NETWORK-{request_id}")),
            loader_id: "LOADER-1".to_owned(),
            request_announced: false,
            requested_url: test_url("auth-page"),
            request_method: "GET".to_owned(),
            request_body: None,
            request_body_bytes: None,
            request_headers: Vec::new().into(),
            request_load_policy: crate::conn::NavigationRequestLoadPolicy::DocumentInitiated,
            timestamp: 0.0,
            source_document_security: Default::default(),
        },
        request_cookie_report: None,
        auth_response: PendingFetchAuthNavigation::test_auth_response(test_url("auth-page")),
        challenge: FetchAuthChallenge {
            origin: "https://example.test".to_owned(),
            source: "Server".to_owned(),
            scheme: "basic".to_owned(),
            realm: "test".to_owned(),
        },
        intercept_response: false,
        response_stage_url_match_policy: ResponseStageUrlMatchPolicy::AlreadyMatched,
        auth_stage_chain: None,
    }
}

#[test]
fn disable_session_drain_preserves_other_session_subresource_pending_state() {
    let mut owner = TargetFetchOwner::default();
    owner.register_pending_subresource_fetch_request(
        "FETCH-A".to_owned(),
        pending_subresource_fetch(1, Some("SID-A")),
    );

    let mut pending_b = pending_subresource_fetch(2, Some("SID-B"));
    pending_b.request_stage_chain = Some(Box::new(PendingSubresourceFetchRequestStageChain {
        header_override: None,
        url: test_url("api"),
        method: "GET".to_owned(),
        headers: Vec::new().into(),
        body: None,
        request_cookie_report: None,
        remaining_sessions: vec![
            PendingSubresourceFetchRequestStage {
                session_id: Some("SID-A".to_owned()),
                owner_kind: PendingSubresourceFetchOwnerKind::Fetch,
                request_id: "FETCH-A-LATER".to_owned(),
                blocked_intercepts: Vec::new(),
            },
            PendingSubresourceFetchRequestStage {
                session_id: Some("SID-C".to_owned()),
                owner_kind: PendingSubresourceFetchOwnerKind::Fetch,
                request_id: "FETCH-C-LATER".to_owned(),
                blocked_intercepts: Vec::new(),
            },
        ],
    }));
    owner.register_pending_subresource_fetch_request("FETCH-B".to_owned(), pending_b);

    owner.register_pending_subresource_fetch_auth_request(
        "AUTH-A".to_owned(),
        pending_subresource_auth(10, Some("SID-A")),
    );
    owner.register_pending_subresource_fetch_auth_request(
        "AUTH-B".to_owned(),
        pending_subresource_auth(11, Some("SID-B")),
    );
    owner.register_pending_subresource_fetch_response_request(
        "RESP-A".to_owned(),
        pending_subresource_response(20, Some("SID-A")),
    );
    owner.register_pending_subresource_fetch_response_request(
        "RESP-B".to_owned(),
        pending_subresource_response(21, Some("SID-B")),
    );
    owner.register_in_flight_subresource_fetch_request_with_response_match_policy(
        Some("IN-FLIGHT-A".to_owned()),
        pending_subresource_fetch(30, Some("SID-A")),
        ResponseStageUrlMatchPolicy::MatchFinalUrl,
    );
    owner.register_in_flight_subresource_fetch_request_with_response_match_policy(
        Some("IN-FLIGHT-B".to_owned()),
        pending_subresource_fetch(31, Some("SID-B")),
        ResponseStageUrlMatchPolicy::MatchFinalUrl,
    );

    let (
        pending_navigations,
        pending_auth_navigations,
        pending_response_navigations,
        pending_fetches,
        pending_auths,
        pending_responses,
    ) = owner.drain_pending_requests_for_disable_session(Some("SID-A"));

    assert!(pending_navigations.is_empty());
    assert!(pending_auth_navigations.is_empty());
    assert!(pending_response_navigations.is_empty());
    assert_eq!(pending_fetches.len(), 1);
    assert_eq!(pending_fetches[0].0, "FETCH-A");
    assert_eq!(pending_auths.len(), 1);
    assert_eq!(pending_auths[0].0, "AUTH-A");
    assert_eq!(pending_responses.len(), 1);
    assert_eq!(pending_responses[0].0, "RESP-A");

    assert!(!owner.has_pending_fetch_request_id_for_test("FETCH-A"));
    assert!(!owner.has_pending_fetch_request_id_for_test("AUTH-A"));
    assert!(!owner.has_pending_fetch_request_id_for_test("RESP-A"));
    assert!(owner.has_pending_fetch_request_id_for_test("FETCH-B"));
    assert!(owner.has_pending_fetch_request_id_for_test("AUTH-B"));
    assert!(owner.has_pending_fetch_request_id_for_test("RESP-B"));

    assert_eq!(owner.in_flight_subresource_fetch_request_id(30), None);
    assert_eq!(
        owner.in_flight_subresource_fetch_request_id(31),
        Some("IN-FLIGHT-B")
    );
    let in_flight_a = owner
        .take_in_flight_subresource_fetch_request(30)
        .expect("disabled session in-flight entry should remain for renderer completion");
    assert_eq!(
        in_flight_a.response_stage_url_match_policy,
        ResponseStageUrlMatchPolicy::AlreadyMatched
    );

    let pending_b = owner
        .take_pending_subresource_fetch_request("FETCH-B", Some("SID-B"))
        .expect("other session request-stage pending should remain");
    let remaining_sessions = pending_b
        .request_stage_pause_state()
        .expect("other session request-stage chain should remain")
        .remaining_sessions
        .iter()
        .map(|stage| stage.session_id.as_deref())
        .collect::<Vec<_>>();
    assert_eq!(remaining_sessions, vec![Some("SID-C")]);
    assert!(
        owner
            .take_pending_subresource_fetch_auth_request("AUTH-B", Some("SID-B"))
            .is_some()
    );
    assert!(
        owner
            .take_pending_subresource_fetch_response_request("RESP-B", Some("SID-B"))
            .is_some()
    );
}

#[test]
fn disable_session_drain_prunes_navigation_auth_stage_chains() {
    let mut owner = TargetFetchOwner::default();
    let mut pending = pending_fetch_auth_navigation("AUTH-B", Some("SID-B"));
    pending.auth_stage_chain = Some(Box::new(PendingSubresourceFetchAuthStageChain {
        remaining_sessions: vec![
            PendingSubresourceFetchAuthStage {
                session_id: Some("SID-A".to_owned()),
                owner_kind: PendingSubresourceFetchOwnerKind::Fetch,
                request_id: "AUTH-A-LATER".to_owned(),
                blocked_intercepts: Vec::new(),
            },
            PendingSubresourceFetchAuthStage {
                session_id: Some("SID-C".to_owned()),
                owner_kind: PendingSubresourceFetchOwnerKind::Fetch,
                request_id: "AUTH-C-LATER".to_owned(),
                blocked_intercepts: Vec::new(),
            },
        ],
    }));
    owner.register_pending_fetch_auth_navigation("AUTH-B".to_owned(), pending);

    let (_, pending_auth_navigations, _, _, _, _) =
        owner.drain_pending_requests_for_disable_session(Some("SID-A"));

    assert!(
        pending_auth_navigations.is_empty(),
        "other-session active auth navigation should remain pending"
    );
    assert!(owner.has_pending_fetch_request_id_for_test("AUTH-B"));

    let pending = owner
        .take_pending_fetch_auth_navigation_for_action_session("AUTH-B", Some("SID-B"))
        .expect("other-session auth navigation should remain actionable");
    let remaining_sessions = pending
        .auth_stage_pause_state()
        .expect("remaining auth chain should stay attached")
        .remaining_sessions
        .iter()
        .map(|stage| stage.session_id.as_deref())
        .collect::<Vec<_>>();
    assert_eq!(remaining_sessions, vec![Some("SID-C")]);
}

#[test]
fn disable_session_drain_preserves_same_session_network_or_bidi_pending_state() {
    let mut owner = TargetFetchOwner::default();
    owner.register_pending_subresource_fetch_request(
        "FETCH-OWNED".to_owned(),
        pending_subresource_fetch(1, Some("SID-A")),
    );

    let mut network_owned_pending = pending_subresource_fetch_with_owner_kind(
        2,
        Some("SID-A"),
        PendingSubresourceFetchOwnerKind::NetworkOrBidi,
    );
    network_owned_pending.request_stage_chain =
        Some(Box::new(PendingSubresourceFetchRequestStageChain {
            header_override: None,
            url: test_url("api"),
            method: "GET".to_owned(),
            headers: Vec::new().into(),
            body: None,
            request_cookie_report: None,
            remaining_sessions: vec![
                PendingSubresourceFetchRequestStage {
                    session_id: Some("SID-A".to_owned()),
                    owner_kind: PendingSubresourceFetchOwnerKind::Fetch,
                    request_id: "FETCH-STAGE-SAME-SESSION".to_owned(),
                    blocked_intercepts: Vec::new(),
                },
                PendingSubresourceFetchRequestStage {
                    session_id: Some("SID-A".to_owned()),
                    owner_kind: PendingSubresourceFetchOwnerKind::NetworkOrBidi,
                    request_id: "NETWORK-STAGE-SAME-SESSION".to_owned(),
                    blocked_intercepts: Vec::new(),
                },
            ],
        }));
    owner.register_pending_subresource_fetch_request(
        "NETWORK-OWNED".to_owned(),
        network_owned_pending,
    );

    owner.register_pending_subresource_fetch_auth_request(
        "AUTH-FETCH".to_owned(),
        pending_subresource_auth(10, Some("SID-A")),
    );
    owner.register_pending_subresource_fetch_auth_request(
        "AUTH-NETWORK".to_owned(),
        pending_subresource_auth_with_owner_kind(
            11,
            Some("SID-A"),
            PendingSubresourceFetchOwnerKind::NetworkOrBidi,
        ),
    );
    owner.register_pending_subresource_fetch_response_request(
        "RESP-FETCH".to_owned(),
        pending_subresource_response(20, Some("SID-A")),
    );
    owner.register_pending_subresource_fetch_response_request(
        "RESP-NETWORK".to_owned(),
        pending_subresource_response_with_owner_kind(
            21,
            Some("SID-A"),
            PendingSubresourceFetchOwnerKind::NetworkOrBidi,
        ),
    );
    owner.register_in_flight_subresource_fetch_request_with_response_match_policy(
        Some("IN-FLIGHT-FETCH".to_owned()),
        pending_subresource_fetch(30, Some("SID-A")),
        ResponseStageUrlMatchPolicy::MatchFinalUrl,
    );
    owner.register_in_flight_subresource_fetch_request_with_response_match_policy(
        Some("IN-FLIGHT-NETWORK".to_owned()),
        pending_subresource_fetch_with_owner_kind(
            31,
            Some("SID-A"),
            PendingSubresourceFetchOwnerKind::NetworkOrBidi,
        ),
        ResponseStageUrlMatchPolicy::MatchFinalUrl,
    );

    let (_, _, _, pending_fetches, pending_auths, pending_responses) =
        owner.drain_pending_requests_for_disable_session(Some("SID-A"));

    assert_eq!(pending_fetches.len(), 1);
    assert_eq!(pending_fetches[0].0, "FETCH-OWNED");
    assert_eq!(pending_auths.len(), 1);
    assert_eq!(pending_auths[0].0, "AUTH-FETCH");
    assert_eq!(pending_responses.len(), 1);
    assert_eq!(pending_responses[0].0, "RESP-FETCH");

    assert!(!owner.has_pending_fetch_request_id_for_test("FETCH-OWNED"));
    assert!(!owner.has_pending_fetch_request_id_for_test("AUTH-FETCH"));
    assert!(!owner.has_pending_fetch_request_id_for_test("RESP-FETCH"));
    assert!(owner.has_pending_fetch_request_id_for_test("NETWORK-OWNED"));
    assert!(owner.has_pending_fetch_request_id_for_test("AUTH-NETWORK"));
    assert!(owner.has_pending_fetch_request_id_for_test("RESP-NETWORK"));

    assert_eq!(owner.in_flight_subresource_fetch_request_id(30), None);
    assert_eq!(
        owner.in_flight_subresource_fetch_request_id(31),
        Some("IN-FLIGHT-NETWORK")
    );

    let network_owned_pending = owner
        .take_pending_subresource_fetch_request("NETWORK-OWNED", Some("SID-A"))
        .expect("same-session Network/BiDi-owned pending should remain");
    let remaining_sessions = network_owned_pending
        .request_stage_pause_state()
        .expect("Network/BiDi-owned pending chain should remain")
        .remaining_sessions
        .iter()
        .map(|stage| (stage.session_id.as_deref(), stage.owner_kind))
        .collect::<Vec<_>>();
    assert_eq!(
        remaining_sessions,
        vec![(
            Some("SID-A"),
            PendingSubresourceFetchOwnerKind::NetworkOrBidi
        )]
    );
    assert!(
        owner
            .take_pending_subresource_fetch_auth_request("AUTH-NETWORK", Some("SID-A"))
            .is_some()
    );
    assert!(
        owner
            .take_pending_subresource_fetch_response_request("RESP-NETWORK", Some("SID-A"))
            .is_some()
    );
}