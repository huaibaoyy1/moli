const assert = require("node:assert/strict");
const fs = require("node:fs/promises");
const path = require("node:path");
const { createRequire } = require("node:module");
const { createServer } = require("node:http");
const { spawn } = require("node:child_process");
const { createHash } = require("node:crypto");

const base = "C:/Users/86152/Desktop/JS本地无环境联调/other";
const requireExternal = createRequire(path.join(base, "moli.js"));
const { createConfiguredPage } = requireExternal(path.join(base, "moli.js"));
const output = path.resolve("doc/evidence/FINGERPRINT_FORWARDING_20261018.json");
const report = { collectedAt: new Date().toISOString(), realm: "Moli SUT Document; no browser oracle", rows: [] };

/** 验证共享入口、模式/错误及文件版本缓存；无参数，返回完成Promise；断言失败抛错，始终恢复readFile函数。 */
async function mock() {
    assert.strictEqual(requireExternal(path.join(base, "moli-once.js")).createConfiguredPage, createConfiguredPage);
    const dir = path.resolve(".codex_artifacts/20261018_211500/data");
    await fs.mkdir(dir, { recursive: true });
    const file = path.join(dir, "fingerprint.json");
    await fs.writeFile(file, JSON.stringify({ navigator: { hardwareConcurrency: 7, deviceMemory: 32, languages: ["fr-FR"], language: "fr-FR" } }));
    const calls = [];
    let contexts = 0, closed = 0, reads = 0;
    const browser = { createBrowserContext: async () => ({ id: "mock-" + ++contexts, close: async () => { closed++; }, newPage: async () => ({ createCDPSession: async () => ({ send: async (method, params) => { calls.push({ method, params }); } }) }) }) };
    const readFile = fs.readFile;
    fs.readFile = async (...args) => { if (path.resolve(args[0]) === file) reads++; return readFile(...args); };
    try {
        const options = { fingerprint: { mode: "full", name: "file", cap: "shape", file } };
        const pages = await Promise.all(Array.from({ length: 20 }, () => createConfiguredPage(browser, options)));
        assert.equal(reads, 1);
        for (const c of calls.filter(c => c.method === "Emulation.setHuaibaoPageOptions")) {
            assert.deepEqual(Object.keys(c.params.fingerprint).sort(), ["cap", "name", "profile"]);
            assert.equal(c.params.fingerprint.profile.navigator.hardwareConcurrency, 7);
        }
        for (const page of pages) await page.context.close();
        await fs.writeFile(file, JSON.stringify({ navigator: { hardwareConcurrency: 9 }, revision: 2 }));
        const refreshed = await createConfiguredPage(browser, options);
        await refreshed.context.close();
        assert.equal(reads, 2);
        assert.equal(calls.filter(c => c.method === "Emulation.setHuaibaoPageOptions").at(-1).params.fingerprint.profile.navigator.hardwareConcurrency, 9);
        report.rows.push({ name: "shared-entry-file-full-20-parallel-single-read-file-update", passed: true, reads });
    } finally { fs.readFile = readFile; }

    const profile = { navigator: { language: "fr-FR", languages: ["fr-FR"], hardwareConcurrency: 7, deviceMemory: 32 }, canvas: { test: true } };
    const inline = await createConfiguredPage(browser, { fingerprint: { name: "inline", cap: "shape", profile } });
    assert.strictEqual(calls.filter(c => c.method === "Emulation.setHuaibaoPageOptions").at(-1).params.fingerprint.profile, profile);
    await inline.context.close();
    const partial = await createConfiguredPage(browser, { fingerprint: { mode: "emulation-only", name: "partial", cap: "shape", profile } });
    assert.deepEqual(calls.filter(c => c.method === "Emulation.setHuaibaoPageOptions").at(-1).params.fingerprint.profile, { navigator: { language: "fr-FR", languages: ["fr-FR"] } });
    assert.ok(calls.some(c => c.method === "Emulation.setHardwareConcurrencyOverride" && c.params.hardwareConcurrency === 7));
    await partial.context.close();
    report.rows.push({ name: "inline-full-and-emulation-only-native-contract", passed: true });
    const before = contexts;
    for (const fingerprint of [
        { name: "both", cap: "shape", file, profile },
        { name: "empty", cap: "shape" },
        { mode: "typo", name: "bad", cap: "shape", profile },
        { name: "bad", cap: "shape", profile: [] },
        { name: "bad", cap: "shape", profile, typo: true },
        { name: "missing", cap: "shape", file: path.join(dir, "missing.json") },
    ]) await assert.rejects(createConfiguredPage(browser, { fingerprint }));
    assert.equal(contexts, before);
    await fs.writeFile(file, "{broken");
    await assert.rejects(createConfiguredPage(browser, { fingerprint: { name: "bad-json", cap: "shape", file } }), /JSON|position|property|Unexpected/i);
    await fs.writeFile(file, JSON.stringify({ navigator: { deviceMemory: 8 } }));
    const fixed = await createConfiguredPage(browser, { fingerprint: { name: "fixed", cap: "shape", file } });
    await fixed.context.close();
    assert.equal(contexts, closed);
    report.rows.push({ name: "invalid-mode-source-file-json-rejected-no-orphan-cached-failure-recovers", passed: true });
}

