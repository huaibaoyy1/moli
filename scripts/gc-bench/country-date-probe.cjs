/**
 * country / locale / timeZone 对日期字符串与 Intl 默认值的影响：Moli 按 PageOptions 创建，Chromium 用同 locale + timezoneId 的上下文对照。
 * 主文档、同源 iframe、Dedicated Worker 各采一次；服务器记录 Accept-Language。
 * 用法：node country-date-probe.cjs <chromium|moli> <playwright目录|SDK目录>；输出 JSON：{用例名: 采集结果}。
 */
const {resolve} = require('node:path');
const http = require('node:http');
const [kind, dir] = process.argv.slice(2);

/** 用例：moli 为 PageOptions，chromium 为对应的 newContext 选项（locale/timezoneId 取 Moli 国家表推导值）。 */
const CASES = [
  ['none', {}, {}],
  ['JP', {country: 'JP'}, {locale: 'ja-JP', timezoneId: 'Asia/Tokyo'}],
  ['DE', {country: 'DE'}, {locale: 'de-DE', timezoneId: 'Europe/Berlin'}],
  ['CN', {country: 'CN'}, {locale: 'zh-CN', timezoneId: 'Asia/Shanghai'}],
  ['US', {country: 'US'}, {locale: 'en-US', timezoneId: 'America/New_York'}],
  ['SA', {country: 'SA'}, {locale: 'ar-SA', timezoneId: 'Asia/Riyadh'}],
  ['TH', {country: 'TH'}, {locale: 'th-TH', timezoneId: 'Asia/Bangkok'}],
  ['IN', {country: 'IN'}, {locale: 'en-IN', timezoneId: 'Asia/Kolkata'}],
  ['US+fr-FR', {country: 'US', locale: 'fr-FR'}, {locale: 'fr-FR', timezoneId: 'America/New_York'}],
  ['tzOnly', {timeZone: 'Asia/Tokyo'}, {timezoneId: 'Asia/Tokyo'}],
  ['JP+navLang', {country: 'JP', countryPolicy: {navigatorLanguage: true}}, {locale: 'ja-JP', timezoneId: 'Asia/Tokyo'}],
  ['TR', {country: 'TR'}, {locale: 'tr-TR', timezoneId: 'Europe/Istanbul'}],
  ['SE', {country: 'SE'}, {locale: 'sv-SE', timezoneId: 'Europe/Stockholm'}],
  ['localeOnly', {locale: 'de-DE'}, {locale: 'de-DE'}],
  ['JP+tzOff', {country: 'JP', countryPolicy: {timeZone: false}}, {locale: 'ja-JP'}],
];

