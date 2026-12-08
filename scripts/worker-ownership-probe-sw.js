const runId = new URL(self.location.href).searchParams.get('run') || 'unscoped';
const cacheName = `worker-ownership-probe-${runId}`;

/**
 * 解析对象属性所属原型并记录事件的标准成员形状。
 * @param {Event} event 原生ServiceWorker事件。
 * @param {string} name 样本事件名。
 * @param {string[]} properties 待检查的公开属性。
 * @param {string[]} methods 待检查的原型方法。
 * @returns {object} 可写入CacheStorage的事件形状快照。
 * @throws 原型访问异常由事件处理器的waitUntil promise拒绝。
 * @注意 非法receiver探针在真实事件派发期间仅调用伪造对象，避免改变原事件状态。
 */
function inspect(event, name, properties, methods) {
  const locate = key => {
    for (let owner = Object.getPrototypeOf(event); owner; owner = Object.getPrototypeOf(owner)) {
      const descriptor = Object.getOwnPropertyDescriptor(owner, key);
      if (descriptor) return { owner: owner.constructor?.name ?? null, descriptor };
    }
    return null;
  };
  const fields = Object.fromEntries(properties.map(key => {
    const found = locate(key);
    let readable = false;
    try { void event[key]; readable = true; } catch {}
    return [key, { own: Object.prototype.hasOwnProperty.call(event, key), owner: found?.owner ?? null, readable }];
  }));
  const methodShapes = Object.fromEntries(methods.map(key => {
    const found = locate(key);
    let illegalReceiver = false;
    if (typeof found?.descriptor.value === 'function') {
      try { found.descriptor.value.call({}); } catch (error) { illegalReceiver = error instanceof TypeError; }
    }
    return [key, { own: Object.prototype.hasOwnProperty.call(event, key), owner: found?.owner ?? null, illegalReceiver }];
  }));
  return { name, own: Object.getOwnPropertyNames(event), fields, methods: methodShapes, trusted: event.isTrusted };
}

/**
 * 记录从ExtendableMessageEvent.source取得的原生Client/WindowClient形状。
 * @param {Client|WindowClient|null} client ServiceWorker消息事件的source。
 * @returns {Promise<object|null>} 字段与方法原型归属样本。
 * @throws 代理原型陷阱异常或方法非法receiver拒绝由message事件的waitUntil promise传播。
 * @注意 从真实同源iframe向Worker发消息，避免自行构造伪Client。
 */
async function inspectClient(client) {
  if (!client) return null;
  const locate = key => {
    for (let owner = Object.getPrototypeOf(client); owner; owner = Object.getPrototypeOf(owner)) {
      const descriptor = Object.getOwnPropertyDescriptor(owner, key);
      if (descriptor) return { owner: owner.constructor?.name ?? null, descriptor };
    }
    return null;
  };
  const fields = Object.fromEntries(['id', 'url', 'type', 'frameType', 'lifecycleState', 'visibilityState', 'focused'].map(key => {
    const found = locate(key);
    return [key, { own: Object.prototype.hasOwnProperty.call(client, key), owner: found?.owner ?? null, readable: (() => { try { void client[key]; return true; } catch { return false; } })() }];
  }));
  const methods = {};
  for (const key of ['postMessage', 'focus', 'navigate']) {
    const found = locate(key);
    let illegalReceiver = false;
    if (typeof found?.descriptor.value === 'function') {
      try {
        const result = found.descriptor.value.call({});
        if (result && typeof result.then === 'function') {
          let timer;
          illegalReceiver = await Promise.race([
            Promise.resolve(result).then(() => false, error => error instanceof TypeError),
            new Promise(resolve => { timer = setTimeout(() => resolve(false), 1000); }),
          ]);
          clearTimeout(timer);
        }
      } catch (error) { illegalReceiver = error instanceof TypeError; }
    }
    methods[key] = { own: Object.prototype.hasOwnProperty.call(client, key), owner: found?.owner ?? null, illegalReceiver };
  }
  return { own: Object.getOwnPropertyNames(client), fields, methods };
}

/**
 * 将真实事件快照写入本轮独占缓存。
 * @param {string} name 事件记录名。
 * @param {object} shape 可序列化的事件快照。
 * @returns {Promise<void>} 缓存写入完成后兑现。
 * @throws CacheStorage不可用或写入失败时拒绝，事件处理器通过waitUntil保活。
 * @注意 缓存名由注册URL的唯一run参数隔离，测试结束由页面注销并删除。
 */
async function save(name, shape) {
  const cache = await caches.open(cacheName);
  await cache.put(new URL(`samples/${name}.json`, self.registration.scope), new Response(JSON.stringify({ name, shape, trusted: shape.trusted })));
}

self.addEventListener('install', event => {
  const shape = inspect(event, 'install', ['type', 'bubbles', 'cancelable', 'composed'], ['waitUntil']);
  event.waitUntil(Promise.all([save('install', shape), self.skipWaiting()]));
});

self.addEventListener('activate', event => {
  const shape = inspect(event, 'activate', ['type', 'bubbles', 'cancelable', 'composed'], ['waitUntil']);
  event.waitUntil(Promise.all([save('activate', shape), self.clients.claim()]));
});

self.addEventListener('fetch', event => {
  const requestUrl = new URL(event.request.url);
  const scopePath = new URL(self.registration.scope).pathname;
  if (!requestUrl.pathname.startsWith(scopePath) || !requestUrl.pathname.endsWith('/probe-request')) return;
  const shape = inspect(event, 'fetch', ['type', 'request', 'clientId', 'resultingClientId', 'isReload', 'handled', 'preloadResponse'], ['preventDefault', 'waitUntil', 'respondWith']);
  event.respondWith(new Response(`worker-ownership:${runId}`, { headers: { 'x-worker-ownership-probe': runId } }));
  event.waitUntil(save('fetch', shape));
});

self.addEventListener('message', event => {
  if (event.data?.probe !== runId) return;
  const shape = inspect(event, 'message', ['type', 'data', 'origin', 'lastEventId', 'source', 'ports'], ['preventDefault', 'waitUntil']);
  event.waitUntil(inspectClient(event.source).then(sourceClient => save('message', { ...shape, sourceClient })));
});
