/** 管理开发浏览器进程的完整生命周期，避免采集编排与进程回收职责混在超限入口中。 */
import { randomUUID } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawn } from 'node:child_process';
import { chromium } from 'playwright-core';

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');
const CDP_PROBE_TIMEOUT_MS = 1000;

function pushLog(logs, line) {
  logs.push(line);
  if (logs.length > 100) {
    logs.splice(0, logs.length - 100);
  }
}

async function discoverWebsocketUrl(endpoint, timeoutMs = CDP_PROBE_TIMEOUT_MS) {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), Math.max(1, timeoutMs));
  try {
    const response = await fetch(`${endpoint}/json/version`, { signal: controller.signal });
    if (!response.ok) {
      throw new Error(`GET /json/version returned ${response.status}`);
    }
    const payload = await response.json();
    if (!payload.webSocketDebuggerUrl || typeof payload.webSocketDebuggerUrl !== 'string') {
      throw new Error(`missing webSocketDebuggerUrl in ${JSON.stringify(payload)}`);
    }
    return payload.webSocketDebuggerUrl;
  } catch (error) {
    if (error.name === 'AbortError') {
      throw new Error(`GET /json/version timed out after ${timeoutMs}ms`);
    }
    throw error;
  } finally {
    clearTimeout(timer);
  }
}

function targetHasExited(child) {
  return child.exitCode !== null || child.signalCode !== null;
}

function targetStartupFailure(child, spawnState, phase) {
  if (spawnState?.error) {
    return new Error(`target spawn error before ${phase}: ${spawnState.error.message}`);
  }
  if (targetHasExited(child)) {
    return new Error(`target exited before ${phase}: code=${child.exitCode} signal=${child.signalCode}`);
  }
  return null;
}

