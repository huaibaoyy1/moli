import {createRequire} from 'node:module';
const {createBrowser} = createRequire(import.meta.url)('../../../bindings/node');
const browser = await createBrowser();
let page;
try {
  page = await browser.newPage({
    baseDir: process.cwd(),
    emulation: {file: './Huaibao/examples/page-options/transport-profile.example.json'},
    userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/154.0.0.0 Safari/537.36',
    acceptLanguage: 'zh-CN,zh;q=0.9',
    userAgentData: {brands: [{brand: 'Chromium', version: '154'}, {brand: 'Google Chrome', version: '154'}], mobile: false, platform: 'Windows'},
  });
  await page.goto('https://tls.peet.ws/api/all');
  const data = await page.evaluate('JSON.parse(document.body.textContent)');
  console.log({ua: data.user_agent, http: data.http_version, ja4: data.tls?.ja4, tls: data.tls, http2: data.http2});
} catch (error) {
  console.error(error);
  process.exitCode = 1;
} finally {
  try { await page?.close(); } finally { await browser.close(); }
}
