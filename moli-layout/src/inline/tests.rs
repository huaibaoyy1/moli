use super::*;

#[test]
fn ordered_output_range_lookup_handles_duplicates_gaps_and_bidi_order() {
    let source = |output_range: Range<usize>| InlineSourceMapEntry {
        output_range,
        box_id: LayoutBoxId::from_index(1),
        source_byte_range: 0..1,
        source_utf16_range: 0..1,
    };
    let entries = vec![
        source(0..1),
        source(1..2),
        source(1..2),
        source(2..5),
        source(7..9),
    ];
    assert!(output_ranges_are_monotonic(&entries));
    assert!(!output_ranges_are_monotonic(&[source(1..3), source(0..4),]));
    assert!(!output_ranges_are_monotonic(&[source(0..4), source(1..3),]));
    let ranges = |query: Range<usize>| {
        overlapping_output_ranges(&entries, &query)
            .iter()
            .map(|entry| entry.output_range.clone())
            .collect::<Vec<_>>()
    };

    assert_eq!(ranges(1..3), vec![1..2, 1..2, 2..5]);
    // Visual clusters may query logical text in either direction.
    assert_eq!(ranges(7..8), vec![7..9]);
    assert_eq!(ranges(0..1), vec![0..1]);
    assert!(ranges(5..7).is_empty());
    assert!(ranges(2..2).is_empty());
}

#[test]
fn normal_line_height_unites_metrics_from_the_shaped_fallback_font() {
    let primary = InlineStrutMetrics {
        line_ascent: 8.0,
        line_descent: 2.0,
        text_ascent: 8.0,
        text_descent: 2.0,
        x_height: 4.0,
    };
    let fallback = parley::FontMetrics {
        ascent: 18.0,
        descent: 6.0,
        leading: 6.0,
        ..parley::FontMetrics::fallback(0.0)
    };

    let explicit = glyph_line_bounds(Some(primary), &fallback, 30.0, false);
    assert_eq!(explicit.top, -8.0);
    assert_eq!(explicit.bottom, 2.0);

    let normal = glyph_line_bounds(Some(primary), &fallback, 30.0, true);
    assert_eq!(normal.top, -21.0);
    assert_eq!(normal.bottom, 9.0);
}

#[test]
fn text_edge_alignment_excludes_line_height_leading() {
    let strut = inline_strut_metrics(
        InlineFontMetrics {
            ascent: 10.0,
            descent: 2.0,
            line_height: 20.0,
            x_height: 5.0,
        },
        false,
    );
    let baseline = strut.line_ascent;

    assert_eq!(baseline - strut.line_ascent, 0.0);
    assert_eq!(baseline - strut.text_ascent, 4.0);
    assert_eq!(baseline + strut.text_descent, 16.0);
    assert_eq!(baseline + strut.line_descent, 20.0);
    assert_eq!(
        non_edge_vertical_offset(
            InlineVerticalAlign {
                kind: LayoutInlineAlignment::TextTop,
                baseline_shift: 0.0,
            },
            Some(strut),
            InlineVerticalBounds {
                top: -baseline,
                bottom: 8.0 - baseline,
            },
        ),
        4.0,
    );
}

#[test]
fn explicit_break_prevents_an_otherwise_empty_line_from_being_phantom() {
    assert!(!css_line_is_phantom(BreakReason::Explicit, false));
    assert!(css_line_is_phantom(BreakReason::None, false));
    assert!(!css_line_is_phantom(BreakReason::None, true));
}

#[test]
fn parley_forced_break_and_optional_editor_tail_map_to_css_phantom_lines() {
    let text = "\n";
    let mut font_context = parley::FontContext::new();
    let mut layout_context = parley::LayoutContext::<TextBrush>::new();
    let mut builder = layout_context.style_run_builder(&mut font_context, text, 1.0, true);
    let style = builder.push_style(TextStyle::default());
    builder.push_style_run(style, ..);
    let mut layout = builder.build(text);
    layout.break_all_lines(None);

    let mut lines = layout.lines();
    let forced_break_line = lines.next().expect("preserved newline must create a line");
    assert_eq!(forced_break_line.break_reason(), BreakReason::Explicit);
    assert!(!css_line_is_phantom(
        forced_break_line.break_reason(),
        false,
    ));
    for editor_tail in lines {
        let break_reason = editor_tail.break_reason();
        assert!(
            css_line_is_phantom(break_reason, false),
            "Parley editor tail must not become an extra CSS line box: {break_reason:?}"
        );
    }
}

