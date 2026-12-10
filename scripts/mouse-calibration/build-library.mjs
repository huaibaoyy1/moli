/**
 * 从录制数据建回放库（S364 方案 B，格式见 PLAN/S-mouse-trajectory-calibration.md 第 6.1 节）。
 *
 * 用法（仓库根）：node scripts/mouse-calibration/build-library.mjs [--out doc/evidence/mouse-calibration/library.json] [--frame-ms 16.67] rec-*.json
 * 每条可用的移动（点击模式试次与自由操作中的瞄准移动；“找目标”试次除外）截取“运动起点 → 到达”之间的原始采样，
 * 坐标相对运动起点、时间相对运动起点（首点固定 [0,0,0]），末点为点击位置。
 * --frame-ms（缺省 60Hz≈16.67ms，应与 Moli 页面声明的刷新率一致）：按该帧距重采样——每帧取该帧之前最新的一个原始采样（时间戳为该采样
 * 自身时间，与浏览器合并派发 pointermove 的方式一致），没有新采样的帧不出点。录制环境的派发节奏（例如 144Hz≈7ms）不进入库。
 * 已知限制：原生回放会把时间整体再缩放 0.8–1.25 倍，帧间隔随之伸缩，不会严格落在帧距上。
 * 产物交给 huaibao.input.loadTraceLibrary(library) 注册，返回的 id 用于 generatePath/mouseMoveTo 的 replay.library。
 * 库包含你本人的原始轨迹，只能放在被 git 忽略的 doc/evidence/mouse-calibration/，不要提交或分享。
 */
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { analyzeAll, validate, usable, distanceBin, DISTANCE_BINS } from './analyze.mjs';

/**
 * 把一个已分析的点击试次转换为回放轨迹。
 * @param {object} trial 录制试次
 * @param {object} row 该试次的 analyzeTrial 结果（需 ok 且 valid）
 * @param {number} [frameMs] 目标帧距（1..1000ms），缺省 1000/60；每帧取该帧之前最新的原始采样，帧相位按试次 id 确定性错开
 * @returns {{points:number[][], id:number, w:number, mt:number}|null} 点数不足或终点距离 <1px 时返回 null
 */
export function traceFromTrial(trial, row, frameMs = 1000 / 60) {
  const start = Number.isInteger(trial.target?.eventIndex) ? trial.target.eventIndex : 0;
  // 原始采样：合并事件里的硬件采样（没有时用派发事件本身），只取 (起步, 到达] 内。
  const raw = [];
  for (const event of trial.events.slice(start)) {
    if (event.type !== 'pointermove') continue;
    for (const sample of (Array.isArray(event.coalesced) && event.coalesced.length ? event.coalesced : [[event.t, event.x, event.y]])) {
      if (sample[0] > row.onsetAt && sample[0] <= row.arrivalAt && (!raw.length || sample[0] > raw.at(-1)[0])) raw.push(sample);
    }
  }
  // 帧网格：相位用黄金分割按 id 错开，避免所有轨迹的第一帧都在同一偏移上。
  const phase = ((Math.abs(row.id) * 0.6180339887) % 1) * frameMs, points = [[0, 0, 0]];
  for (let frame = row.onsetAt + phase, k = 0; k < raw.length; frame += frameMs) {
    let latest = null;
    while (k < raw.length && raw[k][0] <= frame) latest = raw[k++];
    if (!latest) continue;
    const point = [latest[0] - row.onsetAt, latest[1] - row.origin.x, latest[2] - row.origin.y], last = points.at(-1);
    if (point[1] !== last[1] || point[2] !== last[2]) points.push(point);
  }
  const endT = Math.max(points[points.length - 1][0], row.arrivalAt - row.onsetAt), end = [endT, row.click.x - row.origin.x, row.click.y - row.origin.y];
  const lastPoint = points[points.length - 1];
  if (lastPoint[1] === end[1] && lastPoint[2] === end[2] && points.length > 1) points[points.length - 1] = end; else points.push(end);
  if (points.length < 2 || Math.hypot(end[1], end[2]) < 1) return null;
  return { id: row.id, w: row.w, mt: row.mt, points };
}

/**
 * 由录制数据建库。
 * @param {object[]} datasets 已校验的录制文件内容
 * @param {{frameMs?:number}} [options] frameMs 为重采样帧距（1..1000ms），缺省 60Hz，写入 library.source.frameMs
 * @returns {{library:object, coverage:object}} library 为 schemaVersion 1 回放库；coverage 为“距离档 × 8 方向”的条数
 */
export function buildLibrary(datasets, { frameMs = 1000 / 60 } = {}) {
  const traces = [], coverage = {};
  for (const [index, data] of datasets.entries()) {
    const trials = data.trials.map(raw => ({ ...raw, id: index * 100000 + raw.id })), byId = new Map(trials.map(trial => [trial.id, trial]));
    for (const row of analyzeAll(trials)) {
      if (!usable(row)) continue;
      // 自由操作的移动用分析时构造的试次（_trial），点击模式按 id 取原试次。
      const trace = traceFromTrial(row._trial ?? byId.get(row.id), row, frameMs);
      if (!trace) continue;
      traces.push(trace);
      const bin = distanceBin(row.distance);
      coverage[bin] ??= Array(8).fill(0);
      coverage[bin][row.angleBin]++;
    }
  }
  return { library: { schemaVersion: 1, source: { generatedAt: new Date().toISOString().slice(0, 16), sessions: datasets.map(d => d.session?.startedAt ?? null), devicePixelRatio: datasets[0]?.session?.devicePixelRatio ?? null, frameMs, traces: traces.length }, traces }, coverage };
}

/** CLI：校验录制、建库、写出并打印覆盖表（每格少于 3 条会被标出）。 */
async function main(argv) {
  const files = [];
  let out = 'doc/evidence/mouse-calibration/library.json', frameMs = 1000 / 60;
  for (let i = 0; i < argv.length; i++) { if (argv[i] === '--out') out = argv[++i]; else if (argv[i] === '--frame-ms') frameMs = Number(argv[++i]); else files.push(argv[i]); }
  if (!files.length) throw new Error('用法：node scripts/mouse-calibration/build-library.mjs [--out library.json] [--frame-ms 16.67] rec-*.json');
  if (!(frameMs >= 1 && frameMs <= 1000)) throw new Error('--frame-ms 必须在 1..1000 之间');
  const datasets = [];
  for (const file of files) {
    const data = JSON.parse(await readFile(file, 'utf8')), errors = validate(data);
    if (errors.length) throw new Error(`${file} 结构错误：\n${errors.slice(0, 20).join('\n')}`);
    datasets.push(data);
  }
  const { library, coverage } = buildLibrary(datasets, { frameMs });
  if (!library.traces.length) throw new Error('没有可用的有效点击轨迹');
  await mkdir(dirname(resolve(out)), { recursive: true });
  await writeFile(resolve(out), JSON.stringify(library));
  console.log(JSON.stringify({ out: resolve(out), traces: library.traces.length, frameMs }));
  console.log('覆盖表（行=距离档 px，列=方向 0°..315°，* 表示少于 3 条）：');
  for (const [d, row] of DISTANCE_BINS.map(bin => [bin, coverage[bin] ?? Array(8).fill(0)])) console.log(`${String(d).padStart(5)}  ${row.map(n => `${String(n).padStart(3)}${n < 3 ? '*' : ' '}`).join(' ')}`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2)).catch(error => { console.error(error.message); process.exitCode = 1; });
}
