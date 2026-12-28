import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { createServer } from 'node:http';
import { readFile, writeFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

/** 验证隐私候选原生生命周期；无参数，返回断言及候选快照；断言失败抛Error，finally关闭PC和恢复探针替换；不访问真实网络候选源。 */
export async function probeRtcGathering() {
  const checks = [], peers = [], saved = { candidate: RTCIceCandidate, event: RTCPeerConnectionIceEvent, timer: setTimeout };
  const check = (value, name) => { if (!value) throw Error(name); checks.push(name); };
  const wait = () => new Promise(done => saved.timer.call(globalThis, done, 35));
  const make = (realm = globalThis) => { const peer = new realm.RTCPeerConnection({ iceServers: [] }); peer.createDataChannel(''); peers.push(peer); return peer; };
  try {
    const peer = make(), own = Object.getOwnPropertyNames(peer), seen = [], order = [];
    const old = () => { throw Error('replaced handler ran'); }, handler = function (event) {
      order.push('handler'); check(this === peer && event.target === peer && event.currentTarget === peer, 'handler receiver and targets');
      check(event instanceof Event && event instanceof saved.event && event.isTrusted, 'native trusted RTC event');
      check(event.type === 'icecandidate' && !event.bubbles && !event.cancelable && !event.composed, 'RTC event flags');
      if (event.candidate) {
        const c = event.candidate, fields = Object.fromEntries(['address','candidate','component','foundation','port','priority','protocol','relatedAddress','relatedPort','relayProtocol','sdpMLineIndex','sdpMid','tcpType','type','url','usernameFragment'].map(key => [key, c[key]]));
        check(c instanceof saved.candidate && Object.getPrototypeOf(c) === saved.candidate.prototype, 'native candidate prototype');
        check(/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}\.local$/.test(c.address), 'synthetic UUID local address');
        const parts = c.candidate.split(' ');
        check(parts[0] === 'candidate:' + c.foundation && parts[1] === '1' && parts[2] === c.protocol && Number(parts[3]) === c.priority && parts[4] === c.address && Number(parts[5]) === c.port && parts[7] === c.type, 'candidate fields derive from same string');
        check(c.component === 'rtp' && c.protocol === 'udp' && c.type === 'host' && c.sdpMid === '0' && c.sdpMLineIndex === 0, 'candidate transport and SDP fields');
        check([c.relatedAddress,c.relatedPort,c.relayProtocol,c.tcpType,c.url].every(value => value === null), 'unavailable candidate fields are null');
        check(c.candidate.endsWith('ufrag ' + c.usernameFragment + ' network-cost 999'), 'candidate username fragment matches');
        check(Object.keys(c).length === 0 && !Object.getOwnPropertyNames(c).some(key => key.startsWith('__moli')), 'candidate private state stays private');
        const json = saved.candidate.prototype.toJSON.call(c);
        check(json.candidate === c.candidate && json.sdpMid === c.sdpMid && json.sdpMLineIndex === c.sdpMLineIndex && json.usernameFragment === c.usernameFragment, 'factory candidate toJSON works');
        seen.push(fields);
      } else { check(event.candidate === null && peer.iceGatheringState === 'complete', 'terminal null after complete'); seen.push(null); }
    };
    peer.addEventListener('icecandidate', () => order.push('before'));
    peer.onicecandidate = old; peer.onicecandidate = handler;
    peer.addEventListener('icecandidate', () => order.push('after'));
    check(peer.onicecandidate === handler, 'handler replacement persists');
    const states = []; peer.onicegatheringstatechange = event => { check(event.isTrusted && event.target === peer, 'state event target trusted'); states.push(peer.iceGatheringState); };
    const descriptor = Object.getOwnPropertyDescriptor(RTCPeerConnection.prototype, 'onicecandidate');
    check(descriptor.enumerable && descriptor.configurable && !Object.hasOwn(descriptor.get, 'prototype') && !Object.hasOwn(descriptor.set, 'prototype'), 'native handler accessor descriptor');
    let illegal = 0; for (const fn of [() => descriptor.get.call({}), () => descriptor.set.call({}, handler), () => new descriptor.get()]) { try { fn(); } catch (e) { if (e instanceof TypeError) illegal++; } }
    check(illegal === 3, 'handler illegal receiver and constructor');
    const offer = await peer.createOffer();
    globalThis.RTCIceCandidate = function () { throw Error('public candidate constructor used'); };
    globalThis.RTCPeerConnectionIceEvent = function () { throw Error('public event constructor used'); };
    globalThis.setTimeout = function () { throw Error('public timer used'); };
    const pending = peer.setLocalDescription(offer);
    check(pending instanceof Promise && seen.length === 0 && peer.iceGatheringState === 'new', 'setLocalDescription queues native work');
    await pending; check(seen.length === 0, 'promise settles before candidate task');
    await wait();
    check(seen.length === 2 && seen[0] !== null && seen[1] === null, 'candidate then one terminal event');
    check(JSON.stringify(states) === '["gathering","complete"]', 'gathering state transitions');
    check(order.join() === 'before,handler,after,before,handler,after', 'handler replacement preserves listener order');
    await peer.setLocalDescription(offer); await wait(); check(seen.length === 2, 'same generation has no duplicate terminal');
    check(JSON.stringify(Object.getOwnPropertyNames(peer)) === JSON.stringify(own), 'PC internal fields not exposed');
    globalThis.RTCIceCandidate = saved.candidate; globalThis.RTCPeerConnectionIceEvent = saved.event; globalThis.setTimeout = saved.timer;
    const parsed = new saved.candidate({ candidate: 'candidate:abc 1 udp 7 example.local 1234 typ host', sdpMid: '0' });
    check(parsed.address === 'example.local' && parsed.port === 1234 && parsed.foundation === 'abc' && parsed.priority === 7, 'standard candidate parser unchanged');
    const invalid = new saved.candidate({ candidate: 'candidate:abc 1 udp 0 example.local 1234 typ host', sdpMid: '0' });
    check(invalid.address === null && invalid.port === null && invalid.foundation === null, 'invalid standard candidate has no partial derived fields');
    const scripted = new RTCPeerConnection(); peers.push(scripted); let scriptTrusted;
    scripted.onicecandidate = event => { scriptTrusted = event.isTrusted; };
    const authored = new saved.event('icecandidate', { candidate: parsed });
    check(authored.candidate === parsed && !authored.isTrusted, 'author RTC event remains untrusted');
    scripted.dispatchEvent(authored); check(scriptTrusted === false, 'standard dispatchEvent remains untrusted');
    peer.onicecandidate = null; check(peer.onicecandidate === null, 'null clears handler'); peer.onicecandidate = 1; check(peer.onicecandidate === null, 'primitive clears handler');
    for (const mode of ['before-task','in-gathering','in-candidate','in-complete']) {
      const pc = make(), events = [];
      pc.onicegatheringstatechange = () => { if (mode === 'in-' + pc.iceGatheringState) pc.close(); };
      pc.onicecandidate = event => { events.push(event.candidate === null ? 'end' : 'candidate'); if (mode === 'in-candidate') pc.close(); };
      await pc.setLocalDescription(await pc.createOffer()); if (mode === 'before-task') pc.close();
      await wait();
      check(events.join() === (mode === 'in-candidate' || mode === 'in-complete' ? 'candidate' : ''), 'close cancels pending events: ' + mode);
      let name; try { await pc.setLocalDescription(offer); } catch (e) { name = e.name; } check(name === 'InvalidStateError', 'closed setLocalDescription rejects: ' + mode);
    }
    const empty = new RTCPeerConnection(); peers.push(empty); let emptyEvents = 0; empty.onicecandidate = () => emptyEvents++;
    await empty.setLocalDescription(await empty.createOffer()); await wait(); check(emptyEvents === 0 && empty.iceGatheringState === 'new', 'no media has no gathering');
    const listenerOnly = make(), values = []; listenerOnly.addEventListener('icecandidate', e => values.push(e.candidate));
    await listenerOnly.setLocalDescription(await listenerOnly.createOffer()); await wait(); check(values.length === 2 && values[0] instanceof saved.candidate && values[1] === null, 'addEventListener only path');
    const frame = document.createElement('iframe'); document.body.append(frame);
    try {
      const child = frame.contentWindow, foreign = make(child), events = [];
      descriptor.set.call(foreign, event => events.push({ eventRealm: event instanceof child.RTCPeerConnectionIceEvent, candidateRealm: event.candidate === null || event.candidate instanceof child.RTCIceCandidate, target: event.target === foreign }));
      const borrowed = RTCPeerConnection.prototype;
      await borrowed.setLocalDescription.call(foreign, await borrowed.createOffer.call(foreign)); await wait();
      check(events.length === 2 && events.every(event => event.eventRealm && event.candidateRealm && event.target), 'borrowed cross-Realm methods keep PC event Realm');
    } finally { frame.remove(); }
    const retired = document.createElement('iframe'); document.body.append(retired);
    const childPeer = make(retired.contentWindow); let retiredEvents = 0;
    childPeer.onicecandidate = () => retiredEvents++;
    const childOffer = await childPeer.createOffer(), childPending = childPeer.setLocalDescription(childOffer); retired.remove();
    // 窗口销毁后操作不再有结果，Promise 保持未决。
    await Promise.race([childPending, wait()]); await wait(); check(retiredEvents === 0, 'retired iframe cancels queued candidates');
    return { checks, candidate: seen[0], stateSequence: states, listenerOrder: order };
  } finally { for (const peer of peers) peer.close(); globalThis.RTCIceCandidate = saved.candidate; globalThis.RTCPeerConnectionIceEvent = saved.event; globalThis.setTimeout = saved.timer; }
}

