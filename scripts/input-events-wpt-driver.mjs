import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

/** 连接指定自建Moli会话；@param {string} url WebSocket地址；@param {number} timeoutMs 墙钟上限；@returns {Promise<object>} 命令句柄；@throws {Error} 连接或协议失败，不自动发现浏览器。 */
async function connect(url, timeoutMs) {
  if (new URL(url).pathname !== '/devtools/browser/moli-browser') throw new Error('Only the self-built Moli SUT is allowed');
  const socket = new WebSocket(url);
  const pending = new Map(); let nextId = 0;
  socket.addEventListener('message', event => {
    const reply = JSON.parse(event.data); const waiter = pending.get(reply.id);
    if (!waiter) return;
    pending.delete(reply.id); clearTimeout(waiter.timer);
    if (reply.error) waiter.reject(new Error(`${waiter.method}: ${JSON.stringify(reply.error)}`));
    else waiter.resolve(reply.result ?? {});
  });
  const fail = error => { for (const waiter of pending.values()) { clearTimeout(waiter.timer); waiter.reject(error); } pending.clear(); };
  socket.addEventListener('close', () => fail(new Error('Moli CDP disconnected')));
  socket.addEventListener('error', () => fail(new Error('Moli CDP socket error')));
  await new Promise((resolve, reject) => {
    const timer = setTimeout(() => { socket.close(); reject(new Error('Moli CDP open timeout')); }, timeoutMs);
    socket.addEventListener('open', () => { clearTimeout(timer); resolve(); }, { once: true });
    socket.addEventListener('error', () => { clearTimeout(timer); reject(new Error('Moli CDP connection failed')); }, { once: true });
  });
  return {
    send(method, params, sessionId) {
      return new Promise((resolve, reject) => {
        const id = ++nextId;
        const timer = setTimeout(() => { pending.delete(id); reject(new Error(`${method} timeout`)); }, timeoutMs);
        pending.set(id, { resolve, reject, timer, method });
        try { socket.send(JSON.stringify({ id, method, params, ...(sessionId ? { sessionId } : {}) })); }
        catch (error) { clearTimeout(timer); pending.delete(id); reject(error); }
      });
    },
    close() { fail(new Error('Moli session closed')); socket.close(); },
  };
}

