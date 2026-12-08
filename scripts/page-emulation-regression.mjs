import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { createServer as httpServer } from 'node:http';
import { createServer as netServer } from 'node:net';
import { createRequire } from 'node:module';
import { readFile, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';

const versions = [100, 101, 104, 105, 106, 107, 108, 109, 110, 114, 116, 117, 118, 119, 120, 123, 124, ...Array.from({ length: 23 }, (_, i) => 126 + i)];
const MAX_BYTES = 1024 * 1024;
const args = process.argv.slice(2);

/** 读取显式路径参数；@param {string} name 参数；@param {string} fallback 默认；@returns {string} 值；@throws {AssertionError} 缺值，不执行shell文本。 */
function option(name, fallback) { const i = args.indexOf(name); if (i < 0) return fallback; assert(args[i + 1] && !args[i + 1].startsWith('--'), `missing ${name}`); return args[i + 1]; }
/** 计算证据摘要；@param {Buffer|string} bytes 原始字节；@returns {string} SHA256；无预期错误，不把摘要相同解释为完整浏览器一致。 */
function hash(bytes) { return createHash('sha256').update(bytes).digest('hex'); }
/** 识别RFC8701占位；@param {number} value u16；@returns {boolean} 是否GREASE；无错误，仅过滤明确保留值。 */
function grease(value) { return (value & 0x0f0f) === 0x0a0a && (value >> 8) === (value & 255); }

/** 有界TLS字段读取；@param {Buffer} bytes 单一向量；@returns {object} 游标；@throws {AssertionError} 长度越界，不容忍截断字节。 */
function reader(bytes) {
  let at = 0;
  return {
    take(n) { assert(Number.isInteger(n) && n >= 0 && at + n <= bytes.length, 'truncated TLS vector'); const value = bytes.subarray(at, at + n); at += n; return value; },
    u8() { return this.take(1)[0]; }, u16() { return this.take(2).readUInt16BE(); },
    remaining() { return bytes.length - at; }, end() { assert.equal(at, bytes.length, 'trailing TLS vector bytes'); },
  };
}

/** 解析u16列表；@param {Buffer} bytes 含长度的向量；@param {number} size 长度前缀字节；@returns {number[]} 非GREASE值；@throws {AssertionError} 奇数/截断/多余数据。 */
function words(bytes, size = 2) {
  const r = reader(bytes), n = size === 1 ? r.u8() : r.u16();
  assert.equal(n % 2, 0, 'odd TLS word vector');
  const values = reader(r.take(n)), result = [];
  while (values.remaining()) { const value = values.u16(); if (!grease(value)) result.push(value); }
  r.end(); return result;
}

/** 解析真实ClientHello并消除随机材料；@param {Buffer} message 完整握手含4字节头；@returns {object} 结构及规范化指纹；@throws {AssertionError} 非ClientHello/任何长度不自洽，不解析服务端响应。 */
function parseHello(message) {
  assert.equal(message[0], 1, 'first handshake must be ClientHello');
  assert.equal(message.readUIntBE(1, 3), message.length - 4, 'handshake length mismatch');
  const r = reader(message.subarray(4)), legacyVersion = r.u16();
  r.take(32); const session = r.take(r.u8());
  const cipherBytes = r.take(r.u16()); assert(cipherBytes.length >= 2 && cipherBytes.length % 2 === 0, 'invalid cipher vector');
  const ciphers = [];
  for (let i = 0; i < cipherBytes.length; i += 2) { const value = cipherBytes.readUInt16BE(i); if (!grease(value)) ciphers.push(value); }
  const compression = Array.from(r.take(r.u8())); assert(compression.length > 0, 'empty compression vector');
  const extensions = [], seen = new Set(), details = {};
  if (r.remaining()) {
    const ext = reader(r.take(r.u16()));
    while (ext.remaining()) {
      const id = ext.u16(), body = ext.take(ext.u16());
      assert(!seen.has(id), 'duplicate TLS extension'); seen.add(id); extensions.push(id);
      if (id === 10) details.groups = words(body);
      if (id === 13) details.signatureAlgorithms = words(body);
      if (id === 43) details.supportedVersions = words(body, 1);
      if (id === 27) details.certificateCompression = words(body, 1);
      if (id === 11 || id === 45) { const v = reader(body); details[id === 11 ? 'pointFormats' : 'pskModes'] = Array.from(v.take(v.u8())); v.end(); }
      if (id === 16) {
        const v = reader(body), list = reader(v.take(v.u16())), alpn = [];
        while (list.remaining()) { const name = list.take(list.u8()); assert(name.length, 'empty ALPN'); alpn.push(name.toString('latin1')); }
        v.end(); details.alpn = alpn;
      }
      if (id === 51) {
        const v = reader(body), list = reader(v.take(v.u16())), shares = [];
        while (list.remaining()) { const group = list.u16(), bytes = list.take(list.u16()); if (!grease(group)) shares.push({ group, bytes: bytes.length }); }
        v.end(); details.keyShares = shares;
      }
    }
  }
  r.end();
  const normalized = { legacyVersion, ciphers, compression, extensions: extensions.filter(id => !grease(id) && id !== 21).sort((a, b) => a - b) };
  for (const key of ['groups','signatureAlgorithms','supportedVersions','certificateCompression','pointFormats','pskModes','alpn','keyShares']) if (Object.hasOwn(details, key)) normalized[key] = details[key];
  return { rawBytes: message.length, rawSha256: hash(message), rawBase64: message.toString('base64'), sessionBytes: session.length, wireExtensions: extensions, normalized, fingerprint: hash(JSON.stringify(normalized)) };
}

/** 跨TCP/record拼接一个有界握手；无参数；@returns {object} feed/finish接口；@throws {AssertionError} 超限/记录/握手损坏，合成数据仅用于解析器自检。 */
function collector() {
  let pending = Buffer.alloc(0), bytes = 0, handshakeBytes = 0, records = 0, expected = null, result = null;
  const parts = [];
  return {
    feed(chunk) {
      if (result) return result;
      bytes += chunk.length; assert(bytes <= MAX_BYTES, 'TLS capture exceeds 1MiB');
      pending = Buffer.concat([pending, chunk]);
      while (pending.length >= 5) {
        assert.equal(pending[0], 22, 'expected TLS handshake record');
        assert(pending.readUInt16BE(1) >= 0x0300 && pending.readUInt16BE(1) <= 0x0304, 'invalid record version');
        const n = pending.readUInt16BE(3); assert(n > 0 && n <= 18432, 'invalid TLS record length');
        if (pending.length < 5 + n) break;
        const payload = pending.subarray(5, 5 + n); parts.push(payload); handshakeBytes += payload.length; records++;
        pending = pending.subarray(5 + n);
        if (expected === null && handshakeBytes >= 4) { const header = Buffer.concat(parts, handshakeBytes).subarray(0, 4); assert.equal(header[0], 1); expected = 4 + header.readUIntBE(1, 3); assert(expected <= MAX_BYTES, 'ClientHello exceeds budget'); }
        if (expected !== null && handshakeBytes >= expected) { result = { ...parseHello(Buffer.concat(parts, handshakeBytes).subarray(0, expected)), records, receivedBytes: bytes }; return result; }
      }
      return null;
    },
    finish() { assert(result, 'connection ended before complete ClientHello'); return result; },
  };
}

/** 给异步等待增加真实预算；@param {Promise} promise 等待；@param {number} ms 毫秒；@returns {Promise} 原结果；@throws {Error} 超时，不把无握手失败当导航正常失败。 */
async function bounded(promise, ms = 5000) { let timer; try { return await Promise.race([promise, new Promise((_, reject) => { timer = setTimeout(() => reject(new Error(`fixture timed out after ${ms}ms`)), ms); })]); } finally { clearTimeout(timer); } }
/** 监听loopback临时端口；@param {object} server net/http实例；@returns {Promise<number>} 端口；@throws {*} bind错误，无系统hosts/公网修改。 */
async function listen(server) { await new Promise((done, fail) => { server.once('error', fail); server.listen(0, '127.0.0.1', done); }); return server.address().port; }

/** 本地TLS采集器或CONNECT隧道；@param {boolean} proxy 是否接收HTTP CONNECT；@returns {Promise<object>} fixture句柄；@throws {*} 监听/协议错误，永不代理到外网。 */
async function tlsFixture(proxy = false) {
  const sockets = new Set(), captures = [], failures = [], connect = [];
  const waiters = new Set();
  const deliver = value => { for (const done of waiters) done(value); waiters.clear(); };
  const server = netServer(socket => {
    sockets.add(socket); socket.setTimeout(5000, () => socket.destroy());
    const parser = collector(); let header = Buffer.alloc(0), connected = !proxy, done = false;
    socket.on('data', data => {
      try {
        if (!connected) {
          header = Buffer.concat([header, data]); assert(header.length <= 65536, 'CONNECT header exceeded budget');
          const split = header.indexOf('\r\n\r\n'); if (split < 0) return;
          const first = header.subarray(0, split).toString('latin1').split('\r\n')[0];
          assert.match(first, /^CONNECT [^\s]+:443 HTTP\/1\.[01]$/); connect.push(first);
          socket.write('HTTP/1.1 200 Connection Established\r\n\r\n');
          data = header.subarray(split + 4); connected = true; if (!data.length) return;
        }
        const hello = parser.feed(data);
        if (hello && !done) { done = true; captures.push(hello); deliver(hello); socket.end(Buffer.from([21, 3, 3, 0, 2, 2, 40])); }
      } catch (error) { done = true; failures.push(error.message); deliver(null); socket.destroy(); }
    });
    socket.on('error', error => { if (!done) failures.push(error.message); });
    socket.on('close', () => { sockets.delete(socket); if (!done) { try { parser.finish(); } catch (error) { failures.push(error.message); } deliver(null); } });
  });
  const port = await listen(server);
  return { url: proxy ? 'https://emulation.invalid/probe' : `https://localhost:${port}/probe`, proxy: `http://127.0.0.1:${port}`, captures, failures, connect, async hello(index = 0) { if (!captures[index]) await bounded(new Promise(done => { waiters.add(done); })); assert(captures[index], `no valid ClientHello: ${failures.join('; ')}`); return captures[index]; }, async close() { for (const socket of sockets) socket.destroy(); await new Promise(done => server.close(done)); } };
}

/** 同源HTML/Worker资源；无参数；@returns {Promise<object>} 本地HTTP句柄；@throws {*} 监听错误，仅服务固定fixture。 */
async function httpFixture() {
  const requests = [];
  const server = httpServer((request, response) => {
    requests.push(request.url);
    if (request.url.startsWith('/redirect?')) {
      const target = new URL(request.url, 'http://127.0.0.1').searchParams.get('target');
      let url; try { url = new URL(target ?? ''); } catch { response.writeHead(400).end(); return; }
      if (url.protocol !== 'https:' || url.hostname !== 'localhost' || !url.port) { response.writeHead(400).end(); return; }
      response.writeHead(302, { location: target }).end(); return;
    }
    response.setHeader('content-type', request.url === '/worker.js' ? 'text/javascript' : 'text/html');
    response.end(request.url === '/worker.js' ? "self.onmessage = event => fetch(event.data).then(() => postMessage({rejected:false}), error => postMessage({rejected:true,message:String(error)}));" : '<!doctype html><title>Page emulation local fixture</title><body>fixture</body>');
  });
  const port = await listen(server);
  return { url: `http://127.0.0.1:${port}`, requests, close: () => new Promise(done => server.close(done)) };
}

/** 合成ClientHello仅验证工具解析；无参数；@returns {object} 自检计数；@throws {AssertionError} 分片/校验/规范化错误，不计作Moli握手证据。 */
function selfTest() {
  const u16 = n => { const b = Buffer.alloc(2); b.writeUInt16BE(n); return b; };
  const ext = (id, body) => Buffer.concat([u16(id), u16(body.length), body]);
  const extensions = Buffer.concat([ext(0x0a0a, Buffer.alloc(0)), ext(10, Buffer.from([0, 4, 0x0a, 0x0a, 0, 29])), ext(43, Buffer.from([4, 0x0a, 0x0a, 3, 4])), ext(16, Buffer.from([0, 3, 2, 104, 50]))]);
  const body = Buffer.concat([u16(0x0303), Buffer.alloc(32), Buffer.from([0]), u16(6), Buffer.from([0x0a, 0x0a, 0x13, 1, 0x13, 2]), Buffer.from([1, 0]), u16(extensions.length), extensions]);
  const header = Buffer.alloc(4); header[0] = 1; header.writeUIntBE(body.length, 1, 3); const hello = Buffer.concat([header, body]);
  const record = bytes => Buffer.concat([Buffer.from([22, 3, 1]), u16(bytes.length), bytes]);
  const wire = Buffer.concat([record(hello.subarray(0, 2)), record(hello.subarray(2, 43)), record(hello.subarray(43))]);
  const parser = collector(); for (const byte of wire) parser.feed(Buffer.from([byte])); const parsed = parser.finish();
  assert.equal(parsed.records, 3); assert.deepEqual(parsed.normalized.ciphers, [0x1301, 0x1302]); assert.deepEqual(parsed.normalized.groups, [29]); assert.deepEqual(parsed.normalized.supportedVersions, [0x0304]); assert.deepEqual(parsed.normalized.alpn, ['h2']);
  assert.equal(parsed.rawBase64, hello.toString('base64'));
  assert.throws(() => collector().feed(Buffer.from([22, 3, 1, 255, 255])), /record length/);
  assert.throws(() => collector().feed(Buffer.from([21, 3, 1, 0, 1, 0])), /handshake record/);
  assert.throws(() => { const p = collector(); p.feed(wire.subarray(0, wire.length - 1)); p.finish(); }, /complete ClientHello/);
  assert.throws(() => parseHello(Buffer.concat([hello, Buffer.from([0])])), /length mismatch/);
  assert.throws(() => words(Buffer.from([0, 1, 0])), /odd/);
  assert.equal(versions.length, 40); assert.equal(new Set(versions).size, 40);
  const alternate = Buffer.concat([ext(16, Buffer.from([0, 3, 2, 104, 50])), ext(43, Buffer.from([4, 0x1a, 0x1a, 3, 4])), ext(10, Buffer.from([0, 4, 0x1a, 0x1a, 0, 29])), ext(0x1a1a, Buffer.alloc(0))]);
  const changed = Buffer.concat([body.subarray(0, 45), u16(alternate.length), alternate]); changed[2] = 17;
  const variant = parseHello(Buffer.concat([header, changed]));
  assert.equal(variant.fingerprint, parsed.fingerprint); assert.notEqual(variant.rawSha256, parsed.rawSha256);
  const duplicate = Buffer.concat([ext(10, Buffer.from([0, 0])), ext(10, Buffer.from([0, 0]))]);
  const badBody = Buffer.concat([body.subarray(0, 45), u16(duplicate.length), duplicate]), badHeader = Buffer.alloc(4); badHeader[0] = 1; badHeader.writeUIntBE(badBody.length, 1, 3);
  assert.throws(() => parseHello(Buffer.concat([badHeader, badBody])), /duplicate/);
  assert.throws(() => collector().feed(Buffer.alloc(MAX_BYTES + 1)), /1MiB/);
  const checks = ['three-record-byte-fragmentation','cipher-GREASE','group-GREASE','version-GREASE','ALPN','raw-retention','record-length','record-type','truncation','handshake-length','odd-word-vector','40-version-catalog','extension-order-and-random-GREASE-normalization','duplicate-extension','capture-budget'];
  return { passed: checks.length, failed: 0, checks, syntheticParserOnly: true, tcpFragments: wire.length, handshakeRecords: 3, supportedVersions: versions.length };
}

const tests = [], handshakes = [];
/** 保留每项真实成功/失败；@param {string} name 合同名称；@param {Function} run 执行；@returns {Promise<void>} 完成；错误记录不吞成PASS，最终据失败退出。 */
async function test(name, run) { const row = { name, status: 'FAIL', value: null }; tests.push(row); try { const value = await run(row); if (value !== undefined) row.value = value; row.status = 'PASS'; } catch (error) { row.error = { message: error.message, stack: error.stack }; } console.log(`${row.status} ${name}`); }

/** 用真实Page导航获取一套指纹；@param {object} page Moli对象；@param {string} name 证据标签；@param {object} fixture TLS端点；@returns {Promise<object>} 握手；@throws {*} 缺字节/意外导航成功，所有TLS失败均显式捕获。 */
async function navigateCapture(page, name, fixture) {
  const index = fixture.captures.length;
  const outcome = await page.goto(fixture.url).then(value => ({ rejected: false, value }), error => ({ rejected: true, message: error.message }));
  const value = { name, outcome, hello:null }; handshakes.push(value);
  try { value.hello = await fixture.hello(index); assert.equal(outcome.rejected, true, 'fatal-alert fixture must reject navigation'); return value; }
  finally { value.connections = fixture.captures.length; value.failures = fixture.failures.slice(); value.connect = fixture.connect.slice(); }
}

/** 执行新Page并保证关闭；@param {object} browser 所属Browser；@param {object} options Page输入；@param {Function} run 操作；@returns {Promise<*>} 结果；错误原样传播，不复用错误配置Page。 */
async function withPage(browser, options, run) { const page = await browser.newPage(options); try { return await run(page); } finally { await page.close(); } }

/** 采集导航或代理路径；@param {object} browser Core宿主；@param {object} options Page配置；@param {string} name 标签；@param {boolean} proxy CONNECT模式；@returns {Promise<object>} 记录；@throws {*} 创建/握手错误，fixture必关闭。 */
async function navigation(browser, options, name, proxy = false) { const fixture = await tlsFixture(proxy); try { return await withPage(browser, proxy ? { ...options, proxy: fixture.proxy } : options, page => navigateCapture(page, name, fixture)); } finally { await fixture.close(); } }

/** 通过实际资源/iframe/专用Worker路径采TLS；@param {object} browser Core；@param {object} http HTTP根；@param {string} emulation 套件；@param {string} kind 路径；@returns {Promise<object>} 真实握手与页面结果；@throws {*} 未发请求/脚本异常，不以UA替代握手。 */
async function inherited(browser, http, emulation, kind) {
  const fixture = await tlsFixture();
  try {
    return await withPage(browser, { emulation }, async page => {
      await page.goto(http.url + '/fixture');
      const target = JSON.stringify(fixture.url);
      const source = kind === 'worker' ? `(async()=>{const worker=new Worker('/worker.js');try{return await new Promise(resolve=>{const timer=setTimeout(()=>resolve({timeout:true}),2500);worker.onmessage=e=>{clearTimeout(timer);resolve(e.data)};worker.onerror=e=>{clearTimeout(timer);resolve({workerError:String(e.message)})};worker.postMessage(${target});});}finally{worker.terminate();}})()` : `(async()=>{const node=document.createElement(${JSON.stringify(kind === 'iframe' ? 'iframe' : 'script')});try{return await new Promise(resolve=>{const timer=setTimeout(()=>resolve({timeout:true}),2500);node.onload=()=>{clearTimeout(timer);resolve({loaded:true})};node.onerror=()=>{clearTimeout(timer);resolve({resourceError:true})};node.src=${target};document.body.appendChild(node);});}finally{node.remove();}})()`;
      const outcome = await page.evaluate(source);
      const value = { name:`${emulation}-${kind}`,outcome,hello:null }; handshakes.push(value);
      try { value.hello = await fixture.hello(); if (kind === 'worker') assert.equal(outcome.rejected,true,`Worker must attempt TLS fetch: ${JSON.stringify(outcome)}`); return value; }
      finally { value.connections = fixture.captures.length; value.failures = fixture.failures.slice(); }
    });
  } finally { await fixture.close(); }
}

/** 经真实HTTP302继续到TLS端点；@param {object} browser Core；@param {object} http 本地根；@param {string} emulation 套件；@returns {Promise<object>} 第二hop握手；@throws {*} 未到TLS/意外成功，重定向目标仅允许本地fixture。 */
async function redirected(browser, http, emulation) {
  const fixture = await tlsFixture();
  try {
    return await withPage(browser, { emulation }, async page => {
      const outcome = await page.goto(`${http.url}/redirect?target=${encodeURIComponent(fixture.url)}`).then(value => ({ rejected:false,value }), error => ({ rejected:true,message:error.message }));
      const value = { name:`${emulation}-redirect`,outcome,hello:null }; handshakes.push(value);
      try { value.hello = await fixture.hello(); assert.equal(outcome.rejected,true); return value; }
      finally { value.connections = fixture.captures.length; value.failures = fixture.failures.slice(); }
    });
  } finally { await fixture.close(); }
}

/** 主回归入口；无参数；@returns {Promise<object>} 完整证据；@throws {*} 库/fixture基础设施错误，单项失败单独保留；不构建或启动浏览器。 */
async function regression() {
  const libraryPath = resolve(option('--library', 'target/quick-dev/huaibao.dll'));
  const librarySha256 = hash(await readFile(libraryPath));
  const { createBrowser } = createRequire(import.meta.url)(resolve('bindings/node/index.js'));
  const browser = await createBrowser({ libraryPath }), http = await httpFixture();
  const captures = {};
  try {
    await test('all-40-supported-configurations', async row => {
      const accepted = [], rejected = [];
      for (const version of versions) { const emulation = `chrome_${version}`; try { await withPage(browser, { emulation }, async () => {}); accepted.push(emulation); } catch (error) { rejected.push({ emulation, message: error.message }); } }
      row.value = { accepted, rejected }; assert.equal(rejected.length, 0, `${rejected.length}/40 supported emulations rejected`); return row.value;
    });
    await test('invalid-configurations-rejected', async row => {
      const inputs = ['chrome_99','chrome_102','chrome_103','chrome_111','chrome_113','chrome_115','chrome_121','chrome_125','chrome_149','Chrome_145','chrome145','chrome_0145','',145,true,[],{}];
      const result = [];
      for (const emulation of inputs) { let rejected = false, message = null; try { await withPage(browser, { emulation }, async () => {}); } catch (error) { rejected = true; message = error.message; } result.push({ emulation, rejected, message }); }
      row.value = result; assert(result.every(item => item.rejected), JSON.stringify(result)); return result;
    });
    for (const [name, options] of [['default', {}], ['null', { emulation: null }], ['chrome_100', { emulation: 'chrome_100' }], ['chrome_154', { emulation: 'chrome_154' }]]) await test(`navigation-${name}`, async () => (captures[name] = await navigation(browser, options, name)));
    await test('100-differs-from-154-and-default-equals-154', async () => {
      for (const name of ['default','null','chrome_100','chrome_154']) assert(captures[name], `missing ${name} handshake`);
      assert.notEqual(captures.chrome_100.hello.fingerprint, captures.chrome_154.hello.fingerprint);
      assert.deepEqual(captures.default.hello.normalized, captures.chrome_154.hello.normalized);
      assert.deepEqual(captures.null.hello.normalized, captures.chrome_154.hello.normalized);
      return Object.fromEntries(Object.entries(captures).map(([key, value]) => [key, value.hello.fingerprint]));
    });
    await test('multiple-live-pages-A-B-A-isolation', async () => {
      const a = await browser.newPage({ emulation: 'chrome_100' }); let b, fixture;
      try {
        b = await browser.newPage({ emulation: 'chrome_154' });
        fixture = await tlsFixture();
        const result = [];
        for (const [page,name] of [[a,'A-first'],[b,'B'],[a,'A-second']]) result.push(await navigateCapture(page,name,fixture));
        assert.equal(result[0].hello.fingerprint, captures.chrome_100?.hello.fingerprint); assert.equal(result[1].hello.fingerprint, captures.chrome_154?.hello.fingerprint); assert.equal(result[2].hello.fingerprint, result[0].hello.fingerprint);
        return { sameOrigin: fixture.url, connections: fixture.captures.length, sequence: result.map(({name,hello}) => ({ name, fingerprint: hello.fingerprint })) };
      } finally { await fixture?.close(); await b?.close(); await a.close(); }
    });
    for (const emulation of ['chrome_100','chrome_154']) {
      await test(`${emulation}-redirect-inherits`, async () => { const result = await redirected(browser,http,emulation); assert.equal(result.hello.fingerprint,captures[emulation]?.hello.fingerprint); return { outcome:result.outcome,fingerprint:result.hello.fingerprint }; });
      for (const kind of ['script','iframe','worker']) await test(`${emulation}-${kind}-inherits`, async () => { const result = await inherited(browser,http,emulation,kind); assert.equal(result.hello.fingerprint,captures[emulation]?.hello.fingerprint); return { outcome:result.outcome,fingerprint:result.hello.fingerprint }; });
      await test(`${emulation}-CONNECT-proxy`, async () => { const result = await navigation(browser,{emulation},`${emulation}-CONNECT`,true); assert.equal(result.connect.length,1); assert.match(result.connect[0],/^CONNECT emulation\.invalid:443 /); assert.equal(result.hello.fingerprint,captures[emulation]?.hello.fingerprint); return { connect:result.connect,fingerprint:result.hello.fingerprint }; });
    }
  } finally { await browser.close(); await http.close(); }
  return { collectedAt:new Date().toISOString(),node:process.version,execPath:process.execPath,libraryPath,librarySha256,baseline:args.includes('--baseline'),supported:versions.map(v=>`chrome_${v}`),passed:tests.filter(t=>t.status==='PASS').length,failed:tests.filter(t=>t.status!=='PASS').length,tests,handshakes,httpRequests:http.requests,limits:['Moli SUT actual bytes only; no browser oracle','TLS fixture deliberately sends fatal alert; no successful HTTPS or TLS-session/HTTP-pool reuse claimed','40 configs accepted does not mean every alias has distinct TLS','local fixtures only; no external peet or real proxy provider tested'] };
}

try {
  const self = selfTest();
  const output = resolve(option('--output', `doc/evidence/PAGE_EMULATION_20261017_${args.includes('--self-test') ? 'TOOL_SELFTEST' : args.includes('--baseline') ? 'BASELINE' : 'FINAL'}.json`));
  const report = args.includes('--self-test') ? { collectedAt:new Date().toISOString(),node:process.version,execPath:process.execPath,selfTest:self } : { ...(await regression()),selfTest:self };
  report.scriptSha256 = hash(await readFile(new URL(import.meta.url)));
  await writeFile(output, JSON.stringify(report) + '\n');
  console.log(JSON.stringify({ output,passed:report.passed ?? self.passed,failed:report.failed ?? self.failed }));
  if (report.failed) process.exitCode = 1;
} catch (error) { console.error(error.stack || String(error)); process.exitCode = 1; }
