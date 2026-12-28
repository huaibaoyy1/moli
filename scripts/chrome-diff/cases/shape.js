// 全部全局接口与命名空间的外形：成员顺序、描述符、函数名与参数个数、原型链。只读描述符，不调用。
self.TESTS = (() => {
  const flags = d => `${d.enumerable ? 'e' : '-'}${d.configurable ? 'c' : '-'}${'value' in d ? d.writable ? 'w' : '-' : ''}`;
  const fn = f => typeof f === 'function' ? `ƒ ${f.name}/${f.length}${Object.hasOwn(f, 'prototype') ? '+p' : ''}${/\{\s*\[native code\]\s*\}$/.test(Function.prototype.toString.call(f)) ? '' : '!源码'}` : f === undefined ? '-' : `(${typeof f})`;
  const text = (o, k) => { const d = Object.getOwnPropertyDescriptor(o, k); return 'value' in d ? `${flags(d)} ${typeof d.value === 'function' ? fn(d.value) : d.value !== null && typeof d.value === 'object' ? '对象' : JSON.stringify(d.value) ?? String(d.value)}` : `${flags(d)} get ${fn(d.get)} set ${fn(d.set)}`; };
  const names = new Map(), known = value => names.get(value) ?? (value === null ? 'null' : typeof value);
  const globals = Object.getOwnPropertyNames(self).filter(k => /^[A-Z]/.test(k) && !/^(TESTS|MODE|TRAPPED|OWN_KEYS|STRANGE)$/.test(k)), tests = [];
  for (const k of globals) { const v = self[k]; if (typeof v === 'function') { names.set(v, k); if (v.prototype) names.set(v.prototype, `${k}.prototype`); } else if (v && typeof v === 'object') names.set(v, k); }
  const add = (label, object) => {
    tests.push([`${label} ·顺序`, () => Reflect.ownKeys(object).map(String).join()], [`${label} ·原型`, () => known(Object.getPrototypeOf(object))]);
    for (const key of Reflect.ownKeys(object)) if (!(typeof object === 'function' && key === 'prototype' && false)) tests.push([`${label}#${String(key)}`, () => text(object, key)]);
  };
  for (const k of globals) { const v = self[k]; if (v === null || !/^(object|function)$/.test(typeof v)) { tests.push([k, () => String(v)]); continue; } add(k, v); if (typeof v === 'function' && v.prototype) add(`${k}.prototype`, v.prototype); }
  for (const k of Object.getOwnPropertyNames(self).filter(k => !/^(TESTS|MODE|TRAPPED|OWN_KEYS|STRANGE|USE_STANDARD|huaibao|show|runAll|finish|ready|onconnect|\d+)$/.test(k))) tests.push([`self#${k}`, () => text(self, k)]);
  tests.push(['全局原型链', () => { const out = []; for (let p = Object.getPrototypeOf(self); p; p = Object.getPrototypeOf(p)) out.push(known(p)); return out; }]);
  return tests;
})();
