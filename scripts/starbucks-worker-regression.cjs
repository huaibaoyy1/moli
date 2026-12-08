const fs = require("node:fs/promises");
const path = require("node:path");
const assert = require("node:assert/strict");
const { createHash } = require("node:crypto");
const { createRequire } = require("node:module");
const babel = createRequire("D:/Chrome_forAI/package.json");
const { parse } = babel("@babel/parser"), traverse = babel("@babel/traverse").default, generate = babel("@babel/generator").default, t = babel("@babel/types");
const root = path.resolve(__dirname, "..");

/**
 * 复用原入口的配置字面量；无参数，返回原页面配置，声明/调用不唯一时断言失败。
 * @returns {Promise<object>} 保留原身份、代理、指纹和资源规则。
 * @throws {Error} 读取/解析/配置缺失时抛错；不运行入口或改写站点JS。
 */
async function options() {
  const ast = parse(await fs.readFile(path.join(root, "starbucks/moli-st.js"), "utf8"));
  const context = { path, __dirname: path.join(root, "starbucks") };
  let config;
  for (const node of ast.program.body) if (t.isVariableDeclaration(node)) for (const declaration of node.declarations) if (t.isIdentifier(declaration.id) && (declaration.id.name.startsWith("DEFAULT_") || declaration.id.name === "TRANSPORT_PROFILE")) context[declaration.id.name] = Function(...Object.keys(context), "return (" + generate(declaration.init).code + ")")(...Object.values(context));
  traverse(ast, { CallExpression(p) { if (t.isIdentifier(p.node.callee, { name: "createConfiguredPage" })) { assert.equal(config, undefined); config = Function(...Object.keys(context), "return (" + generate(p.node.arguments[1]).code + ")")(...Object.values(context)); } } });
  assert.ok(config?.resources?.local?.length);
  return config;
}

/**
 * 逐字段定位两端差异；参数为两对象及递归路径，返回差异列表，无外部副作用。
 * @param {unknown} expected Chrome原始值。
 * @param {unknown} actual Moli实际值。
 * @param {string} [prefix=""] 字段路径。
 * @returns {object[]} 数组保留顺序，对象比较真实键值。
 * @throws {Error} 不主动抛错；仅接收日志导出的无环JSON。
 */
function diff(expected, actual, prefix = "") {
  if (expected === actual) return [];
  if (!expected || !actual || typeof expected !== "object" || typeof actual !== "object") return [{ path: prefix, expected, actual }];
  if (Array.isArray(expected) !== Array.isArray(actual)) return [{ path: prefix, expected, actual }];
  return [...new Set([...Object.keys(expected), ...Object.keys(actual)])].flatMap(key => diff(expected[key], actual[key], prefix ? prefix + "." + key : key));
}

/**
 * 运行原样Starbucks并读取Worker实际生产字段；无参数，成功写证据，失败仍保存现场。
 * @returns {Promise<void>} 清理本次Context，不终止SUT或用户服务。
 * @throws {Error} 原seed版本变更/协议/缺失生产数据时失败；不以长度相同判断通过。
 */
