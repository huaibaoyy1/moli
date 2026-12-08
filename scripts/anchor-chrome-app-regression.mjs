import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { pathToFileURL } from "node:url";
import { Cdp } from "./quick-page.mjs";
import { startSurfaceFixture } from "./profile-surface-regression.mjs";

/**
 * 在自有fixture检查Realm出生/导航边界和Anchor真实反射；无参数，返回快照。
 * @returns {Promise<object>} 完整成员顺序、描述符、反射和异常结果。
 * @throws {Error} 导航或子脚本超时抛错；finally移除自建frame并恢复临时回调，不改浏览器设置。
 */
export async function probeAnchorChromeApp() {
  const frames = [], paths = [], original = Object.getOwnPropertyDescriptor(window, "anchorAppProbe"), pause = () => new Promise(resolve => setTimeout(resolve, 35));
  const snapshot = w => ({ chrome: Object.getOwnPropertyNames(w.chrome ?? {}), app: typeof w.chrome?.app, appOwn: Object.hasOwn(w.chrome ?? {}, "app"), chromeDescriptor: Object.getOwnPropertyDescriptor(w, "chrome") && (({ writable, enumerable, configurable }) => ({ writable, enumerable, configurable }))(Object.getOwnPropertyDescriptor(w, "chrome")) });
  const create = src => { const f = document.createElement("iframe"); frames.push(f); if (src) f.src = src; document.body.append(f); return f; };
  const waitLoad = async (frame, change) => { const before = frame.contentDocument; let timer; try { await new Promise((resolve, reject) => { timer = setTimeout(() => reject(new Error("iframe navigation timeout")), 3000); frame.onload = () => { if (frame.contentDocument !== before) resolve(); }; change(); }); } finally { clearTimeout(timer); frame.onload = null; } };
  try {
    paths.push({ name: "top", value: snapshot(window) });
    for (const mode of ["normal", "src-before-append", "src-after-append", "src-after-append-unread", "href-after-append", "string-before-append"]) {
      const pre = mode === "src-before-append" ? "javascript:void 0" : mode === "string-before-append" ? "javascript:'<p>string</p>'" : null;
      const frame = create(pre); if (mode === "src-after-append-unread") frame.src = "javascript:void 0";
      const immediate = snapshot(frame.contentWindow);
      if (mode === "src-after-append") frame.src = "javascript:void 0";
      if (mode === "href-after-append") frame.contentWindow.location.href = "javascript:'<p>later</p>'";
      await pause(); paths.push({ name: mode, immediate, value: snapshot(frame.contentWindow) });
      if (mode === "src-before-append") {
        frame.contentWindow.document.open(); frame.contentWindow.document.write("<p>open</p>"); frame.contentWindow.document.close();
        paths.push({ name: "document-open", value: snapshot(frame.contentWindow) });
      }
      if (mode === "string-before-append") {
        await waitLoad(frame, () => { frame.srcdoc = "<p>srcdoc</p>"; });
        paths.push({ name: "srcdoc-after-js", value: snapshot(frame.contentWindow) });
      }
    }
    for (const kind of ["blank", "http"]) {
      const frame = create("javascript:void 0"); await pause();
      await waitLoad(frame, () => { frame.src = kind === "blank" ? "about:blank" : location.href; });
      paths.push({ name: kind + "-after-js", value: snapshot(frame.contentWindow) });
      frame.contentWindow.location.href = "javascript:'<p>after-navigation</p>'"; await pause();
      paths.push({ name: kind + "-then-js", value: snapshot(frame.contentWindow) });
      await waitLoad(frame, () => { frame.src = location.href; });
      paths.push({ name: kind + "-second-navigation", value: snapshot(frame.contentWindow) });
    }
    const outer = create(); let callback, timeout;
    const delivered = new Promise((resolve, reject) => { window.anchorAppProbe = w => { callback = snapshot(w); resolve(); }; timeout = setTimeout(() => reject(new Error("nested callback timeout")), 3000); });
    try { outer.contentWindow.location.href = 'javascript:"<iframe src=\\"javascript:(window.parent.parent[\'anchorAppProbe\'](window),\'\')\\"></iframe>"'; await delivered; }
    finally { clearTimeout(timeout); }
    paths.push({ name: "nested-outer", value: snapshot(outer.contentWindow) }, { name: "nested-inner", value: callback });

    const frame = create(), other = frame.contentWindow, proto = HTMLAnchorElement.prototype;
    const names = []; for (const key in proto) names.push(key);
    // Codex可能禁用TranslateService；缺此开关时用同接口download验证共享DOMString合同，不能据此声称hrefTranslate已获实时oracle。
    const supported = Object.hasOwn(proto, "hrefTranslate"), property = supported ? "hrefTranslate" : "download", attribute = property.toLowerCase();
    const descriptor = Object.getOwnPropertyDescriptor(proto, property), anchor = document.createElement("a"), result = [];
    const error = fn => { try { fn(); return null; } catch (e) { return e.name; } };
    result.push([anchor[property], anchor.getAttribute(attribute), Object.hasOwn(anchor, property)]);
    for (const value of ["zh-CN", "", null, undefined, 7, "\ud800"]) { anchor[property] = value; result.push([anchor[property], anchor.getAttribute(attribute)]); }
    anchor.setAttribute(attribute, "from-attribute"); result.push([anchor[property], anchor.cloneNode()[property]]);
    anchor.removeAttribute(attribute); result.push([anchor[property], anchor.getAttribute(attribute)]);
    const child = other.document.createElement("a"); descriptor.set.call(child, "cross");
    const foreign = Object.getOwnPropertyDescriptor(other.HTMLAnchorElement.prototype, property); foreign.set.call(anchor, "borrowed");
    const host = document.createElement("div"); host.innerHTML = `<a ${attribute}="factory"></a>`;
    const parsed = new DOMParser().parseFromString(`<a ${attribute}="parsed"></a>`, "text/html");
    const anchorContract = {
      supported, property, result, cross: [descriptor.get.call(child), foreign.get.call(anchor)], factories: [host.firstChild[property], parsed.querySelector("a")[property]],
      descriptor: { enumerable: descriptor.enumerable, configurable: descriptor.configurable, getterLength: descriptor.get.length, setterLength: descriptor.set.length, getterOwn: Object.getOwnPropertyNames(descriptor.get), setterOwn: Object.getOwnPropertyNames(descriptor.set) },
      errors: [error(() => descriptor.get.call({})), error(() => descriptor.set.call(document.createElement("area"), "x")), error(() => descriptor.get.call(proto)), error(() => new descriptor.get()), error(() => { anchor[property] = Symbol(); })],
      own: Object.hasOwn(anchor, property), tag: Object.prototype.toString.call(anchor), realm: child instanceof other.HTMLAnchorElement,
    };
    return { paths, names, text: names.map(k => " " + k).join(""), anchorContract };
  } finally {
    for (const f of frames) f.remove();
    if (original) Object.defineProperty(window, "anchorAppProbe", original); else delete window.anchorAppProbe;
  }
}

