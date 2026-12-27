/**
 * 全量记号对照：Chrome 和 Moli 跑同一个本地网页，记录每个 JS 操作的值，自动报告不同的地方。
 *
 *   node scripts/chrome-diff/marks.cjs --page <本地网页.html> --chrome <chrome可执行文件> --moli <SDK目录> --out <输出目录>
 *
 * 可选：--hook <hook.js> 只装到 Moli；--no-replay 不做“纠正后继续”；--real-time 不固定时间与随机数；--timeout <秒>（默认 120）。
 * Chrome 会跑两遍，自己两遍都不一样的位置算不稳定，不计入差异。有差异时退出码为 1，运行失败为 2。
 */
if (!process.execArgv.includes('--expose-internals')) { const r = require('node:child_process').spawnSync(process.execPath, ['--expose-internals', '--no-warnings', __filename, ...process.argv.slice(2)], {stdio: 'inherit'}); process.exit(r.status ?? 2); }
const http = require('node:http'), fs = require('node:fs'), path = require('node:path'), {createHash} = require('node:crypto');
const {instrument} = require('./instrument.cjs'), {compare, lines} = require('./marks-compare.cjs'), {launch, inject, withTimeout} = require('./launch.cjs');
const opt = {}, args = process.argv.slice(2); for (let i = 0; i < args.length; i++) { const k = args[i].replace(/^--/, ''); if (/^(no-replay|real-time)$/.test(k)) opt[k] = true; else opt[k] = args[++i]; }
if (!opt.page || !opt.chrome || !opt.moli || !opt.out) { console.error('用法见文件头'); process.exit(2); }
const pageFile = path.resolve(opt.page), root = path.dirname(pageFile), out = path.resolve(opt.out); fs.mkdirSync(out, {recursive: true});
const TYPES = {'.html': 'text/html', '.htm': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript', '.css': 'text/css', '.json': 'application/json', '.svg': 'image/svg+xml', '.png': 'image/png', '.jpg': 'image/jpeg', '.gif': 'image/gif', '.webp': 'image/webp', '.woff2': 'font/woff2', '.wasm': 'application/wasm'};

/** 同一份代码在各次运行里用同一组编号，日志才能直接比。 */
const units = new Map(), unitList = []; let nextSite = 1; const skipped = new Map();
function mark(name, src) {
  const key = name + '\0' + src; if (units.has(key)) return units.get(key);
  let u; try { u = instrument(src, nextSite); u.name = name; u.base = nextSite; nextSite += u.sites.length; unitList.push(u); } catch (e) { if (!name.startsWith('eval')) skipped.set(name, e.message); u = {code: src, failed: true}; }
  units.set(key, u); return u;
}
const RUNTIME = '<script src="/__m/runtime.js"></script>', shaName = (kind, s) => `${kind}:${createHash('sha1').update(s).digest('hex').slice(0, 8)}`;
/** 处理 HTML 里的内联脚本；带 integrity 的外部脚本内容已变，去掉校验。 */
const markHtml = (name, html) => { let n = 0; return html.replace(/<script\b([^>]*)>([\s\S]*?)<\/script>/gi, (all, attrs, body) => { n++; if (/\bsrc\s*=/i.test(attrs)) return all.replace(/\sintegrity\s*=\s*("[^"]*"|'[^']*'|[^\s>]+)/i, ''); const type = /\btype\s*=\s*["']?([^"'\s>]*)/i.exec(attrs)?.[1] || ''; if (!body.trim() || !/^$|javascript|^module$/i.test(type)) return all; return `<script${attrs}>${mark(`${name} 第${n}个脚本`, body).code.replace(/<\/script/gi, '<\\/script')}</script>`; }); };
const prelude = src => /^\s*(import|export)\b/m.test(src) ? `import "${base}/__m/runtime.js";` : `importScripts("${base}/__m/runtime.js");`;

