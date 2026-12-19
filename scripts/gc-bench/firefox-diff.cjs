/**
 * 对比 firefox-oracle.cjs 的采集结果，逐分区列出 Firefox 与 Moli 的差异（附 Chromium 值）。
 * 用法：node scripts/gc-bench/firefox-diff.cjs <firefox.json> <moli.json> [chromium.json] [分区名...]
 * 列表类（如 globals）输出数量、双方独有项与共同项顺序一致率；标量逐键比较。
 */
const fs = require('node:fs');
const [ffFile, moliFile, crFile, ...only] = process.argv.slice(2);
const ff = JSON.parse(fs.readFileSync(ffFile, 'utf8'));
const mo = JSON.parse(fs.readFileSync(moliFile, 'utf8'));
const cr = crFile && fs.existsSync(crFile) ? JSON.parse(fs.readFileSync(crFile, 'utf8')) : null;
const short = (v, n = 160) => { const s = typeof v === 'string' ? v : JSON.stringify(v); return s === undefined ? 'undefined' : s.length > n ? s.slice(0, n) + '…' : s; };

/** 比较两个名称列表：数量、独有项、共同项的相对顺序一致率（最长公共子序列近似为逐对比较）。 */
function listDiff(a, b) {
  const sa = new Set(a), sb = new Set(b);
  const onlyA = a.filter(x => !sb.has(x)), onlyB = b.filter(x => !sa.has(x));
  const commonA = a.filter(x => sb.has(x)), commonB = b.filter(x => sa.has(x));
  let same = 0; for (let i = 0; i < commonA.length; i++) if (commonA[i] === commonB[i]) same++;
  return {countFirefox: a.length, countMoli: b.length, onlyFirefox: onlyA, onlyMoli: onlyB, orderMatch: commonA.length ? +(same / commonA.length).toFixed(3) : 1};
}

function compare(section, a, b, c, path = section) {
  if (Array.isArray(a) && Array.isArray(b) && a.every(x => typeof x === 'string') && b.every(x => typeof x === 'string')) {
    const d = listDiff(a, b);
    if (d.onlyFirefox.length || d.onlyMoli.length || d.orderMatch < 1)
      console.log(`  ${path}: FF ${d.countFirefox} / Moli ${d.countMoli}, 顺序一致率 ${d.orderMatch}\n    仅FF(${d.onlyFirefox.length}): ${short(d.onlyFirefox, 400)}\n    仅Moli(${d.onlyMoli.length}): ${short(d.onlyMoli, 400)}`);
    return;
  }
  if (a && b && typeof a === 'object' && typeof b === 'object' && !Array.isArray(a)) {
    for (const k of new Set([...Object.keys(a), ...Object.keys(b)])) compare(section, a[k], b[k], c && c[k], `${path}.${k}`);
    return;
  }
  if (JSON.stringify(a) !== JSON.stringify(b)) console.log(`  ${path}\n    FF:   ${short(a)}\n    Moli: ${short(b)}${c !== undefined ? `\n    CR:   ${short(c)}` : ''}`);
}

console.log(`Firefox: ${ff.version} | Moli: ${mo.version} | Chromium: ${cr ? cr.version : '-'}`);
for (const section of Object.keys(ff.probe)) {
  if (only.length && !only.includes(section)) continue;
  console.log(`\n## ${section}`);
  compare(section, ff.probe[section], mo.probe[section], cr && cr.probe[section]);
}
if (!only.length || only.includes('requests')) {
  console.log('\n## 请求头（名称顺序）');
  for (const r of ff.requests) {
    const m = mo.requests.find(x => x.kind === r.kind);
    const names = h => h.filter((_, i) => i % 2 === 0).join(', ');
    const pairs = h => Object.fromEntries(h.reduce((acc, v, i) => (i % 2 ? acc[acc.length - 1].push(v) : acc.push([v]), acc), []));
    console.log(`  [${r.kind}]\n    FF:   ${names(r.rawHeaders)}\n    Moli: ${m ? names(m.rawHeaders) : '<missing>'}`);
    const fp = pairs(r.rawHeaders), mp = m ? pairs(m.rawHeaders) : {};
    for (const k of ['Accept', 'Accept-Language', 'Accept-Encoding', 'Sec-Fetch-Dest', 'Sec-Fetch-Mode', 'Sec-Fetch-Site', 'Priority', 'Upgrade-Insecure-Requests', 'TE'])
      if ((fp[k] ?? fp[k.toLowerCase()]) !== (mp[k] ?? mp[k.toLowerCase()])) console.log(`      ${k}: FF=${fp[k] ?? fp[k.toLowerCase()]} | Moli=${mp[k] ?? mp[k.toLowerCase()]}`);
  }
}
