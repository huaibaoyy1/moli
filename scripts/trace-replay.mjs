/**
 * 从开发版日志还原网页真正做过的浏览器操作，写成一段可读的 JS，拿到 Chrome 里直接运行。
 *
 *   node scripts/trace-replay.mjs <moli-steps-*.jsonl> --script app.js -o replay.js
 *
 *   --script app.js     只还原这个脚本发起的操作；`eval` 的代码写 `eval#编号`
 *   --only Canvas       只还原接口名包含这段文字的操作，以及它们依赖的对象
 *   -o 文件             写到文件；省略时输出到屏幕
 *
 * 混淆脚本怎么算出参数都不影响结果：还原的是最终传给浏览器的值。每个读到的值旁边写着 Moli 当时的结果，
 * 在 Chrome 里运行后自动列出不一致的项。日志里没有的内容标为“缺失”并跳过，不猜测。
 */
import {writeFileSync} from 'node:fs';
import {pathToFileURL} from 'node:url';
import {rows} from './trace-lib.mjs';

/** 解析命令行；未知参数直接报错。 */
export function parseArgs(argv) {
  const files = [], options = {}, names = {'--script': 'script', '--only': 'only', '-o': 'out'};
  for (let i = 0; i < argv.length; i++) {
    if (!argv[i].startsWith('-')) { files.push(argv[i]); continue; }
    if (!names[argv[i]] || argv[i + 1] === undefined) throw Error(`未知或缺少取值的参数：${argv[i]}`);
    options[names[argv[i]]] = argv[++i];
  }
  return {files, options};
}

/** 参数内容不在日志里；带上原因，由调用处写成注释。 */
class Missing extends Error {}

const TYPED = {Int8Array: 1, Uint8Array: 1, Uint8ClampedArray: 1, Int16Array: 2, Uint16Array: 2, Float16Array: 2, Int32Array: 4, Uint32Array: 4, Float32Array: 4, Float64Array: 8, BigInt64Array: 8, BigUint64Array: 8};
/** 每个页面只有一个、日志里通常没有创建过程的对象。 */
const SINGLE = {Window: 'window', HTMLDocument: 'document', Navigator: 'navigator', Location: 'location', Screen: 'screen', History: 'history', Performance: 'performance', Crypto: 'crypto', DedicatedWorkerGlobalScope: 'self', WorkerNavigator: 'navigator'};
/** 变量名用习惯叫法。 */
const NICK = {CanvasRenderingContext2D: 'ctx', OffscreenCanvasRenderingContext2D: 'ctx', WebGLRenderingContext: 'gl', WebGL2RenderingContext: 'gl', HTMLCanvasElement: 'canvas', OfflineAudioContext: 'audio', AudioContext: 'audio', CSSStyleDeclaration: 'style'};
/** 把结果写进传入数组的接口。`getRandomValues` 每次都不同，不核对。 */
const FILLS = /^(readPixels|get(Float|Byte)\w*Data|copyFromChannel|getBufferSubData)$/;
/** 会离开当前页面，还原时只留注释。 */
const LEAVES = /^(Location\.(href|assign|replace|reload|hash|host|hostname|pathname|port|protocol|search)|Window\.(close|location|open|print|stop)|History\.(back|forward|go)|Document\.(open|close|location|write|writeln)|HTMLFormElement\.(submit|requestSubmit))$/;

