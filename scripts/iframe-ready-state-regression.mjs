import assert from 'node:assert/strict';
import { execFile } from 'node:child_process';
import { once } from 'node:events';
import { createServer } from 'node:http';
import { resolve } from 'node:path';
import { promisify } from 'node:util';

const executable = resolve(process.argv[2] ?? 'target/quick-dev/moli.exe');
const childMarkup = `<!doctype html><head><script>
  window.steps = [];
  window.record = label => {
    const mount = document.getElementById('mount');
    steps.push([label, document.readyState, !!document.body, !!mount]);
    if (mount) mount.appendChild(document.createElement('span'));
  };
  document.addEventListener('readystatechange', () => steps.push(['readystatechange', document.readyState]));
  document.addEventListener('DOMContentLoaded', () => record('dcl'));
  window.addEventListener('load', () => record('load'));
  record('head-inline');
</script><script src="/head-external.js"></script><script defer src="/defer.js"></script></head>
<body><div id="mount"></div><script>record('body-inline');</script><script src="/body-external.js"></script></body>`;
const srcdoc = childMarkup.replaceAll('&', '&amp;').replaceAll('"', '&quot;');

// 本地 HTTP 与 srcdoc 共用脚本，覆盖子文档提交及后续就绪事件。
const server = createServer((request, response) => {
  switch (request.url) {
    case '/':
      response.setHeader('Content-Type', 'text/html; charset=utf-8');
      response.end(`<!doctype html><iframe id="remote" src="/child"></iframe><iframe id="inline" srcdoc="${srcdoc}"></iframe>`);
      break;
    case '/child':
      response.setHeader('Content-Type', 'text/html; charset=utf-8');
      response.end(childMarkup);
      break;
    case '/head-external.js':
    case '/body-external.js':
    case '/defer.js':
      response.setHeader('Content-Type', 'text/javascript; charset=utf-8');
      response.end(`record(${JSON.stringify(request.url.slice(1, -3))});`);
      break;
    default:
      response.writeHead(404).end();
  }
});

server.listen(0, '127.0.0.1');
try {
  await once(server, 'listening');
  const url = `http://127.0.0.1:${server.address().port}/`;
  const expression = `['remote','inline'].map(id=>{const w=document.getElementById(id).contentWindow;return {id,steps:w.steps,appended:w.document.querySelectorAll('#mount span').length}})`;
  const { stdout } = await promisify(execFile)(executable, ['fetch', url, '--wait', 'load', '--timeout', '8000', '--eval', expression], { timeout: 15000 });
  const observed = JSON.parse(stdout);
  const expected = [
    ['head-inline', 'loading', false, false],
    ['head-external', 'loading', false, false],
    ['body-inline', 'loading', true, true],
    ['body-external', 'loading', true, true],
    ['readystatechange', 'interactive'],
    ['defer', 'interactive', true, true],
    ['dcl', 'interactive', true, true],
    ['readystatechange', 'complete'],
    ['load', 'complete', true, true],
  ];
  console.log(JSON.stringify(observed));
  assert.deepEqual(observed, ['remote', 'inline'].map(id => ({ id, steps: expected, appended: 5 })));
} finally {
  server.closeAllConnections();
  server.close();
}
