/// Breaks a shared IFC text stream while preserving CSS `break-spaces`
/// trailing-space semantics that Parley 0.10 does not model directly.
pub(crate) fn break_inline_lines(
    context: &InlineFormattingContext,
    layout: &mut Layout<TextBrush>,
    max_advance: Option<f32>,
) {
    layout.break_all_lines(max_advance);
    let Some(width) = max_advance.filter(|width| width.is_finite() && *width > 0.0) else {
        return;
    };
    if !context
        .text_units
        .iter()
        .any(|unit| unit.break_spaces_opportunity)
    {
        return;
    }

    // Parley hangs an overflowing U+0020 on the preceding line. That is
    // correct for normal whitespace but not for `break-spaces`, where every
    // preserved space occupies line width. Identify only the lines where the
    // initial break actually overflowed through trailing whitespace.
    let tolerance = width.abs().max(1.0) * f32::EPSILON * 8.0;
    let adjust_lines = layout
        .lines()
        .map(|line| {
            let metrics = line.metrics();
            let line_range = line.text_range();
            metrics.hanging_advance > 0.0
                && metrics.advance > width + tolerance
                && overlapping_output_ranges(&context.text_units, &line_range)
                    .iter()
                    .any(|unit| unit.break_spaces_opportunity)
        })
        .collect::<Vec<_>>();
    if !adjust_lines.iter().any(|adjust| *adjust) {
        return;
    }

    // Moving the affected line width one representable step inward makes the
    // last fitting preserved space use Parley's normal overflowing-space
    // commit. Restore the real CSS width on every committed line so alignment
    // and fragments still observe the containing block, not the breaker shim.
    let adjusted_width = (width - tolerance).max(0.0);
    let mut breaker = layout.break_lines();
    breaker.state_mut().set_layout_max_advance(width);
    let mut line_index = 0;
    let mut use_normal_breaking = false;
    while !breaker.is_done() {
        let line_width = if adjust_lines.get(line_index).copied().unwrap_or(false) {
            adjusted_width
        } else {
            width
        };
        breaker.state_mut().set_line_max_advance(line_width);
        match breaker.break_next() {
            Some(parley::YieldData::LineBreak(_)) => {
                breaker.set_prior_line_width(width);
                line_index += 1;
            }
            Some(
                parley::YieldData::MaxHeightExceeded(_) | parley::YieldData::InlineBoxBreak(_),
            ) => {
                // Neither condition is produced by Moli's rectangular
                // IFC input. Fall back to the already supported normal
                // breaker instead of looping or publishing a partial layout.
                use_normal_breaking = true;
                break;
            }
            None => break,
        }
    }
    breaker.finish();
    if use_normal_breaking {
        layout.break_all_lines(Some(width));
    }
}

/// Reads Parley's line items together with their CSS content contribution.
/// Parley retains line-edge spaces for positioning and selection. Collapse
/// their contribution here before resolving vertical metrics, while keeping
/// every item in the same order for painting and fragment geometry.
fn line_items_with_content<'a>(
    context: &'a InlineFormattingContext,
    layout: &'a Layout<TextBrush>,
    line: &parley::Line<'a, TextBrush>,
) -> impl Iterator<Item = (PositionedLayoutItem<'a, TextBrush>, bool)> + 'a {
    let has_content = |item: &PositionedLayoutItem<'_, TextBrush>| match item {
        PositionedLayoutItem::GlyphRun(glyph_run) => {
            glyph_run.style().brush.paint && glyph_run.glyphs().next().is_some()
        }
        PositionedLayoutItem::InlineBox(positioned) => context
            .object(positioned.id)
            .is_some_and(|object| object.role == InlineObjectRole::Atomic),
    };
    let only_collapsible_spaces = |item: &PositionedLayoutItem<'_, TextBrush>| match item {
        PositionedLayoutItem::GlyphRun(glyph_run) => {
            glyph_run_is_collapsible_whitespace(context, glyph_run)
        }
        PositionedLayoutItem::InlineBox(_) => false,
    };
    // CSS whitespace contribution follows logical input order, before bidi
    // reordering. Parley's visual item order can put an interior space outside
    // the two atomic objects surrounding it in the logical stream.
    let logical_range = |item: &PositionedLayoutItem<'_, TextBrush>| match item {
        PositionedLayoutItem::GlyphRun(glyph_run) => glyph_run
            .run()
            .clusters()
            .filter(|cluster| std::ptr::eq(cluster.style(), glyph_run.style()))
            .map(|cluster| cluster.text_range())
            .reduce(|left, right| left.start.min(right.start)..left.end.max(right.end)),
        PositionedLayoutItem::InlineBox(positioned) => usize::try_from(positioned.id)
            .ok()
            .and_then(|index| layout.inline_boxes().nth(index))
            .map(|object| object.index..object.index),
    };
    let mut content_range: Option<Range<usize>> = None;
    if context.uses_quirks_line_height {
        for item in line.items() {
            if has_content(&item)
                && !only_collapsible_spaces(&item)
                && let Some(range) = logical_range(&item)
            {
                content_range = Some(content_range.map_or(range.clone(), |previous| {
                    previous.start.min(range.start)..previous.end.max(range.end)
                }));
            }
        }
    }
    line.items().map(move |item| {
        let interior = || {
            content_range.as_ref().is_some_and(|content| {
                logical_range(&item)
                    .is_some_and(|range| range.start >= content.start && range.end <= content.end)
            })
        };
        let contributes = has_content(&item)
            && (!context.uses_quirks_line_height || !only_collapsible_spaces(&item) || interior());
        (item, contributes)
    })
}

