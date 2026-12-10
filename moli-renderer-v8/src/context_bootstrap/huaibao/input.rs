use anyhow::Result;
use moli_webapi_declare::WebApiObject;
use serde::Deserialize;
use crate::{host::{ClockAdvanceOptions, ClockAdvanceStep, queue_clock_advance}, util::{throw_type_error, v8str}};

mod ghost;
mod pointer;
use pointer::{click, pointer_down, pointer_up};

#[derive(Default, WebApiObject)]
#[webapi(plain)]
struct Input {
    #[webapi(method = "mouseMove", length = 1, callback = mouse_move)]
    mouse_move: (),
    #[webapi(method = "generatePath", length = 2, callback = generate_path)]
    generate_path: (),
    #[webapi(method = "mouseMoveTo", length = 2, callback = mouse_move_to)]
    mouse_move_to: (),
    #[webapi(method = "click", length = 1, callback = click)]
    click: (),
    #[webapi(method = "pointerDown", length = 1, callback = pointer_down)]
    pointer_down: (),
    #[webapi(method = "pointerUp", length = 0, callback = pointer_up)]
    pointer_up: (),
    #[webapi(method = "wheel", length = 1, callback = wheel)]
    wheel: (),
    #[webapi(method = "loadTraceLibrary", length = 1, callback = load_trace_library)]
    load_trace_library: (),
}

/// 一格滚轮输入；deltaX/deltaY 为 CSS 像素（deltaMode=0，正值向右/向下），省略视为 0；timeOffsetMs 为相对本次调用的虚拟时间偏移。
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WheelStep {
    #[serde(default, rename = "deltaX")]
    delta_x: f64,
    #[serde(default, rename = "deltaY")]
    delta_y: f64,
    #[serde(rename = "timeOffsetMs")]
    offset: f64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MousePoint {
    x: f64,
    y: f64,
    #[serde(rename = "timeOffsetMs")]
    offset: f64,
    #[serde(default, rename = "screenX")]
    screen_x: Option<f64>,
    #[serde(default, rename = "screenY")]
    screen_y: Option<f64>,
}

/// 创建Page输入扩展；scope为所属Realm，返回原生容器，分配/绑定错误传播；输入步骤留在owner线程，不传递V8对象或脚本闭包。
pub(super) fn build<'s>(scope: &mut v8::PinScope<'s, '_>) -> Result<v8::Local<'s, v8::Object>> { Ok(Input::default().bind(scope)?) }

/// 按显式虚拟时间偏移移动鼠标；参数为Page根视口的有序{x,y,timeOffsetMs}数组，返回推进Promise；非法/过量点抛TypeError，回调失败/预算超限拒绝Promise并保留已发生的事件。
fn mouse_move<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(array) = v8::Local::<v8::Array>::try_from(args.get(0)) else { throw_type_error(scope, "mouseMove requires an array of points"); return; };
    if array.length() == 0 || array.length() > 10000 { throw_type_error(scope, "mouseMove requires between 1 and 10000 points"); return; }
    if check_shape(scope, array.into(), &MOUSE_POINTS).is_none() { return; }
    let points: Vec<MousePoint> = match serde_v8::from_v8(scope, array.into()) { Ok(points) => points, Err(_) => { throw_type_error(scope, "mouseMove points require x, y and timeOffsetMs"); return; } };
    schedule_mouse_move(scope, points, &mut rv);
}

