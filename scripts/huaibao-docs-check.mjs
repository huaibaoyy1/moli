import assert from 'node:assert/strict';
import { readFile, readdir, writeFile } from 'node:fs/promises';
import { resolve, dirname, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

export const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
export const books = { events: 'HUAIBAO_EVENTS.md', clock: 'HUAIBAO_CLOCK.md', timers: 'HUAIBAO_TIMERS.md', input: 'HUAIBAO_INPUT.md', network: 'HUAIBAO_NETWORK.md', workers: 'HUAIBAO_WORKERS.md', dom: 'HUAIBAO_DOM.md' };
const AsyncFunction = Object.getPrototypeOf(async function () {}).constructor;

/** 将文档完整示例转为表达式；source为已审核的仓库示例，返回去末尾分号文本；语句块/语法错误由调用方编译检查，不改写核心API。 */
export function expression(source) { return source.trim().replace(/;\s*$/, ''); }

/** 从原生声明核公开方法；无参数，返回实际源码路径与方法集合；缺失容器/声明会报错，不把手写列表当完整来源。 */
export async function nativeMethods() {
  const methods = [];
  const base = resolve(root, 'moli-renderer-v8/src/context_bootstrap/huaibao');
  const rootSource = await readFile(resolve(base, '../huaibao.rs'), 'utf8');
  const rootFields = [...(rootSource.match(/struct Huaibao[^\{]*\{([^}]+)\}/)?.[1] ?? '').matchAll(/\b(\w+)\s*:(?!:)/g)].map(match => match[1]);
  assert.deepEqual(rootFields.sort(), Object.keys(books).sort(), 'Huaibao root groups changed; update detailed manual coverage');
  for (const group of Object.keys(books)) {
    const source = await readFile(resolve(base, `${group}.rs`), 'utf8');
    const body = source.match(/struct\s+\w+\s*\{([\s\S]*?)\n\}/)?.[1];
    assert(body, `missing native container: ${group}`);
    const members = [...body.matchAll(/#\[webapi\(([^\]]*?)\)\]\s*(\w+)\s*:/g)];
    for (const [, attributes, field] of members) if (/\bmethod\b/.test(attributes)) {
      const name = attributes.match(/\b(?:method|name)\s*=\s*"([^"]+)"/)?.[1] ?? field;
      methods.push(`${group}.${name}`);
    }
  }
  assert.equal(methods.length, new Set(methods).size, 'duplicate native method');
  return methods;
}

/** 读取逐方法示例；无参数，返回包含模式/路径/代码的列表；重复标记或不是完整异步表达式时抛错，不执行示例。 */
export async function examples() {
  const result = [];
  for (const filename of Object.values(books)) {
    const file = resolve(root, 'Huaibao', filename);
    const text = await readFile(file, 'utf8');
    assert(text.split(/\r?\n/).filter(line => line.trim()).length <= 900, `document line budget: ${filename}`);
    for (const match of text.matchAll(/<!--\s*huaibao-example:([\w.-]+):(page|node)\s*-->\s*```(?:js|javascript)\r?\n([\s\S]*?)\r?\n```/g)) {
      const [, method, mode, source] = match;
      assert(/^await\s*\(/.test(source.trim()), `example must be complete await-IIFE: ${method}:${mode}`);
      new AsyncFunction('page', 'baseUrl', 'assert', `return (\n${expression(source)}\n);`);
      result.push({ method, mode, file, source });
    }
  }
  const keys = result.map(row => `${row.method}:${row.mode}`);
  assert.equal(keys.length, new Set(keys).size, 'duplicate example marker');
  return result;
}

/** 核对 Rust 的字面量指纹读取与手册表格；manual 可传待核的手册文本，返回去重统计；漏登记、示例失效或读文件失败抛错，变量键仍需评审。 */
export async function checkFingerprintManual(manual) {
  const text = manual ?? await readFile(resolve(root, 'Huaibao/PAGE_FINGERPRINT.md'), 'utf8');
  const keys = new Set(text.split(/\r?\n/).filter(line => line.startsWith('| `')).flatMap(line => [...line.split('|')[1].matchAll(/`([^`]+)`/g)].map(match => match[1].replace(/\[\]$/, ''))));
  const sections = new Set([...keys].map(key => key.split('.')[0]));
  const reads = new Set();
  const crates = ['moli-browser-profile', 'moli-core', 'moli-embed', 'moli-protocol', 'moli-renderer-v8'];
  const entries = (await Promise.all(crates.map(name => readdir(resolve(root, name, 'src'), { recursive: true, withFileTypes: true })))).flat();
  const files = entries.filter(entry => entry.isFile() && entry.name.endsWith('.rs') && !/(?:^|[\\/])tests(?:[\\/]|$)/.test(entry.parentPath) && !/(?:^|_)tests\.rs$/.test(entry.name));
  // 分批读取，避免文档检查同时打开数千个源文件。
  for (let index = 0; index < files.length; index += 64) {
    await Promise.all(files.slice(index, index + 64).map(async entry => {
      const file = resolve(entry.parentPath, entry.name);
      const source = (await readFile(file, 'utf8')).split(/^#\[cfg\(test\)\]\s*mod tests\s*\{/m, 1)[0];
      const pattern = /(?:\.(?:section|cap_value)|\b(?:huaibao_profile_section|fingerprint_profile::field|profile::cap_value))\(\s*(?:scope,\s*)?"([a-zA-Z]\w*)"(?:,\s*(?:&\[\s*)?"([a-zA-Z]\w*)")?/g;
      const sectionField = /\.section\(\s*"(\w+)"\s*\)\??\s*(?:\.and_then\(\s*\|\w+\|\s*\w+)?\.get\(\s*"(\w+)"/g;
      for (const [, section, field] of [...source.matchAll(pattern), ...source.matchAll(sectionField)]) {
        const key = field ? `${section}.${field}` : section;
        assert(field ? keys.has(key) : sections.has(key), `指纹手册漏登 ${key}，读取点 ${relative(root, file)}`);
        reads.add(key);
      }
    }));
  }
  assert(reads.has('navigator.languages') && reads.has('speechSynthesis.voices'), '指纹读取点扫描未命中基准项');
  const examplesDir = resolve(root, 'Huaibao/examples/page-fingerprint');
  const options = JSON.parse(await readFile(resolve(examplesDir, 'options.json'), 'utf8'));
  const profile = JSON.parse(await readFile(resolve(root, options.baseDir, options.fingerprint.file), 'utf8'));
  const [inline, file] = [...text.matchAll(/^```json\r?\n([\s\S]*?)^```/gm)].map(match => JSON.parse(match[1]));
  assert.deepEqual(file, options, '手册的文件来源示例与 options.json 不一致');
  assert.equal(inline.fingerprint.mode, 'full', '内联语音示例需要 full 模式');
  assert.deepEqual(inline.fingerprint.profile.speechSynthesis.voices, profile.speechSynthesis.voices, '手册的语音示例与 profile.json 不一致');
  return { literalReads: [...reads].sort(), examples: ['file', 'inline'] };
}

/** 核对逐方法合同与示例覆盖；output可选证据路径，返回统计；缺方法/双端示例/说明标签或坏链接时报错，不修改运行时或构建。 */
export async function check(output) {
  const native = await nativeMethods();
  const rows = await examples();
  const keys = new Set(rows.map(row => `${row.method}:${row.mode}`));
  for (const method of native) for (const mode of ['page', 'node']) assert(keys.has(`${method}:${mode}`), `missing ${method}:${mode}`);
  const sdk = await readFile(resolve(root, 'bindings/node/index.js'), 'utf8');
  const networkClass = sdk.slice(sdk.indexOf('class Network {'), sdk.indexOf('function pageControls('));
  const publicNetwork = [...networkClass.matchAll(/^  (?:async )?([A-Za-z]\w*)\([^\n]*?\) \{/gm)].map(match => match[1]).filter(name => name !== 'constructor');
  const nativeNetwork = new Set(native.filter(name => name.startsWith('network.')));
  const hostOnly = publicNetwork.map(name => `network.${name}`).filter(name => !nativeNetwork.has(name));
  assert.deepEqual(hostOnly.sort(), ['network.nextRequest', 'network.onRequest', 'network.onRequestFailed', 'network.onResponse'], 'SDK-specific methods changed; update detailed manual coverage');
  const aliases = [...sdk.matchAll(/request\.(\w+)\s*=/g)].map(match => `request.${match[1]}`);
  assert.deepEqual(aliases.sort(), ['request.abort', 'request.continue', 'request.fulfill']);
  const nodeOnly = [...hostOnly, ...aliases];
  for (const method of nodeOnly) assert(keys.has(`${method}:node`), `missing Node-only ${method}`);
  const texts = new Map();
  for (const filename of Object.values(books)) texts.set(filename, await readFile(resolve(root, 'Huaibao', filename), 'utf8'));
  for (const method of [...native, ...nodeOnly]) {
    const filename = books[method.split('.')[0]] ?? books.network;
    const text = texts.get(filename);
    const anchor = method.replaceAll('.', '-').toLowerCase();
    const start = text.indexOf(`id="${anchor}"`);
    assert(start >= 0, `missing method anchor: ${method}`);
    const end = text.indexOf('<a id=', start + 1);
    const section = text.slice(start, end < 0 ? text.length : end);
    for (const label of ['参数', '返回', '错误', '预期']) assert(section.includes(label), `missing ${method} ${label}`);
  }
  const fingerprint = await checkFingerprintManual();
  const value = { collectedAt: new Date().toISOString(), nativeMethods: native, nativeCount: native.length, nodeOnly, examples: rows.map(({ source, ...row }) => ({ ...row, lines: source.split(/\r?\n/).length })), exampleCount: rows.length, fingerprint, syntax: 'all examples compile as complete await expressions', source: 'Rust public container declarations; actual runtime checked by examples runner' };
  if (output) await writeFile(resolve(output), JSON.stringify(value, null, 2));
  return value;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try { const result = await check(process.argv[2]); console.log(JSON.stringify({ native: result.nativeCount, examples: result.exampleCount, fingerprintReads: result.fingerprint.literalReads.length, missing: 0 })); }
  catch (error) { console.error(error.stack || String(error)); process.exitCode = 1; }
}
