import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';

const source = readFileSync('Huaibao/examples/webidl-log-1796245496357/operations.js', 'utf8');
const raw = readFileSync('moli-webidl-1796245496357-001.log', 'utf8');

/** 解码Rust Debug字段；参数为字段文本，返回字符原值；不执行输入代码，非法Unicode自然抛错。 */
function decode(value) {
  if (!value.startsWith('"')) return value;
  return value.slice(1, -1).replace(/\\(u\{[\da-fA-F]+\}|["\\nrt0])/g, (_, text) => text.startsWith('u{') ? String.fromCodePoint(parseInt(text.slice(2, -1), 16)) : {'"': '"', '\\': '\\', n: '\n', r: '\r', t: '\t', 0: '\0'}[text]);
}

/** 提取本项目采集函数；参数为函数名，返回源码；缺少函数时断言失败，只加载已知本地脚本。 */
function take(name) {
  const match = source.match(new RegExp('  (?:async )?function ' + name + '\\([^\\n]*\\n[\\s\\S]*?\\n  }'));
  assert.ok(match, name);
  return match[0];
}

const rows = raw.split(/\r?\n/).filter(Boolean).map(line => Object.fromEntries([...line.matchAll(/(\w+)=("(?:\\.|[^"\\])*"|[^\s]+)/g)].map(([, key, value]) => [key, decode(value)])));
assert.equal(decode('"a\\u{200d}b"'), 'a\u200db');

/** 从原trace重建同来源字体/文本配对；参数为接口名，返回输入和读过的字段；不把另一种measureText的字段串到前一对象。 */
function expectedMetrics(owner) {
  const fonts = new Map(), current = new Map(), out = [];
  for (const row of rows) {
    const op = row.operation || '', src = row.source;
    if (op === owner + '.font') fonts.set(src, row.args);
    if (op.endsWith('.measureText')) {
      current.delete(src);
      if (op === owner + '.measureText') { const item = {font: fonts.get(src), text: row.args, properties: []}; out.push(item); current.set(src, item); }
    }
    if (op.startsWith('TextMetrics.') && current.has(src)) { const key = op.split('.')[1], item = current.get(src); if (!item.properties.includes(key)) item.properties.push(key); }
  }
  return out;
}

for (const [name, owner, count] of [['collectTextMetrics', 'CanvasRenderingContext2D', 96], ['collectOffscreenTextMetrics', 'OffscreenCanvasRenderingContext2D', 215]]) {
  const actualCalls = [], context = {font: '', measureText(text) { actualCalls.push([this.font, text]); return {width: 6.125, actualBoundingBoxAscent: 1, actualBoundingBoxDescent: 2, actualBoundingBoxLeft: 3, actualBoundingBoxRight: 4}; }};
  const doc = {createElement(tag) { assert.equal(tag, 'canvas'); return {getContext(...args) { assert.deepEqual(args, ['2d']); return context; }}; }};
  const OffscreenCanvas = class { constructor(...args) { assert.deepEqual(args, [1200, 1200]); } getContext(...args) { assert.deepEqual(args, ['2d']); return context; } };
  const actual = new Function('document', 'OffscreenCanvas', take(name) + ';return ' + name + '();')(doc, OffscreenCanvas), expected = expectedMetrics(owner);
  assert.equal(actual.length, count); assert.equal(expected.length, count);
  assert.deepEqual(actualCalls, expected.map(item => [item.font, item.text]));
  actual.forEach((item, index) => { assert.deepEqual(Object.keys(item), ['font', 'text', ...expected[index].properties]); assert.equal(item.width, 6.125); });
}

const helpers = take('capture') + '\n' + take('wait');
const hints = rows.filter(row => row.operation === 'NavigatorUAData.getHighEntropyValues').map(row => row.args.match(/items=\[([^\]]+)\]/)[1]);
const hintCalls = [];
await new Function('navigator', helpers + '\n' + take('collectUserAgentData') + ';return collectUserAgentData();')({userAgentData: {getHighEntropyValues(keys) { hintCalls.push(keys); return Promise.resolve({}); }}});
assert.deepEqual(hintCalls, hints.map(key => [key]));

const queryNames = new Set(['getParameter', 'getExtension', 'getContextAttributes', 'getShaderPrecisionFormat', 'getSupportedExtensions']);
const expectedQueries = rows.filter(row => row.operation?.startsWith('WebGLRenderingContext.') && queryNames.has(row.operation.split('.')[1])).map(row => [row.operation.split('.')[1], row.args]);
const queryCalls = [], gl = new Proxy({}, {get(_target, name) { return (...args) => { queryCalls.push([name, args.join(',')]); if (name === 'getShaderPrecisionFormat') return {precision: 1, rangeMin: 2, rangeMax: 3}; return null; }; }});
new Function('OffscreenCanvas', take('collectWebGL') + ';return collectWebGL();')(class {constructor(...args) {assert.deepEqual(args, [0, 0]);} getContext(...args) {assert.deepEqual(args, ['webgl']);return gl;}});
assert.deepEqual(queryCalls, expectedQueries);

const drawCalls = [], shaderText = rows.filter(row => row.operation === 'WebGL2RenderingContext.shaderSource').map(row => row.args.slice('WebGLShader{},'.length));
const canvas = {width: 0, height: 0, getContext(...args) { assert.deepEqual(args, ['webgl2']); return context; }};
let nextId = 0;
const context = new Proxy({}, {get(_target, name) {return (...args) => {drawCalls.push({name, args});if (['createShader', 'createBuffer', 'createProgram', 'getUniformLocation'].includes(name)) return {id: ++nextId};if (name === 'getAttribLocation') return 0;if (name === 'getShaderParameter' || name === 'getProgramParameter') return false;if (name === 'readPixels') {assert.deepEqual(args.slice(0, 6), [50, 0, 100, 128, 6408, 5121]);assert.equal(args[6].length, 90000);for (let i = 0; i < 51200; i++) args[6][i] = i % 256;}};}});
const base64 = new Function('document', 'btoa', take('collectWebGL2Drawing') + ';return collectWebGL2Drawing();')({createElement(tag) {assert.equal(tag, 'canvas');return canvas;}}, text => Buffer.from(text, 'latin1').toString('base64'));
assert.deepEqual([canvas.width, canvas.height], [150, 150]);
assert.deepEqual(drawCalls.filter(call => call.name === 'shaderSource').map(call => call.args[1]), shaderText);
const expectedDrawNames = rows.filter(row => row.operation?.startsWith('WebGL2RenderingContext.')).map(row => row.operation.split('.')[1]);
assert.deepEqual(drawCalls.slice(0, expectedDrawNames.length).map(call => call.name), expectedDrawNames);
assert.deepEqual(drawCalls.filter(call => call.name === 'vertexAttribPointer').map(call => call.args), [[0, 2, 5126, false, 0, 0], [1, 4, 5126, false, 0, 0]]);
const uploaded = drawCalls.filter(call => call.name === 'bufferData').map(call => Array.from(call.args[1]));
assert.deepEqual(uploaded, [Array.from(new Float32Array([0, .5, .699999988079071, -.6000000238418579, -.4000000059604645, -.800000011920929])), Array.from(new Float32Array([.30000001192092896, .699999988079071, 0, 1, .10000000149011612, 0, .8999999761581421, 1, .8999999761581421, 0, 0, 1]))]);
const bytes = Buffer.from(base64, 'base64');
assert.equal(bytes.length, 90000); assert.equal(base64.length, 120000); assert.ok(bytes.subarray(51200).every(value => value === 0));

for (const name of ['collectCanvas', 'collectGlyphPixels', 'collectCustomEvents', 'collectObservers', 'collectStorage', 'collectRTC', 'collectCrypto', 'collectWorker', 'collectIframe', 'collectTimers', 'collectPrototypes']) {
  const result = new Function(take(name) + ';return ' + name + '();')();
  assert.equal(result.error, 'missing-original-input', name);
}
assert.ok(!/new Uint32Array\(4\)|iceServers:\s*\[\]|data:text\/plain,probe|version 300|preserveDrawingBuffer|new Request\(|new TextEncoder\(/.test(source));
const declarations = [...source.matchAll(/function (collect\w+)\(/g)].map(match => match[1]), aggregation = [...source.matchAll(/result\.\w+ = await capture\((collect\w+)\);/g)].map(match => match[1]);
assert.deepEqual(new Set(declarations), new Set(aggregation));
console.log(JSON.stringify({passed: true,metrics: 96,offscreenMetrics: 215,entropyCalls: hintCalls.length,webglQueryCalls: queryCalls.length,webgl2Calls: expectedDrawNames.length,shaderMatchesTrace: true,outputBytes: bytes.length,missingInputKeptExplicit: true,browserRun: false}));