/** 页面内采集：固定时间点，避免依赖当前时间。 */
const COLLECT = `(() => {
  const d = new Date(Date.UTC(2026, 6, 15, 12, 34, 56)), w = new Date(Date.UTC(2026, 0, 15, 12, 34, 56));
  const T = f => { try { return f(); } catch (e) { return 'throw:' + e.name; } };
  const dtf = new Intl.DateTimeFormat().resolvedOptions();
  return {
    toString: d.toString(), toStringWinter: w.toString(), toDateString: d.toDateString(), toTimeString: d.toTimeString(),
    toLocaleString: d.toLocaleString(), toLocaleDateString: d.toLocaleDateString(), toLocaleTimeString: d.toLocaleTimeString(),
    offsets: [w.getTimezoneOffset(), d.getTimezoneOffset()], localHours: d.getHours(),
    dtfLocale: dtf.locale, dtfTimeZone: dtf.timeZone, dtfCalendar: dtf.calendar, dtfNumbering: dtf.numberingSystem,
    dtfFormat: new Intl.DateTimeFormat().format(d),
    dtfLong: T(() => new Intl.DateTimeFormat(undefined, {dateStyle: 'full', timeStyle: 'long'}).format(d)),
    hourCycle: new Intl.DateTimeFormat(undefined, {hour: 'numeric'}).resolvedOptions().hourCycle,
    nfLocale: new Intl.NumberFormat().resolvedOptions().locale, number: (1234567.891).toLocaleString(),
    collator: new Intl.Collator().resolvedOptions().locale,
    rtf: T(() => new Intl.RelativeTimeFormat().format(-1, 'day')),
    plural: T(() => new Intl.PluralRules().resolvedOptions().locale),
    listFmt: T(() => new Intl.ListFormat().format(['a', 'b', 'c'])),
    localeUpper: 'i'.toLocaleUpperCase(), localeLower: 'I'.toLocaleLowerCase(),
    localeSort: ['z', '\u00e4', 'a', 'o', '\u00f6'].sort((a, b) => a.localeCompare(b)).join(''),
    explicitLocale: (1234.5).toLocaleString('en-US') + '|' + new Intl.DateTimeFormat('en-GB').resolvedOptions().locale,
    unsupportedLocale: new Intl.NumberFormat('xx').resolvedOptions().locale,
    bigint: T(() => (12345678901234567890n).toLocaleString()),
    arrayLocale: [1234.5, d].toLocaleString(),
    displayNames: T(() => new Intl.DisplayNames(undefined, {type: 'region'}).of('US')),
    segmenter: T(() => new Intl.Segmenter().resolvedOptions().locale),
    dateCall: typeof self.document === 'object' ? Date().replace(/^.*GMT/, 'GMT') : 'n/a',
    lastModified: self.document ? document.lastModified.slice(11) : 'n/a',
    navLanguage: self.navigator.language, navLanguages: [...self.navigator.languages],
  };
})()`;

/**
 * 在当前页面依次采主文档、同源 iframe、Dedicated Worker。
 * @param {(src:string)=>Promise<any>} evalJson 执行表达式并返回 JSON 解析后的值
 * @returns {Promise<object>} {main, iframe, worker}
 */
async function collectAll(evalJson) {
  const main = await evalJson(COLLECT);
  const iframe = await evalJson(`(() => { const f = document.createElement('iframe'); document.body.append(f); return f.contentWindow.eval(${JSON.stringify(COLLECT)}); })()`);
  const worker = await evalJson(`new Promise((ok, no) => { const w = new Worker(URL.createObjectURL(new Blob(['postMessage(' + ${JSON.stringify(COLLECT)} + ')'], {type: 'text/javascript'}))); w.onmessage = e => { ok(e.data); w.terminate(); }; w.onerror = e => no(new Error(e.message)); setTimeout(() => no(new Error('worker timeout')), 5000); })`);
  return {main, iframe, worker};
}

(async () => {
  let lastLang = '';
  const server = http.createServer((q, res) => { lastLang = q.headers['accept-language'] || ''; res.writeHead(200, {'Content-Type': 'text/html', 'Last-Modified': 'Wed, 15 Jul 2026 12:34:56 GMT'}); res.end('<!doctype html><body></body>'); });
  await new Promise(r => server.listen(0, '127.0.0.1', r));
  const url = `http://127.0.0.1:${server.address().port}/`;
  const out = {};
  if (kind === 'chromium') {
    const b = await require(dir).chromium.launch();
    for (const [name, , opts] of CASES) {
      const ctx = await b.newContext(opts); const p = await ctx.newPage(); await p.goto(url);
      out[name] = {...await collectAll(src => p.evaluate(src)), acceptLanguage: lastLang};
      await ctx.close();
    }
    out._version = b.version(); await b.close();
  } else {
    const b = await require(resolve(dir)).createBrowser();
    for (const [name, opts] of CASES) {
      try {
        const p = await b.newPage(opts); await p.goto(url);
        out[name] = {...await collectAll(async src => JSON.parse(await p.evaluate(`(async () => JSON.stringify(await ${src}))()`))), acceptLanguage: lastLang};
        await p.close();
      } catch (e) { out[name] = {error: String(e.message || e).slice(0, 200)}; }
    }
    await b.close();
  }
  server.close();
  console.log(JSON.stringify(out));
})().catch(e => { console.error(e); process.exit(1); });
