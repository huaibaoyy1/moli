
#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::{cell::RefCell, rc::Rc};

    use url::Url;

    use crate::module_runtime::{ModuleKind, ModuleMapKey};
    use crate::{
        dom::{
            NodeId,
            native::{DocumentReadyState, NativeDom, Node},
        },
        parser::HtmlParser,
        {
            document_runtime::{
                DocumentProcessingAction, PostParseOwnerDriverStep,
                parser_prepared_script_page_owned_work,
            },
            document_script_scheduler::{DocumentScriptExecutionLane, PageOwnedDocumentScriptWork},
            page_task_queue::{PageTask, PostParseLifecycleWork, PostParsePageOwnedWork},
            planning::{ScriptSource, SharedScriptSourceLoad},
            types::{ScriptKind, ScriptMode, ScriptRun, ScriptSkipReason, ScriptSourceKind},
        },
    };

    use super::{
        CurrentScriptContextSpec, DocumentRuntime, DomHandle, ParserConnectedScriptBridge,
        PostParsePageTaskPopBlocker,
    };

    const MODULEPRELOAD_AS_MATRIX_GOOD_VALUES: &[&str] = &[
        "",
        "invalid-dest",
        "sCrIpT",
        "style",
        "json",
        "text",
        "audioworklet",
        "paintworklet",
        "script",
        "serviceworker",
        "sharedworker",
        "worker",
    ];

    const MODULEPRELOAD_AS_MATRIX_BAD_VALUES: &[&str] = &[
        "audio",
        "document",
        "embed",
        "font",
        "frame",
        "iframe",
        "image",
        "manifest",
        "object",
        "report",
        "track",
        "video",
        "webidentity",
        "xslt",
        "fetch",
        "iMaGe",
    ];

    #[test]
    fn parser_insertion_context_does_not_require_current_script() {
        let url = Url::parse("https://example.com/").unwrap();
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            url.clone(),
            "<!doctype html><html><body></body></html>".to_owned(),
        );
        let stream = Rc::new(RefCell::new(
            HtmlParser::SCRIPTING_ENABLED.start_document(url),
        ));
        let mut runtime = DocumentRuntime::new(&document);

        runtime.set_current_script_context(CurrentScriptContextSpec {
            handle: None,
            parser_write_insertion_point_active: true,
            parser_bridge: Some(ParserConnectedScriptBridge::for_stream(&stream)),
        });

        assert_eq!(runtime.current_script_handle(), None);
        assert!(runtime.has_active_parser_write_insertion_point());
        assert!(runtime.current_parser_bridge().is_some());
    }

    fn modulepreload_as_matrix_markup(base_href: &str) -> String {
        let mut markup = format!("<!doctype html><html><head><base href='{base_href}'>");
        for value in MODULEPRELOAD_AS_MATRIX_GOOD_VALUES
            .iter()
            .chain(MODULEPRELOAD_AS_MATRIX_BAD_VALUES)
            .enumerate()
        {
            let (index, value) = value;
            let slug = if value.is_empty() {
                format!("{index}-empty")
            } else {
                format!("{index}-{}", value.to_ascii_lowercase())
            };
            let href = match *value {
                "style" => format!("{slug}.css"),
                "json" => format!("{slug}.json"),
                "text" => format!("{slug}.txt"),
                _ => format!("{slug}.js"),
            };
            markup.push_str(&format!(
                "<link rel='modulepreload' href='{href}' as='{value}'>"
            ));
        }
        markup.push_str("</head><body></body></html>");
        markup
    }

    fn parser_modulepreload_link_handles(runtime: &DocumentRuntime) -> Vec<DomHandle> {
        let mut handles = Vec::new();
        let mut stack = vec![runtime.dom_host.document_node_id()];
        while let Some(handle) = stack.pop() {
            let mut children = runtime.dom_host.child_handles(handle).collect::<Vec<_>>();
            children.reverse();
            stack.extend(children);
            if runtime
                .dom_host
                .node(handle)
                .and_then(Node::as_element)
                .is_some_and(|element| crate::modulepreload::modulepreload_href(element).is_some())
            {
                handles.push(handle);
            }
        }
        handles
    }

    fn prepared_script(position: usize, mode: ScriptMode) -> crate::planning::PreparedScript {
        crate::planning::PreparedScript {
            position,
            node_id: NodeId::new(position + 1),
            kind: ScriptKind::Classic,
            mode,
            source_kind: ScriptSourceKind::External,
            fetch_metadata: crate::planning::ScriptFetchMetadata::default(),
            source: ScriptSource::External,
            url: Url::parse(&format!("https://example.com/{position}.js")).unwrap(),
            base_url: Url::parse(&format!("https://example.com/{position}.js")).unwrap(),
            initiator_url: Url::parse("https://example.com/index.html").unwrap(),
            host_script_handle: None,
        }
    }

    fn post_parse_script_waiting_for_source(
        lane: DocumentScriptExecutionLane,
        script: crate::planning::PreparedScript,
        source_load: SharedScriptSourceLoad,
    ) -> PostParsePageOwnedWork {
        PostParsePageOwnedWork::document_script_work_with_blocking_signatures(
            PageOwnedDocumentScriptWork::script_waiting_for_source(lane, script, source_load),
            HashSet::new(),
        )
    }

    fn parser_owned_script_work(position: usize) -> PostParsePageOwnedWork {
        parser_prepared_script_page_owned_work(
            prepared_script(position, ScriptMode::Normal),
            Default::default(),
        )
    }

    fn skipped_script_run(position: usize) -> ScriptRun {
        ScriptRun::skipped(
            NodeId::new(position + 1),
            ScriptKind::Classic,
            ScriptMode::Normal,
            ScriptSourceKind::Inline,
            Url::parse(&format!("https://example.com/{position}.js")).unwrap(),
            ScriptSkipReason::NotInMainDocument,
        )
    }

    fn lifecycle_work(work: PostParseLifecycleWork) -> PostParsePageOwnedWork {
        PostParsePageOwnedWork::lifecycle_work(work)
    }

    fn is_parser_blocking_document_script_action(
        action: &DocumentProcessingAction,
        position: usize,
    ) -> bool {
        matches!(
            action,
            DocumentProcessingAction::PostParsePageOwnedWork(work)
                if work
                    .as_script()
                    .is_some_and(|script| script.position == position)
        )
    }

    #[test]
    #[cfg(feature = "devtools-protocol")]
    fn runtime_binding_queue_is_drained_once() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head></head><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);

        runtime.absorb_runtime_binding_calls(vec![
            crate::protocol_types::PendingRuntimeBindingCall {
                source: crate::protocol_types::RuntimeBindingCallSourceIdentity::new(1, 1),
                name: "testBinding".to_owned(),
                payload: "payload".to_owned(),
                execution_context_id: 1,
            },
        ]);

        assert_eq!(runtime.pending_runtime_binding_call_count(), 1);

        let calls = runtime.take_runtime_binding_calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(runtime.pending_runtime_binding_call_count(), 0);
    }

    #[test]
    fn document_replacement_parser_blocker_tracks_the_actual_input_stream() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head></head><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);

        assert!(!runtime.document_replacement_parser_is_blocked());
        runtime.open_document();
        assert!(runtime.document_replacement_parser_is_blocked());
        assert!(runtime.host_document_mut().close_live_document_stream());
        assert!(!runtime.document_replacement_parser_is_blocked());

        runtime.set_document_ready_state(DocumentReadyState::Complete);
        assert!(!runtime.host_document_mut().close_live_document_stream());
        assert_eq!(
            runtime.host_document().ready_state(),
            DocumentReadyState::Complete,
            "repeated document.close must not rewind an already closed input stream"
        );
    }

    #[test]
    fn parser_discovered_modulepreloads_use_as_module_type_for_keys() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/pages/index.html").unwrap(),
            concat!(
                "<!doctype html><html><head>",
                "<base href='https://cdn.example/assets/'>",
                "<link rel='modulepreload' href='shared' as='script'>",
                "<link rel='modulepreload' href='audio-worklet.js' as='audioworklet'>",
                "<link rel='modulepreload' href='paint-worklet.js' as='paintworklet'>",
                "<link rel='modulepreload' href='service-worker.js' as='serviceworker'>",
                "<link rel='modulepreload' href='shared-worker.js' as='sharedworker'>",
                "<link rel='modulepreload' href='worker.js' as='worker'>",
                "<link rel='modulepreload' href='normalized.js' as='invalid-dest'>",
                "<link rel='modulepreload' href='shared' as='json'>",
                "<link rel='modulepreload' href='style.css' as='style'>",
                "<link rel='modulepreload' href='data.txt' as='text'>",
                "<link rel='modulepreload' href='invalid.bin' as='image'>",
                "</head><body></body></html>",
            )
            .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);

        let handles = parser_modulepreload_link_handles(&runtime);
        let (requests, warnings, link_error_tasks) = runtime
            .accept_parser_discovered_modulepreload_links(handles)
            .into_parts();
        let mut keys = requests
            .into_iter()
            .map(|request| request.module_key().clone())
            .collect::<Vec<_>>();
        keys.sort_by(|left, right| {
            left.url()
                .as_str()
                .cmp(right.url().as_str())
                .then_with(|| format!("{:?}", left.kind()).cmp(&format!("{:?}", right.kind())))
        });

        assert_eq!(keys.len(), 10);
        assert_eq!(
            warnings,
            vec!["<link rel=modulepreload> has an invalid `as` value image".to_owned()]
        );
        assert_eq!(link_error_tasks, 1);
        assert!(keys.contains(&ModuleMapKey::java_script(
            Url::parse("https://cdn.example/assets/shared").unwrap()
        )));
        for path in [
            "audio-worklet.js",
            "paint-worklet.js",
            "service-worker.js",
            "shared-worker.js",
            "worker.js",
            "normalized.js",
        ] {
            assert!(keys.contains(&ModuleMapKey::java_script(
                Url::parse(&format!("https://cdn.example/assets/{path}")).unwrap()
            )));
        }
        assert!(keys.contains(&ModuleMapKey::json_with_attributes(
            Url::parse("https://cdn.example/assets/shared").unwrap(),
            crate::module_runtime::ModuleAttributesKey::from_pairs(vec![(
                "type".to_owned(),
                "json".to_owned(),
            )]),
        )));
        assert!(keys.contains(&ModuleMapKey::modulepreload_text(
            Url::parse("https://cdn.example/assets/data.txt").unwrap(),
        )));
        assert!(keys.contains(&ModuleMapKey::css_with_attributes(
            Url::parse("https://cdn.example/assets/style.css").unwrap(),
            crate::module_runtime::ModuleAttributesKey::from_pairs(vec![(
                "type".to_owned(),
                "css".to_owned(),
            )]),
        )));
        assert!(
            !keys
                .iter()
                .any(|key| key.url().as_str().contains("invalid"))
        );
        assert!(
            keys.iter()
                .any(|key| matches!(key.kind(), ModuleKind::Json))
        );
    }

    #[test]
    fn parser_discovered_modulepreload_as_values_match_wpt_matrix() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/pages/index.html").unwrap(),
            modulepreload_as_matrix_markup("https://cdn.example/assets/"),
        );
        let mut runtime = DocumentRuntime::new(&document);

        let handles = parser_modulepreload_link_handles(&runtime);
        let (requests, warnings, link_error_tasks) = runtime
            .accept_parser_discovered_modulepreload_links(handles)
            .into_parts();
        let keys = requests
            .iter()
            .map(|request| request.module_key().clone())
            .collect::<Vec<_>>();

        assert_eq!(keys.len(), MODULEPRELOAD_AS_MATRIX_GOOD_VALUES.len());
        assert_eq!(warnings.len(), MODULEPRELOAD_AS_MATRIX_BAD_VALUES.len());
        assert_eq!(link_error_tasks, MODULEPRELOAD_AS_MATRIX_BAD_VALUES.len());
        assert!(keys.contains(&ModuleMapKey::java_script(
            Url::parse("https://cdn.example/assets/1-invalid-dest.js").unwrap()
        )));
        assert!(keys.contains(&ModuleMapKey::java_script(
            Url::parse("https://cdn.example/assets/8-script.js").unwrap()
        )));
        assert!(keys.contains(&ModuleMapKey::java_script(
            Url::parse("https://cdn.example/assets/11-worker.js").unwrap()
        )));
        assert!(keys.contains(&ModuleMapKey::json_with_attributes(
            Url::parse("https://cdn.example/assets/4-json.json").unwrap(),
            crate::module_runtime::ModuleAttributesKey::from_pairs(vec![(
                "type".to_owned(),
                "json".to_owned(),
            )]),
        )));
        assert!(keys.contains(&ModuleMapKey::css_with_attributes(
            Url::parse("https://cdn.example/assets/3-style.css").unwrap(),
            crate::module_runtime::ModuleAttributesKey::from_pairs(vec![(
                "type".to_owned(),
                "css".to_owned(),
            )]),
        )));
        assert!(keys.contains(&ModuleMapKey::modulepreload_text(
            Url::parse("https://cdn.example/assets/5-text.txt").unwrap(),
        )));
        assert!(
            warnings
                .iter()
                .filter(|warning| warning.as_str()
                    == "<link rel=modulepreload> has an invalid `as` value image")
                .count()
                >= 2,
            "image and iMaGe should both be rejected as known non-script-like destinations"
        );
    }

    #[test]
    fn parser_discovered_modulepreload_invalid_as_warns_each_link_once() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/pages/index.html").unwrap(),
            concat!(
                "<!doctype html><html><head>",
                "<link rel='modulepreload' href='bad.bin' as='image'>",
                "<link rel='modulepreload' href='bad.bin' as='IMAGE'>",
                "</head><body></body></html>",
            )
            .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);

        let handles = parser_modulepreload_link_handles(&runtime);
        let (requests, warnings, link_error_tasks) = runtime
            .accept_parser_discovered_modulepreload_links(handles.clone())
            .into_parts();

        assert!(
            requests.is_empty(),
            "invalid modulepreload `as` must not start parser-discovered fetches"
        );
        assert_eq!(
            warnings,
            vec![
                "<link rel=modulepreload> has an invalid `as` value image".to_owned(),
                "<link rel=modulepreload> has an invalid `as` value image".to_owned()
            ]
        );
        assert_eq!(
            link_error_tasks, 2,
            "each invalid parser-discovered link needs its own networking-task error event"
        );
        assert!(runtime.pop_ready_connected_style_load().is_none());
        assert!(
            runtime.has_ready_native_module_owner_event(),
            "parser-discovered invalid modulepreload should post native module owner events"
        );
        let first_event = runtime
            .take_next_native_module_owner_event()
            .expect("first invalid modulepreload should queue a link error event");
        assert!(
            matches!(
                first_event,
                crate::module_runtime::NativeModuleOwnerEvent::ModulepreloadLinkError(_)
            ),
            "parser-discovered invalid modulepreload should use module owner event lane"
        );
        let second_event = runtime
            .take_next_native_module_owner_event()
            .expect("second invalid modulepreload should queue a link error event");
        assert!(
            matches!(
                second_event,
                crate::module_runtime::NativeModuleOwnerEvent::ModulepreloadLinkError(_)
            ),
            "parser-discovered invalid modulepreload should use module owner event lane"
        );
        assert!(
            runtime.take_next_native_module_owner_event().is_none(),
            "invalid modulepreload link error events should be consumed once"
        );
        runtime.queue_initial_connected_style_loads();
        assert!(
            runtime.pop_ready_connected_style_load().is_none(),
            "connected initial scan must not queue a duplicate invalid-as link error event"
        );

        let (requests, warnings, link_error_tasks) = runtime
            .accept_parser_discovered_modulepreload_links(handles)
            .into_parts();
        assert!(requests.is_empty());
        assert!(
            warnings.is_empty(),
            "dirty rescans should not repeat the same parser-discovered invalid-as link warnings"
        );
        assert_eq!(
            link_error_tasks, 0,
            "dirty rescans should not queue duplicate link error events"
        );
        assert!(
            runtime.take_next_native_module_owner_event().is_none(),
            "dirty rescans should not queue duplicate native module owner link error events"
        );
    }

    #[test]
    fn parser_discovered_modulepreloads_ignore_fetchpriority_hint() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/pages/index.html").unwrap(),
            concat!(
                "<!doctype html><html><head>",
                "<link rel='modulepreload' href='high.mjs' fetchpriority='high'>",
                "<link rel='modulepreload' href='low.mjs' fetchpriority='low'>",
                "</head><body></body></html>",
            )
            .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);

        let handles = parser_modulepreload_link_handles(&runtime);
        let (requests, warnings, link_error_tasks) = runtime
            .accept_parser_discovered_modulepreload_links(handles)
            .into_parts();

        assert!(warnings.is_empty(), "runtime warnings: {warnings:?}");
        assert_eq!(link_error_tasks, 0);
        assert_eq!(requests.len(), 2);
        for request in requests {
            assert_eq!(
                request.fetch_metadata().fetch_priority_for_test(),
                None,
                "Chromium modulepreload uses FetchPriorityHint::kAuto rather than the link fetchpriority attribute"
            );
        }
    }

    #[test]
    fn parser_discovered_modulepreloads_skip_non_matching_media() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/pages/index.html").unwrap(),
            concat!(
                "<!doctype html><html><head>",
                "<link rel='modulepreload' href='screen.mjs' media='screen'>",
                "<link rel='modulepreload' href='wide.mjs' media='(min-width: 100px)'>",
                "<link rel='modulepreload' href='print.mjs' media='print'>",
                "<link rel='modulepreload' href='narrow.mjs' media='(max-width: 1px)'>",
                "</head><body></body></html>",
            )
            .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);

        let handles = parser_modulepreload_link_handles(&runtime);
        let (requests, warnings, link_error_tasks) = runtime
            .accept_parser_discovered_modulepreload_links(handles)
            .into_parts();
        let keys = requests
            .into_iter()
            .map(|request| request.module_key().clone())
            .collect::<Vec<_>>();

        assert!(warnings.is_empty(), "runtime warnings: {warnings:?}");
        assert_eq!(link_error_tasks, 0);
        assert_eq!(keys.len(), 2);
        assert!(keys.contains(&ModuleMapKey::java_script(
            Url::parse("https://example.com/pages/screen.mjs").unwrap()
        )));
        assert!(keys.contains(&ModuleMapKey::java_script(
            Url::parse("https://example.com/pages/wide.mjs").unwrap()
        )));
        assert!(
            !keys
                .iter()
                .any(|key| key.url().as_str().contains("print.mjs"))
        );
        assert!(
            !keys
                .iter()
                .any(|key| key.url().as_str().contains("narrow.mjs"))
        );
    }

    #[test]
    fn parser_discovered_images_mark_first_five_non_small_priority_boost_candidates() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/pages/index.html").unwrap(),
            concat!(
                "<!doctype html><html><body>",
                "<img src='small.png' width='10' height='10'>",
                "<img src='hero-1.png'>",
                "<img src='hero-2.png' width='101' height='100'>",
                "<img src='explicit-low.png' width='120' height='120' fetchpriority='low'>",
                "<img src='zero.png' width='0'>",
                "<img src='hero-3.png' width='200'>",
                "<img src='hero-4.png' height='200'>",
                "<img src='hero-5.png' width='120' height='120'>",
                "<img src='hero-6.png' width='120' height='120'>",
                "</body></html>"
            )
            .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);

        let image_handles = (0..runtime.dom_host().dom().nodes().len())
            .map(crate::document_runtime::DomHandle::new)
            .filter(|handle| {
                runtime
                    .dom_host()
                    .node(*handle)
                    .and_then(crate::dom::native::Node::as_element)
                    .is_some_and(|element| element.is_html_element("img"))
            })
            .collect::<Vec<_>>();
        let images = image_handles
            .into_iter()
            .map(|handle| {
                let source = runtime
                    .dom_host()
                    .node(handle)
                    .and_then(crate::dom::native::Node::as_element)
                    .and_then(|element| element.attribute("src"))
                    .expect("image source")
                    .to_owned();
                (source, runtime.claim_main_image_priority_boost(handle))
            })
            .collect::<Vec<_>>();

        assert_eq!(
            images,
            vec![
                ("small.png".to_owned(), false),
                ("hero-1.png".to_owned(), true),
                ("hero-2.png".to_owned(), true),
                ("explicit-low.png".to_owned(), true),
                ("zero.png".to_owned(), false),
                ("hero-3.png".to_owned(), true),
                ("hero-4.png".to_owned(), true),
                ("hero-5.png".to_owned(), false),
                ("hero-6.png".to_owned(), false),
            ],
            "Chromium counts the first five non-small in-document image candidates before author-hint filtering"
        );
    }

    #[tokio::test]
    async fn domcontentloaded_overtakes_pending_connected_style_load() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href='/app.css'></head><body></body></html>"
                .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        task_queue.extend_post_parse_work([lifecycle_work(
            PostParseLifecycleWork::test_domcontentloaded(),
        )]);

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

        runtime.enqueue_pending_connected_style_load_for_test(link);

        assert!(matches!(
            runtime.poll_document_processing_action(
                &mut task_queue,
                Option::<&NativeDom>::None
            ),
            Some(DocumentProcessingAction::PostParsePageOwnedWork(work))
                if work.is_domcontentloaded_task()
        ));
    }

    #[test]
    fn parse_time_lifecycle_page_task_materializes_as_page_owned_work() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        task_queue
            .enqueue_parser_boundary(crate::page_task_queue::PageTask::DispatchDomContentLoaded);

        assert!(matches!(
            runtime.poll_document_processing_action(&mut task_queue, Some(&document)),
            Some(DocumentProcessingAction::PostParsePageOwnedWork(work))
                if work.is_domcontentloaded_task()
        ));
    }

    #[test]
    fn ready_document_processing_wake_allows_domcontentloaded_past_pending_connected_style_load() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href='/app.css'></head><body></body></html>"
                .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        task_queue.extend_post_parse_work([lifecycle_work(
            PostParseLifecycleWork::test_domcontentloaded(),
        )]);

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

        runtime.enqueue_pending_connected_style_load_for_test(link);

        assert!(runtime.has_ready_document_processing_wake(&mut task_queue));
    }

    #[test]
    fn parse_time_pending_processing_ignores_pending_connected_style_load() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href='/app.css'></head><body></body></html>"
                .to_owned(),
        );
        let runtime = {
            let mut runtime = DocumentRuntime::new(&document);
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

            runtime.enqueue_pending_connected_style_load_for_test(link);
            runtime
        };
        let task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();

        assert!(!runtime.has_pending_parse_time_document_processing(&task_queue));
    }

    #[test]
    fn pending_connected_style_queue_is_not_window_load_readiness_fact_source() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href='/app.css'></head><body></body></html>"
                .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        task_queue
            .extend_post_parse_work([lifecycle_work(PostParseLifecycleWork::test_window_load())]);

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

        runtime.enqueue_pending_connected_style_load_for_test(link);

        assert!(
            runtime.has_ready_document_processing_wake(&mut task_queue),
            "DocumentRuntime style queues must not replace document-owned load-delay tokens"
        );
    }

    #[tokio::test]
    async fn domcontentloaded_is_not_blocked_by_post_domcontentloaded_runtime_backlog() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head></head><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        task_queue.extend_post_parse_work([lifecycle_work(
            PostParseLifecycleWork::test_domcontentloaded(),
        )]);

        assert!(matches!(
            runtime.poll_next_ready_post_parse_owner_action(&mut task_queue, true),
            Some(DocumentProcessingAction::PostParsePageOwnedWork(work))
                if work.is_domcontentloaded_task()
        ));
    }

    #[tokio::test]
    async fn post_parse_owner_driver_step_keeps_domcontentloaded_ready_with_runtime_backlog() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head></head><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        task_queue.extend_post_parse_work([lifecycle_work(
            PostParseLifecycleWork::test_domcontentloaded(),
        )]);

        assert!(matches!(
            runtime.poll_next_post_parse_owner_driver_step(&mut task_queue, true),
            PostParseOwnerDriverStep::Ready(action)
                if matches!(
                    action.as_ref(),
                    DocumentProcessingAction::PostParsePageOwnedWork(work)
                        if work.is_domcontentloaded_task()
                )
        ));
    }

    #[tokio::test]
    async fn ready_connected_style_load_does_not_overtake_domcontentloaded() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href='/app.css'></head><body></body></html>"
                .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        task_queue.extend_post_parse_work([lifecycle_work(
            PostParseLifecycleWork::test_domcontentloaded(),
        )]);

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

        runtime
            .stylesheet_lifecycle
            .injected_ready_connected_loads
            .push_back(crate::document_runtime::ReadyConnectedStyleLoad::for_owner(
                link,
                true,
                crate::document_runtime::ConnectedStyleEventElementKind::Link,
            ));

        assert!(matches!(
            runtime.poll_document_processing_action(
                &mut task_queue,
                Option::<&NativeDom>::None
            ),
            Some(DocumentProcessingAction::PostParsePageOwnedWork(work))
                if work.is_domcontentloaded_task()
        ));
        assert!(matches!(
            runtime.poll_document_processing_action(
                &mut task_queue,
                Option::<&NativeDom>::None
            ),
            Some(DocumentProcessingAction::DispatchConnectedStyleLoad(ready))
                if ready.owner() == link
        ));
    }

    #[tokio::test]
    async fn ready_connected_style_load_dispatches_while_defer_source_is_pending() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href='/app.css'></head><body></body></html>"
                .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        task_queue.extend_post_parse_work([post_parse_script_waiting_for_source(
            DocumentScriptExecutionLane::ClassicDefer,
            prepared_script(1, ScriptMode::Defer),
            SharedScriptSourceLoad::spawn_for_test(std::future::pending()),
        )]);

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

        runtime
            .stylesheet_lifecycle
            .injected_ready_connected_loads
            .push_back(crate::document_runtime::ReadyConnectedStyleLoad::for_owner(
                link,
                true,
                crate::document_runtime::ConnectedStyleEventElementKind::Link,
            ));

        assert!(matches!(
            runtime.poll_next_post_parse_owner_driver_step(&mut task_queue, false),
            PostParseOwnerDriverStep::Ready(action)
                if matches!(
                    action.as_ref(),
                    DocumentProcessingAction::DispatchConnectedStyleLoad(ready)
                        if ready.owner() == link
                )
        ));
        assert!(
            task_queue
                .post_parse_front()
                .is_some_and(PostParsePageOwnedWork::is_waiting_for_source_load)
        );
    }
    #[tokio::test(flavor = "current_thread")]
    async fn parser_owned_pre_domcontentloaded_task_waits_behind_defer_like_front() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head></head><body></body></html>".to_owned(),
        );
        let loader =
            crate::network::ResourceRequestClient::new(&moli_fetch::FetchConfig::default())
                .expect("test Document resource loader");
        let mut runtime = DocumentRuntime::new_networked(&document, &loader);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        task_queue.extend_post_parse_work([PostParsePageOwnedWork::document_script_work(
            PageOwnedDocumentScriptWork::script(
                DocumentScriptExecutionLane::ClassicDefer,
                prepared_script(1, ScriptMode::Defer),
            ),
        )]);
        runtime.send_parser_owned_pre_domcontentloaded_page_owned_work(vec![
            parser_owned_script_work(2),
        ]);

        assert!(matches!(
            runtime.poll_next_ready_post_parse_owner_action(&mut task_queue, false),
            Some(DocumentProcessingAction::PostParsePageOwnedWork(work))
                if work.as_script().is_some_and(|script| script.position == 1)
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn post_parse_owner_dispatches_ready_connected_style_before_reporting_script_source_wait()
    {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href='/app.css'></head><body></body></html>"
                .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        let (_source_ready_tx, source_ready_rx) = tokio::sync::oneshot::channel::<()>();
        let source_load = SharedScriptSourceLoad::spawn_for_test(async move {
            source_ready_rx
                .await
                .expect("test should release the deferred source load");
            Ok("window.deferLoaded = true;".to_owned())
        });
        task_queue.extend_post_parse_work([post_parse_script_waiting_for_source(
            DocumentScriptExecutionLane::ClassicDefer,
            prepared_script(1, ScriptMode::Defer),
            source_load,
        )]);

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
        runtime.enqueue_ready_connected_style_load_for_test(link);

        assert!(runtime.has_ready_document_processing_wake(&mut task_queue));
        assert!(matches!(
            runtime.poll_next_post_parse_owner_driver_step(&mut task_queue, false),
            PostParseOwnerDriverStep::Ready(action)
                if matches!(
                    action.as_ref(),
                    DocumentProcessingAction::DispatchConnectedStyleLoad(ready)
                        if ready.owner() == link
                )
        ));
        assert!(
            task_queue
                .post_parse_front()
                .is_some_and(PostParsePageOwnedWork::is_waiting_for_source_load)
        );
        assert!(matches!(
            runtime.poll_next_post_parse_owner_driver_step(&mut task_queue, false),
            PostParseOwnerDriverStep::AwaitProgress
        ));
    }

    #[test]
    fn parser_owned_pre_domcontentloaded_delivery_drains_ahead_of_window_load() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head></head><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        task_queue
            .extend_post_parse_work([lifecycle_work(PostParseLifecycleWork::test_window_load())]);

        assert!(
            runtime.send_parser_owned_pre_domcontentloaded_page_owned_work(vec![
                parser_owned_script_work(3),
            ])
        );
        assert!(matches!(
            task_queue
                .post_parse_front()
                .and_then(PostParsePageOwnedWork::as_page_task),
            Some(PageTask::DispatchWindowLoad)
        ));
        assert!(matches!(
            runtime.poll_next_ready_post_parse_owner_action(&mut task_queue, false),
            Some(action) if is_parser_blocking_document_script_action(&action, 3)
        ));
    }

    #[test]
    fn parser_owned_pre_domcontentloaded_delivery_keeps_owner_source_behind_run_record_front() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head></head><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        task_queue.extend_post_parse_work([lifecycle_work(
            PostParseLifecycleWork::RecordDocumentScriptRun {
                position: 4,
                run: skipped_script_run(4),
            },
        )]);

        assert!(
            runtime.send_parser_owned_pre_domcontentloaded_page_owned_work(vec![
                parser_owned_script_work(5),
            ])
        );
        assert!(matches!(
            task_queue
                .post_parse_front()
                .and_then(PostParsePageOwnedWork::as_page_task),
            Some(PageTask::RecordDocumentScriptRun { position: 4, .. })
        ));
        assert!(matches!(
            runtime.poll_next_ready_post_parse_owner_action(&mut task_queue, false),
            Some(DocumentProcessingAction::PostParsePageOwnedWork(work))
                if matches!(
                    work.as_page_task(),
                    Some(PageTask::RecordDocumentScriptRun { position: 4, .. })
                )
        ));
        assert!(matches!(
            runtime.poll_next_ready_post_parse_owner_action(&mut task_queue, false),
            Some(action) if is_parser_blocking_document_script_action(&action, 5)
        ));
    }

    #[test]
    fn parser_owned_pre_domcontentloaded_delivery_preserves_owner_order_ahead_of_domcontentloaded()
    {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head></head><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        task_queue.extend_post_parse_work([lifecycle_work(
            PostParseLifecycleWork::test_domcontentloaded(),
        )]);

        assert!(
            runtime.send_parser_owned_pre_domcontentloaded_page_owned_work(vec![
                parser_owned_script_work(6),
                parser_owned_script_work(7),
            ])
        );
        assert!(matches!(
            runtime.poll_next_ready_post_parse_owner_action(&mut task_queue, false),
            Some(action) if is_parser_blocking_document_script_action(&action, 6)
        ));
        assert!(matches!(
            runtime.poll_next_ready_post_parse_owner_action(&mut task_queue, false),
            Some(action) if is_parser_blocking_document_script_action(&action, 7)
        ));
        assert!(matches!(
            runtime.poll_next_ready_post_parse_owner_action(&mut task_queue, false),
            Some(DocumentProcessingAction::PostParsePageOwnedWork(work))
                if work.is_domcontentloaded_task()
        ));
    }

    #[test]
    fn parser_owned_pre_domcontentloaded_owner_source_drains_when_queue_is_empty() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head></head><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        runtime.send_parser_owned_pre_domcontentloaded_page_owned_work(vec![
            parser_owned_script_work(9),
            parser_owned_script_work(10),
        ]);

        assert!(matches!(
            runtime.poll_next_ready_post_parse_owner_action(&mut task_queue, false),
            Some(action) if is_parser_blocking_document_script_action(&action, 9)
        ));
        assert!(matches!(
            runtime.poll_next_ready_post_parse_owner_action(&mut task_queue, false),
            Some(action) if is_parser_blocking_document_script_action(&action, 10)
        ));
        assert!(task_queue.post_parse_pop_front().is_none());
    }

    #[tokio::test]
    async fn post_parse_owner_driver_step_keeps_non_window_tail_ready_with_runtime_backlog() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head></head><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        task_queue.extend_post_parse_work([lifecycle_work(
            PostParseLifecycleWork::RecordDetachedPostParseRuns(vec![]),
        )]);

        assert!(matches!(
            runtime.poll_next_post_parse_owner_driver_step(&mut task_queue, true),
            PostParseOwnerDriverStep::Ready(action)
                if matches!(
                    action.as_ref(),
                    DocumentProcessingAction::PostParsePageOwnedWork(work)
                        if matches!(
                            work.as_page_task(),
                            Some(PageTask::RecordDetachedPostParseRuns(runs)) if runs.is_empty()
                        )
                )
        ));
    }

    #[test]
    fn parser_owned_pre_domcontentloaded_task_overtakes_other_post_parse_front() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head></head><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        task_queue.extend_post_parse_work([lifecycle_work(
            PostParseLifecycleWork::RecordDetachedPostParseRuns(vec![]),
        )]);
        runtime.send_parser_owned_pre_domcontentloaded_page_owned_work(vec![
            parser_owned_script_work(11),
        ]);

        let readiness = runtime.post_parse_owner_readiness(&mut task_queue, false);
        assert!(readiness.blocks_page_task_pop);
        assert!(!readiness.should_poll_document_processing);

        assert!(matches!(
            runtime.poll_next_ready_post_parse_owner_action(&mut task_queue, false),
            Some(action) if is_parser_blocking_document_script_action(&action, 11)
        ));
        assert!(matches!(
            task_queue.post_parse_front().and_then(PostParsePageOwnedWork::as_page_task),
            Some(PageTask::RecordDetachedPostParseRuns(runs)) if runs.is_empty()
        ));
    }

    #[test]
    fn post_parse_page_task_pop_blocker_distinguishes_parser_owned_source_from_window_load_backlog()
    {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head></head><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();

        assert!(matches!(
            runtime.post_parse_page_task_pop_blocker(&mut task_queue, true, false),
            Some(PostParsePageTaskPopBlocker::ParserOwnedPreDomContentLoadedTask)
        ));

        task_queue
            .extend_post_parse_work([lifecycle_work(PostParseLifecycleWork::test_window_load())]);

        assert!(matches!(
            runtime.post_parse_page_task_pop_blocker(&mut task_queue, false, true),
            Some(
                PostParsePageTaskPopBlocker::WindowLoadWaitingForPostDomContentLoadedRuntimeBacklog
            )
        ));
        assert!(
            runtime
                .post_parse_page_task_pop_blocker(&mut task_queue, false, false)
                .is_none()
        );
    }

    #[test]
    fn post_parse_owner_readiness_keeps_domcontentloaded_unblocked_with_parser_owned_source() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head></head><body></body></html>".to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        task_queue.extend_post_parse_work([lifecycle_work(
            PostParseLifecycleWork::test_domcontentloaded(),
        )]);
        runtime.send_parser_owned_pre_domcontentloaded_page_owned_work(vec![
            parser_owned_script_work(12),
        ]);

        let readiness = runtime.post_parse_owner_readiness(&mut task_queue, false);
        assert!(
            readiness.blocks_page_task_pop,
            "DCL is a lifecycle boundary, so parser-owned pre-DCL work should drain as an owner action before it"
        );
        assert!(!readiness.should_poll_document_processing);
        assert!(readiness.has_pending_progress_source);

        assert!(matches!(
            runtime.poll_next_ready_post_parse_owner_action(&mut task_queue, false),
            Some(action) if is_parser_blocking_document_script_action(&action, 12)
        ));
        assert!(matches!(
            task_queue
                .post_parse_front()
                .and_then(PostParsePageOwnedWork::as_page_task),
            Some(PageTask::DispatchDomContentLoaded)
        ));
    }

    #[tokio::test]
    async fn post_parse_owner_driver_step_awaits_when_window_load_is_blocked_by_runtime_backlog() {
        let document = HtmlParser::SCRIPTING_ENABLED.parse(
            Url::parse("https://example.com/").unwrap(),
            "<!doctype html><html><head><link rel=stylesheet href='/app.css'></head><body></body></html>"
                .to_owned(),
        );
        let mut runtime = DocumentRuntime::new(&document);
        let mut task_queue = crate::page_task_queue::PageTaskQueueTestHarness::new();
        task_queue
            .extend_post_parse_work([lifecycle_work(PostParseLifecycleWork::test_window_load())]);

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
        runtime.enqueue_pending_connected_style_load_for_test(link);

        assert!(matches!(
            runtime.poll_next_post_parse_owner_driver_step(&mut task_queue, true),
            PostParseOwnerDriverStep::AwaitProgress
        ));
    }
}
