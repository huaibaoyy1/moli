/**
 * 比较两份日志，找出从哪里开始不一样。
 *
 *   node scripts/trace-diff.mjs <Moli 日志> <Chrome 日志或目录>     # 函数级：参数、返回值、走了哪些函数
 *   node scripts/trace-diff.mjs <Moli 日志> <另一份 Moli 日志>     # 按代码位置比较每一步
 *
 *   --script app.js      Moli 一侧只看这个脚本里的函数（与 Chrome 比较时建议加上）
 *   --noise <日志>       同一边再跑一遍的日志；两遍自己都不一样的地方（时间、随机数）不列出
 *   --limit 20           最多列出多少处
 *
 * Chrome 日志由 chrome-trace.cjs 采集。它的小数只有 6 位有效数字，超过 1024 字的文字只有长度，
 * 也没有浏览器接口的记录；这几类差异用 trace-replay.mjs 查。有差异时退出码为 1。
 */
import {pathToFileURL} from 'node:url';
import {chromeRow, Column, expand, fingerprint, lines, loosen, moliValue, rows} from './trace-lib.mjs';

/** 解析命令行；未知参数直接报错。 */
export function parseArgs(argv) {
  const files = [], options = {limit: 20};
  for (let i = 0; i < argv.length; i++) {
    if (!argv[i].startsWith('--')) { files.push(argv[i]); continue; }
    const name = argv[i].slice(2); if (!['script', 'noise', 'limit'].includes(name) || argv[i + 1] === undefined) throw Error(`未知或缺少取值的参数：${argv[i]}`);
    options[name] = argv[++i];
  }
  options.limit = Number(options.limit); return {files, options};
}

/** Moli 的函数进出记录；`script` 之外的函数跳过。 */
async function* moliCalls(file, script) {
  const stack = [];
  for await (const row of rows(file)) {
    if (row.k === 'enter') { const wanted = !script || row.at.includes(script); stack[row.d] = {wanted, f: row.f}; if (wanted) yield {text: `进入 ${row.new ? 'new ' : ''}${row.f}(${(row.args ?? []).map(moliValue).join(', ')})`, f: row.f, enter: true, at: row.at, n: row.n}; }
    else if (row.k === 'exit' && (stack[row.d]?.wanted ?? !script)) yield {text: `返回 ${moliValue(row.ret)}`, f: row.f, at: '', n: row.n};
  }
}

/** Chrome 的函数进出记录；返回行没有函数名，按深度找回。 */
async function* chromeCalls(file) {
  const stack = []; let n = 0;
  for await (const line of lines(file, 'latin1')) {
    n++; const row = chromeRow(line); if (!row) continue;
    if (row.k === 'enter') { stack[row.d] = row.f; yield {text: `进入 ${row.new ? 'new ' : ''}${row.f}(${row.args.join(', ')})`, f: row.f, enter: true, at: `第 ${n} 行`, n}; }
    else yield {text: `返回 ${row.ret}`, f: stack[row.d] ?? '', at: `第 ${n} 行`, n};
  }
}

/** Chrome 会给没名字的函数推断名字，例如 `w.onmessage`，比较时一律当作没名字。 */
const plainName = event => { const name = event.f; return loosen(!name || /[.<>\s]/.test(name) ? event.text.replace(name, '') : event.text); };

/** 读成指纹列；同时记下出现过的函数名。 */
async function load(events) { const column = new Column(), names = new Set(); for await (const event of events) { column.push(fingerprint(plainName(event))); if (event.enter && event.f) names.add(event.f); } return {column, names}; }

/** 逐条对齐：遇到不同就在附近找最近的重合点，返回 [左起点, 左长度, 右起点, 右长度]。 */
export function align(a, b, near = 4000, run = 4) {
  const parts = []; let i = 0, j = 0;
  const same = (x, y) => { for (let n = 0; n < run; n++) { if (x + n >= a.length && y + n >= b.length) return true; if (a.data[x + n] !== b.data[y + n] || x + n >= a.length || y + n >= b.length) return false; } return true; };
  while (i < a.length || j < b.length) {
    if (i < a.length && j < b.length && a.data[i] === b.data[j]) { i++; j++; continue; }
    let found = null;
    for (let gap = 1; gap <= near && !found; gap++) {
      if (i + gap > a.length + near && j + gap > b.length + near) break;
      for (let left = 0; left <= gap; left++) if (i + left <= a.length && j + gap - left <= b.length && same(i + left, j + gap - left)) { found = [left, gap - left]; break; }
    }
    const [left, right] = found ?? [a.length - i, b.length - j];
    parts.push([i, left, j, right]); i += left; j += right;
  }
  return parts;
}

