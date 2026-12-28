import { createServer } from 'node:http';
import { once } from 'node:events';
import { mkdtemp, readdir, readFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { resolve } from 'node:path';
import { spawn } from 'node:child_process';

/** 申请本地空闲端口；无参数，返回端口，监听错误拒绝；只给本轮自建fixture使用。 */
async function freePort() { const server = createServer(); server.listen(0, '127.0.0.1'); await once(server, 'listening'); const port = server.address().port; await new Promise(done => server.close(done)); return port; }

/** 读取自建Moli服务的版本端点；参数为端口，返回版本JSON，超时或服务退出抛错；不连接用户浏览器。 */
async function waitVersion(port, child) { for (let i = 0; i < 80; i++) { if (child.exitCode !== null) throw Error('Moli exited before trace fixture became ready'); try { const response = await fetch(`http://127.0.0.1:${port}/json/version`, {signal: AbortSignal.timeout(400)}); if (response.ok) return response.json(); } catch {} await new Promise(done => setTimeout(done, 100)); } throw Error('Moli trace fixture startup timeout'); }

const root = resolve('.'), exe = resolve(process.env.MOLI_TRACE_EXE ?? 'target/quick-dev/moli.exe'), work = await mkdtemp(resolve(tmpdir(), 'moli-webidl-trace-')), port = await freePort(), server = createServer((request, response) => { response.setHeader('content-type', 'text/html'); response.end('<!doctype html><body>trace fixture</body>'); });
server.listen(0, '127.0.0.1'); await once(server, 'listening'); const pagePort = server.address().port;
const child = spawn(exe, ['serve', '--port', String(port), '--trace', '1', '--trace_stack', 'top'], {cwd: work, windowsHide: true, stdio: ['ignore', 'ignore', 'pipe']}); let stderr = ''; child.stderr.on('data', chunk => { stderr += chunk.toString(); });
let cdp, target;
try {
  const version = await waitVersion(port, child); const {Cdp} = await import('./quick-page.mjs'); cdp = await Cdp.connect(version.webSocketDebuggerUrl, 10000);
  target = await cdp.send('Target.createTarget', {url: `http://127.0.0.1:${pagePort}/`}); const attached = await cdp.send('Target.attachToTarget', {targetId: target.targetId, flatten: true});
  const send = (method, params = {}) => cdp.send(method, params, attached.sessionId); await send('Runtime.enable'); await send('Page.enable'); await send('Page.navigate', {url: `http://127.0.0.1:${pagePort}/`});
  const expression = `(()=>{const rows=[];rows.push(typeof navigator.userAgent);rows.push(typeof navigator.appName);rows.push(typeof matchMedia('(min-width: 1px)').matches);try{Navigator.prototype.adAuctionComponents()}catch(error){rows.push(error.name)}try{Object.getOwnPropertyDescriptor(Navigator.prototype,'userAgent').get.call({})}catch(error){rows.push(error.name)}try{Object.getOwnPropertyDescriptor(HTMLCanvasElement.prototype,'width').set.call({},1)}catch(error){rows.push(error.name)}try{matchMedia(Symbol())}catch(error){rows.push(error.name)}fetch([1,2]).catch(()=>{});fetch(${JSON.stringify(`http://127.0.0.1:${pagePort}/resource`)}).catch(()=>{});return rows})()\n//# sourceURL=webidl-trace-regression.js`;
  const result = await send('Runtime.evaluate', {expression, returnByValue: true, awaitPromise: true}); if (result.exceptionDetails) throw Error(`fixture evaluate failed: ${JSON.stringify(result.exceptionDetails)}`); if (!Array.isArray(result.result.value) || result.result.value.slice(0, 3).join(',') !== 'string,string,boolean' || result.result.value.filter(value => value === 'TypeError').length < 4) throw Error(`unexpected fixture values: ${JSON.stringify(result.result.value)}`); const consoleResult = await send('Runtime.evaluate', {expression: "matchMedia('123')"}); if (consoleResult.exceptionDetails) throw Error(`console fixture evaluate failed: ${JSON.stringify(consoleResult.exceptionDetails)}`);
} finally { if (target && cdp) await cdp.send('Target.closeTarget', {targetId: target.targetId}).catch(() => {}); if (cdp) cdp.socket.close(); child.kill(); await new Promise(done => child.once('exit', done)); await new Promise(done => server.close(done)); }
const files = (await readdir(work)).filter(name => name.startsWith('moli-webidl-') && name.endsWith('.log')).sort();
if (!files.length) throw Error(`no trace files created; stderr=${stderr.slice(-1000)}`);
// 每行都必须是合法 JSON，解析失败直接抛错。
const lines = (await Promise.all(files.map(file => readFile(resolve(work, file), 'utf8')))).join('').trim().split(/\r?\n/).filter(Boolean).map(line => JSON.parse(line));
const need = (label, test) => { if (!lines.some(test)) throw Error(`missing ${label}`); };
const operation = name => row => row.operation === name;
need('call event', row => row.event === 'call');
need('navigator getter event', operation('Navigator.userAgent'));
need('navigator appName getter event', operation('Navigator.appName'));
need('fetch event', operation('Window.fetch'));
need('concrete matchMedia argument and result', row => row.operation === 'Window.matchMedia' && row.args[0] === '"(min-width: 1px)"' && row.result.startsWith('MediaQueryList') && row.by === 'native');
need('console argument value', row => row.args?.[0] === '"123"');
need('array argument summary', row => row.args?.[0] === 'Array(2)');
need('caught WebIDL exception with its text', row => row.status === 'threw' && /^TypeError: /.test(row.error));
need('setter illegal receiver result', row => row.operation === 'HTMLCanvasElement.width' && row.status === 'illegal_receiver' && /^TypeError: /.test(row.error));
need('source stack marker', row => row.source.includes('@webidl-trace-regression.js:'));
need('realm of the page', row => /^Window#/.test(row.realm));
if (lines.some(row => JSON.stringify(row).includes('\\u001b'))) throw Error('ANSI escape sequence found in trace file');
const result = {at: new Date().toISOString(), role: 'Moli quick-dev SUT; self-started service only', command: 'moli serve --trace 1 --trace_stack top', files, lines: lines.length, checks: ['trace file in service cwd', 'single call events', 'navigator userAgent/appName getters', 'HTMLCanvasElement.width setter illegal receiver', 'matchMedia', 'fetch', 'concrete argument values', 'array argument summary', 'MediaQueryList result summary', 'caught WebIDL exception', 'source stack marker', 'illegal receiver fixture', 'valid JSON lines without ANSI', 'realm'], complete: true}; console.log(JSON.stringify(result)); await rm(work, {recursive: true, force: true});
