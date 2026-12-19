/**
 * S380 边界：非法 locale 拒绝、locale 规范化、同一进程多个 Page 同时使用不同 country 互不串值（含 reset）。
 * 用法：node s380-isolation-check.cjs <SDK目录>；逐项输出 PASS/FAIL，全部通过时退出码 0。
 */
const {resolve} = require('node:path');
const SNAP = `JSON.stringify([new Intl.NumberFormat().resolvedOptions().locale, new Intl.DateTimeFormat().resolvedOptions().timeZone, new Date(Date.UTC(2026, 6, 15, 12)).toString().slice(16)])`;
(async () => {
  const b = await require(resolve(process.argv[2])).createBrowser();
  let failed = 0;
  const check = (name, ok, detail = '') => { if (!ok) failed++; console.log(ok ? 'PASS' : 'FAIL', name, ok ? '' : detail); };
  for (const bad of ['en_US', 'not a locale', '']) {
    try { const p = await b.newPage({locale: bad}); const v = await p.evaluate(SNAP); await p.close(); check(`reject locale ${JSON.stringify(bad)}`, false, `created: ${v}`); }
    catch (e) { check(`reject locale ${JSON.stringify(bad)}`, true); console.log('     ', String(e.message).slice(0, 120)); }
  }
  const lower = await b.newPage({locale: 'ja-jp'});
  check('canonicalize ja-jp', JSON.parse(await lower.evaluate(SNAP))[0] === 'ja-JP', await lower.evaluate(SNAP));
  await lower.close();
  const jp = await b.newPage({country: 'JP'}), de = await b.newPage({country: 'DE'}), plain = await b.newPage();
  const want = {jp: ['ja-JP', 'Asia/Tokyo', '21:00:00 GMT+0900 (日本標準時)'], de: ['de-DE', 'Europe/Berlin', '14:00:00 GMT+0200 (Mitteleuropäische Sommerzeit)'], plain: ['en-US', 'UTC', '12:00:00 GMT+0000 (Coordinated Universal Time)']};
  for (let round = 0; round < 3; round++) {
    const got = await Promise.all([jp, de, plain].map(p => p.evaluate(SNAP).then(JSON.parse)));
    for (const [i, key] of ['jp', 'de', 'plain'].entries()) check(`concurrent round${round} ${key}`, JSON.stringify(got[i]) === JSON.stringify(want[key]), JSON.stringify(got[i]));
  }
  await de.reset({country: 'CN'});
  check('reset DE->CN', JSON.stringify(JSON.parse(await de.evaluate(SNAP))) === JSON.stringify(['zh-CN', 'Asia/Shanghai', '20:00:00 GMT+0800 (中国标准时间)']), await de.evaluate(SNAP));
  check('jp unaffected by reset', JSON.stringify(JSON.parse(await jp.evaluate(SNAP))) === JSON.stringify(want.jp), await jp.evaluate(SNAP));
  for (const p of [jp, de, plain]) await p.close();
  await b.close();
  console.log(failed ? `${failed} 项失败` : '全部通过');
  process.exit(failed ? 1 : 0);
})().catch(e => { console.error(e); process.exit(1); });
