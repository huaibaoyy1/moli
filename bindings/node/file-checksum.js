'use strict';
/** 原生搜索的宿主订阅；只负责JSON控制及事件交付，参数提取、查表、计算和消息排序全部由Rust完成。 */
class FileChecksum {
  /** 建立Page会话视图；page为宿主Page，session为重置代号，无原生调用或错误，不保存V8对象。 */
  constructor(page, session = 0) { this._page = page; this._session = session; this._retired = false; this._listeners = new Map(); this.lastError = null; }
  /** 订阅命中详情；handler在网页Worker消息派发后异步调用，返回幂等stop函数；注册失败抛错，回调异常存lastError并停止该订阅。 */
  onFound(handler) { return this._subscribe('found', handler); }
  /** 订阅未知宽度；handler可await page.close，返回幂等stop函数；不向页面发送error，也不启动计算。 */
  onUnsupportedWidth(handler) { return this._subscribe('unsupportedWidth', handler); }
  /** 登记一个事件类型；参数为固定kind和本地函数，返回stop；同类型重复订阅、关闭或重置中抛错，不跨ABI传递闭包。 */
  _subscribe(kind, handler) {
    if (typeof handler !== 'function') throw new TypeError('fileChecksum listener expects a function');
    if (this._retired || this._page._closed || this._page._browser._closed || this._page._reset) throw new Error('Moli fileChecksum session is closed or resetting');
    if (this._listeners.has(kind)) throw new Error('Moli fileChecksum listener is already active');
    const state = { kind, active: true, stop: null, ready: this._send('start', {kind}) };
    this._listeners.set(kind, state); this._read(state, handler);
    return () => this._stop(state);
  }
  /** 消费原生通知；state为订阅、handler为本地闭包，返回Promise；旁路错误不进入网页onerror，当前handler不持原生锁。 */
  async _read(state, handler) {
    try {
      const subscription = await state.ready;
      while (state.active && !this._retired && !this._page._closed && !this._page._browser._closed) {
        const result = await this._send('next', {kind: state.kind, subscription});
        if (!result.active || !state.active || this._retired || this._page._closed || this._page._browser._closed) break;
        if (result.event && await handler(result.event) === false) break;
      }
    } catch (error) { if (state.active && !this._retired && !this._page._closed && !this._page._browser._closed) this.lastError = error; }
    finally { await this._stop(state).catch(() => {}); }
  }
  /** 只取消监听；state为订阅，返回可重复await的Promise，不取消Rust任务或网页消息；失效会话不提交停止命令。 */
  _stop(state) {
    if (this._retired || this._page._closed || this._page._browser._closed) return Promise.resolve();
    if (state.stop) return state.stop;
    state.active = false;
    return (state.stop = state.ready.then(subscription => {
      if (!this._retired && !this._page._closed && !this._page._browser._closed) return this._send('stop', {kind: state.kind, subscription});
    }).then(() => undefined).finally(() => { if (this._listeners.get(state.kind) === state) this._listeners.delete(state.kind); }));
  }
  /** 返回当前安装屏障；无参数，返回Promise或undefined，供后续导航/执行先等待注册完成，无状态修改。 */
  _ready() { const pending = [...this._listeners.values()].filter(state => state.active).map(state => state.ready); return pending.length ? Promise.all(pending) : undefined; }
  /** 提交独立控制通道；action/fields为JSON，返回原生Promise，关闭后拒绝，不占evaluate队列。 */
  _send(action, fields = {}) { if (this._retired) return Promise.reject(new Error('Moli fileChecksum session is retired')); return this._page._control({op:'huaibaoFileChecksum',page:this._page._id,session:this._session,action,...fields}); }
  /** 撤销旧会话本地监听；无参数/返回，未开始交付的事件忽略，已进入的handler可自行结束。 */
  _retire() { this._retired = true; for (const state of this._listeners.values()) state.active = false; this._listeners.clear(); }
}
module.exports = {FileChecksum};
