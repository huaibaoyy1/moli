import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { Cdp } from '../../../scripts/quick-page.mjs';

const { createConfiguredPage } = createRequire(import.meta.url)('../page-options/create-page.cjs');
const options = JSON.parse(await readFile(new URL('./options.json', import.meta.url), 'utf8'));
const profile = JSON.parse(await readFile(new URL('./profile.json', import.meta.url), 'utf8'));
const { file, ...fingerprint } = options.fingerprint;
const inline = { ...options, fingerprint: { ...fingerprint, profile } };
const defaults=['Microsoft Huihui - Chinese (Simplified, PRC)','Microsoft Kangkang - Chinese (Simplified, PRC)','Microsoft Yaoyao - Chinese (Simplified, PRC)'].map((name,index)=>({voiceURI:name,name,lang:'zh-CN',localService:true,default:index===0}));
const endpoint = new URL(process.env.MOLI_ENDPOINT ?? 'http://127.0.0.1:27617');
assert.equal(endpoint.hostname, '127.0.0.1', '请连接本机开发版 Moli');
const response = await fetch(new URL('/json/version', endpoint), { signal: AbortSignal.timeout(5000) });
assert(response.ok, '无法查询 Moli 版本');
const { webSocketDebuggerUrl } = await response.json();
const socketUrl = new URL(webSocketDebuggerUrl);
assert.equal(socketUrl.origin, `ws://${endpoint.host}`);
assert.equal(socketUrl.pathname, '/devtools/browser/moli-browser');
const cdp = await Cdp.connect(webSocketDebuggerUrl, 10000);
const server = createServer((_request, reply) => reply.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' }).end('<!doctype html><title>Moli 配置示例</title>'));
const closed = () => new Promise(resolve => server.close(resolve));

try {
  await new Promise((resolve, reject) => { server.once('error', reject); server.listen(0, '127.0.0.1', resolve); });
  const url = `http://127.0.0.1:${server.address().port}/`;
  const cases = [
    ['file', options, profile.speechSynthesis.voices],
    ['inline', inline, profile.speechSynthesis.voices],
    ['omitted', {}, defaults],
    ['emulation-only', { ...inline, fingerprint: { ...inline.fingerprint, mode: 'emulation-only' } }, defaults],
    ['explicit-empty', { ...inline, fingerprint: { ...inline.fingerprint, profile:{...profile,speechSynthesis:{voices:[]}} } }, []],
    ['omitted-voices', { ...inline, fingerprint: { ...inline.fingerprint, profile:{...profile,speechSynthesis:{}} } }, defaults],
  ];
  // 在新 Page 上验证每种模式各自的 Realm 配置，测试间不复用页面状态。
  for (const [name, input, expected] of cases) {
    const page = await createConfiguredPage(cdp, input);
    try {
      const navigation = await page.send('Page.navigate', { url });
      assert(!navigation.errorText, navigation.errorText);
      const expression = `({title:document.title, cores:navigator.hardwareConcurrency, voices:speechSynthesis.getVoices().map(({voiceURI,name,lang,localService,default:isDefault})=>({voiceURI,name,lang,localService,default:isDefault}))})`;
      const result = await page.send('Runtime.evaluate', { expression, returnByValue: true });
      assert(!result.exceptionDetails, JSON.stringify(result.exceptionDetails));
      assert.equal(result.result.value.title, 'Moli 配置示例');
      assert.deepEqual(result.result.value.voices, expected, name);
      if (input.fingerprint) {
        assert.equal(result.result.value.cores, profile.navigator.hardwareConcurrency, name);
        const geometry = await page.send('Runtime.evaluate', { expression: '[innerWidth,innerHeight,screen.width,screen.height,devicePixelRatio]', returnByValue: true });
        const { innerWidth, innerHeight, width, height, devicePixelRatio } = profile.screen;
        assert.deepEqual(geometry.result.value, [innerWidth, innerHeight, width, height, devicePixelRatio], name);
      }
      if (input.fingerprint?.mode === 'full') {
        const expression = `['webgl','webgl2'].map(name=>{const ctx=document.createElement('canvas').getContext(name);const value=ctx.getParameter(ctx.MAX_VIEWPORT_DIMS);return [value.constructor.name,...value]})`;
        const arrays = await page.send('Runtime.evaluate', { expression, returnByValue: true });
        assert.deepEqual(arrays.result.value, [['Int32Array', 800, 600], ['Int32Array', 800, 600]], name);
      }
      console.log(`PASS ${name}`);
    } finally { await page.close(); }
  }
  await assert.rejects(createConfiguredPage(cdp, { ...options, fingerprint: { ...inline.fingerprint, file } }), /exactly one of file or profile/);
  console.log('PASS conflicting-sources');
} finally {
  cdp.socket.close();
  await closed();
}
