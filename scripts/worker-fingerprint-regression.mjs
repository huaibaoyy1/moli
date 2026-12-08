import assert from "node:assert/strict";
import { createServer } from "node:http";
import { readFile, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { resolve } from "node:path";
import { Cdp, applyPageOptions } from "./quick-page.mjs";

/**
 * 采集真实Worker中的配置/精度及成员层；无参数，返回可克隆结果，API异常向调用者抛出。
 * @returns {object} 原生调用结果与完整原型层成员。
 * @throws {Error} Worker缺少所需Canvas或WebGL能力时抛错；仅测试，不覆盖标准API。
 */
export function probeWorker() {
  const g = new OffscreenCanvas(8, 8).getContext("webgl"), g2 = new OffscreenCanvas(8, 8).getContext("webgl2");
  const precisions = gl => [35633, 35632].flatMap(shader => [36336, 36337, 36338, 36339, 36340, 36341].map(kind => {
    const value = gl.getShaderPrecisionFormat(shader, kind);
    return { shader, kind, values: [value.precision, value.rangeMin, value.rangeMax], type: value.constructor.name, tag: Object.prototype.toString.call(value), own: Reflect.ownKeys(value).map(String) };
  }));
  const fails = action => { try { action(); return false; } catch (error) { return error instanceof TypeError; } };
  g.getExtension("WEBGL_debug_renderer_info");
  const anisotropyHidden = g.getParameter(34047) === null, anisotropyError = g.getError();
  const anisotropy = g.getExtension("EXT_texture_filter_anisotropic"), anisotropy2 = g2.getExtension("EXT_texture_filter_anisotropic"), anisotropyPrototype = Object.getPrototypeOf(anisotropy);
  const anisotropyResult = { hidden: anisotropyHidden, error: anisotropyError, own: Reflect.ownKeys(anisotropy).map(String), proto: Object.getOwnPropertyNames(anisotropyPrototype), tag: Object.prototype.toString.call(anisotropy), constructor: anisotropy.constructor.name, constants: [anisotropy.TEXTURE_MAX_ANISOTROPY_EXT, anisotropy.MAX_TEXTURE_MAX_ANISOTROPY_EXT], descriptor: Object.getOwnPropertyDescriptor(anisotropyPrototype, "MAX_TEXTURE_MAX_ANISOTROPY_EXT"), same: anisotropy === g.getExtension("EXT_texture_filter_anisotropic"), differentContext: anisotropy !== anisotropy2, samePrototype: anisotropyPrototype === Object.getPrototypeOf(anisotropy2), max: [g.getParameter(34047), g2.getParameter(34047)] };
  try { structuredClone(anisotropy); anisotropyResult.cloneError = false; } catch (error) { anisotropyResult.cloneError = error.name === "DataCloneError"; }
  anisotropyResult.exposed = "EXTTextureFilterAnisotropic" in globalThis;
  const descriptor = Object.getOwnPropertyDescriptor(WebGLShaderPrecisionFormat.prototype, "precision");
  const value = g.getShaderPrecisionFormat(35633, 36338);
  const contract = {
    native: /\[native code\]/.test(Function.prototype.toString.call(g.getShaderPrecisionFormat)),
    length: g.getShaderPrecisionFormat.length,
    receiver: fails(() => g.getShaderPrecisionFormat.call({}, 35633, 36338)),
    missing: fails(() => g.getShaderPrecisionFormat(35633)),
    bigint: fails(() => g.getShaderPrecisionFormat(1n, 36338)),
    getterReceiver: fails(() => descriptor.get.call({})),
    getterValid: descriptor.get.call(value),
    construct: fails(() => new WebGLShaderPrecisionFormat()),
    called: g.getShaderPrecisionFormat.call(g, 35633, 36338).precision,
    enumerable: descriptor.enumerable,
    configurable: descriptor.configurable,
    parameterReceiver: fails(() => g.getParameter.call({}, 3379)),
    extensionReceiver: fails(() => g.getExtension.call({}, "EXT_texture_filter_anisotropic")),
    supportedReceiver: fails(() => g.getSupportedExtensions.call({})),
    parameterCross: fails(() => g.getParameter.call(g2, 3379)) && fails(() => g2.getParameter.call(g, 3379)),
    extensionCross: fails(() => g.getExtension.call(g2, "EXT_texture_filter_anisotropic")) && fails(() => g2.getExtension.call(g, "EXT_texture_filter_anisotropic")),
    supportedCross: fails(() => g.getSupportedExtensions.call(g2)) && fails(() => g2.getSupportedExtensions.call(g)),
    precisionCross: fails(() => g.getShaderPrecisionFormat.call(g2, 35633, 36338)) && fails(() => g2.getShaderPrecisionFormat.call(g, 35633, 36338)),
  };
  contract.invalid = g.getShaderPrecisionFormat(0, 36338) === null;
  contract.invalidError = g.getError();
  contract.consumed = g.getError();
  g.viewport(0, 0, -1, 1);
  g.getShaderPrecisionFormat(35633, 0);
  contract.firstError = g.getError();
  contract.finalError = g.getError();
  const layers = [];
  for (let object = globalThis; object; object = Object.getPrototypeOf(object)) layers.push(Object.getOwnPropertyNames(object));
  return { ua: navigator.userAgent, params: [g.getParameter(3379), Array.from(g.getParameter(3386)), g.getParameter(37445)], params2: [g2.getParameter(3379), Array.from(g2.getParameter(3386))], extensions: g.getSupportedExtensions(), extensions2: g2.getSupportedExtensions(), precisions: precisions(g), precisions2: precisions(g2), constants: [self.TEMPORARY, self.PERSISTENT], anisotropy: anisotropyResult, extensionGlobal: { type: typeof huaibao, present: "huaibao" in self }, contract, layers };
}

/**
 * 启动两端共用的Worker fixture；无参数，返回服务器/URL及慢响应释放方法，监听错误拒绝Promise。
 * @returns {Promise<object>} 调用者负责close与连接清理；不访问外站或修改输入文件。
 * @throws {Error} HTTP监听失败时抛错。
 */
export async function startFixture() {
  const workerSource = `try { postMessage({ok:true,value:(${probeWorker.toString()})()}); } catch(error) { postMessage({ok:false,error:String(error.stack||error)}); }`;
  const delayed = [];
  let released = false;
  const server = createServer((request, response) => {
    const url = new URL(request.url, "http://fixture.test");
    response.setHeader("Cache-Control", "no-store");
    if (url.pathname.endsWith(".js")) {
      response.setHeader("Content-Type", "application/javascript");
      if (url.pathname === "/slow.js" && !released) { delayed.push(response); return; }
      if (url.pathname === "/shared.js") {
        response.end(`onconnect=event=>{try{event.ports[0].postMessage({ok:true,value:(${probeWorker.toString()})()});}catch(error){event.ports[0].postMessage({ok:false,error:String(error.stack||error)});}};`);
        return;
      }
      if (url.pathname === "/nested.js") {
        response.end(`const child = new Worker(${JSON.stringify(url.searchParams.get("child"))}); child.onmessage=e=>{postMessage(e.data);child.terminate();}; child.onerror=e=>postMessage({ok:false,error:e.message});`);
      } else response.end(workerSource);
      return;
    }
    response.setHeader("Content-Type", "text/html; charset=utf-8");
    response.end(`<!doctype html><title>Worker native fixture</title><pre id="result">pending</pre><script>const worker=new Worker('/worker.js');worker.onmessage=e=>{globalThis.oracleResult=e.data;document.getElementById('result').textContent=JSON.stringify(e.data);worker.terminate();};worker.onerror=e=>document.getElementById('result').textContent=e.message;</script>`);
  });
  await new Promise((done, fail) => { server.once("error", fail); server.listen(0, "127.0.0.1", done); });
  return { server, url: `http://127.0.0.1:${server.address().port}/`, release() { released = true; for (const response of delayed.splice(0)) response.end(workerSource); } };
}

/**
 * 生成使用标准Worker的测试表达式；参数为URL/类型，返回表达式，不执行或覆盖API。
 * @param {string} url 脚本地址。
 * @param {string} [type="classic"] Worker脚本类型。
 * @returns {string} 包含超时/终止清理的Promise表达式。
 * @throws {Error} 不主动抛错，运行表达式的异常由CDP检查。
 */
function workerExpression(url, type = "classic") {
  return `new Promise((resolve,reject)=>{const worker=new Worker(${JSON.stringify(url)},{type:${JSON.stringify(type)}});const timer=setTimeout(()=>{worker.terminate();reject(Error('worker timeout'));},10000);worker.onmessage=e=>{clearTimeout(timer);worker.terminate();e.data.ok?resolve(e.data.value):reject(Error(e.data.error));};worker.onerror=e=>{clearTimeout(timer);worker.terminate();reject(Error(e.message));};})`;
}

/**
 * 执行Moli原生回归；参数为自有SUT端点和证据文件，返回空值，断言/协议/文件错误向CLI报告。
 * @param {string} endpoint 已运行的Moli端点，不连接Chrome。
 * @param {string} output 长期证据路径。
 * @returns {Promise<void>} 成功写证据并清理本次Context。
 * @throws {Error} 失败也保存实际结果，调用者不得据部分结果标成功。
 */
async function run(endpoint, output) {
  const fixture = await startFixture(), contexts = [], results = [], checks = [];
  let cdp, version, failure, crossRealmResult;
  const profile = marker => ({ canvas: { webglparams: { 3379: marker, 3386: { 0: marker, 1: marker + 1 }, 37445: `profile-${marker}`, 34047: 8 }, webgl2params: { 3379: marker + 2, 3386: { 0: marker + 3, 1: marker + 4 }, 34047: 8 }, webglExtensions: ["WEBGL_debug_renderer_info", "EXT_texture_filter_anisotropic"], webgl2Extensions: ["WEBGL_debug_renderer_info", "EXT_texture_filter_anisotropic"] } });
  const eq = (actual, expected, name) => { assert.deepEqual(actual, expected, name); checks.push(name); };
  const evaluate = async (session, expression) => {
    const result = await cdp.send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true }, session);
    assert.ok(!result.exceptionDetails, JSON.stringify(result.exceptionDetails));
    return result.result.value;
  };
  const userAgent = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/155.0.0.0 Safari/537.36";
  const configure = (session, context, marker) => applyPageOptions((method, params) => cdp.send(method, params, session), context, { userAgent, fingerprint: { name: `worker-${marker}`, cap: "shape", mode: "full" } }, profile(marker));
  const page = async marker => {
    const { browserContextId } = await cdp.send("Target.createBrowserContext", { disposeOnDetach: true });
    contexts.push(browserContextId);
    const { targetId } = await cdp.send("Target.createTarget", { browserContextId, url: "about:blank" });
    const { sessionId } = await cdp.send("Target.attachToTarget", { targetId, flatten: true });
    await cdp.send("Page.enable", {}, sessionId);
    if (marker !== null) await configure(sessionId, browserContextId, marker);
    const navigation = await cdp.send("Page.navigate", { url: fixture.url }, sessionId);
    assert.ok(!navigation.errorText, navigation.errorText);
    return { sessionId, browserContextId };
  };
  const check = (value, marker, name) => {
    results.push({ name, value });
    eq(value.ua, userAgent, name + " creator identity");
    eq(value.extensionGlobal, { type: "undefined", present: false }, name + " no public Worker huaibao");
    eq(value.params, [marker, [marker, marker + 1], `profile-${marker}`], name + " WebGL profile");
    eq(value.params2, [marker + 2, [marker + 3, marker + 4]], name + " WebGL2 profile");
    eq(value.extensions, ["WEBGL_debug_renderer_info", "EXT_texture_filter_anisotropic"], name + " extension profile");
    eq(value.extensions2, ["WEBGL_debug_renderer_info", "EXT_texture_filter_anisotropic"], name + " WebGL2 extension profile");
    eq(value.anisotropy, { hidden: true, error: 1280, own: [], proto: ["TEXTURE_MAX_ANISOTROPY_EXT", "MAX_TEXTURE_MAX_ANISOTROPY_EXT"], tag: "[object EXTTextureFilterAnisotropic]", constructor: "Object", constants: [34046, 34047], descriptor: { value: 34047, writable: false, enumerable: true, configurable: false }, same: true, differentContext: true, samePrototype: true, max: [8, 8], cloneError: true, exposed: false }, name + " anisotropy native factory");
    for (const group of [value.precisions, value.precisions2]) {
      eq(group.map(item => item.values), [0, 1].flatMap(() => [[23, 127, 127], [23, 127, 127], [23, 127, 127], [0, 31, 30], [0, 31, 30], [0, 31, 30]]), name + " all precision enums");
      eq(group.every(item => item.type === "WebGLShaderPrecisionFormat" && item.tag === "[object WebGLShaderPrecisionFormat]" && item.own.length === 0), true, name + " native precision objects");
    }
    eq(value.contract, { native: true, length: 2, receiver: true, missing: true, bigint: true, getterReceiver: true, getterValid: 23, construct: true, called: 23, enumerable: true, configurable: true, parameterReceiver: true, extensionReceiver: true, supportedReceiver: true, parameterCross: true, extensionCross: true, supportedCross: true, precisionCross: true, invalid: true, invalidError: 1280, consumed: 0, firstError: 1280, finalError: 1281 }, name + " precision contract");
    for (const key of ["structuredClone", "fetch", "importScripts"]) eq(value.layers.findIndex(layer => layer.includes(key)), 2, name + " prototype owner " + key);
    eq(value.layers.findIndex(layer => layer.includes("close")), 0, name + " close global owner");
    eq(value.constants, [0, 1], name + " native storage constants");
    eq(value.layers.findIndex(layer => layer.includes("TEMPORARY")), 1, name + " storage constant prototype owner");
    eq(value.layers[1], ["TEMPORARY", "PERSISTENT", "constructor"], name + " dedicated prototype declaration order");
  };
  try {
    version = await (await fetch(new URL("/json/version", endpoint), { signal: AbortSignal.timeout(10000) })).json();
    assert.equal(new URL(version.webSocketDebuggerUrl).pathname, "/devtools/browser/moli-browser");
    cdp = await Cdp.connect(version.webSocketDebuggerUrl, 15000);
    const first = await page(12001), second = await page(22001);
    const crossRealm = await evaluate(first.sessionId, "(()=>{const frame=document.createElement('iframe');document.body.appendChild(frame);try{const other=frame.contentWindow,g=document.createElement('canvas').getContext('webgl'),p=other.WebGLRenderingContext.prototype,extension=p.getExtension.call(g,'EXT_texture_filter_anisotropic'),value=p.getShaderPrecisionFormat.call(g,35633,36338);return {values:[value.precision,value.rangeMin,value.rangeMax],precisionRealm:Object.getPrototypeOf(value)===WebGLShaderPrecisionFormat.prototype,extensionRealm:Object.getPrototypeOf(Object.getPrototypeOf(extension))===Object.prototype,same:extension===g.getExtension('EXT_texture_filter_anisotropic'),parameter:p.getParameter.call(g,3379),typedArrayRealm:p.getParameter.call(g,3386) instanceof Int32Array,extensionListRealm:p.getSupportedExtensions.call(g) instanceof Array};}finally{frame.remove();}})()");
    crossRealmResult = crossRealm;
    eq(crossRealm, { values: [23, 127, 127], precisionRealm: true, extensionRealm: true, same: true, parameter: 12001, typedArrayRealm: true, extensionListRealm: true }, "same-interface cross-Realm factory owner");
    const blob = await evaluate(first.sessionId, `URL.createObjectURL(new Blob([${JSON.stringify(`postMessage({ok:true,value:(${probeWorker.toString()})()})`)}],{type:'application/javascript'}))`);
    const data = "data:application/javascript," + encodeURIComponent(`postMessage({ok:true,value:(${probeWorker.toString()})()})`);
    for (const [name, url, type] of [["blob", blob, "classic"], ["data", data, "classic"], ["http", fixture.url + "worker.js", "classic"], ["module-http", fixture.url + "worker.js", "module"], ["module-blob", blob, "module"], ["nested-local", fixture.url + "nested.js?child=" + encodeURIComponent(data), "classic"], ["nested-http", fixture.url + "nested.js?child=" + encodeURIComponent(fixture.url + "worker.js"), "classic"]]) check(await evaluate(first.sessionId, workerExpression(url, type)), 12001, name);
    check(await evaluate(second.sessionId, workerExpression(fixture.url + "worker.js")), 22001, "separate-page");
    await evaluate(first.sessionId, `globalThis.pendingSnapshot=${workerExpression(fixture.url + "slow.js")};true`);
    await configure(first.sessionId, first.browserContextId, 32001);
    fixture.release();
    check(await evaluate(first.sessionId, "pendingSnapshot"), 12001, "creation-snapshot");
    check(await evaluate(first.sessionId, workerExpression(fixture.url + "worker.js")), 12001, "existing-realm-after-options-update");
    const { targetId } = await cdp.send("Target.createTarget", { browserContextId: first.browserContextId, url: "about:blank" });
    const { sessionId } = await cdp.send("Target.attachToTarget", { targetId, flatten: true });
    await configure(sessionId, first.browserContextId, 32001);
    await cdp.send("Page.enable", {}, sessionId);
    await cdp.send("Page.navigate", { url: fixture.url }, sessionId);
    check(await evaluate(sessionId, workerExpression(fixture.url + "worker.js")), 32001, "new-realm-after-update");
    check(await evaluate(second.sessionId, workerExpression(fixture.url + "worker.js")), 22001, "other-page-after-update");
    const plain = await page(null), value = await evaluate(plain.sessionId, workerExpression(fixture.url + "worker.js"));
    results.push({ name: "no-profile", value });
    eq(value.params[0], 4096, "no-profile retains backend defaults");
    eq(value.extensionGlobal, { type: "undefined", present: false }, "plain Worker has no public huaibao");
    const shared = await evaluate(second.sessionId, `new Promise((resolve,reject)=>{const worker=new SharedWorker(${JSON.stringify(fixture.url + "shared.js")},'fingerprint-owned');const timer=setTimeout(()=>reject(Error('shared worker timeout')),10000);worker.port.onmessage=e=>{clearTimeout(timer);worker.port.close();e.data.ok?resolve(e.data.value):reject(Error(e.data.error));};worker.port.start();worker.onerror=e=>{clearTimeout(timer);reject(Error(e.message));};})`);
    results.push({ name: "shared-no-page-profile", value: shared });
    eq(shared.params[0], 4096, "SharedWorker does not inherit connecting Page profile");
    eq(shared.extensionGlobal, { type: "undefined", present: false }, "SharedWorker has no public huaibao");
    for (const key of ["structuredClone", "fetch", "importScripts"]) eq(shared.layers.findIndex(layer => layer.includes(key)), 2, "SharedWorker operation prototype " + key);
    await evaluate(first.sessionId, `URL.revokeObjectURL(${JSON.stringify(blob)})`);
  } catch (error) { failure = error; }
  finally {
    if (cdp) {
      for (const browserContextId of contexts.reverse()) await cdp.send("Target.disposeBrowserContext", { browserContextId }).catch(() => {});
      cdp.socket.close();
    }
    fixture.release();
    fixture.server.closeAllConnections();
    await new Promise(done => fixture.server.close(done));
    const source = await readFile(fileURLToPath(import.meta.url));
    await writeFile(output, JSON.stringify({ collectedAt: new Date().toISOString(), role: "Moli SUT; not Chrome oracle", version, scriptSha256: createHash("sha256").update(source).digest("hex"), probeSourceSha256: createHash("sha256").update(probeWorker.toString()).digest("hex"), passed: checks.length, failed: failure ? 1 : 0, error: failure?.stack, crossRealm: crossRealmResult, checks, results }, null, 2));
  }
  if (failure) throw failure;
  console.log(`PASS: ${checks.length} assertions; ${results.length} Worker cases; ${output}`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) run(process.argv[2] ?? "http://127.0.0.1:9352", process.argv[3] ?? "doc/evidence/WORKER_FINGERPRINT_20261019.json").catch(error => { console.error(error.stack); process.exitCode = 1; });
