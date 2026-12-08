const assert = require('node:assert/strict');
const {resolve} = require('node:path');

/** 使用指定SDK目录验证本地HTML回填和页面读取；无参数，返回Promise，路径/原生/断言错误拒绝；不请求外站，先关Page再关Browser。 */
async function main() {
  if (!process.argv[2]) throw new Error('用法：node Huaibao/examples/sdk-basic.cjs <已解压SDK目录>');
  const {createBrowser} = require(resolve(process.argv[2]));
  const browser = await createBrowser();
  try {
    const page = await browser.newPage({resources: {local: [{url: 'https://example.test/', contentType: 'text/html', body: '<!doctype html><title>Huaibao</title><p id="demo">Huaibao ready</p>'}]}});
    try {
      await page.goto('https://example.test/');
      const text = await page.evaluate('document.getElementById("demo").textContent');
      assert.equal(text, 'Huaibao ready');
      console.log(text);
    } finally { await page.close(); }
  } finally { await browser.close(); }
}
main().catch(error => { console.error(error); process.exitCode = 1; });
