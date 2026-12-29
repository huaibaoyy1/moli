/**
 * 查看开发版 moli 的调试日志（`moli-steps-*.jsonl`、`moli-webidl-*.log`），每行一条 JSON。
 *
 *   node scripts/trace-view.mjs <日志文件>... [筛选]
 *
 * 筛选可叠加：
 *   --at app.js:12      只看某个脚本的某一行；行号可省略
 *   --fn 名字           只看某个函数内部
 *   --object 7          只看提到 @7 的记录，用来跟踪多个同类对象中的一个
 *   --op 名字           只看某个接口或指令，按包含匹配
 *   --kind enter,exit   只看某几类：enter、exit、unwind、step、native、realm、settled（异步结果）、data（完整内容）
 *   --failed            只看抛错和非法 receiver
 *   --hook              只看被 huaibao 接管过的调用
 *   --limit 200         最多输出多少条，默认 200；0 表示不限
 *   --stats             不列记录，按函数统计条数；用来找出该用 `--trace_steps '…!函数名'` 排除的噪声
 *   --unique            同一位置、内容也相同的记录合并成一条并写明次数；几千万条的日志先用它看全貌
 */
import {createReadStream} from 'node:fs';
import {createInterface} from 'node:readline';
import {pathToFileURL} from 'node:url';
import {place} from './trace-diff.mjs';
import {fingerprint} from './trace-lib.mjs';

/** 解析命令行；未知筛选直接报错，避免拼错后看到未筛选的结果。 */
export function parseArgs(argv) {
  const files = [], options = {limit: 200}, flags = ['failed', 'hook', 'stats', 'unique'], valued = ['at', 'fn', 'object', 'op', 'kind', 'limit'];
  for (let i = 0; i < argv.length; i++) {
    if (!argv[i].startsWith('--')) { files.push(argv[i]); continue; }
    const name = argv[i].slice(2);
    if (flags.includes(name)) options[name] = true;
    else if (valued.includes(name) && argv[i + 1] !== undefined) options[name] = argv[++i];
    else throw Error(`未知或缺少取值的参数：${argv[i]}`);
  }
  options.limit = Number(options.limit);
  return {files, options};
}

/** 原生调用日志没有 `k` 字段，统一成 native。 */
const kindOf = row => row.k ?? (row.event === 'realm' ? 'realm' : 'native');

/** 判断一条记录是否符合全部筛选条件。 */
export function matches(row, options) {
  const kind = kindOf(row);
  if (options.kind && !options.kind.split(',').includes(kind)) return false;
  if (options.at) {
    // 位置形如 `地址:行:列`，按“脚本名:行”整段比较，避免 12 匹配到 120。
    const [, script, line] = /^(.*?)(?::(\d+))?$/.exec(options.at);
    const places = [row.at, ...(row.source ?? '').split('|')].filter(Boolean);
    if (!places.some(place => { const found = /^(.*):(\d+):\d+$/.exec(place); return found && found[1].endsWith(script) && (!line || found[2] === line); })) return false;
  }
  if (options.fn && row.f !== options.fn && !(row.source ?? '').startsWith(`${options.fn}@`)) return false;
  if (options.op && !(row.op ?? row.operation ?? '').includes(options.op)) return false;
  if (options.failed && !row.error && kind !== 'unwind') return false;
  if (options.hook && !(row.by ?? '').startsWith('huaibao')) return false;
  if (options.object) {
    const mark = new RegExp(`^@${options.object}\\b`);
    const values = [row.this, row.receiver, row.ret, row.out, row.result, ...(row.args ?? []), ...(row.in ?? [])];
    if (!values.some(value => typeof value === 'string' && mark.test(value))) return false;
  }
  return true;
}