#[test]
fn closing_inline_edges_remain_on_the_forced_break_line() {
    for (bidi, reopen_inline, inner_line, outer_line) in [
        (InlineUnicodeBidi::Normal, false, 0, 0),
        (InlineUnicodeBidi::Embed, false, 1, 1),
        (InlineUnicodeBidi::Normal, true, 0, 1),
    ] {
        let root = LayoutBoxId::from_index(0);
        let outer = LayoutBoxId::from_index(1);
        let inner = LayoutBoxId::from_index(2);
        let atom = LayoutBoxId::from_index(3);
        let reopened = LayoutBoxId::from_index(4);
        let align = InlineVerticalAlign::default();
        let mut normalizer = InlineNormalizer::new(root);
        normalizer.open_inline(
            outer,
            InlineUnicodeBidi::Normal,
            InlineDirection::Ltr,
            &[],
            align,
        );
        normalizer.open_inline(inner, bidi, InlineDirection::Ltr, &[outer], align);
        normalizer.push_object(
            atom,
            InlineObjectRole::Atomic,
            InlineBoxKind::InFlow,
            &[outer, inner],
            align,
        );
        normalizer.hard_break(inner, &[outer, inner]);
        normalizer.close_inline(inner, &[outer], align);
        if reopen_inline {
            normalizer.open_inline(
                reopened,
                InlineUnicodeBidi::Normal,
                InlineDirection::Ltr,
                &[outer],
                align,
            );
            normalizer.close_inline(reopened, &[outer], align);
        }
        normalizer.close_inline(outer, &[], align);
        normalizer.hard_break(root, &[]);
        let input = normalizer.finish();

        let mut font_context = parley::FontContext::new();
        let mut layout_context = parley::LayoutContext::<TextBrush>::new();
        let mut builder =
            layout_context.style_run_builder(&mut font_context, &input.text, 1.0, true);
        let style = builder.push_style(TextStyle::default());
        builder.push_style_run(style, ..);
        let anchors = input.projected_object_anchors();
        for (id, (_, object, kind)) in input.objects.iter().enumerate() {
            builder.push_inline_box_with_bidi(
                InlineBox {
                    id: id as u64,
                    kind: *kind,
                    index: anchors[id],
                    width: 1.0,
                    height: 20.0,
                    baseline: None,
                    vertical_align: parley::VerticalAlign::default(),
                },
                object.role.parley_bidi(),
            );
        }
        let mut layout = builder.build(&input.text);
        layout.break_all_lines(None);

        for (box_id, expected_line) in [(inner, inner_line), (outer, outer_line)] {
            let object_id = input
                .objects
                .iter()
                .position(|(_, object, _)| {
                    object.box_id == box_id && object.role == InlineObjectRole::EndEdge
                })
                .unwrap() as u64;
            let actual_line = layout.lines().position(|line| {
                line.items().any(|item| {
                    matches!(item, PositionedLayoutItem::InlineBox(item) if item.id == object_id)
                })
            });
            assert_eq!(
                actual_line,
                Some(expected_line),
                "{bidi:?}, reopen={reopen_inline}, box={box_id:?}"
            );
        }
    }
}

