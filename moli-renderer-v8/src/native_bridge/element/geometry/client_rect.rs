use moli_layout::{LayoutPoint, LayoutQuad};

#[derive(Clone, Copy, Debug)]
pub struct ClientRect {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub width: f64,
    pub height: f64,
}

pub(super) fn zero_client_rect() -> ClientRect {
    ClientRect {
        left: 0.0,
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
        width: 0.0,
        height: 0.0,
    }
}

pub(super) fn quad_from_client_rect(rect: ClientRect) -> LayoutQuad {
    let left = rect.left as f32;
    let top = rect.top as f32;
    let right = rect.right as f32;
    let bottom = rect.bottom as f32;
    LayoutQuad {
        points: [
            LayoutPoint::new(left, top),
            LayoutPoint::new(right, top),
            LayoutPoint::new(right, bottom),
            LayoutPoint::new(left, bottom),
        ],
    }
}

/// 布局坐标与尺寸对外可见的最小、最大值（CSS 像素）。
pub(super) const LAYOUT_UNIT_MIN: f32 = -33_554_430.0;
pub(super) const LAYOUT_UNIT_MAX: f32 = 33_554_428.0;

pub(super) fn client_rect_from_quad(quad: LayoutQuad) -> ClientRect {
    let rect = quad.bounding_rect();
    // Blink 的 LayoutUnit 为 26.6 定点数，超出范围的坐标与尺寸会饱和到这两个边界。
    let clamp = |value: f32| f64::from(value.clamp(LAYOUT_UNIT_MIN, LAYOUT_UNIT_MAX));
    ClientRect {
        left: clamp(rect.x),
        top: clamp(rect.y),
        right: clamp(rect.x) + clamp(rect.width),
        bottom: clamp(rect.y) + clamp(rect.height),
        width: clamp(rect.width),
        height: clamp(rect.height),
    }
}

pub(super) fn union_client_rect(left: ClientRect, right: ClientRect) -> ClientRect {
    let min_x = left.left.min(right.left);
    let min_y = left.top.min(right.top);
    let max_x = left.right.max(right.right);
    let max_y = left.bottom.max(right.bottom);
    ClientRect {
        left: min_x,
        top: min_y,
        right: max_x,
        bottom: max_y,
        width: (max_x - min_x).max(0.0),
        height: (max_y - min_y).max(0.0),
    }
}
