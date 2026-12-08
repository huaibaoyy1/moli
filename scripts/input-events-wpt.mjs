import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fork, spawn } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { createHash } from 'node:crypto';
import { startMoli, createNativeDriver, vendorSource } from './input-events-wpt-driver.mjs';
const here = fileURLToPath(import.meta.url);
const root = path.resolve(path.dirname(here), '..');
const fixtureDir = path.join(root, 'doc/references/wpt-input-events');
const manifestPath = path.join(fixtureDir, 'manifest.json');
const testNames = ['PASS', 'FAIL', 'TIMEOUT', 'NOTRUN', 'PRECONDITION_FAILED'];
const harnessNames = ['OK', 'ERROR', 'TIMEOUT', 'PRECONDITION_FAILED'];
const serverCode = String.raw`
import sys, types, json, zipfile, threading, time, hashlib, mimetypes, base64
from pathlib import Path
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import urlsplit, parse_qs, unquote
root = Path(sys.argv[1])
sys.path.insert(0, str(root / 'moli-benchmark'))
package = types.ModuleType('moli_benchmark.wpt_cross')
package.__path__ = [str(root / 'moli-benchmark/moli_benchmark/wpt_cross')]
sys.modules[package.__name__] = package
from moli_benchmark.wpt_cross.server import _substitute_wpt_template_variables, _pipe_trickle_delay_seconds, _pipe_response_header_operations, _pipe_response_status, _bench_report_bridge
archive = zipfile.ZipFile(sys.argv[2])
manifest = json.loads(Path(sys.argv[3]).read_text(encoding='utf-8'))
for entry in manifest['entries']:
    if hashlib.sha256(archive.read(entry['path'])).hexdigest() != entry['sha256']:
        raise ValueError('upstream entry hash mismatch: ' + entry['path'])
vendor = base64.b64decode(sys.argv[4])
driver_requests = {}
next_driver_id = 0
lock = threading.Lock()
def emit(value):
    """串行输出事件；参数是JSON字典，无返回值，写管道错误使服务器失败，禁止混入访问日志。"""
    with lock:
        print(json.dumps(value, ensure_ascii=True), flush=True)
class Handler(BaseHTTPRequestHandler):
    def allowed_host(self):
        """只接受固定WPT主机和本次端口；无参数，返回bool，非法URL拒绝，不向外部网络转发。"""
        try:
            target = urlsplit(self.path if self.path.startswith('http://') else 'http://' + self.headers.get('Host', ''))
            return target.hostname in ('web-platform.test', 'localhost', 'alt.localhost', 'www.localhost', '127.0.0.1') and target.port == self.server.server_port
        except ValueError:
            return False
    def log_message(self, format, *args):
        """禁用默认访问日志；参数沿用HTTP服务器接口，无返回值；请求证据由JSON事件记录。"""
        pass
    def do_POST(self):
        """接收报告桥结果；无参数/返回，非法路径或超限JSON返回错误，不解释测试断言。"""
        if not self.allowed_host() or urlsplit(self.path).path not in ('/__bench__/result', '/__moli_wpt_driver__'):
            self.send_error(404)
            return
        size = int(self.headers.get('Content-Length', '0'))
        if size < 0 or size > 1024 * 1024:
            self.send_error(413)
            return
        try:
            value = json.loads(self.rfile.read(size))
        except (ValueError, UnicodeError):
            self.send_error(400)
            return
        if urlsplit(self.path).path == '/__moli_wpt_driver__':
            global next_driver_id
            with lock:
                next_driver_id += 1
                identity = next_driver_id
                signal = threading.Event()
                holder = {'signal': signal}
                driver_requests[identity] = holder
            emit({'event': 'driver', 'id': identity, 'request': value})
            if not signal.wait(25):
                reply = {'error': 'native driver host timeout'}
            else:
                reply = holder['reply']
            with lock:
                driver_requests.pop(identity, None)
            data = json.dumps(reply).encode()
        else:
            emit({'event': 'result', 'payload': value})
            data = b'{}'
        self.send_response(200)
        self.send_header('Content-Type', 'application/json')
        self.send_header('Content-Length', str(len(data)))
        self.end_headers()
        try:
            self.wfile.write(data)
        except (BrokenPipeError, ConnectionResetError):
            pass
    def do_GET(self):
        """从zip提供原样资源；无参数/返回，仅复用已声明模板/pipe/redirect适配，未知资源返回404。"""
        if not self.allowed_host():
            self.send_error(403)
            return
        parsed = urlsplit(self.path)
        name = unquote(parsed.path).lstrip('/')
        headers = []
        status = 200
        delay = _pipe_trickle_delay_seconds(parsed.query)
        try:
            if name == 'common/redirect.py':
                query = parse_qs(parsed.query)
                status = int(query.get('status', ['302'])[0])
                if status not in (301, 302, 303, 307, 308):
                    raise ValueError('unsupported redirect status')
                headers.append(('Location', query['location'][0]))
                body = b''
                mime = 'text/plain'
            elif name == 'resources/testdriver-vendor.js':
                body = vendor
                mime = 'application/javascript'
            elif name == 'resources/testharnessreport.js':
                body = _bench_report_bridge(1.0)
                mime = 'application/javascript'
            else:
                body = archive.read(name)
                mime = mimetypes.guess_type(name)[0] or 'application/octet-stream'
                if '.sub.' in name:
                    body = _substitute_wpt_template_variables(body, port=self.server.server_port, query=parsed.query, request_path=parsed.path, request_hostname=self.headers.get('Host', 'localhost').split(':')[0], primary_hostname='localhost', request_headers=dict(self.headers))
            for key, value, append in _pipe_response_header_operations(parsed.query):
                if not append:
                    headers = [(k, v) for k, v in headers if k.lower() != key.lower()]
                headers.append((key, value))
            status = _pipe_response_status(parsed.query) or status
        except KeyError:
            self.send_error(404)
            emit({'event': 'request', 'path': self.path, 'status': 404})
            return
        except (ValueError, UnicodeError) as error:
            self.send_error(400, str(error))
            return
        if delay:
            time.sleep(delay)
        self.send_response(status)
        self.send_header('Content-Type', mime)
        self.send_header('Content-Length', str(len(body)))
        for key, value in headers:
            self.send_header(key, value)
        self.end_headers()
        try:
            self.wfile.write(body)
        except (BrokenPipeError, ConnectionResetError):
            pass
        emit({'event': 'request', 'host': self.headers.get('Host'), 'path': self.path, 'status': status, 'delaySeconds': delay, 'headers': headers})
class Server(ThreadingHTTPServer):
    daemon_threads = True
server = Server(('127.0.0.1', 0), Handler)
threading.Thread(target=server.serve_forever, daemon=True).start()
emit({'event': 'ready', 'baseUrl': 'http://web-platform.test:' + str(server.server_port), 'transportUrl': 'http://127.0.0.1:' + str(server.server_port), 'hostMapping': {'A': 'localhost', 'B': 'alt.localhost', 'C': 'www.localhost'}, 'adapter': 'archive-only loopback HTTP forward proxy; original URL/Host retained', 'reportBridgeSha256': hashlib.sha256(_bench_report_bridge(1.0)).hexdigest(), 'entryHashesVerified': len(manifest['entries'])})
try:
    for line in sys.stdin:
        reply = json.loads(line)
        with lock:
            holder = driver_requests.get(reply['id'])
            if holder:
                holder['reply'] = reply['reply']
                holder['signal'].set()
finally:
    server.shutdown()
    server.server_close()
    archive.close()
`;

