import { readFile, mkdir, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { Cdp } from "./quick-page.mjs";

const endpoint = process.env.MOLI_ENDPOINT ?? "http://127.0.0.1:9233";
const targetUrl = process.env.KASADA_URL ?? "https://api.crowdgen.com/149e9513-01fa-4fb0-aad4-566afd725d1b/2d206a39-8ed7-437e-a3be-862e0f06eea3/fp?x-kpsdk-v=j-1.2.973";
const proxy = process.env.MOLI_PAGE_PROXY ?? "http://127.0.0.1:7897";
const profilePath = process.env.KASADA_PROFILE;

/**
 * 在Moli中回放已加载的同一份ips.js并记录TextEncoder实际输入。
 * @returns {Promise<object>} 初始页面调用和ips.js回放调用的编码值。
 * @throws {Error} CDP、导航或回放脚本执行失败时抛出。
 * @注意 回放会在页面内再次执行ips.js，仅用于与真实浏览器同脚本差异定位。
 */
async function run() {
    const probe = await readFile(resolve("scripts/kasada-textencoder-probe.js"), "utf8");
    const profile = profilePath ? JSON.parse(await readFile(resolve(profilePath), "utf8")) : null;
    const version = await (await fetch(new URL("/json/version", endpoint))).json();
    const cdp = await Cdp.connect(version.webSocketDebuggerUrl, 60000);
    let contextId;
    let sessionId;
    const send = (method, params = {}) => cdp.send(method, params, sessionId);
    try {
        ({ browserContextId: contextId } = await cdp.send("Target.createBrowserContext", { disposeOnDetach: true, proxyServer: proxy }));
        if (process.env.KASADA_MATCH_BROWSER === "1") { const configuredProfile = profile ?? { navigator: {}, screen: {} }; configuredProfile.navigator = { ...configuredProfile.navigator, language: "zh-CN", languages: ["zh-CN"], platform: "Win32", hardwareConcurrency: 20, deviceMemory: 16, maxTouchPoints: 10 }; configuredProfile.screen = { ...configuredProfile.screen, innerWidth: 1280, innerHeight: 720, width: 1920, height: 1080, availWidth: 1920, availHeight: 1032, outerWidth: 1904, outerHeight: 1016, devicePixelRatio: 1 }; await cdp.send("Emulation.setHuaibaoPageOptions", { browserContextId: contextId, userAgent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/157.0.0.0 Safari/537.36", acceptLanguage: "zh-CN", memory: { jsHeapSizeLimit: 10737418391 }, userAgentData: { brands: [{ brand: "Chromium", version: "157" }, { brand: "Google Chrome", version: "157" }], mobile: false, platform: "Windows" }, fingerprint: { name: profilePath ? "shape-profile" : "codex-browser", cap: "shape", profile: configuredProfile } }); }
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
        await new Promise(resolveWait => setTimeout(resolveWait, 12000));
        const expression = `(async()=>{const initial=globalThis.__kasadaTextEncoderLog??[];initial.length=0;if(globalThis.__kasadaApiLog){globalThis.__kasadaApiLog.fontsCheck.length=0;globalThis.__kasadaApiLog.measureText.length=0;globalThis.__kasadaApiLog.xhr.length=0}const src=[...document.scripts].find(s=>s.src.includes('/ips.js'))?.src;if(!src)return {initial,replay:[],error:'ips.js not found'};const code=await (await fetch(src)).text();try{(0,eval)(code)}catch(error){globalThis.__kasadaReplayError=String(error?.stack||error)}await new Promise(r=>setTimeout(r,5000));const intl=Intl.DateTimeFormat().resolvedOptions();const fontNames=['Microsoft Huihui - Chinese (Simplified, PRC)','Arial','Microsoft YaHei','SimSun'];return {initial,replay:globalThis.__kasadaTextEncoderLog??[],apiLog:globalThis.__kasadaApiLog,error:globalThis.__kasadaReplayError,keys:Object.keys(TextEncoder.prototype),names:Object.getOwnPropertyNames(TextEncoder.prototype),environment:{language:navigator.language,languages:[...navigator.languages],platform:navigator.platform,userAgent:navigator.userAgent,hardwareConcurrency:navigator.hardwareConcurrency,deviceMemory:navigator.deviceMemory,maxTouchPoints:navigator.maxTouchPoints,timezone:intl.timeZone,locale:intl.locale,screen:{width:screen.width,height:screen.height,availWidth:screen.availWidth,availHeight:screen.availHeight,colorDepth:screen.colorDepth,pixelDepth:screen.pixelDepth},window:{innerWidth,innerHeight,outerWidth,outerHeight,devicePixelRatio},fonts:document.fonts?{status:document.fonts.status,size:document.fonts.size,check:typeof document.fonts.check,results:Object.fromEntries(fontNames.map(n=>[n,document.fonts.check('12px "'+n+'"')]))}:null}}})()`;
        const evaluated = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
        const result = evaluated.result?.value ?? { exception: evaluated.exceptionDetails };
        console.log(JSON.stringify({ endpoint, targetUrl, result }, null, 2));
        if (process.env.KASADA_OUT) { const file = resolve(process.env.KASADA_OUT); await mkdir(dirname(file), { recursive: true }); await writeFile(file, JSON.stringify({ endpoint, targetUrl, result }, null, 2) + "\n"); }
    } finally {
        if (contextId) await cdp.send("Target.disposeBrowserContext", { browserContextId: contextId }).catch(() => { });
        cdp.socket.close();
    }
}

run().catch(error => { console.error("[kasada-replay] 失败:", error.stack || error); process.exitCode = 1; });

