
    use std::{collections::HashSet, sync::Arc};

    use url::Url;

    use crate::stylesheet_blocking::StylesheetFetchOptions;
    use crate::{
        dom::{
            NodeId,
            native::{Element, Node},
        },
        network::ResourceRequestClient,
        parser::HtmlParser,
        types::SubresourceResourceType,
        {
            document_runtime::DocumentProcessingWakeObservation,
            document_script_scheduler::{DocumentScriptExecutionLane, PageOwnedDocumentScriptWork},
            native_bridge::PendingRuntimeBindingCall,
            page_task_queue::{PageTask, PostParsePageOwnedWork},
        },
    };
    use moli_fetch::FetchConfig;

    use super::{
        ConnectedLinkReadinessFetchOptions, ConnectedLoadCompletion, ConnectedLoadNetworkResult,
        ConnectedLoadOperation, ConnectedLoadParameters, ConnectedStyleEventElementKind,
        DocumentRuntime, DomHandle, DomHost, LiveRuntimeDomHost, ParseTimeWakeObservation,
        ParseTimeWakeSource,
    };

    fn first_element_handle(document: &crate::dom::native::NativeDom, tag_name: &str) -> DomHandle {
        let mut stack = vec![document.document_node_id()];
        while let Some(handle) = stack.pop() {
            if document
                .node(handle)
                .and_then(Node::as_element)
                .is_some_and(|element| element.is_html_element(tag_name))
            {
                return handle;
            }
            let mut children = document.child_nodes(handle).unwrap_or_default();
            children.reverse();
            stack.extend(children);
        }
        panic!("expected {tag_name} element in test document")
    }

    fn parse_document_with_blocking_stylesheet_inputs(
        final_url: Url,
        html: impl Into<String>,
    ) -> (
        crate::dom::native::NativeDom,
        Vec<crate::DocumentOwnedBlockingStylesheetDiscoveryInput>,
    ) {
        let (document, _, inputs) =
            crate::parse_html_test_fixture_with_parser_outputs(final_url, html.into());
        (document, inputs)
    }

    fn preload_load_parameters(url: Url) -> ConnectedLoadParameters {
        ConnectedLoadParameters::PreloadLikeLink {
            url,
            options: Arc::new(ConnectedLinkReadinessFetchOptions {
                resource_type: SubresourceResourceType::Stylesheet,
                request_resource_type: Some(moli_fetch::RequestResourceType::CssStyleSheet),
                script_fetch_metadata: None,
                request_mode: moli_fetch::RequestMode::NoCors,
                credentials_mode: moli_fetch::RequestCredentialsMode::Include,
                fetch_priority_hint: None,
                link_preload: true,
                link_fetch_options: StylesheetFetchOptions::default(),
            }),
        }
    }

    #[test]
    fn live_runtime_dom_host_forwards_the_canonical_document_base_url() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.test/path/page.html").unwrap(),
            "<!doctype html><html><head><base href=\"/assets/\"></head></html>".to_owned(),
        );
        let host = LiveRuntimeDomHost::from_dom_host(DomHost::from_dom(document));
        let expected = Url::parse("https://example.test/assets/").unwrap();

        assert_eq!(
            <LiveRuntimeDomHost as crate::planning::ParserPlanningReadView>::document_base_url_clone(
                &host,
            ),
            Some(expected.clone())
        );
        assert_eq!(
            <LiveRuntimeDomHost as crate::stylesheet_blocking::StylesheetBlockingReadView>::document_base_url_clone(
                &host,
            ),
            Some(expected)
        );
    }

    #[test]
    fn dom_host_builds_from_parsed_document_and_updates_text_content() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body><main>seed</main></body></html>".to_owned(),
        );
        let mut host = DomHost::from_dom(document.clone());
        let body_handle = document.document_body_handle().expect("body handle");
        let div_handle = host.create_element("div");

        assert!(host.set_attribute(div_handle, "data-kind", "native"));
        assert!(host.set_text_content(div_handle, "child"));
        assert!(host.append_child(body_handle, div_handle));
        assert_eq!(
            host.get_attribute(div_handle, "data-kind"),
            Some("native".to_owned())
        );
        assert_eq!(host.text_content(body_handle).as_deref(), Some("seedchild"));
    }

    #[test]
    fn live_runtime_dom_host_direct_borrow_does_not_block_runtime_access() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body><main>seed</main></body></html>".to_owned(),
        );
        let mut live = LiveRuntimeDomHost::from_dom_host(DomHost::from_dom(document));
        let document_handle = live.document_handle();

        let child = live.create_element("div");

        assert!(live.append_child(document_handle, child));
        assert_eq!(live.borrow_mut().document_handle(), document_handle);
    }

    #[test]
    fn parser_reentry_state_tracks_script_pause_insertion_and_dynamic_markup() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::from_document(document);
        let document_handle = runtime.document_handle();

        assert_eq!(runtime.parser_script_nesting_level(), 0);
        assert_eq!(runtime.parser_pause_depth(), 0);
        assert_eq!(runtime.parser_insertion_session_depth(), 0);
        assert!(!runtime.is_parser_paused_for_reentry());
        assert!(!runtime.is_parser_insertion_session_active());
        assert!(!runtime.has_throw_on_dynamic_markup_insertion_counter(document_handle));
        assert!(runtime.should_checkpoint_before_parser_custom_element_constructor());
        {
            let _outer = runtime.enter_parser_script_nesting();
            assert_eq!(runtime.parser_script_nesting_level(), 1);
            assert!(!runtime.should_checkpoint_before_parser_custom_element_constructor());
            {
                let _inner = runtime.enter_parser_script_nesting();
                assert_eq!(runtime.parser_script_nesting_level(), 2);
                assert!(!runtime.should_checkpoint_before_parser_custom_element_constructor());
            }
            assert_eq!(runtime.parser_script_nesting_level(), 1);
            assert!(!runtime.should_checkpoint_before_parser_custom_element_constructor());
        }
        assert_eq!(runtime.parser_script_nesting_level(), 0);
        assert!(runtime.should_checkpoint_before_parser_custom_element_constructor());

        {
            let _pause = runtime.enter_parser_pause();
            assert_eq!(runtime.parser_pause_depth(), 1);
            assert!(runtime.is_parser_paused_for_reentry());
            assert!(runtime.should_checkpoint_before_parser_custom_element_constructor());
            {
                let _nested_pause = runtime.enter_parser_pause();
                assert_eq!(runtime.parser_pause_depth(), 2);
                assert!(runtime.is_parser_paused_for_reentry());
            }
            assert_eq!(runtime.parser_pause_depth(), 1);
        }
        assert_eq!(runtime.parser_pause_depth(), 0);
        assert!(!runtime.is_parser_paused_for_reentry());

        {
            let _session = runtime.enter_parser_insertion_session();
            assert_eq!(runtime.parser_insertion_session_depth(), 1);
            assert!(runtime.is_parser_insertion_session_active());
            assert!(runtime.should_checkpoint_before_parser_custom_element_constructor());
            {
                let _nested_session = runtime.enter_parser_insertion_session();
                assert_eq!(runtime.parser_insertion_session_depth(), 2);
                assert!(runtime.is_parser_insertion_session_active());
            }
            assert_eq!(runtime.parser_insertion_session_depth(), 1);
        }
        assert_eq!(runtime.parser_insertion_session_depth(), 0);
        assert!(!runtime.is_parser_insertion_session_active());

        runtime.enter_throw_on_dynamic_markup_insertion(document_handle);
        assert!(runtime.has_throw_on_dynamic_markup_insertion_counter(document_handle));
        runtime.enter_throw_on_dynamic_markup_insertion(document_handle);
        assert!(runtime.has_throw_on_dynamic_markup_insertion_counter(document_handle));
        runtime.exit_throw_on_dynamic_markup_insertion(document_handle);
        assert!(runtime.has_throw_on_dynamic_markup_insertion_counter(document_handle));
        runtime.exit_throw_on_dynamic_markup_insertion(document_handle);
        assert!(!runtime.has_throw_on_dynamic_markup_insertion_counter(document_handle));
    }

    #[test]
    fn structural_mutation_guard_tracks_nested_raw_tree_splices() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::from_document(document);

        assert!(!runtime.is_structural_mutation_active());
        {
            let _outer = runtime.enter_structural_mutation();
            assert!(runtime.is_structural_mutation_active());
            {
                let _inner = runtime.enter_structural_mutation();
                assert!(runtime.is_structural_mutation_active());
            }
            assert!(runtime.is_structural_mutation_active());
        }
        assert!(!runtime.is_structural_mutation_active());

        let body = runtime
            .dom_host
            .document_body_handle()
            .expect("body handle");
        let child = runtime.dom_host_mut().create_element("div");
        let effects = runtime.append_child_effects_in_structural_scope(body, child);
        assert!(effects.did_change());
        assert!(!runtime.is_structural_mutation_active());
    }

    #[test]
    fn parser_runtime_dom_owner_allows_nested_steps_on_same_document_incarnation() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body><main>seed</main></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::from_document(document);

        runtime.begin_dom_host_parse_step();
        let outer_incarnation = runtime.active_parser_step_document_incarnation();
        runtime.begin_dom_host_parse_step();
        assert_eq!(
            runtime.active_parser_step_document_incarnation(),
            outer_incarnation
        );
        assert_eq!(runtime.active_parser_step_depth(), Some(2));

        runtime.finish_dom_host_parse_step();
        assert_eq!(
            runtime.active_parser_step_document_incarnation(),
            outer_incarnation
        );
        assert_eq!(runtime.active_parser_step_depth(), Some(1));
        runtime.finish_dom_host_parse_step();

        assert_eq!(runtime.active_parser_step_document_incarnation(), None);
        assert_eq!(runtime.active_parser_step_depth(), None);
    }

    #[test]
    #[should_panic(expected = "current Document incarnation")]
    fn parser_runtime_dom_owner_rejects_document_replacement() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body><main>seed</main></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::from_document(document);

        runtime.begin_dom_host_parse_step();
        runtime.open_document();
        runtime.parser_runtime_dom_node_exists(runtime.document_handle());
    }

    #[test]
    fn dom_host_updates_tree_navigation_and_contains_relations() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body><main id=one>one</main><main id=two>two</main></body></html>"
                .to_owned(),
        );
        let mut host = DomHost::from_dom(document.clone());
        let body_handle = document.document_body_handle().expect("body handle");
        let children = host.child_nodes(body_handle).expect("body children");
        let first = children[0];
        let second = children[1];
        let inserted = host.create_element("aside");

        assert_eq!(
            host.node(body_handle).and_then(Node::owner_document),
            Some(host.document_handle())
        );
        assert_eq!(
            host.node(first).and_then(Node::parent_node),
            Some(body_handle)
        );
        assert_eq!(
            host.node(body_handle).and_then(Node::first_child),
            Some(first)
        );
        assert_eq!(
            host.node(body_handle).and_then(Node::last_child),
            Some(second)
        );
        assert_eq!(host.node(first).and_then(Node::next_sibling), Some(second));
        assert_eq!(host.node(second).and_then(Node::prev_sibling), Some(first));
        assert!(
            host.node(body_handle)
                .is_some_and(|node| node.contains(host.dom(), second))
        );
        assert!(
            host.node(first)
                .is_some_and(|node| node.contains(host.dom(), first))
        );

        assert!(host.insert_before(body_handle, inserted, Some(second)));
        assert_eq!(
            host.node(first).and_then(Node::next_sibling),
            Some(inserted)
        );
        assert_eq!(
            host.node(second).and_then(Node::prev_sibling),
            Some(inserted)
        );
        assert_eq!(
            host.child_nodes(body_handle)
                .expect("updated body children"),
            vec![first, inserted, second]
        );

        assert!(host.remove_child(body_handle, inserted));
        assert_eq!(
            host.child_nodes(body_handle)
                .expect("body children after removal"),
            vec![first, second]
        );
        assert_eq!(host.node(inserted).and_then(Node::parent_node), None);
        assert!(
            !host
                .node(inserted)
                .is_some_and(|node| node.contains(host.dom(), first))
        );
    }

    #[test]
    fn dom_host_reports_unified_mutation_effects() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body></body></html>".to_owned(),
        );
        let mut host = DomHost::from_dom(document.clone());
        let body_handle = document.document_body_handle().expect("body handle");
        let fragment = host.create_document_fragment();
        let script = host.create_element("script");

        let insert_script = host.append_child_effects(fragment, script);
        assert!(insert_script.did_change());
        assert!(insert_script.scripts().connected_roots().is_empty());
        assert_eq!(insert_script.scripts().updated_nodes(), &[script]);
        assert_eq!(insert_script.scripts().prepare_triggers().len(), 1);
        assert_eq!(
            insert_script.scripts().prepare_triggers()[0].handle(),
            script
        );
        assert!(insert_script.tree().disconnected_roots().is_empty());

        let connect_fragment = host.append_child_effects(body_handle, fragment);
        assert!(connect_fragment.did_change());
        assert!(connect_fragment.scripts().connected_roots().is_empty());
        assert_eq!(connect_fragment.scripts().updated_nodes(), &[script]);
        assert_eq!(connect_fragment.scripts().prepare_triggers().len(), 1);
        assert_eq!(
            connect_fragment.scripts().prepare_triggers()[0].handle(),
            script
        );
        assert!(connect_fragment.tree().disconnected_roots().is_empty());

        let update_script = host.set_attribute_effects(script, "src", "/dynamic.js");
        assert!(update_script.did_change());
        assert!(update_script.scripts().connected_roots().is_empty());
        assert_eq!(update_script.scripts().updated_nodes(), &[script]);
        assert_eq!(update_script.scripts().prepare_triggers().len(), 1);
        assert_eq!(
            update_script.scripts().prepare_triggers()[0].handle(),
            script
        );

        let disconnect_script = host.remove_child_effects(body_handle, script);
        assert!(disconnect_script.did_change());
        assert!(disconnect_script.scripts().connected_roots().is_empty());
        assert!(disconnect_script.scripts().updated_nodes().is_empty());
        assert!(disconnect_script.scripts().prepare_triggers().is_empty());
        assert_eq!(disconnect_script.tree().disconnected_roots(), &[script]);
    }

    #[test]
    fn dom_host_uses_connected_script_roots_only_for_non_script_subtrees() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body></body></html>".to_owned(),
        );
        let mut host = DomHost::from_dom(document.clone());
        let body_handle = document.document_body_handle().expect("body handle");
        let wrapper = host.create_element("div");
        let script = host.create_element("script");

        let insert_script = host.append_child_effects(wrapper, script);
        assert!(insert_script.scripts().connected_roots().is_empty());
        assert_eq!(insert_script.scripts().prepare_triggers().len(), 1);
        assert_eq!(
            insert_script.scripts().prepare_triggers()[0].handle(),
            script
        );

        let connect_wrapper = host.append_child_effects(body_handle, wrapper);
        assert_eq!(connect_wrapper.scripts().connected_roots(), &[wrapper]);
        assert!(connect_wrapper.scripts().prepare_triggers().is_empty());
    }

    #[test]
    fn dom_host_scans_connected_shadow_trees_for_scripts() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body></body></html>".to_owned(),
        );
        let mut host = DomHost::from_dom(document.clone());
        let body_handle = document.document_body_handle().expect("body handle");
        let shadow_host = host.create_element("div");
        let shadow_root = host
            .attach_shadow_root(shadow_host, "open")
            .expect("shadow root");
        let script = host.create_element("script");

        let insert_script = host.append_child_effects(shadow_root, script);
        assert!(insert_script.did_change());
        assert_eq!(insert_script.scripts().prepare_triggers().len(), 1);
        assert_eq!(
            insert_script.scripts().prepare_triggers()[0].handle(),
            script
        );

        let connect_host = host.append_child_effects(body_handle, shadow_host);
        assert_eq!(connect_host.scripts().connected_roots(), &[shadow_host]);
        assert_eq!(host.connected_script_handles(shadow_host), vec![script]);
    }

    #[test]
    fn dom_host_flattens_nested_slot_fallback_without_losing_siblings() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body></body></html>".to_owned(),
        );
        let mut host = DomHost::from_dom(document.clone());
        let body_handle = document.document_body_handle().expect("body handle");
        let shadow_host = host.create_element("section");
        assert!(host.append_child(body_handle, shadow_host));

        let shadow_root = host
            .attach_shadow_root(shadow_host, "open")
            .expect("shadow root");
        let outer_slot = host.create_element("slot");
        let inner_slot = host.create_element("slot");
        let fallback_text = host.create_text_node("hello");
        let fallback_span = host.create_element("span");

        assert!(host.append_child(shadow_root, outer_slot));
        assert!(host.append_child(outer_slot, inner_slot));
        assert!(host.append_child(inner_slot, fallback_text));
        assert!(host.append_child(outer_slot, fallback_span));

        assert_eq!(
            host.assigned_nodes_for_slot_with_options(outer_slot, false),
            Vec::new()
        );
        assert_eq!(
            host.assigned_nodes_for_slot_with_options(outer_slot, true),
            vec![fallback_text, fallback_span]
        );
        assert_eq!(
            host.assigned_nodes_for_slot_with_options(inner_slot, false),
            Vec::new()
        );
        assert_eq!(
            host.assigned_nodes_for_slot_with_options(inner_slot, true),
            vec![fallback_text]
        );
    }

    #[test]
    fn dom_host_slot_mutation_effects_mark_old_and_new_slots() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body></body></html>".to_owned(),
        );
        let mut host = DomHost::from_dom(document.clone());
        let body_handle = document.document_body_handle().expect("body handle");
        let shadow_host = host.create_element("section");
        assert!(host.append_child(body_handle, shadow_host));

        let shadow_root = host
            .attach_shadow_root(shadow_host, "open")
            .expect("shadow root");
        let slot_a = host.create_element("slot");
        let slot_b = host.create_element("slot");
        let child = host.create_element("div");

        assert!(host.set_attribute(slot_a, "name", "a"));
        assert!(host.set_attribute(slot_b, "name", "b"));
        assert!(host.append_child(shadow_root, slot_a));
        assert!(host.append_child(shadow_root, slot_b));
        assert!(host.set_attribute(child, "slot", "a"));

        let insert_effects = host.append_child_effects(shadow_host, child);
        assert_eq!(insert_effects.slots().changed_slots(), &[slot_a]);
        assert_eq!(host.assigned_slot_for_node(child), Some(slot_a));

        let retarget_effects = host.set_attribute_effects(child, "slot", "b");
        let retargeted: HashSet<_> = retarget_effects
            .slots()
            .changed_slots()
            .iter()
            .map(|handle| handle.index())
            .collect();
        assert_eq!(retargeted, HashSet::from([slot_a.index(), slot_b.index()]));
        assert_eq!(host.assigned_slot_for_node(child), Some(slot_b));

        let remove_effects = host.remove_child_effects(shadow_host, child);
        assert_eq!(remove_effects.slots().changed_slots(), &[slot_b]);
        assert_eq!(host.assigned_slot_for_node(child), None);
    }

    #[test]
    fn dom_host_move_effects_mark_shadow_slot_changes() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body></body></html>".to_owned(),
        );
        let mut host = DomHost::from_dom(document.clone());
        let body_handle = document.document_body_handle().expect("body handle");
        let shadow_host = host.create_element("section");
        assert!(host.append_child(body_handle, shadow_host));

        let shadow_root = host
            .attach_shadow_root(shadow_host, "open")
            .expect("shadow root");
        let slot = host.create_element("slot");
        let slottable = host.create_element("p");
        assert!(host.set_attribute(slot, "name", "content"));
        assert!(host.set_attribute(slottable, "slot", "content"));
        assert!(host.append_child(shadow_root, slot));
        assert!(host.append_child(shadow_host, slottable));
        assert_eq!(
            host.assigned_nodes_for_slot_with_options(slot, false),
            vec![slottable]
        );

        let move_out_effects = host.insert_before_effects(body_handle, slottable, None);
        assert_eq!(move_out_effects.slots().changed_slots(), &[slot]);
        assert_eq!(
            host.assigned_nodes_for_slot_with_options(slot, false),
            Vec::new()
        );

        let move_in_effects = host.insert_before_effects(shadow_host, slottable, None);
        assert_eq!(move_in_effects.slots().changed_slots(), &[slot]);
        assert_eq!(
            host.assigned_nodes_for_slot_with_options(slot, false),
            vec![slottable]
        );

        let fallback = host.create_element("span");
        assert!(host.append_child(shadow_root, fallback));
        let fallback_in_effects = host.insert_before_effects(slot, fallback, None);
        assert_eq!(fallback_in_effects.slots().changed_slots(), &[slot]);

        let fallback_out_effects = host.insert_before_effects(shadow_root, fallback, None);
        assert_eq!(fallback_out_effects.slots().changed_slots(), &[slot]);

        let slot_out_effects = host.insert_before_effects(body_handle, slot, None);
        assert_eq!(slot_out_effects.slots().changed_slots(), &[slot]);

        let slot_in_effects = host.insert_before_effects(shadow_root, slot, None);
        assert_eq!(slot_in_effects.slots().changed_slots(), &[slot]);
    }

    #[test]
    fn document_runtime_replace_live_document_preserves_shadow_root_bindings() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let body_handle = document.document_body_handle().expect("body handle");
        let shadow_host = runtime.dom_host_mut().create_element("section");
        assert!(
            runtime
                .dom_host_mut()
                .append_child(body_handle, shadow_host)
        );

        let shadow_root = runtime
            .dom_host_mut()
            .attach_shadow_root(shadow_host, "open")
            .expect("shadow root");
        let shadow_child = runtime.dom_host_mut().create_element("span");
        assert!(
            runtime
                .dom_host_mut()
                .append_child(shadow_root, shadow_child)
        );

        let parser_snapshot = runtime.snapshot_document();
        runtime.replace_live_document(&parser_snapshot);

        assert_eq!(
            runtime.dom_host().shadow_root_handle(shadow_host),
            Some(shadow_root)
        );
        assert_eq!(
            runtime
                .dom_host()
                .child_handles(shadow_root)
                .collect::<Vec<_>>(),
            vec![shadow_child]
        );
    }

    #[test]
    fn document_runtime_replace_live_document_preserves_script_already_started() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head><script src=\"/app.js\"></script></head><body></body></html>"
                .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let script = document
            .script_handles()
            .first()
            .copied()
            .expect("parser-created script handle");

        assert!(
            runtime
                .dom_host_mut()
                .set_script_already_started(script, true),
            "live runtime should allow marking parser-created script as already-started"
        );
        let replacement_document = document.clone();
        runtime.replace_live_document(&replacement_document);

        assert!(
            runtime
                .snapshot_document()
                .node(script)
                .and_then(|node| node.as_element())
                .is_some_and(|element| element.script_already_started()),
            "document replacement should preserve runtime-owned already-started state"
        );
    }

    #[test]
    fn document_runtime_can_mark_script_already_started_by_node_id() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head><script src=\"/app.js\"></script></head><body></body></html>"
                .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let script = document
            .script_handles()
            .first()
            .copied()
            .expect("parser-created script handle");
        let node_id = NodeId::new(script.index());

        assert!(
            runtime.mark_script_already_started_by_node_id(node_id),
            "marking by node id should resolve the live runtime script handle"
        );
        assert!(
            runtime
                .snapshot_document()
                .node(script)
                .and_then(|node| node.as_element())
                .is_some_and(|element| element.script_already_started()),
            "marking by node id should project into the live DOM snapshot"
        );
    }

    #[test]
    fn document_runtime_sets_parser_script_force_async_like_chrome() {
        let parser = HtmlParser::SCRIPTING_ENABLED;
        let document = parser.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head><script></script><script async></script></head><body></body></html>"
                .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let parser_scripts = document.script_handles();
        let parser_script = parser_scripts
            .first()
            .copied()
            .expect("parser-created script handle");
        let parser_async_script = parser_scripts
            .get(1)
            .copied()
            .expect("parser-created async script handle");
        let dynamic_script = runtime.dom_host_mut().create_element("script");

        assert!(
            !runtime
                .dom_host()
                .node(parser_script)
                .and_then(Node::as_element)
                .is_some_and(Element::script_async)
        );
        assert!(
            runtime
                .dom_host()
                .node(parser_async_script)
                .and_then(Node::as_element)
                .is_some_and(Element::script_async)
        );
        assert!(
            runtime
                .dom_host()
                .node(dynamic_script)
                .and_then(Node::as_element)
                .is_some_and(Element::script_async)
        );
    }
