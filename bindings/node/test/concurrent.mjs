import assert from 'node:assert/strict';
import { readFile, stat } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { performance } from 'node:perf_hooks';
import { setTimeout as delay } from 'node:timers/promises';

const ownDir = dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
const configFile = resolve(args.find(value => !value.startsWith('--')) ?? resolve(ownDir, 'concurrent.options.json'));

/** 读取配置并解析真实本地路径；参数为JSON路径，返回运行参数及Core配置，非法参数/缺文件抛错，不执行页面脚本。 */
export async function loadConfig(file) {
  const config = JSON.parse(await readFile(file, 'utf8'));
  const base = dirname(file);
  const quickFile = resolve(base, config.quickOptions);
  const quick = JSON.parse(await readFile(quickFile, 'utf8'));
  const quickDir = dirname(quickFile);
  const concurrency = Number(args.find(value => value.startsWith('--concurrency='))?.split('=')[1] ?? config.concurrency);
  const holdMs = Number(args.find(value => value.startsWith('--hold-ms='))?.split('=')[1] ?? config.holdMs);
  assert(Number.isInteger(concurrency) && concurrency > 0, 'concurrency必须为正整数');
  assert(Number.isFinite(holdMs) && holdMs >= 0, 'holdMs必须为非负数');
  assert(Number.isInteger(config.sampleMs) && config.sampleMs >= 100, 'sampleMs必须为至少100的整数');
  const target = new URL(quick.url);
  assert(['http:', 'https:'].includes(target.protocol), 'quick.url必须为HTTP/HTTPS URL');
  assert(Array.isArray(config.local) && config.local.length > 0, '必须配置local映射');
  const local = config.local.map(rule => ({ ...rule, file: resolve(base, rule.file) }));
  assert(local.some(rule => rule.url === target.href && rule.contentType.startsWith('text/html')), 'local必须精确映射quick.url到HTML');
  assert.equal(new Set(local.map(rule => rule.url)).size, local.length, 'local映射URL重复');
  for (const rule of local) {
    assert(['http:', 'https:'].includes(new URL(rule.url).protocol), 'local.url必须为完整URL');
    assert((await stat(rule.file)).isFile(), `本地文件不存在：${rule.file}`);
  }
  const options = { baseDir: quickDir, proxy: quick.proxy ?? null, resources: { ...quick.resources, local: [...(quick.resources?.local ?? []), ...local] } };
  for (const key of ['userAgent', 'userAgentData', 'memory']) if (quick[key] !== undefined) options[key] = quick[key];
  if (quick.fingerprint) {
    const fingerprint = quick.fingerprint;
    assert(fingerprint.mode === 'full', '本例要求quick fingerprint.mode为full');
    assert(fingerprint.name && fingerprint.cap, '指纹必须配置name和cap');
    assert(Boolean(fingerprint.file) !== Boolean(fingerprint.profile), '指纹file/profile必须二选一');
    options.fingerprint = { name: fingerprint.name, cap: fingerprint.cap };
    if (fingerprint.file) {
      const profileFile = resolve(quickDir, fingerprint.file);
      assert((await stat(profileFile)).isFile(), `指纹文件不存在：${profileFile}`);
      options.fingerprint.file = profileFile;
    } else options.fingerprint.profile = fingerprint.profile;
  }
  return { ...config, concurrency, holdMs, quickFile, url: target.href, options, libraryPath: config.libraryPath ? resolve(base, config.libraryPath) : undefined };
}

/** 采样当前进程内存；无参数，返回MiB数值，无额外I/O，RSS包含同进程Node及Rust/Core，heapUsed只是Node堆。 */
function memory() {
  const usage = process.memoryUsage();
  const mib = value => Math.round(value / 1024 / 1024 * 100) / 100;
  return { rssMiB: mib(usage.rss), nodeHeapUsedMiB: mib(usage.heapUsed), nodeExternalMiB: mib(usage.external) };
}