/** 转成一行易读文字；`d` 是调用深度，用缩进表示。 */
export function format(row) {
  const pad = '  '.repeat(Math.min(Math.max((row.d ?? 1) - 1, 0), 30)), place = row.at ? `  ← ${row.at}` : row.source ? `  ← ${row.source.split('|')[0]}` : '';
  const args = list => (list ?? []).join(', '), number = String(row.n ?? row.seq ?? '').padStart(8);
  switch (kindOf(row)) {
    case 'realm': return `${number} ── 执行环境 ${row.r}：${row.global} ${row.script}`;
    case 'enter': return `${number} ${pad}▶ ${row.new ? 'new ' : ''}${row.f || '(匿名)'}(${args(row.args)})  this=${row.this}${place}`;
    case 'exit': return `${number} ${pad}◀ ${row.f || '(匿名)'} 返回 ${row.ret}`;
    case 'unwind': return `${number} ${pad}✕ ${row.f || '(匿名)'} 没有正常返回`;
    case 'step': return `${number} ${pad}· ${row.op}${row.name === undefined ? '' : ` ${row.name}`} (${args(row.in)})${row.out === undefined ? '' : ` = ${row.out}`}${place}`;
    case 'settled': return `${number} ${pad}◇ ${row.ref} 完成 = ${row.value ?? `抛出 ${row.error}`}`;
    case 'data': return `${number} ${pad}＋ ${row.ref} 的内容 ${row.text ?? row.hex ?? row.at ?? JSON.stringify(row.props)}`;
    default: return `${number} ${pad}◆ ${row.operation}(${args(row.args)}) ${row.error ? `抛出 ${row.error}` : `= ${row.result}`}  this=${row.receiver}  [${row.by ?? row.event}]${place || '  ← 引擎自己发起'}`;
  }
}

/** `--unique` 最多记住多少种不同的记录，防止占满内存。 */
const MAX_UNIQUE = 500000;

/** 逐行读取并输出；坏行（例如进程被杀时写了一半）计数后跳过。 */
async function main() {
  const {files, options} = parseArgs(process.argv.slice(2));
  if (!files.length) { console.error('用法见文件头'); process.exit(2); }
  let shown = 0, total = 0, broken = 0, dropped = 0;
  const counts = new Map(), unique = new Map();
  for (const file of files) for await (const line of createInterface({input: createReadStream(file), crlfDelay: Infinity})) {
    if (!line) continue;
    let row; try { row = JSON.parse(line); } catch { broken++; continue; }
    total++;
    if (options.stats) {
      if (matches(row, options)) { shown++; const name = row.f || (kindOf(row) === 'native' ? '(原生调用)' : '(匿名)'); counts.set(name, (counts.get(name) ?? 0) + 1); }
      continue;
    }
    if (options.unique) {
      const found = matches(row, options) && place(row); if (!found) continue; shown++;
      const key = fingerprint(found[0]) * 2 ** 20 + (fingerprint(found[1]) & 0xfffff), entry = unique.get(key);
      if (entry) entry.count++; else if (unique.size < MAX_UNIQUE) unique.set(key, {count: 1, text: format(row)}); else dropped++;
      continue;
    }
    if (!matches(row, options) || (options.limit && shown >= options.limit)) { if (options.limit && shown >= options.limit && matches(row, options)) shown++; continue; }
    shown++; console.log(format(row));
  }
  if (options.stats) for (const [name, count] of [...counts].sort((a, b) => b[1] - a[1]).slice(0, 20)) console.log(`${String(count).padStart(10)}  ${name}`);
  if (options.unique) {
    let listed = 0; for (const {count, text} of unique.values()) { if (options.limit && listed++ >= options.limit) break; console.log(`${String(count).padStart(8)} 次 ${text}`); }
    console.log(`合并后 ${unique.size} 种${options.limit && unique.size > options.limit ? `，只列出前 ${options.limit} 种` : ''}${dropped ? `；种类太多，另有 ${dropped} 条没有合并进来，请加筛选条件` : ''}`);
  }
  const hidden = !options.stats && !options.unique && options.limit ? Math.max(shown - options.limit, 0) : 0;
  console.log(`共 ${total} 条，符合 ${shown} 条${hidden ? `，其中 ${hidden} 条未显示（用 --limit 0 查看全部）` : ''}${broken ? `，${broken} 行损坏已跳过` : ''}`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) await main();
