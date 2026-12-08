const fs = require("node:fs/promises"), path = require("node:path"), assert = require("node:assert/strict"), { createHash } = require("node:crypto"), { createRequire } = require("node:module");
const babel = createRequire("D:/Chrome_forAI/package.json"), { parse } = babel("@babel/parser"), traverse = babel("@babel/traverse").default, generate = babel("@babel/generator").default, t = babel("@babel/types");
const root = path.resolve(__dirname, ".."), evidence = path.join(root, "doc/evidence");

/**
 * 扩展既有私有VM记录点，捕获5的真实字段与直接位写入；参数为原seed。
 * @param {string} source 原始JS，版本由既有记录器核SHA。
 * @param {string} [causal="baseline"] 私有VM单变量实验名，不能作为产品修复。
 * @returns {object} 独立诊断文本和定向变换计数。
 * @throws {Error} 结构或自检不唯一时失败；不改原seed、opcode行为或标准API。
 */
function build(source, causal = "baseline") {
  const built = require("./starbucks-vm-trace.cjs").instrument(source), ast = parse(built.code), counts = { field: 0, mask: 0 };
  traverse(ast, { CallExpression(p) {
    if (!t.isMemberExpression(p.node.callee) || !t.isIdentifier(p.node.callee.object, { name: "lopsarr1" })) return;
    const label = p.node.arguments[0]?.properties?.find(x => x.key.value === "index")?.value.value, fn = p.getFunctionParent();
    if (causal === "worker72-full" && label) {
      const state = p.node.arguments[0].properties.find(x => x.key.value === "value1").value.object.object.name;
      p.getStatementParent().insertBefore(parse(`if(audit.frames[audit.current]?.fn===68859)audit.event({kind:'op72',opcode:'${label}',stack:${state}.EC.map(x=>audit.snap(x))});`).program.body[0]);
    }
    if (label === "VMP134") {
      const keys = causal === "bars" ? ["toolbar", "locationbar"] : ["toolbar", "locationbar"].includes(causal) ? [causal] : [];
      if (keys.length) fn.node.body.body.push(parse(`if(audit.frames[audit.current]?.fn===110533&&${JSON.stringify(keys)}.includes(F)){audit.event({kind:'causal-bar',key:F,original:audit.snap(O.EC[O.EC.length-1]),visible:true});O.EC[O.EC.length-1]={visible:true};}`).program.body[0]);
      if (causal === "worker72") fn.node.body.body.push(parse("if(audit.frames[audit.current]?.fn===68859&&F==='hardwareConcurrency'){audit.event({kind:'causal-hardware72',original:audit.snap(O.EC[O.EC.length-1]),replacement:20});O.EC[O.EC.length-1]=20;}").program.body[0]);
      fn.node.body.body.push(...parse("if(audit.frames[audit.current]?.fn===110533)audit.event({kind:'field5',key:F,receiver:audit.snap(x),value:audit.snap(O.EC[O.EC.length-1]),pc:O.R,cell:audit.ref(O.Q.f[2])});if(audit.frames[audit.current]?.fn===68859)audit.event({kind:'field72',key:F,receiver:audit.snap(x),value:audit.snap(O.EC[O.EC.length-1])});").program.body); counts.field++;
    }
    if (label === "VMP49") { fn.node.body.body.push(parse("if(audit.frames[audit.current]?.fn===110533)audit.event({kind:'mask5-direct',input:audit.snap(q),literal:h,result:s,index:w,pc:R.R,cell:audit.ref(R.Q.f[w]),env:audit.ref(R.Q)});").program.body[0]); counts.mask++; }
  } });
  if (["count72", "worker72", "worker72-full"].includes(causal)) {
    let hits = 0;
    traverse(ast, { AssignmentExpression(p) { if (generate(p.node.left).code === "audit.returnValue") { p.node.right.body.body.unshift(parse("if(audit.frames[audit.current]?.fn===6165&&audit.frames[audit.frames[audit.current].parent]?.fn===68859){event({kind:'causal-count72',original:value,replacement:403});value=403;}").program.body[0]); hits++; } } });
    assert.equal(hits, 1);
  }
  if (causal === "worker72-full") {
    let hits = 0;
    traverse(ast, { AssignmentExpression(p) { if (generate(p.node.left).code === "audit.params") { p.node.right.body.body.unshift(parse("if(state.W===36623&&audit.frames[audit.frames[frameIds.get(state)].parent]?.fn===68859&&state.Q.f[2]?.v.length===142){event({kind:'causal-hardware72',original:state.Q.f[0].v,replacement:20});state.Q.Ey(0,20);}").program.body[0]); hits++; } } });
    assert.equal(hits, 1);
  }
  assert.deepEqual(counts, { field: 1, mask: 1 });
  const code = generate(ast, { compact: true, comments: false }).code; parse(code); return { code, counts };
}

