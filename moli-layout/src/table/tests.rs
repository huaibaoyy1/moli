#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_group_and_caption_sizes_agree_in_cold_measurement_and_warm_layout() {
        use crate::{LayoutDisplay, PaintColor, ResolvedLayoutStyle};

        let make_box = |kind, display, height: Option<f32>| {
            LayoutWorld::<usize>::new_box(
                None,
                None,
                None,
                "table-height-test".into(),
                None,
                None,
                None,
                kind,
                ResolvedLayoutStyle::synthetic(
                    display,
                    Style {
                        size: Size {
                            width: Dimension::length(200.0),
                            height: height.map_or(Dimension::auto(), Dimension::length),
                        },
                        ..Style::default()
                    },
                    PaintColor::TRANSPARENT,
                ),
                None,
            )
        };
        let mut world = LayoutWorld::new(
            make_box(LayoutBoxKind::TableWrapper, LayoutDisplay::Table, None),
            false,
        );
        let root = world.root();
        let caption = world.allocate(make_box(
            LayoutBoxKind::TableCaption,
            LayoutDisplay::TableCaption,
            Some(20.0),
        ));
        let group = world.allocate(make_box(
            LayoutBoxKind::TableRowGroup,
            LayoutDisplay::TableRowGroup,
            Some(80.0),
        ));
        world.boxes[root.index()].children = vec![caption, group];
        world.boxes[caption.index()].parent = Some(root);
        world.boxes[group.index()].parent = Some(root);
        let mut cells = Vec::new();
        for height in [10.0, 30.0] {
            let row = world.allocate(make_box(
                LayoutBoxKind::TableRow,
                LayoutDisplay::TableRow,
                None,
            ));
            let cell = world.allocate(make_box(
                LayoutBoxKind::TableCell,
                LayoutDisplay::TableCell,
                Some(height),
            ));
            world.boxes[group.index()].children.push(row);
            world.boxes[row.index()].children.push(cell);
            world.boxes[row.index()].parent = Some(group);
            world.boxes[cell.index()].parent = Some(row);
            cells.push(cell);
        }
        let mut prepared = crate::taffy_tree::prepare_world_layout(
            &mut world,
            crate::PaintViewport::new(800, 600, 1.0),
        );
        let rows = &world.boxes[group.index()].children;
        assert_eq!(world.boxes[root.index()].layout_children, [caption, group, rows[0], cells[0], rows[1], cells[1]]);
        assert!(world.boxes[group.index()].layout_children.is_empty());
        for &row in rows {
            assert!(world.boxes[row.index()].layout_children.is_empty());
        }
        let inputs = LayoutInput {
            known_dimensions: Size {
                width: Some(200.0),
                height: None,
            },
            definite_dimensions: Size {
                width: Some(200.0),
                height: None,
            },
            parent_size: Size {
                width: Some(200.0),
                height: None,
            },
            parent_writing_mode: WritingMode::HorizontalTb,
            available_space: Size {
                width: AvailableSpace::Definite(200.0),
                height: AvailableSpace::MaxContent,
            },
            run_mode: RunMode::ComputeSize,
            sizing_mode: SizingMode::InherentSize,
            sizing_purpose: SizingPurpose::Layout,
            axis: RequestedAxis::Both,
            block_auto_behavior: AutoSizeBehavior::FitContent,
            vertical_margins_are_collapsible: Line::FALSE,
        };
        let cold = world.compute_child_layout(root.to_taffy(), inputs);
        assert_eq!(
            cold.size,
            Size {
                width: 200.0,
                height: 100.0
            }
        );
        for id in cells.iter().chain([&caption, &group]) {
            assert_eq!(world.boxes[id.index()].unrounded_layout.size, Size::ZERO);
        }
        assert_eq!(cold.first_baselines.y, Some(40.0));
        assert_eq!(cold, world.compute_child_layout(root.to_taffy(), inputs));
        assert_eq!(
            world.boxes[root.index()]
                .table_measure_cache
                .as_ref()
                .unwrap()
                .computations,
            1
        );
        let final_layout = world.compute_child_layout(
            root.to_taffy(),
            LayoutInput {
                run_mode: RunMode::PerformLayout,
                ..inputs
            },
        );
        let warm = world.compute_child_layout(root.to_taffy(), inputs);
        assert_eq!(cold.size, final_layout.size);
        assert_eq!(cold, warm);
        assert_eq!(
            world.boxes[group.index()].unrounded_layout.size.height,
            80.0
        );
        assert_eq!(
            world.boxes[cells[0].index()].unrounded_layout.size.height,
            20.0
        );
        assert_eq!(
            world.boxes[cells[1].index()].unrounded_layout.size.height,
            60.0
        );
        world.boxes[group.index()].style.taffy.size.height = Dimension::length(120.0);
        prepared.invalidate_scrollbar_feedback(&mut world, &[group], false);
        let changed = world.compute_child_layout(root.to_taffy(), inputs);
        assert_eq!(changed.size.height, 140.0);
        assert_eq!(changed.first_baselines.y, Some(50.0));
        assert_eq!(
            world.boxes[root.index()]
                .table_measure_cache
                .as_ref()
                .unwrap()
                .computations,
            2
        );
    }

    #[test]
    fn indexed_placement_clips_spans_at_group_boundaries_including_ungrouped_rows() {
        let a = LayoutBoxId::from_index(20);
        let b = LayoutBoxId::from_index(21);
        let groups = [Some(a), Some(a), Some(a), None, None, Some(b), None];
        let counts = [1, 1, 0, 1, 1, 1, 1];
        let spans = [(2, 0), (1, 99), (1, 0), (1, 1), (1, 99), (1, 0)];
        let mut rows = Vec::new();
        let mut cells = Vec::new();
        for (index, (&group, &cell_count)) in groups.iter().zip(&counts).enumerate() {
            rows.push(TableRow {
                id: LayoutBoxId::from_index(index),
                group,
                index,
                grid_index: index,
                start_cell_index: cells.len(),
                cell_count,
                section_end: 0,
            });
            for _ in 0..cell_count {
                let (column_span, row_span) = spans[cells.len()];
                cells.push(TableCell {
                    id: LayoutBoxId::from_index(30 + cells.len()),
                    style: Style::default(),
                    row: index,
                    column: 0,
                    row_span,
                    column_span,
                    block_layout: None,
                });
            }
        }
        index_row_sections(&mut rows);
        assert_eq!(
            rows.iter().map(|row| row.section_end).collect::<Vec<_>>(),
            [3, 3, 3, 5, 5, 6, 7]
        );
        let mut columns = 0;
        place_table_cells(&mut cells, &rows, &mut columns);
        assert_eq!(columns, 3);
        assert_eq!(
            cells
                .iter()
                .map(|cell| (cell.column, cell.row_span))
                .collect::<Vec<_>>(),
            [(0, 3), (2, 2), (0, 2), (1, 1), (0, 1), (0, 1)]
        );
    }

    #[test]
    fn nested_table_measurements_reuse_baselines_with_bounded_work() {
        use crate::{LayoutDisplay, PaintColor, ResolvedLayoutStyle};

        let make_box = |kind, display, height| {
            LayoutWorld::<usize>::new_box(
                None,
                None,
                None,
                "nested-table-cache".into(),
                None,
                None,
                None,
                kind,
                ResolvedLayoutStyle::synthetic(
                    display,
                    Style {
                        size: Size {
                            width: Dimension::length(100.0),
                            height,
                        },
                        ..Style::default()
                    },
                    PaintColor::TRANSPARENT,
                ),
                None,
            )
        };
        for depth in [2, 4, 8, 16] {
            let mut world = LayoutWorld::new(
                make_box(
                    LayoutBoxKind::TableWrapper,
                    LayoutDisplay::Table,
                    Dimension::auto(),
                ),
                false,
            );
            let root = world.root();
            let mut table = root;
            for level in 0..depth {
                let row = world.allocate(make_box(
                    LayoutBoxKind::TableRow,
                    LayoutDisplay::TableRow,
                    Dimension::auto(),
                ));
                let cell = world.allocate(make_box(
                    LayoutBoxKind::TableCell,
                    LayoutDisplay::TableCell,
                    Dimension::auto(),
                ));
                let nested = level + 1 < depth;
                let child = world.allocate(make_box(
                    if nested {
                        LayoutBoxKind::TableWrapper
                    } else {
                        LayoutBoxKind::PrincipalBlock
                    },
                    if nested {
                        LayoutDisplay::Table
                    } else {
                        LayoutDisplay::Block
                    },
                    if nested {
                        Dimension::auto()
                    } else {
                        Dimension::length(10.0)
                    },
                ));
                for (parent, child) in [(table, row), (row, cell), (cell, child)] {
                    world.boxes[parent.index()].children.push(child);
                    world.boxes[child.index()].parent = Some(parent);
                }
                table = child;
            }
            crate::taffy_tree::prepare_world_layout(
                &mut world,
                crate::PaintViewport::new(800, 600, 1.0),
            );
            let inputs = LayoutInput {
                run_mode: RunMode::ComputeSize,
                known_dimensions: Size {
                    width: Some(100.0),
                    height: None,
                },
                ..LayoutInput::HIDDEN
            };
            let before: Vec<_> = world.boxes.iter().map(|b| b.unrounded_layout).collect();
            let cold = world.compute_child_layout(root.to_taffy(), inputs);
            assert_eq!(
                world
                    .boxes
                    .iter()
                    .map(|b| b.unrounded_layout)
                    .collect::<Vec<_>>(),
                before,
                "complete baseline measurement must not publish numeric layouts"
            );
            assert_eq!(
                cold.size,
                Size {
                    width: 100.0,
                    height: 10.0
                }
            );
            assert_eq!(cold.first_baselines.y, Some(10.0));
            let computations = |world: &LayoutWorld<usize>| {
                world
                    .boxes
                    .iter()
                    .filter_map(|b| b.table_measure_cache.as_ref())
                    .map(|c| c.computations)
                    .sum::<usize>()
            };
            let measured = computations(&world);
            assert_eq!(
                world
                    .boxes
                    .iter()
                    .filter(|b| b.table_measure_cache.is_some())
                    .count(),
                depth
            );
            assert!(
                measured <= depth * 8,
                "depth={depth}, table measurements={measured}"
            );
            assert_eq!(cold, world.compute_child_layout(root.to_taffy(), inputs));
            assert_eq!(
                computations(&world),
                measured,
                "warm measurement must reuse the complete result"
            );
            eprintln!(
                "nested tables: depth={depth}, cold measurements={measured}, warm measurements=0"
            );
        }
    }

    #[test]
    fn percentage_dependent_fixed_table_has_unbounded_parent_max_content_size() {
        let grid = columns::TableGridInlineMinMax { min: 4.0, max: 4.0 };

        assert_eq!(
            TableIntrinsicInlineSizes::from_grid(
                grid,
                TableLayoutMode::Fixed,
                Dimension::percent(1.0),
            ),
            TableIntrinsicInlineSizes {
                min_content: 4.0,
                max_content: TABLE_MAX_INLINE_SIZE,
            },
        );
        assert_eq!(
            TableIntrinsicInlineSizes::from_grid(
                grid,
                TableLayoutMode::Automatic,
                Dimension::percent(1.0),
            ),
            TableIntrinsicInlineSizes {
                min_content: 4.0,
                max_content: 4.0,
            },
        );
        assert_eq!(
            TableIntrinsicInlineSizes::from_grid(
                grid,
                TableLayoutMode::Fixed,
                Dimension::length(40.0),
            ),
            TableIntrinsicInlineSizes {
                min_content: 4.0,
                max_content: 4.0,
            },
        );
    }
}
