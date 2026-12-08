const assert = require("node:assert/strict");
const fs = require("node:fs/promises");
const path = require("node:path");
const { Module, createRequire } = require("node:module");
const { createServer } = require("node:http");
const { spawn } = require("node:child_process");
const { createHash } = require("node:crypto");
const scriptPath = path.resolve(process.argv[2] ?? "C:/Users/86152/Desktop/JS本地无环境联调/other/moli.js");
const output = path.resolve(process.argv[3] ?? "doc/evidence/BROWSER_POOL_20261018.json");
const report = { collectedAt: new Date().toISOString(), realm: "Moli SUT + two independent Node clients; no browser oracle", rows: [] };

/** 创建手动完成门；无参数，返回promise/resolve，不抛错；只用于确定任务完成顺序。 */
function gate() { let resolve; const promise = new Promise(done => { resolve = done; }); return { promise, resolve }; }

/** 等待状态；predicate为同步条件，返回Promise，超1000事件轮抛错；仅用于mock，不代替真实网络期限。 */
async function until(predicate) { for (let i = 0; i < 1000; i++) { if (predicate()) return; await new Promise(setImmediate); } throw new Error("state did not converge"); }

/** 运行生产池mock；source为真实源码，返回完成Promise，合同不符抛错；仅替换puppeteer连接器。 */
async function mock(source) {
    const state = { connects: 0, created: 0, closed: 0, failConfig: false, failClose: false };
    const loaded = new Module(scriptPath, module);
    loaded.filename = scriptPath;
    loaded.paths = Module._nodeModulePaths(path.dirname(scriptPath));
    const originalRequire = loaded.require.bind(loaded);
    loaded.require = id => id !== "puppeteer-core" ? originalRequire(id) : { connect: async () => {
        state.connects++;
        const browser = { connected: true, disconnect: async () => { browser.connected = false; }, createBrowserContext: async () => {
            const context = { id: "mock-" + ++state.created, close: async () => { if (state.failClose) { state.failClose = false; throw new Error("cleanup-failure"); } state.closed++; }, newPage: async () => ({ createCDPSession: async () => ({ send: async method => { if (state.failConfig && method === "Network.setPageResourceOptions") { state.failConfig = false; throw new Error("config-failure"); } } }) }) };
            return context;
        } };
        return browser;
    } };
    loaded._compile(source, scriptPath);
    const { BrowserPool } = loaded.exports;
    assert.equal(state.connects, 0, "require must not start service/tasks");
    for (const n of [0, -1, 0.5, NaN, "2"]) assert.throws(() => new BrowserPool({ concurrency: n }), /正安全整数/);
    const warm = new BrowserPool({ concurrency: 50 });
    await warm.setConcurrency(50);
    assert.equal(state.connects, 1);
    assert.equal(warm.stats().idle, 50);
    assert.equal(warm.stats().sessions.length, 50);
    await warm.close();
    report.rows.push({ name: "warm-50-real-slot-objects-one-connection-import-safe", passed: true });

    const pool = new BrowserPool({ concurrency: 2 });
    await pool.setConcurrency(2);
    const holds = Array.from({ length: 6 }, gate);
    const started = [];
    const jobs = holds.map((hold, i) => pool.run(async ({ slotId, context }) => { started.push(i); await hold.promise; return { slotId, context: context.id }; }));
    const all = Promise.all(jobs);
    await until(() => started.length === 2);
    await pool.setConcurrency(4);
    await until(() => started.length === 4);
    await pool.setConcurrency(1);
    holds[0].resolve(); holds[1].resolve(); holds[2].resolve();
    await until(() => pool.stats().active === 1);
    assert.equal(started.length, 4);
    holds[3].resolve(); await until(() => started.length === 5);
    holds[4].resolve(); await until(() => started.length === 6);
    holds[5].resolve();
    const values = await all;
    assert.equal(pool.stats().slots, 1);
    assert.equal(pool.stats().idle, 1);
    assert.equal(new Set(values.map(v => v.context)).size, 6);
    assert.equal(values[4].slotId, values[5].slotId);
    await assert.rejects(pool.run(() => { throw new Error("task-failure"); }), /task-failure/);
    state.failConfig = true;
    await assert.rejects(pool.run(() => 0), /config-failure/);
    assert.equal(await pool.run(() => 42), 42);
    report.rows.push({ name: "resize-2-to-4-to-1-stable-slots-new-contexts-errors-reset", passed: true, values, stats: pool.stats() });
    const hold = gate();
    const running = pool.run(() => hold.promise);
    await until(() => pool.stats().active === 1);
    const rejected = assert.rejects(pool.run(() => 0), /排队任务已取消/);
    const closing = pool.close();
    assert.strictEqual(pool.close(), closing);
    await rejected;
    hold.resolve(42);
    assert.equal(await running, 42);
    await closing;
    await assert.rejects(pool.run(() => 0), /池已关闭/);
    report.rows.push({ name: "idempotent-stop-rejects-queued-drains-active", passed: true });
    const dirty = new BrowserPool({ concurrency: 1 });
    await dirty.setConcurrency(1);
    await assert.rejects(dirty.run(() => { state.failClose = true; throw new Error("task-error"); }), error => error instanceof AggregateError && error.errors.length === 2);
    await dirty.close();
    assert.equal(dirty.stats().closed, true);
    report.rows.push({ name: "cleanup-failure-stops-pool-preserves-errors", passed: true });
}

