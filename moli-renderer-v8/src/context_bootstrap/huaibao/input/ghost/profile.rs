//! 按个人 profile 合成鼠标轨迹（S363 方案 A）。
//! 与 scripts/ghost-cursor.mjs 的 checkProfile/profilePath 逐步一致（含随机数抽取顺序），回归按 1e-8 容差比较；profile 由 scripts/mouse-calibration/fit.mjs 生成。
use super::{MAX_DURATION, MAX_FRAMES, Point, Position, Random, TABLE, finish, finite, minimum_jerk, pixel, position};
use serde::Deserialize;
use std::f64::consts::PI;

/// 鼠标 profile（schemaVersion 1）；字段语义见 PLAN/S-mouse-trajectory-calibration.md 第 5.1 节。click/wheel 只校验不参与轨迹生成，null 视为省略。
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Profile {
    schema_version: f64,
    fitts: Fitts,
    velocity_shape: Vec<f64>,
    primary_reach: MeanSd,
    submovement: Submovement,
    overshoot: Overshoot,
    curvature: Curvature,
    tremor: Tremor,
    sampling: Sampling,
    #[serde(default)]
    click: Option<Click>,
    #[serde(default)]
    wheel: Option<Wheel>,
    /// 拟合来源元数据，不校验、不使用。
    #[serde(default)]
    #[allow(dead_code)]
    source: Option<serde_json::Value>,
}

/// Fitts 时长参数：MT = a + b·log2(弧长/W + 1)，再乘 exp(residualSd·N(0,1))；defaultWidth 为未给 targetWidth 时的 W（px）。
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Fitts { pub(crate) a: f64, pub(crate) b: f64, residual_sd: f64, pub(crate) default_width: f64 }

/// 正态分布参数。
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MeanSd { mean: f64, sd: f64 }

/// 对数正态参数（自然对数单位）。
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LogNormal { mu: f64, sigma: f64 }

/// 修正子运动：按距离的发生概率表、最多次数、每次时长。
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Submovement { probability: Vec<Vec<f64>>, max_count: f64, duration_ms: LogNormal }

/// 过冲：按距离的概率表、幅度占距离的比例、最大像素。
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Overshoot { probability: Vec<Vec<f64>>, ratio: MeanSd, max_px: f64 }

/// 按 8 个方向（0° 向右、顺时针，每 45° 一档）的弯曲偏向与幅度。
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Curvature { bins: Vec<Bin> }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Bin { left_probability: f64, ratio: MeanSd }

/// 低频震颤：主频与幅度（px）。
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Tremor { frequency_hz: f64, amplitude_px: f64 }

/// 采样帧距与抖动比例。
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Sampling { frame_ms: f64, jitter_ratio: f64 }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Click { dwell_ms: LogNormal, press_ms: LogNormal, landing: Landing }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Landing { sd_ratio: f64 }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Wheel { notch_delta: f64, interval_ms: LogNormal, burst_notches: LogNormal, pause_ms: LogNormal, reverse_probability: f64 }

/// 有限且在闭区间内。
fn within(value: f64, min: f64, max: f64) -> bool { value.is_finite() && value >= min && value <= max }
fn mean_sd(value: &MeanSd, min: f64, max: f64, sd_max: f64) -> bool { within(value.mean, min, max) && within(value.sd, 0.0, sd_max) }
fn log_normal(value: &LogNormal) -> bool { within(value.mu, -10.0, 15.0) && within(value.sigma, 0.0, 3.0) }
/// 距离-概率表：1..32 项，每项 [距离, 概率]，距离严格递增。
fn table(rows: &[Vec<f64>]) -> bool {
    (1..=32).contains(&rows.len()) && rows.iter().enumerate().all(|(index, row)| row.len() == 2 && within(row[0], 0.0, 1e6) && within(row[1], 0.0, 1.0) && (index == 0 || row[0] > rows[index - 1][0]))
}

