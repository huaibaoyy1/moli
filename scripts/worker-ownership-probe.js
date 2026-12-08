/**
 * 核验 Worker 事件成员归属和 ServiceWorker 生命周期对象形状。
 * @returns {Promise<{failures: Array, samples: Array, unsupported: Array}>} 返回可比较的样本；单项运行错误写入 failures。
 * @throws 不向调用方抛出异步错误；所有错误均收集到结果。
 * @注意 在主线程Realm调用；ServiceWorker测试仅注册本次唯一scope并在finally注销。
 */
(() => {
  const failures = [];
  const samples = [];
  const unsupported = [];
  const check = (condition, label, actual) => {
    if (!condition) failures.push({ label, actual });
  };
  /**
   * 查找属性所在原型层。
   * @param {object} value 被检查的对象。
   * @param {string} name 属性名。
   * @returns {{owner: object, descriptor: PropertyDescriptor}|null} 找到的属性描述符。
   * @throws 对象代理的原型或描述符陷阱可能抛错，由调用方统一捕获。
   * @注意 只沿原型链查找，不把实例自有字段误作原型成员。
   */
  const findProperty = (value, name) => {
    for (let owner = Object.getPrototypeOf(value); owner; owner = Object.getPrototypeOf(owner)) {
      const descriptor = Object.getOwnPropertyDescriptor(owner, name);
      if (descriptor) return { owner, descriptor };
    }
    return null;
  };
  /**
   * 记录事件属性与方法的实例/原型归属及非法receiver表现。
   * @param {Event} event 待检查事件。
   * @param {string} name 样本名称。
   * @param {string[]} properties 应由原型提供的属性。
   * @param {string[]} methods 应由原型提供的方法。
   * @returns {object} JSON可序列化的事件描述样本。
   * @throws 属性代理陷阱错误传播给测试边界并记录为失败。
   * @注意 对合法实例调用getter；对伪造receiver调用方法并要求TypeError。
   */
  const inspectEvent = (event, name, properties, methods) => {
    const own = Object.getOwnPropertyNames(event);
    const fields = {};
    for (const property of properties) {
      const found = findProperty(event, property);
      const isOwn = Object.prototype.hasOwnProperty.call(event, property);
      let readable = false;
      try { void event[property]; readable = true; } catch {}
      fields[property] = { own: isOwn, owner: found?.owner?.constructor?.name ?? null, readable };
      check(!isOwn && !!found && readable, `${name}.${property} is inherited and readable`, fields[property]);
      if (found?.descriptor.get) {
        try { found.descriptor.get.call(event); } catch (error) { check(false, `${name}.${property} getter accepts instance`, `${error.name}: ${error.message}`); }
        let rejects = false;
        try { found.descriptor.get.call({}); } catch (error) { rejects = error instanceof TypeError; }
        check(rejects, `${name}.${property} getter rejects illegal receiver`, rejects);
      }
    }
    const methodSamples = {};
    for (const method of methods) {
      const found = findProperty(event, method);
      const isOwn = Object.prototype.hasOwnProperty.call(event, method);
      let illegalReceiver = false;
      if (typeof found?.descriptor.value === 'function') {
        try { found.descriptor.value.call({}); } catch (error) { illegalReceiver = error instanceof TypeError; }
      }
      methodSamples[method] = { own: isOwn, owner: found?.owner?.constructor?.name ?? null, illegalReceiver };
      check(!isOwn && typeof found?.descriptor.value === 'function', `${name}.${method} is inherited`, methodSamples[method]);
      check(illegalReceiver, `${name}.${method} rejects illegal receiver`, methodSamples[method]);
    }
    const trusted = Object.getOwnPropertyDescriptor(event, 'isTrusted');
    return { name, own, fields, methods: methodSamples, trusted: trusted ? { own: true, enumerable: trusted.enumerable, configurable: trusted.configurable, getter: typeof trusted.get, setter: typeof trusted.set } : null };
  };
  /**
   * 在同源fixture上等待指定缓存记录。
   * @param {Cache} cache 本轮Worker fixture缓存。
   * @param {URL} scopeUrl ServiceWorker独占scope。
   * @param {string} key 缓存记录名。
   * @returns {Promise<object|null>} 解码的事件样本，超时则null。
   * @throws 缓存读取或JSON解析错误由调用方捕获。
   * @注意 采用短轮询是为了不依赖ServiceWorkerContainer.ready对当前文档scope的隐式等待。
   */
  const readSample = async (cache, scopeUrl, key) => {
    const request = new URL(`samples/${key}.json`, scopeUrl);
    for (let attempt = 0; attempt < 50; attempt++) {
      const response = await cache.match(request);
      if (response) return response.json();
      await new Promise(resolve => setTimeout(resolve, 20));
    }
    return null;
  };
  /**
   * 执行专用Worker事件归属探针。
   * @returns {Promise<void>} 将样本或失败写入外层数组。
   * @throws Worker创建、脚本执行或消息错误均转换为失败记录。
   * @注意 Blob URL只用于Dedicated Worker；ServiceWorker使用本地fixture脚本。
   */
  const probeDedicatedWorker = async () => {
    const source = `
      const locate = (value, name) => { for (let owner = Object.getPrototypeOf(value); owner; owner = Object.getPrototypeOf(owner)) { const descriptor = Object.getOwnPropertyDescriptor(owner, name); if (descriptor) return { owner: owner.constructor?.name ?? null, descriptor }; } return null; };
      const inspect = (value, name, props, methods) => {
        const fields = Object.fromEntries(props.map(key => { const found = locate(value, key); return [key, { own: Object.prototype.hasOwnProperty.call(value, key), owner: found?.owner ?? null, readable: (() => { try { void value[key]; return true; } catch { return false; } })() }]; }));
        const calls = Object.fromEntries(methods.map(key => { const found = locate(value, key); let illegalReceiver = false; if (typeof found?.descriptor.value === 'function') { try { found.descriptor.value.call({}); } catch (error) { illegalReceiver = error instanceof TypeError; } } return [key, { own: Object.prototype.hasOwnProperty.call(value, key), owner: found?.owner ?? null, illegalReceiver }]; }));
        return { name, own: Object.getOwnPropertyNames(value), fields, methods: calls };
      };
      const event = new Event('worker-probe', { bubbles: true, cancelable: true, composed: true });
      const message = new MessageEvent('message', { data: { probe: true }, origin: 'https://probe.invalid', lastEventId: 'id', ports: [] });
      const samples = [inspect(event, 'Event', ['type', 'bubbles', 'cancelable', 'defaultPrevented', 'composed'], ['preventDefault', 'stopPropagation']), inspect(message, 'MessageEvent', ['data', 'origin', 'lastEventId', 'source', 'ports'], ['preventDefault', 'stopPropagation'])];
      if (typeof PromiseRejectionEvent === 'function') { const rejection = new PromiseRejectionEvent('unhandledrejection', { promise: Promise.resolve(1), reason: 'probe' }); samples.push(inspect(rejection, 'PromiseRejectionEvent', ['promise', 'reason'], ['preventDefault', 'stopPropagation'])); }
      self.onmessage = event => { self.postMessage({ samples, received: event.data, event: inspect(event, 'WorkerMessageEvent', ['data', 'origin', 'lastEventId', 'source', 'ports'], ['preventDefault', 'stopPropagation']) }); };
    `;
    const url = URL.createObjectURL(new Blob([source], { type: 'text/javascript' }));
    let worker;
    try {
      worker = new Worker(url);
      const result = await new Promise((resolve, reject) => {
        const timer = setTimeout(() => reject(new Error('Dedicated Worker probe timed out')), 5000);
        worker.onerror = event => { clearTimeout(timer); reject(new Error(event.message || 'Dedicated Worker error')); };
        worker.onmessage = event => { clearTimeout(timer); resolve(event.data); };
        worker.postMessage({ probe: 'worker-message' });
      });
      samples.push({ realm: 'DedicatedWorker', ...result });
      for (const sample of [...(result.samples ?? []), result.event].filter(Boolean)) {
        for (const [property, state] of Object.entries(sample.fields)) check(!state.own && state.owner && state.readable, `${sample.name}.${property} is inherited`, state);
        for (const [method, state] of Object.entries(sample.methods)) check(!state.own && state.owner && state.illegalReceiver, `${sample.name}.${method} has native receiver`, state);
      }
      check(result.received?.probe === 'worker-message', 'Dedicated Worker receives a real message event', result.received);
    } catch (error) {
      failures.push({ label: 'DedicatedWorker probe', actual: `${error.name}: ${error.message}` });
    } finally {
      worker?.terminate();
      URL.revokeObjectURL(url);
    }
  };
  /**
   * 注册独占同源ServiceWorker并触发生命周期、fetch和message事件。
   * @returns {Promise<void>} 将样本、能力缺口或失败写入外层数组。
   * @throws 注册、iframe或缓存操作异常均转换为失败记录；finally清理注册和缓存。
   * @注意 fixture必须由本地HTTP服务提供/worker-ownership-probe-sw.js并允许scope根目录。
   */
  const probeServiceWorker = async () => {
    if (!('serviceWorker' in navigator) || !('caches' in globalThis)) {
      unsupported.push('ServiceWorker或CacheStorage在此Realm不可用');
      return;
    }
    const id = `worker-ownership-${Date.now()}-${Math.random().toString(36).slice(2)}`;
    const scopeUrl = new URL(`/__${id}/`, location.origin);
    const scriptUrl = new URL('/worker-ownership-probe-sw.js', location.origin);
    scriptUrl.searchParams.set('run', id);
    const cacheName = `worker-ownership-probe-${id}`;
    let registration;
    let frame;
    try {
      registration = await navigator.serviceWorker.register(scriptUrl, { scope: scopeUrl.href });
      const installing = registration.installing;
      if (installing) await new Promise((resolve, reject) => {
        const timer = setTimeout(() => reject(new Error('ServiceWorker activation timed out')), 10000);
        const observe = () => {
          if (installing.state === 'activated') { clearTimeout(timer); resolve(); }
          else if (installing.state === 'redundant') { clearTimeout(timer); reject(new Error('ServiceWorker became redundant')); }
        };
        installing.addEventListener('statechange', observe);
        observe();
      });
      const cache = await caches.open(cacheName);
      const install = await readSample(cache, scopeUrl, 'install');
      const activate = await readSample(cache, scopeUrl, 'activate');
      check(!!install && !!activate, 'ServiceWorker install and activate lifecycle samples exist', { install: !!install, activate: !!activate });
      for (const sample of [install, activate].filter(Boolean)) {
        check(!sample.shape.fields.type.own && sample.shape.fields.type.owner, `${sample.name}.type is inherited`, sample.shape.fields.type);
        check(!sample.shape.methods.waitUntil.own && sample.shape.methods.waitUntil.owner && sample.shape.methods.waitUntil.illegalReceiver, `${sample.name}.waitUntil is inherited and branded`, sample.shape.methods.waitUntil);
      }
      frame = document.createElement('iframe');
      frame.hidden = true;
      document.body.append(frame);
      frame.src = new URL('index.html', scopeUrl).href;
      await new Promise((resolve, reject) => {
        const timer = setTimeout(() => reject(new Error('ServiceWorker scope iframe timed out')), 10000);
        frame.addEventListener('load', () => { clearTimeout(timer); resolve(); }, { once: true });
      });
      let controller = frame.contentWindow.navigator.serviceWorker.controller;
      if (!controller) {
        frame.src = new URL(`index.html?reload=${Date.now()}`, scopeUrl).href;
        await new Promise((resolve, reject) => {
          const timer = setTimeout(() => reject(new Error('ServiceWorker did not control its in-scope iframe')), 10000);
          frame.addEventListener('load', () => { clearTimeout(timer); resolve(); }, { once: true });
        });
        controller = frame.contentWindow.navigator.serviceWorker.controller;
      }
      check(!!controller, 'ServiceWorker controls the isolated same-origin iframe', !!controller);
      if (controller) {
        const requestUrl = new URL(`probe-request?run=${encodeURIComponent(id)}`, scopeUrl);
        const response = await frame.contentWindow.fetch(requestUrl.href);
        const responseMarker = response.headers.get('x-worker-ownership-probe');
        check(response.status === 200 && responseMarker === id, 'controlled iframe FetchEvent.respondWith returns marked response', { status: response.status, marker: responseMarker, url: response.url });
        controller.postMessage({ probe: id });
        const fetchSample = await readSample(cache, scopeUrl, 'fetch');
        const messageSample = await readSample(cache, scopeUrl, 'message');
        check(!!fetchSample && !!messageSample, 'ServiceWorker fetch and message lifecycle samples exist', { fetch: !!fetchSample, message: !!messageSample });
        for (const sample of [fetchSample, messageSample].filter(Boolean)) {
          for (const [property, state] of Object.entries(sample.shape.fields)) check(!state.own && state.owner && state.readable, `${sample.name}.${property} is inherited`, state);
          for (const [method, state] of Object.entries(sample.shape.methods)) check(!state.own && state.owner && state.illegalReceiver, `${sample.name}.${method} is inherited and branded`, state);
        }
        const sourceClient = messageSample?.shape?.sourceClient;
        check(!!sourceClient, 'ExtendableMessageEvent.source is a real client wrapper', sourceClient);
        if (sourceClient) {
          for (const property of ['id', 'url', 'type', 'frameType', 'visibilityState', 'focused']) {
            const state = sourceClient.fields[property];
            check(!state.own && state.owner && state.readable, `WindowClient.${property} is inherited`, state);
          }
          for (const [method, state] of Object.entries(sourceClient.methods)) check(!state.own && state.owner && state.illegalReceiver, `WindowClient.${method} is inherited and branded`, state);
        }
        samples.push({ realm: 'ServiceWorker', install, activate, fetch: fetchSample, message: messageSample, controlled: true });
      } else {
        unsupported.push('ServiceWorker未能控制隔离iframe，fetch/message事件未触发');
      }
      unsupported.push('NotificationEvent、PushEvent、SyncEvent及PeriodicSyncEvent需要浏览器外部事件源，本探针不伪造派发');
    } catch (error) {
      failures.push({ label: 'ServiceWorker probe', actual: `${error.name}: ${error.message}` });
    } finally {
      frame?.remove();
      if (registration) await registration.unregister().catch(error => failures.push({ label: 'ServiceWorker unregister', actual: `${error.name}: ${error.message}` }));
      await caches.delete(cacheName).catch(error => failures.push({ label: 'ServiceWorker cache cleanup', actual: `${error.name}: ${error.message}` }));
    }
  };
  return (async () => {
    await probeDedicatedWorker();
    await probeServiceWorker();
    return { failures, samples, unsupported };
  })();
})()
