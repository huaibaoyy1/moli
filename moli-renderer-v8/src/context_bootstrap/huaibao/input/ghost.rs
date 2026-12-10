//! 纯数值拟人鼠标轨迹；局部种子LCG供原生入口共享，不持有V8/DOM或宿主随机状态。
//! 路径形状沿用ghost-cursor的随机三次贝塞尔思路，Copyright (c) 2021 Xetera；上游MIT许可全文随doc/references/GHOST_CURSOR_LICENSE.txt保留。
//! 时长、速度曲线、采样与过冲为本地实现，必须与 scripts/ghost-cursor.mjs 逐步一致（含随机数抽取顺序），两者按1e-8容差回归比较。
use std::f64::consts::PI;

mod profile;
mod replay;
pub(super) use profile::Profile;
pub(super) use replay::{Library, LibraryInput, lookup as lookup_library, register as register_library};

pub(super) const MAX_DURATION: f64 = 86400000000.0;
/// 采样帧距：Chrome 按渲染帧合并 pointermove，60Hz 约 16.7ms。
const FRAME: f64 = 1000.0 / 60.0;
/// 帧数上限；总时长超过 9000 帧时按比例放大帧距，保证点数不超过 10000。
const MAX_FRAMES: f64 = 9000.0;
/// 弧长表分段数：64 段弦长近似弧长，每条轨迹常数成本。
const TABLE: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Position { pub x: f64, pub y: f64 }
#[derive(Clone, Copy, Debug)]
pub(super) struct Point { pub position: Position, pub offset: f64 }
/// 生成选项：seed 已确定；spread/speed/duration 同公开参数；target_width 为 Fitts 的 W；profile 为个人参数；replay 为 (回放库, 无候选时是否报错)。
#[derive(Clone, Copy, Default)]
pub(super) struct Options<'a> { pub seed: u32, pub spread: Option<f64>, pub speed: Option<f64>, pub duration: Option<f64>, pub target_width: Option<f64>, pub profile: Option<&'a Profile>, pub replay: Option<(&'a Library, bool)> }
struct Random(u32);
impl Random {
    /// 推进局部LCG；返回[0,1)数值，无错误；不访问宿主随机状态，seed由入口只初始化一次。
    fn next(&mut self) -> f64 { self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223); self.0 as f64 / 4294967296.0 }
}
/// murmur3 fmix32 打散种子；参数为原始uint32种子，返回打散后的初始状态。LCG对相邻小种子的首个输出几乎相同，不打散会让小种子总是同侧弯曲、同一过冲判定。
fn mix(mut state: u32) -> u32 { state ^= state >> 16; state = state.wrapping_mul(0x85eb_ca6b); state ^= state >> 13; state = state.wrapping_mul(0xc2b2_ae35); state ^ (state >> 16) }
/// 计算一轮线性插值；参数为两点和比例，返回新点，无直接错误；非有限结果由生成器统一拒绝。
fn lerp(a: Position, b: Position, t: f64) -> Position { Position { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t } }
/// 计算三轮de Casteljau；参数为四控制点和比例，返回曲线位置，无直接错误；不钳制负坐标。
fn position(curve: [Position; 4], t: f64) -> Position { let a = lerp(curve[0], curve[1], t); let b = lerp(curve[1], curve[2], t); let c = lerp(curve[2], curve[3], t); lerp(lerp(a, b, t), lerp(b, c, t), t) }
/// 最小加加速度进度曲线；参数为归一化时间[0,1]，返回归一化行程[0,1]；起止速度与加速度为0，速度呈钟形。
fn minimum_jerk(x: f64) -> f64 { x * x * x * (10.0 + x * (-15.0 + 6.0 * x)) }
/// 四舍五入到整数像素；返回floor(value+0.5)，与JS实现一致（不用f64::round避免负半值差异）。
fn pixel(value: f64) -> f64 { (value + 0.5).floor() }
/// 检查点坐标；参数为位置，返回有限性，无错误；入口与采样均复用，不转换字符串或补默认坐标。
fn finite(point: Position) -> bool { point.x.is_finite() && point.y.is_finite() }
/// 收尾：最后一个中间点与终点重合时去掉它，再追加精确终点（时间为总时长）；profile 与 replay 共用。
fn finish(mut points: Vec<Point>, last: Position, to: Position, total: f64) -> Vec<Point> {
    if points.len() > 1 && last == to { points.pop(); }
    points.push(Point { position: to, offset: total });
    points
}

