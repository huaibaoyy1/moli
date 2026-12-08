(async () => {
  const results = [];

  /**
   * 在 receiver 的 Realm 构造 Blob，并借用 methodRealm 的方法。
   * @param {Window|WorkerGlobalScope} owner Blob 所属环境。
   * @param {Window|WorkerGlobalScope} methodRealm 方法及结果所属环境。
   * @param {string} label 结果标签。
   * @returns {Promise<string[]>} 完成校验的场景。
   * @throws {Error} 提前结清、品牌或字节错误。
   */
  async function runReads(owner, methodRealm, label) {
    const checks = [];
    for (const name of ['text', 'arrayBuffer', 'bytes']) {
      const source = new owner.File([new owner.Uint8Array([239, 187, 191, 120])], 'fixture');
      const method = methodRealm.Blob.prototype[name];
      const pending = method.call(source);
      let settled = false;
      pending.then(() => { settled = true; }, () => { settled = true; });
      await Promise.resolve();
      if (settled || !(pending instanceof methodRealm.Promise)) throw new Error(label + '/' + name + ': task or Promise realm');
      const result = await pending;
      if (name === 'text' ? result !== 'x' : !(result instanceof methodRealm[name === 'bytes' ? 'Uint8Array' : 'ArrayBuffer'])) {
        throw new Error(label + '/' + name + ': result or realm');
      }
      if (name !== 'text' && String(new Uint8Array(name === 'bytes' ? result.buffer : result)) !== '239,187,191,120') {
        throw new Error(label + '/' + name + ': bytes');
      }
      const descriptor = methodRealm.Object.getOwnPropertyDescriptor(methodRealm.Blob.prototype, name);
      if (!descriptor.enumerable || !descriptor.writable || !descriptor.configurable || descriptor.value !== method || method.length !== 0) {
        throw new Error(label + '/' + name + ': descriptor');
      }
      try { await method.call({}); throw new Error('no receiver rejection'); }
      catch (error) {
        if (!(error instanceof methodRealm.TypeError)) throw error;
      }
      checks.push(label + '/' + name);
    }
    return checks;
  }

  /**
   * 让旧读取在 loadstart 内中止并重入，确保只有新读取产生 loadend。
   * @returns {Promise<string>} 观察到的最终 phase 序列。
   * @throws {Error} 旧 phase 被执行或结果错配。
   */
  function runReader() {
    return new Promise((resolve, reject) => {
      const events = [];
      const reader = new FileReader();
      reader.onloadstart = () => {
        events.push('start');
        if (events.length === 1) reader.abort();
      };
      reader.onabort = () => {
        events.push('abort');
        reader.readAsText(new Blob(['new']));
      };
      reader.onprogress = () => events.push('progress');
      reader.onload = () => events.push('load');
      reader.onerror = () => reject(reader.error);
      reader.onloadend = () => {
        events.push('end');
        const sequence = events.join(',');
        if (sequence === 'start,abort,start,progress,load,end' && reader.result === 'new') resolve(sequence);
        else reject(new Error('stale FileReader phase: ' + sequence));
      };
      reader.readAsText(new Blob(['old']));
    });
  }

  const parent = document.body || document.documentElement || document;
  const frame = document.createElement('iframe');
  parent.appendChild(frame);
  try {
    results.push(...await runReads(window, window, 'top'));
    results.push(...await runReads(frame.contentWindow, window, 'child/top'));
    results.push(...await runReads(window, frame.contentWindow, 'top/child'));
    results.push(await runReader());
  } finally {
    frame.remove();
  }
  const workerSource = `(${runReads})(globalThis, globalThis, 'worker').then(async values => {
    values.push(await (${runReader})()); postMessage({values}); close();
  }).catch(error => postMessage({error: String(error)}));`;
  const url = URL.createObjectURL(new Blob([workerSource], {type: 'text/javascript'}));
  const worker = new Worker(url);
  try {
    const data = await new Promise((resolve, reject) => {
      worker.onmessage = event => resolve(event.data);
      worker.onerror = reject;
    });
    if (data.error) throw new Error(data.error);
    results.push(...data.values);
  } finally {
    worker.terminate();
    URL.revokeObjectURL(url);
  }
  globalThis.blobReadSchedulingResult = {ok: results.length === 14, results};
})().catch(error => {
  globalThis.blobReadSchedulingResult = {ok: false, error: String(error.stack || error)};
});
