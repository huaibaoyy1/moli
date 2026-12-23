'use strict';
/** @moli-dev-start */
const fs = require('node:fs');
/** @moli-dev-end */
const path = require('node:path');
const { isUint8Array } = require('node:util').types;
const native = require('./build/huaibao.node');
const {FileChecksum} = require('./file-checksum');

/** 校验可无损传入 Core 的 JSON；参数为任意配置，返回原值，循环或非 JSON 值抛出 TypeError，禁止跨 V8 传递闭包。 */
function jsonValue(value, seen) {
  if (value === null || typeof value === 'string' || typeof value === 'boolean') return value;
  if (typeof value === 'number' && Number.isFinite(value)) return value;
  if (typeof value !== 'object' || seen?.has(value)) throw new TypeError('Moli options must contain finite JSON values without cycles');
  const proto = Object.getPrototypeOf(value);
  if (!Array.isArray(value) && proto !== Object.prototype && proto !== null) throw new TypeError('Moli options must contain plain JSON objects');
  if (typeof value.toJSON === 'function') throw new TypeError('Moli options cannot contain custom JSON serializers');
  if (Object.getOwnPropertySymbols(value).length) throw new TypeError('Moli options cannot contain symbol keys');
  seen ??= new Set();
  seen.add(value);
  if (Array.isArray(value)) { for (let i = 0; i < value.length; i++) jsonValue(value[i], seen); }
  else { for (const item of Object.values(value)) jsonValue(item, seen); }
  seen.delete(value);
  return value;
}

/** 还原 Core 独立结果封套；参数为 evaluate 返回值，返回原生 JS 值，未知封套抛错，不解释用户对象内的字段。 */
function decode(value) {
  if (value?.kind === 'value') return value.value;
  if (value?.kind === 'undefined') return undefined;
  if (value?.kind === 'unserializable') {
    if (value.value === 'NaN') return NaN;
    if (value.value === 'Infinity') return Infinity;
    if (value.value === '-Infinity') return -Infinity;
    if (value.value === '-0') return -0;
    if (/^-?\d+n$/.test(value.value)) return BigInt(value.value.slice(0, -1));
  }
  throw new Error('Invalid Moli evaluate result');
}

