/**
 * 鼠标录制分析与基线对比（S362，方案见 PLAN/S-mouse-trajectory-calibration.md 第 4 节）。
 *
 * 用法（仓库根）：
 *   node scripts/mouse-calibration/analyze.mjs --validate doc/evidence/mouse-calibration/rec-*.json
 *   node scripts/mouse-calibration/analyze.mjs [--out <目录>] [--no-baseline] doc/evidence/mouse-calibration/rec-*.json
 * 输出（缺省 doc/evidence/mouse-calibration/report-<时间>/，被 git 忽略）：metrics.json（逐试次）、summary.json（统计）、report.md（中文表格）。
 * 基线对比用 scripts/ghost-cursor.mjs 的 generatePath，以相同起点/点击点、seed=试次 id 生成，不需要编译 Moli。
 * 纯 Node ≥18，无依赖；只读输入文件，只写输出目录。
 */
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { generatePath } from '../ghost-cursor.mjs';

const ONSET_SPEED = 0.05, ONSET_HOLD = 20, SMOOTH = 15, LOWPASS = 100, PROFILE_POINTS = 21;
/** 距离分档（px）：连续随机距离按对数最近的档位统计；fit 概率表、build-library 覆盖表共用。 */
export const DISTANCE_BINS = [60, 120, 240, 400, 650, 1000];
/** “找目标”判定：起步 SEARCH_PROBE_MS 后的位移方向偏离目标方向超过 SEARCH_ANGLE 度，或过冲超过移动距离本身。 */
const SEARCH_ANGLE = 60, SEARCH_PROBE_MS = 80;
/** 自由操作中途停顿：瞄准移动起步到到达之间速度低于 PAUSE_SPEED 持续至少 MID_PAUSE_MS（且期间没有滚轮）。 */
const PAUSE_SPEED = 0.02, MID_PAUSE_MS = 100;
/**
 * 自由操作瞄准段拆分（S368a）：从按下往回找“离点击点距离”的峰值（新峰需高出 1px，平台取最晚点），峰值达到全程最大距离一半后、
 * 距离回落超过 AIM_TURN_PX 即越过折返点；峰值处即瞄准移动起点。有滚轮时起点不早于末个滚轮 + SCROLL_SETTLE_MS（浏览器平滑滚动余量，
 * 期间目标仍在移动）。起点速度须低于 AIM_START_SPEED（从静止或折返开始），离点击点至少 AIM_MIN_PX。
 * 起点处离点击点的距离比任务开始时远 PRE_MOVE_PX 以上记为“前置动作”（点完后先挪开鼠标、边挪边找目标），幅度取起点前离起点的最大位移。
 */
const AIM_TURN_PX = 15, SCROLL_SETTLE_MS = 200, AIM_START_SPEED = 0.3, AIM_MIN_PX = 20, PRE_MOVE_PX = 20;

/**
 * 目标沿移动方向的宽度（Fitts 的 W）：过矩形中心、方向为 (ux,uy) 的直线落在矩形内的长度，夹到 [4, 长边]。
 * 宽条目（侧栏 225px 宽）横向进入时取宽度、纵向进入时取高度；只取短边会把横向移动的难度算高。
 */
function widthAlong(rect, ux, uy) {
  const along = Math.min(Math.abs(ux) > 1e-9 ? rect.w / Math.abs(ux) : Infinity, Math.abs(uy) > 1e-9 ? rect.h / Math.abs(uy) : Infinity);
  return Math.max(4, Math.min(along, Math.max(rect.w, rect.h)));
}

/** 返回距离所属档位（对数距离最近的 DISTANCE_BINS 项）。 */
export function distanceBin(distance) { return DISTANCE_BINS.reduce((best, bin) => (Math.abs(Math.log(distance / bin)) < Math.abs(Math.log(distance / best)) ? bin : best), DISTANCE_BINS[0]); }

/** 能参与统计、拟合与建库的点击行：分析成功、录制有效、不是“找目标”（先往错方向动再找回来）。 */
export function usable(row) { return row.kind === 'click' && row.ok && row.valid && !row.search; }

/**
 * 校验录制文件结构（schemaVersion 1）。
 * @param {any} data 解析后的 JSON
 * @returns {string[]} 错误列表，空数组表示通过；不抛错，便于一次列出全部问题。
 */
export function validate(data) {
  const errors = [], num = value => typeof value === 'number' && Number.isFinite(value);
  if (!data || data.schemaVersion !== 1) errors.push('schemaVersion 必须为 1');
  if (!data?.session || typeof data.session !== 'object') errors.push('缺少 session');
  if (!Array.isArray(data?.trials)) return [...errors, 'trials 必须是数组'];
  data.trials.forEach((trial, index) => {
    const at = `trials[${index}]`;
    if (!num(trial?.id) || typeof trial.valid !== 'boolean') errors.push(`${at}: id/valid 缺失`);
    if (trial?.kind === 'wheel') {
      if (!num(trial?.wheel?.startTop) || !num(trial?.wheel?.shownAt)) errors.push(`${at}: wheel 试次缺少 startTop/shownAt`);
    } else if (trial?.kind === 'free') {
      if (!Array.isArray(trial.tasks)) errors.push(`${at}: free 试次缺少 tasks`);
    } else {
      if (!num(trial?.start?.x) || !num(trial?.start?.y)) errors.push(`${at}: start 坐标缺失`);
      if (!num(trial?.target?.x) || !num(trial?.target?.y) || !num(trial?.target?.w)) errors.push(`${at}: target 坐标或宽度缺失`);
    }
    if (!Array.isArray(trial?.events)) { errors.push(`${at}: events 必须是数组`); return; }
    const bad = trial.events.findIndex(event => typeof event?.type !== 'string' || !num(event.t));
    if (bad >= 0) errors.push(`${at}.events[${bad}]: 缺少 type 或 t`);
  });
  return errors;
}

/** 数组统计：n、均值、中位数、四分位；空数组返回 {n:0}。 */
export function stats(values) {
  const list = values.filter(Number.isFinite).sort((a, b) => a - b);
  if (!list.length) return { n: 0 };
  const q = p => { const i = (list.length - 1) * p, lo = Math.floor(i); return list[lo] + (list[Math.min(lo + 1, list.length - 1)] - list[lo]) * (i - lo); };
  return { n: list.length, mean: list.reduce((a, b) => a + b, 0) / list.length, median: q(0.5), q1: q(0.25), q3: q(0.75) };
}

