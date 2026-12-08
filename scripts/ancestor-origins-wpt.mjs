import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { fork, spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRequire } from 'node:module';

const here = fileURLToPath(import.meta.url);
const root = path.resolve(path.dirname(here), '..');
const fixtureDir = path.join(root, 'doc/references/wpt-ancestor-origins');
const manifestPath = path.join(fixtureDir, 'manifest.json');
const testNames = ['PASS', 'FAIL', 'TIMEOUT', 'NOTRUN', 'PRECONDITION_FAILED'];
const harnessNames = ['OK', 'ERROR', 'TIMEOUT', 'PRECONDITION_FAILED'];

// 仅加载既有server子模块，避免聚合runner入口额外要求未安装的Pillow；上游原样文件始终留在zip中。
const serverCode = String.raw`
import sys, types, json, zipfile, threading, time, hashlib, mimetypes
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
            return target.hostname in ('localhost', 'alt.localhost', 'www.localhost', '127.0.0.1') and target.port == self.server.server_port
        except ValueError:
            return False
    def log_message(self, format, *args):
        """禁用默认访问日志；参数沿用HTTP服务器接口，无返回值；请求证据由JSON事件记录。"""
        pass
    def do_POST(self):
        """接收报告桥结果；无参数/返回，非法路径或超限JSON返回错误，不解释测试断言。"""
        if not self.allowed_host() or urlsplit(self.path).path != '/__bench__/result':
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
        emit({'event': 'result', 'payload': value})
        self.send_response(200)
        self.send_header('Content-Length', '0')
        self.end_headers()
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
emit({'event': 'ready', 'baseUrl': 'http://localhost:' + str(server.server_port), 'transportUrl': 'http://127.0.0.1:' + str(server.server_port), 'hostMapping': {'A': 'localhost', 'B': 'alt.localhost', 'C': 'www.localhost'}, 'adapter': 'archive-only loopback HTTP forward proxy; original URL/Host retained', 'reportBridgeSha256': hashlib.sha256(_bench_report_bridge(1.0)).hexdigest(), 'entryHashesVerified': len(manifest['entries'])})
try:
    sys.stdin.read()
finally:
    server.shutdown()
    server.server_close()
    archive.close()
`;

/** 解析专项参数；@param {string[]} argv 参数列表；@returns {object} 配置；@throws {Error} 未知或缺值参数；不会启动SUT。 */
function options(argv) {
  const value = { library: path.join(root, 'target/quick-dev/huaibao.dll'), timeoutMs: 18000, python: 'python', label: 'baseline', output: null, case: null, worker: false, url: null, proxy: null, selfTest: false };
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === '--worker') value.worker = true;
    else if (arg === '--self-test') value.selfTest = true;
    else if (arg === '--help') { console.log('node scripts/ancestor-origins-wpt.mjs --library PATH --label baseline|final --output PATH [--case NAME] [--timeout-ms 18000] [--self-test]'); process.exit(0); }
    else {
      const key = { '--library': 'library', '--timeout-ms': 'timeoutMs', '--python': 'python', '--label': 'label', '--output': 'output', '--case': 'case', '--url': 'url', '--proxy': 'proxy' }[arg];
      if (!key || ++i >= argv.length) throw new Error(`Invalid or missing argument: ${arg}`);
      value[key] = key === 'timeoutMs' ? Number(argv[i]) : argv[i];
    }
  }
  if (!Number.isSafeInteger(value.timeoutMs) || value.timeoutMs < 100) throw new Error('timeout-ms must be an integer >= 100');
  return value;
}

/** 计算证据摘要；@param {Buffer|string} bytes 输入字节；@returns {string} SHA256；无预期异常，不读取额外文件。 */
function sha(bytes) { return createHash('sha256').update(bytes).digest('hex'); }

/** 保留原始harness和每项状态；@param {object|null} payload 原样报告；@param {object} context 超时/基础设施事实；@returns {object} 分类；不能把无完成回调归为通过。 */
function classify(payload, context = {}) {
  const tests = Array.isArray(payload?.tests) ? payload.tests.map(t => ({ ...t, statusName: testNames[t.status] ?? 'UNKNOWN' })) : [];
  const completed = payload?.source === 'completion-callback';
  let classification;
  if (context.infrastructureError) classification = 'infrastructure-error';
  else if (!completed || payload?.harness?.status === 2) classification = 'timeout';
  else if (payload?.harness?.status !== 0) classification = 'harness-error';
  else if (!tests.length) classification = 'infrastructure-error';
  else if (tests.some(t => t.status === 2 || t.status === 3)) classification = 'timeout';
  else if (tests.some(t => t.status !== 0)) classification = 'assertion-failure';
  else classification = 'pass';
  return { classification, harness: { ...(payload?.harness ?? {}), statusName: harnessNames[payload?.harness?.status] ?? 'UNKNOWN', completed, source: payload?.source ?? null }, tests, ...context };
}