/// 共用原生鼠标步进；points只持数值，rv返回推进Promise；非法输入抛TypeError，调度失败拒绝Promise，保留owner与任务预算。
fn schedule_mouse_move<'s>(scope: &mut v8::PinScope<'s, '_>, points: Vec<MousePoint>, rv: &mut v8::ReturnValue<'s, v8::Value>) {
    let mut previous = 0.0;
    let mut steps = Vec::with_capacity(points.len());
    // 每点只保留数值；使用现有ScriptVm输入算法共享命中、hover、pointer和capture状态。
    for point in points {
        if !point.x.is_finite() || !point.y.is_finite() || !point.offset.is_finite() || point.offset < previous { throw_type_error(scope, "mouseMove points must have finite coordinates and ordered nonnegative offsets"); return; }
        previous = point.offset;
        let screen = match (point.screen_x, point.screen_y) { (None, None) => None, (Some(x), Some(y)) if x.is_finite() && y.is_finite() => Some((x, y)), _ => { throw_type_error(scope, "screenX and screenY must both be finite numbers when provided"); return; } };
        let (x, y) = (point.x, point.y);
        steps.push(ClockAdvanceStep { offset_ms: point.offset, callback: Box::new(move |vm| {
            let _input = vm.with_huaibao_clock_scope(|scope| crate::native_bridge::element::begin_native_mouse_input(scope, x, y, screen, &crate::runtime::RendererPointerEventProperties::default())).map_err(|error| error.to_string())?;
            let buttons=vm.huaibao_mouse_buttons();
            vm.dispatch_mouse_event_at_point_with_pointer_and_modifiers_without_checkpoint(x, y, "mousemove", 0, Some(buttons), 0, 0.0, 0.0, crate::runtime::RendererPointerEventProperties::default(), 0).map(|_| ()).map_err(|error| error.to_string())
        }) });
    }
    queue_steps(scope, previous, steps, rv);
}

/// 把输入步骤排入 Page 时钟推进；total 为最后一步偏移（毫秒），返回推进 Promise；入队失败返回以 TypeError 拒绝的 Promise，不同步抛错。
fn queue_steps<'s>(scope: &mut v8::PinScope<'s, '_>, total: f64, steps: Vec<ClockAdvanceStep>, rv: &mut v8::ReturnValue<'s, v8::Value>) {
    match queue_clock_advance(scope, total, ClockAdvanceOptions::default(), steps) { Ok(promise) => rv.set(promise.into()), Err(error) => { let Some(resolver) = v8::PromiseResolver::new(scope) else { return; }; let Some(message) = v8::String::new(scope, &error) else { return; }; let error = v8::Exception::type_error(scope, message); resolver.reject(scope, error); rv.set(resolver.get_promise(scope).into()); } }
}

/// 在当前鼠标位置按虚拟时间派发原生滚轮；参数为 1..10000 个有序 {deltaX?,deltaY?,timeOffsetMs}，返回推进 Promise。
///
/// 每步复用引擎的 wheel 派发：trusted WheelEvent 发给命中元素，未被 preventDefault 时执行默认滚动并派生 scroll 事件；
/// 位置取上一次原生鼠标输入的终点（从未移动过为根视口 (0,0)），按钮掩码沿用当前按压状态，不移动鼠标。
/// 非法形状、未知字段、非有限数或偏移倒序同步抛 TypeError；派发失败拒绝 Promise，已发生的事件与滚动不回滚。
fn wheel<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Ok(array) = v8::Local::<v8::Array>::try_from(args.get(0)) else { throw_type_error(scope, "wheel requires an array of steps"); return; };
    if array.length() == 0 || array.length() > 10000 { throw_type_error(scope, "wheel requires between 1 and 10000 steps"); return; }
    if check_shape(scope, array.into(), &WHEEL_STEPS).is_none() { return; }
    let input: Vec<WheelStep> = match serde_v8::from_v8(scope, array.into()) { Ok(steps) => steps, Err(_) => { throw_type_error(scope, "wheel steps require timeOffsetMs and optional numeric deltaX/deltaY"); return; } };
    let mut previous = 0.0;
    let mut steps = Vec::with_capacity(input.len());
    for step in input {
        if !step.delta_x.is_finite() || !step.delta_y.is_finite() || !step.offset.is_finite() || step.offset < previous { throw_type_error(scope, "wheel steps must have finite deltas and ordered nonnegative offsets"); return; }
        previous = step.offset;
        let (delta_x, delta_y) = (step.delta_x, step.delta_y);
        steps.push(ClockAdvanceStep { offset_ms: step.offset, callback: Box::new(move |vm| {
            let (x, y) = vm.huaibao_mouse_position();
            let buttons = vm.huaibao_mouse_buttons();
            vm.dispatch_mouse_event_at_point_with_pointer_and_modifiers_without_checkpoint(x, y, "wheel", 0, Some(buttons), 0, delta_x, delta_y, crate::runtime::RendererPointerEventProperties::default(), 0).map(|_| ()).map_err(|error| error.to_string())
        }) });
    }
    queue_steps(scope, previous, steps, &mut rv);
}

