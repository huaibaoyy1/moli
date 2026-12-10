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

/** 缺省真值参数；selftest 用同一份对比。 */
export const TRUTH = { a: 100, b: 150, mtNoise: 0.08, leftProbability: 0.7, deviation: 0.06, overshootProbability: 0.3, overshootRatio: 0.06, dwellMedian: 180, pressMedian: 90, landingSd: 0.18, frameMs: 1000 / 60, pollingMs: 1 };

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
 * @param {{trials?:number, seed?:number, truth?:object}} options 试次数、种子、覆盖真值
 * @returns {{data:object, truth:object[]}} data 为录制格式对象；truth 为逐试次真值（overshoot、left、deviation、mt）
 */
export function synthesize({ trials = 400, seed = 1, truth = {} } = {}) {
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
  const data = { schemaVersion: 1, session: { startedAt: 'synthetic', userAgent: 'synthetic', devicePixelRatio: 1, secureContext: true, screen: { width, height }, inner: { width, height }, device: { mouse: 'synthetic', pollingHz: 1000 / p.pollingMs, hand: 'right', osPointerSpeed: null } }, frames: [], trials: out };
  return { data, truth: facts };
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const [file, trials = '400', seed = '1'] = process.argv.slice(2);
  if (!file) { console.error('用法：node scripts/mouse-calibration/synthetic.mjs <输出.json> [试次数] [seed]'); process.exit(1); }
  const { data } = synthesize({ trials: Number(trials), seed: Number(seed) });
  await writeFile(file, JSON.stringify(data));
  console.log(JSON.stringify({ file, trials: data.trials.length }));
}
