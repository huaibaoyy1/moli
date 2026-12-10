/**
 * analyze.mjs 自检（S362 验收）：用 synthetic.mjs 生成参数已知的录制，检查分析能否还原参数。
 * 用法：node scripts/mouse-calibration/selftest.mjs；全部通过退出码 0，否则逐项打印失败并退出 1。不写任何文件。
 */
import { synthesize, TRUTH } from './synthetic.mjs';
import { analyzeTrial, summarize, validate, compare, ks } from './analyze.mjs';

const { data, truth } = synthesize({ trials: 400, seed: 7 });
const rows = data.trials.map(analyzeTrial), summary = summarize(rows), byId = new Map(truth.map(t => [t.id, t]));
const ok = rows.filter(row => row.ok), results = [];
/** 记录一项检查；actual 为实测，pass 为是否通过。 */
const check = (name, actual, pass, expect) => results.push({ name, actual, expect, pass: Boolean(pass) });
const near = (value, target, ratio) => Number.isFinite(value) && Math.abs(value - target) <= Math.abs(target) * ratio;

check('结构校验通过', validate(data).length, validate(data).length === 0, 0);
check('参与统计的试次', ok.length, ok.length >= 390, '≥390/400');
check('原始采样间隔中位 ms', summary.events.rawInterval.median, near(summary.events.rawInterval.median, 1, 0.2), '1±20%');
check('派发间隔中位 ms', summary.events.dispatchInterval.median, near(summary.events.dispatchInterval.median, TRUTH.frameMs, 0.06), '16.7±6%');
check('每事件合并条数中位', summary.events.coalescedPerEvent.median, summary.events.coalescedPerEvent.median >= 4, '≥4');
check('Fitts b', summary.fitts?.b, near(summary.fitts?.b, TRUTH.b, 0.25), `${TRUTH.b}±25%（检测阈值会截掉速度很低的起止段，MT 系统性偏短）`);
check('Fitts R²', summary.fitts?.r2, summary.fitts?.r2 > 0.8, '>0.8');
const overshootAgree = ok.filter(row => row.overshoot === byId.get(row.id).overshoot).length / ok.length;
check('过冲判定与真值一致率', overshootAgree, overshootAgree >= 0.9, '≥0.9');
const leftAgree = ok.filter(row => (row.deviationRatio > 0) === byId.get(row.id).left).length / ok.length;
check('弯曲方向与真值一致率', leftAgree, leftAgree >= 0.85, '≥0.85');
const devTruth = truth.map(t => Math.abs(t.deviation)).sort((a, b) => a - b)[truth.length >> 1];
check('侧偏比中位', summary.absDeviationRatio.median, near(summary.absDeviationRatio.median, devTruth, 0.3), `${devTruth.toFixed(3)}±30%`);
check('按住时长中位 ms', summary.press.median, near(summary.press.median, TRUTH.pressMedian, 0.1), `${TRUTH.pressMedian}±10%`);
check('停留时间中位 ms', summary.dwell.median, near(summary.dwell.median, TRUTH.dwellMedian, 0.3), `${TRUTH.dwellMedian}±30%（arrival 检测提前会让停留偏长）`);
check('落点散布 x/W', summary.landingSdRatio.x, near(summary.landingSdRatio.x, TRUTH.landingSd, 0.2), `${TRUTH.landingSd}±20%`);
check('KS 自身为 0', ks([1, 2, 3], [1, 2, 3]), ks([1, 2, 3], [1, 2, 3]) === 0, 0);
check('KS 完全分离为 1', ks([1, 2], [5, 6]), ks([1, 2], [5, 6]) === 1, 1);
const comparison = compare(rows, data.trials);
check('基线对比生成合成试次', comparison.rows.length, comparison.rows.length >= ok.length * 0.95, '≥95%');

for (const r of results) console.log(`${r.pass ? 'PASS' : 'FAIL'} ${r.name}：${typeof r.actual === 'number' ? Number(r.actual.toPrecision(4)) : r.actual}（期望 ${r.expect}）`);
process.exitCode = results.every(r => r.pass) ? 0 : 1;
