//! 无级联模式仅把自身内联的px/百分比盒值交给数值布局，不初始化Stylo样式系统。
use crate::{LayoutDisplay,PaintColor,ResolvedLayoutStyle};
use taffy::{Style,geometry::{Size,Rect},style::{Dimension,LengthPercentage,LengthPercentageAuto,FlexDirection,Position,BoxSizing}};
/// 从无级联属性读取构建盒样式；read返回原始内联/静态值，结果拥有Taffy值，不做继承/var/calc/相对字体单位解析，无异常。
pub fn uncomputed_layout_style(mut read:impl FnMut(&str)->String)->ResolvedLayoutStyle {
    let display=match read("display").as_str(){"none"=>LayoutDisplay::None,"contents"=>LayoutDisplay::Contents,"block"=>LayoutDisplay::Block,"flex"=>LayoutDisplay::Flex,"inline-flex"=>LayoutDisplay::InlineFlex,"grid"=>LayoutDisplay::Grid,"inline-grid"=>LayoutDisplay::InlineGrid,"inline-block"=>LayoutDisplay::InlineBlock,_=>LayoutDisplay::Inline};
    let mut style=Style::default();
    style.box_sizing=if read("box-sizing")=="border-box" {BoxSizing::BorderBox}else{BoxSizing::ContentBox};
    style.size=Size{width:dimension(&read("width")),height:dimension(&read("height"))};
    style.min_size=Size{width:dimension(&read("min-width")),height:dimension(&read("min-height"))};
    style.max_size=Size{width:dimension(&read("max-width")),height:dimension(&read("max-height"))};
    style.margin=Rect{left:auto(&read("margin-left")),right:auto(&read("margin-right")),top:auto(&read("margin-top")),bottom:auto(&read("margin-bottom"))};
    style.padding=Rect{left:length(&read("padding-left")),right:length(&read("padding-right")),top:length(&read("padding-top")),bottom:length(&read("padding-bottom"))};
    let mut border=|edge:&str| {if matches!(read(&format!("border-{edge}-style")).as_str(),"none"|"hidden"){LengthPercentage::length(0.0)}else{length(&read(&format!("border-{edge}-width")))}};
    style.border=Rect{left:border("left"),right:border("right"),top:border("top"),bottom:border("bottom")};
    style.position=if matches!(read("position").as_str(),"absolute"|"fixed"){Position::Absolute}else{Position::Relative};
    style.inset=Rect{left:auto(&read("left")),right:auto(&read("right")),top:auto(&read("top")),bottom:auto(&read("bottom"))};
    style.flex_direction=match read("flex-direction").as_str(){"column"=>FlexDirection::Column,"column-reverse"=>FlexDirection::ColumnReverse,"row-reverse"=>FlexDirection::RowReverse,_=>FlexDirection::Row};
    if let Ok(v)=read("flex-grow").parse(){style.flex_grow=v;}
    if let Ok(v)=read("flex-shrink").parse(){style.flex_shrink=v;}
    style.flex_basis=dimension(&read("flex-basis"));
    style.gap=Size{width:length(&read("column-gap")),height:length(&read("row-gap"))};
    ResolvedLayoutStyle::synthetic(display,style,PaintColor::TRANSPARENT).with_order(read("order").parse().unwrap_or(0))
}
/// 解析简单长度；value为CSS文本，返回数值/是否百分比，无法直接表示返回None；不执行表达式。
fn number(value:&str)->Option<(f32,bool)>{let value=value.trim();let percent=value.ends_with('%');let token=value.strip_suffix('%').or_else(||value.strip_suffix("px")).unwrap_or(value);let v=token.parse::<f32>().ok()?;v.is_finite().then_some((if percent{v/100.0}else{v},percent))}
/// 把已声明尺寸投影为布局值；错误/表达式按auto，返回值不引用CSS对象。
fn dimension(v:&str)->Dimension{match number(v){Some((v,true))=>Dimension::percent(v),Some((v,false))=>Dimension::length(v),None=>Dimension::auto()}}
/// 把边距投影为布局值；错误/表达式按auto，无异常。
fn auto(v:&str)->LengthPercentageAuto{match number(v){Some((v,true))=>LengthPercentageAuto::percent(v),Some((v,false))=>LengthPercentageAuto::length(v),None=>LengthPercentageAuto::auto()}}
/// 把内边距/边框投影为布局值；错误/表达式按0，无异常。
fn length(v:&str)->LengthPercentage{match number(v){Some((v,true))=>LengthPercentage::percent(v),Some((v,false))=>LengthPercentage::length(v),None=>LengthPercentage::length(0.0)}}
