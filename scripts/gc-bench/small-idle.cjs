/** 20 个小堆页面打开后 3s/15s/30s/45s 的 RSS 与页0堆。用法：node small-idle.cjs <SDK目录> */
const {resolve} = require('node:path'); const {readFileSync} = require('node:fs');
const sleep = ms => new Promise(r => setTimeout(r, ms));
const rss = () => (Number(/VmRSS:\s+(\d+)/.exec(readFileSync('/proc/self/status', 'utf8'))[1]) / 1024).toFixed(1);
(async () => {
  const {createBrowser} = require(resolve(process.argv[2])); const browser = await createBrowser();
  try {
    const pages = []; for (let i = 0; i < 20; i++) { const p = await browser.newPage({resources: {local: [{url: `https://p${i}.test/`, contentType: 'text/html', body: '<!doctype html><body>idle</body>'}]}}); await p.goto(`https://p${i}.test/`); pages.push(p); }
    const t0 = Date.now(); const out = [];
    for (const s of [3, 15, 30, 45]) { await sleep(s * 1000 - (Date.now() - t0)); const h = JSON.parse(await pages[0].evaluate('JSON.stringify([performance.memory.usedJSHeapSize, performance.memory.totalJSHeapSize])')); out.push(`${s}s RSS ${rss()}MB 页0堆 ${(h[0] / 1048576).toFixed(1)}/${(h[1] / 1048576).toFixed(1)}MB`); }
    console.log(out.join(' | '));
    for (const p of pages) await p.close();
  } finally { await browser.close(); }
})().catch(e => { console.error(e); process.exit(1); });
