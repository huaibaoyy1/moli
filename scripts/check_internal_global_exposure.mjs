#!/usr/bin/env node

import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';

const ROOTS = [
  'moli-renderer-v8/src',
  'moli-core/src',
  'moli-fetch/src',
  'moli-protocol/src',
  'moli-v8-util/src',
];
const INTERNAL_NAME = /__(?:moli|lm)[A-Za-z0-9_]+/g;

/**
 * 判断文件是否属于生产源码扫描范围。
 * @param {string} file 文件绝对或相对路径。
 * @returns {boolean} 是否纳入扫描。
 * @throws {Error} 不抛出；路径解析失败时由调用方处理。
 * @注意 测试和 fixture 不参与页面暴露门，避免测试变量污染生产清单。
 */
function isProductionFile(file) {
  const normalized = file.replaceAll('\\', '/');
  return !/(^|\/)(?:test|tests|fixtures)(\/|$)/i.test(normalized)
    && !/(?:^|\/)[^/]*(?:_tests?|tests)\.(?:rs|js|ts)$/.test(normalized);
}

/**
 * 递归收集目录下的源码文件。
 * @param {string} directory 待扫描目录。
 * @returns {string[]} 纳入扫描的源码路径。
 * @throws {Error} 目录读取失败时抛出文件系统异常。
 * @注意 只读取 Rust、JavaScript 和 TypeScript 源文件。
 */
function collectFiles(directory) {
  const files = [];
  for (const entry of fs.readdirSync(directory, { withFileTypes: true })) {
    const fullPath = path.join(directory, entry.name);
    if (entry.isDirectory()) files.push(...collectFiles(fullPath));
    else if (isProductionFile(fullPath) && /\.(?:rs|js|ts)$/.test(entry.name)) files.push(fullPath);
  }
  return files;
}

/**
 * 对单个源码文本提取页面字符串属性写入候选。
 * @param {string} file 文件路径。
 * @param {string} source 文件内容。
 * @returns {{file: string, line: number, name: string, kind: string, text: string}[]} 候选列表。
 * @throws {Error} 不抛出；正则解析仅返回静态结果。
 * @注意 该结果是静态候选，最终页面可见性仍需运行时反射探针确认。
 */
function scanSource(file, source) {
  const result = [];
  const lines = source.split(/\r?\n/);
  const constants = Object.fromEntries(
    [...source.matchAll(/\b(?:const|let|var)\s+([A-Za-z_$][\w$]*)\s*=\s*["'](__(?:moli|lm)[A-Za-z0-9_]+)["']/g)]
      .map(match => [match[1], match[2]]),
  );
  lines.forEach((text, index) => {
    const names = [...text.matchAll(INTERNAL_NAME)].map(match => match[0]);
    for (const [constant, name] of Object.entries(constants)) {
      if (text.includes(constant) && /globalThis|defineProperty|set_object_slot|data_property|method/.test(text)) names.push(name);
    }
    if (names.length === 0) return;
    for (const name of names) {
      let kind = 'string';
      if (/Object\.defineProperty\(globalThis|globalThis\.[A-Za-z0-9_]+/.test(text)) kind = 'globalThis-write';
      else if (/data_property\s*=|method\s*=/.test(text)) kind = 'webapi-global-declaration';
      else if (/set_object_slot\(|define_non_enumerable(?:_static)?_.*property|define_own_property\(/.test(text)) kind = 'string-own-property';
      else if (/set_private_value\(|private_key\(/.test(text)) kind = 'v8-private';
      else if (/protocol|params\[|json!|Value/.test(text)) kind = 'protocol-or-value';
      result.push({ file, line: index + 1, name, kind, text: text.trim() });
    }
  });
  return result;
}

/**
 * 扫描指定源码根目录并汇总内部名称。
 * @param {string} root 仓库根目录。
 * @returns {{candidates: object[], globalCandidates: object[], counts: object}} 扫描结果。
 * @throws {Error} 源码目录不存在或读取失败时抛出异常。
 * @注意 `globalCandidates` 只包含需要迁移的页面字符串属性写入，不包含 V8 Private。
 */
function scanRepository(root) {
  const candidates = [];
  for (const relativeRoot of ROOTS) {
    const directory = path.join(root, relativeRoot);
    if (!fs.existsSync(directory)) continue;
    for (const file of collectFiles(directory)) {
      const source = fs.readFileSync(file, 'utf8');
      candidates.push(...scanSource(path.relative(root, file).replaceAll('\\', '/'), source));
    }
  }
  const globalCandidates = candidates.filter(item =>
    item.kind === 'globalThis-write'
      || item.kind === 'webapi-global-declaration'
      || item.kind === 'string-own-property',
  );
  const counts = Object.fromEntries(
    [...new Set(candidates.map(item => item.kind))].map(kind => [kind, candidates.filter(item => item.kind === kind).length]),
  );
  return { candidates, globalCandidates, counts };
}

/**
 * 执行脚本自检，验证扫描器不会把 V8 Private 当成页面 global。
 * @returns {void} 自检通过时无返回值。
 * @throws {AssertionError} 扫描分类错误时抛出断言异常。
 * @注意 修改扫描正则后必须先运行 `--self-test`。
 */
function selfTest() {
  const sample = [
    'set_private_value(scope, object, "__moliState", value);',
    'Object.defineProperty(globalThis, "__lmHelper", { value: fn });',
    'const consumerName = "__lmConsumer";',
    'Object.defineProperty(globalThis, consumerName, { value: fn });',
    '#[webapi(data_property = "__moliBridge")] bridge: ();',
  ].join('\n');
  const result = scanSource('sample.rs', sample);
  assert.equal(result.find(item => item.name === '__moliState')?.kind, 'v8-private');
  assert.equal(result.find(item => item.name === '__lmHelper')?.kind, 'globalThis-write');
  assert.equal(result.find(item => item.name === '__lmConsumer' && item.kind === 'globalThis-write')?.kind, 'globalThis-write');
  assert.equal(result.find(item => item.name === '__moliBridge')?.kind, 'webapi-global-declaration');
}

const args = new Set(process.argv.slice(2));
if (args.has('--self-test')) {
  selfTest();
  console.log('internal-global scanner self-test: PASS');
  process.exit(0);
}

const result = scanRepository(process.cwd());
const names = [...new Set(result.globalCandidates.map(item => item.name))].sort();
console.log(JSON.stringify({
  roots: ROOTS,
  counts: result.counts,
  globalCandidateCount: result.globalCandidates.length,
  globalCandidateNames: names,
  candidates: result.globalCandidates,
}, null, 2));
if (args.has('--enforce') && names.length > 0) {
  console.error(`internal-global exposure gate: FAIL (${names.length} names)`);
  process.exit(1);
}
console.log('internal-global exposure gate: INVENTORY');