/** 网络正文仅跨ABI传base64；参数为完整响应，返回独立JSON，非法字节或非JSON字段抛错，不执行请求决策。 */
function networkResponse(response) {
  if (!response || typeof response !== 'object') throw new TypeError('fulfill expects a response');
  const body = response.body ?? Buffer.alloc(0);
  if (!isUint8Array(body)) throw new TypeError('fulfill body must be Buffer or Uint8Array');
  if (body.byteLength > 16 * 1024 * 1024) throw new RangeError('fulfill body exceeds 16MiB');
  const { body: ignored, ...fields } = response;
  return jsonValue({ ...fields, bodyBase64: Buffer.from(body.buffer, body.byteOffset, body.byteLength).toString('base64') });
}
/** 校验创建或重置选项。重置仅在显式传入 baseDir 时转换路径，省略的字段由 Rust 沿用。 */
function pageOptions(options, create) {
  if (!options || typeof options !== 'object' || Array.isArray(options)) throw new TypeError('Page options must be an object');
  jsonValue(options);
  if (!create && !Object.hasOwn(options, 'baseDir')) return options;
  return { ...options, baseDir: path.resolve(options.baseDir ?? process.cwd()) };
}
class Network {
  /** 参数page为所属宿主Page；返回控制句柄，无原生调用/错误；快照与handler留在Node，原生完成权由broker持有。 */
  constructor(page, session = 0) { this._page = page; this._session = session; this._retired = false; this._enabled = false; this._handler = null; this._generation = 0; this._pumping = false; this._responses = null; this._approval = null; this._failures = null; this._nextApproval = 0; this.lastError = null; }
  /** 仅传配置到原生；options为mode/urls/timeoutMs，返回空Promise，关闭/非法配置拒绝，不在Node匹配URL。 */
  async enable(options = {}) { await this._send('enable', { options }); this._enabled = true; this._generation++; this._pump(); }
  /** 禁用并终止原生Pending；无参数，返回Promise，已交付Buffer不受影响，原生关闭错误拒绝。 */
  disable() { this._enabled = false; this._generation++; return this._send('disable'); }
  /** 无参数；返回原生enabled快照Promise，关闭时拒绝；不以Node缓存代替Rust真实状态。 */
  state() { return this._send('state'); }
  /** 开启或重开本 Page 的原生计时；无参数，返回控制 Promise，Page 关闭时拒绝。 */
  async startTiming() { await this._send('startTiming'); }
  /** 无参数；返回本 Page 独立耗时快照，Page 关闭时拒绝，不清空任何记录。 */
  getTimings() { return this._send('getTimings'); }
  /** 独立控制通道长等一个快照；参数为真实timeoutMs，返回拥有独立Buffer的请求，超时/关闭拒绝，不占evaluate队列。 */
  async nextRequest(timeoutMs = 30000) {
    const value = await this._send('nextRequest', { timeoutMs });
    const request = { id: value.id, url: value.url, method: value.method, mode: value.mode, headers: value.headers, body: Buffer.from(value.bodyBase64, 'base64') };
    request.continue = () => this.continue(request.id); request.abort = () => this.abort(request.id); request.fulfill = response => this.fulfill(request.id, response);
    return request;
  }
  /** 参数id为同Page请求安全整数；返回完成Promise，capture/迟到/重复拒绝；继续发送原请求，不修改正文。 */
  continue(id) { return this._send('continue', { id }); }
  /** 参数id为同Page请求安全整数；返回完成Promise，capture/迟到/重复拒绝；终止原请求不回填。 */
  abort(id) { return this._send('abort', { id }); }
  /** 参数id/response为请求和已解码完整响应；返回完成Promise，字节/字段/迟到错误拒绝，参数错误不消费原生完成权。 */
  fulfill(id, response) { let value; try { value = networkResponse(response); } catch (error) { return Promise.reject(error); } return this._send('fulfill', { id, response: value }); }
  /** 安装一个通知处理器；handler拿独占快照，可并行处理请求，返回解除函数；异常禁用并终止全部Pending，禁止关闭后自动回填。 */
  onRequest(handler) { if (typeof handler !== 'function') throw new TypeError('onRequest expects a function'); this._handler = handler; this._pump(); return () => { this._handler = null; return this.disable(); }; }
  /** 订阅当前 Page 的最终 HTTP 失败。回调从独立通道交付，返回的异步 stop 可重复调用。 */
  onRequestFailed(handler) {
    if (typeof handler !== 'function') throw new TypeError('onRequestFailed expects a function');
    if (this._retired || this._page._closed || this._page._browser._closed) throw new Error('Moli Page network session is closed');
    if (this._failures) throw new Error('Moli request failure listener is already active');
    const state = { active: true, stop: null, ready: this._send('startRequestFailures') };
    this._failures = state;
    this._readFailures(state, handler);
    return () => this._stopFailures(state);
  }
  /** 等待并交付每个请求的最终结果；异常写入 lastError，旧会话不会进入新回调。 */
  async _readFailures(state, handler) {
    try {
      const subscription = await state.ready;
      while (state.active && !this._retired && !this._page._browser._closed) {
        const { active, event } = await this._send('nextRequestFailure', { subscription });
        if (!active || !state.active || this._retired || this._page._browser._closed) break;
        if (event) await handler(event);
      }
    } catch (error) {
      if (state.active && !this._retired && !this._page._browser._closed) this.lastError = error;
    } finally { await this._stopFailures(state).catch(() => {}); }
  }
  /** 停止指定订阅；正在执行的宿主回调可结束。返回原生停止 Promise。 */
  _stopFailures(state) {
    if (state.stop) return state.stop;
    state.active = false;
    return (state.stop = state.ready.then(subscription => {
      if (!this._retired && !this._page._closed && !this._page._browser._closed) return this._send('stopRequestFailures', { subscription });
    }).then(() => undefined).finally(() => { if (this._failures === state) this._failures = null; }));
  }
  /** 注册宿主响应回调，mainDocument可限定顶层导航。返回幂等取消函数；每条回调串行，返回false自动取消。 */
  onResponse(handler, { mainDocument = false, mode = 'observe' } = {}) {
    if (this._retired) throw new Error('Moli Page network session is retired');
    if (typeof handler !== 'function' || typeof mainDocument !== 'boolean') throw new TypeError('onResponse expects a handler and optional boolean mainDocument');
    if (this._responses || this._approval) throw new Error('Moli response subscription is already active');
    if (mode === 'beforeParse') return this._reviewMainDocument(handler);
    if (mode !== 'observe') throw new TypeError('onResponse mode must be observe or beforeParse');
    const state = { active: true, delivered: 0, error: null, stop: null, waiting: new Set(), ready: this._send('startResponses', { mainDocument }) };
    this._responses = state;
    this._readResponses(state, handler);
    return () => this._stopResponses(state);
  }
  /** 注册一次完整主文档审查。严格 true 之外的结果都关闭本次决策。 */
  _reviewMainDocument(handler) {
    const approval = ++this._nextApproval;
    if (!Number.isSafeInteger(approval)) throw new RangeError('Moli approval IDs exhausted');
    const state = { approval, active: true, stop: null, error: null, ready: this._send('startApproval', { approval }) };
    this._approval = state;
    this._readApproval(state, handler);
    return () => this._stopApproval(state);
  }
  /** 取消注册或等待中的正文交付，避免旧会话命令进入新一代。 */
  _stopApproval(state) {
    if (state.stop) return state.stop;
    state.active = false;
    return (state.stop = state.ready.then(() => {
      if (!this._retired && !this._page._closed && !this._page._browser._closed) return this._send('stopApproval', { approval: state.approval });
    }).then(() => undefined).finally(() => { if (this._approval === state) this._approval = null; }));
  }
  /** 一次性串行等待回调及宿主决定；用户异常时提交拒绝，goto 保留原始错误。 */
  async _readApproval(state, handler) {
    try {
      await state.ready;
      while (state.active && !this._retired && !this._page._closed && !this._page._browser._closed) {
        const { active, response } = await this._send('nextApproval', { approval: state.approval });
        if (!state.active || this._retired || !active) break;
        if (!response) continue;
        let accepted = false;
        try { accepted = await handler(response) === true; } catch (error) { state.error = error; this.lastError = error; }
        if (state.active && !this._retired && !this._page._closed) {
          state.active = false;
          await this._send('decideApproval', { approval: state.approval, accepted });
        }
        break;
      }
    } catch (error) {
      if (state.active && !this._retired && !this._page._closed) { state.error = error; this.lastError = error; }
    } finally { await this._stopApproval(state).catch(() => {}); }
  }
  /** 停止指定订阅并唤醒导航等待；只取消后续回调，原生解除成功后允许新订阅。 */
  _stopResponses(state) {
    if (this._retired) return Promise.resolve();
    if (state.stop) return state.stop;
    state.active = false;
    for (const ready of state.waiting) ready();
    return (state.stop = state.ready.then(subscription => {
      if (!this._retired && !this._page._closed && !this._page._browser._closed) return this._send('stopResponses', { subscription });
    }).then(() => undefined).finally(() => { if (this._responses === state) this._responses = null; }));
  }
  /** 串行交付原生响应直到解绑；关闭或回调错误停止本订阅，并保留真实错误供宿主查询。 */
  async _readResponses(state, handler) {
    try {
      const subscription = await state.ready;
      while (state.active && !this._page._closed && !this._page._browser._closed) {
        const response = await this._send('nextResponse', { subscription });
        if (!state.active || this._page._closed || this._page._browser._closed) break;
        if (!response) continue;
        const keep = await handler(response);
        state.delivered = response.id;
        for (const ready of state.waiting) ready();
        if (keep === false) { await this._stopResponses(state); break; }
      }
    } catch (error) {
      if (state.active && !this._page._closed && !this._page._browser._closed) { state.error = error; this.lastError = error; }
      await this._stopResponses(state).catch(() => {});
    }
  }
  /** 导航完成后等待已发布响应处理完。后续网络仍可进行，停止或错误会唤醒等待。 */
  async _flushResponses(state) {
    const subscription = await state.ready;
    const last = state.active && !this._page._closed ? await this._send('publishedResponses', { subscription }) : null;
    while (state.active && last !== null && state.delivered < last) {
      await new Promise(resolve => {
        const ready = () => { state.waiting.delete(ready); resolve(); };
        state.waiting.add(ready);
      });
    }
    if (state.error) throw state.error;
  }
  /** 参数action/fields为原生命令；返回JSON控制Promise，关闭/无效载体拒绝；此入口必须绕过普通evaluate队列。 */
  _send(action, fields = {}) {
    if (this._retired) return Promise.reject(new Error('Moli Page network session is retired'));
    return this._page._control({ op: 'huaibaoNetwork', page: this._page._id, session: this._session, action, ...fields }).then(result => {
      if (this._retired) throw new Error('Moli Page network session is retired');
      return result;
    });
  }
  /** 本地撤销旧会话；原生 owner 已关掉旧队列，无需提交任何落到新代的取消请求。 */
  _retire() {
    this._retired = true; this._enabled = false; this._handler = null; this._generation++;
    if (this._responses) {
      this._responses.active = false;
      for (const ready of this._responses.waiting) ready();
      this._responses = null;
    }
    if (this._approval) { this._approval.active = false; this._approval = null; }
    if (this._failures) { this._failures.active = false; this._failures = null; }
  }
  /** 并行交付handler但仅保留一个poll；无参数/返回，异常保存在lastError并清理原生Pending，绝不替handler自动完成请求。 */
  async _pump() {
    if (this._pumping || !this._enabled || !this._handler || this._page._closed) return;
    this._pumping = true; const generation = this._generation;
    try {
      while (this._enabled && this._handler && !this._page._closed && generation === this._generation) {
        let request;
        try { request = await this.nextRequest(); } catch (error) { if (this._enabled && !this._page._closed && /nextRequest timed out/.test(error.message)) continue; throw error; }
        if (this._page._closed || !this._enabled || generation !== this._generation) break;
        const handler = this._handler;
        Promise.resolve().then(() => { if (!this._retired && this._enabled && generation === this._generation) return handler(request); }).catch(error => { this.lastError = error; if (!this._page._closed && this._enabled && generation === this._generation) this.disable().catch(() => {}); });
      }
    } catch (error) { if (!this._page._closed && this._enabled && generation === this._generation) { this.lastError = error; this._enabled = false; this._send('disable').catch(() => {}); } }
    finally { this._pumping = false; if (this._enabled && this._handler && !this._page._closed && generation !== this._generation) this._pump(); }
  }
}
/** 经原生huaibaoControl调用安装时保存的原始huaibao方法；参数随请求JSON校验，返回解码结果，页面替换window.huaibao不影响宿主调用。 */
function pageControls(page) {
  // 参数先同步校验，保持“非法JSON同步抛TypeError”的既有合同。
  const call = (group, method, args = []) => { for (const value of args) jsonValue(value); return page._call({ op: 'huaibaoControl', page: page._id, group, method, args }).then(decode); };
  return {
    network: new Network(page),
    workers: { fileChecksum: new FileChecksum(page) },
    cookies: ({ domain } = {}) => page._call({ op: 'huaibaoCookies', page: page._id, ...(domain === undefined ? {} : { domain }) }),
    setCookie: cookie => typeof cookie === 'string' ? page._call({ op: 'huaibaoSetCookie', page: page._id, cookie }) : Promise.reject(new TypeError('setCookie expects a Cookie string')),
    dom: () => page._call({ op: 'huaibaoDom', page: page._id }),
    pause: () => page._call({ op: 'huaibaoSetPaused', page: page._id, paused: true }),
    resume: () => page._call({ op: 'huaibaoSetPaused', page: page._id, paused: false }),
    webidl: { run: source => typeof source === 'string' ? page._call({ op: 'huaibaoWebIdl', page: page._id, source }).then(() => undefined) : Promise.reject(new TypeError('webidl.run expects a JavaScript source string')) },
    clock: { freeze: () => call('clock', 'freeze'), resume: () => call('clock', 'resume'), state: () => call('clock', 'state'), advance: (ms, options = {}) => call('clock', 'advance', [ms, options]), shift: ms => call('clock', 'shift', [ms]) },
    timers: Object.fromEntries(['list','pause','resume','clear','pauseAll','resumeAll','clearAll'].map(method => [method, (...args) => call('timers', method, args)])),
    input: { mouseMove: points => call('input', 'mouseMove', [points]), generatePath: (from, to, options = {}) => call('input', 'generatePath', [from, to, options]), mouseMoveTo: (from, to, options = {}) => call('input', 'mouseMoveTo', [from, to, options]), click: selector => call('input', 'click', [selector]), pointerDown: selector => call('input', 'pointerDown', [selector]), pointerUp: selector => call('input', 'pointerUp', selector === undefined ? [] : [selector]), wheel: steps => call('input', 'wheel', [steps]), loadTraceLibrary: library => call('input', 'loadTraceLibrary', [library]) },
  };
}

