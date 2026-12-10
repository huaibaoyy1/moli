/**
 * “真人 vs 生成”判别评估（S370）：判断合成轨迹能否被简单分类器从真实轨迹中区分出来，以及靠哪些特征区分。
 *
 * 用法（仓库根）：node scripts/mouse-calibration/discriminate.mjs [--profile profile.json] [--frame-ms 16.67] rec-*.json
 * - 真实样本：build-library.mjs 同规则提取的移动（点击模式试次与自由操作瞄准段，“找目标”除外），按 --frame-ms 重采样成页面看到的点列。
 * - 合成样本：每条真实移动用相同起点、终点、目标宽度与 seed 生成一条；给 --profile 时同时评估“缺省算法”和“个人 profile”两组。
 * - 特征：只用点列（时长、速度曲线形状、子运动、侧偏、过冲、末段比例、转角、帧间隔离散度等），两边同一提取函数，不用录制独有的原始采样。
 * - 分类器：标准化逻辑回归与 AdaBoost 决策树桩，按真实样本分层 5 折交叉验证；输出准确率、AUC 与 AdaBoost 特征权重。
 * 结论读法：AUC≈0.5 表示分不出；越接近 1 越容易分辨，特征权重指出差距所在。只是简单分类器的下限检验，不代表任何真实检测系统的结果。
 * - 给 --profile 时另评估“回放（留出）”：按 5 折，每折的移动只从其余四折建的库里回放（不能用自己的轨迹），没有相近轨迹时退回个人 profile 合成；
 *   打印实际回放成功的条数。重复使用同一轨迹的风险不在本评估内。
 * 输出只含统计数字，不写文件；输入录制只读。
 */
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { generatePath, loadTraceLibrary } from '../ghost-cursor.mjs';
import { validate } from './analyze.mjs';
import { buildLibrary } from './build-library.mjs';

/** 特征名，与 features() 返回顺序一致。 */
export const FEATURE_NAMES = [
  'log距离', 'log时长', 'log目标宽度', '时长/Fitts难度', '峰速/平均速度', '峰值时刻比', '速度局部峰个数', '路径长/距离', '最大侧偏/距离',
  '过冲/距离', '末10%距离耗时比', '平均转角', '帧间隔变异系数', '点数/时长', '起步段加速度/峰速', '末段减速时长比',
];

/**
 * 从点列提取特征（点列首点为起点，时间单调不减，末点为终点）。
 * @param {number[][]} points [[t,x,y], ...]
 * @param {number} width 目标沿移动方向的宽度（px）
 * @returns {number[]|null} 与 FEATURE_NAMES 对应；点数 <4 或距离 <5px 时返回 null
 */
export function features(points, width) {
  if (points.length < 4) return null;
  const [t0, x0, y0] = points[0], [t1, x1, y1] = points.at(-1), dx = x1 - x0, dy = y1 - y0, d = Math.hypot(dx, dy), mt = t1 - t0;
  if (d < 5 || mt <= 0) return null;
  const ux = dx / d, uy = dy / d, speeds = [], times = [], intervals = [];
  let length = 0, maxDev = 0, maxProj = -Infinity, turn = 0, turns = 0, lastHeading = null, endPhaseStart = null;
  for (let i = 1; i < points.length; i++) {
    const [ta, xa, ya] = points[i - 1], [tb, xb, yb] = points[i], step = Math.hypot(xb - xa, yb - ya), dt = tb - ta;
    length += step;
    if (dt > 0) { speeds.push(step / dt); times.push((ta + tb) / 2 - t0); intervals.push(dt); }
    const px = xb - x0, py = yb - y0, proj = px * ux + py * uy, dev = Math.abs(px * uy - py * ux);
    maxDev = Math.max(maxDev, dev); maxProj = Math.max(maxProj, proj);
    if (endPhaseStart === null && proj >= 0.9 * d) endPhaseStart = tb - t0;
    if (step > 0.5) { const heading = Math.atan2(yb - ya, xb - xa); if (lastHeading !== null) { let delta = Math.abs(heading - lastHeading); if (delta > Math.PI) delta = 2 * Math.PI - delta; turn += delta; turns++; } lastHeading = heading; }
  }
  if (speeds.length < 3) return null;
  const peak = Math.max(...speeds), peakIndex = speeds.indexOf(peak), mean = d / mt;
  // 速度局部峰：比相邻两点都高且超过峰速 20%（滤掉帧抖动造成的小起伏）。
  let peaks = 0;
  for (let i = 1; i < speeds.length - 1; i++) if (speeds[i] > speeds[i - 1] && speeds[i] >= speeds[i + 1] && speeds[i] > 0.2 * peak) peaks++;
  const intervalMean = intervals.reduce((a, b) => a + b, 0) / intervals.length;
  const intervalSd = Math.sqrt(intervals.reduce((a, b) => a + (b - intervalMean) ** 2, 0) / intervals.length);
  const rise = times[peakIndex] > 0 ? peak / times[peakIndex] / (peak / mt) : 0;
  const decel = speeds.findIndex((s, i) => i > peakIndex && s < 0.1 * peak);
  return [
    Math.log(d), Math.log(mt), Math.log(width), mt / Math.log2(d / width + 1), peak / mean, times[peakIndex] / mt, peaks, length / d, maxDev / d,
    Math.max(0, maxProj - d) / d, endPhaseStart === null ? 0 : (mt - endPhaseStart) / mt, turns ? turn / turns : 0, intervalSd / intervalMean, points.length / mt,
    rise, decel < 0 ? 0 : (mt - times[decel]) / mt,
  ];
}

