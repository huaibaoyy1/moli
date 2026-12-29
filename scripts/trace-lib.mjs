/** 日志工具共用部分：逐行读取，以及把 Moli 与 Chrome 两种写法统一成可比较的文字。 */
import {createReadStream, readdirSync, statSync} from 'node:fs';
import {join} from 'node:path';
import {createInterface} from 'node:readline';

/** 目录展开成其中的日志文件，文件原样返回。 */
export const expand = target => statSync(target).isDirectory() ? readdirSync(target).filter(name => /\.(jsonl|log|txt)$/.test(name)).sort().map(name => join(target, name)) : [target];

/** 逐行读取，几 GB 的文件也不会占满内存。 */
export async function* lines(file, encoding = 'utf8') {
  for await (const line of createInterface({input: createReadStream(file, {highWaterMark: 1 << 20, encoding}), crlfDelay: Infinity})) if (line) yield line;
}

/** 逐条读取 Moli 日志；坏行（例如进程被杀时写了一半）跳过。 */
export async function* rows(file) {
  for await (const line of lines(file)) { let row; try { row = JSON.parse(line); } catch { continue; } yield row; }
}

/** Chrome 把这些对象统称 Object。 */
const PLAIN = new Set(['Math', 'JSON', 'Intl', 'Reflect', 'Atomics', 'WebAssembly', 'console', 'CSS', 'global']);
/** Chrome 只写 6 位有效数字；整数两边都完整，照原值比较。 */
const number = value => String(Number.isInteger(value) && Math.abs(value) < 2 ** 53 ? value : Number(value.toPrecision(6))) + (Object.is(value, -0) ? '（负零）' : '');
/** 按 Chrome 日志的写法转义，双方比较转义后的文字。 */
const escape = text => { let out = ''; for (let i = 0; i < text.length; i++) { const c = text.charCodeAt(i); out += c === 10 ? '\\n' : c === 13 ? '\\r' : c === 92 ? '\\\\' : c < 32 || c > 126 ? '\\x' + c.toString(16).padStart(2, '0') : text[i]; } return out; };
/** 字符串按长度和开头比较；Moli 超过 200 字只留开头，Chrome 超过 1024 字只留长度。 */
const string = (length, escaped) => `文字[${length}] ${length > 1024 ? '' : length > 200 ? loosen(escaped).slice(0, 100) : escaped}`;
/** Chrome 偶尔把双字节字符截成低字节直接输出，所以比较时非 ASCII 字符只看低字节。 */
export function loosen(text) { return text.replace(/\\(?:\\|x([0-9a-f]{2,4}))/g, (all, hex) => { if (!hex) return all; const low = parseInt(hex, 16) & 255; return low > 31 && low < 127 ? String.fromCharCode(low) : '\\x' + low.toString(16).padStart(2, '0'); }); }