/** 在真实DLL中运行候选回归；output为证据路径，返回空；断言/加载错误透传且finally清理自有资源，不运行或连接本机Chrome。 */
async function run(output) {
  const server = createServer((request, response) => { response.setHeader('Content-Type', 'text/html'); response.end('<!doctype html><body>RTC privacy</body>'); });
  await new Promise(done => server.listen(0, '127.0.0.1', done));
  const libraryPath = resolve('target/quick-dev/huaibao.dll'), result = { at: new Date().toISOString(), role: 'Moli SUT; synthetic privacy candidates; no network candidate source', libraryPath, librarySha256: createHash('sha256').update(await readFile(libraryPath)).digest('hex'), probe: probeRtcGathering.toString() };
  let browser;
  try {
    browser = await createRequire(import.meta.url)(resolve('bindings/node/index.js')).createBrowser({ libraryPath });
    const page = await browser.newPage(); await page.goto(`http://127.0.0.1:${server.address().port}`);
    result.value = await page.evaluate(`(${probeRtcGathering.toString()})()`); assert.ok(result.value.checks.length >= 35); result.pass = true;
    console.log(JSON.stringify({ pass: true, checks: result.value.checks.length, states: result.value.stateSequence }));
  } catch (error) { result.error = error.stack; throw error; }
  finally { await browser?.close(); server.closeAllConnections(); server.close(); await writeFile(output, JSON.stringify(result, null, 2)); }
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) run(process.argv[2] ?? 'doc/evidence/WEBRTC_GATHERING_SUT_20261019.json').catch(error => { console.error(error.stack); process.exitCode = 1; });
