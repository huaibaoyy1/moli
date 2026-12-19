/** S371 改前改后对比：空闲 CPU、持有大堆空闲 CPU、释放后内存回落、持续制造垃圾。用法：node gc-compare.cjs <SDK目录> */
const {resolve} = require('node:path');
const {readFileSync} = require('node:fs');
const sleep = ms => new Promise(r => setTimeout(r, ms));
/** 进程常驻内存 MB（含 Core 与所有 isolate）。 */
const rss = () => Number(/VmRSS:\s+(\d+)/.exec(readFileSync('/proc/self/status', 'utf8'))[1]) / 1024;
/** 测一个窗口的进程 CPU（单核百分比）。 */
async function cpu(ms) { const s = process.cpuUsage(); await sleep(ms); const u = process.cpuUsage(s); return (u.user + u.system) / 1000 / ms * 100; }
const fmt = n => n.toFixed(1);
const HEAP = 'JSON.stringify(performance.memory ? [performance.memory.usedJSHeapSize, performance.memory.totalJSHeapSize] : null)';
(async () => {
  const {createBrowser} = require(resolve(process.argv[2]));
  const browser = await createBrowser();
  const open = async n => { const pages = []; for (let i = 0; i < n; i++) { const p = await browser.newPage({resources: {local: [{url: `https://p${i}.test/`, contentType: 'text/html', body: '<!doctype html><body>idle</body>'}]}}); await p.goto(`https://p${i}.test/`); pages.push(p); } return pages; };
  const heapMb = async page => { const v = JSON.parse(await page.evaluate(HEAP)); return v ? `${fmt(v[0] / 1048576)}/${fmt(v[1] / 1048576)}MB` : '无'; };
  try {
    console.log(`启动后 RSS ${fmt(rss())}MB`);
    // ① 20 个小堆空闲
    let pages = await open(20); await sleep(3000);
    console.log(`① 20 页小堆空闲：CPU ${fmt(await cpu(6000))}%  RSS ${fmt(rss())}MB  页0堆(已用/已提交) ${await heapMb(pages[0])}`);
    for (const p of pages) await p.close();
    // ② 10 页各持约 30MB 活对象
    pages = await open(10);
    await Promise.all(pages.map(p => p.evaluate('window.__keep = Array.from({ length: 300000 }, (_, i) => ({ i, s: "x".repeat(64) + i })), 1')));
    await sleep(2000);
    const w = []; for (let i = 0; i < 3; i++) w.push(fmt(await cpu(4000)));
    console.log(`② 10 页各持 30MB 空闲：CPU 三窗口 ${w.join(' / ')}%  RSS ${fmt(rss())}MB  页0堆 ${await heapMb(pages[0])}`);
    // ③ 释放成垃圾后空闲，观察内存是否自动回落
    await Promise.all(pages.map(p => p.evaluate('window.__keep = null, 1')));
    const t0 = Date.now(), marks = [2, 10, 20, 40, 60];
    for (const m of marks) {
      const c = await cpu(Math.max(0, m * 1000 - (Date.now() - t0)));
      console.log(`③ 释放后 ${String(m).padStart(2)}s：本段 CPU ${fmt(c)}%  RSS ${fmt(rss())}MB  页0堆 ${await heapMb(pages[0])}`);
    }
    // ④ 持续制造垃圾：每页每 50ms 分配约 200KB 临时对象
    await Promise.all(pages.map(p => p.evaluate('window.__churn = setInterval(() => { const a = []; for (let i = 0; i < 2000; i++) a.push({ i, s: "y".repeat(64) }); window.__last = a.length; }, 50), 1')));
    let peak = 0; const s = process.cpuUsage(), st = Date.now();
    while (Date.now() - st < 10000) { await sleep(500); peak = Math.max(peak, rss()); }
    const u = process.cpuUsage(s);
    console.log(`④ 10 页持续制造垃圾 10s：CPU ${fmt((u.user + u.system) / 1000 / (Date.now() - st) * 100)}%  RSS 峰值 ${fmt(peak)}MB  页0堆 ${await heapMb(pages[0])}`);
    await Promise.all(pages.map(p => p.evaluate('clearInterval(window.__churn), 1')));
    for (const p of pages) await p.close();
  } finally { await browser.close(); }
})().catch(e => { console.error(e); process.exit(1); });
