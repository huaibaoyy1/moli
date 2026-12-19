/**
 * 在本机自签证书的 HTTP/2 服务器上采集请求头顺序、取值与客户端 SETTINGS，供 Chrome 与 Moli 对照。
 * 用法：node scripts/gc-bench/h2-headers-capture.cjs chrome <输出.json> <chrome可执行文件>
 *       node scripts/gc-bench/h2-headers-capture.cjs moli <输出.json> <SDK目录>
 * 依赖系统 openssl 生成临时证书；Moli 通过 SSL_CERT_FILE 信任它，Chrome 用 --ignore-certificate-errors。
 * 覆盖文档、脚本、图片、同源 fetch、跨站（127.0.0.1）带凭据 fetch、表单 POST 导航；伪头顺序 Node 不保证，不在此判定。
 */
const fs = require('node:fs'), os = require('node:os'), http2 = require('node:http2');
const {join, resolve} = require('node:path');
const {spawn, execFileSync} = require('node:child_process');
const [engine, outFile, extra] = process.argv.slice(2);
const dir = fs.mkdtempSync(join(os.tmpdir(), 'h2-cap-')), key = join(dir, 'k.pem'), crt = join(dir, 'c.pem');
execFileSync('openssl', ['req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-days', '2', '-subj', '/CN=localhost', '-addext', 'subjectAltName=DNS:localhost,IP:127.0.0.1', '-keyout', key, '-out', crt], {stdio: 'ignore'});
const requests = [], settings = []; let done; const finished = new Promise(r => { done = r; });
const server = http2.createSecureServer({key: fs.readFileSync(key), cert: fs.readFileSync(crt)});
server.on('session', s => s.on('remoteSettings', v => settings.push(v)));
server.on('request', (req, res) => {
  const path = req.url, port = server.address().port;
  if (path !== '/favicon.ico') requests.push({path, method: req.method, httpVersion: req.httpVersion, headers: req.rawHeaders});
  const cors = {'access-control-allow-origin': `https://localhost:${port}`, 'access-control-allow-credentials': 'true'};
  if (path === '/post') { res.writeHead(200, {'content-type': 'text/html'}); res.end('ok'); return done(); }
  if (path === '/a.js') { res.writeHead(200, {'content-type': 'application/javascript'}); return res.end('1'); }
  if (path === '/' ) { res.writeHead(200, {'content-type': 'text/html'}); return res.end(`<!doctype html><script src=/a.js></script><img src=/i.png><form id=f method=post action=/post><input name=a value=1></form><script>(async()=>{await fetch('/same');await fetch('https://127.0.0.1:${port}/cross',{credentials:'include'}).catch(()=>{});setTimeout(()=>f.submit(),300)})()</script>`); }
  res.writeHead(200, {'content-type': 'text/plain', ...cors}); res.end('ok');
});
(async () => {
  await new Promise(r => server.listen(0, '127.0.0.1', r)); const url = `https://localhost:${server.address().port}/`;
  let cleanup;
  if (engine === 'chrome') {
    const child = spawn(extra, [...(process.env.CHROME_HEADED ? [] : ['--headless=new']), ...(process.env.CHROME_ARGS ?? '--disable-field-trial-config').split(' ').filter(Boolean), '--no-sandbox', '--no-first-run', '--disable-background-networking', '--disable-component-update', '--ignore-certificate-errors', `--user-data-dir=${join(dir, 'p')}`, url], {stdio: 'ignore'});
    cleanup = async () => { child.kill('SIGTERM'); await new Promise(r => setTimeout(r, 1500)); };
  } else if (engine === 'moli') {
    process.env.SSL_CERT_FILE = crt; const browser = await require(resolve(extra)).createBrowser(); const page = await browser.newPage();
    page.goto(url).catch(e => console.error('goto', e.message)); cleanup = () => browser.close();
  } else throw new Error('engine must be chrome or moli');
  let timer; const note = await Promise.race([finished.then(() => 'complete'), new Promise(r => { timer = setTimeout(() => r('timeout'), 25000); })]); clearTimeout(timer);
  fs.writeFileSync(outFile, JSON.stringify({engine, collectedAt: new Date().toISOString(), note, settings, requests}, null, 1));
  console.log(engine, note, requests.length, '个请求'); await cleanup(); fs.rmSync(dir, {recursive: true, force: true, maxRetries: 5, retryDelay: 200}); process.exit(0);
})().catch(e => { console.error('FATAL', e.message); process.exit(1); });