#[test]
fn preserved_breaks_balance_nested_bidi_contexts_without_synthetic_dom_sources() {
    for mode in [
        InlineWhiteSpaceCollapse::Preserve,
        InlineWhiteSpaceCollapse::PreserveBreaks,
        InlineWhiteSpaceCollapse::BreakSpaces,
    ] {
        let root = LayoutBoxId::from_index(0);
        let outer = LayoutBoxId::from_index(1);
        let inner = LayoutBoxId::from_index(2);
        let text = LayoutBoxId::from_index(3);
        let align = InlineVerticalAlign::default();
        let mut normalizer = InlineNormalizer::new(root);
        normalizer.open_inline(
            outer,
            InlineUnicodeBidi::IsolateOverride,
            InlineDirection::Rtl,
            &[],
            align,
        );
        normalizer.open_inline(
            inner,
            InlineUnicodeBidi::Embed,
            InlineDirection::Ltr,
            &[outer],
            align,
        );
        normalizer.push_text(
            text,
            "a\r\nb",
            mode,
            InlineTextTransform::None,
            &[outer, inner],
        );
        normalizer.close_inline(inner, &[outer], align);
        normalizer.close_inline(outer, &[], align);
        assert!(normalizer.bidi_contexts.is_empty());
        let input = normalizer.finish();
        assert_eq!(
            input.text,
            "\u{2067}\u{202e}\u{202a}a\u{202c}\u{202c}\u{2069}\n\u{2067}\u{202e}\u{202a}b\u{202c}\u{202c}\u{2069}"
        );
        let newline = input.text.find('\n').unwrap();
        assert_eq!(input.source_map.len(), 4);
        assert_eq!(input.source_map[1].output_range, newline..newline + 1);
        assert_eq!(input.source_map[2].output_range, newline..newline + 1);
        for (index, source) in input.source_map.iter().enumerate() {
            assert_eq!(source.box_id, text);
            assert_eq!(source.source_byte_range, index..index + 1);
            assert_eq!(source.source_utf16_range, index..index + 1);
        }
        assert!(
            input
                .units
                .iter()
                .filter(|unit| unit.control)
                .all(|unit| unit.sources.is_empty())
        );
        assert!(output_ranges_are_monotonic(&input.source_map));
    }
}

#[test]
fn pending_carriage_return_breaks_before_entering_the_next_bidi_context() {
    let root = LayoutBoxId::from_index(0);
    let outer = LayoutBoxId::from_index(1);
    let inner = LayoutBoxId::from_index(2);
    let text = LayoutBoxId::from_index(3);
    let align = InlineVerticalAlign::default();
    let mut normalizer = InlineNormalizer::new(root);
    normalizer.open_inline(
        outer,
        InlineUnicodeBidi::Embed,
        InlineDirection::Ltr,
        &[],
        align,
    );
    normalizer.push_text(
        text,
        "\r",
        InlineWhiteSpaceCollapse::Preserve,
        InlineTextTransform::None,
        &[outer],
    );
    normalizer.open_inline(
        inner,
        InlineUnicodeBidi::Isolate,
        InlineDirection::Rtl,
        &[outer],
        align,
    );
    normalizer.close_inline(inner, &[outer], align);
    normalizer.close_inline(outer, &[], align);
    let input = normalizer.finish();
    assert_eq!(
        input.text,
        "\u{202a}\u{202c}\n\u{202a}\u{2067}\u{2069}\u{202c}"
    );
    assert_eq!(input.source_map.len(), 1);
    assert_eq!(input.source_map[0].source_byte_range, 0..1);
    assert_eq!(input.source_map[0].source_utf16_range, 0..1);
    let anchors = input.projected_object_anchors();
    assert_eq!(anchors[1], "\u{202a}\u{202c}\n\u{202a}\u{2067}".len());
}

#[test]
fn parley_shaped_layout_can_be_rebroken_across_probe_widths() {
    let text = "alpha beta gamma delta epsilon";
    let mut font_context = parley::FontContext::new();
    let mut layout_context = parley::LayoutContext::<TextBrush>::new();
    let mut builder = layout_context.style_run_builder(&mut font_context, text, 1.0, true);
    let style = builder.push_style(TextStyle::default());
    builder.push_style_run(style, ..);
    let shaped = builder.build(text);
    let mut reused = shaped.clone();

    let signature = |layout: &Layout<TextBrush>| {
        (
            layout.width(),
            layout.full_width(),
            layout.height(),
            layout
                .lines()
                .map(|line| (line.text_range(), line.break_reason(), *line.metrics()))
                .collect::<Vec<_>>(),
        )
    };

    // Exercise the same order used by Taffy: intrinsic constraints may
    // alternate with definite widths, and a scrollbar correction may ask
    // the accepted paragraph to break at another width later in the pass.
    for width in [45.0, 160.0, 65.0, 160.0] {
        reused.break_all_lines(Some(width));
        let mut fresh = shaped.clone();
        fresh.break_all_lines(Some(width));
        assert_eq!(signature(&reused), signature(&fresh));
    }
}

