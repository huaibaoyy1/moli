#[cfg(test)]
mod tests {
    use super::*;

    fn test_url(path: &str) -> Url {
        Url::parse(&format!("https://example.test{path}")).expect("test URL should parse")
    }

    fn pooled_body_writer(memory_limit: usize, pool: &DiskPool) -> SubresourceResponseBodyWriter {
        SubresourceResponseBodyWriter::with_memory_limit_and_disk_pool(
            memory_limit,
            Some(pool.clone()),
        )
    }

    #[test]
    fn navigation_response_byte_parts_transfer_exact_storage() {
        let template =
            NavigationResponse::from_text_body(test_url("/module"), 200, Vec::new(), String::new());
        for bytes in [b"module source".to_vec(), vec![b'a', 0xff, b'b']] {
            let expected = bytes.clone();
            let storage = bytes.as_ptr();
            let response = NavigationResponse::from_head_and_materialized_body(
                template.head(),
                ResponseBody::lossy_text_from_bytes(bytes),
            );

            let (head, bytes) = response.into_byte_parts();

            assert_eq!(head.final_url, template.final_url);
            assert_eq!(bytes, expected);
            assert_eq!(bytes.as_ptr(), storage, "exact bytes must be transferred");
        }
    }

    #[test]
    fn script_execution_report_exposes_globals_snapshot_freshness() {
        let mut report = ScriptExecutionReport::default();
        assert_eq!(
            report.globals_snapshot_state(),
            ScriptGlobalsSnapshotState::Uncaptured
        );
        assert_eq!(report.fresh_globals(), None);
        assert!(!report.mark_globals_snapshot_dirty());

        let mut globals = BTreeMap::new();
        globals.insert("answer".to_owned(), JsValueSnapshot::Number(42.0));
        assert!(report.replace_globals_snapshot(globals));
        assert_eq!(
            report
                .fresh_globals()
                .and_then(|values| values.get("answer")),
            Some(&JsValueSnapshot::Number(42.0))
        );

        let cloned = report.clone();
        assert!(Arc::ptr_eq(&report.globals, &cloned.globals));

        assert!(report.mark_globals_snapshot_dirty());
        assert!(!report.mark_globals_snapshot_dirty());
        assert_eq!(
            report.globals_snapshot_state(),
            ScriptGlobalsSnapshotState::Dirty
        );
        assert!(report.fresh_globals().is_none());
        assert_eq!(
            report.global("answer"),
            Some(&JsValueSnapshot::Number(42.0)),
            "the compatibility accessor must retain the last complete snapshot"
        );

        assert!(report.replace_globals_snapshot(BTreeMap::new()));
        assert!(report.globals_are_fresh());
        assert!(report.globals().is_empty());
    }

    #[test]
    fn subresource_network_record_clones_share_until_modified() {
        let record = SubresourceNetworkRecord::failure(
            Some("FRAME".to_owned()),
            test_url("/"),
            test_url("/asset.js"),
            "GET".to_owned(),
            vec![("accept".to_owned(), "*/*".to_owned())].into(),
            None,
            SubresourceResourceType::Script,
            "network failed".to_owned(),
        );
        let cloned = record.clone();

        assert!(Arc::ptr_eq(&record.inner, &cloned.inner));

        let modified = cloned.with_from_cache(true);
        assert!(!Arc::ptr_eq(&record.inner, &modified.inner));
        assert!(!record.from_cache());
        assert!(modified.from_cache());
    }

    #[test]
    fn scroll_into_view_rect_only_accepts_finite_protocol_numbers() {
        assert_eq!(
            DomScrollIntoViewRect::try_new(1.0, 2.0, -3.0, 4.0),
            Some(DomScrollIntoViewRect {
                x: 1.0,
                y: 2.0,
                width: -3.0,
                height: 4.0,
            })
        );

        for components in [
            [f64::NAN, 0.0, 0.0, 0.0],
            [0.0, f64::INFINITY, 0.0, 0.0],
            [0.0, 0.0, f64::NEG_INFINITY, 0.0],
            [0.0, 0.0, 0.0, f64::NAN],
        ] {
            assert!(
                DomScrollIntoViewRect::try_new(
                    components[0],
                    components[1],
                    components[2],
                    components[3],
                )
                .is_none()
            );
        }
    }

