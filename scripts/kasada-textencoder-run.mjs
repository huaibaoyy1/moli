import { readFile, mkdir, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { Cdp } from "./quick-page.mjs";

const endpoint = process.env.MOLI_ENDPOINT ?? "http://127.0.0.1:9233";
const targetUrl = process.env.KASADA_URL ?? "https://api.crowdgen.com/149e9513-01fa-4fb0-aad4-566afd725d1b/2d206a39-8ed7-437e-a3be-862e0f06eea3/fp?x-kpsdk-v=j-1.2.973";
const proxy = process.env.MOLI_PAGE_PROXY ?? "http://127.0.0.1:7897";
const waitMs = Number(process.env.KASADA_WAIT_MS ?? 18000);

/**
 * 在 Moli 文档创建前安装同一份 TextEncoder 探针并读取最终值。
 * @returns {Promise<object>} Moli 页面上的 TextEncoder 调用记录、/tl响应和最终返回值。
 * @throws {Error} CDP连接、导航或脚本执行失败时抛出。
 * @注意 探针只摘要值，不保存完整指纹或请求正文；页面会受到包装函数影响，结果用于两端相对差异定位。
 */
async function run() {
    const probe = await readFile(resolve("scripts/kasada-textencoder-probe.js"), "utf8");
    const version = await (await fetch(new URL("/json/version", endpoint))).json();
    const cdp = await Cdp.connect(version.webSocketDebuggerUrl, 60000);
    let contextId;
    let sessionId;
    const result = { endpoint, targetUrl, tl: [], textEncoder: null, page: null };
    const send = (method, params = {}) => cdp.send(method, params, sessionId);
    const onResponse = (event, eventSession) => {
        if (eventSession !== sessionId || !/\/tl(?:\?|$)/.test(event.response?.url ?? "")) return;
        const row = { requestId: event.requestId, status: event.response.status, headers: event.response.headers };
        result.tl.push(row);
        send("Network.getResponseBody", { requestId: event.requestId }).then(body => { row.body = body.body; row.bodyLength = body.body.length; }).catch(error => { row.bodyError = String(error.message || error); });
    };
    cdp.on("Network.responseReceived", onResponse);
    try {
        ({ browserContextId: contextId } = await cdp.send("Target.createBrowserContext", { disposeOnDetach: true, proxyServer: proxy }));
        const { targetId } = await cdp.send("Target.createTarget", { url: "about:blank", browserContextId: contextId });
        ({ sessionId } = await cdp.send("Target.attachToTarget", { targetId, flatten: true }));
        await send("Runtime.enable");
        await send("Page.enable");
        await send("Network.enable");
        await send("Page.addScriptToEvaluateOnNewDocument", { source: probe });
        const loaded = new Promise((resolveLoad, reject) => {
            const timer = setTimeout(() => reject(new Error("DOMContentLoaded 等待超时")), 60000);
            const listener = (_, eventSession) => { if (eventSession === sessionId) { clearTimeout(timer); cdp.off("Page.domContentEventFired", listener); resolveLoad(); } };
            cdp.on("Page.domContentEventFired", listener);
        });
        const navigation = await send("Page.navigate", { url: targetUrl });
        if (navigation.errorText) throw new Error(navigation.errorText);
        await loaded;
        await new Promise(resolveWait => setTimeout(resolveWait, waitMs));
        const evaluated = await send("Runtime.evaluate", { expression: "(()=>{const p=TextEncoder.prototype;const d=key=>{const x=Object.getOwnPropertyDescriptor(p,key);return x?{enumerable:x.enumerable,configurable:x.configurable,writable:x.writable,length:x.value?.length,name:x.value?.name}:null};return {url:location.href,readyState:document.readyState,textEncoderLog:globalThis.__kasadaTextEncoderLog??[],last:globalThis.__kasadaTextEncoderLast,prototypeKeys:Object.keys(p),prototypeNames:Object.getOwnPropertyNames(p),descriptors:{encoding:d('encoding'),encode:d('encode'),encodeInto:d('encodeInto')}}})()", awaitPromise: true, returnByValue: true });
        result.page = evaluated.result?.value;
        result.textEncoder = result.page?.textEncoderLog ?? [];
        result.passed = result.tl.some(row => { try { return JSON.parse(row.body || "null")?.reload === true; } catch { return false; } });
    } finally {
        cdp.off("Network.responseReceived", onResponse);
        if (contextId) await cdp.send("Target.disposeBrowserContext", { browserContextId: contextId }).catch(() => { });
        cdp.socket.close();
    }
    const output = JSON.stringify(result, null, 2);
    console.log(output);
    if (process.env.KASADA_OUT) { const file = resolve(process.env.KASADA_OUT); await mkdir(dirname(file), { recursive: true }); await writeFile(file, output + "\n"); }
}

run().catch(error => { console.error("[kasada-textencoder] 失败:", error.stack || error); process.exitCode = 1; });
