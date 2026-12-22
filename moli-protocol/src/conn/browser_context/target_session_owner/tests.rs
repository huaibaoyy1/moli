#[cfg(test)]
mod tests {
    use super::*;

    fn test_browser_identity(user_agent: &str) -> moli_browser_profile::BrowserIdentityProfile {
        moli_browser_profile::BrowserIdentityProfile::new(
            user_agent,
            moli_browser_profile::DEFAULT_ACCEPT_LANGUAGE,
        )
    }
    use crate::conn::{
        FetchInterceptionPattern, FetchRequestStage, PendingSubresourceFetchOwnerKind,
        PendingSubresourceFetchRequest, ServiceWorkerTargetState,
    };
    use crate::testing::TestContext;
    use moli_core::page::SubresourceResourceType;
    use url::Url;

    #[test]
    fn generated_session_id_skips_caller_supplied_live_session() {
        let mut conn = CdpConnection::default();
        let mut browser_context = BrowserContext::new("BID-session-id".to_owned());
        browser_context.set_active_target_id("TID-session-id");
        browser_context.attach_active_session("SID-1".to_owned());
        conn.install_browser_context_fixture_for_test(browser_context);

        assert_eq!(conn.gen_session_id(), "SID-2");
        assert_eq!(
            conn.target_owner_identity_for_session(Some("SID-1"))
                .and_then(|(_, target_id)| target_id),
            Some("TID-session-id".to_owned())
        );
    }

    fn pending_subresource_fetch(internal_id: u64) -> PendingSubresourceFetchRequest {
        PendingSubresourceFetchRequest {
            residence: crate::conn::PendingSubresourceFetchResidence::InstalledPage(
                crate::conn::TargetPageResidenceIdentity::new_for_test(
                    "BID-target-session-owner".to_owned(),
                    Some("TID-frame".to_owned()),
                    1,
                ),
            ),
            owner_session_id: None,
            action_session_id: None,
            owner_kind: PendingSubresourceFetchOwnerKind::Fetch,
            internal_id,
            network_request_id: format!("REQ-{internal_id}"),
            network_request_handle: None,
            frame_id: "TID-frame".to_owned(),
            document_url: Url::parse("https://example.test/page").unwrap(),
            resource_type: SubresourceResourceType::Fetch,
            websocket_socket_id: None,
            request_stage_chain: None,
        }
    }

    fn background_target_context() -> BrowserContext {
        let mut context = BrowserContext::new("BID-background".to_owned());
        context.insert_page_target_host(crate::conn::PageTargetHost::with_url(
            "TID-background".to_owned(),
            None,
            "about:blank".to_owned(),
        ));
        context
    }

    #[test]
    fn target_session_owner_mut_mutates_active_and_background_owner_state() {
        let mut active = BrowserContext::new_with_page_for_test("BID-active", "TID-active");
        {
            let mut owner = TargetSessionOwnerMut {
                browser_context: &mut active,
                target_id: "TID-active".to_owned(),
                command_session_id: None,
                session_key: DevToolsSessionKey::Primary,
            };
            owner.mutate_target_owner_state(|owner_state| {
                owner_state.target_crash_state.mark_crashed();
            });
        }
        assert!(
            active
                .active_page_target()
                .owner_state
                .target_crash_state
                .is_crashed()
        );

        let mut background = background_target_context();
        {
            let mut owner = TargetSessionOwnerMut {
                browser_context: &mut background,
                target_id: "TID-background".to_owned(),
                command_session_id: None,
                session_key: DevToolsSessionKey::Primary,
            };
            owner.mutate_target_owner_state(|owner_state| {
                owner_state.target_crash_state.mark_crashed();
            });
        }
        assert!(
            background
                .background_target("TID-background")
                .expect("background target must exist")
                .owner_state
                .target_crash_state
                .is_crashed()
        );
    }

    #[test]
    fn renderer_runtime_inspector_session_id_tracks_owner_session_kind() {
        let mut conn = CdpConnection::default();
        let mut browser_context = BrowserContext::new("BID-owner-key".to_owned());
        browser_context.set_active_target_id("TID-active".to_owned());
        browser_context.attach_active_session("SID-active-primary".to_owned());
        browser_context
            .active_page_target_mut()
            .runtime_slot
            .set_page_attachment_id_for_test(1);
        browser_context.insert_page_target_host(crate::conn::PageTargetHost::with_url(
            "TID-background".to_owned(),
            Some("SID-background-primary".to_owned()),
            "about:blank#background".to_owned(),
        ));
        browser_context
            .background_target_mut("TID-background")
            .expect("background target")
            .runtime_slot
            .set_page_attachment_id_for_test(2);
        assert!(
            browser_context
                .assign_attached_session_to_target("TID-active", "SID-active-attached".to_owned(),)
        );
        assert!(browser_context.assign_attached_session_to_target(
            "TID-background",
            "SID-background-attached".to_owned(),
        ));
        conn.install_browser_context_fixture_for_test(browser_context);

        assert_eq!(
            conn.target_renderer_runtime_inspector_session_id_for_session(None),
            None,
            "none-session active target commands use the default renderer inspector session"
        );
        assert_eq!(
            conn.target_renderer_runtime_inspector_session_id_for_session(Some(
                "SID-active-primary"
            )),
            None,
            "primary active-target session uses the target's default renderer inspector session"
        );
        assert_eq!(
            conn.target_renderer_runtime_inspector_session_id_for_session(Some(
                "SID-background-primary"
            )),
            None,
            "primary background-target session uses the target's default renderer inspector session"
        );
        assert_eq!(
            conn.target_renderer_runtime_inspector_session_id_for_session(Some(
                "SID-active-attached"
            )),
            Some("SID-active-attached".to_owned()),
            "attached active-target session owns a distinct renderer inspector session"
        );
        assert_eq!(
            conn.target_renderer_runtime_inspector_session_id_for_session(Some(
                "SID-background-attached"
            )),
            Some("SID-background-attached".to_owned()),
            "attached background-target session owns a distinct renderer inspector session"
        );

        let default_route = conn
            .target_page_protocol_attachment_identity_for_renderer_inspector_owner(
                &crate::conn::CommandOwnerScope::for_session("SID-active-attached"),
                None,
            )
            .expect("default inspector route should resolve through the target primary session");
        assert_eq!(default_route.session_id(), Some("SID-active-primary"));

        let attached_route = conn
            .target_page_protocol_attachment_identity_for_renderer_inspector_owner(
                &crate::conn::CommandOwnerScope::for_session("SID-active-primary"),
                Some("SID-active-attached"),
            )
            .expect("attached inspector route should retain its exact protocol attachment");
        assert_eq!(attached_route.session_id(), Some("SID-active-attached"));

        assert!(
            conn.target_page_protocol_attachment_identity_for_renderer_inspector_owner(
                &crate::conn::CommandOwnerScope::for_session("SID-active-primary"),
                Some("SID-background-attached"),
            )
            .is_none(),
            "a renderer batch must not borrow an inspector session attached to another target"
        );
    }

