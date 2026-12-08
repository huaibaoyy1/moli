import assert from "node:assert/strict";
import { createServer } from "node:http";
import { readFile, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { pathToFileURL } from "node:url";
import { Cdp } from "./quick-page.mjs";

/** 采集标准接口真实成员；无参数，返回可序列化结果；异常向调用者传播，仅用于测试，不安装替换接口。 */
export async function probeSurface() {
  const style = document.createElement("div").style;
  const names = [], layers = [];
  for (const key in style) names.push(key);
  for (let p = style; p; p = Object.getPrototypeOf(p)) layers.push(Object.getOwnPropertyNames(p));
  const descriptors = {};
  for (const key of ["accentColor", "accent-color", "webkitTransform", "WebkitTransform", "-webkit-transform", "additiveSymbols", "length", "cssText"]) {
    let p = style, depth = 0;
    while (p && !Object.hasOwn(p, key)) { p = Object.getPrototypeOf(p); depth++; }
    const d = p && Object.getOwnPropertyDescriptor(p, key);
    descriptors[key] = d ? { depth, enumerable: d.enumerable, configurable: d.configurable, getter: typeof d.get, setter: typeof d.set, type: typeof style[key] } : null;
  }
  const sab = { isolated: crossOriginIsolated, type: typeof SharedArrayBuffer, present: "SharedArrayBuffer" in globalThis, own: Object.hasOwn(globalThis, "SharedArrayBuffer") };
  if (sab.type === "function") { const b = new SharedArrayBuffer(8); const a = new Int32Array(b); sab.size = b.byteLength; sab.atomic = Atomics.add(a, 0, 2); sab.value = Atomics.load(a, 0); sab.descriptor = Object.getOwnPropertyDescriptor(globalThis, "SharedArrayBuffer"); delete sab.descriptor.value; }
  const worker = await new Promise((resolve, reject) => {
    const url = URL.createObjectURL(new Blob(["postMessage({isolated:crossOriginIsolated,type:typeof SharedArrayBuffer,present:'SharedArrayBuffer' in self,doNotTrack:'doNotTrack' in navigator,maxTouchPoints:'maxTouchPoints' in navigator})"], { type: "text/javascript" }));
    const w = new Worker(url), timer = setTimeout(() => { w.terminate(); URL.revokeObjectURL(url); reject(Error("worker timeout")); }, 5000);
    w.onmessage = e => { clearTimeout(timer); w.terminate(); URL.revokeObjectURL(url); resolve(e.data); };
    w.onerror = e => { clearTimeout(timer); w.terminate(); URL.revokeObjectURL(url); reject(Error(e.message)); };
  });
  const frame = document.createElement("iframe"); document.body.append(frame);
  let child;
  try { const w = frame.contentWindow; child = { isolated: w.crossOriginIsolated, type: typeof w.SharedArrayBuffer, present: "SharedArrayBuffer" in w, nav: [w.navigator.doNotTrack, w.navigator.maxTouchPoints] }; } finally { frame.remove(); }
  return { sab, worker, child, nav: [navigator.doNotTrack, navigator.maxTouchPoints], css: { names, layers, descriptors } };
}

/** 启动独立回归HTTP源；无参数，返回server/url；监听错误抛出，调用者必须关闭，仅在isolated路径发送COOP/COEP。 */
export async function startSurfaceFixture() {
  const server = createServer((req, res) => {
    if (req.url.startsWith("/isolated")) { res.setHeader("Cross-Origin-Opener-Policy", "same-origin"); res.setHeader("Cross-Origin-Embedder-Policy", "require-corp"); }
    res.setHeader("Content-Type", "text/html; charset=utf-8"); res.end("<!doctype html><title>profile surface fixture</title><body>surface fixture</body>");
  });
  await new Promise((resolve, reject) => { server.once("error", reject); server.listen(0, "127.0.0.1", resolve); });
  return { server, url: `http://127.0.0.1:${server.address().port}` };
}

/** 运行受控Moli回归；endpoint/output为被测端点和证据路径，返回空；断言或协议失败抛错，finally只清理自有Context。 */
async function run(endpoint, output) {
  const fixture = await startSurfaceFixture(), contexts = [], results = [], checks = [], navCases = [];
  const eq = (actual, expected, name) => { assert.deepEqual(actual, expected, name); checks.push(name); };
  const oracle = JSON.parse(await readFile("doc/evidence/PROFILE_SURFACE_CODEX_20261019.json", "utf8"));
  const keyOracle = JSON.parse(await readFile("doc/evidence/PROFILE_CSS_KEYS_CODEX_20261019.json", "utf8"));
  let cdp;
  try {
    const version = await (await fetch(new URL("/json/version", endpoint))).json();
    assert.equal(new URL(version.webSocketDebuggerUrl).pathname, "/devtools/browser/moli-browser");
    cdp = await Cdp.connect(version.webSocketDebuggerUrl, 15000);
    for (const isolated of [false, true]) {
      const { browserContextId } = await cdp.send("Target.createBrowserContext", { disposeOnDetach: true }); contexts.push(browserContextId);
      const { targetId } = await cdp.send("Target.createTarget", { browserContextId, url: "about:blank" });
      const { sessionId } = await cdp.send("Target.attachToTarget", { targetId, flatten: true });
      await cdp.send("Page.enable", {}, sessionId);
      await cdp.send("Page.navigate", { url: fixture.url + (isolated ? "/isolated" : "/plain") }, sessionId);
      const result = await cdp.send("Runtime.evaluate", { expression: `(${probeSurface.toString()})()`, awaitPromise: true, returnByValue: true }, sessionId);
      assert.ok(!result.exceptionDetails, JSON.stringify(result.exceptionDetails)); results.push({ isolated, value: result.result.value });
      const value = result.result.value, expected = oracle[isolated ? "isolated" : "plain"].result.value;
      eq(value.sab, expected.sab, `SAB ${isolated} native constructor/descriptor/Atomics`);
      eq(value.worker, expected.worker, `Worker ${isolated} trusted policy; no Window Navigator fields`);
      eq([value.child.isolated, value.child.type, value.child.present], [isolated, isolated ? "function" : "undefined", isolated], `iframe ${isolated} policy`);
      eq(value.css.names, expected.css.names, `CSS ${isolated} exact for-in input and order`);
      eq(value.css.layers, expected.css.layers, `CSS ${isolated} every own/prototype layer`);
      eq(value.css.descriptors, expected.css.descriptors, `CSS ${isolated} aliases and descriptor ownership`);
      const evaluate = async expression => { const r = await cdp.send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }, sessionId); assert.ok(!r.exceptionDetails, JSON.stringify(r.exceptionDetails)); return r.result.value; };
      eq(await evaluate('Object.keys(document.createElement("div").style).join()'), keyOracle.value.joined, `CSS ${isolated} exact Object.keys.join`);
      const css = await evaluate(`(()=>{const e=document.createElement('div');document.body.append(e);const s=e.style,p=CSSStyleDeclaration.prototype,errors=[];const fails=f=>{try{f();return false}catch(e){errors.push(e.name);return e.name==='TypeError'}};s.backgroundColor='red';s['margin-left']='3px';s.webkitTransform='translateX(2px)';s.cssFloat='left';const sheet=new CSSStyleSheet();sheet.replaceSync('div { color: blue; }');const rule=sheet.cssRules[0].style;rule.color='red';const frame=document.createElement('iframe');document.body.append(frame);const other=frame.contentWindow;const borrowed=other.CSSStyleDeclaration.prototype.getPropertyValue.call(s,'background-color');const out={constructor:s.constructor.name,tag:Object.prototype.toString.call(s),styleProperties:typeof CSSStyleProperties,values:[s.backgroundColor,s['background-color'],s.marginLeft,s.WebkitTransform,s.cssFloat],length:s.length,index:s[0],keys:Object.keys(s).filter(k=>/^\\d+$/.test(k)),rule:[rule.constructor.name,rule.color,rule.getPropertyValue('color')],borrowed,fake:fails(()=>p.getPropertyValue.call({},'color'))&&fails(()=>p.getPropertyValue.call(Object.create(p),'color')),construct:fails(()=>new CSSStyleDeclaration()),descriptor:Object.getOwnPropertyDescriptor(s,'backgroundColor')};frame.remove();e.remove();return out})()`);
      eq(css.constructor, "CSSStyleDeclaration", "live CSS native type"); eq(css.tag, "[object CSSStyleDeclaration]", "CSS native tag"); eq(css.styleProperties, "undefined", "obsolete CSSStyleProperties hidden");
      eq(css.values, ["red", "red", "3px", "translateX(2px)", "left"], "CSS aliases share real state"); eq(css.index, "background-color", "CSS numeric item"); eq(css.keys.length, css.length, "CSS length counts declared properties");
      eq(css.rule, ["CSSStyleDeclaration", "red", "red"], "stylesheet factory same interface and working methods"); eq(css.borrowed, "red", "CSS same-interface cross-Realm receiver"); eq(css.fake && css.construct, true, "CSS illegal receiver/constructor");
      eq(css.descriptor, { value: "red", writable: true, enumerable: true, configurable: true }, "CSS named data descriptor");
      const accessors = await evaluate('["cssText","cssFloat","length"].map(k=>{const d=Object.getOwnPropertyDescriptor(CSSStyleDeclaration.prototype,k);return [k,Object.getOwnPropertyNames(d.get),d.set?Object.getOwnPropertyNames(d.set):null]})');
      eq(accessors, [["cssText", ["length", "name"], ["length", "name"]], ["cssFloat", ["length", "name"], ["length", "name"]], ["length", ["length", "name"], null]], "CSS native accessors are not constructors");
      eq(await evaluate('Object.keys(getComputedStyle(document.createElement("div"))).length'), keyOracle.value.keys.length, "empty computed style keeps CSS named fields");
      if (!isolated) {
        eq(await evaluate('(()=>{const d=Object.getOwnPropertyDescriptor(globalThis,"crossOriginIsolated");try{Object.defineProperty(globalThis,"crossOriginIsolated",{value:true,configurable:true});const f=document.createElement("iframe");document.body.append(f);try{return [typeof SharedArrayBuffer,typeof f.contentWindow.SharedArrayBuffer]}finally{f.remove()}}finally{if(d)Object.defineProperty(globalThis,"crossOriginIsolated",d);else delete globalThis.crossOriginIsolated}})()'), ["undefined", "undefined"], "spoofing public isolation cannot enable SAB");
        await cdp.send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 7 }, sessionId);
        for (const [name, nav, want] of [["configured", { doNotTrack: "1", maxTouchPoints: 3 }, ["1", 3]], ["zero-and-null", { doNotTrack: null, maxTouchPoints: 0 }, [null, 0]], ["absent", {}, [null, 7]], ["invalid", { doNotTrack: 1, maxTouchPoints: -1 }, [null, 7]], ["fractional", { maxTouchPoints: 1.5 }, [null, 7]], ["uint32-overflow", { maxTouchPoints: 4294967296 }, [null, 7]]]) {
          await cdp.send("Emulation.setHuaibaoPageOptions", { browserContextId, fingerprint: { name, cap: "shape", profile: { navigator: nav } } }, sessionId);
          await cdp.send("Page.navigate", { url: fixture.url + "/plain?case=" + name }, sessionId);
          await cdp.send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 7 }, sessionId);
          const observed = await evaluate('(()=>{const p=Navigator.prototype;return {values:[navigator.doNotTrack,navigator.maxTouchPoints],borrowed:[p.__lookupGetter__("doNotTrack").call(navigator),p.__lookupGetter__("maxTouchPoints").call(navigator)]}})()');
          eq(observed.values, want, `Navigator ${name}`); eq(observed.borrowed, want, `Navigator ${name} legal receiver`); navCases.push({ name, nav, observed });
          const cross = await evaluate('(()=>{const f=document.createElement("iframe");document.body.append(f);try{const n=f.contentWindow.navigator,p=Navigator.prototype;return [p.__lookupGetter__("doNotTrack").call(n),p.__lookupGetter__("maxTouchPoints").call(n)]}finally{f.remove()}})()');
          eq(cross, want, `Navigator ${name} receiver Realm across iframe`);
        }
      } else {
        await cdp.send("Page.navigate", { url: fixture.url + "/plain?after=isolated" }, sessionId);
        eq(await evaluate('[crossOriginIsolated,typeof SharedArrayBuffer,"SharedArrayBuffer" in globalThis]'), [false, "undefined", false], "navigation from isolated does not retain SAB");
      }
    }
    await writeFile(output, JSON.stringify({ at: new Date().toISOString(), version, probe: probeSurface.toString(), probeSha256: createHash("sha256").update(probeSurface.toString()).digest("hex"), checks, navCases, results }, null, 2));
    console.log(JSON.stringify(results.map(x => ({ isolated: x.isolated, sab: x.value.sab, css: x.value.css.names.length, layers: x.value.css.layers.map(y => y.length), worker: x.value.worker, nav: x.value.nav }))));
  } catch (error) {
    await writeFile(output, JSON.stringify({ at: new Date().toISOString(), checks, navCases, results, error: error.stack }, null, 2)); throw error;
  } finally { if (cdp) { for (const browserContextId of contexts) await cdp.send("Target.disposeBrowserContext", { browserContextId }).catch(() => {}); cdp.socket.close(); } fixture.server.closeAllConnections(); await new Promise(resolve => fixture.server.close(resolve)); }
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) run(process.argv[2] ?? "http://127.0.0.1:9352", process.argv[3] ?? "doc/evidence/PROFILE_SURFACE_SUT_20261019.json").catch(error => { console.error(error); process.exitCode = 1; });
