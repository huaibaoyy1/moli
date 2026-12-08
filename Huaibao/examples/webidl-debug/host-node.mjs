import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';

const release = !process.argv.includes('--dev');
const { createBrowser } = createRequire(import.meta.url)(release ? '../../../bindings/node/release/index.js' : '../../../bindings/node/index.js');
const libraryPath = resolve(process.env.MOLI_LIBRARY_PATH ?? `target/${release ? 'release' : 'quick-dev'}/huaibao.dll`);
const browser = await createBrowser({ libraryPath });
try {
  const page = await browser.newPage();
  try {
    const run = page.huaibao.webidl.run;
    assert.equal(await page.evaluate(`['webidlinstall','webidlrestore','webidlcalloriginal','webidlreorder','createFunction'].some(name=>Object.hasOwn(huaibao,name))`), false);
    assert.equal(await page.evaluate('typeof huaibao.webidl'), 'object');
    assert.equal(await page.evaluate('Reflect.ownKeys(window).some(key=>typeof key==="string"&&key.startsWith("__moliHostWebIdl"))'), false);
    await page.evaluate(`{
      const result = document.createElement('pre');
      result.id = 'result';
      document.body.appendChild(result);
      document.body.appendChild(document.createElement('iframe'));
    }`);
    await page.evaluate(await readFile(new URL('./probe.js', import.meta.url), 'utf8'));
    const pageHooks = await page.evaluate('webidlDebugResult');
    assert.equal(pageHooks.passed, true, JSON.stringify(pageHooks));
    const iframeProbe = `(() => {
      const { webidlinstall, webidlcalloriginal, webidlrestore } = huaibao.webidl;
      const { get } = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'offsetWidth');
      const node = document.createElement('div');
      let calls = 0;
      const token = webidlinstall(get, function () {
        calls++;
        return webidlcalloriginal(token, this);
      });
      return node.offsetWidth === 0 && calls === 1 && webidlrestore(token);
    })()`;
    assert.equal(await page.evaluate(`frames[0].eval(${JSON.stringify(iframeProbe)})`), true);
    const pageFactory = JSON.parse(await page.evaluate(await readFile(new URL('./create-function.js', import.meta.url), 'utf8')));
    assert.equal(pageFactory.passed, true);
    const pageReorder = await page.evaluate(await readFile(new URL('./reorder.js', import.meta.url), 'utf8'));
    assert.equal(pageReorder.passed, true);
    await page.reset();
    await run(`
      const target = Node.prototype.appendChild;
      webidl.state.token = webidl.webidlinstall(target, function (child) {
        return webidl.webidlcalloriginal(webidl.state.token, this, child);
      });
      const parent = document.createElement('div');
      const child = document.createElement('span');
      if (parent.appendChild(child) !== child || parent.firstChild !== child) throw Error('原生追加未执行');
      const proto = DOMRect.prototype;
      const order = Object.getOwnPropertyNames(proto).filter(name => name !== 'constructor').reverse();
      webidl.webidlreorder(proto, [...order, {name:'hostValue',kind:'method',args:[],returns:'long',call(){return 7}}]);
      globalThis.webidlEscapeProbe = webidl.webidlrestore;
      globalThis.webidlFactoryEscapeProbe = webidl.createFunction;
      globalThis.hostCreatedFunction = webidl.createFunction({name:'hostCreatedFunction',length:1}, value => value * 2);
      globalThis.HostCreatedConstructor = webidl.createFunction({name:'HostCreatedConstructor',mode:'construct'}, function (value) {this.value=value});
    `);
    assert.equal(await page.evaluate('new DOMRect().hostValue()'), 7);
    assert.equal(await page.evaluate('hostCreatedFunction(6)'), 12);
    assert.equal(await page.evaluate('new HostCreatedConstructor(9).value'), 9);
    assert.equal(await page.evaluate('Function.prototype.toString.call(hostCreatedFunction)'), 'function hostCreatedFunction() { [native code] }');
    await assert.rejects(page.evaluate('webidlEscapeProbe(null)'), /active host control call/);
    await assert.rejects(page.evaluate('webidlFactoryEscapeProbe({name:"unauthorized"}, () => 1)'), /active host control call/);
    await run(`
      if (!webidl.webidlrestore(webidl.state.token)) throw Error('撤销失败');
      delete globalThis.webidlEscapeProbe;
      delete globalThis.webidlFactoryEscapeProbe;
    `);
    await assert.rejects(run('return Promise.resolve();'), /synchronously/);
    await page.reset();
    assert.equal(await page.evaluate('typeof huaibao.webidl.webidlinstall'), 'function');
    assert.equal(await page.evaluate('typeof DOMRect.prototype.hostValue'), 'undefined');
    assert.equal(await page.evaluate('typeof hostCreatedFunction'), 'undefined');
    await run(`if (webidl.state.token !== undefined) throw Error('旧控制状态仍存在');`);
    console.log(JSON.stringify({ passed: true, release, pageHooks, iframe: true, pageFactory: pageFactory.checks.length, pageReorder: true, hostControl: true }));
  } finally { await page.close(); }
} finally { await browser.close(); }