class Page {
  constructor(browser, id) { this._browser = browser; this._id = id; this._queue = Promise.resolve(); this._closed = false; this._close = null; this._reset = null; this._timeout = undefined; this.huaibao = pageControls(this); }
  /** 设置本Page后续操作的超时；ms为1..86400000整数毫秒，非法值抛TypeError；只影响之后提交的goto/evaluate/huaibao等操作。 */
  setDefaultTimeout(ms) {
    if (!Number.isInteger(ms) || ms < 1 || ms > 86400000) throw new TypeError('setDefaultTimeout expects an integer between 1 and 86400000');
    this._timeout = ms;
  }
  /** 原生因硬超时已关闭本Page时同步本地状态；无参数，之后close()直接resolve，其他调用按已关闭拒绝。 */
  _abandon() {
    if (this._closed) return;
    this._closed = true; this._close = Promise.resolve();
    this.huaibao.network._retire(); this.huaibao.workers.fileChecksum._retire();
  }
  /**
   * 登记初始化脚本，须在 goto 前 await；reset 后需重新登记。
   * @param {string} source 完整 JS 源码；不接受函数和闭包。
   * @param {{target?: 'page'|'worker'|'all'}} [options] 执行范围，默认 page（主页面、iframe；弹窗共用打开者的原型，不重复执行）；worker 只在 Dedicated/Shared Worker 中执行。
   * @returns {Promise<void>} 登记完成且当前文档执行结束后 resolve；参数、语法、执行或关闭错误时 reject。
   */
  addInitScript(source, options = {}) {
    if (typeof source !== 'string') return Promise.reject(new TypeError('addInitScript expects a JavaScript source string'));
    if (arguments.length > 2 || !options || typeof options !== 'object' || Array.isArray(options) || Object.keys(options).some(key => key !== 'target') || (options.target !== undefined && !['page', 'worker', 'all'].includes(options.target))) return Promise.reject(new TypeError("addInitScript options accept only target: 'page', 'worker' or 'all'"));
    return this._call({ op: 'addInitScript', page: this._id, script: source, target: options.target ?? 'page' }).then(() => undefined);
  }
  /** 导航到 URL，可显式抑制 Referer；返回 Core 结果，关闭、拒绝审查或原生错误拒绝。 */
  goto(url, options = {}) {
    if (typeof url !== 'string' || arguments.length > 2 || !options || typeof options !== 'object' || Array.isArray(options) || Object.keys(options).some(key => key !== 'referrerPolicy') || (options.referrerPolicy !== undefined && options.referrerPolicy !== 'no-referrer')) return Promise.reject(new TypeError('goto expects a URL and optional no-referrer policy'));
    if (this._closed || this._reset) return this._call({ op: 'goto', page: this._id, url });
    const network = this.huaibao.network;
    const responses = network._responses;
    const review = network._approval;
    if (review?.started) return Promise.reject(new Error('Moli main-document approval already used by a navigation'));
    if (review) review.started = true;
    const navigation = { op: 'goto', page: this._id, url };
    if (review) navigation.approval = review.approval;
    if (options.referrerPolicy) navigation.referrerPolicy = options.referrerPolicy;
    const pending = this._call(navigation, review?.ready ?? responses?.ready);
    if (review) return pending.then(async result => { await network._stopApproval(review); return result; }, async error => { await network._stopApproval(review).catch(() => {}); throw review.error ?? error; });
    return responses ? pending.then(async result => { await network._flushResponses(responses); return result; }) : pending;
  }
  /** 保留 Page 句柄并切换到干净会话，参数按顶层字段覆盖；校验错误保留旧会话，重置完成后再使用。 */
  reset(options = {}) {
    let prepared;
    try { prepared = pageOptions(options, false); } catch (error) { return Promise.reject(error); }
    const pending = this._call({ op: 'resetPage', page: this._id, options: prepared });
    if (this._closed || this._reset) return pending;
    const oldNetwork = this.huaibao.network;
    this._reset = pending.then(({ session }) => {
      if (!Number.isSafeInteger(session) || session <= oldNetwork._session) throw new Error('Invalid Moli Page session');
      oldNetwork._retire();
      this.huaibao.workers.fileChecksum._retire();
      this.huaibao.workers.fileChecksum = new FileChecksum(this, session);
      this.huaibao.network = new Network(this, session);
    }).finally(() => { this._reset = null; });
    return this._reset;
  }
  /** 在 Page Realm 执行字符串并等待 Promise；参数为源码，返回可序列化值或特殊标量，脚本/序列化错误拒绝，闭包不可跨 V8。 */
  evaluate(script) {
    if (typeof script !== 'string') return Promise.reject(new TypeError('evaluate expects a JavaScript source string'));
    return this._call({ op: 'evaluate', page: this._id, script }).then(decode);
  }
  /** 排入 Page 操作；参数为 JSON 请求，返回 Core Promise，关闭状态拒绝，同Page保序，其他Page独立投递。 */
  _call(request, before) {
    if (this._closed) return Promise.reject(new Error('Moli page is closed'));
    if (this._reset) return Promise.reject(new Error('Moli page reset is in progress'));
    const waiting = [before, this.huaibao.network._failures?.ready, this.huaibao.workers.fileChecksum._ready()].filter(Boolean);
    if (this._timeout !== undefined) request = { ...request, timeoutMs: this._timeout };
    return this._browser._call(request, waiting.length ? Promise.all(waiting) : undefined, this).catch(error => {
      if (/; Page closed$/.test(error?.message)) this._abandon();
      throw error;
    });
  }
  /** 独立提交原生控制；参数为JSON，返回控制Promise，页面关闭拒绝；不与evaluate串行，原生broker不借Page。 */
  _control(request) { return this._closed ? Promise.reject(new Error('Moli page is closed')) : this._browser._control(request); }
  /** 幂等关闭Page；无参数，返回空Promise或原生错误；独立取消当前等待及网络，实际销毁仍由owner队列完成。 */
  close() {
    if (this._close) return this._close;
    if (this._reset) {
      const close = () => { this._close = null; return this.close(); };
      return (this._close = this._reset.then(close, close));
    }
    this._closed = true;
    this.huaibao.workers.fileChecksum._retire();
    if (this._browser._closed) return (this._close = this._browser._close ?? Promise.resolve());
    const network = this.huaibao.network;
    network._retire();
    const canceled = Promise.all([
      this._browser._control({ op: 'huaibaoNetwork', page: this._id, session: network._session, action: 'close' }),
      this._browser._control({ op: 'huaibaoFileChecksum', page: this._id, session: network._session, action: 'close' }),
    ]);
    const closed = this._browser._call({ op: 'closePage', page: this._id }, undefined, this);
    return (this._close = Promise.all([canceled, closed]).then(() => undefined));
  }
}

