//! Web Animations 的计时与关键帧取值，纯 Rust，不接触 V8。
//!
//! 公式与名称对应 Web Animations Level 1 的计时模型；计算样式读取时按当前时间现算，不需要逐帧写回。

use std::rc::Rc;

/// 效果在活动区间以外是否继续生效。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum FillMode {
    None,
    Forwards,
    Backwards,
    Both,
    /// 关键帧效果按 `None` 处理，但 `getTiming()` 仍返回 `auto`。
    #[default]
    Auto,
}

impl FillMode {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Forwards => "forwards",
            Self::Backwards => "backwards",
            Self::Both => "both",
            Self::Auto => "auto",
        }
    }
}

/// 各次迭代的播放方向。
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum PlaybackDirection {
    #[default]
    Normal,
    Reverse,
    Alternate,
    AlternateReverse,
}

impl PlaybackDirection {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Reverse => "reverse",
            Self::Alternate => "alternate",
            Self::AlternateReverse => "alternate-reverse",
        }
    }
}

/// 一个动画效果的时间参数，单位毫秒。
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct EffectTiming {
    pub(crate) delay: f64,
    pub(crate) end_delay: f64,
    pub(crate) iteration_start: f64,
    pub(crate) iterations: f64,
    /// `None` 表示 `auto`，按 0 计算。
    pub(crate) duration: Option<f64>,
    pub(crate) fill: FillMode,
    pub(crate) direction: PlaybackDirection,
    /// 规范化后的缓动函数文本。
    pub(crate) easing: String,
}

impl Default for EffectTiming {
    fn default() -> Self {
        Self { delay: 0.0, end_delay: 0.0, iteration_start: 0.0, iterations: 1.0, duration: None, fill: FillMode::Auto, direction: PlaybackDirection::Normal, easing: "linear".to_owned() }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Phase {
    Before,
    Active,
    After,
}

/// 某一时刻的计算结果；效果不生效时两个字段都是 `None`。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Progress {
    /// 经过方向与缓动处理后的进度。
    pub(crate) progress: Option<f64>,
    /// 当前是第几次迭代，从 0 起。
    pub(crate) iteration: Option<f64>,
}

impl EffectTiming {
    pub(crate) fn active_duration(&self) -> f64 {
        let duration = self.duration.unwrap_or(0.0);
        if duration == 0.0 || self.iterations == 0.0 { 0.0 } else { duration * self.iterations }
    }

    pub(crate) fn end_time(&self) -> f64 {
        (self.delay + self.active_duration() + self.end_delay).max(0.0)
    }