    #[test]
    fn target_session_owner_mut_mutates_active_and_background_fetch_state() {
        let mut active = BrowserContext::new_with_page_for_test("BID-active", "TID-active");
        {
            let mut owner = TargetSessionOwnerMut {
                browser_context: &mut active,
                target_id: "TID-active".to_owned(),
                command_session_id: None,
                session_key: DevToolsSessionKey::Primary,
            };
            assert!(owner.register_pending_subresource_fetch_request(
                "FETCH-active".to_owned(),
                pending_subresource_fetch(1),
            ));
        }
        assert!(
            active
                .active_page_target()
                .fetch_owner
                .has_pending_subresource_fetch_for_test("FETCH-active")
        );

        let mut background = background_target_context();
        {
            let mut owner = TargetSessionOwnerMut {
                browser_context: &mut background,
                target_id: "TID-background".to_owned(),
                command_session_id: None,
                session_key: DevToolsSessionKey::Primary,
            };
            assert!(owner.register_pending_subresource_fetch_request(
                "FETCH-background".to_owned(),
                pending_subresource_fetch(2),
            ));
        }
        assert!(
            background
                .background_target("TID-background")
                .expect("background target must exist")
                .fetch_owner
                .pending_state()
                .has_pending_subresource_fetch_for_test("FETCH-background")
        );
    }

    #[test]
    fn target_session_owner_mut_configures_and_resets_active_and_background_fetch_state() {
        let patterns = vec![FetchInterceptionPattern {
            url_pattern: "*".to_owned(),
            resource_type_filter: None,
            request_stage: FetchRequestStage::Request,
        }];

        let mut active = BrowserContext::new_with_page_for_test("BID-active", "TID-active");
        {
            let mut owner = TargetSessionOwnerMut {
                browser_context: &mut active,
                target_id: "TID-active".to_owned(),
                command_session_id: None,
                session_key: DevToolsSessionKey::Primary,
            };
            assert_eq!(
                owner.configure_fetch(Some("SID-active".to_owned()), true, patterns.clone()),
                (true, None)
            );
            assert!(owner.register_pending_subresource_fetch_request(
                "FETCH-active".to_owned(),
                pending_subresource_fetch(11),
            ));
            let (pending, subresource_config, page_update_required) =
                owner.reset_fetch_config_for_session_and_drain_pending_state(Some("SID-active"));
            assert_eq!(subresource_config, (false, None));
            assert!(page_update_required);
            assert_eq!(pending.3.len(), 1);
        }
        assert!(
            !active
                .active_page_target()
                .fetch_owner
                .config_snapshot()
                .is_enabled()
        );
        assert!(
            !active
                .active_page_target()
                .fetch_owner
                .has_pending_subresource_fetch_for_test("FETCH-active")
        );

        let mut background = background_target_context();
        {
            let mut owner = TargetSessionOwnerMut {
                browser_context: &mut background,
                target_id: "TID-background".to_owned(),
                command_session_id: None,
                session_key: DevToolsSessionKey::Primary,
            };
            assert_eq!(
                owner.configure_fetch(Some("SID-background".to_owned()), true, patterns),
                (true, None)
            );
            assert!(owner.register_pending_subresource_fetch_request(
                "FETCH-background".to_owned(),
                pending_subresource_fetch(22),
            ));
            let (pending, subresource_config, page_update_required) = owner
                .reset_fetch_config_for_session_and_drain_pending_state(Some("SID-background"));
            assert_eq!(subresource_config, (false, None));
            assert!(page_update_required);
            assert_eq!(pending.3.len(), 1);
        }
        assert!(
            background
                .background_target("TID-background")
                .filter(|target| target.has_non_default_session_state())
                .is_none_or(|state| !state.fetch_owner.is_enabled())
        );
        assert!(
            background
                .background_target("TID-background")
                .expect("background target must exist")
                .fetch_owner
                .pending_state()
                .is_empty()
        );
    }

    #[test]
    fn target_session_owner_mut_snapshots_active_and_background_navigation_history() {
        let mut active = BrowserContext::new_with_page_for_test("BID-active", "TID-active");
        active
            .active_page_target_mut()
            .owner_state
            .record_loaded_page_navigation_history((
                "https://active.example/".to_owned(),
                "active".to_owned(),
            ));
        {
            let mut owner = TargetSessionOwnerMut {
                browser_context: &mut active,
                target_id: "TID-active".to_owned(),
                command_session_id: None,
                session_key: DevToolsSessionKey::Primary,
            };
            let (current_index, entries) = owner
                .navigation_history_snapshot()
                .expect("active history should snapshot");
            assert_eq!(current_index, 0);
            assert_eq!(entries.len(), 1);
            assert_eq!(entries[0].url, "https://active.example/");
        }

        let mut background = background_target_context();
        background
            .background_target_mut("TID-background")
            .expect("background target must exist")
            .owner_state
            .record_loaded_page_navigation_history((
                "https://background.example/".to_owned(),
                "background".to_owned(),
            ));
        {
            let mut owner = TargetSessionOwnerMut {
                browser_context: &mut background,
                target_id: "TID-background".to_owned(),
                command_session_id: None,
                session_key: DevToolsSessionKey::Primary,
            };
            let (current_index, entries) = owner
                .navigation_history_snapshot()
                .expect("background history should snapshot");
            assert_eq!(current_index, 0);
            assert_eq!(entries.len(), 1);
            assert_eq!(entries[0].url, "https://background.example/");
        }
    }

