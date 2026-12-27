/**
 * 全量插记号：把 JS 里每个表达式的值包进 __mk$(编号, 值)，不增加换行，保持 this、求值顺序与短路。
 * 解析器用 Node 自带的 acorn，需要以 `node --expose-internals` 运行（marks.cjs 会自动带上）。
 */
const acorn = require('internal/deps/acorn/acorn/dist/acorn');
const VALUE = /^(MemberExpression|CallExpression|NewExpression|BinaryExpression|LogicalExpression|UnaryExpression|UpdateExpression|AssignmentExpression|ConditionalExpression|AwaitExpression|YieldExpression|TemplateLiteral|TaggedTemplateExpression|ChainExpression|ImportExpression|Identifier|ThisExpression)$/;
const VALUE_KEYS = /^(test|argument|expression|discriminant|update|init|left|right|consequent|alternate|expressions|elements|object|source)$/;

const parse = (src, options) => { for (const sourceType of ['script', 'module']) try { return acorn.parse(src, {ecmaVersion: 'latest', sourceType, locations: true, allowHashBang: true, allowSuperOutsideMethod: true, ...options}); } catch (e) { if (sourceType === 'module') throw e; } };

/** 返回 {code, sites, toOriginal}；sites 每项为 [行, 列, 类型, 起点, 终点]，编号从 base 开始。语法错误会抛出。 */
exports.instrument = (src, base) => {
  const at = new Map(), sites = [], slot = p => { if (!at.has(p)) at.set(p, ['', '']); return at.get(p); };
  const site = (n, kind) => base + sites.push([n.loc.start.line, n.loc.start.column + 1, kind, n.start, n.end]) - 1;
  const wrap = n => { slot(n.start)[1] += `__mk$(${site(n, n.type)},`; const e = slot(n.end); e[0] = ')' + e[0]; };
  const value = n => visit(n, true), plain = n => visit(n, false);
  /** 可选链内部不能拆开包，否则 a?.b.c 会失去短路；只记链的起点、计算属性、参数和整体结果。 */
  const chain = n => {
    if (n.type === 'MemberExpression' || n.type === 'CallExpression') {
      const inner = n.type === 'MemberExpression' ? n.object : n.callee;
      if (/^(MemberExpression|CallExpression)$/.test(inner.type)) chain(inner); else if (n.type === 'MemberExpression' && inner.type !== 'Super') value(inner); else plain(inner);
      if (n.type === 'CallExpression') n.arguments.forEach(value); else if (n.computed) value(n.property);
    } else value(n);
  };
  const block = (n, kind, args) => { let i = 0; while (n.body[i] && n.body[i].directive) i++; slot(i ? n.body[i - 1].end : n.start + 1)[1] += `;__mk$(${site(n, kind)}${args});`; };
  const func = n => { n.params.forEach(plain); if (n.body.type === 'BlockStatement') { block(n.body, '进入函数', ',0'); n.body.body.forEach(plain); } else { if (!VALUE.test(n.body.type) && n.body.type !== 'SequenceExpression') wrap(n.body); value(n.body); } };
  const visit = (n, wanted) => {
    if (!n || !n.type) return;
    const direct = n.type === 'CallExpression' && ((n.callee.type === 'Identifier' && n.callee.name === 'eval') || (n.callee.type === 'MemberExpression' && !n.callee.computed && n.callee.property.name === 'eval' && /^(window|self|globalThis)$/.test(n.callee.object.name)));
    if (wanted && VALUE.test(n.type) && !(n.type === 'CallExpression' && n.callee.type === 'Super')) wrap(n);
    switch (n.type) {
      case 'ChainExpression': return chain(n.expression);
      case 'MemberExpression': if (n.object.type !== 'Super') value(n.object); if (n.computed) value(n.property); return;
      case 'CallExpression':
        // eval 的调用形式保持原样，只在参数上转换代码文本，直接 eval 的局部作用域不变。
        if (direct) { if (n.arguments[0] && n.arguments[0].type !== 'SpreadElement') { slot(n.arguments[0].start)[1] += '__mk$.code('; const e = slot(n.arguments[0].end); value(n.arguments[0]); e[0] += ')'; } n.arguments.slice(1).forEach(value); return; }
        if (n.callee.type === 'MemberExpression' || n.callee.type === 'Identifier') plain(n.callee); else if (n.callee.type !== 'Super') value(n.callee);
        return n.arguments.forEach(value);
      case 'NewExpression': plain(n.callee); return n.arguments.forEach(value);
      case 'UnaryExpression': return n.operator === 'delete' || (n.operator === 'typeof' && n.argument.type === 'Identifier') ? plain(n.argument) : value(n.argument);
      case 'UpdateExpression': return plain(n.argument);
      case 'BinaryExpression': if (n.left.type !== 'PrivateIdentifier') value(n.left); return value(n.right);
      case 'AssignmentExpression': case 'AssignmentPattern': plain(n.left); return value(n.right);
      case 'ForInStatement': case 'ForOfStatement': plain(n.left); value(n.right); return plain(n.body);
      case 'VariableDeclarator': plain(n.id); return value(n.init);
      case 'Property': if (n.computed) value(n.key); return n.shorthand ? (n.value.type === 'AssignmentPattern' ? value(n.value.right) : undefined) : visit(n.value, wanted);
      case 'ObjectExpression': return n.properties.forEach(value);
      case 'ObjectPattern': return n.properties.forEach(plain);
      case 'ArrayPattern': return n.elements.forEach(plain);
      case 'MethodDefinition': case 'PropertyDefinition': if (n.computed) value(n.key); return value(n.value);
      case 'TaggedTemplateExpression': plain(n.tag); return n.quasi.expressions.forEach(value);
      case 'SpreadElement': return value(n.argument);
      case 'RestElement': return plain(n.argument);
      case 'LabeledStatement': return plain(n.body);
      case 'BreakStatement': case 'ContinueStatement': case 'MetaProperty': case 'Literal': return;
      case 'FunctionDeclaration': case 'FunctionExpression': case 'ArrowFunctionExpression': return func(n);
      case 'ClassDeclaration': case 'ClassExpression': value(n.superClass); return n.body.body.forEach(plain);
      case 'CatchClause': block(n.body, '捕获异常', n.param && n.param.type === 'Identifier' ? ',' + n.param.name : ',0'); return n.body.body.forEach(plain);
      case 'ImportDeclaration': case 'ExportAllDeclaration': return;
      case 'ExportNamedDeclaration': return plain(n.declaration);
    }
    for (const key in n) { const child = n[key]; for (const c of Array.isArray(child) ? child : [child]) if (c && c.type) visit(c, VALUE_KEYS.test(key) && !/(Statement|Declaration|SwitchCase)$/.test(c.type)); }
  };
  parse(src).body.forEach(plain);
  const marks = [...at.keys()].sort((a, b) => a - b), inserts = []; let code = '', last = 0;
  for (const p of marks) { code += src.slice(last, p); const text = at.get(p).join(''); inserts.push([code.length, text.length]); code += text; last = p; }
  code += src.slice(last);
  /** 把插过记号的函数文字还原成网页原文，供 Function.prototype.toString 使用。 */
  const toOriginal = text => { const start = code.indexOf(text); if (start < 0) return null; const map = p => { let shift = 0; for (const [a, len] of inserts) { if (a + len <= p) shift += len; else break; } return p - shift; }; return src.slice(map(start), map(start + text.length)); };
  return {code, sites, src, toOriginal};
};
