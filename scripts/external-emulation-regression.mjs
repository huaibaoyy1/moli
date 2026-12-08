import assert from 'node:assert/strict';
import { createHash, X509Certificate, createPublicKey } from 'node:crypto';
import { createServer as tlsServer } from 'node:tls';
import { connect as h2Connect } from 'node:http2';
import { spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { createServer as httpServer } from 'node:http';
import { createServer as netServer } from 'node:net';
import { createRequire } from 'node:module';
import { readFile, writeFile, mkdir, rm } from 'node:fs/promises';
import { resolve, join } from 'node:path';

const versions = [100, 101, 104, 105, 106, 107, 108, 109, 110, 114, 116, 117, 118, 119, 120, 123, 124, ...Array.from({ length: 29 }, (_, i) => 126 + i)];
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
function words(bytes, size = 2, keepGrease = false) {
  const r = reader(bytes), n = size === 1 ? r.u8() : r.u16();
  assert.equal(n % 2, 0, 'odd TLS word vector');
  const values = reader(r.take(n)), result = [];
  while (values.remaining()) { const value = values.u16(); if (keepGrease || !grease(value)) result.push(value); }
  r.end(); return result;
}

/** 解析真实ClientHello并消除随机材料；@param {Buffer} message 完整握手含4字节头；@returns {object} 结构及规范化指纹；@throws {AssertionError} 非ClientHello/任何长度不自洽，不解析服务端响应。 */
function parseHello(message) {
  assert.equal(message[0], 1, 'first handshake must be ClientHello');
  assert.equal(message.readUIntBE(1, 3), message.length - 4, 'handshake length mismatch');
  const r = reader(message.subarray(4)), legacyVersion = r.u16();
  r.take(32); const session = r.take(r.u8());
  const cipherBytes = r.take(r.u16()); assert(cipherBytes.length >= 2 && cipherBytes.length % 2 === 0, 'invalid cipher vector');
  const ciphers = [], cipherSuitesWire = [];
  for (let i = 0; i < cipherBytes.length; i += 2) { const value = cipherBytes.readUInt16BE(i); cipherSuitesWire.push(value); if (!grease(value)) ciphers.push(value); }
  const compression = Array.from(r.take(r.u8())); assert(compression.length > 0, 'empty compression vector');
  const extensions = [], seen = new Set(), details = {}, extensionBodies = {};
  let signatureAlgorithmsWire = [];
  if (r.remaining()) {
    const ext = reader(r.take(r.u16()));
    while (ext.remaining()) {
      const id = ext.u16(), body = ext.take(ext.u16());
      assert(!seen.has(id), 'duplicate TLS extension'); seen.add(id); extensions.push(id); extensionBodies[id] = body.toString('base64');
      if (id === 10) details.groups = words(body);
      if (id === 13) { details.signatureAlgorithms = words(body); signatureAlgorithmsWire = words(body, 2, true); }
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
  return { rawBytes: message.length, rawSha256: hash(message), rawBase64: message.toString('base64'), sessionBytes: session.length, wireExtensions: extensions, cipherSuitesWire, extensionBodies, signatureAlgorithmsWire, normalized, fingerprint: hash(JSON.stringify(normalized)) };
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
  assert.equal(versions.length, 46); assert.equal(new Set(versions).size, 46);
  const alternate = Buffer.concat([ext(16, Buffer.from([0, 3, 2, 104, 50])), ext(43, Buffer.from([4, 0x1a, 0x1a, 3, 4])), ext(10, Buffer.from([0, 4, 0x1a, 0x1a, 0, 29])), ext(0x1a1a, Buffer.alloc(0))]);
  const changed = Buffer.concat([body.subarray(0, 45), u16(alternate.length), alternate]); changed[2] = 17;
  const variant = parseHello(Buffer.concat([header, changed]));
  assert.equal(variant.fingerprint, parsed.fingerprint); assert.notEqual(variant.rawSha256, parsed.rawSha256);
  const duplicate = Buffer.concat([ext(10, Buffer.from([0, 0])), ext(10, Buffer.from([0, 0]))]);
  const badBody = Buffer.concat([body.subarray(0, 45), u16(duplicate.length), duplicate]), badHeader = Buffer.alloc(4); badHeader[0] = 1; badHeader.writeUIntBE(badBody.length, 1, 3);
  assert.throws(() => parseHello(Buffer.concat([badHeader, badBody])), /duplicate/);
  assert.throws(() => collector().feed(Buffer.alloc(MAX_BYTES + 1)), /1MiB/);
  const checks = ['three-record-byte-fragmentation','cipher-GREASE','group-GREASE','version-GREASE','ALPN','raw-retention','record-length','record-type','truncation','handshake-length','odd-word-vector','46-version-catalog','extension-order-and-random-GREASE-normalization','duplicate-extension','capture-budget'];
  return { passed: checks.length, failed: 0, checks, syntheticParserOnly: true, tcpFragments: wire.length, handshakeRecords: 3, supportedVersions: versions.length };
}

/** Node公开测试fixture，仅loopback服务器使用；证书/私钥来自nodejs/node test/fixtures/keys/rsa_cert.crt与rsa_private.pem，不是用户凭据。 */
const CERT = `-----BEGIN CERTIFICATE-----
MIIEAjCCAuqgAwIBAgIUVaZoDmyyS79pzShST5zhsKbvWR0wDQYJKoZIhvcNAQEL
BQAwgbAxCzAJBgNVBAYTAlVLMRQwEgYDVQQIDAtBY2tuYWNrIEx0ZDETMBEGA1UE
BwwKUmh5cyBKb25lczEQMA4GA1UECgwHbm9kZS5qczEdMBsGA1UECwwUVGVzdCBU
TFMgQ2VydGlmaWNhdGUxFDASBgNVBAsMC0VuZ2luZWVyaW5nMRIwEAYDVQQDDAls
b2NhbGhvc3QxGzAZBgkqhkiG9w0BCQEWDGFsZXhAYXViLmRldjAgFw0yMjA5MDMx
NDQ2NTRaGA8yMjk2MDYxNzE0NDY1NFowgbAxCzAJBgNVBAYTAlVLMRQwEgYDVQQI
DAtBY2tuYWNrIEx0ZDETMBEGA1UEBwwKUmh5cyBKb25lczEQMA4GA1UECgwHbm9k
ZS5qczEdMBsGA1UECwwUVGVzdCBUTFMgQ2VydGlmaWNhdGUxFDASBgNVBAsMC0Vu
Z2luZWVyaW5nMRIwEAYDVQQDDAlsb2NhbGhvc3QxGzAZBgkqhkiG9w0BCQEWDGFs
ZXhAYXViLmRldjCCASIwDQYJKoZIhvcNAQEBBQADggEPADCCAQoCggEBALfcWIiK
J7HAt78/wNnHkeyoWWZQ7v+W8nud5wlU3Cp1ndrHmOlAHSnq7F+p46/Nw3eTlXtQ
Vv8Cb6eRI1kwBmGxbMJTZng+OHnRBjPd/Qei6vv/IgZK04vJhjeGAsrYrxNuGCNA
+F2TD35C0qWm9svx8uA40CgatU4WdFAZyvvSIV9+ybv2aBmEpUyBiIc8momAYe8K
2QaD3MyBLunrf5DdlZ520VLZGExfe4IHL+YfoQ6VEI0FtGYDjHE3PJ/kZBqSLdP4
jP204yN08/4LBXYuoR3KWYG6KTy+t9NveogcsooEAjyVc3brBa0DeQ3gvs0/5xsq
UJGWpy2+GbKUsfUCAwEAAaMQMA4wDAYDVR0TBAUwAwEB/zANBgkqhkiG9w0BAQsF
AAOCAQEALcyUnR9nUaKtYwomY5nf7GzaVLGiprbN2irZgfrbdBRIbNGTaOOzzoDW
31pmrppYT5P8e1ORN+eHaD7h1mVhT6b2tix3xPxKasuu6iYYGRRu4SiKEfHKwYtU
g/Q/eFI1MquhitOYEZA7C/6TK6Stx4ot5sNPAmgbYRLz6ljUCMeGHM/JHIMlrAbt
2R3Wyo0UWQINqAT11miJcL0a9UCGScCZxmz90Hs+uk6MtiY8kNSXHL5So4tg7qFz
nFWSMhIu+1f4hbxD9inOTJczzw1iCXuWRe3+rvqPDxJyHGMiriiXrdBY6CXa20jx
P1lIqHSThAkWfOgOhmQ0OdvSWlKvNA==
-----END CERTIFICATE-----`;
const KEY = `-----BEGIN RSA PRIVATE KEY-----
MIIEpQIBAAKCAQEAt9xYiIonscC3vz/A2ceR7KhZZlDu/5bye53nCVTcKnWd2seY
6UAdKersX6njr83Dd5OVe1BW/wJvp5EjWTAGYbFswlNmeD44edEGM939B6Lq+/8i
BkrTi8mGN4YCytivE24YI0D4XZMPfkLSpab2y/Hy4DjQKBq1ThZ0UBnK+9IhX37J
u/ZoGYSlTIGIhzyaiYBh7wrZBoPczIEu6et/kN2VnnbRUtkYTF97ggcv5h+hDpUQ
jQW0ZgOMcTc8n+RkGpIt0/iM/bTjI3Tz/gsFdi6hHcpZgbopPL630296iByyigQC
PJVzdusFrQN5DeC+zT/nGypQkZanLb4ZspSx9QIDAQABAoIBAQCS2erYu8gyoGPi
3E/zYgQ6ishFAZWzDWSFubwD5wSm4SSAzvViL/RbO6kqS25xR569DmLRiHzD17VI
mJMsNECUnPrqR2TL256OJZaXrNHh3I1lUwVhEzjeKMsL4/ys+d70XPXoiocVblVs
moDXEIGEqa48ywPvVE3Fngeuxrsq3/GCVBNiwtt0YjAOZxmKEh31UZdHO+YI+wNF
/Z8KQCPscN5HGlR0SIQOlqMANz49aKStrevdvjS1UcpabzDEkuK84g3saJhcpAhb
pGFmAf5GTjkkhE0rE1qDF15dSqrKGfCFtOjUeK17SIEN7E322ChmTReZ1hYGfoSV
cdFntUINAoGBAPFKL5QeJ6wZu8R/ru11wTG6sQA0Jub2hGccPXpbnPrT+3CACOLI
JTCLy/xTKW3dqRHj/wZEe+jUw88w7jwGb1BkWr4BI8tDvY9jQLP1jyuLWRfrxXbp
4Z0oeBBwBeCI/ZG7FIvdDTqWxn1aj3Tmh6s4ByqEdtwrrrJPcBUNl01fAoGBAMMR
3RGE/ca6X6xz6kgUD6TtHVhiiRJK1jm/u+q0n7i/MBkeDgTZkHYS7lPc0yIdtqaI
Plz5yzwHnAvuMrv8LSdkjwioig2yQa3tAij8kXxqs7wN5418DMV2s1OJBrPthYPs
bv4im2iI8V63JQS4ZMYQbckq8ABYccTpOnxXDy0rAoGBAKkvzHa+QjERhjB9GyoT
1FhLQIsVBmYSWrp1+cGO9V6HPxoeHJzvm+wTSf/uS/FmaINL6+j4Ii4a6gWgmJts
I6cqBtqNsAx5vjQJczf8KdxthBYa0sXTrsfktXNJKUXMqIgDtp9vazQ2vozs8AQX
FPAAhD3SzgkJdCBBRSTt97ZfAoGAWAziKpxLKL7LnL4dzDcx8JIPIuwnTxh0plCD
dCffyLaT8WJ9lXbXHFTjOvt8WfPrlDP/Ylxmfkw5BbGZOP1VLGjZn2DkH9aMiwNm
bDXFPdG0G3hzQovx/9fajiRV4DWghLHeT9wzJfZabRRiI0VQR472300AVEeX4vgb
rDBn600CgYEAk7czBCT9rHn/PNwCa17hlTy88C4vXkwbz83Oa+aX5L4e5gw5lhcR
2ZuZHLb2r6oMt9rlD7EIDItSs+u21LOXWPTAlazdnpYUyw/CzogM/PN+qNwMRXn5
uXFFhmlP2mVg2EdELTahXch8kWqHaCSX53yvqCtRKu/j76V31TfQZGM=
-----END RSA PRIVATE KEY-----`;

/** 解HPACK前缀整数；@param {Buffer} bytes 块；@param {number} at 游标；@param {number} prefix 位宽；@returns {object} 值/新位置；@throws {AssertionError} 截断或溢出，仅用于服务端读取真实请求。 */
function integer(bytes, at, prefix) {
  assert(at < bytes.length); const mask = (1 << prefix) - 1; let value = bytes[at++] & mask, shift = 0;
  if (value === mask) { let byte; do { assert(at < bytes.length && shift <= 28, 'bad HPACK integer'); byte = bytes[at++]; value += (byte & 127) * 2 ** shift; shift += 7; } while (byte & 128); }
  return { value, at };
}

/** 解HPACK字段名顺序并跳过值；@param {Buffer} bytes 完整header block；@param {string[]} dynamic 连接动态表；@returns {string[]} 所有字段名；@throws {AssertionError} 格式错误；值Huffman不解码，伪头使用标准索引，不据编码值推断UA。 */
/** shortcut: 只读取本fixture的短请求字段名，扩展为任意大请求或完整压缩验收时升级完整HPACK解码器。 */
function headerNames(bytes, dynamic) {
  const names = [], known = { 1:':authority',2:':method',3:':method',4:':path',5:':path',6:':scheme',7:':scheme' };
  let at = 0;
  const indexed = index => { assert(index > 0, 'invalid HPACK index'); return index <= 61 ? known[index] ?? `static-${index}` : dynamic[index - 62]; };
  const string = () => { const huffman = Boolean(bytes[at] & 128), n = integer(bytes,at,7); at = n.at; assert(at + n.value <= bytes.length, 'truncated HPACK string'); const value = bytes.subarray(at,at+n.value); at += n.value; return huffman ? `huffman:${value.toString('hex')}` : value.toString('utf8'); };
  while (at < bytes.length) {
    const tag = bytes[at];
    if (tag & 128) { const n = integer(bytes,at,7); at = n.at; const name = indexed(n.value); assert(name, 'unknown HPACK index'); names.push(name); }
    else if ((tag & 224) === 32) { const n = integer(bytes,at,5); at = n.at; if (n.value === 0) dynamic.length = 0; }
    else { const store = Boolean(tag & 64), n = integer(bytes,at,store ? 6 : 4); at = n.at; const name = n.value ? indexed(n.value) : string(); assert(name, 'unknown HPACK name'); string(); names.push(name); if (store) { dynamic.unshift(name); if (dynamic.length > 512) dynamic.length = 512; } }
  }
  return names;
}

/** 编H2帧；@param {number} type 类型；@param {number} flags 标志；@param {number} stream 流；@param {Buffer} body 内容；@returns {Buffer} 帧；无预期错误，fixture只发小型合法响应。 */
function frame(type, flags, stream, body = Buffer.alloc(0)) { const head = Buffer.alloc(9); head.writeUIntBE(body.length,0,3); head[3] = type; head[4] = flags; head.writeUInt32BE(stream,5); return Buffer.concat([head,body]); }

/** 成功TLS/H2观测服务；无参数；@returns {Promise<object>} 地址/会话/错误/清理；@throws {*} 信任/协议错误留在errors，响应为真正H2帧，不替换客户端传输。 */
async function h2Fixture() {
  const sockets = new Set(), sessions = [], errors = [];
  const server = tlsServer({ key:KEY,cert:CERT,ALPNProtocols:['h2'],minVersion:'TLSv1.2' }, socket => {
    sockets.add(socket);
    const session = { id:sessions.length+1,alpn:socket.alpnProtocol,tlsVersion:socket.getProtocol(),cipher:socket.getCipher(),settings:[],windows:[],requests:[] };
    sessions.push(session); let pending = Buffer.alloc(0), preface = false, bytes = 0; const blocks = new Map(), dynamic = [];
    socket.write(frame(4,0,0));
    socket.on('data', chunk => {
      try {
        bytes += chunk.length; assert(bytes <= MAX_BYTES, 'H2 fixture connection exceeded 1MiB'); pending = Buffer.concat([pending,chunk]);
        if (!preface) { if (pending.length < 24) return; assert.equal(pending.subarray(0,24).toString(),'PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n'); pending = pending.subarray(24); preface = true; }
        while (pending.length >= 9) {
          const n = pending.readUIntBE(0,3), type = pending[3], flags = pending[4], stream = pending.readUInt32BE(5) & 0x7fffffff;
          assert(n <= 1048576); if (pending.length < n + 9) break; let body = pending.subarray(9,n+9); pending = pending.subarray(n+9);
          if (type === 4 && !(flags & 1)) { assert.equal(stream,0); assert.equal(n%6,0); const values = []; for (let i=0;i<n;i+=6) values.push({id:body.readUInt16BE(i),value:body.readUInt32BE(i+2)}); session.settings.push(values); socket.write(frame(4,1,0)); }
          if (type === 6 && !(flags & 1)) socket.write(frame(6,1,0,body));
          if (type === 8) { assert.equal(n,4); session.windows.push({stream,value:body.readUInt32BE() & 0x7fffffff}); }
          if (type === 1 || type === 9) {
            if (type === 1 && (flags & 8)) { const pad = body[0]; assert(pad < body.length); body = body.subarray(1,body.length-pad); }
            if (type === 1 && (flags & 32)) body = body.subarray(5);
            const block = blocks.get(stream) ?? {chunks:[],bytes:0}; block.chunks.push(body); block.bytes += body.length; blocks.set(stream,block);
            assert(block.bytes <= 65536, 'oversize H2 headers');
            if (flags & 4) {
              const names = headerNames(Buffer.concat(block.chunks,block.bytes),dynamic); blocks.delete(stream); session.requests.push({stream,names});
              const data = Buffer.from('<!doctype html><body>'+JSON.stringify({session:session.id,alpn:session.alpn,tlsVersion:session.tlsVersion,cipher:session.cipher,settings:session.settings,windows:session.windows,names})+'</body>');
              const headers = Buffer.concat([Buffer.from([0x88,0x0f,0x10,9]),Buffer.from('text/html')]);
              socket.write(frame(1,4,stream,headers)); socket.write(frame(0,1,stream,data));
            }
          }
        }
      } catch (error) { errors.push(error.message); socket.destroy(); }
    });
    socket.on('error',error=>errors.push(error.message)); socket.on('close',()=>sockets.delete(socket));
  });
  server.on('tlsClientError',error=>errors.push(error.message));
  const port = await listen(server);
  return {url:`https://localhost:${port}`,sessions,errors,async close(){for(const socket of sockets)socket.destroy();await new Promise(done=>server.close(done));}};
}

/** 只验证本地fixture实现；无参数；@returns {Promise<object>} 证书/解析/Node客户端自检；@throws {*} 自检失败，不当作Moli证据。 */
async function toolsSelfTest() {
  const parsed = selfTest(), cert = new X509Certificate(CERT);
  assert.deepEqual(headerNames(Buffer.from([0x84,0x82,0x87,0x01,0x01,0x61]),[]),[':path',':method',':scheme',':authority']);
  assert.deepEqual(integer(Buffer.from([0x7f,0x00]),0,7),{value:127,at:2});
  assert.throws(()=>integer(Buffer.from([0xff,0x80]),0,7),/HPACK integer/);
  assert.throws(()=>headerNames(Buffer.from([0x80]),[]),/HPACK index/);
  const over = JSON.parse(invalidFiles().find(item=>item.name==='anchors-too-long').bytes).tls.trustAnchors; assert.equal(over.length,16385);
  let offset=0; while(offset<over.length){const size=over[offset++];assert(size>0 && offset+size<=over.length);offset+=size;} assert.equal(offset,over.length);
  assert(cert.publicKey.export({format:'der',type:'spki'}).equals(createPublicKey(KEY).export({format:'der',type:'spki'})));
  assert.equal(cert.checkHost('localhost'),'localhost'); assert(cert.ca);
  const fixture = await h2Fixture(); let client;
  try {
    client = h2Connect(fixture.url,{ca:CERT});
    const body = await bounded(new Promise((done,fail)=>{client.once('error',fail);const request=client.request({':path':'/selftest'});let data='';request.on('data',chunk=>{data+=chunk});request.once('error',fail);request.once('end',()=>done(data));request.end();}));
    const value = JSON.parse(body.match(/<body>([\s\S]*)<\/body>/)[1]); assert.equal(value.alpn,'h2'); assert(value.names.includes(':method') && value.names.includes(':path')); assert.equal(fixture.errors.length,0);
    return {parser:parsed,hpackChecks:4,certificate:{subject:cert.subject,validTo:cert.validTo,ca:cert.ca},nodeFixtureOnly:true,successfulH2:true};
  } finally { client?.destroy(); await fixture.close(); }
}

const tests = [], handshakes = [];
let checkpoint = null;
/** 记录可复现失败而不中断剩余矩阵；@param {string} name 合同；@param {Function} run 检查；@returns {Promise<void>} 完成；异常留证并最终非零退出。 */
async function test(name,run){const row={name,status:'RUNNING',value:null};tests.push(row);if(checkpoint)await checkpoint(name);try{const value=await run(row);if(value!==undefined)row.value=value;row.status='PASS';}catch(error){row.status='FAIL';row.error={message:error.message,stack:error.stack};}console.log(`${row.status} ${name}`);if(checkpoint)await checkpoint(null);}
/** 复用活Page或新建Page；@param {object} browser 宿主；@param {object} options 配置；@param {Function} run 行为；@returns {Promise<*>} 值；原异常传播，始终关闭新建Page。 */
async function withPage(browser,options,run){const page=await browser.newPage(options);try{return await run(page);}finally{await page.close();}}
/** 实际导航收TLS并保留失败字节；@param {object} page SUT；@param {string} name 标签；@param {object} fixture TLS采集器；@returns {Promise<object>} 原始握手；@throws {*} 缺握手/意外成功。 */
async function capturePage(page,name,fixture){const index=fixture.captures.length,value={name,outcome:null,hello:null};handshakes.push(value);try{value.outcome=await page.goto(fixture.url).then(v=>({rejected:false,value:v}),e=>({rejected:true,message:e.message}));value.hello=await fixture.hello(index);assert(value.outcome.rejected);return value;}finally{value.connect=fixture.connect.slice();value.failures=fixture.failures.slice();}}
/** 新建Page采真实TLS；@param {object} browser 宿主；@param {object} options 配置；@param {string} name 标签；@param {boolean} proxy 隧道；@returns {Promise<object>} 字节；@throws {*} 原错误。 */
async function capture(browser,options,name,proxy=false){const fixture=await tlsFixture(proxy);try{return await withPage(browser,proxy?{...options,proxy:fixture.proxy}:options,page=>capturePage(page,name,fixture));}finally{await fixture.close();}}
/** 用真实成功H2导航读取服务器记录；@param {object} page SUT；@param {object} fixture H2服务；@param {string} path 唯一路径；@returns {Promise<object>} 服务端JSON；@throws {*} TLS/H2/页面错误，不回退verify=false。 */
async function observeH2(page,fixture,path){await page.goto(fixture.url+path);const value=await page.evaluate('JSON.parse(document.body.textContent)');assert.equal(value.alpn,'h2');assert(['TLSv1.2','TLSv1.3'].includes(value.tlsVersion));return value;}
/** 从body读取trust anchors编码；@param {object} hello 握手；@returns {Buffer[]} IDs；@throws {AssertionError} 扩展缺失或编码坏，不凭长度猜版本。 */
function anchors(hello){assert(Object.hasOwn(hello.extensionBodies,'51764'),'trust_anchors extension ca34 missing');const body=reader(Buffer.from(hello.extensionBodies[51764],'base64')),list=reader(body.take(body.u16())),ids=[];body.end();while(list.remaining()){const id=list.take(list.u8());assert(id.length);ids.push(id);}return ids;}

const order = [9,8,6,5,4,3,2,1];
const anchorBoundary = Array.from({length:64},(_,i)=>[255,...Array(255).fill(i)]).flat();
const profileA = {schemaVersion:1,base:'chrome_154',tls:{cipherList:'TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256',curvesList:'P-256',sigalgsList:'rsa_pkcs1_sha256',alpnProtocols:['h2'],minTlsVersion:'1.2',maxTlsVersion:'1.2',greaseEnabled:false,greaseSigalgsEnabled:false,permuteExtensions:false,enableEchGrease:false},http2:{headerTableSize:11111,initialWindowSize:123456,initialConnectionWindowSize:131072,maxConcurrentStreams:9,maxFrameSize:32768,maxHeaderListSize:1234567,enablePush:false,settingsOrder:order,pseudoHeaderOrder:['path','method','scheme','authority']}};
const profileB = {schemaVersion:1,base:'chrome_154',tls:{cipherList:'TLS_AES_256_GCM_SHA384:TLS_AES_128_GCM_SHA256',preserveTls13CipherList:true,curvesList:'X25519',sigalgsList:'mldsa65:rsa_pss_rsae_sha256',alpnProtocols:['h2'],minTlsVersion:'1.3',maxTlsVersion:'1.3',greaseEnabled:false,greaseSigalgsEnabled:false,permuteExtensions:false,enableEchGrease:false,trustAnchors:[1,42]},http2:{headerTableSize:22222,initialWindowSize:654321,initialConnectionWindowSize:262144,maxConcurrentStreams:13,maxFrameSize:65536,maxHeaderListSize:2345678,enablePush:false,settingsOrder:[1,2,3,4,5,6,8,9],pseudoHeaderOrder:['authority','scheme','method','path']}};

const profileC = {...profileA,http2:profileB.http2};

/** 逐字段核实际服务端H2观测；@param {object} actual 返回；@param {object} expected 外部配置；@returns {void} 无返回；@throws {AssertionError} 值/顺序/连接窗口不符，不以配置文件自证生效。 */
function checkH2(actual,expected){
  assert(actual.settings.length);const settings=actual.settings[0],map=Object.fromEntries(settings.map(s=>[s.id,s.value])),h=expected.http2;
  for(const[id,key]of [[1,'headerTableSize'],[3,'maxConcurrentStreams'],[4,'initialWindowSize'],[5,'maxFrameSize'],[6,'maxHeaderListSize']])assert.equal(map[id],h[key],key);
  assert.equal(map[2],Number(h.enablePush));assert.deepEqual(settings.map(s=>s.id),h.settingsOrder.filter(id=>Object.hasOwn(map,id)));
  assert(actual.windows.some(w=>w.stream===0&&w.value===h.initialConnectionWindowSize-65535),'connection WINDOW_UPDATE mismatch');
  assert.deepEqual(actual.names.filter(n=>n.startsWith(':')),h.pseudoHeaderOrder.map(n=>':'+n));
}

/** 生成错例并复用单一文件；无参数；@returns {object[]} 原始内容/名称；无预期错误，不生成大量临时文件。 */
function invalidFiles(){
  const base={schemaVersion:1,base:'chrome_154'},cases=[];
  const add=(name,value)=>cases.push({name,bytes:Buffer.from(typeof value==='string'?value:JSON.stringify(value))});
  for(const[name,value]of [['schema-version',{...base,schemaVersion:2}],['missing-schema',{base:'chrome_154'}],['missing-base',{schemaVersion:1}],['bad-base',{...base,base:'chrome_155'}],['unknown-root',{...base,other:true}],['null-tls',{...base,tls:null}],['null-h2',{...base,http2:null}],['unknown-tls',{...base,tls:{other:1}}],['forbidden-verify',{...base,tls:{verify:false}}],['unknown-h2',{...base,http2:{other:1}}]])add(name,value);
  for(const key of ['cipherList','curvesList','sigalgsList','alpnProtocols','minTlsVersion','maxTlsVersion','greaseEnabled','greaseSigalgsEnabled','permuteExtensions','enableEchGrease','alpsUseNewCodepoint','preserveTls13CipherList','trustAnchors'])add('null-tls-'+key,{...base,tls:{[key]:null}});
  for(const key of ['headerTableSize','initialWindowSize','initialConnectionWindowSize','maxConcurrentStreams','maxFrameSize','maxHeaderListSize','enablePush','settingsOrder','pseudoHeaderOrder'])add('null-h2-'+key,{...base,http2:{[key]:null}});
  for(const[name,tls]of [['cipher-empty',{cipherList:''}],['cipher-all',{cipherList:'ALL'}],['cipher-unknown-mixed',{cipherList:'TLS_AES_128_GCM_SHA256:UNKNOWN',preserveTls13CipherList:true}],['cipher-duplicate',{cipherList:'TLS_AES_128_GCM_SHA256:TLS_AES_128_GCM_SHA256',preserveTls13CipherList:true}],['cipher-tls13-no-preserve',{cipherList:'TLS_AES_128_GCM_SHA256'}],['cipher-tls13-missing',{cipherList:'TLS_ECDHE_RSA_WITH_AES_128_GCM_SHA256',preserveTls13CipherList:true}],['cipher-tls13-preserve-min-default',{cipherList:'TLS_AES_128_GCM_SHA256',preserveTls13CipherList:true}],['cipher-tls13-preserve-min12',{cipherList:'TLS_AES_128_GCM_SHA256',preserveTls13CipherList:true,minTlsVersion:'1.2'}],['cipher-tls13-preserve-max12',{cipherList:'TLS_AES_128_GCM_SHA256',preserveTls13CipherList:true,minTlsVersion:'1.2',maxTlsVersion:'1.2'}],['curve-unknown',{curvesList:'X25519:unknown'}],['curve-duplicate',{curvesList:'X25519:X25519'}],['sig-unknown',{sigalgsList:'rsa_pss_rsae_sha256:unknown'}],['list-long',{sigalgsList:'a'.repeat(8193)}],['alpn-empty',{alpnProtocols:[]}],['alpn-unknown',{alpnProtocols:['h3']}],['alpn-duplicate',{alpnProtocols:['h2','h2']}],['version-old',{minTlsVersion:'1.1'}],['version-reversed',{minTlsVersion:'1.3',maxTlsVersion:'1.2'}],['anchors-zero-id',{trustAnchors:[0]}],['anchors-truncated',{trustAnchors:[2,1]}],['anchors-not-byte',{trustAnchors:[256]}],['anchors-too-long',{trustAnchors:anchorBoundary.slice(0,16128).concat([1,7,254,...Array(254).fill(8)])}]])add(name,{...base,tls});
  for(const[name,http2]of [['table-limit',{headerTableSize:16777217}],['header-limit',{maxHeaderListSize:67108865}],['table-type',{headerTableSize:'16384'}],['table-fraction',{headerTableSize:1.5}],['concurrency-limit',{maxConcurrentStreams:1000001}],['window-overflow',{initialWindowSize:2147483648}],['connection-low',{initialConnectionWindowSize:65534}],['connection-overflow',{initialConnectionWindowSize:2147483648}],['frame-low',{maxFrameSize:16383}],['frame-high',{maxFrameSize:16777216}],['settings-incomplete',{settingsOrder:[1,2]}],['settings-unknown',{settingsOrder:[1,2,3,4,5,6,7,9]}],['settings-duplicate',{settingsOrder:[1,2,3,4,5,6,8,8]}],['pseudo-duplicate',{pseudoHeaderOrder:['method','method','scheme','path']}],['pseudo-unknown',{pseudoHeaderOrder:['method','authority','scheme','other']}]])add(name,{...base,http2});
  add('broken-json','{');add('duplicate-key','{"schemaVersion":1,"base":"chrome_145","base":"chrome_154"}');
  cases.push({name:'invalid-utf8',bytes:Buffer.from([255,254])},{name:'file-over-1MiB',bytes:Buffer.alloc(1048577,32)});
  return cases;
}

/** 实际资源/iframe/Worker派生请求；@param {object} browser 宿主；@param {object} options 文件源；@param {object} http HTTP根；@param {string} kind 方式；@returns {Promise<object>} TLS记录；@throws {*} 原错误，iframe生命周期仅记录。 */
async function inheritance(browser,options,http,kind){const fixture=await tlsFixture();try{return await withPage(browser,options,async page=>{
  await page.goto(http.url+'/fixture');const url=JSON.stringify(fixture.url);
  const source=kind==='worker'?`(async()=>{const worker=new Worker('/worker.js');try{return await new Promise(resolve=>{const timer=setTimeout(()=>resolve({timeout:true}),2500);worker.onmessage=e=>{clearTimeout(timer);resolve(e.data)};worker.onerror=e=>{clearTimeout(timer);resolve({workerError:String(e.message)})};worker.postMessage(${url});});}finally{worker.terminate();}})()`:`(async()=>{const node=document.createElement(${JSON.stringify(kind==='iframe'?'iframe':'script')});try{return await new Promise(resolve=>{const timer=setTimeout(()=>resolve({timeout:true}),2500);node.onload=()=>{clearTimeout(timer);resolve({loaded:true})};node.onerror=()=>{clearTimeout(timer);resolve({resourceError:true})};node.src=${url};document.body.appendChild(node);});}finally{node.remove();}})()`;
  const value={name:'file-'+kind,outcome:await page.evaluate(source),hello:null};handshakes.push(value);value.hello=await fixture.hello();if(kind==='worker')assert(value.outcome.rejected);return value;
});}finally{await fixture.close();}}

/** 只创建本运行的四个临时文件；无参数；@returns {Promise<object>} 路径；@throws {*} IO错误，不清其他运行/构建目录。 */
async function artifacts(){const stamp=new Date().toISOString().replace(/[-:]/g,'').replace('T','_').slice(0,15),dir=resolve('.codex_artifacts',stamp,'data');await mkdir(dir,{recursive:true});const files={dir,ca:join(dir,'fixture-ca.pem'),a:join(dir,'a.json'),b:join(dir,'b.json'),bad:join(dir,'bad.json')};await writeFile(files.ca,CERT);await writeFile(files.a,JSON.stringify(profileA));await writeFile(files.b,JSON.stringify(profileB));return files;}

/** 主回归；无参数；@returns {Promise<object>} 可复核证据；@throws {*} 基础设施错误另保留日志，不启动浏览器或Cargo。 */
async function regression(){
  const libraryPath=resolve(option('--library','target/quick-dev/huaibao.dll')),librarySha256=hash(await readFile(libraryPath)),scriptSha256=hash(await readFile(new URL(import.meta.url))),dir=resolve(option('--run-dir','')),files={dir,ca:join(dir,'fixture-ca.pem'),a:join(dir,'a.json'),b:join(dir,'b.json'),bad:join(dir,'bad.json')};
  assert.equal(process.env.SSL_CERT_FILE,files.ca,'CA must be inherited at process startup');
  const {createBrowser}=createRequire(import.meta.url)(resolve('bindings/node/index.js'));
  let browser,http,h2;const fingerprints={};
  try{
    browser=await createBrowser({libraryPath});http=await httpFixture();h2=await h2Fixture();
    /** 每组前后落盘保留真实值，原生abort不能抹掉此前握手/H2证据；脚本摘要只读一次，固定20组IO不进入请求热路径。 */
    checkpoint=async activeCase=>{const output=resolve(option('--output',`doc/evidence/EXTERNAL_EMULATION_20261017_TEST_${args.includes('--baseline')?'BASELINE':'FINAL'}.json`));await writeFile(output,JSON.stringify({collectedAt:new Date().toISOString(),phase:'checkpoint',incomplete:true,activeCase,expectedTotal:20,node:process.version,execPath:process.execPath,libraryPath,librarySha256,scriptSha256,passed:tests.filter(t=>t.status==='PASS').length,failed:tests.filter(t=>t.status==='FAIL').length,tests,handshakes,h2:{sessions:h2.sessions,errors:h2.errors},trust:{source:'startup-inherited SSL_CERT_FILE; no verify bypass'},temporaryFileCount:4})+'\n');};
    const optionsA={baseDir:files.dir,emulation:{file:'a.json'}},optionsB={emulation:{file:files.b}};
    await test('all-46-builtins',async row=>{const accepted=[],rejected=[];for(const version of versions){const emulation=`chrome_${version}`;try{await withPage(browser,{emulation},async page=>{await page.goto(http.url+'/fixture');});accepted.push(emulation);}catch(e){rejected.push({emulation,message:e.message});}}row.value={accepted,rejected};assert.equal(rejected.length,0);return row.value;});
    await test('invalid-source-values',async row=>{const inputs=['chrome_155','chrome_103','Chrome_154','chrome_0154','',154,true,[],{}, {schemaVersion:1,base:'chrome_154'},{file:''},{file:4},{file:files.a,other:true}];row.value=[];for(const emulation of inputs){let rejected=false,message=null;try{await withPage(browser,{emulation},async()=>{});}catch(e){rejected=true;message=e.message;}row.value.push({emulation,rejected,message});}assert(row.value.every(x=>x.rejected));return row.value;});
    await test('trusted-local-successful-h2-builtin145',async()=>withPage(browser,{emulation:'chrome_145'},page=>observeH2(page,h2,'/builtin145')));
    await test('empty-overrides-preserve-builtin145',async()=>{await writeFile(files.bad,JSON.stringify({schemaVersion:1,base:'chrome_145',tls:{},http2:{}}));await browser.refreshAssets();const builtin=await capture(browser,{emulation:'chrome_145'},'builtin145'),file=await capture(browser,{emulation:{file:files.bad}},'empty-file145');assert.deepEqual(file.hello.normalized,builtin.hello.normalized);return {builtin:builtin.hello.fingerprint,file:file.hello.fingerprint};});
    await test('chrome154-real-new-features',async()=>{const result=await capture(browser,{emulation:'chrome_154'},'chrome154');const h=result.hello;assert(grease(h.signatureAlgorithmsWire[0]));assert.deepEqual(h.signatureAlgorithmsWire.slice(1,4),[0x0904,0x0905,0x0906]);const ids=anchors(h);assert(ids.length>0);assert(ids.every((id,i)=>!i||Buffer.compare(ids[i-1],id)<=0));return {fingerprint:h.fingerprint,signatureAlgorithmsWire:h.signatureAlgorithmsWire,trustAnchorIds:ids.map(id=>id.toString('hex'))};});
    await test('external-file-TLS12-exact-overrides',async()=>{const result=await capture(browser,optionsA,'external-A'),h=result.hello;fingerprints.a=h.fingerprint;assert.deepEqual(h.normalized.groups,[23]);assert.deepEqual(h.normalized.signatureAlgorithms,[0x0401]);assert.deepEqual(h.normalized.alpn,['h2']);assert.deepEqual(h.normalized.ciphers.filter(value=>value!==0x00ff&&value!==0x5600),[0xc02f]);assert(!h.cipherSuitesWire.some(grease));assert(!h.wireExtensions.some(grease)&&!h.signatureAlgorithmsWire.some(grease));assert(!h.wireExtensions.includes(65037));assert(!h.normalized.supportedVersions?.includes(0x0304));return h.normalized;});
    await test('external-file-TLS13-trust-and-cipher-order',async()=>{const result=await capture(browser,optionsB,'external-B'),h=result.hello;fingerprints.b=h.fingerprint;assert.deepEqual(h.normalized.ciphers.filter(value=>value!==0x00ff&&value!==0x5600),[0x1302,0x1301]);assert.deepEqual(h.normalized.groups,[29]);assert.deepEqual(h.normalized.signatureAlgorithms,[0x0905,0x0804]);assert.deepEqual(h.normalized.alpn,['h2']);assert.deepEqual(h.normalized.supportedVersions,[0x0304]);assert.deepEqual(anchors(h).map(id=>id.toString('hex')),['2a']);assert.notEqual(fingerprints.a,h.fingerprint);return h.normalized;});
    await test('external-empty-trust-and-independent-signature-GREASE',async()=>{await writeFile(files.bad,JSON.stringify({schemaVersion:1,base:'chrome_154',tls:{greaseEnabled:false,greaseSigalgsEnabled:true,trustAnchors:[],alpnProtocols:['http/1.1']}}));await browser.refreshAssets();const h=(await capture(browser,{emulation:{file:files.bad}},'empty-anchors')).hello;assert.deepEqual(anchors(h),[]);assert.deepEqual(h.normalized.alpn,['http/1.1']);assert(grease(h.signatureAlgorithmsWire[0]));assert(!h.wireExtensions.some(grease)&&!h.cipherSuitesWire.some(grease));return {signatureAlgorithmsWire:h.signatureAlgorithmsWire,alpn:h.normalized.alpn,trustAnchors:[]};});
    await test('trust-anchors-16KiB-real-boundary',async()=>{await writeFile(files.bad,JSON.stringify({schemaVersion:1,base:'chrome_154',tls:{trustAnchors:anchorBoundary,enableEchGrease:false}}));await browser.refreshAssets();const h=(await capture(browser,{emulation:{file:files.bad}},'trust-anchors-boundary')).hello;assert.deepEqual(anchors(h).map(b=>Array.from(b)),Array.from({length:64},(_,i)=>Array(255).fill(i)));assert.equal(Buffer.from(h.extensionBodies[51764],'base64').readUInt16BE(),16384);return {encodedBytes:16384,ids:64,records:h.records,helloBytes:h.rawBytes};});
    await test('external-H2-values-order-and-pseudoheaders',async()=>withPage(browser,optionsA,async page=>{const result=await observeH2(page,h2,'/external-A');checkH2(result,profileA);return result;}));
    await test('external-TLS13-only-successful-h2-response',async()=>withPage(browser,optionsB,async page=>{const result=await observeH2(page,h2,'/external-B-TLS13');assert.equal(result.tlsVersion,'TLSv1.3');assert.equal(result.cipher.standardName,'TLS_AES_256_GCM_SHA384');checkH2(result,profileB);return result;}));
    await test('external-concurrent-content-isolation',async()=>{await writeFile(files.b,JSON.stringify(profileC));await browser.refreshAssets();const second=await createBrowser({libraryPath});let a,b;try{a=await browser.newPage(optionsA);b=await second.newPage(optionsB);const result=await Promise.all([observeH2(a,h2,'/parallel-A'),observeH2(b,h2,'/parallel-B')]);checkH2(result[0],profileA);checkH2(result[1],profileC);assert.equal(result[0].tlsVersion,result[1].tlsVersion);assert.equal(result[0].cipher.name,result[1].cipher.name);assert.notEqual(result[0].session,result[1].session);return result;}finally{await a?.close();await b?.close();await second.close();}});
    await test('same-path-snapshot-refresh-new-page-old-page',async()=>{let oldPage,newPage;try{oldPage=await browser.newPage(optionsA);const before=await observeH2(oldPage,h2,'/snapshot-old');checkH2(before,profileA);await writeFile(files.a,JSON.stringify(profileC));const unrefreshed=await withPage(browser,optionsA,page=>observeH2(page,h2,'/snapshot-unrefreshed'));checkH2(unrefreshed,profileA);await browser.refreshAssets();newPage=await browser.newPage(optionsA);const refreshed=await observeH2(newPage,h2,'/snapshot-refreshed'),oldAgain=await observeH2(oldPage,h2,'/snapshot-old-again');checkH2(refreshed,profileC);checkH2(oldAgain,profileA);assert.equal(refreshed.cipher.name,before.cipher.name);assert.notEqual(refreshed.session,before.session);return {before,unrefreshed,refreshed,oldAgain};}finally{await newPage?.close();await oldPage?.close();await writeFile(files.a,JSON.stringify(profileA));await browser.refreshAssets();}});
    await test('invalid-files-fields-algorithms-encoding-and-limits',async row=>{row.value=[];for(const item of invalidFiles()){await writeFile(files.bad,item.bytes);await browser.refreshAssets();let rejected=false,message=null;try{await withPage(browser,{emulation:{file:files.bad}},async()=>{});}catch(e){rejected=true;message=e.message;}row.value.push({name:item.name,rejected,message});}assert(row.value.every(x=>x.rejected),JSON.stringify(row.value.filter(x=>!x.rejected)));assert.match(row.value.find(x=>x.name==='anchors-too-long').message,/trustAnchors exceeds 16KiB/);return row.value;});
    await test('missing-file-directory-and-failure-not-cached',async()=>{await browser.refreshAssets();await rm(files.bad,{force:true});const failures=[];for(const file of [files.bad,files.dir]){let rejected=false;try{await withPage(browser,{emulation:{file}},async()=>{});}catch(e){rejected=true;failures.push(e.message);}assert(rejected);}await writeFile(files.bad,JSON.stringify(profileB));await withPage(browser,{emulation:{file:files.bad}},async()=>{});return {failures,repairedWithoutRefresh:true};});
    await test('file-exactly-1MiB-accepted',async()=>{await browser.refreshAssets();const text=JSON.stringify({schemaVersion:1,base:'chrome_154'});await writeFile(files.bad,text+' '.repeat(1048576-Buffer.byteLength(text)));await withPage(browser,{emulation:{file:files.bad}},async()=>{});return {bytes:1048576,accepted:true};});
    for(const kind of ['script','iframe','worker'])await test('external-'+kind+'-inherits',async()=>{const result=await inheritance(browser,optionsA,http,kind);assert.equal(result.hello.fingerprint,fingerprints.a);return {outcome:result.outcome,fingerprint:result.hello.fingerprint};});
    await test('external-CONNECT-inherits',async()=>{const result=await capture(browser,optionsA,'external-CONNECT',true);assert.equal(result.hello.fingerprint,fingerprints.a);assert.deepEqual(result.connect,['CONNECT emulation.invalid:443 HTTP/1.1']);return {connect:result.connect,fingerprint:result.hello.fingerprint};});
    return {collectedAt:new Date().toISOString(),phase:'complete',incomplete:false,expectedTotal:20,node:process.version,execPath:process.execPath,libraryPath,librarySha256,baseline:args.includes('--baseline'),passed:tests.filter(t=>t.status==='PASS').length,failed:tests.filter(t=>t.status==='FAIL').length,tests,handshakes,h2:{sessions:h2.sessions,errors:h2.errors},httpRequests:http.requests,temporaryFileCount:4,trust:{source:'startup-inherited SSL_CERT_FILE test CA; system trust unchanged',certificateSha256:hash(CERT)},limits:['Moli dev Core only; no live Chrome oracle','local successful TLS/H2 and ClientHello are separate observations','HPACK reader records field names, skips Huffman values; no full HPACK fidelity claim','iframe error lifecycle and real proxy provider not claimed','no release or external peet probe']};
  }finally{checkpoint=null;await browser?.close();await http?.close();await h2?.close();}
}

/** 启动SUT进程前固定CA环境；无参数；@returns {Promise<number>} 子进程退出码；@throws {*} 启动/IO错误，只清本运行目录，避免Windows独立CRT看不到动态getenv。 */
async function launch(){const files=await artifacts();try{return await new Promise((done,fail)=>{const child=spawn(process.execPath,[fileURLToPath(import.meta.url),...args,'--worker','--run-dir',files.dir],{env:{...process.env,SSL_CERT_FILE:files.ca},stdio:'inherit'});child.once('error',fail);child.once('exit',(code,signal)=>done(code??1));});}finally{const parent=resolve(files.dir,'..');assert(parent.startsWith(resolve('.codex_artifacts')+'/')||parent.startsWith(resolve('.codex_artifacts')+'\\'));await rm(parent,{recursive:true,force:true});}}

try{
  if(!args.includes('--self-test')&&!args.includes('--worker'))process.exitCode=await launch();
  else{
    const self=await toolsSelfTest(),output=resolve(option('--output',`doc/evidence/EXTERNAL_EMULATION_20261017_TEST_${args.includes('--self-test')?'SELFTEST':args.includes('--baseline')?'BASELINE':'FINAL'}.json`));
    const report=args.includes('--self-test')?{collectedAt:new Date().toISOString(),node:process.version,execPath:process.execPath,selfTest:self}:{...(await regression()),selfTest:self};report.scriptSha256=hash(await readFile(new URL(import.meta.url)));await writeFile(output,JSON.stringify(report)+'\n');console.log(JSON.stringify({output,passed:report.passed??15,failed:report.failed??0}));if(report.failed)process.exitCode=1;
  }
}catch(error){console.error(error.stack||String(error));process.exitCode=1;}
