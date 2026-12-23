/**
 * 引擎对照采集：在本地 HTTP 服务器上打开 firefox-probe.html，收集探针结果与原始请求头。
 *
 * 用法：
 *   node scripts/gc-bench/firefox-oracle.cjs firefox <输出.json> <firefox可执行文件>
 *   node scripts/gc-bench/firefox-oracle.cjs chrome <输出.json> <chrome可执行文件>
 *   node scripts/gc-bench/firefox-oracle.cjs moli <输出.json> <SDK目录>
 *
 * Firefox 以 --headless 直接打开页面，不挂 Marionette/BiDi 驱动，navigator.webdriver 与真实用户一致；
 * 使用临时独立 profile，结束后删除。Chrome 同样以 --headless 直接启动、临时 profile、不挂 CDP，
 * 服务器上的版本与路径见仓库 CLAUDE.md。
 * 只访问 127.0.0.1；网络层只覆盖明文 HTTP/1.1 请求头，TLS 与 HTTP/2 指纹不在此采集。
 */
const {resolve, join} = require('node:path');
const fs = require('node:fs');
const os = require('node:os');
const http = require('node:http');
const {spawn} = require('node:child_process');

const [engine, outFile, extra] = process.argv.slice(2);
// 环境变量 PROBE_HTML 可换成其他探针页（如 firefox-math-probe.html），默认 firefox-probe.html。
const probe = fs.readFileSync(join(__dirname, process.env.PROBE_HTML || 'firefox-probe.html'));
const requests = [];
let resolveResult;
const result = new Promise(r => { resolveResult = r; });

const server = http.createServer((req, res) => {
  const kind = new URL(req.url, 'http://x').searchParams.get('kind') || (req.url === '/' ? 'document' : req.url);
  if (req.url !== '/result' && req.url !== '/favicon.ico') requests.push({kind, method: req.method, url: req.url, httpVersion: req.httpVersion, rawHeaders: req.rawHeaders});
  if (req.url === '/result') {
    let body = ''; req.on('data', c => body += c); req.on('end', () => { res.end('ok'); resolveResult(JSON.parse(body)); });
    return;
  }
  if (req.url === '/') { res.writeHead(200, {'content-type': 'text/html; charset=utf-8'}); return res.end(probe); }
  if (req.url.startsWith('/sub.js')) { res.writeHead(200, {'content-type': 'application/javascript'}); return res.end('window.__sub = 1;'); }
  if (req.url.startsWith('/img.png')) { res.writeHead(200, {'content-type': 'image/png'}); return res.end(Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGNgYGD4DwABBAEAX+XDSwAAAABJRU5ErkJggg==', 'base64')); }
  res.writeHead(200, {'content-type': 'text/plain'}); res.end('ok');
});

/** 带超时等待探针结果；超时抛错，避免浏览器卡住时脚本永不结束；拿到结果后清除计时器，进程可立即退出。 */
const withTimeout = (promise, ms) => { let timer; return Promise.race([promise, new Promise((_, reject) => { timer = setTimeout(() => reject(new Error(`no probe result within ${ms} ms`)), ms); })]).finally(() => clearTimeout(timer)); };

(async () => {
  await new Promise(r => server.listen(0, '127.0.0.1', r));
  const url = `http://127.0.0.1:${server.address().port}/`;
  let version = '', cleanup = async () => {};
  if (engine === 'firefox') {
    const profile = fs.mkdtempSync(join(os.tmpdir(), 'ff-oracle-'));
    // 关闭首次运行页、遥测、自动更新与安全浏览等外联，避免干扰与额外请求。
    fs.writeFileSync(join(profile, 'user.js'), [
      'browser.shell.checkDefaultBrowser', 'datareporting.policy.dataSubmissionEnabled', 'toolkit.telemetry.reportingpolicy.firstRun',
      'browser.aboutwelcome.enabled', 'app.update.auto', 'app.normandy.enabled', 'browser.safebrowsing.malware.enabled',
      'browser.safebrowsing.phishing.enabled', 'network.connectivity-service.enabled', 'browser.newtabpage.enabled', 'extensions.update.enabled',
    ].map(k => `user_pref("${k}", false);`).join('\n') + '\nuser_pref("browser.startup.homepage_override.mstone", "ignore");\n');
    version = require('node:child_process').execFileSync(extra, ['--version']).toString().trim();
    const child = spawn(extra, ['--headless', '--no-remote', '--new-instance', '--profile', profile, url], {stdio: 'ignore', env: {...process.env, MOZ_HEADLESS: '1'}});
    cleanup = async () => { child.kill('SIGTERM'); await new Promise(r => setTimeout(r, 1500)); fs.rmSync(profile, {recursive: true, force: true}); };
  } else if (engine === 'chrome') {
    const profile = fs.mkdtempSync(join(os.tmpdir(), 'cr-oracle-'));
    version = require('node:child_process').execFileSync(extra, ['--version']).toString().trim();
    // --no-sandbox 仅因服务器以 root 运行；其余开关只关闭首次运行页与后台外联，不改变页面可见行为。
    const child = spawn(extra, [...(process.env.CHROME_HEADED ? [] : ['--headless=new']), ...(process.env.CHROME_ARGS ?? '--disable-field-trial-config').split(' ').filter(Boolean), '--no-sandbox', '--no-first-run', '--no-default-browser-check', '--disable-background-networking', '--disable-component-update', '--disable-sync', `--user-data-dir=${profile}`, url], {stdio: 'ignore'});
    cleanup = async () => { child.kill('SIGTERM'); await new Promise(r => setTimeout(r, 1500)); fs.rmSync(profile, {recursive: true, force: true, maxRetries: 5, retryDelay: 200}); };
  } else if (engine === 'moli') {
    const sdk = require(resolve(extra));
    const browser = await sdk.createBrowser();
    const page = await browser.newPage();
    version = 'Moli SDK ' + extra;
    page.goto(url).catch(error => console.error('goto', error.message));
    cleanup = () => browser.close();
  } else throw new Error('engine must be firefox, chrome or moli');
  try {
    const probeResult = await withTimeout(result, 90000);
    await new Promise(r => setTimeout(r, 500));
    fs.writeFileSync(outFile, JSON.stringify({engine, version, collectedAt: new Date().toISOString(), requests, probe: probeResult}, null, 1));
    console.log(`${engine}: ${version} -> ${outFile} (${requests.length} requests)`);
  } finally { await cleanup(); server.close(); server.closeAllConnections(); }
})().catch(error => { console.error('FATAL', error.message); process.exit(1); });
