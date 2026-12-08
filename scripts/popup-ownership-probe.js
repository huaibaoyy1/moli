/**
 * 由内存 HTML 自身采集真实 popup 事件，避免初始 Window 被导航替换而丢监听器。
 * @returns {Promise<object>} failures、samples 和 popup 被阻止等 unsupported 原因。
 * @throws {Error} 未预期的探针错误；页面消息带随机标记，不访问外网。
 */
(async () => {
  const failures = [], samples = [], unsupported = [], seen = new Set();
  const token = `${Date.now()}-${Math.random()}`;
  let popup = null, timer = null, finish;
  const completed = new Promise(resolve => { finish = resolve; });
  /**
   * 在 popup 的新文档中尽早注册监听并回传可克隆的快照。
   * @param {string} token 父页面为本轮消息生成的标记。
   * @returns {void} 无返回值；原生事件仍由浏览器实际触发。
   * @throws {Error} 事件检查错误经消息交付，不替换或修补标准 API。
   */
  function startPopup(token) {
    const post = (kind, sample, failures = []) => opener.postMessage({ popupOwnership: token, kind, sample, failures }, "*");
    const inspect = (name, event, type, Constructor, trusted) => {
      const failures = [], own = Reflect.ownKeys(event).map(String), owners = {};
      const check = (condition, message) => { if (!condition) failures.push(`${name}: ${message}`); };
      check(own.length === 1 && own[0] === "isTrusted", `own keys ${JSON.stringify(own)}`);
      const descriptor = Object.getOwnPropertyDescriptor(event, "isTrusted");
      check(descriptor && typeof descriptor.get === "function" && descriptor.set === undefined && descriptor.enumerable === true && descriptor.configurable === false, "isTrusted descriptor");
      check(event.type === type && event.isTrusted === trusted, "type/trust");
      check(event instanceof Constructor, "event prototype in popup Realm");
      check(event.currentTarget === window, "currentTarget during callback");
      for (const property of type === "popstate" ? ["type", "state", "target", "currentTarget"] : ["type", "target", "currentTarget"]) {
        check(!Object.hasOwn(event, property), `${property} own standard member`);
        let prototype = Object.getPrototypeOf(event);
        while (prototype && !Object.hasOwn(prototype, property)) prototype = Object.getPrototypeOf(prototype);
        const field = prototype && Object.getOwnPropertyDescriptor(prototype, property);
        check(field && typeof field.get === "function" && field.get.call(event) === event[property], `${property} inherited getter`);
        owners[property] = prototype?.constructor?.name || null;
        if (field?.get) {
          let rejected = false;
          try { field.get.call({}); } catch (error) { rejected = error.name === "TypeError"; }
          check(rejected, `${property} illegal receiver`);
        }
      }
      if (type === "popstate") check(event.state === null, "original null state");
      return { sample: { name, own, owners, trusted: event.isTrusted, state: type === "popstate" ? event.state : undefined, target: event.target === window ? "Window" : event.target === document ? "Document" : "other" }, failures };
    };
    const send = (kind, event, type, Constructor, trusted) => {
      try { const result = inspect(`popup.${kind}`, event, type, Constructor, trusted); post(kind, result.sample, result.failures); }
      catch (error) { post(kind, null, [`popup.${kind}: ${error.name}: ${error.message}`]); }
    };
    addEventListener("popstate", event => send("popstate", event, "popstate", PopStateEvent, true), { once: true });
    addEventListener("load", event => {
      send("load", event, "load", Event, true);
      const scripted = new Event("popup-script-probe");
      let delivered = null;
      const listener = value => { delivered = value; send("scriptDispatch", value, "popup-script-probe", Event, false); };
      addEventListener("popup-script-probe", listener);
      dispatchEvent(scripted);
      removeEventListener("popup-script-probe", listener);
      if (delivered !== scripted) post("scriptDispatch", null, ["popup.scriptDispatch: event identity"]);
      location.hash = "popup-owned-state";
    }, { once: true });
  }
  const receive = event => {
    const value = event.data;
    if (!value || value.popupOwnership !== token) return;
    if (event.source !== popup) failures.push(`popup.${value.kind}: wrong message source`);
    failures.push(...value.failures);
    if (value.sample) samples.push(value.sample);
    seen.add(value.kind);
    if (["load", "popstate", "scriptDispatch"].every(kind => seen.has(kind))) finish();
  };
  addEventListener("message", receive);
  const html = `<!doctype html><title>popup ownership probe</title><script>(${startPopup.toString()})(${JSON.stringify(token)})</script><body>local fixture</body>`;
  const url = URL.createObjectURL(new Blob([html], { type: "text/html" }));
  try {
    popup = window.open(url, "_blank");
    if (popup === null) unsupported.push("window.open returned null: popup blocked or unsupported");
    else if (popup.closed === true) unsupported.push("window.open returned a closed handle: popup environment unavailable");
    else {
      timer = setTimeout(() => {
        if (popup.closed === true && seen.size === 0) {
          unsupported.push("popup handle closed before any fixture event: popup environment unavailable");
          finish();
          return;
        }
        for (const kind of ["load", "popstate", "scriptDispatch"]) if (!seen.has(kind)) failures.push(`popup.${kind}: event timeout`);
        finish();
      }, 5000);
      await completed;
    }
  } catch (error) { failures.push(`popup: ${error.name}: ${error.message}`); }
  finally {
    if (timer !== null) clearTimeout(timer);
    removeEventListener("message", receive);
    if (popup !== null) { try { popup.close(); } catch (error) { failures.push(`popup cleanup: ${error.name}: ${error.message}`); } }
    URL.revokeObjectURL(url);
  }
  return { failures, samples, unsupported };
})()