    #[test]
    fn target_session_owner_mut_prepares_active_navigation_request_preflight() {
        let mut active = BrowserContext::new_with_page_for_test("BID-active", "FRAME-0");
        active
            .active_page_target_mut()
            .runtime_slot
            .enable_primary_network_events();
        active.record_captured_response_body(
            "REQ-old".to_owned(),
            "old body".to_owned(),
            vec![None],
        );
        assert!(active.has_captured_response_body_for_test("REQ-old"));

        let mut owner = TargetSessionOwnerMut {
            browser_context: &mut active,
            target_id: "FRAME-0".to_owned(),
            command_session_id: Some("SID-active".to_owned()),
            session_key: DevToolsSessionKey::Primary,
        };
        owner.configure_fetch(
            Some("SID-active".to_owned()),
            false,
            vec![FetchInterceptionPattern {
                url_pattern: "*".to_owned(),
                resource_type_filter: None,
                request_stage: FetchRequestStage::Response,
            }],
        );
        let mut network_request_id_allocator = ConnectionNetworkRequestIdAllocator::default();
        let preflight = owner
            .prepare_navigation_request(
                &Url::parse("https://nav.example/doc").unwrap(),
                Some("https://referrer.example/"),
                false,
                &test_browser_identity("Moli/Test-UA"),
                &mut network_request_id_allocator,
            )
            .expect("active preflight should prepare");

        assert_eq!(preflight.frame_id, "FRAME-0");
        assert_eq!(
            preflight.document_fetch_request_stage,
            Some(FetchRequestStage::Response)
        );
        assert_eq!(
            preflight.document_request_id.as_deref(),
            Some("LID-0000000001")
        );
        assert_eq!(
            preflight.fetch_navigation_request_id.as_deref(),
            Some("INT-1")
        );
        assert!(
            preflight
                .request_headers
                .contains(&("User-Agent".to_owned(), b"Moli/Test-UA".to_vec()))
        );
        assert!(!active.has_captured_response_body_for_test("REQ-old"));
    }

    #[test]
    fn target_session_owner_mut_observes_active_data_url_navigation_with_network_listener() {
        let mut active = BrowserContext::new_with_page_for_test("BID-active", "FRAME-0");
        active
            .active_page_target_mut()
            .runtime_slot
            .enable_primary_network_events();
        let mut owner = TargetSessionOwnerMut {
            browser_context: &mut active,
            target_id: "FRAME-0".to_owned(),
            command_session_id: None,
            session_key: DevToolsSessionKey::Primary,
        };
        let mut network_request_id_allocator = ConnectionNetworkRequestIdAllocator::default();
        let preflight = owner
            .prepare_navigation_request(
                &Url::parse("data:image/png;base64,AP9h").unwrap(),
                None,
                true,
                &test_browser_identity("Moli/Test-UA"),
                &mut network_request_id_allocator,
            )
            .expect("active data URL preflight should prepare");

        assert_eq!(preflight.frame_id, "FRAME-0");
        assert_eq!(preflight.document_fetch_request_stage, None);
        assert_eq!(
            preflight.document_request_id.as_deref(),
            Some("LID-0000000001")
        );
        assert_eq!(preflight.fetch_navigation_request_id, None);
        assert!(!preflight.document_auth_required);
        assert!(
            preflight
                .document_auth_required_blocked_intercepts
                .is_empty()
        );
    }

    #[test]
    fn target_session_owner_mut_prepares_background_navigation_request_preflight() {
        let mut background = BrowserContext::new_with_page_for_test("BID-background", "TID-active");
        background
            .active_page_target_mut()
            .network_policy
            .set_browser_identity_override(test_browser_identity("Active-Only-UA"));
        background.replace_default_browser_identity_override_for_test(test_browser_identity(
            "Browser-Context-Default-UA",
        ));
        background.insert_page_target_host(crate::conn::PageTargetHost::with_url(
            "TID-background".to_owned(),
            Some("SID-background".to_owned()),
            "about:blank".to_owned(),
        ));
        {
            let state = background
                .background_target_mut("TID-background")
                .expect("background target must exist");
            state.runtime_slot.enable_primary_network_events();
            state
                .network_policy
                .push_extra_header(("X-Owner".to_owned(), "background".to_owned()));
            state.fetch_owner.configure(
                Some("SID-background".to_owned()),
                false,
                vec![FetchInterceptionPattern {
                    url_pattern: "*".to_owned(),
                    resource_type_filter: None,
                    request_stage: FetchRequestStage::Response,
                }],
            );
        }
        background
            .background_target_mut("TID-background")
            .expect("background target should exist")
            .runtime_slot
            .record_captured_response_body(
                "REQ-old".to_owned(),
                "old body".to_owned(),
                vec![Some("SID-background".to_owned())],
            );
        assert!(
            background
                .background_target("TID-background")
                .expect("background target should exist")
                .runtime_slot()
                .has_captured_response_body("REQ-old")
        );

        let mut owner = TargetSessionOwnerMut {
            browser_context: &mut background,
            target_id: "TID-background".to_owned(),
            command_session_id: Some("SID-background".to_owned()),
            session_key: DevToolsSessionKey::Primary,
        };
        let mut network_request_id_allocator = ConnectionNetworkRequestIdAllocator::default();
        let preflight = owner
            .prepare_navigation_request(
                &Url::parse("https://nav.example/doc").unwrap(),
                Some("https://referrer.example/"),
                false,
                &test_browser_identity("Moli/Test-UA"),
                &mut network_request_id_allocator,
            )
            .expect("background preflight should prepare");

        assert_eq!(preflight.frame_id, "TID-background");
        assert_eq!(preflight.session_id.as_deref(), Some("SID-background"));
        assert_eq!(
            preflight.document_fetch_request_stage,
            Some(FetchRequestStage::Response)
        );
        assert_eq!(
            preflight.document_request_id.as_deref(),
            Some("LID-0000000001")
        );
        assert_eq!(
            preflight.fetch_navigation_request_id.as_deref(),
            Some("INT-1")
        );
        assert!(
            !background
                .background_target("TID-background")
                .expect("background target should exist")
                .runtime_slot()
                .has_captured_response_body("REQ-old")
        );
        assert!(
            preflight
                .request_headers
                .contains(&("X-Owner".to_owned(), b"background".to_vec()))
        );
        assert!(
            preflight
                .request_headers
                .iter()
                .all(|(name, _)| !name.eq_ignore_ascii_case("accept-language"))
        );
        assert!(preflight.request_headers.contains(&(
            "User-Agent".to_owned(),
            b"Browser-Context-Default-UA".to_vec()
        )));
        assert!(
            !preflight
                .request_headers
                .iter()
                .any(|(name, value)| name.eq_ignore_ascii_case("user-agent")
                    && value == b"Active-Only-UA")
        );
        assert!(
            preflight
                .request_headers
                .contains(&("Referer".to_owned(), b"https://referrer.example/".to_vec()))
        );
    }

