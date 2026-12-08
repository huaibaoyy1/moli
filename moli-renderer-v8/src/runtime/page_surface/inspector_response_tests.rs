#[cfg(test)]
mod renderer_runtime_inspector_response_channel_tests {
    use super::*;
    use crate::page_task_queue::{RendererOwnerWake, RendererOwnerWakeSender};
    use crate::runtime::protocol_output::{
        RendererOutputTransportTestLimits, renderer_output_transport_channel_with_test_limits,
    };
    use tokio::sync::oneshot::error::TryRecvError;

    fn output(call_id: i32) -> RendererRuntimeCommandOutput {
        RendererRuntimeCommandOutput::from_inspector_message(
            RendererRuntimeInspectorMessage::protocol(json!({
                "id": call_id,
                "result": {},
            })),
        )
    }

    fn output_with_by_value_payload(
        call_id: i32,
        payload_bytes: usize,
    ) -> RendererRuntimeCommandOutput {
        RendererRuntimeCommandOutput::from_inspector_message(
            RendererRuntimeInspectorMessage::protocol(json!({
                "id": call_id,
                "result": {
                    "result": {
                        "type": "string",
                        "value": "x".repeat(payload_bytes),
                    }
                },
            })),
        )
    }

    fn observation_publication(
        stream: RendererOutputStreamIdentity,
        sequence: u64,
    ) -> RendererOutputTransportMessage {
        let record = RendererOutputRecord::new_for_test(RendererOutputItem::Observation(
            RendererProtocolObservation::RuntimeLifecycleError {
                text: String::new(),
                execution_context_id: None,
            },
        ));
        RendererOutputPublication::new_for_test(
            RendererOutputCursor::new_for_test(stream, sequence),
            vec![record],
        )
        .into()
    }

    #[tokio::test]
    async fn rotating_response_lease_rejects_old_sender_and_completes_new_sender_once() {
        let (channel, rx) = RendererRuntimeInspectorResponseChannel::new();
        let old_attachment = RendererAgentAttachmentId::allocate();
        let new_attachment = RendererAgentAttachmentId::allocate();
        let old_sender = channel.activate_sender(1, Some(old_attachment));
        let new_sender = channel.activate_sender(2, Some(new_attachment));

        let stale = old_sender
            .send_output(output(1))
            .expect_err("old response lease must be stale after rotation");
        assert_eq!(stale.call_id, 1);
        new_sender
            .send_output(output(2))
            .expect("current response lease should complete");

        let completion = rx.await.expect("frontend receiver should complete once");
        assert_eq!(completion.call_id, 2);
        assert_eq!(
            completion.output.renderer_agent_attachment_id(),
            Some(new_attachment)
        );
    }

    #[tokio::test]
    async fn dropping_last_active_sender_closes_frontend_receiver() {
        let (channel, rx) = RendererRuntimeInspectorResponseChannel::new();
        drop(channel.activate_sender(1, None));

        assert!(rx.await.is_err());
        assert!(channel.try_activate_sender(2, None).is_none());
    }

    #[tokio::test]
    async fn cancel_closes_frontend_receiver_and_invalidates_active_sender() {
        let (channel, rx) = RendererRuntimeInspectorResponseChannel::new();
        let sender = channel.activate_sender(1, None);

        channel.cancel();

        assert!(sender.send_output(output(1)).is_err());
        assert!(rx.await.is_err());
    }

    #[tokio::test]
    async fn revoking_session_lease_leaves_terminal_settlement_to_protocol_owner() {
        let attachment = RendererAgentAttachmentId::allocate();
        let (channel, receiver) = RendererRuntimeInspectorResponseChannel::new_for_delivery(
            moli_page_types::RendererInspectorResponseDelivery::SessionSink,
        );
        assert!(receiver.is_none());
        let sender = channel.activate_sender(1, Some(attachment));
        let mut settlement_rx = sender
            .take_session_response_settlement_receiver()
            .expect("the frontend call should retain a settlement waiter");

        assert!(channel.try_revoke_active_lease());
        assert!(
            !channel.try_revoke_active_lease(),
            "one attachment replacement must revoke the lease only once"
        );
        assert!(sender.send_output(output(1)).is_err());
        assert!(
            matches!(settlement_rx.try_recv(), Err(TryRecvError::Empty)),
            "lease revocation must not settle the frontend call before its protocol error",
        );

        channel.cancel();
        assert!(settlement_rx.await.is_err());
    }