/**
 * 对受控Moli运行同探针并与冻结Codex/历史输入核对；endpoint/output为SUT和证据文件。
 * @param {string} endpoint Moli自己的调试端点。
 * @param {string} output 本轮证据输出路径。
 * @returns {Promise<void>} 清理自有Context和fixture。
 * @throws {Error} 协议、导航或任一合同断言失败；失败快照仍保存，禁止连接本机浏览器。
 */
async function run(endpoint, output) {
  const fixture = await startSurfaceFixture(), checks = [], meta = { at: new Date().toISOString(), role: "Moli SUT", realm: "Window and owned child frames", fixtureUrl: fixture.url + "/plain", probe: probeAnchorChromeApp.toString() };
  const eq = (a, b, message) => { assert.deepEqual(a, b, message); checks.push(message); };
  let cdp, browserContextId;
  try {
    meta.version = await (await fetch(endpoint + "/json/version")).json();
    assert.equal(new URL(meta.version.webSocketDebuggerUrl).pathname, "/devtools/browser/moli-browser");
    cdp = await Cdp.connect(meta.version.webSocketDebuggerUrl, 30000);
    ({ browserContextId } = await cdp.send("Target.createBrowserContext", { disposeOnDetach: true }));
    const { targetId } = await cdp.send("Target.createTarget", { browserContextId, url: "about:blank" });
    const { sessionId } = await cdp.send("Target.attachToTarget", { targetId, flatten: true });
    await cdp.send("Page.enable", {}, sessionId); await cdp.send("Page.navigate", { url: fixture.url + "/plain" }, sessionId);
    const r = await cdp.send("Runtime.evaluate", { expression: `(${meta.probe})()`, awaitPromise: true, returnByValue: true }, sessionId);
    assert.ok(!r.exceptionDetails, JSON.stringify(r.exceptionDetails)); meta.value = r.result.value;
    const oracle = JSON.parse(await readFile("doc/evidence/ANCHOR_CHROME_APP_CODEX_20261019.json", "utf8"));
    eq(meta.probe.replace(/\r\n/g, "\n").trim(), oracle.probe.replace(/\r\n/g, "\n").trim(), "两端同探针");
    eq(meta.value.paths, oracle.value.paths, "全部创建/导航路径及chrome真实归属描述符");
    const prior = JSON.parse(await readFile("doc/evidence/STARBUCKS_ASSIGNMENT_TRACE_20261018.json", "utf8"));
    eq(meta.value.text, prior.sides.chrome.anchorPrototype.text, "目标Chrome完整375成员输入和顺序");
    eq(meta.value.names.filter(k => k !== "hrefTranslate"), oracle.value.names, "当前Codex功能开关外全部374成员");
    eq(meta.value.anchorContract.supported, true, "真实Anchor原型声明包含hrefTranslate");
    const { property: _a, supported: _b, ...actual } = meta.value.anchorContract, { property: _c, supported: _d, ...expected } = oracle.value.anchorContract;
    eq(actual, expected, "共享DOMString反射/工厂/跨Realm/异常/构造/描述符合约");
    meta.sourceSha256 = createHash("sha256").update(await readFile(new URL(import.meta.url))).digest("hex");
    meta.checks = checks; console.log(`PASS ${checks.length} groups; ${meta.value.paths.length} iframe boundaries; ${meta.value.names.length} Anchor members`);
  } catch (error) { meta.error = error.stack; throw error; }
  finally {
    if (browserContextId) await cdp.send("Target.disposeBrowserContext", { browserContextId }).catch(() => {});
    cdp?.socket.close(); fixture.server.close(); await writeFile(output, JSON.stringify(meta, null, 2));
  }
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) run(process.argv[2] ?? "http://127.0.0.1:9352", process.argv[3] ?? "doc/evidence/ANCHOR_CHROME_APP_MOLI_20261019.json").catch(error => { console.error(error.stack); process.exitCode = 1; });
