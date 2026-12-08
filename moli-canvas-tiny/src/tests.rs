use super::*;

/// 无参数；验证填充、叠加、渐变、描边与错误原子性，失败panic；只测试实际生产绘制入口，不启动renderer。
#[test]
fn raster_contract() {
    let mut builder = PathBuilder::new();
    builder.move_to(0.0, 0.0); builder.line_to(8.0, 0.0); builder.line_to(8.0, 8.0); builder.line_to(0.0, 8.0); builder.close();
    let path = builder.finish().unwrap();
    let mut bytes = vec![0; 8 * 8 * 4];
    let mut paint = Paint::default(); paint.set_color_rgba8(255, 0, 0, 255);
    draw(&mut bytes, 8, 8, &path, &paint, None, Transform::identity()).unwrap();
    assert!(bytes.chunks_exact(4).all(|p| p == [255, 0, 0, 255]));
    paint.set_color_rgba8(0, 0, 255, 128);
    draw(&mut bytes, 8, 8, &path, &paint, None, Transform::identity()).unwrap();
    assert_eq!(&bytes[0..4], &[127, 0, 128, 255]);
    paint.shader = LinearGradient::new(Point::from_xy(0.0, 0.0), Point::from_xy(8.0, 0.0), vec![GradientStop::new(0.0, Color::BLACK), GradientStop::new(1.0, Color::WHITE)], SpreadMode::Pad, Transform::identity()).unwrap();
    draw(&mut bytes, 8, 8, &path, &paint, None, Transform::identity()).unwrap();
    assert!(bytes[0] < bytes[7 * 4]);
    let before = bytes.clone();
    assert!(draw(&mut bytes, 9, 8, &path, &paint, None, Transform::identity()).is_err());
    assert_eq!(before, bytes);
    bytes.fill(0); paint.set_color_rgba8(0, 255, 0, 255);
    draw(&mut bytes, 8, 8, &path, &paint, Some(&Stroke { width: 2.0, ..Default::default() }), Transform::identity()).unwrap();
    assert!(bytes.chunks_exact(4).any(|p| p[3] > 0));
    assert_eq!(&bytes[(4 * 8 + 4) * 4..(4 * 8 + 4) * 4 + 4], &[0, 0, 0, 0]);
}