/// 校验普通对象且只含允许的自有键（含不可枚举键）；返回对象或抛TypeError；跨Realm比较对象出生Realm原型，不读可替换的Object构造器。
fn plain_object<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, names: &[&str]) -> Option<v8::Local<'s, v8::Object>> {
    let object = match v8::Local::<v8::Object>::try_from(value) { Ok(object) if !value.is_array() && !value.is_function() => object, _ => { throw_type_error(scope, "path arguments must be plain objects"); return None; } };
    let prototype = object.get_prototype(scope)?;
    if !prototype.is_null() {
        let context = object.get_creation_context(scope)?;
        let same = { let scope = &mut v8::ContextScope::new(scope, context); let ordinary = v8::Object::new(scope); prototype.strict_equals(ordinary.get_prototype(scope)?) };
        if !same { throw_type_error(scope, "path arguments must have Object.prototype or null prototype"); return None; }
    }
    let keys = object.get_own_property_names(scope, v8::GetPropertyNamesArgs { property_filter: v8::PropertyFilter::ALL_PROPERTIES, key_conversion: v8::KeyConversionMode::ConvertToString, ..Default::default() })?;
    for index in 0..keys.length() {
        let key = keys.get_index(scope, index)?;
        if !key.is_string() || !names.contains(&key.to_rust_string_lossy(scope).as_str()) { throw_type_error(scope, "unknown path argument field"); return None; }
    }
    Some(object)
}

/// 读取自有字段：不存在或为 undefined 返回 Some(None)，存在返回 Some(Some(值))；getter 异常时返回 None 并保留异常。
fn own_value<'s>(scope: &mut v8::PinScope<'s, '_>, object: v8::Local<'s, v8::Object>, name: &'static str) -> Option<Option<v8::Local<'s, v8::Value>>> {
    let key = v8str(scope, name);
    if !object.has_own_property(scope, key.into())? { return Some(None); }
    let value = object.get(scope, key.into())?;
    Some(if value.is_undefined() { None } else { Some(value) })
}

/// 嵌套参数的字段结构表。serde_v8 反序列化结构体时按字段名逐个取属性、不遍历其它键，`deny_unknown_fields` 不生效，
/// 所以每个经 serde_v8 解析的入口先用本表逐层检查：对象必须是普通对象且只含列出的自有键（含不可枚举/Symbol），与 JS 版 `object()` 一致。
enum Shape {
    /// 普通对象及其允许字段；字段值为 Leaf 时不再深入。
    Object(&'static [(&'static str, Shape)]),
    /// 数组的每个元素都按给定结构检查；不是数组时交给 serde 报错。
    Each(&'static Shape),
    /// 数值、数值数组或任意 JSON（如 source），不检查键。
    Leaf,
}