    #[tokio::test]
    async fn completed_response_lease_cannot_be_rotated() {
        let (channel, rx) = RendererRuntimeInspectorResponseChannel::new();
        channel
            .activate_sender(1, None)
            .send_output(output(1))
            .expect("active response lease should complete");

        assert!(
            !channel.try_revoke_active_lease(),
            "attachment replacement must not revoke a response that already won"
        );
        assert!(channel.try_activate_sender(2, None).is_none());
        assert_eq!(rx.await.unwrap().call_id, 1);
    }

    #[tokio::test]
    async fn direct_response_has_no_implicit_process_global_predecessor() {
        let (channel, rx) = RendererRuntimeInspectorResponseChannel::new();

        channel
            .activate_sender(1, None)
            .send_output(output(1))
            .expect("active response lease should complete");

        assert_eq!(
            rx.await
                .expect("frontend receiver should complete")
                .renderer_output_predecessor(),
            None,
            "a response outside a Page owner turn must not infer a predecessor from unrelated process-global traffic"
        );
    }

    #[tokio::test]
    async fn response_preserves_only_the_exact_owner_supplied_cursor() {
        let stream =
            RendererOutputStreamIdentity::new_page_for_protocol_test(PageId::new_for_testing(1));
        let expected_predecessor =
            RendererOutputFence::new_for_test(RendererOutputCursor::new_for_test(stream, 7));
        let (channel, rx) = RendererRuntimeInspectorResponseChannel::new();
        let sender = channel.activate_sender(1, None);
        let RendererRuntimeInspectorResponseSender {
            call_id,
            attachment_id,
            destination,
            publication_boundary: _,
        } = sender;
        let mut output = output(1);
        if let Some(attachment_id) = attachment_id {
            output.bind_renderer_agent_attachment(attachment_id);
        }

        RendererRuntimeInspectorResponsePublication {
            call_id,
            output,
            destination,
        }
        .commit(Some(expected_predecessor.clone()))
        .expect("active response lease should complete");

        assert_eq!(
            rx.await
                .expect("frontend receiver should complete")
                .renderer_output_predecessor(),
            Some(expected_predecessor),
            "a response must retain its exact Page-stream predecessor"
        );
    }

    #[tokio::test]
    async fn late_response_waits_for_page_owner_publication() {
        let page_id = PageId::new_for_testing(1);
        let token = RendererPageToken::new_for_testing(page_id);
        let (owner_wake_tx, mut owner_wake_rx) = tokio::sync::mpsc::unbounded_channel();
        let owner_wake = RendererOwnerWakeSender::new(owner_wake_tx, token);
        let (channel, mut response_rx) = RendererRuntimeInspectorResponseChannel::new();

        channel
            .activate_sender(1, None)
            .defer_publication_to_page_owner(owner_wake)
            .send_output(output(1))
            .expect("the Page owner should accept the concrete late response");
        assert_eq!(
            response_rx.try_recv(),
            Err(TryRecvError::Empty),
            "a late response must not publish before the Page owner boundary"
        );
        let response_publication = match owner_wake_rx
            .recv()
            .await
            .expect("owner should receive the concrete response residence")
        {
            RendererOwnerWake::RuntimeInspectorResponsePublication {
                token: actual,
                publication,
            } => {
                assert_eq!(actual, token);
                publication
            }
            other => panic!("expected a Runtime response publication, got {other:?}"),
        };

        let stream = RendererOutputStreamIdentity::new_page_for_protocol_test(page_id);
        let predecessor =
            RendererOutputFence::new_for_test(RendererOutputCursor::new_for_test(stream, 3));

        response_publication
            .commit(Some(predecessor.clone()))
            .expect("frontend response receiver should remain live");
        let completion = response_rx
            .await
            .expect("owner-committed response should complete");
        assert!(
            completion.renderer_output_predecessor() == Some(predecessor),
            "the response must carry the exact output cursor supplied at the Page owner boundary"
        );
    }

