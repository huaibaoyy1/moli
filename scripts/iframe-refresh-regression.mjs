import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';

const { createBrowser } = createRequire(import.meta.url)('../bindings/node');
const libraryPath = resolve(process.argv[2] ?? 'target/quick-dev/huaibao.dll');
const browser = await createBrowser({ libraryPath });
const checks = [], samples = [];
let page;

/** 在同一Page执行断言；参数为名称、页面表达式及期望值，返回空，失败抛AssertionError。 */
async function check(name, source, expected) {
  const value = await page.evaluate(source);
  assert.deepEqual(value, expected, name);
  checks.push({ name, value });
}

try {
  page = await browser.newPage({ resources: { local: [
    { url: 'https://frame.fixture/', body: '<!doctype html><body></body>', contentType: 'text/html' },
    { url: 'https://other.fixture/child', body: '<!doctype html><title>remote</title>', contentType: 'text/html' },
    { url: 'https://frame.fixture/child', body: '<!doctype html><title>same</title>', contentType: 'text/html' },
    { url: 'https://frame.fixture/ready.js', body: 'window.readyCount=(window.readyCount||0)+1;window.order.push("external");', contentType: 'text/javascript' },
    { url: 'https://frame.fixture/image.svg', body: '<svg xmlns="http://www.w3.org/2000/svg"><text>svg</text></svg>', contentType: 'image/svg+xml' },
  ] } });
  await page.addInitScript('globalThis.initCount=(globalThis.initCount||0)+1;');
  await page.goto('https://frame.fixture/');
  await check('initial', `(()=>{globalThis.frame=document.createElement('iframe');document.body.appendChild(frame);globalThis.initial=frame.contentDocument;return [initial.URL,initial===frame.contentDocument,frame.contentWindow.initCount];})()`, ['about:blank', true, 1]);
  await check('identity', `(()=>{let n=0;for(let i=0;i<1001;i++)n+=frame.contentDocument===initial;return n;})()`, 1001);
  await check('srcdoc-replace', `new Promise(resolve=>{frame.onload=()=>{frame.onload=null;resolve([frame.contentDocument!==initial,frame.contentDocument.title,frame.contentWindow.initCount]);};frame.srcdoc='<title>srcdoc</title><p id="item">one</p>';})`, [true, 'srcdoc', 1]);
  await check('write', `(()=>{const d=frame.contentDocument;d.open();d.write('<title>written</title><script>window.writeCount=(window.writeCount||0)+1;<\/script><p id="after">two</p>');d.close();return [frame.contentDocument===d,d.title,!!d.getElementById('after'),frame.contentWindow.writeCount];})()`, [true, 'written', true, 1]);
  await check('name-and-id', `(()=>{frame.contentWindow.name='preserved';frame.id='changed';frame.setAttribute('data-test','1');return [frame.contentDocument.title,frame.contentWindow.name,document.getElementById('changed')===frame];})()`, ['written', 'preserved', true]);
  await check('nested-ready-work', `new Promise(resolve=>{const d=frame.contentDocument;globalThis.nested=d.createElement('iframe');nested.onload=()=>{nested.onload=null;const w=nested.contentWindow;resolve([nested.contentDocument.title,w.order,w.readyCount,w.initCount,nested.contentDocument===w.document]);};nested.srcdoc='<title>nested</title><script>window.order=["inline"];<\/script><script src="https://frame.fixture/ready.js"><\/script><script>order.push("last");<\/script>';d.body.appendChild(nested);})`, ['nested', ['inline', 'external', 'last'], 1, 1, true]);
  await check('realm', `(()=>{const w=nested.contentWindow,d=nested.contentDocument;return [d instanceof w.Document,d.defaultView===w,w.parent===frame.contentWindow,w.top===window];})()`, [true, true, true, true]);
  await check('cross-origin', `new Promise(resolve=>{globalThis.cross=document.createElement('iframe');cross.onload=()=>{cross.onload=null;let error='';try{void cross.contentWindow.document;}catch(e){error=e.name;}resolve([cross.contentDocument===null,error]);};cross.src='https://other.fixture/child';document.body.appendChild(cross);})`, [true, 'SecurityError']);
  await check('cross-to-same', `new Promise(resolve=>{cross.onload=()=>{cross.onload=null;resolve([cross.contentDocument.title,cross.contentDocument===cross.contentWindow.document,cross.contentWindow.initCount]);};cross.src='https://frame.fixture/child';})`, ['same', true, 1]);
  await check('svg', `new Promise(resolve=>{const svg=document.createElement('iframe');svg.onload=()=>{svg.onload=null;resolve([svg.contentDocument.contentType,svg.getSVGDocument()===svg.contentDocument]);};svg.src='https://frame.fixture/image.svg';document.body.appendChild(svg);})`, ['image/svg+xml', true]);
  await check('descriptor-and-receiver', `(()=>{const d=Object.getOwnPropertyDescriptor(HTMLIFrameElement.prototype,'contentDocument');let error='';try{d.get.call({});}catch(e){error=e.name;}return [d.enumerable,d.configurable,d.set===undefined,d.get.name,d.get.length,error];})()`, [true, true, true, 'get contentDocument', 0, 'TypeError']);
  await check('remove-reinsert', `(()=>{const f=document.createElement('iframe');document.body.appendChild(f);const d=f.contentDocument;f.remove();document.body.appendChild(f);return [!!f.contentDocument,f.contentDocument!==d,f.contentWindow.initCount];})()`, [true, true, 1]);
  await check('init-not-rerun', '[frame.contentWindow.initCount,nested.contentWindow.initCount,cross.contentWindow.initCount]', [1, 1, 1]);
  await check('stream-method-identity', `(()=>{const d=frame.contentDocument,keys=['open','write','writeln','close'],methods=keys.map(k=>d[k]);for(let i=0;i<21;i++)void frame.contentDocument;return keys.map((k,i)=>d[k]===methods[i]);})()`, [true, true, true, true]);
  await check('stream-method-contract', `(()=>{const d=frame.contentDocument;return ['open','write','writeln','close'].map(k=>{const desc=Object.getOwnPropertyDescriptor(d,k),fn=desc.value;let error='';try{new fn();}catch(e){error=e.name;}return [k,desc.writable,desc.enumerable,desc.configurable,fn.name,fn.length,fn.toString().includes('[native code]'),error];});})()`, ['open','write','writeln','close'].map(k=>[k,true,false,true,k,0,true,'TypeError']));
  await check('stream-override-preserved', `(()=>{const d=frame.contentDocument,original=d.write,custom=function replacement(){};d.write=custom;for(let i=0;i<21;i++)void frame.contentDocument;const kept=d.write===custom;d.write=original;return kept;})()`, true);
  await check('stream-deletion-preserved', `(()=>{const d=frame.contentDocument,desc=Object.getOwnPropertyDescriptor(d,'write');delete d.write;void frame.contentDocument;const absent=!Object.prototype.hasOwnProperty.call(d,'write');Object.defineProperty(d,'write',desc);return absent;})()`, true);
  await check('foreign-import-adopt', `(()=>{const d=frame.contentDocument,parsed=new DOMParser().parseFromString('<div id="parsed"><b>original</b></div>','text/html');const imported=d.importNode(parsed.getElementById('parsed'),true);d.body.appendChild(imported);void frame.contentDocument;const adopted=d.adoptNode(parsed.getElementById('parsed'));adopted.id='adopted';d.body.appendChild(adopted);void frame.contentDocument;adopted.firstChild.textContent='changed';return [imported.ownerDocument===d,adopted.ownerDocument===d,d.getElementById('parsed').textContent,d.getElementById('adopted').textContent];})()`, [true, true, 'original', 'changed']);
  await check('foreign-move-after-scan', `(()=>{const a=frame.contentDocument,b=cross.contentDocument;const parsed=new DOMParser().parseFromString('<i>move</i>','text/html'),node=b.adoptNode(parsed.body.firstChild);b.body.appendChild(node);void cross.contentDocument;void frame.contentDocument;a.body.appendChild(node);void frame.contentDocument;node.textContent='moved';const clone=node.cloneNode(true);a.body.appendChild(clone);void frame.contentDocument;return [node.ownerDocument===a,clone.ownerDocument===a,node.textContent,clone.textContent,b.body.contains(node)];})()`, [true, true, 'moved', 'moved', false]);
  await check('stream-after-replace', `new Promise(resolve=>{const old=cross.contentDocument,method=old.write;cross.onload=()=>{cross.onload=null;const d=cross.contentDocument,w=d.write;void cross.contentDocument;resolve([d!==old,w!==method,w===d.write]);};cross.srcdoc='<title>replacement</title>';})`, [true, true, true]);
  await check('getter-hook-preserved', `(()=>{const api=huaibao.webidl,get=Object.getOwnPropertyDescriptor(HTMLIFrameElement.prototype,'contentDocument').get,d=frame.contentDocument;let hits=0,token;token=api.webidlinstall(get,function(){hits++;return api.webidlcalloriginal(token,this);});try{let same=true;for(let i=0;i<21;i++)same=frame.contentDocument===d&&same;return [same,hits];}finally{api.webidlrestore(token);}})()`, [true, 21]);
  await page.evaluate('globalThis.benchFrame=document.createElement("iframe");document.body.appendChild(benchFrame);for(let i=0;i<100;i++)void benchFrame.contentDocument;');
  for (let round = 0; round < 9; round++) {
    const cpu = process.cpuUsage(), start = performance.now();
    assert.equal(await page.evaluate('(()=>{const d=benchFrame.contentDocument;let n=0;for(let i=0;i<3000;i++)n+=benchFrame.contentDocument===d;return n;})()'), 3000);
    const used = process.cpuUsage(cpu);
    samples.push({ wallMs: performance.now() - start, cpuMs: (used.user + used.system) / 1000 });
  }
  console.log(JSON.stringify({ libraryPath, sha256: createHash('sha256').update(await readFile(libraryPath)).digest('hex'), checks, samples }));
} finally {
  try { await page?.close(); } finally { await browser.close(); }
}
