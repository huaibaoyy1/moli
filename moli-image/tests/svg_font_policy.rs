/// 验证关闭字体后的SVG仍解析图形但不产生字形；无参数，返回空，回归失败panic；不依赖平台字体或访问字体文件。
pub fn verify_disabled_fonts(){
    let text=br#"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="40"><text x="1" y="24" font-family="Arial">ABC</text></svg>"#;
    assert!(moli_image::decode_svg_image_with_fonts(text,false).unwrap().tree().root().children().is_empty());
    let shape=br#"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="40"><rect width="10" height="10" fill="red"/></svg>"#;
    assert!(!moli_image::decode_svg_image_with_fonts(shape,false).unwrap().tree().root().children().is_empty());
}
/// 无参数；执行公共解码接口的关闭回归，失败panic，不初始化真实字体库。
#[test]
fn disabled_fonts_keep_shapes(){verify_disabled_fonts();}
