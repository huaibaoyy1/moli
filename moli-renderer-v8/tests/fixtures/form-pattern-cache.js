(() => {
  const input = document.createElement('input');
  document.body.append(input);
  const results = [];
  const check = (element, pattern, value, expected) => {
    element.pattern = pattern;
    element.value = value;
    const actual = element.validity.patternMismatch;
    if (actual !== expected) throw new Error(`pattern ${pattern}, value ${value}, expected ${expected}, got ${actual}`);
    results.push(actual);
  };
  check(input, 'a+', 'aaa', false);
  check(input, 'a+', 'baa', true);
  check(input, '[', 'baa', false);
  check(input, '[', 'aba', false);
  check(input, '', 'baa', true);
  check(input, 'a+', '', false);
  check(input, String.raw`[\p{Letter}&&\p{ASCII}]+`, 'ABC', false);
  check(input, String.raw`[\p{Letter}&&\p{ASCII}]+`, 'é', true);

  const iframe = document.createElement('iframe');
  document.body.append(iframe);
  const childInput = iframe.contentDocument.createElement('input');
  iframe.contentDocument.body.append(childInput);
  check(childInput, 'a+', 'aaa', false);
  document.body.append(document.adoptNode(childInput));
  check(childInput, 'a+', 'bbb', true);

  input.type = 'email';
  input.multiple = true;
  check(input, '[a-z]@example[.]test', 'a@example.test, b@example.test', false);
  check(input, '[a-z]@example[.]test', 'a@example.test, b@other.test', true);
  input.removeAttribute('pattern');
  if (input.validity.patternMismatch) throw new Error('pattern removal');

  input.type = 'text';
  const oldRegExp = globalThis.RegExp;
  try {
    globalThis.RegExp = () => { throw new Error('user RegExp must never run'); };
    check(input, 'a+', 'bbb', true);
    check(input, '(b)\\1', 'bb', false);
  } finally {
    globalThis.RegExp = oldRegExp;
  }
  return JSON.stringify(results);
})()