/**
 * 验证用户实际full文件与内联profile在真实页面可见。
 * @returns {Promise<void>} 原生值/顶层身份/拒绝原子性验证完成。
 * @throws {Error} 启动、协议或读值断言失败。
 * @注意 仅启动自己的Moli，不导航用户Starbucks或连接用户9223/9334。
 */
async function live() {
    const reserve = createServer();
    await new Promise(done => reserve.listen(0, "127.0.0.1", done));
    const port = reserve.address().port;
    await new Promise(done => reserve.close(done));
    const fixture = createServer((req, res) => { res.setHeader("content-type", "text/html"); res.end("<!doctype html><title>fingerprint</title><body>fixture</body>"); });
    await new Promise(done => fixture.listen(0, "127.0.0.1", done));
    const url = "http://127.0.0.1:" + fixture.address().port + "/";
    const binary = path.resolve("target/quick-dev/moli.exe");
    const child = spawn(binary, ["serve", "--port", String(port)], { cwd: path.dirname(binary), windowsHide: true });
    let log = "";
    child.stdout.on("data", b => { log = (log + b).slice(-3000); });
    child.stderr.on("data", b => { log = (log + b).slice(-3000); });
    let browser;
    const pages = [];
    try {
        const endpoint = "http://127.0.0.1:" + port;
        let version;
        for (const deadline = Date.now() + 15000; Date.now() < deadline;) {
            try { version = await (await fetch(endpoint + "/json/version", { signal: AbortSignal.timeout(500) })).json(); break; }
            catch { await new Promise(done => setTimeout(done, 50)); }
        }
        assert.ok(version, log);
        report.version = version;
        report.binarySha256 = createHash("sha256").update(await fs.readFile(binary)).digest("hex");
        browser = await requireExternal("puppeteer-core").connect({ browserURL: endpoint, protocolTimeout: 15000 });
        const file = "D:/Chrome_forAI/script/Finerprints/_main155.json";
        const raw = JSON.parse(await fs.readFile(file, "utf8"));
        const full = await createConfiguredPage(browser, { proxy: "", userAgent: "FingerprintFixture/1", fingerprint: { mode: "full", name: "_main155", cap: "shape", file } });
        pages.push(full);
        await full.page.goto(url, { waitUntil: "domcontentloaded", timeout: 15000 });
        const actual = await full.page.evaluate(() => ({ hc: navigator.hardwareConcurrency, dm: navigator.deviceMemory, language: navigator.language, languages: navigator.languages, ua: navigator.userAgent, width: screen.width, height: screen.height }));
        assert.equal(actual.hc, raw.navigator.hardwareConcurrency);
        assert.equal(actual.dm, raw.navigator.deviceMemory);
        assert.deepEqual(actual.languages, raw.navigator.languages);
        assert.equal(actual.ua, "FingerprintFixture/1");
        report.rows.push({ name: "user-main155-file-full-native-navigator-top-UA", passed: true, actual, file, fileSha256: createHash("sha256").update(await fs.readFile(file)).digest("hex") });

        const inline = await createConfiguredPage(browser, { proxy: "", fingerprint: { name: "inline", cap: "shape", profile: { navigator: { hardwareConcurrency: 3, deviceMemory: 8, language: "fr-FR", languages: ["fr-FR"] } } } });
        pages.push(inline);
        await inline.page.goto(url, { waitUntil: "domcontentloaded", timeout: 15000 });
        const inlineActual = await inline.page.evaluate(() => ({ hc: navigator.hardwareConcurrency, dm: navigator.deviceMemory, languages: navigator.languages }));
        assert.deepEqual(inlineActual, { hc: 3, dm: 8, languages: ["fr-FR"] });
        report.rows.push({ name: "inline-native-values-independent-pages", passed: true, actual: inlineActual });

        const partial = await createConfiguredPage(browser, { proxy: "", fingerprint: { mode: "emulation-only", name: "partial", cap: "shape", profile: { navigator: { hardwareConcurrency: 7, deviceMemory: 32, language: "de-DE", languages: ["de-DE"] }, screen: { innerWidth: 900, innerHeight: 700, width: 1600, height: 900, devicePixelRatio: 1 } } } });
        pages.push(partial);
        await partial.page.goto(url, { waitUntil: "domcontentloaded", timeout: 15000 });
        const partialActual = await partial.page.evaluate(() => ({ hc: navigator.hardwareConcurrency, dm: navigator.deviceMemory, languages: navigator.languages, inner: [innerWidth, innerHeight], screen: [screen.width, screen.height] }));
        assert.equal(partialActual.hc, 7);
        assert.notEqual(partialActual.dm, 32);
        assert.deepEqual(partialActual.languages, ["de-DE"]);
        assert.deepEqual(partialActual.inner, [900, 700]);
        assert.deepEqual(partialActual.screen, [1600, 900]);
        report.rows.push({ name: "emulation-only-native-scope-and-screen", passed: true, actual: partialActual });

        const before = browser.browserContexts().length;
        await assert.rejects(createConfiguredPage(browser, { proxy: "", fingerprint: { name: "", cap: "shape", profile: {} } }), /name.*empty|InvalidParams/);
        assert.equal(browser.browserContexts().length, before);
        assert.equal(await full.page.evaluate("6*7"), 42);
        report.rows.push({ name: "native-profile-rejection-cleans-new-context-owner-survives", passed: true });
    } finally {
        for (const p of pages) await p.context.close().catch(() => {});
        if (browser) await browser.disconnect();
        child.kill();
        fixture.closeAllConnections();
        await new Promise(done => fixture.close(done));
        report.moliLog = log;
    }
}

/** 运行专项验证；无参数，返回完成Promise；错误写入证据并设置退出码；不修改用户指纹文件或业务配置。 */
async function run() {
    report.sources = {};
    for (const file of ["moli.js", "moli-once.js", "moli-page.cjs"]) report.sources[file] = createHash("sha256").update(await fs.readFile(path.join(base, file))).digest("hex");
    await mock();
    await live();
    report.passed = report.rows.length;
}
run().catch(error => { report.error = error.stack; process.exitCode = 1; }).finally(async () => {
    await fs.mkdir(path.dirname(output), { recursive: true });
    await fs.writeFile(output, JSON.stringify(report, null, 2));
    console.log(JSON.stringify(report));
});
