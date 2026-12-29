/**
 * 检查有没有浏览器接口不进日志：node scripts/trace-coverage.mjs <开发版 moli>
 *
 * 页面里把每个接口都用错误的 `this` 试一次（只会报错，不会真的执行），再看日志里有没有对应记录。
 * 漏记时列出名字，退出码为 1。改了绑定方式或新增接口后运行。
 */
import {spawn} from 'node:child_process';
import {once} from 'node:events';
import {mkdtempSync, readdirSync, rmSync} from 'node:fs';
import {createServer} from 'node:http';
import {tmpdir} from 'node:os';
import {join, resolve} from 'node:path';
import {setTimeout as delay} from 'node:timers/promises';
import {rows} from './trace-lib.mjs';

const exe = process.argv[2]; if (!exe) { console.error('用法见文件头'); process.exit(2); }
/** 每次试探前读一次元素作标记，日志按标记分段。 */
const page = `<!doctype html><script>
const language = new Set('Object Function Array Number Boolean String Symbol Date Promise RegExp Error AggregateError EvalError RangeError ReferenceError SyntaxError TypeError URIError SuppressedError ArrayBuffer SharedArrayBuffer Uint8Array Int8Array Uint16Array Int16Array Uint32Array Int32Array Float16Array Float32Array Float64Array Uint8ClampedArray BigUint64Array BigInt64Array DataView Map BigInt Set WeakMap WeakSet WeakRef Proxy FinalizationRegistry Iterator DisposableStack AsyncDisposableStack huaibao'.split(' '));
const builtin = new Set(Reflect.ownKeys(Array.prototype).map(key => Array.prototype[key]));
const get = document.getElementById.bind(document), mark = name => get('MARK ' + name), bad = {}, seen = new Set();
const attempt = (name, run) => { mark(name); try { const value = run(); value?.catch?.(() => {}); } catch {} };
for (const name of Object.getOwnPropertyNames(window)) {
  if (language.has(name) || !/^[A-Z]/.test(name)) continue; const type = window[name]; if (typeof type !== 'function' || !type.prototype || seen.has(type)) continue; seen.add(type);
  attempt(name + ' 构造', () => type());
  for (const key of Reflect.ownKeys(type.prototype)) {
    if (key === 'constructor') continue; const own = Object.getOwnPropertyDescriptor(type.prototype, key), label = name + '.' + String(key);
    if (own.get) attempt(label + ' 读', () => own.get.call(bad)); if (own.set) attempt(label + ' 写', () => own.set.call(bad, 1));
    // 列表的遍历方法与 Array 是同一个函数，由 V8 自带，不算浏览器接口。
    if (typeof own.value === 'function' && !builtin.has(own.value)) attempt(label + ' 调用', () => own.value.call(bad));
  }
}
mark('结束'); document.title = 'ok';
</script>`;
const web = createServer((request, response) => { response.setHeader('content-type', 'text/html; charset=utf-8'); response.end(request.url === '/' ? page : ''); });
const listen = async server => { server.listen(0, '127.0.0.1'); await once(server, 'listening'); return server.address().port; };
const root = mkdtempSync(join(tmpdir(), 'moli-coverage-')), port = await listen(web), probe = createServer(), free = await listen(probe); probe.close(); await once(probe, 'close');
const child = spawn(resolve(exe), ['serve', '--host', '127.0.0.1', '--port', String(free), '--http-no-proxy', '*', '--trace', '1', '--trace_calls', '1'], {cwd: root, stdio: 'ignore', windowsHide: true}), exited = once(child, 'exit');
const call = async (method, path, body) => (await (await fetch(`http://127.0.0.1:${free}${path}`, {method, headers: {'content-type': 'application/json'}, body: body && JSON.stringify(body), signal: AbortSignal.timeout(40000)})).json()).value;
let code = 1;
try {
  let session; for (let i = 0; i < 100 && !session; i++) { session = await call('POST', '/session', {capabilities: {alwaysMatch: {browserName: 'moli'}}}).then(value => value.sessionId, () => undefined); if (!session) await delay(100); }
  await call('POST', `/session/${session}/url`, {url: `http://127.0.0.1:${port}/`}); let title; for (let i = 0; i < 400 && title !== 'ok'; i++) { title = await call('GET', `/session/${session}/title`); await delay(100); }
  if (title !== 'ok') throw Error('试探页面没有跑完'); await call('DELETE', `/session/${session}`);
  const missed = []; let current = null, found = false, total = 0;
  for (const name of readdirSync(root)) for await (const row of rows(join(root, name))) {
    if (row.k !== 'native') continue; const label = /^"MARK ([^]*)"$/.exec(row.args?.[0] ?? '')?.[1];
    if (label) { if (current && !found) missed.push(current); current = label === '结束' ? null : label; found = false; if (current) total++; } else if (row.source) found = true;
  }
  const groups = {}; for (const item of missed) (groups[item.split(/[. ]/)[0]] ??= []).push(item.replace(/^[^. ]+[. ]/, ''));
  for (const [name, items] of Object.entries(groups)) console.log(`${name}：${items.join('、')}`); console.log(`试探 ${total} 个接口成员，没有进日志 ${missed.length} 个`); code = missed.length || !total ? 1 : 0;
} finally { child.kill(); await exited; web.close(); rmSync(root, {recursive: true, force: true, maxRetries: 10, retryDelay: 200}); }
process.exit(code);
