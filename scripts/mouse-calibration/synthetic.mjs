/**
 * 生成参数已知的合成录制文件（recorder.html 同格式），用于自检 analyze.mjs 能否还原参数；不是真人数据，不能用于拟合。
 *
 * 用法：node scripts/mouse-calibration/synthetic.mjs <输出.json> [试次数=400] [seed=1]
 * 模型：Fitts 时长 MT=a+b·log2(D/W+1)（乘对数正态噪声）、最小加加速度速度、二次贝塞尔侧偏（按概率偏左）、D≥200 时按概率过冲再修正、
 * 1000Hz 整数像素原始采样（位置不变不出采样）、按 16.67ms 帧合并派发 pointermove、对数正态停留/按住时长、高斯落点。
 */
import { writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { generatePath } from '../ghost-cursor.mjs';

/** 缺省真值参数；selftest 用同一份对比。 */
export const TRUTH = { a: 100, b: 150, mtNoise: 0.08, leftProbability: 0.7, deviation: 0.06, overshootProbability: 0.3, overshootRatio: 0.06, dwellMedian: 180, pressMedian: 90, landingSd: 0.18, frameMs: 1000 / 60, pollingMs: 1, notch: 100, wheelInterval: 45, wheelBurst: 4, wheelPause: 400, reverseProbability: 0.2 };

/** 可复现随机源（LCG）与正态采样（Box-Muller）。 */
function rng(seed) {
  let state = seed >>> 0 || 1;
  const next = () => { state = (Math.imul(1664525, state) + 1013904223) >>> 0; return (state + 0.5) / 4294967296; };
  return { next, normal: () => Math.sqrt(-2 * Math.log(next())) * Math.cos(2 * Math.PI * next()) };
}

/** 最小加加速度进度。 */
const jerk = x => x * x * x * (10 + x * (-15 + 6 * x));

/**
 * 生成合成录制。
 * @param {{trials?:number, wheelTrials?:number, seed?:number, truth?:object}} options 点击试次数、滚轮试次数（缺省 0）、种子、覆盖真值
 * @returns {{data:object, truth:object[]}} data 为录制格式对象；truth 为逐试次真值（overshoot、left、deviation、mt）
 */
export function synthesize({ trials = 400, wheelTrials = 0, seed = 1, truth = {} } = {}) {
  const p = { ...TRUTH, ...truth }, r = rng(seed), width = 1920, height = 1080, out = [], facts = [];
  const D = [60, 120, 240, 400, 650, 1000], W = [12, 24, 48, 96];
  let clock = 1000;
  for (let id = 0; out.length < trials; id++) {
    const d = D[id % 6], w = W[Math.floor(id / 6) % 4], angle = 45 * (Math.floor(id / 24) % 8), rad = angle * Math.PI / 180, ux = Math.cos(rad), uy = Math.sin(rad);
    const lo = (size, u) => Math.max(60, 60 - d * u), hi = (size, u) => Math.min(size - 60, size - 60 - d * u);
    if (hi(width, ux) < lo(width, ux) || hi(height, uy) < lo(height, uy)) continue;
    const start = { x: Math.round(lo(width, ux) + r.next() * (hi(width, ux) - lo(width, ux))), y: Math.round(lo(height, uy) + r.next() * (hi(height, uy) - lo(height, uy))) };
    const center = { x: start.x + d * ux, y: start.y + d * uy };
    const end = { x: center.x + r.normal() * p.landingSd * w, y: center.y + r.normal() * p.landingSd * w };
    const events = [{ type: 'pointerdown', t: clock - 90, x: start.x, y: start.y }, { type: 'pointerup', t: clock - 5, x: start.x, y: start.y }, { type: 'click', t: clock - 5, x: start.x, y: start.y }];
    const t0 = clock, reaction = 180 + 60 * r.next(), mt = (p.a + p.b * Math.log2(d / w + 1)) * Math.exp(r.normal() * p.mtNoise);
    const left = r.next() < p.leftProbability, deviation = Math.abs(p.deviation + 0.02 * r.normal()) * (left ? 1 : -1);
    const overshoot = d >= 200 && r.next() < p.overshootProbability;
    const ex = end.x - start.x, ey = end.y - start.y, len = Math.hypot(ex, ey), vx = ex / len, vy = ey / len;
    const primaryEnd = overshoot ? { x: end.x + vx * p.overshootRatio * len, y: end.y + vy * p.overshootRatio * len } : end;
    // 左侧法向（屏幕 y 向下）为 (vy, -vx)；二次贝塞尔最大侧偏是控制点偏移的一半。
    const control = { x: (start.x + primaryEnd.x) / 2 + vy * 2 * deviation * len, y: (start.y + primaryEnd.y) / 2 - vx * 2 * deviation * len };
    const primaryTime = overshoot ? mt * 0.8 : mt, correctionTime = mt - primaryTime;
    const position = time => {
      if (time <= primaryTime || correctionTime <= 0) { const s = jerk(Math.min(1, time / primaryTime)), q = 1 - s; return { x: q * q * start.x + 2 * q * s * control.x + s * s * primaryEnd.x, y: q * q * start.y + 2 * q * s * control.y + s * s * primaryEnd.y }; }
      const s = jerk((time - primaryTime) / correctionTime);
      return { x: primaryEnd.x + (end.x - primaryEnd.x) * s, y: primaryEnd.y + (end.y - primaryEnd.y) * s };
    };
    // 原始采样 1000Hz，整数像素，位置不变不出采样；每 16.67ms 帧把期间采样合并为一个 pointermove（timeStamp 取最后一条）。
    let pending = [], last = { ...start }, nextFrame = t0 + reaction + r.next() * p.frameMs;
    const moveStart = t0 + reaction, moveEnd = moveStart + mt;
    for (let t = moveStart; t <= moveEnd + p.frameMs; t += p.pollingMs) {
      const at = position(Math.min(t, moveEnd) - moveStart), sample = { x: Math.round(at.x), y: Math.round(at.y) };
      if (sample.x !== last.x || sample.y !== last.y) { pending.push([t, sample.x, sample.y]); last = sample; }
      if (t >= nextFrame) {
        if (pending.length) { const tail = pending.at(-1); events.push({ type: 'pointermove', t: tail[0], x: tail[1], y: tail[2], coalesced: pending, predicted: 0 }); pending = []; }
        nextFrame += p.frameMs;
      }
    }
    const dwell = p.dwellMedian * Math.exp(0.35 * r.normal()), press = p.pressMedian * Math.exp(0.25 * r.normal()), downAt = moveEnd + dwell;
    events.push({ type: 'pointerdown', t: downAt, x: last.x, y: last.y, hit: true }, { type: 'pointerup', t: downAt + press, x: last.x, y: last.y }, { type: 'click', t: downAt + press, x: last.x, y: last.y });
    out.push({ id: out.length, round: 1, valid: true, reason: null, nominal: { d, w, angle }, start: { ...start, shownAt: t0 - 400, clickedAt: t0 - 5 }, target: { x: center.x, y: center.y, w, shape: 'circle', shownAt: t0, eventIndex: 3 }, events });
    facts.push({ id: out.length - 1, overshoot, left, deviation, mt, dwell, press });
    clock = downAt + press + 600;
  }
  // 滚轮试次：每格 notch，段内间隔、每段格数、段间停顿均为对数正态（中位数为真值），按概率在末尾多滚一格再回滚一格。
  for (let k = 0; k < wheelTrials; k++) {
    const events = [], shownAt = clock, sign = r.next() < 0.5 ? -1 : 1;
    let t = shownAt + 300 + 100 * r.next(), remaining = 8 + Math.floor(r.next() * 20);
    while (remaining > 0) {
      const burst = Math.max(1, Math.round(p.wheelBurst * Math.exp(0.4 * r.normal())));
      for (let i = 0; i < burst && remaining > 0; i++, remaining--) { events.push({ type: 'wheel', t, x: 900, y: 500, dx: 0, dy: sign * p.notch, mode: 0 }); t += p.wheelInterval * Math.exp(0.3 * r.normal()); }
      if (remaining > 0) t += p.wheelPause * Math.exp(0.3 * r.normal());
    }
    const reversed = r.next() < p.reverseProbability;
    if (reversed) { events.push({ type: 'wheel', t, x: 900, y: 500, dx: 0, dy: sign * p.notch, mode: 0 }); t += p.wheelPause; events.push({ type: 'wheel', t, x: 900, y: 500, dx: 0, dy: -sign * p.notch, mode: 0 }); }
    t += 500;
    events.push({ type: 'pointerdown', t, x: 900, y: 500, role: 'bar' }, { type: 'pointerup', t: t + 90, x: 900, y: 500 });
    out.push({ id: out.length, kind: 'wheel', valid: true, done: true, reason: null, wheel: { startTop: 4000, barTop: 0, barHeight: 36, boxTop: 480, boxHeight: 120, viewHeight: height, shownAt, endTop: 4000 + sign * 1000 }, events });
    facts.push({ id: out.length - 1, kind: 'wheel', reversed });
    clock = t + 600;
  }
  const data = { schemaVersion: 1, session: { startedAt: 'synthetic', userAgent: 'synthetic', devicePixelRatio: 1, secureContext: true, screen: { width, height }, inner: { width, height }, device: { mouse: 'synthetic', pollingHz: 1000 / p.pollingMs, hand: 'right', osPointerSpeed: null } }, frames: [], trials: out };
  return { data, truth: facts };
}

/**
 * 自由操作合成真值：起步前停顿中位、停顿带漂移概率、>200px 移动中途停顿概率与中位、需要滚动的比例、出现到滚动与滚完到移动的停顿中位（ms）、
 * 无滚轮步先挪开的概率、挪开幅度中位（px）与挪开后停顿中位（ms）。
 */
export const FREE_TRUTH = { thinkMedian: 500, idleProbability: 0.25, midPauseProbability: 0.3, midPauseMedian: 220, scrollProbability: 0.3, scrollLeadMedian: 400, scrollSettleMedian: 300, preMoveProbability: 0.3, preMoveMedian: 150, preMovePauseMedian: 120 };

/**
 * 生成一段参数已知的合成自由操作（recorder.html 的 kind='free' 同格式），用于自检 analyzeFree / fitSession 能否还原节奏参数。
 * 每步：停顿（按概率中途漂移 4px）→ [按概率] 停顿 lead → 4 格滚轮 → 停顿 settle →（无滚轮步按概率先朝目标反方向 ±30° 挪开再停顿）
 * → 移动（ghost-cursor 轨迹，>200px 按概率在 55–80% 处停一下）→ 停 180ms 按下 → 90ms 抬起。
 * @param {{tasks?:number, seed?:number, truth?:object}} options 步数、种子、覆盖真值
 * @returns {{data:object, truth:object, realized:{plain:number, preMoves:number}}} data 为录制格式对象（单个 free 试次）；truth 为实际使用的真值；
 *   realized 为实际生成的无滚轮步数与其中先挪开的步数（概率抽样的实际发生率）
 */
export function synthesizeFree({ tasks = 200, seed = 7, truth = {} } = {}) {
  const p = { ...FREE_TRUTH, ...truth }, r = rng(seed), events = [], list = [], realized = { plain: 0, preMoves: 0 };
  const logn = median => median * Math.exp(0.35 * r.normal());
  const emit = (time, x, y) => events.push({ type: 'pointermove', t: time, x, y, coalesced: [[time, x, y]] });
  /** 沿 ghost-cursor 轨迹移动，时间从 at 起算；返回结束时间。 */
  const travel = (from, to, at, pathSeed) => { const points = generatePath(from, to, { seed: pathSeed }); for (const point of points.slice(1)) emit(at + point.timeOffsetMs, point.x, point.y); return at + points.at(-1).timeOffsetMs; };
  let t = 1000, pos = { x: 960, y: 450 };
  for (let k = 0; k < tasks; k++) {
    const target = { x: 300 + Math.round(r.next() * 1400), y: 120 + Math.round(r.next() * 680) }, w = 60, h = 28, id = `t-${k}`;
    const scrolls = r.next() < p.scrollProbability;
    const task = { index: k, id, label: id, group: 'synthetic', previewAt: t, shownAt: t, eventIndex: events.length, rectAtShown: { x: target.x - w / 2, y: target.y - h / 2 + (scrolls ? 900 : 0), w, h }, scrollAtShown: { main: 0, side: 0 }, clickedAt: null, rectAtClick: null, misses: 0, done: false };
    if (scrolls) {
      t += logn(p.scrollLeadMedian);
      for (let i = 0; i < 4; i++) { events.push({ type: 'wheel', t, x: pos.x, y: pos.y, dx: 0, dy: 100, mode: 0 }); t += 50; }
      t += logn(p.scrollSettleMedian) - 50;
    } else {
      const think = logn(p.thinkMedian);
      if (r.next() < p.idleProbability) { pos = { x: pos.x + 4, y: pos.y }; emit(t + think / 2, pos.x, pos.y); }
      t += think;
      realized.plain++;
      // 先挪开：朝目标反方向 ±30°（朝目标方向挪不会出现折返，分析也就看不出前置动作），落点夹在视口内。
      if (r.next() < p.preMoveProbability) {
        const angle = Math.atan2(target.y - pos.y, target.x - pos.x) + Math.PI + (r.next() - 0.5) * Math.PI / 3, amplitude = logn(p.preMoveMedian);
        const away = { x: Math.round(Math.min(1880, Math.max(40, pos.x + Math.cos(angle) * amplitude))), y: Math.round(Math.min(870, Math.max(40, pos.y + Math.sin(angle) * amplitude))) };
        t = travel(pos, away, t, 100000 + k) + logn(p.preMovePauseMedian);
        realized.preMoves++;
        pos = away;
      }
    }
    const landing = { x: target.x + Math.round(r.normal() * 5), y: target.y + Math.round(r.normal() * 3) }, distance = Math.hypot(landing.x - pos.x, landing.y - pos.y);
    if (distance > 200 && r.next() < p.midPauseProbability) {
      const f = 0.55 + 0.25 * r.next(), mid = { x: Math.round(pos.x + (landing.x - pos.x) * f), y: Math.round(pos.y + (landing.y - pos.y) * f) };
      t = travel(pos, mid, t, k * 2 + 1) + logn(p.midPauseMedian);
      t = travel(mid, landing, t, k * 2 + 2);
    } else t = travel(pos, landing, t, k * 2 + 1);
    t += 180;
    events.push({ type: 'pointerdown', t, x: landing.x, y: landing.y, role: 'free', tid: id });
    task.clickedAt = t;
    task.rectAtClick = { x: target.x - w / 2, y: target.y - h / 2, w, h };
    events.push({ type: 'pointerup', t: t + 90, x: landing.x, y: landing.y, role: 'free', tid: id }, { type: 'click', t: t + 91, x: landing.x, y: landing.y, role: 'free', tid: id });
    task.done = true;
    list.push(task);
    pos = landing;
    t += 100;
  }
  const session = { startedAt: 'synthetic', userAgent: 'synthetic', devicePixelRatio: 1, secureContext: true, screen: { width: 1920, height: 1080 }, inner: { width: 1920, height: 911 }, device: { mouse: 'synthetic', pollingHz: 1000, hand: 'right', osPointerSpeed: null } };
  return { data: { schemaVersion: 1, session, frames: [], trials: [{ id: 0, kind: 'free', valid: true, done: true, reason: null, layout: { inner: { width: 1920, height: 911 } }, tasks: list, interruptions: [], events }] }, truth: p, realized };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [file, trials = '400', seed = '1'] = process.argv.slice(2);
  if (!file) { console.error('用法：node scripts/mouse-calibration/synthetic.mjs <输出.json> [试次数] [seed]'); process.exit(1); }
  const { data } = synthesize({ trials: Number(trials), seed: Number(seed) });
  await writeFile(file, JSON.stringify(data));
  console.log(JSON.stringify({ file, trials: data.trials.length }));
}