    #[tokio::test]
    async fn session_output_changes_the_sink_without_bypassing_the_page_owner_boundary() {
        let page_id = PageId::new_for_testing(1);
        let token = RendererPageToken::new_for_testing(page_id);
        let stream = RendererOutputStreamIdentity::new_page_for_protocol_test(page_id);
        let (transport, mut transport_rx) = crate::runtime::renderer_output_transport_channel();
        let journal = RendererTurnOutputJournal::new_with_transport(stream, transport);
        assert!(matches!(
            transport_rx.try_recv(),
            Ok(RendererOutputTransportMessage::StreamControl(
                RendererOutputStreamControl::Opened { stream: opened }
            )) if opened == stream
        ));

        let attachment_id = RendererAgentAttachmentId::allocate();
        let host = RendererDevToolsSessionOutputHost::new(
            RendererDevToolsAgentToken::allocate(),
            DevToolsSessionKey::Attached("SID-session-output".to_owned()),
            attachment_id,
            journal,
        );
        let (owner_wake_tx, mut owner_wake_rx) = tokio::sync::mpsc::unbounded_channel();
        let owner_wake = RendererOwnerWakeSender::new(owner_wake_tx, token);
        let (channel, response_rx) = RendererRuntimeInspectorResponseChannel::new_for_delivery(
            moli_page_types::RendererInspectorResponseDelivery::SessionSink,
        );
        assert!(
            response_rx.is_none(),
            "session delivery must not allocate an adapter-reply receiver"
        );

        channel
            .activate_sender(7, Some(attachment_id))
            .route_to_devtools_session_output(host)
            .defer_publication_to_page_owner(owner_wake)
            .send_output(output(7))
            .expect("Page owner should accept the terminal session response");

        assert!(
            transport_rx.try_recv().is_err(),
            "selecting session output must not publish before the Page owner boundary"
        );

        let publication = match owner_wake_rx
            .recv()
            .await
            .expect("Page owner response wake")
        {
            RendererOwnerWake::RuntimeInspectorResponsePublication {
                token: actual,
                publication,
            } => {
                assert_eq!(actual, token);
                publication
            }
            other => panic!("expected a Runtime response publication, got {other:?}"),
        };
        publication
            .commit(None)
            .expect("the exact attachment stream should accept the response");

        let RendererOutputTransportMessage::Publication(publication) = transport_rx
            .recv()
            .await
            .expect("session output publication")
        else {
            panic!("expected a session output publication");
        };
        let [record] = publication.records() else {
            panic!("session response should publish exactly one record");
        };
        let RendererOutputItem::Observation(RendererProtocolObservation::RuntimeInspector(batch)) =
            record.item()
        else {
            panic!("session response should use the Runtime Inspector output stream");
        };
        assert_eq!(batch.renderer_agent_attachment_id(), Some(attachment_id));
        assert_eq!(batch.messages.len(), 1);
        let RendererRuntimeInspectorMessage::Protocol(message) = &batch.messages[0] else {
            panic!("session response must remain a protocol message");
        };
        assert_eq!(message.value()["id"], json!(7));
        channel.cancel();
    }

