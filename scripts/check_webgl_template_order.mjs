import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';

const root = path.resolve(import.meta.dirname, '..');
const base = path.join(root, 'moli-renderer-v8/src/context_bootstrap');
const order = fs.readFileSync(path.join(base, 'surface_order/data_01.rs'), 'utf8');
const actual = [];
/** 对照既有静态顺序表检查源码安装序列与真实 callback；失败抛 AssertionError，不启动浏览器。 */
for (const [version, name] of [[1, 'WebGLRenderingContext'], [2, 'WebGL2RenderingContext']]) {
  const entries = [...order.matchAll(/OrderEntry \{ name: "([^"]+)", target: SurfaceTarget::(\w+), keys: &\[([^\]]*)\]/g)].filter(match => match[1] === name);
  const expected = new Map(entries.map(match => [match[2], JSON.parse(`[${match[3]}]`)]));
  const text = [0, 1].map(part => fs.readFileSync(path.join(base, `media_file_template/webgl/webgl_${version}_${part}.rs`), 'utf8')).join('\n');
  const fields = [...text.matchAll(/#\[webapi\(([^\n]*)\)\]/g)].filter(match => /^(constant|method|accessor_property) = /.test(match[1])).map(match => ({attr: match[1], key: `string:${match[1].match(/^[a-z_]+ = "([^"]+)"/)[1]}`}));
  assert.deepEqual(fields.map(field => field.key), expected.get('Prototype'), `${name} prototype order`);
  const constants = fields.filter(field => field.attr.startsWith('constant'));
  assert.deepEqual(constants.map(field => field.key), expected.get('Constructor'), `${name} constructor order`);
  assert(constants.every(field => field.attr.includes('dont_delete')), `${name} constants must be final at template installation`);
  assert(!text.includes('reconcile_') && !text.includes('reorder_object'), 'declarations must not patch materialized objects');
  const parameter = fields.find(field => field.key === 'string:getParameter');
  assert(parameter.attr.includes(`callback = webgl${version === 2 ? '2' : ''}_get_parameter_callback`), 'keep real getParameter callback');
  assert(fields.find(field => field.key === 'string:viewport').attr.includes('callback = webgl_viewport_callback'), 'keep viewport state callback');
  assert(fields.find(field => field.key === 'string:createBuffer').attr.includes('callback = webgl_create_buffer_callback'), 'keep real allocation callback');
  assert.equal(constants.find(field => field.key === 'string:DEPTH_BUFFER_BIT').attr.match(/value = ([^,]+)/)[1], '0x0100u32');
  actual.push({interface: name, prototypeMembers: fields.length, constructorConstants: constants.length});
}
const surface = fs.readFileSync(path.join(base, 'surface_order.rs'), 'utf8');
const deferred = surface.slice(surface.indexOf('pub(super) fn reconcile_deferred_runtime_surface_shapes'), surface.indexOf('pub(super) fn reconcile_window_constructor_prototype'));
assert(!deferred.includes('WebGL2RenderingContext'), 'blank realm must not materialize WebGL2 for order patching');
const media = fs.readFileSync(path.join(base, 'media_file_template.rs'), 'utf8');
assert(!media.includes('WebGlRenderingContextTemplateMethodsDeclaration') && !media.includes('WebGl2RenderingContextTemplateDeclaration'), 'remove duplicate old declarations');
for (let index = 0; index < 8; index++) {
  const old = fs.readFileSync(path.join(base, `bulk_surface/data_${String(index).padStart(2, '0')}.rs`), 'utf8');
  assert(!/interface: "WebGL(?:2)?RenderingContext"/.test(old), 'remove migrated interfaces from generic bulk tables');
}
console.log(JSON.stringify({status: 'PASS', sourceOrder: actual, browserOrPerformanceAcceptance: false}, null, 2));
