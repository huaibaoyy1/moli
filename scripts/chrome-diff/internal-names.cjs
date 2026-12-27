/**
 * 从源码收集 Moli 的内部名字，生成“陷阱” hook：在 Object.prototype 上给每个名字装读写陷阱。
 *
 *   node scripts/chrome-diff/internal-names.cjs <输出.js>
 *   node scripts/chrome-diff/run.cjs moli <SDK目录> out.json --case own-keys --hook <输出.js>
 *
 * 触发陷阱说明引擎按内部名字读写了网页能接触到的对象，网页据此可以认出 Moli；正确结果是一次都不触发。
 */
const fs = require('node:fs'), path = require('node:path');
const names = new Set(), root = path.resolve(__dirname, '../..');
const walk = dir => { for (const item of fs.readdirSync(dir, {withFileTypes: true})) { const file = path.join(dir, item.name); if (item.isDirectory()) { if (!/^(tests|target)$/.test(item.name)) walk(file); } else if (item.name.endsWith('.rs')) for (const [, name] of fs.readFileSync(file, 'utf8').matchAll(/"((?:__|moli[.:_]|huaibao[.:_])[\w.:$-]{2,80})"/g)) names.add(name); } };
for (const item of fs.readdirSync(root)) if (/^moli/.test(item) && fs.existsSync(path.join(root, item, 'src'))) walk(path.join(root, item, 'src'));
for (const name of ['__proto__', '__defineGetter__', '__defineSetter__', '__lookupGetter__', '__lookupSetter__']) names.delete(name);
fs.writeFileSync(process.argv[2], `(() => { const hits = {}; Object.defineProperty(self, 'TRAPPED', {value: hits});
const note = (kind, name, target) => { const type = Object.prototype.toString.call(target); hits[kind + ' ' + name + ' ' + type] = (hits[kind + ' ' + name + ' ' + type] ?? 0) + 1; };
for (const name of ${JSON.stringify([...names].sort())}) Object.defineProperty(Object.prototype, name, {configurable: true, get() { note('读', name, this); return undefined; }, set(value) { note('写', name, this); Object.defineProperty(this, name, {value, configurable: true, writable: true}); }}); })();\n`);
console.log(`内部名字 ${names.size} 个`);