/**
 * 读取原入口的配置字面量，返回原配置；无参数，不运行入口或改变profile。
 * @returns {Promise<object>} 保留身份与资源策略。
 * @throws {Error} 配置声明不唯一、读取或解析失败；仅用于同seed诊断。
 */
async function options() {
  const ast = parse(await fs.readFile(path.join(root, "starbucks/moli-st.js"), "utf8")), context = { path, __dirname: path.join(root, "starbucks") }; let config;
  for (const node of ast.program.body) if (t.isVariableDeclaration(node)) for (const d of node.declarations) if (t.isIdentifier(d.id) && (d.id.name.startsWith("DEFAULT_") || d.id.name === "TRANSPORT_PROFILE")) context[d.id.name] = Function(...Object.keys(context), "return (" + generate(d.init).code + ")")(...Object.values(context));
  traverse(ast, { CallExpression(p) { if (t.isIdentifier(p.node.callee, { name: "createConfiguredPage" })) { assert.equal(config, undefined); config = Function(...Object.keys(context), "return (" + generate(p.node.arguments[1]).code + ")")(...Object.values(context)); } } });
  assert.ok(config?.resources?.local?.length); return config;
}

/**
 * 运行最小定向诊断并保留观察效应门槛；endpoint必须为自有Moli端点。
 * @param {string} endpoint Moli SUT地址。
 * @param {string} [causal="baseline"] 已冻结版本的因果实验模式。
 * @returns {Promise<void>} finally清理自有Context，保存失败现场。
 * @throws {Error} 结构、协议、事件预算或目标载荷被诊断改变时失败，不将诊断恢复当作产品修复。
 */
