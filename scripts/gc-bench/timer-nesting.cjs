/** 定时器嵌套限制探针：嵌套 100 层 setTimeout(0) 与 setInterval(0) 100 次的耗时，以及第 1–10 层每层间隔。用法：node timer-nesting.cjs <SDK目录> */
const {resolve} = require('node:path');
(async () => {
  const {createBrowser} = require(resolve(process.argv[2]));
  const browser = await createBrowser();
  try {
    const page = await browser.newPage({resources: {local: [{url: 'https://t.test/', contentType: 'text/html', body: '<!doctype html><body>t</body>'}]}});
    await page.goto('https://t.test/');
    const r = await page.evaluate(`new Promise(done => {
      const gaps = []; let n = 0, last = performance.now(); const t0 = last;
      const step = () => { const now = performance.now(); gaps.push(+(now - last).toFixed(2)); last = now;
        if (++n < 100) setTimeout(step, 0); else {
          const tt = performance.now(); let k = 0; const id = setInterval(() => { if (++k === 100) { clearInterval(id);
            done(JSON.stringify({ nested100: +(last - t0).toFixed(1), firstGaps: gaps.slice(0, 10), interval100: +(performance.now() - tt).toFixed(1) })); } }, 0); } };
      setTimeout(step, 0);
    })`);
    console.log(r);
    await page.close();
  } finally { await browser.close(); }
})().catch(e => { console.error(e); process.exit(1); });