    #[test]
    fn optional_resource_fetch_mask_assigns_one_stable_bit_per_resource_family() {
        let resources = [
            (
                OptionalResourceFetchMask::IMAGE,
                1 << 0,
                SubresourceResourceType::Image,
            ),
            (
                OptionalResourceFetchMask::FONT,
                1 << 1,
                SubresourceResourceType::Font,
            ),
            (
                OptionalResourceFetchMask::AUDIO,
                1 << 2,
                SubresourceResourceType::Audio,
            ),
            (
                OptionalResourceFetchMask::VIDEO,
                1 << 3,
                SubresourceResourceType::Video,
            ),
            (
                OptionalResourceFetchMask::MEDIA,
                1 << 4,
                SubresourceResourceType::Media,
            ),
            (
                OptionalResourceFetchMask::TEXT_TRACK,
                1 << 5,
                SubresourceResourceType::TextTrack,
            ),
        ];

        assert_eq!(
            OptionalResourceFetchMask::default(),
            OptionalResourceFetchMask::NONE
        );
        assert!(OptionalResourceFetchMask::NONE.is_empty());
        assert_eq!(OptionalResourceFetchMask::ALL.bits(), 0b00_111111);

        for (index, (mask, expected_bit, resource_type)) in resources.iter().enumerate() {
            assert_eq!(mask.bits(), *expected_bit);
            assert_eq!(
                OptionalResourceFetchMask::for_resource_type(*resource_type),
                Some(*mask)
            );
            for (other_index, (other, _, _)) in resources.iter().enumerate() {
                assert_eq!(
                    mask.contains(*other),
                    index == other_index,
                    "{resource_type:?} unexpectedly shared a bit"
                );
            }
        }
    }

    #[test]
    fn cdp_fetch_interception_groups_fetch_event_source_and_xhr() {
        let fetch_like = [
            SubresourceResourceType::Fetch,
            SubresourceResourceType::EventSource,
            SubresourceResourceType::Xhr,
        ];

        for resource_type in fetch_like {
            assert_eq!(resource_type.as_cdp_fetch_interception_type(), "XHR");
            for other in fetch_like {
                assert!(resource_type.has_same_cdp_fetch_interception_type(other));
            }
            assert!(
                !resource_type
                    .has_same_cdp_fetch_interception_type(SubresourceResourceType::Script)
            );
        }

        assert_eq!(SubresourceResourceType::Fetch.as_cdp_type(), "Fetch");
        assert_eq!(
            SubresourceResourceType::EventSource.as_cdp_type(),
            "EventSource"
        );
        assert_eq!(SubresourceResourceType::Xhr.as_cdp_type(), "XHR");
    }

    #[test]
    fn optional_resource_fetch_mask_round_trips_valid_bits_and_rejects_unknown_bits() {
        for bits in 0..=OptionalResourceFetchMask::ALL.bits() {
            assert_eq!(
                OptionalResourceFetchMask::from_bits(bits).map(|mask| mask.bits()),
                Some(bits)
            );
        }
        for bits in [
            1 << 6,
            1 << 7,
            OptionalResourceFetchMask::ALL.bits() | (1 << 6),
            u8::MAX,
        ] {
            assert_eq!(OptionalResourceFetchMask::from_bits(bits), None);
        }
    }

    #[test]
    fn optional_resource_fetch_mask_allows_only_enabled_optional_families() {
        let optional = [
            (
                SubresourceResourceType::Image,
                OptionalResourceFetchMask::IMAGE,
            ),
            (
                SubresourceResourceType::Font,
                OptionalResourceFetchMask::FONT,
            ),
            (
                SubresourceResourceType::Audio,
                OptionalResourceFetchMask::AUDIO,
            ),
            (
                SubresourceResourceType::Video,
                OptionalResourceFetchMask::VIDEO,
            ),
            (
                SubresourceResourceType::Media,
                OptionalResourceFetchMask::MEDIA,
            ),
            (
                SubresourceResourceType::TextTrack,
                OptionalResourceFetchMask::TEXT_TRACK,
            ),
        ];
        let required = [
            SubresourceResourceType::Script,
            SubresourceResourceType::Stylesheet,
            SubresourceResourceType::Fetch,
            SubresourceResourceType::EventSource,
            SubresourceResourceType::Xhr,
            SubresourceResourceType::Ping,
            SubresourceResourceType::CspReport,
            SubresourceResourceType::Dictionary,
            SubresourceResourceType::WebSocket,
        ];

        for resource_type in required {
            assert!(OptionalResourceFetchMask::NONE.allows(resource_type));
        }
        for (resource_type, bit) in optional {
            assert!(!OptionalResourceFetchMask::NONE.allows(resource_type));
            assert!(bit.allows(resource_type));
            assert!(OptionalResourceFetchMask::ALL.allows(resource_type));
        }
    }

