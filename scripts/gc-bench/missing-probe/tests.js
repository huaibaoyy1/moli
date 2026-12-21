// 每项：[编号, 函数]；返回可 JSON 化的值，抛错记为 "名称: 文本"
const E=f=>{try{const v=f();return v===undefined?'undefined':v}catch(e){return `${e.name}: ${e.message}`}};
const T=v=>v===null?'null':typeof v==='function'?'function':typeof v==='object'?Object.prototype.toString.call(v):String(v);
const has=(o,...n)=>n.filter(k=>!(k in o)).join()||'全有';
const el=(t,p=document.body)=>p.appendChild(document.createElement(t));
const sl=m=>new Promise(r=>setTimeout(r,m));
const gl=(v=1)=>{const c=document.createElement('canvas');c.width=c.height=16;return c.getContext(v===2?'webgl2':'webgl',{preserveDrawingBuffer:true})};
const px=(c,x,y)=>[...c.getImageData(x,y,1,1).data].join();
const c2=(w=60,h=60)=>{const c=document.createElement('canvas');c.width=w;c.height=h;return c.getContext('2d')};
const AE=async f=>{try{const v=await f();return v===undefined?'undefined':v}catch(e){return `${e.name}: ${e.message}`}};
const tests={
F1:async()=>{const g=gl();let ev=0;g.canvas.addEventListener('webglcontextlost',()=>ev++);g.getExtension('WEBGL_lose_context').loseContext();const a=g.isContextLost();await sl(80);return [a,g.isContextLost(),ev]},
F2:()=>AE(async()=>T(await createImageBitmap(c2().canvas))),
F3:()=>E(()=>{const o=new OffscreenCanvas(8,8);o.getContext('2d');return T(o.transferToImageBitmap())}),
F4:async()=>{const f=new FontFace('zz','local("No Such Font 123")');const r=await AE(async()=>T(await f.load()));return [r,f.status]},
F5:()=>[innerHeight===document.documentElement.clientHeight,innerHeight,document.documentElement.clientHeight,innerWidth,document.documentElement.clientWidth],
F6:()=>[performance.memory.jsHeapSizeLimit,navigator.deviceMemory],
F7:()=>AE(async()=>{const p=new RTCPeerConnection();p.createDataChannel('a');const o=await p.createOffer();return [o.sdp.length,/ice-ufrag/.test(o.sdp),/fingerprint/.test(o.sdp),/setup/.test(o.sdp)]}),
S1:()=>[document.documentElement.getAttribute('lang'),document.documentElement.getAttribute('dir')],
S2:async()=>{await (await fetch('/slow?1')).text();await sl(100);const r=performance.getEntriesByType('resource').find(e=>/slow\?1/.test(e.name));return r?[r.duration>30,r.requestStart>0,r.responseStart>r.requestStart,r.responseEnd>=r.responseStart,r.transferSize>0,r.nextHopProtocol]:'无条目'},
C1:()=>[gl().getParameter(0x1F00),gl().getParameter(0x1F01),gl(2).getParameter(0x1F00)],
C2:()=>[E(()=>JSON.stringify(c2().getContextAttributes())),E(()=>JSON.stringify(new OffscreenCanvas(1,1).getContext('2d').getContextAttributes?.()))],
C3:()=>{const g=gl();const d=[0x8622,0x8623,0x8624,0x8625,0x886A,0x889F].map(p=>E(()=>T(g.getVertexAttrib(0,p))));const b=g.createBuffer();g.bindBuffer(g.ARRAY_BUFFER,b);g.enableVertexAttribArray(0);g.vertexAttribPointer(0,2,g.FLOAT,true,16,4);return [d.join(),[0x8622,0x8623,0x8624,0x8625,0x886A,0x889F].map(p=>T(g.getVertexAttrib(0,p))).join()]},
C4:()=>[E(()=>document.body.matches('')),E(()=>document.querySelector('!')),E(()=>document.querySelectorAll('a['))],
C5:()=>E(()=>document.createElement('<')),
C6:()=>E(()=>document.body.insertAdjacentHTML('bad','x')),
C7:()=>E(()=>document.createElement('p').setAttribute('<','1')),
C8:()=>E(()=>document.createCDATASection('x')),
E1:()=>[E(()=>document.createTextNode('a').appendChild(document.createElement('p'))),E(()=>document.createTextNode('a').insertBefore(document.createElement('p'),null)),E(()=>document.createElement('p').removeChild(document.createElement('b'))),E(()=>document.createElement('p').replaceChild(document.createElement('b'),document.createElement('i')))],
E2:()=>['add','remove','toggle'].map(m=>E(()=>document.createElement('p').classList[m]('a b'))).concat(E(()=>document.createElement('p').classList.replace('a b','c')),E(()=>document.createElement('p').classList.add(''))),
E3:()=>E(()=>document.createElementNS('http://www.w3.org/1999/xhtml','<')),
E4:()=>E(()=>document.createElement('p').setAttributeNS('urn:x','<x','1')),
E5:()=>[E(()=>history.pushState(null,'','http://example.com/')),E(()=>history.replaceState(null,'','http://example.com/'))],
E6:()=>E(()=>new XMLHttpRequest().open('GET','http://[bad')),
E7:()=>E(()=>new MutationObserver(()=>{}).observe(document.body,{})),
E8:()=>[E(()=>new IntersectionObserver(()=>{}).observe('x')),E(()=>new ResizeObserver(()=>{}).observe('x')),E(()=>new MutationObserver(()=>{}).observe('x',{}))],
E9:()=>E(()=>new TextDecoder('utf-8',{fatal:true}).decode(new Uint8Array([255]))),
E10:()=>E(()=>btoa('中')),
E11:()=>[E(()=>T(new WebSocket('ftp://localhost/'))),E(()=>{const w=new WebSocket('http://localhost:1/');const u=w.url;w.close();return u})],
E12:()=>E(()=>document.querySelectorAll('html:lang(en, fr)').length),
E14:async()=>{const o=[];for(const c of ['video/mp4; codecs="avc1.42E01E"','video/webm; codecs="vp09.00.10.08"','video/mp4; codecs="zzzz"'])o.push(await AE(async()=>{const r=await navigator.mediaCapabilities.decodingInfo({type:'file',video:{contentType:c,width:1280,height:720,bitrate:1e6,framerate:30}});return [r.supported,r.smooth,r.powerEfficient].join()}));return o},
E15:()=>['video/webm; codecs="vp9"','video/mp4; codecs="av01.0.05M.08"','audio/mp4; codecs="mp4a.40.2"','audio/mpeg'].map(t=>MediaSource.isTypeSupported(t)),
E16:()=>{const d=el('div');d.style.cssText='position:absolute;left:-4e37px;width:8e37px;height:10px;top:0';const r=d.getBoundingClientRect();d.remove();return [r.left,r.width]},
E17:()=>has(window,'StyleMedia','MutationEvent','VideoTrack','VideoTrackList','TrustedType','BarcodeDetector','Hid','HidDevice','HID','HIDDevice','FrameType','XRLight','XRMediaBinding','XRWebGLBinding'),
E18:()=>['cpuPerformance' in navigator,T(navigator.cpuPerformance)],
E19:async()=>[await AE(async()=>(await navigator.mediaDevices.enumerateDevices()).length),E(()=>Object.keys(navigator.mediaDevices.getSupportedConstraints()).length),await AE(async()=>(await navigator.storage.estimate()).quota>2e9),T(document.pictureInPictureEnabled)],
E20:()=>{const g=gl();return [0xB44,0xB71,0xBE2,0xC11,0xB90,0xB45,0xB46,0xB73,0xB74,0xD33,0x846D,0x84E8,0x8073,0x8D57,0x80AA,0x8869,0x0C22,0x0B72,0x80C9,0x8005,0x8009,0x0CF5,0x9240,0x0D05,0x8038,0x0B21].filter(p=>g.getParameter(p)===null).map(p=>'0x'+p.toString(16)).join()||'全部非 null'},
E21:()=>AE(async()=>{const a=c2(4,4);a.fillStyle='#f00';a.fillRect(0,0,4,4);const b=await createImageBitmap(a.canvas);const d=c2(4,4);d.drawImage(b,0,0);return px(d,1,1)}),
E24:()=>['color(srgb 1 0 0)','oklch(0.6 0.2 30)','oklab(0.6 0.1 0.1)','lab(50 40 30)','lch(50 40 30)','color-mix(in srgb, red, blue)'].map(v=>{const a=c2(4,4);a.fillStyle='#010203';a.fillStyle=v;return a.fillStyle}),
E25:()=>{const a=c2();return ['normal normal 16px Arial','italic bold 16px/2 Arial','16px Arial'].map(f=>{a.font=f;return a.font+'='+a.measureText('Hello World').width.toFixed(2)})},
E26:()=>['multiply','screen','overlay','difference'].map(m=>{const a=c2(4,4);a.fillStyle='rgb(200,100,50)';a.fillRect(0,0,4,4);a.globalCompositeOperation=m;a.fillStyle='rgb(100,200,50)';a.fillRect(0,0,4,4);return px(a,1,1)}),
E27:()=>[typeof Object.getOwnPropertyDescriptor(SVGElement.prototype,'className')?.set,E(()=>T(trustedTypes.emptyHTML)),E(()=>T(trustedTypes.policyNames))],
E32:()=>E(()=>{const a=c2();const g=a.createRadialGradient(30,30,0,30,30,30);g.addColorStop(0,'#f00');g.addColorStop(1,'#00f');a.fillStyle=g;a.fillRect(0,0,60,60);return [px(a,30,30),px(a,45,30)]}),
E33:()=>AE(async()=>{const o=new OfflineAudioContext(1,4410,44100),s=o.createOscillator();s.frequency.value=440;s.connect(o.destination);s.start();const b=(await o.startRendering()).getChannelData(0);let m=0,err=0;for(let i=0;i<4410;i++){m=Math.max(m,Math.abs(b[i]));err=Math.max(err,Math.abs(b[i]-Math.sin(2*Math.PI*440*i/44100)))}return [m.toFixed(3),err<0.02]}),
E34:()=>['image','dir','search','plaintext','basefont'].map(t=>t+'='+document.createElement(t).constructor.name),
E35:()=>['onpointerdown','onwheel','onanimationend','ontransitionend','ongotpointercapture','onselectstart','onsecuritypolicyviolation'].map(n=>n+':'+[window,document,document.body].map(o=>T(o[n])).join('/')),
E36:()=>['onpopoverhide','onpopovershow','oncontentvisibilityautostatechanged','oncontentvisibilityautostatechange','defaultOpen','getInnerHTML','onbeforetoggle','getHTML'].map(n=>n+':'+[HTMLElement.prototype,Document.prototype,Element.prototype].map(p=>+(n in p)).join('')),
E37:()=>{const g=gl(),d=g.getExtension('WEBGL_debug_renderer_info');return [g.getSupportedExtensions().length,gl(2).getSupportedExtensions().length,d&&g.getParameter(d.UNMASKED_RENDERER_WEBGL),g.getParameter(3379)]},
E38:async()=>[document.featurePolicy?.features().length,['(prefers-color-scheme: light)','(pointer: fine)','(hover: hover)','(dynamic-range: standard)','(color-gamut: srgb)','(display-mode: browser)'].map(q=>+matchMedia(q).matches).join(''),['display:grid','selector(:has(a))','color:oklch(0 0 0)','anchor-name:--a','field-sizing:content','zoom:1'].map(s=>+CSS.supports(s.startsWith('selector')?s:`(${s})`)).join(''),(await Promise.all(['geolocation','notifications','camera','clipboard-read','push','midi','accelerometer'].map(n=>AE(async()=>(await navigator.permissions.query({name:n,userVisibleOnly:true})).state)))).join()],
E39:()=>[(a=>['textBaseline','textAlign','shadowBlur','shadowColor','fontKerning','letterSpacing','wordSpacing','filter','fontStretch','fontVariantCaps','textRendering','direction','lineDashOffset','imageSmoothingQuality'].map(k=>k+'='+a[k]).join(';'))(c2()),['audio/ogg','video/mp4','video/ogg; codecs="theora"','audio/wav'].map(t=>document.createElement('video').canPlayType(t)).join('|'),(a=>{a.href='c:/x';return a.href})(document.createElement('a'))],
E41:()=>[navigator.languages.join(),navigator.connection?.rtt,navigator.connection?.downlink,navigator.deviceMemory],
E42:async()=>[E(()=>T(new Path2D())),E(()=>T(new TextDecoder('replacement'))),E(()=>[typeof AudioBuffer.prototype.copyToChannel,typeof AudioBuffer.prototype.copyFromChannel].join()),await AE(async()=>T(await createImageBitmap(await (await fetch('/p.png')).blob()))),await AE(()=>Promise.race([navigator.mediaDevices.getUserMedia({}),sl(500)]))],
E43:()=>[...['scheduler','launchQueue','openDatabase','CanvasFilter','ContentVisibilityAutoStateChangeEvent','ContentVisibilityAutoStateChangedEvent','PaymentInstruments','originAgentCluster','offscreenBuffering'].map(n=>n+':'+T(window[n])),'prototype' in btoa,'prototype' in prompt,window.webkitMediaStream===window.MediaStream],
E45:()=>{const a=c2();const w=f=>{a.font='40px '+f;return a.measureText('mmmmmmmmmmlli').width};const m=w('monospace');return ['No Such Font 1','Segoe UI','Calibri','Zapfino'].map(f=>f+':'+(w(`"${f}",monospace`)!==m))},
E47:()=>AE(async()=>navigator.gpu?T(await navigator.gpu.requestAdapter()):'无 gpu'),
E48:()=>{const n=performance.getEntriesByType('navigation')[0];return [n.type,n.responseStart>0,n.responseEnd>0,n.domInteractive>0,n.domContentLoadedEventEnd>0,n.loadEventEnd>0,n.duration>0,n.nextHopProtocol,n.transferSize>0]},
E49:async()=>{const f=new FontFace('q','');const t=performance.now();const r=await AE(async()=>T(await Promise.race([f.load(),sl(1000)])));return [r,f.status]},
E52:()=>AE(async()=>(await navigator.keyboard.getLayoutMap()).size),
E53:()=>has(window,'CanvasPaintEvent','ElementGeometryUpdateEvent','ElementImage','WebTransportDatagramsWritable','WebTransportReceiveStream','WebTransportSendGroup','WebTransportSendStream','HTMLInstallElement','InstallResultEvent','TrustedHTMLParserOptions'),
E55:()=>[...['SharedArrayBuffer','crashReport','documentPictureInPicture','viewport','GPUBufferUsage','GPUColorWrite','GPUMapMode','GPUShaderStage','GPUTextureUsage','fence'].map(n=>n+':'+T(window[n])),'install' in navigator,['onpagereveal','onpageswap','onscrollend','onscrollsnapchange','onbeforematch','oncommand'].map(n=>n+':'+T(window[n])).join()],
E59:()=>{const f=el('iframe');const r=[history.length,f.contentWindow.history.length];f.remove();return r},
G1:()=>E(()=>T(c2().getTransform())),
G2:()=>{const d=el('div');d.innerHTML='<svg width=200 height=50><text x=5 y=20 font-size=16>Hello</text></svg>';const t=d.querySelector('text');const r=[E(()=>t.getComputedTextLength()>10),E(()=>t.getSubStringLength(0,2)>5),E(()=>t.getExtentOfChar(0).width>3),E(()=>t.getBBox().width>10)];d.remove();return r},
G3:()=>'huaibao' in window,
C9:()=>[E(()=>T(new AudioContext({sampleRate:1}))),E(()=>T(new OfflineAudioContext(1,1,1)))],
C10:()=>E(()=>T(new RTCPeerConnection({iceServers:'notarray'}))),
U6:()=>[E(()=>RegExp('a','ii')),E(()=>crypto.getRandomValues(new Float64Array(2)))],
E22:()=>{const d=el('div');const r=['ButtonFace','Highlight','Mark','AccentColor','Canvas','LinkText','GrayText','Field'].map(c=>{d.style.color='';d.style.color=c;return c+'='+getComputedStyle(d).color});d.remove();return r},
E23:()=>{const o=[];for(const s of ['',' srcdoc="x"']){const d=el('div');d.innerHTML=`<iframe${s}></iframe>`;const w=d.firstChild.contentWindow;o.push(E(()=>[w.origin===origin,typeof w.navigator,typeof w.CSS,typeof w.chrome,w.Intl.DateTimeFormat().resolvedOptions().timeZone===Intl.DateTimeFormat().resolvedOptions().timeZone,d.firstChild.contentWindow===w].join()));d.remove()}return o},
E28:()=>[document.all instanceof Object,typeof document.all,T(document.all)],
E29:()=>{const d=el('div');d.appendChild(document.createComment('--\x3C!--'));const e=el('div');e.innerHTML=d.innerHTML;const r=[d.innerHTML,e.innerText,e.innerHTML];d.remove();e.remove();return r},
E30:()=>{const a=c2();a.beginPath();a.rect(0,0,60,60);a.rect(20,20,20,20);a.fillStyle='#f00';a.fill('evenodd');return [px(a,30,30),px(a,5,5),a.isPointInPath(5,5),a.isPointInPath(30,30,'evenodd'),a.isPointInPath(100,100)]},
E40:()=>{const s=document.createElement('p').style;const o=[];for(const [k,v] of [['left','-4e37px'],['transition','all 0.3s ease 0s'],['fontFamily','X, Y'],['color','rgba(1,0.25,0.5,1)'],['background','url(a.png)'],['margin','0px auto']]){s[k]='';s[k]=v;o.push(k+'='+s[k])}return o},
G4:()=>['Highlight','HighlightRegistry'].map(n=>E(()=>Function.prototype.toString.call(window[n]).slice(0,60))),
G5:()=>[Object.getOwnPropertyNames(Window.prototype).length,['innerWidth','outerWidth','devicePixelRatio','screen','document','onclick'].map(n=>n+':'+(Object.hasOwn(window,n)?'实例':Object.hasOwn(Window.prototype,n)?'原型':'无')).join()],
G6:()=>[HTMLDocument.prototype===Document.prototype,HTMLDocument===Document,document.constructor.name],
G8:async()=>{const a=[];let t=performance.now();for(let i=0;i<30;i++){await sl(4);const n=performance.now();a.push(n-t);t=n}const b=[];t=performance.now();for(let i=0;i<30;i++){await new Promise(requestAnimationFrame);const n=performance.now();b.push(n-t);t=n}const m=x=>x.sort((p,q)=>p-q)[15].toFixed(1);return ['timer4中位',m(a),'rAF中位',m(b)]},
T1:()=>{const N=300000;const r=f=>{const t=performance.now();for(let i=0;i<N;i++)f();return (performance.now()-t)/N*1000};r(()=>performance.now());return ['performance.now µs',r(()=>performance.now()).toFixed(3),'Date.now µs',r(()=>Date.now()).toFixed(3)]},
T3:async()=>{const a=[];let t=performance.now();for(let i=0;i<40;i++){await sl(0);const n=performance.now();a.push(n-t);t=n}a.splice(0,8);a.sort((x,y)=>x-y);return ['最小',a[0].toFixed(1),'中位',a[16].toFixed(1),'最大',a[31].toFixed(1)]},
V1:()=>[screenX,screenY,typeof navigator.screenX],
V2:()=>Object.getOwnPropertyNames(window).length,
V3:()=>[T(window.cookieStore),T(window.styleMedia)],
V4:()=>[E(()=>new URL('http://a%7eb/').href),E(()=>new URL('http://a/%7e').href),E(()=>new URL('http://a%00b/').href)],
V5:()=>[T(window.trustedTypes),window.trustedTypes?.[Symbol.toStringTag]],
V6:()=>{const o=[];for(const k in navigator)if(/adAuction|InterestGroup|KAnon|AdRequest|AdComponents|ProtectedAudience|URNToURL|URNtoURL|canLoadAd/i.test(k))o.push(k);return o.join()},
R1:()=>{const a=c2(200,50);a.font='30px Arial';a.fillStyle='#000';a.fillText('Hello gS&',5,35);const s=new Set(),d=a.getImageData(0,0,200,50).data;for(let i=3;i<d.length;i+=4)s.add(d[i]);return ['alpha 灰阶数',s.size]},
R2:()=>{const g=gl();const sh=(t,s)=>{const x=g.createShader(t);g.shaderSource(x,s);g.compileShader(x);return x};const p=g.createProgram();g.attachShader(p,sh(g.VERTEX_SHADER,'attribute vec2 a;varying vec2 v;void main(){v=a;gl_Position=vec4(a,0,1);}'));g.attachShader(p,sh(g.FRAGMENT_SHADER,'precision mediump float;varying vec2 v;void main(){gl_FragColor=vec4(v*.5+.5,0.,1.);}'));g.linkProgram(p);g.useProgram(p);g.bindBuffer(g.ARRAY_BUFFER,g.createBuffer());g.bufferData(g.ARRAY_BUFFER,new Float32Array([-1,-1,3,-1,-1,3]),g.STATIC_DRAW);g.enableVertexAttribArray(0);g.vertexAttribPointer(0,2,g.FLOAT,false,0,0);g.clearColor(0,0,1,1);g.clear(g.COLOR_BUFFER_BIT);g.drawArrays(g.TRIANGLES,0,3);const b=new Uint8Array(4);g.readPixels(8,8,1,1,g.RGBA,g.UNSIGNED_BYTE,b);return [[...b].join(),g.getError()]},
};
const workerSrc=`onmessage=async()=>{const o={};const E=f=>{try{const v=f();return v===undefined?'undefined':v}catch(e){return e.name+': '+e.message}};
o.W1=typeof OfflineAudioContext;o.W2=typeof navigator.permissions;o.W3=typeof navigator.gpu;
o.W4=E(()=>{const g=new OffscreenCanvas(4,4).getContext('webgl');if(!g)return '无上下文';g.clearColor(1,0,0,1);g.clear(16384);const b=new Uint8Array(4);g.readPixels(0,0,1,1,6408,5121,b);return [...b].join()});
o.W5=E(()=>{const g=new OffscreenCanvas(4,4).getContext('webgl2');if(!g)return '无上下文';const s=g.getSupportedExtensions();return s.filter(n=>!g.getExtension(n)).join()||'列出的都能取到（'+s.length+'）'});
o.W6=E(()=>{const c=new OffscreenCanvas(9,9).getContext('2d');c.font='16px Arial';return c.measureText('😀').width.toFixed(1)});
try{const f=new FontFace('zz','local("No Such 9")');await f.load();o.W7='resolve '+f.status}catch(e){o.W7='reject '+e.name}
o.W7b=E(()=>self.fonts.check('16px "No Such 9"'));
try{o.W8=String(navigator.gpu&&await navigator.gpu.requestAdapter())}catch(e){o.W8=e.name}
const t=performance.now();let x=0;for(let i=0;i<2e7;i++)x=(x+i*i)%1e9;o.T2=performance.now()-t;postMessage(o)}`;
const loop=()=>{const t=performance.now();let x=0;for(let i=0;i<2e7;i++)x=(x+i*i)%1e9;return performance.now()-t};
(async()=>{const out={};const lim=(p,ms=4000)=>Promise.race([p,sl(ms).then(()=>'超时')]);
if(document.readyState!=='complete')await new Promise(r=>addEventListener('load',r));await sl(300);
for(const [k,f] of Object.entries(tests))out[k]=await lim(AE(async()=>f()));
loop();const main=loop();const w=new Worker(URL.createObjectURL(new Blob([workerSrc],{type:'text/javascript'})));
const wr=await lim(new Promise(r=>{w.onmessage=e=>r(e.data);w.onerror=e=>r({W:e.message});w.postMessage(0)}),8000);if(typeof wr==='object'){wr.T2=['主线程ms',main.toFixed(0),'Worker ms',wr.T2?.toFixed?.(0)];Object.assign(out,wr)}else out.W=wr;
// 跨域 iframe
Object.assign(out,await lim(new Promise(r=>{addEventListener('message',e=>{if(e.data?.x)r(e.data.x)});const f=document.createElement('iframe');f.src=location.href.replace('localhost','127.0.0.1').replace(/\/$/,'')+'/child';document.body.append(f)}),5000));
await fetch('/report',{method:'POST',body:JSON.stringify(out)})})();
