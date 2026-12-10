/**
 * 从录制数据拟合个人鼠标 profile（S363 方案 A，格式见 PLAN/S-mouse-trajectory-calibration.md 第 5.1 节）。
 *
 * 用法（仓库根）：node scripts/mouse-calibration/fit.mjs [--out doc/evidence/mouse-calibration/profile.json] rec-*.json
 * 产物传给 huaibao.input.generatePath / mouseMoveTo 的 `profile` 选项；click/wheel 段供 human.mjs 的 sampleClick / wheelSteps 使用。
 * 任一参数的有效样本少于 MIN_SAMPLES 时退回 DEFAULT_PROFILE 对应值，并在 source.fallbacks 中列出，避免小样本过拟合。
 */
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { analyzeTrial, summarize, validate, stats, lognormalFit } from './analyze.mjs';

/** 单个参数至少需要的样本数。 */
export const MIN_SAMPLES = 30;
/** 按距离分档、按方向分档时每档至少需要的样本数。 */
const MIN_BIN = 5;

/** 最小加加速度速度曲线在 21 个等分点上的归一化值（峰值为 1），作为缺省 velocityShape。 */
const MINIMUM_JERK_SHAPE = Array.from({ length: 21 }, (_, k) => { const t = k / 20; return 16 * t * t * (1 - t) * (1 - t); });

/**
 * 缺省 profile：参数取常见人群范围，不代表任何人的习惯。没有录制数据时也可直接用于 generatePath 的 profile 选项。
 * 字段含义见方案 5.1 节；对数正态参数 mu/sigma 以毫秒（或次数）的自然对数为单位。
 */
export const DEFAULT_PROFILE = Object.freeze({
  schemaVersion: 1,
  fitts: { a: 110, b: 150, residualSd: 0.12, defaultWidth: 32 },
  velocityShape: MINIMUM_JERK_SHAPE,
  primaryReach: { mean: 0.97, sd: 0.03 },
  submovement: { probability: [[100, 0.15], [400, 0.35], [1000, 0.5]], maxCount: 2, durationMs: { mu: Math.log(180), sigma: 0.3 } },
  overshoot: { probability: [[150, 0], [200, 0.2], [600, 0.35], [1000, 0.4]], ratio: { mean: 0.05, sd: 0.02 }, maxPx: 40 },
  curvature: { bins: Array.from({ length: 8 }, () => ({ leftProbability: 0.5, ratio: { mean: 0.06, sd: 0.03 } })) },
  tremor: { frequencyHz: 10, amplitudePx: 0.4 },
  sampling: { frameMs: 1000 / 60, jitterRatio: 0.06 },
  click: { dwellMs: { mu: Math.log(180), sigma: 0.4 }, pressMs: { mu: Math.log(95), sigma: 0.3 }, landing: { sdRatio: 0.18 } },
  wheel: { notchDelta: 100, intervalMs: { mu: Math.log(45), sigma: 0.4 }, burstNotches: { mu: Math.log(4), sigma: 0.5 }, pauseMs: { mu: Math.log(350), sigma: 0.5 }, reverseProbability: 0.15 },
});

/** 夹到区间。 */
const clamp = (value, min, max) => Math.min(max, Math.max(min, value));
/** 均值与样本标准差；少于 2 个返回 null。 */
function meanSd(values) {
  const list = values.filter(Number.isFinite);
  if (list.length < 2) return null;
  const mean = list.reduce((a, b) => a + b, 0) / list.length;
  return { mean, sd: Math.sqrt(list.reduce((a, b) => a + (b - mean) ** 2, 0) / (list.length - 1)), n: list.length };
}
/** 深拷贝普通 JSON 值。 */
const copy = value => JSON.parse(JSON.stringify(value));

/**
 * 由逐试次分析结果拟合 profile。
 * @param {object[]} rows analyzeTrial 的结果（点击与滚轮混合）
 * @param {object[]} sessions 录制会话元数据（写入 source）
 * @returns {object} 符合 schemaVersion 1 的 profile；source.fallbacks 列出因样本不足而用缺省值的字段
 */
