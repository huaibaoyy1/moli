/**
 * S376 黑盒验收：修复 Codex 上游移植审查（S375）第 1–6 项，并回归 S374 的 B2（receiver 检查免哈希）。
 * 经 Node SDK 打开本机 HTTP 服务上的真实页面，只断言页面可见结果。
 * 1 Blob/File 构造：buffer 延迟复制（后续参数回调的修改/转移可见）、拒绝共享与可变长 buffer、lastModified 按 long long。
 * 2 流错误值不受 Array.prototype 下标访问器影响；tee() 返回自有元素。
 * 3 表单 pattern 在隔离 Context 匹配：改写 RegExp.prototype.exec 无效、不改 RegExp.$1、灾难性回溯有上限。
 * 4 redirect:'error' 遇到无 Location 的 302 抛 TypeError；follow/manual 结果单独记录。
 * 5 XMLSerializer.serializeToString 参数必须是 Node。
 * 6 媒体反射 getter 只看空命名空间属性。
 * 用法：node s376-accept.cjs <SDK目录>。全部通过退出码 0，否则 1；每项打印实际值。
 */
const {resolve} = require('node:path');
const {createServer} = require('node:http');

const page = '<!doctype html><body><input id="i"><video id="v"></video></body>';
const results = [];
/** 记录一项断言：name 为检查项，ok 为是否通过，actual 为实际值。 */
const check = (name, ok, actual) => results.push({name, ok: !!ok, actual});