const MEAN_SD: Shape = Shape::Object(&[("mean", Shape::Leaf), ("sd", Shape::Leaf)]);
const LOG_NORMAL: Shape = Shape::Object(&[("mu", Shape::Leaf), ("sigma", Shape::Leaf)]);
/// mouseMove 的点列。
const MOUSE_POINTS: Shape = Shape::Each(&Shape::Object(&[("x", Shape::Leaf), ("y", Shape::Leaf), ("timeOffsetMs", Shape::Leaf), ("screenX", Shape::Leaf), ("screenY", Shape::Leaf)]));
/// wheel 的步骤。
const WHEEL_STEPS: Shape = Shape::Each(&Shape::Object(&[("deltaX", Shape::Leaf), ("deltaY", Shape::Leaf), ("timeOffsetMs", Shape::Leaf)]));
/// 鼠标 profile（与 ghost/profile.rs 的结构体一一对应）。
const PROFILE: Shape = Shape::Object(&[
    ("schemaVersion", Shape::Leaf),
    ("fitts", Shape::Object(&[("a", Shape::Leaf), ("b", Shape::Leaf), ("residualSd", Shape::Leaf), ("defaultWidth", Shape::Leaf)])),
    ("velocityShape", Shape::Leaf),
    ("primaryReach", MEAN_SD),
    ("submovement", Shape::Object(&[("probability", Shape::Leaf), ("maxCount", Shape::Leaf), ("durationMs", LOG_NORMAL)])),
    ("overshoot", Shape::Object(&[("probability", Shape::Leaf), ("ratio", MEAN_SD), ("maxPx", Shape::Leaf)])),
    ("curvature", Shape::Object(&[("bins", Shape::Each(&Shape::Object(&[("leftProbability", Shape::Leaf), ("ratio", MEAN_SD)])))])),
    ("tremor", Shape::Object(&[("frequencyHz", Shape::Leaf), ("amplitudePx", Shape::Leaf)])),
    ("sampling", Shape::Object(&[("frameMs", Shape::Leaf), ("jitterRatio", Shape::Leaf)])),
    ("click", Shape::Object(&[("dwellMs", LOG_NORMAL), ("pressMs", LOG_NORMAL), ("landing", Shape::Object(&[("sdRatio", Shape::Leaf)]))])),
    ("wheel", Shape::Object(&[("notchDelta", Shape::Leaf), ("intervalMs", LOG_NORMAL), ("burstNotches", LOG_NORMAL), ("pauseMs", LOG_NORMAL), ("reverseProbability", Shape::Leaf)])),
    ("source", Shape::Leaf),
]);
/// 回放库（与 ghost/replay.rs 的输入结构体对应；points 为数值数组，不逐点检查键）。
const TRACE_LIBRARY: Shape = Shape::Object(&[
    ("schemaVersion", Shape::Leaf),
    ("traces", Shape::Each(&Shape::Object(&[("points", Shape::Leaf), ("id", Shape::Leaf), ("w", Shape::Leaf), ("mt", Shape::Leaf)]))),
    ("source", Shape::Leaf),
]);

/// 按结构表逐层检查自有键；返回 Some(()) 表示通过，None 表示已抛 TypeError 或 getter 异常。
/// 字段缺失、undefined、null 不在此处判错（必填与类型错误由 serde 报出），只拒绝不在表中的键与非普通对象。
/// 复杂度 O(对象与数组元素个数)；回放库只检查到每条轨迹这一层，不遍历点列。
fn check_shape<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, shape: &Shape) -> Option<()> {
    match shape {
        Shape::Leaf => Some(()),
        Shape::Object(fields) => {
            let names: Vec<&str> = fields.iter().map(|(name, _)| *name).collect();
            let object = plain_object(scope, value, &names)?;
            for (name, inner) in fields.iter() {
                if matches!(inner, Shape::Leaf) { continue; }
                if let Some(child) = own_value(scope, object, *name)? { if !child.is_null() { check_shape(scope, child, inner)?; } }
            }
            Some(())
        }
        Shape::Each(inner) => {
            let Ok(array) = v8::Local::<v8::Array>::try_from(value) else { return Some(()); };
            for index in 0..array.length() { let item = array.get_index(scope, index)?; check_shape(scope, item, inner)?; }
            Some(())
        }
    }
}