/** 按列标准化（训练集统计量），返回 {apply}。 */
function scaler(rows) {
  const k = rows[0].length, mean = Array(k).fill(0), sd = Array(k).fill(0);
  for (const r of rows) r.forEach((v, j) => { mean[j] += v / rows.length; });
  for (const r of rows) r.forEach((v, j) => { sd[j] += (v - mean[j]) ** 2 / rows.length; });
  return { apply: r => r.map((v, j) => (v - mean[j]) / (Math.sqrt(sd[j]) || 1)) };
}

/** L2 正则逻辑回归（批量梯度下降，400 轮）；返回打分函数。 */
function logistic(X, y) {
  const k = X[0].length, w = Array(k + 1).fill(0), rate = 0.1, lambda = 0.01;
  for (let epoch = 0; epoch < 400; epoch++) {
    const grad = Array(k + 1).fill(0);
    for (let i = 0; i < X.length; i++) {
      const z = w[k] + X[i].reduce((s, v, j) => s + v * w[j], 0), p = 1 / (1 + Math.exp(-z)), e = p - y[i];
      for (let j = 0; j < k; j++) grad[j] += e * X[i][j] / X.length;
      grad[k] += e / X.length;
    }
    for (let j = 0; j < k; j++) w[j] -= rate * (grad[j] + lambda * w[j]);
    w[k] -= rate * grad[k];
  }
  return x => w[k] + x.reduce((s, v, j) => s + v * w[j], 0);
}

/**
 * AdaBoost 决策树桩（每个特征在分位点上找最佳阈值），rounds 轮；返回 {score, importance}。
 * 复杂度 O(rounds × 特征数 × 候选阈值 × 样本数)，样本几千条时在秒级。
 */
function adaboost(X, y, rounds = 80) {
  const n = X.length, k = X[0].length, weights = Array(n).fill(1 / n), stumps = [], importance = Array(k).fill(0);
  const thresholds = Array.from({ length: k }, (_, j) => { const values = X.map(r => r[j]).sort((a, b) => a - b); return Array.from({ length: 19 }, (_, q) => values[Math.floor((q + 1) * n / 20)]); });
  for (let round = 0; round < rounds; round++) {
    let best = null;
    for (let j = 0; j < k; j++) for (const threshold of thresholds[j]) {
      let error = 0;
      for (let i = 0; i < n; i++) if ((X[i][j] > threshold ? 1 : 0) !== y[i]) error += weights[i];
      for (const [sign, e] of [[1, error], [-1, 1 - error]]) if (!best || e < best.error) best = { j, threshold, sign, error: e };
    }
    const error = Math.min(Math.max(best.error, 1e-10), 1 - 1e-10), alpha = 0.5 * Math.log((1 - error) / error);
    if (alpha <= 1e-6) break;
    stumps.push({ ...best, alpha });
    importance[best.j] += alpha;
    let total = 0;
    for (let i = 0; i < n; i++) {
      const predicted = (X[i][best.j] > best.threshold ? 1 : -1) * best.sign;
      weights[i] *= Math.exp(-alpha * predicted * (y[i] ? 1 : -1)); total += weights[i];
    }
    for (let i = 0; i < n; i++) weights[i] /= total;
  }
  return { score: x => stumps.reduce((s, st) => s + st.alpha * (x[st.j] > st.threshold ? 1 : -1) * st.sign, 0), importance };
}

