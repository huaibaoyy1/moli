/**
 * 由 surface-probe.html 的采集结果与 MDN browser-compat-data（BCD）生成身份 API 差异清单。
 * 用法：node scripts/gc-bench/surface-diff.cjs <firefox.json> <moli.json> <BCD data.json> <输出目录> [safari版本，默认BCD标注的current]
 * 输出：firefox-surface.json（实测原始表面，一接口一行）、FIREFOX_API_DIFF.md、SAFARI_API_DIFF.md。
 * Firefox 清单为实测；Safari 清单由 BCD 推得，准确率用“BCD 预测的 Firefox”对“实测 Firefox”估算并写入文档。
 */
const fs = require('node:fs');
const {join} = require('node:path');
const [ffFile, moFile, bcdFile, outDir, safariArg] = process.argv.slice(2);
const read = f => JSON.parse(fs.readFileSync(f, 'utf8'));
const ffRun = read(ffFile), moRun = read(moFile), ff = ffRun.probe, mo = moRun.probe, bcd = read(bcdFile);
const nm = s => s.slice(0, s.lastIndexOf('|')), sig = s => s.slice(s.lastIndexOf('|') + 1);
const code = list => list.length ? list.map(x => '`' + x + '`').join(' ') : '无';
const names = list => list.map(nm), minus = (a, b) => { const s = new Set(b); return a.filter(x => !s.has(x)); };
fs.mkdirSync(outDir, {recursive: true});

// ---------- 实测 Firefox 原始表面 ----------
const line = o => '{\n' + Object.entries(o).map(([k, v]) => JSON.stringify(k) + ':' + JSON.stringify(v)).join(',\n') + '\n}';
fs.writeFileSync(join(outDir, 'firefox-surface.json'), `{"version":${JSON.stringify(ffRun.version)},"platform":"Linux arm64 headless","collectedAt":${JSON.stringify(ffRun.collectedAt)},\n"globals":${JSON.stringify(ff.window.globals)},\n"interfaces":${line(ff.window.interfaces)},\n"namespaces":${line(ff.window.namespaces)},\n"instances":${JSON.stringify(ff.instances)},\n"css":${JSON.stringify(ff.css)},\n"cssStyle":${JSON.stringify(ff.cssStyle)},\n"worker":{"globals":${JSON.stringify(ff.worker.globals)},\n"interfaces":${line(ff.worker.interfaces)}}}\n`);

/** 比较一个作用域（Window 或 Worker），返回 markdown 片段与统计。 */
function scope(a, b) {
  const ga = names(a.globals), gb = names(b.globals), ia = a.interfaces, ib = b.interfaces;
  const addG = minus(ga, gb), delG = minus(gb, ga), isI = (m, x) => Object.hasOwn(m, x);
  const shared = Object.keys(ia).filter(k => ib[k]); const rows = []; let add = 0, del = 0, changed = 0, order = 0, constant = 0;
  for (const k of shared) {
    const part = [];
    for (const [kind, label] of [['proto', '原型'], ['static', '静态']]) {
      const x = ia[k][kind], y = ib[k][kind], nx = names(x), ny = names(y), plus = minus(nx, ny), less = minus(ny, nx);
      const my = new Map(y.map(s => [nm(s), sig(s)])), all = x.filter(s => my.has(nm(s)) && my.get(nm(s)) !== sig(s)), isConst = s => /=/.test(sig(s)) && sig(s).split('=')[0] === my.get(nm(s)).split('=')[0], consts = all.filter(isConst), diff = all.filter(s => !isConst(s)).map(s => `${nm(s)}(${my.get(nm(s))}→${sig(s)})`);
      if (consts.length > 20) { constant += consts.length; part.push(`${label}常量值不同 ${consts.length} 个（取值见 JSON）`); } else if (consts.length) diff.push(...consts.map(s => `${nm(s)}(${my.get(nm(s))}→${sig(s)})`));
      add += plus.length; del += less.length; changed += diff.length;
      if (kind === 'proto' && nx.filter(n => my.has(n)).join() !== ny.filter(n => nx.includes(n)).join()) order++;
      if (plus.length) part.push(`${label}补：${code(plus)}`); if (less.length) part.push(`${label}删：${code(less)}`); if (diff.length) part.push(`${label}改：${code(diff)}`);
    }
    if (ia[k].parent !== ib[k].parent) part.push(`父接口：\`${ib[k].parent}\` → \`${ia[k].parent}\``);
    if (ia[k].length !== ib[k].length) part.push(`构造器 length：${ib[k].length} → ${ia[k].length}`);
    if (part.length) rows.push(`- **${k}**：${part.join('；')}`);
  }
  const gm = new Map(b.globals.map(s => [nm(s), sig(s)])), gd = a.globals.filter(s => gm.has(nm(s)) && gm.get(nm(s)) !== sig(s)).map(s => `${nm(s)}(${gm.get(nm(s))}→${sig(s)})`);
  return {addG, delG, rows, gd, stat: {shared: shared.length, changedInterfaces: rows.length, add, del, changed, order, constant}, addI: addG.filter(x => isI(ia, x)), addO: addG.filter(x => !isI(ia, x)), delI: delG.filter(x => isI(ib, x)), delO: delG.filter(x => !isI(ib, x))};
}
const win = scope(ff.window, mo.window), wrk = scope(ff.worker, mo.worker);