/** 解析专项参数；@param {string[]} argv 命令行；@returns {object} 配置；@throws {Error} 缺值或未知参数，不启动任何浏览器。 */
function options(argv) {
  const out = { exe: path.join(root, 'target/quick-dev/moli.exe'), output: null, label: 'baseline', timeoutMs: 30000, python: 'python', case: null, worker: false, selfTest: false, url: null, proxy: null };
  for (let i = 0; i < argv.length; i++) {
    const key = argv[i];
    if (key === '--worker') out.worker = true;
    else if (key === '--self-test') out.selfTest = true;
    else if (key === '--help') { console.log('node scripts/input-events-wpt.mjs --label baseline|final --output FILE [--case NAME] [--exe PATH] [--self-test]'); process.exit(0); }
    else {
      const name = { '--exe': 'exe', '--output': 'output', '--label': 'label', '--timeout-ms': 'timeoutMs', '--python': 'python', '--case': 'case', '--url': 'url', '--proxy': 'proxy' }[key];
      if (!name || ++i >= argv.length) throw new Error(`Invalid argument ${key}`);
      out[name] = name === 'timeoutMs' ? Number(argv[i]) : argv[i];
    }
  }
  if (!Number.isSafeInteger(out.timeoutMs) || out.timeoutMs < 100) throw new Error('timeout-ms must be >=100');
  return out;
}