/** 重新读一遍日志，取出指定序号的几条。 */
async function pick(events, wanted) { const out = new Map(), last = Math.max(-1, ...wanted); let index = 0; if (last < 0) return out; for await (const event of events) { if (wanted.has(index)) out.set(index, event); if (index++ >= last) break; } return out; }

/** 函数级比较：Moli 对 Chrome。 */
async function compareWithChrome(moliFiles, chromeFiles, options) {
  let moli; for (const file of moliFiles) { const data = await load(moliCalls(file, options.script)); if (!moli || data.column.length > moli.column.length) moli = {...data, file}; }
  // 同一目录有好几个进程，选函数名重合最多的那个；页面自己的进程才有这些函数。
  let chrome; for (const file of chromeFiles) { const data = await load(chromeCalls(file)), common = [...data.names].filter(name => moli.names.has(name)).length; if (!chrome || common > chrome.common) chrome = {...data, common, file}; }
  if (!chrome?.common) throw Error('Chrome 日志里没有找到这个页面的函数：检查网址是否打开，或等待时间是否够长');
  console.log(`Moli   ${moli.file}：${moli.column.length} 条\nChrome ${chrome.file}：${chrome.column.length} 条，共有函数名 ${chrome.common} 个`);
  const parts = align(moli.column, chrome.column), around = 6, needA = new Set(), needB = new Set();
  // 循环里的同一处不同会重复很多次：按两边第一条的内容（去掉数字）归类，每类只列第一次。
  const headA = await pick(moliCalls(moli.file, options.script), new Set(parts.map(([i]) => i))), headB = await pick(chromeCalls(chrome.file), new Set(parts.map(([, , j]) => j))), groups = new Map();
  const shape = (event, size) => size && event ? `${event.f}|${event.text.replace(/-?\d+(\.\d+)?(e[+-]?\d+)?/g, '#')}` : '';
  for (const part of parts) { const [i, left, j, right] = part, key = `${shape(headA.get(i), left)}\n${shape(headB.get(j), right)}`, group = groups.get(key); if (group) group.count++; else groups.set(key, {part, count: 1}); }
  const kinds = [...groups.values()], shown = kinds.slice(0, options.limit);
  for (const {part: [i, left, j, right]} of shown) { for (let n = -2; n < Math.min(left, around); n++) if (i + n >= 0) needA.add(i + n); for (let n = 0; n < Math.min(right, around); n++) needB.add(j + n); }
  const textA = await pick(moliCalls(moli.file, options.script), needA), textB = await pick(chromeCalls(chrome.file), needB);
  shown.forEach(({part: [i, left, j, right], count}, index) => {
    console.log(`\n${index + 1}. Moli 多或不同 ${left} 条，Chrome 多或不同 ${right} 条${count > 1 ? `；同类不同共 ${count} 次，这是第一次` : ''}`);
    for (const n of [i - 2, i - 1]) if (textA.has(n)) console.log(`     相同   ${textA.get(n).text}  [${textA.get(n).f || '匿名'}] ${textA.get(n).at}`);
    for (const [name, map, start, size] of [['Moli  ', textA, i, left], ['Chrome', textB, j, right]]) { for (let n = start; n < start + Math.min(size, around); n++) { const event = map.get(n); if (event) console.log(`   ${name} ${event.text.slice(0, 300)}  [${event.f || '匿名'}] ${event.at}`); } if (size > around) console.log(`   ${name} ……还有 ${size - around} 条`); }
  });
  console.log(parts.length ? `\n共 ${parts.length} 处不同，归为 ${kinds.length} 类${kinds.length > shown.length ? `，只列出前 ${shown.length} 类` : ''}。先看第一处，后面的常常是它引起的。` : '\n两边完全一致。'); return parts.length;
}

