/**
 * 方案 A/B、滚轮与自由操作工具的端到端自检（纯 JS，不需要 Moli）：
 * 合成录制 → fit.mjs 拟合 → generatePath({profile})；合成录制 → build-library.mjs → loadTraceLibrary → generatePath({replay})；
 * 合成自由操作 → analyzeFree/fitSession 还原节奏参数；“找目标”试次剔除；human.mjs 的 sampleClick/wheelSteps/perform 参数检查。
 * 用法：node scripts/mouse-calibration/pipeline-test.mjs；全部通过退出码 0。不写任何文件。
 */
import { generatePath, loadTraceLibrary } from '../ghost-cursor.mjs';
import { synthesize, synthesizeFree, TRUTH, FREE_TRUTH } from './synthetic.mjs';
import { analyzeTrial, analyzeAll, summarize, usable, distanceBin, ks, stats } from './analyze.mjs';
import { fitProfile, fitSession, DEFAULT_PROFILE } from './fit.mjs';
import { buildLibrary } from './build-library.mjs';
import { sampleClick, wheelSteps, perform } from './human.mjs';

const results = [];
/** 记录一项检查。 */
const check = (name, pass, detail = '') => results.push({ name, pass: Boolean(pass), detail });
/** 期望抛出 TypeError。 */
const throwsType = run => { try { run(); return false; } catch (error) { return error instanceof TypeError; } };
/** 轨迹合同：首末精确、时间单调、中间整数且相邻不重复。 */
const valid = (points, from, to) => points[0].x === from.x && points[0].y === from.y && points[0].timeOffsetMs === 0 && points.at(-1).x === to.x && points.at(-1).y === to.y
  && points.every((p, i) => i === 0 || p.timeOffsetMs >= points[i - 1].timeOffsetMs) && points.slice(1, -1).every(p => Number.isInteger(p.x) && Number.isInteger(p.y))
  && points.every((p, i) => i === 0 || p.x !== points[i - 1].x || p.y !== points[i - 1].y);

// ---- 方案 A：缺省 profile ----
const from = { x: 100, y: 100 }, to = { x: 700, y: 400 };
const withDefault = generatePath(from, to, { seed: 3, profile: DEFAULT_PROFILE });
check('缺省 profile 轨迹满足合同', valid(withDefault, from, to), `${withDefault.length} 点`);
check('相同 seed 可复现', JSON.stringify(withDefault) === JSON.stringify(generatePath(from, to, { seed: 3, profile: DEFAULT_PROFILE })));
check('不同 seed 不同', JSON.stringify(withDefault) !== JSON.stringify(generatePath(from, to, { seed: 4, profile: DEFAULT_PROFILE })));
const exact = generatePath(from, to, { seed: 3, profile: DEFAULT_PROFILE, durationMs: 777 });
check('durationMs 精确末时间', exact.at(-1).timeOffsetMs === 777);
check('targetWidth 越小时长越长', generatePath(from, to, { seed: 9, profile: DEFAULT_PROFILE, targetWidth: 4 }).at(-1).timeOffsetMs > generatePath(from, to, { seed: 9, profile: DEFAULT_PROFILE, targetWidth: 200 }).at(-1).timeOffsetMs);
const bad = (patch) => throwsType(() => generatePath(from, to, { seed: 1, profile: { ...structuredClone(DEFAULT_PROFILE), ...patch } }));
check('profile 未知字段拒绝', bad({ extra: 1 }));
check('profile 缺段拒绝', throwsType(() => { const p = structuredClone(DEFAULT_PROFILE); delete p.tremor; generatePath(from, to, { profile: p }); }));
check('velocityShape 长度错误拒绝', bad({ velocityShape: [0, 1, 0] }));
check('velocityShape 首尾非 0 拒绝', bad({ velocityShape: Array(21).fill(1) }));
check('maxCount 非整数拒绝', bad({ submovement: { ...DEFAULT_PROFILE.submovement, maxCount: 1.5 } }));
check('curvature 不是 8 档拒绝', bad({ curvature: { bins: DEFAULT_PROFILE.curvature.bins.slice(0, 7) } }));
check('概率表距离不递增拒绝', bad({ overshoot: { ...DEFAULT_PROFILE.overshoot, probability: [[200, 0.1], [100, 0.2]] } }));
check('profile 与 spreadOverride 互斥', throwsType(() => generatePath(from, to, { profile: DEFAULT_PROFILE, spreadOverride: 5 })));
check('targetWidth 非正拒绝', throwsType(() => generatePath(from, to, { targetWidth: 0 })));
check('profile=null 拒绝', throwsType(() => generatePath(from, to, { profile: null })));