impl Profile {
    /// 校验全部数值范围（与 JS checkProfile 相同的区间）；返回 Ok 或 "invalid mouse profile"，不修改内容。
    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        let shape = &self.velocity_shape;
        let ok = self.schema_version == 1.0
            && within(self.fitts.a, 0.0, 10000.0) && within(self.fitts.b, 0.0, 10000.0) && self.fitts.b > 0.0
            && within(self.fitts.residual_sd, 0.0, 2.0) && within(self.fitts.default_width, 0.0, 10000.0) && self.fitts.default_width > 0.0
            && shape.len() == 21 && shape.iter().all(|value| within(*value, 0.0, 1e6)) && shape[0] == 0.0 && shape[20] == 0.0 && shape.iter().any(|value| *value > 0.0)
            && mean_sd(&self.primary_reach, 0.5, 1.2, 0.5)
            && table(&self.submovement.probability) && within(self.submovement.max_count, 0.0, 3.0) && self.submovement.max_count.fract() == 0.0 && log_normal(&self.submovement.duration_ms)
            && table(&self.overshoot.probability) && mean_sd(&self.overshoot.ratio, 0.0, 1.0, 1.0) && within(self.overshoot.max_px, 0.0, 10000.0)
            && self.curvature.bins.len() == 8 && self.curvature.bins.iter().all(|bin| within(bin.left_probability, 0.0, 1.0) && mean_sd(&bin.ratio, 0.0, 1.0, 1.0))
            && within(self.tremor.frequency_hz, 0.0, 50.0) && within(self.tremor.amplitude_px, 0.0, 10.0)
            && within(self.sampling.frame_ms, 1.0, 1000.0) && within(self.sampling.jitter_ratio, 0.0, 0.5)
            && self.click.as_ref().is_none_or(|click| log_normal(&click.dwell_ms) && log_normal(&click.press_ms) && within(click.landing.sd_ratio, 0.0, 2.0))
            && self.wheel.as_ref().is_none_or(|wheel| within(wheel.notch_delta, 0.001, 10000.0) && log_normal(&wheel.interval_ms) && log_normal(&wheel.burst_notches) && log_normal(&wheel.pause_ms) && within(wheel.reverse_probability, 0.0, 1.0));
        if ok { Ok(()) } else { Err("invalid mouse profile") }
    }

    /// 回放按距离缩放时长使用的 (a, b, defaultWidth)。
    pub(crate) fn fitts(&self) -> &Fitts { &self.fitts }
}

/// 标准正态采样（Box-Muller，两次抽取，u=1-next 避免 ln0），与 JS normal 同顺序。
fn normal(random: &mut Random) -> f64 { let u = 1.0 - random.next(); let v = random.next(); (-2.0 * u.ln()).sqrt() * (2.0 * PI * v).cos() }

/// 按距离的分段线性表取值；超出两端取端点值。
fn lookup(rows: &[Vec<f64>], distance: f64) -> f64 {
    if distance <= rows[0][0] { return rows[0][1]; }
    for index in 1..rows.len() {
        if distance <= rows[index][0] { let (d0, p0, d1, p1) = (rows[index - 1][0], rows[index - 1][1], rows[index][0], rows[index][1]); return p0 + (p1 - p0) * (distance - d0) / (d1 - d0); }
    }
    rows[rows.len() - 1][1]
}

