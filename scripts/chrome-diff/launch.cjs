/** 启动被比较的一方并打开页面。Chrome 用临时 profile、有界面、不挂 CDP；Linux 上用 Xvfb。 */
const fs = require('node:fs'), os = require('node:os'), path = require('node:path'), {spawn, execFileSync} = require('node:child_process');
const sleep = ms => new Promise(r => setTimeout(r, ms));
exports.withTimeout = (p, ms, what) => { let t; return Promise.race([p, new Promise((_, no) => { t = setTimeout(() => no(new Error(`${what} 在 ${ms} 毫秒内没有结果`)), ms); })]).finally(() => clearTimeout(t)); };

/** 返回 {version, open(url), close()}；chrome 的 open 只能调用一次。 */
exports.launch = async (engine, target, hook) => {
  if (engine === 'moli') {
    const browser = await require(path.resolve(target)).createBrowser(); let page;
    return {version: 'Moli ' + path.resolve(target), close: () => browser.close(), async open(url) { if (page) await page.close(); page = await browser.newPage(); if (hook) await page.addInitScript(fs.readFileSync(hook, 'utf8')); await page.goto(url); }};
  }
  const windows = process.platform === 'win32', profile = fs.mkdtempSync(path.join(os.tmpdir(), 'chrome-diff-'));
  // Windows 的 chrome.exe --version 不输出版本，改从安装目录里的版本号文件夹读取。
  const version = windows ? 'Google Chrome ' + (fs.readdirSync(path.dirname(target)).filter(n => /^\d+(\.\d+){3}$/.test(n)).sort().pop() || '版本未知') : execFileSync(target, ['--version']).toString().trim();
  let x, display = process.env.DISPLAY, child;
  if (!windows) { x = spawn('Xvfb', ['-displayfd', '3', '-screen', '0', '1280x800x24', '-nolisten', 'tcp'], {stdio: ['ignore', 'ignore', 'ignore', 'pipe']}); display = await exports.withTimeout(new Promise((r, no) => { x.once('error', no); x.stdio[3].once('data', d => r(':' + String(d).trim())); }), 10000, 'Xvfb'); }
  return {version, async open(url) {
    // 只允许访问本机，网页引用的外部地址一律解析失败，两边输入才一致。
    child = spawn(target, [...(windows ? [] : ['--no-sandbox']), '--no-first-run', '--no-default-browser-check', '--disable-background-networking', '--disable-component-update', '--disable-sync', '--disable-field-trial-config', '--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE 127.0.0.1', `--user-data-dir=${profile}`, url], {stdio: 'ignore', detached: !windows, env: {...process.env, DISPLAY: display}});
  }, async close() {
    if (child && windows) { try { execFileSync('taskkill', ['/pid', String(child.pid), '/t', '/f'], {stdio: 'ignore'}); } catch {} await sleep(1000); }
    else if (child) for (const s of ['SIGTERM', 'SIGKILL']) { try { process.kill(-child.pid, s); } catch {} await sleep(700); }
    x?.kill(); fs.rmSync(profile, {recursive: true, force: true, maxRetries: 10, retryDelay: 300});
  }};
};

/** 把脚本放到网页最早的位置，但不能早于 doctype，否则页面会进入怪异模式。 */
exports.inject = (html, tag) => { const m = /<head(\s[^>]*)?>/i.exec(html) || /<html(\s[^>]*)?>/i.exec(html) || /<!doctype[^>]*>/i.exec(html); const p = m ? m.index + m[0].length : 0; return html.slice(0, p) + tag + html.slice(p); };
