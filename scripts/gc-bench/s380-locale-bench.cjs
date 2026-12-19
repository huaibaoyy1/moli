/**
 * S380 性能：locale/时区相关调用在 country=JP 与不设国家时的耗时（各 1 万次，3 轮中位数，毫秒）。
 * 用法：node s380-locale-bench.cjs <SDK目录>；输出 {none:{...}, JP:{...}}。
 */
const {resolve} = require('node:path');
const SRC = `JSON.stringify((() => {
  const time = f => { const r = []; for (let k = 0; k < 3; k++) { const t = performance.now(); for (let i = 0; i < 1e4; i++) f(i); r.push(performance.now() - t); } return Math.round(r.sort((a, b) => a - b)[1]); };
  const d = new Date(Date.UTC(2026, 6, 15, 12)); let sink;
  return {
    newNumberFormat: time(() => { sink = new Intl.NumberFormat(); }),
    numberToLocale: time(i => { sink = (i + 0.5).toLocaleString(); }),
    localeCompare: time(() => { sink = 'a'.localeCompare('b'); }),
    dateToString: time(() => { sink = d.toString(); }),
    dateToLocale: time(() => { sink = d.toLocaleString(); }),
    newDate: time(i => { sink = new Date(2026, 0, i % 28 + 1); }),
    getHours: time(() => { sink = d.getHours(); }),
  };
})())`;
(async () => {
  const b = await require(resolve(process.argv[2])).createBrowser();
  const out = {};
  for (const [name, opts] of [['none', {}], ['JP', {country: 'JP'}]]) {
    const p = await b.newPage(opts);
    out[name] = JSON.parse(await p.evaluate(SRC));
    await p.close();
  }
  await b.close();
  console.log(JSON.stringify(out));
})().catch(e => { console.error(e); process.exit(1); });
