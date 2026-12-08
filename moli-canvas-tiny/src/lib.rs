//! 可拆卸的CPU路径绘制；不依赖V8、DOM、Page、截图或字体模块。

pub use tiny_skia::{BlendMode, Color, FillRule, GradientStop, LineCap, LineJoin, LinearGradient, Paint, Path, PathBuilder, Point, RadialGradient, Shader, SpreadMode, Stroke, StrokeDash, Transform};

/// 将路径绘入非预乘RGBA；参数为独占像素/尺寸、路径、画笔、可选描边和变换，成功返回空；尺寸错误不改像素，调用方须先转换几何与样式。
pub fn draw(pixels: &mut [u8], width: u32, height: u32, path: &Path, paint: &Paint<'_>, stroke: Option<&Stroke>, transform: Transform) -> Result<(), &'static str> {
    let len = u64::from(width).checked_mul(u64::from(height)).and_then(|n| n.checked_mul(4));
    if len != Some(pixels.len() as u64) { return Err("invalid Canvas RGBA buffer length"); }
    let mut pixmap = tiny_skia::PixmapMut::from_bytes(pixels, width, height).ok_or("invalid tiny-skia surface dimensions")?;
    // 原位转换避免额外保留整张画布；两次线性扫描不增加常驻像素副本。
    for pixel in pixmap.data_mut().chunks_exact_mut(4) {
        let alpha = u32::from(pixel[3]);
        for channel in &mut pixel[..3] { *channel = ((u32::from(*channel) * alpha + 127) / 255) as u8; }
    }
    match stroke {
        Some(stroke) => pixmap.stroke_path(path, paint, stroke, transform, None),
        None => pixmap.fill_path(path, paint, FillRule::Winding, transform, None),
    }
    for pixel in pixmap.data_mut().chunks_exact_mut(4) {
        let alpha = u32::from(pixel[3]);
        if alpha == 0 { pixel[..3].fill(0); } else {
            for channel in &mut pixel[..3] { *channel = ((u32::from(*channel) * 255 + alpha / 2) / alpha).min(255) as u8; }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
