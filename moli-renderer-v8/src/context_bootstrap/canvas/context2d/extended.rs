//! 2D 上下文的文字、阴影与滤镜属性，状态栈，命中判断，`Path2D` 与 `CanvasPattern`。
//!
//! 只负责取值和几何判断；像素仍由已有后端或 profile 配置提供。行为依据真 Chrome 154 实测。
use super::*;
use crate::context_bootstrap::canvas::path::Canvas2dPathState;
use crate::util::{global_constructor_object, throw_range_error, v8str};

const STACK_SLOT: &str = "__moliCanvas2dStateStack";
const ATTRIBUTES_SLOT: &str = "__moliCanvas2dContextAttributes";
/// 页面写入的原始字体串；旧 profile 可能按原始写法建键，查表时作为后备。
const RAW_FONT_SLOT: &str = "__moliCanvasContextRawFont";
/// 渐变与图案对象所在的私有槽，与 `gradient.rs` 共用。
const FILL_OBJECT_SLOT: &str = "moliCanvasTinyFillGradient";
const STROKE_OBJECT_SLOT: &str = "moliCanvasTinyStrokeGradient";

/// 属性的取值规则。
#[derive(Clone, Copy)]
enum Rule {
    /// 只接受列出的关键字，大小写敏感。
    Keywords(&'static [&'static str]),
    /// CSS 长度，保留单位并规范化数字。
    Length,
    /// 有限数字；`true` 表示不接受负数。
    Number(bool),
    Color,
    Filter,
    Text,
}

/// 一个简单属性：名称、私有槽、默认值与取值规则。
struct Attribute {
    name: &'static str,
    slot: &'static str,
    default: &'static str,
    rule: Rule,
}

macro_rules! attribute {
    ($name:literal, $default:literal, $rule:expr) => { Attribute { name: $name, slot: concat!("__moliCanvas2d.", $name), default: $default, rule: $rule } };
}

const ATTRIBUTES: &[Attribute] = &[
    attribute!("lang", "inherit", Rule::Text),
    attribute!("textAlign", "start", Rule::Keywords(&["start", "end", "left", "right", "center"])),
    attribute!("textBaseline", "alphabetic", Rule::Keywords(&["top", "hanging", "middle", "alphabetic", "ideographic", "bottom"])),
    attribute!("direction", "inherit", Rule::Keywords(&["ltr", "rtl", "inherit"])),
    attribute!("fontKerning", "auto", Rule::Keywords(&["auto", "normal", "none"])),
    attribute!("fontStretch", "normal", Rule::Keywords(&["ultra-condensed", "extra-condensed", "condensed", "semi-condensed", "normal", "semi-expanded", "expanded", "extra-expanded", "ultra-expanded"])),
    attribute!("fontVariantCaps", "normal", Rule::Keywords(&["normal", "small-caps", "all-small-caps", "petite-caps", "all-petite-caps", "unicase", "titling-caps"])),
    attribute!("textRendering", "auto", Rule::Keywords(&["auto", "optimizeSpeed", "optimizeLegibility", "geometricPrecision"])),
    attribute!("letterSpacing", "0px", Rule::Length),
    attribute!("wordSpacing", "0px", Rule::Length),
    attribute!("filter", "none", Rule::Filter),
    attribute!("shadowColor", "rgba(0, 0, 0, 0)", Rule::Color),
    attribute!("shadowBlur", "0", Rule::Number(true)),
    attribute!("shadowOffsetX", "0", Rule::Number(false)),
    attribute!("shadowOffsetY", "0", Rule::Number(false)),
];

/// `save()` 需要保存的其余私有槽。
const SAVED_SLOTS: &[&str] = &[
    CANVAS_CONTEXT_FILL_STYLE_SLOT, CANVAS_CONTEXT_STROKE_STYLE_SLOT, CANVAS_CONTEXT_FONT_SLOT, RAW_FONT_SLOT,
    CANVAS_CONTEXT_IMAGE_SMOOTHING_ENABLED_SLOT, CANVAS_CONTEXT_IMAGE_SMOOTHING_QUALITY_SLOT, CANVAS_CONTEXT_GLOBAL_ALPHA_SLOT,
    CANVAS_CONTEXT_GLOBAL_COMPOSITE_OPERATION_SLOT, CANVAS_CONTEXT_LINE_WIDTH_SLOT, CANVAS_CONTEXT_LINE_CAP_SLOT,
    CANVAS_CONTEXT_LINE_JOIN_SLOT, CANVAS_CONTEXT_MITER_LIMIT_SLOT, CANVAS_CONTEXT_LINE_DASH_OFFSET_SLOT,
    CANVAS_CONTEXT_LINE_DASH_SLOT, FILL_OBJECT_SLOT, STROKE_OBJECT_SLOT,
];

