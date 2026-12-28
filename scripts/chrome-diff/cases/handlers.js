// 每种事件目标的每个 on* 属性：先后加监听器 a、设处理函数 h、加监听器 b，再派发同名事件，记录触发顺序；
// 另外记录处理函数被页面覆盖成访问器后，派发时是否会去读它（Chrome 不读）。
self.TESTS = (() => {
  const T = [], dom = typeof document !== 'undefined';
  const M = {
    XMLHttpRequest: () => new XMLHttpRequest, 上传: () => new XMLHttpRequest().upload, FileReader: () => new FileReader, AbortSignal: () => new AbortController().signal,
    MessagePort: () => new MessageChannel().port1, BroadcastChannel: () => new BroadcastChannel('h'), Worker: () => new Worker('data:text/javascript,'), EventSource: () => { const e = new EventSource('/none'); e.close(); return e; },
    WebSocket: () => new WebSocket('ws://127.0.0.1:1/'), performance: () => performance, permissions: async () => await navigator.permissions.query({ name: 'geolocation' }), 全局: () => self,
    indexedDB请求: () => indexedDB.open('h1'), 数据库: () => new Promise(r => { const q = indexedDB.open('h2', 1); q.onupgradeneeded = () => q.result.createObjectStore('s'); q.onsuccess = () => r(q.result); }),
    事务: () => new Promise(r => { const q = indexedDB.open('h3', 1); q.onupgradeneeded = () => q.result.createObjectStore('s'); q.onsuccess = () => r(q.result.transaction('s')); }),
    字体: () => dom ? document.fonts : fonts, OffscreenCanvas: () => new OffscreenCanvas(1, 1), connection: () => navigator.connection, storage: () => navigator.storageBuckets,
    SharedWorker: () => new SharedWorker('data:text/javascript,'), usb: () => navigator.usb, serial: () => navigator.serial, hid: () => navigator.hid,
  };
  if (dom) Object.assign(M, {
    document: () => document, 元素: () => document.createElement('div'), body: () => document.body, video: () => document.createElement('video'), svg: () => document.createElementNS('http://www.w3.org/2000/svg', 'g'), 影子根: () => document.createElement('div').attachShadow({ mode: 'open' }),
    AudioContext: () => new AudioContext, OfflineAudioContext: () => new OfflineAudioContext(1, 1, 44100), 声源: () => new OfflineAudioContext(1, 1, 44100).createBufferSource(), RTC: () => new RTCPeerConnection, 数据通道: () => new RTCPeerConnection().createDataChannel('a'),
    MediaSource: () => new MediaSource, 源缓冲列表: () => new MediaSource().sourceBuffers, MediaStream: () => new MediaStream, 录音: () => new MediaRecorder(new OfflineAudioContext(1, 1, 44100).createBufferSource().context ? new MediaStream : 0), 轨道列表: () => document.createElement('video').textTracks, 音轨: () => document.createElement('video').addTextTrack('captions'), 字幕: () => new VTTCue(0, 1, 'a'),
    remote: () => document.createElement('video').remote, 动画: () => new Animation, 媒体查询: () => matchMedia('all'), visualViewport: () => visualViewport, orientation: () => screen.orientation, screen: () => screen, navigation: () => navigation, 历史条目: () => navigation.currentEntry,
    语音: () => new SpeechSynthesisUtterance('a'), speechSynthesis: () => speechSynthesis, 识别: () => new webkitSpeechRecognition, Notification: () => new Notification('a'), serviceWorker: () => navigator.serviceWorker, mediaDevices: () => navigator.mediaDevices, mediaSession: () => navigator.virtualKeyboard,
    clipboard: () => navigator.clipboard, wakeLock: async () => await navigator.wakeLock.request('screen'), 支付: () => new PaymentRequest([{ supportedMethods: 'https://a.test/' }], { total: { label: 'a', amount: { currency: 'USD', value: '1' } } }), Presentation: () => navigator.presentation, 画中画: () => documentPictureInPicture, 关闭监视: () => new CloseWatcher, idle: () => new IdleDetector, ink: () => navigator.devicePosture, 编辑上下文: () => new EditContext, midi: async () => await navigator.requestMIDIAccess(), 加速度: () => new Accelerometer, xr: () => navigator.xr, eyeDropper: () => navigator.windowControlsOverlay, launchQueue: () => navigator.bluetooth, preference: () => navigator.preferences, keyboard: () => navigator.keyboard, managed: () => navigator.managed, gpu: () => window.trustedTypes, iframe窗口: () => { const f = document.createElement('iframe'); document.body.append(f); return f.contentWindow; }, 移除的窗口: () => { const f = document.createElement('iframe'); document.body.append(f); const w = f.contentWindow; f.remove(); return w; },
  });
  const skip = /^on(beforeunload|unload|pagehide|visibilitychange)$/;
  for (const [n, make] of Object.entries(M)) {
    T.push([n, async () => {
      let o; try { o = await Promise.race([make(), new Promise(r => setTimeout(r, 900))]); } catch (e) { return '建不出 ' + (e && e.name); } if (!o) return '没有';
      const names = new Set; for (let p = o; p && p !== Object.prototype; p = Object.getPrototypeOf(p)) for (const k of Object.getOwnPropertyNames(p)) if (/^on[a-z]/.test(k) && !skip.test(k)) names.add(k);
      const out = {};
      for (const k of [...names].sort()) {
        const t = k.slice(2), l = [];
        try {
          if (o[k] !== null) { out[k] = '初值 ' + typeof o[k]; continue; }
          const a = () => l.push('a'), b = () => l.push('b'), h = function (e) { l.push('h' + (this === o ? '' : '*') + arguments.length); return false; };
          o.addEventListener(t, a); o[k] = h; o.addEventListener(t, b); const e = new Event(t, { cancelable: true }); const r = o.dispatchEvent(e); l.push(r); if (o[k] !== h) l.push('读回不同');
          o[k] = 1; l.push(o[k] === null ? 'n' : typeof o[k]); o[k] = { handleEvent() { l.push('X'); } }; l.push(o[k] === null ? 'n' : typeof o[k]); o.dispatchEvent(new Event(t)); o[k] = null;
          let reads = 0; Object.defineProperty(o, k, { configurable: true, get() { reads++; return h; }, set() { } }); l.length > 30 || o.dispatchEvent(new Event(t)); delete o[k]; if (reads) l.push('读了' + reads);
          o.removeEventListener(t, a); o.removeEventListener(t, b);
        } catch (e) { l.push(e.name); }
        out[k] = l.join('');
      }
      const g = {}; for (const k in out) (g[out[k]] ??= []).push(k); return JSON.stringify(g);
    }]);
  }
  return T;
})();