(async () => {
  const server = createServer((req, res) => {
    if (req.url === '/r302') { res.writeHead(302, {'Content-Type': 'text/plain'}); res.end('no location'); return; }
    res.writeHead(200, {'Content-Type': 'text/html'}); res.end(page);
  });
  await new Promise(r => server.listen(0, '127.0.0.1', r));
  const origin = `http://127.0.0.1:${server.address().port}`;
  const {createBrowser} = require(resolve(process.argv[2]));
  const browser = await createBrowser();
  try {
    const tab = await browser.newPage();
    await tab.goto(`${origin}/`);
    const run = async source => JSON.parse(await tab.evaluate(`(async () => JSON.stringify(await (${source})))()`));

    // 1 Blob/File
    const blob = await run(`(async () => {
      const err = f => { try { f(); return 'ok'; } catch (e) { return e.name; } };
      const ab = new ArrayBuffer(1); new Uint8Array(ab)[0] = 65;
      const mutated = await new Blob([ab, {toString() { new Uint8Array(ab)[0] = 66; return 'S'; }}]).text();
      const moved = new ArrayBuffer(2); new Uint8Array(moved).set([67, 68]);
      const transferred = await new Blob([moved, {toString() { structuredClone(moved, {transfer: [moved]}); return 'S'; }}]).text();
      const shared = typeof SharedArrayBuffer === 'function' ? err(() => new Blob([new SharedArrayBuffer(4)])) : 'no-sab';
      const resizable = err(() => new Blob([new ArrayBuffer(4, {maxByteLength: 8})]));
      const plain = await new Blob([new Uint8Array([69, 70])]).text();
      const lm = v => new File([], 'f', {lastModified: v}).lastModified;
      return {mutated, transferred, shared, resizable, plain, nan: lm(NaN), inf: lm(Infinity), wrap: lm(2 ** 64 + 8192), neg: lm(-1), big: lm(1700000000123)};
    })()`);
    check('1 后续参数回调修改 buffer 后读到新字节', blob.mutated === 'BS', blob);
    check('1 后续参数回调转移 buffer 后得到空字节', blob.transferred === 'S', blob);
    check('1 SharedArrayBuffer 与可变长 buffer 抛 TypeError', (blob.shared === 'TypeError' || blob.shared === 'no-sab') && blob.resizable === 'TypeError', blob);
    check('1 普通 buffer 正常', blob.plain === 'EF', blob);
    check('1 lastModified 按 long long 转换', blob.nan === 0 && blob.inf === 0 && blob.wrap === 8192 && blob.neg === -1 && blob.big === 1700000000123, blob);

    // 2 流
    const stream = await run(`(async () => {
      Object.defineProperty(Array.prototype, '0', {get() { return 'hijacked'; }, set(v) {}, configurable: true});
      try {
        let reason = null;
        try { await new ReadableStream({start(c) { c.error('orig'); }}).getReader().read(); } catch (e) { reason = e; }
        const teed = new ReadableStream().tee();
        return {reason, teeOwn: Object.prototype.hasOwnProperty.call(teed, '0'), teeType: teed[0] instanceof ReadableStream};
      } finally { delete Array.prototype[0]; }
    })()`);
    check('2 流错误值不被 Array.prototype[0] 篡改', stream.reason === 'orig', stream);
    check('2 tee() 返回自有元素', stream.teeOwn && stream.teeType, stream);

    // 3 pattern
    const pattern = await run(`(() => {
      const input = document.getElementById('i');
      /(sentinel)/.exec('sentinel');
      const exec = RegExp.prototype.exec;
      RegExp.prototype.exec = () => null;
      input.pattern = 'a'; input.value = 'a';
      const hijacked = input.checkValidity();
      RegExp.prototype.exec = exec;
      const dollar = RegExp.$1;
      input.pattern = 'b'; const mismatch = input.validity.patternMismatch;
      input.pattern = '(a+)+$'; input.value = 'a'.repeat(30) + '!';
      const t0 = performance.now(); const catastrophic = input.validity.patternMismatch; const ms = performance.now() - t0;
      return {hijacked, dollar, mismatch, catastrophic, ms};
    })()`);
    check('3 改写 RegExp.prototype.exec 不影响校验', pattern.hijacked === true, pattern);
    check('3 校验不改页面 RegExp.$1', pattern.dollar === 'sentinel', pattern);
    check('3 普通不匹配仍报 patternMismatch', pattern.mismatch === true, pattern);
    check('3 灾难性回溯有上限（<2s）', pattern.ms < 2000, pattern);

    // 4 redirect
    const redirect = await run(`(async () => {
      const outcome = async mode => { try { const r = await fetch('/r302', {redirect: mode}); return r.type + ':' + r.status; } catch (e) { return e.name; } };
      return {error: await outcome('error'), follow: await outcome('follow'), manual: await outcome('manual')};
    })()`);
    check('4 redirect:error 遇无 Location 的 302 抛 TypeError', redirect.error === 'TypeError', redirect);

    // 5 XMLSerializer
    const xml = await run(`(() => {
      const s = new XMLSerializer(); const err = f => { try { return 'ok:' + f(); } catch (e) { return e.name; } };
      return {none: err(() => s.serializeToString()), plain: err(() => s.serializeToString({})), fake: err(() => s.serializeToString({nodeType: 1, tagName: 'X'})), node: err(() => s.serializeToString(document.createElement('b')))};
    })()`);
    check('5 非 Node 参数抛 TypeError', xml.none === 'TypeError' && xml.plain === 'TypeError' && xml.fake === 'TypeError', xml);
    check('5 Node 参数正常序列化', /^ok:<b/.test(xml.node), xml);

    // 6 媒体反射
    const media = await run(`(() => {
      const v = document.createElement('video');
      v.setAttributeNS('urn:x', 'controls', ''); v.setAttributeNS('urn:x', 'crossorigin', 'use-credentials'); v.setAttributeNS('urn:x', 'preload', 'none');
      const foreign = {controls: v.controls, crossOrigin: v.crossOrigin, preload: v.preload};
      // 新元素：同一元素上 setAttribute 会改写已有的同限定名外来属性（DOM 规范），不会新建空命名空间属性。
      const w = document.createElement('video');
      w.setAttribute('controls', ''); w.setAttribute('crossorigin', ''); w.setAttribute('preload', 'none');
      return {foreign, own: {controls: w.controls, crossOrigin: w.crossOrigin, preload: w.preload}};
    })()`);
    check('6 外来命名空间同名属性不参与反射', media.foreign.controls === false && media.foreign.crossOrigin === null && media.foreign.preload !== 'none', media);
    check('6 空命名空间属性正常反射', media.own.controls === true && media.own.crossOrigin === 'anonymous' && media.own.preload === 'none', media);

    // B2 回归：receiver 检查
    const receiver = await run(`(() => {
      const err = f => { try { f(); return 'ok'; } catch (e) { return e.name + ': ' + e.message; } };
      return {
        plain: err(() => Object.getOwnPropertyDescriptor(Node.prototype, 'nodeType').get.call({})),
        inherited: err(() => HTMLElement.prototype.click.call(document.createElement('div'))),
        cross: err(() => Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value').get.call(document.createElement('div'))),
        legit: document.body.nodeType,
      };
    })()`);
    check('B2 非法 receiver 仍抛 Illegal invocation、继承链合法调用正常', /Illegal invocation/.test(receiver.plain) && receiver.inherited === 'ok' && /TypeError/.test(receiver.cross) && receiver.legit === 1, receiver);
    console.log('参考：follow/manual 无 Location 的 302 =', redirect.follow, '/', redirect.manual);
    await tab.close();
  } finally {
    await browser.close();
    server.close();
  }
  for (const r of results) console.log(`${r.ok ? 'PASS' : 'FAIL'} ${r.name} ${JSON.stringify(r.actual)}`);
  const failed = results.filter(r => !r.ok).length;
  console.log(`${results.length - failed}/${results.length} 通过`);
  process.exit(failed ? 1 : 0);
})().catch(e => { console.error(e); process.exit(1); });