    #[test]
    fn optional_resource_fetch_mask_combines_and_removes_independent_bits() {
        let mut mask = OptionalResourceFetchMask::IMAGE | OptionalResourceFetchMask::AUDIO;
        mask |= OptionalResourceFetchMask::TEXT_TRACK;
        assert_eq!(
            mask.bits(),
            OptionalResourceFetchMask::IMAGE.bits()
                | OptionalResourceFetchMask::AUDIO.bits()
                | OptionalResourceFetchMask::TEXT_TRACK.bits()
        );

        mask.set(OptionalResourceFetchMask::AUDIO, false);
        mask.set(OptionalResourceFetchMask::FONT, true);
        assert!(mask.contains(OptionalResourceFetchMask::IMAGE));
        assert!(mask.contains(OptionalResourceFetchMask::FONT));
        assert!(!mask.contains(OptionalResourceFetchMask::AUDIO));
        assert!(mask.contains(OptionalResourceFetchMask::TEXT_TRACK));
        assert_eq!(
            mask & OptionalResourceFetchMask::ALL,
            mask,
            "intersection with ALL should preserve every enabled bit"
        );
    }

    #[test]
    fn script_execution_report_extends_network_output_as_one_batch() {
        let document_url = test_url("/");
        let record = SubresourceNetworkRecord::failure(
            Some("FRAME".to_owned()),
            document_url.clone(),
            test_url("/api"),
            "GET".to_owned(),
            Vec::new().into(),
            None,
            SubresourceResourceType::Fetch,
            "network failed".to_owned(),
        );
        let websocket_event = WebSocketNetworkEvent::new(
            7,
            document_url.clone(),
            test_url("/socket"),
            WebSocketFrameDirection::Received,
            WebSocketFrameOpcode::Text,
            5,
        );
        let lifecycle_event =
            WebSocketLifecycleEvent::open(7, document_url.clone(), test_url("/socket"));
        let output = ScriptNetworkOutput::from_items([
            ScriptNetworkOutputItem::SubresourceNetworkRecord(Box::new(record.clone())),
            ScriptNetworkOutputItem::WebSocketNetworkEvent(websocket_event.clone()),
            ScriptNetworkOutputItem::WebSocketLifecycleEvent(lifecycle_event.clone()),
        ]);
        assert!(!output.is_empty());

        let mut report = ScriptExecutionReport::default();
        report.extend_network_output(output);

        assert_eq!(
            report.subresource_network_records(),
            std::slice::from_ref(&record)
        );
        assert_eq!(
            report.websocket_network_events(),
            std::slice::from_ref(&websocket_event)
        );
        assert_eq!(
            report.websocket_lifecycle_events(),
            std::slice::from_ref(&lifecycle_event)
        );
    }

    #[test]
    fn staged_subresource_network_output_materializes_settled_report_record() {
        let handle = SubresourceNetworkRequestHandle::new(42);
        let document_url = test_url("/");
        let request = SubresourceRequestStarted::new(
            handle,
            Some("FRAME".to_owned()),
            document_url,
            test_url("/image.png"),
            "GET".to_owned(),
            Vec::new().into(),
            None,
            SubresourceResourceType::Image,
            SubresourceRequestInitiatorType::Parser,
            None,
        );
        let response = SubresourceResponseStarted::new(
            handle,
            Vec::new(),
            test_url("/image.png"),
            200,
            vec![("content-type".to_owned(), b"image/png".to_vec())],
            Vec::new(),
        );
        let body = SubresourceBodyFinished::ready(
            handle,
            SubresourceResponseBody::from_bytes(vec![1, 2, 3]),
        );
        let mut report = ScriptExecutionReport::default();
        report.extend_network_output(ScriptNetworkOutput::from_items([
            ScriptNetworkOutputItem::SubresourceRequestStarted(Box::new(request.clone())),
        ]));
        report.extend_network_output(ScriptNetworkOutput::from_items([
            ScriptNetworkOutputItem::SubresourceResponseStarted(Box::new(response.clone())),
        ]));
        assert!(report.subresource_network_records().is_empty());
        report.extend_network_output(ScriptNetworkOutput::from_items([
            ScriptNetworkOutputItem::SubresourceBodyFinished(Box::new(body.clone())),
        ]));

        let [record] = report.subresource_network_records() else {
            panic!("settled staged lifecycle should materialize one report record")
        };
        assert_eq!(record.request_handle(), Some(handle));
        assert_eq!(
            record.request_initiator_type(),
            SubresourceRequestInitiatorType::Parser
        );
        let SubresourceNetworkOutcome::Success {
            status,
            response_body,
            ..
        } = record.outcome()
        else {
            panic!("settled staged response should remain successful")
        };
        assert_eq!(*status, 200);
        assert_eq!(response_body.try_bytes().unwrap().as_ref(), &[1, 2, 3]);
    }