/** 统一 Moli 的一个值。 */
export function moliValue(text) {
  if (text === undefined) return '';
  if (text[0] === '"') { const cut = /^"([^]*)…" \((\d+) chars #[0-9a-f]+\)$/.exec(text), body = cut ? cut[1] : text.slice(1, -1); return string(cut ? Number(cut[2]) : body.length, escape(body)); }
  if (text[0] === '@') {
    const name = /^@\d+ ([^]*)$/.exec(text)?.[1] ?? '';
    if (/^function\b/.test(name)) return '函数';
    if (/^(Window|\w*WorkerGlobalScope)$/.test(name)) return '全局对象';
    const array = /^Array\((\d+)\)$/.exec(name); if (array) return `数组[${array[1]}]`;
    const type = name.replace(/ ?\(\d+ bytes [^]*$/, '').replace(/: [^]*$/, ''); return PLAIN.has(type) ? 'Object' : type;
  }
  if (/^-?\d+n$/.test(text)) return text;
  if (text.startsWith('Symbol(')) return '符号 ' + text.slice(7, -1);
  return text !== '' && !Number.isNaN(Number(text)) ? number(Number(text)) : text === 'NaN' ? 'NaN' : text;
}

/** 从 text 的 at 处读出 Chrome 的一个值，返回 [统一后的值, 结束位置]。 */
function chromeValue(text, at) {
  const small = /^-?\d+(?=, |\)|$)/.exec(text.slice(at, at + 24)); if (small) return [number(Number(small[0])), at + small[0].length];
  const found = /0x[0-9a-f]+ <(?:String\[(\d+)\]: )?/y; found.lastIndex = at; const head = found.exec(text);
  if (!head) { const end = text.indexOf(', ', at); return [text.slice(at, end < 0 ? text.length : end), end < 0 ? text.length : end]; }
  let i = found.lastIndex;
  if (head[1] !== undefined) {
    // 文字里的引号和括号不转义，要按长度数；数不准时退回去找后面像分隔符的位置。
    // 开头的几个字符说明 V8 怎么存这段文字，例如 u#、c"、>"，与内容无关。
    const quoted = /[^"#]{0,3}([#"])/y; quoted.lastIndex = i; const mark = quoted.exec(text); if (mark) i = quoted.lastIndex; const start = i;
    const tail = mark?.[1] === '"' ? '">' : '>', length = Number(head[1]);
    if (!text.startsWith('...<truncated>>', i)) {
      const unit = /\\x[0-9a-f]{2,4}|\\[nr\\]|[^]/y; let end = i;
      for (let n = 0; n < length && end < text.length; n++) { unit.lastIndex = end; if (!unit.test(text)) break; end = unit.lastIndex; }
      if (!text.startsWith(tail, end)) { const next = /"?>(?=, (?:0x|-?\d)|\) \{$|$)/g; next.lastIndex = start; end = next.exec(text)?.index ?? text.length; }
      return [string(length, text.slice(start, end).replace(/[\x80-\xff]/g, byte => '\\x' + byte.charCodeAt(0).toString(16))), end + tail.length];
    }
    return [string(length, ''), text.indexOf('>>', i) + (tail.length > 1 ? 4 : 2)];
  }
  // 其余是对象或特殊值，尖括号可能嵌套。
  let depth = 1, end = i; while (end < text.length && depth) { if (text[end] === '<') depth++; else if (text[end] === '>') depth--; end++; }
  const body = text.slice(i, end - 1), numeric = /^HeapNumber (\S+)/.exec(body);
  if (numeric) return [numeric[1] === 'nan' ? 'NaN' : numeric[1] === 'inf' ? 'Infinity' : numeric[1] === '-inf' ? '-Infinity' : number(Number(numeric[1])), end];
  const big = /^BigInt (\S+)/.exec(body); if (big) return [big[1] + 'n', end];
  if (body.startsWith('Symbol: ')) return ['符号 ' + body.slice(8), end];
  if (/^JS(Bound|Wrapped)?Function/.test(body)) return ['函数', end];
  if (body === 'JSGlobalProxy' || body === 'JSGlobalObject') return ['全局对象', end];
  const array = /^JSArray\[(\d+)\]/.exec(body); if (array) return [`数组[${array[1]}]`, end];
  return [body.replace(/ (map|value) = [^]*$/, '').replace(/^JS(?=[A-Z])/, '').replace(/ <[^]*$/, ''), end];
}

/** 解析 Chrome `--trace` 的一行（按 latin1 读入），返回 {k, d, f, new, args} 或 {k, d, ret}；不是调用记录时返回 null。 */
export function chromeRow(line) {
  const exit = /^ *(\d+): +\} -> /.exec(line);
  if (exit) return {k: 'exit', d: Number(exit[1]), ret: chromeValue(line, exit[0].length)[0]};
  const enter = /^ *(\d+): +(new )?[~*^+']?([^]*?)\+\d+\(this=/.exec(line); if (!enter || !line.endsWith(') {')) return null;
  const text = line.slice(0, -3), args = []; let [, at] = chromeValue(text, enter[0].length);
  // 遇到不认识的写法时位置可能不前进，宁可少读几个参数也不能卡住。
  while (text.startsWith(', ', at)) { const [value, end] = chromeValue(text, at + 2); if (end <= at) break; args.push(value); at = end; }
  return {k: 'enter', d: Number(enter[1]), new: Boolean(enter[2]), f: Buffer.from(enter[3], 'latin1').toString(), args};
}

/** 32 位指纹，用来在内存里存放上千万条记录。 */
export function fingerprint(text) { let hash = 2166136261; for (let i = 0; i < text.length; i++) hash = Math.imul(hash ^ text.charCodeAt(i), 16777619); return hash >>> 0; }

/** 会自动变长的 32 位整数数组。 */
export class Column {
  constructor() { this.data = new Uint32Array(1024); this.length = 0; }
  push(value) { if (this.length === this.data.length) { const next = new Uint32Array(this.length * 2); next.set(this.data); this.data = next; } this.data[this.length++] = value; }
}