/** 一元最小二乘 y = a + b·x；返回 {a, b, r2, n}，样本不足 3 个时返回 null。 */
export function regress(xs, ys) {
  const pairs = xs.map((x, i) => [x, ys[i]]).filter(([x, y]) => Number.isFinite(x) && Number.isFinite(y));
  const n = pairs.length;
  if (n < 3) return null;
  const mx = pairs.reduce((s, [x]) => s + x, 0) / n, my = pairs.reduce((s, [, y]) => s + y, 0) / n;
  const sxx = pairs.reduce((s, [x]) => s + (x - mx) ** 2, 0), sxy = pairs.reduce((s, [x, y]) => s + (x - mx) * (y - my), 0);
  if (sxx === 0) return null;
  const b = sxy / sxx, a = my - b * mx;
  const ssr = pairs.reduce((s, [x, y]) => s + (y - a - b * x) ** 2, 0), sst = pairs.reduce((s, [, y]) => s + (y - my) ** 2, 0);
  return { a, b, r2: sst === 0 ? 1 : 1 - ssr / sst, n };
}

/** 两样本 KS 统计量（经验分布函数最大差）；任一样本为空返回 null。 */
export function ks(left, right) {
  const a = left.filter(Number.isFinite).sort((x, y) => x - y), b = right.filter(Number.isFinite).sort((x, y) => x - y);
  if (!a.length || !b.length) return null;
  let i = 0, j = 0, d = 0;
  while (i < a.length && j < b.length) {
    const v = Math.min(a[i], b[j]);
    while (i < a.length && a[i] <= v) i++;
    while (j < b.length && b[j] <= v) j++;
    d = Math.max(d, Math.abs(i / a.length - j / b.length));
  }
  return d;
}

/** 居中移动平均；window 为奇数点数，边缘按可用点平均。 */
function smooth(values, window) {
  const half = window >> 1, out = new Array(values.length);
  let sum = 0, lo = 0, hi = -1;
  // 滑动窗口累加，O(n)。
  for (let i = 0; i < values.length; i++) {
    const want = Math.min(values.length - 1, i + half);
    while (hi < want) sum += values[++hi];
    while (lo < i - half) sum -= values[lo++];
    out[i] = sum / (hi - lo + 1);
  }
  return out;
}

/**
 * 取试次的原始采样：目标出现前最后一个位置 + 目标阶段内所有合并采样（为空时用派发事件本身）+ 按下点。
 * @returns {{t0:number, down:object, up:object|null, raw:number[][], dispatched:object[]}|null} 未完成（无目标出现或无按下）返回 null。
 */
function extract(trial) {
  const t0 = trial.target?.shownAt;
  if (!Number.isFinite(t0)) return null;
  // 优先按录制页记下的 eventIndex 切分目标阶段；没有该字段时退回按时间（起点点击与 shownAt 同时间戳时可能误判）。
  const split = Number.isInteger(trial.target.eventIndex) ? trial.target.eventIndex : trial.events.findIndex(event => event.t >= t0 && event.type !== 'pointerdown' && event.type !== 'pointerup' && event.type !== 'click');
  const head = split < 0 ? trial.events : trial.events.slice(0, split), tail = split < 0 ? [] : trial.events.slice(split);
  const downIndex = tail.findIndex(event => event.type === 'pointerdown');
  if (downIndex < 0) return null;
  const down = tail[downIndex];
  const up = tail.slice(downIndex).find(event => event.type === 'pointerup') ?? null;
  let before = null;
  for (const event of head) if (Number.isFinite(event.x)) before = [event.t, event.x, event.y];
  const raw = [], dispatched = [];
  for (const event of tail.slice(0, downIndex)) {
    if (event.type !== 'pointermove') continue;
    dispatched.push(event);
    const samples = Array.isArray(event.coalesced) && event.coalesced.length ? event.coalesced : [[event.t, event.x, event.y]];
    for (const sample of samples) if (sample[0] >= t0 && sample[0] <= down.t) raw.push(sample);
  }
  raw.sort((a, b) => a[0] - b[0]);
  const start = before ? [t0, before[1], before[2]] : [t0, trial.start.x, trial.start.y];
  const merged = [start];
  for (const sample of raw) if (sample[0] > merged.at(-1)[0]) merged.push(sample);
  if (down.t > merged.at(-1)[0]) merged.push([down.t, down.x, down.y]);
  return { t0, down, up, raw: merged, dispatched };
}

/** 把采样线性插值到 1ms 网格（[t0, tEnd]），返回 {x[], y[]}，下标即相对 t0 的毫秒。 */
function resample(raw, t0, tEnd) {
  const n = Math.max(2, Math.floor(tEnd - t0) + 1), x = new Array(n), y = new Array(n);
  let k = 0;
  for (let i = 0; i < n; i++) {
    const t = t0 + i;
    while (k < raw.length - 2 && raw[k + 1][0] <= t) k++;
    const [ta, xa, ya] = raw[k], [tb, xb, yb] = raw[Math.min(k + 1, raw.length - 1)];
    const f = tb > ta ? Math.min(1, Math.max(0, (t - ta) / (tb - ta))) : 0;
    x[i] = xa + (xb - xa) * f; y[i] = ya + (yb - ya) * f;
  }
  return { x, y };
}

/** 在 2–30Hz（步长 0.5Hz）上做朴素 DFT，返回功率最大的频率；样本 1ms 一个。 */
function dominantFrequency(signal) {
  let best = null, bestPower = -1;
  for (let f = 2; f <= 30; f += 0.5) {
    let re = 0, im = 0;
    for (let i = 0; i < signal.length; i++) { const w = 2 * Math.PI * f * i / 1000; re += signal[i] * Math.cos(w); im -= signal[i] * Math.sin(w); }
    const power = re * re + im * im;
    if (power > bestPower) { bestPower = power; best = f; }
  }
  return best;
}

/**
 * 计算单个试次的全部指标（定义见方案 4.2/4.3）。
 * @param {object} trial 录制试次（或同结构的合成试次）
 * @returns {object} `{id, ok, reason?, ...指标}`；未完成或检测不到运动时 ok=false 并给出 reason，不抛错。
 */
