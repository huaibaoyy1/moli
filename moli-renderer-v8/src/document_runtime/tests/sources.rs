
    #[test]
    fn document_runtime_snapshot_projects_live_dom_without_reparse() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head></head><body><main id=seed>seed</main></body></html>"
                .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let body_handle = document.document_body_handle().expect("body handle");
        let script = runtime.dom_host_mut().create_element("script");
        let text = runtime.dom_host_mut().create_text_node("console.log('ok')");
        let section = runtime.dom_host_mut().create_element("section");

        assert!(
            runtime
                .dom_host_mut()
                .set_attribute(section, "data-state", "live")
        );
        assert!(runtime.dom_host_mut().set_text_content(section, "fresh"));
        assert!(runtime.dom_host_mut().append_child(body_handle, section));
        assert!(runtime.dom_host_mut().append_child(script, text));
        assert!(runtime.dom_host_mut().append_child(body_handle, script));

        let snapshot = runtime.snapshot_document();
        let body_id = snapshot.body_node_id().expect("snapshot body");
        let body_html = snapshot.outer_html(body_id).expect("snapshot body html");

        assert!(snapshot.parse_errors().is_empty());
        assert!(body_html.contains("<section data-state=\"live\">fresh</section>"));
        assert!(body_html.contains("<script>console.log('ok')</script>"));
        assert_eq!(snapshot.script_node_ids().len(), 1);
    }

    #[test]
    fn parser_roundtrip_through_live_runtime_keeps_style_import_text_before_later_script() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let stream = parser.start_document(Url::parse("https://example.com/").unwrap());
        let html = "<!doctype html><html><head><script>window.start = 1;</script><style>@import url('/slow.css');</style><script>window.afterStyle = 1;</script><script src='/blocking.js'></script></head><body><div id='late'>late</div></body></html>";

        let crate::parser::ParserPumpStep::Yield(crate::parser::ParserYield::Script(_)) =
            stream.pump_parser_step(html).result
        else {
            panic!("expected first script handoff");
        };
        let first_document = stream.take_parser_stream_dom_host().into_dom();
        let mut runtime = DocumentRuntime::new(&first_document);
        runtime.replace_live_document_with_document(first_document);
        stream.restore_parser_stream_dom_host(DomHost::from_dom(runtime.snapshot_document()));

        let crate::parser::ParserPumpStep::Yield(crate::parser::ParserYield::Script(_)) =
            stream.pump_parser_step("").result
        else {
            panic!("expected second script handoff");
        };
        let second_document = stream.take_parser_stream_dom_host().into_dom();
        runtime.replace_live_document_with_document(second_document);
        stream.restore_parser_stream_dom_host(DomHost::from_dom(runtime.snapshot_document()));

        let crate::parser::ParserPumpStep::Yield(crate::parser::ParserYield::Script(third_handoff)) =
            stream.pump_parser_step("").result
        else {
            panic!("expected third script handoff");
        };
        let third_handoff = third_handoff.node_id();
        let third_snapshot = stream.snapshot_parser_stream_document();
        let style_node_id = third_snapshot
            .nodes()
            .iter()
            .find(|node| node.is_html_element_named("style"))
            .map(|node| node.id())
            .expect("expected style element");

        assert_eq!(
            third_snapshot.text_content(style_node_id).as_deref(),
            Some("@import url('/slow.css');")
        );
        assert_eq!(
            third_snapshot.script_src(third_handoff),
            Some("/blocking.js")
        );
        assert!(
            third_snapshot
                .node(third_handoff)
                .is_some_and(|node| node.flags().parser_created()),
            "external script should remain parser-created after live roundtrip"
        );
        assert!(
            third_snapshot.document_body_handle().is_none(),
            "later body content should still be hidden at the external script handoff"
        );
    }

    #[test]
    fn parser_roundtrip_after_live_dom_mutation_keeps_later_body_hidden() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let stream = parser.start_document(Url::parse("https://example.com/").unwrap());
        let html = "<!doctype html><html><head><script>window.start = 1;</script><script>window.after = 1;</script></head><body><div id='late'>late</div></body></html>";

        let crate::parser::ParserPumpStep::Yield(crate::parser::ParserYield::Script(_)) =
            stream.pump_parser_step(html).result
        else {
            panic!("expected first script handoff");
        };
        let first_document = stream.take_parser_stream_dom_host().into_dom();
        let mut runtime = DocumentRuntime::new(&first_document);
        runtime.replace_live_document_with_document(first_document);

        let head = runtime
            .dom_host()
            .document_head_handle()
            .expect("head should exist before runtime mutation");
        let link = runtime.dom_host_mut().create_element("link");
        assert!(
            runtime
                .dom_host_mut()
                .set_attribute(link, "rel", "stylesheet")
        );
        assert!(
            runtime
                .dom_host_mut()
                .set_attribute(link, "href", "/runtime.css")
        );
        assert!(runtime.dom_host_mut().append_child(head, link));

        stream.restore_parser_stream_dom_host(DomHost::from_dom(runtime.snapshot_document()));

        let crate::parser::ParserPumpStep::Yield(crate::parser::ParserYield::Script(
            second_handoff,
        )) = stream.pump_parser_step("").result
        else {
            panic!("expected second script handoff");
        };
        let second_handoff = second_handoff.node_id();
        let second_snapshot = stream.snapshot_parser_stream_document();
        assert_eq!(
            second_snapshot.script_text(second_handoff).as_deref(),
            Some("window.after = 1;")
        );
        assert!(
            second_snapshot.document_body_handle().is_none(),
            "later body content should remain hidden after live DOM mutation roundtrip"
        );
    }

    #[test]
    fn precedes_in_document_order_handles_disconnected_roots_without_underflow() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body><div id=live></div></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let live = runtime
            .dom_host()
            .element_handle_by_id("live")
            .expect("live node in document");
        let fragment = runtime.dom_host_mut().create_document_fragment();
        let detached = runtime.dom_host_mut().create_element("div");

        assert!(runtime.dom_host_mut().append_child(fragment, detached));
        assert!(!runtime.precedes_in_document_order(live, detached));
        assert!(!runtime.precedes_in_document_order(detached, live));
    }

    #[test]
    fn dom_host_import_and_adopt_node_preserve_owner_document_and_parentage() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body><div id=container><span id=seed>seed</span></div></body></html>"
                .to_owned(),
        );
        let mut host = DomHost::from_dom(document.clone());
        let document_handle = document.document_node_id();
        let container = host.element_handle_by_id("container").expect("container");
        let seed = host.element_handle_by_id("seed").expect("seed");

        let imported = host
            .import_node(document_handle, container, true)
            .expect("imported clone");
        assert_ne!(imported, container);
        assert_eq!(
            host.node(imported).and_then(Node::owner_document),
            Some(document_handle)
        );
        assert_eq!(host.node(imported).and_then(Node::parent_node), None);
        let imported_children = host.child_nodes(imported).expect("imported children");
        assert_eq!(imported_children.len(), 1);
        assert_ne!(imported_children[0], seed);
        assert_eq!(
            host.node(imported_children[0])
                .and_then(Node::owner_document),
            Some(document_handle)
        );

        assert!(host.remove_child(container, seed));
        let adopted = host
            .adopt_node(document_handle, seed)
            .expect("adopted node");
        assert_eq!(adopted, seed);
        assert_eq!(host.node(seed).and_then(Node::parent_node), None);
        assert_eq!(
            host.node(seed).and_then(Node::owner_document),
            Some(document_handle)
        );
    }

    #[test]
    fn dom_host_rebuilds_id_lookup_after_id_attribute_mutation() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body><main id=one>one</main><main>two</main></body></html>"
                .to_owned(),
        );
        let mut host = DomHost::from_dom(document.clone());
        let body_handle = document.document_body_handle().expect("body handle");
        let children = host.child_nodes(body_handle).expect("body children");
        let first = children[0];
        let second = children[1];

        assert_eq!(host.element_handle_by_id("one"), Some(first));

        assert!(host.set_attribute(second, "id", "two"));
        assert_eq!(host.element_handle_by_id("two"), Some(second));

        assert!(host.remove_attribute(first, "id"));
        assert_eq!(host.element_handle_by_id("one"), None);
    }

    #[test]
    fn dom_host_invalidates_live_collection_cache_on_tree_and_attribute_mutations() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body><main></main></body></html>".to_owned(),
        );
        let mut host = DomHost::from_dom(document.clone());
        let body_handle = document.document_body_handle().expect("body handle");
        let main = host
            .child_nodes(body_handle)
            .expect("body children")
            .into_iter()
            .next()
            .expect("seed child");

        assert_eq!(
            host.resolve_live_collection(body_handle, "children", None, false)
                .expect("children collection")
                .len(),
            1
        );

        let aside = host.create_element("aside");
        assert!(host.append_child(body_handle, aside));
        assert_eq!(
            host.resolve_live_collection(body_handle, "children", None, false)
                .expect("children collection after append")
                .len(),
            2
        );

        assert_eq!(
            host.resolve_live_collection(body_handle, "className", Some("active"), false)
                .expect("class collection before attr change")
                .len(),
            0
        );
        assert!(host.set_attribute(main, "class", "active"));
        assert_eq!(
            host.resolve_live_collection(body_handle, "className", Some("active"), false)
                .expect("class collection after attr change")
                .len(),
            1
        );
    }

    #[test]
    fn dom_host_normalize_merges_adjacent_text_nodes_recursively() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body><div id=container></div></body></html>".to_owned(),
        );
        let mut host = DomHost::from_dom(document.clone());
        let container = host.element_handle_by_id("container").expect("container");

        let first = host.create_text_node("a");
        let empty = host.create_text_node("");
        let second = host.create_text_node("b");
        let nested = host.create_element("section");
        let nested_first = host.create_text_node("x");
        let nested_empty = host.create_text_node("");
        let nested_second = host.create_text_node("y");

        assert!(host.append_child(container, first));
        assert!(host.append_child(container, empty));
        assert!(host.append_child(container, second));
        assert!(host.append_child(container, nested));
        assert!(host.append_child(nested, nested_first));
        assert!(host.append_child(nested, nested_empty));
        assert!(host.append_child(nested, nested_second));

        let effects = host.normalize_effects(container);
        assert!(effects.did_change());

        let children = host.child_nodes(container).expect("container children");
        assert_eq!(children.len(), 2);
        assert_eq!(host.text_content(children[0]).as_deref(), Some("ab"));
        let nested_children = host.child_nodes(children[1]).expect("nested children");
        assert_eq!(nested_children.len(), 1);
        assert_eq!(host.text_content(nested_children[0]).as_deref(), Some("xy"));
    }

    #[tokio::test]
    async fn stylesheet_typed_task_is_ready_for_document_processing() {
        let (document, blocking_stylesheet_inputs) =
            parse_document_with_blocking_stylesheet_inputs(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href=\"data:text/css,body%7B%7D\"></head><body></body></html>"
                .to_owned(),
        );
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);
        let link = first_element_handle(&document, "link");
        let stylesheet_url = Url::parse("data:text/css,body%7B%7D").unwrap();
        runtime.note_discovered_document_owned_blocking_stylesheet_inputs(
            blocking_stylesheet_inputs.iter(),
        );
        runtime
            .stylesheet_lifecycle
            .fetches
            .enqueue_completion_for_testing(
                crate::dom::NodeId::new(link.index()),
                stylesheet_url,
                true,
            );

        assert_eq!(
            runtime
                .observe_document_processing_wake(&mut task_queue)
                .await,
            DocumentProcessingWakeObservation::ReadyNow,
            "a stylesheet completion published before observation must remain visible as typed Networking work"
        );
    }

    #[tokio::test]
    async fn injected_page_task_can_wake_parse_time_turn_without_timeout_fallback() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        let sender = task_queue.parser_boundary_sender();

        tokio::spawn(async move {
            let _ = sender.send(PageTask::DispatchDomContentLoaded);
        });

        assert_eq!(
            runtime
                .wait_for_parse_time_turn_arrival(&mut task_queue)
                .await,
            ParseTimeWakeObservation::Arrived(ParseTimeWakeSource::InjectedPageTask)
        );
        task_queue.accept_ready_parse_time_wakes();
        assert!(matches!(
            task_queue.parse_time_pop_front(),
            Some(PageTask::DispatchDomContentLoaded)
        ));
    }

    #[tokio::test]
    async fn stylesheet_completion_with_link_owner_surfaces_ready_parse_time_work() {
        let (document, blocking_stylesheet_inputs) =
            parse_document_with_blocking_stylesheet_inputs(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href=\"data:text/css,body%7B%7D\"></head><body></body></html>"
                .to_owned(),
        );
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        let head = document.document_head_handle().expect("head handle");
        let link = document
            .child_nodes(head)
            .expect("head children")
            .into_iter()
            .find(|handle| {
                document
                    .node(*handle)
                    .and_then(Node::as_element)
                    .is_some_and(|element| element.is_html_element("link"))
            })
            .expect("stylesheet link");
        let link_node_id = crate::dom::NodeId::new(link.index());
        let stylesheet_url = Url::parse("data:text/css,body%7B%7D").unwrap();
        runtime.note_discovered_document_owned_blocking_stylesheet_inputs(
            blocking_stylesheet_inputs.iter(),
        );
        runtime
            .stylesheet_lifecycle
            .fetches
            .enqueue_completion_for_testing(link_node_id, stylesheet_url, true);

        assert_eq!(
            runtime
                .wait_for_parse_time_turn_arrival(&mut task_queue)
                .await,
            ParseTimeWakeObservation::ReadyNow,
            "the resource wake is not a parse-time source, but draining it makes the link event ready"
        );
    }

    #[tokio::test]
    async fn draining_blocking_stylesheet_completion_persists_resolved_state() {
        let (document, blocking_stylesheet_inputs) =
            parse_document_with_blocking_stylesheet_inputs(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href=/app.css></head><body></body></html>"
                .to_owned(),
        );
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);

        runtime.note_discovered_document_owned_blocking_stylesheet_inputs(
            blocking_stylesheet_inputs.iter(),
        );
        assert!(!runtime.has_all_blocking_stylesheets_resolved());

        let node_id = NodeId::new(first_element_handle(&document, "link").index());
        let stylesheet_url = Url::parse("https://example.com/app.css").unwrap();
        runtime
            .stylesheet_lifecycle
            .fetches
            .enqueue_completion_for_testing(node_id, stylesheet_url, true);

        runtime.drain_blocking_stylesheet_completions();

        assert!(
            runtime.has_all_blocking_stylesheets_resolved(),
            "drained blocking stylesheet completions should persist as resolved state"
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn response_csp_blocks_ownerless_stylesheet_admission() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/page").unwrap(),
            "<!doctype html><html><head></head><body></body></html>".to_owned(),
        );
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);
        runtime.set_response_content_security_policies(&["style-src 'none'".to_owned()]);

        assert!(
            runtime
                .preload_stylesheet(
                    Url::parse("https://example.com/speculative.css").unwrap(),
                    crate::stylesheet_blocking::StylesheetFetchOptions::default(),
                )
                .is_none(),
            "response policy admission must run before creating an ownerless resource"
        );
        assert!(runtime.take_ready_stylesheet_network_results().is_empty());
    }

    #[tokio::test]
    async fn typed_stylesheet_claim_preserves_blocking_resolution_state() {
        let (document, blocking_stylesheet_inputs) =
            parse_document_with_blocking_stylesheet_inputs(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href=/app.css></head><body></body></html>"
                .to_owned(),
        );
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);
        runtime.note_discovered_document_owned_blocking_stylesheet_inputs(
            blocking_stylesheet_inputs.iter(),
        );

        let node_id = NodeId::new(first_element_handle(&document, "link").index());
        let stylesheet_url = Url::parse("https://example.com/app.css").unwrap();
        runtime
            .stylesheet_lifecycle
            .fetches
            .enqueue_completion_for_testing(node_id, stylesheet_url, true);

        assert!(
            runtime.wait_for_stylesheet_networking_task_for_test().await,
            "the exact blocking terminal must remain resident in the typed Networking source"
        );
        assert!(
            runtime.apply_next_stylesheet_networking_task_for_test(),
            "the test must claim the same typed task consumed by a live Page"
        );

        assert!(
            runtime.has_all_blocking_stylesheets_resolved(),
            "claiming the typed task must persist the canonical blocking resolution"
        );
    }

    #[test]
    fn stale_connected_stylesheet_network_result_releases_source_owner() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/page").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href=/current.css></head><body></body></html>"
                .to_owned(),
        );
        let link = first_element_handle(&document, "link");
        let stale_url = Url::parse("https://example.com/old.css").unwrap();
        let mut runtime = DocumentRuntime::new(&document);

        runtime
            .stylesheet_lifecycle
            .ready_connected_load_network_results
            .push_back(ConnectedLoadNetworkResult {
                stylesheet_fetch: None,
                blocking_operation: None,
                source_operation: None,
                import_roots: Vec::new(),
                document_url: document.final_url().unwrap().clone(),
                request_url: stale_url.clone(),
                source_owners: vec![link],
                resource_type: SubresourceResourceType::Stylesheet,
                start_unix_millis: Some(1.0),
                origin_clean: true,
                result: Err("stale connected stylesheet result".to_owned()),
            });

        let results = runtime.take_ready_stylesheet_network_results();

        assert_eq!(results.len(), 1);
        let result = results.into_iter().next().unwrap();
        assert_eq!(result.request_url, stale_url);
        assert!(
            result.source_owners.is_empty(),
            "stale connected stylesheet results must not retain a source owner"
        );
    }

    #[tokio::test]
    async fn active_link_load_keeps_physical_observation_separate_from_client_terminal() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/page").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href=/current.css></head><body></body></html>"
                .to_owned(),
        );
        let link = first_element_handle(&document, "link");
        let current_url = Url::parse("https://example.com/current.css").unwrap();
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);

        runtime.queue_initial_connected_style_loads();
        runtime.prime_document_lifecycle_processing();
        let active_load = runtime
            .active_stylesheet_link_client_for_test(link)
            .expect("stylesheet processing should create an owner-bound load");

        runtime
            .stylesheet_lifecycle
            .ready_connected_load_network_results
            .push_back(ConnectedLoadNetworkResult {
                stylesheet_fetch: Some(active_load.fetch().clone()),
                blocking_operation: None,
                source_operation: None,
                import_roots: Vec::new(),
                document_url: document.final_url().unwrap().clone(),
                request_url: current_url.clone(),
                source_owners: vec![link],
                resource_type: SubresourceResourceType::Stylesheet,
                start_unix_millis: Some(1.0),
                origin_clean: true,
                result: Err("current connected stylesheet result".to_owned()),
            });

        let results = runtime.take_ready_stylesheet_network_results();

        assert_eq!(results.len(), 1);
        let result = results.into_iter().next().unwrap();
        assert_eq!(result.request_url, current_url);
        assert!(
            result.source_owners.is_empty(),
            "typed physical observations must not double as stylesheet client delivery"
        );
    }

    #[tokio::test]
    async fn removed_link_rejects_its_detached_load_network_source_owner() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/page").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href=/current.css></head><body></body></html>"
                .to_owned(),
        );
        let link = first_element_handle(&document, "link");
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);

        runtime.queue_initial_connected_style_loads();
        runtime.prime_document_lifecycle_processing();
        let detached_load = runtime
            .active_stylesheet_link_client_for_test(link)
            .expect("active stylesheet load");
        let parent = runtime
            .dom_host()
            .parent_node(link)
            .expect("link should have a parent");
        assert!(runtime.dom_host_mut().remove_child(parent, link));
        drop(runtime.invalidate_style_related_state(link));

        runtime
            .stylesheet_lifecycle
            .ready_connected_load_network_results
            .push_back(ConnectedLoadNetworkResult {
                stylesheet_fetch: Some(detached_load.fetch().clone()),
                blocking_operation: None,
                source_operation: None,
                import_roots: Vec::new(),
                document_url: detached_load.fetch().document_url().clone(),
                request_url: detached_load.request_url().clone(),
                source_owners: vec![link],
                resource_type: SubresourceResourceType::Stylesheet,
                start_unix_millis: Some(1.0),
                origin_clean: true,
                result: Err("detached load result".to_owned()),
            });

        let result = runtime
            .take_ready_stylesheet_network_results()
            .into_iter()
            .next()
            .expect("resource observation result");
        assert!(result.source_owners.is_empty());
    }

    #[tokio::test]
    async fn disabled_link_rejects_its_detached_load_network_source_owner() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/page").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href=/current.css></head><body></body></html>"
                .to_owned(),
        );
        let link = first_element_handle(&document, "link");
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);

        runtime.queue_initial_connected_style_loads();
        runtime.prime_document_lifecycle_processing();
        let detached_load = runtime
            .active_stylesheet_link_client_for_test(link)
            .expect("active stylesheet load");
        assert!(runtime.dom_host_mut().set_attribute(link, "disabled", ""));
        drop(runtime.invalidate_style_related_state(link));
        runtime.queue_connected_style_loads(link);
        runtime.prime_document_lifecycle_processing();
        assert!(
            runtime
                .active_stylesheet_link_client_for_test(link)
                .is_none()
        );

        runtime
            .stylesheet_lifecycle
            .ready_connected_load_network_results
            .push_back(ConnectedLoadNetworkResult {
                stylesheet_fetch: Some(detached_load.fetch().clone()),
                blocking_operation: None,
                source_operation: None,
                import_roots: Vec::new(),
                document_url: detached_load.fetch().document_url().clone(),
                request_url: detached_load.request_url().clone(),
                source_owners: vec![link],
                resource_type: SubresourceResourceType::Stylesheet,
                start_unix_millis: Some(1.0),
                origin_clean: true,
                result: Err("disabled load result".to_owned()),
            });

        let result = runtime
            .take_ready_stylesheet_network_results()
            .into_iter()
            .next()
            .expect("resource observation result");
        assert!(result.source_owners.is_empty());
    }

    #[tokio::test]
    async fn same_url_reprocess_rejects_the_detached_owner_bound_load_object() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/page").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href=/a.css></head><body></body></html>"
                .to_owned(),
        );
        let link = first_element_handle(&document, "link");
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);

        runtime.queue_initial_connected_style_loads();
        runtime.prime_document_lifecycle_processing();
        let first_a_load = runtime
            .active_stylesheet_link_client_for_test(link)
            .expect("first A processing load");

        drop(runtime.invalidate_style_related_state(link));
        assert!(runtime.dom_host_mut().set_attribute(link, "href", "/b.css"));
        runtime.queue_connected_style_loads(link);
        runtime.prime_document_lifecycle_processing();
        let b_load = runtime
            .active_stylesheet_link_client_for_test(link)
            .expect("B processing load");

        drop(runtime.invalidate_style_related_state(link));
        assert!(runtime.dom_host_mut().set_attribute(link, "href", "/a.css"));
        runtime.queue_connected_style_loads(link);
        runtime.prime_document_lifecycle_processing();
        let second_a_load = runtime
            .active_stylesheet_link_client_for_test(link)
            .expect("second A processing load");

        assert!(!super::stylesheet_runtime::StylesheetLinkClient::ptr_eq(
            &first_a_load,
            &b_load
        ));
        assert!(!super::stylesheet_runtime::StylesheetLinkClient::ptr_eq(
            &first_a_load,
            &second_a_load
        ));
        assert_eq!(first_a_load.request_url(), second_a_load.request_url());
        assert!(
            first_a_load.fetch().ptr_eq(second_a_load.fetch()),
            "a new owner processing client should reuse the compatible document resource"
        );
        assert!(
            !runtime.accept_stylesheet_link_client_completion_for_test(link, &first_a_load, true,),
            "an old A load object must not complete the new A processing"
        );
    }

    #[tokio::test]
    async fn linked_stylesheet_request_attribute_reprocess_captures_new_fetch_options() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/page").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href='http://127.0.0.1:9/a.css' crossorigin=anonymous integrity=sha256-first referrerpolicy=no-referrer fetchpriority=low></head><body></body></html>"
                .to_owned(),
        );
        let link = first_element_handle(&document, "link");
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);

        runtime.queue_initial_connected_style_loads();
        runtime.prime_document_lifecycle_processing();
        let first_load = runtime
            .active_stylesheet_link_client_for_test(link)
            .expect("first processing load");
        assert_eq!(
            first_load.fetch().options().cross_origin(),
            Some("anonymous")
        );
        assert_eq!(
            first_load.fetch().options().integrity(),
            Some("sha256-first")
        );

        drop(runtime.invalidate_style_related_state(link));
        assert!(
            runtime
                .dom_host_mut()
                .set_attribute(link, "crossorigin", "use-credentials")
        );
        assert!(
            runtime
                .dom_host_mut()
                .set_attribute(link, "integrity", "sha256-second")
        );
        runtime.queue_connected_style_loads(link);
        runtime.prime_document_lifecycle_processing();
        let second_load = runtime
            .active_stylesheet_link_client_for_test(link)
            .expect("reprocessed load");

        assert!(!super::stylesheet_runtime::StylesheetLinkClient::ptr_eq(
            &first_load,
            &second_load
        ));
        assert!(!first_load.fetch().ptr_eq(second_load.fetch()));
        assert_eq!(
            second_load.fetch().options().cross_origin(),
            Some("use-credentials")
        );
        assert_eq!(
            second_load.fetch().options().integrity(),
            Some("sha256-second")
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn link_blocking_stylesheet_fetch_is_shared_across_document_lifecycle_state() {
        use std::sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        };

        use tokio::{
            io::{AsyncReadExt, AsyncWriteExt},
            net::TcpListener,
            time::{Duration, timeout},
        };

        let hits = Arc::new(AtomicUsize::new(0));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server_hits = Arc::clone(&hits);
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buffer = [0_u8; 1024];
            let _ = socket.read(&mut buffer).await.unwrap();
            server_hits.fetch_add(1, Ordering::SeqCst);
            socket
                .write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Type: text/css\r\nContent-Length: 20\r\nConnection: close\r\n\r\nbody { color: red; }",
                )
                .await
                .unwrap();
        });

        let (document, blocking_stylesheet_inputs) =
            parse_document_with_blocking_stylesheet_inputs(
            Url::parse(&format!("http://{addr}/page")).unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href='/app.css'><script defer src='/app.js'></script></head><body></body></html>".to_owned(),
        );
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);

        runtime.note_discovered_document_owned_blocking_stylesheet_inputs(
            blocking_stylesheet_inputs.iter(),
        );

        let node_id = NodeId::new(first_element_handle(&document, "link").index());
        let stylesheet_url = Url::parse(&format!("http://{addr}/app.css")).unwrap();

        timeout(Duration::from_secs(2), async {
            loop {
                runtime.drain_blocking_stylesheet_completions();
                let shared_resolved = runtime
                    .stylesheet_lifecycle
                    .fetches
                    .status(node_id, &stylesheet_url)
                    .is_some();
                if shared_resolved && runtime.has_all_blocking_stylesheets_resolved() {
                    break;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("stylesheet fetch should resolve");

        assert_eq!(
            hits.load(Ordering::SeqCst),
            1,
            "link stylesheet fetch should be shared between connected-style and document-owned blocker state"
        );

        server.abort();
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn link_stylesheet_fetch_respects_nosniff_mime_blocking() {
        use tokio::{
            io::{AsyncReadExt, AsyncWriteExt},
            net::TcpListener,
            time::{Duration, timeout},
        };

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            const BODY: &str = "body { color: red; }";
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buffer = [0_u8; 1024];
            let _ = socket.read(&mut buffer).await.unwrap();
            socket
                .write_all(
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nX-Content-Type-Options: nosniff\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        BODY.len(),
                        BODY
                    )
                    .as_bytes(),
                )
                .await
                .unwrap();
        });

        let (document, blocking_stylesheet_inputs) =
            parse_document_with_blocking_stylesheet_inputs(
            Url::parse(&format!("http://{addr}/page")).unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href='/app.css'><script defer src='/app.js'></script></head><body></body></html>".to_owned(),
        );
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);

        runtime.note_discovered_document_owned_blocking_stylesheet_inputs(
            blocking_stylesheet_inputs.iter(),
        );

        let node_id = NodeId::new(first_element_handle(&document, "link").index());
        let stylesheet_url = Url::parse(&format!("http://{addr}/app.css")).unwrap();

        let status = timeout(Duration::from_secs(2), async {
            loop {
                runtime.drain_blocking_stylesheet_completions();
                if let Some(status) = runtime
                    .stylesheet_lifecycle
                    .fetches
                    .status(node_id, &stylesheet_url)
                {
                    break status;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("stylesheet fetch should resolve");

        runtime.drain_blocking_stylesheet_completions();
        assert!(
            !status,
            "nosniff text/html stylesheet should fail readiness"
        );
        assert!(
            runtime.has_all_blocking_stylesheets_resolved(),
            "failed stylesheet readiness must unblock script scheduling"
        );

        server.abort();
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn parser_created_style_import_network_results_are_drained() {
        use std::sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        };

        use tokio::{
            io::{AsyncReadExt, AsyncWriteExt},
            net::TcpListener,
            time::{Duration, timeout},
        };

        const STYLESHEET_BODY: &str = "body { color: blue; }";

        let hits = Arc::new(AtomicUsize::new(0));
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server_hits = Arc::clone(&hits);
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buffer = [0_u8; 1024];
            let _ = socket.read(&mut buffer).await.unwrap();
            server_hits.fetch_add(1, Ordering::SeqCst);
            socket
                .write_all(
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/css\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        STYLESHEET_BODY.len(),
                        STYLESHEET_BODY
                    )
                    .as_bytes(),
                )
                .await
                .unwrap();
        });

        let document_url = Url::parse(&format!("http://{addr}/page")).unwrap();
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            document_url.clone(),
            "<!doctype html><html><head><style>@import url('/imported.css');</style><script src='/app.js'></script></head><body></body></html>".to_owned(),
        );
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);
        let script_node_id = NodeId::new(document.script_handles()[0].index());
        let inputs = moli_stylesheet_blocking::collect_document_owned_blocking_stylesheets_before(
            &document,
            script_node_id,
        )
        .into_iter()
        .map(|blocker| crate::DocumentOwnedBlockingStylesheetDiscoveryInput::from(&blocker))
        .collect::<Vec<_>>();
        assert_eq!(
            inputs.len(),
            1,
            "expected one parser-created style import blocker"
        );
        runtime.note_discovered_document_owned_blocking_stylesheet_inputs(inputs.iter());

        let results = timeout(Duration::from_secs(2), async {
            loop {
                let results = runtime.take_ready_stylesheet_network_results();
                if !results.is_empty() {
                    break results;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("parser-created style import should resolve");

        assert_eq!(results.len(), 1);
        let result = results.into_iter().next().unwrap();
        let result_document_url = result.document_url;
        let request_url = result.request_url;
        let source_owners = result.source_owners;
        let result = result.result;
        assert_eq!(result_document_url, document_url);
        assert_eq!(
            request_url,
            Url::parse(&format!("http://{addr}/imported.css")).unwrap()
        );
        assert!(
            source_owners.is_empty(),
            "physical parser-blocking terminals must not carry opportunistic live-owner authority"
        );
        let response = result.expect("stylesheet import should succeed");
        assert_eq!(response.status, 200);
        assert_eq!(response.body_text(), STYLESHEET_BODY);
        assert_eq!(hits.load(Ordering::SeqCst), 1);

        server.abort();
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn parser_created_style_import_respects_nosniff_mime_blocking() {
        use tokio::{
            io::{AsyncReadExt, AsyncWriteExt},
            net::TcpListener,
            time::{Duration, timeout},
        };

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            const BODY: &str = "body { color: blue; }";
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buffer = [0_u8; 1024];
            let _ = socket.read(&mut buffer).await.unwrap();
            socket
                .write_all(
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nX-Content-Type-Options: nosniff\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        BODY.len(),
                        BODY
                    )
                    .as_bytes(),
                )
                .await
                .unwrap();
        });

        let document_url = Url::parse(&format!("http://{addr}/page")).unwrap();
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            document_url.clone(),
            "<!doctype html><html><head><style>@import url('/imported.css');</style><script src='/app.js'></script></head><body></body></html>".to_owned(),
        );
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);
        let script_node_id = NodeId::new(document.script_handles()[0].index());
        let inputs = moli_stylesheet_blocking::collect_document_owned_blocking_stylesheets_before(
            &document,
            script_node_id,
        )
        .into_iter()
        .map(|blocker| crate::DocumentOwnedBlockingStylesheetDiscoveryInput::from(&blocker))
        .collect::<Vec<_>>();
        assert_eq!(
            inputs.len(),
            1,
            "expected one parser-created style import blocker"
        );
        runtime.note_discovered_document_owned_blocking_stylesheet_inputs(inputs.iter());

        let results = timeout(Duration::from_secs(2), async {
            loop {
                let results = runtime.take_ready_stylesheet_network_results();
                if !results.is_empty() {
                    break results;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("parser-created style import should resolve");

        assert_eq!(results.len(), 1);
        let result = results.into_iter().next().unwrap();
        let blocking_operation = result
            .blocking_operation
            .expect("parser-created import should retain its blocking operation");
        let request_url = result.request_url;
        let source_owners = result.source_owners;
        let result = result.result;
        assert_eq!(
            request_url,
            Url::parse(&format!("http://{addr}/imported.css")).unwrap()
        );
        assert!(
            source_owners.is_empty(),
            "an unusable physical terminal must remain separate from its one-shot install authority"
        );
        let response = result.expect("the HTTP response remains a physical network success");
        assert_eq!(response.status, 200);
        assert_eq!(
            runtime
                .stylesheet_lifecycle
                .fetches
                .status_for_blocking_operation(&blocking_operation),
            Some(crate::stylesheet_blocking::StylesheetBlockingStatus::Failed),
            "nosniff text/html must fail stylesheet usability while retaining the HTTP response"
        );
        assert!(
            runtime.has_all_blocking_stylesheets_resolved(),
            "failed import readiness must unblock script scheduling"
        );

        server.abort();
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn connected_style_import_failure_marks_style_load_error() {
        use tokio::{
            io::{AsyncReadExt, AsyncWriteExt},
            net::TcpListener,
            time::{Duration, timeout},
        };

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buffer = [0_u8; 1024];
            let _ = socket.read(&mut buffer).await.unwrap();
            const BODY: &str = "missing";
            socket
                .write_all(
                    format!(
                        "HTTP/1.1 404 Not Found\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        BODY.len(),
                        BODY
                    )
                    .as_bytes(),
                )
                .await
                .unwrap();
        });

        let document_url = Url::parse(&format!("http://{addr}/page")).unwrap();
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            document_url.clone(),
            "<!doctype html><html><head><style>@import url('/missing.css');</style></head><body></body></html>"
                .to_owned(),
        );
        let loader = ResourceRequestClient::new(&FetchConfig::default()).expect("loader");
        let mut runtime = DocumentRuntime::new(&document);
        let document_loader = crate::network::context::DocumentResourceLoader::new(
            loader.clone(),
            crate::network::RendererResourceTaskRunner::from_current_tokio()
                .expect("stylesheet test runtime"),
            crate::network::context::DocumentFetchContext::new(
                crate::native_bridge::WindowDocumentOwner::Frame(
                    super::runtime_core::test_stylesheet_document_owner(),
                ),
                document_url.clone(),
                document_url.clone(),
                moli_url::origin_ascii_serialization(&document_url),
            ),
        );
        runtime.install_standalone_document_resource_loader(&document_loader);
        let style = document
            .document_head_handle()
            .and_then(|head| document.child_nodes(head))
            .and_then(|children| {
                children.into_iter().find(|handle| {
                    document
                        .node(*handle)
                        .and_then(Node::as_element)
                        .is_some_and(|element| element.is_html_element("style"))
                })
            })
            .expect("style handle");

        runtime.queue_initial_connected_style_loads();
        runtime.prime_document_lifecycle_processing();
        assert!(
            timeout(
                Duration::from_secs(2),
                runtime.wait_for_stylesheet_networking_task_for_test()
            )
            .await
            .expect("connected style import should resolve"),
            "the stylesheet Networking source must remain open"
        );
        assert!(
            runtime.apply_ready_stylesheet_networking_tasks_for_test(),
            "the completed import must publish typed Networking work"
        );
        let ready = runtime
            .pop_ready_connected_style_load()
            .expect("the import completion must publish its typed style event");

        assert_eq!(ready.owner(), style);
        assert!(!ready.successful());
        let results = runtime.take_ready_stylesheet_network_results();
        assert_eq!(results.len(), 1);
        let result = results.into_iter().next().unwrap();
        assert_eq!(
            result.request_url,
            Url::parse(&format!("http://{addr}/missing.css")).unwrap()
        );
        let response = result
            .result
            .expect("HTTP failure must retain its physical response");
        assert_eq!(response.status, 404);
        assert_eq!(response.body_text(), "missing");

        server.abort();
    }
