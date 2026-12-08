//! Computed CSS filter projection.
//!
//! Conversion follows `blitz-paint/src/filters.rs` at Blitz d788124a. A list
//! is retained as individual owned effects because the selected Vello CPU
//! backend currently executes only one node from an AnyRender filter graph.

use style::computed_values::filter::single_value::T as StyloFilter;

use crate::{
    LayoutPoint, LayoutRect, PaintFilter, ResolvedLayoutStyle, style::absolute_paint_color,
};

pub(super) struct ProjectedFilters {
    pub(super) effects: Vec<PaintFilter>,
    pub(super) has_identity_effect: bool,
    pub(super) skipped_url: bool,
    pub(super) has_backdrop_filter: bool,
}

/// 把 `style` 的滤镜转换为可绘制效果，保留隔离层标记和不支持的效果诊断。
pub(super) fn project_filters(style: &ResolvedLayoutStyle) -> ProjectedFilters {
    let Some(computed) = style.stylo_computed_values() else {
        return ProjectedFilters {
            effects: Vec::new(),
            has_identity_effect: false,
            skipped_url: false,
            has_backdrop_filter: false,
        };
    };
    let current_color = computed.clone_color();
    let mut has_identity_effect = false;
    let mut skipped_url = false;
    let effects = computed
        .get_effects()
        .filter
        .0
        .iter()
        .filter_map(|filter| {
            let effect = match filter {
                StyloFilter::Blur(radius) => PaintFilter::Blur(radius.px().max(0.0)),
                StyloFilter::Brightness(amount) => PaintFilter::Brightness(amount.0),
                StyloFilter::Contrast(amount) => PaintFilter::Contrast(amount.0),
                StyloFilter::Grayscale(amount) => PaintFilter::Grayscale(amount.0),
                StyloFilter::HueRotate(angle) => PaintFilter::HueRotate(angle.radians()),
                StyloFilter::Invert(amount) => PaintFilter::Invert(amount.0),
                StyloFilter::Opacity(amount) => PaintFilter::Opacity(amount.0),
                StyloFilter::Saturate(amount) => PaintFilter::Saturate(amount.0),
                StyloFilter::Sepia(amount) => PaintFilter::Sepia(amount.0),
                StyloFilter::DropShadow(shadow) => PaintFilter::DropShadow {
                    offset: LayoutPoint::new(shadow.horizontal.px(), shadow.vertical.px()),
                    blur_radius: shadow.blur.px().max(0.0),
                    color: absolute_paint_color(shadow.color.resolve_to_absolute(&current_color)),
                },
                StyloFilter::Url(_) => {
                    skipped_url = true;
                    return None;
                }
            };
            let identity = is_identity_color_filter(effect);
            has_identity_effect |= identity;
            (!identity).then_some(effect)
        })
        .collect();
    ProjectedFilters {
        effects,
        has_identity_effect,
        skipped_url,
        has_backdrop_filter: !computed.get_effects().backdrop_filter.0.is_empty(),
    }
}

/// `filter` 是精确恒等色变换时返回真，便于保留 CSS 合成语义并跳过像素数学运算。
fn is_identity_color_filter(filter: PaintFilter) -> bool {
    match filter {
        PaintFilter::Brightness(amount)
        | PaintFilter::Contrast(amount)
        | PaintFilter::Opacity(amount)
        | PaintFilter::Saturate(amount) => amount == 1.0,
        PaintFilter::Grayscale(amount)
        | PaintFilter::HueRotate(amount)
        | PaintFilter::Invert(amount)
        | PaintFilter::Sepia(amount) => amount == 0.0,
        PaintFilter::Blur(_) | PaintFilter::DropShadow { .. } => false,
    }
}

/// Mirrors AnyRender's filter expansion rectangle used by Blitz.
pub(super) fn expanded_filter_clip(rect: LayoutRect, effects: &[PaintFilter]) -> LayoutRect {
    let mut left = 0.0_f32;
    let mut top = 0.0_f32;
    let mut right = 0.0_f32;
    let mut bottom = 0.0_f32;
    for effect in effects {
        let (effect_left, effect_top, effect_right, effect_bottom) = match *effect {
            PaintFilter::Blur(radius) => {
                let expansion = radius.max(0.0) * 3.0;
                (-expansion, -expansion, expansion, expansion)
            }
            PaintFilter::DropShadow {
                offset,
                blur_radius,
                ..
            } => {
                let expansion = blur_radius.max(0.0) * 3.0;
                (
                    -(expansion + (-offset.x).max(0.0)),
                    -(expansion + (-offset.y).max(0.0)),
                    expansion + offset.x.max(0.0),
                    expansion + offset.y.max(0.0),
                )
            }
            PaintFilter::Brightness(_)
            | PaintFilter::Contrast(_)
            | PaintFilter::Grayscale(_)
            | PaintFilter::HueRotate(_)
            | PaintFilter::Invert(_)
            | PaintFilter::Opacity(_)
            | PaintFilter::Saturate(_)
            | PaintFilter::Sepia(_) => (0.0, 0.0, 0.0, 0.0),
        };
        left = left.min(effect_left);
        top = top.min(effect_top);
        right = right.max(effect_right);
        bottom = bottom.max(effect_bottom);
    }
    LayoutRect::new(
        rect.x + left,
        rect.y + top,
        (rect.width + right - left).max(0.0),
        (rect.height + bottom - top).max(0.0),
    )
}