#[test]
fn parley_probe_reset_removes_justification_before_intrinsic_widths() {
    let text = "alpha beta gamma delta epsilon zeta eta theta";
    let mut font_context = parley::FontContext::new();
    let mut layout_context = parley::LayoutContext::<TextBrush>::new();
    let mut builder = layout_context.style_run_builder(&mut font_context, text, 1.0, true);
    let style = builder.push_style(TextStyle::default());
    builder.push_style_run(style, ..);
    let shaped = builder.build(text);
    let expected = shaped.calculate_content_widths();
    let mut reused = shaped.clone();

    reused.break_all_lines(Some(120.0));
    reused.align(
        parley::Alignment::Justify,
        parley::AlignmentOptions {
            align_when_overflowing: false,
            last_line_alignment: None,
        },
    );
    let justified = reused.calculate_content_widths();
    assert_eq!(
        justified.max, expected.max,
        "Parley keeps line justification separate from intrinsic shaped advances"
    );

    reset_inline_layout_for_probe(&mut reused);
    let restored = reused.calculate_content_widths();
    assert_eq!(restored.min, expected.min);
    assert_eq!(restored.max, expected.max);
    assert!(
        reused.is_empty(),
        "a fresh probe must not retain the previous line output"
    );
}

#[test]
fn pure_text_content_width_cache_is_keyed_and_object_probes_bypass_it() {
    let text = "alpha beta gamma delta";
    let mut font_context = parley::FontContext::new();
    let mut layout_context = parley::LayoutContext::<TextBrush>::new();
    let mut builder = layout_context.style_run_builder(&mut font_context, text, 1.0, true);
    let style = builder.push_style(TextStyle::default());
    builder.push_style_run(style, ..);
    let layout = builder.build(text);
    let options = parley::IndentOptions::default();
    let mut memo = InlineContentWidthsMemo::default();

    let first = memo.content_widths_for_probe(&layout, 0.0, options);
    let second = memo.content_widths_for_probe(&layout, 0.0, options);
    assert_eq!(first.min, second.min);
    assert_eq!(first.max, second.max);
    assert_eq!(memo.hits, 1);

    let changed_options = parley::IndentOptions {
        each_line: true,
        hanging: false,
    };
    memo.content_widths_for_probe(&layout, 12.0, changed_options);
    assert_eq!(memo.hits, 1);
    assert_eq!(
        memo.entry.expect("cache must be populated").key,
        InlineContentWidthsCacheKey::new(12.0, changed_options),
    );

    let cached = memo.entry;
    let mut object_builder =
        layout_context.style_run_builder(&mut font_context, text, 1.0, true);
    let object_style = object_builder.push_style(TextStyle::default());
    object_builder.push_style_run(object_style, ..);
    object_builder.push_inline_box(InlineBox {
        id: 0,
        kind: InlineBoxKind::InFlow,
        index: 5,
        width: 20.0,
        height: 10.0,
        baseline: None,
        vertical_align: parley::VerticalAlign::default(),
    });
    let mut object_layout = object_builder.build(text);
    let object_first = memo.content_widths_for_probe(&object_layout, 12.0, changed_options);
    object_layout.inline_boxes_mut().next().unwrap().width = 60.0;
    let object_second = memo.content_widths_for_probe(&object_layout, 12.0, changed_options);
    assert!(object_second.max > object_first.max);
    assert_eq!(memo.hits, 1);
    assert_eq!(
        memo.entry.map(|entry| entry.key),
        cached.map(|entry| entry.key),
        "a dynamic inline-object probe must neither reuse nor replace the pure-text cache",
    );
}