    #[test]
    fn target_session_owner_mut_observes_background_data_url_navigation_with_network_listener() {
        let mut background = BrowserContext::new("BID-background".to_owned());
        background.insert_page_target_host(crate::conn::PageTargetHost::with_url(
            "TID-background".to_owned(),
            Some("SID-background".to_owned()),
            "about:blank".to_owned(),
        ));
        background
            .background_target_mut("TID-background")
            .expect("background target must exist")
            .runtime_slot
            .enable_primary_network_events();

        let mut owner = TargetSessionOwnerMut {
            browser_context: &mut background,
            target_id: "TID-background".to_owned(),
            command_session_id: None,
            session_key: DevToolsSessionKey::Primary,
        };
        let mut network_request_id_allocator = ConnectionNetworkRequestIdAllocator::default();
        let preflight = owner
            .prepare_navigation_request(
                &Url::parse("data:image/png;base64,AP9h").unwrap(),
                None,
                true,
                &test_browser_identity("Moli/Test-UA"),
                &mut network_request_id_allocator,
            )
            .expect("background data URL preflight should prepare");

        assert_eq!(preflight.frame_id, "TID-background");
        assert_eq!(preflight.session_id.as_deref(), Some("SID-background"));
        assert_eq!(preflight.document_fetch_request_stage, None);
        assert_eq!(
            preflight.document_request_id.as_deref(),
            Some("LID-0000000001")
        );
        assert_eq!(preflight.fetch_navigation_request_id, None);
        assert!(!preflight.document_auth_required);
        assert!(
            preflight
                .document_auth_required_blocked_intercepts
                .is_empty()
        );
    }

    #[test]
    fn target_session_owner_ref_snapshots_background_navigation_load_inputs() {
        let mut background = BrowserContext::new_with_page_for_test("BID-background", "TID-active");
        background.insert_page_target_host(crate::conn::PageTargetHost::with_url(
            "TID-background".to_owned(),
            Some("SID-background".to_owned()),
            "https://background.example/start".to_owned(),
        ));
        {
            let state = background
                .background_target_mut("TID-background")
                .expect("background target must exist");
            state.http_proxy_override = Some("http://proxy.example:8080".to_owned());
            state.http_no_proxy_override = Some("localhost,127.0.0.1".to_owned());
            state.tls_verify_host_override = Some(false);
            state.effective_emulation_state.script_execution_disabled = true;
            state
                .network_policy
                .set_user_agent_override("OwnerUA/1.0".to_owned());
            state.network_policy.set_network_offline(true);
            let network = &mut state.devtools_sessions.primary_mut().network_session_state;
            network.network_enabled = true;
            network.blocked_url_patterns = vec!["*.blocked.test".to_owned()];
            state
                .network_policy
                .push_extra_header(("X-Owner".to_owned(), "background".to_owned()));
            state.effective_emulation_state.emulated_media.media = Some("print".to_owned());
            state.fetch_owner.configure(
                Some("SID-background".to_owned()),
                false,
                vec![FetchInterceptionPattern {
                    url_pattern: "*".to_owned(),
                    resource_type_filter: None,
                    request_stage: FetchRequestStage::Request,
                }],
            );
        }
        background
            .background_target_mut("TID-background")
            .expect("background target must exist")
            .owner_state
            .document_start_scripts
            .push((
                "1".to_owned(),
                DocumentStartScript {
                    registry_key: None,
                    devtools_session: None,
                    source: "globalThis.fromBackgroundPreload = true;".to_owned(),
                    world_name: Some("utility".to_owned()),
                    has_bidi_channel_argument: false,
                    bidi_channel_handoffs: Vec::new(),
                    host_target: None,
                },
            ));
        background
            .background_target_mut("TID-background")
            .expect("background target must exist")
            .devtools_sessions[moli_page_types::DevToolsSessionKey::Primary]
            .upsert_runtime_binding_definition(
                "fromBackgroundBinding".to_owned(),
                Some("utility".to_owned()),
            );

        let owner = TargetSessionOwnerRef {
            browser_context: &background,
            target_id: "TID-background".to_owned(),
            session_key: DevToolsSessionKey::Primary,
        };
        let inputs = owner.navigation_load_inputs();

        assert_eq!(inputs.browser_context_id.as_deref(), Some("BID-background"));
        assert!(
            inputs
                .renderer_runtime
                .runtime()
                .shares_state_with(&background.renderer_runtime()),
            "background navigation must reuse the browser-context renderer runtime"
        );
        assert_eq!(
            inputs.navigation_initiator_url.as_ref().map(Url::as_str),
            Some("https://background.example/start")
        );
        assert!(
            inputs
                .document_start_scripts
                .iter()
                .any(|script| script.source == "globalThis.fromBackgroundPreload = true;")
        );
        assert_eq!(
            inputs.runtime_bindings,
            vec![RuntimeBindingDefinition {
                devtools_session: Some(moli_page_types::DevToolsSessionKey::Primary),
                name: "fromBackgroundBinding".to_owned(),
                execution_context_name: Some("utility".to_owned()),
            }]
        );
        assert!(
            inputs
                .extra_http_headers
                .contains(&("X-Owner".to_owned(), b"background".to_vec()))
        );
        assert!(
            inputs
                .extra_http_headers
                .iter()
                .all(|(name, _)| !name.eq_ignore_ascii_case("accept-language"))
        );
        assert_eq!(
            inputs
                .browser_identity_override
                .as_ref()
                .map(|identity| identity.user_agent()),
            Some("OwnerUA/1.0")
        );
        assert_eq!(
            inputs.http_proxy_override.as_deref(),
            Some("http://proxy.example:8080")
        );
        assert_eq!(
            inputs.http_no_proxy_override.as_deref(),
            Some("localhost,127.0.0.1")
        );
        assert_eq!(inputs.tls_verify_host_override, Some(false));
        assert!(inputs.script_execution_disabled);
        assert_eq!(inputs.emulated_media.media.as_deref(), Some("print"));
        assert!(inputs.network_offline);
        assert_eq!(inputs.blocked_url_patterns, vec!["*.blocked.test"]);
        assert_eq!(inputs.fetch_subresource_interception, (true, None));
    }