export function analyzeTrial(trial) {
  if (trial.kind === 'wheel') return analyzeWheel(trial);
  const base = { id: trial.id, kind: 'click', round: trial.round ?? null, valid: trial.valid, nominal: trial.nominal ?? null, w: trial.target?.w };
  const data = extract(trial);
  if (!data) return { ...base, ok: false, reason: 'incomplete' };
  const { t0, down, up, raw, dispatched } = data;
  const { x, y } = resample(raw, t0, down.t);
  const sx = smooth(x, SMOOTH), sy = smooth(y, SMOOTH), n = x.length;
  const v = new Array(n).fill(0);
  for (let i = 1; i < n - 1; i++) v[i] = Math.hypot(sx[i + 1] - sx[i - 1], sy[i + 1] - sy[i - 1]) / 2;
  let onset = -1;
  for (let i = 0, run = 0; i < n; i++) { run = v[i] > ONSET_SPEED ? run + 1 : 0; if (run >= ONSET_HOLD) { onset = i - ONSET_HOLD + 1; break; } }
  let arrival = -1;
  for (let i = n - 2; i > 0; i--) if (v[i] > ONSET_SPEED) { arrival = i; break; }
  if (onset < 0 || arrival <= onset) return { ...base, ok: false, reason: 'no-movement' };
  const ox = x[onset], oy = y[onset], dx = down.x - ox, dy = down.y - oy, distance = Math.hypot(dx, dy);
  if (distance < 5) return { ...base, ok: false, reason: 'too-short' };
  const ux = dx / distance, uy = dy / distance;
  const angle = (Math.atan2(uy, ux) * 180 / Math.PI + 360) % 360;
  const mt = arrival - onset;
  let peak = 0, peakAt = onset;
  for (let i = onset; i <= arrival; i++) if (v[i] > peak) { peak = v[i]; peakAt = i; }
  const profile = Array.from({ length: PROFILE_POINTS }, (_, k) => v[Math.round(onset + mt * k / (PROFILE_POINTS - 1))] / peak);
  // 主运动结束点：主峰之后速度降到峰值30%以下的第一个局部极小；没有则取到达点。用于拟合 primaryReach 与修正时长。
  let primaryEnd = arrival;
  for (let i = peakAt + 1; i < arrival; i++) if (v[i] < 0.3 * peak && v[i] <= v[i + 1]) { primaryEnd = i; break; }
  // 子运动：主峰之后先降到峰值30%以下，再比谷底回升超过峰值10%记一次。
  let submovements = 0, low = null;
  for (let i = peakAt; i <= arrival; i++) {
    if (low === null) { if (v[i] < 0.3 * peak) low = v[i]; continue; }
    low = Math.min(low, v[i]);
    if (v[i] > low + 0.1 * peak) { submovements++; low = null; while (i < arrival && v[i + 1] >= v[i]) i++; }
  }
  // 沿运动轴投影与有符号侧偏（左正：屏幕坐标 y 向下时，沿运动方向看的左侧）。
  let maxProj = -Infinity, maxDev = 0;
  for (let i = onset; i < n; i++) {
    const px = x[i] - ox, py = y[i] - oy, proj = px * ux + py * uy, dev = px * uy - py * ux;
    if (proj > maxProj) maxProj = proj;
    if (Math.abs(dev) > Math.abs(maxDev)) maxDev = dev;
  }
  const overshootPx = Math.max(0, maxProj - distance);
  // 找目标：起步 80ms 后的位移方向（未平滑插值点）与目标方向的夹角。
  const probe = Math.min(arrival, onset + SEARCH_PROBE_MS), qx = x[probe] - ox, qy = y[probe] - oy, probeLength = Math.hypot(qx, qy);
  const initialAngle = probeLength > 0 ? Math.acos(Math.max(-1, Math.min(1, (qx * ux + qy * uy) / probeLength))) * 180 / Math.PI : 0;
  const search = initialAngle > SEARCH_ANGLE || overshootPx > distance;
  // 静止微动：到达后到按下之间位置相对均值的 RMS。路径高频残差含弯曲与修正动作，不能当手抖；鼠标静止时的真实微动以此为准。
  let holdRms = null;
  if (n - arrival >= 30) {
    let sx2 = 0, sy2 = 0; for (let i = arrival; i < n; i++) { sx2 += x[i]; sy2 += y[i]; }
    const mx = sx2 / (n - arrival), my = sy2 / (n - arrival);
    let sum = 0; for (let i = arrival; i < n; i++) sum += (x[i] - mx) ** 2 + (y[i] - my) ** 2;
    holdRms = Math.sqrt(sum / (n - arrival));
  }
  const primaryReach = ((x[primaryEnd] - ox) * ux + (y[primaryEnd] - oy) * uy) / distance;
  // 主运动段（起步→主运动结束）的时长与速度曲线：profile 的 fitts/velocityShape 只描述主运动，修正子运动时长另由 submovement.durationMs 叠加，
  // 拟合必须用主运动口径，否则修正时间会被算两次（S370 判别评估发现合成时长约为真实两倍）。
  const primaryMt = Math.max(1, primaryEnd - onset);
  const primaryProfile = Array.from({ length: PROFILE_POINTS }, (_, k) => v[Math.round(onset + primaryMt * k / (PROFILE_POINTS - 1))] / peak);
  const lx = smooth(x, LOWPASS), ly = smooth(y, LOWPASS), perp = [];
  for (let i = onset; i <= arrival; i++) perp.push((x[i] - lx[i]) * uy - (y[i] - ly[i]) * ux);
  const tremorRms = Math.sqrt(perp.reduce((s, value) => s + value * value, 0) / perp.length);
  const intervals = dispatched.slice(1).map((event, i) => event.t - dispatched[i].t);
  const coalescedCounts = dispatched.map(event => Array.isArray(event.coalesced) ? event.coalesced.length : 0);
  const rawTimes = dispatched.flatMap(event => (event.coalesced ?? []).map(sample => sample[0])).sort((a, b) => a - b);
  const rawIntervals = rawTimes.slice(1).map((t, i) => t - rawTimes[i]).filter(dt => dt > 0);
  const fractions = dispatched.map(event => Math.round(((event.x % 1) + 1) % 1 * 1000) / 1000);
  let drift = null;
  if (up) { drift = 0; const from = trial.events.indexOf(down), to = trial.events.indexOf(up); for (const event of trial.events.slice(from, to)) if (event.type === 'pointermove') drift = Math.max(drift, Math.hypot(event.x - down.x, event.y - down.y)); }
  const w = trial.target.w;
  return {
    ...base, ok: true, distance, angle, angleBin: Math.round(angle / 45) % 8,
    id_fitts: Math.log2(distance / w + 1), reaction: onset, mt, peakSpeed: peak, peakRatio: (peakAt - onset) / mt, profile,
    submovements, overshoot: overshootPx > 2, overshootPx, overshootRatio: overshootPx / distance, deviationRatio: maxDev / distance, initialAngle, search, holdRms,
    primaryReach, primaryMt, primaryProfile, correctionMs: submovements > 0 ? (arrival - primaryEnd) / submovements : null,
    onsetAt: t0 + onset, arrivalAt: t0 + arrival, downAt: down.t, origin: { x: ox, y: oy }, click: { x: down.x, y: down.y },
    tremorRms, tremorHz: mt > 400 ? dominantFrequency(perp) : null,
    dispatchInterval: stats(intervals).median ?? null, coalescedMedian: stats(coalescedCounts).median ?? null,
    rawInterval: stats(rawIntervals).median ?? null, fractionSet: [...new Set(fractions)].slice(0, 8),
    dwell: down.t - (t0 + arrival), press: up ? up.t - down.t : null, pressDrift: drift,
    landing: { x: (down.x - trial.target.x) / w, y: (down.y - trial.target.y) / w },
  };
}