/// 读取普通对象的原始数值；names为完整允许自有键，required要求每项存在；返回数值或抛TypeError，getter异常原样传播。
fn number_fields<'s, const N: usize>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, names: [&'static str; N], required: bool) -> Option<[Option<f64>; N]> {
    let object = plain_object(scope, value, &names)?;
    let mut numbers = [None; N];
    for (index, name) in names.iter().enumerate() {
        let key = v8str(scope, name);
        if !object.has_own_property(scope, key.into())? { if required { throw_type_error(scope, "path points require own x and y numbers"); return None; } continue; }
        let value = object.get(scope, key.into())?;
        if value.is_undefined() && !required { continue; }
        if !value.is_number() { throw_type_error(scope, "path fields must be primitive finite numbers"); return None; }
        let number = value.number_value(scope)?;
        if !number.is_finite() { throw_type_error(scope, "path fields must be finite numbers"); return None; }
        numbers[index] = Some(number);
    }
    Some(numbers)
}

/// generatePath/mouseMoveTo 的全部可选字段；前 5 项是数值。
const PATH_OPTIONS: [&str; 7] = ["seed", "spreadOverride", "moveSpeed", "durationMs", "targetWidth", "profile", "replay"];

/// 解析并校验 profile：先按 PROFILE 结构表逐层拒绝未知键与非普通对象，再由 serde 解析、做数值范围校验；失败抛TypeError并返回None。null 拒绝。
fn parse_profile<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<ghost::Profile> {
    check_shape(scope, value, &PROFILE)?;
    let profile: ghost::Profile = match serde_v8::from_v8(scope, value) { Ok(profile) => profile, Err(_) => { throw_type_error(scope, "invalid mouse profile"); return None; } };
    if let Err(error) = profile.validate() { throw_type_error(scope, error); return None; }
    Some(profile)
}

/// 解析 replay 选项 {library: id, fallback?: 'synthetic'|'error'}；返回 (库, 无候选时是否报错)。未知或已淘汰的 id、非法 fallback 抛TypeError。
fn parse_replay<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>) -> Option<(std::sync::Arc<ghost::Library>, bool)> {
    let object = plain_object(scope, value, &["library", "fallback"])?;
    let library = match own_value(scope, object, "library")? { Some(value) if value.is_string() => value.to_rust_string_lossy(scope), _ => { throw_type_error(scope, "replay.library must be a trace library id"); return None; } };
    let fallback_error = match own_value(scope, object, "fallback")? {
        None => false,
        Some(value) if value.is_string() && value.to_rust_string_lossy(scope) == "synthetic" => false,
        Some(value) if value.is_string() && value.to_rust_string_lossy(scope) == "error" => true,
        Some(_) => { throw_type_error(scope, "replay.fallback must be 'synthetic' or 'error'"); return None; }
    };
    match ghost::lookup_library(&library) { Some(library) => Some((library, fallback_error)), None => { throw_type_error(scope, "unknown trace library"); None } }
}