    #[test]
    fn script_network_output_items_preserve_explicit_append_order() {
        let document_url = test_url("/");
        let record = SubresourceNetworkRecord::failure(
            Some("FRAME".to_owned()),
            document_url.clone(),
            test_url("/api"),
            "GET".to_owned(),
            Vec::new().into(),
            None,
            SubresourceResourceType::Fetch,
            "network failed".to_owned(),
        );
        let websocket_event = WebSocketNetworkEvent::new(
            7,
            document_url.clone(),
            test_url("/socket"),
            WebSocketFrameDirection::Received,
            WebSocketFrameOpcode::Text,
            5,
        );
        let lifecycle_event =
            WebSocketLifecycleEvent::open(7, document_url.clone(), test_url("/socket"));
        let output = ScriptNetworkOutput::from_items([
            ScriptNetworkOutputItem::WebSocketLifecycleEvent(lifecycle_event.clone()),
            ScriptNetworkOutputItem::SubresourceNetworkRecord(Box::new(record.clone())),
            ScriptNetworkOutputItem::WebSocketNetworkEvent(websocket_event.clone()),
        ]);

        let items: Vec<_> = output.into_items().collect();

        assert_eq!(
            items,
            vec![
                ScriptNetworkOutputItem::WebSocketLifecycleEvent(lifecycle_event),
                ScriptNetworkOutputItem::SubresourceNetworkRecord(Box::new(record)),
                ScriptNetworkOutputItem::WebSocketNetworkEvent(websocket_event),
            ],
            "script network output iteration should preserve explicit producer append order"
        );
    }

    #[test]
    fn script_observable_output_items_preserve_batch_append_order() {
        let output = ScriptObservableOutput::from_items([
            ScriptObservableOutputItem::LifecycleError("warn-a".to_owned()),
            ScriptObservableOutputItem::ConsoleMessage("console-a".to_owned()),
            ScriptObservableOutputItem::LifecycleError("warn-b".to_owned()),
        ]);

        let mut report = ScriptExecutionReport::default();
        report.extend_observable_output(output);

        assert_eq!(report.console_messages(), &["console-a".to_owned()]);
        assert_eq!(
            report.lifecycle_errors(),
            &["warn-a".to_owned(), "warn-b".to_owned()]
        );
        assert_eq!(
            report.observable_output_items(),
            &[
                ScriptObservableOutputItem::LifecycleError("warn-a".to_owned()),
                ScriptObservableOutputItem::ConsoleMessage("console-a".to_owned()),
                ScriptObservableOutputItem::LifecycleError("warn-b".to_owned()),
            ],
            "report should keep observable producer item order for later core/CDP queues"
        );
    }

    #[test]
    fn subresource_response_body_stores_only_exact_response_bytes() {
        let response = Response::from_head_and_body(
            ResponseHead {
                final_url: test_url("/utf8.txt"),
                status: 200,
                headers: Vec::new(),
                request_cookie_report: None,
                cookie_set_reports: Vec::new(),
                redirected: false,
                redirect_chain: Vec::new(),
                from_cache: false,
                negotiated_http_version: None,
            },
            "hello".to_owned(),
            b"hello".to_vec(),
        );
        let body = SubresourceResponseBody::from_fetch_response(&response);
        let SubresourceResponseBodyInner::Memory(bytes) = body.inner.as_ref() else {
            panic!("fetch response should use in-memory byte storage");
        };

        assert_eq!(bytes, b"hello");
        assert_eq!(body.try_bytes().unwrap().as_ref(), b"hello");
    }

    #[test]
    fn subresource_response_body_preserves_non_utf8_response_bytes() {
        let response = Response::from_head_and_body(
            ResponseHead {
                final_url: test_url("/legacy.txt"),
                status: 200,
                headers: Vec::new(),
                request_cookie_report: None,
                cookie_set_reports: Vec::new(),
                redirected: false,
                redirect_chain: Vec::new(),
                from_cache: false,
                negotiated_http_version: None,
            },
            "é".to_owned(),
            vec![0xe9],
        );
        let body = SubresourceResponseBody::from_fetch_response(&response);

        assert_eq!(body.try_bytes().unwrap().as_ref(), &[0xe9]);
        assert_eq!(String::from_utf8_lossy(&body.try_bytes().unwrap()), "�");
    }

    #[test]
    fn subresource_response_body_writer_keeps_small_body_in_memory() {
        let pool = DiskPool::new(None).unwrap();
        let mut writer = pooled_body_writer(16, &pool);
        writer.append(b"hello");
        writer.append(b" world");
        let body = writer.finish();

        assert_eq!(body.len(), 11);
        assert_eq!(body.try_bytes().unwrap().as_ref(), b"hello world");
        assert_eq!(body.clone_body_bytes(), b"hello world");
        assert_eq!(pool.diagnostics().disk_footprint_bytes, 0);
    }

    #[test]
    fn navigation_response_body_can_move_into_an_external_backing_without_cloning() {
        let mut response = NavigationResponse::from_head_and_body(
            ResponseHead {
                final_url: test_url("/image.png"),
                status: 200,
                headers: vec![("Content-Type".to_owned(), b"image/png".to_vec())],
                request_cookie_report: None,
                cookie_set_reports: Vec::new(),
                redirected: false,
                redirect_chain: Vec::new(),
                from_cache: false,
                negotiated_http_version: None,
            },
            String::new(),
            b"encoded-image".to_vec(),
        );

        assert_eq!(response.take_body_bytes(), b"encoded-image");
        assert!(response.body_bytes().is_empty());
        assert_eq!(response.status, 200);
        assert_eq!(response.final_url, test_url("/image.png"));
    }