/** AUC（Mann-Whitney，平分记 0.5）。 */
export function auc(scores, labels) {
  const pos = scores.filter((_, i) => labels[i]), neg = scores.filter((_, i) => !labels[i]);
  let sum = 0;
  for (const p of pos) for (const q of neg) sum += p > q ? 1 : p === q ? 0.5 : 0;
  return sum / (pos.length * neg.length);
}

/**
 * 成对样本的分层 5 折交叉验证：同一条真实移动与它的合成样本总在同一折，避免“同起终点”泄漏。
 * @param {number[][]} real 真实特征行
 * @param {number[][]} fake 与 real 一一对应的合成特征行
 * @returns {{logistic:{accuracy:number, auc:number}, adaboost:{accuracy:number, auc:number}, importance:number[]}}
 */
export function crossValidate(real, fake, folds = 5) {
  const n = real.length, order = Array.from({ length: n }, (_, i) => i).sort((a, b) => ((a * 2654435761) >>> 0) - ((b * 2654435761) >>> 0));
  const out = { logistic: { scores: [], labels: [] }, adaboost: { scores: [], labels: [] } }, importance = Array(real[0].length).fill(0);
  for (let f = 0; f < folds; f++) {
    const test = new Set(order.filter((_, i) => i % folds === f)), train = [], labels = [], testRows = [], testLabels = [];
    for (let i = 0; i < n; i++) for (const [row, label] of [[real[i], 1], [fake[i], 0]]) (test.has(i) ? testRows : train).push(row), (test.has(i) ? testLabels : labels).push(label);
    const scale = scaler(train), X = train.map(scale.apply), T = testRows.map(scale.apply);
    const lr = logistic(X, labels), ab = adaboost(X, labels);
    ab.importance.forEach((v, j) => { importance[j] += v; });
    for (let i = 0; i < T.length; i++) {
      out.logistic.scores.push(lr(T[i])); out.logistic.labels.push(testLabels[i]);
      out.adaboost.scores.push(ab.score(T[i])); out.adaboost.labels.push(testLabels[i]);
    }
  }
  const summary = ({ scores, labels }) => ({ accuracy: scores.filter((s, i) => (s > 0 ? 1 : 0) === labels[i]).length / scores.length, auc: auc(scores, labels) });
  const total = importance.reduce((a, b) => a + b, 0) || 1;
  return { logistic: summary(out.logistic), adaboost: summary(out.adaboost), importance: importance.map(v => v / total) };
}

/** 中位数。 */
function median(values) { const list = values.filter(Number.isFinite).sort((a, b) => a - b); return list.length ? list[Math.floor(list.length / 2)] : null; }

