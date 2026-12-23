/**
 * 核对 addInitScript 在各种 iframe、弹窗与 Worker 中是否先于页面脚本执行。
 * 用法：node scripts/gc-bench/init-script-matrix.cjs <SDK目录>
 * 每行输出一个场景；`早` 表示页面内联脚本运行时已注入，`后` 表示只有事后读取才有，`无` 表示没有注入。有 iframe 场景为 `无` 时退出码为 1。
 */
const http = require('node:http'), {resolve} = require('node:path');
const sdk = resolve(process.argv[2]);
const mark = `<script>window.E=typeof self.L;try{(parent===self?opener:parent).postMessage({id:new URLSearchParams(location.search).get('id')||window.name,e:window.E},'*')}catch(e){}</script>`;
let port;
const worker = "const e=typeof self.L;(self.postMessage?m=>self.postMessage(m):m=>{self.onconnect=x=>x.ports[0].postMessage(m)})(e)";
const main = () => { const o = `http://localhost:${port}`, x = `http://127.0.0.1:${port}`; return `<!doctype html><body>
<script>window.R={};window.T={};addEventListener('message',m=>{if(m.data&&m.data.id)R[m.data.id]=m.data.e});window.MAIN=typeof self.L</script>
<iframe name=静态同源 src="/f?id=静态同源"></iframe><iframe name=静态srcdoc srcdoc="${mark.replace(/"/g, '&quot;')}"></iframe><iframe name=静态空白></iframe><iframe name=静态aboutblank src="about:blank"></iframe>
<iframe name=静态跨域 src="${x}/f?id=静态跨域"></iframe><iframe name=沙箱同源 sandbox="allow-scripts" src="/f?id=沙箱同源"></iframe><iframe name=沙箱srcdoc sandbox="allow-scripts" srcdoc="${mark.replace(/"/g, '&quot;')}"></iframe>
<iframe name=data地址 src="data:text/html,${encodeURIComponent(mark.replace("new URLSearchParams(location.search).get('id')||window.name", "'data地址'"))}"></iframe><iframe name=嵌套外层 src="/nest"></iframe><iframe name=重定向 src="/redir"></iframe><iframe name=懒加载 loading=lazy src="/f?id=懒加载"></iframe>
<script>
const add=(n,f)=>{const e=document.createElement('iframe');e.name=n;f&&f(e);document.body.append(e);return e};
const sync=(n,w)=>{try{T[n]=typeof w().L}catch(e){T[n]='抛 '+e.name}};
{const e=add('动态空白');sync('动态空白',()=>e.contentWindow)}
{const e=add('动态空白写入');const d=e.contentDocument;d.open();d.write(${JSON.stringify(mark).replace(/<\/script>/g, '<\\/script>')});d.close();sync('动态空白写入',()=>e.contentWindow)}
{const d=document.createElement('div');d.innerHTML='<iframe name=innerHTML空白></iframe>';document.body.append(d);sync('innerHTML空白',()=>d.firstChild.contentWindow)}
{const e=add('javascript地址',e=>e.src='javascript:"<p>x</p>"');sync('javascript地址',()=>e.contentWindow)}
add('动态同源',e=>e.src='/f?id=动态同源');add('动态srcdoc',e=>e.srcdoc=${JSON.stringify(mark).replace(/<\/script>/g, '<\\/script>')});add('动态跨域',e=>e.src='${x}/f?id=动态跨域');
add('blob地址',e=>e.src=URL.createObjectURL(new Blob([${JSON.stringify(mark.replace("new URLSearchParams(location.search).get('id')||window.name", "'blob地址'")).replace(/<\/script>/g, '<\\/script>')}],{type:'text/html'})));
{const e=add('空白再导航');e.contentWindow.OLD=1;setTimeout(()=>e.src='/f?id=空白再导航',50)}
{const e=add('同框架二次导航',e=>e.src='/f?id=首次');e.addEventListener('load',()=>{if(!e.n){e.n=1;e.contentWindow.location.href='/f?id=同框架二次导航'}})}
{const o=document.createElement('object');o.data='/f?id=object元素';document.body.append(o)}
const W=(n,f)=>{try{const w=f(),p=w.port||w;p.onmessage=m=>R[n]=m.data;w.onerror=e=>R[n]='错误 '+e.message}catch(e){R[n]='抛 '+e.message}};
W('Worker普通',()=>new Worker('/w.js'));W('Worker blob',()=>new Worker(URL.createObjectURL(new Blob([${JSON.stringify(worker)}]))));W('Worker 模块',()=>new Worker('/w.js',{type:'module'}));W('SharedWorker',()=>new SharedWorker('/sw.js'));W('嵌套Worker',()=>new Worker('/wn.js'));
try{const w=open('/f?id=弹窗');}catch(e){}
</script>`; };
const server = http.createServer((q, r) => { const u = q.url.split('?')[0]; r.setHeader('content-type', u.endsWith('.js') ? 'text/javascript' : 'text/html; charset=utf-8');
  if (u === '/f') return r.end(mark); if (u === '/nest') return r.end('<iframe src="/f2"></iframe>'); if (u === '/f2') return r.end("<script>top.postMessage({id:'嵌套内层',e:typeof self.L},'*')</script>");
  if (u === '/redir') { r.writeHead(302, {location: encodeURI('/f?id=重定向')}); return r.end(); } if (u === '/w.js') return r.end('postMessage(typeof self.L)'); if (u === '/sw.js') return r.end('onconnect=e=>e.ports[0].postMessage(typeof self.L)'); if (u === '/wn.js') return r.end("const w=new Worker('/w.js');w.onmessage=e=>postMessage(e.data)");
  r.end(main()); });
server.listen(0, '127.0.0.1', async () => {
  port = server.address().port; const browser = await require(sdk).createBrowser(); let bad = 0;
  const page = await browser.newPage(process.env.OPT ? JSON.parse(process.env.OPT) : undefined); await page.addInitScript('self.L=1;self.INIT=(self.INIT||0)+1', process.env.TARGET ? {target: process.env.TARGET} : undefined); await page.goto(`http://localhost:${port}/`); await new Promise(f => setTimeout(f, 1500));
  const {R, T, F, main: m} = JSON.parse(await page.evaluate(`JSON.stringify({main:MAIN,R,T,F:[...document.querySelectorAll('iframe,object')].map(e=>{try{return [e.name||'object元素',typeof e.contentWindow.L,e.contentWindow.INIT]}catch(x){return [e.name,'跨域']}})})`));
  console.log('主文档', m === 'number' ? '早' : '无');
  const late = new Map(F.map(([n, l, c]) => [n, [l, c]])), names = new Set([...F.map(f => f[0]), ...Object.keys(R)]);
  for (const n of names) { const early = R[n] ?? T[n], l = late.get(n); const state = early === 'number' ? '早' : l && l[0] === 'number' ? '后' : '无';
    if (state !== '早' && l && !(l[0] === 'number' && early === undefined)) bad++; console.log(n, state, `内联=${R[n] ?? '-'} 同步读=${T[n] ?? '-'} 事后=${l ? l[0] : '-'} 次数=${l?.[1] ?? '-'}`); }
  await browser.close(); server.close(); process.exit(bad ? 1 : 0);
});
setTimeout(() => { console.log('总超时'); process.exit(2); }, 40000).unref();
