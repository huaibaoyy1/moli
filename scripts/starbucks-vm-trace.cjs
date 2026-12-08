const fs = require("node:fs/promises");
const { createReadStream } = require("node:fs");
const { createInterface } = require("node:readline");
const path = require("node:path");
const assert = require("node:assert/strict");
const { spawn } = require("node:child_process");
const { createHash } = require("node:crypto");
const { createRequire } = require("node:module");
const babel = createRequire("D:/Chrome_forAI/package.json");
const { parse } = babel("@babel/parser");
const traverse = babel("@babel/traverse").default;
const generate = babel("@babel/generator").default;
const t = babel("@babel/types");
const root = path.resolve(__dirname, "..");
const output = path.join(root, "doc/evidence");
const cssCase = process.argv.includes("--css-case");
const deferredCase = process.argv.includes("--replay-deferred");
const uniqueCase = process.argv.includes("--unique-iframe-case");
const stamp = new Date().toISOString().replace(/[:.]/g, "-");
const caseName = uniqueCase ? "UNIQUE_IFRAME" : deferredCase ? "DEFERRED" : cssCase ? "CSS_CASE" : "DIAGNOSTIC";
const prefix = `STARBUCKS_VM_${caseName}_${stamp}`;
const sourceName = prefix + ".js";
const traceName = prefix + ".jsonl";
const metaName = prefix + "_META.json";
const workerName = prefix + "_WORKER.jsonl";
const seedSha = "019a8a625568f2a92b0ce8ef7168cf955e3dc50d4800fdfdeeee4d79c486bcd9";

/**
 * 为独立VM样本提供有限的调用、属性、帧和槽位记录，不替换标准API。
 * @returns {object} 仅由样本闭包持有的记录器。
 * @throws {Error} 不主动抛错；诊断失败由外层采集器报告。
 * @注意 对象保留引用标识，避免复制大型像素；超过事件预算视为不完整。
 */