#[test]
fn intrinsic_line_summary_matches_materialized_line_placements() {
    let root = LayoutBoxId::from_index(0);
    let text = "first line\nsecond line";
    let mut font_context = parley::FontContext::new();
    let mut layout_context = parley::LayoutContext::<TextBrush>::new();
    let mut builder = layout_context.style_run_builder(&mut font_context, text, 1.0, true);
    let style = builder.push_style(TextStyle::default());
    builder.push_style_run(style, ..);
    let mut layout = builder.build(text);
    layout.break_all_lines(Some(80.0));

    let context = InlineFormattingContext {
        root_style: root,
        measurement_layout: Some(layout.clone()),
        laid_out: None,
        content_widths: InlineContentWidthsMemo::default(),
        text_units: Vec::new(),
        source_map: Vec::new(),
        selection: None,
        objects: Vec::new(),
        font_metrics: vec![None],
        parent_strut: None,
        uses_quirks_line_height: false,
        root_includes_used_font_metrics: false,
        style_parents: vec![root],
        structural_boxes: Vec::new(),
        line_placements: Vec::new(),
        fragments: InlineFragments::default(),
    };
    let summary = measure_inline_lines(&context, &layout, &[], &[], &[]);
    let (placements, materialized_summary) =
        build_inline_line_placements(&context, &layout, &[], &[], &[]);

    assert_eq!(summary, materialized_summary);
    assert_eq!(placements.len(), layout.lines().len());
    assert_eq!(
        placements
            .iter()
            .find(|line| !line.phantom)
            .map(|line| line.baseline),
        summary.first_baseline
    );
    assert_eq!(
        placements
            .iter()
            .rev()
            .find(|line| !line.phantom)
            .map(|line| line.baseline),
        summary.last_baseline
    );
}

#[test]
fn fragment_positions_match_parley_with_bidi_boxes_spacing_and_alignment() {
    let text = "office a\u{301} אבג alpha beta gamma delta אבג end";
    let split = text.find('א').unwrap();
    let root = LayoutBoxId::from_index(0);
    for direction in [parley::BaseDirection::Ltr, parley::BaseDirection::Rtl] {
        for alignment in [
            parley::Alignment::Start,
            parley::Alignment::Center,
            parley::Alignment::Justify,
        ] {
            let mut font_context = parley::FontContext::new();
            let mut layout_context = parley::LayoutContext::<TextBrush>::new();
            let mut builder =
                layout_context.style_run_builder(&mut font_context, text, 1.0, true);
            builder.set_base_direction(direction);
            let first = builder.push_style(TextStyle {
                letter_spacing: 0.75,
                word_spacing: 2.25,
                ..TextStyle::default()
            });
            let second = builder.push_style(TextStyle {
                font_size: 20.0,
                letter_spacing: -0.25,
                ..TextStyle::default()
            });
            builder.push_style_run(first, ..split);
            builder.push_style_run(second, split..);
            for (id, (index, width)) in [(0, 8.125), (split, 11.75), (text.len(), 5.5)]
                .into_iter()
                .enumerate()
            {
                builder.push_inline_box(InlineBox {
                    id: id as u64,
                    kind: InlineBoxKind::InFlow,
                    index,
                    width,
                    height: 10.0,
                    baseline: None,
                    vertical_align: parley::VerticalAlign::default(),
                });
            }
            let mut layout = builder.build(text);
            layout.set_text_indent(9.25, parley::IndentOptions::default());
            layout.break_all_lines(Some(120.0));
            layout.align(alignment, parley::AlignmentOptions::default());
            assert!(layout.lines().len() > 1);
            assert!(
                layout
                    .lines()
                    .flat_map(|line| line.runs())
                    .any(|run| run.is_rtl())
            );
            assert!(
                layout
                    .lines()
                    .flat_map(|line| line.runs())
                    .any(|run| !run.is_rtl())
            );
            let mut utf16_offset = 0;
            let source_map = text
                .char_indices()
                .map(|(start, ch)| {
                    let utf16_start = utf16_offset;
                    utf16_offset += ch.len_utf16();
                    InlineSourceMapEntry {
                        output_range: start..start + ch.len_utf8(),
                        box_id: root,
                        source_byte_range: start..start + ch.len_utf8(),
                        source_utf16_range: utf16_start..utf16_offset,
                    }
                })
                .collect();
            let text_units = text
                .char_indices()
                .map(|(start, ch)| InlineTextUnit {
                    output_range: start..start + ch.len_utf8(),
                    style_box: root,
                    ancestors: vec![root],
                    sources: Vec::new(),
                    control: false,
                    collapsible_whitespace: false,
                    break_spaces_opportunity: false,
                })
                .collect();
            let context = InlineFormattingContext {
                root_style: root,
                measurement_layout: None,
                laid_out: None,
                content_widths: InlineContentWidthsMemo::default(),
                text_units,
                source_map,
                selection: None,
                objects: Vec::new(),
                font_metrics: Vec::new(),
                parent_strut: None,
                uses_quirks_line_height: false,
                root_includes_used_font_metrics: false,
                style_parents: Vec::new(),
                structural_boxes: Vec::new(),
                line_placements: Vec::new(),
                fragments: InlineFragments::default(),
            };
            let fragments = build_inline_fragments(&context, &layout, &[]);
            assert!(!fragments.text.is_empty());
            for fragment in fragments.text {
                let line = layout.lines().nth(fragment.line_index).unwrap();
                // 使用Parley独立的位置结果作为CSSOM文字几何参照，覆盖连字和跨字符图形簇。
                let bounds = line
                    .runs()
                    .flat_map(|run| run.visual_clusters())
                    .filter(|cluster| {
                        let range = cluster.text_range();
                        range.start < fragment.source_byte_range.end
                            && fragment.source_byte_range.start < range.end
                    })
                    .map(|cluster| {
                        let x =
                            line.metrics().inline_min_coord + cluster.visual_offset().unwrap();
                        (x, x + cluster.advance().max(0.0))
                    });
                let (left, right) = bounds
                    .reduce(|(left, right), (x, end)| (left.min(x), right.max(end)))
                    .unwrap();
                assert_eq!(fragment.rect.x, left, "{direction:?}, {alignment:?}");
                assert!((fragment.rect.right() - right).abs() < 0.001);
            }
        }
    }
}