/// 报错使用的接口名；离屏上下文与普通上下文不同。
fn interface_name<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> &'static str {
    if web_api_interfaces::Path2D::is_instance(scope, object) { "Path2D" } else if web_api_interfaces::OffscreenCanvasRenderingContext2D::is_instance(scope, object) { "OffscreenCanvasRenderingContext2D" } else { "CanvasRenderingContext2D" }
}

/// 简单属性的 getter；回调数据为属性名，非法 receiver 抛 TypeError。
pub(crate) fn canvas_2d_attribute_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let name = args.data().to_rust_string_lossy(scope);
    if !require_canvas_context_receiver(scope, args.this(), &name) { return; }
    let Some(attribute) = ATTRIBUTES.iter().find(|attribute| attribute.name == name) else { return; };
    if let Some(value) = get_private_value(scope, args.this(), attribute.slot).filter(|value| !value.is_undefined()) { rv.set(value); return; }
    match attribute.rule {
        Rule::Number(_) => rv.set(v8::Number::new(scope, 0.0).into()),
        _ => rv.set(v8str(scope, attribute.default).into()),
    }
}

/// 简单属性的 setter；不合法的值按标准忽略并保留旧值，只有 ToString/ToNumber 的异常会抛出。
pub(crate) fn canvas_2d_attribute_setter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    let name = args.data().to_rust_string_lossy(scope);
    if !require_canvas_context_receiver(scope, args.this(), &name) { return; }
    let Some(attribute) = ATTRIBUTES.iter().find(|attribute| attribute.name == name) else { return; };
    let value: v8::Local<'s, v8::Value> = if let Rule::Number(positive) = attribute.rule {
        let Some(number) = args.get(0).number_value(scope) else { return; };
        if !number.is_finite() || (positive && number < 0.0) { return; }
        v8::Number::new(scope, number).into()
    } else {
        let Some(text) = args.get(0).to_string(scope) else { return; };
        let text = text.to_rust_string_lossy(scope);
        let Some(text) = accepted_text(attribute.rule, &text) else { return; };
        let Some(text) = v8_string(scope, &text) else { return; };
        text.into()
    };
    set_private_value(scope, args.this(), attribute.slot, value);
}

/// 校验文本类属性，返回应保存的文本；不接受时返回 None。
fn accepted_text(rule: Rule, text: &str) -> Option<String> {
    match rule {
        Rule::Keywords(list) => list.contains(&text).then(|| text.to_owned()),
        Rule::Length => css_length(text),
        Rule::Color => moli_css_parse::parse_canvas_color(text).map(|color| color.0),
        Rule::Filter => {
            if text.trim().is_empty() { return None; }
            let mut block = moli_css_parse::CssDeclarationBlock::default();
            let projection = block.set_property_with_projection("filter", text, false);
            (projection.set_result != moli_css_parse::CssSetResult::ParseError && !block.is_empty()).then(|| text.to_owned())
        }
        Rule::Text | Rule::Number(_) => Some(text.to_owned()),
    }
}

/// 规范化 CSS 长度：必须带单位，数字去掉多余的零；无效返回 None。
fn css_length(text: &str) -> Option<String> {
    let text = text.trim().to_ascii_lowercase();
    let split = text.find(|ch: char| !(ch.is_ascii_digit() || matches!(ch, '.' | '-' | '+')))?;
    let (number, unit) = text.split_at(split);
    let known = ["px", "em", "rem", "ex", "ch", "pt", "pc", "in", "cm", "mm", "q", "vw", "vh", "vmin", "vmax", "cap", "ic", "lh", "rlh"].contains(&unit);
    let number = number.parse::<f64>().ok().filter(|_| known)?;
    Some(format!("{number}{unit}"))
}

/// 保存字体：规范化后的文本用于读回，原始文本用于兼容按旧写法建立的 profile 键。无法解析时返回 false 并保留旧值。
pub(super) fn assign_font<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, raw: &str) -> bool {
    let Some(font) = moli_css_parse::normalize_canvas_font(raw) else { return false; };
    set_context_string_slot(scope, context, CANVAS_CONTEXT_FONT_SLOT, &font);
    set_context_string_slot(scope, context, RAW_FONT_SLOT, raw);
    true
}

