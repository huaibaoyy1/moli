/** 日志比对与还原工具的测试。运行：node --test scripts/trace-tools.test.mjs */
import assert from 'node:assert/strict';
import test from 'node:test';
import {align, place} from './trace-diff.mjs';
import {chromeRow, Column, fingerprint, loosen, moliValue} from './trace-lib.mjs';
import {Replay} from './trace-replay.mjs';

/** 同一个值在真 Chrome 156 与 Moli 日志里的写法，取自实际日志。 */
const SAME = [
  ['0xf3ee010bedbd <String[9]: #a"b\\\\c\\nd\\x09\\xe9>', '"a"b\\c\nd\té"'],
  ['0xf3ee010bedd5 <String[4]: u#\\x4e2d\\x6587\\xd83d\\xde03>', '"中文😃"'],
  ['0xf1b6011b1489 <String[4]: >"name">', '"name"'],
  ['0xf3ee00000049 <String[0]: #>', '""'],
  ['0xf3ee010bf1d9 <HeapNumber -0.0>', '-0'],
  ['0xf3ee00000f6d <HeapNumber nan (0x7ff8000000000000)>', 'NaN'],
  ['0xf3ee00000f91 <HeapNumber inf>', 'Infinity'],
  ['0xf3ee010bf1f1 <HeapNumber 2147483648.0>', '2147483648'],
  ['0xf3ee010bf219 <HeapNumber 0.333333>', '0.3333333333333333'],
  ['0xf3ee010bf231 <HeapNumber 1.23457e+20>', '123456789012345680000'],
  ['0xf3ee010bf209 <BigInt 10>', '10n'],
  ['0xf3ee010d5261 <Symbol: s>', 'Symbol(s)'],
  ['0xf3ee0104ba71 <JSArray[2]>', '@15 Array(2)'],
  ['0xf3ee0104bb69 <Uint8Array map = 0xf3ee010af081>', '@18 Uint8Array(3 bytes #4ab0f7b7)'],
  ['0xf3ee0104bc59 <JSRegExp <String[1]: #r>>', '@21 RegExp'],
  ['0xf3ee0104c8cd <Error map = 0xf3ee010d52c9>', '@23 Error: e'],
  ['0xf3ee010d5025 <JSFunction k (sfi = 0xf3ee010bef39)>', '@25 function k'],
  ['0xf3ee010573f1 <JSBoundFunction (BoundTargetFunction 0xf3ee010d5025)>', '@45 function '],
  ['0xf3ee010260f9 <JSGlobalProxy>', '@12 Window'],
  ['0xf3ee010559cd <String map = 0xf3ee010ba70d value = 0xf3ee0000351d <String[1]: #x>>', '@33 String'],
  ['0xf3ee00000071 <true>', 'true'], ['14', '14'],
];

test('两边对同一个值的写法统一后相同', () => {
  for (const [chrome, moli] of SAME) assert.equal(chromeRow(`   3:   } -> ${chrome}`).ret, moliValue(moli), chrome);
});

test('Chrome 的参数按长度切分，文字里的括号和逗号不会切错', () => {
  const row = chromeRow('   4:    new ~_0x1+13(this=0x1a <JSGlobalProxy>, 0x2b <String[8]: #a>, 5) {>, 7, 0x3c <Q map = 0x4d>) {');
  assert.deepEqual([row.k, row.d, row.new, row.f, row.args.length, row.args[1], row.args[2]], ['enter', 4, true, '_0x1', 3, '7', 'Q']);
  assert.equal(chromeRow("   2:  '_0xhot+7(this=0x1a <undefined>) {").f, '_0xhot');
  assert.equal(chromeRow('普通输出'), null);
  // 不认识的写法必须能结束，不能原地打转。
  assert.ok(chromeRow('   1: ~f+0(this=0x1a <String[5]: ?????, ) {'));
});

test('Chrome 截成单字节输出的字符按低字节比较', () => assert.equal(loosen('\\xd805\\xdef2'), loosen('\\xd805\\xf2')));

const column = text => { const out = new Column(); for (const item of text) out.push(fingerprint(item)); return out; };
test('对齐：多出一段后能重新接上', () => {
  assert.deepEqual(align(column('abcdefgh'), column('abcdefgh')), []);
  assert.deepEqual(align(column('abcdefgh'), column('abXYcdefgh')), [[2, 0, 2, 2]]);
  assert.deepEqual(align(column('abc'), column('abcde')), [[3, 0, 3, 2]]);
});

test('对象编号变化不算差异，内容变化才算', () => {
  const row = {k: 'native', source: 'f@http://x/a.js:1:2', operation: 'A.b', receiver: '@7 A', args: ['@8 Object', '1'], result: 'true'};
  assert.deepEqual(place(row), place({...row, receiver: '@9 A', args: ['@11 Object', '1']}));
  assert.notDeepEqual(place(row), place({...row, args: ['@8 Object', '2']}));
});

const call = (operation, access, receiver, args, result, extra = {}) => ({k: 'native', event: 'call', operation, access, internal: '', receiver, args, result, source: 'f@http://x/a.js:1:2', ...extra});
const restore = (rows, options) => { const replay = new Replay(options); rows.forEach(row => replay.add(row)); return replay.finish(); };
/** 只留还原出来的操作，去掉固定的辅助函数。 */
const body = result => result.code.split('\n').slice(result.code.split('\n').findIndex(line => line.startsWith('const finish ')) + 2, -4);

