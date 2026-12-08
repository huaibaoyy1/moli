import { readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(fileURLToPath(new URL('..', import.meta.url)));
const bulkDir = path.join(root, 'moli-renderer-v8/src/context_bootstrap/bulk_surface');
const sourceRoot = path.join(root, 'moli-renderer-v8/src');

const bulk = new Map();
for (const file of readdirSync(bulkDir).filter((name) => /^data_\d+\.rs$/.test(name))) {
  const source = readFileSync(path.join(bulkDir, file), 'utf8');
  for (const match of source.matchAll(/MemberSpec \{ interface: "([^"]+)", key: "([^"]+)"/g)) {
    const members = bulk.get(match[1]) ?? [];
    members.push(match[2].replace(/^string:/, ''));
    bulk.set(match[1], members);
  }
}

const rustFiles = [];
function walk(directory) {
  for (const entry of readdirSync(directory, { withFileTypes: true })) {
    const file = path.join(directory, entry.name);
    if (entry.isDirectory()) walk(file);
    else if (entry.name.endsWith('.rs') && !file.includes(`${path.sep}bulk_surface${path.sep}`) && !file.includes(`${path.sep}surface_order${path.sep}`)) rustFiles.push(file);
  }
}
walk(sourceRoot);

const owners = new Map();
for (const file of rustFiles) {
  const source = readFileSync(file, 'utf8');
  for (const match of source.matchAll(/interface\s*=\s*web_api_interfaces::([A-Za-z0-9_]+)/g)) {
    const files = owners.get(match[1]) ?? [];
    files.push(path.relative(root, file));
    owners.set(match[1], files);
  }
}

const remaining = [...bulk.entries()].sort(([left], [right]) => left.localeCompare(right));
console.log(`remaining bulk interfaces: ${remaining.length}`);
console.log(`remaining bulk members: ${remaining.reduce((total, [, members]) => total + members.length, 0)}`);
for (const [name, members] of remaining) {
  const owner = owners.get(name) ?? [];
  console.log(`${name}: members=${members.length}; source_owner=${owner.length ? owner.join('|') : 'none'}`);
}

const reconcileFiles = [
  'moli-renderer-v8/src/context_bootstrap/constructor_lengths.rs',
  'moli-renderer-v8/src/context_bootstrap/exposed_interfaces/materialize.rs',
  'moli-renderer-v8/src/context_bootstrap/window_template.rs',
  'moli-renderer-v8/src/context_bootstrap/runtime_state/window_bindings.rs',
];
for (const file of reconcileFiles) {
  const source = readFileSync(path.join(root, file), 'utf8');
  const count = (source.match(/reconcile_(?:interface_shape|deferred_runtime_surface_shapes|window_constructor_prototype)/g) ?? []).length;
  console.log(`${file}: reconcile_references=${count}`);
}
