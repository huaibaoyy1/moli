import { createRequire } from 'node:module';
import { mkdir, writeFile } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';

const require = createRequire(import.meta.url);
const { createBrowser } = require('../../../bindings/node/index.js');
const time = new Date().toISOString().replace(/[-:]/g, '').replace('T', '_').slice(0, 15);
const output = resolve(process.argv[2] ?? `.codex_artifacts/${time}/data/cpu-profile.json`);
const browser = await createBrowser({ libraryPath: resolve('target/quick-dev/huaibao.dll') });
let page, recording = false;
try {
  if (!browser.huaibao?.diagnostics?.cpu) throw Error('需要匹配的开发版Node包装与DLL');
  await browser.huaibao.diagnostics.cpu.start(); recording = true;
  page = await browser.newPage({ resources: { local: [{ url: "https://moli.cpu.fixture/", body: "<title>CPU fixture</title><div>local</div>", contentType: "text/html" }] } });
  await page.goto('https://moli.cpu.fixture/');
  await page.evaluate('function cpuExample(){let total=0;for(let i=0;i<2000000;i++)total+=Math.sqrt(i);return total;}cpuExample();');
  const result = await browser.huaibao.diagnostics.cpu.stop(); recording = false;
  await mkdir(dirname(output), { recursive: true }); await writeFile(output, JSON.stringify(result));
  console.log(JSON.stringify({ output, profiles: result.profiles.length, dataLoss: result.dataLoss }));
} finally {
  try { if (recording) await browser.huaibao.diagnostics.cpu.stop(); }
  finally { try { await page?.close(); } finally { await browser.close(); } }
}
