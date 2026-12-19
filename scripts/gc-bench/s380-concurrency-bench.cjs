/**
 * S380 并发压测：多个 Page 同时跑 locale/时区密集负载，记录吞吐、CPU、内存峰值与串值；再反复开关 Page 看内存是否上涨。
 *
 * 用法：node s380-concurrency-bench.cjs <SDK目录> [页面数=8] [每轮毫秒=4000] [开关轮数=40]
 * 输出 JSON：
 *   stress.<none|country>：pages、ops（总调用次数）、opsPerSec、cpuCores（进程 CPU 时间/墙钟，含所有线程）、
 *     rssPeakMB / rssBaseMB（进程常驻内存）、mismatches（自检发现 locale/时区不符的次数，必须为 0）。
 *   churn：rssMB 每 10 轮采样（开关 Page 后），growthMB = 末次 - 第一次采样。
 * SDK 在本进程内运行，所以 process.memoryUsage().rss 与 process.cpuUsage() 覆盖 Moli 的全部线程。
 */
const {resolve} = require('node:path');
const [dir, pagesArg, msArg, churnArg] = process.argv.slice(2);
const PAGES = Number(pagesArg || 8), MS = Number(msArg || 4000), CHURN = Number(churnArg || 40);
const COUNTRIES = [['JP', 'ja-JP', 'Asia/Tokyo'], ['DE', 'de-DE', 'Europe/Berlin'], ['CN', 'zh-CN', 'Asia/Shanghai'], ['US', 'en-US', 'America/New_York'], ['SA', 'ar-SA', 'Asia/Riyadh'], ['TH', 'th-TH', 'Asia/Bangkok'], ['IN', 'en-IN', 'Asia/Kolkata'], ['BR', 'pt-BR', 'America/Sao_Paulo']];

/** 页面内负载：限时循环，每轮做一组 locale/时区调用，每 200 轮自检一次默认 locale 与时区。 */
const workload = (ms, locale, zone) => `(() => {
  const end = performance.now() + ${ms}, d = new Date(Date.UTC(2026, 6, 15, 12)); let ops = 0, mismatches = 0, sink, i = 0; const bad = [];
  const words = ['zebra', 'apple', 'Öl', 'äpfel', 'mango'];
  // 时区按原生 Intl 规范化后再比（如 Asia/Kolkata 的规范名是 Asia/Calcutta）
  const wantZone = ${JSON.stringify(zone)} === null ? null : new Intl.DateTimeFormat('en', {timeZone: ${JSON.stringify(zone)}}).resolvedOptions().timeZone;
  while (performance.now() < end) {
    sink = new Intl.NumberFormat().format(i); sink = (i + 0.5).toLocaleString(); sink = words.slice().sort((a, b) => a.localeCompare(b));
    sink = d.toString(); sink = d.toLocaleString(); sink = new Date(2026, i % 12, 1).getHours(); sink = new Intl.DateTimeFormat().format(d);
    if (typeof Temporal === 'object') sink = Temporal.Now.plainDateTimeISO().hour;
    ops += 8;
    if (++i % 200 === 0) {
      const loc = new Intl.NumberFormat().resolvedOptions().locale, tz = new Intl.DateTimeFormat().resolvedOptions().timeZone;
      if ((${JSON.stringify(locale)} !== null && loc !== ${JSON.stringify(locale)}) || (wantZone !== null && tz !== wantZone)) { mismatches++; if (bad.length < 3) bad.push(i + ':' + loc + '|' + tz); }
    }
  }
  return JSON.stringify({ops, mismatches, bad});
})()`;

/** 每 100ms 采样一次 RSS，返回 stop() 得到峰值（MB）。 */
function sampleRss() {
  let peak = process.memoryUsage().rss;
  const timer = setInterval(() => { peak = Math.max(peak, process.memoryUsage().rss); }, 100);
  return () => { clearInterval(timer); return Math.round(Math.max(peak, process.memoryUsage().rss) / 1048576); };
}

(async () => {
  const sdk = require(resolve(dir));
  const browser = await sdk.createBrowser();
  const out = {pages: PAGES, ms: MS, stress: {}, churn: {}};
  for (const mode of ['none', 'country']) {
    const specs = Array.from({length: PAGES}, (_, i) => mode === 'none' ? [{}, null, null] : (([c, l, z]) => [{country: c}, l, z])(COUNTRIES[i % COUNTRIES.length]));
    const pages = await Promise.all(specs.map(([opts]) => browser.newPage(opts)));
    await Promise.all(pages.map((p, i) => p.evaluate(workload(200, specs[i][1], specs[i][2]))));
    const rssBase = Math.round(process.memoryUsage().rss / 1048576), stop = sampleRss();
    const cpu0 = process.cpuUsage(), t0 = performance.now();
    const results = await Promise.all(pages.map((p, i) => p.evaluate(workload(MS, specs[i][1], specs[i][2])).then(JSON.parse)));
    const wall = performance.now() - t0, cpu = process.cpuUsage(cpu0), rssPeak = stop();
    const ops = results.reduce((a, r) => a + r.ops, 0);
    out.stress[mode] = {ops, opsPerSec: Math.round(ops / wall * 1000), cpuCores: +((cpu.user + cpu.system) / 1000 / wall).toFixed(2), rssBaseMB: rssBase, rssPeakMB: rssPeak, mismatches: results.reduce((a, r) => a + r.mismatches, 0), bad: results.flatMap((r, i) => r.bad.map(b => specs[i][1] + ' ' + b))};
    await Promise.all(pages.map(p => p.close()));
  }
  const samples = [];
  for (let round = 0; round < CHURN; round++) {
    const [c, l, z] = COUNTRIES[round % COUNTRIES.length];
    const p = await browser.newPage({country: c});
    await p.evaluate(`(async () => {
      ${workload(50, l, z)};
      const f = document.createElement('iframe'); document.body.append(f); f.contentWindow.eval('new Date().toString() + (1.5).toLocaleString()');
      await new Promise(ok => { const w = new Worker(URL.createObjectURL(new Blob(['postMessage(new Date().toLocaleString() + new Intl.NumberFormat().format(1))']))); w.onmessage = () => { w.terminate(); ok(); }; });
    })()`);
    await p.close();
    if (round % 10 === 9) samples.push(Math.round(process.memoryUsage().rss / 1048576));
  }
  out.churn = {rounds: CHURN, rssMB: samples, growthMB: samples.length > 1 ? samples[samples.length - 1] - samples[0] : 0};
  await browser.close();
  console.log(JSON.stringify(out));
})().catch(e => { console.error(e); process.exit(1); });
