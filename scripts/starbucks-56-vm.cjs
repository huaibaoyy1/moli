const fs = require('node:fs/promises'), path = require('node:path'), assert = require('node:assert/strict'), { createHash } = require('node:crypto'), { createRequire } = require('node:module');
const babel = createRequire('D:/Chrome_forAI/package.json'), { parse } = babel('@babel/parser'), traverse = babel('@babel/traverse').default, generate = babel('@babel/generator').default, t = babel('@babel/types');
const root = path.resolve(__dirname, '..'), evidence = path.join(root, 'doc/evidence');

/** 扩展现有私有VM记录器，仅调整RTC记录范围；source为冻结seed，返回诊断文本/变换计数；版本/结构不符抛错，不改原始字节码、标准API或产品文件。 */
function build(source) {
    let code = require('./starbucks-72-5-provenance.cjs').build(source).code;
    const replace = (from, to) => { assert.equal(code.split(from).length - 1, 1, from); code = code.replace(from, to); };
    replace('audit.closure=(fn,meta,env)=>{', 'audit.rtcFns=new Set([103,55439,30868,62549,73646,140921,15653]);audit.rtcTracked=[];audit.closure=(fn,meta,env)=>{if(audit.rtcFns.has(audit.frames[audit.current]?.fn)){audit.rtcFns.add(meta.fn);audit.rtcTracked.push({fn,meta,env});}');
    replace('audit.frames[audit.current]?.fn!==110533', '![110533,...audit.rtcFns].includes(audit.frames[audit.current]?.fn)');
    replace('audit.params=(state,params)=>{', 'audit.params=(state,params)=>{if(audit.rtcFns.has(state.W))event({kind:"rtc-params",frame:frameIds.get(state),fn:state.W,params:params.map(index=>({index,value:snap(state.Q.f[index]?.v)})),bindings:audit.bindings(state.Q)});');
    let ops = 0;
    code = code.replace(/\[126808,100342,1303,103,55439,133757,92384,6546,124321\]\.includes\((\w+)\.W\)/g, (all, state) => { ops++; return `(${all}||audit.rtcFns.has(${state}.W))`; });
    assert.ok(ops > 100); parse(code);
    return { code, ops };
}

/** 读取现有测试入口的配置字面量；无参数，返回原配置；声明不唯一或解析失败抛错，不运行入口，也不更改原profile。 */
async function options() {
    const ast = parse(await fs.readFile(path.join(root, 'starbucks/moli-st.js'), 'utf8')), context = { path, __dirname: path.join(root, 'starbucks') };
    let config;
    for (const node of ast.program.body) if (t.isVariableDeclaration(node)) for (const declaration of node.declarations) if (t.isIdentifier(declaration.id) && (declaration.id.name.startsWith('DEFAULT_') || declaration.id.name === 'TRANSPORT_PROFILE')) context[declaration.id.name] = Function(...Object.keys(context), 'return (' + generate(declaration.init).code + ')')(...Object.values(context));
    traverse(ast, { CallExpression(p) { if (t.isIdentifier(p.node.callee, { name: 'createConfiguredPage' })) { assert.equal(config, undefined); config = Function(...Object.keys(context), 'return (' + generate(p.node.arguments[1]).code + ')')(...Object.values(context)); } } });
    assert.ok(config?.resources?.local?.length); return config;
}

