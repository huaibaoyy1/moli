/**
 * 记录真 Chrome 里每个 JS 函数的参数和返回值，不改网页代码。仅 Linux。
 *
 *   node scripts/chrome-trace.cjs <chrome可执行文件> <网址> <输出目录> [--wait 10000] [--online] [--chrome-arg '--启动参数']
 *
 * 用的是 V8 自带的 `--trace`，正式版 Chrome 就有。每个网页进程写一个 `chrome-<进程号>.txt`，
 * 交给 trace-diff.mjs 与 Moli 的日志比较。默认只放行本机地址；`--online` 才访问外网。
 * 没有显卡的服务器上 WebGL 不可用，要比 WebGL 时加 `--chrome-arg --enable-unsafe-swiftshader`。
 */
const fs = require('node:fs'), path = require('node:path'), {launch} = require('./chrome-diff/launch.cjs');
const [chrome, url, out, ...rest] = process.argv.slice(2);
const option = (name, fallback) => { const at = rest.indexOf(name); return at < 0 ? fallback : rest[at + 1]; }, wait = Number(option('--wait', 10000)), extra = option('--chrome-arg', '').split(' ').filter(Boolean);
if (!url || !out || !Number.isFinite(wait) || process.platform !== 'linux') { console.error('用法见文件头；只支持 Linux'); process.exit(2); }
const dir = path.resolve(out);
if (fs.existsSync(dir) && fs.readdirSync(dir).length) { console.error(`${dir} 不是空目录`); process.exit(2); }
fs.mkdirSync(dir, {recursive: true});
// 网页进程的输出默认攒满才写，进程被结束时会丢，所以改成逐行写。
const wrapper = path.join(dir, 'renderer.sh');
fs.writeFileSync(wrapper, `#!/bin/sh\nexec stdbuf -oL "$@" > '${dir.replaceAll("'", "'\\''")}'/chrome-$$.txt 2>/dev/null\n`, {mode: 0o755});
(async () => {
  // 关掉优化：被优化的函数会合并调用，日志里就看不到了。
  const side = await launch('chrome', chrome, null, [...extra, '--no-zygote', `--renderer-cmd-prefix=${wrapper}`, '--js-flags=--trace --no-opt --no-maglev --no-sparkplug'], {online: rest.includes('--online')});
  try { await side.open(url); await new Promise(r => setTimeout(r, wait)); } finally { await side.close(); }
  fs.rmSync(wrapper);
  for (const name of fs.readdirSync(dir)) if (!fs.statSync(path.join(dir, name)).size) fs.rmSync(path.join(dir, name));
  console.log(`${side.version} -> ${dir}：${fs.readdirSync(dir).join(' ')}`);
})().catch(error => { console.error(error); process.exit(1); });
