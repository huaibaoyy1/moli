import {createRequire} from 'node:module';
const {createBrowser} = createRequire(import.meta.url)('../../../bindings/node');
const browser = await createBrowser();
try {
  const page = await browser.newPage({
    emulation: 'chrome_154',
    proxy: 'http://127.0.0.1:7897',
    userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/154.0.0.0 Safari/537.36',
    userAgentData: {brands: [{brand: 'Chromium', version: '154'}, {brand: 'Google Chrome', version: '154'}], mobile: false, platform: 'Windows'},
  });
  await page.goto('https://tls.peet.ws/api/all');
  const report = await page.evaluate('JSON.parse(document.body.textContent)');
  console.log({ua: report.user_agent, http: report.http_version, ja4: report.tls?.ja4, tls: report.tls, http2: report.http2});
  await page.close();
} finally { await browser.close(); }