function makeAudit() {
    const ids = new WeakMap();
    const funcs = new WeakMap();
    const frameIds = new WeakMap();
    const writes = new WeakMap();
    const states = [];
    const getTag = Function.call.bind(Object.prototype.toString);
    const events = [];
    let next = 0;
    const targets = new WeakMap();
    const audit = { tracked: [], events, frames: [], pending: [], current: 0, truncated: false, deferred: [] };
    const ref = value => { if (value === null || !["object", "function"].includes(typeof value)) return 0; if (!ids.has(value)) ids.set(value, ++next); return ids.get(value); };
    const snap = (value, depth = 0, full = false) => {
        if (value === undefined) return { type: "undefined" };
        if (value === null || !["object", "function"].includes(typeof value)) return typeof value === "string" && value.length > 12000 ? { type: "string", length: value.length, prefix: value.slice(0, 200) } : value;
        let tag;
        try { tag = getTag(value); } catch { tag = "[unreadable]"; }
        const result = { ref: ref(value), tag };
        if (typeof value === "function") { result.name = value.name; result.vm = funcs.get(value); }
        if (Array.isArray(value)) { result.length = value.length; if (depth < 2) result.items = value.slice(0, full ? 2000 : 12).map(item => snap(item, depth + 1, full && value.length === 77)); }
        else if (ArrayBuffer.isView(value)) { result.byteLength = value.byteLength; result.first = Array.from(new Uint8Array(value.buffer, value.byteOffset, Math.min(value.byteLength, 16))); }
        else if (tag === "[object RegExp]") { result.source = value.source; result.flags = value.flags; }
        else if (depth < 2 && tag === "[object Object]" && (full || Object.hasOwn(value, "next") || Object.hasOwn(value, "ctor"))) result.props = Object.fromEntries(Object.entries(Object.getOwnPropertyDescriptors(value)).slice(0, 120).filter(([, desc]) => Object.hasOwn(desc, "value")).map(([key, desc]) => [key, snap(desc.value, depth + 1)]));
        if (full && tag === "[object Object]" && Object.hasOwn(value, "ctor") && Object.hasOwn(value, "priority")) { const proto = Object.getPrototypeOf(value); result.prototype = { ref: ref(proto), props: proto ? Object.fromEntries(Object.entries(Object.getOwnPropertyDescriptors(proto)).filter(([, desc]) => Object.hasOwn(desc, "value")).map(([key, desc]) => [key, snap(desc.value)])) : null }; }
        return result;
    };
    const event = value => { const row = { seq: events.length, tick: typeof globalindex === "number" ? globalindex : -1, frame: audit.current, ...value }; if (events.length < 180000) events.push(row); else audit.truncated = true; return row; };
    /** @returns {object} 真实子Window回放结果；无参数。@throws {Error} 缺少合法子Realm时拒绝；仅在固定原结果后调用，不代表修复。 */
    audit.replay74 = () => { const state = states.find(state => state?.W === 6546); const owner = state?.Q.f[0]?.v; const item = audit.tracked.find(item => item.meta.fn === 124321); if (!owner || !item) throw new Error("缺少真实子Realm或74回调"); return { owner: snap(owner), result: snap(item.fn(owner)) }; };
    audit.query = entries => states.map((state, id) => entries.includes(state.W) ? { meta: audit.frames[id], bindings: audit.bindings(state.Q) } : null).filter(Boolean);
    audit.ref = ref;
    audit.snap = snap;
    audit.event = event;
    audit.bindings = env => env.f.map((cell, index) => cell ? { index, cell: ref(cell), value: snap(cell.v, 0, true), write: writes.get(cell) } : null).filter(Boolean);
    audit.frame = (state, fn, pc, env, receiver) => { const id = audit.frames.length; frameIds.set(state, id); states[id] = state; audit.frames.push({ id, parent: audit.current, fn, pc, env: ref(env), receiver: snap(receiver) }); };
    audit.enter = state => { const before = audit.current; audit.current = frameIds.get(state); return before; };
    audit.params = (state, params) => { const frame = frameIds.get(state); if (state.W === 100342) targets.set(state.Q.f[17].v[2], 74); if (state.W === 126808) targets.set(state.Q.f[33].v[1], 56); const captured = [17330, 115170].includes(state.W) ? state.Q.f.map((cell, index) => cell ? { index, cell: ref(cell), value: snap(cell.v), write: writes.get(cell) } : null).filter(Boolean) : undefined; if (state.W === 123926 && globalindex >= 1220000 && globalindex <= 1245000) event({ kind: "hash40", frame, bindings: audit.bindings(state.Q) }); event({ kind: "enter", frame, meta: audit.frames[frame], params: params.map(index => ({ index, value: snap(state.Q.f[index]?.v, 0, [16510, 72406].includes(state.W)) })), captured }); };
    audit.returnValue = value => { event({ kind: "return", value: snap(value) }); return value; };
    audit.fail = error => { const failure = { name: error?.name, message: error?.message }; const pending = audit.pending.at(-1); if (pending?.event?.frame === audit.current) { pending.event.error = failure; audit.pending.pop(); } event({ kind: "error", ...failure }); };
    audit.closure = (fn, meta, env) => { funcs.set(fn, meta); const outputs = env?.f.filter(cell => cell && targets.has(cell.v)).map(cell => targets.get(cell.v)); if (outputs?.length) audit.tracked.push({fn,meta,env,outputs}); if ([32346, 101694, 12433].includes(meta.fn)) audit.deferred.push({ fn, meta, env }); if (meta.fn === 142227 && env) { if (!audit.registrySaved) { const writer = writes.get(env.f[92]); const state = states[writer?.frame]; if (state?.Q.f[91]) { audit.registryRoot = state.Q; event({ kind: "registry", value: snap(state.Q.f[91].v, 0, true), ctors: state.Q.f[91].v.map(item => snap(item.ctor)) }); audit.registrySaved = true; } } event({ kind: "sink", fn: ref(fn), meta, bindings: audit.bindings(env) }); } return fn; };
    audit.begin = (fn, receiver, args, direct = false) => { const token = { fn, receiver, args, depth: audit.pending.length }; if (direct && audit.frames[audit.current]?.fn !== 110533 && !["getOwnPropertyNames", "getOwnPropertyDescriptor", "getOwnPropertyDescriptors", "keys", "values", "ownKeys", "entries"].includes(fn.name)) return token; token.event = event({ kind: "call", direct, fn: snap(fn), receiver: snap(receiver), args: Array.from(args).map(item => snap(item)) }); audit.pending.push(token); return token; };
    audit.end = token => { if (!token.event) return; token.event.result = snap(token.result, 0, ["getOwnPropertyNames", "keys", "ownKeys"].includes(token.fn.name)); if (token.fn.name === "getOwnPropertyDescriptor" && token.result) token.event.descriptor = { keys: Object.keys(token.result), enumerable: token.result.enumerable, valueType: typeof token.result.value, valueName: typeof token.result.value === "function" ? token.result.value.name : undefined, hasGet: typeof token.result.get === "function" }; audit.pending.length = token.depth; };
    audit.slot = (object, key, value) => { if (Array.isArray(object) && object.length <= 5 && object[0] === 1495699528 && Number.isInteger(key) && key >= 0 && key < 5) event({ kind: "vector5", ref: ref(object), index: key, value }); if (Array.isArray(object) && object.length === 77 && Number.isInteger(key) && key >= 0 && key < 77 && Array.isArray(value) && value.length === 2 && Array.isArray(value[1]) && value[1][0] === 128) { const producers = []; let id = audit.current; if ([0, 1, 3, 5, 17, 20, 24, 25, 30, 40, 43, 55, 56, 57, 59, 61, 72, 74, 76].includes(key)) for (let depth = 0; depth < 4 && states[id]; depth++) { producers.push({ meta: audit.frames[id], bindings: audit.bindings(states[id].Q) }); if (audit.frames[id].parent === id) break; id = audit.frames[id].parent; } event({ kind: "slot", slot: key, pair: ref(value), bytes: Array.from(value[1]), producers }); } };
    audit.write = (env, index, value) => { const cell = env.f[index]; if (cell) writes.set(cell, { frame: audit.current, tick: globalindex, index, env: ref(env), value: value === null || !["object", "function"].includes(typeof value) ? value : { ref: ref(value) } }); if (audit.frames[audit.current]?.fn === 110533 && index === 2) event({ kind: "mask5", value }); };
    audit.adjust = (env, index, value) => { if (audit.uniqueIframe && audit.frames[audit.current]?.fn === 133757 && index === 1 && value === "xi") { const replacement = "xi_" + (audit.uniqueSeq = (audit.uniqueSeq ?? 0) + 1); event({kind:"causal-iframe-id",original:value,replacement}); return replacement; } if (audit.cssReplacement && index === 1 && typeof value === "string" && value.length === 17631 && value.startsWith("lengthcssTextaccent-color")) { const keys = env.f[14]?.v; if (audit.cssKeys && Array.isArray(keys)) { event({ kind: "causal-css-keys", originalLength: keys.length, replacementLength: audit.cssKeys.length }); keys.splice(0, keys.length, ...audit.cssKeys); } event({ kind: "causal-css", originalLength: value.length, replacementLength: audit.cssReplacement.length }); return audit.cssReplacement; } return value; };
    audit.referenceProbe = () => { const fn = () => 1, obj = { ctor: fn }; return { direct: typeof obj.ctor, single: typeof Object.getOwnPropertyDescriptor(obj, "ctor").value, plural: typeof Object.getOwnPropertyDescriptors(obj).ctor.value, equal: Object.getOwnPropertyDescriptors(obj).ctor.value === fn, nav: ["buildID", "cpuClass", "oscpu"].map(key => ({ key, exists: key in navigator, type: typeof navigator[key] })) }; };
    audit.readCell = (env, index) => { if (audit.frames[audit.current]?.fn === 110533) event({ kind: "read5", env: ref(env), index, value: snap(env.f[index]?.v), write: writes.get(env.f[index]) }); };
    return audit;
}