/// 查 profile 文字度量用的字体键：先规范化写法，再页面原始写法。
pub(super) fn font_keys<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>) -> Vec<String> {
    let mut keys = [CANVAS_CONTEXT_FONT_SLOT, RAW_FONT_SLOT].into_iter().filter_map(|slot| context_string_slot(scope, context, slot)).map(|font| font.replace(' ', "")).collect::<Vec<_>>();
    keys.dedup();
    keys
}

/// 清除扩展状态；随画布尺寸变化或 `reset()` 调用，无返回值。
pub(super) fn reset<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>) {
    let undefined = v8::undefined(scope).into();
    for slot in ATTRIBUTES.iter().map(|attribute| attribute.slot).chain([STACK_SLOT, RAW_FONT_SLOT, FILL_OBJECT_SLOT, STROKE_OBJECT_SLOT]) { set_private_value(scope, context, slot, undefined); }
}

fn saved_slots() -> impl Iterator<Item = &'static str> {
    SAVED_SLOTS.iter().copied().chain(ATTRIBUTES.iter().map(|attribute| attribute.slot))
}

fn save<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>) {
    let undefined: v8::Local<'s, v8::Value> = v8::undefined(scope).into();
    let mut values = Vec::new();
    for slot in saved_slots() { values.push(get_private_value(scope, context, slot).unwrap_or(undefined)); }
    let transform = canvas_path_state(scope, context).borrow().transform().coefficients;
    values.extend(transform.map(|value| v8::Local::<v8::Value>::from(v8::Number::new(scope, value))));
    let snapshot = v8::Array::new_with_elements(scope, &values);
    let stack = match get_private_value(scope, context, STACK_SLOT).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok()) {
        Some(stack) => stack,
        None => { let stack = v8::Array::new(scope, 0); set_private_value(scope, context, STACK_SLOT, stack.into()); stack }
    };
    let _ = stack.set_own_index(scope, stack.length(), snapshot.into());
}

/// 恢复最近一次保存的状态；栈为空时按标准不做任何事。当前路径不属于保存内容。
fn restore<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>) {
    let Some(stack) = get_private_value(scope, context, STACK_SLOT).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok()) else { return; };
    let Some(last) = stack.length().checked_sub(1) else { return; };
    let Some(snapshot) = stack.get_index(scope, last).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok()) else { return; };
    let length = v8::Integer::new_from_unsigned(scope, last).into();
    let _ = stack.set(scope, v8str(scope, "length").into(), length);
    let mut index = 0;
    for slot in saved_slots() {
        if let Some(value) = snapshot.get_index(scope, index) { set_private_value(scope, context, slot, value); }
        index += 1;
    }
    let transform = [0, 1, 2, 3, 4, 5].map(|offset| snapshot.get_index(scope, index + offset).and_then(|value| value.number_value(scope)).unwrap_or(0.0));
    let state = canvas_path_state(scope, context);
    let mut state = state.borrow_mut();
    state.reset_transform();
    let [a, b, c, d, e, f] = transform;
    state.concatenate_transform(a, b, c, d, e, f);
}

/// 解析可选的填充规则；`Some(true)` 为 evenodd。非法值抛 TypeError 并返回 None。
fn fill_rule<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>, value: v8::Local<'s, v8::Value>, method: &str) -> Option<bool> {
    if value.is_undefined() { return Some(false); }
    let text = value.to_string(scope)?.to_rust_string_lossy(scope);
    match text.as_str() {
        "nonzero" => Some(false),
        "evenodd" => Some(true),
        _ => {
            let interface = interface_name(scope, receiver);
            throw_type_error(scope, &format!("Failed to execute '{method}' on '{interface}': The provided value '{text}' is not a valid enum value of type CanvasFillRule."));
            None
        }
    }
}

fn path_argument<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<v8::Local<'s, v8::Object>> {
    v8::Local::<v8::Object>::try_from(value).ok().filter(|object| web_api_interfaces::Path2D::is_instance(scope, *object))
}