export function fitProfile(rows, sessions = []) {
  const summary = summarize(rows), ok = rows.filter(row => row.kind !== 'wheel' && row.ok && row.valid), profile = copy(DEFAULT_PROFILE), fallbacks = [];
  const use = (name, enough, apply) => { if (enough) apply(); else fallbacks.push(name); };

  use('fitts', summary.fitts && summary.fitts.n >= MIN_SAMPLES && summary.fitts.b > 0, () => {
    const { a, b } = summary.fitts, residuals = ok.map(row => Math.log(row.mt / Math.max(1, a + b * row.id_fitts)));
    profile.fitts = { a: clamp(a, 0, 10000), b: clamp(b, 1e-3, 10000), residualSd: clamp(meanSd(residuals)?.sd ?? 0.12, 0, 2), defaultWidth: clamp(stats(ok.map(row => row.w)).median, 1, 10000) };
  });
  use('velocityShape', ok.length >= MIN_SAMPLES, () => {
    const shape = Array.from({ length: 21 }, (_, k) => stats(ok.map(row => row.profile[k])).median), peak = Math.max(...shape);
    profile.velocityShape = shape.map((value, k) => (k === 0 || k === 20 || !(peak > 0) ? 0 : clamp(value / peak, 0, 1)));
    if (!profile.velocityShape.some(value => value > 0)) profile.velocityShape = MINIMUM_JERK_SHAPE;
  });
  const reach = meanSd(ok.filter(row => !row.overshoot).map(row => row.primaryReach));
  use('primaryReach', reach && reach.n >= MIN_SAMPLES, () => { profile.primaryReach = { mean: clamp(reach.mean, 0.5, 1.2), sd: clamp(reach.sd, 0, 0.5) }; });

  const bins = Object.entries(summary.byDistance).filter(([, group]) => group.n >= MIN_BIN);
  use('submovement.probability', ok.length >= MIN_SAMPLES && bins.length >= 2, () => {
    profile.submovement.probability = bins.map(([d]) => [Number(d), ok.filter(row => (row.nominal?.d ?? Math.round(row.distance)) === Number(d)).filter(row => row.submovements > 0).length / summary.byDistance[d].n]);
    const counts = ok.map(row => row.submovements).sort((a, b) => a - b);
    profile.submovement.maxCount = clamp(Math.round(counts[Math.floor(counts.length * 0.9)] ?? 1), 1, 3);
  });
  use('submovement.durationMs', summary.correctionMs && summary.correctionMs.n >= MIN_SAMPLES, () => { profile.submovement.durationMs = { mu: clamp(summary.correctionMs.mu, -10, 15), sigma: clamp(summary.correctionMs.sigma, 0, 3) }; });
  use('overshoot.probability', ok.length >= MIN_SAMPLES && bins.length >= 2, () => { profile.overshoot.probability = bins.map(([d, group]) => [Number(d), clamp(group.overshootRate, 0, 1)]); });
  const overshoots = ok.filter(row => row.overshoot), ratio = meanSd(overshoots.map(row => row.overshootRatio));
  use('overshoot.ratio', ratio && ratio.n >= MIN_BIN * 2, () => {
    profile.overshoot.ratio = { mean: clamp(ratio.mean, 0, 1), sd: clamp(ratio.sd, 0, 1) };
    profile.overshoot.maxPx = clamp(Math.max(...overshoots.map(row => row.overshootPx)) * 1.2, 10, 10000);
  });

  const global = meanSd(ok.map(row => Math.abs(row.deviationRatio)));
  use('curvature', ok.length >= MIN_SAMPLES && global, () => {
    profile.curvature.bins = Array.from({ length: 8 }, (_, bin) => {
      const group = ok.filter(row => row.angleBin === bin), spread = meanSd(group.map(row => Math.abs(row.deviationRatio)));
      if (group.length < MIN_BIN || !spread) return { leftProbability: clamp(ok.filter(row => row.deviationRatio > 0).length / ok.length, 0, 1), ratio: { mean: clamp(global.mean, 0, 1), sd: clamp(global.sd, 0, 1) } };
      return { leftProbability: group.filter(row => row.deviationRatio > 0).length / group.length, ratio: { mean: clamp(spread.mean, 0, 1), sd: clamp(spread.sd, 0, 1) } };
    });
  });
  use('tremor', summary.tremorRms.n >= MIN_SAMPLES, () => {
    profile.tremor = { frequencyHz: clamp(summary.tremorHz.median ?? 10, 0, 50), amplitudePx: clamp(summary.tremorRms.median * Math.SQRT2, 0, 10) };
  });
  const interval = summary.events.dispatchInterval;
  use('sampling', interval.n >= MIN_SAMPLES && interval.median > 0, () => {
    profile.sampling = { frameMs: clamp(interval.median, 1, 1000), jitterRatio: clamp((interval.q3 - interval.q1) / (2 * interval.median), 0, 0.5) };
  });
  const dwell = lognormalFit(ok.map(row => row.dwell)), press = lognormalFit(ok.map(row => row.press).filter(value => value !== null));
  use('click.dwellMs', dwell && dwell.n >= MIN_SAMPLES, () => { profile.click.dwellMs = { mu: dwell.mu, sigma: clamp(dwell.sigma, 0, 3) }; });
  use('click.pressMs', press && press.n >= MIN_SAMPLES, () => { profile.click.pressMs = { mu: press.mu, sigma: clamp(press.sigma, 0, 3) }; });
  use('click.landing', ok.length >= MIN_SAMPLES, () => { profile.click.landing = { sdRatio: clamp((summary.landingSdRatio.x + summary.landingSdRatio.y) / 2, 0, 2) }; });

  const wheel = summary.wheel;
  use('wheel', wheel.analyzed >= 10 && wheel.intervalMs && wheel.burstNotches, () => {
    profile.wheel = {
      notchDelta: clamp(wheel.notch.median ?? 100, 0.001, 10000),
      intervalMs: { mu: wheel.intervalMs.mu, sigma: clamp(wheel.intervalMs.sigma, 0, 3) },
      burstNotches: { mu: wheel.burstNotches.mu, sigma: clamp(wheel.burstNotches.sigma, 0, 3) },
      pauseMs: wheel.pauseMs ? { mu: wheel.pauseMs.mu, sigma: clamp(wheel.pauseMs.sigma, 0, 3) } : DEFAULT_PROFILE.wheel.pauseMs,
      reverseProbability: clamp(wheel.reverseProbability ?? 0.15, 0, 1),
    };
  });

  const raw = summary.events.rawInterval.median;
  profile.source = {
    generatedAt: new Date().toISOString().slice(0, 16), clickTrials: ok.length, wheelTrials: wheel.analyzed, sessions: sessions.length,
    devicePixelRatio: sessions[0]?.devicePixelRatio ?? null, estimatedPollingHz: raw > 0 ? Math.round(1000 / raw) : null, fallbacks,
  };
  return profile;
}