    #[tokio::test]
    async fn session_terminal_response_uses_essential_reserve_after_observation_saturation() {
        let page_id = PageId::new_for_testing(2);
        let stream = RendererOutputStreamIdentity::new_page_for_protocol_test(page_id);
        let limits = RendererOutputTransportTestLimits {
            max_pending_messages: 4,
            max_pending_bytes: 24 * 1024,
            max_observation_messages: 1,
            max_observation_bytes: 4 * 1024,
            max_message_bytes: 16 * 1024,
        };
        let (transport, mut transport_rx) =
            renderer_output_transport_channel_with_test_limits(limits);
        let journal = RendererTurnOutputJournal::new_with_transport(stream, transport.clone());
        assert!(matches!(
            transport_rx.recv().await,
            Some(RendererOutputTransportMessage::StreamControl(
                RendererOutputStreamControl::Opened { stream: opened }
            )) if opened == stream
        ));

        let filler_stream = RendererOutputStreamIdentity::new_shared_worker_for_protocol_test(2002);
        transport
            .send(observation_publication(filler_stream, 1))
            .expect("the first observation should fill its reserved quota");
        assert_eq!(transport.diagnostics().pending_observation_messages, 1);
        assert_eq!(
            transport.diagnostics().pending_observation_bytes,
            limits.max_observation_bytes
        );

        let attachment = RendererAgentAttachmentId::allocate();
        let (channel, receiver) = RendererRuntimeInspectorResponseChannel::new_for_delivery(
            moli_page_types::RendererInspectorResponseDelivery::SessionSink,
        );
        assert!(receiver.is_none());
        let sender = channel
            .activate_sender(29, Some(attachment))
            .route_to_devtools_session_output(RendererDevToolsSessionOutputHost::new(
                RendererDevToolsAgentToken::allocate(),
                DevToolsSessionKey::Attached("SID-essential-terminal".to_owned()),
                attachment,
                journal,
            ));
        let settlement_rx = sender
            .take_session_response_settlement_receiver()
            .expect("the session owner should await terminal response admission");

        sender
            .send_output(output_with_by_value_payload(29, 3 * 1024))
            .expect("terminal response should use the essential reserve");
        let settlement = settlement_rx
            .await
            .expect("successful transport admission should settle the session call");
        let (fence, response_succeeded) = settlement.into_parts();
        assert!(response_succeeded);
        assert_eq!(transport.diagnostics().pending_observation_messages, 1);
        assert!(
            transport.diagnostics().admitted_essential_messages >= 3,
            "stream open, terminal response, and its cursor lease should use essential admission"
        );
        assert!(!transport.diagnostics().terminal);

        assert!(matches!(
            transport_rx.recv().await,
            Some(RendererOutputTransportMessage::Publication(publication))
                if publication.cursor().stream() == filler_stream
        ));
        let terminal_publication = match transport_rx
            .recv()
            .await
            .expect("terminal response publication")
        {
            RendererOutputTransportMessage::Publication(publication) => publication,
            other => panic!("expected terminal response publication, got {other:?}"),
        };
        assert_eq!(terminal_publication.cursor(), fence.cursor());
        let [record] = terminal_publication.records() else {
            panic!("terminal response should remain one atomic record");
        };
        let RendererOutputItem::Observation(RendererProtocolObservation::RuntimeInspector(batch)) =
            record.item()
        else {
            panic!("terminal response should remain a Runtime Inspector observation");
        };
        let [RendererRuntimeInspectorMessage::Protocol(response)] = batch.messages.as_slice()
        else {
            panic!("terminal publication should contain exactly one protocol response");
        };
        assert_eq!(response.value()["id"], json!(29));
        assert!(matches!(
            transport_rx.recv().await,
            Some(RendererOutputTransportMessage::CursorLeaseDeclared { cursor, .. })
                if cursor == fence.cursor()
        ));
        drop(fence);
    }

    #[tokio::test]
    async fn rejected_session_terminal_response_does_not_settle_the_frontend_call() {
        let page_id = PageId::new_for_testing(3);
        let stream = RendererOutputStreamIdentity::new_page_for_protocol_test(page_id);
        let (transport, mut transport_rx) =
            renderer_output_transport_channel_with_test_limits(RendererOutputTransportTestLimits {
                max_pending_messages: 1,
                max_pending_bytes: 16 * 1024,
                max_observation_messages: 0,
                max_observation_bytes: 4 * 1024,
                max_message_bytes: 16 * 1024,
            });
        // Keep the essential Opened message pending so the total message
        // budget rejects the following terminal response.
        let journal = RendererTurnOutputJournal::new_with_transport(stream, transport.clone());
        let attachment = RendererAgentAttachmentId::allocate();
        let (channel, receiver) = RendererRuntimeInspectorResponseChannel::new_for_delivery(
            moli_page_types::RendererInspectorResponseDelivery::SessionSink,
        );
        assert!(receiver.is_none());
        let sender = channel
            .activate_sender(31, Some(attachment))
            .route_to_devtools_session_output(RendererDevToolsSessionOutputHost::new(
                RendererDevToolsAgentToken::allocate(),
                DevToolsSessionKey::Attached("SID-rejected-terminal".to_owned()),
                attachment,
                journal,
            ));
        let settlement_rx = sender
            .take_session_response_settlement_receiver()
            .expect("the session owner should await terminal response admission");

        let rejected = sender
            .send_output(output(31))
            .expect_err("a full total budget must reject the terminal response");
        assert_eq!(rejected.call_id, 31);
        assert!(transport.diagnostics().terminal);
        assert!(
            settlement_rx.await.is_err(),
            "transport rejection must close rather than satisfy the settlement waiter"
        );
        assert!(channel.try_activate_sender(32, Some(attachment)).is_none());
        assert!(matches!(
            transport_rx.recv().await,
            Some(RendererOutputTransportMessage::StreamControl(
                RendererOutputStreamControl::Opened { stream: opened }
            )) if opened == stream
        ));
        assert_eq!(transport_rx.recv().await, None);
    }

