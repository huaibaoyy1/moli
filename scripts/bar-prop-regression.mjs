import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { Cdp } from "./quick-page.mjs";
import { startSurfaceFixture } from "./profile-surface-regression.mjs";

/**
 * 在自有fixture核对六个BarProp的完整可观察合同；无参数，返回主/子Realm及弹窗快照。
 * @returns {object} 品牌、缓存、描述符、Replaceable、receiver、克隆和生命周期结果。
 * @throws {Error} API缺失或同步窗口操作失败；finally恢复替换属性并移除自建frame/弹窗，不修改用户窗口。
 */
export async function probeBarProps() {
  const names = ["locationbar", "menubar", "personalbar", "scrollbars", "statusbar", "toolbar"], frames = [], popups = [];
  const error = fn => { try { fn(); return null; } catch (e) { return e.name; } };
  const descriptor = d => ({ configurable: d.configurable, enumerable: d.enumerable, getter: [d.get.name, d.get.length, Object.getOwnPropertyNames(d.get)], setter: [d.set.name, d.set.length, Object.getOwnPropertyNames(d.set)] });
  const create = () => { const f = document.createElement("iframe"); document.body.append(f); frames.push(f); return f; };
  const snapshot = w => {
    const bars = names.map(k => w[k]);
    return { rows: names.map((name, i) => { const v = bars[i]; return { name, tag: Object.prototype.toString.call(v), own: Reflect.ownKeys(v).map(String), proto: Object.getOwnPropertyNames(Object.getPrototypeOf(v)), constructor: v.constructor.name, instanceof: v instanceof w.BarProp, visible: v.visible, same: v === w[name], descriptor: descriptor(Object.getOwnPropertyDescriptor(w, name)), visibleDescriptor: (() => { const d = Object.getOwnPropertyDescriptor(w.BarProp.prototype, "visible"); return { enumerable: d.enumerable, configurable: d.configurable, getter: [d.get.name, d.get.length, Object.getOwnPropertyNames(d.get)], hasSetter: !!d.set }; })() }; }), distinct: new Set(bars).size };
  };
  try {
    const main = snapshot(window), frame = create(), w = frame.contentWindow, child = snapshot(w);
    const cross = names.map(name => { const a = Object.getOwnPropertyDescriptor(window, name), b = Object.getOwnPropertyDescriptor(w, name), v = w[name]; return [a.get.call(w) === v, b.get.call(window) === window[name], Object.getPrototypeOf(v) === w.BarProp.prototype, v instanceof BarProp, Object.getOwnPropertyDescriptor(BarProp.prototype, "visible").get.call(v)]; });
    const replacement = names.map(name => { const d = Object.getOwnPropertyDescriptor(w, name), original = w[name], value = { name }; try { w[name] = value; const after = Object.getOwnPropertyDescriptor(w, name); return { same: w[name] === value, cached: d.get.call(w) === original, descriptor: [after.writable, after.enumerable, after.configurable, Object.hasOwn(after, "get")] }; } finally { Object.defineProperty(w, name, d); } });
    const errors = names.map(name => { const d = Object.getOwnPropertyDescriptor(window, name); return [error(() => d.get.call({})), error(() => d.get.call(Window.prototype)), error(() => d.set.call({}, 1)), error(() => new d.get()), error(() => new d.set())]; });
    const bar = toolbar, visible = Object.getOwnPropertyDescriptor(BarProp.prototype, "visible").get;
    const native = { newError: error(() => new BarProp()), callError: error(() => BarProp()), visibleBad: error(() => visible.call({})), visibleSpoof: error(() => visible.call(Object.create(BarProp.prototype))), readonly: error(() => { "use strict"; bar.visible = false; }), clone: error(() => structuredClone(bar)), globalOwn: Reflect.ownKeys(window).filter(k => typeof k === "string" && k.startsWith("__moliWindowBar")) };
    const frozen = create().contentWindow, frozenDescriptor = Object.getOwnPropertyDescriptor(frozen, "toolbar"); Object.defineProperty(frozen, "toolbar", { value: 3, configurable: false });
    native.frozenSetter = error(() => frozenDescriptor.set.call(frozen, 4)); native.frozenValue = frozen.toolbar;
    const held = names.map(name => w[name]); frame.remove(); const detached = held.map(v => v.visible);
    const popupCases = [];
    for (const [name, features] of [["regular", ""], ["popup", "popup,width=240,height=200,toolbar=no,menubar=no,location=no,status=no,scrollbars=no"]]) {
      const popup = window.open("about:blank", "bar-prop-" + name, features); if (!popup) throw new Error("BarProp popup fixture blocked"); popups.push(popup);
      const value = snapshot(popup), held = names.map(k => popup[k]);
      const nested = popup.eval(`(()=>{const f=document.createElement('iframe');document.body.append(f);try{return ${JSON.stringify(names)}.map(k=>f.contentWindow[k].visible)}finally{f.remove()}})()`);
      popup.close(); const closed = held.map(v => v.visible); let settled = closed;
      for (let i = 0; i < 50 && settled.some(Boolean); i++) { await new Promise(resolve => setTimeout(resolve, 10)); settled = held.map(v => v.visible); }
      popupCases.push({ name, value, nested, closed, settled });
    }
    return { main, child, cross, replacement, errors, native, detached, popupCases };
  } finally { for (const f of frames) f.remove(); for (const w of popups) if (!w.closed) w.close(); }
}

