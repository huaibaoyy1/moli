import fs from "node:fs";
import http from "node:http";
import path from "node:path";

const port = Number(process.argv[2] || 48766);
const outputPath = path.resolve(process.argv[3] || ".codex_artifacts/codex-browser-window.json");
const source = process.argv[4] || "Codex built-in browser";

/**
 * 提供一次性 Window Realm 探针，接收 Codex 浏览器结果并写入 JSON。
 *
 * @param {number} port 本地一次性 HTTP 服务端口。
 * @param {string} outputPath 验收快照输出路径。
 * @returns {http.Server} 正在监听的 HTTP 服务。
 * @throws {Error} 端口无效、输出目录无法创建或结果不是 JSON 时抛出。
 * @remarks 该服务只等待被测运行时回传，不启动任何浏览器。
 */
function createServer(port, outputPath) {
  const html = `<!doctype html>
<meta charset="utf-8">
<title>Codex browser Web API probe</title>
<script>
(() => {
  "use strict";
  const post = (path, value) => fetch(path, {
    method: "POST",
    headers: {"content-type": "application/json"},
    body: JSON.stringify(value)
  });
  const serializeError = error => ({
    constructor: error?.constructor?.name || "Error",
    name: String(error?.name || ""),
    message: String(error?.message || error || "")
  });
  const safeProbe = (label, probe) => {
    try { return {ok: true, value: probe()}; }
    catch (error) { return {ok: false, error: {label, ...serializeError(error)}}; }
  };
  const createKeyEncoder = () => {
    const symbolIds = new Map();
    let localSymbolIndex = 0;
    const wellKnownNames = Object.getOwnPropertyNames(Symbol)
      .filter(name => typeof Symbol[name] === "symbol");
    return key => {
      if (typeof key === "string") return {token: \`string:\${key}\`, type: "string", value: key};
      const wellKnown = wellKnownNames.find(name => Symbol[name] === key) || null;
      const globalKey = Symbol.keyFor(key) || null;
      let token = wellKnown ? \`well-known:\${wellKnown}\` : globalKey !== null ? \`global:\${globalKey}\` : null;
      if (!token) {
        if (!symbolIds.has(key)) symbolIds.set(key, \`local:\${localSymbolIndex++}\`);
        token = symbolIds.get(key);
      }
      return {token, type: "symbol", description: key.description === undefined ? null : key.description, globalKey, wellKnown};
    };
  };
  const captureKeyList = (label, producer, encodeKey) => {
    const result = safeProbe(label, producer);
    return result.ok ? {ok: true, keys: result.value.map(encodeKey)} : result;
  };
  const captureDescriptors = (target, encodeKey) => {
    const result = safeProbe("Object.getOwnPropertyDescriptor", () => Reflect.ownKeys(target).map(key => {
      const descriptor = Object.getOwnPropertyDescriptor(target, key);
      const dataDescriptor = Object.prototype.hasOwnProperty.call(descriptor, "value");
      return {
        key: encodeKey(key),
        enumerable: descriptor.enumerable,
        configurable: descriptor.configurable,
        writable: dataDescriptor ? descriptor.writable : null,
        hasGetter: dataDescriptor ? false : typeof descriptor.get === "function",
        hasSetter: dataDescriptor ? false : typeof descriptor.set === "function",
        valueType: dataDescriptor ? typeof descriptor.value : null,
        functionLength: dataDescriptor && typeof descriptor.value === "function" ? descriptor.value.length : null
      };
    }));
    return result.ok ? {ok: true, descriptors: result.value} : result;
  };
  const captureEnumeration = (target, encodeKey) => {
    const forIn = safeProbe("for...in", () => {
      const keys = [];
      for (const key in target) keys.push(encodeKey(key));
      return keys;
    });
    return {
      reflectOwnKeys: captureKeyList("Reflect.ownKeys", () => Reflect.ownKeys(target), encodeKey),
      ownPropertyNames: captureKeyList("Object.getOwnPropertyNames", () => Object.getOwnPropertyNames(target), encodeKey),
      ownPropertySymbols: captureKeyList("Object.getOwnPropertySymbols", () => Object.getOwnPropertySymbols(target), encodeKey),
      objectKeys: captureKeyList("Object.keys", () => Object.keys(target), encodeKey),
      forIn: forIn.ok ? {ok: true, keys: forIn.value} : forIn,
      descriptors: captureDescriptors(target, encodeKey)
    };
  };
  const identifyPrototype = object => {
    const tag = Object.getOwnPropertyDescriptor(object, Symbol.toStringTag);
    if (tag && typeof tag.value === "string") return tag.value;
    const constructor = Object.getOwnPropertyDescriptor(object, "constructor");
    if (constructor && typeof constructor.value === "function" && constructor.value.name) return constructor.value.name;
    return null;
  };
  const captureTarget = (label, target, encodeKey) => {
    const chain = [];
    let prototype = Object.getPrototypeOf(target);
    while (prototype) {
      chain.push(identifyPrototype(prototype));
      prototype = Object.getPrototypeOf(prototype);
    }
    return {label, prototypeChain: chain, enumeration: captureEnumeration(target, encodeKey)};
  };
  const addTarget = (realm, label, target, encodeKey, seen) => {
    if (!target || (typeof target !== "object" && typeof target !== "function") || seen.has(target)) return;
    seen.add(target);
    realm.targets.push(captureTarget(label, target, encodeKey));
  };
  const addNamedTarget = (realm, label, target, encodeKey) => {
    if (!target || (typeof target !== "object" && typeof target !== "function")) return;
    realm.targets.push(captureTarget(label, target, encodeKey));
  };
  const addNativeConstructors = (globalObject, realm, encodeKey, seen) => {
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
    for (const key of Reflect.ownKeys(globalObject)) {
      if (typeof key !== "string" || builtinNames.has(key)) continue;
      const descriptor = Object.getOwnPropertyDescriptor(globalObject, key);
      const constructor = descriptor && descriptor.value;
      if (typeof constructor !== "function" || !constructor.prototype) continue;
      if (!Function.prototype.toString.call(constructor).includes("[native code]")) continue;
      addNamedTarget(realm, \`\${key}.constructor\`, constructor, encodeKey);
      addNamedTarget(realm, \`\${key}.prototype\`, constructor.prototype, encodeKey);
    }
  };
  try {
    const userAgent = navigator.userAgent;
    const majorMatch = userAgent.match(/Chrome\\/(\\d+)/);
    const browserMajor = majorMatch ? Number(majorMatch[1]) : null;
    const encodeKey = createKeyEncoder();
    const realm = {name: "window", contextType: "window", targets: []};
    const seen = new WeakSet();
    addTarget(realm, "globalThis", globalThis, encodeKey, seen);
    for (const objectName of ["document", "navigator", "location", "crypto", "performance", "screen"]) {
      const descriptor = Object.getOwnPropertyDescriptor(globalThis, objectName);
      if (!descriptor || (!("value" in descriptor) && !descriptor.get)) continue;
      const result = safeProbe(\`window.\${objectName}\`, () => globalThis[objectName]);
      if (result.ok) addTarget(realm, objectName, result.value, encodeKey, seen);
    }
    addNativeConstructors(globalThis, realm, encodeKey, seen);
    const snapshot = {
      schemaVersion: "codex-browser-window/1",
      runtime: ${JSON.stringify(source)},
      target: {
        browser: browserMajor ? \`Chrome/\${browserMajor}\` : "unknown",
        browserMajor,
        userAgent,
        extractedAt: new Date().toISOString(),
        source: ${JSON.stringify(source)},
        orderingModel: {
          ownPropertyKeys: "ECMAScript OrdinaryOwnPropertyKeys or host-defined exotic override",
          integerIndexKeys: "ascending numeric index order",
          stringKeys: "insertion order after integer indices",
          symbolKeys: "insertion order after string keys",
          forIn: "enumerable string keys with prototype traversal and duplicate suppression"
        }
      },
      realms: [realm]
    };
    globalThis.__codexWindowSnapshot = snapshot;
    post("/__codex_probe_result", snapshot);
  } catch (error) {
    post("/__codex_probe_error", serializeError(error));
  }
})();
</script>`;
  fs.mkdirSync(path.dirname(outputPath), {recursive: true});
  const server = http.createServer((request, response) => {
    if (request.method === "GET") {
      response.writeHead(200, {"content-type": "text/html; charset=utf-8", "cache-control": "no-store"});
      response.end(html);
      return;
    }
    let body = "";
    request.setEncoding("utf8");
    request.on("data", chunk => { body += chunk; });
    request.on("end", () => {
      try {
        const value = JSON.parse(body);
        if (request.url === "/__codex_probe_error") {
          throw new Error(`Codex browser probe failed: ${value.message || "unknown error"}`);
        }
        fs.writeFileSync(outputPath, `${JSON.stringify(value, null, 2)}\n`, "utf8");
        response.writeHead(200, {"content-type": "text/plain"});
        response.end("ok");
        server.close(() => process.exit(0));
      } catch (error) {
        console.error(error.message || error);
        response.statusCode = 500;
        response.end(String(error.message || error));
        server.close(() => process.exit(1));
      }
    });
  });
  server.on("error", error => {
    console.error(error);
    process.exitCode = 1;
  });
  server.listen(port, "127.0.0.1", () => {
    console.log(`READY http://127.0.0.1:${port}/`);
    console.log(`OUTPUT ${outputPath}`);
  });
  return server;
}

createServer(port, outputPath);