/// 取得 `fill`、`stroke`、`clip` 要使用的路径：传入 `Path2D` 时按当前变换映射，否则为当前路径。
///
/// 参数为作用域、回调参数、方法名和是否接受填充规则；参数类型错误已抛出时返回 None。
pub(super) fn drawing_path<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str, accepts_rule: bool) -> Option<Canvas2dPathState> {
    let receiver = args.this();
    let context_state = canvas_path_state(scope, receiver).borrow().clone();
    if let Some(path) = path_argument(scope, args.get(0)) {
        if accepts_rule { fill_rule(scope, receiver, args.get(1), method)?; }
        let mut state = Canvas2dPathState::default();
        let transform = context_state.transform();
        state.add_path(&canvas_path_state(scope, path).borrow(), transform);
        let [a, b, c, d, e, f] = transform.coefficients;
        state.concatenate_transform(a, b, c, d, e, f);
        return Some(state);
    }
    // 传了两个参数时只剩 `(Path2D, 规则)` 这一种重载。
    if accepts_rule && args.length() < 2 { fill_rule(scope, receiver, args.get(0), method)?; } else if args.length() > 0 {
        let interface = interface_name(scope, receiver);
        throw_type_error(scope, &format!("Failed to execute '{method}' on '{interface}': parameter 1 is not of type 'Path2D'."));
        return None;
    }
    Some(context_state)
}

/// `isPointInPath` / `isPointInStroke`；坐标在画布空间，不受当前变换影响。
fn point_test<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, stroke: bool) -> Option<bool> {
    let method = if stroke { "isPointInStroke" } else { "isPointInPath" };
    let receiver = args.this();
    let path = path_argument(scope, args.get(0));
    // 参数多到只剩带路径的重载时，第一个参数必须是 Path2D。
    if path.is_none() && args.length() >= if stroke { 3 } else { 4 } {
        throw_type_error(scope, "parameter 1 is not of type 'Path2D'.");
        return None;
    }
    let shift = i32::from(path.is_some());
    let (x, y) = (args.get(shift).number_value(scope)?, args.get(shift + 1).number_value(scope)?);
    let even_odd = if stroke { false } else { fill_rule(scope, receiver, args.get(shift + 2), method)? };
    let state = canvas_path_state(scope, receiver).borrow().clone();
    let mut target = state.clone();
    if let Some(path) = path {
        target.begin_path();
        target.add_path(&canvas_path_state(scope, path).borrow(), state.transform());
    }
    if !x.is_finite() || !y.is_finite() { return Some(false); }
    if !stroke { return Some(target.contains(x, y, even_odd)); }
    let style = kurbo::Stroke::new(context_number_slot(scope, receiver, CANVAS_CONTEXT_LINE_WIDTH_SLOT).unwrap_or(1.0))
        .with_miter_limit(context_number_slot(scope, receiver, CANVAS_CONTEXT_MITER_LIMIT_SLOT).unwrap_or(10.0))
        .with_caps(match context_string_slot(scope, receiver, CANVAS_CONTEXT_LINE_CAP_SLOT).as_deref() { Some("round") => kurbo::Cap::Round, Some("square") => kurbo::Cap::Square, _ => kurbo::Cap::Butt })
        .with_join(match context_string_slot(scope, receiver, CANVAS_CONTEXT_LINE_JOIN_SLOT).as_deref() { Some("round") => kurbo::Join::Round, Some("bevel") => kurbo::Join::Bevel, _ => kurbo::Join::Miter });
    Some(target.stroke_contains(x, y, &style))
}

/// 建立 2D 矩阵；参数为六个分量，构造器不可用时返回 None。
fn dom_matrix<'s>(scope: &mut v8::PinScope<'s, '_>, values: [f64; 6]) -> Option<v8::Local<'s, v8::Value>> {
    let constructor = global_constructor_object(scope, "DOMMatrix").and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())?;
    let values = values.map(|value| v8::Number::new(scope, value).into());
    let values = v8::Array::new_with_elements(scope, &values);
    constructor.new_instance(scope, &[values.into()]).map(Into::into)
}

/// 图像来源参数类型不符时的正文；`drawImage` 与 `createPattern` 共用。
pub(super) const IMAGE_SOURCE_TYPE_ERROR: &str = "The provided value is not of type '(CSSImageValue or HTMLCanvasElement or HTMLImageElement or HTMLVideoElement or ImageBitmap or OffscreenCanvas or SVGImageElement or VideoFrame)'.";

