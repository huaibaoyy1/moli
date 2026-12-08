
    #[test]
    fn drained_preload_like_network_result_still_drives_load_event_result() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document_url = Url::parse("https://example.com/page").unwrap();
        let request_url = Url::parse("https://example.com/chunk.js").unwrap();
        let document = parser.parse(
            document_url.clone(),
            "<!doctype html><html><head><link rel=preload as=script href=/chunk.js></head><body></body></html>"
                .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let link = document
            .document_head_handle()
            .and_then(|head| document.child_nodes(head))
            .and_then(|children| {
                children.into_iter().find(|handle| {
                    document
                        .node(*handle)
                        .and_then(Node::as_element)
                        .is_some_and(|element| element.is_html_element("link"))
                })
            })
            .expect("link handle");
        let operation = ConnectedLoadOperation::new_with_load_event_binding(
            link,
            crate::document_runtime::ConnectedStyleEventElementKind::Link,
            preload_load_parameters(request_url.clone()),
            None,
            Some(
                crate::frame_owner_model::MainDocumentStyleLoadEventBinding::unowned_for_document_runtime_test(
                    link,
                ),
            ),
        );
        runtime
            .stylesheet_lifecycle
            .owner_states
            .install_pending_operation(Arc::clone(&operation));
        runtime.apply_connected_style_load_completion(ConnectedLoadCompletion {
            operation,
            successful: false,
            network_results: vec![ConnectedLoadNetworkResult {
                stylesheet_fetch: None,
                blocking_operation: None,
                source_operation: None,
                import_roots: Vec::new(),
                document_url: document_url.clone(),
                request_url: request_url.clone(),
                source_owners: vec![link],
                resource_type: SubresourceResourceType::Script,
                start_unix_millis: None,
                origin_clean: true,
                result: Err("preload failed".to_owned()),
            }],
        });

        runtime.prime_document_lifecycle_processing();
        let ready = runtime
            .pop_ready_connected_style_load()
            .expect("failed preload event task");
        assert_eq!(ready.owner(), link);
        assert!(!ready.successful());

        let results = runtime.take_ready_stylesheet_network_results();
        assert_eq!(results.len(), 1);
        assert!(
            runtime
                .stylesheet_lifecycle
                .ready_connected_load_network_results
                .is_empty()
        );
    }

    #[test]
    fn same_parameter_connected_completion_cannot_cross_operation_identity() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document_url = Url::parse("https://example.com/page").unwrap();
        let request_url = Url::parse("https://example.com/a.css").unwrap();
        let document = parser.parse(
            document_url.clone(),
            "<!doctype html><html><head><link rel=preload as=style href=/a.css></head><body></body></html>"
                .to_owned(),
        );
        let owner = first_element_handle(&document, "link");
        let inline_source = Arc::new(crate::style_engine::OwnerStyleSheetSource::new(
            owner,
            "@import url(a.css);".to_owned(),
            document_url.clone(),
        ));

        for parameters in [
            preload_load_parameters(request_url.clone()),
            ConnectedLoadParameters::StyleImports {
                source: super::stylesheet_runtime::InlineStyleImportSource::new(Arc::clone(
                    &inline_source,
                )),
                urls: vec![request_url.clone()],
                roots: Vec::new(),
            },
        ] {
            let mut runtime = DocumentRuntime::new(&document);
            let first_a = ConnectedLoadOperation::new_for_test(
                owner,
                ConnectedStyleEventElementKind::Link,
                parameters.clone(),
                None,
            );
            let middle_b = ConnectedLoadOperation::new_for_test(
                owner,
                ConnectedStyleEventElementKind::Link,
                preload_load_parameters(Url::parse("https://example.com/b.css").unwrap()),
                None,
            );
            let current_a = ConnectedLoadOperation::new_for_test(
                owner,
                ConnectedStyleEventElementKind::Link,
                parameters,
                None,
            );

            runtime
                .stylesheet_lifecycle
                .owner_states
                .install_pending_operation(Arc::clone(&first_a));
            runtime
                .stylesheet_lifecycle
                .owner_states
                .install_pending_operation(middle_b);
            runtime
                .stylesheet_lifecycle
                .owner_states
                .install_pending_operation(Arc::clone(&current_a));
            runtime.apply_connected_style_load_completion(ConnectedLoadCompletion {
                operation: first_a,
                successful: true,
                network_results: vec![ConnectedLoadNetworkResult {
                    stylesheet_fetch: None,
                    blocking_operation: None,
                    source_operation: None,
                    import_roots: Vec::new(),
                    document_url: document_url.clone(),
                    request_url: request_url.clone(),
                    source_owners: vec![owner],
                    resource_type: SubresourceResourceType::Stylesheet,
                    start_unix_millis: Some(1.0),
                    origin_clean: true,
                    result: Err("stale A completion".to_owned()),
                }],
            });

            assert!(
                runtime
                    .stylesheet_lifecycle
                    .owner_states
                    .pending_operation(owner)
                    .is_some_and(|pending| ConnectedLoadOperation::ptr_eq(pending, &current_a)),
                "the new A processing object must remain pending"
            );
            assert!(
                runtime
                    .stylesheet_lifecycle
                    .injected_ready_connected_loads
                    .is_empty()
            );
            let stale_result = runtime
                .stylesheet_lifecycle
                .ready_connected_load_network_results
                .pop_front()
                .expect("stale completion still records network observation");
            assert!(stale_result.source_owners.is_empty());
        }
    }

    #[test]
    fn accepted_style_import_result_installs_only_for_its_exact_processing_operation() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document_url = Url::parse("https://example.com/page").unwrap();
        let request_url = Url::parse("https://example.com/shared.css").unwrap();
        let document = parser.parse(
            document_url.clone(),
            "<!doctype html><html><head><style>@import url('/shared.css');</style></head><body></body></html>"
                .to_owned(),
        );
        let owner = first_element_handle(&document, "style");
        let source = Arc::new(crate::style_engine::OwnerStyleSheetSource::new(
            owner,
            "@import url('/shared.css');".to_owned(),
            document_url.clone(),
        ));
        let operation = ConnectedLoadOperation::new_for_test(
            owner,
            ConnectedStyleEventElementKind::Style,
            ConnectedLoadParameters::StyleImports {
                source: super::stylesheet_runtime::InlineStyleImportSource::new(source),
                urls: vec![request_url.clone()],
                roots: Vec::new(),
            },
            None,
        );
        let mut runtime = DocumentRuntime::new(&document);
        runtime
            .stylesheet_lifecycle
            .owner_states
            .install_pending_operation(Arc::clone(&operation));
        runtime.apply_connected_style_load_completion(ConnectedLoadCompletion {
            operation,
            successful: true,
            network_results: vec![ConnectedLoadNetworkResult {
                stylesheet_fetch: None,
                blocking_operation: None,
                source_operation: None,
                import_roots: Vec::new(),
                document_url: document_url.clone(),
                request_url: request_url.clone(),
                source_owners: vec![owner],
                resource_type: SubresourceResourceType::Stylesheet,
                start_unix_millis: Some(1.0),
                origin_clean: true,
                result: Err("accepted source observation".to_owned()),
            }],
        });
        let result = runtime
            .take_ready_stylesheet_network_results()
            .into_iter()
            .next()
            .expect("accepted source result");

        assert_eq!(result.source_owners, vec![owner]);
    }

    #[test]
    fn accepted_style_import_result_loses_install_authority_after_same_url_aba() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document_url = Url::parse("https://example.com/page").unwrap();
        let request_url = Url::parse("https://example.com/shared.css").unwrap();
        let document = parser.parse(
            document_url.clone(),
            "<!doctype html><html><head><style>@import url('/shared.css');</style></head><body></body></html>"
                .to_owned(),
        );
        let owner = first_element_handle(&document, "style");
        let operation_for = |css_text: &str| {
            let source = Arc::new(crate::style_engine::OwnerStyleSheetSource::new(
                owner,
                css_text.to_owned(),
                document_url.clone(),
            ));
            ConnectedLoadOperation::new_for_test(
                owner,
                ConnectedStyleEventElementKind::Style,
                ConnectedLoadParameters::StyleImports {
                    source: super::stylesheet_runtime::InlineStyleImportSource::new(source),
                    urls: vec![request_url.clone()],
                    roots: Vec::new(),
                },
                None,
            )
        };
        let first_a = operation_for("@import url('/shared.css'); /* first A */");
        let mut runtime = DocumentRuntime::new(&document);
        runtime
            .stylesheet_lifecycle
            .owner_states
            .install_pending_operation(Arc::clone(&first_a));
        runtime.apply_connected_style_load_completion(ConnectedLoadCompletion {
            operation: first_a,
            successful: true,
            network_results: vec![ConnectedLoadNetworkResult {
                stylesheet_fetch: None,
                blocking_operation: None,
                source_operation: None,
                import_roots: Vec::new(),
                document_url: document_url.clone(),
                request_url: request_url.clone(),
                source_owners: vec![owner],
                resource_type: SubresourceResourceType::Stylesheet,
                start_unix_millis: Some(1.0),
                origin_clean: true,
                result: Err("first A source observation".to_owned()),
            }],
        });

        drop(runtime.invalidate_style_related_state(owner));
        runtime
            .stylesheet_lifecycle
            .owner_states
            .install_pending_operation(operation_for(
                "@import url('/middle.css'); /* B */ @import url('/shared.css');",
            ));
        drop(runtime.invalidate_style_related_state(owner));
        let current_a = operation_for("@import url('/shared.css'); /* current A */");
        runtime
            .stylesheet_lifecycle
            .owner_states
            .install_pending_operation(Arc::clone(&current_a));

        let stale = runtime
            .take_ready_stylesheet_network_results()
            .into_iter()
            .next()
            .expect("stale first A observation remains reportable");

        assert!(stale.source_owners.is_empty());
        assert!(
            runtime
                .stylesheet_lifecycle
                .owner_states
                .pending_operation(owner)
                .is_some_and(|pending| ConnectedLoadOperation::ptr_eq(pending, &current_a)),
            "the current A operation must retain its pending authority"
        );
    }

    #[tokio::test]
    async fn blocked_front_page_task_does_not_count_as_ready_document_processing_wake() {
        let (document, blocking_stylesheet_inputs) =
            parse_document_with_blocking_stylesheet_inputs(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href=/app.css></head><body><script defer src=/app.js></script></body></html>"
                .to_owned(),
        );
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        let script = document.script_handles()[0];

        let script_work = PageOwnedDocumentScriptWork::script(
            DocumentScriptExecutionLane::ClassicDefer,
            crate::planning::PreparedScript {
                position: 0,
                node_id: crate::dom::NodeId::new(script.index()),
                kind: crate::types::ScriptKind::Classic,
                mode: crate::types::ScriptMode::Defer,
                source_kind: crate::types::ScriptSourceKind::External,
                fetch_metadata: crate::planning::ScriptFetchMetadata::default(),
                source: crate::planning::ScriptSource::External,
                initiator_url: Url::parse("https://example.com/app.js").unwrap(),
                base_url: Url::parse("https://example.com/app.js").unwrap(),
                url: Url::parse("https://example.com/app.js").unwrap(),
                host_script_handle: None,
            },
        );
        task_queue.extend_post_parse_work([
            PostParsePageOwnedWork::document_script_work_with_blocking_signatures(
                script_work,
                std::collections::HashSet::from([
                    crate::DocumentBlockingStylesheetSignature::Link {
                        url: Url::parse("https://example.com/app.css").unwrap(),
                        options: crate::stylesheet_blocking::StylesheetFetchOptions::default(),
                    },
                ]),
            ),
        ]);

        runtime.note_discovered_document_owned_blocking_stylesheet_inputs(
            blocking_stylesheet_inputs.iter(),
        );

        assert!(!runtime.has_ready_document_processing_wake(&mut task_queue));
    }

    #[tokio::test]
    async fn open_document_resets_document_owned_lifecycle_state() {
        let (document, blocking_stylesheet_inputs) = parse_document_with_blocking_stylesheet_inputs(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body><link rel=stylesheet href=/app.css></body></html>"
                .to_owned(),
        );
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);
        let handle = first_element_handle(&document, "link");
        runtime.note_discovered_document_owned_blocking_stylesheet_inputs(
            blocking_stylesheet_inputs.iter(),
        );

        runtime.enqueue_pending_connected_style_load_for_test(handle);
        runtime
            .stylesheet_lifecycle
            .injected_ready_connected_loads
            .push_back(crate::document_runtime::ReadyConnectedStyleLoad::for_owner(
                handle,
                false,
                crate::document_runtime::ConnectedStyleEventElementKind::Link,
            ));
        let pending_operation = ConnectedLoadOperation::new_for_test(
            handle,
            ConnectedStyleEventElementKind::Link,
            preload_load_parameters(Url::parse("https://example.com/app.css").unwrap()),
            None,
        );
        runtime
            .stylesheet_lifecycle
            .owner_states
            .install_pending_operation(Arc::clone(&pending_operation));
        let node_id = crate::dom::NodeId::new(handle.index());
        let stylesheet_url = Url::parse("https://example.com/app.css").unwrap();
        runtime
            .stylesheet_lifecycle
            .fetches
            .enqueue_completion_for_testing(node_id, stylesheet_url.clone(), true);
        let _ = runtime
            .stylesheet_lifecycle
            .fetches
            .drain_ready_completions();
        runtime
            .stylesheet_lifecycle
            .ready_connected_load_network_results
            .push_back(ConnectedLoadNetworkResult {
                stylesheet_fetch: None,
                blocking_operation: None,
                source_operation: None,
                import_roots: Vec::new(),
                document_url: document.final_url().unwrap().clone(),
                request_url: stylesheet_url.clone(),
                source_owners: vec![handle],
                resource_type: SubresourceResourceType::Stylesheet,
                start_unix_millis: Some(1.0),
                origin_clean: true,
                result: Err("stale connected stylesheet result".to_owned()),
            });
        runtime.absorb_runtime_binding_calls(vec![PendingRuntimeBindingCall {
            source: crate::protocol_types::RuntimeBindingCallSourceIdentity::new(1, 1),
            name: "binding".to_owned(),
            payload: "{}".to_owned(),
            execution_context_id: 1,
        }]);

        runtime.open_document();

        assert!(
            runtime
                .stylesheet_lifecycle
                .pending_connected_loads
                .is_empty()
        );
        assert!(
            runtime
                .stylesheet_lifecycle
                .injected_ready_connected_loads
                .is_empty()
        );
        assert!(runtime.stylesheet_lifecycle.owner_states.is_empty());
        assert!(
            !runtime
                .stylesheet_lifecycle
                .fetches
                .has_any_pending_entries()
        );
        assert!(runtime.pop_ready_connected_style_load().is_none());
        assert!(
            runtime
                .stylesheet_lifecycle
                .ready_connected_load_network_results
                .is_empty()
        );
        let stale_results = runtime.take_ready_stylesheet_network_results();
        assert_eq!(
            stale_results.len(),
            1,
            "the retired typed terminal remains a resource observation"
        );
        assert_eq!(stale_results[0].request_url, stylesheet_url);
        assert!(
            stale_results[0].source_owners.is_empty(),
            "document.open() must revoke the retired terminal's stylesheet install authority"
        );
        assert_eq!(
            runtime.pending_runtime_binding_call_count(),
            1,
            "document.open() must retain a Runtime binding observation accepted before Document replacement"
        );
    }
