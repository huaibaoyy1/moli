import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { resolve } from 'node:path';

const libraryPath = resolve(process.argv[2] ?? 'target/quick-dev/huaibao.dll');
const output = resolve(process.argv[3] ?? 'doc/evidence/ANCESTOR_ORIGINS_20261016_CORE.json');
const { createBrowser } = createRequire(import.meta.url)(resolve('bindings/node/index.js'));
const results = [];
const reports = new Map();
const servers = [];
const origins = [];
let browser;
let count = 0;

/** 只读取真实原生返回值；参数为Location，无宿主闭包，返回可序列化快照；错误记录原样，不包装/修改标准API。 */
function snapshot(loc, Type = DOMStringList) {
  const list = loc.ancestorOrigins;
  const proto = Object.getPrototypeOf(list);
  const descriptor = Object.getOwnPropertyDescriptor(Type.prototype, 'length');
  const values = Array.from(list);
  let badItem = false, badContains = false, badLength = false, badConstructor = false;
  try { Type.prototype.item.call({}, 0); } catch (e) { badItem = e.name === 'TypeError'; }
  try { Type.prototype.contains.call({}, 'x'); } catch (e) { badContains = e.name === 'TypeError'; }
  try { descriptor.get.call({}); } catch (e) { badLength = e.name === 'TypeError'; }
  try { new Type(); } catch (e) { badConstructor = e.name === 'TypeError'; }
  return { values, array: Array.isArray(list), tag: Object.prototype.toString.call(list), proto: proto === Type.prototype, stable: list === loc.ancestorOrigins, ownKeys: Object.keys(list), ownLength: Object.hasOwn(list, 'length'), item0: typeof list.item === 'function' ? list.item(0) : 'missing', missing: typeof list.item === 'function' ? list.item(list.length) : 'missing', containsFirst: typeof list.contains === 'function' ? list.contains(values[0] ?? '') : null, containsMissing: typeof list.contains === 'function' ? list.contains('not-an-origin') : null, borrowed: values.length ? Type.prototype.item.call(list, 0) : null, length: list.length, readonly: values.length ? Reflect.set(list, '0', 'spoof') === false : null, badItem, badContains, badLength, badConstructor };
}

/** 验证类型与原生receiver；参数为实际快照和期望origin数组，无返回值，失败抛断言；不将Array误当DOMStringList。 */
function verify(actual, expected) {
  assert.deepEqual(actual.values, expected);
  assert.equal(actual.array, false);
  assert.equal(actual.tag, '[object DOMStringList]');
  assert.equal(actual.proto, true);
  assert.equal(actual.stable, true);
  assert.equal(actual.ownLength, false);
  assert.deepEqual(actual.ownKeys, expected.map((_, i) => String(i)));
  assert.equal(actual.length, expected.length);
  assert.equal(actual.item0, expected[0] ?? null);
  assert.equal(actual.missing, null);
  assert.equal(actual.containsMissing, false);
  if (expected.length) { assert.equal(actual.containsFirst, true); assert.equal(actual.borrowed, expected[0]); assert.equal(actual.readonly, true); }
  for (const key of ['badItem', 'badContains', 'badLength', 'badConstructor']) assert.equal(actual[key], true, key);
}

/** 限定真实宿主等待；参数为Promise及标签，返回结果，超时拒绝；不声称Core已取消。 */
async function bounded(operation, label) {
  let timer;
  try { return await Promise.race([operation, new Promise((_, reject) => { timer = setTimeout(() => reject(new Error(`ancestor origins timeout: ${label}`)), 8000); })]); }
  finally { clearTimeout(timer); }
}

/** 等待frame实际HTTP上报；参数为唯一token，返回原生快照，超时抛错；HTTP仅作报告传输，不替代跨源权限校验。 */
async function report(token) {
  const deadline = Date.now() + 5000;
  while (!reports.has(token)) { if (Date.now() >= deadline) throw new Error(`frame report timeout: ${token}`); await new Promise(resolve => setTimeout(resolve, 10)); }
  return reports.get(token);
}

/** 启动本地多源fixture；无参数，返回空，监听错误拒绝；只用自编Moli作为SUT，三个端口表示三个真实origin。 */
async function fixtures() {
  for (let i = 0; i < 3; i++) {
    const server = createServer(async (request, response) => {
      const url = new URL(request.url, `http://${request.headers.host}`);
      if (url.pathname === '/report') {
        let body = ''; for await (const chunk of request) body += chunk;
        const value = JSON.parse(body); reports.set(value.token, value); response.end('ok'); return;
      }
      response.setHeader('Content-Type', 'text/html');
      if (url.pathname === '/header') response.setHeader('Referrer-Policy', 'no-referrer');
      const script = `const take=${snapshot.toString()};const params=new URL(location.href).searchParams;const token=params.get('token');if(token){const value={token,origin:window.origin,snapshot:take(location)};fetch('/report',{method:'POST',body:JSON.stringify(value)}).catch(()=>{});}const next=params.get('next');if(next){const f=document.createElement('iframe');f.src=next;document.body.appendChild(f);}`;
      const html = `<!doctype html><title>ancestor fixture</title><body><script>${script}</script>`;
      if (url.pathname === '/slow') setTimeout(() => response.end(html), 150); else response.end(html);
    });
    await new Promise((done, reject) => { server.once('error', reject); server.listen(0, '127.0.0.1', done); });
    servers.push(server); origins.push(`http://127.0.0.1:${server.address().port}`);
  }
}