    #[test]
    fn subresource_response_body_writer_pools_large_body_and_materializes_on_demand() {
        let pool = DiskPool::new(None).unwrap();
        let mut writer = pooled_body_writer(4, &pool);
        writer.append(b"hello");
        writer.append(b" world");
        let body = writer.finish();

        assert_eq!(body.len(), 11);
        assert_eq!(pool.diagnostics().disk_footprint_bytes, 11);
        assert_eq!(body.try_bytes().unwrap().as_ref(), b"hello world");

        let mut copied = Vec::new();
        body.write_bytes_to(&mut copied)
            .expect("pooled body should stream-copy into writer");
        assert_eq!(copied, b"hello world");
    }

    #[test]
    fn pooled_response_body_releases_the_empty_staging_allocation() {
        let memory_limit = 1024 * 1024;
        let bytes = vec![7; memory_limit + 1];
        let pool = DiskPool::new(None).unwrap();
        let mut writer = pooled_body_writer(memory_limit, &pool);
        writer.append(&bytes);
        let body = writer.finish();

        assert_eq!(body.len(), bytes.len());
        assert_eq!(body.materialize_bytes().unwrap(), bytes);
        assert!(
            body.renderer_transport_retained_memory_bytes() < memory_limit,
            "a disk-backed body must not retain its full staging allocation"
        );
    }

    #[test]
    fn subresource_response_body_reads_memory_and_pooled_chunks_by_offset() {
        let memory = SubresourceResponseBody::from_bytes(b"hello world".to_vec());
        assert_eq!(memory.read_chunk(6, 3).unwrap(), b"wor");
        assert_eq!(memory.materialize_bytes_from(6).unwrap(), b"world");
        assert_eq!(memory.diagnostic_clone_body_bytes_from(6), b"world");

        let pool = DiskPool::new(None).unwrap();
        let mut writer = pooled_body_writer(4, &pool);
        writer.append(b"hello");
        writer.append(b" world");
        let pooled = writer.finish();
        assert_eq!(pooled.read_chunk(3, 5).unwrap(), b"lo wo");
        assert_eq!(pooled.read_chunk(6, 3).unwrap(), b"wor");
        assert_eq!(pooled.materialize_bytes_from(6).unwrap(), b"world");
        assert_eq!(pooled.diagnostic_clone_body_bytes_from(6), b"world");
    }

    #[test]
    fn subresource_response_bodies_share_pool_and_release_extents_on_last_drop() {
        let pool = DiskPool::new(None).unwrap();
        let mut first_writer = pooled_body_writer(4, &pool);
        first_writer.append(b"abcdefgh");
        let first = first_writer.finish();
        let mut second_writer = pooled_body_writer(4, &pool);
        second_writer.append(b"ijklmnop");
        let second = second_writer.finish();

        assert_eq!(pool.diagnostics().disk_footprint_bytes, 16);
        assert_eq!(pool.diagnostics().free_bytes, 0);
        let first_clone = first.clone();
        drop(first);
        assert_eq!(
            pool.diagnostics().free_bytes,
            0,
            "the body Arc should own its pooled extents"
        );
        drop(first_clone);
        assert_eq!(pool.diagnostics().free_bytes, 8);
        drop(second);
        assert_eq!(pool.diagnostics().free_bytes, 16);
        assert_eq!(pool.diagnostics().free_chunk_count, 1);
    }

    #[test]
    fn parkable_image_body_shares_one_extent_and_unparks_on_demand() {
        let pool = DiskPool::new(None).unwrap();
        let manager = moli_parkable_image::ParkableImageManager::new(
            Some(pool.clone()),
            moli_parkable_image::ParkableImagePolicy {
                min_size_to_park: 1,
                parking_delay: std::time::Duration::ZERO,
                reader_release_delay: std::time::Duration::ZERO,
            },
        );
        let encoded = manager.from_frozen_bytes(b"encoded image".to_vec());
        let body = SubresourceResponseBody::from_parkable_image(encoded.clone());

        manager.force_park_images();
        assert_eq!(manager.diagnostics().parked_count, 1);
        assert_eq!(pool.diagnostics().disk_footprint_bytes, 13);
        assert_eq!(body.read_chunk(8, 5).unwrap(), b"image");
        assert_eq!(body.materialize_bytes().unwrap(), b"encoded image");
        assert_eq!(pool.diagnostics().disk_footprint_bytes, 13);

        drop(encoded);
        assert_eq!(pool.diagnostics().free_bytes, 0);
        drop(body);
        assert_eq!(pool.diagnostics().free_bytes, 13);
    }

