import { readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { fileURLToPath } from 'node:url';

/** 启动独占本地回归服务；port默认随机，返回URL及异步close；监听/I/O失败传播，仅服务固定fixture，不映射用户目录。 */
export async function startFixture(port = 0) {
  const server = createServer(async (request, response) => {
    if (request.url?.split('?')[0] === '/worker-ownership-probe-sw.js') {
      try {
        const body = await readFile(new URL('./worker-ownership-probe-sw.js', import.meta.url));
        response.writeHead(200, { 'Content-Type': 'application/javascript; charset=utf-8', 'Cache-Control': 'no-store', 'Service-Worker-Allowed': '/' });
        response.end(body);
      } catch { response.writeHead(404); response.end('fixture unavailable'); }
      return;
    }
    response.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8', 'Cache-Control': 'no-store' });
    response.end('<!doctype html><title>Moli API ownership fixture</title><body><div id="target">fixture</div></body>');
  });
  await new Promise((done, fail) => { server.once('error', fail); server.listen(port, '127.0.0.1', done); });
  const url = `http://127.0.0.1:${server.address().port}/`;
  return { url, close: () => new Promise((done, fail) => { server.close(error => error ? fail(error) : done()); server.closeAllConnections(); }) };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const fixture = await startFixture(17859);
  console.log(`fixture ${fixture.url}`);
  process.once('SIGINT', () => { fixture.close().then(() => process.exit(0), () => process.exit(1)); });
}
