import { createServer } from 'node:http';
import { setTimeout as delay } from 'node:timers/promises';

const port = Number(process.argv[2] ?? '8769');
if (!Number.isSafeInteger(port) || port < 1 || port > 65534) throw Error('端口须为 1..65534 的整数');
const other = 'http://127.0.0.1:' + (port + 1);

/** 提供受控本地 HTTP 场景。request/response 为 Node 的请求响应；错误归本地服务，无公网请求。 */
async function fixture(request, response) {
  const path = new URL(request.url, 'http://fixture').pathname;
  response.setHeader('Cache-Control', 'no-store');
  response.setHeader('Access-Control-Allow-Origin', '*');
  if (path === '/') {
    response.setHeader('Content-Type', 'text/html; charset=utf-8');
    response.end(`<meta charset="utf-8"><title>Network timing fixture</title><script>globalThis.networkTimingOther=${JSON.stringify(other)}</script>`);
  } else if (path === '/slow') {
    response.removeHeader('Access-Control-Allow-Origin');
    await delay(50);
    response.setHeader('Content-Type', 'text/plain; charset=utf-8');
    response.write('head');
    await delay(80);
    response.end('tail');
  } else if (path === '/redirect') {
    response.writeHead(302, { Location: '/quick' });
    response.end();
  } else if (path === '/disconnect') {
    request.socket.destroy();
  } else if (path === '/encoding') {
    response.end(request.headers['accept-encoding'] ?? '');
  } else {
    response.setHeader('Content-Type', 'text/plain');
    response.end('ready');
  }
}

const servers = [createServer(fixture), createServer(fixture)];
try {
  for (const [i, server] of servers.entries()) {
    await new Promise((done, reject) => { server.once('error', reject); server.listen(port + i, '127.0.0.1', done); });
  }
  console.log(`http://127.0.0.1:${port}/`);
} catch (error) {
  for (const server of servers) server.close();
  throw error;
}