/** 去掉对象编号：前面多建一个对象，后面的编号就全变了。 */
const anonymous = text => typeof text === 'string' ? text.replace(/^@\d+/, '@') : text;
/** 一条记录归到哪个代码位置，以及要比较的内容；与先后有关的字段不参与。 */
export function place(row) {
  const values = list => (list ?? []).map(anonymous);
  switch (row.k ?? 'native') {
    case 'enter': return [`${row.at} 进入 ${row.f || '匿名函数'}`, JSON.stringify(values(row.args))];
    case 'step': return [`${row.at} ${row.op}${row.name === undefined ? '' : ` ${row.name}`}`, JSON.stringify([values(row.in), anonymous(row.out)])];
    case 'native': return row.source ? [`${row.source.split('|')[0].replace(/^[^@]*@/, '')} ${row.operation}`, JSON.stringify([anonymous(row.receiver), values(row.args), anonymous(row.error ?? row.result), row.error ? '抛错' : ''])] : null;
    default: return null; // 返回值已体现在调用它的那一步；其余是说明性记录。
  }
}
async function byPlace(files, script) {
  const map = new Map();
  for (const file of files) for await (const row of rows(file)) { const found = place(row); if (!found || script && !found[0].includes(script)) continue; let entry = map.get(found[0]); if (!entry) map.set(found[0], entry = new Column()); entry.push(fingerprint(found[1])); }
  return map;
}
/** 首个不同的序号；完全相同时返回 -1。 */
const firstDifference = (a, b) => { const length = Math.max(a?.length ?? 0, b?.length ?? 0); for (let i = 0; i < length; i++) if (i >= (a?.length ?? 0) || i >= (b?.length ?? 0) || a.data[i] !== b.data[i]) return i; return -1; };

/** 按代码位置比较两份 Moli 日志。不逐行比：定时器先后每次都会抖动。 */
async function compareMoli(left, right, options) {
  const [a, b, noise] = await Promise.all([byPlace(left, options.script), byPlace(right, options.script), options.noise ? byPlace(expand(options.noise), options.script) : null]);
  const unstable = new Set(); if (noise) for (const key of new Set([...a.keys(), ...noise.keys()])) if (firstDifference(a.get(key), noise.get(key)) >= 0) unstable.add(key);
  const different = [...new Set([...a.keys(), ...b.keys()])].filter(key => !unstable.has(key)).map(key => [key, firstDifference(a.get(key), b.get(key))]).filter(([, at]) => at >= 0), shown = new Map(different.slice(0, options.limit));
  const collect = async files => { const seen = new Map(), out = new Map(); for (const file of files) for await (const row of rows(file)) { const found = place(row); if (!found || !shown.has(found[0])) continue; const count = seen.get(found[0]) ?? 0; seen.set(found[0], count + 1); if (count === shown.get(found[0])) out.set(found[0], [found[1], row.n ?? row.seq]); } return out; };
  const [textA, textB] = await Promise.all([collect(left), collect(right)]);
  let index = 0; for (const [key, at] of shown) { console.log(`\n${++index}. ${key}（第 ${at + 1} 次执行到这里；左 ${a.get(key)?.length ?? 0} 次，右 ${b.get(key)?.length ?? 0} 次）`); for (const [name, map] of [['左', textA], ['右', textB]]) { const found = map.get(key); console.log(`   ${name} ${found ? `${found[0].slice(0, 400)}  编号 ${found[1]}` : '没有执行到这里'}`); } }
  console.log(`\n比较了 ${new Set([...a.keys(), ...b.keys()]).size} 个代码位置，不同 ${different.length} 处${noise ? `；另有 ${unstable.size} 处本来就不稳定，已略去` : ''}`); return different.length;
}

async function main() {
  const {files, options} = parseArgs(process.argv.slice(2)); if (files.length !== 2) { console.error('用法见文件头'); process.exit(2); }
  const [left, right] = files.map(expand), chrome = right.some(file => file.endsWith('.txt'));
  process.exit(await (chrome ? compareWithChrome : compareMoli)(left, right, options) ? 1 : 0);
}
if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await main();