fn normalize(
    chunks: &[(LayoutBoxId, &str)],
    mode: InlineWhiteSpaceCollapse,
    transform: InlineTextTransform,
) -> InlineBuildInput {
    let root = LayoutBoxId::from_index(0);
    let mut normalizer = InlineNormalizer::new(root);
    for (box_id, text) in chunks {
        normalizer.push_text(*box_id, text, mode, transform, &[root]);
    }
    normalizer.finish()
}

#[test]
fn preserve_merges_crlf_across_adjacent_text_nodes_with_both_origins() {
    let first = LayoutBoxId::from_index(1);
    let second = LayoutBoxId::from_index(2);
    let input = normalize(
        &[(first, "A\r"), (second, "\nB")],
        InlineWhiteSpaceCollapse::Preserve,
        InlineTextTransform::None,
    );

    assert_eq!(input.text, "A\nB");
    assert_eq!(
        input.source_map,
        vec![
            InlineSourceMapEntry {
                output_range: 0..1,
                box_id: first,
                source_byte_range: 0..1,
                source_utf16_range: 0..1,
            },
            InlineSourceMapEntry {
                output_range: 1..2,
                box_id: first,
                source_byte_range: 1..2,
                source_utf16_range: 1..2,
            },
            InlineSourceMapEntry {
                output_range: 1..2,
                box_id: second,
                source_byte_range: 0..1,
                source_utf16_range: 0..1,
            },
            InlineSourceMapEntry {
                output_range: 2..3,
                box_id: second,
                source_byte_range: 1..2,
                source_utf16_range: 1..2,
            },
        ]
    );
}

#[test]
fn collapse_turns_a_cjk_segment_break_into_space_across_text_nodes() {
    let first = LayoutBoxId::from_index(1);
    let second = LayoutBoxId::from_index(2);
    let input = normalize(
        &[(first, "\u{4e2d}\n"), (second, "\u{6587}")],
        InlineWhiteSpaceCollapse::Collapse,
        InlineTextTransform::None,
    );

    assert_eq!(input.text, "\u{4e2d} \u{6587}");
    assert_eq!(input.source_map.len(), 3);
    assert_eq!(input.source_map[0].box_id, first);
    assert_eq!(input.source_map[0].source_byte_range, 0..3);
    assert_eq!(input.source_map[0].source_utf16_range, 0..1);
    assert_eq!(input.source_map[1].output_range, 3..4);
    assert_eq!(input.source_map[1].box_id, first);
    assert_eq!(input.source_map[1].source_byte_range, 3..4);
    assert_eq!(input.source_map[1].source_utf16_range, 1..2);
    assert_eq!(input.source_map[2].box_id, second);
    assert_eq!(input.source_map[2].source_byte_range, 0..3);
    assert_eq!(input.source_map[2].source_utf16_range, 0..1);
}