/** 滚轮连续段的分隔阈值：相邻 wheel 间隔超过它算新的一段（一次“搓动”）。 */
const WHEEL_BURST_GAP = 250;

/**
 * 分析一个滚轮试次：每格滚动量、段内间隔、每段格数、段间停顿、是否反向回滚、反应时间、最后一格到点击的时间。
 * @param {object} trial kind='wheel' 的录制试次
 * @returns {object} `{id, kind:'wheel', ok, ...}`；没有 wheel 事件或未完成时 ok=false。
 */
export function analyzeWheel(trial) {
  const base = { id: trial.id, kind: 'wheel', valid: trial.valid };
  const wheels = trial.events.filter(event => event.type === 'wheel' && event.t >= trial.wheel.shownAt);
  const down = trial.events.find(event => event.type === 'pointerdown' && event.t >= trial.wheel.shownAt);
  if (!wheels.length || !down) return { ...base, ok: false, reason: wheels.length ? 'incomplete' : 'no-wheel' };
  const intervals = [], bursts = [], pauses = [];
  let burst = 1, reversed = false;
  for (let i = 1; i < wheels.length; i++) {
    const gap = wheels[i].t - wheels[i - 1].t;
    if (Math.sign(wheels[i].dy) !== Math.sign(wheels[i - 1].dy) && wheels[i].dy !== 0 && wheels[i - 1].dy !== 0) reversed = true;
    if (gap > WHEEL_BURST_GAP) { bursts.push(burst); pauses.push(gap); burst = 1; } else { intervals.push(gap); burst++; }
  }
  bursts.push(burst);
  const notches = wheels.map(event => Math.abs(event.dy)).filter(value => value > 0);
  return {
    ...base, ok: true, events: wheels.length, deltaMode: wheels[0].mode ?? 0, notch: stats(notches).median ?? null,
    intervals, bursts, pauses, reversed, reaction: wheels[0].t - trial.wheel.shownAt, toClick: down.t - wheels.at(-1).t,
    scrolled: Number.isFinite(trial.wheel.endTop) ? Math.abs(trial.wheel.endTop - trial.wheel.startTop) : null,
  };
}

/** 对数正态参数：返回 {mu, sigma}（毫秒/次数取自然对数后的均值与标准差）；样本少于 2 个返回 null。 */
export function lognormalFit(values) {
  const logs = values.filter(value => Number.isFinite(value) && value > 0).map(Math.log);
  if (logs.length < 2) return null;
  const mu = logs.reduce((a, b) => a + b, 0) / logs.length;
  return { mu, sigma: Math.sqrt(logs.reduce((a, b) => a + (b - mu) ** 2, 0) / (logs.length - 1)), n: logs.length };
}

/**
 * 分析一段自由操作（kind='free'）：逐步计算思考停顿、静止漂移、前置动作、滚轮与移动的衔接、瞄准移动中途停顿。
 * 每步拆成“前置动作（挪开鼠标、移到滚动区、滚动）+ 最后的瞄准移动”，瞄准移动另外构造成点击试次分析，作为真实网页中的移动样本参与拟合与建库。
 * @param {object} trial 录制试次
 * @returns {object[]} 每一步一行 kind='free-task'（aim 为瞄准段拒绝原因或 null）；可分析的瞄准移动另出一行 kind='click'、source='free'
 *   （构造的试次放在不可枚举的 _trial）。
 */
