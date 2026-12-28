/**
 * 比较 run.cjs 的两份结果。用法：node scripts/chrome-diff/diff.cjs <chrome.json> <moli.json> [--same-version <旧Chrome.json>] [--max 60]
 * 按用例名逐项比较，有差异时退出码为 1。
 */
const fs = require('node:fs'), [a, b, ...rest] = process.argv.slice(2), opt = {};
for (let i = 0; i < rest.length; i += 2) opt[rest[i].replace(/^--/, '')] = rest[i + 1];
const read = f => JSON.parse(fs.readFileSync(f, 'utf8')), C = read(a), M = read(b), O = opt['same-version'] ? read(opt['same-version']) : null, max = Number(opt.max || 60);
console.log(`Chrome：${C.version}\nMoli：${M.version}${M.hook ? '（已装 hook ' + M.hook + '）' : ''}`);
let total = 0; const seen = new Set();
for (const [env, want] of Object.entries(C.results)) {
  const have = M.results[env] || {};
  // 旧版 Chrome 与 Moli 相同的项是版本差异，不算 Moli 的问题。
  const old = O?.results[env] || {}, names = [...new Set([...Object.keys(want), ...Object.keys(have)])];
  const bad = names.filter(n => want[n] !== have[n]), version = bad.filter(n => O && old[n] === have[n]), real = bad.filter(n => !version.includes(n));
  total += real.length; console.log(`\n== ${env}：共 ${names.length} 项，不同 ${real.length} 项${O ? `，另有 ${version.length} 项只是版本差异` : ''}`);
  for (const n of real) { const key = JSON.stringify([n, want[n], have[n]]); if (seen.has(key)) continue; seen.add(key); if (seen.size <= max) console.log(`* ${n}\n   Chrome ${want[n] ?? '（没有这一项）'}\n   Moli   ${have[n] ?? '（没有这一项）'}`); }
}
console.log(`\n合计不同 ${total} 项${seen.size ? `，去重后 ${seen.size} 项` : ''}`); process.exit(total ? 1 : 0);
