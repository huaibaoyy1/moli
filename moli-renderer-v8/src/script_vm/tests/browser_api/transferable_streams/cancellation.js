/**
 * 记录可转移流失败后的源取消、对端落定和重入结果。
 * @param {{mode: string, cancel: string}} config 失败方式和取消回调行为。
 * @returns {void} 异步观测写入 globalThis.probeResult。
 */
function runReadableTransferCancellation(config) {
  const state = {complete: false, cancels: 0, reason: null, consumer: null, reentry: null, unhandled: []};
  let controller;
  let grace = null;
  const channel = new MessageChannel();
  addEventListener('unhandledrejection', event => {
    state.unhandled.push({name: event.reason.name, message: event.reason.message});
    event.preventDefault();
  });
  const source = new ReadableStream({
    start(value) {
      controller = value;
      if (config.mode === 'bad-chunk') value.enqueue(() => {});
    },
    cancel(reason) {
      state.cancels++;
      state.reason = {name: reason.name, realm: reason instanceof DOMException};
      if (config.cancel === 'reject') return Promise.reject(new TypeError('cancel-reject'));
      if (config.cancel === 'throw') throw new TypeError('cancel-throw');
      if (config.cancel === 'pending') return new Promise(() => {});
      if (config.cancel === 'reenter') {
        try { controller.enqueue('unexpected'); state.reentry = {status: 'enqueued'}; }
        catch (error) { state.reentry = {status: error.name, realm: error instanceof TypeError}; }
      }
      maybeFinish();
    }
  });

  /**
   * 同时观察读/取消操作和 reader.closed，以比较两者收到的错误对象。
   * @param {ReadableStream} stream 接收端流。
   * @param {string} mode 选择读取数据或发送跨源不可克隆的取消原因。
   * @param {function(Object): void} report 均已落定后记录结果。
   * @returns {void}
   */
  function consume(stream, mode, report) {
    const reader = stream.getReader();
    let operation = null, closed = null, operationReason, closedReason;
    const describe = error => ({status: 'rejected', name: error.name, realm: error instanceof DOMException});
    const maybe = () => {
      if (operation === null || closed === null) return;
      report({operation, closed, sameError: operation.status === 'rejected' && closed.status === 'rejected'
        ? operationReason === closedReason : null});
    };
    reader.closed.then(
      () => { closed = {status: 'fulfilled'}; maybe(); },
      error => { closedReason = error; closed = describe(error); maybe(); }
    );
    const promise = mode === 'blocked-cancel'
      ? reader.cancel(new WebAssembly.Module(new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0])))
      : reader.read();
    promise.then(
      () => { operation = {status: 'fulfilled'}; maybe(); },
      error => { operationReason = error; operation = describe(error); maybe(); }
    );
  }
  const report = result => { state.consumer = result; maybeFinish(); };
  channel.port1.onmessage = event => {
    if (event.data === 'ready') channel.port1.postMessage(source, [source]);
  };
  if (config.mode === 'blocked-cancel') {
    // 不透明源使取消原因在跨 Realm 投递时失败。
    const frame = document.createElement('iframe');
    frame.setAttribute('sandbox', 'allow-scripts');
    addEventListener('message', event => {
      if (event.source !== frame.contentWindow) return;
      if (event.data.kind === 'ready') {
        frame.contentWindow.postMessage({kind: 'port'}, '*', [channel.port2]);
      } else if (event.data.kind === 'result') report(event.data.result);
    });
    frame.srcdoc = '<!doctype html><script>' + consume.toString() + `
      onmessage = event => {
        const port = event.ports[0];
        port.onmessage = message => {
          consume(message.data, 'blocked-cancel', result => {
            parent.postMessage({kind: 'result', result}, '*');
            port.close();
          });
        };
        port.start();
        port.postMessage('ready');
      };
      parent.postMessage({kind: 'ready'}, '*');
    <\/script>`;
    document.body.appendChild(frame);
  } else {
    channel.port2.onmessage = event => {
      consume(event.data, config.mode, result => { report(result); channel.port2.close(); });
    };
    channel.port1.postMessage(source, [source]);
  }

  function finish() {
    clearTimeout(fence);
    clearTimeout(grace);
    clearInterval(tick);
    state.sourceDesiredSize = controller.desiredSize;
    state.complete = true;
    channel.port1.close();
    globalThis.probeResult = state;
  }

  function maybeFinish() {
    if (grace !== null || state.consumer === null || state.cancels === 0) return;
    grace = setTimeout(finish, 100);
  }

  // 取消回调可能抛错或返回 pending Promise，仍需独立观察到它已进入。
  const tick = setInterval(maybeFinish, 5);
  const fence = setTimeout(finish, 3000);
}