export function analyzeFree(trial) {
  const rows = [];
  const position = event => Number.isFinite(event.x) && ['pointermove', 'pointerrawupdate', 'pointerdown', 'pointerup', 'mousemove'].includes(event.type);
  for (const task of trial.tasks ?? []) {
    const base = { id: trial.id * 1000 + task.index, kind: 'free-task', valid: trial.valid, group: task.group, misses: task.misses };
    if (!task.done || !Number.isFinite(task.shownAt) || !Number.isInteger(task.eventIndex)) continue;
    if ((trial.interruptions ?? []).some(item => item.t >= task.shownAt - 50 && item.t <= task.clickedAt)) { rows.push({ ...base, ok: false, reason: 'interrupted' }); continue; }
    const events = trial.events.slice(task.eventIndex);
    const downIndex = events.findIndex(event => event.type === 'pointerdown' && event.tid === task.id && Math.abs(event.t - task.clickedAt) < 1);
    if (downIndex < 0) { rows.push({ ...base, ok: false, reason: 'incomplete' }); continue; }
    const upIndex = events.findIndex((event, i) => i > downIndex && event.type === 'pointerup');
    const segment = events.slice(0, downIndex + 1), down = segment.at(-1), t0 = task.shownAt;
    let start = null;
    for (let i = task.eventIndex - 1; i >= 0 && !start; i--) if (position(trial.events[i])) start = { x: trial.events[i].x, y: trial.events[i].y };
    start ??= { x: down.x, y: down.y };
    const raw = [[t0, start.x, start.y]];
    for (const event of segment) {
      if (event.type !== 'pointermove') continue;
      const samples = Array.isArray(event.coalesced) && event.coalesced.length ? event.coalesced : [[event.t, event.x, event.y]];
      for (const sample of samples) if (sample[0] > raw.at(-1)[0] && sample[0] <= down.t) raw.push(sample);
    }
    if (down.t > raw.at(-1)[0]) raw.push([down.t, down.x, down.y]);
    const { x, y } = resample(raw, t0, down.t), sx = smooth(x, SMOOTH), sy = smooth(y, SMOOTH), n = x.length, v = new Array(n).fill(0);
    for (let i = 1; i < n - 1; i++) v[i] = Math.hypot(sx[i + 1] - sx[i - 1], sy[i + 1] - sy[i - 1]) / 2;
    const sustained = from => { for (let i = Math.max(0, from), run = 0; i < n; i++) { run = v[i] > ONSET_SPEED ? run + 1 : 0; if (run >= ONSET_HOLD) return i - ONSET_HOLD + 1; } return -1; };
    const onset = sustained(0);
    let arrival = -1; for (let i = n - 2; i > 0; i--) if (v[i] > ONSET_SPEED) { arrival = i; break; }
    const moved = onset >= 0 && arrival > onset;
    const wheels = segment.filter(event => event.type === 'wheel').map(event => event.t - t0);
    // 静止漂移只看起步前 50ms 之前：起步检测有滞后，最后一段慢速起步不能算成漂移。
    let idleDriftPx = 0;
    for (let i = 0; i < (moved ? Math.max(0, onset - 50) : n); i++) idleDriftPx = Math.max(idleDriftPx, Math.hypot(x[i] - x[0], y[i] - y[0]));
    // 瞄准段起点：见 AIM_* 常量说明。
    const dist = x.map((px, i) => Math.hypot(down.x - px, down.y - y[i])), maxDist = Math.max(...dist);
    let peak = -1, turn = 0;
    for (let i = n - 1; i >= 0; i--) {
      if (dist[i] > peak + 1) { peak = dist[i]; turn = i; } else if (peak >= maxDist / 2 && dist[i] < peak - AIM_TURN_PX) break;
    }
    const lastWheel = wheels.at(-1), aimStart = Number.isFinite(lastWheel) ? Math.max(turn, Math.ceil(lastWheel + SCROLL_SETTLE_MS)) : turn;
    const aim = !moved ? 'no-move' : aimStart >= n - 30 ? 'too-late' : v[aimStart] > AIM_START_SPEED ? 'start-moving' : dist[aimStart] < AIM_MIN_PX ? 'short' : null;
    const aimOnset = aim ? -1 : sustained(aimStart);
    // 前置动作：只对没有滚轮的步统计（滚动步的前置动作是移到滚动区与滚动本身，已由 scroll 参数描述）。
    let preMovePx = 0, preMoveAngle = null;
    if (moved && !aim && !wheels.length) {
      for (let i = 0; i <= aimStart; i++) { const d = Math.hypot(x[i] - x[0], y[i] - y[0]); if (d > preMovePx) { preMovePx = d; preMoveAngle = (Math.atan2(y[i] - y[0], x[i] - x[0]) * 180 / Math.PI + 360) % 360; } }
    }
    // 判定看“离点击点的距离是否增加”：起步带弯曲的正常移动离起点会有位移，但不会远离目标。
    const preMove = moved && !aim && !wheels.length && dist[aimStart] - dist[0] > PRE_MOVE_PX;
    // 挪开后的停顿：瞄准起步前连续低于起步阈值的时长（折返不停时为 0；含挪开动作末端的低速蠕动，固定略偏高）。
    let aimPauseMs = 0;
    if (preMove && aimOnset >= 0) for (let i = aimOnset - 1; i > onset && v[i] <= ONSET_SPEED; i--) aimPauseMs++;
    const midPauses = [];
    if (aimOnset >= 0) {
      for (let i = aimOnset, runStart = -1; i <= arrival; i++) {
        if (v[i] < PAUSE_SPEED) { if (runStart < 0) runStart = i; continue; }
        if (runStart >= 0 && i - runStart >= MID_PAUSE_MS && !wheels.some(w => w >= runStart && w <= i)) midPauses.push(i - runStart);
        runStart = -1;
      }
    }
    const resume = Number.isFinite(lastWheel) ? sustained(Math.ceil(lastWheel)) : -1;
    const row = {
      ...base, ok: true, moved, thinkMs: moved ? onset : down.t - t0, idleDriftPx, distance: Math.hypot(down.x - start.x, down.y - start.y),
      wheelCount: wheels.length, leadMs: wheels.length ? wheels[0] : null, settleMs: resume >= 0 ? resume - lastWheel : null,
      scrollBeforeMove: moved && wheels.some(w => w < onset), scrollDuringMove: moved && wheels.some(w => w >= onset && w <= arrival), midPauses,
      aim, preMove, preMovePx, preMoveAngle: preMove ? preMoveAngle : null, aimPauseMs: preMove && aimOnset >= 0 ? aimPauseMs : null,
    };
    rows.push(row);
    // 真实移动样本：瞄准段（起点之后没有滚轮）；目标取按下时的矩形（滚动后的位置），宽度取沿移动方向的宽度。
    if (aim || !task.rectAtClick || upIndex < 0) continue;
    const rect = task.rectAtClick, from = { x: x[aimStart], y: y[aimStart] }, reach = dist[aimStart];
    const aimAt = t0 + aimStart, pseudo = {
      id: 100000000 + trial.id * 1000 + task.index, kind: 'click', valid: trial.valid, nominal: null, start: from,
      target: { x: rect.x + rect.w / 2, y: rect.y + rect.h / 2, w: widthAlong(rect, (down.x - from.x) / reach, (down.y - from.y) / reach), shownAt: aimAt, eventIndex: 0 },
      // 只保留瞄准段内派发的 pointermove（派发间隔统计不混入前置动作）与本步的按下/抬起；点错的按下不进入。
      events: [...events.slice(0, downIndex).filter(event => event.type === 'pointermove' && event.t >= aimAt), ...events.slice(downIndex, upIndex + 1)],
    };
    const move = analyzeTrial(pseudo);
    move.source = 'free';
    Object.defineProperty(move, '_trial', { value: pseudo, enumerable: false });
    rows.push(move);
  }
  return rows;
}

/**
 * 汇总自由操作的“动作之间”参数（只统计 ok 且 valid 的步）。
 * @returns {object} thinkMs（无滚轮步的起步前停顿）、idle（静止漂移）、preMove（瞄准前先挪开：概率、幅度、绝对方向 8 档、挪开后到瞄准起步的停顿）、
 *   midPause（>200px 瞄准移动的中途停顿）、scroll（滚轮衔接）、aimRejected（瞄准段拒绝原因计数）、misses。
 */