#[test]
fn break_spaces_inserts_non_source_break_controls_after_preserved_spaces() {
    let text = LayoutBoxId::from_index(1);
    let input = normalize(
        &[(text, "A  B")],
        InlineWhiteSpaceCollapse::BreakSpaces,
        InlineTextTransform::None,
    );

    assert_eq!(input.text, "A \u{200B} \u{200B}B");
    assert_eq!(input.units.iter().filter(|unit| unit.control).count(), 2);
    assert_eq!(
        input
            .units
            .iter()
            .filter(|unit| unit.break_spaces_opportunity)
            .count(),
        2
    );
    assert_eq!(input.source_map.len(), 4);
    assert!(
        input
            .source_map
            .iter()
            .all(|entry| { &input.text[entry.output_range.clone()] != "\u{200B}" })
    );
}

#[test]
fn collapsed_spaces_remain_in_dom_order_across_inline_boundaries() {
    let root = LayoutBoxId::from_index(0);
    let first_inline = LayoutBoxId::from_index(1);
    let first_text = LayoutBoxId::from_index(2);
    let outer_space = LayoutBoxId::from_index(3);
    let second_inline = LayoutBoxId::from_index(4);
    let second_text = LayoutBoxId::from_index(5);
    let trailing_text = LayoutBoxId::from_index(6);
    let mut normalizer = InlineNormalizer::new(root);

    normalizer.open_inline(
        first_inline,
        InlineUnicodeBidi::Normal,
        InlineDirection::Ltr,
        &[],
        InlineVerticalAlign::default(),
    );
    normalizer.push_text(
        first_text,
        "A",
        InlineWhiteSpaceCollapse::Collapse,
        InlineTextTransform::None,
        &[first_inline],
    );
    normalizer.close_inline(first_inline, &[], InlineVerticalAlign::default());
    normalizer.push_text(
        outer_space,
        " ",
        InlineWhiteSpaceCollapse::Collapse,
        InlineTextTransform::None,
        &[],
    );
    normalizer.open_inline(
        second_inline,
        InlineUnicodeBidi::Embed,
        InlineDirection::Ltr,
        &[],
        InlineVerticalAlign::default(),
    );
    normalizer.push_text(
        second_text,
        "B ",
        InlineWhiteSpaceCollapse::Collapse,
        InlineTextTransform::None,
        &[second_inline],
    );
    normalizer.close_inline(second_inline, &[], InlineVerticalAlign::default());
    normalizer.push_text(
        trailing_text,
        "C",
        InlineWhiteSpaceCollapse::Collapse,
        InlineTextTransform::None,
        &[],
    );

    let input = normalizer.finish();
    assert_eq!(input.text, "A \u{202a}B \u{202c}C");
    assert_eq!(
        input
            .objects
            .iter()
            .map(|(index, object, _)| (*index, object.box_id, object.role))
            .collect::<Vec<_>>(),
        vec![
            (0, first_inline, InlineObjectRole::StartEdge),
            (1, first_inline, InlineObjectRole::EndEdge),
            (5, second_inline, InlineObjectRole::StartEdge),
            (7, second_inline, InlineObjectRole::EndEdge),
        ]
    );
    assert_eq!(input.units[1].output_range, 1..2);
    assert!(input.units[1].ancestors.is_empty());
    assert_eq!(input.units[4].output_range, 6..7);
    assert_eq!(input.units[4].ancestors, vec![second_inline]);
}

#[test]
fn uppercase_expansion_retains_byte_and_utf16_source_ranges() {
    let text = LayoutBoxId::from_index(1);
    let input = normalize(
        &[(text, "\u{df}\u{1f642}")],
        InlineWhiteSpaceCollapse::Preserve,
        InlineTextTransform::Uppercase,
    );

    assert_eq!(input.text, "SS\u{1f642}");
    assert_eq!(input.source_map.len(), 3);
    for entry in &input.source_map[..2] {
        assert_eq!(entry.box_id, text);
        assert_eq!(entry.source_byte_range, 0..2);
        assert_eq!(entry.source_utf16_range, 0..1);
    }
    assert_eq!(input.source_map[0].output_range, 0..1);
    assert_eq!(input.source_map[1].output_range, 1..2);
    assert_eq!(input.source_map[2].output_range, 2..6);
    assert_eq!(input.source_map[2].source_byte_range, 2..6);
    assert_eq!(input.source_map[2].source_utf16_range, 1..3);
}