/**
 * 通过AST只改VM私有调度与访问点，生成独立样本并校验结构。
 * @param {string} source 原始seed文本。
 * @param {string|undefined} cssReplacement 受控实验的Chrome拼接串；基线不提供。
 * @param {Array<string>|undefined} cssKeys 受控实验的Chrome成员列表；基线不提供。
 * @returns {object} 独立样本文本和变换计数。
 * @throws {Error} 输入结构不符或生成后解析失败。
 * @注意 不改opcode、字节码或业务分支，原始seed不写入。
 */
function instrument(source, cssReplacement, cssKeys) {
    assert.equal(createHash("sha256").update(source).digest("hex"), seedSha, "JS已更新，须重新定位VM地址；不得沿用旧版本槽位归属");
    const ast = parse(source);
    const outer = ast.program.body[0].expression.callee;
    const counts = { call: 0, direct: 0, frame: 0, closure: 0, params: 0, loop: 0, error: 0, set: 0, write: 0 };
    const stackItem = node => t.isMemberExpression(node) && node.computed && t.isMemberExpression(node.object) && t.isIdentifier(node.object.property, { name: "EC" });
    traverse(ast, {
        VariableDeclarator(p) {
            if (p.node.id.name === "OF") {
                const fn = p.node.init;
                p.traverse({ ReturnStatement(child) { child.node.argument = t.callExpression(t.memberExpression(t.identifier("audit"), t.identifier("returnValue")), [child.node.argument ?? t.identifier("undefined")]); } });
                const code = generate(fn.body).code;
                fn.body = parse(`function f(R){const auditBefore=audit.enter(R);try ${code}finally{audit.current=auditBefore;}}`).program.body[0].body;
                counts.loop++; p.skip();
            }
            if (p.node.id.name === "Oi") { const handler = p.node.init.body.body.find(node => t.isTryStatement(node)).handler; handler.body.body.unshift(t.expressionStatement(t.callExpression(t.memberExpression(t.identifier("audit"), t.identifier("fail")), [handler.param]))); counts.error++; p.skip(); }
        },
        CallExpression(p) {
            if (t.isMemberExpression(p.node.callee) && t.isIdentifier(p.node.callee.object, { name: "lopsarr1" }) && t.isObjectExpression(p.node.arguments[0])) {
                const label = p.node.arguments[0].properties.find(prop => prop.key.value === "index")?.value?.value;
                const arg = p.node.arguments[0].properties.find(prop => prop.key.value === "value1")?.value;
                const state = t.isMemberExpression(arg) && t.isMemberExpression(arg.object) ? arg.object.object.name : null;
                if (label && state) p.getStatementParent().insertBefore(parse(`if(${state}.W===110533||${state}.W===123926&&globalindex>=1242100&&globalindex<=1243450||[126808,100342,1303,103,55439,133757,92384,6546,124321].includes(${state}.W))audit.event({kind:${state}.W===123926?'op40':[126808,100342,1303,103,55439,133757,92384,6546,124321].includes(${state}.W)?'op-empty':'op5',opcode:'${label}',stack:${state}.EC.map(value=>audit.snap(value))});`).program.body[0]);
            }
            if (!t.isIdentifier(p.node.callee)) return;
            const isOm = p.node.callee.name === "Om";
            const binding = p.scope.getBinding(p.node.callee.name);
            const init = binding?.path.isVariableDeclarator() ? binding.path.node.init : null;
            const readRegister = t.isCallExpression(init) && t.isMemberExpression(init.callee) && t.isIdentifier(init.callee.property, { name: "r" });
            if (!isOm && !stackItem(init) && !readRegister && p.node.callee.name !== "Os") return;
            const id = p.scope.generateUidIdentifier("auditCall"); p.scope.push({ id, kind: "var" });
            const args = p.node.arguments.map(node => generate(node).code).join(",");
            const code = isOm ? `${id.name}=audit.begin(${args}),${id.name}.result=Om(${id.name}.fn,${id.name}.receiver,${id.name}.args),audit.end(${id.name}),${id.name}.result` : `${id.name}=audit.begin(${p.node.callee.name},undefined,[${args}],true),${id.name}.result=${p.node.callee.name}(...${id.name}.args),audit.end(${id.name}),${id.name}.result`;
            p.replaceWith(parse(code).program.body[0].expression); if (isOm) counts.call++; else counts.direct++; p.skip();
        },
        FunctionDeclaration(p) {
            if (p.node.id.name === "Oo") { p.node.body.body.push(parse("audit.frame(this,H,t,O,R);").program.body[0]); counts.frame++; p.skip(); }
            if (p.node.id.name === "X") { const ret = p.node.body.body.at(-1); assert.ok(t.isReturnStatement(ret)); ret.argument = parse("audit.closure(h,{fn:J,pc:G,env:audit.ref(D),parent:audit.current,params:H},D)").program.body[0].expression; counts.closure++; p.skip(); }
            if (p.node.id.name === "c") { p.traverse({ ReturnStatement(child) { if (t.isCallExpression(child.node.argument) && t.isIdentifier(child.node.argument.callee, { name: "OF" })) { child.insertBefore(parse("audit.params(R,h);").program.body[0]); counts.params++; } } }); p.skip(); }
        },
        ReturnStatement(p) { if (p.node.argument && generate(p.node.argument).code === "this.f[R].v") p.insertBefore(parse("if(globalindex>=79950&&globalindex<=80230)audit.readCell(this,R);").program.body[0]); },
        AssignmentExpression(p) {
            const left = p.node.left;
            if (generate(left).code === "q.onmessage" && t.isFunctionExpression(p.node.right)) { p.node.right.body.body.unshift(parse("audit.event({kind:'worker-result',job:R.data.a,bytes:Array.isArray(R.data.b?.[1])?Array.from(R.data.b[1]):undefined,data:audit.snap(R.data.b,0,true)});").program.body[0]); }
            if (generate(left).code === "this.f[O].v") { p.getStatementParent().insertBefore(parse("R=audit.adjust(this,O,R);audit.write(this,O,R);").program.body); counts.write++; p.skip(); return; }
            if (p.node.operator !== "=" || !t.isMemberExpression(left) || !left.computed) return;
            const binding = t.isIdentifier(left.object) ? p.scope.getBinding(left.object.name) : null;
            const init = binding?.path.isVariableDeclarator() ? binding.path.node.init : null;
            const fromRegister = t.isCallExpression(init) && t.isMemberExpression(init.callee) && t.isIdentifier(init.callee.property, { name: "r" });
            if (!stackItem(left.object) && !stackItem(init) && !fromRegister) return;
            const ids = ["auditObj", "auditKey", "auditVal"].map(name => p.scope.generateUidIdentifier(name));
            for (const id of ids) p.scope.push({ id, kind: "var" });
            const [obj, key, val] = ids.map(id => id.name);
            const code = `${obj}=${generate(left.object).code},${key}=${generate(left.property).code},${val}=${generate(p.node.right).code},${obj}[${key}]=${val},audit.slot(${obj},${key},${val}),${val}`;
            p.replaceWith(parse(code).program.body[0].expression); counts.set++; p.skip();
        },
    });
    assert.deepEqual([counts.frame, counts.closure, counts.params, counts.loop, counts.error, counts.write], [1, 1, 1, 1, 1, 1]);
    if (counts.call < 1 || counts.set < 6) throw new Error("诊断变换计数异常: " + JSON.stringify(counts));
    outer.body.body.unshift(...parse(`const audit=(${makeAudit.toString()})();`).program.body);
    if (uniqueCase) outer.body.body.splice(1, 0, parse("audit.uniqueIframe=true;").program.body[0]);
    if (cssReplacement) outer.body.body.splice(1, 0, t.expressionStatement(t.assignmentExpression("=", t.memberExpression(t.identifier("audit"), t.identifier("cssReplacement")), t.stringLiteral(cssReplacement))));
    if (cssKeys) outer.body.body.splice(1, 0, t.expressionStatement(t.assignmentExpression("=", t.memberExpression(t.identifier("audit"), t.identifier("cssKeys")), t.valueToNode(cssKeys))));
    traverse(ast, { AssignmentExpression(p) { if (generate(p.node.left).code === "globalThis.lopsarr") { p.insertAfter(parse("globalThis.lopsarr.audit=audit;").program.body[0]); p.skip(); } } });
    const code = generate(ast, { compact: true, comments: false }).code;
    parse(code);
    return { code, counts };
}