fn glyph_run_is_collapsible_whitespace(
    context: &InlineFormattingContext,
    glyph_run: &parley::GlyphRun<'_, TextBrush>,
) -> bool {
    let mut found = false;
    let only_spaces = glyph_run
        .run()
        .clusters()
        .filter(|cluster| std::ptr::eq(cluster.style(), glyph_run.style()))
        .all(|cluster| {
            found = true;
            let units = overlapping_output_ranges(&context.text_units, &cluster.text_range());
            !units.is_empty() && units.iter().all(|unit| unit.collapsible_whitespace)
        });
    found && only_spaces
}

/// Builds the pass-local vertical placement sidecar that Parley 0.10 does not
/// provide for CSS `vertical-align`. The sidecar leaves Parley's shaped data
/// immutable and applies the same offsets to glyph projection, atomic boxes,
/// out-of-flow static positions, and fragment geometry.
pub(crate) fn measure_inline_lines(
    context: &InlineFormattingContext,
    layout: &Layout<TextBrush>,
    atomic_baseline_ascents: &[Option<f32>],
    structural_edge_contributions: &[InlineEdgeContribution],
    float_line_clearances: &[f32],
) -> InlineLineMetrics {
    resolve_inline_lines(
        context,
        layout,
        atomic_baseline_ascents,
        structural_edge_contributions,
        float_line_clearances,
        None,
    )
}

pub(crate) fn build_inline_line_placements(
    context: &InlineFormattingContext,
    layout: &Layout<TextBrush>,
    atomic_baseline_ascents: &[Option<f32>],
    structural_edge_contributions: &[InlineEdgeContribution],
    float_line_clearances: &[f32],
) -> (Vec<InlineLinePlacement>, InlineLineMetrics) {
    let mut placements = Vec::with_capacity(layout.lines().len());
    let metrics = resolve_inline_lines(
        context,
        layout,
        atomic_baseline_ascents,
        structural_edge_contributions,
        float_line_clearances,
        Some(&mut placements),
    );
    (placements, metrics)
}