/** CLI：读取录制、分析、拟合并写出 profile。 */
async function main(argv) {
  const files = [];
  let out = 'doc/evidence/mouse-calibration/profile.json';
  for (let i = 0; i < argv.length; i++) { if (argv[i] === '--out') out = argv[++i]; else files.push(argv[i]); }
  if (!files.length) throw new Error('用法：node scripts/mouse-calibration/fit.mjs [--out profile.json] rec-*.json');
  const rows = [], sessions = [];
  for (const [index, file] of files.entries()) {
    const data = JSON.parse(await readFile(file, 'utf8')), errors = validate(data);
    if (errors.length) throw new Error(`${file} 结构错误：\n${errors.slice(0, 20).join('\n')}`);
    sessions.push(data.session);
    for (const trial of data.trials) rows.push(analyzeTrial({ ...trial, id: index * 100000 + trial.id }));
  }
  const profile = fitProfile(rows, sessions);
  await mkdir(dirname(resolve(out)), { recursive: true });
  await writeFile(resolve(out), JSON.stringify(profile, null, 2));
  console.log(JSON.stringify({ out: resolve(out), clickTrials: profile.source.clickTrials, wheelTrials: profile.source.wheelTrials, fallbacks: profile.source.fallbacks }));
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2)).catch(error => { console.error(error.message); process.exitCode = 1; });
}