const objectOf = text => { const found = /^@(\d+) ([^]*)$/.exec(text ?? ''); if (!found) return null; return {id: Number(found[1]), type: found[2].replace(/\(\d+ bytes [^]*$/, '').replace(/\((\d+)\)$/, '').replace(/: [^]*$/, ''), bytes: /\((\d+) bytes #[0-9a-f]+\)/.exec(found[2])?.[0], length: Number(/^Array\((\d+)\)$/.exec(found[2])?.[1])}; };
const member = (base, name) => /^[A-Za-z_$][\w$]*$/.test(name) ? `${base}.${name}` : `${base}[${/^\d+$/.test(name) ? name : JSON.stringify(name)}]`;
const quote = text => JSON.stringify(text).replace(/\u2028/g, '\\u2028').replace(/\u2029/g, '\\u2029').replace(/<\/(script)/gi, '<\\/$1');

/** 把日志记录逐条变成代码。先喂完所有记录，再调用 finish 取结果。 */
export class Replay {
  constructor(options = {}) {
    this.options = options; this.ops = []; this.names = new Map(); this.counters = {}; this.data = new Map(); this.bytes = new Map(); this.origins = new Map(); this.functions = new Map(); this.places = new Map(); this.waiting = new Map(); this.contents = new Map(); this.singles = new Set(); this.missing = []; this.last = '';
  }

  name(type) { let base = NICK[type] ?? (type.replace(/^(HTML|SVG)(?=\w+Element$)/, '').replace(/Element$/, '') || type); base = base.replace(/^[A-Z]+(?=[A-Z][a-z]|$|\d)/, text => text.toLowerCase()).replace(/^[A-Z]/, text => text.toLowerCase()).replace(/[^\w$]/g, ''); base ||= 'object'; const count = this.counters[base] = (this.counters[base] ?? 0) + 1; return base + count; }

  /** 对象对应的变量名。来历不明时按“属性读取、回调参数、异步结果”依次找来源，都没有才算缺失。 */
  variable(object, uses) {
    uses.add(object.id); const known = this.names.get(object.id); if (known) return known;
    const origin = this.origins.get(object.id);
    if (origin) {
      this.origins.delete(object.id); // 防止互相引用时死循环
      const inner = new Set(), code = origin.code(inner), name = this.name(object.type); this.names.set(object.id, name);
      this.ops.push({code: `const ${name} = ${code};`, uses: inner, makes: object.id, about: object.type}); return name;
    }
    const single = SINGLE[object.type]; if (single && !this.singles.has(object.type)) { this.singles.add(object.type); this.names.set(object.id, single); return single; }
    throw new Missing(`不知道 ${object.type} 对象是怎么来的`);
  }

  /** 字节内容写成数组；太长时用十六进制，免得一行几十万字。 */
  buffer(type, label) {
    const hex = this.bytes.get(label); if (hex === undefined) throw new Missing(`${type} 的内容不在日志里`);
    const bytes = Buffer.from(hex, 'hex'), size = TYPED[type], raw = `fromHex('${hex}')`; if (type === 'ArrayBuffer') return `${raw}.buffer`; if (type === 'DataView') return `new DataView(${raw}.buffer)`; if (!size) throw new Missing(`不认识的数组类型 ${type}`);
    if (!hex || /^0+$/.test(hex)) return `new ${type}(${bytes.length / size})`;
    if (bytes.length / size > 256 || type === 'Float16Array') return `new ${type}(${raw}.buffer)`;
    const Type = globalThis[type], copy = new Uint8Array(bytes); return `new ${type}([${Array.from(new Type(copy.buffer), value => typeof value === 'bigint' ? value + 'n' : Object.is(value, -0) ? '-0' : String(value)).join(', ')}])`;
  }

  /** 把日志里的一个值写成 JS 表达式。 */
  value(text, uses, depth = 0) {
    if (text === undefined || text === 'undefined') return 'undefined'; if (depth > 6) throw new Missing('对象嵌套太深');
    if (text[0] === '"') { if (!/…" \(\d+ chars #[0-9a-f]+\)$/.test(text)) return quote(text.slice(1, -1)); const full = this.data.get(text); if (full === undefined) throw new Missing('长文字的内容不在日志里'); return quote(full); }
    if (text[0] !== '@') { if (text.startsWith('Symbol(')) { const known = /^Symbol\((Symbol\.\w+)\)$/.exec(text); if (known) return known[1]; throw new Missing(text); } if (/^(-?[\d.]|true$|false$|null$|NaN$|-?Infinity$)/.test(text)) return text; throw new Missing(text); }
    const object = objectOf(text), known = this.names.get(object.id);
    if (object.type.startsWith('function')) { if (known) { uses.add(object.id); return known; } return this.callback(object); }
    if (TYPED[object.type] || object.type === 'ArrayBuffer' || object.type === 'DataView') {
      // 同一个数组可能先后传给几个接口，内容也会变，所以要用同一个变量。
      const expression = known && this.contents.get(object.id) === object.bytes ? null : this.buffer(object.type, object.bytes); this.contents.set(object.id, object.bytes); uses.add(object.id);
      if (!known) { const name = this.name(object.type); this.names.set(object.id, name); this.ops.push({code: `const ${name} = ${expression};`, uses: new Set(), makes: object.id, about: object.type}); return name; }
      if (expression) { if (!TYPED[object.type]) throw new Missing(`${object.type} 的内容被脚本改过`); this.ops.push({code: `${known}.set(${expression});`, uses: new Set([object.id]), changes: object.id, about: object.type}); }
      return known;
    }
    if (known) { this.pixels(object, known, uses); uses.add(object.id); return known; }
    const props = this.data.get('@' + object.id);
    if (object.type === 'Array' || object.type === 'Object') {
      if (this.origins.has(object.id)) return this.variable(object, uses);
      if (!props) { if (object.type === 'Array' && object.length === 0) return '[]'; throw new Missing(`${object.type} 的内容不在日志里`); }
      if (props.truncated) throw new Missing('数组太长，日志没有存全');
      const entries = Object.entries(props.props);
      if (object.type === 'Array') return `[${entries.map(([, item]) => this.value(item, uses, depth + 1)).join(', ')}]`;
      return `{${entries.map(([key, item]) => `${/^[A-Za-z_$][\w$]*$/.test(key) ? key : quote(key)}: ${this.value(item, uses, depth + 1)}`).join(', ')}}`;
    }
    return this.variable(object, uses);
  }

  /** 像素被脚本改过时，在使用前把改后的像素写回去。 */
  pixels(object, name, uses) { if (object.type !== 'ImageData') return; const data = objectOf(this.data.get('@' + object.id)?.props.data); if (!data?.bytes || this.contents.get(object.id) === data.bytes) return; this.contents.set(object.id, data.bytes); this.ops.push({code: `${name}.data.set(${this.buffer(data.type, data.bytes)});`, uses: new Set([object.id]), changes: object.id, about: 'ImageData'}); }

  /** 网页传进来的函数换成一个只记录参数的函数；之后用到它收到的对象时，再等它被调用。 */
  callback(object) {
    const at = this.functions.get(object.id); if (!at) throw new Missing('传入的函数不是网页写的');
    const name = this.name('callback'); this.names.set(object.id, name); const callback = {id: object.id, name, calls: 0}; this.places.set(at, callback);
    this.ops.push({code: `const ${name} = makeCallback();`, uses: new Set(), makes: object.id, about: 'callback'}); return name;
  }

  /** 记下对象是从哪里得到的，等用到时才写成代码。 */
  origin(text, code) { const object = objectOf(text); if (!object || object.type.startsWith('function') || this.names.has(object.id) || this.origins.has(object.id) || SINGLE[object.type] === 'window') return; this.origins.set(object.id, {code}); }

  /** 处理一条日志。 */
  add(row) {
    switch (row.k) {
      case 'data':
        if (row.filled) { // 接口把结果写进了网页传入的数组，例如 readPixels；随机数每次都不同，不核对
          const id = Number(row.ref.slice(1)), name = this.names.get(id); this.contents.set(id, row.filled);
          if (name && !/getRandomValues$/.test(this.last)) this.filled(id, row.filled);
        } else if (row.at) this.functions.set(Number(row.ref.slice(1)), row.at); else if (row.hex !== undefined) this.bytes.set(row.ref, row.hex); else if (row.text !== undefined) this.data.set(row.ref, row.text); else if (row.props) this.data.set(row.ref, row);
        return;
      case 'settled': { const id = Number(row.ref.slice(1)), name = this.names.get(id), value = objectOf(row.value);
        // 结果是对象时，等网页真的用到它再还原；其余直接核对。
        if (name && (row.error !== undefined || !value || value.bytes)) this.ops.push({code: `check(${quote(`await ${name}`)}, await settle(${name}), ${quote(row.error !== undefined ? /^@\d+ (\w+: [^]*)$/.exec(row.error)?.[1] ?? row.error : value?.bytes ?? row.value)});`, uses: new Set([id]), about: 'Promise'});
        if (row.value) this.origin(row.value, uses => { const name = this.names.get(id); if (!name) throw new Missing('产生它的 Promise 没有还原'); uses.add(id); return `await ${name}`; }); return; }
      case 'enter': {
        const callback = this.places.get(row.at); if (!callback) return; const call = callback.calls++;
        (row.args ?? []).forEach((arg, index) => this.origin(arg, uses => { uses.add(callback.id); return `(await ${callback.name}.call_(${call}))[${index}]`; }));
        return;
      }
      case 'step': // 从集合、事件等对象上取出来的子对象
        if (/^Get(Named|Keyed)Property/.test(row.op) && row.out?.[0] === '@') { const from = objectOf(row.in?.[0]), key = row.op.startsWith('GetNamed') ? row.name : /^"([^]*)"$/.exec(row.in?.[1])?.[1] ?? row.in?.[1]; if (from && key !== undefined && !from.type.startsWith('function') && (this.names.has(from.id) || this.origins.has(from.id)) && !['Array', 'Object'].includes(from.type)) this.origin(row.out, uses => member(this.variable(from, uses), key)); }
        return;
      case 'native': return this.native(row);
    }
  }

  /** 核对刚执行的接口写进数组的内容；同一次调用再次报告时以后一次为准。 */
  filled(id, bytes) {
    const name = this.names.get(id), last = this.ops.at(-1), code = `check(${quote(`${name}（${this.last} 写入后）`)}, () => ${name}, ${quote(bytes)});`;
    if (last?.fills === id) last.code = code; else this.ops.push({code, uses: new Set([id]), changes: id, fills: id, about: this.last});
  }

  native(row) {
    if (row.internal) { // Moli 内部顺带的调用不是网页写的，只借它知道像素的初始内容
      if (row.operation === 'ImageData.constructor') { const made = objectOf(row.receiver), data = objectOf(row.args[0]); if (made && data?.bytes) this.contents.set(made.id, data.bytes); }
      return;
    }
    if (!row.source || row.event !== 'call' || this.options.script && !row.source.includes(this.options.script)) return;
    this.last = row.operation; const dot = row.operation.indexOf('.'), type = dot < 0 ? '' : row.operation.slice(0, dot), key = row.operation.slice(dot + 1), access = row.access || (/_setter/.test(row.callback) ? 'set' : /_getter/.test(row.callback) ? 'get' : 'call');
    const uses = new Set(), op = {uses, about: row.operation, type}, receiver = objectOf(row.receiver), result = objectOf(row.result);
    // 报错文字在抛出它的那一步已经核对过。
    if (receiver?.type === 'DOMException' && !this.names.has(receiver.id) && !this.origins.has(receiver.id)) return;
    try {
      let code; const args = () => row.args.map(arg => this.value(arg, uses)).join(', ');
      if (access === 'construct') { const named = /(image|audio|option)_constructor/.exec(row.callback ?? '')?.[1]; code = `new ${named ? named[0].toUpperCase() + named.slice(1) : type}(${args()})`; if (!row.receiver.startsWith('@')) code = code.slice(4); }
      else if (access === 'static') code = `${type}.${key}(${args()})`;
      else {
        if (!receiver) throw new Missing(`调用对象是 ${row.receiver}`);
        const base = this.variable(receiver, uses), property = row.operation.endsWith('[]') ? member(base, row.args[0].replace(/^"([^]*)"$/, '$1')) : base === 'window' || base === 'self' ? key : member(base, key);
        if (access === 'set') { op.changes = receiver.id; code = `${property} = ${this.value(row.args.at(-1), uses)}`; }
        else if (access === 'delete') { op.changes = receiver.id; code = `delete ${property}`; }
        else if (access === 'get') code = property;
        else { op.changes = receiver.id; code = `${property}(${args()})`; }
      }
      if (LEAVES.test(row.operation) && access !== 'get') { this.ops.push({...op, code: `// 会离开当前页面，未执行：${code}`}); return; }
      if (row.error !== undefined) op.code = `check(${quote(code)}, () => ${code}, ${quote(row.error)});`;
      else if (result && access !== 'set') {
        if (this.names.has(result.id)) { if (access === 'get' || access === 'construct') return; op.code = `${code};`; }
        else if (['Array', 'Object'].includes(result.type) || result.type.startsWith('function')) { op.code = `${code};`; if (!result.type.startsWith('function')) { op.makes = result.id; const name = this.name(result.type === 'Array' ? 'list' : 'info'); this.names.set(result.id, name); op.code = `const ${name} = ${code};`; const items = this.data.get('@' + result.id); if (items?.props && Object.values(items.props).every(item => item[0] !== '@' && item[0] !== '<')) op.after = `check(${quote(code)}, () => ${name}, ${quote(this.flat(items))});`; } }
        else { const single = access === 'get' && SINGLE[result.type]; if (single && !this.singles.has(result.type)) { this.singles.add(result.type); this.names.set(result.id, single); return; } op.makes = result.id; const name = this.name(result.type); this.names.set(result.id, name); this.origins.delete(result.id); op.code = `const ${name} = ${code};`; if (result.bytes) { this.contents.set(result.id, result.bytes); op.after = `check(${quote(code)}, () => ${name}, ${quote(result.bytes)});`; } const pixels = result.type === 'ImageData' && objectOf(this.data.get('@' + result.id)?.props.data)?.bytes; if (pixels) { this.contents.set(result.id, pixels); op.after = `check(${quote(code)}, () => ${name}.data, ${quote(pixels)});`; } }
      } else if (row.result === 'undefined' && access !== 'get') op.code = `${code};`;
      else if (access === 'set') op.code = `${code};`;
      else op.code = `check(${quote(code)}, () => ${code}, ${quote(row.result ?? 'undefined')});`;
    } catch (error) { if (!(error instanceof Missing)) throw error; op.code = `// 缺失：${row.operation}(${row.args.join(', ').replace(/\s+/g, ' ').slice(0, 160)}) —— ${error.message}`; op.lost = true; this.missing.push(row.operation); }
    // 循环里重复读同一个值，写一次就够；中间有别的操作时可能变化，照写。
    if (access === 'get' && this.ops.at(-1)?.code === op.code) return;
    this.ops.push(op);
    // 数组没有变化时日志不会再写一条，但 Chrome 可能写了内容，所以照样核对。
    if (FILLS.test(key) && !op.lost) for (const arg of row.args ?? []) { const object = objectOf(arg); if (object?.bytes && this.names.has(object.id)) this.filled(object.id, object.bytes); }
    if (op.after) this.ops.push({...op, code: op.after, makes: undefined, uses: new Set([...uses, result.id])});
  }

  flat(items) { return items.type === 'Array' ? `[${Object.values(items.props).join(', ')}]` : `{${Object.entries(items.props).map(([key, item]) => `${key}: ${item}`).join(', ')}}`; }

  /** 按 --only 选出相关操作：匹配的操作，加上它们用到的对象的创建和修改。 */
  select() {
    const only = this.options.only; if (!only) return this.ops; const shared = new Set([...this.names].filter(([, name]) => Object.values(SINGLE).includes(name)).map(([id]) => id)), needed = new Set(), chosen = new Set();
    for (let grew = true; grew;) { grew = false; for (const op of this.ops) if (!chosen.has(op) && (op.about.includes(only) || needed.has(op.makes) || needed.has(op.changes))) { chosen.add(op); grew = true; for (const id of [...op.uses, op.makes]) if (id !== undefined && !shared.has(id)) needed.add(id); } }
    return this.ops.filter(op => chosen.has(op));
  }

  /** 生成完整脚本。 */
  finish(origin = '') {
    const ops = this.select(), lost = ops.filter(op => op.lost).length, checks = ops.filter(op => op.code.startsWith('check(')).length;
    return {total: ops.length, lost, checks, code: `// 由 scripts/trace-replay.mjs 从 Moli 日志还原${origin ? `：${origin}` : ''}
// ${ops.length} 步操作，核对 ${checks} 个值，缺失 ${lost} 步${lost ? '（搜索“缺失”查看）' : ''}。在 Chrome 控制台粘贴运行，或用 scripts/chrome-diff/replay.cjs 自动运行。
globalThis.replayDone = (async () => {
${RUNTIME}
${ops.map(op => op.code).join('\n')}

return finish();
})();
`};
  }
}

/** 随还原脚本一起运行的辅助函数；值的写法与日志一致，才能直接比较。 */
const RUNTIME = `const results = [];
const fromHex = hex => Uint8Array.from(hex.match(/../g) ?? [], pair => parseInt(pair, 16));
const hash = bytes => { let value = 2166136261; for (let i = 0; i < bytes.length && i < 1048576; i++) value = Math.imul(value ^ bytes[i], 16777619); return '#' + (value >>> 0).toString(16).padStart(8, '0'); };
const describe = value => {
  if (typeof value === 'string') { if (value.length <= 200) return '"' + value + '"'; const bytes = new TextEncoder().encode(value); return '"' + new TextDecoder().decode(bytes.slice(0, 120)).replace(/\\ufffd$/, '') + '…" (' + value.length + ' chars ' + hash(bytes) + ')'; }
  if (typeof value === 'bigint') return value + 'n';
  if (Object.is(value, -0)) return '-0';
  if (value instanceof ArrayBuffer || ArrayBuffer.isView(value)) { const bytes = value instanceof ArrayBuffer ? new Uint8Array(value) : new Uint8Array(value.buffer, value.byteOffset, value.byteLength); return '(' + bytes.length + ' bytes ' + hash(bytes) + ')'; }
  if (Array.isArray(value)) return '[' + value.map(describe).join(', ') + ']';
  if (value && typeof value === 'object' && Object.getPrototypeOf(value) === Object.prototype) return '{' + Object.entries(value).map(([key, item]) => key + ': ' + describe(item)).join(', ') + '}';
  return value !== null && ['object', 'function'].includes(typeof value) ? Object.prototype.toString.call(value) : String(value);
};
const check = (what, read, moli) => { let here; try { here = describe(read()); } catch (error) { here = error?.name + ': ' + error?.message; } results.push({操作: what, 这里: here, Moli: moli, 一致: here === moli}); };
const settle = promise => promise.then(value => () => value, error => () => { throw error; });
const makeCallback = () => { const calls = [], waiting = []; const callback = (...args) => { calls.push(args); waiting.splice(0).forEach(wake => wake()); }; callback.call_ = async index => { const end = Date.now() + 10000; while (calls.length <= index) { if (Date.now() > end) throw Error('回调等了 10 秒没有触发'); await new Promise(wake => { waiting.push(wake); setTimeout(wake, 200); }); } return calls[index]; }; return callback; };
const finish = () => { const different = results.filter(item => !item.一致); console.log('核对 ' + results.length + ' 个值，不一致 ' + different.length + ' 个'); if (different.length) console.table(different, ['操作', '这里', 'Moli']); return results; };
`;

async function main() {
  const {files, options} = parseArgs(process.argv.slice(2)); if (files.length !== 1) { console.error('用法见文件头'); process.exit(2); }
  const replay = new Replay(options); for await (const row of rows(files[0])) replay.add(row);
  const {code, total, lost, checks} = replay.finish(options.script); if (options.out) writeFileSync(options.out, code); else process.stdout.write(code);
  console.error(`还原 ${total} 步操作，核对 ${checks} 个值，缺失 ${lost} 步`);
}
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await main();