/** 计算证据摘要；@param {Buffer|string} bytes 输入；@returns {string} SHA256；无预期错误，不执行额外IO。 */
const sha = bytes => createHash('sha256').update(bytes).digest('hex');

/** 分类保留原始子测；@param {object|null} payload 原样testharness报告；@param {object} context 宿主事实；@returns {object} 分类；无完成回调不能通过。 */
function classify(payload, context = {}) {
  const tests = (payload?.tests ?? []).map(test => ({ ...test, statusName: testNames[test.status] ?? 'UNKNOWN' }));
  const completed = payload?.source === 'completion-callback';
  const classification = context.infrastructureError ? 'infrastructure-error' : !completed || payload?.harness?.status === 2 ? 'timeout' : payload.harness.status !== 0 ? 'harness-error' : !tests.length ? 'infrastructure-error' : tests.some(t => [2, 3].includes(t.status)) ? 'timeout' : tests.some(t => t.status !== 0) ? 'assertion-failure' : 'pass';
  return { classification, harness: { ...(payload?.harness ?? {}), statusName: harnessNames[payload?.harness?.status] ?? 'UNKNOWN', completed, source: payload?.source ?? null }, tests, ...context };
}

/** 安装只读输入观察；所有字段来自真实事件，不更改标准方法、几何或派发结果。 */
const observeSource = `(() => { const out=[]; globalThis.__moliWptInputEvents=out; for(const type of ['mousemove','mousedown','mouseup','click','auxclick','dblclick','pointermove','pointerdown','pointerup','keydown','keypress','keyup','beforeinput','input'])document.addEventListener(type,e=>{if(out.length>=2000)return;const r={type:e.type,constructor:e.constructor.name,own:Object.getOwnPropertyNames(e),target:e.target?.id||e.target?.tagName,viewIsWindow:e.view===window};for(const k of ['isTrusted','clientX','clientY','screenX','screenY','pageX','pageY','offsetX','offsetY','layerX','layerY','movementX','movementY','button','buttons','which','detail','pointerId','pointerType','key','code','location','keyCode','charCode','ctrlKey','altKey','shiftKey','metaKey'])try{r[k]=e[k]}catch(error){r[k]={error:String(error)}};try{r.sourceCapabilities=e.sourceCapabilities?{type:e.sourceCapabilities.constructor.name,firesTouchEvents:e.sourceCapabilities.firesTouchEvents}:null}catch(error){};out.push(r)},true);})()`;