async function waitForEndpoint(endpoint, child, timeoutMs = 15000, spawnState = null) {
  const started = Date.now();
  let lastError = null;
  while (Date.now() - started < timeoutMs) {
    const failure = targetStartupFailure(child, spawnState, 'CDP was ready');
    if (failure) {
      throw failure;
    }
    try {
      const remainingMs = Math.max(1, timeoutMs - (Date.now() - started));
      return await discoverWebsocketUrl(endpoint, Math.min(CDP_PROBE_TIMEOUT_MS, remainingMs));
    } catch (error) {
      lastError = error;
    }
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
  throw new Error(`timed out waiting for CDP endpoint ${endpoint}: ${lastError?.message || 'no response'}`);
}

export function endpointFromMoliLogs(logs) {
  for (let index = logs.length - 1; index >= 0; index -= 1) {
    const normalized = logs[index].replace(/\u001b\[[0-?]*[ -/]*[@-~]/g, '');
    const match = normalized.match(/\b(?:cdp|protocol) server listening\b.*\baddr=127\.0\.0\.1:(\d{1,5})\b/);
    if (!match) {
      continue;
    }
    const port = Number(match[1]);
    if (Number.isInteger(port) && port > 0 && port <= 65535) {
      return `http://127.0.0.1:${port}`;
    }
  }
  return null;
}

async function waitForMoliEndpoint(child, logs, timeoutMs = 15000, spawnState = null) {
  const started = Date.now();
  while (Date.now() - started < timeoutMs) {
    const failure = targetStartupFailure(child, spawnState, 'reporting CDP endpoint');
    if (failure) {
      throw failure;
    }
    const endpoint = endpointFromMoliLogs(logs);
    if (endpoint) {
      return {
        endpoint,
        websocketUrl: await waitForEndpoint(endpoint, child, Math.max(1, timeoutMs - (Date.now() - started)), spawnState)
      };
    }
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
  throw new Error(`timed out waiting for Moli CDP endpoint log; logs=${logs.slice(-10).join(' | ')}`);
}

function chromeDevToolsEndpoint(tempDir) {
  const activePortPath = path.join(tempDir, 'DevToolsActivePort');
  let text;
  try {
    text = fs.readFileSync(activePortPath, 'utf8');
  } catch (error) {
    if (error.code === 'ENOENT') {
      return null;
    }
    throw error;
  }
  const [portLine] = text.split(/\r?\n/);
  if (!portLine.trim()) {
    return null;
  }
  const port = Number(portLine);
  if (!Number.isInteger(port) || port <= 0 || port > 65535) {
    throw new Error(`invalid Chrome DevToolsActivePort content: ${JSON.stringify(text)}`);
  }
  return `http://127.0.0.1:${port}`;
}

async function waitForChromeEndpoint(tempDir, child, timeoutMs = 15000, spawnState = null) {
  const started = Date.now();
  while (Date.now() - started < timeoutMs) {
    const failure = targetStartupFailure(child, spawnState, 'writing DevToolsActivePort');
    if (failure) {
      throw failure;
    }
    const endpoint = chromeDevToolsEndpoint(tempDir);
    if (endpoint) {
      return {
        endpoint,
        websocketUrl: await waitForEndpoint(endpoint, child, Math.max(1, timeoutMs - (Date.now() - started)), spawnState)
      };
    }
    await new Promise((resolve) => setTimeout(resolve, 50));
  }
  throw new Error(`timed out waiting for Chrome DevToolsActivePort in ${tempDir}`);
}

/** 选择开发 CLI；@param {string} override 显式二进制路径；@returns {string} 路径或 PATH 命令；@throws {TypeError} 路径类型无效；存在性失败仍由原有 spawn 流程报告。 */
function chooseMoliBin(override) {
  if (override) {
    return path.resolve(override);
  }
  const dev = path.join(REPO_ROOT, 'target', 'quick-dev', process.platform === 'win32' ? 'moli.exe' : 'moli');
  if (fs.existsSync(dev)) {
    return dev;
  }
  return 'moli';
}

function chooseChromeBin(override) {
  if (override) {
    return path.resolve(override);
  }
  for (const candidate of ['/usr/bin/chromium', '/usr/bin/chromium-browser', '/usr/bin/google-chrome', '/usr/bin/google-chrome-stable']) {
    if (fs.existsSync(candidate)) {
      return candidate;
    }
  }
  return 'chromium';
}

async function startTargetProcess(target, args, serviceObserver, workerLabel) {
  let command;
  let childArgs;
  let tempDir = null;

  if (target === 'moli') {
    command = chooseMoliBin(args.moliBin);
    childArgs = ['serve', '--host', '127.0.0.1', '--port', '0'];
  } else if (target === 'chrome') {
    command = chooseChromeBin(args.chromeBin);
    tempDir = fs.mkdtempSync(path.join(os.tmpdir(), 'browser-spider-local-chrome-'));
    childArgs = [
      '--headless=new',
      '--no-sandbox',
      '--disable-gpu',
      '--disable-dev-shm-usage',
      '--no-first-run',
      `--user-data-dir=${tempDir}`,
      '--remote-debugging-address=127.0.0.1',
      '--remote-debugging-port=0',
      'about:blank'
    ];
  } else {
    throw new Error(`unknown target: ${target}`);
  }

  const logs = [];
  const spawnState = { error: null };
  const child = spawn(command, childArgs, {
    cwd: REPO_ROOT,
    env: {
      ...process.env,
      // Startup discovery consumes a machine-readable log field. Keep the
      // child deterministic even when the parent CI environment enables ANSI.
      NO_COLOR: '1',
      NO_PROXY: '*',
      no_proxy: '*'
    },
    detached: true,
    stdio: ['ignore', 'pipe', 'pipe']
  });
  const rootRegistration = serviceObserver.registerWorker(workerLabel, child.pid);
  child.once('error', (error) => {
    spawnState.error = error;
    pushLog(logs, `spawn error: ${error.message}`);
  });
  child.stdout.on('data', (chunk) => {
    pushLog(logs, `stdout: ${chunk.toString('utf8').trim()}`);
  });
  child.stderr.on('data', (chunk) => {
    pushLog(logs, `stderr: ${chunk.toString('utf8').trim()}`);
  });
  // Do not start benchmark phases before the process tree has a baseline.
  await rootRegistration;

  try {
    const { endpoint, websocketUrl } = target === 'moli'
      ? await waitForMoliEndpoint(child, logs, 15000, spawnState)
      : await waitForChromeEndpoint(tempDir, child, 15000, spawnState);
    return { target, endpoint, websocketUrl, child, command: [command, ...childArgs], tempDir, logs };
  } catch (error) {
    await stopTargetProcess({ child, tempDir, logs });
    throw new Error(`${target} startup failed: ${error.message}; logs=${logs.slice(-10).join(' | ')}`);
  }
}

async function stopTargetProcess(handle) {
  if (!handle) {
    return {};
  }
  const exitedBeforeStop = targetHasExited(handle.child);
  if (!targetHasExited(handle.child)) {
    try {
      process.kill(-handle.child.pid, 'SIGTERM');
    } catch (_error) {
      handle.child.kill('SIGTERM');
    }
    await new Promise((resolve) => {
      const timer = setTimeout(() => {
        if (!targetHasExited(handle.child)) {
          try {
            process.kill(-handle.child.pid, 'SIGKILL');
          } catch (_error) {
            handle.child.kill('SIGKILL');
          }
        }
        resolve();
      }, 2000);
      handle.child.once('exit', () => {
        clearTimeout(timer);
        resolve();
      });
    });
  }
  if (handle.tempDir) {
    fs.rmSync(handle.tempDir, { recursive: true, force: true });
  }
  return {
    command: handle.command,
    returncode: handle.child.exitCode,
    signalCode: handle.child.signalCode,
    exitedBeforeStop,
    logTail: handle.logs.slice(-30)
  };
}

export function targetStopWasUnexpected(stop) {
  return stop?.exitedBeforeStop === true
    && (stop.signalCode !== null || (stop.returncode !== null && stop.returncode !== 0));
}

export async function createWorker(target, index, args, serviceObserver) {
  const resourceLabel = `worker-${index}`;
  const serve = await startTargetProcess(target, args, serviceObserver, resourceLabel);
  try {
    const browser = await chromium.connectOverCDP(serve.websocketUrl, { timeout: 10000 });
    return {
      browser,
      session: {
        id: `${target}-${index}-${randomUUID()}`,
        connectUrl: serve.websocketUrl
      },
      browserMode: target,
      service: target,
      serve,
      resourceLabel
    };
  } catch (error) {
    await stopTargetProcess(serve);
    throw error;
  }
}

export async function closeWorker(worker) {
  await worker?.browser?.close().catch(() => undefined);
  return stopTargetProcess(worker?.serve);
}
