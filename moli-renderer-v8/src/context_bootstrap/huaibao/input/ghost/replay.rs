//! 回放真人轨迹（S364 方案 B）：库校验、进程级注册表与按新起止点的变换。
//! 与 scripts/ghost-cursor.mjs 的 loadTraceLibrary/replayPath 逐步一致；库由 scripts/mouse-calibration/build-library.mjs 生成。
//! 生成的点列与合成轨迹一样交给 mouseMoveTo 的 Page 虚拟时钟推进，不真实等待。
use super::profile::Profile;
use super::{MAX_DURATION, Point, Position, Random, finish, pixel};
use serde::Deserialize;
use std::f64::consts::PI;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// 注册表最多保留的库数，超出淘汰最久未使用的。
const MAX_LIBRARIES: usize = 8;
/// 一个库的总点数上限。
const MAX_LIBRARY_POINTS: usize = 2_000_000;
/// 没有 profile 时按距离缩放时长使用的 Fitts 参数 (a, b, defaultWidth)，取 S359 缺省范围的中值。
const REPLAY_FITTS: (f64, f64, f64) = (110.0, 150.0, 32.0);

/// 进程级注册表：同一 Core 进程内所有 Page 共用；只存不可变的 Arc，按使用顺序排列（末尾最新）。
static LIBRARIES: Mutex<Vec<(String, Arc<Library>)>> = Mutex::new(Vec::new());
static COUNTER: AtomicU64 = AtomicU64::new(0);

/// loadTraceLibrary 的输入格式（schemaVersion 1）。
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct LibraryInput {
    schema_version: f64,
    traces: Vec<TraceInput>,
    #[serde(default)]
    #[allow(dead_code)]
    source: Option<serde_json::Value>,
}

/// 一条录制轨迹：points 为 [t, x, y]（毫秒与像素，相对运动起点），id/w/mt 为元数据，不参与计算。
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TraceInput {
    points: Vec<Vec<f64>>,
    #[serde(default)]
    #[allow(dead_code)]
    id: Option<serde_json::Value>,
    #[serde(default)]
    #[allow(dead_code)]
    w: Option<serde_json::Value>,
    #[serde(default)]
    #[allow(dead_code)]
    mt: Option<serde_json::Value>,
}

/// 校验后的轨迹：d 为终点距离，(ex, ey) 为终点方向单位向量，angle 为方向角（0° 向右、顺时针）。
struct Trace { points: Vec<[f64; 3]>, d: f64, ex: f64, ey: f64, angle: f64 }

/// 校验后的只读回放库。
pub(crate) struct Library { traces: Vec<Trace> }

impl Library {
    /// 校验输入并预计算每条轨迹的距离与方向。
    ///
    /// 规则（与 JS loadTraceLibrary 相同）：schemaVersion 1；1..10000 条；每条 2..10000 点、每点 3 个有限数；首点 [0,0,0]；t 单调不减；
    /// 终点距起点 ≥1px；总点数 ≤2000000。不合法返回错误文本，由调用方抛 TypeError。
    pub(crate) fn new(input: LibraryInput) -> Result<Self, &'static str> {
        if input.schema_version != 1.0 { return Err("trace library schemaVersion must be 1"); }
        if !(1..=10000).contains(&input.traces.len()) { return Err("trace library must have 1..10000 traces"); }
        let mut total = 0usize;
        let mut traces = Vec::with_capacity(input.traces.len());
        for trace in input.traces {
            let count = trace.points.len();
            if !(2..=10000).contains(&count) { return Err("each trace must have 2..10000 points"); }
            total += count;
            if total > MAX_LIBRARY_POINTS { return Err("trace library exceeds 2000000 points"); }
            let mut points = Vec::with_capacity(count);
            for point in &trace.points {
                if point.len() != 3 || !point.iter().all(|value| value.is_finite()) { return Err("trace points must be [t, x, y] finite numbers"); }
                points.push([point[0], point[1], point[2]]);
            }
            if points[0] != [0.0, 0.0, 0.0] { return Err("each trace must start at [0, 0, 0]"); }
            if points.windows(2).any(|pair| pair[1][0] < pair[0][0]) { return Err("trace time must not decrease"); }
            let end = points[count - 1];
            let d = end[1].hypot(end[2]);
            if !(d >= 1.0) { return Err("each trace must end at least 1px away from its start"); }
            traces.push(Trace { ex: end[1] / d, ey: end[2] / d, angle: (end[2].atan2(end[1]) * 180.0 / PI + 360.0) % 360.0, d, points });
        }
        Ok(Self { traces })
    }
}

