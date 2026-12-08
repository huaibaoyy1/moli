use moli_layout::{
    DocumentLayoutServices, LayoutElementCategory, LayoutElementSemantics, LayoutError,
    LayoutFlushReason, LayoutNamespace, LayoutPassRequest, LayoutPassResult, LayoutPoint,
    LayoutSource, LayoutSourceKind, LayoutStyleResolver, LayoutTransform2D, LayoutViewport,
    PaintFilter, PaintFragment, ResolvedLayoutElementStyles, ResolvedLayoutStyle,
    build_layout_pass,
};
use style::{
    computed_values::filter::{List, single_value::T as StyloFilter},
    properties::{ComputedValues, style_structs::Font},
    servo_arc::Arc,
    values::{generics::NonNegative, specified::Display},
};

// 最小固定树同时覆盖变换后的块盒、行内文本片段和滤镜上下文。
struct Source;

impl LayoutSource for Source {
    type NodeId = usize;
    type ChildIter<'a> = std::iter::Copied<std::slice::Iter<'a, usize>>;

    fn root(&self) -> usize {
        0
    }
    fn flat_parent(&self, node: usize) -> Option<usize> {
        node.checked_sub(1)
    }
    fn flat_children(&self, node: usize) -> Self::ChildIter<'_> {
        let children: &[usize] = match node {
            0 => &[1],
            1 => &[2],
            _ => &[],
        };
        children.iter().copied()
    }
    fn node_kind(&self, node: usize) -> LayoutSourceKind {
        if node == 2 {
            LayoutSourceKind::Text
        } else {
            LayoutSourceKind::Element
        }
    }
    fn element_semantics(&self, node: usize) -> Option<LayoutElementSemantics> {
        (node < 2).then(|| {
            LayoutElementSemantics::new(
                LayoutNamespace::Html,
                "div",
                LayoutElementCategory::Generic,
                None,
            )
        })
    }
    fn text(&self, node: usize) -> Option<&str> {
        (node == 2).then_some("projection")
    }
    fn label(&self, node: usize) -> String {
        node.to_string()
    }
}

struct Styles([ResolvedLayoutStyle; 2]);

impl LayoutStyleResolver<usize> for Styles {
    fn element_styles(
        &mut self,
        node: usize,
    ) -> Result<Option<ResolvedLayoutElementStyles>, LayoutError> {
        Ok(self
            .0
            .get(node)
            .cloned()
            .map(ResolvedLayoutElementStyles::from_primary))
    }
}

/// 用 `filters` 和固定盒树生成一次布局，`paint` 为真时附带绘制快照。布局错误会让该回归立即失败。
fn layout(filters: impl IntoIterator<Item = StyloFilter>, paint: bool) -> LayoutPassResult<usize> {
    let mut root = ComputedValues::initial_values_with_font_override(Font::initial_values());
    Arc::get_mut(&mut root)
        .unwrap()
        .mutate_box()
        .set_display(Display::Block);
    let mut child = root.clone();
    Arc::make_mut(&mut child)
        .mutate_effects()
        .set_filter(List(filters.into_iter().collect()));
    let mut styles = Styles([
        ResolvedLayoutStyle::from_stylo(root),
        ResolvedLayoutStyle::from_stylo(child)
            .with_2d_transform(LayoutTransform2D::translation(13.25, 6.5)),
    ]);
    let viewport = LayoutViewport::new(160, 120, 1.0);
    let reason = LayoutFlushReason::Test;
    let request = if paint {
        LayoutPassRequest::with_paint(viewport, reason)
    } else {
        LayoutPassRequest::new(viewport, reason)
    };
    build_layout_pass(
        &Source,
        &mut styles,
        &mut DocumentLayoutServices::new(),
        request,
    )
    .unwrap()
}

#[test]
fn geometry_only_keeps_the_painted_pass_frozen_geometry_and_hit_order() {
    let geometry = layout([], false);
    let painted = layout([], true);
    assert!(geometry.paint_snapshot().is_none());
    assert!(painted.paint_snapshot().is_some());
    assert_eq!(geometry.boxes, painted.boxes);
    assert_eq!(geometry.fragments, painted.fragments);
    assert_eq!(geometry.clip_chain, painted.clip_chain);
    let point = LayoutPoint::new(18.0, 10.0);
    let hits = geometry.hit_test_all(point, false);
    assert!(!hits.is_empty());
    assert_eq!(hits, painted.hit_test_all(point, false));
}

#[test]
fn identity_color_filters_keep_isolation_without_color_work() {
    let identity = layout(
        [
            StyloFilter::Brightness(NonNegative(1.0)),
            StyloFilter::Contrast(NonNegative(1.0)),
        ],
        true,
    );
    let mixed = layout(
        [
            StyloFilter::Brightness(NonNegative(0.75)),
            StyloFilter::Contrast(NonNegative(1.0)),
            StyloFilter::Saturate(NonNegative(2.0)),
        ],
        true,
    );
    let layers = |pass: &LayoutPassResult<usize>| {
        pass.paint_snapshot()
            .unwrap()
            .fragments
            .iter()
            .filter_map(|fragment| match fragment {
                PaintFragment::PushLayer { filter, .. } => Some(*filter),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(layers(&identity), [None]);
    // 滤镜层逆序入栈，出栈时仍按 CSS 声明顺序计算。
    assert_eq!(
        layers(&mixed),
        [
            Some(PaintFilter::Saturate(2.0)),
            Some(PaintFilter::Brightness(0.75))
        ]
    );
}