let run, base, port = 0;
const realmFile = name => path.join(out, `${run.name}.${name.replace(/[^\w.#-]+/g, '_')}.log`);
const server = http.createServer((req, res) => {
  const url = new URL(req.url, 'http://x'), send = (type, body) => { res.setHeader('content-type', type + '; charset=utf-8'); res.end(body); };
  if (url.pathname === '/__m/runtime.js') return send(TYPES['.js'], fs.readFileSync(path.join(__dirname, 'marks-runtime.js')));
  if (url.pathname.startsWith('/__m/')) {
    res.setHeader('access-control-allow-origin', '*'); const parts = [];
    return void req.on('data', c => parts.push(c)).on('end', () => {
      const body = Buffer.concat(parts), text = () => body.toString('utf8'), realm = url.searchParams.get('realm');
      switch (url.pathname.slice(5)) {
        case 'hello': { const h = JSON.parse(text()), label = h.worker ? 'worker ' + (h.href || h.path) : 'page', n = (run.count[label] = (run.count[label] || 0) + 1), name = n > 1 ? `${label}#${n}` : label; const file = realmFile(name); run.realms[name] = file; fs.writeFileSync(file, ''); return send(TYPES['.json'], JSON.stringify({realm: encodeURIComponent(name), replay: !!(run.replay && run.replay[name]), unstable: run.noise[name] ? run.noise[name].values.map(v => v.site) : [], fixed: !opt['real-time']})); }
        case 'log': fs.appendFileSync(run.realms[realm], body); return res.end();
        case 'expect': { const it = run.readers[realm] ??= lines(run.replay[realm]), part = []; for (let i = 0; i < 50000; i++) { const l = it.next(); if (l.done) break; part.push(l.value); } return send('text/plain', part.join('\n')); }
        case 'code': { const kind = url.searchParams.get('kind'), src = text(); if (kind === 'function') { const u = mark(shaName(kind, src), '(' + src + ')'); return send('text/plain', u.failed ? '' : u.code.slice(1, -1)); } const u = mark(shaName(kind, src), src); return send('text/plain', kind === 'worker' ? prelude(src) + u.code : u.failed ? '' : u.code); }
        case 'source': { const t = text(); for (const u of unitList) { const o = u.toOriginal(t); if (o !== null) return send('text/plain', o); } return res.end(); }
        case 'html': return send('text/plain', markHtml('document.write', text()));
        case 'done': res.end(); return run.done();
      }
      res.statusCode = 404; res.end();
    });
  }
  let file = path.resolve(root, '.' + decodeURIComponent(url.pathname)); if (url.pathname === '/') file = pageFile;
  if (file !== pageFile && !file.startsWith(root + path.sep) || !fs.existsSync(file) || !fs.statSync(file).isFile()) { run.missing.add(url.pathname); res.statusCode = 404; return res.end(); }
  const type = TYPES[path.extname(file).toLowerCase()] || 'application/octet-stream', name = path.relative(root, file).split(path.sep).join('/');
  if (type === 'text/html') return send(type, inject(markHtml(name, fs.readFileSync(file, 'utf8')), RUNTIME));
  if (type === 'text/javascript') { const src = fs.readFileSync(file, 'utf8'), c = mark(name, src).code; return send(type, /worker$/.test(req.headers['sec-fetch-dest'] || '') ? prelude(src) + c : c); }
  res.setHeader('content-type', type); res.end(fs.readFileSync(file));
});

/** 跑一遍，返回各个执行环境的日志文件。端口固定，两边地址相同。 */
async function once(name, engine, target, replay, noise = {}) {
  let finish; const ended = new Promise(r => { finish = r; }); run = {name, count: {}, realms: {}, readers: {}, missing: new Set(), replay, noise, done: () => finish()};
  const side = await launch(engine, target, engine === 'moli' ? opt.hook : null), result = run; result.version = side.version;
  try { const t = Date.now(); await side.open(base + '/'); await withTimeout(ended, Number(opt.timeout || 120) * 1000, name); result.ms = Date.now() - t; } catch (e) { result.error = e.message; } finally { await side.close(); }
  return result;
}

const siteOf = id => { let lo = 0, hi = unitList.length - 1; while (lo < hi) { const m = (lo + hi + 1) >> 1; unitList[m].base <= id ? lo = m : hi = m - 1; } const u = unitList[lo]; return u && id >= u.base ? [u, u.sites[id - u.base]] : null; };
const where = id => { const f = siteOf(id); if (!f) return '（日志已结束）'; const [u, [line, col, kind, s, e]] = f, code = u.src.slice(s, e).replace(/\s+/g, ' '); return `${u.name}:${line}:${col} ${/^(进入函数|捕获异常)$/.test(kind) ? kind : '`' + (code.length > 90 ? code.slice(0, 90) + '…' : code) + '`'}`; };
const cut = s => s.length > 220 ? s.slice(0, 220) + '…' : s;

