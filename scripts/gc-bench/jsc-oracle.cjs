/**
 * 用独立 jsc（Safari 的 JS 引擎）运行现有探针的纯 JS 部分，供 Safari 身份对照。
 * 用法：node scripts/gc-bench/jsc-oracle.cjs <jsc可执行文件> <输出目录>
 * 产出 engine.json（错误/栈/内建）、math.json、js-precision.json。库不在系统路径时先设 LD_LIBRARY_PATH。
 * 限制：WebKitGTK 的 jsc 使用本机系统数学库，数值不代表 macOS；shell 没有 DOM，structuredClone 等宿主 API 缺失不代表 Safari 缺失。
 */
const fs = require('node:fs');
const {join} = require('node:path');
const {execFileSync} = require('node:child_process');
const [jsc, outDir] = process.argv.slice(2);
const source = name => fs.readFileSync(join(__dirname, name), 'utf8').match(/<script>([\s\S]*)<\/script>/)[1];
const post = 'var fetch = async (url, init) => print(init.body);';
const engine = source('firefox-probe.html'), cut = engine.indexOf('// ---- API 表面 ----');
if (cut < 0) throw new Error('firefox-probe.html 缺少“API 表面”分隔标记');
const jobs = {
  engine: 'var location = {origin: "http://origin"};' + engine.slice(0, cut).replace(/webidl: t.*\n/, '').replace('document.createElement.length, setTimeout.length, fetch.length', '0') + 'print(JSON.stringify(out)); })();',
  math: post + source('firefox-math-probe.html'),
  'js-precision': post + 'var performance = {now: () => preciseTime() * 1000, timeOrigin: 0}; var setTimeout = f => f();' + source('js-precision-probe.html'),
};
fs.mkdirSync(outDir, {recursive: true});
for (const [name, code] of Object.entries(jobs)) {
  const file = join(outDir, name + '.js'); fs.writeFileSync(file, code);
  const text = execFileSync(jsc, [file], {maxBuffer: 1 << 26}).toString(); JSON.parse(text);
  fs.writeFileSync(join(outDir, name + '.json'), text); fs.rmSync(file); console.log(`${name}: ${text.length} 字节`);
}
