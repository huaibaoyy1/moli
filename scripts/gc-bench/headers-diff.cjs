/**
 * 逐请求对比 h2-headers-capture.cjs 的两份结果：头名（含大小写）、顺序与取值。
 * 用法：node scripts/gc-bench/headers-diff.cjs <chrome.json> <moli.json>
 * 身份相关值（UA、平台、品牌、端口）不比较；同名请求按出现顺序配对。有差异时退出码仍为 0，由人工判断是否属已登记缺口。
 */
const fs = require('node:fs'); const [a, b] = process.argv.slice(2).map(f => JSON.parse(fs.readFileSync(f, 'utf8')));
const pairs = r => r.headers.reduce((o, h, i) => (i % 2 || o.push([h, r.headers[i + 1]]), o), []).filter(([n]) => n[0] !== ':');
const ignore = /^(host|user-agent|sec-ch-ua|sec-ch-ua-platform|referer|origin|content-length)$/i; const queue = [...b.requests]; let same = 0, total = 0;
for (const r of a.requests) {
  const i = queue.findIndex(x => x.name === r.name && x.method === r.method); if (i < 0) { console.log(`缺请求 ${r.method} ${r.name}`); continue; }
  total++; const x = pairs(r), y = pairs(queue.splice(i, 1)[0]), nx = x.map(p => p[0]), ny = y.map(p => p[0]), m = new Map(y), out = [];
  const lack = nx.filter(n => !ny.includes(n)), extra = ny.filter(n => !nx.includes(n)), value = x.filter(([n, v]) => m.has(n) && m.get(n) !== v && !ignore.test(n)).map(([n, v]) => `${n}: Chrome=${v} Moli=${m.get(n)}`);
  if (lack.length) out.push('少 ' + lack.join()); if (extra.length) out.push('多 ' + extra.join()); if (value.length) out.push('值 ' + value.join(' ; '));
  if (nx.filter(n => ny.includes(n)).join() !== ny.filter(n => nx.includes(n)).join()) out.push(`顺序 Chrome=${nx.join()} Moli=${ny.join()}`);
  if (out.length) console.log(`${r.method} ${r.name}: ${out.join(' | ')}`); else same++;
}
console.log(`${same}/${total} 个请求完全一致`);