fn resolve_inline_lines(
    context: &InlineFormattingContext,
    layout: &Layout<TextBrush>,
    atomic_baseline_ascents: &[Option<f32>],
    structural_edge_contributions: &[InlineEdgeContribution],
    float_line_clearances: &[f32],
    mut placements: Option<&mut Vec<InlineLinePlacement>>,
) -> InlineLineMetrics {
    let mut result = InlineLineMetrics::default();
    let mut preceding_adjustment = 0.0;
    let mut unadjusted_line_top = 0.0;

    for (line_index, line) in layout.lines().enumerate() {
        let metrics = line.metrics();
        let raw_top = unadjusted_line_top;
        let raw_bottom = raw_top + metrics.line_height.max(0.0);
        let mut geometries = line_items_with_content(context, layout, &line)
            .map(|(item, contributes_to_line)| match item {
                PositionedLayoutItem::GlyphRun(glyph_run) => {
                    let run = glyph_run.run();
                    let run_metrics = run.font_metrics();
                    let paint = glyph_run.style().brush.paint;
                    let style_index = glyph_run
                        .glyphs()
                        .next()
                        .map(|_| usize::from(glyph_run.style_index()));
                    let structural_parent =
                        style_index.map_or(context.root_style, |index| context.style_parent(index));
                    let primary_strut = style_index
                        .and_then(|index| context.font_metrics.get(index).copied().flatten())
                        .map(|metrics| inline_strut_metrics(metrics, true));
                    let bounds = glyph_line_bounds(
                        primary_strut,
                        run_metrics,
                        run.line_height(),
                        context.box_includes_used_font_metrics(structural_parent),
                    );
                    InlineItemVerticalGeometry {
                        bounds,
                        initial_top: glyph_run.baseline() + bounds.top,
                        structural_parent,
                        object_index: None,
                        vertical_align: InlineVerticalAlign::default(),
                        // Parley may expose an empty root-style run next to
                        // float/out-of-flow placeholders. It carries the font
                        // style but no glyph geometry and is not in-flow line
                        // content by itself.
                        contributes_to_line,
                        creates_line: contributes_to_line,
                        glyph_key: if paint {
                            style_index.map(|index| (run.index(), index))
                        } else {
                            None
                        },
                        anchor: LineVerticalAnchor::Root,
                        relative_offset: 0.0,
                    }
                }
                PositionedLayoutItem::InlineBox(positioned) => {
                    let object = context.object(positioned.id);
                    let object_index = usize::try_from(positioned.id).ok();
                    let internal_baseline_ascent = object
                        .filter(|object| object.role == InlineObjectRole::Atomic)
                        .and(object_index)
                        .and_then(|index| atomic_baseline_ascents.get(index).copied().flatten());
                    let is_atomic =
                        object.is_some_and(|object| object.role == InlineObjectRole::Atomic);
                    let baseline_ascent = internal_baseline_ascent
                        .or_else(|| is_atomic.then_some(positioned.height))
                        .unwrap_or_default();
                    InlineItemVerticalGeometry {
                        bounds: if is_atomic {
                            InlineVerticalBounds {
                                top: -baseline_ascent,
                                bottom: positioned.height - baseline_ascent,
                            }
                        } else {
                            InlineVerticalBounds::ZERO
                        },
                        initial_top: positioned.y,
                        structural_parent: object
                            .and_then(|object| object.ancestors.last().copied())
                            .unwrap_or(context.root_style),
                        object_index,
                        vertical_align: if is_atomic {
                            object
                                .map(|object| object.vertical_align)
                                .unwrap_or_default()
                        } else {
                            InlineVerticalAlign::default()
                        },
                        contributes_to_line,
                        creates_line: object.is_some_and(|object| match object.role {
                            InlineObjectRole::Atomic => true,
                            InlineObjectRole::StartEdge | InlineObjectRole::EndEdge => object_index
                                .and_then(|index| structural_edge_contributions.get(index))
                                .is_some_and(|edge| edge.creates_line),
                            InlineObjectRole::Float | InlineObjectRole::OutOfFlow => false,
                        }),
                        glyph_key: None,
                        anchor: LineVerticalAnchor::Root,
                        relative_offset: 0.0,
                    }
                }
            })
            .collect::<Vec<_>>();
        // Parley keeps forced breaks as clusters without positioned glyphs.
        // In quirks mode their metrics are a fallback for their own empty box,
        // resolved after that box's content rather than for the whole line.
        let line_break =
            if context.uses_quirks_line_height && line.break_reason() == BreakReason::Explicit {
                line_break_metrics(context, layout, &line)
            } else {
                None
            };
        let mut states = build_line_inline_box_states(
            context,
            layout,
            line.text_range(),
            &geometries,
            line_break.map(|(box_id, _)| box_id),
        );
        let mut state_indices = BTreeMap::new();
        for (index, state) in states.iter().enumerate() {
            state_indices.insert(state.box_id.index(), index);
        }
        let phantom = css_line_is_phantom(
            line.break_reason(),
            geometries.iter().any(|geometry| geometry.creates_line),
        );
        for state in &mut states {
            state.parent = state_indices.get(&state.parent_box.index()).copied();
            state.alignment.anchor = state
                .parent
                .map_or(LineVerticalAnchor::Root, LineVerticalAnchor::State);
        }
        for geometry in &mut geometries {
            let box_id = geometry
                .edge(context)
                .map_or(geometry.structural_parent, |object| object.box_id);
            geometry.anchor = state_indices
                .get(&box_id.index())
                .copied()
                .map_or(LineVerticalAnchor::Root, LineVerticalAnchor::State);
        }
        let line_break = line_break.map(|(box_id, bounds)| {
            let anchor = state_indices
                .get(&box_id.index())
                .copied()
                .map_or(LineVerticalAnchor::Root, LineVerticalAnchor::State);
            (anchor, bounds)
        });

        let fallback_root_bounds = InlineVerticalBounds {
            top: metrics.block_min_coord - metrics.baseline,
            bottom: metrics.block_max_coord - metrics.baseline,
        };
        let mut root_bounds = (!phantom && !context.uses_quirks_line_height).then(|| {
            context
                .parent_strut
                .map_or(fallback_root_bounds, InlineVerticalBounds::from_strut)
        });
        for state in &mut states {
            state.line_contribution =
                (!phantom && !context.uses_quirks_line_height && state.has_strut_content)
                    .then_some(state.strut)
                    .flatten()
                    .map(InlineVerticalBounds::from_strut);
        }

        // One pending list per structural target plus one for the root line
        // box. Top/bottom descendants are resolved only after the target's
        // other aligned descendants have established its subtree metrics.
        let root_pending_index = states.len();
        let mut pending = vec![Vec::<PendingLineAlignment>::new(); states.len() + 1];

        for (item_index, geometry) in geometries.iter_mut().enumerate() {
            // Text supplies its own strut through glyph_line_bounds below.
            // An empty inline only contributes if this fragment has used
            // inline-axis border/padding; margin alone is insufficient.
            if geometry
                .object_index
                .and_then(|index| structural_edge_contributions.get(index))
                .is_some_and(|edge| edge.has_border_or_padding)
                && let LineVerticalAnchor::State(index) = geometry.anchor
                && let Some(strut) = states[index].strut
            {
                include_in_parent(
                    InlineVerticalBounds::from_strut(strut),
                    Some(index),
                    &mut states,
                    &mut root_bounds,
                );
            }
            if !geometry.contributes_to_line {
                continue;
            }
            let parent = match geometry.anchor {
                LineVerticalAnchor::State(index) => Some(index),
                LineVerticalAnchor::Root => None,
            };
            if matches!(
                geometry.vertical_align.kind,
                LayoutInlineAlignment::Top | LayoutInlineAlignment::Bottom
            ) {
                let target =
                    nearest_top_or_bottom_target(&states, parent).unwrap_or(root_pending_index);
                pending[target].push(PendingLineAlignment {
                    member: PendingLineMember::Item(item_index),
                    bounds: geometry.bounds,
                    vertical_align: geometry.vertical_align,
                });
                continue;
            }
            let offset = non_edge_vertical_offset(
                geometry.vertical_align,
                alignment_reference(context, &states, parent),
                geometry.bounds,
            );
            geometry.relative_offset = offset;
            include_in_parent(
                geometry.bounds.shifted(offset),
                parent,
                &mut states,
                &mut root_bounds,
            );
        }

        let mut state_order = (0..states.len()).collect::<Vec<_>>();
        state_order.sort_by_key(|index| std::cmp::Reverse(states[*index].depth));
        for state_index in state_order.iter().copied() {
            let target_pending = std::mem::take(&mut pending[state_index]);
            let mut target_metrics = states[state_index].line_contribution.take();
            resolve_pending_alignments(
                target_pending,
                LineVerticalAnchor::State(state_index),
                &mut target_metrics,
                &mut states,
                &mut geometries,
            );
            states[state_index].line_contribution = target_metrics.or_else(|| {
                line_break
                    .filter(|(anchor, _)| *anchor == LineVerticalAnchor::State(state_index))
                    .map(|(_, bounds)| bounds)
            });

            let parent = states[state_index].parent;
            let vertical_align = states[state_index].vertical_align;
            // Empty boxes still have a position. Text-edge alignments activate
            // a zero-sized participant, as Blink's pending alignment does;
            // length/baseline/middle shifts do not create a height operand.
            if matches!(
                vertical_align.kind,
                LayoutInlineAlignment::TextTop | LayoutInlineAlignment::TextBottom
            ) {
                states[state_index]
                    .line_contribution
                    .get_or_insert(InlineVerticalBounds::ZERO);
            }
            let state_bounds = states[state_index]
                .line_contribution
                .unwrap_or(InlineVerticalBounds::ZERO);
            if matches!(
                vertical_align.kind,
                LayoutInlineAlignment::Top | LayoutInlineAlignment::Bottom
            ) {
                let target =
                    nearest_top_or_bottom_target(&states, parent).unwrap_or(root_pending_index);
                pending[target].push(PendingLineAlignment {
                    member: PendingLineMember::State(state_index),
                    bounds: state_bounds,
                    vertical_align,
                });
                continue;
            }
            let offset = non_edge_vertical_offset(
                vertical_align,
                alignment_reference(context, &states, parent),
                state_bounds,
            );
            states[state_index].alignment.relative_offset = offset;
            if let Some(contribution) = states[state_index].line_contribution {
                include_in_parent(
                    contribution.shifted(offset),
                    parent,
                    &mut states,
                    &mut root_bounds,
                );
            }
        }

        resolve_pending_alignments(
            std::mem::take(&mut pending[root_pending_index]),
            LineVerticalAnchor::Root,
            &mut root_bounds,
            &mut states,
            &mut geometries,
        );
        root_bounds = root_bounds.or_else(|| {
            line_break
                .filter(|(anchor, _)| *anchor == LineVerticalAnchor::Root)
                .map(|(_, bounds)| bounds)
        });

        let bounds = if phantom {
            InlineVerticalBounds::ZERO
        } else if context.uses_quirks_line_height {
            root_bounds.unwrap_or(InlineVerticalBounds::ZERO)
        } else {
            root_bounds.unwrap_or(fallback_root_bounds)
        };
        let line_height = bounds.height();
        if !phantom {
            // CSS baseline adjustment can remove phantom lines or change line
            // heights. Keep float avoidance as a minimum top, so neither that
            // adjustment nor Parley's height sum discards the clearance.
            let clearance = float_line_clearances
                .get(line_index)
                .copied()
                .unwrap_or(0.0);
            preceding_adjustment += (clearance - raw_top - preceding_adjustment).max(0.0);
        }
        let root_baseline = raw_top + preceding_adjustment - bounds.top;

        if !phantom {
            result.has_non_phantom_line = true;
            result.first_baseline.get_or_insert(root_baseline);
            result.last_baseline = Some(root_baseline);
        }

        // Intrinsic and flex/grid probes need only the resolved line height
        // and baselines. The following state walk and vectors exist solely to
        // place final glyphs, atomic objects, and structural fragments.
        if let Some(placements) = placements.as_mut() {
            // Place alignment anchors before the states that reference them.
            for state_index in state_order.iter().rev().copied() {
                states[state_index].alignment.global_offset =
                    states[state_index].alignment.relative_offset
                        + anchor_global_offset(states[state_index].alignment.anchor, &states);
            }
            let item_offsets = geometries
                .iter()
                .map(|geometry| {
                    let desired_top = root_baseline
                        + anchor_global_offset(geometry.anchor, &states)
                        + geometry.relative_offset
                        + geometry.bounds.top;
                    desired_top - geometry.initial_top
                })
                .collect::<Vec<_>>();
            let glyph_offsets = geometries
                .iter()
                .zip(&item_offsets)
                .filter_map(|(geometry, offset)| {
                    let (run_index, style_index) = geometry.glyph_key?;
                    Some(InlineGlyphOffset {
                        run_index,
                        style_index,
                        offset: *offset,
                    })
                })
                .collect();
            let box_block_placements = states
                .iter()
                .filter_map(|state| {
                    let strut = state.strut?;
                    let baseline = root_baseline + state.alignment.global_offset;
                    // An empty closing fragment has no font box only when
                    // its whole quirks line has no resolved vertical metrics.
                    // Content with zero height still retains the font box.
                    let (top, height) = if context.uses_quirks_line_height
                        && !state.has_strut_content
                        && root_bounds.is_none()
                    {
                        (baseline, 0.0)
                    } else {
                        (
                            baseline - strut.text_ascent,
                            (strut.text_ascent + strut.text_descent).max(0.0),
                        )
                    };
                    Some(InlineBoxBlockPlacement {
                        box_id: state.box_id,
                        top,
                        height,
                    })
                })
                .collect();
            placements.push(InlineLinePlacement {
                line_index,
                rect: PaintRect::new(
                    metrics.inline_min_coord + metrics.offset,
                    raw_top + preceding_adjustment,
                    metrics.advance,
                    line_height,
                ),
                baseline: root_baseline,
                phantom,
                content_offset: root_baseline - metrics.baseline,
                item_offsets,
                glyph_offsets,
                box_block_placements,
            });
        }
        // Parley already excludes an empty terminal line from layout.height().
        // Do not subtract its inherited metrics again after an oversized atom
        // has forced an emergency break at the end of the paragraph.
        let measured_height = if line_index + 1 == layout.len() && line.is_empty() {
            0.0
        } else {
            raw_bottom - raw_top
        };
        preceding_adjustment += line_height - measured_height;
        unadjusted_line_top += metrics.line_height.max(0.0);
    }

    result.line_expansion = preceding_adjustment;
    result
}