    #[tokio::test]
    async fn unbound_session_terminal_response_is_not_deferred_or_settled() {
        let page_id = PageId::new_for_testing(4);
        let stream = RendererOutputStreamIdentity::new_page_for_protocol_test(page_id);
        let journal = RendererTurnOutputJournal::new(stream);
        let attachment = RendererAgentAttachmentId::allocate();
        let (channel, receiver) = RendererRuntimeInspectorResponseChannel::new_for_delivery(
            moli_page_types::RendererInspectorResponseDelivery::SessionSink,
        );
        assert!(receiver.is_none());
        let sender = channel
            .activate_sender(33, Some(attachment))
            .route_to_devtools_session_output(RendererDevToolsSessionOutputHost::new(
                RendererDevToolsAgentToken::allocate(),
                DevToolsSessionKey::Attached("SID-unbound-terminal".to_owned()),
                attachment,
                journal.clone(),
            ));
        let settlement_rx = sender
            .take_session_response_settlement_receiver()
            .expect("the session owner should await terminal response admission");

        let rejected = sender
            .send_output(output(33))
            .expect_err("an unbound transport cannot admit a terminal response");
        assert_eq!(rejected.call_id, 33);
        assert!(settlement_rx.await.is_err());
        assert_eq!(journal.last_published_cursor(), None);
        assert_eq!(journal.pending_len(), 0);
    }

    #[tokio::test]
    async fn rotating_session_lease_rejects_stale_bound_sender_and_publishes_once() {
        let old_stream =
            RendererOutputStreamIdentity::new_page_for_protocol_test(PageId::new_for_testing(11));
        let new_stream =
            RendererOutputStreamIdentity::new_page_for_protocol_test(PageId::new_for_testing(12));
        let (old_transport, mut old_rx) = crate::runtime::renderer_output_transport_channel();
        let (new_transport, mut new_rx) = crate::runtime::renderer_output_transport_channel();
        let old_journal = RendererTurnOutputJournal::new_with_transport(old_stream, old_transport);
        let new_journal = RendererTurnOutputJournal::new_with_transport(new_stream, new_transport);
        assert!(matches!(
            old_rx.try_recv(),
            Ok(RendererOutputTransportMessage::StreamControl(
                RendererOutputStreamControl::Opened { stream }
            )) if stream == old_stream
        ));
        assert!(matches!(
            new_rx.try_recv(),
            Ok(RendererOutputTransportMessage::StreamControl(
                RendererOutputStreamControl::Opened { stream }
            )) if stream == new_stream
        ));

        let agent = RendererDevToolsAgentToken::allocate();
        let session = DevToolsSessionKey::Attached("SID-rotated-session".to_owned());
        let old_attachment = RendererAgentAttachmentId::allocate();
        let new_attachment = RendererAgentAttachmentId::allocate();
        let (channel, receiver) = RendererRuntimeInspectorResponseChannel::new_for_delivery(
            moli_page_types::RendererInspectorResponseDelivery::SessionSink,
        );
        assert!(receiver.is_none());
        let old_sender = channel
            .activate_sender(1, Some(old_attachment))
            .route_to_devtools_session_output(RendererDevToolsSessionOutputHost::new(
                agent,
                session.clone(),
                old_attachment,
                old_journal,
            ));
        let settlement_rx = old_sender
            .take_session_response_settlement_receiver()
            .expect("the original route should own the frontend call settlement");
        let new_sender = channel
            .activate_sender(2, Some(new_attachment))
            .route_to_devtools_session_output(RendererDevToolsSessionOutputHost::new(
                agent,
                session,
                new_attachment,
                new_journal,
            ));

        assert!(
            old_sender.send_output(output(1)).is_err(),
            "rotating the response lease must invalidate a fully bound old session sender"
        );
        assert!(old_rx.try_recv().is_err());
        assert!(
            new_sender
                .take_session_response_settlement_receiver()
                .is_none(),
            "a replay route must not replace the original frontend call waiter"
        );
        new_sender
            .send_output(output(2))
            .expect("the current bound session sender should publish");
        let (_, response_succeeded) = settlement_rx
            .await
            .expect("the published session response should settle its waiter")
            .into_parts();
        assert!(response_succeeded);
        assert!(matches!(
            new_rx.recv().await,
            Some(RendererOutputTransportMessage::Publication(_))
        ));
        assert!(
            channel
                .try_activate_sender(3, Some(new_attachment))
                .is_none(),
            "a published session response must close the terminal lease"
        );
        while let Ok(message) = new_rx.try_recv() {
            assert!(
                !matches!(message, RendererOutputTransportMessage::Publication(_)),
                "settling the session lease must not publish a second response"
            );
        }
    }