async function run() {
  const { Cdp } = await import("./quick-page.mjs");
  const { createConfiguredPage } = require("../starbucks/moli-page.cjs");
  const endpoint = process.argv[2] ?? "http://127.0.0.1:9352", output = process.argv[3] ?? "doc/evidence/STARBUCKS_WORKER_FIELDS_20261019.json";
  const seed = (await fs.readdir(path.join(root, "starbucks"))).find(name => name.startsWith("seed="));
  const sha = createHash("sha256").update(await fs.readFile(path.join(root, "starbucks", seed))).digest("hex");
  assert.equal(sha, "019a8a625568f2a92b0ce8ef7168cf955e3dc50d4800fdfdeeee4d79c486bcd9");
  const version = await (await fetch(endpoint + "/json/version")).json();
  assert.equal(new URL(version.webSocketDebuggerUrl).pathname, "/devtools/browser/moli-browser");
  const cdp = await Cdp.connect(version.webSocketDebuggerUrl, 60000), meta = { at: new Date().toISOString(), role: "Moli SUT, original seed", sourceSha256: sha, version };
  let page;
  try {
    const config = await options();
    if (process.argv[4] !== undefined) { config.workerGlobalCount = JSON.parse(process.argv[4]); assert.ok(config.workerGlobalCount === null || (Number.isInteger(config.workerGlobalCount) && config.workerGlobalCount >= 1 && config.workerGlobalCount <= 100000), "workerGlobalCount参数非法"); }
    meta.workerGlobalCount = config.workerGlobalCount ?? null;
    if (process.argv[5] !== undefined) { assert.ok(["original", "tiny-skia"].includes(process.argv[5])); config.canvasBackend = process.argv[5]; }
    meta.canvasBackend = config.canvasBackend ?? null;
    page = await createConfiguredPage(cdp, config);
    const evaluate = async expression => { const result = await page.send("Runtime.evaluate", { expression, returnByValue: true }); assert.ok(!result.exceptionDetails, JSON.stringify(result.exceptionDetails)); return result.result.value; };
    await page.send("Page.enable");
    await page.send("Page.navigate", { url: "https://www.starbucks.com/gift" });
    for (let i = 0; i < 20; i++) {
      meta.state = await evaluate("({ready:document.readyState,length:globalThis.lopsarr?.length})");
      if (i >= 4 && meta.state.ready === "complete" && meta.state.length > 0) break;
      await new Promise(resolve => setTimeout(resolve, 1000));
    }
    meta.actual = await evaluate("lopsarr.findLast(row=>row.value?.collectedUsingWebWorker===true&&row.value?.data?.parameters)?.value");
    meta.slots = await evaluate("(()=>{const value=lopsarr.findLast(row=>Array.isArray(row.value)&&row.value.length===77&&Array.isArray(row.value[0])).value;return value.map((item,slot)=>({slot,bytes:Array.isArray(item?.[1])?item[1]:null}));})()");
    meta.worker72Bytes = meta.slots[72].bytes;
    for (const slot of meta.slots) { if (slot.bytes) { slot.length = slot.bytes.length; slot.sha256 = createHash("sha256").update(Buffer.from(slot.bytes)).digest("hex"); } delete slot.bytes; }
    const prior = JSON.parse(await fs.readFile(path.join(root, "doc/evidence/STARBUCKS_ASSIGNMENT_TRACE_20261018.json"), "utf8"));
    meta.expected = prior.sides.chrome.worker.value;
    assert.ok(meta.actual, "原日志中未找到Worker生产字段");
    assert.ok(meta.expected, "Chrome字段基线缺失");
    meta.differences = diff(meta.expected, meta.actual);
    const baseline = JSON.parse(await fs.readFile(path.join(root, "doc/evidence/STARBUCKS_LOG_DIFF_20261018.json"), "utf8"));
    meta.matchesChrome30 = meta.slots[30].sha256 === baseline.chrome.last.slots[30].sha256;
    meta.matchesBarProp5 = meta.slots[5].sha256 === baseline.chrome.last.slots[5].sha256;
    meta.sharedNavigator = await evaluate("({hardwareConcurrency:navigator.hardwareConcurrency,deviceMemory:navigator.deviceMemory})");
    meta.workerNavigators = [];
    meta.workerTargetInfos = (await cdp.send("Target.getTargets")).targetInfos.filter(target => target.type === "worker");
    for (const target of meta.workerTargetInfos.filter(target => target.browserContextId === page.browserContextId)) {
      const { sessionId } = await cdp.send("Target.attachToTarget", { targetId: target.targetId, flatten: true });
      const result = await cdp.send("Runtime.evaluate", { expression: "({hardwareConcurrency:navigator.hardwareConcurrency,deviceMemory:navigator.deviceMemory})", returnByValue: true }, sessionId);
      assert.ok(!result.exceptionDetails); meta.workerNavigators.push({ target: target.targetId, value: result.result.value });
    }
    const target72 = JSON.parse(await fs.readFile(path.join(root, "doc/evidence/STARBUCKS_72_TARGET_BYTES_20261019.json"), "utf8"));
    meta.matchesWorker72 = meta.worker72Bytes.length === target72.bytes.length && meta.worker72Bytes.every((value, index) => value === target72.bytes[index]);
    if (meta.workerGlobalCount === 399) assert.equal(meta.matchesWorker72, true, "399启动目标的原样72载荷未匹配Chrome");
    meta.worker72DifferentBytes = target72.bytes.flatMap((value, index) => value !== meta.worker72Bytes[index] ? [{ index, chrome: value, moli: meta.worker72Bytes[index] }] : []);
    meta.profileSurface = await evaluate("(()=>{const keys=lopsarr.find(row=>Array.isArray(row.value)&&row.value[0]==='accentColor'&&row.value[1]==='additiveSymbols')?.value;return {cssNames:keys,cssConcat:keys?.join(''),objectKeys:Object.keys(document.createElement('div').style).join(),nav:[navigator.doNotTrack,navigator.maxTouchPoints],sab:typeof SharedArrayBuffer}})()");
    meta.matchesProfileSurfaceSlots = Object.fromEntries([24,25,76].map(slot => [slot, meta.slots[slot].sha256 === baseline.chrome.last.slots[slot].sha256]));
    meta.anchorChromeApp = await evaluate("(()=>{const vectors=lopsarr.flatMap((row,index)=>Array.isArray(row.value)&&row.value.length===5&&row.value[0]===1495699528&&row.value[1]===2167857330?[{index,value:row.value}]:[]);return {anchor:lopsarr.findLast(row=>typeof row.value==='string'&&row.value.startsWith(' download ping rel relList '))?.value,vector:vectors[0]?.value,vectors}})()");
    meta.matchesAnchorChromeAppSlots = Object.fromEntries([1,40].map(slot => [slot, meta.slots[slot].sha256 === baseline.chrome.last.slots[slot].sha256]));
    meta.changedFromOldMoli = meta.slots.filter((slot, index) => slot.sha256 !== baseline.moli.last.slots[index].sha256).map(slot => slot.slot);
    console.log(JSON.stringify(meta.differences, null, 2));
    assert.equal(meta.slots.length, 77);
    assert.equal(meta.differences.length, 0, "Worker原始生产字段仍有差异");
    assert.equal(meta.matchesChrome30, true, "30最终载荷未匹配Chrome");
    assert.equal(meta.matchesBarProp5, true, "5最终载荷未匹配Chrome");
    assert.equal(meta.workerNavigators.length, 1, "原始Worker所属Context未唯一匹配");
    assert.deepEqual(meta.workerNavigators[0].value, meta.sharedNavigator, "原始Worker共有数字字段未匹配Window配置");
    assert.deepEqual(meta.worker72Bytes.slice(0,143), target72.bytes.slice(0,143), "72的UA/hardwareConcurrency编码前缀未匹配Chrome");
    for (const slot of [24,25,76]) assert.equal(meta.matchesProfileSurfaceSlots[slot], true, `${slot}最终载荷未匹配Chrome`);
    for (const slot of [1,40]) assert.equal(meta.matchesAnchorChromeAppSlots[slot], true, `${slot}最终载荷未匹配Chrome`);
    assert.equal(meta.anchorChromeApp.anchor, prior.sides.chrome.anchorPrototype.text, "1原JS实际完整Anchor输入未匹配Chrome");
    assert.deepEqual(meta.anchorChromeApp.vector, [1495699528,2167857330,2147483648,2147483648,2147483648], "40原JS实际五路输入未匹配Chrome");
    const cssOracle = JSON.parse(await fs.readFile(path.join(root, "doc/evidence/PROFILE_SURFACE_CODEX_20261019.json"), "utf8"));
    assert.deepEqual(meta.profileSurface.cssNames, cssOracle.plain.result.value.css.names, "原JS实际CSS生产列表未匹配Chrome");
    const keyOracle = JSON.parse(await fs.readFile(path.join(root, "doc/evidence/PROFILE_CSS_KEYS_CODEX_20261019.json"), "utf8"));
    assert.equal(meta.profileSurface.objectKeys, keyOracle.value.joined, "原页面Object.keys.join未匹配Chrome");
  } catch (error) { meta.error = error.stack; throw error; }
  finally { try { if (page) await page.close(); } finally { cdp.socket.close(); await fs.writeFile(output, JSON.stringify(meta, null, 2)); } }
}

run().catch(error => { console.error(error.stack); process.exitCode = 1; });