/** 启动独立Moli SUT；@param {object} options EXE、真实layout、代理及命令超时；@returns {Promise<object>} Page命令/evaluate/navigate/close句柄；@throws {Error} 产物缺失或启动失败，只结束本函数自建进程。 */
export async function startMoli({ exe = path.join(root, 'target/quick-dev', process.platform === 'win32' ? 'moli.exe' : 'moli'), layout = true, proxy = null, timeoutMs = 10000 } = {}) {
  exe = path.resolve(exe);
  if (!fs.existsSync(exe) || !/^moli(?:\.exe)?$/i.test(path.basename(exe))) throw new Error(`Missing or non-Moli executable: ${exe}`);
  const args = ['serve', '--host', '127.0.0.1', '--port', '0', '--resource', ...(layout ? ['--layout'] : []), ...(proxy ? ['--http-proxy', proxy] : [])];
  const child = spawn(exe, args, { cwd: root, windowsHide: true, stdio: ['ignore', 'pipe', 'pipe'], env: { ...process.env, NO_COLOR: '1', HTTP_PROXY: '', HTTPS_PROXY: '', ALL_PROXY: '', http_proxy: '', https_proxy: '', all_proxy: '', NO_PROXY: '', no_proxy: '' } });
  const logs = []; const commands = []; let cdp, targetId, closed = false;
  const close = async () => {
    if (closed) return;
    closed = true;
    if (cdp && targetId) await cdp.send('Target.closeTarget', { targetId }).catch(() => {});
    cdp?.close();
    if (child.exitCode === null && child.signalCode === null) {
      child.kill();
      await new Promise(resolve => { const timer = setTimeout(() => { child.kill('SIGKILL'); resolve(); }, 2000); child.once('exit', () => { clearTimeout(timer); resolve(); }); });
    }
  };
  try {
    const endpoint = await new Promise((resolve, reject) => {
      const timer = setTimeout(() => reject(new Error(`Moli serve startup timeout: ${logs.slice(-8).join(' | ')}`)), timeoutMs);
      const consume = data => {
        const text = data.toString('utf8').replace(/\u001b\[[0-?]*[ -/]*[@-~]/g, ''); logs.push(text); if (logs.length > 100) logs.shift();
        const match = text.match(/(?:cdp|protocol) server listening[^\n]*addr=127\.0\.0\.1:(\d+)/);
        if (match) { clearTimeout(timer); resolve(`http://127.0.0.1:${match[1]}`); }
      };
      child.stdout.on('data', consume); child.stderr.on('data', consume);
      child.once('error', error => { clearTimeout(timer); reject(error); });
      child.once('exit', code => { clearTimeout(timer); reject(new Error(`Moli exited before readiness (${code}): ${logs.join('')}`)); });
    });
    const version = await (await fetch(`${endpoint}/json/version`, { signal: AbortSignal.timeout(timeoutMs) })).json();
    cdp = await connect(version.webSocketDebuggerUrl, timeoutMs);
    ({ targetId } = await cdp.send('Target.createTarget', { url: 'about:blank' }));
    const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
    const send = async (method, params = {}) => {
      const record = { method, params, startedAt: Date.now() }; commands.push(record);
      try { const result = await cdp.send(method, params, sessionId); record.success = true; return result; }
      catch (error) { record.error = String(error); throw error; }
      finally { record.durationMs = Date.now() - record.startedAt; }
    };
    await send('Page.enable'); await send('Runtime.enable');
    return {
      send, commands, close,
      metadata: { kind: 'self-built Moli EXE SUT', exe, sha256: createHash('sha256').update(fs.readFileSync(exe)).digest('hex'), args, pid: child.pid, endpoint, version, layout, proxy, get logs() { return logs; } },
      async evaluate(source) {
        const result = await send('Runtime.evaluate', { expression: source, returnByValue: true, awaitPromise: true });
        if (result.exceptionDetails) throw new Error(result.exceptionDetails.exception?.description || result.exceptionDetails.text || JSON.stringify(result.exceptionDetails));
        return result.result?.value;
      },
      async navigate(url) { return send('Page.navigate', { url }); },
    };
  } catch (error) { await close(); throw error; }
}

/** WPT vendor只传递动作及元素引用；不构造事件、不覆盖geometry，也不以dispatchEvent代替原生输入。 */
export const vendorSource = String.raw`
(function() {
  const elements = new Map();
  let nextId = 0;
  const context = [];
  let owner = window;
  while (owner !== owner.top) {
    context.unshift(Array.prototype.indexOf.call(owner.parent.frames, owner));
    owner = owner.parent;
  }
  window.__moliWptElement = id => elements.get(id);
  function serialize(value) {
    if (value && value.nodeType === 1) {
      const id = ++nextId;
      elements.set(id, value);
      return {element: id, context};
    }
    if (Array.isArray(value)) return value.map(serialize);
    if (value && typeof value === 'object') {
      const out = {};
      for (const key of Object.keys(value)) out[key] = serialize(value[key]);
      return out;
    }
    return value;
  }
  function call(action, params) {
    return fetch('/__moli_wpt_driver__', {method: 'POST', headers: {'Content-Type': 'application/json'}, body: JSON.stringify({action, params: serialize(params), context})})
      .then(response => response.json()).then(reply => { if (reply.error) throw new Error('Native driver infrastructure: ' + reply.error); return reply.result; });
  }
  Object.assign(window.test_driver_internal, {
    in_automation: true,
    click(element, coords) { return call('click', {element, coords}); },
    send_keys(element, keys) { return call('send_keys', {element, keys}); },
    action_sequence(actions, targetContext) {
      if (targetContext && targetContext !== window) return Promise.reject(new Error('Native driver infrastructure: explicit foreign context unsupported'));
      return call('actions', {actions});
    },
  });
})();
`;

const specialKeys = {
  '\uE003': ['Backspace', 'Backspace', 8], '\uE004': ['Tab', 'Tab', 9], '\uE006': ['Enter', 'Enter', 13], '\uE007': ['Enter', 'NumpadEnter', 13],
  '\uE008': ['Shift', 'ShiftLeft', 16, 8], '\uE009': ['Control', 'ControlLeft', 17, 2], '\uE00A': ['Alt', 'AltLeft', 18, 1], '\uE03D': ['Meta', 'MetaLeft', 91, 4],
  '\uE00C': ['Escape', 'Escape', 27], '\uE00D': [' ', 'Space', 32], '\uE00E': ['PageUp', 'PageUp', 33], '\uE00F': ['PageDown', 'PageDown', 34],
  '\uE010': ['End', 'End', 35], '\uE011': ['Home', 'Home', 36], '\uE012': ['ArrowLeft', 'ArrowLeft', 37], '\uE013': ['ArrowUp', 'ArrowUp', 38],
  '\uE014': ['ArrowRight', 'ArrowRight', 39], '\uE015': ['ArrowDown', 'ArrowDown', 40], '\uE016': ['Insert', 'Insert', 45], '\uE017': ['Delete', 'Delete', 46],
};

/** 将WebDriver键值映射到物理键；@param {string} value 单个码点；@returns {object} 原生键字段；@throws {Error} 尚未支持的特殊键，绝不伪造成功。 */
function keyInfo(value) {
  const special = specialKeys[value];
  if (special) return { key: special[0], code: special[1], windowsVirtualKeyCode: special[2], modifier: special[3] ?? 0 };
  if (value.codePointAt(0) >= 0xE000 && value.codePointAt(0) <= 0xF8FF) throw new Error(`Unsupported WebDriver key U+${value.codePointAt(0).toString(16)}`);
  const code = /^[a-z]$/i.test(value) ? `Key${value.toUpperCase()}` : /^\d$/.test(value) ? `Digit${value}` : value === ' ' ? 'Space' : '';
  return { key: value, code, windowsVirtualKeyCode: value.toUpperCase().charCodeAt(0), modifier: 0 };
}

/** 交付WPT动作到真实CDP Input；@param {object} sut startMoli句柄；@returns {function} 顺序请求处理器；未知动作拒绝并记录infra，不更改标准DOM事件。 */
export function createNativeDriver(sut) {
  const pointers = new Map(); const held = new Map(); const trace = [];
  let layoutInitialized = false;
  const ensureLayout = async () => {
    if (layoutInitialized) return;
    await sut.send('Page.getLayoutMetrics');
    const frames = await sut.evaluate(`(() => {const out=[];function walk(w,p){try{if(w.document.documentElement)out.push(p);for(let i=0;i<w.frames.length;i++)walk(w.frames[i],p.concat(i))}catch(error){}}walk(window,[]);return out})()`);
    for (const indexes of frames) {
      const owner = `window${indexes.map(i => `.frames[${i}]`).join('')}`;
      const remote = await sut.send('Runtime.evaluate', { expression: `${owner}.document.documentElement`, returnByValue: false });
      if (!remote.result?.objectId) continue;
      try { const box = await sut.send('DOM.getBoxModel', { objectId: remote.result.objectId }); trace.push({ kind: 'native-layout-initialization', frame: indexes, box }); }
      catch (error) { trace.push({ kind: 'native-layout-initialization', frame: indexes, error: String(error) }); }
      finally { await sut.send('Runtime.releaseObject', { objectId: remote.result.objectId }); }
    }
    layoutInitialized = true;
  };
  const modifiers = () => [...held.values()].reduce((bits, value) => bits | value.modifier, 0);
  const elementExpr = ref => `window${(ref.context ?? []).map(i => `.frames[${i}]`).join('')}.__moliWptElement(${JSON.stringify(ref.element)})`;
  const geometry = async ref => {
    const value = await sut.evaluate(`(() => { const e=${elementExpr(ref)}; if(!e)throw Error('Missing driver element'); const r=e.getBoundingClientRect(); let x=r.left,y=r.top,w=e.ownerDocument.defaultView; const local={left:r.left,top:r.top,width:r.width,height:r.height}; while(w!==w.top){const f=w.frameElement,b=f.getBoundingClientRect();x+=b.left+f.clientLeft;y+=b.top+f.clientTop;w=w.parent;} return {x,y,width:r.width,height:r.height,local,tag:e.tagName,id:e.id,viewport:[innerWidth,innerHeight],scroll:[scrollX,scrollY]}; })()`);
    trace.push({ kind: 'native-geometry', ref, value }); return value;
  };
  const focus = async ref => {
    const response = await sut.send('Runtime.evaluate', { expression: elementExpr(ref), returnByValue: false });
    if (!response.result?.objectId) throw new Error('Native focus target missing');
    try { await sut.send('DOM.focus', { objectId: response.result.objectId }); }
    finally { await sut.send('Runtime.releaseObject', { objectId: response.result.objectId }); }
  };
  const dispatchKey = async (value, down, source = 'keyboard') => {
    const info = keyInfo(value); const identity = `${source}:${value}`;
    const repeat = down && held.has(identity);
    if (down) held.set(identity, info); else held.delete(identity);
    const bits = modifiers();
    const params = { type: down ? 'keyDown' : 'keyUp', key: info.key, code: info.code, windowsVirtualKeyCode: info.windowsVirtualKeyCode, nativeVirtualKeyCode: info.windowsVirtualKeyCode, modifiers: bits, autoRepeat: repeat, location: info.code.startsWith('Numpad') ? 3 : info.modifier ? 1 : 0, isKeypad: info.code.startsWith('Numpad') };
    if (down && !info.modifier && !(bits & 7) && [...info.key].length === 1) params.text = info.key;
    await sut.send('Input.dispatchKeyEvent', params);
  };
  const pointer = async (source, action) => {
    const type = source.parameters?.pointerType ?? 'mouse';
    if (type !== 'mouse') throw new Error(`Unsupported native pointer type: ${type}`);
    let state = pointers.get(source.id);
    if (!state) { state = { x: 0, y: 0, buttons: 0, clickCount: 0, lastUp: 0, lastButton: -1 }; pointers.set(source.id, state); }
    const buttons = ['left', 'middle', 'right', 'back', 'forward']; const masks = [1, 4, 2, 8, 16];
    if (action.type === 'pointerMove') {
      const origin = action.origin ?? 'viewport'; let x = Number(action.x ?? 0), y = Number(action.y ?? 0);
      if (origin === 'pointer') { x += state.x; y += state.y; }
      else if (origin && typeof origin === 'object' && origin.element) { const r = await geometry(origin); x += r.x + r.width / 2; y += r.y + r.height / 2; }
      else if (origin !== 'viewport') throw new Error('Unsupported pointer origin');
      if (!Number.isFinite(x) || !Number.isFinite(y)) throw new Error('Invalid native pointer coordinates');
      state.x = x; state.y = y;
      await sut.send('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, modifiers: modifiers(), button: 'none', buttons: state.buttons, pointerType: 'mouse', force: state.buttons ? 0.5 : 0 });
    } else if (action.type === 'pointerDown' || action.type === 'pointerUp') {
      const button = action.button ?? 0; if (!buttons[button]) throw new Error('Unsupported native mouse button');
      const down = action.type === 'pointerDown';
      if (down) { state.clickCount = state.lastButton === button && Date.now() - state.lastUp < 500 && state.lastX === state.x && state.lastY === state.y ? state.clickCount + 1 : 1; state.buttons |= masks[button]; }
      else { state.buttons &= ~masks[button]; state.lastUp = Date.now(); state.lastButton = button; state.lastX = state.x; state.lastY = state.y; }
      await sut.send('Input.dispatchMouseEvent', { type: down ? 'mousePressed' : 'mouseReleased', x: state.x, y: state.y, button: buttons[button], buttons: state.buttons, modifiers: modifiers(), clickCount: state.clickCount, pointerType: 'mouse', force: down ? 0.5 : 0 });
    } else if (action.type !== 'pause') throw new Error(`Unsupported pointer action ${action.type}`);
  };
  const actions = async sources => {
    const ticks = Math.max(0, ...sources.map(source => source.actions.length));
    // 按tick交错所有输入源，避免先完整执行键盘再执行鼠标导致修饰状态被伪造。
    for (let tick = 0; tick < ticks; tick++) {
      let duration = 0;
      for (const source of sources) {
        const action = source.actions[tick]; if (!action) continue;
        duration = Math.max(duration, action.duration ?? 0);
        if (action.type === 'pause') continue;
        if (source.type === 'pointer') await pointer(source, action);
        else if (source.type === 'key' && ['keyDown', 'keyUp'].includes(action.type)) await dispatchKey(action.value, action.type === 'keyDown', source.id);
        else throw new Error(`Unsupported native action source/type: ${source.type}/${action.type}`);
      }
      await new Promise(resolve => setTimeout(resolve, duration));
    }
  };
  const handle = async request => {
    trace.push({ kind: 'request', request });
    await ensureLayout();
    const p = request.params;
    if (request.action === 'actions') return actions(p.actions);
    if (request.action === 'click') {
      const r = await geometry(p.element);
      return actions([{ type: 'pointer', id: 'webdriver-click', parameters: { pointerType: 'mouse' }, actions: [{ type: 'pointerMove', x: r.x + r.width / 2, y: r.y + r.height / 2, origin: 'viewport' }, { type: 'pointerDown', button: 0 }, { type: 'pointerUp', button: 0 }] }]);
    }
    if (request.action === 'send_keys') {
      await focus(p.element);
      const own = []; const pending = [];
      for (const value of p.keys) {
        if (value === '\uE000') { for (const key of own.splice(0).reverse()) pending.push(dispatchKey(key, false, 'send-keys')); continue; }
        const info = keyInfo(value); pending.push(dispatchKey(value, true, 'send-keys'));
        if (info.modifier) own.push(value); else pending.push(dispatchKey(value, false, 'send-keys'));
      }
      for (const value of own.reverse()) pending.push(dispatchKey(value, false, 'send-keys'));
      await Promise.all(pending);
      return;
    }
    throw new Error(`Unsupported native testdriver command: ${request.action}`);
  };
  handle.trace = trace;
  return handle;
}