test('还原：选项、数组、内部调用、读到的值', () => {
  const result = restore([
    call('Document.createElement', 'call', '@14 HTMLDocument', ['"canvas"'], '@15 HTMLCanvasElement'),
    {k: 'data', ref: '@16', type: 'Object', props: {willReadFrequently: 'true'}},
    call('HTMLCanvasElement.getContext', 'call', '@15 HTMLCanvasElement', ['"2d"', '@16 Object'], '@17 CanvasRenderingContext2D'),
    call('HTMLCanvasElement.width', 'get', '@15 HTMLCanvasElement', [], '300', {internal: '1'}),
    call('CanvasRenderingContext2D.font', 'set', '@17 CanvasRenderingContext2D', ['"12px \'A\'"'], 'undefined'),
    {k: 'data', ref: '@19', type: 'Array', props: {0: '4', 1: '2'}},
    call('CanvasRenderingContext2D.setLineDash', 'call', '@17 CanvasRenderingContext2D', ['@19 Array(2)'], 'undefined'),
    call('CSSStyleDeclaration[]', 'set', '@22 CSSStyleDeclaration', ['"color"', '"red"'], 'undefined'),
    call('CanvasRenderingContext2D.lineWidth', 'get', '@17 CanvasRenderingContext2D', [], '1'),
  ]);
  assert.deepEqual(body(result), [
    'const canvas1 = document.createElement("canvas");',
    'const ctx1 = canvas1.getContext("2d", {willReadFrequently: true});',
    `ctx1.font = "12px 'A'";`,
    'ctx1.setLineDash([4, 2]);',
    '// 缺失：CSSStyleDeclaration[]("color", "red") —— 不知道 CSSStyleDeclaration 对象是怎么来的',
    'check("ctx1.lineWidth", () => ctx1.lineWidth, "1");',
  ]);
  assert.equal(result.lost, 1);
});

test('还原：异步结果、回调参数、二进制内容及其写回', () => {
  const bytes = '(8 bytes #11111111)';
  const lines = body(restore([
    call('OfflineAudioContext.constructor', 'construct', '@1 OfflineAudioContext', ['1', '5000', '44100'], '@1 OfflineAudioContext'),
    call('OfflineAudioContext.startRendering', 'call', '@1 OfflineAudioContext', [], '@2 Promise'),
    {k: 'settled', ref: '@2', value: '@3 AudioBuffer'},
    call('AudioBuffer.length', 'get', '@3 AudioBuffer', [], '5000'),
    {k: 'data', ref: '@4', type: 'Function', at: 'http://x/a.js:9:9'},
    call('EventTarget.addEventListener', 'call', '@1 OfflineAudioContext', ['"complete"', '@4 function '], 'undefined'),
    {k: 'enter', at: 'http://x/a.js:9:9', args: ['@5 Event']},
    call('Event.type', 'get', '@5 Event', [], '"complete"'),
    {k: 'data', ref: bytes, hex: '0000803f000000c0'},
    call('AudioBuffer.copyToChannel', 'call', '@3 AudioBuffer', [`@6 Float32Array${bytes}`, '0'], 'undefined'),
    call('AudioBuffer.copyFromChannel', 'call', '@3 AudioBuffer', [`@6 Float32Array${bytes}`, '0'], 'undefined'),
    {k: 'data', ref: '@6', filled: '(8 bytes #22222222)'},
    call('DOMException.message', 'get', '@77 DOMException', [], '"已在抛出时核对"'),
  ]));
  assert.deepEqual(lines, [
    'const audio1 = new OfflineAudioContext(1, 5000, 44100);',
    'const promise1 = audio1.startRendering();',
    'const audioBuffer1 = await promise1;',
    'check("audioBuffer1.length", () => audioBuffer1.length, "5000");',
    'const callback1 = makeCallback();',
    'audio1.addEventListener("complete", callback1);',
    'const event1 = (await callback1.call_(0))[0];',
    'check("event1.type", () => event1.type, "\\"complete\\"");',
    'const float32Array1 = new Float32Array([1, -2]);',
    'audioBuffer1.copyToChannel(float32Array1, 0);',
    'audioBuffer1.copyFromChannel(float32Array1, 0);',
    'check("float32Array1（AudioBuffer.copyFromChannel 写入后）", () => float32Array1, "(8 bytes #22222222)");',
  ]);
});

test('还原：会离开页面的操作只留注释，--only 只留相关对象', () => {
  const rows = [
    call('Location.href', 'set', '@9 Location', ['"http://y/"'], 'undefined'),
    call('Document.createElement', 'call', '@14 HTMLDocument', ['"div"'], '@30 HTMLDivElement'),
    call('Document.createElement', 'call', '@14 HTMLDocument', ['"canvas"'], '@15 HTMLCanvasElement'),
    call('HTMLCanvasElement.toDataURL', 'call', '@15 HTMLCanvasElement', [], '"data:,"'),
  ];
  assert.match(body(restore(rows))[0], /^\/\/ 会离开当前页面，未执行：location\.href = /);
  assert.deepEqual(body(restore(rows, {only: 'Canvas'})), ['const canvas1 = document.createElement("canvas");', 'check("canvas1.toDataURL()", () => canvas1.toDataURL(), "\\"data:,\\"");']);
});
