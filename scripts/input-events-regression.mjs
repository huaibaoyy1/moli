import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { startMoli } from './input-events-wpt-driver.mjs';

const exe = resolve(process.argv[2] ?? 'target/quick-dev/moli.exe');
const output = resolve(process.argv[3] ?? 'doc/evidence/INPUT_EVENTS_20261016_CORE.json');
const layout = !process.argv.includes('--no-layout');
const rows = [];
let sut;
const html = '<!doctype html><meta charset=utf-8><title>input fixture</title><style>body{margin:0;height:3200px}#target{position:absolute;left:80px;top:800px;width:160px;height:90px;border:5px solid;padding:10px;box-sizing:border-box}#other{position:absolute;left:280px;top:800px;width:100px;height:90px}#field{position:fixed;left:20px;top:20px}</style><button id="target">target</button><button id="other">other</button><input id="field">';
const server = createServer((request, response) => { response.setHeader('content-type', 'text/html'); response.end(html); });
await new Promise((done, fail) => { server.once('error', fail); server.listen(0, '127.0.0.1', done); });
const url = `http://127.0.0.1:${server.address().port}/`;

/** 只读取真实事件；参数为事件，返回监听时的原始字段快照；异常交由测试记录，不改标准API或实例。 */
function sample(event) {
  const descriptor = Object.getOwnPropertyDescriptor(event, 'isTrusted');
  const target = event.target;
  const rect = target?.getBoundingClientRect?.();
  return { type: event.type, constructor: event.constructor.name, tag: Object.prototype.toString.call(event), mouse: event instanceof MouseEvent, pointer: event instanceof PointerEvent, keyboard: event instanceof KeyboardEvent, trusted: event.isTrusted, view: event.view === window, keys: Object.keys(event), trustedDescriptor: { get: typeof descriptor?.get, set: typeof descriptor?.set, enumerable: descriptor?.enumerable, configurable: descriptor?.configurable }, target: target?.id ?? null, current: event.currentTarget?.id ?? null, client: [event.clientX, event.clientY], screen: [event.screenX, event.screenY], page: [event.pageX, event.pageY], offset: [event.offsetX, event.offsetY], layer: [event.layerX, event.layerY], movement: [event.movementX, event.movementY], scroll: [scrollX, scrollY], rect: rect ? [rect.left, rect.top, target.clientLeft, target.clientTop] : null, which: event.which, button: event.button, buttons: event.buttons, detail: event.detail, pointerId: event.pointerId, pointerType: event.pointerType, from: event.fromElement === null ? null : event.fromElement?.id ?? typeof event.fromElement, to: event.toElement === null ? null : event.toElement?.id ?? typeof event.toElement, source: event.sourceCapabilities === null ? null : event.sourceCapabilities ? { tag: Object.prototype.toString.call(event.sourceCapabilities), touch: event.sourceCapabilities.firesTouchEvents } : 'undefined', key: event.key, code: event.code, location: event.location, repeat: event.repeat, shift: event.shiftKey, ctrl: event.ctrlKey, alt: event.altKey, meta: event.metaKey, stamp: event.timeStamp, now: performance.now(), bubbles: event.bubbles, cancelable: event.cancelable, composed: event.composed };
}

/** 独立记录每类断言；参数为名称、执行函数，返回完成Promise；失败保留快照并继续其余类，最终统一非零退出。 */
async function test(name, run) {
  const row = { name, value: null, failure: null };
  rows.push(row);
  try { await run(row); } catch (error) { row.failure = { message: error.message, stack: error.stack }; }
}

/** 校验原生输入的标准形状；参数为实际快照，无返回值；不符抛断言，isTrusted保留规范自有访问器。 */
function shape(value) {
  assert.equal(value.trusted, true);
  assert.equal(value.view, true);
  assert.deepEqual(value.keys, ['isTrusted']);
  assert.deepEqual(value.trustedDescriptor, { get: 'function', set: 'undefined', enumerable: true, configurable: false });
  assert(Number.isFinite(value.stamp) && Math.abs(value.stamp - value.now) < 50);
}

/** 派发真实CDP鼠标动作；参数为类型/坐标/按钮状态，返回原生完成Promise；协议错误拒绝，不使用脚本dispatchEvent。 */
async function mouse(type, x, y, buttons = 0, clickCount = 0) {
  return sut.send('Input.dispatchMouseEvent', { type, x, y, button: type === 'mouseMoved' ? 'none' : 'left', buttons, clickCount, pointerType: 'mouse' });
}

