/** 复现截图的创建路径；无参数，返回Window与Anchor完整名称快照；超时/导航失败抛错，finally恢复xi并移除本次iframe，不安装修复hook。 */
export async function probeIframePath() {
  const snapshot = (w, label) => {
    const own = Object.getOwnPropertyNames(w), data = [], methods = [];
    for (const name of own) {
      const d = Object.getOwnPropertyDescriptor(w, name);
      if (d && d.enumerable === false && d.get === undefined) (typeof d.value === "function" ? methods : data).push(name);
    }
    const a = w.document.createElement("a"), anchor = [];
    for (const name in a) anchor.push(name);
    return { label, href: w.location.href, url: w.document.URL, chromeType: typeof w.chrome, chromeKeys: w.chrome ? Object.getOwnPropertyNames(w.chrome) : [], appOwn: !!w.chrome && Object.hasOwn(w.chrome, "app"), appType: typeof w.chrome?.app, own, methods, data, anchor };
  };
  const result = { top: snapshot(window, "top"), path: 'javascript:"<iframe src=\\"javascript:(window.parent.parent[\'xi\'](window),\'\')\\"></iframe>"' };
  const original = Object.getOwnPropertyDescriptor(window, "xi"), frame = document.createElement("iframe");
  document.body.appendChild(frame);
  try {
    result.blankImmediate = snapshot(frame.contentWindow, "blank-immediate");
    await new Promise(resolve => setTimeout(resolve, 30));
    result.blankDelayed = snapshot(frame.contentWindow, "blank-delayed");
    let child;
    await new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(Error("nested javascript iframe callback timed out")), 5000);
      window.xi = w => { try { child = w; result.nestedCallback = snapshot(w, "nested-callback"); resolve(); } catch (error) { reject(error); } finally { clearTimeout(timer); } };
      frame.contentWindow.location.href = result.path;
    });
    result.outerAfter = snapshot(frame.contentWindow, "outer-after-string-navigation");
    await new Promise(resolve => setTimeout(resolve, 30));
    result.nestedDelayed = snapshot(child, "nested-delayed");
    return result;
  } finally { frame.remove(); if (original) Object.defineProperty(window, "xi", original); else delete window.xi; }
}

/** 区分出生即JS URL与已存在Window后导航；无参数，返回三种路径的app快照；超时抛错，finally恢复xi并清理自建节点，仅作诊断。 */
export async function probeIframeVariants() {
  const original = Object.getOwnPropertyDescriptor(window, "xi"), out = [];
  const snapshot = w => ({ url: w.document.URL, origin: w.origin, chrome: Object.getOwnPropertyNames(w.chrome ?? {}), app: typeof w.chrome?.app });
  try {
    for (const mode of ["src-before-append", "src-after-append", "location-after-append"]) {
      const frame = document.createElement("iframe"), row = { mode };
      try {
        let child;
        await new Promise((resolve, reject) => {
          const timer = setTimeout(() => reject(Error(mode + " timeout")), 5000);
          window.xi = w => { try { child = w; row.callback = snapshot(w); resolve(); } catch (error) { reject(error); } finally { clearTimeout(timer); } };
          const url = "javascript:(window.parent['xi'](window),'')";
          if (mode === "src-before-append") { frame.src = url; document.body.append(frame); }
          else { document.body.append(frame); row.before = snapshot(frame.contentWindow); if (mode === "src-after-append") frame.src = url; else frame.contentWindow.location.href = url; }
        });
        await new Promise(resolve => setTimeout(resolve, 30));
        row.delayed = snapshot(child); out.push(row);
      } finally { frame.remove(); }
    }
    return out;
  } finally { if (original) Object.defineProperty(window, "xi", original); else delete window.xi; }
}

/** 校验本轮固化的差异证据；无参数，CLI返回通过计数；文件/断言失败抛错，不修改页面或产物，修复阶段应另存新版采集文件。 */
if (typeof process !== "undefined" && process.argv[1] && import.meta.url === (await import("node:url")).pathToFileURL(process.argv[1]).href) {
  const { readFile } = await import("node:fs/promises"), { default: assert } = await import("node:assert/strict");
  const read = async name => JSON.parse(await readFile(new URL("../doc/evidence/" + name, import.meta.url), "utf8"));
  const oracle = await read("IFRAME_PATH_CODEX_20261019.json"), moli = await read("IFRAME_PATH_MOLI_20261019.json");
  const variants = await read("IFRAME_VARIANTS_CODEX_20261019.json"), sutVariants = await read("IFRAME_VARIANTS_MOLI_20261019.json");
  const canon = s => s.replace(/\r\n/g, "\n").trim();
  assert.equal(canon(oracle.probe), canon(moli.probe)); assert.equal(canon(variants.probe), canon(sutVariants.probe));
  for (const file of [oracle, moli, variants, sutVariants]) assert.equal(file.result.exceptionDetails, undefined);
  const c = oracle.result.result.value, m = moli.result.result.value;
  assert.deepEqual(c.blankImmediate.chromeKeys, ["loadTimes", "csi", "app"]);
  assert.deepEqual(c.nestedCallback.chromeKeys, ["loadTimes", "csi"]); assert.deepEqual(c.nestedDelayed.chromeKeys, ["loadTimes", "csi"]);
  assert.equal(m.nestedCallback.appOwn, true); assert.deepEqual(c.nestedCallback.anchor, m.nestedCallback.anchor);
  assert.deepEqual(variants.result.result.value.map(row => row.delayed.app), ["undefined", "object", "object"]);
  assert.deepEqual(sutVariants.result.result.value.map(row => row.delayed.app), ["object", "object", "object"]);
  const href = await read("IFRAME_74_VS_HREF12_20261019.json"), baseline = await read("STARBUCKS_LOG_DIFF_20261018.json");
  assert.equal(href.hrefProbe.count, 12); assert.equal(href.hrefProbe.slotBinding.slot, 62); assert.equal(href.slot74.anchorCount, 1); assert.equal(href.slot74.memberCount, 374);
  const { createHash } = await import("node:crypto");
  assert.equal(createHash("sha256").update(Buffer.from(href.hrefProbe.delivery.bytes)).digest("hex"), baseline.chrome.last.slots[62].sha256);
  const delivery = (await read("IFRAME_74_CALLBACK_DELIVERY_20261019.json")).confirmed;
  assert.equal(delivery.registration74.targetFn, 124321); assert.equal(delivery.overwrite.targetFn, 128873);
  assert.ok(delivery.registration74.tick < delivery.overwrite.tick && delivery.overwrite.tick < delivery.firstDelivery.tick);
  assert.equal(delivery.actualRoute.targetFn, 128873); assert.equal(delivery.entered74, false);
  console.log("PASS: same probe; six path snapshots; creation/navigation variants; exact Anchor sequence; known app difference");
}
