import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { createHash } from "node:crypto";
import { Cdp } from "./quick-page.mjs";

const endpoint = process.env.MOLI_ENDPOINT ?? "http://127.0.0.1:9223";
const targetUrl = process.env.KASADA_URL ?? "https://app.crowdgen.com/";
const proxy = process.env.MOLI_PAGE_PROXY ?? "";
const waitMs = Number(process.env.KASADA_WAIT_MS ?? 15000);
const probe = await readFile(new URL("./kasada-textencoder-probe.js", import.meta.url), "utf8");
const bindProbe = `(() => { const proto = Function.prototype; const descriptor = Object.getOwnPropertyDescriptor(proto, "bind"); const original = descriptor?.value; if (typeof original !== "function") return; const summarize = value => { let tag; let ctor; let primitive; let source = null; let protoTag = null; let protoCtor = null; let isFunction = typeof value === "function"; let instanceofFunction = false; try { tag = Object.prototype.toString.call(value); ctor = value?.constructor?.name; primitive = value === null || (typeof value !== "object" && typeof value !== "function") ? value : undefined; instanceofFunction = isFunction && value instanceof Function; if (isFunction) source = Function.prototype.toString.call(value).slice(0, 240); const valueProto = value !== null && (typeof value === "object" || typeof value === "function") ? Object.getPrototypeOf(value) : null; if (valueProto) { protoTag = Object.prototype.toString.call(valueProto); protoCtor = valueProto?.constructor?.name ?? null; } } catch { tag = "<throws>"; } return { type: typeof value, tag, ctor: ctor ?? null, primitive, isFunction, instanceofFunction, source, protoTag, protoCtor, keys: value && typeof value === "object" ? Object.keys(value).slice(0, 8) : [], length: value?.length }; }; const vmState = state => { try { return { m: Array.from(state?.m ?? []).slice(0, 20).map(summarize), T: Array.from(state?.T ?? []).slice(0, 20).map(summarize) }; } catch (error) { return { error: error.name }; } }; const probeResolver = (resolver, state) => { try { const clone = { m: Array.from(state?.m ?? []), T: state?.T }; return Array.from({ length: 4 }, () => summarize(resolver(clone))); } catch (error) { return [{ error: error.name }]; } }; const wrapped = function(...args) { if (typeof this !== "function") { debugger; let callerSource = null; let callerArgs = null; let resolverSource = null; let vm = null; let identity = null; let resolverOutputs = null; try { const caller = wrapped.caller; callerSource = caller ? Function.prototype.toString.call(caller).slice(0, 2000) : null; callerArgs = caller?.arguments ? Array.from(caller.arguments, summarize) : null; resolverSource = caller?.arguments?.[1] ? Function.prototype.toString.call(caller.arguments[1]).slice(0, 1000) : null; vm = vmState(caller?.arguments?.[0]); resolverOutputs = probeResolver(caller?.arguments?.[1], caller?.arguments?.[0]); identity = { window: this === globalThis, self: this === self, top: this === top, parent: this === parent, frames: this === frames }; } catch (error) { callerSource = "<unavailable:" + error.name + ">"; } console.log("KASADA_BIND_NON_FUNCTION:" + JSON.stringify({ receiver: summarize(this), identity, args: args.map(summarize), callerSource, callerArgs, resolverSource, vm, resolverOutputs, stack: String(new Error().stack || "").split("\\n").slice(2, 8) })); } return Reflect.apply(original, this, args); }; Object.defineProperty(wrapped, "name", { value: "bind" }); Object.defineProperty(proto, "bind", { ...descriptor, value: wrapped }); })();`;
const bindAllProbe = `(() => { const proto = Function.prototype; const descriptor = Object.getOwnPropertyDescriptor(proto, "bind"); const original = descriptor?.value; if (typeof original !== "function") return; const wrapped = function(...args) { const caller = wrapped.caller; const state = caller?.arguments?.[0]; const receiverSource = typeof this === "function" ? Function.prototype.toString.call(this).slice(0, 180) : ""; if (receiverSource.includes("var f=t()") && state?.m) console.log("KASADA_BIND_ALL:" + JSON.stringify({ receiver: { type: typeof this, tag: Object.prototype.toString.call(this), name: this?.name ?? null }, state: Array.from(state.m).slice(0, 8).map(value => ({ type: typeof value, tag: Object.prototype.toString.call(value), name: value?.name ?? null, primitive: value === null || (typeof value !== "object" && typeof value !== "function") ? value : undefined, keys: value && (typeof value === "object" || typeof value === "function") ? Object.keys(value).slice(0, 8) : [] })) })); return Reflect.apply(original, this, args); }; Object.defineProperty(wrapped, "name", { value: "bind" }); Object.defineProperty(proto, "bind", { ...descriptor, value: wrapped }); })();`;
const vmProbe = `(() => { const OriginalFunction = Function; const wrappedFunction = function(...args) { const source = String(args.at(-1) ?? ""); const generated = OriginalFunction(...args); if (!source.includes("Function.bind.apply")) return generated; return function(...callArgs) { const resolver = callArgs[1]; let index = 0; const proxy = new Proxy(resolver, { apply(target, thisArg, forwarded) { const value = Reflect.apply(target, thisArg, forwarded); let tag; let ctor; try { tag = Object.prototype.toString.call(value); ctor = value?.constructor?.name; } catch { tag = "<throws>"; } console.log("KASADA_VM_RESOLVER:" + JSON.stringify({ index: index++, argType: typeof forwarded[0], argTag: Object.prototype.toString.call(forwarded[0]), argKeys: forwarded[0] && typeof forwarded[0] === "object" ? Object.keys(forwarded[0]).slice(0, 12) : [], valueType: typeof value, valueTag: tag, valueCtor: ctor ?? null })); return value; } }); callArgs[1] = proxy; return Reflect.apply(generated, this, callArgs); }; }; Object.setPrototypeOf(wrappedFunction, OriginalFunction); wrappedFunction.prototype = OriginalFunction.prototype; globalThis.Function = wrappedFunction; })();`;
const codecProbe = `(() => { for (const name of ["encoding", "encode", "encodeInto"]) { const descriptor = Object.getOwnPropertyDescriptor(TextEncoder.prototype, name); if (descriptor) Object.defineProperty(TextEncoder.prototype, name, { ...descriptor, enumerable: false }); } for (const name of ["encoding", "fatal", "ignoreBOM", "decode"]) { const descriptor = Object.getOwnPropertyDescriptor(TextDecoder.prototype, name); if (descriptor) Object.defineProperty(TextDecoder.prototype, name, { ...descriptor, enumerable: false }); } })();`;
const codecWarmup = `(() => { try { void new TextEncoder(); void new TextDecoder(); } catch {} })();`;
const timezoneProbe = `(() => { const original = Date.prototype.toString; Object.defineProperty(Date.prototype, "toString", { ...Object.getOwnPropertyDescriptor(Date.prototype, "toString"), value: function(...args) { return original.apply(this, args).replace("中国标准时间", "China Standard Time"); } }); })();`;
const selfTopProbe = `(() => { try { for (const name of ["parent", "top"]) Object.defineProperty(globalThis, name, { configurable: true, get: () => globalThis }); } catch {} })();`;
const lengthProbe = `(() => { try { Object.defineProperty(globalThis, "length", { configurable: true, value: 0 }); } catch {} })();`;
const earlyProbe = `(() => { const s = value => { try { return { type: typeof value, tag: Object.prototype.toString.call(value), name: value?.name, ctor: value?.constructor?.name }; } catch (error) { return { error: error.name }; } }; let dateSample = null; let intlOptions = null; let windowSurface = null; try { dateSample = new Date(0).toString(); intlOptions = new Intl.DateTimeFormat().resolvedOptions(); windowSurface = { keys: Object.keys(window).slice(0, 16), length: window.length, index0: s(window[0]), index1: s(window[1]), window: s(window.window), self: s(window.self), parent: s(window.parent), top: s(window.top), frames: s(window.frames), parentEqGlobal: window.parent === globalThis, topEqGlobal: window.top === globalThis, framesEqGlobal: window.frames === globalThis }; } catch {} globalThis.__kasadaEarlySurface = { url: location.href, textEncoder: s(globalThis.TextEncoder), textEncoderPrototype: s(globalThis.TextEncoder?.prototype), textEncoderEncode: s(globalThis.TextEncoder?.prototype?.encode), windowConstructor: s(globalThis.constructor), windowInterface: s(globalThis.Window), intl: s(globalThis.Intl), date: s(globalThis.Date), dateSample, intlOptions, windowSurface }; })();`;
const functionSurfaceProbe = `(() => { const s = value => { try { return { type: typeof value, tag: Object.prototype.toString.call(value), name: value?.name, ctor: value?.constructor?.name, instanceofFunction: typeof value === "function" && value instanceof Function, source: typeof value === "function" ? Function.prototype.toString.call(value).slice(0, 180) : null, keys: value && typeof value === "object" ? Object.keys(value).slice(0, 12) : [] }; } catch (error) { return { error: error.name }; } }; try { const constructorResult = new Function("return 1"); const returnedFunction = new Function("return function(){ return 2; }")(); globalThis.__kasadaFunctionSurface = { constructorResult: s(constructorResult), returnedFunction: s(returnedFunction), bind: s(Function.prototype.bind), apply: s(Function.prototype.apply) }; } catch (error) { globalThis.__kasadaFunctionSurface = { error: error.name + ":" + error.message }; } })();`;
const injectedProbe = [earlyProbe, functionSurfaceProbe, process.env.KASADA_FORCE_LENGTH_ZERO === "1" ? lengthProbe : "", process.env.KASADA_FORCE_SELF_TOP === "1" ? selfTopProbe : "", process.env.KASADA_EN_TIMEZONE === "1" ? timezoneProbe : "", probe, process.env.KASADA_EAGER_CODECS === "1" ? codecWarmup : "", process.env.KASADA_STANDARD_CODECS === "1" ? codecProbe : "", process.env.KASADA_BIND_ALL === "1" ? bindAllProbe : "", process.env.KASADA_BIND_PROBE === "1" ? bindProbe : "", process.env.KASADA_VM_PROBE === "1" ? vmProbe : ""].filter(Boolean).join("\n");

