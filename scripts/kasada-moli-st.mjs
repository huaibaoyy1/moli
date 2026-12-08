import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { createHash } from "node:crypto";
import { Cdp } from "./quick-page.mjs";

const endpoint = process.env.MOLI_ENDPOINT ?? "http://127.0.0.1:9223";
const targetUrl = process.env.KASADA_URL ?? "https://api.crowdgen.com/149e9513-01fa-4fb0-aad4-566afd725d1b/2d206a39-8ed7-437e-a3be-862e0f06eea3/fp?x-kpsdk-v=j-1.2.973";
const proxy = process.env.MOLI_PAGE_PROXY ?? "http://127.0.0.1:7897";
const waitMs = Number(process.env.KASADA_WAIT_MS ?? 12000);
const profilePath = process.env.KASADA_PROFILE;

/**
 * 判断请求是否属于 Kasada 取证链路。
 * @param {string} url 请求地址。
 * @returns {boolean} 是否需要保留该请求或响应。
 * @throws {TypeError} url 不是字符串时由 String 转换处理，不主动抛错。
 * @注意 只筛选 fp、ips.js 和 /tl，不拦截或修改页面请求。
 */
function isKasadaRequest(url) {
    return /\/tl(?:\?|$)|\/ips\.js(?:\?|$)|\/fp(?:\?|$)/.test(url);
}

/**
 * 将 CDP RemoteObject 转成不会触发页面 getter 的摘要。
 * @param {object} arg Runtime.consoleAPICalled 提供的远程对象。
 * @returns {object} 类型、描述和值摘要。
 * @throws {Error} 不抛出页面异常；无法读取的字段使用 undefined。
 * @注意 不调用 Runtime.callFunctionOn，避免反调试 getter 被额外触发。
 */
function summarizeConsoleArg(arg) {
    return {
        type: arg?.type,
        subtype: arg?.subtype,
        className: arg?.className,
        description: arg?.description,
        value: arg?.value,
        unserializableValue: arg?.unserializableValue,
    };
}

/**
 * 运行一次独立 Kasada CDP 诊断。
 * @returns {Promise<object>} 页面摘要、/tl响应、Console和异常事件。
 * @throws {Error} Moli连接、Context创建、导航或协议命令失败时抛错。
 * @注意 脚本只连接已启动的Moli，不启动Moli、不打开可见DevTools、不修改页面脚本。
 */
