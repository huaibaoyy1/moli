/**
 * 对比本机 Chrome、Firefox 与 Moli 的 `performance.now()` 开销和步长，可直接在 Windows 上运行。
 * 用法：node scripts/gc-bench/now-compare.cjs [Moli SDK 目录]
 * 浏览器路径自动查找，也可用环境变量 CHROME、FIREFOX 指定；找不到的跳过。
 * 每个浏览器使用全新的临时 profile，只访问本机页面，结束后删除。开销单位为微秒/次，取 7 轮的中位数。
 */
const http = require('node:http'), fs = require('node:fs'), os = require('node:os'), path = require('node:path'), {spawn, spawnSync} = require('node:child_process');

/** 页面内的测量脚本；用 Date.now() 计时，不受被测函数影响。返回结果对象。 */
const measure = `(()=>{const p=performance,d=document,o={};
const run=f=>{let n=2e3,t;for(;;){const a=Date.now();f(n);t=Date.now()-a;if(t>=25||n>=2e8)break;n*=t<3?8:2}const r=[];for(let k=0;k<7;k++){const a=Date.now();f(n);r.push((Date.now()-a)*1e3/n)}return +r.sort((x,y)=>x-y)[3].toFixed(3)};
let sink=0;
o['空循环']=run(n=>{for(let i=0;i<n;i++)sink+=i});
o['p.now()']=run(n=>{for(let i=0;i<n;i++)sink+=p.now()});
o['performance.now()']=run(n=>{for(let i=0;i<n;i++)sink+=performance.now()});
o['Date.now()']=run(n=>{for(let i=0;i<n;i++)sink+=Date.now()});
o['document.nodeType']=run(n=>{for(let i=0;i<n;i++)sink+=d.nodeType});
const s=[];let l=p.now();while(s.length<100){const t=p.now();if(t!==l){s.push(+(t-l).toFixed(4));l=t}}s.sort((a,b)=>a-b);o['最小步长(ms)']=s[0];o['中位步长(ms)']=s[50];o['隔离']=self.crossOriginIsolated;return o})()`;

const win = process.platform === 'win32', roots = [process.env.PROGRAMFILES, process.env['PROGRAMFILES(X86)'], process.env.LOCALAPPDATA].filter(Boolean);
/** 依次尝试环境变量、常见安装目录与 PATH，返回可执行文件路径；找不到返回 undefined。 */
const find = (env, winPath, names) => process.env[env] || (win ? roots.map(r => path.join(r, winPath)).find(f => fs.existsSync(f)) : names.map(n => spawnSync('which', [n], {encoding: 'utf8'}).stdout.trim()).find(Boolean));

/** 启动浏览器打开测量页并等待回报；`args(profile, url)` 生成命令行。超时或启动失败时返回带“错误”的对象。 */
const browser = (exe, args) => new Promise(done => {
  const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'moli-now-')); let child, timer;
  const finish = result => { clearTimeout(timer); server.close(); server.closeAllConnections(); child?.kill(); setTimeout(() => { try { fs.rmSync(profile, {recursive: true, force: true, maxRetries: 5, retryDelay: 300}); } catch {} done(result); }, 800); };
  const server = http.createServer((q, r) => {
    if (q.url === '/report') { let body = ''; q.on('data', d => body += d); q.on('end', () => { r.end(); finish(JSON.parse(body)); }); return; }
    r.setHeader('content-type', 'text/html; charset=utf-8'); r.end(q.url === '/' ? `<!doctype html><script>addEventListener('load',()=>setTimeout(()=>fetch('/report',{method:'POST',body:JSON.stringify(${measure})}),300))</script>` : '');
  }).listen(0, '127.0.0.1', () => {
    child = spawn(exe, args(profile, `http://localhost:${server.address().port}/`), {stdio: 'ignore'}); child.on('error', e => finish({错误: e.message}));
    timer = setTimeout(() => finish({错误: '30 秒内没有返回结果'}), 30000);
  });
});

/** 用 SDK 打开空白本机页并测量；页面选项使用默认值。 */
const moli = async dir => {
  const server = http.createServer((q, r) => { r.setHeader('content-type', 'text/html'); r.end('<!doctype html>'); }); await new Promise(f => server.listen(0, '127.0.0.1', f));
  const instance = await require(path.resolve(dir)).createBrowser();
  try { const page = await instance.newPage(); await page.goto(`http://localhost:${server.address().port}/`); return JSON.parse(await page.evaluate(`JSON.stringify(${measure})`)); } finally { await instance.close(); server.close(); server.closeAllConnections(); }
};

(async () => {
  const table = {}, chrome = find('CHROME', 'Google/Chrome/Application/chrome.exe', ['google-chrome', 'chromium']), firefox = find('FIREFOX', 'Mozilla Firefox/firefox.exe', ['firefox']);
  // 逐个运行，避免互相抢 CPU。
  if (chrome) table.Chrome = await browser(chrome, (p, u) => ['--headless=new', '--no-first-run', '--no-default-browser-check', ...(process.getuid?.() === 0 ? ['--no-sandbox'] : []), `--user-data-dir=${p}`, u]); else console.log('没有找到 Chrome，可用环境变量 CHROME 指定路径');
  if (firefox) table.Firefox = await browser(firefox, (p, u) => ['--headless', '--no-remote', '--new-instance', '--profile', p, u]); else console.log('没有找到 Firefox，可用环境变量 FIREFOX 指定路径');
  if (process.argv[2]) table.Moli = await moli(process.argv[2]).catch(e => ({错误: e.message})); else console.log('没有给出 Moli SDK 目录，只测浏览器');
  console.log(`${process.platform} ${process.arch} ${os.cpus()[0]?.model ?? ''}（微秒/次，步长除外）`); console.table(table); process.exit(0);
})();