/// 图像源的说明与尺寸；仅用于 `createPattern` 的参数校验，不是图像源时返回 None。
pub(super) fn pattern_source<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<(&'static str, bool)> {
    let object = v8::Local::<v8::Object>::try_from(value).ok()?;
    if web_api_interfaces::HTMLCanvasElement::is_instance(scope, object) || web_api_interfaces::OffscreenCanvas::is_instance(scope, object) {
        let label = if web_api_interfaces::OffscreenCanvas::is_instance(scope, object) { "an OffscreenCanvas" } else { "a canvas" };
        let empty = super::super::backing_store::canvas_like_dimensions(scope, object).is_some_and(|(width, height)| width == 0 || height == 0);
        return Some((label, empty));
    }
    let known = web_api_interfaces::HTMLImageElement::is_instance(scope, object) || web_api_interfaces::HTMLVideoElement::is_instance(scope, object)
        || web_api_interfaces::ImageBitmap::is_instance(scope, object) || web_api_interfaces::SVGImageElement::is_instance(scope, object) || web_api_interfaces::VideoFrame::is_instance(scope, object);
    known.then_some(("an image", false))
}

/// 是否为 `CanvasImageSource`。
pub(in crate::context_bootstrap) fn is_canvas_image_source<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>) -> bool {
    pattern_source(scope, object.into()).is_some()
}

/// 检查图像源是否还有内容：已转移或关闭的、尺寸为 0 的画布抛 InvalidStateError 并返回 false。`source` 是 `pattern_source` 的结果。
pub(super) fn image_source_usable<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, (label, empty): (&'static str, bool)) -> bool {
    let detached = v8::Local::<v8::Object>::try_from(value).is_ok_and(|object| {
        super::super::offscreen::offscreen_canvas_is_detached(scope, object)
            || web_api_interfaces::ImageBitmap::is_instance(scope, object) && super::super::image_bitmap::image_bitmap_dimensions(scope, object) == (0, 0)
    });
    let message = if detached { "The image source is detached".to_owned() } else if empty { format!("The image argument is {label} element with a width or height of 0.") } else { return true };
    webidl::throw_dom_exception(scope, "InvalidStateError", &message);
    false
}

fn create_pattern<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, rv: &mut v8::ReturnValue<'_, v8::Value>) {
    let interface = interface_name(scope, args.this());
    let Some((label, empty)) = pattern_source(scope, args.get(0)) else {
        throw_type_error(scope, &format!("Failed to execute 'createPattern' on '{interface}': {IMAGE_SOURCE_TYPE_ERROR}"));
        return;
    };
    let kind = if args.get(1).is_null() { String::new() } else { let Some(text) = args.get(1).to_string(scope) else { return; }; text.to_rust_string_lossy(scope) };
    if !matches!(kind.as_str(), "" | "repeat" | "no-repeat" | "repeat-x" | "repeat-y") {
        webidl::throw_dom_exception(scope, "SyntaxError", &format!("The provided type ('{kind}') is not one of 'repeat', 'no-repeat', 'repeat-x', or 'repeat-y'."));
        return;
    }
    if !image_source_usable(scope, args.get(0), (label, empty)) { return; }
    let pattern = v8::Object::new(scope);
    if let Some(prototype) = global_constructor_prototype(scope, "CanvasPattern") { pattern.set_prototype(scope, prototype.into()); }
    if web_api_interfaces::CanvasPattern::DESCRIPTOR.initialize(scope, pattern).is_ok() { rv.set(pattern.into()); }
}

/// 2D 上下文扩展方法的统一入口；回调数据为方法名。
///
/// 非法 receiver、参数不足与枚举错误抛 TypeError；几何越界按标准抛 RangeError 或 IndexSizeError。
pub(crate) fn canvas_2d_method_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let name = args.data().to_rust_string_lossy(scope);
    if !require_canvas_context_receiver(scope, args.this(), &name) { return; }
    let context = args.this();
    let required = match name.as_str() { "isPointInPath" | "isPointInStroke" | "createPattern" => 2, "roundRect" => 4, _ => 0 };
    if !enough_arguments(scope, &args, &name, required) { return; }
    match name.as_str() {
        "save" => save(scope, context),
        "restore" => restore(scope, context),
        "reset" => {
            reset_canvas_context_state(scope, context);
            if let Some(canvas) = canvas_owner_from_context(scope, context) { super::super::backing_store::reset_canvas_like_backing_store(scope, canvas); }
        }
        "clip" => { drawing_path(scope, &args, "clip", true); }
        "isContextLost" => rv.set_bool(false),
        "isPointInPath" | "isPointInStroke" => if let Some(inside) = point_test(scope, &args, name == "isPointInStroke") { rv.set_bool(inside); },
        "getTransform" => { let values = canvas_path_state(scope, context).borrow().transform().coefficients; if let Some(matrix) = dom_matrix(scope, values) { rv.set(matrix); } }
        "roundRect" => add_shape(scope, &args, "roundRect"),
        "createPattern" => create_pattern(scope, &args, &mut rv),
        "getContextAttributes" => {
            let stored = get_private_value(scope, context, ATTRIBUTES_SLOT).unwrap_or_else(|| v8::undefined(scope).into());
            if let Some(attributes) = context_attributes(scope, stored) { rv.set(attributes.into()); }
        }
        _ => {}
    }
}

