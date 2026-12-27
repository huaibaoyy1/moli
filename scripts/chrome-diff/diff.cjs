/**
 * 比较 run.cjs 的两份结果。用法：node scripts/chrome-diff/diff.cjs <chrome.json> <moli.json> [--same-version <旧Chrome.json>] [--max 60]
 * 普通用例按名字逐项比较；--page 录制按顺序比较，只报第一处不同及前后文。有差异时退出码为 1。
 */
const fs = require('node:fs'), [a, b, ...rest] = process.argv.slice(2), opt = {};
for (let i = 0; i < rest.length; i += 2) opt[rest[i].replace(/^--/, '')] = rest[i + 1];
const read = f => JSON.parse(fs.readFileSync(f, 'utf8')), C = read(a), M = read(b), O = opt['same-version'] ? read(opt['same-version']) : null, max = Number(opt.max || 60);
console.log(`Chrome：${C.version}\nMoli：${M.version}${M.hook ? '（已装 hook ' + M.hook + '）' : ''}`);
let total = 0; const seen = new Set();
for (const env of new Set([...Object.keys(C.results), ...Object.keys(M.results)])) {
  const wantAll = C.results[env] || (M.results[env].steps ? {steps: []} : {});
  let want = wantAll, have = M.results[env] || {};
  if (want.steps) {
    const count = l => { const m = new Map(); for (const x of l || []) m.set(x, (m.get(x) || 0) + 1); return m; }, ci = count(want.internal), mi = count(have.internal);
    for (const k of new Set([...ci.keys(), ...mi.keys()])) if (ci.get(k) !== mi.get(k)) { total++; console.log(`引擎自身的可见调用 ${k}：Chrome ${ci.get(k) || 0} 次，Moli ${mi.get(k) || 0} 次`); }
    want = want.steps; have = have.steps || [];
    // 只有列号不同的步骤不算分叉，单独计数；否则内联脚本的列号差异会挡住后面真正的分叉。
    const line = x => x.replace(/(:\d+):\d+(\)?)$/, '$1$2'); let i = 0, column = 0;
    while (i < want.length && i < have.length && line(want[i]) === line(have[i])) { if (want[i] !== have[i]) { if (!column) console.log(`仅源码列号不同，例如第 ${i + 1} 步：\n   Chrome ${want[i]}\n   Moli   ${have[i]}`); column++; } i++; }
    if (column) { total++; console.log(`${env}：共 ${column} 步只有列号不同`); }
    if (i === want.length && i === have.length) { console.log(`${env}：${i} 步的内容与顺序全部相同`); continue; }
    total++; console.log(`\n第一处不同在第 ${i + 1} 步（Chrome 共 ${want.length} 步，Moli 共 ${have.length} 步）`);
    for (let k = Math.max(0, i - 3); k < i; k++) console.log('   相同   ' + want[k]);
    for (let k = i; k < i + 3; k++) console.log(`   Chrome ${want[k] ?? '（已结束）'}`); for (let k = i; k < i + 3; k++) console.log(`   Moli   ${have[k] ?? '（已结束）'}`);
    continue;
  }
  // 旧版 Chrome 与 Moli 相同的项是版本差异，不算 Moli 的问题。
  const old = O?.results[env] || {}, names = [...new Set([...Object.keys(want), ...Object.keys(have)])];
  const bad = names.filter(n => want[n] !== have[n]), version = bad.filter(n => O && old[n] === have[n]), real = bad.filter(n => !version.includes(n));
  total += real.length; console.log(`\n== ${env}：共 ${names.length} 项，不同 ${real.length} 项${O ? `，另有 ${version.length} 项只是版本差异` : ''}`);
  for (const n of real) { const key = JSON.stringify([n, want[n], have[n]]); if (seen.has(key)) continue; seen.add(key); if (seen.size <= max) console.log(`* ${n}\n   Chrome ${want[n] ?? '（没有这一项）'}\n   Moli   ${have[n] ?? '（没有这一项）'}`); }
}
console.log(`\n合计不同 ${total} 项${seen.size ? `，去重后 ${seen.size} 项` : ''}`); process.exit(total ? 1 : 0);
