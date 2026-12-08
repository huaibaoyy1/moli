import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';

const { createBrowser } = createRequire(import.meta.url)('../../../bindings/node/index.js');
const catalog = JSON.parse(await readFile(new URL('../MOLI_RESOURCE_OPTIONS.json', import.meta.url), 'utf8'));
const [name = 'localFile', libraryPath] = process.argv.slice(2);
const url = { localFile: 'https://moli.fixture/page.html', combined: 'https://app.example.test/index.html' }[name];
if (!url) throw new Error('用法：node Huaibao/examples/page-options/resources.mjs [localFile|combined] [Core 动态库路径]');
const browser = await createBrowser(libraryPath ? { libraryPath } : {});
let page;
try {
  page = await browser.newPage(catalog.cases[name].options);
  await page.goto(url);
  const proof = await page.evaluate('globalThis.resourceProof');
  if (proof !== 'shared-options') throw new Error(`本地资源结果不符：${String(proof)}`);
  console.log(proof);
} finally {
  try { await page?.close(); } finally { await browser.close(); }
}
