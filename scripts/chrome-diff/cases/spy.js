// 页面把内置函数、接口方法、访问器和构造器全部换成会记录的版本，再逐项调用 API；
// 记录里多出来的名字，就是引擎内部调用了页面可以改写的成员。两边记录应完全相同。
self.TESTS = (() => {
  const dom = typeof document !== 'undefined', T = [], apply = Reflect.apply, construct = Reflect.construct, define = Object.defineProperty, describe = Object.getOwnPropertyDescriptor, keys = Reflect.ownKeys, say = String;
  const wait = ms => new P(r => timer(r, ms)), P = Promise, timer = setTimeout.bind(self), raw = { join: Array.prototype.join, sort: Array.prototype.sort };
  let iters = 0, on = false, log = Object.create(null);
  const hit = n => { if (on) log[n] = 1; };
  const skip = /^(huaibao|TESTS|runAll|show|err|window|self|document|location|top|parent|frames|chrome|undefined|NaN|Infinity|globalThis)$/;
  const wrap = (fn, name) => { const w = { f(...a) { hit(name); return new.target ? construct(fn, a, new.target) : apply(fn, this, a); } }.f; try { define(w, 'name', { value: fn.name, configurable: true }); define(w, 'length', { value: fn.length, configurable: true }); } catch {} return w; };
  const seen = new Set;
  const patch = (o, label) => { if (!o || seen.has(o)) return; seen.add(o); for (const k of keys(o)) { if (k === 'constructor' || k === 'prototype' || k === 'caller' || k === 'callee' || k === 'arguments') continue; const d = describe(o, k); if (!d || !d.configurable) continue; const n = label + '.' + say(k).replace(/^Symbol\((.*)\)$/, '@@$1');
    if (typeof d.value === 'function' && !/^[A-Z]/.test(say(k))) { d.value = wrap(d.value, n + '()'); define(o, k, d); }
    else if (d.get || d.set) { if (d.get) d.get = wrap(d.get, 'get ' + n); if (d.set) d.set = wrap(d.set, 'set ' + n); define(o, k, d); } } };
  // 从未被页面定义的成员名被读取时也算：在 Object.prototype 上放只记录、返回 undefined 的访问器。
  const probe = 'then,done,value,next,return,enumerable,configurable,writable,bubbles,cancelable,composed,detail,type,signal,once,passive,capture,status,statusText,headers,url,method,body,mode,credentials,cache,redirect,referrer,integrity,keepalive,duplex,priority,window,start,pull,cancel,write,close,abort,transform,flush,size,highWaterMark,autoAllocateChunkSize,transfer,name,message,code,lastModified,endings,source,origin,ports,data,lastEventId,key,oldValue,newValue,storageArea,resolve,reject,promise,state,kind,result,readable,writable,closed,ready,x,y,width,height,root,rootMargin,threshold,childList,attributes,subtree,characterData,buffer,byteOffset,byteLength,constructor2,toJSON,raw,index,input,groups,length2,0,1,2'.split(',');
  const arm = () => {
    for (const n of Object.getOwnPropertyNames(self)) { if (skip.test(n)) continue; const d = describe(self, n); if (!d) continue; const v = d.value;
      if (typeof v === 'function' && /^[A-Z]/.test(n)) { patch(v, n); if (v.prototype) patch(v.prototype, n + '.prototype'); }
      else if (v && typeof v === 'object' && /^[A-Z]/.test(n)) { patch(v, n); for (const k of keys(v)) { const c = describe(v, k).value; if (typeof c === 'function' && /^[A-Z]/.test(say(k))) { patch(c, n + '.' + k); if (c.prototype) patch(c.prototype, n + '.' + k + '.prototype'); } } } }
    for (const p of [Object.getPrototypeOf(Int8Array), Object.getPrototypeOf(Object.getPrototypeOf(async function* () { }.prototype)), Object.getPrototypeOf([][Symbol.iterator]()), Object.getPrototypeOf(new Map().entries()), Object.getPrototypeOf(new Set().values()), Object.getPrototypeOf(''.matchAll(/a/g))]) { patch(p, '迭代器' + ++iters); if (p.prototype) patch(p.prototype, 'TypedArray.prototype'); }
    for (let p = Object.getPrototypeOf(self); p && p !== Object.prototype; p = Object.getPrototypeOf(p)) patch(p, 'global');
    for (const n of Object.getOwnPropertyNames(self)) { if (skip.test(n)) continue; const d = describe(self, n); if (!d.configurable) continue;
      if (typeof d.value === 'function') { const f = d.value; if (/^[A-Z]/.test(n)) d.value = new Proxy(f, { construct(t, a, nt) { hit('new ' + n); return construct(t, a, nt === d.value ? t : nt); }, apply(t, s, a) { hit(n + '()'); return apply(t, s, a); } }); else d.value = wrap(f, n + '()'); try { define(self, n, d); } catch {} }
      else if (d.get || d.set) { if (d.get) d.get = wrap(d.get, 'get ' + n); if (d.set) d.set = wrap(d.set, 'set ' + n); try { define(self, n, d); } catch {} } }
    for (const n of probe) { if (n in Object.prototype) continue; define(Object.prototype, n, { __proto__: null, configurable: true, get() { hit('读 ' + n); }, set(v) { hit('写 ' + n); define(this, n, { __proto__: null, value: v, writable: true, enumerable: true, configurable: true }); } }); }
    for (const n of ['0', '1', '2']) define(Array.prototype, n, { __proto__: null, configurable: true, get() { hit('数组读 ' + n); }, set(v) { hit('数组写 ' + n); define(this, n, { __proto__: null, value: v, writable: true, enumerable: true, configurable: true }); } });
  };
  const run = f => async () => { log = Object.create(null); let r = 'ok'; on = true; try { r = 'ok'; await P.race([f(), wait(700)]); } catch (e) { r = 'throw'; } await wait(15); on = false; const names = keys(log); apply(raw.sort, names, []); return r + ' ' + apply(raw.join, names, [' | ']); };
  let armed = false;
  const add = (n, f) => T.push([n, () => { if (!armed) { armed = true; arm(); } return run(f)(); }]);
  const code = text => { for (const line of text.split('\n')) if (line.trim()) { const f = new Function(line.replace(/^(\S+) /, '')); add(line.slice(0, 90), f); } };
  code(`
空 return 1
微任务 return Promise.resolve(1).then(()=>1)
定时 return new Promise(r=>setTimeout(r,1))
fetch文本 return fetch('/none').then(r=>r.text())
fetchJSON return fetch('/none').then(r=>r.json()).catch(()=>0)
fetch流 return fetch('/none').then(r=>r.body.getReader().read())
fetch克隆 return fetch('/none').then(r=>Promise.all([r.clone().text(),r.arrayBuffer()]))
fetch取消 const c=new AbortController;const p=fetch('/none',{signal:c.signal}).catch(()=>0);c.abort();return p
fetchPOST return fetch('/none',{method:'POST',body:new URLSearchParams('a=1'),headers:{a:'b'}})
fetch表单 const d=new FormData;d.append('a',new Blob(['x']),'n');return fetch('/none',{method:'POST',body:d})
Response文本 return new Response('a').text()
Response对象 return new Response('{"a":1}').json()
Response坏JSON return new Response('{').json().catch(()=>0)
Response流 return new Response(new ReadableStream({start(c){c.enqueue(new Uint8Array(2));c.close()}})).arrayBuffer()
Response流blob return new Response(new ReadableStream({start(c){c.enqueue(new Uint8Array(2));c.close()}})).blob()
Response流表单 return new Response(new ReadableStream({start(c){c.close()}}),{headers:{'content-type':'application/x-www-form-urlencoded'}}).formData()
Response表单 return new Response('a=1',{headers:{'content-type':'application/x-www-form-urlencoded'}}).formData()
Response多段 return new Response('--x\\r\\nContent-Disposition: form-data; name="a"; filename="b"\\r\\n\\r\\nq\\r\\n--x--',{headers:{'content-type':'multipart/form-data;boundary=x'}}).formData()
Response克隆流 const r=new Response(new ReadableStream({start(c){c.enqueue(new Uint8Array(2));c.close()}}));const c=r.clone();return Promise.all([r.text(),c.text()])
Response静态 return [Response.json({a:1}),Response.error(),Response.redirect('/')].length
Response字节 return new Response('a').bytes()
textStream return new Response('a').textStream().getReader().read()
Request return new Request('/a',{method:'POST',body:'a'}).clone().text()
Request信号 const c=new AbortController;return new Request('/a',{signal:c.signal}).signal.aborted
Headers return [...new Headers([['a','b'],['c','d']])].length
FormData const d=new FormData;d.append('a','b');return [...d].length
URLSearchParams return [...new URLSearchParams({a:1})].length
URL const u=new URL('http://a/?b=1');u.searchParams.set('c','2');return u.href
可读流 return new ReadableStream({start(c){c.enqueue(1);c.close()}}).getReader().read()
可读流迭代 return (async()=>{for await(const x of new ReadableStream({start(c){c.enqueue(1);c.close()}}));})()
可读流from return ReadableStream.from([1,2]).getReader().read()
字节流 return new ReadableStream({type:'bytes',start(c){c.enqueue(new Uint8Array(2))}}).getReader({mode:'byob'}).read(new Uint8Array(1))
tee const [a,b]=new ReadableStream({start(c){c.enqueue(1);c.close()}}).tee();return Promise.all([a.getReader().read(),b.getReader().read()])
pipeTo return new ReadableStream({start(c){c.enqueue(1);c.close()}}).pipeTo(new WritableStream({write(){}}))
pipe信号 const c=new AbortController;const p=new ReadableStream({}).pipeTo(new WritableStream({}),{signal:c.signal}).catch(()=>0);c.abort();return p
可写流 const w=new WritableStream({write(){}}).getWriter();w.write(1);return w.close()
可写流取消 return new WritableStream({}).abort(1)
变换流 const t=new TransformStream({transform(x,c){c.enqueue(x)}});const w=t.writable.getWriter();w.write(1);return t.readable.getReader().read()
文本解码流 const t=new TextDecoderStream;const w=t.writable.getWriter();w.write(new Uint8Array([65]));return t.readable.getReader().read()
文本编码流 const t=new TextEncoderStream;const w=t.writable.getWriter();w.write('a');return t.readable.getReader().read()
压缩流 return new Response(new Blob(['a']).stream().pipeThrough(new CompressionStream('gzip'))).arrayBuffer()
Blob文本 return new Blob(['a','b']).text()
Blob切片 return new Blob(['ab']).slice(0,1).arrayBuffer()
Blob流 return new Blob(['ab']).stream().getReader().read()
File return new File(['a'],'b').bytes()
FileReader return new Promise(r=>{const f=new FileReader;f.onload=r;f.readAsText(new Blob(['a']))})
对象URL const u=URL.createObjectURL(new Blob(['a']));return fetch(u).then(r=>r.text()).then(()=>URL.revokeObjectURL(u))
structuredClone return structuredClone({a:[1,new Map([[1,2]]),new Date,/a/g,new Error('x')]})
structuredClone转移 const b=new ArrayBuffer(1);return structuredClone({b},{transfer:[b]})
structuredClone错误 try{structuredClone(()=>1)}catch(e){return e.name}
MessageChannel return new Promise(r=>{const c=new MessageChannel;c.port1.onmessage=r;c.port2.postMessage({a:1})})
postMessage转移 return new Promise(r=>{const c=new MessageChannel,d=new MessageChannel;c.port1.onmessage=r;c.port2.postMessage(d.port1,[d.port1])})
BroadcastChannel return new Promise(r=>{const a=new BroadcastChannel('q'),b=new BroadcastChannel('q');a.onmessage=()=>{a.close();b.close();r()};b.postMessage(1)})
EventTarget const t=new EventTarget;t.addEventListener('a',()=>1,{once:true});return t.dispatchEvent(new Event('a'))
事件信号 const t=new EventTarget,c=new AbortController;t.addEventListener('a',()=>1,{signal:c.signal});c.abort();return 1
AbortSignal.any const c=new AbortController;const s=AbortSignal.any([c.signal]);c.abort();return s.aborted
AbortSignal.timeout return new Promise(r=>AbortSignal.timeout(1).onabort=r)
throwIfAborted try{AbortSignal.abort().throwIfAborted()}catch(e){return e.name}
crypto摘要 return crypto.subtle.digest('SHA-256',new Uint8Array(1))
crypto密钥 return crypto.subtle.generateKey({name:'AES-GCM',length:128},true,['encrypt','decrypt']).then(k=>crypto.subtle.exportKey('jwk',k))
crypto签名 return crypto.subtle.generateKey({name:'ECDSA',namedCurve:'P-256'},true,['sign','verify']).then(k=>crypto.subtle.sign({name:'ECDSA',hash:'SHA-256'},k.privateKey,new Uint8Array(1)))
crypto导入 return crypto.subtle.importKey('raw',new Uint8Array(16),'AES-CBC',true,['encrypt']).then(k=>crypto.subtle.encrypt({name:'AES-CBC',iv:new Uint8Array(16)},k,new Uint8Array(1)))
crypto导入jwk return crypto.subtle.importKey('jwk',{kty:'oct',k:'AAAAAAAAAAAAAAAAAAAAAA',alg:'A128GCM',ext:true},'AES-GCM',true,['encrypt'])
随机数 return crypto.getRandomValues(new Uint8Array(1)).length+crypto.randomUUID().length
IndexedDB return new Promise(r=>{const q=indexedDB.open('spy',1);q.onupgradeneeded=()=>q.result.createObjectStore('s',{keyPath:'id'}).createIndex('i','a');q.onsuccess=()=>{const t=q.result.transaction('s','readwrite'),s=t.objectStore('s');s.put({id:1,a:2});s.index('i').getAll();s.openCursor().onsuccess=e=>{};t.oncomplete=()=>{q.result.close();r()}}})
caches return caches.open('spy').then(async c=>{await c.put('/a',new Response('x'));const m=await c.match('/a');await m.text();await c.keys();return caches.delete('spy')})
cookieStore return cookieStore.set('a','b').then(()=>cookieStore.get('a')).then(()=>cookieStore.delete('a'))
locks return navigator.locks.request('a',()=>1)
权限 return navigator.permissions.query({name:'geolocation'})
存储估算 return navigator.storage.estimate()
OPFS return navigator.storage.getDirectory().then(async d=>{const f=await d.getFileHandle('spy',{create:true});const w=await f.createWritable();await w.write('a');await w.close();await (await f.getFile()).text();for await(const x of d.values());return d.removeEntry('spy')})
性能标记 performance.mark('a');performance.measure('b','a');return performance.getEntriesByType('mark').length
性能观察 return new Promise(r=>{new PerformanceObserver((l,o)=>{o.disconnect();r()}).observe({entryTypes:['mark']});performance.mark('z')})
reportError addEventListener('error',e=>e.preventDefault(),{once:true});reportError(new Error('x'));return 1
未处理拒绝 return new Promise(r=>{addEventListener('unhandledrejection',e=>{e.preventDefault();r()},{once:true});Promise.reject(1)})
调度 return self.scheduler?scheduler.postTask(()=>1):0
queueMicrotask return new Promise(r=>queueMicrotask(r))
TextDecoder return new TextDecoder().decode(new TextEncoder().encode('a'))
wasm return WebAssembly.compileStreaming(new Response(new Uint8Array([0,97,115,109,1,0,0,0]),{headers:{'content-type':'application/wasm'}}))
Observable return new Observable(s=>{s.next(1);s.complete()}).toArray()
Observable变换 return Observable.from([1,2]).map(x=>x).filter(x=>x).take(1).first()
CSS数值 return CSS.px(1).add(CSS.px(2)).toString()
DOMMatrix return new DOMMatrix([1,0,0,1,0,0]).multiply(new DOMMatrix).toFloat32Array().length
ImageData return new ImageData(1,1).data.length
OffscreenCanvas const c=new OffscreenCanvas(2,2);const x=c.getContext('2d');x.fillRect(0,0,1,1);x.getImageData(0,0,1,1);return c.convertToBlob()
ImageBitmap return createImageBitmap(new ImageData(1,1)).then(b=>b.close())
Path2D const p=new Path2D('M0 0');p.addPath(new Path2D);return 1
FontFace return new FontFace('a',new ArrayBuffer(1)).load().catch(()=>0)
WebSocket return new Promise(r=>{const w=new WebSocket('ws://127.0.0.1:1/');w.onerror=r})
EventSource return new Promise(r=>{const e=new EventSource('/none');e.onerror=()=>{e.close();r()}})
XHR return new Promise(r=>{const x=new XMLHttpRequest;x.open('GET','/none');x.onloadend=r;x.send()})
XHRjson return new Promise(r=>{const x=new XMLHttpRequest;x.open('GET','/none');x.responseType='json';x.onloadend=()=>r(x.response);x.send()})
XHR头 return new Promise(r=>{const x=new XMLHttpRequest;x.open('POST','/none');x.setRequestHeader('a','b');x.upload.onload=()=>{};x.onloadend=()=>r(x.getAllResponseHeaders());x.send('a')})
Worker return new Promise(r=>{const w=new Worker('data:text/javascript,postMessage(1)');w.onmessage=()=>{w.terminate();r()};w.onerror=r})
Notification return Notification.permission
媒体能力 return navigator.mediaCapabilities.decodingInfo({type:'file',video:{contentType:'video/mp4;codecs=avc1.42E01E',width:1,height:1,bitrate:1,framerate:1}})
UA数据 return navigator.userAgentData.getHighEntropyValues(['platform','model'])
URLPattern return new URLPattern({pathname:'/a/:b'}).exec('http://x/a/c').pathname.groups.b
DOMException return new DOMException('a','b').name
Intl return new Intl.DateTimeFormat('en').format(new Date(0))+(1).toLocaleString()+new Date(0).toLocaleString()
存储管理 return navigator.storage.persisted()`);
  if (dom) code(`
创建节点 const d=document.createElement('div');d.innerHTML='<p a=1>x</p>';document.body.append(d);d.querySelectorAll('p').forEach(()=>1);d.remove();return 1
属性 const d=document.createElement('div');d.setAttribute('a','1');d.dataset.b='2';d.classList.add('c');d.toggleAttribute('e');return [...d.attributes].length
样式 const d=document.createElement('div');d.style.color='red';d.style.cssText='width:1px';document.body.append(d);getComputedStyle(d).width;d.remove();return 1
MutationObserver return new Promise(r=>{const o=new MutationObserver(()=>{o.disconnect();r()});o.observe(document.body,{childList:true});document.body.append('x')})
IntersectionObserver return new Promise(r=>{const o=new IntersectionObserver(()=>{o.disconnect();r()});o.observe(document.body)})
ResizeObserver return new Promise(r=>{const o=new ResizeObserver(()=>{o.disconnect();r()});o.observe(document.body)})
点击 const b=document.createElement('button');document.body.append(b);b.onclick=()=>1;b.click();b.remove();return 1
复选框 const b=document.createElement('input');b.type='checkbox';document.body.append(b);b.click();b.remove();return b.checked
输入 const b=document.createElement('input');document.body.append(b);b.focus();b.value='x';b.select();b.setSelectionRange(0,1);b.blur();b.remove();return 1
表单 const f=document.createElement('form');f.innerHTML='<input name=a value=1><select name=s><option>q</select>';f.onsubmit=e=>{e.preventDefault()};document.body.append(f);f.requestSubmit();new FormData(f);f.reset();f.checkValidity();f.remove();return 1
焦点消失 const b=document.createElement('input');document.body.append(b);b.focus();b.style.display='none';b.offsetWidth;return new Promise(r=>setTimeout(()=>{b.remove();r()},30))
自定义元素 class X extends HTMLElement{connectedCallback(){}attributeChangedCallback(){}static observedAttributes=['a']};const n='x-'+Math.random().toString(36).slice(2);customElements.define(n,X);const e=document.createElement(n);e.setAttribute('a','1');document.body.append(e);e.remove();return customElements.whenDefined(n)
影子根 const d=document.createElement('div');const s=d.attachShadow({mode:'open'});s.innerHTML='<slot></slot>';d.append('a');document.body.append(d);s.firstChild.assignedNodes();d.remove();return 1
范围 const r=document.createRange();r.selectNodeContents(document.body);r.getBoundingClientRect();r.getClientRects();return r.toString().length
选区 const s=getSelection();s.selectAllChildren(document.body);s.getComposedRanges();s.removeAllRanges();return 1
遍历 const w=document.createTreeWalker(document.body,1,{acceptNode(){return 1}});w.nextNode();const i=document.createNodeIterator(document.body);i.nextNode();return 1
DOMParser return new DOMParser().parseFromString('<a>x','text/html').body.textContent
序列化 return new XMLSerializer().serializeToString(document.body).length
XPath return document.evaluate('//body',document,null,9).singleNodeValue===document.body
模板 const t=document.createElement('template');t.innerHTML='<b>x</b>';return document.importNode(t.content,true).childNodes.length
insertAdjacent document.body.insertAdjacentHTML('beforeend','<i>x</i>');document.body.lastChild.remove();return 1
脚本插入 const s=document.createElement('script');s.textContent='1';document.body.append(s);s.remove();return 1
脚本加载 return new Promise(r=>{const s=document.createElement('script');s.src='/none';s.onload=s.onerror=()=>{s.remove();r()};document.body.append(s)})
图片 return new Promise(r=>{const i=new Image;i.onload=i.onerror=r;i.src='data:image/gif;base64,R0lGODlhAQABAAAAACw='})
图片解码 const i=new Image;i.src='data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7';return i.decode()
iframe return new Promise(r=>{const f=document.createElement('iframe');f.srcdoc='a';f.onload=()=>{f.contentWindow.postMessage(1,'*');f.remove();r()};document.body.append(f)})
窗口消息 return new Promise(r=>{addEventListener('message',r,{once:true});postMessage({a:1},'*')})
画布 const c=document.createElement('canvas');const x=c.getContext('2d');x.fillText('a',1,1);x.measureText('a').width;x.createLinearGradient(0,0,1,1).addColorStop(0,'red');x.setTransform(new DOMMatrix);c.toDataURL();return new Promise(r=>c.toBlob(r))
WebGL const g=document.createElement('canvas').getContext('webgl');if(!g)return 0;g.getParameter(g.VERSION);g.getSupportedExtensions();g.getExtension('WEBGL_debug_renderer_info');g.getShaderPrecisionFormat(g.VERTEX_SHADER,g.HIGH_FLOAT);return 1
音频 const a=new OfflineAudioContext(1,128,44100);const o=a.createOscillator();o.connect(a.destination);o.start();return a.startRendering().then(b=>b.getChannelData(0).length)
音频工作集 const a=new OfflineAudioContext(1,128,44100);return a.audioWorklet.addModule('data:text/javascript,registerProcessor("a",class extends AudioWorkletProcessor{process(){}})').then(()=>new AudioWorkletNode(a,'a'))
媒体 const v=document.createElement('video');v.canPlayType('video/mp4');v.src='/none';return new Promise(r=>v.onerror=r)
动画 const a=document.body.animate([{opacity:0},{opacity:1}],1);return a.finished
动画帧 return new Promise(r=>requestAnimationFrame(r))
空闲 return new Promise(r=>requestIdleCallback(r))
历史 history.pushState({a:1},'','#a');history.replaceState(null,'','#');return 1
导航 return navigation.navigate('#q',{info:1}).finished
存储 localStorage.setItem('a','b');localStorage.a;localStorage.removeItem('a');sessionStorage.clear();return 1
媒体查询 return matchMedia('(min-width:1px)').matches
TrustedTypes return trustedTypes.createPolicy('p'+Math.random(),{createHTML:x=>x}).createHTML('a')+''
剪贴板 return navigator.clipboard.writeText('a').catch(()=>0)
样式表 const s=new CSSStyleSheet;s.replaceSync('a{color:red}');s.insertRule('b{}');document.adoptedStyleSheets=[s];document.adoptedStyleSheets=[];return s.cssRules.length
高亮 const r=document.createRange();r.selectNodeContents(document.body);CSS.highlights.set('a',new Highlight(r));CSS.highlights.highlightsFromPoint(1,1);CSS.highlights.clear();return 1
对话框 const d=document.createElement('dialog');document.body.append(d);d.showModal();d.close('x');d.remove();return 1
弹层 const d=document.createElement('div');d.popover='auto';document.body.append(d);d.showPopover();d.hidePopover();d.remove();return 1
details const d=document.createElement('details');document.body.append(d);d.open=true;d.remove();return 1
视图过渡 return document.startViewTransition(()=>1).finished.catch(()=>0)
SVG const s=document.createElementNS('http://www.w3.org/2000/svg','svg');document.body.append(s);s.createSVGPoint().matrixTransform(s.createSVGMatrix());s.getBBox();s.remove();return 1
元素坐标 document.elementFromPoint(1,1);document.caretPositionFromPoint(1,1);document.body.getBoundingClientRect();return 1
滚动 scrollTo(0,1);document.body.scrollIntoView({behavior:'instant'});return 1
RTC const p=new RTCPeerConnection;p.createDataChannel('a');return p.createOffer().then(o=>p.setLocalDescription(o)).then(()=>p.getStats()).then(()=>p.close())
语音 speechSynthesis.getVoices();return 1
执行命令 document.execCommand('copy');return 1
document.write const f=document.createElement('iframe');document.body.append(f);f.contentDocument.write('<p>a');f.contentDocument.close();f.remove();return 1
事件构造 return [new MouseEvent('a',{clientX:1}),new KeyboardEvent('a',{key:'a'}),new CustomEvent('a',{detail:1}),new MessageEvent('a'),new ErrorEvent('a'),new ProgressEvent('a'),new CloseEvent('a'),new StorageEvent('a')].length
内联处理 const d=document.createElement('div');d.setAttribute('onclick','1');d.onclick;d.click();return 1
字体集 document.fonts.check('1px a');return document.fonts.load('1px a')
选择器 document.querySelector('body > *');document.body.matches('body');document.body.closest('html');return 1
节点操作 const a=document.createElement('a'),t=document.createTextNode('xy');a.append(t);t.splitText(1);a.normalize();a.cloneNode(true);a.replaceChildren('q');a.isEqualNode(a);a.compareDocumentPosition(document.body);return 1
集合 return [...document.body.children,...document.querySelectorAll('*'),...document.forms].length`);
  return T;
})();
