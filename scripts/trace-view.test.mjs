/** 运行：node --test scripts/trace-view.test.mjs */
import assert from 'node:assert/strict';
import test from 'node:test';
import {format, matches, parseArgs} from './trace-view.mjs';

const step = {n: 3, k: 'step', r: 1, d: 2, at: 'http://x/app.js:12:5', f: 'draw', op: 'GetNamedProperty', name: 'width', in: ['@7 CanvasRenderingContext2D'], out: '16.123046875'};
const native = {n: 4, k: 'native', r: 1, d: 2, operation: 'Element.setAttribute', by: 'huaibao-hook', status: 'threw', error: 'TypeError: x', receiver: '@70 HTMLDivElement', source: 'draw@http://x/app.js:120:5', args: ['"a"']};

test('行号和对象编号必须整段匹配', () => {
  assert.equal(matches(step, {at: 'app.js:12'}), true);
  assert.equal(matches(native, {at: 'app.js:12'}), false);
  assert.equal(matches(step, {object: '7'}), true);
  assert.equal(matches(native, {object: '7'}), false);
});

test('筛选条件可叠加', () => {
  assert.equal(matches(native, {failed: true, hook: true, fn: 'draw'}), true);
  assert.equal(matches(step, {hook: true}), false);
  assert.equal(matches(step, {kind: 'enter,exit'}), false);
  assert.throws(() => parseArgs(['a.jsonl', '--objct', '7']), /未知/);
});

test('输出包含位置、取值和来源标记', () => {
  assert.match(format(step), /GetNamedProperty width .*= 16\.123046875  ← http:\/\/x\/app\.js:12:5/);
  assert.match(format(native), /抛出 TypeError: x .*\[huaibao-hook\]/);
  assert.match(format({...native, source: ''}), /引擎自己发起/);
});