/** 执行独立Page观察/关闭及常驻采样；参数为配置、可选测试工厂和停止控制器，返回摘要；异常传播，停止只取消观察等待，不承诺中断原生调用。 */
export async function run(config, createBrowser, stop = new AbortController()) {
  if (!createBrowser) ({ createBrowser } = await import('../index.js'));
  const owners = new Set();
  const closeFailed = new Set();
  const started = performance.now();
  const baseline = memory();
  let peakRssMiB = baseline.rssMiB;
  let ready = 0;
  let failed = 0;
  let closed = 0;
  let afterTasks;
  const pool = Number(process.env.UV_THREADPOOL_SIZE ?? 4);
  const sample = phase => {
    const current = memory();
    peakRssMiB = Math.max(peakRssMiB, current.rssMiB);
    console.log(JSON.stringify({ phase, seconds: Math.round((performance.now() - started) / 100) / 10, ready, failed, closed, owners: owners.size, ...current, sampledPeakRssMiB: peakRssMiB }));
    return current;
  };
  /** 关闭单个owner；参数为Browser和日志编号，返回空；失败登记且保留驻留计数，不重复重试同一个已拒绝关闭Promise。 */
  const closeOwner = async (browser, index) => {
    if (!owners.has(browser) || closeFailed.has(browser)) return;
    try { await browser.close(); owners.delete(browser); closed++; sample('page-closed'); }
    catch (error) { closeFailed.add(browser); console.error(`[page ${index} close] ${error.message}`); sample('close-failed'); }
  };
  const interrupt = () => { stop.abort(); console.log('收到Ctrl+C；等待已提交原生调用返回后清理并退出。再次Ctrl+C可强制退出进程。'); };
  process.once('SIGINT', interrupt);
  console.log(JSON.stringify({ pid: process.pid, config: configFile, quickOptions: config.quickFile, concurrency: config.concurrency, uvThreadpoolSize: pool, holdMs: config.holdMs, localRules: config.options.resources.local.length }));
  sample('baseline-before-core-load');
  const timer = setInterval(() => sample(afterTasks ? 'idle-after-close' : 'sample'), config.sampleMs);
  try {
    /** 每个任务就绪后开始自己的观察定时器，finally独立关闭；Promise.all只等待收尾，不参与关闭调度。 */
    await Promise.all(Array.from({ length: config.concurrency }, async (_, index) => {
      let browser;
      try {
        if (stop.signal.aborted) return;
        browser = await createBrowser(config.libraryPath ? { libraryPath: config.libraryPath } : {});
        owners.add(browser);
        if (stop.signal.aborted) return;
        const page = await browser.newPage(config.options);
        if (stop.signal.aborted) return;
        await page.goto(config.url);
        if (stop.signal.aborted) return;
        const result = await page.evaluate('({url:location.href,title:document.title,ready:document.readyState,userAgent:navigator.userAgent})');
        ready++;
        console.log(JSON.stringify({ page: index + 1, ...result }));
        sample('page-ready');
        try { await delay(config.holdMs, undefined, { signal: stop.signal }); }
        catch (error) { if (!stop.signal.aborted) throw error; }
      } catch (error) {
        failed++;
        console.error(`[page ${index + 1}] ${error.message}`);
        sample('page-failed');
      } finally {
        if (browser) await closeOwner(browser, index + 1);
      }
    }));
    afterTasks = sample('all-task-attempts-finished');
    console.log(JSON.stringify({ tasksFinished: true, readyPages: ready, failedPages: failed, closedBrowsers: closed, closeFailures: closeFailed.size, sampledPeakRssMiB: peakRssMiB, afterClose: afterTasks }));
    console.log(`已独立关闭${closed}个Browser，关闭失败${closeFailed.size}个；PID ${process.pid}继续采样，按Ctrl+C才退出。`);
    if (!stop.signal.aborted) {
      await new Promise(done => stop.signal.addEventListener('abort', done, { once: true }));
    }
  } finally {
    await Promise.all([...owners].map(browser => closeOwner(browser, 'cleanup')));
    clearInterval(timer);
    process.removeListener('SIGINT', interrupt);
    sample('exit');
  }
  const summary = { summary: true, requestedPages: config.concurrency, readyPages: ready, failedPages: failed, closedBrowsers: closed, closeFailures: closeFailed.size, remainingOwners: owners.size, baselineRssMiB: baseline.rssMiB, sampledPeakRssMiB: peakRssMiB, sampledPeakDeltaMiB: Math.round((peakRssMiB - baseline.rssMiB) * 100) / 100, afterClose: afterTasks ?? memory(), beforeExit: memory(), elapsedMs: Math.round(performance.now() - started) };
  console.log(JSON.stringify(summary));
  return summary;
}

/** 运行命令行入口；无参数，返回空；配置/运行失败设置退出码，导入测试时不自动启动Core。 */
async function main() {
  try {
    assert(args.filter(value => !value.startsWith('--')).length <= 1, '只能指定一个配置文件');
    assert(args.every(value => !value.startsWith('--') || value === '--check-config' || value.startsWith('--concurrency=') || value.startsWith('--hold-ms=')), '未知参数；支持--check-config、--concurrency=N、--hold-ms=N');
    const config = await loadConfig(configFile);
    if (args.includes('--check-config')) {
      const query = config.options.resources.local.find(rule => rule.url.includes('?seed='));
      assert(query?.contentType.startsWith('application/javascript'), '查询JS必须显式JavaScript MIME');
      console.log(JSON.stringify({ check: 'PASS', concurrency: config.concurrency, url: config.url, localFiles: config.options.resources.local.map(rule => rule.file), fingerprint: config.options.fingerprint?.file ?? 'inline/default' }, null, 2));
    } else {
      const result = await run(config);
      if (result.failedPages || result.closeFailures) process.exitCode = 1;
    }
  } catch (error) {
    console.error(error.stack ?? error.message);
    process.exitCode = 1;
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) await main();