async function run(endpoint, causal = "baseline") {
  assert.ok(["baseline", "toolbar", "locationbar", "bars", "count72", "worker72", "worker72-full", "inputs72"].includes(causal));
  const seed = (await fs.readdir(path.join(root, "starbucks"))).find(n => n.startsWith("seed=")), source = await fs.readFile(path.join(root, "starbucks", seed), "utf8"), built = build(source, causal), suffix = (causal === "baseline" ? "" : "_" + causal.toUpperCase()) + "_POST_REPAIR";
  const file = path.join(evidence, `STARBUCKS_72_5_VM${suffix}_20261019.js`), meta = { at: new Date().toISOString(), role: "Moli SUT, instrumented private VM", causal, sourceSha256: createHash("sha256").update(source).digest("hex"), diagnosticSha256: createHash("sha256").update(built.code).digest("hex"), counts: built.counts };
  await fs.writeFile(file, built.code); const config = await options(); config.resources.local.find(r => r.file === seed).file = file;
  const { Cdp } = await import("./quick-page.mjs"); meta.version = await (await fetch(endpoint + "/json/version")).json(); assert.equal(new URL(meta.version.webSocketDebuggerUrl).pathname, "/devtools/browser/moli-browser");
  const cdp = await Cdp.connect(meta.version.webSocketDebuggerUrl, 60000); let page;
  try {
    page = await require("../starbucks/moli-page.cjs").createConfiguredPage(cdp, config);
    const evaluate = async expression => { const r = await page.send("Runtime.evaluate", { expression, returnByValue: true }); assert.ok(!r.exceptionDetails, JSON.stringify(r.exceptionDetails)); return r.result.value; };
    await page.send("Page.enable"); await page.send("Page.navigate", { url: "https://www.starbucks.com/gift" });
    for (let i = 0; i < 20; i++) { meta.state = await evaluate("({ready:document.readyState,events:lopsarr?.audit?.events.length,truncated:lopsarr?.audit?.truncated})"); if (i >= 5 && meta.state.ready === "complete" && meta.state.events) break; await new Promise(r => setTimeout(r, 1000)); }
    assert.equal(meta.state.ready, "complete"); assert.equal(meta.state.truncated, false);
    meta.slots = await evaluate("lopsarr.findLast(r=>Array.isArray(r.value)&&r.value.length===77&&Array.isArray(r.value[0])).value.map((item,slot)=>({slot,bytes:Array.isArray(item?.[1])?item[1]:null}))");
    for (const s of meta.slots) { if (s.bytes) { s.length = s.bytes.length; s.sha256 = createHash("sha256").update(Buffer.from(s.bytes)).digest("hex"); } delete s.bytes; }
    meta.baseline = "STARBUCKS_BAR_NAV_A_20261019.json";
    const baseline = JSON.parse(await fs.readFile(path.join(evidence, meta.baseline), "utf8"));
    meta.changed = meta.slots.filter((s, i) => s.sha256 !== baseline.slots[i].sha256 || s.length !== baseline.slots[i].length).map(s => s.slot);
    meta.selfSource65 = await evaluate("(()=>{const a=lopsarr.audit,s=a.events.findLast(e=>e.kind==='slot'&&e.slot===65);if(!s)return null;let f=a.frames[s.frame];for(let i=0;i<2;i++)f=a.frames[f.parent];return a.events.filter(e=>e.frame===f.id&&e.kind==='call'&&['indexOf','lastIndexOf','substring','match'].includes(e.fn.name));})()");
    meta.targetUsable = meta.changed.every(s => [55,65,...(["count72", "worker72", "worker72-full"].includes(causal) ? [72] : ["baseline", "inputs72"].includes(causal) ? [] : [5])].includes(s)) && (!meta.changed.includes(65) || meta.selfSource65.some(e => e.receiver?.prefix?.startsWith("function t(") && e.receiver.prefix.includes("const audit=")));
    meta.frames = await evaluate("lopsarr.audit.frames");
    const out = await fs.open(path.join(evidence, `STARBUCKS_72_5_VM${suffix}_EVENTS_20261019.jsonl`), "w");
    try { for (let i = 0; i < meta.state.events; i += 1500) { let batch = await evaluate(`lopsarr.audit.events.slice(${i},${i + 1500})`); if (causal !== "baseline") batch = batch.filter(e => ["field5", "mask5-direct", "causal-bar"].includes(e.kind) || e.kind === "slot" && [5,72].includes(e.slot)); if (batch.length) await out.write(batch.map(e => JSON.stringify(e)).join("\n") + "\n"); } } finally { await out.close(); }
    meta.fields = await evaluate("lopsarr.audit.events.filter(e=>['field5','mask5-direct'].includes(e.kind))");
    meta.workers = [];
    const workerFile = await fs.open(path.join(evidence, `STARBUCKS_72_5_WORKER${suffix}_EVENTS_20261019.jsonl`), "w");
    try { for (const target of (await cdp.send("Target.getTargets")).targetInfos.filter(x => x.type === "worker")) {
      const { sessionId } = await cdp.send("Target.attachToTarget", { targetId: target.targetId, flatten: true });
      const read = async expression => { const r = await cdp.send("Runtime.evaluate", { expression, returnByValue: true }, sessionId); assert.ok(!r.exceptionDetails); return r.result.value; };
      const state = await read("({count:globalThis.lopsarr?.audit?.events.length,frames:globalThis.lopsarr?.audit?.frames})"); meta.workers.push({ target: target.targetId, ...state });
      for (let i = 0; i < (state.count ?? 0); i += 1000) { const rows = await read(`lopsarr.audit.events.slice(${i},${i + 1000})`); await workerFile.write(rows.map(e => JSON.stringify({ target: target.targetId, ...e })).join("\n") + "\n"); }
    } } finally { await workerFile.close(); }
    const chrome = JSON.parse(await fs.readFile(path.join(evidence, "STARBUCKS_LOG_DIFF_20261018.json"), "utf8"));
    meta.matchesChrome = Object.fromEntries([5,72].map(s => [s, meta.slots[s].sha256 === chrome.chrome.last.slots[s].sha256]));
    assert.equal(meta.targetUsable, true, "目标或未解释稳定槽被诊断改变，拒收");
    console.log(JSON.stringify({ changed: meta.changed, targetUsable: meta.targetUsable, fields: meta.fields, workers: meta.workers.map(x => ({ target: x.target, count: x.count })) }));
  } catch (error) { meta.error = error.stack; throw error; }
  finally { if (page) await page.close().catch(() => {}); cdp.socket.close(); await fs.writeFile(path.join(evidence, `STARBUCKS_72_5_VM${suffix}_META_20261019.json`), JSON.stringify(meta, null, 2)); }
}