export function summarizeFree(rows) {
  const tasks = rows.filter(row => row.kind === 'free-task'), ok = tasks.filter(row => row.ok && row.valid);
  const plain = ok.filter(row => row.moved && !row.wheelCount), long = plain.filter(row => row.distance > 200), scrolled = ok.filter(row => row.wheelCount);
  // 前置动作只在瞄准段成功拆出的无滚轮步上统计，概率分母同此。
  const aimed = plain.filter(row => !row.aim), pre = aimed.filter(row => row.preMove);
  const directionBins = Array(8).fill(0);
  for (const row of pre) directionBins[Math.round(row.preMoveAngle / 45) % 8]++;
  return {
    tasks: tasks.length, analyzed: ok.length, plain: plain.length, scrolled: scrolled.length,
    thinkMs: lognormalFit(plain.map(r => r.thinkMs)), thinkStats: stats(plain.map(r => r.thinkMs)),
    idleDriftStats: stats(plain.map(r => r.idleDriftPx)), idleMoveProbability: plain.length ? plain.filter(r => r.idleDriftPx > 2).length / plain.length : null,
    idleDriftPx: lognormalFit(plain.map(r => r.idleDriftPx).filter(v => v > 2)),
    midPauseProbability: long.length ? long.filter(r => r.midPauses.length).length / long.length : null, midPauseMs: lognormalFit(long.flatMap(r => r.midPauses)), midPauseStats: stats(long.flatMap(r => r.midPauses)),
    scrollLeadMs: lognormalFit(scrolled.map(r => r.leadMs)), scrollLeadStats: stats(scrolled.map(r => r.leadMs)),
    scrollSettleMs: lognormalFit(scrolled.map(r => r.settleMs).filter(v => v !== null)), scrollSettleStats: stats(scrolled.map(r => r.settleMs).filter(v => v !== null)),
    scrollDuringMoveProbability: scrolled.length ? scrolled.filter(r => r.scrollDuringMove).length / scrolled.length : null,
    aimed: aimed.length, preMoveProbability: aimed.length ? pre.length / aimed.length : null,
    preMovePx: lognormalFit(pre.map(r => r.preMovePx)), preMoveStats: stats(pre.map(r => r.preMovePx)),
    preMoveDirections: pre.length ? directionBins.map(count => count / pre.length) : null, preMoveCount: pre.length,
    aimPauseMs: lognormalFit(pre.map(r => r.aimPauseMs).filter(v => v !== null)), aimPauseStats: stats(pre.map(r => r.aimPauseMs).filter(v => v !== null)),
    aimRejected: ok.reduce((counts, r) => (r.aim ? { ...counts, [r.aim]: (counts[r.aim] ?? 0) + 1 } : counts), {}),
    misses: stats(ok.map(r => r.misses)),
  };
}

/** 分析全部试次：点击/滚轮各一行，自由操作展开为每步一行加真实移动样本行；多文件时调用方先保证 id 唯一。 */
export function analyzeAll(trials) { return trials.flatMap(trial => (trial.kind === 'free' ? analyzeFree(trial) : [analyzeTrial(trial)])); }

/** 汇总滚轮试次（只统计 ok 且 valid）。 */
export function summarizeWheel(rows) {
  const ok = rows.filter(row => row.kind === 'wheel' && row.ok && row.valid);
  return {
    trials: rows.filter(row => row.kind === 'wheel').length, analyzed: ok.length,
    notch: stats(ok.map(r => r.notch)), deltaModes: [...new Set(ok.map(r => r.deltaMode))],
    intervalMs: lognormalFit(ok.flatMap(r => r.intervals)), intervalStats: stats(ok.flatMap(r => r.intervals)),
    burstNotches: lognormalFit(ok.flatMap(r => r.bursts)), burstStats: stats(ok.flatMap(r => r.bursts)),
    pauseMs: lognormalFit(ok.flatMap(r => r.pauses)), pauseStats: stats(ok.flatMap(r => r.pauses)),
    reverseProbability: ok.length ? ok.filter(r => r.reversed).length / ok.length : null,
    reaction: stats(ok.map(r => r.reaction)), toClick: stats(ok.map(r => r.toClick)),
  };
}

/** 用 ghost-cursor 以相同起点（运动起点位置）与点击点生成合成轨迹，包装成同结构试次再分析；seed=试次 id。 */
function baselineTrial(row, trial) {
  const data = extract(trial), { x, y } = resample(data.raw, data.t0, data.down.t);
  // 运动起点位置取未平滑的插值点，与 analyzeTrial 一致。
  const from = { x: x[row.reaction], y: y[row.reaction] }, to = { x: data.down.x, y: data.down.y };
  const points = generatePath(from, to, { seed: row.id >>> 0 });
  const events = points.map(point => ({ type: 'pointermove', t: point.timeOffsetMs, x: point.x, y: point.y, coalesced: [] }));
  events.push({ type: 'pointerdown', t: points.at(-1).timeOffsetMs + 1, x: to.x, y: to.y });
  return analyzeTrial({ id: row.id, valid: true, nominal: row.nominal, start: { x: from.x, y: from.y }, target: { x: trial.target.x, y: trial.target.y, w: trial.target.w, shownAt: 0 }, events });
}

/** 按分组键聚合；返回 {键: rows[]}，键按数值排序。 */
function groupBy(rows, key) {
  const groups = new Map();
  for (const row of rows) { const k = key(row); if (!groups.has(k)) groups.set(k, []); groups.get(k).push(row); }
  return new Map([...groups].sort((a, b) => a[0] - b[0]));
}

/** 逐点中位数曲线（各行 profile 等长）。 */
function medianProfile(rows) { return Array.from({ length: PROFILE_POINTS }, (_, k) => stats(rows.map(row => row.profile[k])).median); }

/**
 * 汇总统计：Fitts 回归、峰值速度幂律、按距离/方向分组、点击时序、事件层特征。
 * @param {object[]} rows analyzeTrial 结果（只统计 ok 且 valid 的行）
 */