    #[test]
    fn subresource_response_body_keeps_order_when_pool_reaches_capacity() {
        let pool = DiskPool::new(Some(4)).unwrap();
        let mut writer = pooled_body_writer(4, &pool);
        writer.append(b"hello world");
        let body = writer.finish();

        assert_eq!(pool.diagnostics().disk_footprint_bytes, 4);
        assert_eq!(body.materialize_bytes().unwrap(), b"hello world");
        assert_eq!(body.read_chunk(3, 6).unwrap(), b"lo wor");
    }

    #[test]
    fn subresource_response_body_fallible_materialize_reports_pool_corruption() {
        let pool = DiskPool::new(None).unwrap();
        let mut writer = pooled_body_writer(2, &pool);
        writer.append(b"hello");
        let body = writer.finish();
        pool.truncate_file_for_test(0).unwrap();

        assert!(body.materialize_bytes().is_err());
        assert!(body.materialize_bytes_from(2).is_err());
        assert!(body.try_bytes().is_err());
        assert_eq!(body.diagnostic_clone_body_bytes(), Vec::<u8>::new());
        assert_eq!(body.diagnostic_bytes().as_ref(), &[] as &[u8]);

        let record = SubresourceNetworkRecord::success_with_body(
            None,
            Url::parse("https://example.test/page").unwrap(),
            Url::parse("https://example.test/api").unwrap(),
            "GET".to_owned(),
            Vec::new().into(),
            None,
            SubresourceResourceType::Fetch,
            None,
            Vec::new(),
            Url::parse("https://example.test/api").unwrap(),
            200,
            vec![("content-type".to_owned(), b"text/plain".to_vec())],
            body,
            Vec::new(),
        );
        let criteria = SubresourceResponseWaitCriteria {
            body_regex: Some(Regex::new("missing").unwrap()),
            ..SubresourceResponseWaitCriteria::default()
        };
        assert!(
            criteria.try_matches(&record).is_err(),
            "production wait criteria should surface body source read errors"
        );
        assert!(
            !criteria.diagnostic_matches(&record),
            "diagnostic compatibility matcher should degrade unreadable body to no match"
        );
    }

    #[test]
    fn url_wait_criteria_matches_original_and_final_urls_as_regex() {
        let record = SubresourceNetworkRecord::success(
            None,
            Url::parse("https://example.test/page").unwrap(),
            Url::parse("https://api.example.test/v1/orders/42").unwrap(),
            "GET".to_owned(),
            Vec::new().into(),
            None,
            SubresourceResourceType::Fetch,
            None,
            Vec::new(),
            Url::parse("https://api.example.test/v2/orders/42").unwrap(),
            200,
            Vec::new(),
            String::new(),
            Vec::new(),
        );

        for regex in [r"/v1/orders/\d+$", r"/v2/orders/\d+$"] {
            let criteria = SubresourceResponseWaitCriteria {
                url_regex: Some(Regex::new(regex).unwrap()),
                ..SubresourceResponseWaitCriteria::default()
            };
            assert!(criteria.try_matches(&record).is_ok_and(|matches| matches));
        }

        let non_matching = SubresourceResponseWaitCriteria {
            url_regex: Some(Regex::new(r"/v3/orders/\d+$").unwrap()),
            ..SubresourceResponseWaitCriteria::default()
        };
        assert!(
            non_matching
                .try_matches(&record)
                .is_ok_and(|matches| !matches)
        );
    }

    #[test]
    fn body_wait_criteria_supports_literal_and_regex_matching() {
        let record = SubresourceNetworkRecord::success_with_body(
            None,
            Url::parse("https://example.test/page").unwrap(),
            Url::parse("https://example.test/api").unwrap(),
            "GET".to_owned(),
            Vec::new().into(),
            None,
            SubresourceResourceType::Fetch,
            None,
            Vec::new(),
            Url::parse("https://example.test/api").unwrap(),
            200,
            vec![("content-type".to_owned(), b"text/plain".to_vec())],
            SubresourceResponseBody::from_bytes(b"order #42 ready".to_vec()),
            Vec::new(),
        );

        let literal = SubresourceResponseWaitCriteria {
            body_contains: Some("order #42 ready".to_owned()),
            ..SubresourceResponseWaitCriteria::default()
        };
        assert!(literal.try_matches(&record).is_ok_and(|matches| matches));

        let regex_syntax_is_literal = SubresourceResponseWaitCriteria {
            body_contains: Some(r"order #\d+ ready".to_owned()),
            ..SubresourceResponseWaitCriteria::default()
        };
        assert!(
            regex_syntax_is_literal
                .try_matches(&record)
                .is_ok_and(|matches| !matches)
        );

        let criteria = SubresourceResponseWaitCriteria {
            body_regex: Some(Regex::new(r"order #\d+ ready").unwrap()),
            ..SubresourceResponseWaitCriteria::default()
        };
        assert!(criteria.try_matches(&record).is_ok_and(|matches| matches));

        let non_matching = SubresourceResponseWaitCriteria {
            body_regex: Some(Regex::new(r"^order #\d{3} ready$").unwrap()),
            ..SubresourceResponseWaitCriteria::default()
        };
        assert!(
            non_matching
                .try_matches(&record)
                .is_ok_and(|matches| !matches)
        );
    }

