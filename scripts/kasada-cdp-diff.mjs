import { Cdp } from "./quick-page.mjs";
import { createHash } from "node:crypto";

const targetUrl = process.env.KASADA_URL ?? "https://api.crowdgen.com/149e9513-01fa-4fb0-aad4-566afd725d1b/2d206a39-8ed7-437e-a3be-862e0f06eea3/fp?x-kpsdk-v=j-1.2.973";
const moliEndpoint = process.env.MOLI_ENDPOINT ?? "http://127.0.0.1:9223";
const browserEndpoint = process.env.BROWSER_ENDPOINT;
const waitMs = Number(process.env.KASADA_WAIT_MS ?? 12000);

/**
 * 判断地址是否属于 Kasada 关键请求。
 * @param {string} url 请求地址。
 * @returns {boolean} 是否属于 fp、ips.js 或 /tl。
 * @throws {TypeError} 不主动抛出，调用方传入的值会被正则安全转换。
 * @注意 只读筛选请求，不修改任何网络请求。
 */
function isKasadaRequest(url) {
    return /\/tl(?:\?|$)|\/ips\.js(?:\?|$)|\/fp(?:\?|$)/.test(String(url));
}

/**
 * 读取并摘要一个 CDP Console 远程参数。
 * @param {object} arg Runtime.consoleAPICalled 的 RemoteObject。
 * @returns {object} 不触发页面 getter 的类型和描述摘要。
 * @throws {Error} 不抛出页面异常；缺失字段保留为 undefined。
 * @注意 不调用 Runtime.callFunctionOn，避免干扰反调试 getter。
 */
function summarizeConsoleArg(arg) {
    return { type: arg?.type, subtype: arg?.subtype, className: arg?.className, description: arg?.description, value: arg?.value, unserializableValue: arg?.unserializableValue };
}

/**
 * 采集一个 CDP endpoint 的 Kasada 页面行为。
 * @param {string} label 端点名称：Moli 或 browser。
 * @param {string} endpoint CDP 浏览器 endpoint。
 * @param {object} options 代理配置和是否要求 Moli 服务。
 * @returns {Promise<object>} API、Console、异常、网络响应和最终 reload 判定。
 * @throws {Error} endpoint 不可连接、目标创建失败或协议调用失败时抛错。
 * @注意 两侧使用同一 URL 和同一等待时间，分别串行采集，避免会话相互污染。
 */
