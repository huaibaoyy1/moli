import { createRequire } from 'node:module';
import { writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';

const require = createRequire(import.meta.url);
const { createBrowser } = require('../../../bindings/node/index.js');
const url = process.argv[2] ?? 'http://127.0.0.1:8769/';
const file = process.argv[3];
const libraryPath = resolve(process.env.MOLI_LIBRARY_PATH ?? 'target/quick-dev/huaibao.dll');
const browser = await createBrowser({ libraryPath });
try {
  const page = await browser.newPage();
  try {
    await page.huaibao.network.startTiming();
    await page.goto(url);
    await page.evaluate("fetch('/slow').then(response => response.text())");
    const report = await page.huaibao.network.getTimings();
    const json = JSON.stringify(report, null, 2) + '\n';
    if (file) await writeFile(resolve(file), json, { flag: 'wx' });
    process.stdout.write(json);
  } finally { await page.close(); }
} finally { await browser.close(); }
