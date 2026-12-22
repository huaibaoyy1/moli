//! 把样式中的固定长度限制在 Blink 布局单位（26.6 定点数）可表示的范围内。

use taffy::{CompactLength, Dimension, LengthPercentageAuto, Style};

/// 布局长度的上限（CSS 像素），超出时饱和到边界。
const LIMIT: f32 = 33_554_430.0;

/// 需要饱和时返回边界值；非固定长度或未超出范围时返回 None。
fn saturated(value: CompactLength) -> Option<f32> {
    (value.tag() == CompactLength::LENGTH_TAG && value.value().abs() > LIMIT).then(|| value.value().clamp(-LIMIT, LIMIT))
}

/// 就地限制尺寸、外边距与定位偏移，避免极大值在后续乘法里溢出成 NaN，使整个盒子变成 0。
pub(crate) fn clamp_style<S: taffy::CheapCloneStr>(style: &mut Style<S>) {
    for value in [&mut style.size, &mut style.min_size, &mut style.max_size].into_iter().flat_map(|size| [&mut size.width, &mut size.height]).chain([&mut style.flex_basis]) {
        if let Some(length) = saturated(value.into_raw()) { *value = Dimension::length(length); }
    }
    for value in [&mut style.inset, &mut style.margin].into_iter().flat_map(|sides| [&mut sides.left, &mut sides.right, &mut sides.top, &mut sides.bottom]) {
        if let Some(length) = saturated(value.into_raw()) { *value = LengthPercentageAuto::length(length); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn huge_lengths_saturate_and_others_stay() {
        let mut style = Style::<String> { size: taffy::Size { width: Dimension::length(8e37), height: Dimension::percent(0.5) }, ..Default::default() };
        style.inset.left = LengthPercentageAuto::length(-4e37);
        style.margin.top = LengthPercentageAuto::length(12.0);
        clamp_style(&mut style);
        assert_eq!(style.size, taffy::Size { width: Dimension::length(LIMIT), height: Dimension::percent(0.5) });
        assert_eq!(style.inset.left, LengthPercentageAuto::length(-LIMIT));
        assert_eq!(style.margin.top, LengthPercentageAuto::length(12.0));
    }
}
