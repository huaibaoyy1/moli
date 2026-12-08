import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { readFile } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { createServer } from 'node:http';
import { resolve } from 'node:path';

/** 检查同步CSS写入与失效；无参数，返回结果快照，断言失败抛Error，退出前清理节点。 */
function cssProbe() {
  const root = document.createElement('div'); document.body.appendChild(root);
  const el = document.createElement('div'); root.appendChild(el);
  const style = el.style, result = {};
  const check = (name, value) => { if (!value) throw new Error(name); result[name] = true; };
  try {
    style.width = '12px'; style.height = '13px';
    check('named-write', style.width === '12px' && style.height === '13px');
    style.setProperty('width', '14px', 'important');
    check('important', style.width === '14px' && style.getPropertyPriority('width') === 'important');
    style.width = '15px';
    check('named-over-important', style.width === '15px' && style.getPropertyPriority('width') === '');
    style.width = 'invalid-value'; check('invalid-keeps-value', style.width === '15px');
    let reads = 0; const value = { toString() { reads++; return '15px'; } };
    style.width = value; style.width = value; check('conversion-even-same-value', reads === 2);
    let error = ''; try { style.width = { toString() { throw new Error('conversion'); } }; } catch (e) { error = e.message; }
    result.conversionException = [error, style.width]; style.width = '15px';
    style.margin = '1px 2px 3px 4px'; style.marginLeft = '9px';
    check('shorthand-longhand', style.marginLeft === '9px' && style.marginTop === '1px');
    style.setProperty('--size', '21px'); style.width = 'var(--size)';
    check('custom-var', style.getPropertyValue('--size') === '21px' && style.width.includes('var('));
    style.fontFamily = '"Case One", monospace'; style.fontFamily = '"Case Two", serif';
    check('font-family-update', style.fontFamily.includes('Case Two') && !style.fontFamily.includes('Case One'));
    style.cssText = 'width: 22px; color: red'; check('css-text-invalidates', style.width === '22px' && style.fontFamily === '');
    el.setAttribute('style', 'height: 24px; color: blue'); style.width = '23px';
    check('attribute-invalidates', style.height === '24px' && style.width === '23px' && style.color === 'blue');
    const observer = new MutationObserver(() => {}); observer.observe(el, { attributes: true, attributeOldValue: true });
    style.width = '25px'; const records = observer.takeRecords(); observer.disconnect();
    check('mutation-record', records.length === 1 && records[0].attributeName === 'style' && records[0].oldValue.includes('23px'));
    style.cssText = 'margin-left: 1px; margin-inline-start: 2px'; const before = style.cssText; style.marginLeft = '1px';
    result.logicalOrder = [before, style.cssText, style.marginLeft, style.marginInlineStart];
    style.backgroundImage = 'url("relative.png")'; check('relative-url', style.backgroundImage.includes('relative.png'));
    check('remove-property', style.removeProperty('background-image').includes('relative.png') && style.backgroundImage === '');
    const computed = getComputedStyle(el); error = ''; try { computed.width = '99px'; } catch (e) { error = e.name; }
    check('computed-readonly', error === 'NoModificationAllowedError');
    error = ''; try { CSSStyleDeclaration.prototype.setProperty.call({}, 'width', '1px'); } catch (e) { error = e.name; }
    check('invalid-receiver', error === 'TypeError');
    const frame = document.createElement('iframe'); root.appendChild(frame); const child = frame.contentDocument.createElement('div'); frame.contentDocument.body.appendChild(child);
    CSSStyleDeclaration.prototype.setProperty.call(child.style, 'width', '27px');
    check('cross-realm', child.style.width === '27px');
    const names = Object.getOwnPropertyNames(CSSStyleDeclaration.prototype);
    result.method = [CSSStyleDeclaration.prototype.setProperty.name, CSSStyleDeclaration.prototype.setProperty.length, names.includes('setProperty')];
    result.styleTag = [Object.prototype.toString.call(style), typeof CSSStyleProperties];
    style.width = '28px'; check('sync-geometry', el.offsetWidth === 28);
    const sheet = document.createElement('style'); sheet.textContent = '.css-case-a { color: rgb(1, 2, 3) } .css-case-b { color: rgb(4, 5, 6) }'; root.appendChild(sheet);
    style.color = ''; el.setAttribute('CLASS', 'css-case-a'); const first = getComputedStyle(el).color; el.className = 'css-case-b';
    check('class-style-invalidation', first === 'rgb(1, 2, 3)' && getComputedStyle(el).color === 'rgb(4, 5, 6)');
    el.setAttributeNS('urn:css-case', 'case:DATA-State', 'before'); el.setAttributeNS('urn:css-case', 'case:DATA-State', 'after');
    check('namespaced-attribute', el.getAttributeNS('urn:css-case', 'DATA-State') === 'after');
    return result;
  } finally { root.remove(); }
}