(async () => {
  await new Promise(r => server.listen(port, '127.0.0.1', r)); base = `http://127.0.0.1:${server.address().port}`;
  const c1 = await once('chrome1', 'chrome', opt.chrome), c2 = await once('chrome2', 'chrome', opt.chrome);
  const selfDiff = {}; for (const n in c1.realms) if (c2.realms[n]) selfDiff[n] = compare(c1.realms[n], c2.realms[n]);
  const m = await once('moli', 'moli', opt.moli, opt['no-replay'] ? null : c1.realms, selfDiff); server.close(); server.closeAllConnections();
  const report = [], say = s => report.push(s); let total = 0;
  say(`# 全量记号对照\n\n- 网页：${pageFile}\n- Chrome：${c1.version}\n- Moli：${m.version}${opt.hook ? `，已装 hook ${opt.hook}` : ''}\n- 用时：Chrome ${c1.ms} 毫秒，Moli ${m.ms} 毫秒`);
  for (const r of [c1, c2, m]) if (r.error) say(`- **${r.name} 没有正常结束**：${r.error}`);
  if (skipped.size) say(`- 没插上记号的文件：${[...skipped].map(([n, e]) => `${n}（${e}）`).join('；')}`);
  const missing = new Set([...c1.missing, ...m.missing]); missing.delete('/favicon.ico'); if (missing.size) say(`- 本地缺少的资源：${[...missing].slice(0, 20).join('、')}`);
  for (const name of new Set([...Object.keys(c1.realms), ...Object.keys(m.realms)])) {
    say(`\n## ${name}\n`);
    if (!c1.realms[name] || !m.realms[name]) { total++; say(`只有 ${c1.realms[name] ? 'Chrome' : 'Moli'} 启动了这个执行环境。`); continue; }
    const self_ = selfDiff[name], noise = new Set(self_ ? self_.values.map(v => v.site) : []);
    const d = compare(c1.realms[name], m.realms[name], noise), unstable = self_ && self_.flow && d.flow && d.flow.step >= self_.flow.step;
    say(`一致比较了 ${d.steps} 步，值不同的位置 ${d.values.length} 处${noise.size ? `，另有 ${noise.size} 处 Chrome 自己两遍就不同，已忽略` : ''}。`);
    d.values.forEach((v, i) => { total++; if (i >= 200) return; say(`\n### ${i + 1}. ${where(v.site)}\n\n- 第 ${v.step} 步，共 ${v.count} 次\n- Chrome：${cut(v.a)}\n- Moli：${cut(v.b)}\n- 前几步：\n${v.before.slice(-4).map(([s, x]) => `  - ${where(s)} = ${cut(x)}`).join('\n')}`); });
    if (d.flow) { if (!unstable) total++; say(`\n### ${unstable ? '两边在这里走了不同的代码（Chrome 自己两遍也会分叉，可能只是先后不稳定）' : '两边从这里开始走不同的代码'}\n\n第 ${d.flow.step} 步，后面的内容没有继续比较。\n\n- 之前：\n${d.flow.before.map(([s, x]) => `  - ${where(s)} = ${cut(x)}`).join('\n')}\n- Chrome 接着：\n${d.flow.a.map(([s, x]) => `  - ${where(s)} = ${cut(x)}`).join('\n') || '  - （已结束）'}\n- Moli 接着：\n${d.flow.b.map(([s, x]) => `  - ${where(s)} = ${cut(x)}`).join('\n') || '  - （已结束）'}`); }
  }
  const failed = c1.error || c2.error || m.error; fs.writeFileSync(path.join(out, 'report.md'), report.join('\n') + `\n\n合计 ${total} 处不同\n`);
  fs.writeFileSync(path.join(out, 'sites.json'), JSON.stringify(unitList.map(u => ({name: u.name, base: u.base, sites: u.sites}))));
  console.log(`${failed ? '运行没有正常结束，结果不完整；' : ''}合计 ${total} 处不同，报告：${path.join(out, 'report.md')}`); process.exit(failed ? 2 : total ? 1 : 0);
})().catch(e => { console.error('失败：' + e.stack); process.exit(2); });
