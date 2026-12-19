/**
 * S385 验收：WebGL 常量、SameSite Cookie 与站点上下文、DNT、HTTP/1.1 写出格式。
 * 用法：node scripts/gc-bench/s385-accept.cjs <SDK目录>。只访问本机；期望值来自 Google Chrome 154.0.8037.92 实测。
 * 逐资源的顺序与取值另用 h2-headers-capture.cjs + headers-diff.cjs 与 Chrome 采集结果对照。
 */
const http = require('node:http'), {resolve} = require('node:path');
const sdk = require(resolve(process.argv[2]));
let failed = 0; const check = (name, ok, detail = '') => { if (!ok) failed++; console.log(`${ok ? '通过' : '失败'} ${name}${ok ? '' : ' -> ' + JSON.stringify(detail)}`); };
const jar = r => String(r?.headers.cookie || '').split('; ').sort().join(';');
(async () => {
  const seen = []; let port;
  const server = http.createServer((req, res) => {
    const name = req.headers.host.split(':')[0] + req.url; seen.push({name, method: req.method, raw: req.rawHeaders, headers: req.headers});
    if (req.url === '/') res.setHeader('set-cookie', ['lax=1; SameSite=Lax; Path=/', 'strict=1; SameSite=Strict; Path=/', 'plain=1; Path=/']);
    if (!['/dep.js', '/throw.js'].includes(req.url)) { res.setHeader('access-control-allow-origin', req.headers.origin || '*'); res.setHeader('access-control-allow-credentials', 'true'); }
    res.setHeader('content-type', req.url.endsWith('.js') ? 'application/javascript' : 'text/html');
    res.end(req.url === '/' ? `<script src=/a.js></script><img src=/b.png><iframe src=/frame></iframe><img src="http://127.0.0.1:${port}/third.png"><script>fetch('/same');fetch('http://127.0.0.1:${port}/cross',{credentials:'include'}).catch(()=>{})</script>`
      : req.url === '/w.js' ? `try{importScripts('http://127.0.0.1:${port}/dep.js');let muted='';try{importScripts('http://127.0.0.1:${port}/throw.js')}catch(e){muted=e.name}postMessage('ok '+self.v+' '+muted)}catch(e){postMessage(e.name)}` : req.url === '/dep.js' ? 'self.v=1' : req.url === '/throw.js' ? 'throw new TypeError("secret")' : req.url === '/pre' ? '<link rel=preload as=script href=/p.js>' : req.url === '/two' ? '<script src=/c.js></script><form id=f method=post action=/post><input name=a value=1></form>' : '1');
  });
  await new Promise(r => server.listen(0, '127.0.0.1', r)); port = server.address().port; const base = `http://localhost:${port}`;
  const sleep = ms => new Promise(r => setTimeout(r, ms)), at = (name, method = 'GET') => seen.find(r => r.name === name && r.method === method);
  // 等指定请求到达；超时不抛错，由随后的断言报告缺失。
  const wait = async (name, method) => { for (let i = 0; i < 60 && !at(name, method); i++) await sleep(50); await sleep(100); };
  const browser = await sdk.createBrowser();
  try {
    const page = await browser.newPage(); await page.goto(base + '/'); await sleep(500);
    const all = 'lax=1;plain=1;strict=1';
    for (const path of ['/a.js', '/b.png', '/frame', '/same']) { const r = at('localhost' + path); check(`同站 ${path} 带全部 SameSite Cookie`, jar(r) === all, jar(r)); check(`同站 ${path} 不发 Storage-Access`, r && !r.headers['sec-fetch-storage-access'], r?.headers['sec-fetch-storage-access']); }
    check('首次导航不发 Storage-Access', !at('localhost/').headers['sec-fetch-storage-access']);
    for (const path of ['/third.png', '/cross']) check(`跨站 ${path} 带 Storage-Access: active`, at('127.0.0.1' + path)?.headers['sec-fetch-storage-access'] === 'active', at('127.0.0.1' + path)?.headers);
    await page.evaluate("setTimeout(()=>{location.href='/two'},0);1"); await wait('localhost/c.js');
    check('脚本导航到同站页面带全部 Cookie', jar(at('localhost/two')) === all, jar(at('localhost/two')));
    check('新文档的子资源带全部 Cookie', jar(at('localhost/c.js')) === all, jar(at('localhost/c.js')));
    await page.evaluate("setTimeout(()=>document.getElementById('f').submit(),0);1"); await wait('localhost/post', 'POST');
    const post = at('localhost/post', 'POST'); check('表单 POST 带全部 Cookie 与 max-age=0', jar(post) === all && post?.headers['cache-control'] === 'max-age=0', post?.headers);
    // 换站点后，新文档必须以自己为第一方；从别的站点脚本导航回来时 Strict 不能带上。
    await page.goto(`http://127.0.0.1:${port}/away`); seen.length = 0; await page.evaluate(`setTimeout(()=>{location.href='${base}/back'},0);1`); await wait('localhost/back');
    check('跨站脚本导航只带 Lax 与未声明 Cookie', jar(at('localhost/back')) === 'lax=1;plain=1', jar(at('localhost/back')));
    seen.length = 0; await page.goto(base + '/two'); await wait('localhost/c.js');
    check('换站后新文档的子资源按新站点计算', jar(at('localhost/c.js')) === all && !at('localhost/c.js').headers['sec-fetch-storage-access'], at('localhost/c.js')?.headers);
    const names = at('localhost/two').raw.filter((_, i) => !(i % 2));
    check('HTTP/1.1 以 Host、Connection 开头', names.slice(0, 2).join() === 'Host,Connection' && at('localhost/two').headers.connection === 'keep-alive', names);
    check('HTTP/1.1 头名大小写同 Chrome', ['sec-ch-ua', 'Upgrade-Insecure-Requests', 'User-Agent', 'Accept', 'Sec-Fetch-Site', 'Accept-Encoding', 'Accept-Language', 'Cookie'].every(n => names.includes(n)), names);
    check('HTTP/1.1 不发 Priority', !names.some(n => /^priority$/i.test(n)), names);
    check('缺省不发 DNT', seen.every(r => !r.headers.dnt) && await page.evaluate('navigator.doNotTrack') === null);
    // 页面写入的头名：HTTP/1.1 原样写出，JS 读取为小写；重名沿用第一次的写法。
    seen.length = 0; const read = JSON.parse(await page.evaluate(`(async()=>{const h=new Headers({'X-Custom-A':'1'});h.append('x-custom-a','2');h.set('X-Set','old');h.set('x-set','new');h.set('Del','1');h.delete('DEL');await fetch('/case',{headers:{'X-Custom-A':'1','X-Set':'new'}});await fetch('/lower',{headers:h});await fetch('/mod-post',{method:'POST',body:'1',headers:{'Content-Type':'text/plain'}});return JSON.stringify([[...h],h.get('X-CUSTOM-A'),h.has('del'),h.get('x-SET')])})()`));
    check('Headers 的 JS 读取结果不变', JSON.stringify(read) === JSON.stringify([[['x-custom-a', '1, 2'], ['x-set', 'new']], '1, 2', false, 'new']), read);
    const cased = at('localhost/case')?.raw ?? []; check('HTTP/1.1 保留自定义头大小写', cased.includes('X-Custom-A') && cased.includes('X-Set') && !cased.includes('x-custom-a'), cased);
    check('经 Headers 对象传入时为小写（同 Chrome）', at('localhost/lower')?.raw.includes('x-custom-a') && at('localhost/lower').raw.includes('x-set'), at('localhost/lower')?.raw);
    check('Content-Type 大小写保留且只有一个', at('localhost/mod-post', 'POST')?.raw.filter(n => /^content-type$/i.test(n)).join() === 'Content-Type', at('localhost/mod-post', 'POST')?.raw);
    const imported = await page.evaluate("new Promise(r=>{const w=new Worker('/w.js');w.onmessage=e=>r(e.data);w.onerror=e=>r('error '+e.message)})"), dep = at('127.0.0.1/dep.js');
    check('importScripts 跨源无需 CORS、不带 Origin，跨源报错被屏蔽', imported === 'ok 1 NetworkError' && dep?.headers['sec-fetch-mode'] === 'no-cors' && !dep.headers.origin, [imported, dep?.headers]);
    await page.goto(base + '/pre'); await wait('localhost/p.js'); const pre = at('localhost/p.js');
    check('脚本预加载为 no-cors 且不带 Origin', pre?.headers['sec-fetch-mode'] === 'no-cors' && !pre.headers.origin, pre?.headers);
    const gl = JSON.parse(await page.evaluate(`JSON.stringify([WebGLRenderingContext,WebGL2RenderingContext].map(C=>[C.LINES,C.prototype.STENCIL_BUFFER_BIT,C.POINTS,Object.getOwnPropertyNames(C).filter(n=>/^[A-Z0-9_]+$/.test(n)&&C[n]===0).sort().join(),Object.getOwnPropertyDescriptor(C,'LINES').writable]).concat([[WebGL2RenderingContext.TIMEOUT_IGNORED,WebGL2RenderingContext.INVALID_INDEX,WebGL2RenderingContext.READ_BUFFER]]))`));
    check('WebGL1 常量', JSON.stringify(gl[0]) === JSON.stringify([1, 1024, 0, 'NONE,NO_ERROR,POINTS,ZERO', false]), gl[0]);
    check('WebGL2 常量', JSON.stringify(gl[1]) === JSON.stringify([1, 1024, 0, 'NONE,NO_ERROR,POINTS,ZERO', false]), gl[1]);
    check('WebGL2 特殊常量', JSON.stringify(gl[2]) === JSON.stringify([-1, 4294967295, 3074]), gl[2]);
    const dnt = await browser.newPage({fingerprint: {name: 'dnt', cap: 'shape', profile: {navigator: {doNotTrack: '1'}}}}); seen.length = 0; await dnt.goto(base + '/dnt');
    check('配置 doNotTrack=1 时页面值与请求头一致', at('localhost/dnt').headers.dnt === '1' && await dnt.evaluate('navigator.doNotTrack') === '1', at('localhost/dnt').headers);
  } finally { await browser.close(); server.close(); server.closeAllConnections(); }
  console.log(failed ? `失败 ${failed} 项` : '全部通过'); process.exit(failed ? 1 : 0);
})().catch(e => { console.error('FATAL', e); process.exit(1); });