/// 按 profile 合成轨迹：主运动（三次贝塞尔、方向分档侧偏、velocityShape 速度）+ 0..maxCount 次修正（最小加加速度直线）+ 低频震颤。
///
/// 参数：from/to 为端点，distance 为两点距离（>0），target_width 为 Fitts 的 W，speed 为平均速度 px/ms，duration 为总时长；random 已按种子初始化。
/// 随机抽取顺序：过冲判定 → 过冲幅度或主运动到达比例(正态) → 子运动次数(逐次) → [有修正]主终点侧偏(正态) → 弯曲侧 → 侧偏比(正态)
/// → [无speed]主运动时长残差(正态) → 每段修正时长(无speed时对数正态) → 两个震颤相位 → 每帧帧距。返回值合同同 generate；几何溢出或自然时长超限返回错误。
#[allow(clippy::too_many_arguments)]
pub(crate) fn generate(from: Position, to: Position, distance: f64, profile: &Profile, target_width: Option<f64>, speed: Option<f64>, duration: Option<f64>, random: &mut Random) -> Result<Vec<Point>, &'static str> {
    let (ux, uy) = ((to.x - from.x) / distance, (to.y - from.y) / distance);
    let width = target_width.unwrap_or(profile.fitts.default_width);
    let overshoot = random.next() < lookup(&profile.overshoot.probability, distance);
    let mut reach = if overshoot {
        1.0 + (profile.overshoot.ratio.mean + profile.overshoot.ratio.sd * normal(random)).abs().min(profile.overshoot.max_px / distance)
    } else {
        (profile.primary_reach.mean + profile.primary_reach.sd * normal(random)).max(0.6).min(1.0)
    };
    let chance = lookup(&profile.submovement.probability, distance);
    let max_count = profile.submovement.max_count as usize;
    let mut count = 0usize;
    while count < max_count && random.next() < chance { count += 1; }
    if reach != 1.0 && count == 0 { if overshoot { count = 1; } else { reach = 1.0; } }
    let lateral = if count > 0 { normal(random) * 0.02 * distance } else { 0.0 };
    // 终点序列：主运动终点 → 每次修正消除剩余误差的 70% → 精确终点。
    let mut ends = vec![if count > 0 { Position { x: from.x + ux * distance * reach + uy * lateral, y: from.y + uy * distance * reach - ux * lateral } } else { to }];
    for index in 1..count { let previous = ends[index - 1]; ends.push(Position { x: to.x + (previous.x - to.x) * 0.3, y: to.y + (previous.y - to.y) * 0.3 }); }
    if count > 0 { ends.push(to); }
    let end = ends[0];
    let (mx, my) = (end.x - from.x, end.y - from.y);
    let primary = mx.hypot(my);
    if !finite(end) || !primary.is_finite() || primary == 0.0 { return Err("path distance overflow"); }
    let (nx, ny) = (my / primary, -mx / primary);
    let angle = (uy.atan2(ux) * 180.0 / PI + 360.0) % 360.0;
    let bin = &profile.curvature.bins[((angle / 45.0).round() as usize) % 8];
    let side = if random.next() < bin.left_probability { 1.0 } else { -1.0 };
    // 两个控制点同向偏移 h 时三次贝塞尔中点偏移 0.75h，所以 h = 目标最大侧偏 / 0.75。
    let h = side * (bin.ratio.mean + bin.ratio.sd * normal(random)).abs() * primary / 0.75;
    let first = Position { x: from.x + mx / 3.0 + nx * h, y: from.y + my / 3.0 + ny * h };
    let second = Position { x: from.x + 2.0 * mx / 3.0 + nx * h, y: from.y + 2.0 * my / 3.0 + ny * h };
    if !finite(first) || !finite(second) { return Err("path control point overflow"); }
    let curve = [from, first, second, end];
    let mut table = [0.0f64; TABLE + 1];
    let mut previous = from;
    for index in 1..=TABLE {
        let point = position(curve, index as f64 / TABLE as f64);
        table[index] = table[index - 1] + (point.x - previous.x).hypot(point.y - previous.y);
        if !table[index].is_finite() { return Err("path length overflow"); }
        previous = point;
    }
    let curve_length = table[TABLE];
    let mut durations = vec![match speed {
        None => (profile.fitts.a + profile.fitts.b * (curve_length / width + 1.0).log2()) * (profile.fitts.residual_sd * normal(random)).exp(),
        Some(speed) => curve_length / speed,
    }];
    for index in 1..ends.len() {
        durations.push(match speed {
            None => (profile.submovement.duration_ms.mu + profile.submovement.duration_ms.sigma * normal(random)).exp(),
            Some(speed) => 2.0 * (ends[index].x - ends[index - 1].x).hypot(ends[index].y - ends[index - 1].y) / speed,
        });
    }
    let natural = durations.iter().fold(0.0, |sum, value| sum + value);
    if durations.iter().any(|value| !value.is_finite()) || !natural.is_finite() || natural > MAX_DURATION { return Err("path exceeds finite time or duration budget"); }
    let total = duration.unwrap_or(natural);
    let ratio = if natural == 0.0 { 0.0 } else { total / natural };
    let mut bounds = vec![0.0];
    for value in &durations { let last = bounds[bounds.len() - 1]; bounds.push(last + value * ratio); }
    let last_bound = bounds.len() - 1;
    bounds[last_bound] = total;
    let phase1 = random.next() * 2.0 * PI;
    let phase2 = random.next() * 2.0 * PI;
    let mut cumulative = [0.0f64; 21];
    for k in 1..21 { cumulative[k] = cumulative[k - 1] + (profile.velocity_shape[k - 1] + profile.velocity_shape[k]) / 2.0; }
    let progress = |tau: f64| { let scaled = tau * 20.0; let k = (scaled.floor() as usize).min(19); let f = scaled - k as f64; (cumulative[k] + (cumulative[k + 1] - cumulative[k]) * f) / cumulative[20] };
    let frame = profile.sampling.frame_ms.max(total / MAX_FRAMES);
    let (amplitude, frequency) = (profile.tremor.amplitude_px, profile.tremor.frequency_hz);
    let mut points = vec![Point { position: from, offset: 0.0 }];
    let (mut last, mut cursor, mut segment, mut time) = (from, 0usize, 0usize, 0.0f64);
    loop {
        time += frame * (1.0 + (random.next() - 0.5) * 2.0 * profile.sampling.jitter_ratio);
        if !time.is_finite() { return Err("path exceeds finite time or duration budget"); }
        if time >= total { break; }
        while segment < durations.len() - 1 && time >= bounds[segment + 1] { segment += 1; }
        let span = bounds[segment + 1] - bounds[segment];
        let tau = if span > 0.0 { ((time - bounds[segment]) / span).min(1.0) } else { 1.0 };
        let point = if segment == 0 {
            let wanted = progress(tau) * curve_length;
            while cursor < TABLE - 1 && table[cursor + 1] < wanted { cursor += 1; }
            let gap = table[cursor + 1] - table[cursor];
            let t = (cursor as f64 + if gap > 0.0 { ((wanted - table[cursor]) / gap).max(0.0).min(1.0) } else { 0.0 }) / TABLE as f64;
            position(curve, t)
        } else {
            let (start, stop, s) = (ends[segment - 1], ends[segment], minimum_jerk(tau));
            Position { x: start.x + (stop.x - start.x) * s, y: start.y + (stop.y - start.y) * s }
        };
        let wave = time / 1000.0 * 2.0 * PI * frequency;
        let tremor = amplitude * (PI * time / total).sin() * (0.7 * (wave + phase1).sin() + 0.3 * (wave * 1.37 + phase2).sin());
        let point = Position { x: point.x + nx * tremor, y: point.y + ny * tremor };
        if !finite(point) { return Err("path sample overflow"); }
        let point = Position { x: pixel(point.x), y: pixel(point.y) };
        if point == last { continue; }
        points.push(Point { position: point, offset: time });
        last = point;
    }
    Ok(finish(points, last, to, total))
}

