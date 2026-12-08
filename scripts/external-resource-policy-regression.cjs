const assert = require("node:assert/strict");
const fs = require("node:fs/promises");
const path = require("node:path");
const { createRequire } = require("node:module");
const { createServer } = require("node:http");
const { spawn } = require("node:child_process");
const { createHash } = require("node:crypto");

const scriptPath = path.resolve(process.argv[2] ?? "C:/Users/86152/Desktop/JS本地无环境联调/other/moli.js");
const output = path.resolve(process.argv[3] ?? "doc/evidence/EXTERNAL_RESOURCE_POLICY_POOL_20261018.json");
const report = { collectedAt: new Date().toISOString(), realm: "Moli SUT Document; two CDP clients; no browser oracle", rows: [] };

/**
 * 复用用户脚本的真实配置函数验证原生资源策略，不执行其外站入口。
 * @returns {Promise<void>} mock和独立Moli的HTTP计数均符合预期时完成。
 * @throws {Error} 协议、断言或超时失败；证据写入报告，始终清理自建服务和Context。
 * @注意 只启动被测Moli，不连接本机Chrome或用户9223端口。
 */
async function run() {
    const source = await fs.readFile(scriptPath, "utf8");
    report.script = scriptPath;
    report.scriptSha256 = createHash("sha256").update(source).digest("hex");
    const { createConfiguredPage } = createRequire(scriptPath)(scriptPath);
    const calls = [];
    let closed = 0;
    const fake = { id: "mock", newPage: async () => ({ createCDPSession: async () => ({ send: async (method, params) => { calls.push([method, params]); } }) }), close: async () => { closed++; } };
    await createConfiguredPage({ createBrowserContext: async () => fake }, { resources: { blockUrls: ["*/app-assets/*"] } });
    assert.deepEqual(calls.map(([method]) => method), ["Emulation.setHuaibaoPageOptions", "Network.enable", "Network.setPageResourceOptions"]);
    assert.equal(calls[2][1].baseDir, path.dirname(scriptPath));
    assert.equal(calls[2][1].resources.blockUrls[0], "*/app-assets/*");
    fake.newPage = async () => { throw new Error("setup-failure"); };
    await assert.rejects(createConfiguredPage({ createBrowserContext: async () => fake }), /setup-failure/);
    assert.equal(closed, 1);
    report.rows.push({ name: "production-helper-mock", passed: true, calls: calls.map(([method]) => method), failedSetupClosed: closed });

    const runDir = path.resolve(".codex_artifacts", new Date().toISOString().replace(/[-:]/g, "").replace("T", "_").slice(0, 15), "data");
    await fs.mkdir(runDir, { recursive: true });
    const baseFile = path.join(runDir, "base.js");
    const seedFile = path.join(runDir, "seed.js");
    await fs.writeFile(baseFile, "globalThis.localBase='本地基础';");
    await fs.writeFile(seedFile, "globalThis.localSeed='本地查询';");
    const hits = new Map();
    const fixture = createServer((req, res) => {
        const pathname = new URL(req.url, "http://fixture").pathname;
        hits.set(pathname, (hits.get(pathname) ?? 0) + 1);
        if (pathname === "/page") { res.setHeader("content-type", "text/html"); res.end('<!doctype html><title>native-policy</title><link rel="stylesheet" href="/style.css"><script src="/local.js"></script><script src="/local.js?seed=actual"></script><script defer src="/app-assets/blocked.js"></script><body>fixture</body>'); }
        else if (pathname === "/style.css") { res.setHeader("content-type", "text/css"); res.end("body{color:red}"); }
        else { res.setHeader("content-type", "application/javascript"); res.end(pathname === "/app-assets/blocked.js" ? "globalThis.blockedRan=true;" : "globalThis.localBase='network';globalThis.localSeed='network';"); }
    });
    await new Promise(done => fixture.listen(0, "127.0.0.1", done));
    const origin = "http://127.0.0.1:" + fixture.address().port;
    const reserve = createServer();
    await new Promise(done => reserve.listen(0, "127.0.0.1", done));
    const port = reserve.address().port;
    await new Promise(done => reserve.close(done));
    const binary = path.resolve("target/quick-dev/moli.exe");
    const child = spawn(binary, ["serve", "--port", String(port)], { cwd: path.dirname(binary), windowsHide: true });
    let log = "";
    child.stdout.on("data", chunk => { log = (log + chunk).slice(-5000); });
    child.stderr.on("data", chunk => { log = (log + chunk).slice(-5000); });
    child.on("error", error => { log += String(error); });
    let browser;
    let configured;
    let observer;
    try {
        const endpoint = "http://127.0.0.1:" + port;
        let version;
        for (const deadline = Date.now() + 15000; Date.now() < deadline;) {
            try { version = await (await fetch(endpoint + "/json/version", { signal: AbortSignal.timeout(500) })).json(); break; }
            catch (error) { if (child.exitCode !== null) throw error; await new Promise(done => setTimeout(done, 50)); }
        }
        assert.ok(version, "Moli startup timeout: " + log);
        report.binary = binary;
        report.binarySha256 = createHash("sha256").update(await fs.readFile(binary)).digest("hex");
        report.version = version;
        const puppeteer = createRequire(scriptPath)("puppeteer-core");
        browser = await puppeteer.connect({ browserURL: endpoint, protocolTimeout: 10000 });
        const baseline = await browser.createBrowserContext({ proxyServer: "" });
        const baselinePage = await baseline.newPage();
        await baselinePage.goto(origin + "/page", { waitUntil: "domcontentloaded", timeout: 15000 });
        assert.ok((hits.get("/app-assets/blocked.js") ?? 0) > 0);
        assert.ok((hits.get("/style.css") ?? 0) > 0);
        report.rows.push({ name: "unconfigured-baseline-reaches-server", passed: true, httpCounts: Object.fromEntries(hits) });
        await baseline.close();
        hits.clear();
        configured = await createConfiguredPage(browser, { proxy: "", emulation: "chrome_154", resources: {
            blockUrls: ["*://*/app-assets/*"], blockTypes: ["Stylesheet"],
            local: [{ url: origin + "/local.js", file: baseFile, contentType: "application/javascript; charset=utf-8" }, { url: origin + "/local.js?*", file: seedFile, contentType: "application/javascript; charset=utf-8" }],
        } });
        const check = async name => {
            const state = await configured.page.evaluate(() => ({ base: globalThis.localBase, seed: globalThis.localSeed, blocked: globalThis.blockedRan ?? false, ready: document.readyState }));
            assert.equal(state.base, "本地基础");
            assert.equal(state.seed, "本地查询");
            assert.equal(state.blocked, false);
            for (const key of ["/app-assets/blocked.js", "/local.js", "/style.css"]) assert.equal(hits.get(key) ?? 0, 0, name + " HTTP " + key);
            report.rows.push({ name, passed: true, state, httpCounts: Object.fromEntries(hits) });
        };
        await configured.page.goto(origin + "/page", { waitUntil: "domcontentloaded", timeout: 15000 });
        await check("owner-first-navigation");
        const { targetInfo } = await configured.cdp.send("Target.getTargetInfo");
        const { Cdp } = await import("./quick-page.mjs");
        observer = await Cdp.connect("ws://127.0.0.1:" + port + "/devtools/page/" + targetInfo.targetId, 10000);
        await observer.send("Runtime.enable");
        await observer.send("Network.enable");
        await observer.send("Network.setBlockedURLs", { urls: [] });
        await configured.page.reload({ waitUntil: "domcontentloaded", timeout: 15000 });
        await check("second-frontend-enabled-reload");
        await observer.send("Network.disable");
        await configured.page.reload({ waitUntil: "domcontentloaded", timeout: 15000 });
        await check("second-frontend-disabled-reload");
        observer.socket.close();
        observer = undefined;
        await configured.page.reload({ waitUntil: "domcontentloaded", timeout: 15000 });
        await check("second-frontend-detached-reload");
        const before = browser.browserContexts().length;
        await assert.rejects(createConfiguredPage(browser, { proxy: "", resources: { local: [{ url: "*", file: path.join(runDir, "missing.js") }] } }), /failed to read local resource/);
        assert.equal(browser.browserContexts().length, before);
        assert.equal(await configured.page.evaluate("6*7"), 42);
        report.rows.push({ name: "invalid-local-cleanup-owner-alive", passed: true, contexts: before });
        report.passed = report.rows.length;
    } finally {
        observer?.socket.close();
        if (configured) await configured.context.close().catch(() => {});
        if (browser) await browser.disconnect();
        child.kill();
        fixture.closeAllConnections();
        await new Promise(done => fixture.close(done));
        report.moliLog = log;
    }
}

run().catch(error => { report.error = error.stack; process.exitCode = 1; }).finally(async () => {
    await fs.mkdir(path.dirname(output), { recursive: true });
    await fs.writeFile(output, JSON.stringify(report, null, 2));
    console.log(JSON.stringify(report));
});