class Browser {
  constructor(handle) {
    this._handle = handle; this._queue = Promise.resolve(); this._pending = new Set(); this._closed = false; this._close = null;
    /** @moli-dev-start */
    this.huaibao = { diagnostics: { cpu: { start: () => this._control({ op: 'diagnosticCpuStart' }), stop: () => this._control({ op: 'diagnosticCpuStop' }) } } };
    /** @moli-dev-end */
  }
  /** 创建独立 Page；options 顶层传 baseDir/proxy/userAgent/acceptLanguage/userAgentData/memory/workerGlobalCount/canvasBackend/resources/fingerprint，返回 Page；JSON/原生校验失败拒绝，后端省略由Core选定，路径以 baseDir 为基准。 */
  newPage(options = {}) {
    let request;
    try {
      request = { op: 'newPage', options: pageOptions(options, true) };
    } catch (error) { return Promise.reject(error); }
    return this._call(request).then(value => {
      if (!value || !Number.isSafeInteger(value.page)) throw new Error('Invalid Moli page handle');
      return new Page(this, value.page);
    });
  }
  /** 切换当前Core库共享资产代际；无参数，返回空Promise，关闭或原生错误拒绝；仅后续newPage按需重读，旧Page不变。 */
  refreshAssets() { return this._call({ op: 'refreshAssets' }).then(() => undefined); }
  /** 提交所属队列的操作；request为JSON、lane为Page或Browser，返回解析结果，前次失败不阻断后继。 */
  _call(request, before, lane = this) {
    if (this._closed) return Promise.reject(new Error('Moli browser is closed'));
    let body;
    try { body = JSON.stringify(jsonValue(request)); } catch (error) { return Promise.reject(error); }
    return this._enqueue(body, before, lane);
  }
  /** 独立提交ABI2控制；参数JSON，返回原生Promise，关闭/参数错误拒绝；纯Rust控制及关闭不排在evaluate后。 */
  _control(request) {
    if (this._closed) return Promise.reject(new Error('Moli browser is closed'));
    try { return native.call(this._handle, JSON.stringify(jsonValue(request))).then(JSON.parse); } catch (error) { return Promise.reject(error); }
  }
  /** 将body提交到lane队列；before为前置完成条件，返回原生结果；同Page保序，pending仅保留未完成请求供关闭排空。 */
  _enqueue(body, before, lane = this) {
    const queued = before ? lane._queue.then(() => before) : lane._queue;
    const result = queued.then(() => native.call(this._handle, body)).then(JSON.parse);
    lane._queue = result.catch(() => {});
    if (lane !== this) {
      this._pending.add(result);
      result.then(() => this._pending.delete(result), () => this._pending.delete(result));
    }
    return result;
  }
  /** @moli-dev-start */
  /** 读取整个Core库当前注册计数；无参数，返回engine句柄数和isolate数，原生错误拒绝；计数含调用者自身，不等同native heap存活字节；仅dev包提供。 */
  runtimeStats() { return this._call({ op: 'runtimeStats' }); }
  /** @moli-dev-end */
  /** 幂等关闭 owner；无参数，返回关闭 Promise，原生错误拒绝，等待已提交操作并禁止新操作。 */
  close() {
    if (this._close) return this._close;
    const canceled = this._control({ op: 'huaibaoNetwork', action: 'closeAll' });
    this._closed = true;
    const drained = this._queue.then(() => Promise.allSettled([...this._pending]));
    const closed = this._enqueue('{"op":"closeEngine"}', drained);
    return (this._close = Promise.all([canceled, closed]).then(() => undefined));
  }
}

