/**
 * S379 性能探针：document 命名属性拦截器对普通 document 属性读取的开销。
 * 页面含 300 个带 name/id 的元素，统计 10 万次 document.body / createElement / title 读取耗时、1 万次命名属性命中耗时（取 3 轮中位数）。
 * 用法：node s379-doc-access-bench.cjs <SDK目录>；输出 JSON（毫秒）。
 */
const {resolve} = require('node:path');
const http = require('node:http');
(async () => {
  const body = Array.from({length: 300}, (_, i) => `<input name="n${i}" id="i${i}"><form name="f${i}"></form>`).join('');
  const server = http.createServer((q, res) => { res.writeHead(200, {'Content-Type': 'text/html'}); res.end(`<!doctype html><body>${body}</body>`); });
  await new Promise(r => server.listen(0, '127.0.0.1', r));
  const browser = await require(resolve(process.argv[2])).createBrowser();
  try {
    const page = await browser.newPage();
    await page.goto(`http://127.0.0.1:${server.address().port}/`);
    console.log(await page.evaluate(`(() => {
      const time = f => { const r = []; for (let k = 0; k < 3; k++) { const t = performance.now(); f(); r.push(performance.now() - t); } return Math.round(r.sort((a, b) => a - b)[1]); };
      let sink;
      return JSON.stringify({
        body: time(() => { for (let i = 0; i < 1e5; i++) sink = document.body; }),
        createElement: time(() => { for (let i = 0; i < 1e5; i++) sink = document.createElement; }),
        title: time(() => { for (let i = 0; i < 1e5; i++) sink = document.title; }),
        namedHit: time(() => { for (let i = 0; i < 1e4; i++) sink = document.f7; }),
      });
    })()`));
  } finally { await browser.close(); server.close(); }
})().catch(e => { console.error(e); process.exit(1); });
