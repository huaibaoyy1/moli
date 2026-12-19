/**
 * 抓取浏览器 TLS ClientHello 并解析关键字段（不完成握手）。
 * 用法：
 *   node scripts/gc-bench/tls-hello-capture.cjs firefox <输出.json> <firefox可执行文件>
 *   node scripts/gc-bench/tls-hello-capture.cjs chrome <输出.json> <chrome可执行文件>
 *   node scripts/gc-bench/tls-hello-capture.cjs moli <输出.json> <SDK目录>
 * 裸 TCP 服务器读取第一个 TLS 记录后关闭连接；输出套件、扩展顺序、曲线、签名算法、ALPN、
 * 支持的版本、key_share 组与 JA3 文本（GREASE 值统一记为 "GREASE"）。
 */
const net = require('node:net');
const fs = require('node:fs');
const os = require('node:os');
const {join, resolve} = require('node:path');
const {spawn} = require('node:child_process');

const [engine, outFile, extra] = process.argv.slice(2);
const isGrease = v => (v & 0x0f0f) === 0x0a0a && (v >> 8) === (v & 0xff);
const g = v => isGrease(v) ? 'GREASE' : v;

/** 解析 ClientHello 握手消息；buf 为完整 TLS 记录，返回字段对象，格式异常时抛错。 */
function parse(buf) {
  if (buf[0] !== 0x16) throw new Error('not a TLS handshake record');
  let p = 5; if (buf[p] !== 0x01) throw new Error('not ClientHello');
  p += 4; const legacyVersion = buf.readUInt16BE(p); p += 2 + 32;
  p += 1 + buf[p];
  const cipherLen = buf.readUInt16BE(p); p += 2;
  const ciphers = []; for (let i = 0; i < cipherLen; i += 2) ciphers.push(g(buf.readUInt16BE(p + i))); p += cipherLen;
  p += 1 + buf[p];
  const extEnd = p + 2 + buf.readUInt16BE(p); p += 2;
  const extensions = [], detail = {};
  while (p < extEnd) {
    const type = buf.readUInt16BE(p), len = buf.readUInt16BE(p + 2), body = buf.subarray(p + 4, p + 4 + len); p += 4 + len;
    extensions.push(g(type));
    if (type === 10) { const n = body.readUInt16BE(0); detail.groups = []; for (let i = 2; i < 2 + n; i += 2) detail.groups.push(g(body.readUInt16BE(i))); }
    if (type === 13) { const n = body.readUInt16BE(0); detail.sigalgs = []; for (let i = 2; i < 2 + n; i += 2) detail.sigalgs.push(body.readUInt16BE(i)); }
    if (type === 16) { detail.alpn = []; for (let i = 2; i < body.length;) { const l = body[i]; detail.alpn.push(body.subarray(i + 1, i + 1 + l).toString()); i += 1 + l; } }
    if (type === 43) { detail.versions = []; for (let i = 1; i < 1 + body[0]; i += 2) detail.versions.push(g(body.readUInt16BE(i))); }
    if (type === 51) { detail.keyShares = []; for (let i = 2; i < body.length;) { const grp = body.readUInt16BE(i), l = body.readUInt16BE(i + 2); detail.keyShares.push({group: g(grp), bytes: l}); i += 4 + l; } }
    if (type === 11) detail.pointFormats = [...body.subarray(1, 1 + body[0])];
    if (type === 28) detail.recordSizeLimit = body.readUInt16BE(0);
    if (type === 34) { detail.delegatedCredentialSigalgs = []; const n = body.readUInt16BE(0); for (let i = 2; i < 2 + n; i += 2) detail.delegatedCredentialSigalgs.push(body.readUInt16BE(i)); }
    if (type === 27) { detail.certCompression = []; for (let i = 1; i < 1 + body[0]; i += 2) detail.certCompression.push(body.readUInt16BE(i)); }
  }
  const strip = a => (a || []).filter(v => v !== 'GREASE').join('-');
  const ja3 = [legacyVersion, strip(ciphers), strip(extensions), strip(detail.groups), (detail.pointFormats || []).join('-')].join(',');
  return {legacyVersion, ciphers, extensions, ...detail, ja3};
}

(async () => {
  let resolveHello; const hello = new Promise(r => { resolveHello = r; });
  const server = net.createServer(socket => {
    let data = Buffer.alloc(0);
    socket.on('data', chunk => {
      data = Buffer.concat([data, chunk]);
      if (data.length >= 5 && data.length >= 5 + data.readUInt16BE(3)) { resolveHello(data.subarray(0, 5 + data.readUInt16BE(3))); socket.destroy(); }
    });
    socket.on('error', () => {});
  });
  await new Promise(r => server.listen(0, '127.0.0.1', r));
  const url = `https://localhost:${server.address().port}/`;
  let cleanup = async () => {};
  if (engine === 'firefox') {
    const profile = fs.mkdtempSync(join(os.tmpdir(), 'ff-tls-'));
    fs.writeFileSync(join(profile, 'user.js'), 'user_pref("app.update.auto", false);\nuser_pref("datareporting.policy.dataSubmissionEnabled", false);\n');
    const child = spawn(extra, ['--headless', '--no-remote', '--new-instance', '--profile', profile, url], {stdio: 'ignore'});
    cleanup = async () => { child.kill('SIGTERM'); await new Promise(r => setTimeout(r, 1500)); fs.rmSync(profile, {recursive: true, force: true}); };
  } else if (engine === 'chrome') {
    const profile = fs.mkdtempSync(join(os.tmpdir(), 'cr-tls-'));
    const child = spawn(extra, [...(process.env.CHROME_HEADED ? [] : ['--headless=new']), ...(process.env.CHROME_ARGS ?? '--disable-field-trial-config').split(' ').filter(Boolean), '--no-sandbox', '--no-first-run', '--disable-background-networking', '--disable-component-update', `--user-data-dir=${profile}`, url], {stdio: 'ignore'});
    cleanup = async () => { child.kill('SIGTERM'); await new Promise(r => setTimeout(r, 1500)); fs.rmSync(profile, {recursive: true, force: true, maxRetries: 5, retryDelay: 200}); };
  } else if (engine === 'moli') {
    const browser = await require(resolve(extra)).createBrowser();
    const page = await browser.newPage();
    page.goto(url).catch(() => {});
    cleanup = () => browser.close();
  } else throw new Error('engine must be firefox, chrome or moli');
  try {
    const raw = await Promise.race([hello, new Promise((_, reject) => setTimeout(() => reject(new Error('no ClientHello within 60s')), 60000))]);
    const parsed = parse(raw);
    fs.writeFileSync(outFile, JSON.stringify({engine, collectedAt: new Date().toISOString(), ...parsed}, null, 1));
    console.log(`${engine}: ${parsed.ciphers.length} ciphers, ${parsed.extensions.length} extensions, alpn=${parsed.alpn}, ja3=${parsed.ja3.slice(0, 80)}…`);
  } finally { await cleanup(); server.close(); }
  process.exit(0); // 浏览器残留连接与超时计时器会拖住进程，结果已落盘可直接退出
})().catch(error => { console.error('FATAL', error.message); process.exit(1); });