/** 执行有限RTC私有轨迹；endpoint为自有Moli服务，返回空；差异门槛/采集失败抛错，finally清理Context，诊断不等于产品修复。 */
async function run(endpoint, causal = '') {
    const seed = (await fs.readdir(path.join(root, 'starbucks'))).find(name => name.startsWith('seed=')), source = await fs.readFile(path.join(root, 'starbucks', seed), 'utf8'), built = build(source);
    const unique = process.argv.includes('--unique-iframe-case'), suffix = causal === 'close' ? '_CLOSE' : causal ? '_NULL' : unique ? '_UNIQUE' : '', scriptFile = path.join(evidence, 'STARBUCKS_56_VM' + suffix + '_20261019.js'), traceFile = path.join(evidence, 'STARBUCKS_56_VM' + suffix + '_EVENTS_20261019.jsonl'), metaFile = path.join(evidence, 'STARBUCKS_56_VM' + suffix + '_META_20261019.json');
    await fs.writeFile(scriptFile, built.code);
    const config = await options(), local = config.resources.local.find(row => row.file === seed); assert.ok(local); local.file = scriptFile; local.contentType = 'application/javascript';
    const { Cdp } = await import('./quick-page.mjs'), version = await (await fetch(endpoint + '/json/version')).json(); assert.equal(new URL(version.webSocketDebuggerUrl).pathname, '/devtools/browser/moli-browser');
    const cdp = await Cdp.connect(version.webSocketDebuggerUrl, 60000), meta = { at: new Date().toISOString(), role: 'Moli SUT; private VM diagnostic only', version, sourceSha256: createHash('sha256').update(source).digest('hex'), diagnosticSha256: createHash('sha256').update(built.code).digest('hex'), ops: built.ops };
    let page;
    try {
        page = await require('../starbucks/moli-page.cjs').createConfiguredPage(cdp, config);
        const evaluate = async expression => { const r = await page.send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true }); assert.ok(!r.exceptionDetails, JSON.stringify(r.exceptionDetails)); return r.result.value; };
        await page.send('Page.enable'); await page.send('Page.navigate', { url: 'https://www.starbucks.com/gift' });
        for (let i = 0; i < 30; i++) { meta.state = await evaluate('({ready:document.readyState,events:lopsarr?.audit?.events.length,truncated:lopsarr?.audit?.truncated})'); if (i >= 14 && meta.state.ready === 'complete' && meta.state.events) break; await new Promise(resolve => setTimeout(resolve, 500)); }
        assert.equal(meta.state.ready, 'complete'); assert.equal(meta.state.truncated, false);
        meta.slots = await evaluate('lopsarr.findLast(r=>Array.isArray(r.value)&&r.value.length===77&&Array.isArray(r.value[0])).value.map((v,slot)=>({slot,bytes:v?.[1]??null}))');
        for (const slot of meta.slots) if (Array.isArray(slot.bytes)) { slot.length = slot.bytes.length; slot.sha256 = createHash('sha256').update(Buffer.from(slot.bytes)).digest('hex'); delete slot.bytes; }
        const baseline = JSON.parse(await fs.readFile(path.join(evidence, 'STARBUCKS_COUNT_A_20261019.json'), 'utf8'));
        meta.changed = meta.slots.filter((slot, i) => slot.sha256 !== baseline.slots[i].sha256).map(slot => slot.slot);
        if (causal) {
            meta.causal = { kind: causal === 'close' ? 'native close on the original peer; diagnostic only' : 'private callback receives native icecandidate event with candidate:null; diagnostic only', input: await evaluate(`(()=>{const x=lopsarr.audit.rtcTracked.find(x=>x.meta.fn===62549);if(!x)throw Error('RTC callback missing');const receiver=x.env.f.map(c=>c?.v).find(v=>v instanceof RTCPeerConnection);const before={ice:receiver.iceGatheringState,signaling:receiver.signalingState};${causal === 'close' ? 'receiver.close();' : "x.fn.call(receiver,new RTCPeerConnectionIceEvent('icecandidate',{candidate:null}));"}return {before,after:{ice:receiver.iceGatheringState,signaling:receiver.signalingState}}})()`) };
            await new Promise(resolve => setTimeout(resolve, 1500));
            meta.causal.slots = await evaluate('lopsarr.findLast(r=>Array.isArray(r.value)&&r.value.length===77&&Array.isArray(r.value[0])).value.map((v,slot)=>({slot,bytes:v?.[1]??null}))');
            for (const slot of meta.causal.slots) if (Array.isArray(slot.bytes)) { slot.length = slot.bytes.length; slot.sha256 = createHash('sha256').update(Buffer.from(slot.bytes)).digest('hex'); delete slot.bytes; }
            meta.causal.changed = meta.causal.slots.filter((slot,i)=>slot.sha256!==meta.slots[i].sha256).map(slot=>slot.slot);
            const chrome = JSON.parse(await fs.readFile(path.join(evidence,'STARBUCKS_LOG_DIFF_20261018.json'),'utf8')).chrome.last.slots;
            meta.causal.matchesChrome56 = meta.causal.slots[56].sha256 === chrome[56].sha256;
            assert.deepEqual(meta.causal.changed, causal === 'close' ? [] : [56]); assert.equal(meta.causal.matchesChrome56, causal !== 'close');
            meta.state = await evaluate('({ready:document.readyState,events:lopsarr.audit.events.length,truncated:lopsarr.audit.truncated})'); assert.equal(meta.state.truncated,false);
        }
        meta.rtcClosures = await evaluate('lopsarr.audit.rtcTracked.map(x=>({meta:x.meta,bindings:lopsarr.audit.bindings(x.env)}))');
        const handle = await fs.open(traceFile, 'w');
        try { for (let i = 0; i < meta.state.events; i += 1500) { const rows = await evaluate(`lopsarr.audit.events.slice(${i},${Math.min(i + 1500, meta.state.events)})`); await handle.write(rows.map(row => JSON.stringify(row)).join('\n') + '\n'); } } finally { await handle.close(); }
        meta.matchesChrome74 = meta.slots[74].sha256 === JSON.parse(await fs.readFile(path.join(evidence,'STARBUCKS_LOG_DIFF_20261018.json'),'utf8')).chrome.last.slots[74].sha256;
        meta.targetUsable = meta.changed.every(slot => (unique ? [55,65,74] : [55,65]).includes(slot)); assert.equal(meta.targetUsable, true, '诊断影响未解释的稳定槽，拒收');
        console.log(JSON.stringify({ state: meta.state, changed: meta.changed, closures: meta.rtcClosures.map(x => x.meta.fn), slot56: meta.slots[56], slot74: meta.slots[74], matchesChrome74: meta.matchesChrome74, causal: meta.causal && { changed: meta.causal.changed, matchesChrome56: meta.causal.matchesChrome56, slot56: meta.causal.slots[56] } }));
    } catch (error) { meta.error = error.stack; throw error; }
    finally { if (page) await page.close().catch(() => {}); cdp.socket.close(); await fs.writeFile(metaFile, JSON.stringify(meta, null, 2)); }
}

if (require.main === module) run(process.argv[2] ?? 'http://127.0.0.1:27074', process.argv.includes('--close-peer') ? 'close' : process.argv.includes('--null-candidate') ? 'null' : '').catch(error => { console.error(error.stack); process.exitCode = 1; });
module.exports = { build };