#[derive(Clone, Copy, Debug)]
struct InlineItemVerticalGeometry {
    /// Line-height bounds relative to this item's own alignment baseline.
    bounds: InlineVerticalBounds,
    /// Parley's original block-start coordinate for converting the resolved
    /// baseline back into an item delta.
    initial_top: f32,
    structural_parent: LayoutBoxId,
    /// Source object identity; its role and used edge contributions stay in
    /// their input records rather than being copied into vertical geometry.
    object_index: Option<usize>,
    vertical_align: InlineVerticalAlign,
    /// Whether this item supplies block-axis geometry to the line.
    contributes_to_line: bool,
    /// Whether this item prevents the line from being a CSS phantom line box.
    /// Structural inline edges with non-zero inline-axis decorations create a
    /// line without themselves affecting its block-axis height.
    creates_line: bool,
    glyph_key: Option<(usize, usize)>,
    anchor: LineVerticalAnchor,
    relative_offset: f32,
}

impl InlineItemVerticalGeometry {
    /// Structural edges align to their own box rather than to their parent.
    fn edge<'a>(&self, context: &'a InlineFormattingContext) -> Option<&'a InlineObject> {
        let object = context.objects.get(self.object_index?)?;
        matches!(
            object.role,
            InlineObjectRole::StartEdge | InlineObjectRole::EndEdge
        )
        .then_some(object)
    }
}