// ---- 方案 A：拟合 ----
const { data } = synthesize({ trials: 400, wheelTrials: 60, seed: 11 });
const rows = data.trials.map(analyzeTrial), profile = fitProfile(rows, [data.session]);
check('拟合结果能被 generatePath 接受', valid(generatePath(from, to, { seed: 5, profile }), from, to), `fallbacks=${JSON.stringify(profile.source.fallbacks)}`);
check('拟合偏左概率接近真值', Math.abs(profile.curvature.bins.reduce((s, b) => s + b.leftProbability, 0) / 8 - TRUTH.leftProbability) < 0.12);
check('拟合滚轮每格 100', profile.wheel.notchDelta === TRUTH.notch, `notch=${profile.wheel.notchDelta}`);
check('拟合滚轮段内间隔中位≈45ms', Math.abs(Math.exp(profile.wheel.intervalMs.mu) - TRUTH.wheelInterval) / TRUTH.wheelInterval < 0.15, `${Math.exp(profile.wheel.intervalMs.mu).toFixed(1)}`);
check('拟合滚轮段间停顿中位≈400ms', Math.abs(Math.exp(profile.wheel.pauseMs.mu) - TRUTH.wheelPause) / TRUTH.wheelPause < 0.2, `${Math.exp(profile.wheel.pauseMs.mu).toFixed(0)}`);
// 用拟合 profile 重新生成同起止点轨迹并分析，MT 分布应与“真人”（合成录制）接近。
const human = rows.filter(usable);
const regenerated = human.map(row => {
  const points = generatePath(row.origin, row.click, { seed: row.id, profile, targetWidth: row.w });
  const events = points.map(p => ({ type: 'pointermove', t: p.timeOffsetMs, x: p.x, y: p.y, coalesced: [] }));
  events.push({ type: 'pointerdown', t: points.at(-1).timeOffsetMs + 1, x: row.click.x, y: row.click.y });
  return analyzeTrial({ id: row.id, valid: true, start: row.origin, target: { x: row.click.x, y: row.click.y, w: row.w, shownAt: 0 }, events });
}).filter(r => r.ok);
const mtKs = ks(human.map(r => r.mt), regenerated.map(r => r.mt));
check('拟合后 MT 分布接近（KS<0.3）', mtKs < 0.3, `KS=${mtKs?.toFixed(3)}`);
// 修正时间不能重复计算：fitts 必须按主运动口径拟合（生成总时长 = 主运动 Fitts + 修正子运动）。生成轨迹末点时间中位与“真人”总时长中位相差须 <8%；
// 变异对照：按总时长口径拟合时比值 1.13（合成数据修正少；真实数据约 2 倍），会被拦下。
const mtMedian = list => list.sort((a, b) => a - b)[Math.floor(list.length / 2)];
const mtRatio = mtMedian(human.map(row => generatePath(row.origin, row.click, { seed: row.id, profile, targetWidth: row.w }).at(-1).timeOffsetMs)) / mtMedian(human.map(r => r.mt));
check('重生成总时长中位与真人一致（修正时间不重复计算）', Math.abs(mtRatio - 1) < 0.08, `比值 ${mtRatio.toFixed(3)}`);