/**
 * 将完整Worker差集逐项绑定原生注册表与安装门槛；无参数，返回分类，按源码/冻结同探针清单验证覆盖。
 * @returns {Promise<object>} 162缺失、3额外和20移位的具体来源。
 * @throws {Error} 名称覆盖、来源或门槛不符合冻结版本时失败；不把Bulk注册等同于功能实现完整。
 */
async function nativeSources() {
  const read = async name => fs.readFile(path.join(root, name), "utf8"), specs = new Map();
  for (const file of ["registry", "stub_specs", "bulk_specs"]) {
    const name = `moli-renderer-v8/src/context_bootstrap/specs/${file}.rs`, source = await read(name);
    for (const regex of [/ConstructorSpec\s*\{\s*interface:\s*web_api_interfaces::(\w+)::DESCRIPTOR,\s*kind:\s*ConstructorKind::(\w+)/g, /ConstructorSpecData\s*\{\s*name:\s*"([^"]+)"/g]) {
      let line = 1, offset = 0;
      for (const m of source.matchAll(regex)) { line += (source.slice(offset, m.index).match(/\n/g) ?? []).length; offset = m.index; if (!specs.has(m[1])) specs.set(m[1], { file: name, line, kind: m[2] ?? "Shell" }); }
    }
  }
  const policyFile = "moli-renderer-v8/src/context_bootstrap/exposed_interfaces/metadata.rs", policy = await read(policyFile), allowed = new Set();
  for (const name of ["WORKER_SHARED_INTERFACE_NAMES", "STORAGE_INTERFACE_NAMES", "INDEXED_DB_INTERFACE_NAMES"]) {
    const text = policy.match(new RegExp("const " + name + "[^=]*= &\\[([\\s\\S]*?)\\];"))?.[1]; assert.ok(text, name);
    for (const m of text.matchAll(/"([^"]+)"/g)) allowed.add(m[1]);
  }
  const missing = JSON.parse(await read("doc/evidence/WORKER_MEMBER_DIFF_PROFILE_SURFACE_FINAL_20261019.json")).missing;
  const interfaces = await read("moli-renderer-v8/src/web_api_interfaces.rs");
  for (const name of missing.filter(n => specs.has(n))) assert.ok(new RegExp("\\b" + name + "(?:\\s*:|\\s*;)").test(interfaces), name + " native descriptor missing");
  const namespaceFile = "moli-renderer-v8/src/context_bootstrap/global_surface/global_surface_data_00.rs", namespace = await read(namespaceFile);
  const namespaceNames = ["GPUBufferUsage", "GPUColorWrite", "GPUMapMode", "GPUShaderStage", "GPUTextureUsage"], absent = ["RTCRtpScriptTransformer", "RTCTransformEvent"], lower = {
    fonts: { source: "context_bootstrap/css_fontface_runtime/storage.rs", reason: "WorkerGlobalScope没有fonts访问器/工厂接线；FontFace/FontFaceSet也被Worker元数据排除" },
    scheduler: { source: "context_bootstrap/global_surface/global_surface_data_00.rs", reason: "仅Window通用getter占位，Worker无global/原型接线；Scheduler构造接口也被排除" },
    reportError: { source: "context_bootstrap/window_events/error.rs", reason: "现有错误上报回调绑定Window流程，Worker bootstrap没有对应方法安装" },
    onlanguagechange: { source: "worker/global_scope/event_handlers.rs", reason: "Worker公共handler声明未列出该成员" },
    onrtctransform: { source: "worker/global_scope/event_handlers.rs", reason: "Dedicated handler声明未列出，RTCTransformEvent/RTCRtpScriptTransformer也未注册" },
    webkitRequestFileSystem: { source: "context_bootstrap/global_surface/global_surface_data_01.rs", reason: "仅Window通用方法占位，Worker未安装" },
    webkitResolveLocalFileSystemURL: { source: "context_bootstrap/global_surface/global_surface_data_01.rs", reason: "仅Window通用方法占位，Worker未安装" },
    webkitRequestFileSystemSync: { source: "worker/global_scope/bootstrap.rs", reason: "Worker专有旧文件系统同步入口未声明/安装" },
    webkitResolveLocalFileSystemSyncURL: { source: "worker/global_scope/bootstrap.rs", reason: "Worker专有旧文件系统同步入口未声明/安装" },
  };
  const rows = missing.map(name => {
    if (specs.has(name)) { assert.ok(!allowed.has(name), name + " Worker gating changed"); return { name, category: "registered_but_worker_excluded", registration: specs.get(name), templateGate: { file: policyFile, symbol: "TemplateBuildProfile::supports_name", allowed: false }, exposureGate: { file: policyFile, symbol: "exposure_for_name", exposure: "WINDOW_ONLY" }, installer: "context_bootstrap/exposed_interfaces/install.rs::install_worker_exposed_interfaces", functionalCompleteness: "not_asserted" }; }
    if (namespaceNames.includes(name)) { assert.ok(namespace.includes(`name: "${name}"`)); return { name, category: "window_namespace_placeholder_no_worker_binding", registration: { file: namespaceFile }, reason: "Window GlobalKind::Data实际返回null，并无真实namespace常量对象；Worker不调用Window global_surface安装器" }; }
    if (absent.includes(name)) return { name, category: "no_registered_interface", reason: "constructor_specs各来源无该接口，web_api_interfaces与renderer源码检索也无声明/实现" };
    assert.ok(lower[name], name); return { name, category: "worker_member_not_installed", ...lower[name], source: "moli-renderer-v8/src/" + lower[name].source };
  });
  const counts = Object.fromEntries([...new Set(rows.map(r => r.category))].map(k => [k, rows.filter(r => r.category === k).length]));
  assert.deepEqual(counts, { registered_but_worker_excluded: 146, window_namespace_placeholder_no_worker_binding: 5, no_registered_interface: 2, worker_member_not_installed: 9 });
  const oracle = JSON.parse(await read("doc/evidence/STARBUCKS_72_5_CODEX_20261019.json")).value.worker.layers, sut = JSON.parse(await read("doc/evidence/WORKER_PROFILE_SURFACE_FINAL_20261019.json")).results[0].value.layers;
  const moved = sut[0].filter(x => !oracle[0].includes(x) && oracle[2].includes(x)); assert.equal(moved.length, 20);
  return { at: new Date().toISOString(), status: "source classification; no API functionality parity claimed", counts, missing: rows, moved: moved.map(name => ({ name, actualLayer: 0, expectedLayer: 2, countImpact: 0, installer: "moli-renderer-v8/src/worker/global_scope/bootstrap.rs::install_worker_global_scope" })), extra: [
    { name: "StorageEstimate", source: policyFile, reason: "STORAGE_INTERFACE_NAMES把字典结果声明成可公开构造接口，进入Worker ALL_REALMS；原生estimate工厂也需回归真实字典类型" },
    { name: "onoffline", source: "moli-renderer-v8/src/worker/global_scope/event_handlers.rs", reason: "WorkerGlobalCommonEventHandlersDeclaration显式安装错误成员" },
    { name: "ononline", source: "moli-renderer-v8/src/worker/global_scope/event_handlers.rs", reason: "WorkerGlobalCommonEventHandlersDeclaration显式安装错误成员" },
  ], rawTotals: { chromePristine: oracle.reduce((n,x) => n + x.length, 0), moliPristine: sut.reduce((n,x) => n + x.length, 0), seedGlobals: ["lopsarr1","lopsarr","globalindex","__wx"], chromeSeed: 403, moliSeed: 244 }, scope: "146声明中121由BULK表注册为Shell；更改Worker白名单不等于这些接口的功能已实现。GPU namespace占位和两个RTC缺声明须真实原生补齐；20项搬层不改变72累加总数。" };
}

if (require.main === module) (process.argv[2] === "--native-sources" ? nativeSources().then(async result => { await fs.writeFile(path.join(evidence, "STARBUCKS_72_NATIVE_SOURCES_20261019.json"), JSON.stringify(result, null, 2)); console.log(result.counts); }) : run(process.argv[2] ?? "http://127.0.0.1:9352", process.argv[3])).catch(e => { console.error(e.stack); process.exitCode = 1; });
module.exports = { build };
