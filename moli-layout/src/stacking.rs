use std::{fmt::Debug, hash::Hash};

use crate::{LayoutBoxId, LayoutPosition, LayoutWorld};

/// Source-free consumers see only the resulting numeric paint order. These
/// pass-local events are shared by geometry metadata and snapshot projection so
/// hit testing cannot silently diverge from pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PaintOrderEvent {
    BoxOutsetShadow(LayoutBoxId),
    PushStackingContext(LayoutBoxId),
    BoxBackground(LayoutBoxId),
    TableCollapsedBorders(LayoutBoxId),
    BoxContents(LayoutBoxId),
    BoxOutline(LayoutBoxId),
    PopStackingContext(LayoutBoxId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UnitKind {
    Background,
    TableCollapsedBorders,
    Contents,
    Outline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PaintUnit {
    id: LayoutBoxId,
    kind: UnitKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ChildContext {
    id: LayoutBoxId,
    z_index: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AtomicPaintEntry {
    Unit(PaintUnit),
    Context(LayoutBoxId),
}

/// Paint level inherited while traversing a CSS atomic pseudo-context.
///
/// Floats, positioned boxes, and inline-level atomic boxes keep their
/// non-stacking descendants together at one parent-context paint level. Real
/// stacking contexts are still hoisted before this grouping is applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PaintGroup {
    NormalFlow,
    AtomicInline,
    Float,
    Positioned,
}

#[derive(Default)]
struct ContextCollection {
    negative_contexts: Vec<ChildContext>,
    // 固定画法的阶段只存盒 ID，收集顺序已与原遍历顺序一致。
    block_backgrounds: Vec<LayoutBoxId>,
    table_collapsed_borders: Vec<LayoutBoxId>,
    floats: Vec<PaintUnit>,
    inline_contents: Vec<PaintUnit>,
    positioned: Vec<AtomicPaintEntry>,
    positive_contexts: Vec<ChildContext>,
    outlines: Vec<LayoutBoxId>,
}

/// Builds one deterministic CSS stacking order for the current one-shot world.
///
/// The structure follows CSS 2.1 Appendix E's major paint levels: context root
/// background, negative stacking descendants, in-flow block backgrounds,
/// floats, inline contents, positioned/zero-level descendants, positive
/// stacking descendants, and outlines. Stacking descendants are hoisted only
/// to their nearest stacking context and remain atomic when recursively emitted.
pub(crate) fn build_paint_order<N>(world: &LayoutWorld<N>) -> Vec<PaintOrderEvent>
where
    N: Copy + Debug + Eq + Hash,
{
    let mut events = Vec::with_capacity(world.boxes.len() * 4);
    emit_context(world, world.root, &mut events);
    events
}

/// 将 `world` 中以 `root` 为根的堆叠上下文输出到 `events`，调用方须提供有效的盒树。
fn emit_context<N>(world: &LayoutWorld<N>, root: LayoutBoxId, events: &mut Vec<PaintOrderEvent>)
where
    N: Copy + Debug + Eq + Hash,
{
    events.push(PaintOrderEvent::PushStackingContext(root));
    emit_background(root, events);

    let mut collection = ContextCollection::default();
    collection.inline_contents.push(PaintUnit {
        id: root,
        kind: UnitKind::Contents,
    });
    if world.collapsed_table_borders.contains_key(&root) {
        collection.table_collapsed_borders.push(root);
    }

    for child in ordered_children(world, root) {
        collect_subtree(world, child, None, &mut collection);
    }

    // 非零堆叠层级仍按 z-index 稳定排序。同层及其余阶段直接使用收集顺序。
    collection
        .negative_contexts
        .sort_by_key(|context| context.z_index);
    collection
        .positive_contexts
        .sort_by_key(|context| context.z_index);

    for context in collection.negative_contexts {
        emit_context(world, context.id, events);
    }
    for id in collection.block_backgrounds {
        emit_background(id, events);
    }
    events.extend(
        collection
            .table_collapsed_borders
            .into_iter()
            .map(PaintOrderEvent::TableCollapsedBorders),
    );
    emit_units(collection.floats, events);
    emit_units(collection.inline_contents, events);
    for entry in collection.positioned {
        match entry {
            AtomicPaintEntry::Unit(unit) => emit_unit(unit, events),
            AtomicPaintEntry::Context(id) => emit_context(world, id, events),
        }
    }
    for context in collection.positive_contexts {
        emit_context(world, context.id, events);
    }
    events.extend(
        collection
            .outlines
            .into_iter()
            .map(PaintOrderEvent::BoxOutline),
    );
    events.push(PaintOrderEvent::BoxOutline(root));
    events.push(PaintOrderEvent::PopStackingContext(root));
}

/// 在当前堆叠上下文内收集 `id` 的子树，给定 `inherited_atomic_group` 时保留原子绘制分组。
fn collect_subtree<N>(
    world: &LayoutWorld<N>,
    id: LayoutBoxId,
    inherited_atomic_group: Option<PaintGroup>,
    collection: &mut ContextCollection,
) where
    N: Copy + Debug + Eq + Hash,
{
    let layout_box = &world.boxes[id.index()];
    let is_flex_or_grid_item = is_flex_or_grid_item(world, id);
    if layout_box.creates_stacking_context(false, is_flex_or_grid_item) {
        let context = ChildContext {
            id,
            z_index: layout_box.style.explicit_z_index().unwrap_or(0),
        };
        match context.z_index.cmp(&0) {
            std::cmp::Ordering::Less => collection.negative_contexts.push(context),
            std::cmp::Ordering::Equal => collection.positioned.push(AtomicPaintEntry::Context(id)),
            std::cmp::Ordering::Greater => collection.positive_contexts.push(context),
        }
        return;
    }

    // Positioned descendants escape the pseudo-context of an atomic inline or
    // float and participate in the nearest real stacking context. Resolve
    // that level before inheriting the atomic group; ordinary descendants
    // remain inside their atomic ancestor.
    let group = if layout_box.style.position() != LayoutPosition::Static {
        PaintGroup::Positioned
    } else {
        inherited_atomic_group.unwrap_or_else(|| {
            if is_flex_or_grid_item {
                // CSS Flexbox/Grid paint each item as an atomic inline-level box.
                // Chromium carries the same boundary as IsPaintedAtomically on
                // the item's constraint space. Floats do not apply to flex/grid
                // items, so this classification precedes the float level.
                PaintGroup::AtomicInline
            } else if layout_box.style.is_floated() {
                PaintGroup::Float
            } else {
                PaintGroup::NormalFlow
            }
        })
    };
    push_unit(
        collection,
        group,
        PaintUnit {
            id,
            kind: UnitKind::Background,
        },
    );
    push_unit(
        collection,
        group,
        PaintUnit {
            id,
            kind: UnitKind::Contents,
        },
    );
    // Atomic pseudo-context descendants inherit their ancestor's paint level.
    // Ordinary in-flow descendants do not: each child must classify itself as
    // normal, floating, atomic-inline, or positioned. Positioned descendants
    // override an inherited pseudo-context at the start of this function.
    let descendant_group = match group {
        PaintGroup::NormalFlow => None,
        PaintGroup::AtomicInline | PaintGroup::Float | PaintGroup::Positioned => Some(group),
    };
    for child in ordered_children(world, id) {
        collect_subtree(world, child, descendant_group, collection);
    }
    if world.collapsed_table_borders.contains_key(&id) {
        push_unit(
            collection,
            group,
            PaintUnit {
                id,
                kind: UnitKind::TableCollapsedBorders,
            },
        );
    }
    push_unit(
        collection,
        group,
        PaintUnit {
            id,
            kind: UnitKind::Outline,
        },
    );
}

/// 把 `unit` 写入 `group` 对应的阶段，阶段内维持盒树收集顺序。
fn push_unit(collection: &mut ContextCollection, group: PaintGroup, unit: PaintUnit) {
    match group {
        PaintGroup::NormalFlow => match unit.kind {
            UnitKind::Background => collection.block_backgrounds.push(unit.id),
            UnitKind::TableCollapsedBorders => collection.table_collapsed_borders.push(unit.id),
            UnitKind::Contents => collection.inline_contents.push(unit),
            UnitKind::Outline => collection.outlines.push(unit.id),
        },
        PaintGroup::AtomicInline => collection.inline_contents.push(unit),
        PaintGroup::Float => collection.floats.push(unit),
        PaintGroup::Positioned => collection.positioned.push(AtomicPaintEntry::Unit(unit)),
    }
}

fn is_flex_or_grid_item<N>(world: &LayoutWorld<N>, id: LayoutBoxId) -> bool
where
    N: Copy + Debug + Eq + Hash,
{
    world.boxes[id.index()].parent.is_some_and(|parent| {
        let display = world.boxes[parent.index()].style.display();
        display.is_flex_container() || display.is_grid_container()
    })
}

fn emit_units(units: Vec<PaintUnit>, events: &mut Vec<PaintOrderEvent>) {
    for unit in units {
        emit_unit(unit, events);
    }
}

/// 将 `unit` 按固有画法展开到 `events`，背景两步必须相邻。
fn emit_unit(unit: PaintUnit, events: &mut Vec<PaintOrderEvent>) {
    match unit.kind {
        UnitKind::Background => emit_background(unit.id, events),
        UnitKind::TableCollapsedBorders => {
            events.push(PaintOrderEvent::TableCollapsedBorders(unit.id))
        }
        UnitKind::Contents => events.push(PaintOrderEvent::BoxContents(unit.id)),
        UnitKind::Outline => events.push(PaintOrderEvent::BoxOutline(unit.id)),
    }
}

/// 把盒 `id` 的外阴影和背景按先后顺序追加到 `events`。
fn emit_background(id: LayoutBoxId, events: &mut Vec<PaintOrderEvent>) {
    events.push(PaintOrderEvent::BoxOutsetShadow(id));
    events.push(PaintOrderEvent::BoxBackground(id));
}

fn ordered_children<N>(world: &LayoutWorld<N>, id: LayoutBoxId) -> Vec<LayoutBoxId>
where
    N: Copy + Debug + Eq + Hash,
{
    let layout_box = &world.boxes[id.index()];
    let display = layout_box.style.display();
    if !display.is_flex_container() && !display.is_grid_container() {
        return layout_box.children.clone();
    }
    let mut children = layout_box
        .children
        .iter()
        .copied()
        .enumerate()
        .collect::<Vec<_>>();
    children.sort_by_key(|(document_order, child)| {
        let child = &world.boxes[child.index()];
        let order = if matches!(
            child.style.position(),
            LayoutPosition::Absolute | LayoutPosition::Fixed
        ) {
            0
        } else {
            child.style.order()
        };
        (order, *document_order)
    });
    children.into_iter().map(|(_, child)| child).collect()
}