// ---------- BCD ----------
const num = v => String(v).split('.').map(Number), le = (a, b) => { const x = num(a), y = num(b); for (let i = 0; i < 3; i++) { if ((x[i] || 0) !== (y[i] || 0)) return (x[i] || 0) < (y[i] || 0); } return true; };
const current = b => Object.entries(bcd.browsers[b].releases).find(([, r]) => r.status === 'current')[0];
/** BCD 条目在指定版本是否默认可用：忽略需开关、带前缀/别名的记录；无数据返回 null。 */
function has(node, browser, version) {
  const raw = node && node.__compat && node.__compat.support[browser]; if (!raw) return null;
  let unknown = false;
  for (const s of [].concat(raw)) {
    if (s.flags || s.prefix || s.alternative_name) continue; const v = s.version_added;
    if (v === null || v === undefined) { unknown = true; continue; } if (v === false || v === 'preview') continue;
    const from = v === true ? '0' : String(v).replace('≤', ''); if (!le(from, version)) continue;
    const gone = s.version_removed; if (gone && gone !== true && le(String(gone).replace('≤', ''), version)) continue; if (gone === true) continue;
    return true;
  }
  return unknown ? null : false;
}
const GLOBAL_NODE = bcd.api.Window, SKIP = /^(__compat|constructor)$/;
/** 将 BCD 预测与 Moli 现有表面比较；只判断 BCD 有记录的名字，其余归入 unknown。 */
function predict(browser, version, base) {
  const r = {addI: [], delI: [], addM: {}, delM: {}, unknownI: [], notWindow: [], checked: 0};
  for (const k of new Set([...Object.keys(bcd.api), ...Object.keys(base.interfaces)])) {
    const node = bcd.api[k] || (bcd.javascript.builtins[k]), mine = base.interfaces[k]; const s = has(node, browser, version);
    if (s === null) { if (mine) r.unknownI.push(k); continue; }
    if (/Event$/.test(k) === false && /^[a-z]/.test(k)) continue;
    if (s && !mine) { if (has(node, 'chrome', '154') === true && !mo.window.interfaces[k]) r.notWindow.push(k); else r.addI.push(k); continue; } if (!s && mine) { r.delI.push(k); continue; } if (!mine) continue;
    const have = new Set(names([...mine.proto, ...mine.static])); if (k === 'Window') names(base.globals).forEach(x => have.add(x));
    for (const [m, sub] of Object.entries(node)) {
      if (SKIP.test(m) || m === k || !sub.__compat || /_(event|permission)$|[^\w@]|_/.test(m) && !/^@@/.test(m)) continue;
      const key = m.replace(/_static$/, ''), t = has(sub, browser, version); if (t === null) continue; r.checked++;
      if (t && !have.has(key)) (r.addM[k] ??= []).push(key); if (!t && have.has(key)) (r.delM[k] ??= []).push(key);
    }
  }
  return r;
}
// 准确率：对真实 Firefox 表面检验 BCD，预测与实测不符即为误差。
const ffVer = (ffRun.version.match(/(\d+)\./) || [])[1], audit = predict('firefox', ffVer, ff.window);
const wrongM = Object.values({...audit.addM}).flat().length + Object.values(audit.delM).flat().length, wrongI = audit.addI.length + audit.delI.length;
const safariVer = safariArg || current('safari'), sf = predict('safari', safariVer, mo.window);
const head = `> 由 \`scripts/gc-bench/surface-diff.cjs\` 生成，不要手改。Firefox：${ffRun.version}（Linux arm64 无头，${ffRun.collectedAt.slice(0, 10)}）；Moli：默认 Chrome 154 身份；BCD ${bcd.__meta.version}。\n`;
const legend = '\n标记：`名称(旧→新)` 中 m=方法、g=只读访问器、a=可写访问器、v=数据；e=可枚举、w=可写、c=可配置；方法后的数字是 `length`，`=` 后是常量值。`@@x` 为 `Symbol.x`。\n';
const sec = (w, t) => `\n## ${t}\n\n统计：共有接口 ${w.stat.shared} 个，其中 ${w.stat.changedInterfaces} 个成员不同；要补成员 ${w.stat.add}、要删 ${w.stat.del}、类型或描述符不同 ${w.stat.changed}（另有常量值不同 ${w.stat.constant}）；原型成员顺序不同的接口 ${w.stat.order} 个。\n\n### 要新增的接口（${w.addI.length}）\n\n${code(w.addI)}\n\n### 要新增的其他全局（${w.addO.length}）\n\n${code(w.addO)}\n\n### 不该出现的接口（${w.delI.length}）\n\n${code(w.delI)}\n\n### 不该出现的其他全局（${w.delO.length}）\n\n（\`huaibao\` 按用户决定保留，不隐藏。）\n\n${code(w.delO)}\n\n### 全局描述符不同（${w.gd.length}）\n\n${code(w.gd)}\n\n### 共有接口的成员差异\n\n${w.rows.join('\n')}\n`;
fs.writeFileSync(join(outDir, 'FIREFOX_API_DIFF.md'), `# Firefox 162 与 Moli 的 API 表面差异（实测）\n\n${head}${legend}\n成员的准确顺序、新增接口的完整成员见同目录 \`firefox-surface.json\`。\n\n**平台提醒**：以下 ${audit.addI.length} 个接口在 BCD 中标为 Firefox 支持，但本次 Linux arm64 无头环境没有；Windows 版是否存在须真机确认：${code(audit.addI)}\n${sec(win, 'Window')}${sec(wrk, 'Dedicated Worker')}\n## CSS\n\n- 计算样式属性：要补 ${minus(ff.css, mo.css).length} 个 ${code(minus(ff.css, mo.css))}；不该有 ${minus(mo.css, ff.css).length} 个 ${code(minus(mo.css, ff.css))}\n- \`style\` 对象可枚举名：Firefox ${ff.cssStyle.length} 个，Moli ${mo.cssStyle.length} 个，完整列表见 JSON 的 \`cssStyle\`。\n`);
const per = o => Object.entries(o).sort().map(([k, v]) => `- **${k}**：${code(v)}`).join('\n') || '无';
fs.writeFileSync(join(outDir, 'SAFARI_API_DIFF.md'), `# Safari ${safariVer} 与 Moli 的 API 表面差异（由 MDN 兼容数据推得，非真机）\n\n${head}\n**可信度**：用同一方法预测 Firefox ${ffVer} 并与实测比较，接口误差 ${wrongI} 个，成员检查 ${audit.checked} 项、误差 ${wrongM} 项（${(100 - wrongM / audit.checked * 100).toFixed(1)}% 一致）。Safari 的误差没有真机可验证。已知的一类误报：\`Event.isTrusted\`、\`Error.cause\` 这类实例自有属性不在原型上，会被列为“要补”，动手前先核对 Moli 的实例。\n\n**查不到的内容**：成员顺序、描述符、\`webkit*\` 非标准成员、常量、Worker 表面、CSS 属性列表；这些必须用 \`surface-probe.html\` 在 Mac 上采集。\n\n## 要新增的接口（${sf.addI.length}）\n\n${code(sf.addI)}\n\n## 不该出现的接口（${sf.delI.length}）\n\n${code(sf.delI)}\n\n## 共有接口要补的成员（${Object.values(sf.addM).flat().length}）\n\n${per(sf.addM)}\n\n## 共有接口不该有的成员（${Object.values(sf.delM).flat().length}）\n\n${per(sf.delM)}\n\n## 两边都不在 Window 上、已排除的名字（${sf.notWindow.length}）\n\n多为 WebGL 扩展、Worker 或 Service Worker 专有接口：${code(sf.notWindow)}\n\n## 没有兼容数据、无法判断的接口（${sf.unknownI.length}）\n\n${code(sf.unknownI)}\n`);
console.log(JSON.stringify({window: win.stat, addI: win.addI.length, addO: win.addO.length, delI: win.delI.length, delO: win.delO.length, gd: win.gd.length, worker: wrk.stat, wAdd: wrk.addG.length, wDel: wrk.delG.length}, null, 1));
console.log('BCD 检验', {ffVer, checked: audit.checked, wrongM, wrongI, addI: audit.addI, delI: audit.delI.slice(0, 30)});
console.log('Safari', safariVer, {addI: sf.addI.length, delI: sf.delI.length, addM: Object.values(sf.addM).flat().length, delM: Object.values(sf.delM).flat().length, unknown: sf.unknownI.length});