/// 检查参数个数；不足时抛出与 Chrome 相同的 TypeError 并返回 false。
pub(super) fn enough_arguments<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, name: &str, required: i32) -> bool {
    if args.length() >= required { return true; }
    let interface = interface_name(scope, args.this());
    let plural = if required == 1 { "" } else { "s" };
    throw_type_error(scope, &format!("Failed to execute '{name}' on '{interface}': {required} argument{plural} required, but only {} present.", args.length()));
    false
}

/// 组装 2D 上下文选项的规范对象；颜色空间只可能是已校验过的值。
fn context_attributes<'s>(scope: &mut v8::PinScope<'s, '_>, options: v8::Local<'s, v8::Value>) -> Option<v8::Local<'s, v8::Object>> {
    let source = v8::Local::<v8::Object>::try_from(options).ok();
    let member = |scope: &mut v8::PinScope<'s, '_>, name: &'static str| source.and_then(|source| source.get(scope, v8str(scope, name).into())).filter(|value| !value.is_undefined());
    let result = v8::Object::new(scope);
    let alpha = member(scope, "alpha").is_none_or(|value| value.boolean_value(scope));
    let color_space = member(scope, "colorSpace").map(|value| value.to_rust_string_lossy(scope)).unwrap_or_else(|| "srgb".to_owned());
    let color_type = member(scope, "colorType").map(|value| value.to_rust_string_lossy(scope)).unwrap_or_else(|| "unorm8".to_owned());
    let desynchronized = member(scope, "desynchronized").is_some_and(|value| value.boolean_value(scope));
    let frequently = member(scope, "willReadFrequently").is_some_and(|value| value.boolean_value(scope));
    let tone_mapping = v8::Object::new(scope);
    tone_mapping.create_data_property(scope, v8str(scope, "mode").into(), v8str(scope, "standard").into())?;
    let entries: [(&'static str, v8::Local<'s, v8::Value>); 6] = [
        ("alpha", v8::Boolean::new(scope, alpha).into()),
        ("colorSpace", v8_string(scope, &color_space)?.into()),
        ("colorType", v8_string(scope, &color_type)?.into()),
        ("desynchronized", v8::Boolean::new(scope, desynchronized).into()),
        ("toneMapping", tone_mapping.into()),
        ("willReadFrequently", v8::Boolean::new(scope, frequently).into()),
    ];
    for (name, value) in entries { result.create_data_property(scope, v8str(scope, name).into(), value)?; }
    Some(result)
}

/// 记录 `getContext("2d", options)` 的选项；颜色空间非法时抛 TypeError 并返回 false，调用方不得返回上下文。
pub(crate) fn initialize_2d_context_attributes<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, options: v8::Local<'s, v8::Value>, owner: &str) -> bool {
    let Some(attributes) = context_attributes(scope, options) else { return false; };
    let color_space = attributes.get(scope, v8str(scope, "colorSpace").into()).map(|value| value.to_rust_string_lossy(scope)).unwrap_or_default();
    if !matches!(color_space.as_str(), "srgb" | "display-p3") {
        throw_type_error(scope, &format!("Failed to execute 'getContext' on '{owner}': Failed to read the 'colorSpace' property from 'CanvasContextCreationAttributesModule': The provided value '{color_space}' is not a valid enum value of type PredefinedColorSpace."));
        return false;
    }
    set_private_value(scope, context, ATTRIBUTES_SLOT, attributes.into());
    true
}

