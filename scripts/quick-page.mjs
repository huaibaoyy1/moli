import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import { readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/** 管理同一个 Moli 连接的命令和事件；命令失败、超时、断线均拒绝 Promise；不启动或自动发现浏览器。 */
class Cdp extends EventEmitter {
  constructor(socket, timeoutMs) {
    super();
    this.socket = socket;
    this.timeoutMs = timeoutMs;
    this.nextId = 0;
    this.pending = new Map();
    socket.addEventListener("message", event => {
      const message = JSON.parse(event.data);
      if (message.id !== undefined) {
        const waiter = this.pending.get(message.id);
        if (!waiter) return;
        this.pending.delete(message.id);
        clearTimeout(waiter.timer);
        if (message.error) waiter.reject(new Error(waiter.method + ": " + message.error.message));
        else waiter.resolve(message.result ?? {});
      } else this.emit(message.method, message.params, message.sessionId);
    });
    socket.addEventListener("close", () => { const error = new Error("Moli 连接已关闭"); this.rejectPending(error); this.emit("disconnect", error); });
    socket.addEventListener("error", () => { const error = new Error("Moli 连接发生错误"); this.rejectPending(error); this.emit("disconnect", error); });
  }

  /** 连接指定 Moli 地址；参数为 WebSocket URL 和超时，返回客户端；连接失败抛错，不执行 launch。 */
  static async connect(url, timeoutMs) {
    const socket = new WebSocket(url);
    await new Promise((resolveOpen, reject) => {
      const timer = setTimeout(() => { socket.close(); reject(new Error("连接 Moli 超时")); }, timeoutMs);
      socket.addEventListener("open", () => { clearTimeout(timer); resolveOpen(); }, { once: true });
      socket.addEventListener("error", () => { clearTimeout(timer); reject(new Error("连接 Moli 失败")); }, { once: true });
    });
    return new Cdp(socket, timeoutMs);
  }

  /** 发送命令；参数为 method/params/sessionId，返回协议结果；超时、协议错误、断线时拒绝，事件不等待导航命令返回。 */
  send(method, params = {}, sessionId) {
    return new Promise((resolveCommand, reject) => {
      const id = ++this.nextId;
      const timer = setTimeout(() => { this.pending.delete(id); reject(new Error(method + " 超时")); }, this.timeoutMs);
      this.pending.set(id, { resolve: resolveCommand, reject, timer, method });
      try { this.socket.send(JSON.stringify({ id, method, params, ...(sessionId ? { sessionId } : {}) })); }
      catch (error) { clearTimeout(timer); this.pending.delete(id); reject(error); }
    });
  }

  /** 释放等待者；参数为失败原因，无返回值，无抛错；只在连接关闭或失败时调用。 */
  rejectPending(error) {
    for (const waiter of this.pending.values()) { clearTimeout(waiter.timer); waiter.reject(error); }
    this.pending.clear();
  }
}

/** 将 profile 的设备字段转为原生 CDP 设置；参数为发送函数和 profile，无返回值；字段/命令错误抛错，不等同于整份指纹注入。 */
async function applyEmulation(send, profile) {
  const nav = profile.navigator ?? {};
  const screen = profile.screen ?? {};
  if (nav.hardwareConcurrency !== undefined) await send("Emulation.setHardwareConcurrencyOverride", { hardwareConcurrency: nav.hardwareConcurrency });
  if (nav.maxTouchPoints !== undefined) await send("Emulation.setTouchEmulationEnabled", { enabled: nav.maxTouchPoints > 0, ...(nav.maxTouchPoints > 0 ? { maxTouchPoints: nav.maxTouchPoints } : {}) });
  if (screen.innerWidth && screen.innerHeight) await send("Emulation.setDeviceMetricsOverride", {
    width: screen.innerWidth, height: screen.innerHeight, deviceScaleFactor: screen.devicePixelRatio ?? 1,
    mobile: false, screenWidth: screen.width, screenHeight: screen.height,
  });
}

/** 传递独立Page配置；参数为发送函数、Context ID、顶层配置及可选profile，返回协议结果；Rust校验失败抛错，只影响未来文档。 */
async function applyPageOptions(send, browserContextId, options, profile) {
  const fingerprint = profile ? {
    name: options.fingerprint?.name ?? "quick-profile",
    cap: options.fingerprint?.cap ?? "shape",
    profile: options.fingerprint?.mode === "emulation-only" ? { navigator: Object.fromEntries(["language", "languages", "platform"].filter(key => profile.navigator?.[key] !== undefined).map(key => [key, profile.navigator[key]])) } : profile,
  } : undefined;
  return send("Emulation.setHuaibaoPageOptions", {
    browserContextId,
    ...(options.emulation !== undefined ? { emulation: options.emulation } : {}),
    ...(options.userAgent !== undefined ? { userAgent: options.userAgent } : {}),
    ...(options.acceptLanguage !== undefined ? { acceptLanguage: options.acceptLanguage } : {}),
    ...(options.userAgentData !== undefined ? { userAgentData: options.userAgentData } : {}),
    ...(options.memory !== undefined ? { memory: options.memory } : {}),
    ...(options.workerGlobalCount !== undefined ? { workerGlobalCount: options.workerGlobalCount } : {}),
    ...(options.workerBackends !== undefined ? { workerBackends: options.workerBackends } : {}),
    ...(options.canvasBackend !== undefined ? { canvasBackend: options.canvasBackend } : {}),
    ...(options.audioRendering !== undefined ? { audioRendering: options.audioRendering } : {}),
    ...(options.rendering !== undefined ? { rendering: options.rendering } : {}),
    ...(options.autoAdvanceClock !== undefined ? { autoAdvanceClock: options.autoAdvanceClock } : {}),
    ...(fingerprint ? { fingerprint } : {}),
  });
}

/** 执行一个完整示例；参数为配置路径，无返回值；配置、协议或导航失败抛错；只连接预先启动的 Moli。 */
async function main(configPath) {
  const baseDir = dirname(configPath);
  const options = JSON.parse(await readFile(configPath, "utf8"));
  if (options.emulation && typeof options.emulation === "object" && typeof options.emulation.file === "string") options.emulation.file = resolve(baseDir, options.emulation.file);
  assert.equal(typeof options.url, "string", "配置需要 url");
  if (options.fingerprint && !["emulation-only", "full"].includes(options.fingerprint.mode)) throw new Error("fingerprint.mode 只能是 emulation-only 或 full");
  const profile = options.fingerprint ? JSON.parse(await readFile(resolve(baseDir, options.fingerprint.file), "utf8")) : undefined;
  const timeoutMs = options.timeoutMs ?? 30000;
  const proxy = process.env.MOLI_PAGE_PROXY ?? options.proxy;
  const auth = options.proxyAuth;
  const username = auth ? process.env[auth.usernameEnv] : undefined;
  const password = auth ? process.env[auth.passwordEnv] : undefined;
  if (auth && (username === undefined || password === undefined)) throw new Error("代理认证环境变量未配置");
  const versionResponse = await fetch(new URL("/json/version", options.endpoint ?? "http://127.0.0.1:9333"), { signal: AbortSignal.timeout(timeoutMs) });
  assert.ok(versionResponse.ok, "Moli /json/version 请求失败");
  const version = await versionResponse.json();
  assert.equal(new URL(version.webSocketDebuggerUrl).pathname, "/devtools/browser/moli-browser", "示例只允许连接 Moli，请检查端口");
  const cdp = await Cdp.connect(version.webSocketDebuggerUrl, timeoutMs);
  let browserContextId;
  let pageSession;
  let loadTimer;
  let failRun;
  const failed = new Promise((_, reject) => { failRun = reject; });
  failed.catch(() => { });
  cdp.on("disconnect", failRun);
  const authAttempts = new Set();
  const sendPage = (method, params) => cdp.send(method, params, pageSession);
  cdp.on("Fetch.requestPaused", (event, session) => {
    if (session !== pageSession) return;
    sendPage("Fetch.continueRequest", { requestId: event.requestId }).catch(failRun);
  });
  cdp.on("Fetch.authRequired", (event, session) => {
    if (session !== pageSession) return;
    const provide = !!auth && event.authChallenge.source === "Proxy" && !authAttempts.has(event.requestId);
    authAttempts.add(event.requestId);
    sendPage("Fetch.continueWithAuth", { requestId: event.requestId, authChallengeResponse: provide ? { response: "ProvideCredentials", username, password } : { response: "CancelAuth" } }).catch(failRun);
  });
  cdp.on("Network.responseReceived", (event, session) => {
    if (session === pageSession && options.traceNetwork) console.error("[response]", event.response.status, event.type, event.response.url);
  });
  try {
    ({ browserContextId } = await cdp.send("Target.createBrowserContext", { disposeOnDetach: true, ...(proxy !== undefined ? { proxyServer: proxy } : {}), ...(options.proxyBypassList ? { proxyBypassList: options.proxyBypassList } : {}) }));
    const { targetId } = await cdp.send("Target.createTarget", { url: "about:blank", browserContextId });
    ({ sessionId: pageSession } = await cdp.send("Target.attachToTarget", { targetId, flatten: true }));
    await sendPage("Page.enable");
    await sendPage("Network.enable");
    if (options.headers) await sendPage("Network.setExtraHTTPHeaders", { headers: options.headers });
    await sendPage("Network.setPageResourceOptions", { resources: options.resources ?? {}, baseDir });
    if (profile) await applyEmulation(sendPage, profile);
    await applyPageOptions(sendPage, browserContextId, options, profile);
    console.error("已应用独立 Page 身份/堆上限和原生指纹配置；新建文档使用本次配置。");
    if (auth) await sendPage("Fetch.enable", { patterns: [{ urlPattern: "*", requestStage: "Request" }], handleAuthRequests: true });
    const loaded = new Promise((resolveLoad, reject) => {
      loadTimer = setTimeout(() => reject(new Error("等待 DOMContentLoaded 超时")), timeoutMs);
      const listener = (_, session) => {
        if (session !== pageSession) return;
        cdp.off("Page.domContentEventFired", listener);
        clearTimeout(loadTimer);
        resolveLoad();
      };
      cdp.on("Page.domContentEventFired", listener);
    });
    loaded.catch(() => { });
    const navigate = async () => {
      const result = await sendPage("Page.navigate", { url: options.url });
      if (result.errorText) throw new Error("导航失败: " + result.errorText);
      await loaded;
    };
    await Promise.race([navigate(), failed]);
    if (options.waitMs) await Promise.race([new Promise(done => setTimeout(done, options.waitMs)), failed]);
    const expression = options.evaluate ?? "({url:location.href,title:document.title,userAgent:navigator.userAgent,languages:navigator.languages,hardwareConcurrency:navigator.hardwareConcurrency,deviceMemory:navigator.deviceMemory,screen:[screen.width,screen.height],inner:[innerWidth,innerHeight],dpr:devicePixelRatio})";
    const evaluated = await Promise.race([sendPage("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }), failed]);
    if (evaluated.exceptionDetails) throw new Error("页面脚本执行失败: " + JSON.stringify(evaluated.exceptionDetails));
    console.log(JSON.stringify(evaluated.result.value ?? { type: evaluated.result.type, description: evaluated.result.description }, null, 2));
    if (options.keepOpen) {
      console.error("调试保持模式已开启；BrowserContext、Page、Rust 资源策略和 profile 将保持，按 Ctrl+C 清理并退出。");
      let interrupt;
      try { await Promise.race([new Promise(resolve => { interrupt = resolve; process.once("SIGINT", interrupt); }), failed]); }
      finally { process.off("SIGINT", interrupt); }
    }
  } finally {
    clearTimeout(loadTimer);
    if (browserContextId) await cdp.send("Target.disposeBrowserContext", { browserContextId }).catch(() => { });
    cdp.socket.close();
  }
}

/** 自检等待者清理与独立参数透传；无参数/返回值，断言失败抛错；资源规则由Rust回归，不在脚本重复实现。 */
async function selfTest() {
  const socket = new EventTarget();
  socket.send = () => { };
  const cdp = new Cdp(socket, 1000);
  const first = assert.rejects(cdp.send("Page.navigate"), /Moli 连接已关闭/);
  const second = assert.rejects(cdp.send("Fetch.continueRequest"), /Moli 连接已关闭/);
  socket.dispatchEvent(new Event("close"));
  await Promise.all([first, second]);
  assert.equal(cdp.pending.size, 0);
  const sent = [];
  const send = async (method, params) => sent.push({ method, params });
  const profile = { navigator: { userAgent: "ignored-profile-UA", userAgentData: { mobile: true }, language: "zh-CN", platform: "Win32", hardwareConcurrency: 4 }, performance: { memory: { jsHeapSizeLimit: 1 } } };
  await applyEmulation(send, profile);
  assert.deepEqual(sent.map(row => row.method), ["Emulation.setHardwareConcurrencyOverride"]);
  const options = { emulation: "chrome_148", userAgent: "top-UA", acceptLanguage: "zh-CN,zh;q=0.9", userAgentData: { brands: [], mobile: false, platform: "Windows" }, memory: { jsHeapSizeLimit: 4294967296 }, workerGlobalCount: 403, fingerprint: { mode: "full", name: "test", cap: "shape" } };
  await applyPageOptions(send, "context-a", options, profile);
  assert.deepEqual(sent.at(-1), { method: "Emulation.setHuaibaoPageOptions", params: { browserContextId: "context-a", emulation: options.emulation, userAgent: options.userAgent, acceptLanguage: options.acceptLanguage, userAgentData: options.userAgentData, memory: options.memory, workerGlobalCount: options.workerGlobalCount, fingerprint: { name: "test", cap: "shape", profile } } });
  await applyPageOptions(send, "context-b", { memory: { jsHeapSizeLimit: 12345 } });
  assert.deepEqual(sent.at(-1).params, { browserContextId: "context-b", memory: { jsHeapSizeLimit: 12345 } });
  await applyPageOptions(send, "context-c", { fingerprint: { mode: "emulation-only" } }, profile);
  assert.deepEqual(sent.at(-1).params.fingerprint.profile, { navigator: { language: "zh-CN", platform: "Win32" } });
  await applyPageOptions(send, "context-file", { emulation: { file: "transport-profile.example.json" } });
  assert.deepEqual(sent.at(-1).params.emulation, { file: "transport-profile.example.json" });
  await applyPageOptions(send, "context-workers", { workerBackends: { fileChecksum: "native" } });
  assert.deepEqual(sent.at(-1).params.workerBackends, { fileChecksum: "native" });
  await applyPageOptions(send, "context-rendering", { canvasBackend: "profile", audioRendering: false });
  assert.deepEqual(sent.at(-1).params, { browserContextId: "context-rendering", canvasBackend: "profile", audioRendering: false });
  await applyPageOptions(send, "context-render-flags", { rendering: { layout: false, styles: true, fonts: false } });
  assert.deepEqual(sent.at(-1).params, { browserContextId: "context-render-flags", rendering: { layout: false, styles: true, fonts: false } });
  console.log("PASS: 11 assertions; no browser connection");
}

export { Cdp, applyEmulation, applyPageOptions, main as runQuickPage };

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const task = process.argv[2] === "--self-test" ? selfTest() : main(resolve(process.argv[2] ?? fileURLToPath(new URL("../Huaibao/examples/page-options/quick-page-options.example.json", import.meta.url))));
  task.then(() => process.exit(0), error => { console.error(error.message); process.exit(1); });
}

