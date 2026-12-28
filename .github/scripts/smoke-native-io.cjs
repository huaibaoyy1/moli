const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const fs = require('node:fs');
const http = require('node:http');
const os = require('node:os');
const path = require('node:path');

/** 启动本机 HTTP 与 WebSocket 回显服务；返回 {port, close}。只处理短于 126 字节的文本帧和关闭帧，够冒烟使用。 */
async function startServer() {
  const sockets = new Set();
  const server = http.createServer((req, res) => { res.setHeader('content-type', req.url.endsWith('.js') ? 'text/javascript' : 'text/html'); res.setHeader('cache-control', 'max-age=600'); res.end(req.url.endsWith('.js') ? 'self.fromNetwork = 1' : '<title>io</title>'); });
  server.on('connection', socket => { sockets.add(socket); socket.on('close', () => sockets.delete(socket)); });
  server.on('upgrade', (req, socket) => {
    const accept = crypto.createHash('sha1').update(req.headers['sec-websocket-key'] + '258EAFA5-E914-47DA-95CA-C5AB0DC85B11').digest('base64');
    socket.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${accept}\r\n\r\n`);
    let pending = Buffer.alloc(0);
    socket.on('error', () => {}).on('data', chunk => {
      pending = Buffer.concat([pending, chunk]);
      while (pending.length >= 6 && pending.length >= 6 + (pending[1] & 127)) {
        const size = pending[1] & 127, mask = pending.subarray(2, 6), body = Buffer.from(pending.subarray(6, 6 + size).map((byte, i) => byte ^ mask[i % 4]));
        const opcode = pending[0] & 15; pending = pending.subarray(6 + size);
        socket.write(Buffer.concat([Buffer.from([128 | opcode, size]), body]));
        if (opcode === 8) return socket.end();
      }
    });
  });
  await new Promise(done => server.listen(0, '127.0.0.1', done));
  return { port: server.address().port, close: () => { for (const socket of sockets) socket.destroy(); server.close(); } };
}

const echo = `(url, text) => new Promise((resolve, reject) => { const ws = new WebSocket(url); let got; ws.onopen = () => ws.send(text); ws.onmessage = event => { got = event.data; ws.close(1000); }; ws.onerror = () => reject(new Error('websocket error')); ws.onclose = () => resolve(got); })`;

/** 覆盖由 libcurl 与 libc 分配、由本库释放的路径；每项对应一次曾经或可能出现的跨分配器释放。 */
const cases = {
  async websocket(browser, port) {
    const page = await browser.newPage();
    await page.goto(`http://127.0.0.1:${port}/`);
    for (let round = 0; round < 20; round++) assert.equal(await page.evaluate(`Promise.all([0, 1, 2, 3, 4].map(i => (${echo})('ws://127.0.0.1:${port}/ws', 'm' + i))).then(all => all.join())`), 'm0,m1,m2,m3,m4');
    assert.equal(await page.evaluate(`(${echo})('ws://127.0.0.1:1/', 'x').catch(error => error.message)`), 'websocket error');
    const source = `(${echo})('ws://127.0.0.1:${port}/ws', 'worker').then(postMessage)`;
    assert.equal(await page.evaluate(`new Promise((resolve, reject) => { const worker = new Worker(URL.createObjectURL(new Blob([${JSON.stringify(source)}]))); worker.onmessage = event => resolve(event.data); worker.onerror = event => reject(new Error(event.message)); })`), 'worker');
    await page.close();
  },
  async resources(browser, port, dir) {
    fs.mkdirSync(path.join(dir, 'local')); fs.writeFileSync(path.join(dir, 'local', 'local.js'), 'self.fromLocal = 1');
    for (let round = 0; round < 3; round++) {
      const page = await browser.newPage({ baseDir: dir, resources: { localDir: 'local', cacheDir: 'cache', reuseUrls: ['*'] } });
      await page.goto(`http://127.0.0.1:${port}/`);
      const load = name => page.evaluate(`new Promise((resolve, reject) => { const script = document.createElement('script'); script.src = '/${name}.js'; script.onload = () => resolve([self.fromLocal, self.fromNetwork].join()); script.onerror = () => reject(new Error('${name}')); document.head.append(script); })`);
      assert.equal(await load('local'), '1,'); assert.equal(await load('network'), '1,1');
      await page.close();
    }
  },
};

/** 用法：node smoke-native-io.cjs <SDK目录> [用例名]；省略用例名时全部执行。失败时退出码非零，原生崩溃由信号体现。 */
async function main([sdk, only]) {
  const { createBrowser } = require(path.resolve(sdk)), server = await startServer(), dir = fs.mkdtempSync(path.join(os.tmpdir(), 'moli-io-'));
  try {
    for (const [name, run] of Object.entries(cases)) {
      if (only && name !== only) continue;
      fs.writeSync(1, `[native-io] ${name}\n`);
      const browser = await createBrowser();
      try { await run(browser, server.port, dir); } finally { await browser.close(); }
      fs.writeSync(1, `[native-io] ${name} ok\n`);
    }
  } finally { server.close(); fs.rmSync(dir, { recursive: true, force: true }); }
}
main(process.argv.slice(2)).catch(error => { console.error(error); process.exitCode = 1; });