/// `new Path2D(path?)`；参数可为 `Path2D` 或 SVG 路径文本，文本有误时保留出错前的部分。
pub(crate) fn path_2d_constructor_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let source = args.get(0);
    let mut state = Canvas2dPathState::default();
    if let Some(path) = path_argument(scope, source) {
        state.add_path(&canvas_path_state(scope, path).borrow(), moli_layout::LayoutTransform2D::IDENTITY);
    } else if !source.is_undefined() {
        let Some(text) = source.to_string(scope) else { return; };
        state.append_svg(&text.to_rust_string_lossy(scope));
    }
    *canvas_path_state(scope, args.this()).borrow_mut() = state;
    rv.set(args.this().into());
}

/// `Path2D` 方法的统一入口；回调数据为方法名，非法 receiver 抛 TypeError。
pub(crate) fn path_2d_method_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Value>) {
    let name = args.data().to_rust_string_lossy(scope);
    if !web_api_interfaces::Path2D::is_instance(scope, args.this()) { throw_type_error(scope, "Illegal invocation"); return; }
    let required = match name.as_str() { "addPath" => 1, "arc" | "arcTo" => 5, "ellipse" => 7, "bezierCurveTo" => 6, "quadraticCurveTo" | "rect" | "roundRect" => 4, "lineTo" | "moveTo" => 2, _ => 0 };
    if !enough_arguments(scope, &args, &name, required) { return; }
    if name == "addPath" {
        let Some(source) = path_argument(scope, args.get(0)) else { throw_type_error(scope, "Failed to execute 'addPath' on 'Path2D': parameter 1 is not of type 'Path2D'."); return; };
        let Some(transform) = super::super::transform::transform_init(scope, args.get(1), "Path2D.addPath") else { return; };
        if !transform.iter().all(|value| value.is_finite()) { return; }
        let source = canvas_path_state(scope, source).borrow().clone();
        canvas_path_state(scope, args.this()).borrow_mut().add_path(&source, moli_layout::LayoutTransform2D::new(transform));
        return;
    }
    add_shape(scope, &args, &name);
}

/// 向 receiver（上下文或 `Path2D`）的路径追加一个图形。
fn add_shape<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, name: &str) {
    let mut n = [0.0; 7];
    let count = match name { "arc" | "arcTo" => 5, "ellipse" => 7, "bezierCurveTo" => 6, "quadraticCurveTo" | "rect" | "roundRect" => 4, "lineTo" | "moveTo" => 2, _ => 0 };
    for (index, value) in n.iter_mut().enumerate().take(count) {
        let Some(number) = args.get(index as i32).number_value(scope) else { return; };
        *value = number;
    }
    let state = canvas_path_state(scope, args.this());
    let negative = |scope: &mut v8::PinScope<'s, '_>, label: &str, value: f64| webidl::throw_dom_exception(scope, "IndexSizeError", &format!("The {label} provided ({value}) is negative."));
    if name == "roundRect" {
        let interface = interface_name(scope, args.this());
        let Some(radii) = corner_radii(scope, args.get(4), interface) else { return; };
        state.borrow_mut().round_rect(n[0], n[1], n[2], n[3], radii);
        return;
    }
    match name {
        "arc" if n[2] < 0.0 => { negative(scope, "radius", n[2]); return; }
        "arcTo" if n[4] < 0.0 => { negative(scope, "radius", n[4]); return; }
        "ellipse" if n[2] < 0.0 => { negative(scope, "major-axis radius", n[2]); return; }
        "ellipse" if n[3] < 0.0 => { negative(scope, "minor-axis radius", n[3]); return; }
        _ => {}
    }
    let counterclockwise = args.get(count as i32).boolean_value(scope);
    let mut state = state.borrow_mut();
    match name {
        "arc" => { state.arc(n[0], n[1], n[2], n[3], n[4], counterclockwise); }
        "arcTo" => { state.arc_to(n[0], n[1], n[2], n[3], n[4]); }
        "ellipse" => { state.ellipse(n[0], n[1], n[2], n[3], n[4], n[5], n[6], counterclockwise); }
        "bezierCurveTo" => state.bezier_curve_to(n[0], n[1], n[2], n[3], n[4], n[5]),
        "quadraticCurveTo" => state.quadratic_curve_to(n[0], n[1], n[2], n[3]),
        "rect" => state.rect(n[0], n[1], n[2], n[3]),
        "lineTo" => state.line_to(n[0], n[1]),
        "moveTo" => state.move_to(n[0], n[1]),
        "closePath" => state.close_path(),
        _ => {}
    }
}

