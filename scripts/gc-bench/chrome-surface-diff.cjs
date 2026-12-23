/**
 * 对比真 Chrome 与 Moli 默认身份的 API 表面，生成待修清单。
 * 用法：node scripts/gc-bench/chrome-surface-diff.cjs <chrome的surface.json> <moli的surface.json> <输出.md>
 * 输入均由 PROBE_HTML=surface-probe.html 的 firefox-oracle.cjs 采集；Chrome 应使用正式版而非 Chrome for Testing（后者带实验接口）。
 */
const fs = require('node:fs');
const [chromeFile, moliFile, outFile] = process.argv.slice(2), read = f => JSON.parse(fs.readFileSync(f, 'utf8'));
const cRun = read(chromeFile), C = cRun.probe, M = read(moliFile).probe;
const nm = s => s.slice(0, s.lastIndexOf('|')), sig = s => s.slice(s.lastIndexOf('|') + 1), minus = (a, b) => { const s = new Set(b); return a.filter(x => !s.has(x)); };
const code = list => list.length ? list.map(x => '`' + x + '`').join(' ') : '无';
/** 按最长递增子序列求需要移动的成员，避免一个成员错位被算成整段错位。 */
function moved(want, have) {
  const pos = new Map(have.map((n, i) => [n, i])), names = want.filter(n => pos.has(n)), tails = [], prev = [];
  names.forEach((n, i) => { const v = pos.get(n); let lo = 0, hi = tails.length; while (lo < hi) { const m = lo + hi >> 1; pos.get(names[tails[m]]) < v ? lo = m + 1 : hi = m; } prev[i] = lo ? tails[lo - 1] : -1; tails[lo] = i; });
  const keep = new Set(); for (let i = tails.at(-1) ?? -1; i >= 0; i = prev[i]) keep.add(names[i]); return names.filter(n => !keep.has(n));
}
function scope(title, c, m) {
  const cg = c.globals.map(nm), mg = m.globals.map(nm), map = new Map(m.globals.map(s => [nm(s), sig(s)]));
  const desc = c.globals.filter(s => map.has(nm(s)) && map.get(nm(s)) !== sig(s)).map(s => `${nm(s)}(${map.get(nm(s))}→${sig(s)})`);
  const rows = [], order = {}; let add = 0, del = 0, consts = 0;
  for (const [k, want] of Object.entries(c.interfaces)) {
    const have = m.interfaces[k]; if (!have) continue; const part = [];
    for (const [kind, label] of [['proto', '原型'], ['static', '静态']]) {
      const x = want[kind], y = have[kind], my = new Map(y.map(s => [nm(s), sig(s)])), plus = minus(x.map(nm), y.map(nm)), less = minus(y.map(nm), x.map(nm));
      const diff = x.filter(s => my.has(nm(s)) && my.get(nm(s)) !== sig(s)), num = diff.filter(s => /=/.test(sig(s)) && /=/.test(my.get(nm(s)))), rest = diff.filter(s => !num.includes(s));
      add += plus.length; del += less.length; consts += num.length;
      if (plus.length) part.push(`${label}补 ${code(plus)}`); if (less.length) part.push(`${label}删 ${code(less)}`); if (rest.length) part.push(`${label}改 ${code(rest.map(s => `${nm(s)}(${my.get(nm(s))}→${sig(s)})`))}`); if (num.length) part.push(`${label}常量值错 ${num.length} 个`);
      if (kind === 'proto') { const mv = moved(x.map(nm), y.map(nm)); if (mv.length) (order[mv.every(n => /^@@|^constructor$/.test(n)) ? `仅 ${[...new Set(mv)].sort().join('、')}` : '普通成员'] ??= []).push(mv.every(n => /^@@|^constructor$/.test(n)) ? k : `${k}(${mv.join(',')})`); }
    }
    if (want.parent !== have.parent) part.push(`父接口 ${have.parent}→${want.parent}`); if (want.length !== have.length) part.push(`构造器 length ${have.length}→${want.length}`);
    if (part.length) rows.push(`- **${k}**：${part.join('；')}`);
  }
  const mvG = moved(cg, mg), lack = minus(cg, mg), extra = minus(mg, cg); console.log(title, {缺: lack.length, 多: extra.length, 全局描述符: desc.length, 需移动: mvG.length, 成员缺: add, 成员多: del, 常量错: consts, 顺序: Object.values(order).flat().length});
  return `\n## ${title}\n\nChrome ${cg.length} 个全局，Moli ${mg.length} 个。\n\n### 缺少的全局（${lack.length}）\n\n${code(lack)}\n\n### 多出的全局（${extra.length}）\n\n${code(extra)}\n\n### 全局描述符不同（${desc.length}）\n\n${code(desc)}\n\n### 全局顺序\n\n${mvG.length} 个全局需要移动才能与 Chrome 一致（共有 ${cg.length - lack.length} 个）。准确顺序重跑采集取得。\n\n### 共有接口成员（缺 ${add}、多 ${del}、常量值错 ${consts}）\n\n${rows.join('\n')}\n\n### 原型成员顺序不同\n\n${Object.entries(order).map(([k, v]) => `- ${k}（${v.length}）：${code(v)}`).join('\n')}\n`;
}
const gl = ['WebGLRenderingContext', 'WebGL2RenderingContext'].map(k => { const v = s => +sig(s).split('=')[1], have = new Map(M.window.interfaces[k].static.map(s => [nm(s), v(s)])); const bad = C.window.interfaces[k].static.filter(s => sig(s).includes('=') && have.get(nm(s)) !== v(s)); return `\n### ${k}（${bad.length}）\n\n${code(bad.map(s => `${nm(s)}=${v(s)}`))}\n`; });
fs.writeFileSync(outFile, `# Moli 默认身份与真 Chrome 的 API 表面差异

> 由 \`scripts/gc-bench/chrome-surface-diff.cjs\` 生成，不要手改。Chrome：${cRun.version}（Linux arm64 正式版，有界面，${cRun.collectedAt.slice(0, 10)}）。

标记：\`名称(Moli→Chrome)\`；m=方法、g=只读访问器、a=可写访问器、v=数据；e=可枚举、w=可写、c=可配置；方法后的数字是 \`length\`，\`=\` 后是常量值。

**平台提醒**：对照物是 Linux 版。\`Bluetooth*\`、\`navigator.bluetooth/share/canShare\` 等在 Windows 上可能存在，删除前必须用 Windows 真机确认。\`huaibao\` 是项目入口，按用户决定保留。
${scope('Window', C.window, M.window)}${scope('Dedicated Worker', C.worker, M.worker)}
## 计算样式属性

- 缺少（${minus(C.css, M.css).length}）：${code(minus(C.css, M.css))}
- 多出（${minus(M.css, C.css).length}）：${code(minus(M.css, C.css))}

## WebGL 常量正确值（当前写成 0 的项）
${gl.join('')}`);