    /// `local_time` 时刻的进度；`rate` 是动画的播放速率，只影响边界归属。
    pub(crate) fn progress(&self, local_time: Option<f64>, rate: f64) -> Progress {
        let Some(local) = local_time else { return Progress::default() };
        let (active_duration, end) = (self.active_duration(), self.end_time());
        let before = self.delay.min(end).max(0.0);
        let after = (self.delay + active_duration).min(end).max(0.0);
        let phase = if local < before || (rate < 0.0 && local == before) {
            Phase::Before
        } else if local > after || (rate >= 0.0 && local == after) {
            Phase::After
        } else {
            Phase::Active
        };
        let active_time = match phase {
            Phase::Before if matches!(self.fill, FillMode::Backwards | FillMode::Both) => (local - self.delay).max(0.0),
            Phase::Active => local - self.delay,
            Phase::After if matches!(self.fill, FillMode::Forwards | FillMode::Both) => (local - self.delay).clamp(0.0, active_duration),
            _ => return Progress::default(),
        };
        let duration = self.duration.unwrap_or(0.0);
        let played = if duration == 0.0 {
            if phase == Phase::Before { 0.0 } else { self.iterations }
        } else {
            active_time / duration
        };
        let overall = played + self.iteration_start;
        let mut simple = if overall.is_infinite() { self.iteration_start % 1.0 } else { overall % 1.0 };
        if simple == 0.0 && phase != Phase::Before && active_time == active_duration && self.iterations != 0.0 {
            simple = 1.0;
        }
        let iteration = if phase == Phase::After && self.iterations.is_infinite() {
            f64::INFINITY
        } else if simple == 1.0 {
            overall.floor() - 1.0
        } else {
            overall.floor()
        };
        let odd = iteration.is_finite() && iteration % 2.0 != 0.0;
        let forwards = match self.direction {
            PlaybackDirection::Normal => true,
            PlaybackDirection::Reverse => false,
            PlaybackDirection::Alternate => !odd,
            PlaybackDirection::AlternateReverse => odd,
        };
        let directed = if forwards { simple } else { 1.0 - simple };
        let before_flag = (phase == Phase::Before && forwards) || (phase == Phase::After && !forwards);
        Progress { progress: Some(ease(&self.easing, directed, before_flag)), iteration: Some(iteration) }
    }
}

/// 计算规范化缓动函数在 `x` 处的输出；`before` 只影响阶梯函数在跳变点的取值。
///
/// shortcut: 参数里带 `calc()`、`var()` 等无法直接读成数字的写法按 linear 计算; 页面真的用到时再接入 CSS 数值求值。
pub(crate) fn ease(easing: &str, x: f64, before: bool) -> f64 {
    match easing {
        "linear" => return x,
        "ease" => return cubic_bezier(0.25, 0.1, 0.25, 1.0, x),
        "ease-in" => return cubic_bezier(0.42, 0.0, 1.0, 1.0, x),
        "ease-out" => return cubic_bezier(0.0, 0.0, 0.58, 1.0, x),
        "ease-in-out" => return cubic_bezier(0.42, 0.0, 0.58, 1.0, x),
        _ => {}
    }
    let Some((name, arguments)) = easing.strip_suffix(')').and_then(|text| text.split_once('(')) else { return x };
    let arguments = arguments.split(',').map(str::trim).collect::<Vec<_>>();
    match name {
        "cubic-bezier" => {
            let numbers = arguments.iter().filter_map(|argument| argument.parse().ok()).collect::<Vec<f64>>();
            if let [x1, y1, x2, y2] = numbers[..] { cubic_bezier(x1, y1, x2, y2, x) } else { x }
        }
        "steps" => arguments.first().and_then(|count| count.parse().ok()).map_or(x, |count| steps(count, arguments.get(1).copied().unwrap_or("end"), x, before)),
        "linear" => linear_points(&arguments).map_or(x, |points| piecewise(&points, x)),
        _ => x,
    }
}

fn cubic_bezier(x1: f64, y1: f64, x2: f64, y2: f64, x: f64) -> f64 {
    let curve = |a: f64, b: f64, t: f64| ((1.0 - 3.0 * b + 3.0 * a) * t + (3.0 * b - 6.0 * a)) * t * t + 3.0 * a * t;
    let slope = |a: f64, b: f64, t: f64| 3.0 * (1.0 - 3.0 * b + 3.0 * a) * t * t + 2.0 * (3.0 * b - 6.0 * a) * t + 3.0 * a;
    // 区间以外沿端点切线延伸。
    if x <= 0.0 {
        let gradient = if x1 > 0.0 { y1 / x1 } else if y1 == 0.0 && x2 > 0.0 { y2 / x2 } else { 0.0 };
        return gradient * x;
    }
    if x >= 1.0 {
        let gradient = if x2 < 1.0 { (y2 - 1.0) / (x2 - 1.0) } else if y2 == 1.0 && x1 < 1.0 { (y1 - 1.0) / (x1 - 1.0) } else { 0.0 };
        return 1.0 + gradient * (x - 1.0);
    }
    let mut t = x;
    for _ in 0..8 {
        let error = curve(x1, x2, t) - x;
        let gradient = slope(x1, x2, t);
        if error.abs() < 1e-12 { return curve(y1, y2, t); }
        if gradient.abs() < 1e-6 { break; }
        t -= error / gradient;
    }
    let (mut low, mut high) = (0.0, 1.0);
    if !(low..=high).contains(&t) || (curve(x1, x2, t) - x).abs() >= 1e-9 {
        t = x;
        while high - low > 1e-12 {
            if curve(x1, x2, t) < x { low = t } else { high = t }
            t = (low + high) / 2.0;
        }
    }
    curve(y1, y2, t)
}

fn steps(count: f64, position: &str, x: f64, before: bool) -> f64 {
    let mut step = (x * count).floor();
    if matches!(position, "start" | "jump-start" | "jump-both") { step += 1.0; }
    if before && (x * count) % 1.0 == 0.0 { step -= 1.0; }
    if x >= 0.0 { step = step.max(0.0); }
    let jumps = match position {
        "jump-both" => count + 1.0,
        "jump-none" => count - 1.0,
        _ => count,
    };
    if x <= 1.0 { step = step.min(jumps); }
    step / jumps
}

/// 解析 `linear()` 的控制点为（输入，输出）；缺少的输入位置按前后均分。
fn linear_points(arguments: &[&str]) -> Option<Vec<(f64, f64)>> {
    let mut points = Vec::<(Option<f64>, f64)>::new();
    for argument in arguments {
        let (mut output, mut inputs) = (None, Vec::new());
        for token in argument.split_whitespace() {
            match token.strip_suffix('%') {
                Some(percent) => inputs.push(percent.parse::<f64>().ok()? / 100.0),
                None => output = Some(token.parse::<f64>().ok()?),
            }
        }
        let output = output?;
        if inputs.is_empty() { points.push((None, output)); }
        points.extend(inputs.into_iter().map(|input| (Some(input), output)));
    }
    let last = points.len().checked_sub(1)?;
    points[0].0.get_or_insert(0.0);
    points[last].0.get_or_insert(1.0);
    let mut inputs = points.iter().map(|point| point.0).collect::<Vec<_>>();
    fill_evenly(&mut inputs);
    let mut largest = f64::NEG_INFINITY;
    Some(inputs.into_iter().zip(points).map(|(input, (_, output))| { largest = largest.max(input.unwrap_or(0.0)); (largest, output) }).collect())
}

fn piecewise(points: &[(f64, f64)], x: f64) -> f64 {
    if points.len() < 2 { return points.first().map_or(x, |point| point.1); }
    let index = points.iter().rposition(|point| point.0 <= x).unwrap_or(0).min(points.len() - 2);
    let ((x1, y1), (x2, y2)) = (points[index], points[index + 1]);
    if x2 == x1 { y2 } else { y1 + (y2 - y1) * (x - x1) / (x2 - x1) }
}

/// 两端已有值时，把中间的空缺按个数均分。
fn fill_evenly(values: &mut [Option<f64>]) {
    let mut start = 0;
    while start < values.len() {
        let Some(next) = values.iter().enumerate().skip(start + 1).find_map(|(index, value)| value.map(|value| (index, value))) else { return };
        if let Some(first) = values[start] {
            for index in start + 1..next.0 {
                values[index] = Some(first + (next.1 - first) * (index - start) as f64 / (next.0 - start) as f64);
            }
        }
        start = next.0;
    }
}

/// 一帧关键帧。
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Keyframe {
    /// 页面写的偏移；没写为 `None`。
    pub(crate) offset: Option<f64>,
    pub(crate) computed_offset: f64,
    pub(crate) easing: String,
    pub(crate) composite: &'static str,
    pub(crate) values: Vec<KeyframeValue>,
}

/// 关键帧里的一个属性值。
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct KeyframeValue {
    /// 脚本里的名字，如 `backgroundImage`。
    pub(crate) name: String,
    /// CSS 属性名，如 `background-image`。
    pub(crate) property: String,
    pub(crate) value: String,
}

/// 按规范补齐没有写偏移的帧：末帧为 1，多于一帧时首帧为 0，其余在前后之间均分。
pub(crate) fn compute_offsets(frames: &mut [Keyframe]) {
    let mut offsets = frames.iter().map(|frame| frame.offset).collect::<Vec<_>>();
    if let [first, .., _] = offsets.as_mut_slice() { first.get_or_insert(0.0); }
    if let Some(last) = offsets.last_mut() { last.get_or_insert(1.0); }
    fill_evenly(&mut offsets);
    for (frame, offset) in frames.iter_mut().zip(offsets) { frame.computed_offset = offset.unwrap_or(0.0); }
}

/// 取 `property` 在 `progress` 处的值；关键帧里没有该属性时返回 `None`。
///
/// `resolve` 把关键帧里的写法换算成计算值；传入 `None` 时求动画以外的原有值，用于补上首尾缺少的帧。
pub(crate) fn sample(frames: &[Keyframe], property: &str, progress: f64, resolve: impl Fn(Option<&str>) -> String) -> Option<String> {
    let mut points = frames.iter().filter_map(|frame| frame.values.iter().rfind(|value| value.property == property).map(|value| (frame.computed_offset, Some(value.value.as_str()), frame.easing.as_str()))).collect::<Vec<_>>();
    let (first, last) = (points.first()?.0, points.last()?.0);
    if first > 0.0 { points.insert(0, (0.0, None, "linear")); }
    if last < 1.0 { points.push((1.0, None, "linear")); }
    let index = points.iter().rposition(|point| point.0 <= progress).unwrap_or(0).min(points.len().saturating_sub(2));
    let (start, from, easing) = points[index];
    let Some(&(end, to, _)) = points.get(index + 1) else { return Some(resolve(from)) };
    let distance = if end == start { 1.0 } else { ease(easing, (progress - start) / (end - start), false) };
    if distance == 0.0 { return Some(resolve(from)); }
    if distance == 1.0 { return Some(resolve(to)); }
    let (from, to) = (resolve(from), resolve(to));
    Some(interpolate(&from, &to, distance).unwrap_or(if distance < 0.5 { from } else { to }))
}

/// 除数字外文字相同的两个值逐个数字插值；写法不同返回 `None`，由调用方在中点切换。
///
/// shortcut: 不换算单位，也不把颜色名换成 rgb; 页面依赖这类中间值时再接入样式引擎的插值。
fn interpolate(from: &str, to: &str, distance: f64) -> Option<String> {
    let (from, to) = (split_numbers(from), split_numbers(to));
    let color = from.first().is_some_and(|part| part.0.starts_with("rgb"));
    if from.len() != to.len() { return None; }
    let mut output = String::new();
    let mut numbers = 0;
    for ((text, start), (other, end)) in from.iter().zip(&to) {
        if text != other { return None; }
        output.push_str(text);
        match (start, end) {
            (Some(start), Some(end)) => {
                let value = start + (end - start) * distance;
                numbers += 1;
                let value = if color && numbers <= 3 { value.round() } else { (value * 1e6).round() / 1e6 };
                output.push_str(&value.to_string());
            }
            (None, None) => {}
            _ => return None,
        }
    }
    (numbers > 0).then_some(output)
}

/// 拆成“文字 + 其后的数字”；末段没有数字。标识符与十六进制颜色里的数字不算。
fn split_numbers(text: &str) -> Vec<(String, Option<f64>)> {
    let bytes = text.as_bytes();
    let (mut parts, mut start, mut index) = (Vec::new(), 0, 0);
    while index < bytes.len() {
        let previous = index.checked_sub(1).map(|index| bytes[index]);
        let boundary = previous.is_none_or(|byte| !(byte.is_ascii_alphanumeric() || matches!(byte, b'#' | b'_' | b'-' | b'.' | b'%') || byte >= 0x80));
        if boundary && (bytes[index].is_ascii_digit() || matches!(bytes[index], b'-' | b'+' | b'.')) {
            let mut end = index + 1;
            while end < bytes.len() && (bytes[end].is_ascii_digit() || bytes[end] == b'.') { end += 1; }
            if let Ok(number) = text[index..end].parse::<f64>() {
                parts.push((text[start..index].to_owned(), Some(number)));
                (start, index) = (end, end);
                continue;
            }
        }
        index += 1;
    }
    parts.push((text[start..].to_owned(), None));
    parts
}

/// 动画的时间状态；对应规范中的 start time、hold time 与 playback rate。
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Playback {
    pub(crate) start_time: Option<f64>,
    pub(crate) hold_time: Option<f64>,
    pub(crate) rate: f64,
}

impl Default for Playback {
    fn default() -> Self {
        Self { start_time: None, hold_time: None, rate: 1.0 }
    }
}

impl Playback {
    /// 时间线走到 `now` 时的当前时间；`now` 为 `None` 表示时间线不活动。
    pub(crate) fn current_time(&self, now: Option<f64>) -> Option<f64> {
        self.hold_time.or_else(|| self.running_time(now))
    }

