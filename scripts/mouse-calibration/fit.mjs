/**
 * 从录制数据拟合个人鼠标 profile（S363 方案 A，格式见 PLAN/S-mouse-trajectory-calibration.md 第 5.1 节）。
 *
 * 用法（仓库根）：node scripts/mouse-calibration/fit.mjs [--out profile.json] [--session-out session.json] [--frame-ms 16.67] rec-*.json
 * 缺省输出 doc/evidence/mouse-calibration/profile.json 与同目录 session.json。
 * - profile：传给 huaibao.input.generatePath / mouseMoveTo 的 `profile` 选项；click/wheel 段供 human.mjs 的 sampleClick / wheelSteps 使用。
 * - session：动作之间的节奏（起步前停顿、静止漂移、移动中途停顿、滚轮衔接），由自由操作录制拟合，供 human.mjs 的 perform 使用（纯 JS，不传给原生）。
 * - --frame-ms：生成轨迹的帧距（毫秒），应与 Moli 页面声明的刷新率一致（缺省 60Hz≈16.67ms）；录制环境测到的帧距只写进 source.recordedFrameMs，
 *   不直接照搬，避免指纹声明 60Hz 却按 144Hz 节奏派发 pointermove。
 * 任一参数的有效样本少于 MIN_SAMPLES 时退回缺省值，并在 source.fallbacks 中列出，避免小样本过拟合。
 * “找目标”试次（先往错方向动再找回来）不参与拟合，见 analyze.mjs 的 usable。
 */
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { analyzeAll, summarize, validate, stats, usable, distanceBin, lognormalFit } from './analyze.mjs';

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

/**
 * 缺省 session：动作之间的节奏，取常见范围，不代表任何人。字段：
 * - thinkMs：上一步完成到开始移动的停顿（对数正态，ms）；
 * - idle：停顿期间是否有小幅漂移（moveProbability 0..1）与漂移幅度（driftPx，对数正态，px）；
 * - preMove：瞄准前先把鼠标挪开的概率（probability 0..1）、挪开幅度（amplitudePx，对数正态，px）、挪开的绝对方向
 *   （directionBins，恰好 8 项、和为 1 的概率，0° 向右顺时针每 45° 一档）、挪开后到瞄准起步的停顿（pauseMs，对数正态，ms）；
 * - midPause：>200px 的移动中途停一下的概率与时长（对数正态，ms）；
 * - scroll：目标不在视口内时，出现到开始滚动（leadMs）、滚完到开始移动（settleMs）的停顿（对数正态，ms）。
 */