/// 解析 `roundRect` 的圆角：数字、点对象或 1 到 4 项的数组，返回左上、右上、右下、左下的半径。
fn corner_radii<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, interface: &str) -> Option<[(f64, f64); 4]> {
    let items = if value.is_undefined() { Vec::new() } else if let Ok(array) = v8::Local::<v8::Array>::try_from(value) { (0..array.length()).filter_map(|index| array.get_index(scope, index)).collect() } else { vec![value] };
    if value.is_undefined() { return Some([(0.0, 0.0); 4]); }
    if items.is_empty() || items.len() > 4 {
        throw_range_error(scope, &format!("Failed to execute 'roundRect' on '{interface}': {} radii provided. Between one and four radii are necessary.", items.len()));
        return None;
    }
    let mut radii = Vec::with_capacity(items.len());
    for item in items {
        let radius = if let Ok(point) = v8::Local::<v8::Object>::try_from(item) {
            let axis = |scope: &mut v8::PinScope<'s, '_>, name: &'static str| point.get(scope, v8str(scope, name).into()).filter(|value| !value.is_undefined()).map_or(Some(0.0), |value| value.number_value(scope));
            (axis(scope, "x")?, axis(scope, "y")?)
        } else { let radius = item.number_value(scope)?; (radius, radius) };
        if let Some(bad) = [radius.0, radius.1].into_iter().find(|radius| *radius < 0.0) {
            throw_range_error(scope, &format!("Failed to execute 'roundRect' on '{interface}': Radius value {bad} is negative."));
            return None;
        }
        radii.push(radius);
    }
    Some(match radii.as_slice() { [a] => [*a; 4], [a, b] => [*a, *b, *a, *b], [a, b, c] => [*a, *b, *c, *b], [a, b, c, d, ..] => [*a, *b, *c, *d], [] => [(0.0, 0.0); 4] })
}

/// 处理样式赋值中的渐变与图案对象；返回 true 表示已保存，不再按颜色解析。
pub(super) fn assign_style_object<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, value: v8::Local<'s, v8::Value>, slot: &'static str) -> bool {
    let Ok(object) = v8::Local::<v8::Object>::try_from(value) else { return false; };
    if !web_api_interfaces::CanvasGradient::is_instance(scope, object) && !web_api_interfaces::CanvasPattern::is_instance(scope, object) { return false; }
    set_private_value(scope, context, style_object_slot(slot), object.into());
    true
}

fn style_object_slot(slot: &str) -> &'static str { if slot == CANVAS_CONTEXT_FILL_STYLE_SLOT { FILL_OBJECT_SLOT } else { STROKE_OBJECT_SLOT } }

/// 当前样式若是渐变或图案则返回该对象，保持 `===` 身份；颜色样式返回 None。
pub(super) fn style_object<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, slot: &'static str) -> Option<v8::Local<'s, v8::Value>> {
    get_private_value(scope, context, style_object_slot(slot)).filter(|value| value.is_object())
}

/// 颜色赋值成功后清除样式对象，无返回值。
pub(super) fn clear_style_object<'s>(scope: &mut v8::PinScope<'s, '_>, context: v8::Local<'s, v8::Object>, slot: &'static str) {
    let undefined = v8::undefined(scope).into();
    set_private_value(scope, context, style_object_slot(slot), undefined);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 期望值来自真 Chrome 156；None 表示赋值被忽略。
    #[test]
    fn attribute_values_match_chrome() {
        let rule = |name: &str| ATTRIBUTES.iter().find(|attribute| attribute.name == name).unwrap().rule;
        for (name, value, expected) in [
            ("textAlign", "center", Some("center")), ("textAlign", "END", None), ("direction", "inherit", Some("inherit")), ("textRendering", "optimizespeed", None),
            ("letterSpacing", ".5px", Some("0.5px")), ("letterSpacing", "5", None), ("letterSpacing", "1em", Some("1em")), ("wordSpacing", "1.50px", Some("1.5px")), ("wordSpacing", "bad", None),
            ("shadowColor", "red", Some("#ff0000")), ("shadowColor", "bad", None), ("filter", "BLUR( 3px )", Some("BLUR( 3px )")), ("filter", "bad", None), ("filter", "", None), ("lang", "", Some("")),
        ] {
            assert_eq!(accepted_text(rule(name), value).as_deref(), expected, "{name}={value}");
        }
    }
}