/** 判断 URL 是否属于 Kasada 请求。@param {string} url URL。@returns {boolean} 是否命中。@throws {TypeError} 不主动抛出。@注意只筛选请求，不修改网络。 */
function isKasada(url) { return /\/(?:tl|fp|ips\.js)(?:\?|$)/.test(url); }

/** 运行带 iframe/Worker Target 自动附着的 Moli 诊断。@returns {Promise<object>} Target、网络和页面异常证据。@throws {Error} CDP 或导航失败时抛出。@注意只连接已启动的 Moli。 */
async function run() {
    const versionResponse = await fetch(new URL("/json/version", endpoint), { signal: AbortSignal.timeout(10000) });
    if (!versionResponse.ok) throw new Error(`Moli /json/version 返回 ${versionResponse.status}`);
    const version = await versionResponse.json();
    const cdp = await Cdp.connect(version.webSocketDebuggerUrl, 60000);
    const result = { endpoint, targetUrl, version, targets: [], contexts: [], kasada: [], exceptions: [], console: [], debugScripts: [], debugSources: [], breakpoints: [], paused: [], xhr: [], navigation: {}, autoAttach: null };
    const sessions = new Map();
    const bodyTasks = new Set();
    const debugTasks = new Set();
    const contextTasks = new Set();
    const breakpointTasks = new Set();
    let browserContextId;
    let rootTargetId;
    let rootSessionId;
    const ensureSession = async (sessionId, targetInfo, waiting) => {
        if (!sessionId || sessions.has(sessionId)) return;
        sessions.set(sessionId, { sessionId, targetInfo });
        result.targets.push({ sessionId, targetId: targetInfo?.targetId, type: targetInfo?.type, url: targetInfo?.url, openerId: targetInfo?.openerId });
        const send = (method, params = {}) => cdp.send(method, params, sessionId);
        if (waiting && targetInfo?.type === "worker") await send("Runtime.runIfWaitingForDebugger").catch(() => { });
        await send("Runtime.enable");
        // Debugger只挂根Page；Worker Inspector会在短生命周期内取消请求。
        await send("Network.enable");
        await send("Page.enable").catch(() => { });
        if (process.env.KASADA_DEBUGGER === "1" && targetInfo?.type !== "worker") await send("Debugger.enable").catch(() => { });
        await send("Page.addScriptToEvaluateOnNewDocument", { source: injectedProbe }).catch(() => { });
        if (waiting && targetInfo?.type !== "worker") await send("Runtime.runIfWaitingForDebugger").catch(() => { });
    };
    const onAttached = (event) => {
        const childSessionId = event?.sessionId;
        const targetInfo = event?.targetInfo ?? {};
        ensureSession(childSessionId, targetInfo, event?.waitingForDebugger).catch(error => result.exceptions.push({ source: "Target.attachedToTarget", sessionId: childSessionId, error: String(error.message || error) }));
    };
    const onDetached = (event) => { if (event?.sessionId) sessions.delete(event.sessionId); };
    const onRequest = (event, eventSession) => {
        if (!isKasada(event.request?.url ?? "")) return;
        const row = result.kasada.find(item => item.requestId === event.requestId && item.sessionId === eventSession) ?? { requestId: event.requestId, sessionId: eventSession, url: event.request.url };
        row.request = { method: event.request.method, headers: Object.fromEntries(Object.entries(event.request.headers ?? {}).filter(([key]) => /^(x-kpsdk-|content-type|origin|referer|user-agent|accept)/i.test(key))), bodyLength: (event.request.postData ?? "").length, bodySha256: createHash("sha256").update(event.request.postData ?? "").digest("hex") };
        if (!result.kasada.includes(row)) result.kasada.push(row);
    };
    const onResponse = (event, eventSession) => {
        if (!isKasada(event.response?.url ?? "")) return;
        const row = result.kasada.find(item => item.requestId === event.requestId && item.sessionId === eventSession) ?? { requestId: event.requestId, sessionId: eventSession, url: event.response.url };
        Object.assign(row, { status: event.response.status, mimeType: event.response.mimeType, headers: Object.fromEntries(Object.entries(event.response.headers ?? {}).filter(([key]) => /^(x-kpsdk-|content-type|server|date)/i.test(key))) });
        if (!result.kasada.includes(row)) result.kasada.push(row);
    };
    const onFinished = (event, eventSession) => {
        const row = result.kasada.find(item => item.requestId === event.requestId && item.sessionId === eventSession);
        if (!row) return;
        const task = cdp.send("Network.getResponseBody", { requestId: event.requestId }, eventSession).then(body => {
            const text = body.base64Encoded ? Buffer.from(body.body, "base64").toString("utf8") : body.body;
            row.bodyLength = text.length;
            try { row.bodyJson = JSON.parse(text); } catch { row.bodyPreview = text.slice(0, 500); }
            if (process.env.KASADA_DUMP_BODY === "1") row.body = text;
        }).catch(error => { row.bodyError = String(error.message || error); });
        bodyTasks.add(task);
        task.finally(() => bodyTasks.delete(task)).catch(() => { });
    };
    const onException = (event, eventSession) => { const details = event.exceptionDetails ?? {}; result.exceptions.push({ sessionId: eventSession, text: details.text, url: details.url, lineNumber: details.lineNumber, columnNumber: details.columnNumber, exception: details.exception?.description ?? details.exception?.value }); };
    const onContext = (event, eventSession) => {
        if (!event?.context?.id) return;
        const task = cdp.send("Runtime.evaluate", { contextId: event.context.id, expression: "(() => { const d=Object.getOwnPropertyDescriptor(globalThis.HTMLIFrameElement?.prototype||{},'srcdoc'); const b=Object.getOwnPropertyDescriptor(Function.prototype,'bind'); const a=Object.getOwnPropertyDescriptor(Function.prototype,'apply'); const fd=Object.getOwnPropertyDescriptor(globalThis,'Function'); const unknown='__moli_unknown_9f3e'; const summarize=v=>({type:typeof v,tag:Object.prototype.toString.call(v),name:v?.name,ctor:v?.constructor?.name}); let dateSample=null;let intlOptions=null;try{dateSample=new Date(0).toString();intlOptions=new Intl.DateTimeFormat().resolvedOptions();}catch{} return {contextId:globalThis.__contextId||null,url:location.href,frameId:globalThis===top?'top':'child',srcdoc:{get:typeof d?.get,set:typeof d?.set,enumerable:d?.enumerable},bind:{type:typeof b?.value,name:b?.value?.name},apply:{type:typeof a?.value,name:a?.value?.name},windowBind:typeof globalThis.bind,windowCtor:globalThis.constructor?.name,functionGlobal:{type:typeof globalThis.Function,writable:fd?.writable,configurable:fd?.configurable,enumerable:fd?.enumerable,same:globalThis.Function===Function},unknown:{type:typeof globalThis[unknown],isWindow:globalThis[unknown]===globalThis},timezoneName:{type:typeof globalThis['中国标准时间'],isWindow:globalThis['中国标准时间']===globalThis},windowSurface:{keys:Object.keys(globalThis).slice(0,16),length:globalThis.length,window:summarize(globalThis.window),self:summarize(globalThis.self),parent:summarize(globalThis.parent),top:summarize(globalThis.top),frames:summarize(globalThis.frames),parentEqGlobal:globalThis.parent===globalThis,topEqGlobal:globalThis.top===globalThis,framesEqGlobal:globalThis.frames===globalThis},dateSample,intlOptions,intl:{type:typeof globalThis.Intl,dtf:typeof globalThis.Intl?.DateTimeFormat,rtf:typeof globalThis.Intl?.RelativeTimeFormat,number:typeof globalThis.Intl?.NumberFormat},textEncoder:{global:summarize(globalThis.TextEncoder),prototype:summarize(globalThis.TextEncoder?.prototype),encode:summarize(globalThis.TextEncoder?.prototype?.encode),encodeInto:summarize(globalThis.TextEncoder?.prototype?.encodeInto),prototypeCtor:summarize(globalThis.TextEncoder?.prototype?.constructor)}}; })()", returnByValue: true, awaitPromise: true }, eventSession).then(value => { result.contexts.push({ sessionId: eventSession, contextId: event.context.id, auxData: event.context.auxData, value: value.result?.value ?? null }); }).catch(error => { result.contexts.push({ sessionId: eventSession, contextId: event.context.id, auxData: event.context.auxData, error: String(error.message || error) }); });
        contextTasks.add(task);
        task.finally(() => contextTasks.delete(task)).catch(() => { });
    };
    const onScriptParsed = (event, eventSession) => {
        if (process.env.KASADA_BREAKPOINT !== "1" || !event?.scriptId) return;
        const task = cdp.send("Debugger.getScriptSource", { scriptId: event.scriptId }, eventSession).then(source => {
            const lineNumber = source.scriptSource.split("\n").findIndex(line => line.includes("Function.bind.apply"));
            if (lineNumber < 0) return null;
            const columnNumber = source.scriptSource.split("\n")[lineNumber].indexOf("Function.bind.apply");
            return cdp.send("Debugger.setBreakpoint", { location: { scriptId: event.scriptId, lineNumber, columnNumber } }, eventSession).then(value => { result.breakpoints.push({ sessionId: eventSession, scriptId: event.scriptId, lineNumber, columnNumber, breakpointId: value.breakpointId }); });
        }).catch(() => { });
        breakpointTasks.add(task);
        task.finally(() => breakpointTasks.delete(task)).catch(() => { });
    };
    const onConsole = (event, eventSession) => {
        const row = { sessionId: eventSession, type: event.type, args: (event.args ?? []).map(arg => ({ type: arg.type, description: arg.description, value: arg.value, unserializableValue: arg.unserializableValue })), stackTrace: event.stackTrace };
        result.console.push(row);
        if (process.env.KASADA_DEBUGGER !== "1" || !row.args.some(arg => typeof arg.value === "string" && arg.value.startsWith("KASADA_BIND_NON_FUNCTION:"))) return;
        const task = Promise.all((event.stackTrace?.callFrames ?? []).filter(frame => frame.url === "" && frame.scriptId).map(async frame => {
            const source = await cdp.send("Debugger.getScriptSource", { scriptId: frame.scriptId }, eventSession).catch(() => null);
            if (!source?.scriptSource) return;
            const line = source.scriptSource.split("\n")[frame.lineNumber] ?? "";
            result.debugScripts.push({ sessionId: eventSession, scriptId: frame.scriptId, lineNumber: frame.lineNumber, columnNumber: frame.columnNumber, snippet: line.slice(Math.max(0, frame.columnNumber - 180), frame.columnNumber + 420) });
            if (process.env.KASADA_DUMP_DEBUG_SOURCE === "1" && !result.debugSources.some(item => item.scriptId === frame.scriptId)) result.debugSources.push({ sessionId: eventSession, scriptId: frame.scriptId, source: source.scriptSource.slice(0, 20000) });
        }));
        debugTasks.add(task);
        task.finally(() => debugTasks.delete(task)).catch(() => { });
    };
    const onPaused = async (event, eventSession) => {
        const description = String(event.data?.description ?? "");
        const isBreakpoint = event.reason === "other" || event.reason === "debugCommand" || (event.hitBreakpoints?.length ?? 0) > 0;
        if (!isBreakpoint && !description.includes("Bind must be called")) { await cdp.send("Debugger.resume", {}, eventSession).catch(() => { }); return; }
        const frames = (event.callFrames ?? []).slice(0, 6).map(frame => ({ functionName: frame.functionName, url: frame.url, scriptId: frame.location?.scriptId, lineNumber: frame.location?.lineNumber, columnNumber: frame.location?.columnNumber }));
        const snippets = [];
        const locals = [];
        for (const frame of (event.callFrames ?? []).slice(0, 4)) {
            if (!frame.location?.scriptId) continue;
            const source = await cdp.send("Debugger.getScriptSource", { scriptId: frame.location.scriptId }, eventSession).catch(() => null);
            if (!source?.scriptSource) continue;
            const line = source.scriptSource.split("\n")[frame.location.lineNumber] ?? "";
            snippets.push({ scriptId: frame.location.scriptId, lineNumber: frame.location.lineNumber, columnNumber: frame.location.columnNumber, snippet: line.slice(Math.max(0, frame.location.columnNumber - 180), frame.location.columnNumber + 420) });
            const values = await cdp.send("Debugger.evaluateOnCallFrame", { callFrameId: frame.callFrameId, expression: "(() => { const s = value => { try { return { type: typeof value, tag: Object.prototype.toString.call(value), name: value?.name ?? null, ctor: value?.constructor?.name ?? null, keys: value && (typeof value === 'object' || typeof value === 'function') ? Object.keys(value).slice(0, 12) : [], length: value?.length, source: typeof value === 'function' ? Function.prototype.toString.call(value).slice(0, 500) : null }; } catch (error) { return { error: error.name }; } }; return { n:s(n), e:s(e), a:s(a), v:s(v), i:s(i), o:s(o), U:typeof U === 'undefined' ? null : s(U), t:typeof t === 'undefined' ? null : s(t), g:typeof g === 'undefined' ? null : s(g), P:typeof P === 'undefined' ? null : s(P), stateM: n && n.m ? Array.from(n.m).slice(0, 12).map(s) : null, stateT: n && n.T ? Array.from(n.T).slice(0, 12).map(s) : null }; })()", returnByValue: true }, eventSession).catch(() => null);
            locals.push({ functionName: frame.functionName, url: frame.url, value: values?.result?.value ?? null });
        }
        result.paused.push({ sessionId: eventSession, reason: event.reason, data: event.data, frames, snippets, locals });
        await cdp.send("Debugger.resume", {}, eventSession).catch(() => { });
    };
    cdp.on("Target.attachedToTarget", onAttached);
    cdp.on("Target.detachedFromTarget", onDetached);
    cdp.on("Network.requestWillBeSent", onRequest);
    cdp.on("Network.responseReceived", onResponse);
    cdp.on("Network.loadingFinished", onFinished);
    cdp.on("Runtime.exceptionThrown", onException);
    cdp.on("Runtime.executionContextCreated", onContext);
    cdp.on("Runtime.consoleAPICalled", onConsole);
    cdp.on("Debugger.scriptParsed", onScriptParsed);
    cdp.on("Debugger.paused", onPaused);
    try {
        ({ browserContextId } = await cdp.send("Target.createBrowserContext", { disposeOnDetach: true, ...(proxy ? { proxyServer: proxy } : {}) }));
        if (process.env.KASADA_MATCH_BROWSER === "1") {
            await cdp.send("Emulation.setLocaleOverride", { browserContextId, locale: "en-US" }).catch(() => { });
            await cdp.send("Emulation.setTimezoneOverride", { browserContextId, timezoneId: "Asia/Shanghai" }).catch(() => { });
        }
        if (process.env.KASADA_MATCH_BROWSER === "1") await cdp.send("Emulation.setHuaibaoPageOptions", { browserContextId, locale: "en-US", timeZone: "Asia/Shanghai", userAgent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/157.0.0.0 Safari/537.36", acceptLanguage: "en-US,en;q=0.9", userAgentData: { brands: [{ brand: "Chromium", version: "157" }, { brand: "Google Chrome", version: "157" }], mobile: false, platform: "Windows" }, memory: { jsHeapSizeLimit: 10737418391 }, fingerprint: { name: "kasada-browser-shape", cap: "shape", profile: { navigator: { language: "en-US", languages: ["en-US"], platform: "Win32", hardwareConcurrency: 20, deviceMemory: 16, maxTouchPoints: 10 }, screen: { innerWidth: 1280, innerHeight: 720, width: 1920, height: 1080, availWidth: 1920, availHeight: 1032, outerWidth: 1904, outerHeight: 1016, devicePixelRatio: 1 } } } });
        ({ targetId: rootTargetId } = await cdp.send("Target.createTarget", { url: "about:blank", browserContextId }));
        const attached = await cdp.send("Target.attachToTarget", { targetId: rootTargetId, flatten: true });
        rootSessionId = attached.sessionId;
        await ensureSession(rootSessionId, { targetId: rootTargetId, type: "page", url: "about:blank" }, false);
        const sendRoot = (method, params = {}) => cdp.send(method, params, rootSessionId);
        if (process.env.KASADA_MATCH_BROWSER === "1") {
            await sendRoot("Emulation.setLocaleOverride", { locale: "en-US" }).catch(() => { });
            await sendRoot("Emulation.setTimezoneOverride", { timezoneId: "Asia/Shanghai" }).catch(() => { });
        }
        if (process.env.KASADA_DEBUGGER === "1") { await sendRoot("Debugger.enable"); await sendRoot("Debugger.setPauseOnExceptions", { state: "uncaught" }); }
        result.autoAttach = await sendRoot("Target.setAutoAttach", { autoAttach: true, flatten: true, waitForDebuggerOnStart: true }).catch(error => ({ error: String(error.message || error) }));
        const loaded = new Promise((resolveLoad, reject) => {
            const timer = setTimeout(() => reject(new Error("DOMContentLoaded 等待超时")), 60000);
            const listener = (_, eventSession) => { if (eventSession !== rootSessionId) return; clearTimeout(timer); cdp.off("Page.domContentEventFired", listener); resolveLoad(); };
            cdp.on("Page.domContentEventFired", listener);
        });
        const navigation = await sendRoot("Page.navigate", { url: targetUrl });
        result.navigation = { errorText: navigation.errorText, frameId: navigation.frameId };
        if (navigation.errorText) throw new Error(`导航失败: ${navigation.errorText}`);
        await loaded;
        await new Promise(resolveWait => setTimeout(resolveWait, waitMs));
        await Promise.all([...bodyTasks]);
        await Promise.all([...debugTasks]);
        await Promise.all([...contextTasks]);
        await Promise.all([...breakpointTasks]);
        const pageState = await sendRoot("Runtime.evaluate", { expression: "({url:location.href,title:document.title,readyState:document.readyState,frames:Array.from(document.querySelectorAll('iframe')).map(f=>{let w=null;try{w=f.contentWindow;return {src:f.src,contentWindow:!!w,windowTag:Object.prototype.toString.call(w),windowCtor:w?.constructor?.name,keys:Object.keys(w).slice(0,16),length:w?.length,windowEq:w?.window===w,selfEq:w?.self===w,parentEq:w?.parent===w,topEq:w?.top===w,framesEq:w?.frames===w,textEncoder:typeof w?.TextEncoder,dateSample:(()=>{try{return new w.Date(0).toString();}catch{return null;}})()};}catch(error){return {src:f.src,contentWindow:!!w,error:error.name};}}),body:document.body?.innerText?.slice(0,500)})", returnByValue: true, awaitPromise: true });
        result.page = pageState.result?.value ?? { exception: pageState.exceptionDetails };
        for (const [sessionId, entry] of sessions) {
            const state = await cdp.send("Runtime.evaluate", { expression: "({url:location.href,readyState:document.readyState,early:globalThis.__kasadaEarlySurface ?? null,functionSurface:globalThis.__kasadaFunctionSurface ?? null,probe:globalThis.__kasadaApiLog ?? null,encoder:globalThis.__kasadaTextEncoderLog ?? null})", returnByValue: true, awaitPromise: true }, sessionId).catch(error => ({ error: String(error.message || error) }));
            const target = result.targets.find(item => item.sessionId === sessionId);
            if (target) target.state = state.result?.value ?? state;
        }
        result.passed = result.kasada.some(row => row.bodyJson?.reload === true);
        result.complete = true;
    } finally {
        cdp.off("Target.attachedToTarget", onAttached);
        cdp.off("Target.detachedFromTarget", onDetached);
        cdp.off("Network.requestWillBeSent", onRequest);
        cdp.off("Network.responseReceived", onResponse);
        cdp.off("Network.loadingFinished", onFinished);
        cdp.off("Runtime.exceptionThrown", onException);
        cdp.off("Runtime.executionContextCreated", onContext);
        cdp.off("Runtime.consoleAPICalled", onConsole);
        cdp.off("Debugger.scriptParsed", onScriptParsed);
        cdp.off("Debugger.paused", onPaused);
        if (browserContextId) await cdp.send("Target.disposeBrowserContext", { browserContextId }).catch(() => { });
        cdp.socket.close();
    }
    const output = JSON.stringify(result, null, 2);
    console.log(output);
    if (process.env.KASADA_OUT) { const file = resolve(process.env.KASADA_OUT); await mkdir(dirname(file), { recursive: true }); await writeFile(file, output + "\n"); }
}

run().catch(error => { console.error("[kasada-targets] 诊断失败:", error.stack || error); process.exitCode = 1; });
