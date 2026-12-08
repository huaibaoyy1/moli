import assert from 'node:assert/strict';
import { mkdir, readFile, rm, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { packageDocs } from '../../scripts/package-huaibao-docs.mjs';
import { Script } from 'node:vm';

const ownDir = dirname(fileURLToPath(import.meta.url));
const startTag = '/** @moli-dev-start */';
const endTag = '/** @moli-dev-end */';

/** 参数为规范源文本和profile；返回编译时移除或保留dev区域的文本；缺失/嵌套标记报错，不在运行时伪造诊断方法。 */
export function render(source, profile) {
  assert(['quick', 'release'].includes(profile), 'profile must be quick or release');
  let output = '';
  let offset = 0;
  let start;
  while ((start = source.indexOf(startTag, offset)) !== -1) {
    const end = source.indexOf(endTag, start + startTag.length);
    const nested = source.indexOf(startTag, start + startTag.length);
    assert(end !== -1 && (nested === -1 || nested > end), 'invalid dev region');
    assert(!source.slice(offset, start).includes(endTag), 'unmatched dev region end');
    output += source.slice(offset, start);
    if (profile === 'quick') output += source.slice(start + startTag.length, end);
    offset = end + endTag.length;
  }
  assert(!source.slice(offset).includes(endTag), 'unmatched dev region end');
  output += source.slice(offset);
  if (profile === 'release') {
    assert(!/runtimeStats|RuntimeStats|CpuProfileResult|diagnosticCpuStart|diagnosticCpuStop/.test(output), 'diagnostics escaped the dev region');
    assert(!/require\(['"]node:fs['"]\)|target\/(?:release|quick-dev)/.test(output), 'workspace fallback escaped the dev region');
  }
  return output;
}

/** 参数为两份规范wrapper/type源；返回空，使用fake addon验证发布面及正常调用，不加载DLL、不创建真实页面/服务；断言失败抛错。 */
async function selfTest(sources) {
  const require = createRequire(import.meta.url);
  for (const profile of ['quick', 'release']) {
    const script = render(sources[0], profile);
    const types = render(sources[1], profile);
    assert.equal(types.includes('RuntimeStats'), profile === 'quick');
    assert(types.includes('refreshAssets(): Promise<void>'));
    assert.equal(script.includes("require('node:fs')"), profile === 'quick');
    assert.equal(/target\/(?:release|quick-dev)/.test(script), profile === 'quick');
    const root = profile === 'release' ? resolve(ownDir, 'fixture-standalone-package') : ownDir;
    const file = process.platform === 'win32' ? 'huaibao.dll' : process.platform === 'darwin' ? 'libhuaibao.dylib' : 'libhuaibao.so';
    const bundled = resolve(root, 'build', file);
    const present = new Set([bundled]);
    const loads = [];
    const environment = { platform: process.platform, cwd: () => ownDir, env: {} };
    let missing = null;
    const native = {
      load(file) { loads.push(file); if (missing) throw missing; },
      async createEngine() { return 1n; },
      async call(handle, body) {
        assert.equal(handle, 1n);
        const request = JSON.parse(body);
        if (request.op === 'newPage') return '{"page":1}';
        if (request.op === 'goto') return JSON.stringify({ url: request.url });
        if (request.op === 'evaluate') return '{"kind":"value","value":{"answer":42}}';
        if (request.op === 'runtimeStats') return '{"registeredIsolates":3}';
        if (request.op === 'diagnosticCpuStart') return '{"started":true}';
        if (request.op === 'diagnosticCpuStop') return '{"profiles":[],"dataLoss":false}';
        if (request.op === 'refreshAssets') { assert.deepEqual(request, { op: 'refreshAssets' }); return 'null'; }
        if (request.op === 'huaibaoNetwork') { assert.deepEqual(request, request.action === 'close' ? {op:'huaibaoNetwork',page:1,session:0,action:'close'} : {op:'huaibaoNetwork',action:'closeAll'}); return 'null'; }
        if (request.op === 'huaibaoFileChecksum') { assert.deepEqual(request, {op:'huaibaoFileChecksum',page:1,session:0,action:'close'}); return 'null'; }
        assert(['closePage', 'closeEngine'].includes(request.op));
        return 'null';
      },
    };
    const module = { exports: {} };
    const load = new Script(`(function(require,module,__dirname,process){\n${script}\n})`).runInThisContext();
    load(name => name === './build/huaibao.node' ? native : name === 'node:fs' ? { existsSync: file => present.has(file) } : require(name), module, root, environment);
    const browser = await module.exports.createBrowser({ libraryPath: resolve(ownDir, 'fixture.dll') });
    assert.equal(typeof browser.runtimeStats, profile === 'quick' ? 'function' : 'undefined');
    if (profile === 'quick') assert.equal((await browser.runtimeStats()).registeredIsolates, 3);
    assert.equal(typeof browser.huaibao?.diagnostics?.cpu?.start, profile === 'quick' ? 'function' : 'undefined');
    if (profile === 'quick') { assert.equal((await browser.huaibao.diagnostics.cpu.start()).started, true); assert.equal((await browser.huaibao.diagnostics.cpu.stop()).dataLoss, false); }
    assert.equal(await browser.refreshAssets(), undefined);
    const page = await browser.newPage();
    assert.equal((await page.goto('https://example.invalid/')).url, 'https://example.invalid/');
    assert.equal((await page.evaluate('fixture')).answer, 42);
    await page.close();
    await browser.close();
    await assert.rejects(browser.newPage(), /closed/);
    await assert.rejects(browser.refreshAssets(), /closed/);
    const defaultBrowser = await module.exports.createBrowser();
    assert.equal(loads.at(-1), bundled);
    await defaultBrowser.close();
    if (profile === 'release') {
      const before = loads.length;
      missing = new Error('fixture Core missing');
      await assert.rejects(module.exports.createBrowser(), error => error === missing);
      assert.equal(loads.length, before + 1);
      assert.equal(loads.at(-1), bundled);
      missing = null;
    } else {
      present.delete(bundled);
      const release = resolve(root, '../../target/release', file);
      present.add(release);
      const releaseFallback = await module.exports.createBrowser();
      assert.equal(loads.at(-1), release);
      await releaseFallback.close();
      present.clear();
      const quickFallback = await module.exports.createBrowser();
      assert.equal(loads.at(-1), resolve(root, '../../target/quick-dev', file));
      await quickFallback.close();
    }
    environment.env.MOLI_EMBED_LIBRARY = resolve(ownDir, 'fixture-environment.dll');
    const overridden = await module.exports.createBrowser();
    assert.equal(loads.at(-1), environment.env.MOLI_EMBED_LIBRARY);
    await overridden.close();
    const explicit = resolve(ownDir, 'fixture-explicit.dll');
    const explicitBrowser = await module.exports.createBrowser({ libraryPath: explicit });
    assert.equal(loads.at(-1), explicit);
    await explicitBrowser.close();
  }
  assert.throws(() => render(`${startTag}bad`, 'release'), /invalid dev region/);
  assert.throws(() => render(endTag, 'release'), /unmatched/);
  assert.throws(() => render(`${startTag}${startTag}${endTag}`, 'release'), /invalid dev region/);
  console.log('Node package wrapper self-test: quick/release surfaces, independent release paths and normal API PASS; fake addon only, no Core DLL loaded.');
}

/** 参数为CLI profile或--self-test；返回Promise，文件/标记/语法/手册错误拒绝；release生成入口/类型/metadata及同源手册，不构建或加载Core。 */
async function main() {
  const args = process.argv.slice(2);
  assert(args.length <= 1, 'usage: build-package.mjs [quick|release|--self-test]');
  const sources = await Promise.all(['index.js', 'index.d.ts'].map(file => readFile(resolve(ownDir, file), 'utf8')));
  if (args[0] === '--self-test') return selfTest(sources);
  const profile = args[0] ?? 'quick';
  const output = sources.map(source => render(source, profile));
  new Script(output[0]);
  if (profile === 'release') {
    const target = resolve(ownDir, 'release');
    await mkdir(target, { recursive: true });
    await writeFile(resolve(target, 'index.js'), output[0]);
    await writeFile(resolve(target, 'index.d.ts'), output[1]);
    await writeFile(resolve(target, 'file-checksum.js'), await readFile(resolve(ownDir, 'file-checksum.js'), 'utf8'));
    const metadata = JSON.parse(await readFile(resolve(ownDir, 'package.json'), 'utf8'));
    delete metadata.scripts;
    await writeFile(resolve(target, 'package.json'), `${JSON.stringify(metadata, null, 2)}\n`);
    await packageDocs(target);
    /** 发布目录只保留运行文件，精确清理本构建器生成的中间产物，避免按后缀删除用户文件。 */
    await Promise.all(['addon.obj', 'huaibao.lib', 'huaibao.exp'].map(file => rm(resolve(target, 'build', file), { force: true })));
  }
  console.log(`Node ${profile} wrapper prepared; diagnostics ${profile === 'quick' ? 'included' : 'removed'}.`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
