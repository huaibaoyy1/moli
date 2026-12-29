/**
 * 在真 Chrome 或 Moli 里运行 trace-replay.mjs 还原的脚本，列出与日志不一致的值。
 *
 *   node scripts/chrome-diff/replay.cjs chrome <chrome可执行文件> <replay.js> [输出.json] [--启动参数...]
 *   node scripts/chrome-diff/replay.cjs moli <SDK目录> <replay.js> [输出.json]
 *
 * 没有显卡的服务器上要比 WebGL 时，给 Chrome 加 `--enable-unsafe-swiftshader`。有不一致时退出码为 1，脚本没跑完为 2。
 */
const http = require('node:http'), fs = require('node:fs'), {launch, withTimeout} = require('./launch.cjs');
const all = process.argv.slice(2), extra = all.slice(3).filter(arg => arg.startsWith('--')), [engine, target, script, out] = all.filter(arg => !arg.startsWith('--'));
if (!['chrome', 'moli'].includes(engine) || !script) { console.error('用法见文件头'); process.exit(2); }
let finish; const done = new Promise(r => { finish = r; });
const page = `<!doctype html><meta charset=utf-8><body><script>const send=r=>fetch('/result',{method:'POST',body:JSON.stringify(r)});addEventListener('error',e=>send({error:e.message}));</script><script src=/replay.js></script><script>replayDone.then(results=>send({results}),error=>send({error:String(error)}))</script>`;
const server = http.createServer((req, res) => {
  if (req.url === '/result') { let body = ''; req.setEncoding('utf8').on('data', c => body += c).on('end', () => { finish(JSON.parse(body)); res.end(); }); return; }
  if (req.url === '/') { res.setHeader('content-type', 'text/html; charset=utf-8'); return res.end(page); }
  if (req.url === '/replay.js') { res.setHeader('content-type', 'text/javascript; charset=utf-8'); return res.end(fs.readFileSync(script)); }
  res.statusCode = 404; res.end();
});
(async () => {
  await new Promise(r => server.listen(0, '127.0.0.1', r)); let side, code = 0;
  try {
    side = await launch(engine, target, null, extra); await side.open(`http://127.0.0.1:${server.address().port}/`);
    const {results, error} = await withTimeout(done, 60000, '还原脚本'); if (error) throw Error('脚本中途报错：' + error);
    const different = results.filter(item => !item.一致); console.log(`${side.version}：核对 ${results.length} 个值，不一致 ${different.length} 个`);
    for (const item of different.slice(0, 40)) console.log(`* ${item.操作.slice(0, 200)}\n   这里 ${item.这里.slice(0, 300)}\n   日志 ${item.Moli.slice(0, 300)}`);
    if (out) fs.writeFileSync(out, JSON.stringify({engine, version: side.version, results}, null, 1)); code = different.length ? 1 : 0;
  } catch (error) { console.error(error.message); code = 2; }
  await side?.close(); process.exit(code);
})();