/**
 * 运行Moli同探针并逐字段比较冻结Codex；参数为自有SUT和证据路径，返回空。
 * @param {string} endpoint Moli端点。
 * @param {string} output 验证证据路径。
 * @returns {Promise<void>} 只清理本脚本的Context及HTTP fixture。
 * @throws {Error} 协议、能力或任一合同不一致；失败快照仍保存，不连接本机浏览器。
 */
async function run(endpoint, output) {
  const fixture = await startSurfaceFixture(), meta = { at: new Date().toISOString(), role: "Moli SUT", realm: "Window/iframe/popup", fixture: fixture.url, probe: probeBarProps.toString() }; let cdp, browserContextId;
  try {
    meta.version = await (await fetch(endpoint + "/json/version")).json(); assert.equal(new URL(meta.version.webSocketDebuggerUrl).pathname, "/devtools/browser/moli-browser");
    cdp = await Cdp.connect(meta.version.webSocketDebuggerUrl, 30000); ({ browserContextId } = await cdp.send("Target.createBrowserContext", { disposeOnDetach: true }));
    const { targetId } = await cdp.send("Target.createTarget", { browserContextId, url: "about:blank" }), { sessionId } = await cdp.send("Target.attachToTarget", { targetId, flatten: true });
    await cdp.send("Page.enable", {}, sessionId); await cdp.send("Page.navigate", { url: fixture.url + "/plain" }, sessionId);
    const r = await cdp.send("Runtime.evaluate", { expression: `(${meta.probe})()`, awaitPromise: true, returnByValue: true }, sessionId); assert.ok(!r.exceptionDetails, JSON.stringify(r.exceptionDetails)); meta.value = r.result.value;
    const oracle = JSON.parse(await readFile("doc/evidence/BAR_PROP_CODEX_20261019.json", "utf8"));
    assert.equal(meta.probe.replace(/\r\n/g, "\n"), oracle.probe.replace(/\r\n/g, "\n"));
    meta.checks = [];
    for (const key of Object.keys(oracle.value)) { assert.deepEqual(meta.value[key], oracle.value[key], key); meta.checks.push(key); }
    console.log(`PASS: ${meta.checks.length} groups; six BarProps; two popup kinds and detached iframe`);
  } catch (e) { meta.error = e.stack; throw e; }
  finally { if (browserContextId) await cdp.send("Target.disposeBrowserContext", { browserContextId }).catch(() => {}); cdp?.socket.close(); fixture.server.closeAllConnections(); fixture.server.close(); await writeFile(output, JSON.stringify(meta, null, 2)); }
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) run(process.argv[2] ?? "http://127.0.0.1:9352", process.argv[3] ?? "doc/evidence/BAR_PROP_MOLI_20261019.json").catch(e => { console.error(e.stack); process.exitCode = 1; });