#[cfg(test)]
mod tests {
    use super::super::{Options, generate as generate_path, mix};
    use super::*;

    /// fit.mjs 的 DEFAULT_PROFILE 序列化结果（JS 生成）。
    pub(crate) const DEFAULT_PROFILE: &str = r#"{"schemaVersion":1,"fitts":{"a":110,"b":150,"residualSd":0.12,"defaultWidth":32},"velocityShape":[0,0.03610000000000001,0.12960000000000005,0.2601,0.40960000000000013,0.5625,0.7056,0.8281,0.9216000000000001,0.9801000000000002,1,0.9800999999999999,0.9216,0.8281,0.7056000000000001,0.5625,0.4095999999999999,0.26010000000000005,0.12959999999999997,0.03610000000000006,0],"primaryReach":{"mean":0.97,"sd":0.03},"submovement":{"probability":[[100,0.15],[400,0.35],[1000,0.5]],"maxCount":2,"durationMs":{"mu":5.19295685089021,"sigma":0.3}},"overshoot":{"probability":[[150,0],[200,0.2],[600,0.35],[1000,0.4]],"ratio":{"mean":0.05,"sd":0.02},"maxPx":40},"curvature":{"bins":[{"leftProbability":0.5,"ratio":{"mean":0.06,"sd":0.03}},{"leftProbability":0.5,"ratio":{"mean":0.06,"sd":0.03}},{"leftProbability":0.5,"ratio":{"mean":0.06,"sd":0.03}},{"leftProbability":0.5,"ratio":{"mean":0.06,"sd":0.03}},{"leftProbability":0.5,"ratio":{"mean":0.06,"sd":0.03}},{"leftProbability":0.5,"ratio":{"mean":0.06,"sd":0.03}},{"leftProbability":0.5,"ratio":{"mean":0.06,"sd":0.03}},{"leftProbability":0.5,"ratio":{"mean":0.06,"sd":0.03}}]},"tremor":{"frequencyHz":10,"amplitudePx":0.4},"sampling":{"frameMs":16.666666666666668,"jitterRatio":0.06},"click":{"dwellMs":{"mu":5.19295685089021,"sigma":0.4},"pressMs":{"mu":4.553876891600541,"sigma":0.3},"landing":{"sdRatio":0.18}},"wheel":{"notchDelta":100,"intervalMs":{"mu":3.8066624897703196,"sigma":0.4},"burstNotches":{"mu":1.3862943611198906,"sigma":0.5},"pauseMs":{"mu":5.857933154483459,"sigma":0.5},"reverseProbability":0.15}}"#;