/** 获取临时空闲端口；无参数返回端口Promise，listen失败拒绝；仅绑定回环，不启动浏览器。 */
async function port() { const s = createServer(); await new Promise(done => s.listen(0, "127.0.0.1", done)); const n = s.address().port; await new Promise(done => s.close(done)); return n; }

/** 执行独立Node客户端；args/env为参数和环境，返回stdoutPromise；非零/超90秒拒绝并结束本子进程，不结束池。 */
function client(args, env) {
    return new Promise((resolve, reject) => {
        const child = spawn(process.execPath, args, { env, windowsHide: true });
        let stdout = "", stderr = "";
        child.stdout.on("data", b => { stdout += b; });
        child.stderr.on("data", b => { stderr += b; });
        const timer = setTimeout(() => { child.kill(); reject(new Error("client timeout: " + stderr)); }, 90000);
        child.once("error", reject);
        child.once("exit", code => { clearTimeout(timer); code === 0 ? resolve(stdout) : reject(new Error("client exit " + code + ": " + stderr + stdout)); });
    });
}

/**
 * 验证后台常驻池跨进程复用、真实50会话预热、Cookie/Storage清理和原生规则。
 * @returns {Promise<void>} 两批客户端和所有实际断言完成。
 * @throws {Error} 启动、协议、持久性、认证或隔离不符。
 * @注意 仅启动独立Moli SUT与本测试池，不连接用户9223/9334，不访问Starbucks业务。
 */