/// 校验并生成原生点；args为两个端点及可选参数，返回Rust轨迹或抛TypeError；默认seed只取一次安全随机，零距离不读取随机源。
/// 可选参数中 profile/replay 显式 null 拒绝、undefined 视为省略；replay 的库 id 在零距离时也先校验。
fn path_arguments<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<Vec<ghost::Point>> {
    let [x, y] = number_fields(scope, args.get(0), ["x", "y"], true)?; let from = ghost::Position { x: x?, y: y? };
    let [x, y] = number_fields(scope, args.get(1), ["x", "y"], true)?; let to = ghost::Position { x: x?, y: y? };
    let mut numbers = [None; 5];
    let (mut profile, mut replay) = (None, None);
    if !args.get(2).is_undefined() {
        let object = plain_object(scope, args.get(2), &PATH_OPTIONS)?;
        for (index, name) in PATH_OPTIONS[..5].iter().enumerate() {
            let Some(value) = own_value(scope, object, *name)? else { continue; };
            if !value.is_number() { throw_type_error(scope, "path fields must be primitive finite numbers"); return None; }
            let number = value.number_value(scope)?;
            if !number.is_finite() { throw_type_error(scope, "path fields must be finite numbers"); return None; }
            numbers[index] = Some(number);
        }
        if let Some(value) = own_value(scope, object, "profile")? { profile = Some(parse_profile(scope, value)?); }
        if let Some(value) = own_value(scope, object, "replay")? { replay = Some(parse_replay(scope, value)?); }
    }
    let [seed, spread, speed, duration, target_width] = numbers;
    if seed.is_some_and(|value| value < 0.0 || value > u32::MAX as f64 || value.fract() != 0.0) || spread.is_some_and(|value| value < 0.0)
        || speed.is_some_and(|value| value <= 0.0) || duration.is_some_and(|value| !(0.0..=ghost::MAX_DURATION).contains(&value)) { throw_type_error(scope, "invalid path seed, spreadOverride, moveSpeed or durationMs"); return None; }
    let seed = match seed { Some(seed) => seed as u32, None if from == to => 0, None => { let mut bytes = [0; 4]; if let Err(error) = moli_crypto::fill_secure_random(&mut bytes) { throw_type_error(scope, &error.to_string()); return None; } u32::from_le_bytes(bytes) } };
    let options = ghost::Options { seed, spread, speed, duration, target_width, profile: profile.as_ref(), replay: replay.as_ref().map(|(library, fallback_error)| (library.as_ref(), *fallback_error)) };
    match ghost::generate(from, to, options) { Ok(points) => Some(points), Err(error) => { throw_type_error(scope, error); None } }
}

/// 加载回放库并注册到进程级注册表；参数为库对象（格式见 ghost/replay.rs），同步返回库 id 字符串；结构或数值不合法抛TypeError。
/// 注册表在同一 Core 进程内所有 Page 共用，最多 8 个，超出淘汰最久未使用的；不派发事件、不推进时钟。
fn load_trace_library<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let value = args.get(0);
    if check_shape(scope, value, &TRACE_LIBRARY).is_none() { return; }
    let input: ghost::LibraryInput = match serde_v8::from_v8(scope, value) { Ok(input) => input, Err(_) => { throw_type_error(scope, "invalid trace library"); return; } };
    match ghost::Library::new(input) {
        Ok(library) => { let id = ghost::register_library(library); let Some(id) = v8::String::new(scope, &id) else { return; }; rv.set(id.into()); }
        Err(error) => throw_type_error(scope, error),
    }
}

/// 同步返回轨迹普通值数组；参数为两个端点/可选设置，返回{x,y,timeOffsetMs}[]；非法数值或预算抛TypeError，不派发事件/推进时钟。
fn generate_path<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(points) = path_arguments(scope, &args) else { return; };
    let mut values = Vec::with_capacity(points.len());
    for point in points {
        let object = v8::Object::new(scope);
        for (name, value) in [("x", point.position.x), ("y", point.position.y), ("timeOffsetMs", point.offset)] { let key = v8str(scope, name); let value = v8::Number::new(scope, value); if object.create_data_property(scope, key.into(), value.into()) != Some(true) { return; } }
        values.push(object.into());
    }
    let array = v8::Array::new_with_elements(scope, &values);
    rv.set(array.into());
}

/// 内部生成并移动鼠标；参数同generatePath，返回既有推进Promise；校验/预算错误沿原步进合同，不调用公开生成器或重新解析JS点数组。
fn mouse_move_to<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    let Some(points) = path_arguments(scope, &args) else { return; };
    let points = points.into_iter().map(|point| MousePoint { x: point.position.x, y: point.position.y, offset: point.offset, screen_x: None, screen_y: None }).collect();
    schedule_mouse_move(scope, points, &mut rv);
}