fn line_break_metrics(
    context: &InlineFormattingContext,
    layout: &Layout<TextBrush>,
    line: &parley::Line<'_, TextBrush>,
) -> Option<(LayoutBoxId, InlineVerticalBounds)> {
    line.runs().find_map(|run| {
        let cluster = run
            .clusters()
            .find(|cluster| cluster.is_hard_line_break())?;
        let style_index = layout
            .styles()
            .iter()
            .position(|style| std::ptr::eq(style, cluster.style()))?;
        let structural_parent = context.style_parent(style_index);
        let primary_strut =
            context.font_metrics[style_index].map(|metrics| inline_strut_metrics(metrics, true));
        let bounds = glyph_line_bounds(
            primary_strut,
            run.font_metrics(),
            run.line_height(),
            context.box_includes_used_font_metrics(structural_parent),
        );
        Some((structural_parent, bounds))
    })
}

#[derive(Clone, Copy, Debug)]
struct LineInlineBoxState {
    box_id: LayoutBoxId,
    parent_box: LayoutBoxId,
    parent: Option<usize>,
    depth: usize,
    vertical_align: InlineVerticalAlign,
    strut: Option<InlineStrutMetrics>,
    /// Content and start edges, plus closing edges in standards mode,
    /// retain this box's strut and the struts of its structural ancestors.
    has_strut_content: bool,
    /// Bounds participating in the line-height union, independent of font
    /// geometry and the alignment of this fragment. None differs from ZERO.
    line_contribution: Option<InlineVerticalBounds>,
    alignment: InlineBoxAlignment,
}

