/**
 * S380 Temporal 自洽检查（服务器 Chromium 130 没有 Temporal，无法对照）：Temporal 的默认时区/locale
 * 必须与同一 Realm 的 Date、Intl 一致。主文档、iframe、Dedicated Worker 各查一次。
 * 用法：node s380-temporal-check.cjs <SDK目录>；逐项输出 PASS/FAIL，全部通过时退出码 0。
 */
const {resolve} = require('node:path');
const CHECK = `(() => {
  if (typeof Temporal !== 'object') return {skip: 'no Temporal'};
  const tz = new Intl.DateTimeFormat().resolvedOptions().timeZone, now = Date.now(), d = new Date(now);
  const pdt = Temporal.Now.plainDateTimeISO();
  const inst = Temporal.Instant.fromEpochMilliseconds(Date.UTC(2026, 6, 15, 12, 34, 56));
  return {
    timeZoneId: [Temporal.Now.timeZoneId(), tz],
    zonedZone: [Temporal.Now.zonedDateTimeISO().timeZoneId, tz],
    hour: [pdt.hour, d.getHours()],
    date: [Temporal.Now.plainDateISO().toString(), [d.getFullYear(), String(d.getMonth() + 1).padStart(2, '0'), String(d.getDate()).padStart(2, '0')].join('-')],
    explicitZone: [Temporal.Now.zonedDateTimeISO('UTC').timeZoneId, 'UTC'],
    instantLocale: [inst.toLocaleString(), new Date(inst.epochMilliseconds).toLocaleString()],
    plainDateLocale: [Temporal.PlainDate.from('2026-07-15').toLocaleString(), new Date(2026, 6, 15).toLocaleDateString()],
    durationLocale: [typeof Intl.DurationFormat === 'function' ? Temporal.Duration.from({hours: 2}).toLocaleString() : 'n/a', typeof Intl.DurationFormat === 'function' ? new Intl.DurationFormat().format({hours: 2}) : 'n/a'],
    nowToString: [Function.prototype.toString.call(Temporal.Now.timeZoneId), 'function timeZoneId() { [native code] }'],
    nowKeys: [Reflect.ownKeys(Temporal.Now).map(String).join(','), 'instant,timeZoneId,plainDateTimeISO,zonedDateTimeISO,plainDateISO,plainTimeISO,Symbol(Symbol.toStringTag)'],
  };
})()`;
(async () => {
  const b = await require(resolve(process.argv[2])).createBrowser();
  let failed = 0;
  for (const opts of [{country: 'JP'}, {country: 'DE'}, {timeZone: 'America/New_York'}, {locale: 'fr-FR'}]) {
    const p = await b.newPage(opts);
    const r = JSON.parse(await p.evaluate(`(async () => JSON.stringify({
      main: ${CHECK},
      iframe: (() => { const f = document.createElement('iframe'); document.body.append(f); return f.contentWindow.eval(${JSON.stringify(CHECK)}); })(),
      worker: await new Promise((ok, no) => { const w = new Worker(URL.createObjectURL(new Blob(['postMessage(' + ${JSON.stringify(CHECK)} + ')']))); w.onmessage = e => { ok(e.data); w.terminate(); }; w.onerror = e => no(new Error(e.message)); }),
    }))()`));
    for (const [scope, checks] of Object.entries(r)) {
      if (checks.skip) { console.log('SKIP', JSON.stringify(opts), scope, checks.skip); continue; }
      for (const [name, [got, want]] of Object.entries(checks)) {
        const ok = got === want;
        if (!ok) failed++;
        console.log(ok ? 'PASS' : 'FAIL', JSON.stringify(opts), scope, name, ok ? '' : `got=${JSON.stringify(got)} want=${JSON.stringify(want)}`);
      }
    }
    await p.close();
  }
  await b.close();
  console.log(failed ? `${failed} 项失败` : '全部通过');
  process.exit(failed ? 1 : 0);
})().catch(e => { console.error(e); process.exit(1); });