/** CLI：读取录制、提取真实与合成特征、交叉验证并打印结果。 */
async function main(argv) {
  const files = [];
  let profilePath = null, frameMs = 1000 / 60;
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === '--profile') profilePath = argv[++i];
    else if (argv[i] === '--frame-ms') frameMs = Number(argv[++i]);
    else files.push(argv[i]);
  }
  if (!files.length) throw new Error('用法：node scripts/mouse-calibration/discriminate.mjs [--profile profile.json] [--frame-ms 16.67] rec-*.json');
  if (!(frameMs >= 1 && frameMs <= 1000)) throw new Error('--frame-ms 必须在 1..1000 之间');
  const datasets = [];
  for (const file of files) {
    const data = JSON.parse(await readFile(file, 'utf8')), errors = validate(data);
    if (errors.length) throw new Error(`${file} 结构错误：\n${errors.slice(0, 20).join('\n')}`);
    datasets.push(data);
  }
  const profile = profilePath ? JSON.parse(await readFile(profilePath, 'utf8')) : null;
  const { library } = buildLibrary(datasets, { frameMs });
  const kept = [];
  for (const [index, trace] of library.traces.entries()) {
    const w = Math.min(10000, Math.max(1, trace.w)), row = features(trace.points, w);
    if (row) kept.push({ trace, w, row, seed: index + 1, end: trace.points.at(-1) });
  }
  const synth = (item, options) => features(generatePath({ x: 0, y: 0 }, { x: item.end[1], y: item.end[2] }, { seed: item.seed, targetWidth: item.w, ...options }).map(p => [p.timeOffsetMs, p.x, p.y]), item.w);
  const generated = { 缺省算法: kept.map(item => synth(item, {})) };
  let replayed = 0;
  if (profile) {
    generated['个人profile'] = kept.map(item => synth(item, { profile }));
    // 回放（留出）：第 f 折的轨迹只从其余四折建的库里选；没有相近轨迹时退回个人 profile 合成（与 fallback:'synthetic' 一致）。
    const rows = new Array(kept.length);
    for (let f = 0; f < 5; f++) {
      const id = loadTraceLibrary({ schemaVersion: 1, traces: kept.filter((_, i) => i % 5 !== f).map(item => item.trace) });
      for (let i = f; i < kept.length; i += 5) {
        try { rows[i] = synth(kept[i], { profile, replay: { library: id, fallback: 'error' } }); replayed++; } catch (error) { if (!(error instanceof TypeError)) throw error; rows[i] = synth(kept[i], { profile }); }
      }
    }
    generated['回放（留出）'] = rows;
  }
  const valid = kept.map((_, i) => Object.values(generated).every(rows => rows[i]));
  const real = kept.filter((_, i) => valid[i]).map(item => item.row);
  const fakes = Object.fromEntries(Object.entries(generated).map(([name, rows]) => [name, rows.filter((_, i) => valid[i])]));
  if (profile) console.log(`回放（留出）：${replayed}/${kept.length} 条找到相近轨迹，其余退回个人 profile 合成。`);
  console.log(`真实移动 ${real.length} 条（帧距 ${frameMs.toFixed(2)}ms）；每组合成同样条数，成对 5 折交叉验证。AUC 0.5=分不出，1=完全分得出。`);
  // 两轮：全部特征；去掉事件时间节奏特征（点数/时长、帧间隔变异系数）只看轨迹形状，用来区分“采样层”与“形状”的差距。
  const timing = new Set(['点数/时长', '帧间隔变异系数']), shapeIndex = FEATURE_NAMES.map((name, j) => (timing.has(name) ? -1 : j)).filter(j => j >= 0);
  const pick = rows => rows.map(row => shapeIndex.map(j => row[j]));
  for (const [name, fake] of Object.entries(fakes)) {
    const shapeOnly = crossValidate(pick(real), pick(fake));
    console.log(`
## ${name}（仅形状特征）：逻辑回归 AUC ${shapeOnly.logistic.auc.toFixed(3)}；AdaBoost AUC ${shapeOnly.adaboost.auc.toFixed(3)}`);
    const shapeRanked = shapeIndex.map((j, k) => ({ feature: FEATURE_NAMES[j], weight: shapeOnly.importance[k], real: median(real.map(r => r[j])), fake: median(fake.map(r => r[j])) })).sort((a, b) => b.weight - a.weight).slice(0, 4);
    for (const item of shapeRanked) console.log(`  - ${item.feature}：${item.weight.toFixed(2)}｜${item.real.toFixed(3)}｜${item.fake.toFixed(3)}`);
  }
  for (const [name, fake] of Object.entries(fakes)) {
    const result = crossValidate(real, fake);
    console.log(`\n## ${name}：逻辑回归 准确率 ${result.logistic.accuracy.toFixed(3)} AUC ${result.logistic.auc.toFixed(3)}；AdaBoost 准确率 ${result.adaboost.accuracy.toFixed(3)} AUC ${result.adaboost.auc.toFixed(3)}`);
    const ranked = FEATURE_NAMES.map((feature, j) => ({ feature, weight: result.importance[j], real: median(real.map(r => r[j])), fake: median(fake.map(r => r[j])) })).sort((a, b) => b.weight - a.weight).slice(0, 6);
    console.log('  主要区分特征（AdaBoost 权重｜真实中位｜合成中位）：');
    for (const item of ranked) console.log(`  - ${item.feature}：${item.weight.toFixed(2)}｜${item.real.toFixed(3)}｜${item.fake.toFixed(3)}`);
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2)).catch(error => { console.error(error.message); process.exitCode = 1; });
}