async function live() {
    const moliPort = await port(), servicePort = await port();
    const runDir = path.resolve(".codex_artifacts/20261018_190000/data");
    await fs.mkdir(runDir, { recursive: true });
    const statePath = path.join(runDir, "resident-state.json");
    const binary = path.resolve("target/quick-dev/moli.exe");
    const moli = spawn(binary, ["serve", "--port", String(moliPort)], { cwd: path.dirname(binary), windowsHide: true });
    let log = "";
    moli.stdout.on("data", b => { log = (log + b).slice(-5000); });
    moli.stderr.on("data", b => { log = (log + b).slice(-5000); });
    moli.on("error", e => { log += e.message; });
    const hits = [];
    const fixture = createServer((req, res) => {
        hits.push({ url: req.url, cookie: req.headers.cookie ?? "", language: req.headers["accept-language"] });
        res.setHeader("content-type", "text/html; charset=utf-8");
        res.end('<!doctype html><script src="/local.js"></script><script defer src="/app-assets/blocked.js"></script><script>document.title=JSON.stringify({cookie:document.cookie,storage:localStorage.getItem("pool"),local:globalThis.localRan,ua:navigator.userAgent});document.cookie="pool_session=old;path=/";localStorage.setItem("pool","old");</script><body>pool</body>');
    });
    await new Promise(done => fixture.listen(0, "127.0.0.1", done));
    const origin = "http://127.0.0.1:" + fixture.address().port;
    const endpoint = "http://127.0.0.1:" + moliPort;
    const env = { ...process.env, MOLI_CDP_URL: endpoint, MOLI_POOL_PORT: String(servicePort), MOLI_POOL_SIZE: "3", MOLI_POOL_STATE: statePath };
    const serviceUrl = "http://127.0.0.1:" + servicePort;
    let ownerPid;
    try {
        let version;
        for (const deadline = Date.now() + 15000; Date.now() < deadline;) {
            try { version = await (await fetch(endpoint + "/json/version", { signal: AbortSignal.timeout(500) })).json(); break; }
            catch { await new Promise(done => setTimeout(done, 50)); }
        }
        assert.ok(version, "Moli startup: " + log);
        report.binary = binary;
        report.binarySha256 = createHash("sha256").update(await fs.readFile(binary)).digest("hex");
        report.version = version;
        await Promise.all([client([scriptPath, "start", "3"], env), client([scriptPath, "start", "3"], env)]);
        const initial = await (await fetch(serviceUrl + "/health")).json();
        ownerPid = initial.pid;
        assert.equal(initial.idle, 3);
        const payload = 'const {pool}=require(process.argv[1]);(async()=>{const origin=process.argv[2];const options={proxy:"",userAgent:"PoolClientFixture",acceptLanguage:"zh-CN,zh;q=0.9",resources:{blockUrls:["*://*/app-assets/*"],local:[{url:origin+"/local.js",body:"globalThis.localRan=123",contentType:"application/javascript"}]}};const results=await Promise.all(Array.from({length:3},()=>pool.run(origin+"/page",options)));console.log(JSON.stringify({clientPid:process.pid,results,status:await pool.stats()}));})().catch(e=>{console.error(e);process.exitCode=1});';
        const first = JSON.parse((await client(["-e", payload, scriptPath, origin], env)).trim());
        const second = JSON.parse((await client(["-e", payload, scriptPath, origin], env)).trim());
        assert.notEqual(first.clientPid, second.clientPid);
        assert.equal(first.status.pid, ownerPid);
        assert.equal(second.status.pid, ownerPid);
        assert.deepEqual(initial.sessions.map(s => s.slotId).sort(), second.status.sessions.map(s => s.slotId).sort());
        assert.equal(second.status.idle, 3);
        for (const row of [...first.results, ...second.results]) {
            assert.equal(row.poolPid, ownerPid);
            const state = JSON.parse(row.title);
            assert.equal(state.cookie, "");
            assert.equal(state.storage, null);
            assert.equal(state.local, 123);
            assert.equal(state.ua, "PoolClientFixture");
        }
        assert.ok(first.status.sessions.every(s => !second.status.sessions.some(t => s.contextId === t.contextId)));
        assert.equal(hits.length, 6);
        assert.ok(hits.every(h => h.url === "/page" && h.cookie === "" && h.language === "zh-CN,zh;q=0.9"));
        report.rows.push({ name: "two-independent-clients-same-daemon-and-slots-clean-cookie-storage-local-GET0", passed: true, initial, first, second, hits });
        const unauthorized = await fetch(serviceUrl + "/resize", { method: "POST", body: '{"concurrency":100}' });
        assert.equal(unauthorized.status, 401);
        const resize = 'const {pool}=require(process.argv[1]);pool.setConcurrency(Number(process.argv[2])).then(s=>console.log(JSON.stringify(s))).catch(e=>{console.error(e);process.exitCode=1});';
        const fifty = JSON.parse((await client(["-e", resize, scriptPath, "50"], env)).trim());
        assert.equal(fifty.slots, 50);
        assert.equal(fifty.idle, 50);
        assert.equal(fifty.browsers, 1);
        assert.equal(fifty.pid, ownerPid);
        const secret = JSON.parse(await fs.readFile(statePath, "utf8")).token;
        const invalidSize = await fetch(serviceUrl + "/resize", { method: "POST", headers: { authorization: "Bearer " + secret, "content-type": "application/json" }, body: '{"concurrency":0}' });
        assert.equal(invalidSize.status, 500);
        assert.equal((await (await fetch(serviceUrl + "/health")).json()).slots, 50);
        const badConfig = await fetch(serviceUrl + "/run", { method: "POST", headers: { authorization: "Bearer " + secret, "content-type": "application/json" }, body: JSON.stringify({ url: origin + "/page", options: { proxy: "", resources: { blockTypes: ["Typo"] } } }) });
        assert.equal(badConfig.status, 500);
        assert.equal((await (await fetch(serviceUrl + "/health")).json()).idle, 50);
        const targets = await (await fetch(endpoint + "/json/list")).json();
        assert.ok(targets.length >= 50);
        const shrunk = JSON.parse((await client(["-e", resize, scriptPath, "2"], env)).trim());
        assert.equal(shrunk.slots, 2);
        assert.equal(shrunk.idle, 2);
        report.rows.push({ name: "authenticated-daemon-resize-3-to-50-to-2-native-targets-resident", passed: true, poolPid: ownerPid, residentTargets: targets.length, fifty, shrunk });
        await client([scriptPath, "stop"], env);
        ownerPid = undefined;
        for (const deadline = Date.now() + 5000; Date.now() < deadline;) { try { await fs.access(statePath); await new Promise(done => setTimeout(done, 50)); } catch { break; } }
        await assert.rejects(fs.access(statePath));
        assert.ok((await fetch(endpoint + "/json/version")).ok);
        const after = await (await fetch(endpoint + "/json/list")).json();
        assert.equal(after.length, 1);
        report.rows.push({ name: "explicit-stop-removes-owned-contexts-keeps-Moli-alive", passed: true, remainingTargets: after.length });
    } finally {
        try { if (ownerPid) await client([scriptPath, "stop"], env); } catch { try { process.kill(ownerPid); } catch {} }
        moli.kill();
        fixture.closeAllConnections();
        await new Promise(done => fixture.close(done));
        report.moliLog = log;
    }
}

/** 执行专项回归；无参数，返回报告Promise；失败写错误/退出码；仅运行mock与受控本地站点。 */
async function run() {
    const source = await fs.readFile(scriptPath, "utf8");
    report.script = scriptPath;
    report.scriptSha256 = createHash("sha256").update(source).digest("hex");
    await mock(source);
    await live();
    report.passed = report.rows.length;
}

run().catch(error => { report.error = error.stack; process.exitCode = 1; }).finally(async () => {
    await fs.mkdir(path.dirname(output), { recursive: true });
    await fs.writeFile(output, JSON.stringify(report, null, 2));
    console.log(JSON.stringify(report));
});