export function summarize(rows) {
  const clicks = rows.filter(row => row.kind === 'click'), ok = clicks.filter(usable), skipped = {};
  // 跳过原因：录制时标记无效的按 invalid 计，分析失败的按原因计，先往错方向动再找目标的按 search 计。
  for (const row of clicks) if (!usable(row)) { const key = !row.valid ? 'invalid' : !row.ok ? row.reason : 'search'; skipped[key] = (skipped[key] ?? 0) + 1; }
  // fitts 为常规口径（总时长，报告用）；fittsPrimary 为主运动口径（fit.mjs 用，与生成器语义一致）。
  const fitts = regress(ok.map(row => row.id_fitts), ok.map(row => row.mt)), fittsPrimary = regress(ok.map(row => row.id_fitts), ok.map(row => row.primaryMt));
  const power = regress(ok.map(row => Math.log(row.distance)), ok.map(row => Math.log(row.peakSpeed)));
  const byDistance = {};
  for (const [d, group] of groupBy(ok, row => distanceBin(row.nominal?.d ?? row.distance))) {
    byDistance[d] = { n: group.length, mt: stats(group.map(r => r.mt)), peakSpeed: stats(group.map(r => r.peakSpeed)), peakRatio: stats(group.map(r => r.peakRatio)), submovements: stats(group.map(r => r.submovements)), overshootRate: group.filter(r => r.overshoot).length / group.length, overshootRatio: stats(group.filter(r => r.overshoot).map(r => r.overshootRatio)), profile: medianProfile(group) };
  }
  const byDirection = {};
  for (const [bin, group] of groupBy(ok, row => row.angleBin)) byDirection[bin * 45] = { n: group.length, leftProbability: group.filter(r => r.deviationRatio > 0).length / group.length, absDeviationRatio: stats(group.map(r => Math.abs(r.deviationRatio))) };
  return {
    trials: clicks.length, analyzed: ok.length, skipped, sources: { click: ok.filter(r => r.source !== 'free').length, free: ok.filter(r => r.source === 'free').length },
    primaryReach: stats(ok.map(r => r.primaryReach)), correctionMs: lognormalFit(ok.map(r => r.correctionMs).filter(v => v !== null)),
    fitts, fittsPrimary, peakSpeedPower: power && { c: Math.exp(power.a), k: power.b, r2: power.r2 },
    reaction: stats(ok.map(r => r.reaction)), peakRatio: stats(ok.map(r => r.peakRatio)), submovements: stats(ok.map(r => r.submovements)),
    overshootRate: ok.length ? ok.filter(r => r.overshoot).length / ok.length : null, absDeviationRatio: stats(ok.map(r => Math.abs(r.deviationRatio))),
    tremorRms: stats(ok.map(r => r.tremorRms)), tremorHz: stats(ok.map(r => r.tremorHz).filter(v => v !== null)), holdRms: stats(ok.map(r => r.holdRms).filter(v => v !== null)),
    dwell: stats(ok.map(r => r.dwell)), press: stats(ok.map(r => r.press).filter(v => v !== null)), pressDrift: stats(ok.map(r => r.pressDrift).filter(v => v !== null)),
    landingSdRatio: { x: Math.sqrt(stats(ok.map(r => r.landing.x ** 2)).mean ?? NaN), y: Math.sqrt(stats(ok.map(r => r.landing.y ** 2)).mean ?? NaN) },
    events: { dispatchInterval: stats(ok.map(r => r.dispatchInterval)), coalescedPerEvent: stats(ok.map(r => r.coalescedMedian)), rawInterval: stats(ok.map(r => r.rawInterval).filter(v => v !== null)), fractions: [...new Set(ok.flatMap(r => r.fractionSet))].sort((a, b) => a - b).slice(0, 16) },
    byDistance, byDirection, wheel: summarizeWheel(rows), free: summarizeFree(rows),
  };
}

/** 对比项：指标名、取值函数、说明。合并条数与坐标量化属于用户决定不修的问题，不列入。 */
const COMPARE = [
  ['mt', r => r.mt, '移动时间 ms'], ['peakSpeed', r => r.peakSpeed, '峰值速度 px/ms'], ['peakRatio', r => r.peakRatio, '峰值时刻比'],
  ['submovements', r => r.submovements, '子运动个数'], ['overshootRatio', r => r.overshootRatio, '过冲幅度/距离'], ['absDeviation', r => Math.abs(r.deviationRatio), '最大侧偏/距离'],
  ['tremorRms', r => r.tremorRms, '路径高频残差 RMS px'], ['dispatchInterval', r => r.dispatchInterval, '派发间隔 ms'],
];

/** 按 KS 统计量给出判定文字。 */
function verdict(d) { return d === null ? '无数据' : d < 0.2 ? '接近' : d < 0.4 ? '偏离' : '明显偏离'; }

/**
 * 真人与合成基线逐项对比。
 * @returns {{rows:object[], items:object[]}} rows 为合成试次指标；items 为每个指标的 KS、两侧中位数与判定。
 */
export function compare(rows, trials) {
  const byId = new Map(trials.map(trial => [trial.id, trial]));
  const human = rows.filter(usable);
  const synthetic = human.map(row => baselineTrial(row, row._trial ?? byId.get(row.id))).filter(row => row.ok);
  const items = COMPARE.map(([key, pick, label]) => {
    const a = human.map(pick), b = synthetic.map(pick), d = ks(a, b), ma = stats(a).median, mb = stats(b).median;
    return { key, label, ks: d, verdict: verdict(d), human: ma, synthetic: mb, diff: Number.isFinite(ma) && ma !== 0 && Number.isFinite(mb) ? (mb - ma) / Math.abs(ma) : null };
  });
  items.push({ key: 'overshootRate', label: '过冲率', ks: null, verdict: '看差值', human: human.filter(r => r.overshoot).length / (human.length || 1), synthetic: synthetic.filter(r => r.overshoot).length / (synthetic.length || 1), diff: null });
  return { rows: synthetic, items };
}

/** 数字格式化：保留 3 位有效数字，非数返回 “-”。 */
function fmt(value, digits = 3) { return Number.isFinite(value) ? Number(value.toPrecision(digits)).toString() : '-'; }