/** 给异步操作设置宿主墙钟上限；@param {Promise} promise 原操作；@param {number} ms 毫秒；@returns {Promise} 原结果；@throws {Error} 超时，不模拟页面时钟。 */
async function bounded(promise, ms) {
  let timer;
  try { return await Promise.race([promise, new Promise((_, reject) => { timer = setTimeout(() => reject(new Error('host wall timeout')), ms); })]); }
  finally { clearTimeout(timer); }
}

/** 子进程只调用现成DLL包装；@param {object} args URL/库/时限；@returns {Promise<void>} 完成通知；错误回报父进程，独立进程用于隔离卡死。 */
async function runWorker(args) {
  const require = createRequire(import.meta.url);
  const { createBrowser } = require(path.join(root, 'bindings/node/index.js'));
  const browser = await createBrowser({ libraryPath: path.resolve(args.library) });
  let page;
  try {
    page = await browser.newPage({ proxy: args.proxy });
    const navigation = await page.goto(args.url);
    process.send?.({ event: 'navigation', navigation });
    const deadline = Date.now() + args.timeoutMs;
    while (Date.now() < deadline) {
      const state = await page.evaluate('({payload:globalThis.__bench_wpt__||null,harnessType:typeof add_completion_callback,readyState:document.readyState,trace:globalThis.__bench_wpt_trace__||null})');
      process.send?.({ event: 'state', state });
      if (state?.payload?.source === 'completion-callback') return;
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    process.send?.({ event: 'timeout' });
  } finally { await browser.close(); }
}

/** 启动zip静态server；@param {object} args Python路径；@returns {Promise<object>} 服务句柄；@throws {Error} 导入/校验/端口失败，不安装依赖。 */
async function startServer(args) {
  const child = spawn(args.python, ['-u', '-c', serverCode, root, path.join(fixtureDir, 'upstream.zip'), manifestPath], { cwd: root, windowsHide: true, stdio: ['pipe', 'pipe', 'pipe'] });
  const state = { child, requests: [], payloads: new Map(), stderr: '', ready: null };
  let buffer = '';
  let resolveReady, rejectReady;
  const ready = new Promise((resolve, reject) => { resolveReady = resolve; rejectReady = reject; });
  child.stdout.on('data', data => {
    buffer += data;
    while (buffer.includes('\n')) {
      const end = buffer.indexOf('\n'); const line = buffer.slice(0, end); buffer = buffer.slice(end + 1);
      let item; try { item = JSON.parse(line); } catch { rejectReady(new Error(`Invalid fixture JSON: ${line}`)); continue; }
      if (item.event === 'ready') { state.ready = item; resolveReady(state); }
      else if (item.event === 'request') state.requests.push(item);
      else if (item.event === 'result') state.payloads.set(item.payload.case_path, item.payload);
    }
  });
  child.stderr.on('data', data => { state.stderr = (state.stderr + data).slice(-12000); });
  child.on('error', rejectReady);
  child.on('exit', code => { if (!state.ready) rejectReady(new Error(`Fixture exited ${code}: ${state.stderr}`)); });
  try { return await bounded(ready, 12000); } catch (error) { child.kill(); throw error; }
}

/** 单例使用独立Moli进程；@param {object} args 库与时限；@param {object} fixture 服务状态；@param {string} casePath 上游路径；@returns {Promise<object>} 证据；卡死只结束本工具子进程。 */
async function runCase(args, fixture, casePath) {
  const url = `${fixture.ready.baseUrl}/${casePath}`;
  const started = Date.now(); const before = fixture.requests.length;
  const child = fork(here, ['--worker', '--library', args.library, '--url', url, '--proxy', fixture.ready.transportUrl, '--timeout-ms', String(args.timeoutMs)], { cwd: root, windowsHide: true, stdio: ['ignore', 'pipe', 'pipe', 'ipc'] });
  let lastState = null, workerError = null, navigation = null, stderr = '', stdout = '';
  child.on('message', message => {
    if (message.event === 'state') lastState = message.state;
    else if (message.event === 'error') workerError = message.error;
    else if (message.event === 'navigation') navigation = message.navigation;
  });
  child.stdout.on('data', data => { stdout = (stdout + data).slice(-4000); });
  child.stderr.on('data', data => { stderr = (stderr + data).slice(-12000); });
  let hostTimeout = false;
  const exit = await new Promise(resolve => {
    const timer = setTimeout(() => { hostTimeout = true; child.kill(); }, args.timeoutMs + 5000);
    child.once('error', error => { clearTimeout(timer); workerError = String(error); resolve({ code: null, signal: null }); });
    child.once('exit', (code, signal) => { clearTimeout(timer); resolve({ code, signal }); });
  });
  const reported = fixture.payloads.get(`/${casePath}`);
  const payload = reported?.source === 'completion-callback' ? reported : lastState?.payload ?? reported ?? null;
  const infrastructureError = workerError || (!payload && lastState?.harnessType !== 'function' && !hostTimeout ? 'testharness did not initialize' : null);
  return { case: casePath, url, durationMs: Date.now() - started, ...classify(payload, { infrastructureError, hostTimeout }), exit, navigation, lastState, payload, requests: fixture.requests.slice(before), stderr, stdout };
}

/** 验证分类与本地服务合同；@param {object} fixture 已启动服务；@returns {Promise<void>} 成功；@throws {AssertionError} 不一致，不加载Moli。 */
async function selfTest(fixture) {
  const payload = { source: 'completion-callback', harness: { status: 0 }, tests: [{ name: 'sample', status: 0 }] };
  assert.equal(classify(payload).classification, 'pass');
  assert.equal(classify({ ...payload, tests: [{ status: 1 }] }).classification, 'assertion-failure');
  assert.equal(classify({ ...payload, tests: [{ status: 3 }] }).classification, 'timeout');
  assert.equal(classify({ ...payload, harness: { status: 1 } }).classification, 'harness-error');
  assert.equal(classify(null, { infrastructureError: 'missing' }).classification, 'infrastructure-error');
  assert.equal(classify({ ...payload, source: 'done-hook' }).classification, 'timeout');
  const html = await (await fetch(`${fixture.ready.transportUrl}/html/browsers/history/the-location-interface/location-ancestor-origins.sub.html`)).text();
  assert.ok(!html.includes('{{hosts'));
  assert.ok(html.includes('http://alt.localhost:'));
  assert.ok(html.includes('http://www.localhost:'));
  const redirect = await fetch(`${fixture.ready.transportUrl}/common/redirect.py?status=307&location=/common/blank.html`, { redirect: 'manual' });
  assert.equal(redirect.status, 307); assert.equal(redirect.headers.get('location'), '/common/blank.html');
  const headers = await fetch(`${fixture.ready.transportUrl}/common/blank.html?pipe=header(Referrer-Policy,no-referrer)`);
  assert.equal(headers.headers.get('referrer-policy'), 'no-referrer');
  console.log('PASS: classification, ZIP hashes, host templates, HTTP redirect, response header; no Moli/browser loaded');
}

/** 执行固定上游清单；无参数，返回完成Promise，哈希/基础设施错误拒绝；不把本地SUT结果称作浏览器oracle。 */
async function main() {
  const args = options(process.argv.slice(2));
  if (args.worker) {
    try { await runWorker(args); process.exitCode = 0; }
    catch (error) { process.send?.({ event: 'error', error: error.stack || String(error) }); process.exitCode = 2; }
    finally { process.disconnect?.(); }
    return;
  }
  const manifest = JSON.parse(fs.readFileSync(manifestPath, 'utf8'));
  assert.equal(sha(fs.readFileSync(path.join(fixtureDir, manifest.archive))), manifest.archiveSha256, 'upstream ZIP hash');
  const fixture = await startServer(args);
  try {
    if (args.selfTest) { await selfTest(fixture); return; }
    if (!args.output) throw new Error('--output is required for a recorded run');
    if (!fs.existsSync(args.library)) throw new Error(`Missing Moli library: ${args.library}`);
    const cases = manifest.cases.filter(name => !args.case || name.includes(args.case));
    if (!cases.length) throw new Error('No matching upstream cases');
    const result = { schema: 1, label: args.label, collectedAt: new Date().toISOString(), sut: { kind: 'Moli DLL', library: path.resolve(args.library), sha256: sha(fs.readFileSync(args.library)), node: process.version }, runnerSha256: sha(fs.readFileSync(here)), oracle: { kind: 'Codex browser', status: 'blocked', reason: 'No callable browser oracle entry in this session' }, upstream: { commit: manifest.commit, archiveSha256: manifest.archiveSha256, entryCount: manifest.entries.length }, fixture: fixture.ready, results: [] };
    for (const name of cases) {
      const row = await runCase(args, fixture, name); result.results.push(row);
      console.log(`${row.classification}: ${name} (${row.tests.length} subtests, ${row.durationMs}ms)`);
    }
    result.summary = Object.fromEntries(['pass', 'assertion-failure', 'harness-error', 'timeout', 'infrastructure-error'].map(key => [key, result.results.filter(row => row.classification === key).length]));
    result.fixtureStderr = fixture.stderr;
    fs.mkdirSync(path.dirname(path.resolve(args.output)), { recursive: true });
    fs.writeFileSync(args.output, JSON.stringify(result, null, 2) + '\n');
    console.log(JSON.stringify(result.summary));
    process.exitCode = result.results.every(row => row.classification === 'pass') ? 0 : 1;
  } finally {
    fixture.child.stdin.end();
    await bounded(new Promise(resolve => fixture.child.once('exit', resolve)), 4000).catch(() => fixture.child.kill());
  }
}

main().catch(error => { console.error(error.stack || String(error)); process.exitCode = 2; });