    /// 不考虑 hold time 时的当前时间。
    pub(crate) fn running_time(&self, now: Option<f64>) -> Option<f64> {
        Some((now? - self.start_time?) * self.rate)
    }
}

/// 一个脚本动画对其目标元素样式的影响；读取计算样式时按当时的时间求值。
#[derive(Clone, Debug)]
pub(crate) struct AnimatedStyle {
    /// 所属动画的编号，越大越后创建，优先级越高。
    pub(crate) animation: u64,
    pub(crate) playback: Playback,
    pub(crate) timing: EffectTiming,
    pub(crate) keyframes: Rc<Vec<Keyframe>>,
    /// 时间线零点对应的墙上时间，单位毫秒。
    pub(crate) origin: f64,
}

impl AnimatedStyle {
    /// `wall_time` 时刻 `property` 的值；动画不生效或不含该属性时返回 `None`。
    pub(crate) fn value(&self, property: &str, wall_time: f64, resolve: impl Fn(Option<&str>) -> String) -> Option<String> {
        let local = self.playback.current_time(Some(wall_time - self.origin));
        let progress = self.timing.progress(local, self.playback.rate).progress?;
        sample(&self.keyframes, property, progress, resolve)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(left: Option<f64>, right: f64) -> bool {
        left.is_some_and(|left| (left - right).abs() < 1e-6)
    }

    /// 期望值取自 Chrome 156 的 `getComputedTiming()`。
    #[test]
    fn progress_matches_chrome() {
        let timing = EffectTiming { delay: 10.0, end_delay: 20.0, iterations: 2.5, iteration_start: 0.25, duration: Some(1000.0), fill: FillMode::Both, direction: PlaybackDirection::Alternate, easing: "ease-in".to_owned() };
        assert_eq!((timing.active_duration(), timing.end_time()), (2500.0, 2530.0));
        assert!(close(timing.progress(Some(0.0), 1.0).progress, 0.0934646510311063));
        let timing = EffectTiming { end_delay: 100.0, iterations: 3.0, duration: Some(1000.0), fill: FillMode::Both, direction: PlaybackDirection::AlternateReverse, ..Default::default() };
        for (time, progress, iteration) in [(-5.0, 1.0, 0.0), (500.0, 0.5, 0.0), (1000.0, 0.0, 1.0), (2999.0, 0.001, 2.0), (3000.0, 0.0, 2.0), (4000.0, 0.0, 2.0)] {
            let result = timing.progress(Some(time), 1.0);
            assert!(close(result.progress, progress), "{time}: {result:?}");
            assert_eq!(result.iteration, Some(iteration), "{time}");
        }
        assert_eq!(EffectTiming::default().progress(Some(0.0), 1.0), Progress::default());
    }

    #[test]
    fn easing_matches_chrome() {
        for (easing, expected) in [("ease", 0.513315160977011), ("steps(1, start)", 1.0), ("steps(1)", 0.0), ("steps(2, start)", 0.5), ("steps(2)", 0.0), ("cubic-bezier(0.1, 0.2, 0.3, 0.4)", 0.3747806849106916), ("linear(0 0%, 1 100%)", 0.3), ("linear(0 10%, 0.5 55%, 1 100%)", 0.2222222222222222)] {
            assert!(close(Some(ease(easing, 0.3, false)), expected), "{easing}: {}", ease(easing, 0.3, false));
        }
    }

    #[test]
    fn keyframes_interpolate_matching_values() {
        let frame = |offset, value: &str| Keyframe { offset, computed_offset: 0.0, easing: "linear".to_owned(), composite: "auto", values: vec![KeyframeValue { name: "x".to_owned(), property: "x".to_owned(), value: value.to_owned() }] };
        let text = |value: Option<&str>| value.unwrap_or("1px").to_owned();
        let sampled = |from: &str, to: &str, progress| {
            let mut frames = [frame(None, from), frame(None, to)];
            compute_offsets(&mut frames);
            sample(&frames, "x", progress, text)
        };
        assert_eq!(sampled("0", "1", 0.3).as_deref(), Some("0.3"));
        assert_eq!(sampled("10px", "20px", 0.25).as_deref(), Some("12.5px"));
        assert_eq!(sampled("rgb(255, 0, 0)", "rgb(0, 0, 255)", 0.25).as_deref(), Some("rgb(191, 0, 64)"));
        assert_eq!(sampled("block", "none", 0.4).as_deref(), Some("block"));
        assert_eq!(sampled("block", "none", 0.5).as_deref(), Some("none"));
        let mut single = [frame(None, "5px")];
        compute_offsets(&mut single);
        assert_eq!(sample(&single, "x", 0.0, text).as_deref(), Some("1px"));
        assert_eq!(sample(&single, "x", 0.5, text).as_deref(), Some("3px"));
        assert_eq!(sample(&single, "y", 0.5, text), None);
    }
}