/// 注册库并返回 id（`trace-library-<序号>`）；超过上限时淘汰最久未使用的库。锁中毒时沿用内部数据（只含不可变 Arc）。
pub(crate) fn register(library: Library) -> String {
    let id = format!("trace-library-{}", COUNTER.fetch_add(1, Ordering::Relaxed) + 1);
    let mut list = LIBRARIES.lock().unwrap_or_else(|error| error.into_inner());
    list.push((id.clone(), Arc::new(library)));
    if list.len() > MAX_LIBRARIES { list.remove(0); }
    id
}

/// 按 id 取库并刷新为最近使用；不存在（从未注册或已被淘汰）返回 None。
pub(crate) fn lookup(id: &str) -> Option<Arc<Library>> {
    let mut list = LIBRARIES.lock().unwrap_or_else(|error| error.into_inner());
    let index = list.iter().position(|(key, _)| key == id)?;
    let entry = list.remove(index);
    let library = Arc::clone(&entry.1);
    list.push(entry);
    Some(library)
}

/// 回放：挑一条距离（±25%）与方向（±30°）相近的录制轨迹，沿弦方向按距离缩放、侧向再乘 U(0.9,1.1)，时间按 Fitts 比例缩放。
///
/// 候选打分 |ln(D新/D)|/ln1.25 + 角度差/30°，取分数 ≤2 的前 8 条（同分按库内顺序），用种子随机选一条。
/// 随机抽取顺序：选样 → 侧向缩放 → 时间扰动 U(0.95,1.05)；没有候选时返回 Ok(None) 且不消耗随机数，由调用方决定兜底。
/// duration 给出时整体缩放到该总时长；时长溢出或坐标非有限返回错误。
#[allow(clippy::too_many_arguments)]
pub(crate) fn generate(from: Position, to: Position, distance: f64, library: &Library, profile: Option<&Profile>, target_width: Option<f64>, duration: Option<f64>, random: &mut Random) -> Result<Option<Vec<Point>>, &'static str> {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    let angle = (dy.atan2(dx) * 180.0 / PI + 360.0) % 360.0;
    let mut candidates: Vec<(f64, usize)> = Vec::new();
    for (index, trace) in library.traces.iter().enumerate() {
        let diff = (angle - trace.angle).abs();
        let score = (distance / trace.d).ln().abs() / 1.25f64.ln() + diff.min(360.0 - diff) / 30.0;
        if score <= 2.0 { candidates.push((score, index)); }
    }
    if candidates.is_empty() { return Ok(None); }
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let pool = &candidates[..candidates.len().min(8)];
    let trace = &library.traces[pool[(random.next() * pool.len() as f64).floor() as usize].1];
    let lateral = 0.9 + 0.2 * random.next();
    let jitter = 0.95 + 0.1 * random.next();
    let (a, b, default_width) = profile.map_or(REPLAY_FITTS, |profile| (profile.fitts().a, profile.fitts().b, profile.fitts().default_width));
    let width = target_width.unwrap_or(default_width);
    let mt = |length: f64| a + b * (length / width + 1.0).log2();
    let last = trace.points[trace.points.len() - 1][0];
    let mut scale = (mt(distance) / mt(trace.d)).max(0.8).min(1.25) * jitter;
    if let Some(duration) = duration { scale = if last == 0.0 { 0.0 } else { duration / last }; }
    let total = duration.unwrap_or(last * scale);
    if !total.is_finite() || total > MAX_DURATION { return Err("replay path duration exceeds the time budget"); }
    let s = distance / trace.d;
    let (ux, uy) = (dx / distance, dy / distance);
    let (nx, ny) = (uy, -ux);
    let mut points = vec![Point { position: from, offset: 0.0 }];
    let mut previous = from;
    for point in &trace.points[1..trace.points.len() - 1] {
        let [t, px, py] = *point;
        let along = px * trace.ex + py * trace.ey;
        let perp = px * trace.ey - py * trace.ex;
        let x = from.x + (ux * along + nx * perp * lateral) * s;
        let y = from.y + (uy * along + ny * perp * lateral) * s;
        if !x.is_finite() || !y.is_finite() { return Err("replay sample overflow"); }
        let current = Position { x: pixel(x), y: pixel(y) };
        if current == previous { continue; }
        points.push(Point { position: current, offset: (t * scale).min(total) });
        previous = current;
    }
    Ok(Some(finish(points, previous, to, total)))
}