    #[tokio::test]
    async fn owner_failure_replaces_parked_session_result_with_exactly_one_error() {
        let page_id = PageId::new_for_testing(21);
        let stream = RendererOutputStreamIdentity::new_page_for_protocol_test(page_id);
        let (transport, mut transport_rx) = crate::runtime::renderer_output_transport_channel();
        let journal = RendererTurnOutputJournal::new_with_transport(stream, transport);
        assert!(matches!(
            transport_rx.try_recv(),
            Ok(RendererOutputTransportMessage::StreamControl(
                RendererOutputStreamControl::Opened { stream: opened }
            )) if opened == stream
        ));
        let attachment = RendererAgentAttachmentId::allocate();
        let (channel, receiver) = RendererRuntimeInspectorResponseChannel::new_for_delivery(
            moli_page_types::RendererInspectorResponseDelivery::SessionSink,
        );
        assert!(receiver.is_none());
        let sender = channel
            .activate_sender(17, Some(attachment))
            .route_to_devtools_session_output(RendererDevToolsSessionOutputHost::new(
                RendererDevToolsAgentToken::allocate(),
                DevToolsSessionKey::Attached("SID-owner-error".to_owned()),
                attachment,
                journal,
            ));
        let stale_sender = sender.clone();
        let (command_output, publication) = sender.finalize_output(output(17)).into_parts();
        assert!(command_output.is_empty());
        let publication =
            publication.expect("session sender must produce a parked session publication");

        let (_, response_succeeded) = publication
            .commit_error("page state capture failed".to_owned(), None)
            .expect("owner failure should publish through the terminal session sink")
            .expect("session output should return its concrete settlement")
            .into_parts();
        assert!(!response_succeeded);
        let RendererOutputTransportMessage::Publication(publication) = transport_rx
            .recv()
            .await
            .expect("one owner error publication")
        else {
            panic!("owner error must publish a protocol observation");
        };
        let [record] = publication.records() else {
            panic!("owner error must contain exactly one response record");
        };
        let RendererOutputItem::Observation(RendererProtocolObservation::RuntimeInspector(batch)) =
            record.item()
        else {
            panic!("owner error must use the Runtime Inspector output stream");
        };
        let [RendererRuntimeInspectorMessage::Protocol(message)] = batch.messages.as_slice() else {
            panic!("owner error must contain exactly one protocol response");
        };
        assert_eq!(message.value()["id"], json!(17));
        assert_eq!(
            message.value()["error"]["message"],
            json!("page state capture failed")
        );
        assert!(
            stale_sender.send_output(output(17)).is_err(),
            "the settled session lease must reject a duplicate terminal response"
        );
        while let Ok(message) = transport_rx.try_recv() {
            assert!(
                !matches!(message, RendererOutputTransportMessage::Publication(_)),
                "rejecting a stale sender must not publish a second response"
            );
        }
    }

