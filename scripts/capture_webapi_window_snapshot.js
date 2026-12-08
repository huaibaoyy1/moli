/**
 * 捕获当前 Moli 页面 realm 中 Window、native constructor 与 prototype 的可观察形状。
 *
 * @param {void} 无参数；由 `moli.exe fetch --eval-file` 在页面 realm 执行。
 * @returns {string} 保留顺序的 Window 快照 JSON。
 * @throws {Error} 快照构造或 JSON 序列化失败时抛出。
 * @remarks 用于与 Codex 浏览器 oracle 对照，不启动任何外部浏览器。
 */
(() => {
  "use strict";
  /**
   * 在保留探针错误边界的同时执行一项可能失败的浏览器操作。
   *
   * @param {string} label 探针名称。
   * @param {Function} probe 待执行探针。
   * @returns {{ok: boolean, value?: *, error?: object}} 探针结果。
   * @throws {never} 探针异常会转换为结果，不向外抛出。
   */
  const safeProbe = (label, probe) => {
    try { return {ok: true, value: probe()}; }
    catch (error) { return {ok: false, error: {label, name: String(error?.name || ""), message: String(error?.message || error || "")}}; }
  };
  /**
   * 为字符串键和 well-known/local Symbol 生成稳定 token。
   *
   * @returns {(key: string|symbol) => object} 键编码函数。
   * @throws {never} 编码不执行用户定义 getter。
   */
  const encodeKey = (() => {
    const symbolIds = new Map();
    let localSymbolIndex = 0;
    const wellKnownNames = Object.getOwnPropertyNames(Symbol).filter(name => typeof Symbol[name] === "symbol");
    return key => {
      if (typeof key === "string") return {token: `string:${key}`, type: "string", value: key};
      const wellKnown = wellKnownNames.find(name => Symbol[name] === key) || null;
      const globalKey = Symbol.keyFor(key) || null;
      let token = wellKnown ? `well-known:${wellKnown}` : globalKey !== null ? `global:${globalKey}` : null;
      if (!token) {
        if (!symbolIds.has(key)) symbolIds.set(key, `local:${localSymbolIndex++}`);
        token = symbolIds.get(key);
      }
      return {token, type: "symbol", description: key.description === undefined ? null : key.description, globalKey, wellKnown};
    };
  })();
  /**
   * 捕获一个 key 投影并保持原始顺序。
   *
   * @param {string} label 投影名称。
   * @param {Function} producer 产生 key 数组的函数。
   * @returns {object} 编码后的有序 key 列表或错误信息。
   * @throws {never} producer 错误由 safeProbe 转换。
   */
  const captureKeys = (label, producer) => {
    const result = safeProbe(label, producer);
    return result.ok ? {ok: true, keys: result.value.map(encodeKey)} : result;
  };
  /**
   * 按 Reflect.ownKeys 顺序捕获 data/accessor descriptor。
   *
   * @param {object|Function} target 被检查对象。
   * @returns {object} descriptor 列表或错误信息。
   * @throws {never} descriptor 读取错误由 safeProbe 转换。
   */
  const captureDescriptors = target => {
    const result = safeProbe("Object.getOwnPropertyDescriptor", () => Reflect.ownKeys(target).map(key => {
      const descriptor = Object.getOwnPropertyDescriptor(target, key);
      const data = Object.prototype.hasOwnProperty.call(descriptor, "value");
      return {
        key: encodeKey(key),
        enumerable: descriptor.enumerable,
        configurable: descriptor.configurable,
        writable: data ? descriptor.writable : null,
        hasGetter: data ? false : typeof descriptor.get === "function",
        hasSetter: data ? false : typeof descriptor.set === "function",
        valueType: data ? typeof descriptor.value : null,
        functionLength: data && typeof descriptor.value === "function" ? descriptor.value.length : null
      };
    }));
    return result.ok ? {ok: true, descriptors: result.value} : result;
  };
  /**
   * 捕获 target 的五种枚举投影与 descriptor。
   *
   * @param {object|Function} target 被检查对象。
   * @returns {object} 有序枚举和 descriptor 快照。
   * @throws {never} 单项投影错误被独立记录。
   */
  const captureEnumeration = target => {
    const forIn = safeProbe("for...in", () => {
      const keys = [];
      for (const key in target) keys.push(encodeKey(key));
      return keys;
    });
    return {
      reflectOwnKeys: captureKeys("Reflect.ownKeys", () => Reflect.ownKeys(target)),
      ownPropertyNames: captureKeys("Object.getOwnPropertyNames", () => Object.getOwnPropertyNames(target)),
      ownPropertySymbols: captureKeys("Object.getOwnPropertySymbols", () => Object.getOwnPropertySymbols(target)),
      objectKeys: captureKeys("Object.keys", () => Object.keys(target)),
      forIn: forIn.ok ? {ok: true, keys: forIn.value} : forIn,
      descriptors: captureDescriptors(target)
    };
  };
  /**
   * 不调用 getter 地识别原型链节点。
   *
   * @param {object} object 原型对象。
   * @returns {string|null} toStringTag 或 constructor 名称。
   * @throws {never} 缺少标签时返回 null。
   */
  const identifyPrototype = object => {
    const tag = Object.getOwnPropertyDescriptor(object, Symbol.toStringTag);
    if (tag && typeof tag.value === "string") return tag.value;
    const constructor = Object.getOwnPropertyDescriptor(object, "constructor");
    return constructor && typeof constructor.value === "function" && constructor.value.name ? constructor.value.name : null;
  };
  const realm = {name: "window", contextType: "window", targets: []};
  const seen = new WeakSet();
  /**
   * 捕获一个目标的原型链、枚举结果和 descriptor。
   *
   * @param {string} label 快照中的稳定目标名。
   * @param {object|Function} target 目标对象。
   * @returns {void} 结果追加到 realm.targets。
   * @throws {Error} 原型链访问异常时向外抛出。
   */
  const captureTarget = (label, target) => {
    const prototypeChain = [];
    let prototype = Object.getPrototypeOf(target);
    while (prototype) {
      prototypeChain.push(identifyPrototype(prototype));
      prototype = Object.getPrototypeOf(prototype);
    }
    realm.targets.push({label, prototypeChain, enumeration: captureEnumeration(target)});
  };
  /**
   * 只捕获一次目标及其原型链和 descriptor。
   *
   * @param {string} label 快照中的稳定目标名。
   * @param {object|Function} target 目标对象。
   * @returns {void} 结果追加到 realm.targets。
   * @throws {Error} 原型链访问本身异常时向外抛出。
   */
  const addTarget = (label, target) => {
    if (!target || (typeof target !== "object" && typeof target !== "function") || seen.has(target)) return;
    seen.add(target);
    captureTarget(label, target);
  };
  /**
   * 保留每个全局名称的 constructor/prototype 别名记录。
   *
   * @param {string} label 别名对应的目标名。
   * @param {object|Function} target 共享的 constructor 或 prototype。
   * @returns {void} 别名目标追加到 realm.targets。
   * @throws {Error} 原型链访问异常时向外抛出。
   * @remarks constructor 与 prototype 可能共享 identity，但 Web 可观察名称不能丢。
   */
  const addNamedTarget = (label, target) => {
    if (!target || (typeof target !== "object" && typeof target !== "function")) return;
    captureTarget(label, target);
  };
  /**
   * 从 globalThis 中按自身键顺序发现 native constructors 和 prototypes。
   *
   * @returns {void} 目标追加到 realm.targets。
   * @throws {Error} Reflect.ownKeys 或 constructor 原型访问失败时抛出。
   */
  const addNativeConstructors = () => {
    const builtinNames = new Set([
      "AggregateError", "Array", "ArrayBuffer", "BigInt", "BigInt64Array",
      "BigUint64Array", "Boolean", "DataView", "Date", "Error", "EvalError",
      "FinalizationRegistry", "Float32Array", "Float64Array", "Function",
      "Int8Array", "Int16Array", "Int32Array", "Iterator", "Map", "Number",
      "Object", "Promise", "Proxy", "RangeError", "ReferenceError", "RegExp",
      "Set", "String", "Symbol", "SyntaxError", "TypeError", "Uint8Array",
      "Uint8ClampedArray", "Uint16Array", "Uint32Array", "URIError", "WeakMap",
      "WeakRef", "WeakSet"
    ]);
    for (const key of Reflect.ownKeys(globalThis)) {
      if (typeof key !== "string" || builtinNames.has(key)) continue;
      const constructor = Object.getOwnPropertyDescriptor(globalThis, key)?.value;
      if (typeof constructor !== "function" || !constructor.prototype) continue;
      addNamedTarget(`${key}.constructor`, constructor);
      addNamedTarget(`${key}.prototype`, constructor.prototype);
    }
  };
  addTarget("globalThis", globalThis);
  for (const name of ["document", "navigator", "location", "crypto", "performance", "screen"]) {
    const descriptor = Object.getOwnPropertyDescriptor(globalThis, name);
    if (!descriptor || (!("value" in descriptor) && !descriptor.get)) continue;
    const result = safeProbe(`window.${name}`, () => globalThis[name]);
    if (result.ok) addTarget(name, result.value);
  }
  addNativeConstructors();
  const userAgent = navigator.userAgent;
  const browserMajor = Number(userAgent.match(/Chrome\/(\d+)/)?.[1] || 0) || null;
  return JSON.stringify({
    schemaVersion: "codex-browser-window/1",
    runtime: "moli-quick-dev",
    target: {
      browser: browserMajor ? `Chrome/${browserMajor}` : "unknown",
      browserMajor,
      userAgent,
      extractedAt: new Date().toISOString(),
      source: "Moli quick-dev runtime",
      orderingModel: {
        ownPropertyKeys: "ECMAScript OrdinaryOwnPropertyKeys or host-defined exotic override",
        integerIndexKeys: "ascending numeric index order",
        stringKeys: "insertion order after integer indices",
        symbolKeys: "insertion order after string keys",
        forIn: "enumerable string keys with prototype traversal and duplicate suppression"
      }
    },
    realms: [realm]
  });
})()
