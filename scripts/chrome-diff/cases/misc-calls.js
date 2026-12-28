// 零散接口的调用结果：静态方法、参数检查、报错原文。
self.TESTS = (() => {
  // 每项只调用一次；同步抛出与返回 Promise 分开标明。
  const show = v => typeof v === 'object' && v ? Object.prototype.toString.call(v) : String(v), text = e => `${e?.name}: ${e?.message}`;
  const call = async f => { let v; try { v = f(); } catch (e) { return '抛出 ' + text(e); } if (!(v instanceof Promise)) return show(v); try { return 'Promise ' + show(await v); } catch (e) { return 'Promise 拒绝 ' + text(e); } };
  const t = [], a = (n, f) => t.push([n, () => call(f)]);
  if (self.SubtleCrypto?.supports) for (const [op, alg, x] of [['digest', 'SHA-256'], ['digest', 'MD5'], ['digest', 'SHA3-256'], ['digest', 'TurboSHAKE128'], ['encrypt', 'AES-GCM'], ['encrypt', { name: 'AES-GCM', iv: new Uint8Array(12) }], ['encrypt', { name: 'AES-CBC', iv: new Uint8Array(16) }], ['encrypt', { name: 'AES-CBC', iv: new Uint8Array(3) }], ['sign', 'HMAC'], ['sign', 'Ed25519'], ['sign', { name: 'ECDSA', hash: 'SHA-256' }], ['sign', 'ECDSA'], ['generateKey', { name: 'AES-GCM', length: 256 }], ['generateKey', { name: 'AES-GCM', length: 1 }], ['generateKey', 'X25519'], ['generateKey', 'Ed25519'], ['generateKey', { name: 'ECDSA', namedCurve: 'P-256' }], ['generateKey', { name: 'HMAC', hash: 'SHA-1' }], ['importKey', 'HKDF'], ['importKey', 'PBKDF2'], ['importKey', 'Ed25519'], ['importKey', 'ML-DSA-44'], ['deriveBits', 'HKDF', 8], ['exportKey', 'AES-GCM'], ['exportKey', 'HKDF'], ['wrapKey', 'AES-KW'], ['unwrapKey', 'AES-KW'], ['encapsulateBits', 'ML-KEM-768'], ['getPublicKey', 'Ed25519'], ['nope', 'SHA-1'], ['digest', {}], ['verify', 'HMAC'], ['decrypt', 'RSA-OAEP'], ['digest', 5]])
    a(`supports ${op} ${JSON.stringify(alg)}`, () => SubtleCrypto.supports(op, alg, x));
  if (self.SubtleCrypto?.supports) { a('supports 0', () => SubtleCrypto.supports()); a('supports 1', () => SubtleCrypto.supports('digest')); }
  if (self.RTCPeerConnection) {
    for (const m of ['startDiagnosticLogging', 'stopDiagnosticLogging', 'cancelDiagnosticLogging']) { a(m, () => RTCPeerConnection[m]()); a(m + ' {}', () => RTCPeerConnection[m]({})); }
    a('cert 0', () => RTCPeerConnection.generateCertificate()); a('cert bad', () => RTCPeerConnection.generateCertificate('x')); a('cert {}', () => RTCPeerConnection.generateCertificate({})); a('cert ec', () => RTCPeerConnection.generateCertificate({ name: 'ECDSA', namedCurve: 'P-256' }));
    a('cert ec fields', async () => { const c = await RTCPeerConnection.generateCertificate({ name: 'ECDSA', namedCurve: 'P-256' }); return [typeof c.expires, c.expires - Date.now() > 2.5e9, c.getFingerprints().length, c.getFingerprints()[0].algorithm, c.getFingerprints()[0].value.length].join(); });
    a('cert rsa', () => RTCPeerConnection.generateCertificate({ name: 'RSASSA-PKCS1-v1_5', modulusLength: 2048, publicExponent: new Uint8Array([1, 0, 1]), hash: 'SHA-256' })); a('cert sha', () => RTCPeerConnection.generateCertificate('SHA-256'));
  }
  if (self.XMLHttpRequest) { a('xhr token', () => new XMLHttpRequest().setPrivateToken()); a('xhr token1', () => new XMLHttpRequest().setPrivateToken(1)); a('xhr token{}', () => new XMLHttpRequest().setPrivateToken({})); a('xhr token ok', () => new XMLHttpRequest().setPrivateToken({ version: 1, operation: 'token-request' })); a('xhr attr', () => new XMLHttpRequest().setAttributionReporting()); a('xhr attr {}', () => new XMLHttpRequest().setAttributionReporting({})); a('xhr attr ok', () => new XMLHttpRequest().setAttributionReporting({ eventSourceEligible: true, triggerEligible: false })); }
  if (self.navigator?.locks) { a('locks 0', () => navigator.locks.request()); a('locks 1', () => navigator.locks.request('a')); a('locks 2', () => navigator.locks.request('a', {})); a('locks fn', () => navigator.locks.request('a', () => 5)); a('locks brand', () => LockManager.prototype.request.call({}, 'a', () => 1)); }
  if (self.document) {
    for (const m of ['setCameraActive', 'setMicrophoneActive', 'setScreenshareActive', 'setPositionState', 'setActionHandler']) { a(m + ' 0', () => navigator.mediaSession[m]()); a(m + ' brand', () => MediaSession.prototype[m].call({}, true)); a(m + ' true', () => navigator.mediaSession[m](true)); }
    for (const k of ['HTMLDocument', 'XMLDocument', 'Document']) { a('new ' + k, () => new self[k]()); a('call ' + k, () => self[k]()); }
    for (const o of [undefined, {}, { subject: document.body }, { subject: 1 }, { subject: null }, { axis: 'x' }, { axis: 'zz' }, { subject: document.body, axis: 'x', inset: 'auto' }, { inset: '5px' }, 5]) a('ViewTimeline ' + JSON.stringify(o), () => new ViewTimeline(o));
    for (const o of [undefined, {}, { source: null }, { source: 1 }, { axis: 'zz' }, 5]) a('ScrollTimeline ' + JSON.stringify(o), () => new ScrollTimeline(o));
    const d = new DOMParser().parseFromString('<p>', 'text/html');
    a('loc 读', () => d.location); a('loc 写', () => { d.location = '/x'; }); a('loc 反射', () => Reflect.set(d, 'location', '/x')); a('defaultView', () => d.defaultView);
    a('midi map', () => MIDIInputMap.prototype[Symbol.iterator] === MIDIInputMap.prototype.entries);
  }
  if (self.MediaSource) a('MediaSource.handle', () => { const m = new MediaSource(); return [m.readyState, m.sourceBuffers, m.activeSourceBuffers, m.duration, m.onsourceopen, m.handle].join(); });
  if (self.MediaSource) { a('ms', () => MediaSource.canConstructInDedicatedWorker); for (const [n, f] of [['add', m => m.addSourceBuffer('video/mp4; codecs="avc1.42E01E"')], ['add 0', m => m.addSourceBuffer()], ['eos', m => m.endOfStream()], ['eos bad', m => m.endOfStream('x')], ['rm', m => m.removeSourceBuffer()], ['rm1', m => m.removeSourceBuffer({})], ['dur', m => { m.duration = 5; }], ['dur neg', m => { m.duration = -5; }], ['live', m => m.setLiveSeekableRange(0, 1)], ['live 0', m => m.setLiveSeekableRange()], ['clear', m => m.clearLiveSeekableRange()]]) a('ms ' + n, () => f(new MediaSource())); }
  return t;
})();
