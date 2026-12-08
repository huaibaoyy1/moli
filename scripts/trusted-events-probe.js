(async () => {
  const failures = [], samples = [];
  /** 核对原生扩展合同；参数为标签与条件，返回空；失败汇总，不修改标准事件实现。 */
  function check(name, condition) { if (!condition) failures.push(name); }
  /** 判断非法参数是否拒绝；参数为调用，返回异常名；无异常返回空，异常不越过探针。 */
  function errorOf(call) { try { call(); return ''; } catch (error) { return error.name; } }
  check('native namespace', typeof huaibao === 'object' && typeof huaibao.events.create === 'function' && typeof huaibao.events.dispatch === 'function');
  const target = document.createElement('div');
  const ordinary = new MouseEvent('moli-probe', { clientX: 12, bubbles: true });
  let scriptTrusted;
  target.addEventListener('moli-probe', event => { scriptTrusted = event.isTrusted; }, { once: true });
  target.dispatchEvent(ordinary);
  check('ordinary script event unchanged', ordinary.isTrusted === false && scriptTrusted === false);
  for (const object of [target, document, window, new EventTarget()]) {
    const event = huaibao.events.create('MouseEvent', 'moli-trusted', { clientX: 27, bubbles: true, cancelable: true, view: window });
    const descriptor = Object.getOwnPropertyDescriptor(event, 'isTrusted');
    check('created event trusted and branded', event.isTrusted === true && event instanceof MouseEvent && event.clientX === 27 && event.view === window);
    check('isTrusted descriptor', descriptor.enumerable && !descriptor.configurable && typeof descriptor.get === 'function' && descriptor.set === undefined && descriptor.get.name === 'get isTrusted' && descriptor.get.length === 0);
    check('event own shape', JSON.stringify(Object.keys(event)) === '["isTrusted"]' && !Object.hasOwn(event, 'clientX'));
    let observed;
    const listener = value => { observed = { trusted: value.isTrusted, target: value.target === object, current: value.currentTarget === object }; value.preventDefault(); };
    object.addEventListener('moli-trusted', listener, { once: true });
    const result = huaibao.events.dispatch(object, event);
    check('native dispatch and cancel', result === false && observed?.trusted && observed.target && observed.current && event.defaultPrevented);
    check('dispatch cleanup', event.currentTarget === null && event.eventPhase === 0);
    samples.push({ target: object === window ? 'Window' : Object.prototype.toString.call(object), result, observed, keys: Object.keys(event) });
  }
  const fresh = new Event('moli-upgrade');
  let nativeTrusted = false;
  target.addEventListener('moli-upgrade', event => { nativeTrusted = event.isTrusted; }, { once: true });
  huaibao.events.dispatch(target, fresh);
  check('explicit native dispatch defaults trusted', nativeTrusted && fresh.isTrusted);
  check('non-event interface rejected', errorOf(() => huaibao.events.create('Object', 'x')) === 'TypeError');
  check('wrong target rejected', errorOf(() => huaibao.events.dispatch({}, new Event('x'))) === 'TypeError');
  const invalidTargetEvent = huaibao.events.create('Event', 'moli-invalid');
  check('invalid target preserves event state', errorOf(() => huaibao.events.dispatch({}, invalidTargetEvent)) === 'TypeError' && invalidTargetEvent.isTrusted);
  const uninitialized = document.createEvent('Event');
  check('uninitialized event rejected', errorOf(() => huaibao.events.dispatch(target, uninitialized)) === 'InvalidStateError');
  check('forged event rejected', errorOf(() => huaibao.events.dispatch(target, Object.create(Event.prototype))) === 'TypeError');
  check('create is a method', errorOf(() => new huaibao.events.create('Event', 'x')) === 'TypeError');
  let nested;
  target.addEventListener('moli-nested', event => { nested = errorOf(() => huaibao.events.dispatch(target, event)); }, { once: true });
  huaibao.events.dispatch(target, huaibao.events.create('Event', 'moli-nested'));
  check('reentrant dispatch rejected', nested === 'InvalidStateError');
  const original = window.MouseEvent;
  try {
    window.MouseEvent = function () { throw new Error('replaced constructor called'); };
    const event = huaibao.events.create('MouseEvent', 'moli-intrinsic', { clientX: 31 });
    check('intrinsic creation ignores public constructor replacement', event instanceof original && event.clientX === 31 && event.isTrusted);
  } finally { window.MouseEvent = original; }
  const workerCode = `onmessage=()=>{const target=new EventTarget();let seen;target.addEventListener('probe',e=>{seen=e.isTrusted},{once:true});const event=huaibao.events.create('Event','probe');huaibao.events.dispatch(target,event);const result={trusted:seen,keys:Object.keys(event),performanceOwn:Object.getOwnPropertyNames(performance),timeOrigin:performance.timeOrigin,now:performance.now(),targetOwn:Object.getOwnPropertyNames(target)};postMessage(result)}`;
  const url = URL.createObjectURL(new Blob([workerCode], { type: 'application/javascript' }));
  const worker = new Worker(url);
  try {
    const result = await new Promise((done, fail) => {
      const timeout = setTimeout(() => fail(new Error('Worker trusted probe timeout')), 5000);
      worker.onmessage = event => { clearTimeout(timeout); done(event.data); };
      worker.onerror = event => { clearTimeout(timeout); fail(new Error(event.message || 'Worker trusted probe failed')); };
      worker.postMessage('run');
    });
    check('Worker native trusted entry', result.trusted && JSON.stringify(result.keys) === '["isTrusted"]');
    check('Worker Performance prototype ownership', !result.performanceOwn.includes('timeOrigin') && !result.performanceOwn.includes('now') && result.timeOrigin > 0 && result.now >= 0);
    check('Worker EventTarget ownership', result.targetOwn.length === 0);
    samples.push({ worker: result });
  } finally { worker.terminate(); URL.revokeObjectURL(url); }
  const iframe = document.createElement('iframe');
  try {
    const result = await new Promise((done, fail) => {
      const timeout = setTimeout(() => { window.removeEventListener('message', receive); fail(new Error('iframe trusted probe timeout')); }, 5000);
      const receive = event => {
        if (event.data?.probe !== 'moli-trusted-frame') return;
        clearTimeout(timeout); window.removeEventListener('message', receive); done(event.data);
      };
      window.addEventListener('message', receive);
      iframe.srcdoc = `<script>try{const t=document.createElement('div');let trusted;t.addEventListener('x',e=>trusted=e.isTrusted);const e=huaibao.events.create('MouseEvent','x');huaibao.events.dispatch(t,e);parent.postMessage({probe:'moli-trusted-frame',trusted,keys:Object.keys(e)},'*')}catch(e){parent.postMessage({probe:'moli-trusted-frame',error:e.message},'*')}</script>`;
      document.body.appendChild(iframe);
    });
    check('iframe native trusted entry', result.trusted && JSON.stringify(result.keys) === '["isTrusted"]');
    samples.push({ iframe: result });
  } finally { iframe.remove(); }
  return { failures, samples };
})()
