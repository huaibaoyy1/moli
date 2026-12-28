(name => {
  const required = { PromiseRejectionEvent: { promise: Promise.resolve() }, FormDataEvent: { formData: new FormData }, BlobEvent: { data: new Blob }, TaskPriorityChangeEvent: { previousPriority: 'user-blocking' } }[name] || {};
  const Interface = globalThis[name], order = [];
  const show = value => typeof value === 'object' && value ? `{${value.constructor.name}}` : typeof value === 'string' ? JSON.stringify(value) : typeof value === 'symbol' ? 'symbol' : String(value);
  const attempt = init => { try { return [new Interface('a', init)]; } catch (error) { return [null, `${error.name}: ${error.message}`]; } };
  const [, failure = ''] = attempt(new Proxy(required, { get(target, key) { if (typeof key === 'string') order.push(key); return target[key]; } }));
  const values = [Symbol(), 1, 'x', NaN, null, {}, -4294967298.7, [1]];
  const lines = [...new Set(order)].map(member => member + ' = ' + values.map(value => { const [event, error] = attempt({ ...required, [member]: value }); return error || show(event[member]); }).join(' ; '));
  return [`# ${name} ${order.join()} ${failure}`.trim(), ...lines].join('\n');
})
