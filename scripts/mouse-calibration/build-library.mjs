/**
 * 从录制数据建回放库（S364 方案 B，格式见 PLAN/S-mouse-trajectory-calibration.md 第 6.1 节）。
 *
 * 用法（仓库根）：node scripts/mouse-calibration/build-library.mjs [--out doc/evidence/mouse-calibration/library.json] rec-*.json
 * 每条可用的移动（点击模式试次与自由操作中的真实移动；“找目标”试次除外）截取“运动起点 → 到达”之间派发的 pointermove，
 * 坐标相对运动起点、时间相对运动起点（首点固定 [0,0,0]），末点为点击位置。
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
 * @returns {{points:number[][], id:number, w:number, mt:number}|null} 点数不足或终点距离 <1px 时返回 null
 */
export function traceFromTrial(trial, row) {
  const start = Number.isInteger(trial.target?.eventIndex) ? trial.target.eventIndex : 0;
  const points = [[0, 0, 0]];
  for (const event of trial.events.slice(start)) {
    if (event.type !== 'pointermove' || event.t <= row.onsetAt || event.t > row.arrivalAt) continue;
    const t = event.t - row.onsetAt, x = event.x - row.origin.x, y = event.y - row.origin.y;
    if (t >= points[points.length - 1][0]) points.push([t, x, y]);
  }
  const endT = Math.max(points[points.length - 1][0], row.arrivalAt - row.onsetAt), end = [endT, row.click.x - row.origin.x, row.click.y - row.origin.y];
  const lastPoint = points[points.length - 1];
  if (lastPoint[1] === end[1] && lastPoint[2] === end[2] && points.length > 1) points[points.length - 1] = end; else points.push(end);
  if (points.length < 2 || Math.hypot(end[1], end[2]) < 1) return null;
  return { id: row.id, w: row.w, mt: row.mt, points };
}

/**
 * 由录制数据建库。
 * @param {{data:object}[]} datasets 已校验的录制文件内容
 * @returns {{library:object, coverage:object}} library 为 schemaVersion 1 回放库；coverage 为“距离档 × 8 方向”的条数
 */
export function buildLibrary(datasets) {
  const traces = [], coverage = {};
  for (const [index, data] of datasets.entries()) {
    const trials = data.trials.map(raw => ({ ...raw, id: index * 100000 + raw.id })), byId = new Map(trials.map(trial => [trial.id, trial]));
    for (const row of analyzeAll(trials)) {
      if (!usable(row)) continue;
      // 自由操作的移动用分析时构造的试次（_trial），点击模式按 id 取原试次。
      const trace = traceFromTrial(row._trial ?? byId.get(row.id), row);
      if (!trace) continue;
      traces.push(trace);
      const bin = distanceBin(row.distance);
      coverage[bin] ??= Array(8).fill(0);
      coverage[bin][row.angleBin]++;
    }
  }
  return { library: { schemaVersion: 1, source: { generatedAt: new Date().toISOString().slice(0, 16), sessions: datasets.map(d => d.session?.startedAt ?? null), devicePixelRatio: datasets[0]?.session?.devicePixelRatio ?? null, traces: traces.length }, traces }, coverage };
}

/** CLI：校验录制、建库、写出并打印覆盖表（每格少于 3 条会被标出）。 */
async function main(argv) {
  const files = [];
  let out = 'doc/evidence/mouse-calibration/library.json';
  for (let i = 0; i < argv.length; i++) { if (argv[i] === '--out') out = argv[++i]; else files.push(argv[i]); }
  if (!files.length) throw new Error('用法：node scripts/mouse-calibration/build-library.mjs [--out library.json] rec-*.json');
  const datasets = [];
  for (const file of files) {
    const data = JSON.parse(await readFile(file, 'utf8')), errors = validate(data);
    if (errors.length) throw new Error(`${file} 结构错误：\n${errors.slice(0, 20).join('\n')}`);
    datasets.push(data);
  }
  const { library, coverage } = buildLibrary(datasets);
  if (!library.traces.length) throw new Error('没有可用的有效点击轨迹');
  await mkdir(dirname(resolve(out)), { recursive: true });
  await writeFile(resolve(out), JSON.stringify(library));
  console.log(JSON.stringify({ out: resolve(out), traces: library.traces.length }));
  console.log('覆盖表（行=距离档 px，列=方向 0°..315°，* 表示少于 3 条）：');
  for (const [d, row] of DISTANCE_BINS.map(bin => [bin, coverage[bin] ?? Array(8).fill(0)])) console.log(`${String(d).padStart(5)}  ${row.map(n => `${String(n).padStart(3)}${n < 3 ? '*' : ' '}`).join(' ')}`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2)).catch(error => { console.error(error.message); process.exitCode = 1; });
}