// ---- 方案 B：回放 ----
const { library, coverage } = buildLibrary([data]);
check('建库得到轨迹', library.traces.length >= 350, `${library.traces.length} 条，覆盖 ${Object.keys(coverage).length} 档`);
check('建库首点为 [0,0,0]', library.traces.every(t => t.points[0].join() === '0,0,0'));
const id = loadTraceLibrary(library);
check('加载返回库 id', /^trace-library-\d+$/.test(id), id);
const rFrom = { x: 200, y: 300 }, rTo = { x: 600, y: 300 };
const replayed = generatePath(rFrom, rTo, { seed: 1, replay: { library: id } });
check('回放轨迹满足合同', valid(replayed, rFrom, rTo), `${replayed.length} 点，${replayed.at(-1).timeOffsetMs.toFixed(0)}ms`);
check('回放可复现', JSON.stringify(replayed) === JSON.stringify(generatePath(rFrom, rTo, { seed: 1, replay: { library: id } })));
const variants = new Set(Array.from({ length: 20 }, (_, seed) => JSON.stringify(generatePath(rFrom, rTo, { seed, replay: { library: id } }))));
check('20 个种子轨迹两两不同', variants.size === 20, `${variants.size} 种`);
check('回放 durationMs 精确', generatePath(rFrom, rTo, { seed: 2, replay: { library: id }, durationMs: 1500 }).at(-1).timeOffsetMs === 1500);
const far = { x: 200 + 5000, y: 300 };
check('没有相近轨迹时缺省兜底为合成', valid(generatePath(rFrom, far, { seed: 1, replay: { library: id } }), rFrom, far));
check('fallback=error 时抛 TypeError', throwsType(() => generatePath(rFrom, far, { seed: 1, replay: { library: id, fallback: 'error' } })));
check('兜底与不带 replay 结果一致', JSON.stringify(generatePath(rFrom, far, { seed: 1, replay: { library: id } })) === JSON.stringify(generatePath(rFrom, far, { seed: 1 })));
check('未知库 id 拒绝', throwsType(() => generatePath(rFrom, rTo, { replay: { library: 'trace-library-999' } })));
check('replay 与 moveSpeed 互斥', throwsType(() => generatePath(rFrom, rTo, { replay: { library: id }, moveSpeed: 1 })));
check('replay.fallback 非法拒绝', throwsType(() => generatePath(rFrom, rTo, { replay: { library: id, fallback: 'x' } })));
check('库首点不是原点拒绝', throwsType(() => loadTraceLibrary({ schemaVersion: 1, traces: [{ points: [[0, 1, 0], [10, 50, 0]] }] })));
check('库时间倒退拒绝', throwsType(() => loadTraceLibrary({ schemaVersion: 1, traces: [{ points: [[0, 0, 0], [10, 20, 0], [5, 50, 0]] }] })));
check('库未知字段拒绝', throwsType(() => loadTraceLibrary({ schemaVersion: 1, traces: [{ points: [[0, 0, 0], [10, 50, 0]], extra: 1 }] })));
const tiny = { schemaVersion: 1, traces: [{ points: [[0, 0, 0], [16, 30, 2], [33, 80, 4], [50, 100, 0]] }] };
const ids = Array.from({ length: 9 }, () => loadTraceLibrary(tiny));
check('注册表超过 8 个时淘汰最早的', throwsType(() => generatePath(rFrom, rTo, { replay: { library: ids[0] } })) && valid(generatePath({ x: 0, y: 0 }, { x: 100, y: 0 }, { seed: 1, replay: { library: ids[8] } }), { x: 0, y: 0 }, { x: 100, y: 0 }));

// ---- 找目标剔除 ----
// 构造一条“先往反方向冲 300px 再回来”的点击试次：必须被标记为 search 且不参与统计。
{
  const origin = { x: 600, y: 400 }, target = { x: 660, y: 400 }, events = [];
  const away = generatePath(origin, { x: 300, y: 400 }, { seed: 1 }), back = generatePath({ x: 300, y: 400 }, target, { seed: 2 });
  for (const point of away.slice(1)) events.push({ type: 'pointermove', t: point.timeOffsetMs, x: point.x, y: point.y, coalesced: [] });
  const offset = away.at(-1).timeOffsetMs;
  for (const point of back.slice(1)) events.push({ type: 'pointermove', t: offset + point.timeOffsetMs, x: point.x, y: point.y, coalesced: [] });
  events.push({ type: 'pointerdown', t: offset + back.at(-1).timeOffsetMs + 150, x: target.x, y: target.y });
  const row = analyzeTrial({ id: 9, valid: true, kind: 'click', start: origin, target: { ...target, w: 24, shownAt: 0, eventIndex: 0 }, events });
  check('反向起步的试次标记为 search', row.ok && row.search && !usable(row), `起步偏角 ${row.initialAngle?.toFixed(0)}°`);
  check('正常试次不标记 search', human.every(r => !r.search) && human.length > 300, `${human.length} 条`);
  check('连续距离按档统计（对数最近）', distanceBin(80) === 60 && distanceBin(90) === 120 && distanceBin(5000) === 1000);
}

