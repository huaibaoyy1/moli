import fs from 'node:fs/promises';
import path from 'node:path';
import { createRequire } from 'node:module';
const { createBrowser } = createRequire(import.meta.url)('../../../bindings/node/index.js');
const [url, configPath, libraryPath] = process.argv.slice(2);
if (!url || !configPath) throw new Error('用法：node Huaibao/examples/page-options/node.mjs <URL> <配置JSON路径> [Core动态库路径]');
const configFile = path.resolve(configPath);
const options = JSON.parse(await fs.readFile(configFile, 'utf8'));
const source = await fs.readFile(new URL('./probe.js', import.meta.url), 'utf8');
const browser = await createBrowser(libraryPath ? { libraryPath } : {});
let page;
try {
  page = await browser.newPage({ ...options, baseDir: options.baseDir ?? path.dirname(configFile) });
  await page.goto(url);
  console.log(await page.evaluate(source));
} finally {
  try { await page?.close(); } finally { await browser.close(); }
}
