// 从全局对象出发，顺着自有属性、访问器返回值、原型和一批工厂对象走遍能到达的对象，按路径记录键、描述符与函数外形，找只有一边才有的成员。
self.TESTS = [['graph', async () => {
  const out = {}, seen = new Set(), q = [], skip = /^(huaibao|TESTS|location|top|parent|opener)$/, key = k => typeof k === 'symbol' ? '@' + String(k.description).replace('Symbol.', '') : k;
  const risky = /^(open|close|print|stop|alert|confirm|prompt|reload|navigate)$/;
  const push = (o, p, d) => { if ((typeof o === 'object' && o) || typeof o === 'function') { if (!seen.has(o)) { seen.add(o); q.push([o, p, d]); } } };
  push(globalThis, 'G', 0);
  const mk = {}, add = (n, f) => { try { mk[n] = f(); } catch {} };
  if (typeof document !== 'undefined') {
    for (const t of 'a area audio base body br button canvas caption col data datalist details dialog div dl embed fieldset font form frame frameset h1 head hr html iframe img input label legend li link map marquee menu meta meter object ol optgroup option output p param picture pre progress q script select slot source span style table tbody td template textarea time title tr track ul video x-y'.split(' ')) add('el.' + t, () => document.createElement(t));
    for (const t of 'svg g path image script a use text filter feBlend animate mpath symbol'.split(' ')) add('svg.' + t, () => document.createElementNS('http://www.w3.org/2000/svg', t));
    add('attr', () => document.createAttribute('x')); add('text', () => document.createTextNode('x')); add('comment', () => document.createComment('x')); add('frag', () => document.createDocumentFragment());
    add('range', () => document.createRange()); add('walker', () => document.createTreeWalker(document)); add('iter', () => document.createNodeIterator(document)); add('doc2', () => document.implementation.createHTMLDocument('')); add('xml', () => new DOMParser().parseFromString('<a/>', 'text/xml'));
    add('ctx2d', () => document.createElement('canvas').getContext('2d')); add('gl', () => document.createElement('canvas').getContext('webgl')); add('gl2', () => document.createElement('canvas').getContext('webgl2')); add('shadow', () => document.createElement('div').attachShadow({ mode: 'open' })); add('internals', () => { class E extends HTMLElement { constructor() { super(); this.i = this.attachInternals(); } } customElements.define('g-e' + Math.random().toString(36).slice(2), E); return new E().i; });
    add('sheet', () => { const s = document.createElement('style'); s.textContent = 'a{color:red}@media all{b{x:y}}'; document.head.append(s); return s.sheet; }); add('cs', () => getComputedStyle(document.body)); add('mql', () => matchMedia('all')); add('all', () => document.all); add('sel', () => getSelection());
    add('frame', () => { const f = document.createElement('iframe'); document.body.append(f); return f.contentWindow; }); add('framedoc', () => mk.frame.document);
    for (const n of 'Event UIEvent MouseEvent KeyboardEvent MessageEvent StorageEvent CustomEvent HashChangeEvent TouchEvent TextEvent CompositionEvent DragEvent FocusEvent BeforeUnloadEvent'.split(' ')) add('ce.' + n, () => document.createEvent(n));
  }
  for (const [n, a] of Object.entries({ Event: ['x'], MessageEvent: ['x'], ErrorEvent: ['x'], PointerEvent: ['x'], WheelEvent: ['x'], ProgressEvent: ['x'], PromiseRejectionEvent: ['x', { promise: Promise.resolve() }], AbortController: [], Headers: [], Request: ['/x'], Response: [], FormData: [], URL: ['http://a/'], URLSearchParams: [], Blob: [], File: [[], 'x'], FileReader: [], XMLHttpRequest: [], MessageChannel: [], BroadcastChannel: ['x'], TextEncoder: [], TextDecoder: [], ReadableStream: [], WritableStream: [], TransformStream: [], CompressionStream: ['gzip'], MutationObserver: [() => { }], IntersectionObserver: [() => { }], ResizeObserver: [() => { }], PerformanceObserver: [() => { }], AudioContext: [], OfflineAudioContext: [1, 1, 8000], RTCPeerConnection: [], MediaStream: [], Notification: ['x'], Worker: ['data:,'], SharedWorker: ['data:,'], EventSource: ['data:,'], Image: [], Audio: [], Option: [], DOMMatrix: [], DOMPoint: [], DOMRect: [], DOMQuad: [], Path2D: [], ImageData: [1, 1], OffscreenCanvas: [1, 1], DOMParser: [], XMLSerializer: [], XPathEvaluator: [], XSLTProcessor: [], CSSStyleSheet: [], FontFace: ['x', 'url(x)'], DataTransfer: [], SpeechSynthesisUtterance: [], Sanitizer: [], URLPattern: [], Animation: [], KeyframeEffect: [null, null], DOMException: ['x'], EventTarget: [], WebSocketStream: null, Highlight: [], Range: [], StaticRange: null, VideoFrame: null, EditContext: [], CookieStore: null, TaskController: [], Observable: [() => { }], CloseWatcher: [], NavigationPreloadManager: null })) if (a) add('new.' + n, () => new globalThis[n](...a));
  add('perfentry', () => performance.mark('g')); add('idb', () => indexedDB.open('graph')); add('err', () => { try { null.x; } catch (e) { return e; } }); add('domerr', () => { try { atom.b; atob('*'); } catch (e) { try { atob('*'); } catch (x) { return x; } } });
  for (const [n, f] of Object.entries({ fetch: () => fetch(location.href), estimate: () => navigator.storage.estimate(), keys: () => caches.open('g'), perm: () => navigator.permissions.query({ name: 'geolocation' }), bat: () => navigator.getBattery(), uad: () => navigator.userAgentData.getHighEntropyValues(['architecture', 'bitness', 'model', 'platformVersion', 'uaFullVersion', 'fullVersionList', 'wow64', 'formFactors']), key: () => crypto.subtle.generateKey('Ed25519', true, ['sign']), dir: () => navigator.storage.getDirectory(), bmp: () => createImageBitmap(new ImageData(1, 1)), adapter: () => navigator.gpu.requestAdapter(), media: () => navigator.mediaDevices.enumerateDevices(), mc: () => navigator.mediaCapabilities.decodingInfo({ type: 'file', audio: { contentType: 'audio/mp4' } }), locks: () => navigator.locks.query(), cookie: () => cookieStore.getAll() })) try { mk['async.' + n] = await Promise.race([f(), new Promise(r => setTimeout(r, 1500))]); } catch (e) { mk['async.' + n] = e; }
  for (const n in mk) push(mk[n], n, 0);
  for (let i = 0; i < q.length && i < 60000; i++) {
    const [o, p, d] = q[i]; let names; try { names = Reflect.ownKeys(o); } catch { continue; }
    if (ArrayBuffer.isView(o)) names = []; const rec = [];
    let proto; try { proto = Object.getPrototypeOf(o); } catch { }
    for (const k of names) {
      const n = key(k); if (typeof k === 'string' && /^\d+$/.test(k) || i === 0 && skip.test(n)) continue;
      let c; try { c = Object.getOwnPropertyDescriptor(o, k); } catch { continue; } if (!c) { rec.push(n + ' 无描述符'); continue; }
      const f = v => typeof v === 'function' ? 'f' + (Object.getOwnPropertyDescriptor(v, 'length') || {}).value + (Object.hasOwn(v, 'prototype') ? 'c' : '') : typeof v;
      rec.push(n + ' ' + (c.enumerable ? 'e' : '-') + (c.configurable ? 'c' : '-') + ('value' in c ? (c.writable ? 'w' : '-') + ' ' + f(c.value) : ' ' + (c.get ? 'g' : '') + (c.set ? 's' : '')));
      if (d > 5 || skip.test(n)) continue;
      if ('value' in c) push(c.value, p + '.' + n, d + 1); else { push(c.get, p + '.get ' + n, d + 1); push(c.set, p + '.set ' + n, d + 1); try { push(c.get.call(o), p + '.' + n, d + 1); } catch { } }
    }
    if (proto) { rec.push('^ ' + (() => { try { return Object.prototype.toString.call(proto) + (Object.hasOwn(proto, 'constructor') ? ' ' + proto.constructor.name : ''); } catch { return '?'; } })()); push(proto, p + '.^', d + 1);
      // 用实例逐个读原型上的访问器，走到它们返回的对象。
      if (d < 4 && typeof o === 'object') for (let x = proto, h = 0; x && h < 8; x = Object.getPrototypeOf(x), h++) for (const k of Reflect.ownKeys(x)) { const c = Object.getOwnPropertyDescriptor(x, k); if (c && c.get && !skip.test(key(k)) && !risky.test(key(k))) try { const v = c.get.call(o); push(v, p + '.' + key(k), d + 1); if (v && typeof v.catch === 'function') v.catch(() => { }); } catch { } } }
    out[p] = rec;
  }
  return JSON.stringify(out);
}]];