async function collect(label, endpoint, options = {}) {
    const versionResponse = await fetch(new URL("/json/version", endpoint), { signal: AbortSignal.timeout(10000) });
    if (!versionResponse.ok) throw new Error(`${label} /json/version 返回 ${versionResponse.status}`);
    const version = await versionResponse.json();
    if (options.requireMoli && new URL(version.webSocketDebuggerUrl).pathname !== "/devtools/browser/moli-browser") throw new Error(`${label} endpoint 不是 Moli`);
    const cdp = await Cdp.connect(version.webSocketDebuggerUrl, 60000);
    let contextId;
    let sessionId;
    const result = { label, endpoint, version, targetUrl, tl: [], console: [], exceptions: [], failedRequests: [], api: null, passed: false };
    const pendingBodies = new Set();
    const sendPage = (method, params = {}) => cdp.send(method, params, sessionId);
    const onConsole = (event, eventSession) => {
        if (eventSession === sessionId) result.console.push({ type: event.type, args: (event.args ?? []).map(summarizeConsoleArg), stackTrace: event.stackTrace });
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
        if (eventSession !== sessionId || !isKasadaRequest(event.response?.url)) return;
        const url = event.response.url;
        const headers = Object.fromEntries(Object.entries(event.response.headers ?? {}).filter(([key]) => /^(x-kpsdk-|content-type|date|server)/i.test(key)));
        const row = result.tl.find(item => item.requestId === event.requestId) ?? { requestId: event.requestId, url };
        Object.assign(row, { status: event.response.status, headers });
        if (!result.tl.includes(row)) result.tl.push(row);
    };
    const onLoadingFinished = (event, eventSession) => {
        if (eventSession !== sessionId) return;
        const row = result.tl.find(item => item.requestId === event.requestId);
        if (!row) return;
        const task = sendPage("Network.getResponseBody", { requestId: event.requestId }).then(body => {
            const text = body.base64Encoded ? Buffer.from(body.body, "base64").toString("utf8") : body.body;
            row.bodyLength = text.length;
            try { row.bodyJson = JSON.parse(text); }
            catch { row.bodyPreview = text.slice(0, 500); }
        }).catch(error => { row.bodyError = String(error.message || error); });
        pendingBodies.add(task);
        task.finally(() => pendingBodies.delete(task)).catch(() => { });
    };
    const onFailed = (event, eventSession) => { if (eventSession === sessionId && isKasadaRequest(event.request?.url)) result.failedRequests.push({ url: event.request.url, errorText: event.errorText, blockedReason: event.blockedReason }); };
    cdp.on("Runtime.consoleAPICalled", onConsole);
    cdp.on("Runtime.exceptionThrown", onException);
    cdp.on("Network.requestWillBeSent", onRequest);
    cdp.on("Network.responseReceived", onResponse);
    cdp.on("Network.loadingFinished", onLoadingFinished);
    cdp.on("Network.loadingFailed", onFailed);
    try {
        const contextParams = { disposeOnDetach: true };
        if (options.proxy) contextParams.proxyServer = options.proxy;
        ({ browserContextId: contextId } = await cdp.send("Target.createBrowserContext", contextParams));
        const { targetId } = await cdp.send("Target.createTarget", { url: "about:blank", browserContextId: contextId });
        ({ sessionId } = await cdp.send("Target.attachToTarget", { targetId, flatten: true }));
        await sendPage("Runtime.enable");
        await sendPage("Page.enable");
        await sendPage("Network.enable");
        const loaded = new Promise((resolveLoad, reject) => {
            const timer = setTimeout(() => reject(new Error(`${label} DOMContentLoaded 超时`)), 60000);
            const listener = (_, eventSession) => { if (eventSession === sessionId) { clearTimeout(timer); cdp.off("Page.domContentEventFired", listener); resolveLoad(); } };
            cdp.on("Page.domContentEventFired", listener);
        });
        const navigation = await sendPage("Page.navigate", { url: targetUrl });
        if (navigation.errorText) throw new Error(`${label} 导航失败: ${navigation.errorText}`);
        await loaded;
        await new Promise(resolveWait => setTimeout(resolveWait, waitMs));
        await Promise.all([...pendingBodies]);
        result.passed = result.tl.some(row => row.bodyJson?.reload === true);
        const evaluated = await sendPage("Runtime.evaluate", {
            expression: `({url:location.href,readyState:document.readyState,userAgent:navigator.userAgent,dateParse:typeof Date.parse,errorStackGetter:!!Object.getOwnPropertyDescriptor(Error.prototype,"stack")?.get,bind:typeof Function.prototype.bind,cryptoSubtle:typeof crypto?.subtle,compressionStream:typeof CompressionStream,transformStream:typeof TransformStream,writableGetWriter:typeof WritableStream?.prototype?.getWriter})`,
            awaitPromise: true,
            returnByValue: true,
        });
        result.api = evaluated.exceptionDetails ? { exception: evaluated.exceptionDetails } : evaluated.result?.value;
        return result;
    } finally {
        cdp.off("Runtime.consoleAPICalled", onConsole);
        cdp.off("Runtime.exceptionThrown", onException);
        cdp.off("Network.requestWillBeSent", onRequest);
        cdp.off("Network.responseReceived", onResponse);
        cdp.off("Network.loadingFinished", onLoadingFinished);
        cdp.off("Network.loadingFailed", onFailed);
        if (contextId) await cdp.send("Target.disposeBrowserContext", { browserContextId: contextId }).catch(() => { });
        cdp.socket.close();
    }
}

/**
 * 顺序运行 Moli 与真实浏览器对照并输出字段差异。
 * @returns {Promise<void>} 输出 JSON 结果和 API 差异。
 * @throws {Error} 未配置 BROWSER_ENDPOINT 或任一 endpoint 采集失败时抛错。
 * @注意 BROWSER_ENDPOINT 必须是用户已启动的真实浏览器 CDP endpoint；脚本不会启动浏览器。
 */
async function run() {
    if (!browserEndpoint) throw new Error("请设置 BROWSER_ENDPOINT，例如 http://127.0.0.1:9222");
    const moli = await collect("Moli", moliEndpoint, { requireMoli: true, proxy: process.env.MOLI_PAGE_PROXY ?? "http://127.0.0.1:7897" });
    const browser = await collect("browser", browserEndpoint);
    const keys = new Set([...Object.keys(moli.api ?? {}), ...Object.keys(browser.api ?? {})]);
    const apiDiff = [...keys].filter(key => JSON.stringify(moli.api?.[key]) !== JSON.stringify(browser.api?.[key])).map(key => ({ key, moli: moli.api?.[key], browser: browser.api?.[key] }));
    console.log(JSON.stringify({ targetUrl, moli, browser, apiDiff, passed: { moli: moli.passed, browser: browser.passed } }, null, 2));
}

run().catch(error => { console.error("[kasada-diff] 失败:", error.stack || error); process.exitCode = 1; });
