//! 纯数值ghost式轨迹；固定局部LCG与12点积分供原生入口共享，不持有V8/DOM或宿主随机状态。
//! 衍生自ghost-cursor，Copyright (c) 2021 Xetera；上游MIT许可全文随doc/references/GHOST_CURSOR_LICENSE.txt保留。

pub(super) const MAX_DURATION: f64 = 86400000000.0;
const MAX_POINTS: usize = 10000;
const NODES: [f64; 6] = [0.1252334085114689, 0.3678314989981802, 0.5873179542866175, 0.7699026741943047, 0.9041172563704749, 0.9815606342467192];
const WEIGHTS: [f64; 6] = [0.2491470458134028, 0.2334925365383548, 0.2031674267230659, 0.1600783285433462, 0.1069393259953184, 0.0471753363865118];

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Position { pub x: f64, pub y: f64 }
#[derive(Clone, Copy, Debug)]
pub(super) struct Point { pub position: Position, pub offset: f64 }
#[derive(Clone, Copy, Default)]
pub(super) struct Options { pub seed: u32, pub spread: Option<f64>, pub speed: Option<f64>, pub duration: Option<f64> }
struct Random(u32);
impl Random {
    /// 推进局部LCG；返回[0,1)数值，无错误；不访问宿主随机状态，seed由入口只初始化一次。
    fn next(&mut self) -> f64 { self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223); self.0 as f64 / 4294967296.0 }
}

/// 计算一轮线性插值；参数为两点和比例，返回新点，无直接错误；非有限结果由生成器统一拒绝。
fn lerp(a: Position, b: Position, t: f64) -> Position { Position { x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t } }
/// 计算三轮de Casteljau；参数为四控制点和比例，返回曲线位置，无直接错误；不钳制负坐标。
fn position(curve: [Position; 4], t: f64) -> Position { let a = lerp(curve[0], curve[1], t); let b = lerp(curve[1], curve[2], t); let c = lerp(curve[2], curve[3], t); lerp(lerp(a, b, t), lerp(b, c, t), t) }
/// 固定12点积分求曲线长度；参数为四控制点，返回长度，无直接错误；调用方拒绝非有限值，每个轨迹点只做常数工作。
fn length(curve: [Position; 4]) -> f64 {
    let speed = |t: f64| {
        let a = 3.0 * (1.0 - t) * (1.0 - t); let b = 6.0 * (1.0 - t) * t; let c = 3.0 * t * t;
        let x = a * (curve[1].x - curve[0].x) + b * (curve[2].x - curve[1].x) + c * (curve[3].x - curve[2].x);
        let y = a * (curve[1].y - curve[0].y) + b * (curve[2].y - curve[1].y) + c * (curve[3].y - curve[2].y);
        x.hypot(y)
    };
    let mut sum = 0.0;
    for index in 0..NODES.len() { sum += WEIGHTS[index] * (speed(0.5 * (1.0 - NODES[index])) + speed(0.5 * (1.0 + NODES[index]))); }
    sum * 0.5
}
/// 外推一个控制点；参数为当前/前一点，返回2*当前-前一点，无直接错误；溢出留给积分后的统一校验。
fn extrapolate(current: Position, previous: Position) -> Position { Position { x: 2.0 * current.x - previous.x, y: 2.0 * current.y - previous.y } }
/// 检查点坐标；参数为位置，返回有限性，无错误；入口与采样均复用，不转换字符串或补默认坐标。
fn finite(point: Position) -> bool { point.x.is_finite() && point.y.is_finite() }

