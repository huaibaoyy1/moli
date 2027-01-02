/**
 * 页面 WebSocket 黑盒回归：真实 SDK 连接本机服务器，服务端直接写原始帧。
 * 用法：node websocket-regression.cjs <SDK目录> [<CA> <证书> <私钥>]；给出证书（须含 localhost）时才跑 wss 与证书校验。
 * 每项独立计时，失败不中断后续项；任一失败则退出码为 1。
 */
const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const fs = require('node:fs');
const net = require('node:net');
const tls = require('node:tls');
const http = require('node:http');
const path = require('node:path');

const [sdk, ca, cert, key] = process.argv.slice(2);
// 信任测试 CA；必须在加载 SDK 之前设置。UNTRUSTED=1 用于验证不受信任的证书会被拒绝。
if (ca && !process.env.UNTRUSTED) process.env.SSL_CERT_FILE = path.resolve(ca);
const { createBrowser } = require(path.resolve(sdk));

const sockets = new Set();
/** 监听随机端口并记录全部连接，便于结束时清理。 */
const listen = async server => { server.on('connection', s => { sockets.add(s); s.on('error', () => {}).on('close', () => sockets.delete(s)); }); await new Promise(done => server.listen(0, '127.0.0.1', done)); return server.address().port; };
/** 组一个服务器帧；选项用于故意写错。 */
function frame(opcode, data = '', { fin = true, rsv = 0, mask = false, claim } = {}) {
  const body = Buffer.from(data), size = claim ?? body.length;
  const head = size < 126 ? Buffer.from([0, size]) : size < 65536 ? Buffer.from([0, 126, size >> 8, size & 255]) : Buffer.concat([Buffer.from([0, 127]), (b => (b.writeBigUInt64BE(BigInt(size)), b))(Buffer.alloc(8))]);
  head[0] = (fin ? 128 : 0) | rsv << 4 | opcode; if (mask) head[1] |= 128;
  return Buffer.concat([head, mask ? Buffer.alloc(4) : Buffer.alloc(0), body]);
}
/** 增量解析客户端帧；要求带掩码，否则算客户端违规。 */
function parser(onFrame) {
  let pending = [], total = 0;
  return chunk => {
    pending.push(chunk); total += chunk.length;
    for (;;) {
      if (total < 2) return;
      if (pending[0].length < 14 && pending.length > 1) pending = [Buffer.concat(pending)];
      const b = pending[0]; let size = b[1] & 127, at = 2;
      if (size === 126) { if (b.length < 4) return; size = b.readUInt16BE(2); at = 4; } else if (size === 127) { if (b.length < 10) return; size = Number(b.readBigUInt64BE(2)); at = 10; }
      if (total < at + 4 + size) return;
      const all = pending.length > 1 ? Buffer.concat(pending) : b, mask = all.subarray(at, at + 4), body = Buffer.from(all.subarray(at + 4, at + 4 + size));
      for (let i = 0; i < size; i++) body[i] ^= mask[i & 3];
      pending = [all.subarray(at + 4 + size)]; total = pending[0].length;
      onFrame({ opcode: all[0] & 15, fin: !!(all[0] & 128), masked: !!(all[1] & 128), body });
    }
  };
}
const routes = {}, seen = {};
/** 处理一条连接的握手，再交给对应路由。 */
function accept(socket) {
  let head = Buffer.alloc(0);
  const onData = chunk => {
    head = Buffer.concat([head, chunk]); const end = head.indexOf('\r\n\r\n'); if (end < 0) return;
    socket.off('data', onData); const lines = head.subarray(0, end).toString('latin1').split('\r\n'), rest = head.subarray(end + 4);
    const headers = Object.fromEntries(lines.slice(1).map(l => [l.slice(0, l.indexOf(':')).toLowerCase(), l.slice(l.indexOf(':') + 2)])), name = lines[0].split(' ')[1].slice(1).split('?')[0];
    const key = crypto.createHash('sha1').update(headers['sec-websocket-key'] + '258EAFA5-E914-47DA-95CA-C5AB0DC85B11').digest('base64');
    const upgrade = (extra = '', accept = key) => socket.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${accept}\r\n${extra}\r\n`);
    const feed = onFrame => { const p = parser(onFrame); socket.on('data', p); if (rest.length) p(rest); };
    routes[name]({ socket, headers, upgrade, feed });
  };
  socket.on('error', () => {}).on('data', onData);
}
/** 收到 Close 原样回复并结束。 */
const closeBack = (socket, f) => { socket.write(frame(8, f.body)); socket.end(); };

routes.echo = ({ socket, headers, upgrade, feed }) => { upgrade(headers['sec-websocket-protocol'] ? `Sec-WebSocket-Protocol: ${headers['sec-websocket-protocol'].split(',').at(-1).trim()}\r\n` : ''); let parts = [], first; feed(f => { assert(f.masked); if (f.opcode === 8) { seen.close = f.body; return closeBack(socket, f); } if (f.opcode) first = f.opcode; parts.push(f.body); if (f.fin) { socket.write(frame(first, Buffer.concat(parts))); parts = []; } }); };
// 分片消息中间插入 Ping，并按极小块写出。
routes.fragments = ({ socket, upgrade, feed }) => { upgrade(); socket.setNoDelay(true); const bytes = Buffer.concat([frame(1, '你', { fin: false }), frame(9, 'ping!'), frame(0, '', { fin: false }), frame(0, '好')]); let i = 0; const tick = () => { if (i < bytes.length) { socket.write(bytes.subarray(i, ++i)); setTimeout(tick, 2); } }; tick(); feed(f => { if (f.opcode === 10) seen.pong = f.body.toString(); if (f.opcode === 8) closeBack(socket, f); }); };
// 与握手响应同一个包里就带上数据帧。
routes.eager = ({ socket, upgrade, feed }) => { socket.cork(); upgrade(); socket.write(frame(1, 'eager')); socket.uncork(); feed(f => { if (f.opcode === 8) closeBack(socket, f); }); };
routes.serverclose = ({ socket, upgrade, feed }) => { upgrade(); socket.write(Buffer.concat([frame(1, 'bye'), frame(8, Buffer.concat([Buffer.from([4001 >> 8, 4001 & 255]), Buffer.from('再见')]))])); feed(f => { if (f.opcode === 8) { seen.reply = f.body.readUInt16BE(0); socket.end(); } }); };
routes.flood = ({ socket, upgrade, feed }) => { upgrade(); const all = []; for (let i = 0; i < 20000; i++) all.push(frame(1, String(i))); socket.write(Buffer.concat(all)); feed(f => { if (f.opcode === 8) closeBack(socket, f); }); };
// 先暂停读取一秒，逼出客户端背压，再统计收到的字节。
routes.slow = ({ socket, upgrade, feed }) => { upgrade(); seen.slow = { bytes: 0, count: 0, ordered: true }; socket.pause(); setTimeout(() => socket.resume(), 1000); feed(f => { if (f.opcode === 8) return closeBack(socket, f); if (f.opcode) { seen.slow.ordered &&= f.body[0] === (seen.slow.count & 255); seen.slow.count++; } seen.slow.bytes += f.body.length; }); };
// 收到第一帧就发 Ping，记录 Pong 到达前又收了多少数据。已写进系统 TCP 缓冲的数据必然排在 Pong 前面（默认最多约 10 MB）。
routes.pingbusy = ({ socket, upgrade, feed }) => { upgrade(); const r = seen.busy = { before: 0 }; let first = true; feed(f => { if (f.opcode === 8) return closeBack(socket, f); if (f.opcode === 10) return r.pong = r.before; r.before += f.body.length; if (first) { first = false; socket.write(frame(9, 'hi')); } }); };
routes.drop = ({ socket, upgrade }) => { upgrade(); socket.write(frame(1, 'x')); setTimeout(() => socket.destroy(), 50); };
routes.hold = ({ socket, upgrade, feed }) => { upgrade(); seen.held = (seen.held ?? 0) + 1; socket.on('close', () => seen.held--); feed(() => {}); };
routes.silent = ({ socket }) => { socket.write(''); };
for (const [name, bytes] of Object.entries({ masked: frame(1, 'a', { mask: true }), rsv: frame(1, 'a', { rsv: 4 }), opcode: frame(3, 'a'), orphan: frame(0, 'a'), interleaved: Buffer.concat([frame(1, 'a', { fin: false }), frame(1, 'b')]), longping: frame(9, Buffer.alloc(126)), fragping: frame(9, 'a', { fin: false }), utf8: frame(1, Buffer.from([0xff, 0xfe])), badclose: frame(8, Buffer.from([3])), closecode: frame(8, Buffer.from([1005 >> 8, 1005 & 255])), huge: frame(2, 'a', { claim: 17 * 1024 * 1024 }), overflow: Buffer.concat([Buffer.from([0x82, 127, 255, 255, 255, 255, 255, 255, 255, 255]), Buffer.from('a')]) })) routes[`bad-${name}`] = ({ socket, upgrade }) => { upgrade(); socket.write(bytes); };
routes['hs-200'] = ({ socket }) => socket.end('HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok');
routes['hs-redirect'] = ({ socket }) => socket.end('HTTP/1.1 302 Found\r\nLocation: /echo\r\nContent-Length: 0\r\n\r\n');
routes['hs-accept'] = ({ upgrade }) => upgrade('', 'AAAAAAAAAAAAAAAAAAAAAAAAAAA=');
routes['hs-protocol'] = ({ upgrade }) => upgrade('Sec-WebSocket-Protocol: unexpected\r\n');
routes['hs-extension'] = ({ upgrade }) => upgrade('Sec-WebSocket-Extensions: permessage-deflate\r\n');
routes['hs-garbage'] = ({ socket }) => socket.end(crypto.randomBytes(300));
routes['hs-empty'] = ({ socket }) => socket.end();
routes['hs-bigheader'] = ({ upgrade }) => upgrade(`X-Big: ${'a'.repeat(2 << 20)}\r\n`);

/** 带账号密码的 HTTP 代理与 SOCKS5 代理；记录到达的目标。 */
function httpProxy(hits) { return net.createServer(c => { let d = ''; const on = chunk => { d += chunk.toString('latin1'); const end = d.indexOf('\r\n\r\n'); if (end < 0) return; c.off('data', on); const auth = /proxy-authorization: basic (.*)/i.exec(d)?.[1], [method, target] = d.split(' ');
  if (!auth || Buffer.from(auth, 'base64').toString() !== 'us er:p@ss') return c.end('HTTP/1.1 407 Proxy Authentication Required\r\nProxy-Authenticate: Basic realm="x"\r\nContent-Length: 0\r\n\r\n');
  if (method !== 'CONNECT') { hits.push('非隧道 ' + target); return c.end('HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\n\r\n'); }
  hits.push(target); const [host, port] = [target.slice(0, target.lastIndexOf(':')), +target.slice(target.lastIndexOf(':') + 1)], up = net.connect(port, host === 'localhost' ? '127.0.0.1' : host, () => { c.write('HTTP/1.1 200 OK\r\n\r\n'); c.pipe(up).pipe(c); }); up.on('error', () => c.destroy()); c.on('close', () => up.destroy()); }; c.on('data', on); }); }
function socksProxy(hits) { return net.createServer(c => c.once('data', () => { c.write(Buffer.from([5, 0])); c.once('data', d => { const named = d[3] === 3, host = named ? d.subarray(5, 5 + d[4]).toString() : [...d.subarray(4, 8)].join('.'), port = d.readUInt16BE(named ? 5 + d[4] : 8); hits.push(`${host}:${port}`); const up = net.connect(port, '127.0.0.1', () => { c.write(Buffer.from([5, 0, 0, 1, 0, 0, 0, 0, 0, 0])); c.pipe(up).pipe(c); }); up.on('error', () => c.destroy()); c.on('close', () => up.destroy()); }); })); }

/** 页面内：打开连接，可发送一组数据，收到指定条数后关闭；返回事件顺序与结果。 */
const session = `(url, { protocols, send = [], expect = 0, code, reason, timeout = 20000 } = {}) => new Promise(resolve => { const r = { events: [], messages: [] }; const ws = protocols ? new WebSocket(url, protocols) : new WebSocket(url); ws.binaryType = 'arraybuffer'; const finish = () => resolve(r); setTimeout(() => { r.timeout = true; finish(); }, timeout);
  ws.onopen = () => { r.events.push('open'); r.protocol = ws.protocol; r.extensions = ws.extensions; for (const s of send) ws.send(typeof s === 'number' ? new Uint8Array(s).map((_, i) => i * 7) : s); r.buffered = ws.bufferedAmount; if (!expect && !${'send.length'} && code) ws.close(code, reason); };
  ws.onmessage = e => { if (typeof e.data === 'string') r.messages.push(e.data); else { const v = new Uint8Array(e.data); r.messages.push([v.length, v.every((b, i) => b === (i * 7 & 255))]); } if (r.messages.length === expect) { r.left = ws.bufferedAmount; code ? ws.close(code, reason) : ws.close(); } };
  ws.onerror = () => r.events.push('error'); ws.onclose = e => { r.events.push('close'); r.code = e.code; r.reason = e.reason; r.clean = e.wasClean; r.state = ws.readyState; finish(); }; })`;

async function main() {
  const wsPort = await listen(net.createServer(accept)), web = http.createServer((q, s) => { s.setHeader('content-type', 'text/html'); s.end('<title>ws</title>'); }), webPort = await listen(web);
  const secure = cert && tls.createServer({ cert: fs.readFileSync(cert), key: fs.readFileSync(key) }, accept); const wssPort = secure && await listen(secure);
  const browser = await createBrowser(), origin = `http://127.0.0.1:${webPort}`;
  const open = async options => { const page = await browser.newPage(options); await page.goto(`${origin}/`); return page; };
  const page = await open(), base = `ws://127.0.0.1:${wsPort}`;
  const run = (route, options = {}, target = page, root = base) => target.evaluate(`(${session})(${JSON.stringify(`${root}/${route}`)}, ${JSON.stringify(options)})`);
  const failed = r => { assert.deepEqual(r.events.at(-2), 'error'); assert.equal(r.events.at(-1), 'close'); assert.equal(r.code, 1006); assert.equal(r.clean, false); };
  const cases = {
    async '各种长度往返'() { const sizes = [0, 1, 125, 126, 127, 65535, 65536, 65537, 131073, 3000000]; const r = await run('echo', { send: ['', '汉字😀', ...sizes], expect: sizes.length + 2, code: 3000, reason: '完成' }); assert.deepEqual(r.messages, ['', '汉字😀', ...sizes.map(n => [n, true])]); assert.deepEqual([r.code, r.reason, r.clean, r.left, r.events], [3000, '完成', true, 0, ['open', 'close']]); assert.equal(seen.close.subarray(2).toString(), '完成'); },
    async '分片与中途 Ping'() { const r = await run('fragments', { expect: 1 }); assert.deepEqual(r.messages, ['你好']); assert.equal(seen.pong, 'ping!'); assert.equal(r.clean, true); },
    async '握手同包数据'() { assert.deepEqual((await run('eager', { expect: 1 })).messages, ['eager']); },
    async '服务器先关闭'() { const r = await run('serverclose'); assert.deepEqual([r.messages, r.code, r.reason, r.clean, r.events], [['bye'], 4001, '再见', true, ['open', 'close']]); assert.equal(seen.reply, 4001); },
    async '两万条消息不丢不乱'() { const r = await run('flood', { expect: 20000 }); assert.equal(r.messages.length, 20000); assert(r.messages.every((m, i) => m === String(i))); },
    async '服务器读得慢'() { const r = await page.evaluate(`new Promise(done => { const ws = new WebSocket('${base}/slow'); ws.onopen = async () => { for (let i = 0; i < 40; i++) ws.send(new Uint8Array(1 << 20).fill(i)); const peak = ws.bufferedAmount; while (ws.bufferedAmount) await new Promise(f => setTimeout(f, 20)); ws.onclose = e => done([peak, e.code, e.wasClean]); ws.close(1000); }; ws.onerror = () => done('error'); })`); assert.deepEqual(r, [40 << 20, 1000, true]); assert.deepEqual(seen.slow, { bytes: 40 << 20, count: 40, ordered: true }); },
    async '连续发送时仍及时回 Pong'() { const r = await page.evaluate(`new Promise(done => { const ws = new WebSocket('${base}/pingbusy'); ws.onopen = async () => { for (let i = 0; i < 48; i++) ws.send(new Uint8Array(1 << 20)); while (ws.bufferedAmount) await new Promise(f => setTimeout(f, 10)); ws.onclose = e => done(e.wasClean); ws.close(); }; })`); assert.equal(r, true); if (process.env.VERBOSE) console.log(seen.busy); assert(seen.busy.pong < 16 << 20, JSON.stringify(seen.busy)); },
    async '子协议'() { const r = await run('echo', { protocols: ['a', 'b'], send: ['x'], expect: 1 }); assert.equal(r.protocol, 'b'); assert.equal(r.extensions, ''); },
    async '对端突然断开'() { const r = await run('drop'); assert.deepEqual(r.messages, ['x']); failed(r); },
    async '畸形帧'() { const names = Object.keys(routes).filter(n => n.startsWith('bad-')); const all = await Promise.all(names.map(n => run(n))); all.forEach((r, i) => { try { assert.equal(r.events[0], 'open'); assert.deepEqual(r.messages, []); failed(r); } catch (e) { e.message = `${names[i]} ${JSON.stringify(r)}`; throw e; } }); },
    async '握手被拒'() { const names = Object.keys(routes).filter(n => n.startsWith('hs-')); const all = await Promise.all(names.map(n => run(n))); all.forEach((r, i) => { try { assert.deepEqual(r.events, ['error', 'close']); failed(r); } catch (e) { e.message = `${names[i]} ${JSON.stringify(r)}`; throw e; } }); },
    async '端口无人监听'() { assert.deepEqual((await run('x', {}, page, 'ws://127.0.0.1:1')).events, ['error', 'close']); },
    async '连接中途 close()'() { const r = await page.evaluate(`new Promise(done => { const ws = new WebSocket('${base}/silent'), events = []; ws.onopen = () => events.push('open'); ws.onerror = () => events.push('error'); ws.onclose = e => done([...events, e.code]); setTimeout(() => ws.close(), 100); })`); assert.deepEqual(r, ['error', 1006]); },
    async '二百条同时连接'() { const r = await page.evaluate(`Promise.all(Array.from({ length: 200 }, (_, i) => (${session})('${base}/echo', { send: ['m' + i], expect: 1 }))).then(all => all.filter((r, i) => r.messages[0] !== 'm' + i || !r.clean).length)`); assert.equal(r, 0); },
    async 'Worker 内使用'() { const source = `(${session})('${base}/echo', { send: ['w'], expect: 1 }).then(postMessage)`; const r = await page.evaluate(`new Promise((done, fail) => { const w = new Worker(URL.createObjectURL(new Blob([${JSON.stringify(source)}]))); w.onmessage = e => done(e.data); w.onerror = e => fail(new Error(e.message)); })`); assert.deepEqual(r.messages, ['w']); },
    async '关页即断开'() { const other = await open(); await other.evaluate(`Promise.all([1, 2, 3].map(() => new Promise(done => { const ws = new WebSocket('${base}/hold'); ws.onopen = done; (self.keep ??= []).push(ws); })))`); assert.equal(seen.held, 3); await other.close(); for (let i = 0; i < 40 && seen.held; i++) await new Promise(f => setTimeout(f, 50)); assert.equal(seen.held, 0); },
    async 'HTTP 代理'() { const hits = [], port = await listen(httpProxy(hits)), good = await browser.newPage({ proxy: `http://us%20er:p%40ss@127.0.0.1:${port}` }), bad = await browser.newPage({ proxy: `http://no:no@127.0.0.1:${port}` }); const r = await run('echo', { send: ['p'], expect: 1 }, good); assert.deepEqual(r.messages, ['p']); assert.deepEqual(hits, [`127.0.0.1:${wsPort}`]); failed(await run('echo', {}, bad)); assert.equal(hits.length, 1); if (secure) { assert.deepEqual((await run('echo', { send: ['s'], expect: 1 }, good, `wss://localhost:${wssPort}`)).messages, ['s']); assert.equal(hits[1], `localhost:${wssPort}`); } await good.close(); await bad.close(); },
    async 'SOCKS5 代理'() { const hits = [], port = await listen(socksProxy(hits)), proxied = await browser.newPage({ proxy: `socks5h://127.0.0.1:${port}` }); assert.deepEqual((await run('echo', { send: ['p'], expect: 1 }, proxied, `ws://named.test:${wsPort}`)).messages, ['p']); assert.deepEqual(hits, [`named.test:${wsPort}`]); await proxied.close(); },
  };
  if (secure) cases[process.env.UNTRUSTED ? 'wss 拒绝不受信任的证书' : 'wss 收发'] = async () => { const r = await run('echo', { send: ['tls', 200000], expect: 2, code: 1000 }, page, `wss://localhost:${wssPort}`); if (process.env.UNTRUSTED) return failed(r); assert.deepEqual(r.messages, ['tls', [200000, true]]); assert.equal(r.clean, true); };
  let bad = 0; const only = process.env.ONLY;
  for (const [name, test] of Object.entries(cases)) { if (only ? !name.includes(only) : process.env.UNTRUSTED && !name.startsWith('wss')) continue; const start = Date.now(); try { await test(); console.log(`通过 ${name} ${Date.now() - start}ms`); } catch (e) { bad++; console.log(`失败 ${name} ${Date.now() - start}ms：${String(e.message).slice(0, 600)}`); } }
  console.log(bad ? `失败 ${bad} 项` : '全部通过'); for (const s of sockets) s.destroy(); await page.close(); await browser.close(); process.exit(bad ? 1 : 0);
}
main().catch(error => { console.error(error); process.exit(1); });
