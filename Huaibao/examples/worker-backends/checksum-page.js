/**
 * 启动标准 Worker 并记录真实消息，保留对象用于宿主采样资源。
 * @param {string} source 完整 Worker 文本。
 * @param {number} count Worker 数量。
 * @param {string|null} scriptUrl 可选同源 URL，省略时使用 Blob。
 * @returns {boolean} 已启动。
 * @throws {Error} 参数或 Worker 创建失败时向调用方抛出。
 */
function startWorkerSearch(source, count = 2, scriptUrl = null) {
  stopWorkerSearch();
  const url = scriptUrl ?? URL.createObjectURL(new Blob([source], {type: 'application/javascript'}));
  globalThis.__workerSearch = {workers: [], events: [], errors: [], listeners: 0, url: scriptUrl ? null : url};
  for (let index = 0; index < count; index += 1) {
    const worker = new Worker(url);
    __workerSearch.workers.push(worker);
    worker.onmessage = event => __workerSearch.events.push({worker: index, data: event.data, messageEvent: event instanceof MessageEvent, type: event.type, trusted: event.isTrusted, target: event.target === worker});
    worker.addEventListener('message', () => { __workerSearch.listeners += 1; });
    worker.onerror = event => { __workerSearch.errors.push(event.message); event.preventDefault(); };
  }
  return true;
}

/** 释放本例创建的所有 Worker 和 Blob URL，无参数和返回值，不清除已记录的结果，重复调用安全。 */
function stopWorkerSearch() {
  const state = globalThis.__workerSearch;
  if (!state) return;
  for (const worker of state.workers) worker.terminate();
  if (state.url) URL.revokeObjectURL(state.url);
}