#[derive(Clone, Copy, Debug)]
struct InlineBoxAlignment {
    anchor: LineVerticalAnchor,
    relative_offset: f32,
    global_offset: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LineVerticalAnchor {
    Root,
    State(usize),
}

#[derive(Clone, Copy, Debug)]
enum PendingLineMember {
    State(usize),
    Item(usize),
}

#[derive(Clone, Copy, Debug)]
struct PendingLineAlignment {
    member: PendingLineMember,
    bounds: InlineVerticalBounds,
    vertical_align: InlineVerticalAlign,
}

#[derive(Clone, Copy, Debug)]
struct InlineVerticalBounds {
    top: f32,
    bottom: f32,
}

impl InlineVerticalBounds {
    const ZERO: Self = Self {
        top: 0.0,
        bottom: 0.0,
    };

    fn from_strut(strut: InlineStrutMetrics) -> Self {
        Self {
            top: -strut.line_ascent,
            bottom: strut.line_descent,
        }
    }

    fn shifted(self, offset: f32) -> Self {
        Self {
            top: self.top + offset,
            bottom: self.bottom + offset,
        }
    }

    fn height(self) -> f32 {
        (self.bottom - self.top).max(0.0)
    }

    fn include(&mut self, other: Self) {
        self.top = self.top.min(other.top);
        self.bottom = self.bottom.max(other.bottom);
    }
}

fn glyph_line_bounds(
    primary_strut: Option<InlineStrutMetrics>,
    used_font: &parley::FontMetrics,
    used_line_height: f32,
    include_used_font_metrics: bool,
) -> InlineVerticalBounds {
    let used_strut = inline_strut_metrics(
        InlineFontMetrics {
            ascent: used_font.ascent,
            descent: used_font.descent,
            line_height: used_line_height,
            x_height: used_font.x_height.unwrap_or(used_font.ascent * 0.56),
        },
        true,
    );
    let used_bounds = InlineVerticalBounds::from_strut(used_strut);
    let mut bounds = primary_strut.map_or(used_bounds, InlineVerticalBounds::from_strut);
    if include_used_font_metrics {
        bounds.include(used_bounds);
    }
    bounds
}

fn build_line_inline_box_states(
    context: &InlineFormattingContext,
    layout: &Layout<TextBrush>,
    line_range: Range<usize>,
    geometries: &[InlineItemVerticalGeometry],
    line_break_box: Option<LayoutBoxId>,
) -> Vec<LineInlineBoxState> {
    let mut present = std::collections::BTreeSet::new();
    let mut strut_boxes = std::collections::BTreeSet::new();
    for unit in overlapping_output_ranges(&context.text_units, &line_range) {
        for ancestor in &unit.ancestors {
            mark_structural_path(context, *ancestor, &mut present);
            if !unit.control {
                mark_structural_path(context, *ancestor, &mut strut_boxes);
            }
        }
    }
    for geometry in geometries {
        mark_structural_path(context, geometry.structural_parent, &mut present);
        if geometry.contributes_to_line {
            mark_structural_path(context, geometry.structural_parent, &mut strut_boxes);
        }
        if let Some(object) = geometry.edge(context) {
            mark_structural_path(context, object.box_id, &mut present);
            // A zero-size closing edge still retains its standards strut.
            // Parley can carry a close after a collapsed trailing space onto
            // the next line; that close belongs to the preceding fragment.
            let follows_wrapped_space = || {
                geometry
                    .object_index
                    .and_then(|index| layout.inline_boxes().nth(index))
                    .filter(|edge| edge.index <= line_range.start)
                    .is_some_and(|edge| {
                        context
                            .text_units
                            .partition_point(|unit| unit.output_range.end <= edge.index)
                            .checked_sub(1)
                            .and_then(|index| context.text_units.get(index))
                            .is_some_and(|unit| {
                                unit.output_range.end == edge.index
                                    && unit.collapsible_whitespace
                                    && unit.ancestors.contains(&object.box_id)
                            })
                    })
            };
            if object.role == InlineObjectRole::StartEdge
                || (!context.uses_quirks_line_height
                    && (geometry.creates_line || !follows_wrapped_space()))
            {
                mark_structural_path(context, object.box_id, &mut strut_boxes);
            }
        }
    }
    if let Some(box_id) = line_break_box {
        mark_structural_path(context, box_id, &mut present);
    }

    context
        .structural_boxes
        .iter()
        .filter(|state| present.contains(&state.box_id.index()))
        .map(|state| LineInlineBoxState {
            box_id: state.box_id,
            parent_box: state.parent,
            parent: None,
            depth: structural_box_depth(context, state.box_id),
            vertical_align: state.vertical_align,
            strut: state.strut,
            has_strut_content: strut_boxes.contains(&state.box_id.index()),
            line_contribution: None,
            alignment: InlineBoxAlignment {
                anchor: LineVerticalAnchor::Root,
                relative_offset: 0.0,
                global_offset: 0.0,
            },
        })
        .collect()
}

fn mark_structural_path(
    context: &InlineFormattingContext,
    mut box_id: LayoutBoxId,
    present: &mut std::collections::BTreeSet<usize>,
) {
    while box_id != context.root_style {
        let Some(state) = context.structural_box(box_id) else {
            break;
        };
        if !present.insert(box_id.index()) {
            break;
        }
        box_id = state.parent;
    }
}

fn structural_box_depth(context: &InlineFormattingContext, mut box_id: LayoutBoxId) -> usize {
    let mut depth = 0;
    while box_id != context.root_style {
        let Some(state) = context.structural_box(box_id) else {
            break;
        };
        depth += 1;
        box_id = state.parent;
    }
    depth
}

fn alignment_reference(
    context: &InlineFormattingContext,
    states: &[LineInlineBoxState],
    parent: Option<usize>,
) -> Option<InlineStrutMetrics> {
    parent
        .and_then(|index| states.get(index).and_then(|state| state.strut))
        .or_else(|| parent.is_none().then_some(context.parent_strut).flatten())
}

fn include_in_parent(
    bounds: InlineVerticalBounds,
    parent: Option<usize>,
    states: &mut [LineInlineBoxState],
    root_bounds: &mut Option<InlineVerticalBounds>,
) {
    let target = parent
        .and_then(|index| {
            states
                .get_mut(index)
                .map(|state| &mut state.line_contribution)
        })
        .unwrap_or(root_bounds);
    match target {
        Some(metrics) => metrics.include(bounds),
        None => *target = Some(bounds),
    }
}

fn nearest_top_or_bottom_target(
    states: &[LineInlineBoxState],
    mut parent: Option<usize>,
) -> Option<usize> {
    while let Some(index) = parent {
        let state = &states[index];
        if matches!(
            state.vertical_align.kind,
            LayoutInlineAlignment::Top | LayoutInlineAlignment::Bottom
        ) {
            return Some(index);
        }
        parent = state.parent;
    }
    None
}

fn resolve_pending_alignments(
    pending: Vec<PendingLineAlignment>,
    target_anchor: LineVerticalAnchor,
    target_metrics: &mut Option<InlineVerticalBounds>,
    states: &mut [LineInlineBoxState],
    geometries: &mut [InlineItemVerticalGeometry],
) {
    if pending.is_empty() {
        return;
    }
    let aligned = target_metrics.unwrap_or(InlineVerticalBounds::ZERO);
    let mut maximum = aligned;
    for child in &pending {
        let height = child.bounds.height();
        if height <= maximum.height() {
            continue;
        }
        maximum = match child.vertical_align.kind {
            LayoutInlineAlignment::Top => InlineVerticalBounds {
                top: aligned.top,
                bottom: aligned.top + height,
            },
            LayoutInlineAlignment::Bottom => InlineVerticalBounds {
                top: aligned.bottom - height,
                bottom: aligned.bottom,
            },
            _ => maximum,
        };
    }
    for child in pending {
        let offset = match child.vertical_align.kind {
            LayoutInlineAlignment::Top => maximum.top - child.bounds.top,
            LayoutInlineAlignment::Bottom => maximum.bottom - child.bounds.bottom,
            _ => 0.0,
        } - child.vertical_align.baseline_shift;
        match child.member {
            PendingLineMember::State(index) => {
                states[index].alignment.anchor = target_anchor;
                states[index].alignment.relative_offset = offset;
            }
            PendingLineMember::Item(index) => {
                geometries[index].anchor = target_anchor;
                geometries[index].relative_offset = offset;
            }
        }
        let shifted = child.bounds.shifted(offset);
        match target_metrics {
            Some(metrics) => metrics.include(shifted),
            None => *target_metrics = Some(shifted),
        }
    }
}

fn anchor_global_offset(anchor: LineVerticalAnchor, states: &[LineInlineBoxState]) -> f32 {
    match anchor {
        LineVerticalAnchor::Root => 0.0,
        LineVerticalAnchor::State(index) => states
            .get(index)
            .map_or(0.0, |state| state.alignment.global_offset),
    }
}

/// CSS line boxes ending in a preserved newline exist even when they contain
/// no paintable item. Parley's explicit break reason covers both preserved
/// segment breaks and the normalized `<br>` control.
fn css_line_is_phantom(break_reason: BreakReason, has_in_flow_content: bool) -> bool {
    !has_in_flow_content && break_reason != BreakReason::Explicit
}

fn non_edge_vertical_offset(
    vertical_align: InlineVerticalAlign,
    parent: Option<InlineStrutMetrics>,
    item: InlineVerticalBounds,
) -> f32 {
    let baseline_shift = -vertical_align.baseline_shift;
    let (parent_text_top, parent_text_bottom, parent_x_height) = parent
        .map_or((0.0, 0.0, 0.0), |strut| {
            (-strut.text_ascent, strut.text_descent, strut.x_height)
        });
    let alignment_shift = match vertical_align.kind {
        LayoutInlineAlignment::Baseline => 0.0,
        LayoutInlineAlignment::TextTop => parent_text_top - item.top,
        LayoutInlineAlignment::Middle => -parent_x_height * 0.5 - (item.top + item.bottom) * 0.5,
        LayoutInlineAlignment::TextBottom => parent_text_bottom - item.bottom,
        LayoutInlineAlignment::Top | LayoutInlineAlignment::Bottom => 0.0,
    };
    alignment_shift + baseline_shift
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
struct SourceFragmentKey {
    box_index: usize,
    source_byte_start: usize,
    source_byte_end: usize,
    source_utf16_start: usize,
    source_utf16_end: usize,
    line_index: usize,
    rtl: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct FragmentAccumulator {
    min_x: Option<f32>,
    min_y: Option<f32>,
    max_x: Option<f32>,
    max_y: Option<f32>,
    has_start_edge: bool,
    has_end_edge: bool,
}

impl FragmentAccumulator {
    fn include(&mut self, rect: PaintRect) {
        self.include_inline_axis(rect.x, rect.width);
        self.min_y = Some(self.min_y.map_or(rect.y, |value| value.min(rect.y)));
        self.max_y = Some(self.max_y.map_or(rect.y + rect.height, |value| {
            value.max(rect.y + rect.height)
        }));
    }

    fn include_inline_axis(&mut self, x: f32, width: f32) {
        self.min_x = Some(self.min_x.map_or(x, |value| value.min(x)));
        self.max_x = Some(self.max_x.map_or(x + width, |value| value.max(x + width)));
    }

    fn include_block_axis(&mut self, y: f32, height: f32) {
        self.min_y = Some(self.min_y.map_or(y, |value| value.min(y)));
        self.max_y = Some(self.max_y.map_or(y + height, |value| value.max(y + height)));
    }

    fn rect(self, fallback_block_rect: PaintRect) -> Option<PaintRect> {
        let min_x = self.min_x?;
        let min_y = self.min_y.unwrap_or(fallback_block_rect.y);
        let max_y = self
            .max_y
            .unwrap_or(fallback_block_rect.y + fallback_block_rect.height);
        Some(PaintRect::new(
            min_x,
            min_y,
            (self.max_x? - min_x).max(0.0),
            (max_y - min_y).max(0.0),
        ))
    }
}

fn ranges_overlap(left: &Range<usize>, right: &Range<usize>) -> bool {
    left.start < right.end && right.start < left.end
}

trait HasInlineOutputRange {
    fn output_range(&self) -> &Range<usize>;
}

impl HasInlineOutputRange for InlineTextUnit {
    fn output_range(&self) -> &Range<usize> {
        &self.output_range
    }
}

impl HasInlineOutputRange for InlineSourceMapEntry {
    fn output_range(&self) -> &Range<usize> {
        &self.output_range
    }
}

/// Returns the contiguous slice intersecting `target` from an output-ordered
/// inline map. Normalization produces non-overlapping ranges, except that a
/// single output range can have multiple source origins (for example CRLF
/// merged across text nodes). Visual glyph clusters are not ordered under
/// bidi, so two binary searches are used instead of a stateful cursor.
fn overlapping_output_ranges<'a, T>(items: &'a [T], target: &Range<usize>) -> &'a [T]
where
    T: HasInlineOutputRange,
{
    if target.is_empty() {
        return &items[..0];
    }
    let start = items.partition_point(|item| item.output_range().end <= target.start);
    let end = start + items[start..].partition_point(|item| item.output_range().start < target.end);
    &items[start..end]
}

fn output_ranges_are_monotonic<T>(items: &[T]) -> bool
where
    T: HasInlineOutputRange,
{
    items.windows(2).all(|pair| {
        pair[0].output_range().start <= pair[1].output_range().start
            && pair[0].output_range().end <= pair[1].output_range().end
    })
}

