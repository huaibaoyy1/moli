// ServiceWorker 专有接口：构造参数检查、成员取值与报错原文。配 --env service 使用。
self.TESTS = (() => {
  const msg = async f => { try { const v = await f(); return v === undefined ? 'undefined' : v === null ? 'null' : typeof v === 'object' ? Object.prototype.toString.call(v) + (Array.isArray(v) ? v.length + Object.isFrozen(v) : '') : String(v); } catch (e) { return `${e.name}: ${e.message}`; } };
  const t = [], a = (n, f) => t.push([n, () => msg(f)]);
  const R = new Request('/x');
  const inits = { FetchEvent: { request: R }, NotificationEvent: { notification: 1 }, SyncEvent: { tag: 't' }, PeriodicSyncEvent: { tag: 't' }, PushEvent: {}, InstallEvent: {}, PushSubscriptionChangeEvent: {}, ExtendableCookieChangeEvent: {}, BackgroundFetchEvent: {}, BackgroundFetchUpdateUIEvent: {}, PaymentRequestEvent: {}, CanMakePaymentEvent: {}, AbortPaymentEvent: {}, Clients: {}, Client: {}, WindowClient: {}, PushMessageData: {}, CookieStore: {}, CookieStoreManager: {} };
  for (const k in inits) {
    a(k + ' 0', () => new self[k]()); a(k + ' call', () => self[k]('x')); a(k + ' 1', () => new self[k]('x')); a(k + ' empty', () => new self[k]('x', {})); a(k + ' ok', () => new self[k]('x', inits[k])); a(k + ' bad', () => new self[k]('x', 5));
    let e; try { e = new self[k]('x', inits[k]); } catch { continue; }
    for (let p = Object.getPrototypeOf(e); p !== ExtendableEvent.prototype && p !== Object.prototype && p; p = Object.getPrototypeOf(p)) for (const n of Object.getOwnPropertyNames(p)) if (n !== 'constructor') {
      const d = Object.getOwnPropertyDescriptor(p, n);
      if (d.get) { a(`${k}.${n}`, () => d.get.call(e) instanceof Promise ? 'Promise' : d.get.call(e)); a(`${k}.${n} brand`, () => d.get.call({})); } else { a(`${k}.${n}()`, () => e[n]()); a(`${k}.${n}(1)`, () => e[n]({})); a(`${k}.${n} brand`, () => d.value.call({}, 1)); }
    }
  }
  a('push str', async () => { const d = new PushEvent('push', { data: '{"a":1}' }).data; return [d.text(), JSON.stringify(d.json()), d.bytes().length, d.arrayBuffer().byteLength, d.blob().size, d.blob().type].join(); });
  a('push bad', () => new PushEvent('push', { data: {} }).data); a('push buf', () => new PushEvent('push', { data: new Uint8Array([65]) }).data.text());
  a('fetch bad', () => new FetchEvent('f', { request: {} })); a('client', () => self.serviceWorker.state); a('cs', () => [cookieStore, cookieStore === cookieStore, Object.prototype.toString.call(cookieStore)].join());
  a('cs get', () => cookieStore.getAll()); a('cs set', () => cookieStore.set('a', 'b')); a('cs get2', async () => JSON.stringify(await cookieStore.getAll())); a('reg.cookies', () => registration.cookies); a('subs', async () => JSON.stringify(await registration.cookies.getSubscriptions()));
  a('install', () => self.__i ?? 'none'); a('url', () => typeof URL.createObjectURL);
  a('badge', () => navigator.setAppBadge(1)); a('badge2', () => navigator.clearAppBadge()); a('badge3', () => navigator.setAppBadge(-1));
  a('bubbles', () => { const e = new FetchEvent('f', { request: R, bubbles: 1, cancelable: 1, composed: 1 }); return [e.bubbles, e.cancelable, e.composed, e.isTrusted, e instanceof ExtendableEvent, e.request === R].join(); });
  return t;
})();