/**
 * 从已有入口提取页面配置，保留所有原身份、指纹和资源规则。
 * @returns {Promise<object>} 测试页面选项。
 * @throws {Error} 必要声明或配置调用不唯一时失败。
 * @注意 只求值本地对象字面量，不运行入口或远端样本。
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
 * 用自有Moli服务运行独立诊断样本，导出事件并对照旧77项。
 * @returns {Promise<void>} 采集、自检和自有资源清理结束后完成。
 * @throws {Error} 构造、协议、预算、差异门槛或文件错误。
 * @注意 只启动被测Moli，不启动浏览器oracle；诊断源与原始源分别保存SHA。
 */
async function run() {
    await fs.mkdir(output, { recursive: true });
    const seed = (await fs.readdir(path.join(root, "starbucks"))).find(name => name.startsWith("seed="));
    const original = await fs.readFile(path.join(root, "starbucks", seed), "utf8");
    let replacement;
    let keys;
    if (cssCase) {
        const input = createReadStream(path.join(root, "starbucks/lopssr_export.log"));
        const lines = createInterface({ input, crlfDelay: Infinity });
        try { for await (const line of lines) { try { const value = JSON.parse(line.split(", 数据: ")[1]).value; if (typeof value === "string" && value.length === 10983 && value.startsWith("accentColoradditiveSymbols")) replacement = value; if (Array.isArray(value) && value.length === 750 && value[0] === "accentColor" && value[1] === "additiveSymbols") keys = value; if (replacement && keys) break; } catch { } } } finally { lines.close(); input.destroy(); }
        assert.equal(replacement?.length, 10983);
        assert.equal(keys?.length, 750);
    }
    const built = instrument(original, replacement, keys);
    await fs.writeFile(path.join(output, sourceName), built.code);
    console.log("[instrument]", built.counts, built.code.length);
    if (process.argv.includes("--build")) return;
    const config = await options();
    const entry = config.resources.local.find(value => value.file === seed);
    assert.ok(entry);
    entry.file = path.join(output, sourceName);
    const port = 9247;
    const endpoint = "http://127.0.0.1:" + port;
    try { await fetch(endpoint + "/json/version", { signal: AbortSignal.timeout(300) }); throw new Error("诊断端口已占用"); } catch (error) { if (error.cause?.code !== "ECONNREFUSED") throw error; }
    const server = spawn(path.join(root, "target/quick-dev/moli.exe"), ["serve", "--port", String(port), "--layout", "--http-proxy", "http://127.0.0.1:7897"], { cwd: path.join(root, "target/quick-dev"), windowsHide: true });
    let tail = "";
    server.stdout.on("data", chunk => { tail = (tail + chunk).slice(-8000); });
    server.stderr.on("data", chunk => { tail = (tail + chunk).slice(-8000); });
    let cdp;
    let page;
    const meta = { files: { source: sourceName, trace: traceName, meta: metaName, worker: workerName }, at: new Date().toISOString(), method: "instrumented source", sourceSha256: createHash("sha256").update(original).digest("hex"), diagnosticSha256: createHash("sha256").update(built.code).digest("hex"), counts: built.counts, complete: false };
    try {
        for (let i = 0; i < 60; i++) { try { meta.version = await (await fetch(endpoint + "/json/version", { signal: AbortSignal.timeout(500) })).json(); break; } catch { if (server.exitCode !== null) throw new Error(tail); await new Promise(resolve => setTimeout(resolve, 200)); } }
        assert.ok(meta.version);
        const { Cdp } = await import("./quick-page.mjs");
        cdp = await Cdp.connect(meta.version.webSocketDebuggerUrl, 120000);
        page = await require("../starbucks/moli-page.cjs").createConfiguredPage(cdp, config);
        const evaluate = async expression => { const response = await page.send("Runtime.evaluate", { expression, returnByValue: true }); if (response.exceptionDetails) throw new Error(JSON.stringify(response.exceptionDetails)); return response.result.value; };
        await page.send("Page.enable");
        await page.send("Runtime.enable");
        await page.send("Page.navigate", { url: "https://www.starbucks.com/gift" });
        let complete = 0;
        for (let i = 0; i < 45; i++) {
            meta.state = await evaluate("({ready:document.readyState,length:globalThis.lopsarr?.length,events:globalThis.lopsarr?.audit?.events.length,truncated:globalThis.lopsarr?.audit?.truncated})");
            console.log("[diagnostic]", meta.state);
            if (i > 8 && meta.state.ready === "complete" && !meta.state.events) throw new Error("独立诊断脚本未执行");
            complete = meta.state.ready === "complete" && meta.state.events > 0 ? complete + 1 : 0;
            if (complete >= 6) break;
            await new Promise(resolve => setTimeout(resolve, 1000));
        }
        assert.ok(complete >= 6, "诊断样本未完成导航");
        assert.equal(meta.state.truncated, false, "诊断事件超出预算");
        meta.collect = await evaluate("(()=>{for(let i=lopsarr.length-1;i>=0;i--){const value=lopsarr[i]?.value;if(Array.isArray(value)&&value.length===77&&Array.isArray(value[0]))return value.map((item,slot)=>({slot,type:typeof item,array:Array.isArray(item),bytes:Array.isArray(item?.[1])?Array.from(item[1]):null}));}throw Error('missing collect')})()");
        const baseline = JSON.parse(await fs.readFile(path.join(output, "STARBUCKS_MOLI_20261018_META.json"), "utf8")).collect.slots;
        meta.changed = [];
        for (const item of meta.collect) {
            if (item.bytes) { item.length = item.bytes.length; item.sha256 = createHash("sha256").update(Buffer.from(item.bytes)).digest("hex"); delete item.bytes; }
            const old = baseline[item.slot];
            if (old.type !== item.type || old.array !== item.array || old.sha256 !== item.sha256) meta.changed.push(item.slot);
        }
        const file = await fs.open(path.join(output, traceName), "w");
        try { for (let start = 0; start < meta.state.events; start += 1500) { const batch = await evaluate(`lopsarr.audit.events.slice(${start},${Math.min(start + 1500, meta.state.events)})`); await file.write(batch.map(value => JSON.stringify(value)).join("\n") + "\n"); } } finally { await file.close(); }
        meta.frames = await evaluate("lopsarr.audit.frames");
        meta.registry = await evaluate("lopsarr.audit.registryRoot?lopsarr.audit.snap(lopsarr.audit.registryRoot.f[91].v,0,true):null");
        meta.referenceProbe = await evaluate("lopsarr.audit.referenceProbe()");
        meta.workers = [];
        const targetsInfo = await cdp.send("Target.getTargets");
        const workerFile = await fs.open(path.join(output, workerName), "w");
        try {
            for (const info of targetsInfo.targetInfos.filter(target => target.type === "worker")) {
                const { sessionId } = await cdp.send("Target.attachToTarget", { targetId: info.targetId, flatten: true });
                const workerEvaluate = async expression => { const response = await cdp.send("Runtime.evaluate", { expression, returnByValue: true }, sessionId); if (response.exceptionDetails) throw new Error(JSON.stringify(response.exceptionDetails)); return response.result.value; };
                const state = await workerEvaluate("({events:globalThis.lopsarr?.audit?.events.length,frames:globalThis.lopsarr?.audit?.frames})");
                meta.workers.push({ targetId: info.targetId, url: info.url, ...state });
                for (let start = 0; start < (state.events ?? 0); start += 1000) { const rows = await workerEvaluate(`lopsarr.audit.events.slice(${start},${Math.min(start + 1000, state.events)})`); await workerFile.write(rows.map(row => JSON.stringify({ target: info.targetId, ...row })).join("\n") + "\n"); }
            }
        } finally { await workerFile.close(); }
        const targets = [0, 1, 3, 5, 17, 20, 24, 25, 30, 40, 43, 55, 56, 57, 59, 61, 72, 74, 76];
        meta.targetChanged = meta.changed.filter(slot => targets.includes(slot) && slot !== 55);
        const chromeSlots = JSON.parse(await fs.readFile(path.join(output, "STARBUCKS_LOG_DIFF_20261018.json"), "utf8")).chrome.last.slots;
        meta.matchesChrome = meta.collect.filter(item => item.sha256 && item.sha256 === chromeSlots[item.slot].sha256).map(item => item.slot);
        meta.causalCase = uniqueCase ? "only VM iframe callback name made unique; not runtime repair" : cssCase ? "only VM CSS input replaced; not runtime repair" : null;
        meta.selfSource65 = await evaluate("(()=>{const a=lopsarr.audit;const slot=a.events.findLast(e=>e.kind==='slot'&&e.slot===65);if(!slot)return null;let f=a.frames[slot.frame];for(let i=0;i<2;i++)f=a.frames[f.parent];return {frame:f.id,calls:a.events.filter(e=>e.frame===f.id&&e.kind==='call'&&['indexOf','lastIndexOf','substring','match'].includes(e.fn.name)).map(e=>({seq:e.seq,name:e.fn.name,receiver:e.receiver,args:e.args,result:e.result}))};})()");
        meta.complete = true;
        meta.usable = meta.changed.every(slot => slot === 55);
        meta.targetUsable = meta.targetChanged.length === 0 && meta.changed.every(slot => [55, 65].includes(slot)) && (!meta.changed.includes(65) || meta.selfSource65?.calls.some(call => call.receiver?.prefix?.startsWith("function t(") && call.receiver.prefix.includes("const audit=")));
        console.log("[parity] changed", meta.changed, "fullParity", meta.usable, "targetParity", meta.targetUsable);
        if (!cssCase && !uniqueCase) assert.ok(meta.targetUsable, "目标槽或未解释的稳定槽发生变化，拒收诊断");
        if (deferredCase) {
            meta.deferred = await evaluate("lopsarr.audit.deferred.map(item=>({meta:item.meta,bindings:lopsarr.audit.bindings(item.env)}))");
            meta.frameBindings = await evaluate("lopsarr.audit.query([1303,100342,126808,110385,123921,110533,133757,92384,6546])");
            meta.tracked = await evaluate("lopsarr.audit.tracked.map(item=>({meta:item.meta,outputs:item.outputs,bindings:lopsarr.audit.bindings(item.env)}))");
            const start = meta.state.events;
            meta.replay = await evaluate("lopsarr.audit.replay74()");
            await new Promise(resolve => setTimeout(resolve, 300));
            meta.replayEvents = await evaluate(`lopsarr.audit.events.slice(${start})`);
        }
    } catch (error) { meta.error = String(error); process.exitCode = 1; }
    finally {
        try { if (page && cdp.socket.readyState === WebSocket.OPEN) await page.close(); } catch (error) { meta.cleanupError = String(error); }
        cdp?.socket.close();
        server.kill();
        meta.serverTail = tail;
        await fs.writeFile(path.join(output, metaName), JSON.stringify(meta, null, 2));
        console.log("[evidence]", path.join(output, metaName));
    }
}

if (require.main === module) run().catch(error => { console.error(error); process.exitCode = 1; });
module.exports = { instrument, makeAudit };