// ---- 自由操作（动作之间） ----
{
  const { data: freeData, realized } = synthesizeFree({ tasks: 200, seed: 7 });
  const freeRows = analyzeAll(freeData.trials), free = summarize(freeRows).free, session = fitSession(freeRows);
  const near = (value, truth, tolerance) => Math.abs(value - truth) / truth < tolerance;
  check('自由操作逐步分析', free.analyzed === 200 && free.scrolled > 30, `${free.analyzed} 步，含滚轮 ${free.scrolled}`);
  check('起步前停顿中位≈500ms', near(Math.exp(free.thinkMs.mu), FREE_TRUTH.thinkMedian, 0.15), `${Math.exp(free.thinkMs.mu).toFixed(0)}`);
  check('停顿带漂移比例≈0.25', Math.abs(free.idleMoveProbability - FREE_TRUTH.idleProbability) < 0.1, `${free.idleMoveProbability.toFixed(2)}`);
  check('长距离中途停顿比例≈0.3', Math.abs(free.midPauseProbability - FREE_TRUTH.midPauseProbability) < 0.1, `${free.midPauseProbability.toFixed(2)}`);
  // 中途停顿与滚完到移动都含起步检测滞后（约 30–60ms，固定偏高），容差放宽到 30%。
  check('中途停顿中位≈220ms', near(Math.exp(free.midPauseMs.mu), FREE_TRUTH.midPauseMedian, 0.3), `${Math.exp(free.midPauseMs.mu).toFixed(0)}`);
  check('出现到滚动中位≈400ms', near(Math.exp(free.scrollLeadMs.mu), FREE_TRUTH.scrollLeadMedian, 0.15), `${Math.exp(free.scrollLeadMs.mu).toFixed(0)}`);
  check('滚完到移动中位≈300ms', near(Math.exp(free.scrollSettleMs.mu), FREE_TRUTH.scrollSettleMedian, 0.3), `${Math.exp(free.scrollSettleMs.mu).toFixed(0)}`);
  check('session 拟合无缺省字段', session.source.fallbacks.length === 0, JSON.stringify(session.source.fallbacks));
  const moves = freeRows.filter(usable);
  check('自由操作的移动作为真实样本', moves.length > 150 && moves.every(r => r.source === 'free'), `${moves.length} 条`);
  const { library: freeLibrary } = buildLibrary([freeData]);
  check('自由操作的移动进入回放库', freeLibrary.traces.length === moves.length, `${freeLibrary.traces.length} 条`);
  const mixed = fitProfile([...rows, ...freeRows], [data.session]);
  check('拟合合并点击模式与自由操作样本', mixed.source.freeMoves === moves.length && mixed.source.clickTrials === human.length + moves.length);
  check('帧距按目标环境而非录制', fitProfile(rows, [data.session], { frameMs: 7 }).sampling.frameMs === 7 && profile.sampling.frameMs === DEFAULT_PROFILE.sampling.frameMs);
  check('静止微动拟合手抖幅度', mixed.tremor.amplitudePx >= 0 && mixed.tremor.amplitudePx < 1, `${mixed.tremor.amplitudePx.toFixed(3)}px`);
  // 瞄准段拆分与前置动作：合成数据中 30% 的无滚轮步先朝目标反方向挪开 ~150px 再停 ~120ms。
  // 与实际发生率比较（名义概率 0.3 的 140 次抽样本身有 ±0.04 波动）。
  const preRate = realized.preMoves / realized.plain;
  check('先挪开比例≈实际发生率', Math.abs(free.preMoveProbability - preRate) < 0.05, `测得 ${free.preMoveProbability.toFixed(3)}（${free.preMoveCount}/${free.aimed}），实际 ${preRate.toFixed(3)}（${realized.preMoves}/${realized.plain}）`);
  check('挪开幅度中位≈150px', near(Math.exp(free.preMovePx.mu), FREE_TRUTH.preMoveMedian, 0.2), `${Math.exp(free.preMovePx.mu).toFixed(0)}`);
  // 挪开后停顿含挪开动作末端低速蠕动与起步检测滞后，固定偏高约 60ms（同中途停顿 +36ms、滚完到移动 +55ms），按绝对偏差 −20..+80ms 检查。
  const pauseBias = Math.exp(free.aimPauseMs.mu) - FREE_TRUTH.preMovePauseMedian;
  check('挪开后停顿中位≈120ms（固定偏高）', pauseBias > -20 && pauseBias < 80, `${Math.exp(free.aimPauseMs.mu).toFixed(0)}（偏差 ${pauseBias.toFixed(0)}ms）`);
  check('session 拟合 preMove', Math.abs(session.preMove.probability - free.preMoveProbability) < 1e-12 && Math.abs(session.preMove.directionBins.reduce((a, b) => a + b, 0) - 1) < 1e-9);
  const withPre = freeRows.filter(r => r.kind === 'free-task' && r.preMove).map(r => r.id + 100000000), preMoves = moves.filter(r => withPre.includes(r.id));
  check('先挪开的步仍产出瞄准移动样本', preMoves.length >= withPre.length * 0.9, `${preMoves.length}/${withPre.length}`);
  // 帧重采样：库内相邻点间隔中位应≈帧距（原始采样 1ms，合成派发 16.67ms），换成 10ms 也应随之变化。
  const gaps = library => { const all = library.traces.flatMap(trace => trace.points.slice(2, -1).map((p, i) => p[0] - trace.points[i + 1][0])); return stats(all).median; };
  // 点击模式合成数据带 1000Hz 原始采样，可检验重采样到任意帧距；自由操作合成每个事件只有 1 个采样，只能检验 60Hz。
  const lib60 = buildLibrary([data]).library, lib10 = buildLibrary([data], { frameMs: 10 }).library;
  check('回放库按目标帧距重采样', Math.abs(gaps(lib60) - 1000 / 60) < 1.5 && Math.abs(gaps(lib10) - 10) < 1.5 && lib10.source.frameMs === 10 && Math.abs(gaps(freeLibrary) - 1000 / 60) < 1.5, `60Hz 中位 ${gaps(lib60).toFixed(2)}ms，10ms 中位 ${gaps(lib10).toFixed(2)}ms`);
  // 宽目标沿移动方向取宽度：横向进入 225×39 的条目取 225，纵向取 39。
  const pseudoW = moves.map(r => r._trial.target.w);
  check('目标宽度按移动方向取值', pseudoW.every(w => w >= 4 && w <= 60) && pseudoW.some(w => w > 28), `范围 ${Math.min(...pseudoW).toFixed(1)}–${Math.max(...pseudoW).toFixed(1)}`);
}