    #[test]
    fn json_path_wait_criteria_supports_equals_and_regex_with_shared_mime_parser() {
        let expectation = SubresourceJsonPathEquals {
            path: vec!["ok".to_owned()],
            expected: "true".to_owned(),
        };
        assert!(json_path_equals(
            &[(
                "content-type".to_owned(),
                b"application/manifest+json;charset=utf-8".to_vec(),
            )],
            r#"{"ok":true}"#,
            &expectation,
        ));
        assert!(json_path_equals(
            &[(
                "content-type".to_owned(),
                b"application/json; charset = utf-8".to_vec(),
            )],
            r#"{"ok":true}"#,
            &expectation,
        ));
        assert!(json_path_equals(
            &[("content-type".to_owned(), b"text/json".to_vec())],
            r#"{"ok":true}"#,
            &expectation,
        ));
        assert!(!json_path_equals(
            &[("content-type".to_owned(), b"text/plain".to_vec())],
            r#"{"ok":true}"#,
            &expectation,
        ));
        for (values, matches) in [
            (vec!["text/plain", "text/json"], true),
            (vec!["text/plain, text/json"], true),
            (vec!["text/json", "invalid", "*/*"], true),
            (vec!["text/json", "text/plain"], false),
        ] {
            let headers: Vec<_> = values
                .iter()
                .map(|value| ("Content-Type".to_owned(), value.as_bytes().to_vec()))
                .collect();
            assert_eq!(
                json_path_equals(&headers, r#"{"ok":true}"#, &expectation),
                matches,
                "{values:?}"
            );
        }

        let regex_expectation = SubresourceJsonPathRegex {
            path: vec!["data".to_owned(), "url".to_owned()],
            regex: Regex::new(r"^/item/\d+$").unwrap(),
        };
        assert!(json_path_matches_regex(
            &[(
                "content-type".to_owned(),
                b"application/json; charset=utf-8".to_vec(),
            )],
            r#"{"data":{"url":"/item/42"}}"#,
            &regex_expectation,
        ));
        assert!(json_path_matches_regex(
            &[(
                "content-type".to_owned(),
                b"Text/JSON; charset=utf-8".to_vec(),
            )],
            r#"{"data":{"url":"/item/42"}}"#,
            &regex_expectation,
        ));
        assert!(!json_path_matches_regex(
            &[("content-type".to_owned(), b"application/json".to_vec())],
            r#"{"data":{"url":"/orders/42"}}"#,
            &regex_expectation,
        ));
    }

    #[test]
    fn subresource_response_body_partial_eq_does_not_treat_unreadable_sources_as_empty() {
        let pool = DiskPool::new(None).unwrap();
        let mut writer_a = pooled_body_writer(2, &pool);
        writer_a.append(b"first");
        let body_a = writer_a.finish();
        let mut writer_b = pooled_body_writer(2, &pool);
        writer_b.append(b"other");
        let body_b = writer_b.finish();
        pool.truncate_file_for_test(0).unwrap();

        assert_eq!(body_a, body_a.clone());
        assert_ne!(body_a, body_b);
        assert!(!body_a.diagnostic_byte_eq(&body_b));
    }

    #[test]
    fn subresource_response_body_partial_eq_keeps_disk_backed_equality_io_free() {
        let pool = DiskPool::new(None).unwrap();
        let mut left_writer = pooled_body_writer(2, &pool);
        left_writer.append(b"same");
        let left = left_writer.finish();

        let mut right_writer = pooled_body_writer(2, &pool);
        right_writer.append(b"same");
        let right = right_writer.finish();

        assert_ne!(
            left, right,
            "ordinary equality should not read separate disk-backed sources"
        );
        assert!(
            left.try_byte_eq(&right)
                .expect("explicit byte equality should read pooled bodies"),
            "callers that need content equality must opt in to source I/O"
        );
    }

    #[test]
    fn subresource_network_record_response_body_byte_equality_is_explicit() {
        let pool = DiskPool::new(None).unwrap();
        let mut left_writer = pooled_body_writer(2, &pool);
        left_writer.append(b"same");
        let left_body = left_writer.finish();

        let mut right_writer = pooled_body_writer(2, &pool);
        right_writer.append(b"same");
        let right_body = right_writer.finish();

        let left_record = SubresourceNetworkRecord::success_with_body(
            None,
            Url::parse("https://example.test/page").unwrap(),
            Url::parse("https://example.test/api").unwrap(),
            "GET".to_owned(),
            Vec::new().into(),
            None,
            SubresourceResourceType::Fetch,
            None,
            Vec::new(),
            Url::parse("https://example.test/api").unwrap(),
            200,
            Vec::new(),
            left_body,
            Vec::new(),
        );
        let right_record = SubresourceNetworkRecord::success_with_body(
            None,
            Url::parse("https://example.test/page").unwrap(),
            Url::parse("https://example.test/api").unwrap(),
            "GET".to_owned(),
            Vec::new().into(),
            None,
            SubresourceResourceType::Fetch,
            None,
            Vec::new(),
            Url::parse("https://example.test/api").unwrap(),
            200,
            Vec::new(),
            right_body,
            Vec::new(),
        );

        assert_ne!(
            left_record, right_record,
            "ordinary record equality should not read independent body sources"
        );
        assert!(
            left_record
                .try_response_body_byte_eq(&right_record)
                .expect("explicit record body equality should read pooled bodies"),
            "callers that need record body content equality must opt in"
        );
    }

    #[test]
    fn subresource_response_body_preserves_invalid_bytes_when_pooled() {
        let pool = DiskPool::new(None).unwrap();
        let mut writer = pooled_body_writer(2, &pool);
        writer.append(b"hi ");
        writer.append(&[0xff, b'!']);
        let body = writer.finish();

        assert_eq!(
            body.materialize_bytes().unwrap(),
            &[b'h', b'i', b' ', 0xff, b'!']
        );
    }

    #[test]
    fn auth_challenge_parser_prefers_supported_scheme_from_later_header() {
        let challenge = extract_subresource_auth_challenge(&[
            (
                "www-authenticate".to_owned(),
                b"Bearer realm=\"token-area\"".to_vec(),
            ),
            (
                "www-authenticate".to_owned(),
                b"Basic realm=\"basic-area\"".to_vec(),
            ),
        ])
        .expect("auth challenge");

        assert_eq!(challenge.source, "Server");
        assert_eq!(challenge.scheme, "basic");
        assert_eq!(challenge.realm, "basic-area");
    }

    #[test]
    fn auth_challenge_parser_prefers_supported_scheme_from_combined_header() {
        let challenge = extract_subresource_auth_challenge(&[(
            "www-authenticate".to_owned(),
            b"Bearer realm=\"token-area\", Basic realm=\"basic-area\"".to_vec(),
        )])
        .expect("auth challenge");

        assert_eq!(challenge.source, "Server");
        assert_eq!(challenge.scheme, "basic");
        assert_eq!(challenge.realm, "basic-area");
    }

    #[test]
    fn auth_challenge_parser_preserves_quoted_commas_and_escaped_quotes() {
        let challenge = extract_subresource_auth_challenge(&[(
            "www-authenticate".to_owned(),
            br#"Digest realm="area, with \"quote\"", nonce="deadbeef", qop="auth""#.to_vec(),
        )])
        .expect("auth challenge");

        assert_eq!(challenge.source, "Server");
        assert_eq!(challenge.scheme, "digest");
        assert_eq!(challenge.realm, "area, with \"quote\"");
    }

    #[test]
    fn auth_challenge_parser_recognizes_proxy_and_falls_back_to_unsupported() {
        let challenge = extract_subresource_auth_challenge(&[(
            "proxy-authenticate".to_owned(),
            b"Bearer realm=\"proxy-token\"".to_vec(),
        )])
        .expect("proxy auth challenge");

        assert_eq!(challenge.source, "Proxy");
        assert_eq!(challenge.scheme, "bearer");
        assert_eq!(challenge.realm, "proxy-token");
    }

    #[test]
    fn auth_credentials_map_proxy_basic_to_proxy_header_and_digest_to_proxy_auth() {
        let basic = subresource_auth_credentials_for_challenge(
            &SubresourceAuthChallenge {
                source: "Proxy".to_owned(),
                scheme: "Basic".to_owned(),
                realm: "proxy".to_owned(),
            },
            "user",
            "pass",
        )
        .expect("basic credentials");
        assert_eq!(basic.target, SubresourceAuthTarget::ProxyHeader);
        assert_eq!(basic.scheme, SubresourceAuthScheme::Basic);

        let digest = subresource_auth_credentials_for_challenge(
            &SubresourceAuthChallenge {
                source: "Proxy".to_owned(),
                scheme: "digest".to_owned(),
                realm: "proxy".to_owned(),
            },
            "user",
            "pass",
        )
        .expect("digest credentials");
        assert_eq!(digest.target, SubresourceAuthTarget::Proxy);
        assert_eq!(digest.scheme, SubresourceAuthScheme::Digest);
    }
}