    fn default_profile() -> Profile { serde_json::from_str(DEFAULT_PROFILE).unwrap() }

    /// 自检缺省 profile 校验通过、各类越界被拒绝。
    #[test]
    fn validation() {
        assert!(default_profile().validate().is_ok());
        for (from, to) in [("\"maxCount\":2", "\"maxCount\":1.5"), ("\"frameMs\":16.666666666666668", "\"frameMs\":0.5"), ("[[150,0],[200,0.2]", "[[250,0],[200,0.2]"), ("\"schemaVersion\":1", "\"schemaVersion\":2")] {
            let profile: Profile = serde_json::from_str(&DEFAULT_PROFILE.replacen(from, to, 1)).unwrap();
            assert!(profile.validate().is_err(), "{to}");
        }
        assert!(serde_json::from_str::<Profile>(&DEFAULT_PROFILE.replacen("\"schemaVersion\":1", "\"schemaVersion\":1,\"extra\":1", 1)).is_err());
    }

    /// 自检与 scripts/ghost-cursor.mjs 的金标准一致（值由 JS 生成）；失败说明两份实现或随机抽取顺序已分叉。
    #[test]
    fn matches_standalone_golden() {
        let profile = default_profile();
        let points = generate_path(Position { x: 100.0, y: 100.0 }, Position { x: 700.0, y: 400.0 }, Options { seed: 3, profile: Some(&profile), ..Options::default() }).unwrap();
        assert_eq!(points.len(), 61);
        for (index, x, y, offset) in [(1, 101.0, 101.0, 32.40731989669924), (10, 152.0, 141.0, 183.37079346723232), (30, 576.0, 355.0, 518.1144124587689), (59, 700.0, 399.0, 1169.1092744014843), (60, 700.0, 400.0, 1245.1042480564845)] {
            assert_eq!(points[index].position, Position { x, y }, "point {index}"); assert!((points[index].offset - offset).abs() < 1e-8, "offset {index}");
        }
        let points = generate_path(Position { x: 100.0, y: 100.0 }, Position { x: 700.0, y: 400.0 }, Options { seed: 8, profile: Some(&profile), duration: Some(900.0), target_width: Some(12.0), ..Options::default() }).unwrap();
        assert_eq!(points.len(), 52);
        assert_eq!(points[20].position, Position { x: 359.0, y: 181.0 }); assert!((points[20].offset - 345.3369820620865).abs() < 1e-8);
        assert_eq!(points[51].offset, 900.0);
    }

    /// 自检正态采样与种子打散不依赖外部状态。
    #[test]
    fn normal_is_deterministic() { let mut a = Random(mix(5)); let mut b = Random(mix(5)); assert_eq!(normal(&mut a), normal(&mut b)); }
}