    #[test]
    fn target_session_owner_mut_prepares_background_navigation_commit_state() {
        let mut background = BrowserContext::new("BID-background".to_owned());
        background.insert_page_target_host(crate::conn::PageTargetHost::with_url(
            "TID-background".to_owned(),
            Some("SID-background".to_owned()),
            "about:blank".to_owned(),
        ));
        {
            let state = background
                .background_target_mut("TID-background")
                .expect("background target must exist");
            state.devtools_sessions[moli_page_types::DevToolsSessionKey::Primary]
                .page_session_state
                .page_lifecycle_events = true;
            state.devtools_sessions[moli_page_types::DevToolsSessionKey::Primary]
                .runtime_session_state
                .runtime_frontend_enabled = true;
            state.fetch_owner.configure(
                Some("SID-background".to_owned()),
                false,
                vec![FetchInterceptionPattern {
                    url_pattern: "*".to_owned(),
                    resource_type_filter: None,
                    request_stage: FetchRequestStage::Request,
                }],
            );
        }

        let commit_state = {
            let mut owner = TargetSessionOwnerMut {
                browser_context: &mut background,
                target_id: "TID-background".to_owned(),
                command_session_id: None,
                session_key: DevToolsSessionKey::Primary,
            };
            owner
                .prepare_loaded_navigation_commit()
                .expect("background navigation commit state should prepare")
        };

        assert_eq!(commit_state.browser_context_id, "BID-background");
        assert!(commit_state.runtime_frontend_enabled);
        assert_eq!(
            background
                .background_target("TID-background")
                .expect("background target")
                .target_url(),
            "about:blank",
            "preparing commit state should not mutate target identity"
        );
        let navigation_url = Url::parse("https://nav.example/path").unwrap();
        background
            .background_target_mut("TID-background")
            .expect("background target")
            .set_target_secure_context_type("InsecureScheme".to_owned());
        let main_document_commit = RendererMainDocumentCommit {
            frame_id: "TID-background".to_owned(),
            loader_id: "LOADER-nav".to_owned(),
            url: navigation_url.to_string(),
            unreachable_url: None,
            security_origin: "https://nav.example".to_owned(),
            secure_context_type: "Secure".to_owned(),
            document_referrer: None,
            timestamp: 0.0,
            navigation_response_timing: None,
            session_history_position: None,
            browsing_context_group: None,
        };
        {
            let mut owner = TargetSessionOwnerMut {
                browser_context: &mut background,
                target_id: "TID-background".to_owned(),
                command_session_id: None,
                session_key: DevToolsSessionKey::Primary,
            };
            owner
                .commit_loaded_navigation_target_identity(&main_document_commit, &navigation_url)
                .expect("background navigation identity should commit")
        };
        assert_eq!(
            background
                .background_target("TID-background")
                .expect("background target")
                .target_url(),
            "https://nav.example/path"
        );
        assert_eq!(
            background
                .background_target("TID-background")
                .expect("background target")
                .target_identity()
                .secure_context_type(),
            "Secure"
        );
        assert_eq!(commit_state.fetch_subresource_config, (true, None));
    }

    #[test]
    fn target_session_owner_mut_clears_background_navigation_history_update() {
        let mut background = BrowserContext::new("BID-background".to_owned());
        background.insert_page_target_host(crate::conn::PageTargetHost::with_url(
            "TID-background".to_owned(),
            Some("SID-background".to_owned()),
            "about:blank".to_owned(),
        ));
        {
            let owner_state = &mut background
                .background_target_mut("TID-background")
                .expect("background target must exist")
                .owner_state;
            owner_state.record_loaded_page_navigation_history((
                "https://old.example/".to_owned(),
                "old".to_owned(),
            ));
            owner_state.mark_next_navigation_history_replace_current();
        }
        {
            let mut owner = TargetSessionOwnerMut {
                browser_context: &mut background,
                target_id: "TID-background".to_owned(),
                command_session_id: None,
                session_key: DevToolsSessionKey::Primary,
            };
            owner
                .clear_pending_navigation_history_update()
                .expect("background history update should clear");
        }
        background
            .background_target_mut("TID-background")
            .expect("background target must exist")
            .owner_state
            .record_loaded_page_navigation_history((
                "https://new.example/".to_owned(),
                "new".to_owned(),
            ));
        let (_, entries) = background
            .background_target_mut("TID-background")
            .expect("background target must exist")
            .owner_state
            .navigation_history_snapshot(None);
        assert_eq!(
            entries
                .iter()
                .map(|entry| entry.url.as_str())
                .collect::<Vec<_>>(),
            vec!["https://old.example/", "https://new.example/"]
        );
    }