/** 生成中文 report.md；只写数字与差距，不下“像真人”的结论。 */
export function report(summary, comparison, sessions) {
  const lines = ['# 鼠标录制分析报告', '', `录制会话 ${sessions.length} 个；点击移动 ${summary.trials} 条（点击模式 ${summary.sources.click} + 自由操作 ${summary.sources.free} 条参与统计），参与统计 ${summary.analyzed}；跳过：${JSON.stringify(summary.skipped)}（search=先往错方向动再找目标）。`, ''];
  for (const s of sessions) lines.push(`- ${s.startedAt ?? '?'}，dpr=${s.devicePixelRatio}，视口 ${s.inner?.width}×${s.inner?.height}，鼠标：${s.device?.mouse || '未填'}，回报率：${s.device?.pollingHz ?? '未填'}`);
  const f = summary.fitts;
  lines.push('', '## 总体', '', '| 指标 | 中位数 | 四分位 |', '| --- | --- | --- |');
  const row = (name, st) => lines.push(`| ${name} | ${fmt(st?.median)} | ${fmt(st?.q1)}–${fmt(st?.q3)} |`);
  row('反应时间 ms', summary.reaction); row('峰值时刻比', summary.peakRatio); row('子运动个数', summary.submovements); row('最大侧偏/距离', summary.absDeviationRatio);
  row('路径高频残差 RMS px', summary.tremorRms); row('残差主频 Hz', summary.tremorHz); row('静止微动 RMS px', summary.holdRms); row('停留时间 ms', summary.dwell); row('按住时长 ms', summary.press); row('按住期间位移 px', summary.pressDrift);
  row('派发间隔 ms', summary.events.dispatchInterval); row('每事件合并条数', summary.events.coalescedPerEvent); row('原始采样间隔 ms', summary.events.rawInterval);
  lines.push('', `- Fitts：MT = ${fmt(f?.a)} + ${fmt(f?.b)}·log2(D/W+1)，R²=${fmt(f?.r2)}，n=${f?.n ?? 0}`);
  lines.push(`- 峰值速度：v = ${fmt(summary.peakSpeedPower?.c)}·D^${fmt(summary.peakSpeedPower?.k)}，R²=${fmt(summary.peakSpeedPower?.r2)}`);
  lines.push(`- 过冲率：${fmt(summary.overshootRate)}；落点散布（/W）：x ${fmt(summary.landingSdRatio.x)}，y ${fmt(summary.landingSdRatio.y)}`);
  lines.push(`- 派发坐标小数部分取值：${summary.events.fractions.join(', ')}`);
  lines.push('', '## 按距离', '', '| D | n | MT 中位 | 峰速中位 | 峰值时刻比 | 子运动 | 过冲率 |', '| --- | --- | --- | --- | --- | --- | --- |');
  for (const [d, g] of Object.entries(summary.byDistance)) lines.push(`| ${d} | ${g.n} | ${fmt(g.mt.median)} | ${fmt(g.peakSpeed.median)} | ${fmt(g.peakRatio.median)} | ${fmt(g.submovements.median)} | ${fmt(g.overshootRate)} |`);
  lines.push('', '## 按方向（0°向右，顺时针）', '', '| 方向 | n | 向左弯比例 | 侧偏/距离中位 |', '| --- | --- | --- | --- |');
  for (const [a, g] of Object.entries(summary.byDirection)) lines.push(`| ${a}° | ${g.n} | ${fmt(g.leftProbability)} | ${fmt(g.absDeviationRatio.median)} |`);
  const wh = summary.wheel;
  if (wh?.trials) {
    lines.push('', '## 滚轮', '', `试次 ${wh.trials}，参与统计 ${wh.analyzed}；deltaMode：${wh.deltaModes.join(', ')}`, '', '| 指标 | 中位数 | 四分位 |', '| --- | --- | --- |');
    row('每格滚动量', wh.notch); row('段内两格间隔 ms', wh.intervalStats); row('每段格数', wh.burstStats); row('段间停顿 ms', wh.pauseStats); row('反应时间 ms', wh.reaction); row('最后一格到点击 ms', wh.toClick);
    lines.push('', `- 反向回滚比例：${fmt(wh.reverseProbability)}`);
  }
  const fr = summary.free;
  if (fr?.tasks) {
    lines.push('', '## 自由操作（动作之间）', '', `共 ${fr.tasks} 步，参与统计 ${fr.analyzed}（无滚轮 ${fr.plain}、含滚轮 ${fr.scrolled}）`, '', '| 指标 | 中位数 | 四分位 |', '| --- | --- | --- |');
    row('起步前停顿 ms（无滚轮步）', fr.thinkStats); row('停顿时静止漂移 px', fr.idleDriftStats); row('瞄准前先挪开 px', fr.preMoveStats); row('挪开后到瞄准起步 ms', fr.aimPauseStats); row('中途停顿 ms（>200px 瞄准移动）', fr.midPauseStats);
    row('出现到开始滚动 ms', fr.scrollLeadStats); row('滚完到开始移动 ms', fr.scrollSettleStats); row('点错次数/步', fr.misses);
    lines.push('', `- 停顿期间有漂移（>2px）比例：${fmt(fr.idleMoveProbability)}；>200px 移动中途停顿比例：${fmt(fr.midPauseProbability)}；边移动边滚动比例：${fmt(fr.scrollDuringMoveProbability)}`);
    lines.push(`- 瞄准前先挪开比例：${fmt(fr.preMoveProbability)}（${fr.preMoveCount}/${fr.aimed} 个无滚轮步）；挪开方向（0°右、顺时针每 45°）：${fr.preMoveDirections ? fr.preMoveDirections.map(p => fmt(p, 2)).join(' / ') : '-'}`);
    lines.push(`- 瞄准段未拆出的步：${JSON.stringify(fr.aimRejected)}（start-moving=滚动未停或折返时仍在快速移动，too-late=瞄准段不足 30ms，short=离点击点不足 20px）`);
  }
  if (comparison) {
    lines.push('', '## 与当前算法（scripts/ghost-cursor.mjs）对比', '', 'KS<0.2 接近，0.2–0.4 偏离，>0.4 明显偏离；“差值”为（合成−真人）/真人。合并条数、坐标量化差异属于不修的问题，不列入。', '', '| 指标 | 真人中位 | 合成中位 | 差值 | KS | 判定 |', '| --- | --- | --- | --- | --- | --- |');
    for (const item of comparison.items) lines.push(`| ${item.label} | ${fmt(item.human)} | ${fmt(item.synthetic)} | ${item.diff === null ? '-' : `${(item.diff * 100).toFixed(0)}%`} | ${fmt(item.ks, 2)} | ${item.verdict} |`);
  }
  return lines.join('\n') + '\n';
}

/** CLI 入口：解析参数、校验、分析、写出报告。 */
async function main(argv) {
  const files = [], flags = { validate: false, baseline: true, out: null };
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === '--validate') flags.validate = true;
    else if (argv[i] === '--no-baseline') flags.baseline = false;
    else if (argv[i] === '--out') flags.out = argv[++i];
    else files.push(argv[i]);
  }
  if (!files.length) throw new Error('用法：node scripts/mouse-calibration/analyze.mjs [--validate] [--out 目录] [--no-baseline] rec-*.json');
  const datasets = [];
  for (const file of files) {
    const data = JSON.parse(await readFile(file, 'utf8')), errors = validate(data);
    if (errors.length) throw new Error(`${file} 结构错误：\n${errors.slice(0, 20).join('\n')}`);
    datasets.push(data);
  }
  if (flags.validate) { console.log(JSON.stringify({ files: files.length, trials: datasets.reduce((s, d) => s + d.trials.length, 0), ok: true })); return; }
  // 多个文件的试次 id 可能重复：按文件顺序加偏移，保证唯一（也作为基线 seed）。
  const trials = [];
  for (const [index, data] of datasets.entries()) for (const trial of data.trials) trials.push({ ...trial, id: index * 100000 + trial.id });
  const rows = analyzeAll(trials), summary = summarize(rows), comparison = flags.baseline ? compare(rows, trials) : null;
  const stamp = new Date().toISOString().slice(0, 16).replace(/[-:]/g, '').replace('T', '-');
  const out = resolve(flags.out ?? `doc/evidence/mouse-calibration/report-${stamp}`);
  await mkdir(out, { recursive: true });
  await writeFile(resolve(out, 'metrics.json'), JSON.stringify({ human: rows, baseline: comparison?.rows ?? null }));
  await writeFile(resolve(out, 'summary.json'), JSON.stringify({ summary, comparison: comparison?.items ?? null }, null, 2));
  await writeFile(resolve(out, 'report.md'), report(summary, comparison, datasets.map(d => d.session)));
  console.log(JSON.stringify({ out, trials: summary.trials, analyzed: summary.analyzed, fitts: summary.fitts }));
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2)).catch(error => { console.error(error.message); process.exitCode = 1; });
}