/** 取得并清空观测日志；无参数，返回快照数组；读取失败拒绝，不改事件本体。 */
async function drain() { return sut.evaluate('globalThis.inputLog.splice(0)'); }

try {
  sut = await startMoli({ exe, layout });
  await sut.navigate(url);
  await sut.evaluate(`globalThis.inputLog=[];globalThis.sampleInput=${sample.toString()};for(const type of ['mousemove','mouseover','mouseout','mouseenter','mouseleave','mousedown','mouseup','click','dblclick','pointermove','pointerover','pointerout','pointerenter','pointerleave','pointerdown','pointerup','keydown','keypress','keyup'])document.addEventListener(type,e=>inputLog.push(sampleInput(e)),true);scrollTo(0,600);`);

  await test('standard-constructors-and-receivers', async row => {
    row.value = await sut.evaluate(`(()=>{const m=new MouseEvent('mousemove',{clientX:12,clientY:20});const k=new KeyboardEvent('keydown',{key:'a',code:'KeyA',ctrlKey:true,location:1,repeat:true,keyCode:65,which:99});const p=new PointerEvent('pointermove',{pointerId:8,pointerType:'mouse'});let bad=false;try{Object.getOwnPropertyDescriptor(MouseEvent.prototype,'clientX').get.call({})}catch(e){bad=e.name==='TypeError'}return {mouse:{trusted:m.isTrusted,view:m.view,movement:m.movementX,keys:Object.keys(m),client:MouseEvent.prototype.hasOwnProperty('clientX'),borrowed:Object.getOwnPropertyDescriptor(MouseEvent.prototype,'clientX').get.call(m),bad},keyboard:{key:k.key,code:k.code,ctrl:k.getModifierState('Control'),repeat:k.repeat,location:k.location,trusted:k.isTrusted,which:k.which,keyCode:k.keyCode},pointer:{id:p.pointerId,type:p.pointerType,mouse:p instanceof MouseEvent,trusted:p.isTrusted}}})()`);
    assert.deepEqual(row.value.mouse, { trusted: false, view: null, movement: 0, keys: ['isTrusted'], client: true, borrowed: 12, bad: true });
    assert.deepEqual(row.value.keyboard, { key: 'a', code: 'KeyA', ctrl: true, repeat: true, location: 1, trusted: false, which: 65, keyCode: 65 });
    assert.deepEqual(row.value.pointer, { id: 8, type: 'mouse', mouse: true, trusted: false });
  });

  await test('untrusted-redispatch-remains-standard', async row => {
    row.value = await sut.evaluate(`(()=>{const target=document.getElementById('target');let seen;target.addEventListener('click',e=>seen={trusted:e.isTrusted,constructor:e.constructor.name},{once:true});const event=new MouseEvent('click',{bubbles:true});const result=target.dispatchEvent(event);return {result,seen,trusted:event.isTrusted}})()`);
    assert.deepEqual(row.value, { result: true, seen: { trusted: false, constructor: 'MouseEvent' }, trusted: false });
    await drain();
  });

  await test('modifier-method-brands-and-cross-realm', async row => {
    row.value = await sut.evaluate(`(()=>{const mouse=MouseEvent.prototype.getModifierState,keyboard=KeyboardEvent.prototype.getModifierState;let badMouse=false,badKeyboard=false;try{mouse.call(new Event('x'),'Alt')}catch(e){badMouse=e.name==='TypeError'}try{keyboard.call(new MouseEvent('x'),'Control')}catch(e){badKeyboard=e.name==='TypeError'}const pointer=mouse.call(new PointerEvent('x',{altKey:true}),'Alt');const frame=document.createElement('iframe');document.body.appendChild(frame);try{const event=new frame.contentWindow.KeyboardEvent('keydown',{ctrlKey:true});return {badMouse,badKeyboard,pointer,cross:keyboard.call(event,'Control')}}finally{frame.remove()}})()`);
    assert.deepEqual(row.value, { badMouse: true, badKeyboard: true, pointer: true, cross: true });
  });

  await test('standard-undispatched-scroll-coordinates', async row => {
    row.value = await sut.evaluate(`(()=>{const event=new MouseEvent('mousemove',{clientX:12,clientY:20});const read=()=>({client:[event.clientX,event.clientY],page:[event.pageX,event.pageY],offset:[event.offsetX,event.offsetY],scroll:[scrollX,scrollY]});const before=read();scrollBy(0,100);const after=read();scrollTo(0,600);return {before,after}})()`);
    for (const value of [row.value.before, row.value.after]) { assert.deepEqual(value.page, [value.client[0] + value.scroll[0], value.client[1] + value.scroll[1]]); assert.deepEqual(value.offset, value.page); }
    assert.equal(row.value.after.page[1] - row.value.before.page[1], 100);
  });

  await test('HTMLElement-click-native-pointer-type-untrusted', async row => {
    await sut.evaluate(`document.getElementById('target').click()`);
    row.value = (await drain()).filter(value => value.type === 'click');
    assert.equal(row.value.length, 1);
    assert.equal(row.value[0].constructor, 'PointerEvent');
    assert.equal(row.value[0].pointerId, -1);
    assert.equal(row.value[0].trusted, false);
    assert.deepEqual(row.value[0].keys, ['isTrusted']);
    for (const key of ['client', 'screen', 'offset']) assert.deepEqual(row.value[0][key], [0, 0]);
  });

  const point = await sut.evaluate(`(()=>{const r=document.getElementById('target').getBoundingClientRect();return {x:r.left+30,y:r.top+35,scroll:[scrollX,scrollY]}})()`);
  await test('real-move-field-types-and-state', async row => {
    await mouse('mouseMoved', point.x, point.y);
    await drain();
    await mouse('mouseMoved', point.x + 3, point.y - 2);
    row.value = await drain();
    const move = row.value.find(value => value.type === 'mousemove');
    assert(move, 'native mousemove is delivered');
    shape(move);
    assert.equal(move.constructor, 'MouseEvent');
    assert.deepEqual(move.movement, [3, -2]);
    assert.equal(move.which, 0);
    assert.equal(move.from, null);
    assert.equal(move.to, move.target);
    assert.deepEqual(move.source, { tag: '[object InputDeviceCapabilities]', touch: false });
    assert(move.layer.every(Number.isFinite));
    const pointer = row.value.find(value => value.type === 'pointermove');
    assert(pointer, 'native pointermove is delivered');
    shape(pointer);
    assert.equal(pointer.constructor, 'PointerEvent');
    assert.deepEqual(pointer.movement, [3, -2]);
    assert.deepEqual(pointer.screen, move.screen);
  });

  await test('real-move-scroll-and-target-coordinates', async row => {
    await mouse('mouseMoved', point.x + 5, point.y + 4);
    row.value = (await drain()).find(value => value.type === 'mousemove');
    assert(row.value, 'coordinate event exists');
    const v = row.value;
    assert.equal(v.target, 'target');
    assert.deepEqual(v.page, [v.client[0] + v.scroll[0], v.client[1] + v.scroll[1]]);
    assert.deepEqual(v.offset, [v.client[0] - v.rect[0] - v.rect[2], v.client[1] - v.rect[1] - v.rect[3]]);
    assert.notDeepEqual(v.screen, [0, 0]);
  });

  await test('real-click-type-pointer-identity-and-order', async row => {
    await mouse('mousePressed', point.x + 5, point.y + 4, 1, 1);
    await mouse('mouseReleased', point.x + 5, point.y + 4, 0, 1);
    row.value = (await drain()).filter(value => ['pointerdown', 'mousedown', 'pointerup', 'mouseup', 'click'].includes(value.type));
    assert.deepEqual(row.value.map(value => value.type), ['pointerdown', 'mousedown', 'pointerup', 'mouseup', 'click']);
    for (const value of row.value) shape(value);
    const click = row.value.at(-1);
    assert.equal(click.constructor, 'PointerEvent');
    assert.equal(click.pointer, true);
    assert.equal(click.mouse, true);
    assert.equal(click.pointerId, row.value[0].pointerId);
    assert.equal(click.pointerType, 'mouse');
    assert.equal(click.buttons, 0);
    assert.equal(click.detail, 1);
    assert.equal(click.which, 1);
    assert.deepEqual(click.source, { tag: '[object InputDeviceCapabilities]', touch: false });
    assert.equal(click.from, null);
    assert.equal(click.to, null);
  });

  await test('nested-script-click-keeps-nonpointer-source', async row => {
    await sut.evaluate(`document.getElementById('target').addEventListener('mousemove',()=>document.getElementById('target').click(),{once:true});inputLog=[]`);
    await mouse('mouseMoved', point.x + 6, point.y + 4);
    row.value = (await drain()).filter(value => value.type === 'click');
    assert.equal(row.value.length, 1);
    assert.equal(row.value[0].constructor, 'PointerEvent');
    assert.equal(row.value[0].trusted, false);
    assert.equal(row.value[0].pointerId, -1);
    assert.deepEqual(row.value[0].client, [0, 0]);
    assert.deepEqual(row.value[0].screen, [0, 0]);
    assert.equal(row.value[0].source, null);
  });

  await test('huaibao-explicit-screen-delta', async row => {
    await sut.evaluate(`inputLog=[];huaibao.input.mouseMove([{x:${point.x + 8},y:${point.y + 5},screenX:500,screenY:600,timeOffsetMs:0},{x:${point.x + 9},y:${point.y + 5},screenX:503,screenY:602,timeOffsetMs:1}])`);
    row.value = (await drain()).filter(value => value.type === 'mousemove');
    assert.equal(row.value.length, 2);
    assert.deepEqual(row.value[1].screen, [503, 602]);
    assert.deepEqual(row.value[1].movement, [3, 2]);
    for (const value of row.value) shape(value);
  });

  await test('real-keyboard-text-modifier-and-sequence', async row => {
    await sut.evaluate(`document.getElementById('field').focus();document.getElementById('field').value='';inputLog=[]`);
    await sut.send('Input.dispatchKeyEvent', { type: 'rawKeyDown', key: 'Shift', code: 'ShiftLeft', windowsVirtualKeyCode: 16, modifiers: 8 });
    await sut.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'A', code: 'KeyA', text: 'A', unmodifiedText: 'a', windowsVirtualKeyCode: 65, modifiers: 8 });
    await sut.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'A', code: 'KeyA', windowsVirtualKeyCode: 65, modifiers: 8 });
    await sut.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Shift', code: 'ShiftLeft', windowsVirtualKeyCode: 16, modifiers: 0 });
    row.value = { events: (await drain()).filter(value => value.keyboard), text: await sut.evaluate(`document.getElementById('field').value`) };
    assert.deepEqual(row.value.events.map(value => [value.type, value.key]), [['keydown', 'Shift'], ['keydown', 'A'], ['keypress', 'A'], ['keyup', 'A'], ['keyup', 'Shift']]);
    for (const value of row.value.events) { shape(value); assert.equal(value.constructor, 'KeyboardEvent'); assert.equal(value.target, 'field'); assert.equal(value.cancelable, true); assert.equal(value.bubbles, true); assert.equal(value.composed, true); assert.deepEqual(value.source, { tag: '[object InputDeviceCapabilities]', touch: false }); }
    assert(row.value.events.slice(0, -1).every(value => value.shift === true));
    assert.equal(row.value.events.at(-1).shift, false);
    assert.equal(row.value.text, 'A');
  });

  await test('keyboard-button-activation-pointer-source', async row => {
    await sut.evaluate(`document.getElementById('target').focus();inputLog=[]`);
    await sut.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13 });
    await sut.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'Enter', code: 'Enter', windowsVirtualKeyCode: 13 });
    row.value = (await drain()).filter(value => value.type === 'click');
    assert.equal(row.value.length, 1);
    assert.equal(row.value[0].constructor, 'PointerEvent');
    assert.equal(row.value[0].pointerId, -1);
    assert.equal(row.value[0].trusted, true);
    for (const key of ['client', 'screen', 'offset']) assert.deepEqual(row.value[0][key], [0, 0]);
  });

  await test('keyboard-prevent-default-stops-editing', async row => {
    await sut.evaluate(`(()=>{const input=document.getElementById('field');input.focus();input.value='';input.addEventListener('keydown',e=>e.preventDefault(),{once:true});inputLog=[]})()`);
    await sut.send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'x', code: 'KeyX', text: 'x', windowsVirtualKeyCode: 88 });
    await sut.send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'x', code: 'KeyX', windowsVirtualKeyCode: 88 });
    row.value = { text: await sut.evaluate(`document.getElementById('field').value`), events: (await drain()).filter(value => value.keyboard) };
    assert.equal(row.value.text, '');
    assert.deepEqual(row.value.events.map(value => value.type), ['keydown', 'keyup']);
    for (const value of row.value.events) shape(value);
  });

  await test('space-keyup-cancel-prevents-button-click', async row => {
    await sut.evaluate(`(()=>{const button=document.getElementById('target');button.focus();globalThis.spaceUp=null;button.addEventListener('keyup',e=>{if(e.key===' '){e.preventDefault();spaceUp={cancelable:e.cancelable,prevented:e.defaultPrevented}}},{once:true});inputLog=[]})()`);
    await sut.send('Input.dispatchKeyEvent', { type: 'keyDown', key: ' ', code: 'Space', text: ' ', windowsVirtualKeyCode: 32 });
    const before = (await drain()).filter(value => value.type === 'click');
    await sut.send('Input.dispatchKeyEvent', { type: 'keyUp', key: ' ', code: 'Space', windowsVirtualKeyCode: 32 });
    row.value = { before, after: (await drain()).filter(value => value.type === 'click'), up: await sut.evaluate('spaceUp') };
    assert.equal(row.value.before.length, 0);
    assert.deepEqual(row.value.up, { cancelable: true, prevented: true });
    assert.equal(row.value.after.length, 0);
  });

  await test('native-range-factory-ignores-public-constructor', async row => {
    try {
      row.value = { setup: await sut.evaluate(`(()=>{globalThis.rangeCtor=Range;globalThis.rangeCalls=0;globalThis.Range=function(){rangeCalls++;throw new Error('public Range must not run')};const text=document.getElementById('target').firstChild;const range=document.createRange();range.setStart(text,0);range.setEnd(text,1);const clone=range.cloneRange();const selection=getSelection();selection.removeAllRanges();selection.collapse(text,1);return {calls:rangeCalls,range:range instanceof rangeCtor,clone:clone instanceof rangeCtor,selected:selection.getRangeAt(0) instanceof rangeCtor}})()`) };
      await mouse('mouseMoved', point.x + 12, point.y + 5);
      await mouse('mousePressed', point.x + 12, point.y + 5, 1, 1);
      await mouse('mouseReleased', point.x + 12, point.y + 5, 0, 1);
      row.value.after = await sut.evaluate('({calls:rangeCalls,count:getSelection().rangeCount,range:getSelection().getRangeAt(0) instanceof rangeCtor})');
      assert.deepEqual(row.value.setup, { calls: 0, range: true, clone: true, selected: true });
      assert.deepEqual(row.value.after, { calls: 0, count: 1, range: true });
    } finally { await sut.evaluate('if(globalThis.rangeCtor)globalThis.Range=rangeCtor'); }
  });

  await test('huaibao-trajectory-dispatches-target-boundaries', async row => {
    const before = await sut.evaluate(`(()=>{for(let i=0;i<3;i++){const node=document.createElement('div');node.id='track-'+i;node.style.cssText='position:absolute;top:800px;left:'+(500+i*100)+'px;width:80px;height:80px';document.body.appendChild(node)}inputLog=[];return document.activeElement?.id})()`);
    await sut.evaluate(`huaibao.input.mouseMove([{x:520,y:220,timeOffsetMs:0},{x:620,y:220,timeOffsetMs:10},{x:720,y:220,timeOffsetMs:20}])`);
    row.value = { events: (await drain()).filter(value => value.target?.startsWith('track-')), before, after: await sut.evaluate('document.activeElement?.id') };
    const events = row.value.events;
    const targets = ['track-0', 'track-1', 'track-2'];
    assert.deepEqual(events.filter(value => value.type === 'mousemove').map(value => value.target), targets);
    assert.deepEqual(events.filter(value => value.type === 'pointermove').map(value => value.target), targets);
    assert.deepEqual(events.filter(value => value.type === 'mouseenter').map(value => value.target), targets);
    assert.deepEqual(events.filter(value => value.type === 'mouseleave').map(value => value.target), targets.slice(0, 2));
    assert(events.every(value => value.trusted && value.view));
    assert(events.every(value => !['mousedown', 'mouseup', 'click'].includes(value.type)));
    for (let i = 1; i < targets.length; i++) {
      const out = events.findIndex(value => value.type === 'mouseout' && value.target === targets[i - 1]);
      const enter = events.findIndex(value => value.type === 'mouseenter' && value.target === targets[i]);
      const move = events.findIndex(value => value.type === 'mousemove' && value.target === targets[i]);
      assert(out >= 0 && out < enter && enter < move, 'boundary events must precede movement on the new target');
    }
    assert.equal(row.value.after, before, 'movement alone must not change focus');
  });
} finally {
  await sut?.close();
  server.closeAllConnections();
  await new Promise(done => server.close(done));
}
const result = { collectedAt: new Date().toISOString(), sut: sut?.metadata, layout, url, oracle: { kind: 'Codex browser', status: 'blocked', reason: '本会话无可调用浏览器采集入口，不能以Moli自己充当oracle' }, passed: rows.filter(row => !row.failure).length, failed: rows.filter(row => row.failure).length, tests: rows, commands: sut?.commands };
await writeFile(output, JSON.stringify(result, null, 2));
console.log(JSON.stringify({ passed: result.passed, failed: result.failed, failures: rows.filter(row => row.failure).map(row => ({ name: row.name, message: row.failure.message })) }));
assert.equal(result.failed, 0, 'native input regression failures');