/** 创建原生 Browser；libraryPath 为可选 DLL/so/dylib 路径，返回 Browser Promise，加载/ABI/初始化错误拒绝；release默认只用包内库，dev可回退工作区。 */
async function createBrowser(options = {}) {
  if (!options || typeof options !== 'object' || Array.isArray(options) || Object.keys(options).some(key => key !== 'libraryPath')) throw new TypeError('createBrowser only accepts libraryPath');
  const file = process.platform === 'win32' ? 'huaibao.dll' : process.platform === 'darwin' ? 'libhuaibao.dylib' : 'libhuaibao.so';
  const bundled = path.resolve(__dirname, 'build', file);
  let library = options.libraryPath ?? process.env.MOLI_EMBED_LIBRARY ?? bundled;
  /** @moli-dev-start */
  if (options.libraryPath == null && process.env.MOLI_EMBED_LIBRARY == null && !fs.existsSync(bundled)) {
    const release = path.resolve(__dirname, '../../target/release', file);
    library = fs.existsSync(release) ? release : path.resolve(__dirname, '../../target/quick-dev', file);
  }
  /** @moli-dev-end */
  if (typeof library !== 'string') throw new TypeError('libraryPath must be a string');
  native.load(path.resolve(library));
  return new Browser(await native.createEngine());
}

module.exports = { createBrowser };