if (process.argv.includes('--serve')) {
  const html = `<!doctype html><body><script>try{document.body.textContent=JSON.stringify({ua:navigator.userAgent,at:new Date().toISOString(),result:(${cssProbe.toString()})()});}catch(e){document.body.textContent=JSON.stringify({error:String(e)});}</script>`;
  const routes = new Map(['resources/testharness.js', 'resources/testharnessreport.js', 'resources/moli-wpt-adapter.js', 'ported/cssom/cssstyledeclaration-basic.html'].map(name => [`/wpt/${name}`, resolve('moli-wpt-compat/fixtures/wpt', name)]));
  /** req只匹配既定fixture路径；res返回脚本或页面，文件读取失败返回500，不接收任意文件路径。 */
  createServer(async (req, res) => {
    if (req.url === '/') { res.setHeader('Content-Type', 'text/html; charset=utf-8'); res.end(html); return; }
    const path = routes.get(req.url); if (!path) { res.writeHead(404); res.end(); return; }
    try {
      let body = await readFile(path, 'utf8'); const js = path.endsWith('.js');
      if (!js) body += '<script>add_completion_callback(()=>{document.body.textContent=JSON.stringify({...__moliWptReport,ua:navigator.userAgent,at:new Date().toISOString()});});</script>';
      res.setHeader('Content-Type', js ? 'text/javascript' : 'text/html; charset=utf-8'); res.end(body);
    } catch (error) { res.writeHead(500); res.end(String(error)); }
  }).listen(18739, '127.0.0.1', () => console.log('http://127.0.0.1:18739/'));
} else {
  const { createBrowser } = createRequire(import.meta.url)('../bindings/node');
  const libraryPath = resolve(process.argv[2] ?? 'target/quick-dev/huaibao.dll');
  const browser = await createBrowser({ libraryPath }); let page;
  try {
    const local = [{ url: 'https://css.fixture/', body: '<!doctype html><body></body>', contentType: 'text/html' }];
    for (const name of ['resources/testharness.js', 'resources/testharnessreport.js', 'resources/moli-wpt-adapter.js', 'ported/cssom/cssstyledeclaration-basic.html']) {
      local.push({ url: `https://css.fixture/wpt/${name}`, file: resolve('moli-wpt-compat/fixtures/wpt', name), contentType: name.endsWith('.js') ? 'text/javascript' : 'text/html' });
    }
    page = await browser.newPage({ resources: { local } }); await page.goto('https://css.fixture/');
    const result = await page.evaluate(`(${cssProbe.toString()})()`);
    await page.goto('https://css.fixture/wpt/ported/cssom/cssstyledeclaration-basic.html');
    const wpt = await page.evaluate(`new Promise(resolve=>{if(window.__moliWptReport?.complete)resolve(__moliWptReport);else add_completion_callback(()=>resolve(__moliWptReport));})`);
    console.log(JSON.stringify({ libraryPath, sha256: createHash('sha256').update(await readFile(libraryPath)).digest('hex'), result, wpt }));
    assert.equal(wpt.complete, true); assert.ok(wpt.tests.length > 0); assert.deepEqual(wpt.tests.filter(t => t.status !== 'PASS'), []);
  } finally { try { await page?.close(); } finally { await browser.close(); } }
}
