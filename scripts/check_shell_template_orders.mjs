import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const root = fileURLToPath(new URL('../', import.meta.url));
const base = 'moli-renderer-v8/src/context_bootstrap/bulk_surface/';
const fixture = JSON.parse(readFileSync(path.join(root, 'doc/evidence/SHELL_SOURCE_ORDER_BASELINE.json'), 'utf8'));
const files = new Map();

/** 参数为相对路径；返回源码，读取失败抛文件错误；同一文件只读一次，检查器不参与生产初始化。 */
function read(file) { if (!files.has(file)) files.set(file, readFileSync(path.join(root, file), 'utf8')); return files.get(file); }

/** 参数为文件/声明名；返回严格解析的 unit 成员，遗漏时断言失败；仅解析本批固定声明，不处理任意 Rust。 */
function fields(file, declaration) {
  const body = read(file).match(new RegExp(`struct ${declaration} \\{([\\s\\S]*?)\\n\\}`));
  assert.notEqual(body, null, `declaration: ${declaration}`);
  const matches = [...body[1].matchAll(/#\[webapi\(([^\n]+)\)\]\s+((?:r#)?\w+): \(\),/g)];
  assert.equal(matches.length, (body[1].match(/: \(\),/g) ?? []).length, `${declaration} parsed fields`);
  return matches.map(([, attrs]) => {
    const symbol = attrs.match(/symbol = "([^"]+)"/)?.[1];
    const name = attrs.match(/name = "([^"]+)"/)?.[1];
    assert.equal(Boolean(name || symbol), true, `${declaration} explicit key`);
    return { attrs, key: symbol ? `well-known:${symbol}` : `string:${name}`, kind: attrs.split(',')[0] };
  });
}

let members = 0;
// 逐项比对迁移前 metadata，避免只核对顺序却漏掉 setter、静态归属或常量值。
for (const item of fixture.interfaces) {
  const file = `${base}shell_declarations/${item.file}`;
  const parsed = fields(file, item.decl);
  const proto = parsed.filter(f => f.kind !== 'static_method');
  const constructor = parsed.filter(f => f.kind === 'static_method' || f.kind === 'constant');
  assert.deepEqual(proto.map(f => f.key), item.proto, `${item.name}.Prototype`);
  assert.deepEqual(constructor.map(f => f.key), item.constructor, `${item.name}.Constructor`);
  assert.equal(read(file).includes(`${item.decl}::initialize_template(scope, template);`), true, `${item.name} constructor install`);
  assert.equal(read(file).includes(`${item.decl}::initialize_prototype_template(scope, prototype);`), true, `${item.name} prototype install`);
  for (const [, owner, key, enumerable, configurable, readOnly, kind, parameter, isStatic] of item.members) {
    const entry = (isStatic ? constructor : proto).find(f => f.key === key);
    assert.notEqual(entry, undefined, `${owner}.${key} missing`);
    const flags = entry.attrs.split(/, /);
    assert.equal(flags.includes('enumerable'), enumerable, `${owner}.${key} enumerable`);
    assert.equal(flags.includes('dont_delete'), !configurable, `${owner}.${key} configurable`);
    assert.equal(kind === 'Data' || flags.includes('readonly'), readOnly, `${owner}.${key} writable`);
    if (kind === 'Method') {
      assert.equal(entry.kind, isStatic ? 'static_method' : 'method', `${owner}.${key} static`);
      assert.equal(entry.attrs.includes(`length = ${parameter}`), true, `${owner}.${key} length`);
      assert.equal(entry.attrs.includes('callback = crate::context_bootstrap::bulk_surface::bulk_method_callback'), true, `${owner}.${key} callback`);
    } else if (kind === 'Accessor') {
      assert.equal(entry.kind, 'accessor_property');
      assert.equal(entry.attrs.includes('getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback'), true, `${owner}.${key} getter`);
      assert.equal(entry.attrs.includes('setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback'), parameter, `${owner}.${key} setter`);
    } else {
      assert.equal(entry.kind, 'constant');
      const number = parameter === 'Number' ? 0 : Number(parameter.match(/^Integer\((-?\d+)\)$/)[1]);
      assert.equal(entry.attrs.includes(`value = ${number}i32`), true, `${owner}.${key} value`);
    }
    if (kind !== 'Data') assert.equal(entry.attrs.includes(`data = crate::util::v8str(scope, "${owner}")`), true, `${owner}.${key} receiver data`);
    members++;
  }
}

for (const file of readdirSync(path.join(root, base))) {
  if (!/^data_\d+\.rs$/.test(file)) continue;
  const source = read(base + file);
  for (const item of fixture.interfaces) assert.equal(source.includes(`interface: "${item.name}"`), false, `${item.name} duplicate bulk`);
}
for (const file of readdirSync(path.join(root, base + 'shell_declarations'))) {
  if (!/^shell_\d+\.rs$/.test(file)) continue;
  const source = read(base + 'shell_declarations/' + file);
  assert.equal(/reconcile_|reorder_object|sort\(/.test(source), false, `${file} runtime sorting`);
  assert.equal(source.split('\n').filter(line => line.trim() && !line.trim().startsWith('//')).length <= 1500, true, `${file} line limit`);
}
console.log(JSON.stringify({ status: 'PASS', interfaces: fixture.interfaces.length, migratedMembers: members, flagsAndCallbacks: 'unchanged', browserAcceptance: false }));