/** 子进程执行一个原样文件；@param {object} args SUT与URL；@returns {Promise<void>} 完成；失败回报父进程，所有输入仅走真实CDP。 */
async function worker(args) {
  const sut = await startMoli({ exe: args.exe, layout: true, proxy: args.proxy, timeoutMs: 12000 });
  const drive = createNativeDriver(sut); let queue = Promise.resolve(); const driverErrors = [];
  process.send?.({ event: 'metadata', metadata: sut.metadata });
  process.on('message', message => {
    if (message.event !== 'driver') return;
    queue = queue.then(async () => {
      try { const result = await drive(message.request); process.send?.({ event: 'driver-reply', id: message.id, reply: { result: result ?? null } }); }
      catch (error) { const text = error.stack || String(error); driverErrors.push(text); process.send?.({ event: 'driver-reply', id: message.id, reply: { error: text } }); }
    });
  });
  try {
    await sut.send('Page.addScriptToEvaluateOnNewDocument', { source: observeSource });
    await sut.navigate(args.url);
    const deadline = Date.now() + args.timeoutMs;
    while (Date.now() < deadline) {
      const state = await sut.evaluate('({payload:globalThis.__bench_wpt__||null,harnessType:typeof add_completion_callback,readyState:document.readyState})');
      process.send?.({ event: 'state', state });
      if (state.payload?.source === 'completion-callback') break;
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    const events = await sut.evaluate('globalThis.__moliWptInputEvents||[]').catch(error => ({ error: String(error) }));
    process.send?.({ event: 'diagnostics', commands: sut.commands, driverTrace: drive.trace, driverErrors, events });
  } finally { await sut.close(); }
}

/** 启动只读归档服务器；@param {object} args Python解释器；@returns {Promise<object>} 服务状态；@throws {Error} 依赖/zip/端口失败，不安装依赖。 */
async function startServer(args) {
  const child = spawn(args.python, ['-u', '-c', serverCode, root, path.join(fixtureDir, 'upstream.zip'), manifestPath, Buffer.from(vendorSource).toString('base64')], { cwd: root, windowsHide: true, stdio: ['pipe', 'pipe', 'pipe'], env: { ...process.env, PYTHONDONTWRITEBYTECODE: '1' } });
  const state = { child, ready: null, requests: [], payloads: new Map(), driverRequests: [], receiver: null, stderr: '' };
  let buffer = '';
  return await new Promise((resolve, reject) => {
    const timer = setTimeout(() => { child.kill(); reject(new Error(`Fixture startup timeout: ${state.stderr}`)); }, 12000);
    child.stderr.on('data', bytes => { state.stderr = (state.stderr + bytes).slice(-12000); });
    child.on('error', error => { clearTimeout(timer); reject(error); });
    child.on('exit', code => { clearTimeout(timer); if (!state.ready) reject(new Error(`Fixture exited ${code}: ${state.stderr}`)); });
    child.stdout.on('data', bytes => {
      buffer += bytes;
      while (buffer.includes('\n')) {
        const end = buffer.indexOf('\n'); const item = JSON.parse(buffer.slice(0, end)); buffer = buffer.slice(end + 1);
        if (item.event === 'ready') { state.ready = item; clearTimeout(timer); resolve(state); }
        else if (item.event === 'result') state.payloads.set(item.payload.case_path, item.payload);
        else if (item.event === 'request') state.requests.push(item);
        else if (item.event === 'driver') { state.driverRequests.push(item); if (state.receiver) state.receiver(item); else child.stdin.write(JSON.stringify({ id: item.id, reply: { error: 'No active Moli test session' } }) + '\n'); }
      }
    });
  });
}

/** 每文件自建独立Moli；@param {object} args 配置；@param {object} server 归档服务；@param {string} name 原样URL；@returns {Promise<object>} 原始结果；超时只结束本工具子进程。 */
async function runCase(args, server, name) {
  const started = Date.now(); const before = server.requests.length;
  const child = fork(here, ['--worker', '--exe', args.exe, '--url', `${server.ready.baseUrl}/${name}`, '--proxy', server.ready.transportUrl, '--timeout-ms', String(args.timeoutMs)], { cwd: root, windowsHide: true, stdio: ['ignore', 'pipe', 'pipe', 'ipc'] });
  let state, metadata, diagnostics, error, hostTimeout = false, stdout = '', stderr = '';
  server.receiver = item => child.connected && child.send({ event: 'driver', ...item });
  child.on('message', item => {
    if (item.event === 'state') state = item.state;
    else if (item.event === 'metadata') metadata = item.metadata;
    else if (item.event === 'diagnostics') diagnostics = item;
    else if (item.event === 'error') error = item.error;
    else if (item.event === 'driver-reply') server.child.stdin.write(JSON.stringify({ id: item.id, reply: item.reply }) + '\n');
  });
  child.stdout.on('data', bytes => { stdout = (stdout + bytes).slice(-4000); }); child.stderr.on('data', bytes => { stderr = (stderr + bytes).slice(-12000); });
  const exit = await new Promise(resolve => {
    const timer = setTimeout(() => { hostTimeout = true; if (metadata?.pid) { try { process.kill(metadata.pid); } catch {} } child.kill(); }, args.timeoutMs + 18000);
    child.once('exit', (code, signal) => { clearTimeout(timer); resolve({ code, signal }); });
    child.once('error', failure => { clearTimeout(timer); error = String(failure); resolve({ code: null, signal: null }); });
  });
  server.receiver = null;
  const reported = server.payloads.get(`/${name}`); const payload = reported?.source === 'completion-callback' ? reported : state?.payload ?? reported;
  const infrastructureError = error ?? diagnostics?.driverErrors?.find(value => /Unsupported native|Unsupported WebDriver|host timeout|no published layout/.test(value)) ?? null;
  return { case: name, durationMs: Date.now() - started, ...classify(payload, { infrastructureError, hostTimeout }), payload, state, metadata, diagnostics, exit, requests: server.requests.slice(before), stdout, stderr };
}

/** 自检分类与按tick原生交付；@returns {Promise<void>} 成功；@throws {AssertionError} 合同不符，不启动SUT或伪派发页面事件。 */
async function selfTest() {
  const good = { source: 'completion-callback', harness: { status: 0 }, tests: [{ status: 0 }] };
  assert.equal(classify(good).classification, 'pass'); assert.equal(classify({ ...good, tests: [{ status: 1 }] }).classification, 'assertion-failure'); assert.equal(classify(null).classification, 'timeout'); assert.equal(classify(good, { infrastructureError: 'unsupported' }).classification, 'infrastructure-error');
  const calls = []; const drive = createNativeDriver({ evaluate: async () => [], send: async (method, params) => { if (method.startsWith('Input.')) calls.push({ method, params }); return {}; } });
  await drive({ action: 'actions', params: { actions: [{ type: 'key', id: 'key', actions: [{ type: 'keyDown', value: '\uE008' }, { type: 'keyUp', value: '\uE008' }] }, { type: 'pointer', id: 'mouse', actions: [{ type: 'pointerMove', x: 10, y: 20 }, { type: 'pointerDown', button: 0 }] }] } });
  assert.deepEqual(calls.map(value => value.method), ['Input.dispatchKeyEvent', 'Input.dispatchMouseEvent', 'Input.dispatchKeyEvent', 'Input.dispatchMouseEvent']); assert.equal(calls[1].params.modifiers, 8); assert.equal(calls[3].params.modifiers, 0);
  assert.ok(!vendorSource.includes('dispatchEvent')); assert.ok(!vendorSource.includes('new MouseEvent'));
  console.log('PASS classification and tick-interleaved native mouse/key delivery; vendor has no synthetic dispatch');
}

/** 运行冻结原样输入专项；无参数，返回Promise；任何基础设施错误exit2，原样失败exit1，只有实际全部通过exit0。 */
async function main() {
  const args = options(process.argv.slice(2));
  if (args.worker) { try { await worker(args); } catch (error) { process.send?.({ event: 'error', error: error.stack || String(error) }); process.exitCode = 2; } finally { process.disconnect?.(); } return; }
  if (args.selfTest) return selfTest();
  if (!args.output) throw new Error('--output is required');
  const manifest = JSON.parse(fs.readFileSync(manifestPath)); assert.equal(sha(fs.readFileSync(path.join(fixtureDir, manifest.archive))), manifest.archiveSha256);
  const server = await startServer(args);
  try {
    const result = { schema: 1, label: args.label, collectedAt: new Date().toISOString(), sut: { kind: 'Moli dev EXE SUT', exe: path.resolve(args.exe), sha256: sha(fs.readFileSync(args.exe)) }, oracle: { kind: 'Codex browser', status: 'blocked', reason: 'No callable live Codex browser interface' }, runnerSha256: sha(fs.readFileSync(here)), driverSha256: sha(fs.readFileSync(path.join(root, 'scripts/input-events-wpt-driver.mjs'))), vendorSha256: sha(vendorSource), upstream: { commit: manifest.commit, archiveSha256: manifest.archiveSha256 }, fixture: server.ready, results: [] };
    const cases = manifest.cases.filter(name => !args.case || name.includes(args.case)); if (!cases.length) throw new Error('No cases matched');
    for (const name of cases) { const row = await runCase(args, server, name); result.results.push(row); console.log(`${row.classification}: ${name} (${row.tests.length} subtests, ${row.durationMs}ms)`); fs.mkdirSync(path.dirname(path.resolve(args.output)), { recursive: true }); fs.writeFileSync(args.output, JSON.stringify(result, null, 2) + '\n'); }
    result.summary = Object.fromEntries(['pass', 'assertion-failure', 'harness-error', 'timeout', 'infrastructure-error'].map(key => [key, result.results.filter(value => value.classification === key).length]));
    result.fixtureStderr = server.stderr; fs.writeFileSync(args.output, JSON.stringify(result, null, 2) + '\n'); console.log(JSON.stringify(result.summary)); process.exitCode = result.results.every(value => value.classification === 'pass') ? 0 : 1;
  } finally { server.child.stdin.end(); await Promise.race([new Promise(resolve => server.child.once('exit', resolve)), new Promise(resolve => setTimeout(() => { server.child.kill(); resolve(); }, 4000))]); }
}

main().catch(error => { console.error(error.stack || String(error)); process.exitCode = 2; });
