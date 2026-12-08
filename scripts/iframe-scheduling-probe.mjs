/** 对照同名回调与JS URL任务交付；无参数，返回多轮事件序列；单轮超时保留未交付信息，finally清理iframe/回调，仅诊断不替换标准接口。 */
export async function probeIframeScheduling() {
  const results = [], modes = ["same-task", "timers", "chained-timers", "sequential", "unique-timers"];
  for (let round = 0; round < 3; round++) for (const mode of modes) {
    const events = [], frames = [], owners = new WeakMap(), names = new Map(), seen = new Set(), start = performance.now();
    let stopped = false, done;
    const completed = new Promise(resolve => { done = resolve; });
    const log = (type, extra = {}) => events.push({ type, at: performance.now() - start, ...extra });
    const register = index => {
      if (stopped) return;
      const frame = document.createElement("iframe"); frames.push(frame); owners.set(frame, index);
      document.body.append(frame);
      const name = mode === "unique-timers" ? `xi_sched_${round}_${index}` : "xi_sched";
      if (!names.has(name)) names.set(name, Object.getOwnPropertyDescriptor(window, name));
      window[name] = child => {
        const actual = owners.get(child.frameElement?.ownerDocument.defaultView.frameElement);
        log("callback", { bound: index, actual }); seen.add(actual);
        if (seen.size === 4) done();
      };
      log("register", { index, name });
      frame.contentWindow.location.href = `javascript:"<iframe src=\\"javascript:(window.parent.parent['${name}'](window),'')\\"></iframe>"`;
      log("navigate-return", { index });
    };
    try {
      if (mode === "same-task") for (let i = 0; i < 4; i++) register(i);
      else if (mode === "timers" || mode === "unique-timers") for (let i = 0; i < 4; i++) setTimeout(() => register(i), 0);
      else if (mode === "chained-timers") {
        const next = i => setTimeout(() => { register(i); if (i < 3) next(i + 1); }, 0); next(0);
      } else {
        for (let i = 0; i < 4; i++) {
          register(i);
          for (let wait = 0; wait < 100 && !seen.has(i); wait++) await new Promise(resolve => setTimeout(resolve, 2));
        }
      }
      await Promise.race([completed, new Promise(resolve => setTimeout(resolve, 400))]);
      log("finish", { received: seen.size });
      results.push({ round, mode, events });
    } finally {
      stopped = true;
      for (const frame of frames) frame.remove();
      for (const [name, descriptor] of names) { if (descriptor) Object.defineProperty(window, name, descriptor); else delete window[name]; }
    }
  }
  return results;
}

/** 校验已固化的两端同探针证据；无参数，返回CLI摘要；文件/断言失败抛错，不修改浏览器或运行时，结论仅针对本批实测。 */
if (typeof process !== "undefined" && process.argv[1] && import.meta.url === (await import("node:url")).pathToFileURL(process.argv[1]).href) {
  const { readFile, writeFile } = await import("node:fs/promises"), { default: assert } = await import("node:assert/strict");
  const read = async name => JSON.parse(await readFile(new URL("../doc/evidence/" + name, import.meta.url), "utf8"));
  const chrome = await read("IFRAME_SCHEDULING_CODEX_20261019.json"), moli = await read("IFRAME_SCHEDULING_MOLI_20261019.json");
  assert.equal(chrome.probe.replace(/\r\n/g, "\n").trim(), moli.probe.replace(/\r\n/g, "\n").trim());
  assert.equal(chrome.result.exceptionDetails, undefined); assert.equal(moli.result.exceptionDetails, undefined);
  const c = chrome.result.result.value, m = moli.result.result.value, rows = [];
  assert.equal(c.length, 15); assert.equal(m.length, 15);
  for (let i = 0; i < c.length; i++) {
    assert.equal(c[i].round, m[i].round); assert.equal(c[i].mode, m[i].mode);
    const order = x => x.events.filter(e => e.type === "register" || e.type === "callback").map(e => e.type === "register" ? `R${e.index}` : `C${e.actual}->${e.bound}`);
    for (const x of [c[i], m[i]]) {
      assert.equal(x.events.filter(e => e.type === "register").length, 4); assert.equal(x.events.filter(e => e.type === "callback").length, 4);
      if (["sequential", "unique-timers"].includes(x.mode)) assert.ok(x.events.filter(e => e.type === "callback").every(e => e.bound === e.actual));
    }
    if (c[i].mode === "chained-timers") {
      assert.ok(c[i].events.findIndex(e => e.type === "callback") < c[i].events.findIndex(e => e.type === "register" && e.index === 2));
      assert.ok(m[i].events.findIndex(e => e.type === "callback") > m[i].events.findIndex(e => e.type === "register" && e.index === 3));
    }
    rows.push({ round: c[i].round, mode: c[i].mode, chrome: order(c[i]), moli: order(m[i]) });
  }
  const original = await read("IFRAME_SCHEDULING_CHROME74_ORDER_20261019.json");
  assert.ok(original.chromeOrder.register74 < original.chromeOrder.enter74 && original.chromeOrder.enumerateAnchor < original.chromeOrder.nextOverwrite);
  assert.equal(original.moliOrder.entered74, false); assert.equal(original.diagnosticValidation.targetUsable, true);
  await writeFile(new URL("../doc/evidence/IFRAME_SCHEDULING_DIFF_20261019.json", import.meta.url), JSON.stringify({ at: new Date().toISOString(), sameProbe: true, rows, original }, null, 2));
  console.log("PASS: 15 paired cases, three chained-timer ordering differences; original Chrome enters 74 before overwrite");
}