#[cfg(test)]
mod tests {
    use super::super::{Options, generate as generate_path};
    use super::*;

    /// 两条水平轨迹的小库（JS 测试同款）。
    const LIBRARY: &str = r#"{"schemaVersion":1,"traces":[{"points":[[0,0,0],[16,20,-2],[33,70,-6],[50,150,-8],[66,210,-5],[83,240,-1],[100,250,0]]},{"points":[[0,0,0],[17,10,3],[34,60,9],[51,120,10],[68,170,6],[85,195,2],[110,200,0]]}]}"#;

    fn library() -> Library { Library::new(serde_json::from_str(LIBRARY).unwrap()).unwrap() }

    /// 自检与 scripts/ghost-cursor.mjs 的回放金标准一致（值由 JS 生成）。
    #[test]
    fn matches_standalone_golden() {
        let library = library();
        let points = generate_path(Position { x: 20.0, y: 30.0 }, Position { x: 250.0, y: 40.0 }, Options { seed: 5, replay: Some((&library, false)), ..Options::default() }).unwrap();
        let expected = [(20.0, 30.0, 0.0), (38.0, 29.0, 15.002744414170255), (85.0, 27.0, 30.94316035422615), (158.0, 29.0, 46.88357629428205), (213.0, 34.0, 61.8863207084523), (241.0, 39.0, 77.8267366485082), (250.0, 40.0, 93.7671525885641)];
        assert_eq!(points.len(), expected.len());
        for (point, (x, y, offset)) in points.iter().zip(expected) { assert_eq!(point.position, Position { x, y }); assert!((point.offset - offset).abs() < 1e-8); }
    }

    /// 自检没有相近轨迹时：缺省兜底与不带 replay 的结果完全一致；fallback=error 返回错误。
    #[test]
    fn fallback() {
        let library = library();
        let (from, to) = (Position { x: 20.0, y: 30.0 }, Position { x: 20.0, y: 330.0 });
        let replayed = generate_path(from, to, Options { seed: 5, replay: Some((&library, false)), ..Options::default() }).unwrap();
        let plain = generate_path(from, to, Options { seed: 5, ..Options::default() }).unwrap();
        assert_eq!(replayed.len(), plain.len());
        assert!(replayed.iter().zip(&plain).all(|(a, b)| a.position == b.position && a.offset == b.offset));
        assert!(generate_path(from, to, Options { seed: 5, replay: Some((&library, true)), ..Options::default() }).is_err());
        assert!(generate_path(from, Position { x: 250.0, y: 40.0 }, Options { replay: Some((&library, false)), speed: Some(1.0), ..Options::default() }).is_err());
    }

    /// 自检库校验与注册表淘汰。
    #[test]
    fn validation_and_registry() {
        for bad in [r#"{"schemaVersion":1,"traces":[{"points":[[0,1,0],[10,50,0]]}]}"#, r#"{"schemaVersion":1,"traces":[{"points":[[0,0,0],[10,20,0],[5,50,0]]}]}"#, r#"{"schemaVersion":1,"traces":[{"points":[[0,0,0],[10,0.5,0]]}]}"#, r#"{"schemaVersion":2,"traces":[{"points":[[0,0,0],[10,50,0]]}]}"#] {
            assert!(Library::new(serde_json::from_str(bad).unwrap()).is_err(), "{bad}");
        }
        assert!(serde_json::from_str::<LibraryInput>(r#"{"schemaVersion":1,"traces":[{"points":[[0,0,0],[10,50,0]],"extra":1}]}"#).is_err());
        let first = register(library());
        assert!(lookup(&first).is_some());
        let ids: Vec<String> = (0..MAX_LIBRARIES).map(|_| register(library())).collect();
        assert!(lookup(&first).is_none(), "最早的库应被淘汰");
        assert!(lookup(&ids[MAX_LIBRARIES - 1]).is_some());
    }
}
