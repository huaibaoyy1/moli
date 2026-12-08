/** 核对console命名空间及MemoryInfo；无参数，返回失败和样本Promise；异常计失败，临时分配/Worker测试结束释放，不改变页面原型。 */
(async () => {
  const failures = [], samples = {};
  const methods = ['debug', 'error', 'info', 'log', 'warn', 'dir', 'dirxml', 'table', 'trace', 'group', 'groupCollapsed', 'groupEnd', 'clear', 'count', 'countReset', 'assert', 'profile', 'profileEnd', 'time', 'timeLog', 'timeEnd', 'timeStamp', 'context', 'createTask'];
  const check = (name, value) => { if (!value) failures.push(name); };
  check('console.keys order', JSON.stringify(Object.keys(console)) === JSON.stringify([...methods, 'memory']));
  check('console.own order', JSON.stringify(Reflect.ownKeys(console).map(String)) === JSON.stringify([...methods, 'memory', 'Symbol(Symbol.toStringTag)']));
  check('console namespace prototype', Object.getPrototypeOf(console) !== Object.prototype && Reflect.ownKeys(Object.getPrototypeOf(console)).length === 0);
  check('console tag', Object.prototype.toString.call(console) === '[object console]');
  for (const name of methods) {
    const d = Object.getOwnPropertyDescriptor(console, name);
    check(`${name}.descriptor`, !!d && typeof d.value === 'function' && d.writable && d.enumerable && d.configurable);
    check(`${name}.function shape`, console[name].name === name && console[name].length === (name === 'context' ? 1 : 0));
    try { Reflect.construct(console[name], []); failures.push(`${name}.construct allowed`); } catch (error) { check(`${name}.construct type`, error instanceof TypeError); }
  }
  const descriptor = Object.getOwnPropertyDescriptor(console, 'memory');
  check('console.memory descriptor', descriptor?.enumerable && descriptor.configurable && typeof descriptor.get === 'function' && typeof descriptor.set === 'function' && descriptor.get.name === '' && descriptor.set.name === '' && descriptor.get.length === 0 && descriptor.set.length === 1);
  const memory = () => { const c = console.memory, p = performance.memory; return { c: { used: c.usedJSHeapSize, total: c.totalJSHeapSize, limit: c.jsHeapSizeLimit }, p: { used: p.usedJSHeapSize, total: p.totalJSHeapSize, limit: p.jsHeapSizeLimit } }; };
  const first = memory();
  const a = console.memory, b = performance.memory;
  check('MemoryInfo prototype shared', Object.getPrototypeOf(a) === Object.getPrototypeOf(b) && Object.prototype.toString.call(a) === '[object MemoryInfo]');
  check('MemoryInfo independent snapshots', a !== b && a !== console.memory && b !== performance.memory);
  check('MemoryInfo no own payload', Reflect.ownKeys(a).length === 0 && Reflect.ownKeys(b).length === 0);
  const memoryKeys = ['totalJSHeapSize', 'usedJSHeapSize', 'jsHeapSizeLimit'];
  check('MemoryInfo prototype order', JSON.stringify(Reflect.ownKeys(Object.getPrototypeOf(a)).map(String)) === JSON.stringify([...memoryKeys, 'Symbol(Symbol.toStringTag)']));
  for (const key of memoryKeys) {
    const d = Object.getOwnPropertyDescriptor(Object.getPrototypeOf(a), key);
    check(`${key}.getter shape`, typeof d?.get === 'function' && d.get.name === `get ${key}` && d.get.length === 0 && d.set === undefined && d.enumerable && d.configurable && d.get.call(a) === a[key]);
    let bad = false; try { d.get.call({}); } catch (error) { bad = error instanceof TypeError; } check(`${key}.illegal receiver`, bad);
  }
  check('memory namespace getter borrowed', Object.prototype.toString.call(descriptor.get.call({})) === '[object MemoryInfo]');
  console.memory = 4;
  check('memory assignment ignored', typeof console.memory === 'object');
  console.time('shape-timer'); console.count('shape-count'); console.countReset('shape-count'); console.timeEnd('shape-timer');
  console.log.call(null, 'console borrow probe');
  const context = console.context('shape-context');
  check('console.context native result', !!context && typeof context.log === 'function' && typeof context.count === 'function');
  const task = console.createTask('shape-task');
  check('console.createTask native run', !!task && typeof task.run === 'function' && task.run(() => 37) === 37);
  const run = Object.getOwnPropertyDescriptor(task, 'run');
  check('console task object shape', JSON.stringify(Reflect.ownKeys(task)) === '["run"]' && Object.getPrototypeOf(task) !== Object.prototype && JSON.stringify(Reflect.ownKeys(Object.getPrototypeOf(task))) === '["constructor"]');
  check('console task run shape', task.run.name === 'run' && task.run.length === 0 && JSON.stringify(Reflect.ownKeys(task.run)) === '["length","name","prototype"]' && run.enumerable && run.configurable && run.writable);
  check('console task callback this', task.run(function () { 'use strict'; return this === undefined; }));
  for (const [invoke, message] of [[()=>console.createTask(), 'First argument must be a non-empty string.'], [()=>console.createTask(''), 'First argument must be a non-empty string.'], [()=>console.createTask(1), 'First argument must be a non-empty string.'], [()=>task.run(), 'First argument must be a function.'], [()=>task.run.call({},()=>1), "'run' called with illegal receiver."], [()=>new task.run(()=>1), "'run' called with illegal receiver."]]) {
    let matched = false; try { invoke(); } catch (error) { matched = error.name === 'Error' && error.message === message; } check(`console task error: ${message}`, matched);
  }
  let allocations = new Uint8Array(64 * 1024 * 1024);
  allocations[allocations.length - 1] = 1;
  await new Promise(resolve => setTimeout(resolve, 80));
  const after = memory();
  const follow = memory();
  check('memory allocation increases usage', after.p.used > first.p.used);
  check('memory stable warmed heap limit', first.p.limit > 0 && first.c.limit > 0 && after.p.limit === follow.p.limit && follow.c.limit === follow.p.limit);
  check('memory comparable sample', follow.c.limit === follow.p.limit && Math.abs(follow.c.used - follow.p.used) <= Math.max(1024 * 1024, follow.p.used * 0.05));
  check('memory values ordered', after.p.used > 0 && after.p.total >= after.p.used && after.p.limit >= after.p.total);
  check('retained allocation', allocations.length === 64 * 1024 * 1024 && allocations[allocations.length - 1] === 1);
  allocations = null;
  samples.memory = { first, after, follow };
  const code = `postMessage({keys:Object.keys(console),own:Reflect.ownKeys(console).map(String),tag:Object.prototype.toString.call(console),memory:typeof console.memory})`;
  const url = URL.createObjectURL(new Blob([code], { type: 'text/javascript' }));
  const worker = new Worker(url);
  try {
    samples.worker = await new Promise((resolve, reject) => { const timeout = setTimeout(() => reject(new Error('console Worker timeout')), 5000); worker.onmessage = event => { clearTimeout(timeout); resolve(event.data); }; worker.onerror = event => { clearTimeout(timeout); reject(new Error(event.message || 'console Worker error')); }; });
    check('Worker console order', JSON.stringify(samples.worker.keys) === JSON.stringify(methods));
    check('Worker console tag and memory exposure', samples.worker.tag === '[object console]' && samples.worker.memory === 'undefined');
  } finally { worker.terminate(); URL.revokeObjectURL(url); }
  return { failures, samples };
})()
