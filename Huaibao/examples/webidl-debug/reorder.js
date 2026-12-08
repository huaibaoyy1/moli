(() => {
  const target = DOMRect.prototype;
  const keys = () => Object.getOwnPropertyNames(target).filter(key => key !== 'constructor');
  const value = new DOMRect(1, 2, 3, 4);
  const snapshot = keys();
  const saved = Object.getOwnPropertyDescriptor(target, 'x');
  const reversed = [...snapshot].reverse();
  const equal = (a, b, why) => { if (JSON.stringify(a) !== JSON.stringify(b)) throw Error(`${why}: ${JSON.stringify(a)} != ${JSON.stringify(b)}`); };
  const throws = (fn, message) => {
    try { fn(); } catch (error) { if (error instanceof TypeError && (!message || error.message === message)) return true; throw error; }
    throw Error('expected TypeError');
  };
  huaibao.webidl.webidlreorder(target, reversed);
  equal(keys(), reversed, 'actual own key order');
  if (Object.getOwnPropertyDescriptor(target, 'x').get !== saved.get) throw Error('reorder lost original function');
  equal(saved.get.call(value), 1, 'saved native getter');
  const withoutHeight = reversed.filter(key => key !== 'height');
  huaibao.webidl.webidlreorder(target, withoutHeight);
  equal(Object.hasOwn(target, 'height'), false, 'removed own member');
  const state = new WeakMap();
  const z = {
    name: 'Z', kind: 'property', type: 'DOMString',
    get() { return state.get(this) ?? 'initial'; },
    set(result) { state.set(this, result); },
  };
  const method = { name: 'sum', kind: 'method', args: ['long', 'long'], returns: 'long', call(a, b) { return a + b; } };
  const replace = withoutHeight.map(key => key === 'x' ? { name: key, replace: true, kind: 'property', type: 'double', get() { return 8; } } : key);
  huaibao.webidl.webidlreorder(target, [z, ...replace, method]);
  equal(keys(), ['Z', ...withoutHeight, 'sum'], 'add and replace order');
  equal(value.x, 8, 'explicit replacement');
  equal(saved.get.call(value), 1, 'old saved native getter still callable');
  const descriptor = Object.getOwnPropertyDescriptor(target, 'Z');
  descriptor.set.call(value, 42);
  equal(descriptor.get.call(value), '42', 'WebIDL DOMString conversion');
  equal([descriptor.enumerable, descriptor.configurable, descriptor.get.length, descriptor.set.length], [true, true, 0, 1], 'accessor descriptor');
  equal(Function.prototype.toString.call(descriptor.get), 'function get Z() { [native code] }', 'native getter string');
  equal(Function.prototype.toString.call(descriptor.set), 'function set Z() { [native code] }', 'native setter string');
  throws(() => descriptor.get.call({}), 'Illegal invocation');
  throws(() => descriptor.get.call(Object.create(target)), 'Illegal invocation');
  throws(() => descriptor.set.call({}, 1), 'Illegal invocation');
  throws(() => Reflect.construct(descriptor.get, []));
  if (frames.length) {
    const foreign = new frames[0].DOMRect(1, 2, 3, 4);
    descriptor.set.call(foreign, 'child');
    equal(descriptor.get.call(foreign), 'child', 'legal receiver from an iframe');
    equal(Object.hasOwn(frames[0].DOMRect.prototype, 'Z'), false, 'another Realm remains unchanged');
  }
  throws(() => value.sum(2));
  equal(value.sum('2', 4), 6, 'method arguments follow declaration');
  equal(Function.prototype.toString.call(target.sum), 'function sum() { [native code] }', 'native method string');
  const prior = keys();
  throws(() => huaibao.webidl.webidlreorder(target, [...prior, 'missing']));
  equal(keys(), prior, 'invalid plan made no change');
  huaibao.webidl.webidlreorder(target, [...prior, { name: 'EXAMPLE_CONSTANT', kind: 'constant', value: 17 }]);
  for (const owner of [target, DOMRect]) {
    const { value, enumerable, writable, configurable } = Object.getOwnPropertyDescriptor(owner, 'EXAMPLE_CONSTANT');
    equal([value, enumerable, writable, configurable], [17, true, false, false], 'WebIDL constant descriptor');
  }
  throws(() => huaibao.webidl.webidlreorder(target, prior));
  equal(keys(), [...prior, 'EXAMPLE_CONSTANT'], 'nonconfigurable failure made no change');
  return { passed: true, order: keys(), preservedReference: true, removed: true, nativeAccessors: true, illegalInvocation: true, method: true, constant: true, invalidPlanAtomic: true };
})()