/// 生成纯Rust轨迹；from/to为有限端点，options含已确定seed及可选数值；返回有序点或参数/溢出/预算错误，不使用宿主对象且总复杂度O(N)。
pub(super) fn generate(from: Position, to: Position, options: Options) -> Result<Vec<Point>, &'static str> {
    if !finite(from) || !finite(to) { return Err("path coordinates must be finite numbers"); }
    if options.spread.is_some_and(|value| !value.is_finite() || value < 0.0) || options.speed.is_some_and(|value| !value.is_finite() || value <= 0.0)
        || options.duration.is_some_and(|value| !value.is_finite() || !(0.0..=MAX_DURATION).contains(&value)) { return Err("invalid path spreadOverride, moveSpeed or durationMs"); }
    let dx = to.x - from.x; let dy = to.y - from.y;
    if dx == 0.0 && dy == 0.0 { return Ok(vec![Point { position: from, offset: 0.0 }, Point { position: to, offset: options.duration.unwrap_or(0.0) }]); }
    let distance = dx.hypot(dy);
    if !distance.is_finite() { return Err("path distance overflow"); }
    let spread = options.spread.unwrap_or(distance.max(2.0).min(200.0));
    let mut random = Random(options.seed);
    let side = if random.next() >= 0.5 { 1.0 } else { -1.0 };
    let mut anchor = || { let t = random.next(); let offset = side * spread * random.next(); Position { x: from.x + t * dx + dy / distance * offset, y: from.y + t * dy + -dx / distance * offset } };
    let mut first = anchor(); let mut second = anchor();
    if !finite(first) || !finite(second) { return Err("path control point overflow"); }
    if first.x > second.x { std::mem::swap(&mut first, &mut second); }
    let curve = [from, first, second, to]; let curve_length = length(curve) * 0.8;
    let count_speed = options.speed.map_or_else(|| random.next(), |speed| 25.0 / speed);
    let count = (((curve_length / 100.0 + 1.0).log2() + 1.0).log2() + 25.0 * count_speed) * 3.0;
    if !curve_length.is_finite() || !count.is_finite() || count.ceil() > MAX_POINTS as f64 { return Err("path exceeds finite geometry or 10000 point budget"); }
    let count = (count.ceil() as usize).max(2);
    let speed = options.speed.unwrap_or_else(|| 0.5 + 0.5 * random.next());
    let mut points = Vec::with_capacity(count);
    for index in 0..count {
        let point = if index == 0 { from } else if index + 1 == count { to } else { position(curve, index as f64 / (count - 1) as f64) };
        if !finite(point) { return Err("path sample overflow"); }
        points.push(Point { position: point, offset: 0.0 });
    }
    // 固定积分只读相邻四点，避免按总点数嵌套积分；自然时间也先校验，不能靠重标定掩盖超限。
    let mut offset = 0.0;
    for index in 1..count {
        let p0 = points[index - 1].position; let p1 = points[index].position;
        let p2 = points.get(index + 1).map_or_else(|| extrapolate(p1, p0), |point| point.position);
        let p3 = points.get(index + 2).map_or_else(|| extrapolate(p2, p1), |point| point.position);
        offset += (length([p0, p1, p2, p3]) / speed).round();
        if !offset.is_finite() || offset > MAX_DURATION { return Err("path exceeds finite time or duration budget"); }
        points[index].offset = offset;
    }
    if let Some(duration) = options.duration {
        for (index, point) in points.iter_mut().enumerate() { point.offset = duration * if offset == 0.0 { index as f64 / (count - 1) as f64 } else { point.offset / offset }; if !point.offset.is_finite() { return Err("path duration scaling overflow"); } }
        points[count - 1].offset = duration;
    }
    Ok(points)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// 自检LCG固定向量；无参数，断言已知状态输出，失败panic；不访问宿主随机源。
    #[test]
    fn lcg_vector() { let mut random = Random(1); assert_eq!(random.next(), 1015568748.0 / 4294967296.0); assert_eq!(random.next(), 1586005467.0 / 4294967296.0); }
    /// 自检直线积分；无参数，断言12点积分长度误差，失败panic；不依赖V8或第三方积分器。
    #[test]
    fn straight_length() { assert!((length([Position { x: 0.0, y: 0.0 }, Position { x: 1.0, y: 0.0 }, Position { x: 2.0, y: 0.0 }, Position { x: 3.0, y: 0.0 }]) - 3.0).abs() < 1e-12); }
    /// 自检端点与时间单调；无参数，断言负坐标保留/精确期限，失败panic；固定seed保证可复现。
    #[test]
    fn endpoints_and_duration() {
        let from = Position { x: -30.0, y: -10.0 }; let to = Position { x: 80.0, y: 15.0 };
        let points = generate(from, to, Options { seed: 42, duration: Some(900.0), ..Options::default() }).unwrap();
        assert_eq!(points[0].position, from); assert_eq!(points.last().unwrap().position, to); assert_eq!(points.last().unwrap().offset, 900.0);
        assert!(points.windows(2).all(|pair| pair[0].offset <= pair[1].offset));
    }
    /// 自检零距离和自然时间全零；无参数，断言直接两点和索引均分，失败panic；不需要随机源。
    #[test]
    fn zero_distance_and_zero_time() {
        let point = Position { x: -1.0, y: 2.0 }; let zero = generate(point, point, Options { duration: Some(30.0), ..Options::default() }).unwrap();
        assert_eq!(zero.len(), 2); assert_eq!(zero[0].offset, 0.0); assert_eq!(zero[1].offset, 30.0);
        let points = generate(Position { x: 0.0, y: 0.0 }, Position { x: 0.000001, y: 0.0 }, Options { seed: 4, spread: Some(0.0), duration: Some(1.0), ..Options::default() }).unwrap();
        for (index, point) in points.iter().enumerate() { assert_eq!(point.offset, index as f64 / (points.len() - 1) as f64); }
    }
    /// 自检非法值与几何溢出；无参数，断言返回错误，失败panic；零距离也必须验证设置。
    #[test]
    fn invalid_and_overflow() {
        let point = Position { x: 0.0, y: 0.0 };
        for speed in [0.0, -1.0, f64::INFINITY, f64::NAN] { assert!(generate(point, point, Options { speed: Some(speed), ..Options::default() }).is_err()); }
        assert!(generate(point, point, Options { duration: Some(MAX_DURATION + 1.0), ..Options::default() }).is_err());
        assert!(generate(Position { x: f64::MAX, y: 0.0 }, Position { x: -f64::MAX, y: 0.0 }, Options::default()).is_err());
    }
    /// 自检点数和自然时间预算；无参数，断言超限拒绝，失败panic；显式短duration不能掩盖自然时间超限。
    #[test]
    fn point_and_time_budget() {
        let from = Position { x: 0.0, y: 0.0 }; let to = Position { x: 100.0, y: 0.0 };
        assert!(generate(from, to, Options { speed: Some(0.0001), ..Options::default() }).is_err());
        assert!(generate(from, Position { x: 1e12, y: 0.0 }, Options { seed: 2, speed: Some(1.0), duration: Some(1.0), ..Options::default() }).is_err());
    }
}
