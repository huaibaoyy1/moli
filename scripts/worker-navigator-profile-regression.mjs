import assert from "node:assert/strict";
import { createServer } from "node:http";
import { writeFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { Cdp, applyPageOptions } from "./quick-page.mjs";

/**
 * 读取Window和Worker共有的Navigator字段；无参数，返回可克隆值，无外部副作用。
 * @returns {object} 身份、语言、数字字段和两个Window专有能力的可见性。
 * @throws {Error} 标准getter失败时原样抛错，不替换标准对象或方法。
 */
export async function probeNavigatorFields() {
  const keys = ["appCodeName", "appName", "appVersion", "userAgent", "platform", "product", "productSub", "language", "languages", "onLine", "hardwareConcurrency", "deviceMemory"];
  return { fields: Object.fromEntries(keys.map(k => [k, navigator[k]])), uaData: navigator.userAgentData?.toJSON(), uaHighEntropy: await navigator.userAgentData?.getHighEntropyValues(["uaFullVersion"]), doNotTrack: "doNotTrack" in navigator, maxTouchPoints: "maxTouchPoints" in navigator };
}

/**
 * 验证共有字段配置、回退和Worker创建快照；endpoint/output为SUT和证据，返回空。
 * @param {string} endpoint 自有Moli端点。
 * @param {string} output 验收证据路径。
 * @returns {Promise<void>} finally销毁自有Context并关闭fixture。
 * @throws {Error} 任一Worker类型、配置、快照或字段断言失败，失败记录仍保存。
 */
async function run(endpoint, output) {
  const workerSource = `(${probeNavigatorFields.toString()})().then(value=>postMessage(value))`, server = createServer((req, res) => { res.setHeader("Cache-Control", "no-store"); if (req.url.startsWith("/nested")) { res.setHeader("Content-Type", "application/javascript"); res.end("const w=new Worker('/worker.js');w.onmessage=e=>{postMessage(e.data);w.terminate()};"); } else if (req.url.endsWith(".js")) { res.setHeader("Content-Type", "application/javascript"); res.end(workerSource); } else { res.setHeader("Content-Type", "text/html"); res.end("<!doctype html><title>Worker Navigator profile fixture</title><body>navigator</body>"); } });
  await new Promise((resolve, reject) => { server.once("error", reject); server.listen(0, "127.0.0.1", resolve); });
  const url = `http://127.0.0.1:${server.address().port}`, meta = { at: new Date().toISOString(), role: "Moli SUT", checks: [], cases: [] }, contexts = []; let cdp;
  const eq = (a, b, name) => { assert.deepEqual(a, b, name); meta.checks.push(name); };
  try {
    meta.version = await (await fetch(endpoint + "/json/version")).json(); assert.equal(new URL(meta.version.webSocketDebuggerUrl).pathname, "/devtools/browser/moli-browser"); cdp = await Cdp.connect(meta.version.webSocketDebuggerUrl, 30000);
    for (const [name, profile, numbers] of [["configured", { hardwareConcurrency: 20, deviceMemory: 16 }, [20,16]], ["zero", { hardwareConcurrency: 0, deviceMemory: 0 }, [0,0]], ["absent", {}, [4,8]], ["invalid", { hardwareConcurrency: -1, deviceMemory: "16" }, [4,8]]]) {
      const { browserContextId } = await cdp.send("Target.createBrowserContext", { disposeOnDetach: true }); contexts.push(browserContextId);
      const { targetId } = await cdp.send("Target.createTarget", { browserContextId, url: "about:blank" }), { sessionId } = await cdp.send("Target.attachToTarget", { targetId, flatten: true });
      const send = (method, params) => cdp.send(method, params, sessionId);
      const uaData = { brands: [{ brand: "Chromium", version: "155" }], fullVersionList: [{ brand: "Chromium", version: "155.0.8059.82" }], mobile: false, platform: "Windows", uaFullVersion: "155.0.8059.82" };
      await applyPageOptions(send, browserContextId, { userAgent: "Navigator profile test/1", userAgentData: uaData, acceptLanguage: "zh-CN,en;q=0.9", fingerprint: { mode: "full", name, cap: "shape" } }, { navigator: { ...profile, userAgentData: { ...uaData, uaFullVersion: "155.0.8059.40" } } });
      await send("Page.enable"); await send("Page.navigate", { url });
      const evaluate = async expression => { const r = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }); assert.ok(!r.exceptionDetails, JSON.stringify(r.exceptionDetails)); return r.result.value; };
      const windowValue = await evaluate(`(${probeNavigatorFields.toString()})()`), row = { name, window: windowValue, workers: [] }; meta.cases.push(row);
      eq([windowValue.fields.hardwareConcurrency, windowValue.fields.deviceMemory], numbers, name + " Window numeric seed");
      eq(windowValue.uaHighEntropy.uaFullVersion, "155.0.8059.82", name + " explicit identity takes priority over raw fingerprint");
      for (const kind of ["blob", "http", "module", "nested"]) {
        const expression = `(async()=>{let u;const source=${JSON.stringify(workerSource)},kind=${JSON.stringify(kind)},worker=new Worker(kind==='blob'?(u=URL.createObjectURL(new Blob([source],{type:'application/javascript'}))):kind==='nested'?'/nested.js':'/worker.js',kind==='module'?{type:'module'}:undefined);try{return await new Promise((resolve,reject)=>{const timer=setTimeout(()=>reject(Error('Worker timeout')),5000);worker.onmessage=e=>{clearTimeout(timer);resolve(e.data)};worker.onerror=e=>{clearTimeout(timer);reject(Error(e.message))}})}finally{worker.terminate();if(u)URL.revokeObjectURL(u)}})()`;
        const value = await evaluate(expression); row.workers.push({ kind, value });
        eq(value.fields, windowValue.fields, name + " " + kind + " all shared fields"); eq(value.uaData, windowValue.uaData, name + " " + kind + " UAData"); eq(value.uaHighEntropy, windowValue.uaHighEntropy, name + " " + kind + " UAData high entropy"); eq([value.doNotTrack, value.maxTouchPoints], [false,false], name + " " + kind + " Window-only fields absent");
      }
      if (name === "configured") {
        eq(await evaluate("(()=>{const p=open('about:blank','navigator-profile-popup');try{return [p.navigator.hardwareConcurrency,p.navigator.deviceMemory]}finally{p.close()}})()"), [20,16], "synchronous popup receives profile before Navigator materialization");
        await applyPageOptions(send, browserContextId, { fingerprint: { mode: "full", name: "updated", cap: "shape" } }, { navigator: { hardwareConcurrency: 7, deviceMemory: 2 } });
        eq(await evaluate('[navigator.hardwareConcurrency,navigator.deviceMemory]'), [20,16], "existing Window retains creation profile");
        const child = await evaluate("new Promise((resolve,reject)=>{const w=new Worker('/worker.js');w.onmessage=e=>{w.terminate();resolve([e.data.fields.hardwareConcurrency,e.data.fields.deviceMemory])};w.onerror=e=>{w.terminate();reject(Error(e.message))}})"); eq(child, [20,16], "new child Worker inherits its creator snapshot");
        const { targetId: next } = await cdp.send("Target.createTarget", { browserContextId, url: "about:blank" }), { sessionId: nextSession } = await cdp.send("Target.attachToTarget", { targetId: next, flatten: true });
        await cdp.send("Page.enable", {}, nextSession); await cdp.send("Page.navigate", { url }, nextSession);
        const r = await cdp.send("Runtime.evaluate", { expression: "[navigator.hardwareConcurrency,navigator.deviceMemory]", returnByValue: true }, nextSession); eq(r.result.value, [7,2], "new Page adopts updated profile");
      }
    }
    console.log(`PASS: ${meta.checks.length} assertions; four profile variants and 16 Workers`);
  } catch (e) { meta.error = e.stack; throw e; }
  finally { if (cdp) { for (const id of contexts) await cdp.send("Target.disposeBrowserContext", { browserContextId: id }).catch(() => {}); cdp.socket.close(); } server.closeAllConnections(); server.close(); await writeFile(output, JSON.stringify(meta, null, 2)); }
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) run(process.argv[2] ?? "http://127.0.0.1:9352", process.argv[3] ?? "doc/evidence/WORKER_NAVIGATOR_PROFILE_20261019.json").catch(e => { console.error(e.stack); process.exitCode = 1; });
