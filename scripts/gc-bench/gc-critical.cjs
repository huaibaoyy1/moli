/** S371 保护测试：单页分批保留活对象到超过堆上限 1/3，检查页面仍可响应、critical 维护仍在运行（空闲时 CPU 不为零）。用法：node gc-critical.cjs <SDK目录> */
const {resolve} = require('node:path');
const sleep = ms => new Promise(r => setTimeout(r, ms));
async function cpu(ms) { const s = process.cpuUsage(); await sleep(ms); const u = process.cpuUsage(s); return ((u.user + u.system) / 1000 / ms * 100).toFixed(1); }
(async () => {
  const {createBrowser} = require(resolve(process.argv[2]));
  const browser = await createBrowser();
  try {
    const page = await browser.newPage({resources: {local: [{url: 'https://c.test/', contentType: 'text/html', body: '<!doctype html><body>c</body>'}]}});
    await page.goto('https://c.test/');
    const heap = async () => JSON.parse(await page.evaluate('JSON.stringify([performance.memory.usedJSHeapSize, performance.memory.jsHeapSizeLimit])'));
    const [, limit] = await heap();
    console.log(`堆上限 ${(limit / 1048576).toFixed(0)}MB，1/3 阈值 ${(limit / 3 / 1048576).toFixed(0)}MB`);
    await page.evaluate('window.__keep = [], 1');
    // 每批约 65MB 活对象，直到已用超过阈值的 1.15 倍
    for (let i = 0; i < 20; i++) {
      await page.evaluate('window.__keep.push(Array.from({ length: 300000 }, (_, i) => ({ i, s: "x".repeat(64) + i }))), 1');
      const [used] = await heap();
      if (used > limit / 3 * 1.15) { console.log(`第 ${i + 1} 批后已用 ${(used / 1048576).toFixed(0)}MB（超过阈值）`); break; }
    }
    await sleep(1500);
    console.log(`超阈值后空闲 6s CPU ${await cpu(6000)}%（critical 维护每秒触发应为明显非零）`);
    console.log(`页面仍响应：${await page.evaluate('window.__keep.length + " 批仍可达"')}`);
    await page.evaluate('window.__keep = null, 1');
    await sleep(3000);
    const [after] = await heap();
    console.log(`释放后已用 ${(after / 1048576).toFixed(1)}MB；释放后空闲 4s CPU ${await cpu(4000)}%`);
    await page.close();
  } finally { await browser.close(); }
})().catch(e => { console.error(e); process.exit(1); });
