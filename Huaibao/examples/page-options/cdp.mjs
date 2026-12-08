import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { Cdp } from '../../../scripts/quick-page.mjs';

const { createConfiguredPage } = createRequire(import.meta.url)('./create-page.cjs');
const options = JSON.parse(await readFile(new URL('../MOLI_PAGE_OPTIONS.json', import.meta.url), 'utf8'));
if (!process.env.MOLI_ENDPOINT) throw new Error('请设置 MOLI_ENDPOINT 为自有 Moli 服务地址');
const response = await fetch(new URL('/json/version', process.env.MOLI_ENDPOINT));
if (!response.ok) throw new Error(`读取 Moli 服务信息失败：${response.status}`);
const version = await response.json();
if (new URL(version.webSocketDebuggerUrl).pathname !== '/devtools/browser/moli-browser') throw new Error('目标不是 Moli 服务');
const cdp = await Cdp.connect(version.webSocketDebuggerUrl, 15000);
let page;
try {
  page = await createConfiguredPage(cdp, options);
  console.log(await page.send('Runtime.evaluate', { expression: 'navigator.userAgent', returnByValue: true }));
  await page.send('Page.navigate', { url: 'https://moli.fixture/config' });
} finally {
  try { await page?.close(); } finally { cdp.socket.close(); }
}