    #[tokio::test]
    async fn page_settlement_keeps_nonresponse_output_beside_session_response() {
        let page_id = PageId::new_for_testing(22);
        let stream = RendererOutputStreamIdentity::new_page_for_protocol_test(page_id);
        let (transport, mut transport_rx) = crate::runtime::renderer_output_transport_channel();
        let journal = RendererTurnOutputJournal::new_with_transport(stream, transport);
        assert!(matches!(
            transport_rx.try_recv(),
            Ok(RendererOutputTransportMessage::StreamControl(
                RendererOutputStreamControl::Opened { stream: opened }
            )) if opened == stream
        ));
        let attachment = RendererAgentAttachmentId::allocate();
        let (channel, receiver) = RendererRuntimeInspectorResponseChannel::new_for_delivery(
            moli_page_types::RendererInspectorResponseDelivery::SessionSink,
        );
        assert!(receiver.is_none());
        let sender = channel
            .activate_sender(23, Some(attachment))
            .route_to_devtools_session_output(RendererDevToolsSessionOutputHost::new(
                RendererDevToolsAgentToken::allocate(),
                DevToolsSessionKey::Attached("SID-page-settlement".to_owned()),
                attachment,
                journal,
            ));

        let session_response = sender.finalize_output(output(23));
        let nonresponse_output = RendererRuntimeCommandOutput::from_inspector_message(
            RendererRuntimeInspectorMessage::protocol(json!({
                "method": "Debugger.scriptParsed",
                "params": { "scriptId": "before-response" },
            })),
        );
        let mut accumulated = RendererRuntimeCommandOutputSettlement::default();
        accumulated.append(session_response);
        accumulated.append(RendererRuntimeCommandOutputSettlement::adapter_reply(
            nonresponse_output,
        ));
        assert!(accumulated.has_session_response());

        let (command_output, publication) = accumulated.into_parts();
        let [RendererRuntimeInspectorMessage::Protocol(notification)] = command_output.messages()
        else {
            panic!("the Page settlement must retain its nonresponse output");
        };
        assert_eq!(
            notification.value()["method"],
            json!("Debugger.scriptParsed")
        );
        let (_, response_succeeded) = publication
            .expect("the session response must remain parked beside Page output")
            .commit(None)
            .expect("the parked session response must publish")
            .expect("session publication must report its concrete fence")
            .into_parts();
        assert!(response_succeeded);
        assert!(matches!(
            transport_rx.recv().await,
            Some(RendererOutputTransportMessage::Publication(_))
        ));
    }

    #[test]
    #[should_panic(expected = "one Page command cannot settle multiple terminal session responses")]
    fn page_settlement_rejects_two_terminal_session_responses() {
        fn parked_session_response(
            call_id: i32,
            page_id: u64,
        ) -> RendererRuntimeCommandOutputSettlement {
            let stream = RendererOutputStreamIdentity::new_page_for_protocol_test(
                PageId::new_for_testing(page_id),
            );
            let (transport, _transport_rx) = crate::runtime::renderer_output_transport_channel();
            let attachment = RendererAgentAttachmentId::allocate();
            let (channel, receiver) = RendererRuntimeInspectorResponseChannel::new_for_delivery(
                moli_page_types::RendererInspectorResponseDelivery::SessionSink,
            );
            assert!(receiver.is_none());
            channel
                .activate_sender(call_id, Some(attachment))
                .route_to_devtools_session_output(RendererDevToolsSessionOutputHost::new(
                    RendererDevToolsAgentToken::allocate(),
                    DevToolsSessionKey::Attached(format!("SID-duplicate-{call_id}")),
                    attachment,
                    RendererTurnOutputJournal::new_with_transport(stream, transport),
                ))
                .finalize_output(output(call_id))
        }

        let mut accumulated = RendererRuntimeCommandOutputSettlement::default();
        accumulated.append(parked_session_response(24, 24));
        accumulated.append(parked_session_response(25, 25));
    }
}