    #[tokio::test]
    async fn target_session_owner_mut_commits_loaded_page_to_background_owner() {
        let mut ctx = TestContext::new();
        let page = ctx
            .conn
            .load_page_via_runtime_async("data:text/html,<title>background commit</title>")
            .await
            .expect("page should load");
        let page_url = page.final_url().clone();
        let mut background = BrowserContext::new("BID-background".to_owned());
        background.insert_page_target_host(crate::conn::PageTargetHost::with_url(
            "TID-background".to_owned(),
            Some("SID-background".to_owned()),
            "about:blank".to_owned(),
        ));
        let initial_attachment_id = background
            .background_target("TID-background")
            .expect("background target")
            .page_attachment_id();

        {
            let mut owner = TargetSessionOwnerMut {
                browser_context: &mut background,
                target_id: "TID-background".to_owned(),
                command_session_id: None,
                session_key: DevToolsSessionKey::Primary,
            };
            owner
                .commit_loaded_navigation_page_async(
                    page,
                    LoadedNavigationRendererAttachmentCommit::Prepare(None),
                    &page_url,
                )
                .await
                .expect("background page owner should exist")
                .expect("background page Inspector binding should activate");
        }

        let target = background
            .background_target("TID-background")
            .expect("background target");
        assert!(target.has_loaded_page());
        assert!(
            target.page_attachment_id().is_some()
                && target.page_attachment_id() != initial_attachment_id
        );
        let (_, entries) = background
            .background_target_mut("TID-background")
            .expect("background target must exist")
            .owner_state
            .navigation_history_snapshot(None);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].title, "background commit");
    }

    #[test]
    fn target_page_residence_identity_rejects_context_target_and_attachment_collisions() {
        let mut conn = CdpConnection::default();
        let mut browser_context = BrowserContext::new("BID-page-residence".to_owned());
        browser_context.set_active_target_id("TID-page-residence");
        browser_context.attach_active_session("SID-page-residence");
        conn.install_browser_context_fixture_for_test(browser_context);
        conn.runtime_session_owner_slot_mut(Some("SID-page-residence"))
            .expect("active target runtime slot")
            .set_page_attachment_id_for_test(41);

        let current = conn
            .target_page_residence_identity_for_session(Some("SID-page-residence"))
            .expect("active target should expose its Page residence identity");
        assert!(conn.target_page_residence_identity_is_current(&current));

        for stale in [
            TargetPageResidenceIdentity::new(
                "BID-other".to_owned(),
                Some("TID-page-residence".to_owned()),
                current.page_attachment_id(),
            ),
            TargetPageResidenceIdentity::new(
                "BID-page-residence".to_owned(),
                Some("TID-other".to_owned()),
                current.page_attachment_id(),
            ),
            TargetPageResidenceIdentity::new(
                "BID-page-residence".to_owned(),
                Some("TID-page-residence".to_owned()),
                crate::conn::TargetPageAttachmentId::allocate(),
            ),
        ] {
            assert!(
                !conn.target_page_residence_identity_is_current(&stale),
                "every Page residence identity component must participate in authorization"
            );
        }
    }

    #[test]
    fn target_without_page_has_only_a_pending_page_residence() {
        let mut conn = CdpConnection::default();
        let mut browser_context = BrowserContext::new("BID-pending-residence".to_owned());
        browser_context.set_active_target_id("TID-pending-residence");
        browser_context.attach_active_session("SID-pending-residence".to_owned());
        conn.install_browser_context_fixture_for_test(browser_context);

        assert_eq!(
            conn.target_page_residence_identity_for_session(Some("SID-pending-residence")),
            None,
            "an empty target slot must not manufacture a current Page identity"
        );

        conn.runtime_session_owner_slot_mut(Some("SID-pending-residence"))
            .expect("active target runtime slot")
            .start_document_navigation(
                "TID-pending-residence".to_owned(),
                "LOADER-pending-residence".to_owned(),
            );

        assert_eq!(
            conn.target_page_residence_identity_for_session(Some("SID-pending-residence")),
            None,
            "a reservation must not masquerade as the current Page"
        );
        assert!(
            conn.pending_target_page_residence_identity_for_owner(
                &crate::conn::CommandOwnerScope::for_session("SID-pending-residence"),
            )
            .is_some(),
            "the future Page attachment should remain explicitly addressable"
        );
    }

    #[test]
    fn implicit_active_route_freezes_the_concrete_target_in_page_residence() {
        let mut conn = CdpConnection::default();
        let mut browser_context = BrowserContext::new("BID-implicit-page-residence".to_owned());
        browser_context.set_active_target_id("TID-original");
        conn.install_browser_context_fixture_for_test(browser_context);
        conn.runtime_session_owner_slot_mut(None)
            .expect("implicit active runtime slot")
            .set_page_attachment_id_for_test(1);

        let original = conn
            .target_page_residence_identity_for_session(None)
            .expect("implicit active route should expose its Page residence");
        assert_eq!(original.target_id(), Some("TID-original"));

        conn.browser_context
            .as_mut()
            .expect("browser context")
            .set_active_target_id("TID-replacement");
        assert!(
            conn.target_page_residence_identity_is_current(&original),
            "changing visibility must not retire the original stable Page residence"
        );
        assert_ne!(
            conn.target_page_residence_identity_for_session(None),
            Some(original),
            "a fresh implicit lookup must follow the new active target without mutating the old identity"
        );
    }

    #[test]
    fn connection_target_owner_reference_reads_and_mutates_active_and_background_state() {
        let mut conn = CdpConnection::default();
        let mut browser_context = BrowserContext::new("BID-1".to_owned());
        browser_context.set_active_target_id("TID-active".to_owned());
        browser_context.attach_active_session("SID-active".to_owned());
        browser_context.insert_page_target_host(crate::conn::PageTargetHost::with_url(
            "TID-background".to_owned(),
            Some("SID-background".to_owned()),
            "about:blank".to_owned(),
        ));
        browser_context.active_page_target_mut().devtools_sessions
            [moli_page_types::DevToolsSessionKey::Primary]
            .runtime_session_state
            .runtime_frontend_enabled = true;
        browser_context
            .background_target_mut("TID-background")
            .expect("background target must exist")
            .devtools_sessions[moli_page_types::DevToolsSessionKey::Primary]
            .runtime_session_state
            .inspector_enabled = true;
        conn.install_browser_context_fixture_for_test(browser_context);

        conn.with_target_owner_state_for_session_mut(Some("SID-active"), |owner_state| {
            owner_state.target_crash_state.mark_crashed();
        })
        .expect("active target owner state should be mutable");
        conn.with_target_devtools_session_state_for_session_mut(Some("SID-background"), |state| {
            state.register_runtime_remote_object_ids(["background-object".to_owned()]);
        })
        .expect("background DevTools session state should be mutable");

        let active_runtime_state = conn
            .target_runtime_session_state_for_session(Some("SID-active"))
            .expect("active runtime state should be readable");
        assert!(active_runtime_state.runtime_frontend_enabled);
        let background_runtime_state = conn
            .target_runtime_session_state_for_session(Some("SID-background"))
            .expect("background runtime state should be readable");
        assert!(background_runtime_state.inspector_enabled);
        assert!(
            conn.target_owner_state_for_session(Some("SID-active"))
                .expect("active owner state should be readable")
                .target_crash_state
                .is_crashed()
        );
        assert!(
            conn.target_devtools_session_state_for_session(Some("SID-background"))
                .expect("background DevTools session state should be readable")
                .has_runtime_remote_object_id("background-object")
        );
        assert!(
            conn.with_target_owner_state_for_session_mut(Some("SID-missing"), |_| ())
                .is_none()
        );
    }

    #[test]
    fn subscribed_page_event_sessions_require_page_domain_enable_per_session() {
        let mut conn = CdpConnection::default();
        let mut browser_context = BrowserContext::new("BID-page-events".to_owned());
        browser_context.set_active_target_id("TID-page-events".to_owned());
        browser_context.attach_active_session("SID-primary".to_owned());
        assert!(
            browser_context.assign_attached_session_to_target(
                "TID-page-events",
                "SID-page-enabled".to_owned(),
            )
        );
        assert!(
            browser_context.assign_attached_session_to_target(
                "TID-page-events",
                "SID-lifecycle-only".to_owned(),
            )
        );
        conn.install_browser_context_fixture_for_test(browser_context);

        for session_id in ["SID-primary", "SID-lifecycle-only"] {
            conn.with_target_devtools_session_state_for_session_mut(Some(session_id), |state| {
                state.page_session_state.page_lifecycle_events = true
            })
            .expect("target session should be mutable");
        }
        assert!(
            conn.subscribed_page_event_session_ids_for_session_owner(Some("SID-primary"))
                .is_empty(),
            "Page.setLifecycleEventsEnabled must not subscribe a session to Page events"
        );

        conn.with_target_devtools_session_state_for_session_mut(
            Some("SID-page-enabled"),
            |state| state.page_session_state.page_domain_enabled = true,
        )
        .expect("Page-enabled attached session should be mutable");
        assert_eq!(
            conn.subscribed_page_event_session_ids_for_session_owner(Some("SID-primary")),
            vec![Some("SID-page-enabled".to_owned())]
        );

        conn.with_target_devtools_session_state_for_session_mut(Some("SID-primary"), |state| {
            state.page_session_state.page_domain_enabled = true
        })
        .expect("primary session should be mutable");
        assert_eq!(
            conn.subscribed_page_event_session_ids_for_session_owner(Some("SID-page-enabled")),
            vec![
                Some("SID-primary".to_owned()),
                Some("SID-page-enabled".to_owned()),
            ],
            "Page events should fan out only to Page-enabled sessions on the same target"
        );
    }

    #[test]
    fn runtime_event_attachments_include_every_enabled_session_on_the_exact_page() {
        let mut conn = CdpConnection::default();
        let mut browser_context = BrowserContext::new("BID-runtime-events".to_owned());
        browser_context.set_active_target_id("TID-runtime-events".to_owned());
        browser_context.attach_active_session("SID-runtime-a".to_owned());
        assert!(
            browser_context.assign_attached_session_to_target(
                "TID-runtime-events",
                "SID-runtime-b".to_owned(),
            )
        );
        assert!(browser_context.assign_attached_session_to_target(
            "TID-runtime-events",
            "SID-runtime-disabled".to_owned(),
        ));
        browser_context
            .active_page_target_mut()
            .runtime_slot
            .set_page_attachment_id_for_test(41);
        conn.install_browser_context_fixture_for_test(browser_context);

        conn.with_target_devtools_session_state_for_session_mut(Some("SID-runtime-b"), |state| {
            state.runtime_session_state.runtime_frontend_enabled = true
        })
        .expect("Runtime-enabled attached session should be mutable");
        assert_eq!(
            conn.runtime_event_protocol_attachments_for_owner(
                &crate::conn::CommandOwnerScope::for_session("SID-runtime-a")
            )
            .expect("the current Page should expose its Runtime audience")
            .into_iter()
            .map(|attachment| attachment.session_id().map(str::to_owned))
            .collect::<Vec<_>>(),
            vec![Some("SID-runtime-b".to_owned())],
            "a disabled primary must not hide the enabled peer attachment"
        );

        conn.with_target_devtools_session_state_for_session_mut(Some("SID-runtime-a"), |state| {
            state.runtime_session_state.runtime_frontend_enabled = true
        })
        .expect("Runtime-enabled primary session should be mutable");
        assert_eq!(
            conn.runtime_event_protocol_attachments_for_owner(
                &crate::conn::CommandOwnerScope::for_session("SID-runtime-b")
            )
            .expect("the current Page should expose its Runtime audience")
            .into_iter()
            .map(|attachment| attachment.session_id().map(str::to_owned))
            .collect::<Vec<_>>(),
            vec![
                Some("SID-runtime-a".to_owned()),
                Some("SID-runtime-b".to_owned()),
            ],
            "one target-owned Runtime fact must freeze every enabled attachment"
        );
    }

    #[test]
    fn runtime_context_identity_includes_service_worker_without_page_owner_identity() {
        let mut conn = CdpConnection::default();
        let mut browser_context = BrowserContext::new("BID-worker-context".to_owned());
        browser_context.insert_service_worker_target(ServiceWorkerTargetState::new(
            41,
            29,
            "TID-service-worker".to_owned(),
            "https://example.test/service-worker.js".to_owned(),
            "https://example.test/".to_owned(),
            RendererServiceWorkerVersionStatus::Activated,
            None,
        ));
        assert!(browser_context.assign_session_to_service_worker_target(
            "TID-service-worker",
            "SID-service-worker".to_owned(),
        ));
        conn.install_browser_context_fixture_for_test(browser_context);

        assert_eq!(
            conn.session_route(Some("SID-service-worker")),
            Some(CdpSessionRoute::ServiceWorkerTarget {
                browser_context_id: "BID-worker-context".to_owned(),
                target_id: "TID-service-worker".to_owned(),
            })
        );
        assert_eq!(
            conn.target_owner_identity_for_session(Some("SID-service-worker")),
            None,
            "Service Worker target sessions must not satisfy page/background target owner checks"
        );
        assert_eq!(
            conn.runtime_context_owner_identity_for_session(Some("SID-service-worker")),
            Some((
                "BID-worker-context".to_owned(),
                Some("TID-service-worker".to_owned())
            )),
            "Runtime context events still need the worker target id for realm qualification"
        );
        assert_eq!(
            conn.worker_target_id_for_session(Some("SID-service-worker")),
            Some("TID-service-worker".to_owned())
        );
    }

    #[test]
    fn connection_runtime_slot_reference_reads_and_mutates_active_background_and_attached_slots() {
        let mut conn = CdpConnection::default();
        let mut active = BrowserContext::new_with_page_for_test("BID-active", "TID-active");
        active.set_active_target_id("TID-active".to_owned());
        active.set_target_url("https://active.example/".to_owned());
        active.attach_active_session("SID-active".to_owned());
        active.insert_page_target_host(crate::conn::PageTargetHost::with_url(
            "TID-background".to_owned(),
            Some("SID-background".to_owned()),
            "https://background.example/".to_owned(),
        ));
        active
            .background_target_mut("TID-background")
            .expect("background target must exist")
            .devtools_sessions[moli_page_types::DevToolsSessionKey::Primary]
            .page_session_state
            .log_enabled = true;
        assert!(active.assign_attached_session_to_target(
            "TID-background",
            "SID-attached-background".to_owned()
        ));

        let mut inactive = BrowserContext::new("BID-inactive".to_owned());
        inactive.set_active_target_id("TID-inactive".to_owned());
        inactive.set_target_url("https://inactive.example/".to_owned());
        inactive
            .active_page_target_mut()
            .devtools_sessions
            .ensure_attached("SID-attached-inactive")
            .console_output_session_state
            .console_enabled = true;
        assert!(
            inactive.assign_attached_session_to_target(
                "TID-inactive",
                "SID-attached-inactive".to_owned()
            )
        );

        conn.install_browser_context_fixture_for_test(active);
        conn.push_inactive_browser_context_fixture_for_test(inactive);

        conn.runtime_session_owner_slot_mut(Some("SID-active"))
            .expect("active runtime slot should be mutable")
            .set_page_attachment_id_for_test(11);
        conn.runtime_session_owner_slot_mut(Some("SID-background"))
            .expect("background runtime slot should be mutable")
            .set_page_attachment_id_for_test(22);
        conn.runtime_session_owner_slot_mut(Some("SID-attached-inactive"))
            .expect("inactive attached runtime slot should be mutable")
            .set_page_attachment_id_for_test(33);

        assert_eq!(
            conn.runtime_session_owner_slot(Some("SID-active"))
                .expect("active runtime slot should be readable")
                .page_attachment_id()
                .map(crate::conn::TargetPageAttachmentId::get),
            Some(11)
        );
        assert_eq!(
            conn.runtime_session_owner_slot(Some("SID-background"))
                .expect("background runtime slot should be readable")
                .page_attachment_id()
                .map(crate::conn::TargetPageAttachmentId::get),
            Some(22)
        );
        assert_eq!(
            conn.runtime_session_owner_slot(Some("SID-attached-background"))
                .expect("background attached runtime slot should be readable")
                .page_attachment_id()
                .map(crate::conn::TargetPageAttachmentId::get),
            Some(22)
        );
        assert_eq!(
            conn.runtime_session_owner_slot(Some("SID-attached-inactive"))
                .expect("inactive attached runtime slot should be readable")
                .page_attachment_id()
                .map(crate::conn::TargetPageAttachmentId::get),
            Some(33)
        );
        assert_eq!(
            conn.runtime_session_owner_primary_session_id(Some("SID-active"))
                .as_deref(),
            Some("SID-active")
        );
        assert_eq!(
            conn.runtime_session_owner_primary_session_id(Some("SID-background"))
                .as_deref(),
            Some("SID-background")
        );
        assert_eq!(
            conn.runtime_session_owner_primary_session_id(Some("SID-attached-background"))
                .as_deref(),
            Some("SID-background")
        );
        assert_eq!(
            conn.runtime_session_owner_target_url(Some("SID-background"))
                .as_deref(),
            Some("https://background.example/")
        );
        assert_eq!(
            conn.runtime_session_owner_target_url(Some("SID-attached-inactive"))
                .as_deref(),
            Some("https://inactive.example/")
        );
        assert_eq!(
            conn.target_owner_identity_for_session(Some("SID-attached-background")),
            Some(("BID-active".to_owned(), Some("TID-background".to_owned())))
        );
        assert_eq!(
            conn.target_owner_identity_for_session(Some("SID-attached-inactive")),
            Some(("BID-inactive".to_owned(), Some("TID-inactive".to_owned())))
        );
        assert!(
            conn.target_page_session_state_for_session(Some("SID-background"))
                .expect("background page session state should be readable")
                .log_enabled
        );
        assert!(
            conn.target_devtools_session_state_for_session(Some("SID-attached-inactive"))
                .expect("inactive attached DevTools session state should be readable")
                .console_output_session_state
                .console_enabled
        );
        assert!(
            conn.runtime_session_owner_slot(Some("SID-missing"))
                .is_err()
        );
    }

    #[test]
    fn background_dialog_scope_survives_default_session_state_folding() {
        let mut conn = CdpConnection::default();
        let mut browser_context = BrowserContext::new("BID-dialog-scope".to_owned());
        browser_context.set_active_target_id("TID-active".to_owned());
        browser_context.insert_page_target_host(crate::conn::PageTargetHost::with_url(
            "TID-background-dialog".to_owned(),
            Some("SID-background-dialog".to_owned()),
            "https://background.example/dialog".to_owned(),
        ));
        assert!(
            browser_context
                .background_target("TID-background-dialog")
                .filter(|target| target.has_non_default_session_state())
                .is_none(),
            "a background target with default protocol settings should not allocate background overrides"
        );
        conn.install_browser_context_fixture_for_test(browser_context);

        let observer = conn
            .runtime_session_owner_slot(Some("SID-background-dialog"))
            .expect("background target should own a stable runtime slot")
            .javascript_dialog_scope_observer();
        conn.with_target_devtools_session_state_for_session_mut(
            Some("SID-background-dialog"),
            |state| state.page_session_state.javascript_dialog_state.clear(),
        )
        .expect("background session state mutation should be available");

        let browser_context = conn.browser_context.as_ref().expect("browser context");
        assert!(
            browser_context
                .background_target("TID-background-dialog")
                .filter(|target| target.has_non_default_session_state())
                .is_none(),
            "clearing an empty dialog list should fold the temporary session state"
        );
        assert!(
            conn.runtime_session_owner_slot(Some("SID-background-dialog"))
                .expect("background runtime slot")
                .observes_javascript_dialog_scope(&observer),
            "folding protocol settings must not retire Page-owned prepared output"
        );

        conn.runtime_session_owner_slot_mut(Some("SID-background-dialog"))
            .expect("background runtime slot")
            .retire_javascript_dialog_scope();
        assert!(
            !conn
                .runtime_session_owner_slot(Some("SID-background-dialog"))
                .expect("background runtime slot")
                .observes_javascript_dialog_scope(&observer)
        );
    }
}