/// 生成拟人鼠标轨迹（纯数值，不派发事件）。
///
/// - 时长：缺省按Fitts定律 `A + B·log2(弧长/32+1)`（A∈[90,130)、B∈[130,170)每条随机）；给speed时为弧长/平均速度(px/ms)；给duration时为该值，帧距不变。
/// - 速度：沿弧长按最小加加速度钟形分布，时间先做 `τ^skew`（skew∈[0.8,1)）使峰值略靠前。
/// - 采样：约16.7ms一帧带±6%抖动；中间点取整数像素，位置不变的帧省略；首末点为精确端点。
/// - 过冲：距离≥200px时35%概率越过目标3–8%（最多40px，含少量侧偏），再以一段修正移动回到终点。
///
/// 参数 from/to 为有限端点，options 含已确定的种子及可选数值；返回2..约9600个有序点；
/// 非有限坐标、非法选项、几何溢出或自然时长超过 MAX_DURATION（显式duration不能掩盖）返回错误。复杂度 O(64+帧数)。
pub(super) fn generate(from: Position, to: Position, options: Options) -> Result<Vec<Point>, &'static str> {
    if !finite(from) || !finite(to) { return Err("path coordinates must be finite numbers"); }
    if options.spread.is_some_and(|value| !value.is_finite() || value < 0.0) || options.speed.is_some_and(|value| !value.is_finite() || value <= 0.0)
        || options.duration.is_some_and(|value| !value.is_finite() || !(0.0..=MAX_DURATION).contains(&value)) { return Err("invalid path spreadOverride, moveSpeed or durationMs"); }
    if options.target_width.is_some_and(|value| !value.is_finite() || value <= 0.0 || value > 10000.0) { return Err("targetWidth must be within (0, 10000]"); }
    if options.profile.is_some() && options.spread.is_some() { return Err("profile and spreadOverride are mutually exclusive"); }
    if options.replay.is_some() && (options.spread.is_some() || options.speed.is_some()) { return Err("replay cannot be combined with spreadOverride or moveSpeed"); }
    let dx = to.x - from.x; let dy = to.y - from.y;
    if !dx.is_finite() || !dy.is_finite() { return Err("path distance overflow"); }
    if dx == 0.0 && dy == 0.0 { return Ok(vec![Point { position: from, offset: 0.0 }, Point { position: to, offset: options.duration.unwrap_or(0.0) }]); }
    let distance = dx.hypot(dy);
    if !distance.is_finite() { return Err("path distance overflow"); }
    let mut random = Random(mix(options.seed));
    // 优先级：replay（有相近轨迹时）> profile > 缺省算法；无候选时 replay 不消耗随机数，兜底结果与不带 replay 完全一致。
    if let Some((library, fallback_error)) = options.replay {
        if let Some(points) = replay::generate(from, to, distance, library, options.profile, options.target_width, options.duration, &mut random)? { return Ok(points); }
        if fallback_error { return Err("no trace in the library is close to this movement"); }
    }
    if let Some(profile) = options.profile { return profile::generate(from, to, distance, profile, options.target_width, options.speed, options.duration, &mut random); }
    // 随机数抽取顺序是与JS实现的共同合同：过冲判定 → (过冲幅度/侧偏) → 弯曲侧 → 两个控制点 → 时长参数 → 每帧(帧距, 抖动)。
    let (ux, uy) = (dx / distance, dy / distance);
    let mut target = to;
    let roll = random.next();
    if roll < 0.35 && distance >= 200.0 {
        let magnitude = (distance * (0.03 + 0.05 * random.next())).min(40.0);
        let lateral = (random.next() - 0.5) * 0.5 * magnitude;
        target = Position { x: to.x + ux * magnitude + uy * lateral, y: to.y + uy * magnitude - ux * lateral };
        if !finite(target) { return Err("path overshoot overflow"); }
    }
    let (mx, my) = (target.x - from.x, target.y - from.y);
    let main_distance = mx.hypot(my);
    if !mx.is_finite() || !my.is_finite() || !main_distance.is_finite() { return Err("path distance overflow"); }
    let (nx, ny) = (my / main_distance, -mx / main_distance);
    let side = if random.next() >= 0.5 { 1.0 } else { -1.0 };
    let spread = options.spread.unwrap_or((distance * 0.25).max(2.0).min(120.0));
    let (mut first, mut second) = {
        let mut anchor = || { let t = 0.1 + 0.8 * random.next(); let offset = side * spread * random.next(); (t, Position { x: from.x + mx * t + nx * offset, y: from.y + my * t + ny * offset }) };
        (anchor(), anchor())
    };
    if !finite(first.1) || !finite(second.1) { return Err("path control point overflow"); }
    // 控制点按沿运动方向的位置排序，避免向左移动时按x排序造成打结。
    if first.0 > second.0 { std::mem::swap(&mut first, &mut second); }
    let curve = [from, first.1, second.1, target];
    // 64段弦长表近似弧长，速度曲线作用在弧长而不是贝塞尔参数上；每帧用单调游标反查。
    let mut table = [0.0f64; TABLE + 1];
    let mut previous = from;
    for index in 1..=TABLE {
        let point = position(curve, index as f64 / TABLE as f64);
        table[index] = table[index - 1] + (point.x - previous.x).hypot(point.y - previous.y);
        if !table[index].is_finite() { return Err("path length overflow"); }
        previous = point;
    }
    let curve_length = table[TABLE];
    let fitts_a = 90.0 + 40.0 * random.next(); let fitts_b = 130.0 + 40.0 * random.next(); let skew = 0.8 + 0.2 * random.next(); let correction_roll = random.next();
    let correction = (to.x - target.x).hypot(to.y - target.y);
    let main_time = match options.speed { None => fitts_a + fitts_b * (curve_length / 32.0 + 1.0).log2(), Some(speed) => curve_length / speed };
    let correction_time = if correction == 0.0 { 0.0 } else { match options.speed { None => 110.0 + 60.0 * correction_roll + 20.0 * correction.sqrt(), Some(speed) => 2.0 * correction / speed } };
    let natural = main_time + correction_time;
    if !correction.is_finite() || !main_time.is_finite() || !correction_time.is_finite() || !natural.is_finite() || natural > MAX_DURATION { return Err("path exceeds finite time or duration budget"); }
    let total = options.duration.unwrap_or(natural);
    let main_end = if natural == 0.0 { total } else { total * (main_time / natural) };
    let frame = FRAME.max(total / MAX_FRAMES);
    let mut points = vec![Point { position: from, offset: 0.0 }];
    let mut last = from; let mut cursor = 0usize; let mut time = 0.0;
    loop {
        time += frame * (1.0 + (random.next() - 0.5) * 0.12);
        if !time.is_finite() { return Err("path exceeds finite time or duration budget"); }
        if time >= total { break; }
        let jitter = (random.next() - 0.5) * 1.2;
        let point = if time < main_end {
            let tau = time / main_end;
            let wanted = minimum_jerk(tau.powf(skew)) * curve_length;
            while cursor < TABLE - 1 && table[cursor + 1] < wanted { cursor += 1; }
            let span = table[cursor + 1] - table[cursor];
            let t = (cursor as f64 + if span > 0.0 { ((wanted - table[cursor]) / span).max(0.0).min(1.0) } else { 0.0 }) / TABLE as f64;
            let wobble = jitter * (PI * tau).sin();
            let on = position(curve, t);
            Position { x: on.x + nx * wobble, y: on.y + ny * wobble }
        } else {
            let tau = (time - main_end) / (total - main_end); let s = minimum_jerk(tau); let wobble = jitter * (PI * tau).sin();
            Position { x: target.x + (to.x - target.x) * s + nx * wobble, y: target.y + (to.y - target.y) * s + ny * wobble }
        };
        if !finite(point) { return Err("path sample overflow"); }
        let point = Position { x: pixel(point.x), y: pixel(point.y) };
        if point == last { continue; }
        points.push(Point { position: point, offset: time });
        last = point;
    }
    if points.len() > 1 && last == to { points.pop(); }
    points.push(Point { position: to, offset: total });
    Ok(points)
}
#[cfg(test)]
mod tests {
    use super::*;
    /// 自检LCG固定向量；无参数，断言已知状态输出，失败panic；不访问宿主随机源。
    #[test]
    fn lcg_vector() { let mut random = Random(1); assert_eq!(random.next(), 1015568748.0 / 4294967296.0); assert_eq!(random.next(), 1586005467.0 / 4294967296.0); }
    /// 自检种子打散与JS一致；无参数，断言murmur3 fmix32(1)标准值，失败panic。
    #[test]
    fn mix_vector() { assert_eq!(mix(1), 1364076727); }
    /// 自检与 scripts/ghost-cursor.mjs 的固定种子金标准一致（值由JS实现生成）；失败说明两份实现或随机抽取顺序已分叉。
    #[test]
    fn matches_standalone_golden() {
        let points = generate(Position { x: -10.0, y: 20.0 }, Position { x: 100.0, y: 80.0 }, Options { seed: 42, duration: Some(300.0), ..Options::default() }).unwrap();
        assert_eq!(points.len(), 17);
        for (index, x, y, offset) in [(1, -8.0, 21.0, 34.21797124979397), (5, 14.0, 38.0, 99.91561121679844), (15, 99.0, 80.0, 267.3971039454142)] {
            assert_eq!(points[index].position, Position { x, y }); assert!((points[index].offset - offset).abs() < 1e-8);
        }
        let points = generate(Position { x: 50.0, y: 60.0 }, Position { x: 770.0, y: 600.0 }, Options { seed: 2, ..Options::default() }).unwrap();
        assert_eq!(points.len(), 68);
        assert_eq!(points[30].position, Position { x: 591.0, y: 402.0 }); assert!((points[30].offset - 517.1085270225693).abs() < 1e-8);
        assert_eq!(points[66].position, Position { x: 772.0, y: 601.0 }, "该种子会越过终点再修正");
        assert!((points[67].offset - 1200.9820053972153).abs() < 1e-8);
    }
    /// 自检端点与时间单调；无参数，断言负坐标保留/精确期限，失败panic；固定seed保证可复现。
    #[test]
    fn endpoints_and_duration() {
        let from = Position { x: -30.0, y: -10.0 }; let to = Position { x: 80.0, y: 15.0 };
        let points = generate(from, to, Options { seed: 42, duration: Some(900.0), ..Options::default() }).unwrap();
        assert_eq!(points[0].position, from); assert_eq!(points.last().unwrap().position, to); assert_eq!(points.last().unwrap().offset, 900.0);
        assert!(points.windows(2).all(|pair| pair[0].offset <= pair[1].offset));
    }
    /// 自检拟人特征：中间点为整数且相邻不重复，帧距约16.7ms，起止段速度明显低于峰值。
    #[test]
    fn human_like_profile() {
        let points = generate(Position { x: 100.0, y: 100.0 }, Position { x: 400.0, y: 100.0 }, Options { seed: 7, ..Options::default() }).unwrap();
        let inner = &points[1..points.len() - 1];
        assert!(inner.iter().all(|point| point.position.x.fract() == 0.0 && point.position.y.fract() == 0.0));
        assert!(points.windows(2).all(|pair| pair[0].position != pair[1].position));
        let speeds: Vec<f64> = points.windows(2).map(|pair| (pair[1].position.x - pair[0].position.x).hypot(pair[1].position.y - pair[0].position.y) / (pair[1].offset - pair[0].offset)).collect();
        let peak = speeds.iter().cloned().fold(0.0, f64::max);
        assert!(speeds[0] < peak / 4.0 && *speeds.last().unwrap() < peak / 4.0, "{speeds:?}");
        // 起步极慢时取整后位置不变的帧会被省略，首个间隔可能是2–3帧。
        assert!(points.windows(2).take(5).all(|pair| (15.0..=60.0).contains(&(pair[1].offset - pair[0].offset))));
    }
    /// 自检过冲只在长距离出现且大约按35%概率发生。
    #[test]
    fn overshoot_only_for_long_moves() {
        let beyond = |to: Position, seed: u32| generate(Position { x: 0.0, y: 0.0 }, to, Options { seed, ..Options::default() }).unwrap().iter().map(|point| point.position.x - to.x).fold(f64::MIN, f64::max);
        assert!((0..50).all(|seed| beyond(Position { x: 150.0, y: 0.0 }, seed) < 2.0));
        let count = (0..200).filter(|&seed| beyond(Position { x: 800.0, y: 0.0 }, seed) > 5.0).count();
        assert!((40..=100).contains(&count), "overshoot count {count}");
    }
    /// 自检零距离与零时长；无参数，断言直接两点，失败panic；零距离不需要随机源。
    #[test]
    fn zero_distance_and_zero_time() {
        let point = Position { x: -1.0, y: 2.0 }; let zero = generate(point, point, Options { duration: Some(30.0), ..Options::default() }).unwrap();
        assert_eq!(zero.len(), 2); assert_eq!(zero[0].offset, 0.0); assert_eq!(zero[1].offset, 30.0);
        let instant = generate(Position { x: 0.0, y: 0.0 }, Position { x: 100.0, y: 0.0 }, Options { seed: 1, duration: Some(0.0), ..Options::default() }).unwrap();
        assert_eq!(instant.len(), 2); assert_eq!(instant[1].offset, 0.0);
        let tiny = generate(Position { x: 0.0, y: 0.0 }, Position { x: 0.000001, y: 0.0 }, Options { seed: 4, spread: Some(0.0), duration: Some(1.0), ..Options::default() }).unwrap();
        assert_eq!(tiny.len(), 2); assert_eq!(tiny[1].offset, 1.0);
    }
    /// 自检非法值与几何溢出；无参数，断言返回错误，失败panic；零距离也必须验证设置。
    #[test]
    fn invalid_and_overflow() {
        let point = Position { x: 0.0, y: 0.0 };
        for speed in [0.0, -1.0, f64::INFINITY, f64::NAN] { assert!(generate(point, point, Options { speed: Some(speed), ..Options::default() }).is_err()); }
        assert!(generate(point, point, Options { duration: Some(MAX_DURATION + 1.0), ..Options::default() }).is_err());
        assert!(generate(Position { x: f64::MAX, y: 0.0 }, Position { x: -f64::MAX, y: 0.0 }, Options::default()).is_err());
    }
    /// 自检时间与点数预算：自然时长超限拒绝且显式短duration不能掩盖；最长duration点数仍在10000以内。
    #[test]
    fn point_and_time_budget() {
        let from = Position { x: 0.0, y: 0.0 }; let to = Position { x: 100.0, y: 0.0 };
        assert!(generate(from, to, Options { speed: Some(1e-9), ..Options::default() }).is_err());
        assert!(generate(from, Position { x: 1e12, y: 0.0 }, Options { seed: 2, speed: Some(1.0), duration: Some(1.0), ..Options::default() }).is_err());
        assert!(generate(from, to, Options { seed: 1, duration: Some(MAX_DURATION), ..Options::default() }).unwrap().len() <= 10000);
    }
}