// ---- human.mjs ----
{
  let rejected = 0;
  for (const bad of [null, [{ tap: '#a' }], [{ click: '#a', wait: 1 }]]) await perform({}, bad).catch(error => { if (error instanceof TypeError) rejected++; });
  check('perform 参数格式错误同步拒绝', rejected === 3);
}
const rect = { left: 300, top: 200, width: 120, height: 40 }, click = sampleClick(profile, rect, { seed: 3 });
check('sampleClick 落点在矩形内', click.x >= 302 && click.x <= 418 && click.y >= 202 && click.y <= 238 && click.dwellMs > 0 && click.pressMs > 0, JSON.stringify(click));
const steps = wheelSteps(profile, 1234, { seed: 4 }), total = steps.reduce((s, step) => s + step.deltaY, 0);
check('wheelSteps 总量为整格且接近期望', total === Math.round(1234 / profile.wheel.notchDelta) * profile.wheel.notchDelta, `${steps.length} 步，总量 ${total}`);
check('wheelSteps 时间单调', steps.every((s, i) => i === 0 || s.timeOffsetMs >= steps[i - 1].timeOffsetMs));
check('wheelSteps 向上为负', wheelSteps(profile, -500, { seed: 1 })[0].deltaY < 0);

for (const r of results) console.log(`${r.pass ? 'PASS' : 'FAIL'} ${r.name}${r.detail ? `：${r.detail}` : ''}`);
console.log(`${results.filter(r => r.pass).length}/${results.length}`);
process.exitCode = results.every(r => r.pass) ? 0 : 1;
