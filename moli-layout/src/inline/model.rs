
/// Resolve the relative inset applied after Parley has positioned an atomic
/// inline box. Taffy cannot do this itself because atomic IFC children are
/// represented as Parley inline objects and their final locations are written
/// back after line layout.
pub(crate) fn relative_atomic_inset_offset(
    style: &taffy::Style<style::Atom>,
    containing_block_size: Size<f32>,
    container_direction: InlineDirection,
) -> Point<f32> {
    let inset = taffy::Rect {
        left: style.inset.left.maybe_resolve(
            containing_block_size.width,
            crate::style::resolve_stylo_calc_value,
        ),
        right: style.inset.right.maybe_resolve(
            containing_block_size.width,
            crate::style::resolve_stylo_calc_value,
        ),
        top: style.inset.top.maybe_resolve(
            containing_block_size.height,
            crate::style::resolve_stylo_calc_value,
        ),
        bottom: style.inset.bottom.maybe_resolve(
            containing_block_size.height,
            crate::style::resolve_stylo_calc_value,
        ),
    };
    Point {
        x: if container_direction == InlineDirection::Rtl {
            inset
                .right
                .map(|value| -value)
                .or(inset.left)
                .unwrap_or(0.0)
        } else {
            inset
                .left
                .or(inset.right.map(|value| -value))
                .unwrap_or(0.0)
        },
        y: inset
            .top
            .or(inset.bottom.map(|value| -value))
            .unwrap_or(0.0),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct InlineSourceMapEntry {
    pub(crate) output_range: Range<usize>,
    pub(crate) box_id: LayoutBoxId,
    pub(crate) source_byte_range: Range<usize>,
    pub(crate) source_utf16_range: Range<usize>,
}

#[derive(Clone, Debug)]
pub(crate) struct InlineTextUnit {
    pub(crate) output_range: Range<usize>,
    pub(crate) style_box: LayoutBoxId,
    pub(crate) ancestors: Vec<LayoutBoxId>,
    pub(crate) sources: Vec<SourceOrigin>,
    pub(crate) control: bool,
    /// A normalized CSS space that can still collapse at a line boundary.
    pub(crate) collapsible_whitespace: bool,
    pub(crate) break_spaces_opportunity: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct SourceOrigin {
    pub(crate) box_id: LayoutBoxId,
    pub(crate) byte_range: Range<usize>,
    pub(crate) utf16_range: Range<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InlineObjectRole {
    Atomic,
    Float,
    OutOfFlow,
    StartEdge,
    EndEdge,
}

impl InlineObjectRole {
    fn parley_bidi(self) -> InlineBoxBidi {
        match self {
            Self::Atomic => InlineBoxBidi::Neutral,
            // Floating and static-position placeholders resolve a neutral
            // U+FFFC in bidi analysis only. An enclosing inline edge's level
            // may otherwise carry them across the following directional run.
            Self::Float | Self::OutOfFlow => InlineBoxBidi::Neutral,
            // CSS tag boundaries do not add bidi characters. Leading edges
            // follow the next participant, closing edges the preceding one.
            Self::StartEdge => InlineBoxBidi::InheritNext,
            Self::EndEdge => InlineBoxBidi::InheritPrevious,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct InlineObject {
    pub(crate) box_id: LayoutBoxId,
    pub(crate) role: InlineObjectRole,
    pub(crate) ancestors: Vec<LayoutBoxId>,
    /// The object's own computed `vertical-align`. Structural ancestor shifts
    /// are applied by the per-line inline box-state tree.
    pub(crate) vertical_align: InlineVerticalAlign,
}

/// Used inline-edge dimensions for one numeric layout probe. Margins can
/// create a line, but only border/padding retain an empty inline's line height
/// in quirks mode.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct InlineEdgeContribution {
    pub(crate) creates_line: bool,
    pub(crate) has_border_or_padding: bool,
}

/// Pass-owned metadata for one non-atomic inline box flattened into Parley.
///
/// Parley owns shaping and inline-axis breaking, while this hierarchy restores
/// the box states required by CSS line layout. It mirrors Blink's
/// `InlineBoxState`: every inline keeps its own font strut, parent, and
/// `vertical-align` instead of composing all ancestors onto each glyph run.
#[derive(Clone, Copy, Debug)]
pub(crate) struct InlineStructuralBox {
    pub(crate) box_id: LayoutBoxId,
    pub(crate) parent: LayoutBoxId,
    pub(crate) vertical_align: InlineVerticalAlign,
    pub(crate) strut: Option<InlineStrutMetrics>,
    pub(crate) include_used_font_metrics: bool,
}

#[derive(Debug)]
pub(crate) struct InlineFormattingContext {
    pub(crate) root_style: LayoutBoxId,
    /// Reusable Parley layout for intrinsic and final-width probes. Line
    /// breaking replaces only Parley's line output while retaining the shaped
    /// runs, clusters, glyphs, and their allocations, so probes must not clone
    /// the complete shaped paragraph.
    pub(crate) measurement_layout: Option<Layout<TextBrush>>,
    /// The accepted `PerformLayout` result consumed by paint and CSSOM. This is
    /// kept separate from the reusable measurement layout so a later intrinsic
    /// probe cannot overwrite the last accepted line layout.
    pub(crate) laid_out: Option<Layout<TextBrush>>,
    /// Pass-local memo for intrinsic widths of a pure-text paragraph. Numeric
    /// positioning buffers intentionally remain probe-local: retaining their
    /// capacity on every IFC increases the peak footprint of the fresh layout
    /// world more than it saves allocator traffic.
    pub(crate) content_widths: InlineContentWidthsMemo,
    pub(crate) text_units: Vec<InlineTextUnit>,
    pub(crate) source_map: Vec<InlineSourceMapEntry>,
    pub(crate) selection: Option<InlineSelection>,
    pub(crate) objects: Vec<InlineObject>,
    /// Primary-font metrics indexed by Parley's style index. Glyph runs may
    /// use fallback fonts, but their CSSOM rectangles and text-edge alignment
    /// retain these primary metrics. Only `line-height: normal` additionally
    /// unites the used font's metrics into the enclosing line box.
    pub(crate) font_metrics: Vec<Option<InlineFontMetrics>>,
    /// The IFC owner's primary-font strut used while reconstructing CSS line
    /// baselines. Fallback glyph fonts must not replace its line height or
    /// x-height.
    pub(crate) parent_strut: Option<InlineStrutMetrics>,
    /// Quirks and limited-quirks omit the block's strut and empty, undecorated
    /// inline struts from line height. Keep font metrics for alignment/paint.
    pub(crate) uses_quirks_line_height: bool,
    pub(crate) root_includes_used_font_metrics: bool,
    /// Direct structural parent of each shaped style. Including this identity
    /// in style deduplication prevents glyph runs from crossing a box-state
    /// boundary even when their paint/font properties are otherwise equal.
    pub(crate) style_parents: Vec<LayoutBoxId>,
    pub(crate) structural_boxes: Vec<InlineStructuralBox>,
    pub(crate) line_placements: Vec<InlineLinePlacement>,
    pub(crate) fragments: InlineFragments,
}

#[derive(Debug, Default)]
pub(crate) struct InlineContentWidthsMemo {
    entry: Option<InlineContentWidthsCache>,
    #[cfg(test)]
    hits: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct InlineContentWidthsCacheKey {
    indent_bits: u32,
    each_line: bool,
    hanging: bool,
}

impl InlineContentWidthsCacheKey {
    fn new(indent: f32, options: parley::IndentOptions) -> Self {
        Self {
            indent_bits: indent.to_bits(),
            each_line: options.each_line,
            hanging: options.hanging,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct InlineContentWidthsCache {
    key: InlineContentWidthsCacheKey,
    widths: parley::ContentWidths,
}

impl InlineContentWidthsMemo {
    /// Reuses intrinsic widths only when the IFC contains shaped text and no
    /// inline object whose width can change between Taffy probes.
    ///
    /// Parley deliberately recalculates content widths on every call. For a
    /// pure-text IFC, however, the scanned items and cluster advances are
    /// immutable for this fresh layout pass. The key includes text-indent so
    /// this adapter remains correct if Parley starts incorporating indentation
    /// into intrinsic widths in a future release.
    pub(crate) fn content_widths_for_probe(
        &mut self,
        layout: &Layout<TextBrush>,
        indent: f32,
        options: parley::IndentOptions,
    ) -> parley::ContentWidths {
        if layout.inline_boxes().len() != 0 {
            return layout.calculate_content_widths();
        }

        let key = InlineContentWidthsCacheKey::new(indent, options);
        if let Some(cached) = self.entry.filter(|cached| cached.key == key) {
            #[cfg(test)]
            {
                self.hits += 1;
            }
            return cached.widths;
        }

        let widths = layout.calculate_content_widths();
        self.entry = Some(InlineContentWidthsCache { key, widths });
        widths
    }
}

/// Restores the reusable Parley paragraph to its shaped, unbroken state before
/// another inline measurement probe.
///
/// `text-align: justify` mutates whitespace cluster advances. Parley undoes
/// those adjustments when a new line breaker is created, so this reset must
/// happen before intrinsic content widths are read for the next probe. Dropping
/// the breaker immediately also clears the previous line output while retaining
/// its vector capacity and all shaped runs, clusters, and glyphs.
pub(crate) fn reset_inline_layout_for_probe(layout: &mut Layout<TextBrush>) {
    drop(layout.break_lines());
}

/// Place CSS decorations around visual fragments after bidi reordering.
///
/// Edge widths still participate in logical line breaking. Their visual slots
/// follow CSS direction and descendant fragments, independently of the text's
/// resolved bidi levels. Process descendants first so nested decorations are
/// included when placing their parent's physical edges.
pub(crate) fn position_inline_edges<N: Copy + Debug + Eq + Hash>(
    world: &LayoutWorld<N>,
    context: &InlineFormattingContext,
    layout: &mut Layout<TextBrush>,
) {
    if !context.objects.iter().any(|object| {
        matches!(
            object.role,
            InlineObjectRole::StartEdge | InlineObjectRole::EndEdge
        )
    }) {
        return;
    }
    for line_index in 0..layout.len() {
        let line = layout.get(line_index).expect("known line");
        let mut ancestors = vec![Vec::new(); line.len()];
        for run in line.runs() {
            ancestors[run.index()] =
                overlapping_output_ranges(&context.text_units, &run.text_range())
                    .iter()
                    .filter(|unit| !unit.control)
                    .flat_map(|unit| unit.ancestors.iter().copied())
                    .collect();
        }
        let mut edges = BTreeMap::<usize, Vec<(usize, bool)>>::new();
        for (slot, inline_box) in line.inline_box_indices() {
            let Some(object) = context.object(inline_box.id) else {
                continue;
            };
            ancestors[slot] = object.ancestors.clone();
            if matches!(
                object.role,
                InlineObjectRole::StartEdge | InlineObjectRole::EndEdge
            ) {
                let physical_left = (object.role == InlineObjectRole::StartEdge)
                    == (world.boxes[object.box_id.index()].style.direction()
                        == InlineDirection::Ltr);
                edges
                    .entry(object.box_id.index())
                    .or_default()
                    .push((slot, physical_left));
            }
        }
        let mut edges = edges.into_iter().collect::<Vec<_>>();
        edges.sort_by_key(|(_, slots)| std::cmp::Reverse(ancestors[slots[0].0].len()));
        let mut order = (0..line.len()).collect::<Vec<_>>();
        for (box_index, mut slots) in edges {
            let original_position = order
                .iter()
                .position(|slot| slots.iter().any(|(edge, _)| edge == slot))
                .expect("edge on this line");
            order.retain(|slot| !slots.iter().any(|(edge, _)| edge == slot));
            let box_id = LayoutBoxId::from_index(box_index);
            let first = order
                .iter()
                .position(|slot| ancestors[*slot].contains(&box_id));
            let last = order
                .iter()
                .rposition(|slot| ancestors[*slot].contains(&box_id));
            slots.sort_by_key(|(_, left)| !left);
            if let (Some(first), Some(last)) = (first, last) {
                if let Some((slot, _)) = slots.iter().find(|(_, left)| !left) {
                    order.insert(last + 1, *slot);
                }
                if let Some((slot, _)) = slots.iter().find(|(_, left)| *left) {
                    order.insert(first, *slot);
                }
            } else {
                let position = original_position.min(order.len());
                order.splice(position..position, slots.iter().map(|(slot, _)| *slot));
            }
        }
        if order.iter().enumerate().any(|(index, &slot)| index != slot) {
            layout.reorder_line_items(line_index, &order);
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct InlineStrutMetrics {
    line_ascent: f32,
    line_descent: f32,
    text_ascent: f32,
    text_descent: f32,
    x_height: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum InlineSelection {
    Range(Range<usize>),
    Caret { offset: usize, color: PaintColor },
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct InlineLinePlacement {
    pub(crate) line_index: usize,
    pub(crate) rect: PaintRect,
    pub(crate) baseline: f32,
    /// CSS phantom line boxes retain positions for their inline descendants,
    /// but do not contribute height, baselines, or block margin-collapse
    /// barriers.
    pub(crate) phantom: bool,
    content_offset: f32,
    item_offsets: Vec<f32>,
    glyph_offsets: Vec<InlineGlyphOffset>,
    box_block_placements: Vec<InlineBoxBlockPlacement>,
}

/// Numeric line-box result shared by intrinsic measurement and final inline
/// placement. Intrinsic probes need these four values, but do not need the
/// per-item, per-glyph, and per-box vectors stored by [`InlineLinePlacement`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct InlineLineMetrics {
    pub(crate) line_expansion: f32,
    pub(crate) first_baseline: Option<f32>,
    pub(crate) last_baseline: Option<f32>,
    pub(crate) has_non_phantom_line: bool,
}

impl InlineLinePlacement {
    pub(crate) fn item_offset(&self, item_index: usize) -> f32 {
        self.item_offsets
            .get(item_index)
            .copied()
            .unwrap_or_default()
    }

    fn glyph_offset(&self, run_index: usize, style_index: usize) -> f32 {
        self.glyph_offsets
            .iter()
            .find(|offset| offset.run_index == run_index && offset.style_index == style_index)
            .map_or(self.content_offset, |offset| offset.offset)
    }

    pub(crate) fn translate_block_axis(&mut self, offset: f32) {
        self.rect.y += offset;
        self.baseline += offset;
        self.content_offset += offset;
        for item_offset in &mut self.item_offsets {
            *item_offset += offset;
        }
        for glyph_offset in &mut self.glyph_offsets {
            glyph_offset.offset += offset;
        }
        for box_placement in &mut self.box_block_placements {
            box_placement.top += offset;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct InlineGlyphOffset {
    run_index: usize,
    style_index: usize,
    offset: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct InlineBoxBlockPlacement {
    box_id: LayoutBoxId,
    top: f32,
    height: f32,
}

impl InlineFormattingContext {
    pub(crate) fn object(&self, id: u64) -> Option<&InlineObject> {
        usize::try_from(id)
            .ok()
            .and_then(|index| self.objects.get(index))
    }

    fn style_parent(&self, index: usize) -> LayoutBoxId {
        self.style_parents
            .get(index)
            .copied()
            .unwrap_or(self.root_style)
    }

    pub(crate) fn style_is_within_box(&self, index: usize, target: LayoutBoxId) -> bool {
        let mut current = Some(self.style_parent(index));
        while let Some(box_id) = current {
            if box_id == target {
                return true;
            }
            current = self.structural_box(box_id).map(|state| state.parent);
        }
        false
    }

    fn box_includes_used_font_metrics(&self, box_id: LayoutBoxId) -> bool {
        if box_id == self.root_style {
            return self.root_includes_used_font_metrics;
        }
        self.structural_box(box_id)
            .is_some_and(|state| state.include_used_font_metrics)
    }

    fn structural_box(&self, id: LayoutBoxId) -> Option<&InlineStructuralBox> {
        self.structural_boxes
            .iter()
            .find(|state| state.box_id == id)
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct InlineFragments {
    pub(crate) lines: Vec<InlineLineFragment>,
    pub(crate) text: Vec<InlineSourceFragment>,
    pub(crate) boxes: Vec<InlineBoxFragment>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct InlineLineFragment {
    pub(crate) line_index: usize,
    pub(crate) rect: PaintRect,
    /// Conservative glyph/decoration/shadow ink used only by capture culling.
    /// CSSOM line geometry continues to use `rect`.
    pub(crate) paint_bounds: InlinePaintBounds,
    pub(crate) baseline: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum InlinePaintBounds {
    #[default]
    Empty,
    Bounded(PaintRect),
    Unbounded,
}

impl InlinePaintBounds {
    fn include(&mut self, rect: PaintRect) {
        *self = match *self {
            Self::Empty => Self::Bounded(rect),
            Self::Bounded(current) => Self::Bounded(current.union(rect)),
            Self::Unbounded => Self::Unbounded,
        };
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct InlineSourceFragment {
    pub(crate) line_index: usize,
    pub(crate) box_id: LayoutBoxId,
    pub(crate) source_byte_range: Range<usize>,
    pub(crate) source_utf16_range: Range<usize>,
    pub(crate) rtl: bool,
    pub(crate) rect: PaintRect,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct InlineBoxFragment {
    pub(crate) line_index: usize,
    pub(crate) box_id: LayoutBoxId,
    pub(crate) rect: PaintRect,
    pub(crate) has_start_edge: bool,
    pub(crate) has_end_edge: bool,
}

pub(crate) fn build_inline_fragments(
    context: &InlineFormattingContext,
    layout: &Layout<TextBrush>,
    line_placements: &[InlineLinePlacement],
) -> InlineFragments {
    // Binary overlap lookup relies on both endpoints being monotonic. Validate
    // each immutable normalization product once, rather than rescanning the
    // complete maps for every visual glyph cluster in debug and test builds.
    debug_assert!(output_ranges_are_monotonic(&context.text_units));
    debug_assert!(output_ranges_are_monotonic(&context.source_map));
    let mut fragments = InlineFragments::default();
    let mut box_fragments = HashMap::<(usize, usize), FragmentAccumulator>::new();
    let mut source_fragments = HashMap::<SourceFragmentKey, FragmentAccumulator>::new();
    let style_paint_outsets = layout
        .styles()
        .iter()
        .map(text_style_paint_outsets)
        .collect::<Vec<_>>();

    for (line_index, line) in layout.lines().enumerate() {
        let metrics = line.metrics();
        let placement = line_placements
            .get(line_index)
            .filter(|placement| placement.line_index == line_index);
        let line_rect = placement.map_or_else(
            || {
                PaintRect::new(
                    metrics.inline_min_coord + metrics.offset,
                    metrics.block_min_coord,
                    metrics.advance,
                    (metrics.block_max_coord - metrics.block_min_coord).max(0.0),
                )
            },
            |placement| placement.rect,
        );
        fragments.lines.push(InlineLineFragment {
            line_index,
            rect: line_rect,
            paint_bounds: context
                .selection
                .as_ref()
                .map_or(InlinePaintBounds::Empty, |_| {
                    InlinePaintBounds::Bounded(line_rect)
                }),
            baseline: placement.map_or(metrics.baseline, |placement| placement.baseline),
        });
        if let Some(placement) = placement {
            for box_placement in &placement.box_block_placements {
                box_fragments
                    .entry((box_placement.box_id.index(), line_index))
                    .or_default()
                    .include_block_axis(box_placement.top, box_placement.height);
            }
        }

        // 一次合并视觉run和inline盒流，避免每个cluster重复扫描前面的行项目。
        let mut inline_boxes = line.inline_box_indices().peekable();
        let mut run_offset = metrics.offset;
        for run in line.runs() {
            while let Some((_, inline_box)) =
                inline_boxes.next_if(|(index, _)| *index < run.index())
            {
                run_offset += inline_box.width;
            }
            let mut cluster_offset = run_offset;
            // 分开累计run和cluster，保持Parley的位置舍入、间距和对齐语义。
            run_offset += run.advance();
            let run_metrics = run.font_metrics();
            for cluster in run.visual_clusters() {
                let range = cluster.text_range();
                let style_index = usize::from(cluster.style_index());
                let vertical_offset = placement.map_or(0.0, |placement| {
                    placement.glyph_offset(run.index(), style_index)
                });
                // CSSOM text quads use the typographic font box. CSS
                // `line-height` and its leading enlarge the containing line
                // box, but not LayoutText/Range geometry. This matches
                // Blink's InlineBoxState::text_top/text_height contract.
                let font_metrics = context
                    .font_metrics
                    .get(style_index)
                    .copied()
                    .flatten()
                    .map(|metrics| inline_strut_metrics(metrics, true));
                let ascent = font_metrics.map_or(run_metrics.ascent, |metrics| metrics.text_ascent);
                let descent =
                    font_metrics.map_or(run_metrics.descent, |metrics| metrics.text_descent);
                let rect = PaintRect::new(
                    metrics.inline_min_coord + cluster_offset,
                    metrics.baseline - ascent + vertical_offset,
                    cluster.advance().max(0.0),
                    (ascent + descent).max(0.0),
                );
                cluster_offset += cluster.advance();
                if let Some(style) = layout.styles().get(style_index)
                    && style.brush.paint
                {
                    // Parley exposes typographic cluster boxes rather than
                    // exact outline bounds. A two-em guard is deliberately
                    // conservative for italic/color-glyph overhang, while the
                    // style sidecar adds arbitrary CSS shadow/decoration
                    // displacement. This work happens once, alongside final
                    // fragment materialization, not during every paint.
                    let glyph_guard = run.font_size().max(0.0) * 2.0 + 1.0;
                    let line = &mut fragments.lines[line_index];
                    match style_paint_outsets.get(style_index).copied().flatten() {
                        Some(outsets) => {
                            line.paint_bounds.include(outsets.outset(rect, glyph_guard))
                        }
                        None => line.paint_bounds = InlinePaintBounds::Unbounded,
                    }
                }
                for unit in overlapping_output_ranges(&context.text_units, &range) {
                    for ancestor in &unit.ancestors {
                        box_fragments
                            .entry((ancestor.index(), line_index))
                            .or_default()
                            .include_inline_axis(rect.x, rect.width);
                    }
                }
                for source in overlapping_output_ranges(&context.source_map, &range) {
                    source_fragments
                        .entry(SourceFragmentKey {
                            box_index: source.box_id.index(),
                            source_byte_start: source.source_byte_range.start,
                            source_byte_end: source.source_byte_range.end,
                            source_utf16_start: source.source_utf16_range.start,
                            source_utf16_end: source.source_utf16_range.end,
                            line_index,
                            rtl: cluster.is_rtl(),
                        })
                        .or_default()
                        .include(rect);
                }
            }
        }

        for (item_index, item) in line.items().enumerate() {
            let PositionedLayoutItem::InlineBox(positioned) = item else {
                continue;
            };
            let Some(object) = context.object(positioned.id) else {
                continue;
            };
            let rect = (object.role == InlineObjectRole::Atomic).then(|| {
                PaintRect::new(
                    positioned.x,
                    positioned.y
                        + placement.map_or(0.0, |placement| placement.item_offset(item_index)),
                    positioned.width.max(0.0),
                    positioned.height.max(0.0),
                )
            });
            for ancestor in &object.ancestors {
                let accumulator = box_fragments
                    .entry((ancestor.index(), line_index))
                    .or_default();
                if let Some(rect) = rect {
                    accumulator.include_inline_axis(rect.x, rect.width);
                } else if matches!(
                    object.role,
                    InlineObjectRole::StartEdge | InlineObjectRole::EndEdge
                ) {
                    accumulator.include_inline_axis(positioned.x, positioned.width);
                }
            }
            match object.role {
                InlineObjectRole::StartEdge | InlineObjectRole::EndEdge => {
                    let accumulator = box_fragments
                        .entry((object.box_id.index(), line_index))
                        .or_default();
                    accumulator.include_inline_axis(positioned.x, positioned.width);
                    accumulator.has_start_edge |= object.role == InlineObjectRole::StartEdge;
                    accumulator.has_end_edge |= object.role == InlineObjectRole::EndEdge;
                }
                InlineObjectRole::Atomic
                | InlineObjectRole::Float
                | InlineObjectRole::OutOfFlow => {}
            }
        }
    }

    let mut box_fragments = box_fragments.into_iter().collect::<Vec<_>>();
    box_fragments.sort_unstable_by_key(|(key, _)| *key);
    fragments.boxes = box_fragments
        .into_iter()
        .filter_map(|((box_index, line_index), accumulator)| {
            let line_rect = fragments.lines.get(line_index)?.rect;
            Some(InlineBoxFragment {
                line_index,
                box_id: LayoutBoxId::from_index(box_index),
                rect: accumulator.rect(line_rect)?,
                has_start_edge: accumulator.has_start_edge,
                has_end_edge: accumulator.has_end_edge,
            })
        })
        .collect();
    let mut source_fragments = source_fragments.into_iter().collect::<Vec<_>>();
    source_fragments.sort_unstable_by_key(|(key, _)| *key);
    fragments.text = source_fragments
        .into_iter()
        .filter_map(|(key, accumulator)| {
            let line_rect = fragments.lines.get(key.line_index)?.rect;
            Some(InlineSourceFragment {
                line_index: key.line_index,
                box_id: LayoutBoxId::from_index(key.box_index),
                source_byte_range: key.source_byte_start..key.source_byte_end,
                source_utf16_range: key.source_utf16_start..key.source_utf16_end,
                rtl: key.rtl,
                rect: accumulator.rect(line_rect)?,
            })
        })
        .collect();
    fragments
}

#[derive(Clone, Copy, Debug, Default)]
struct TextPaintOutsets {
    top: f32,
    right: f32,
    bottom: f32,
    left: f32,
}

impl TextPaintOutsets {
    fn outset(self, rect: PaintRect, guard: f32) -> PaintRect {
        let top = self.top.max(0.0) + guard;
        let right = self.right.max(0.0) + guard;
        let bottom = self.bottom.max(0.0) + guard;
        let left = self.left.max(0.0) + guard;
        PaintRect::new(
            rect.x - left,
            rect.y - top,
            (rect.width + left + right).max(0.0),
            (rect.height + top + bottom).max(0.0),
        )
    }
}

fn text_style_paint_outsets(style: &parley::layout::Style<TextBrush>) -> Option<TextPaintOutsets> {
    let mut outsets = TextPaintOutsets::default();
    for shadow in style
        .brush
        .shadows
        .iter()
        .filter(|shadow| shadow.color.alpha > 0.0)
    {
        if !shadow.offset.x.is_finite()
            || !shadow.offset.y.is_finite()
            || !shadow.blur_radius.is_finite()
        {
            return None;
        }
        let blur = shadow.blur_radius.max(0.0) * 4.0 + 1.0;
        outsets.left = outsets.left.max(blur - shadow.offset.x);
        outsets.right = outsets.right.max(blur + shadow.offset.x);
        outsets.top = outsets.top.max(blur - shadow.offset.y);
        outsets.bottom = outsets.bottom.max(blur + shadow.offset.y);
    }

    let decoration = style.brush.decoration;
    if decoration.underline || decoration.overline || decoration.line_through {
        // Normal decoration ink remains inside the guarded typographic box.
        // Authored underline offsets can move it arbitrarily far away.
        let displaced = decoration.underline_offset.unwrap_or_default().abs()
            + decoration.thickness.unwrap_or(1.0).max(0.0) * 3.0
            + 1.0;
        outsets.top = outsets.top.max(displaced);
        outsets.bottom = outsets.bottom.max(displaced);
    }
    Some(outsets)
}