export const DEFAULT_SESSION = Object.freeze({
  schemaVersion: 1,
  thinkMs: { mu: Math.log(450), sigma: 0.5 },
  idle: { moveProbability: 0.2, driftPx: { mu: Math.log(4), sigma: 0.6 } },
  preMove: { probability: 0.15, amplitudePx: { mu: Math.log(120), sigma: 0.6 }, directionBins: [0.125, 0.125, 0.125, 0.125, 0.125, 0.125, 0.125, 0.125], pauseMs: { mu: Math.log(60), sigma: 0.8 } },
  midPause: { probability: 0.1, durationMs: { mu: Math.log(180), sigma: 0.5 } },
  scroll: { leadMs: { mu: Math.log(350), sigma: 0.5 }, settleMs: { mu: Math.log(250), sigma: 0.5 } },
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
 * @param {object[]} rows analyzeAll 的结果（点击、滚轮、自由操作混合；只用 usable 的点击行与滚轮行）
 * @param {object[]} sessions 录制会话元数据（写入 source）
 * @param {{frameMs?:number}} [options] frameMs 为生成轨迹的帧距（1..1000ms），应与 Moli 页面声明的刷新率一致，缺省 60Hz；录制测到的帧距只写入 source.recordedFrameMs
 * @returns {object} 符合 schemaVersion 1 的 profile；source.fallbacks 列出因样本不足而用缺省值的字段
 */
export function fitProfile(rows, sessions = [], options = {}) {
  const summary = summarize(rows), ok = rows.filter(usable), profile = copy(DEFAULT_PROFILE), fallbacks = [];
  const use = (name, enough, apply) => { if (enough) apply(); else fallbacks.push(name); };

  // Fitts 与速度曲线只用主运动段：生成器的总时长 = 主运动 Fitts 时长 + 各修正子运动时长。
  use('fitts', summary.fittsPrimary && summary.fittsPrimary.n >= MIN_SAMPLES && summary.fittsPrimary.b > 0, () => {
    const { a, b } = summary.fittsPrimary, residuals = ok.map(row => Math.log(row.primaryMt / Math.max(1, a + b * row.id_fitts)));
    profile.fitts = { a: clamp(a, 0, 10000), b: clamp(b, 1e-3, 10000), residualSd: clamp(meanSd(residuals)?.sd ?? 0.12, 0, 2), defaultWidth: clamp(stats(ok.map(row => row.w)).median, 1, 10000) };
  });
  use('velocityShape', ok.length >= MIN_SAMPLES, () => {
    const shape = Array.from({ length: 21 }, (_, k) => stats(ok.map(row => row.primaryProfile[k])).median), peak = Math.max(...shape);
    profile.velocityShape = shape.map((value, k) => (k === 0 || k === 20 || !(peak > 0) ? 0 : clamp(value / peak, 0, 1)));
    if (!profile.velocityShape.some(value => value > 0)) profile.velocityShape = MINIMUM_JERK_SHAPE;
  });
  const reach = meanSd(ok.filter(row => !row.overshoot).map(row => row.primaryReach));
  use('primaryReach', reach && reach.n >= MIN_SAMPLES, () => { profile.primaryReach = { mean: clamp(reach.mean, 0.5, 1.2), sd: clamp(reach.sd, 0, 0.5) }; });

  const bins = Object.entries(summary.byDistance).filter(([, group]) => group.n >= MIN_BIN);
  use('submovement.probability', ok.length >= MIN_SAMPLES && bins.length >= 2, () => {
    profile.submovement.probability = bins.map(([d]) => [Number(d), ok.filter(row => distanceBin(row.nominal?.d ?? row.distance) === Number(d)).filter(row => row.submovements > 0).length / summary.byDistance[d].n]);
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
  // 手抖幅度取“到达后静止阶段”的位置 RMS（正弦振幅 = RMS·√2）；路径高频残差含弯曲与修正，已由 curvature/submovement 建模，不能再叠加一次。
  use('tremor', summary.holdRms.n >= MIN_SAMPLES, () => { profile.tremor = { frequencyHz: DEFAULT_PROFILE.tremor.frequencyHz, amplitudePx: clamp(summary.holdRms.median * Math.SQRT2, 0, 10) }; });
  // 帧距按目标环境（--frame-ms，缺省 60Hz）；抖动比例用录制中派发间隔的相对离散度。
  const interval = summary.events.dispatchInterval;
  profile.sampling.frameMs = clamp(options.frameMs ?? DEFAULT_PROFILE.sampling.frameMs, 1, 1000);
  use('sampling.jitterRatio', interval.n >= MIN_SAMPLES && interval.median > 0, () => { profile.sampling.jitterRatio = clamp((interval.q3 - interval.q1) / (2 * interval.median), 0, 0.5); });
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
    generatedAt: new Date().toISOString().slice(0, 16), clickTrials: ok.length, freeMoves: summary.sources.free, searchExcluded: summary.skipped.search ?? 0, wheelTrials: wheel.analyzed, sessions: sessions.length,
    devicePixelRatio: sessions[0]?.devicePixelRatio ?? null, estimatedPollingHz: raw > 0 ? Math.round(1000 / raw) : null, recordedFrameMs: interval.median ?? null, fallbacks,
  };
  return profile;
}

/**
 * 由自由操作分析结果拟合 session（动作之间的节奏）。
 * @param {object[]} rows analyzeAll 的结果
 * @returns {object} schemaVersion 1 的 session；样本不足的字段用 DEFAULT_SESSION 并列入 source.fallbacks
 */
export function fitSession(rows) {
  const free = summarize(rows).free, session = copy(DEFAULT_SESSION), fallbacks = [];
  const use = (name, enough, apply) => { if (enough) apply(); else fallbacks.push(name); };
  const spec = fit => ({ mu: clamp(fit.mu, -10, 15), sigma: clamp(fit.sigma, 0, 3) });
  use('thinkMs', free.thinkMs && free.thinkMs.n >= MIN_SAMPLES, () => { session.thinkMs = spec(free.thinkMs); });
  use('idle.moveProbability', free.plain >= MIN_SAMPLES, () => { session.idle.moveProbability = clamp(free.idleMoveProbability, 0, 1); });
  use('idle.driftPx', free.idleDriftPx && free.idleDriftPx.n >= MIN_BIN * 2, () => { session.idle.driftPx = spec(free.idleDriftPx); });
  use('preMove.probability', free.aimed >= MIN_SAMPLES, () => { session.preMove.probability = clamp(free.preMoveProbability, 0, 1); });
  use('preMove.amplitudePx', free.preMovePx && free.preMovePx.n >= MIN_BIN * 2, () => { session.preMove.amplitudePx = spec(free.preMovePx); });
  use('preMove.directionBins', free.preMoveCount >= MIN_BIN * 2, () => { session.preMove.directionBins = free.preMoveDirections; });
  use('preMove.pauseMs', free.aimPauseMs && free.aimPauseMs.n >= MIN_BIN * 2, () => { session.preMove.pauseMs = spec(free.aimPauseMs); });
  use('midPause.probability', Number.isFinite(free.midPauseProbability) && free.plain >= MIN_SAMPLES, () => { session.midPause.probability = clamp(free.midPauseProbability, 0, 1); });
  use('midPause.durationMs', free.midPauseMs && free.midPauseMs.n >= MIN_BIN * 2, () => { session.midPause.durationMs = spec(free.midPauseMs); });
  use('scroll.leadMs', free.scrollLeadMs && free.scrollLeadMs.n >= MIN_BIN * 2, () => { session.scroll.leadMs = spec(free.scrollLeadMs); });
  use('scroll.settleMs', free.scrollSettleMs && free.scrollSettleMs.n >= MIN_BIN * 2, () => { session.scroll.settleMs = spec(free.scrollSettleMs); });
  session.source = { generatedAt: new Date().toISOString().slice(0, 16), tasks: free.analyzed, plainMoves: free.plain, aimedMoves: free.aimed, scrolledTasks: free.scrolled, fallbacks };
  return session;
}

/** CLI：读取录制、分析、拟合并写出 profile。 */
async function main(argv) {
  const files = [];
  let out = 'doc/evidence/mouse-calibration/profile.json', sessionOut = null, frameMs;
  for (let i = 0; i < argv.length; i++) {
    if (argv[i] === '--out') out = argv[++i];
    else if (argv[i] === '--session-out') sessionOut = argv[++i];
    else if (argv[i] === '--frame-ms') frameMs = Number(argv[++i]);
    else files.push(argv[i]);
  }
  if (!files.length) throw new Error('用法：node scripts/mouse-calibration/fit.mjs [--out profile.json] [--session-out session.json] [--frame-ms 16.67] rec-*.json');
  if (frameMs !== undefined && !(frameMs >= 1 && frameMs <= 1000)) throw new Error('--frame-ms 必须在 1..1000 之间');
  const rows = [], sessions = [];
  for (const [index, file] of files.entries()) {
    const data = JSON.parse(await readFile(file, 'utf8')), errors = validate(data);
    if (errors.length) throw new Error(`${file} 结构错误：\n${errors.slice(0, 20).join('\n')}`);
    sessions.push(data.session);
    rows.push(...analyzeAll(data.trials.map(trial => ({ ...trial, id: index * 100000 + trial.id }))));
  }
  const profile = fitProfile(rows, sessions, { frameMs }), session = fitSession(rows);
  sessionOut = resolve(sessionOut ?? resolve(dirname(resolve(out)), 'session.json'));
  await mkdir(dirname(resolve(out)), { recursive: true });
  await writeFile(resolve(out), JSON.stringify(profile, null, 2));
  await writeFile(sessionOut, JSON.stringify(session, null, 2));
  console.log(JSON.stringify({ out: resolve(out), sessionOut, clickTrials: profile.source.clickTrials, freeMoves: profile.source.freeMoves, searchExcluded: profile.source.searchExcluded, wheelTrials: profile.source.wheelTrials, fallbacks: profile.source.fallbacks, sessionFallbacks: session.source.fallbacks }));
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main(process.argv.slice(2)).catch(error => { console.error(error.message); process.exitCode = 1; });
}
