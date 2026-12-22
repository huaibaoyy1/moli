/**
 * 在本机服务器上采集各类资源请求头的顺序、大小写、取值与客户端 HTTP/2 SETTINGS，供 Chrome 与 Moli 对照。
 * 用法：node scripts/gc-bench/h2-headers-capture.cjs chrome <输出.json> <chrome可执行文件>
 *       node scripts/gc-bench/h2-headers-capture.cjs moli <输出.json> <SDK目录>
 * 环境变量 PROTO=h1 改为明文 HTTP/1.1（默认 HTTPS + HTTP/2）；CHROME_HEADED=1 以有界面方式运行（需 DISPLAY）。
 * HINTS=1 时首页下发 Accept-CH，用于采集高熵 Client Hints 的位置。
 * 依赖系统 openssl 生成临时证书；Moli 通过 SSL_CERT_FILE 信任它，Chrome 用 --ignore-certificate-errors。
 * 请求路径即场景名；`x-` 开头为跨站（127.0.0.1 对 localhost）。伪头顺序 Node 不保证，不在此判定。
 */
const fs = require('node:fs'), os = require('node:os'), http = require('node:http'), http2 = require('node:http2');
const {join, resolve} = require('node:path');
const {spawn, execFileSync} = require('node:child_process');
const [engine, outFile, extra] = process.argv.slice(2), h1 = process.env.PROTO === 'h1', scheme = h1 ? 'http' : 'https';
const dir = fs.mkdtempSync(join(os.tmpdir(), 'h2-cap-')), key = join(dir, 'k.pem'), crt = join(dir, 'c.pem');
execFileSync('openssl', ['req', '-x509', '-newkey', 'rsa:2048', '-nodes', '-days', '2', '-subj', '/CN=localhost', '-addext', 'subjectAltName=DNS:localhost,IP:127.0.0.1', '-keyout', key, '-out', crt], {stdio: 'ignore'});
const requests = [], settings = []; let done; const finished = new Promise(r => { done = r; });
const png = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGNgYGD4DwABBAEAX+XDSwAAAABJRU5ErkJggg==', 'base64');
const page = port => `<!doctype html><html><head><link rel=stylesheet href=/style.css><script src=/script.js></script><script async src=/script-async.js></script><script defer src=/script-defer.js></script><script type=module src=/script-module.js></script><link rel=preload as=script href=/preload-script.js><link rel=manifest href=/manifest.json><link rel=icon href=/icon.png></head><body><p style="font-family:ff">字体 text</p><img src=/img.png><img loading=lazy src=/img-lazy.png><iframe src=/iframe></iframe><script src=/script-body.js></script>
<img src="${scheme}://127.0.0.1:${port}/x-img.png"><script src="${scheme}://127.0.0.1:${port}/x-script.js"></script><form id=f method=post action=/post><input name=a value=1></form>
<script>(async()=>{const step=async f=>{try{await Promise.race([f(),new Promise(r=>setTimeout(r,1500))])}catch(e){}};
const X='${scheme}://127.0.0.1:${port}';
await step(()=>fetch('/fetch'));await step(()=>fetch('/fetch-post',{method:'POST',body:'a=1',headers:{'content-type':'application/json'}}));await step(()=>fetch('/fetch-nocache',{cache:'no-store'}));document.cookie='ck=1; path=/';await step(()=>fetch('/fetch-cookie'));await step(()=>fetch('/fetch-custom',{headers:{'X-Custom-A':'1','Authorization':'Bearer x','X-Requested-With':'XMLHttpRequest','Accept':'application/json','zz-last':'2'}}));await step(()=>fetch('/fetch-custom-post',{method:'POST',body:'{}',headers:{'X-Custom-A':'1','Content-Type':'application/json','X-CSRF-Token':'t'}}));await step(()=>fetch('/fetch-text',{method:'POST',body:'abc'}));await step(()=>new Promise(r=>{const i=new Image();i.onload=i.onerror=r;i.src='/img-cookie.png'}));
await step(()=>fetch(X+'/x-fetch-cred',{credentials:'include'}));await step(()=>fetch(X+'/x-fetch'));await step(()=>fetch(X+'/x-fetch-post',{method:'POST',credentials:'include',headers:{'content-type':'application/json'},body:'{}'}));
await step(()=>new Promise(r=>{const x=new XMLHttpRequest();x.open('GET','/xhr');x.onloadend=r;x.send()}));await step(()=>new Promise(r=>{const x=new XMLHttpRequest();x.open('POST','/xhr-post');x.setRequestHeader('content-type','application/x-www-form-urlencoded');x.onloadend=r;x.send('a=1')}));
await step(()=>new Promise(r=>{const i=new Image();i.onload=i.onerror=r;i.src='/img-js.png'}));await step(()=>new Promise(r=>{const s=document.createElement('script');s.onload=s.onerror=r;s.src='/script-js.js';document.head.append(s)}));
await step(()=>import('/import.js'));await step(()=>import('/data.json',{with:{type:'json'}}));await step(()=>import('/mod.css',{with:{type:'css'}}));await step(()=>new Promise(r=>{const w=new SharedWorker('/shared-module.js',{type:'module'});w.port.onmessage=r;w.onerror=r}));await step(()=>new AudioContext().audioWorklet.addModule('/worklet.js'));await step(()=>navigator.serviceWorker.register('/sw.js',{scope:'/sw-a/'}));await step(()=>navigator.serviceWorker.register('/sw-module.js',{scope:'/sw-b/',type:'module'}));await step(()=>new Promise(r=>{const w=new SharedWorker('/shared.js');w.port.onmessage=r;w.onerror=r}));await step(()=>new Promise(r=>{const w=new Worker('/worker-module.js',{type:'module'});w.onmessage=r;w.onerror=r}));await step(()=>new Promise(r=>{const i=new Image();i.fetchPriority='high';i.onload=i.onerror=r;i.src='/img-high.png'}));await step(()=>fetch('/fetch-low',{priority:'low'}));await step(()=>new Promise(r=>{const l=document.createElement('link');l.rel='prefetch';l.href='/prefetch.txt';l.onload=l.onerror=r;document.head.append(l)}));await step(()=>new Promise(r=>{const w=new Worker('/worker.js');w.onmessage=r;w.onerror=r}));await step(()=>navigator.sendBeacon('/beacon','x'));await step(()=>new Promise(r=>{const e=new EventSource('/events');e.onopen=e.onerror=()=>{e.close();r()}}));
await step(()=>new Promise(r=>{const v=document.createElement('video');v.onerror=r;v.src='/video.mp4';document.body.append(v)}));await step(()=>new Promise(r=>{const v=new Audio('/audio.mp3');v.onerror=r;v.load()}));
setTimeout(()=>{if(!sessionStorage.n){sessionStorage.n=1;location.reload()}else if(sessionStorage.n==='1'){sessionStorage.n=2;location.href='/nav?x=1'}},300)})()</script></body></html>`;
const handler = (req, res) => {
  const name = req.url.replace(/^\//, '').replace(/\?.*/, '') || 'document', port = server.address().port, send = (type, body, more = {}) => { res.writeHead(200, {'content-type': type, 'cache-control': 'no-store', ...more}); res.end(body); };
  if (name !== 'favicon.ico') requests.push({name, method: req.method, httpVersion: req.httpVersion, headers: req.rawHeaders});
  if (name === 'document') return send('text/html; charset=utf-8', page(port), process.env.HINTS ? {'accept-ch': 'Sec-CH-UA-Arch, Sec-CH-UA-Bitness, Sec-CH-UA-Full-Version, Sec-CH-UA-Full-Version-List, Sec-CH-UA-Model, Sec-CH-UA-Platform-Version, Sec-CH-UA-WoW64, Sec-CH-UA-Form-Factors'} : {});
  if (name === 'nav') return send('text/html', '<form id=f method=post action=/post><input name=a value=1></form><script>setTimeout(()=>f.submit(),200)</script>');
  if (name === 'post') { send('text/html', 'ok'); return setTimeout(done, 300); }
  if (name === 'iframe') return send('text/html', 'i');
  if (name.endsWith('.css')) return send('text/css', '@font-face{font-family:ff;src:url(/font.woff2)}');
  if (name === 'worker.js') return send('application/javascript', "importScripts('/worker-import.js');const x=new XMLHttpRequest();x.open('GET','/worker-xhr');x.onloadend=async()=>{for(const f of [()=>fetch('/worker-fetch'),()=>fetch('/worker-fetch-post',{method:'POST',body:'a=1'}),()=>fetch('/worker-fetch-low',{priority:'low'}),()=>import('/worker-import-dyn.js')])try{await f()}catch{}postMessage(1)};x.send()");
  if (name === 'worker-module.js') return send('application/javascript', "import '/worker-dep.js';import j from '/worker-dep.json' with {type:'json'};import('/worker-module-dyn.js').finally(()=>postMessage(1))");
  if (name === 'shared.js') return send('application/javascript', 'onconnect=e=>e.ports[0].postMessage(1)');
  if (name === 'worker-dep.js') return send('application/javascript', "import '/worker-dep2.js'");
  if (name === 'shared-module.js') return send('application/javascript', "import '/shared-dep.js';onconnect=e=>e.ports[0].postMessage(1)");
  if (name === 'worklet.js') return send('application/javascript', "import '/worklet-dep.js';import('/worklet-forbidden.js').catch(()=>0)");
  if (name === 'sw.js') return send('application/javascript', "importScripts('/sw-import.js')");
  if (name === 'sw-module.js') return send('application/javascript', "import '/sw-dep.js';import j from '/sw-dep.json' with {type:'json'}");
  if (name.endsWith('.json')) return send('application/json', '{}');
  if (name.endsWith('.js')) return send('application/javascript', '1');
  if (name.endsWith('.png')) return send('image/png', png);
  if (name === 'events') return send('text/event-stream', ':\n\n');
  const origin = `${scheme}://localhost:${port}`, cors = {'access-control-allow-origin': origin, 'access-control-allow-credentials': 'true', 'access-control-allow-headers': 'content-type'};
  send('text/plain', 'ok', name.startsWith('x-') ? cors : {});
};
const server = h1 ? http.createServer(handler) : http2.createSecureServer({key: fs.readFileSync(key), cert: fs.readFileSync(crt)}, handler);
server.on('session', s => s.on('remoteSettings', v => settings.push(v)));
(async () => {
  await new Promise(r => server.listen(0, '127.0.0.1', r)); const url = `${scheme}://localhost:${server.address().port}/`;
  let cleanup;
  if (engine === 'chrome') {
    const child = spawn(extra, [...(process.env.CHROME_HEADED ? [] : ['--headless=new']), ...(process.env.CHROME_ARGS ?? '--disable-field-trial-config').split(' ').filter(Boolean), '--no-sandbox', '--no-first-run', '--disable-background-networking', '--disable-component-update', '--ignore-certificate-errors', `--user-data-dir=${join(dir, 'p')}`, url], {stdio: 'ignore'});
    cleanup = async () => { child.kill('SIGTERM'); await new Promise(r => setTimeout(r, 1500)); };
  } else if (engine === 'moli') {
    process.env.SSL_CERT_FILE = crt; const browser = await require(resolve(extra)).createBrowser(); const p = await browser.newPage();
    p.goto(url).catch(e => console.error('goto', e.message)); cleanup = () => browser.close();
  } else throw new Error('engine must be chrome or moli');
  let timer; const note = await Promise.race([finished.then(() => 'complete'), new Promise(r => { timer = setTimeout(() => r('timeout'), 40000); })]); clearTimeout(timer);
  fs.writeFileSync(outFile, JSON.stringify({engine, proto: h1 ? 'h1' : 'h2', collectedAt: new Date().toISOString(), note, settings, requests}, null, 1));
  console.log(engine, h1 ? 'h1' : 'h2', note, requests.length, '个请求'); await cleanup(); fs.rmSync(dir, {recursive: true, force: true, maxRetries: 5, retryDelay: 200}); process.exit(0);
})().catch(e => { console.error('FATAL', e.message); process.exit(1); });