/** 独立Page执行一类合同；参数为名称与操作，返回空；记录真实失败并继续其余用例，最后统一非零退出。 */
async function test(name, operation) {
  let page;
  const row = { name, values: null, error: null };
  try { page = await browser.newPage({ proxy: null }); await page.goto(origins[0]); row.values = await bounded(operation(page, row), name); }
  catch (error) { row.error = error.stack; }
  finally { await page?.close(); }
  results.push(row);
}

const take = `(${snapshot.toString()})`;
try {
  await fixtures();
  browser = await createBrowser({ libraryPath });
  await test('top-level-native-type', async (page, row) => { const value = row.values = await page.evaluate(`${take}(location)`); verify(value, []); return value; });
  await test('blank-three-level-and-borrowed-getter', async (page, row) => {
    const value = row.values = await page.evaluate(`(()=>{const first=document.createElement('iframe');document.body.appendChild(first);const second=first.contentDocument.createElement('iframe');first.contentDocument.body.appendChild(second);const third=second.contentDocument.createElement('iframe');second.contentDocument.body.appendChild(third);const get=Object.getOwnPropertyDescriptor(location,'ancestorOrigins').get;let bad=false;try{get.call({})}catch(e){bad=e instanceof TypeError}return {one:${take}(first.contentWindow.location,first.contentWindow.DOMStringList),two:${take}(second.contentWindow.location,second.contentWindow.DOMStringList),three:${take}(third.contentWindow.location,third.contentWindow.DOMStringList),borrowed:Array.from(get.call(third.contentWindow.location)),realm:Object.getPrototypeOf(third.contentWindow.location.ancestorOrigins)===third.contentWindow.DOMStringList.prototype,bad}})()`);
    verify(value.one, [origins[0]]); verify(value.two, [origins[0], origins[0]]); verify(value.three, [origins[0], origins[0], origins[0]]);
    assert.deepEqual(value.borrowed, [origins[0], origins[0], origins[0]]); assert.equal(value.realm, true); assert.equal(value.bad, true); return value;
  });
  await test('three-cross-origin-levels', async (page, row) => {
    const prefix = `chain-${++count}`;
    const leaf = `${origins[0]}/frame?token=${prefix}-leaf`;
    const middle = `${origins[2]}/frame?token=${prefix}-middle&next=${encodeURIComponent(leaf)}`;
    const outer = `${origins[1]}/frame?token=${prefix}-outer&next=${encodeURIComponent(middle)}`;
    await page.evaluate(`(()=>{const f=document.createElement('iframe');f.id='cross';f.src=${JSON.stringify(outer)};document.body.appendChild(f)})()`);
    const values = row.values = await Promise.all(['outer', 'middle', 'leaf'].map(name => report(`${prefix}-${name}`)));
    verify(values[0].snapshot, [origins[0]]); verify(values[1].snapshot, [origins[1], origins[0]]); verify(values[2].snapshot, [origins[2], origins[1], origins[0]]);
    const security = await page.evaluate(`(()=>{const loc=document.getElementById('cross').contentWindow.location;try{Object.getOwnPropertyDescriptor(location,'ancestorOrigins').get.call(loc);return 'allowed'}catch(e){return e.name}})()`);
    assert.equal(security, 'SecurityError'); return { values, security };
  });
  await test('detached-location-and-retained-list', async (page, row) => {
    const value = row.values = await page.evaluate(`(()=>{const f=document.createElement('iframe');document.body.appendChild(f);const loc=f.contentWindow.location,Type=f.contentWindow.DOMStringList,old=loc.ancestorOrigins;const before=Array.from(old);f.remove();const empty=loc.ancestorOrigins;return {before,old:Array.from(old),after:${take}(loc,Type),replaced:old!==empty,stable:empty===loc.ancestorOrigins}})()`);
    assert.deepEqual(value.before, [origins[0]]); assert.deepEqual(value.old, [origins[0]]); verify(value.after, []); assert.equal(value.replaced, true); assert.equal(value.stable, true); return value;
  });
  await test('no-referrer-blank-snapshot-and-child', async (page, row) => {
    const value = row.values = await page.evaluate(`(()=>{const f=document.createElement('iframe');f.referrerPolicy='no-referrer';document.body.appendChild(f);const old=f.contentWindow.location.ancestorOrigins;f.referrerPolicy='';const child=f.contentDocument.createElement('iframe');f.contentDocument.body.appendChild(child);return {first:Array.from(old),after:Array.from(f.contentWindow.location.ancestorOrigins),child:${take}(child.contentWindow.location,child.contentWindow.DOMStringList)}})()`);
    assert.deepEqual(value.first, ['null']); assert.deepEqual(value.after, ['null']); verify(value.child, [origins[0], 'null']); return value;
  });
  await test('navigation-policy-snapshot-and-old-location', async (page, row) => {
    const value = row.values = await page.evaluate(`(async()=>{const f=document.createElement('iframe');f.referrerPolicy='no-referrer';f.src=${JSON.stringify(origins[0] + '/slow')};const loaded=new Promise(resolve=>f.onload=resolve);document.body.appendChild(f);const loc=f.contentWindow.location;const old=loc.ancestorOrigins;const initial=Array.from(old);f.referrerPolicy='';await loaded;const loadedValue=Array.from(f.contentWindow.location.ancestorOrigins);const oldValue=Array.from(loc.ancestorOrigins);const initialLocationReused=loc===f.contentWindow.location;await new Promise(resolve=>{f.onload=resolve;f.src=${JSON.stringify(origins[0] + '/frame')};});return {initial,loadedValue,oldValue,initialLocationReused,oldAfterNext:Array.from(loc.ancestorOrigins),retained:Array.from(old),next:${take}(f.contentWindow.location,f.contentWindow.DOMStringList)}})()`);
    assert.deepEqual(value.initial, ['null']); assert.deepEqual(value.loadedValue, ['null']); assert.deepEqual(value.oldValue, ['null']); assert.equal(value.initialLocationReused, true); assert.deepEqual(value.oldAfterNext, []); assert.deepEqual(value.retained, ['null']); verify(value.next, [origins[0]]); return value;
  });
  await test('response-referrer-header-does-not-mask-ancestors', async (page, row) => {
    const token = `header-${++count}`;
    await page.evaluate(`(()=>{const f=document.createElement('iframe');f.src=${JSON.stringify(origins[1] + '/header?token=' + token)};document.body.appendChild(f)})()`);
    const value = row.values = await report(token); verify(value.snapshot, [origins[0]]); return value;
  });
  await test('opaque-parent-origin-in-descendant', async (page, row) => {
    const prefix = `opaque-${++count}`;
    const child = `${origins[2]}/frame?token=${prefix}-child`;
    const parent = `${origins[1]}/frame?token=${prefix}-parent&next=${encodeURIComponent(child)}`;
    await page.evaluate(`(()=>{const f=document.createElement('iframe');f.setAttribute('sandbox','allow-scripts');f.src=${JSON.stringify(parent)};document.body.appendChild(f)})()`);
    const values = row.values = await Promise.all(['parent', 'child'].map(name => report(`${prefix}-${name}`)));
    assert.equal(values[0].origin, 'null'); assert.equal(values[1].origin, 'null', 'descendant retains ancestor sandboxed origin'); verify(values[0].snapshot, [origins[0]]); verify(values[1].snapshot, ['null', origins[0]]); return values;
  });
  await test('indexeddb-list-reuses-native-brand', async (page, row) => {
    const value = row.values = await page.evaluate(`(async()=>{const request=indexedDB.open('ancestor-domstringlist',1);request.onupgradeneeded=()=>request.result.createObjectStore('s');const db=await new Promise((resolve,reject)=>{request.onsuccess=()=>resolve(request.result);request.onerror=()=>reject(request.error)});try{return {tag:Object.prototype.toString.call(db.objectStoreNames),proto:Object.getPrototypeOf(db.objectStoreNames)===Object.getPrototypeOf(location.ancestorOrigins),item:DOMStringList.prototype.item.call(db.objectStoreNames,0),contains:DOMStringList.prototype.contains.call(db.objectStoreNames,'s')}}finally{db.close()}})()`);
    assert.deepEqual(value, { tag: '[object DOMStringList]', proto: true, item: 's', contains: true }); return value;
  });
} finally { try { await browser?.close(); } finally { for (const server of servers) { server.closeAllConnections(); await new Promise(done => server.close(done)); } } }
const reportValue = { collectedAt: new Date().toISOString(), sut: { libraryPath, sha256: createHash('sha256').update(await readFile(libraryPath)).digest('hex') }, oracle: '未采集：这里只运行Moli原生合同，多级WPT单独记录', origins, passed: results.filter(value => !value.error).length, failed: results.filter(value => value.error).length, results };
await writeFile(output, JSON.stringify(reportValue, null, 2));
console.log(JSON.stringify({ passed: reportValue.passed, failed: reportValue.failed, failures: results.filter(value => value.error).map(value => ({ name: value.name, error: value.error.split('\n')[0] })) }));
assert.equal(reportValue.failed, 0, 'ancestor origins native contract failures');