async function run() {
    const versionResponse = await fetch(new URL("/json/version", endpoint), { signal: AbortSignal.timeout(10000) });
    if (!versionResponse.ok) throw new Error(`Moli /json/version 返回 ${versionResponse.status}`);
    const version = await versionResponse.json();
    if (new URL(version.webSocketDebuggerUrl).pathname !== "/devtools/browser/moli-browser") throw new Error("指定端口不是Moli服务");
    const cdp = await Cdp.connect(version.webSocketDebuggerUrl, 60000);
    let browserContextId;
    let sessionId;
    const result = { endpoint, targetUrl, version, navigation: {}, tl: [], console: [], exceptions: [], failedRequests: [], api: null };
    const sendPage = (method, params = {}) => cdp.send(method, params, sessionId);
    const pendingBodies = new Set();
    const onConsole = (event, eventSession) => {
        if (eventSession !== sessionId) return;
        result.console.push({ type: event.type, args: (event.args ?? []).map(summarizeConsoleArg), executionContextId: event.executionContextId, stackTrace: event.stackTrace });
    };
    const onException = (event, eventSession) => {
        if (eventSession !== sessionId) return;
        const details = event.exceptionDetails ?? {};
        result.exceptions.push({ text: details.text, url: details.url, lineNumber: details.lineNumber, columnNumber: details.columnNumber, exception: details.exception?.description ?? details.exception?.value });
    };
    const onRequest = (event, eventSession) => {
        if (eventSession !== sessionId || !/\/tl(?:\?|$)/.test(event.request?.url ?? "")) return;
        const body = event.request.postData ?? "";
        const row = result.tl.find(item => item.requestId === event.requestId) ?? { requestId: event.requestId, url: event.request.url };
        row.request = { method: event.request.method, headers: Object.fromEntries(Object.entries(event.request.headers ?? {}).filter(([key]) => /^(x-kpsdk-|content-type|origin|referer|user-agent|accept|cookie)/i.test(key))), bodyLength: body.length, bodySha256: createHash("sha256").update(body).digest("hex") };
        if (!result.tl.includes(row)) result.tl.push(row);
    };
    const onResponse = (event, eventSession) => {
        if (eventSession !== sessionId || !isKasadaRequest(event.response?.url ?? "")) return;
        const headers = Object.fromEntries(Object.entries(event.response.headers ?? {}).filter(([key]) => /^(x-kpsdk-|content-type|server|date)/i.test(key)));
        const row = result.tl.find(item => item.requestId === event.requestId) ?? { requestId: event.requestId, url: event.response.url };
        Object.assign(row, { status: event.response.status, mimeType: event.response.mimeType, headers });
        if (!result.tl.includes(row)) result.tl.push(row);
    };
    const onLoadingFinished = (event, eventSession) => {
        if (eventSession !== sessionId) return;
        const row = result.tl.find(item => item.requestId === event.requestId);
        if (!row) return;
        const task = sendPage("Network.getResponseBody", { requestId: event.requestId }).then(bodyResult => {
            const bodyText = bodyResult.base64Encoded ? Buffer.from(bodyResult.body, "base64").toString("utf8") : bodyResult.body;
            row.bodyLength = bodyText.length;
            try { row.bodyJson = JSON.parse(bodyText); }
            catch { row.bodyPreview = bodyText.slice(0, 500); }
            if (process.env.KASADA_DUMP_BODY === "1") row.body = bodyText;
        }).catch(error => { row.bodyError = String(error.message || error); });
        pendingBodies.add(task);
        task.finally(() => pendingBodies.delete(task)).catch(() => { });
    };
    const onFailedRequest = (event, eventSession) => {
        if (eventSession === sessionId && isKasadaRequest(event.request?.url ?? "")) result.failedRequests.push({ url: event.request.url, errorText: event.errorText, blockedReason: event.blockedReason });
    };
    cdp.on("Runtime.consoleAPICalled", onConsole);
    cdp.on("Runtime.exceptionThrown", onException);
    cdp.on("Network.requestWillBeSent", onRequest);
    cdp.on("Network.responseReceived", onResponse);
    cdp.on("Network.loadingFinished", onLoadingFinished);
    cdp.on("Network.loadingFailed", onFailedRequest);
    try {
        const contextParams = { disposeOnDetach: true };
        if (proxy) contextParams.proxyServer = proxy;
        ({ browserContextId } = await cdp.send("Target.createBrowserContext", contextParams));
        if (process.env.KASADA_MATCH_BROWSER === "1") { const configuredProfile = profilePath ? JSON.parse(await readFile(resolve(profilePath), "utf8")) : { navigator: {}, screen: {} }; configuredProfile.navigator = { ...configuredProfile.navigator, language: "zh-CN", languages: ["zh-CN"], platform: "Win32", hardwareConcurrency: 20, deviceMemory: 16, maxTouchPoints: 10 }; configuredProfile.screen = { ...configuredProfile.screen, innerWidth: 1280, innerHeight: 720, width: 1920, height: 1080, availWidth: 1920, availHeight: 1032, outerWidth: 1904, outerHeight: 1016, devicePixelRatio: 1 }; await cdp.send("Emulation.setHuaibaoPageOptions", { browserContextId, userAgent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/157.0.0.0 Safari/537.36", acceptLanguage: "zh-CN", memory: { jsHeapSizeLimit: 10737418391 }, userAgentData: { brands: [{ brand: "Chromium", version: "157" }, { brand: "Google Chrome", version: "157" }], mobile: false, platform: "Windows" }, fingerprint: { name: profilePath ? "shape-profile" : "codex-browser", cap: "shape", profile: configuredProfile } }); }
        const { targetId } = await cdp.send("Target.createTarget", { url: "about:blank", browserContextId });
        ({ sessionId } = await cdp.send("Target.attachToTarget", { targetId, flatten: true }));
        await sendPage("Runtime.enable");
        await sendPage("Page.enable");
        await sendPage("Network.enable");
        const loaded = new Promise((resolveLoad, reject) => {
            const timer = setTimeout(() => reject(new Error("DOMContentLoaded 等待超时")), 60000);
            const listener = (_, eventSession) => {
                if (eventSession !== sessionId) return;
                clearTimeout(timer);
                cdp.off("Page.domContentEventFired", listener);
                resolveLoad();
            };
            cdp.on("Page.domContentEventFired", listener);
        });
        const navigation = await sendPage("Page.navigate", { url: targetUrl });
        result.navigation = { errorText: navigation.errorText, frameId: navigation.frameId };
        if (navigation.errorText) throw new Error(`导航失败: ${navigation.errorText}`);
        await loaded;
        await new Promise(resolveWait => setTimeout(resolveWait, waitMs));
        await Promise.all([...pendingBodies]);
        result.passed = result.tl.some(row => row.bodyJson?.reload === true);
        const evaluated = await sendPage("Runtime.evaluate", {
            expression: `({url:location.href,readyState:document.readyState,userAgent:navigator.userAgent,cryptoSubtle:typeof crypto?.subtle,compressionStream:typeof CompressionStream,transformStream:typeof TransformStream,writableGetWriter:typeof WritableStream?.prototype?.getWriter})`,
            awaitPromise: true,
            returnByValue: true,
        });
        if (evaluated.exceptionDetails) result.api = { exception: evaluated.exceptionDetails };
        else result.api = evaluated.result?.value;
        result.complete = true;
    } finally {
        cdp.off("Runtime.consoleAPICalled", onConsole);
        cdp.off("Runtime.exceptionThrown", onException);
        cdp.off("Network.requestWillBeSent", onRequest);
        cdp.off("Network.responseReceived", onResponse);
        cdp.off("Network.loadingFinished", onLoadingFinished);
        cdp.off("Network.loadingFailed", onFailedRequest);
        if (browserContextId) await cdp.send("Target.disposeBrowserContext", { browserContextId }).catch(() => { });
        cdp.socket.close();
    }
    const output = JSON.stringify(result, null, 2);
    console.log(output);
    if (process.env.KASADA_OUT) {
        const file = resolve(process.env.KASADA_OUT);
        await mkdir(dirname(file), { recursive: true });
        await writeFile(file, output + "\n");
        console.error(`[kasada] 已写入 ${file}`);
    }
}

run().catch(error => {
    console.error("[kasada] 诊断失败:", error.stack || error);
    process.exitCode = 1;
});


