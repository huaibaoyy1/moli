import fs from "node:fs";
import path from "node:path";

const root = path.resolve(import.meta.dirname, "..");
const snapshotPath = process.argv[2];
const actualPath = process.argv[3];
const skipNames = new Set([
  "WebGLRenderingContext", "WebGL2RenderingContext",
  "webkitURL", "SVGPoint", "WebKitCSSMatrix", "webkitAudioContext",
  "webkitRTCPeerConnection", "webkitMediaStream", "WebKitMutationObserver",
  "Audio", "Image", "Option",
  "Iterator", "DisposableStack", "AsyncDisposableStack", "Float16Array",
  "SuppressedError", "prompt"
]);
const fixture = snapshotPath
  ? JSON.parse(fs.readFileSync(path.resolve(snapshotPath), "utf8"))
  : JSON.parse(fs.readFileSync(path.join(root, "doc/evidence/api_metadata_fixture.json"), "utf8"));
const gap = snapshotPath && actualPath
  ? buildGapFromSnapshots(fixture, JSON.parse(fs.readFileSync(path.resolve(actualPath), "utf8")))
  : JSON.parse(fs.readFileSync(path.join(root, "doc/evidence/web-api-w5-gap.json"), "utf8"));
const realm = fixture.realms.find(item => item.name === "window");
const interfacePath = path.join(root, "moli-renderer-v8/src/web_api_interfaces.rs");
const interfaceSource = fs.readFileSync(interfacePath, "utf8").replace(/\r\n/g, "\n");
const interfaceNames = source => new Set(source.split(/\r?\n/)
  .map(line => line.trim())
  .filter(line => line.endsWith(";"))
  .map(line => line.replace(/;$/, "").split(/\s|:|=/)[0]));
const declared = interfaceNames(interfaceSource);
const missingNames = gap.missingInterfaces.filter(name => !skipNames.has(name));
const bulkNames = new Set(missingNames);

/**
 * 从 Codex 浏览器和 Moli 的同构 Window 快照生成当前 surface 差集。
 *
 * @param {object} expected Codex 浏览器 Window 快照。
 * @param {object} actual Moli Window 快照。
 * @returns {{missingInterfaces: string[], rows: Array<{name: string, missingProto: string[], missingCtor: string[]}>}} W5 生成器差集。
 * @throws {Error} 快照缺少 Window realm 时抛出。
 */
function buildGapFromSnapshots(expected, actual) {
  const expectedRealm = expected.realms?.find(item => item.name === "window");
  const actualRealm = actual.realms?.find(item => item.name === "window");
  if (!expectedRealm || !actualRealm) throw new Error("Codex/Moli 快照必须包含 window realm");
  const actualTargets = new Map(actualRealm.targets.map(target => [target.label, target]));
  const token = key => key.type === "string"
    ? `string:${key.value}`
    : key.wellKnown ? `well-known:${key.wellKnown}` : `symbol:${key.description || ""}`;
  const keys = target => (target?.enumeration?.reflectOwnKeys?.keys || []).map(key => token(key));
  const names = [...new Set(expectedRealm.targets
    .filter(target => target.label.endsWith(".constructor") || target.label.endsWith(".prototype"))
    .map(target => target.label.replace(/\.(constructor|prototype)$/, "")))].sort();
  const missingInterfaces = [];
  const rows = [];
  for (const name of names) {
    if (skipNames.has(name)) continue;
    const expectedPrototype = expectedRealm.targets.find(target => target.label === `${name}.prototype`);
    const expectedConstructor = expectedRealm.targets.find(target => target.label === `${name}.constructor`);
    if (!expectedPrototype && !expectedConstructor) continue;
    const actualPrototype = actualTargets.get(`${name}.prototype`);
    const actualConstructor = actualTargets.get(`${name}.constructor`);
    if (!actualPrototype || !actualConstructor) missingInterfaces.push(name);
    const actualPrototypeKeys = new Set(keys(actualPrototype));
    const actualConstructorKeys = new Set(keys(actualConstructor));
    const missingProto = keys(expectedPrototype).filter(key => !actualPrototypeKeys.has(key));
    const missingCtor = keys(expectedConstructor).filter(key => !actualConstructorKeys.has(key));
    if (missingProto.length || missingCtor.length) rows.push({name, missingProto, missingCtor});
  }
  return {missingInterfaces, rows};
}

const parentFor = name => {
  const target = realm.targets.find(item => item.label === `${name}.prototype`);
  const parent = target?.prototypeChain?.[0];
  return parent && parent !== "Object" && parent !== "Function" && /^[A-Za-z_$][A-Za-z0-9_$]*$/.test(parent) && (declared.has(parent) || bulkNames.has(parent)) ? parent : null;
};
const interfaceLines = missingNames.filter(name => !declared.has(name)).map(name => `    ${name}${parentFor(name) ? `: ${parentFor(name)}` : ""};`).join("\n");
if (interfaceLines) {
  const marker = "\n}\n\n/// Resolve dynamic native factory choices";
  if (!interfaceSource.includes(marker)) throw new Error("web_api_interfaces.rs marker not found");
  const updated = interfaceSource.replace(marker, `\n${interfaceLines}${marker}`);
  fs.writeFileSync(interfacePath, updated);
}

const token = key => key.type === "string" ? `string:${key.value}` : key.wellKnown ? `well-known:${key.wellKnown}` : `symbol:${key.description || ""}`;
const descriptorMap = target => new Map((target?.enumeration?.descriptors?.descriptors || []).map(item => [token(item.key), item]));
const rows = gap.rows.filter(row => !skipNames.has(row.name));
const members = [];
for (const row of rows) {
  const protoDescriptors = descriptorMap(realm.targets.find(item => item.label === `${row.name}.prototype`));
  const ctorDescriptors = descriptorMap(realm.targets.find(item => item.label === `${row.name}.constructor`));
  for (const key of row.missingProto) {
    if (key === "string:constructor" || key === "well-known:toStringTag") continue;
    const descriptor = protoDescriptors.get(key);
    if (descriptor) members.push(member(row.name, key, descriptor, false));
  }
  for (const key of row.missingCtor) {
    if (key === "string:length" || key === "string:name" || key === "string:prototype") continue;
    const descriptor = ctorDescriptors.get(key);
    if (descriptor) members.push(member(row.name, key, descriptor, true));
  }
}

function member(interfaceName, key, descriptor, staticMember) {
  const kind = descriptor.hasGetter || descriptor.hasSetter
    ? `Accessor { setter: ${descriptor.hasSetter}, static_member: ${staticMember} }`
    : descriptor.valueType === "function"
      ? `Method { length: ${descriptor.functionLength ?? 0}, static_member: ${staticMember} }`
      : `Data { value: ${dataValue(descriptor.valueType)}, static_member: ${staticMember} }`;
  return `    MemberSpec { interface: "${interfaceName}", key: "${key}", enumerable: ${descriptor.enumerable}, configurable: ${descriptor.configurable}, read_only: ${descriptor.writable === false}, kind: MemberKind::${kind} },`;
}

function dataValue(type) {
  if (type === "number") return "DataValue::Number";
  if (type === "string") return "DataValue::String";
  if (type === "object") return "DataValue::Object";
  return "DataValue::Null";
}

const generatedRoot = path.join(root, "moli-renderer-v8/src/context_bootstrap/bulk_surface");
fs.mkdirSync(generatedRoot, { recursive: true });
const chunkSize = 700;
const chunks = [];
for (let index = 0; index < members.length; index += chunkSize) chunks.push(members.slice(index, index + chunkSize));
for (const file of fs.readdirSync(generatedRoot)) fs.unlinkSync(path.join(generatedRoot, file));
for (let index = 0; index < chunks.length; index++) {
  fs.writeFileSync(path.join(generatedRoot, `data_${String(index).padStart(2, "0")}.rs`), `use super::{DataValue, MemberKind, MemberSpec};\n\npub(super) const MEMBERS: &[MemberSpec] = &[\n${chunks[index].join("\n")}\n];\n`);
}

const constructorRows = missingNames.map(name => {
  const global = realm.targets.find(target => target.label === "globalThis");
  const descriptor = descriptorMap(global).get(`string:${name}`);
  return `    ConstructorSpecData { name: "${name}", length: ${descriptor?.functionLength ?? 0} },`;
});
const moduleImports = chunks.map((_, index) => `mod data_${String(index).padStart(2, "0")};`).join("\n");
const memberModules = chunks.map((_, index) => `data_${String(index).padStart(2, "0")}::MEMBERS`).join(", ");
fs.writeFileSync(path.join(root, "moli-renderer-v8/src/context_bootstrap/bulk_surface.rs"), `use super::specs::{ConstructorKind, ConstructorSpec};\nuse crate::{util::{throw_type_error, v8str}, web_api_interfaces};\nuse moli_webapi_declare::{implements_interface, v8};\n\n${moduleImports}\n\n#[derive(Clone, Copy)]\npub(super) enum DataValue { Number, String, Object, Null }\n\n#[derive(Clone, Copy)]\npub(super) enum MemberKind {\n    Method { length: i32, static_member: bool },\n    Accessor { setter: bool, static_member: bool },\n    Data { value: DataValue, static_member: bool },\n}\n\n#[derive(Clone, Copy)]\npub(super) struct MemberSpec {\n    pub(super) interface: &'static str,\n    pub(super) key: &'static str,\n    pub(super) enumerable: bool,\n    pub(super) configurable: bool,\n    pub(super) read_only: bool,\n    pub(super) kind: MemberKind,\n}\n\n#[derive(Clone, Copy)]\nstruct ConstructorSpecData { name: &'static str, length: u8 }\n\nconst CONSTRUCTORS: &[ConstructorSpecData] = &[\n${constructorRows.join("\n")}\n];\n\npub(super) fn append_bulk_constructor_specs(specs: &mut Vec<ConstructorSpec>) {\n    for item in CONSTRUCTORS {\n        if specs.iter().any(|spec| spec.interface.name() == item.name) { continue; }\n        let Some(interface) = web_api_interfaces::descriptor(item.name) else { continue; };\n        specs.push(ConstructorSpec { interface, kind: ConstructorKind::Shell { length: item.length } });\n    }\n}\n\npub(super) fn install_bulk_surface_bindings<'s>(\n    scope: &mut v8::PinScope<'s, '_, ()>,\n    template: v8::Local<'s, v8::FunctionTemplate>,\n    interface: &str,\n) {\n    for member in [${memberModules}].into_iter().flatten().filter(|member| member.interface == interface) {\n        install_member(scope, template, *member);\n    }\n}\n\nfn install_member<'s>(scope: &mut v8::PinScope<'s, '_, ()>, template: v8::Local<'s, v8::FunctionTemplate>, member: MemberSpec) {\n    let key = property_key(scope, member.key);\n    let attributes = property_attributes(member);\n    match member.kind {\n        MemberKind::Method { length, static_member } => {\n            let function = v8::FunctionTemplate::builder(bulk_method_callback)\n                .data(v8str(scope, member.interface).into())\n                .length(length)\n                .constructor_behavior(v8::ConstructorBehavior::Throw)\n                .build(scope);\n            if static_member { template.set_with_attr(key, function.into(), attributes); } else { template.prototype_template(scope).set_with_attr(key, function.into(), attributes); }\n        }\n        MemberKind::Accessor { setter, static_member } => {\n            let getter = v8::FunctionTemplate::builder(bulk_getter_callback)\n                .data(v8str(scope, member.interface).into())\n                .length(0)\n                .constructor_behavior(v8::ConstructorBehavior::Throw)\n                .build(scope);\n            let setter = setter.then(|| v8::FunctionTemplate::builder(bulk_setter_callback).data(v8str(scope, member.interface).into()).length(1).constructor_behavior(v8::ConstructorBehavior::Throw).build(scope));\n            if static_member { template.set_accessor_property(key, Some(getter), setter, attributes); } else { template.prototype_template(scope).set_accessor_property(key, Some(getter), setter, attributes); }\n        }\n        MemberKind::Data { value, static_member } => {\n            let value = data_value(scope, value);\n            if static_member { template.set_with_attr(key, value.into(), attributes); } else { template.prototype_template(scope).set_with_attr(key, value.into(), attributes); }\n        }\n    }\n}\n\nfn property_key<'s>(scope: &mut v8::PinScope<'s, '_, ()>, key: &str) -> v8::Local<'s, v8::Name> {\n    if let Some(symbol) = key.strip_prefix(\"well-known:\") {\n        return match symbol { \"iterator\" => v8::Symbol::get_iterator(scope).into(), \"asyncIterator\" => v8::Symbol::get_async_iterator(scope).into(), \"toStringTag\" => v8::Symbol::get_to_string_tag(scope).into(), \"unscopables\" => v8::Symbol::get_unscopables(scope).into(), _ => v8::String::new(scope, symbol).unwrap().into() };\n    }\n    v8::String::new(scope, key.strip_prefix(\"string:\").unwrap_or(key)).unwrap().into()\n}\n\nfn property_attributes(member: MemberSpec) -> v8::PropertyAttribute {\n    let mut attributes = v8::PropertyAttribute::NONE;\n    if !member.enumerable { attributes = attributes | v8::PropertyAttribute::DONT_ENUM; }\n    if !member.configurable { attributes = attributes | v8::PropertyAttribute::DONT_DELETE; }\n    if member.read_only { attributes = attributes | v8::PropertyAttribute::READ_ONLY; }\n    attributes\n}\n\nfn data_value<'s>(scope: &mut v8::PinScope<'s, '_, ()>, value: DataValue) -> v8::Local<'s, v8::Value> {\n    match value { DataValue::Number => v8::Integer::new(scope, 0).into(), DataValue::String => v8str(scope, \"\").into(), DataValue::Object => v8::null(scope).into(), DataValue::Null => v8::null(scope).into() }\n}\n\nfn receiver_ok<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> bool {\n    let interface = args.data().to_rust_string_lossy(scope);\n    implements_interface(scope, args.this(), &interface)\n}\n\npub(in crate::context_bootstrap) fn bulk_method_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {\n    if !receiver_ok(scope, &args) { throw_type_error(scope, \"Illegal invocation\"); return; }\n    rv.set(v8::undefined(scope).into());\n}\n\npub(in crate::context_bootstrap) fn bulk_getter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {\n    if !receiver_ok(scope, &args) { throw_type_error(scope, \"Illegal invocation\"); return; }\n    rv.set(v8::undefined(scope).into());\n}\n\npub(in crate::context_bootstrap) fn bulk_setter_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {\n    if !receiver_ok(scope, &args) { throw_type_error(scope, \"Illegal invocation\"); }\n}\n`);

const specsPath = path.join(root, "moli-renderer-v8/src/context_bootstrap/specs.rs");
let specs = fs.readFileSync(specsPath, "utf8");
if (!specs.includes("mod bulk_specs;")) specs = specs.replace("mod registry;\n", "mod bulk_specs;\nmod registry;\n");
const bulkSpecCall = "    bulk_specs::append_bulk_constructor_specs(&mut specs);";
const bulkSpecCallCount = (specs.match(/bulk_specs::append_bulk_constructor_specs\(&mut specs\);/g) || []).length;
if (bulkSpecCallCount === 0) specs = specs.replace("stub_specs::insert_ordered(&mut specs);\n", `stub_specs::insert_ordered(&mut specs);\n${bulkSpecCall}\n`);
if (bulkSpecCallCount > 1) {
  specs = specs.replace(/(?:    bulk_specs::append_bulk_constructor_specs\(&mut specs\);\n?)+/g, `${bulkSpecCall}\n`);
}
fs.writeFileSync(specsPath, specs);
fs.writeFileSync(path.join(root, "moli-renderer-v8/src/context_bootstrap/specs/bulk_specs.rs"), `use super::{ConstructorKind, ConstructorSpec};\nuse crate::web_api_interfaces;\n\n#[derive(Clone, Copy)]\nstruct ConstructorSpecData { name: &'static str, length: u8 }\n\nconst BULK: &[ConstructorSpecData] = &[\n${constructorRows.join("\n")}\n];\n\npub(super) fn append_bulk_constructor_specs(specs: &mut Vec<ConstructorSpec>) {\n    for item in BULK {\n        if specs.iter().any(|spec| spec.interface.name() == item.name) { continue; }\n        let Some(interface) = web_api_interfaces::descriptor(item.name) else { continue; };\n        specs.push(ConstructorSpec { interface, kind: ConstructorKind::Shell { length: item.length } });\n    }\n}\n`);

const assetsPath = path.join(root, "moli-renderer-v8/src/context_bootstrap/assets.rs");
let assets = fs.readFileSync(assetsPath, "utf8");
fs.writeFileSync(assetsPath, assets);
const protoPath = path.join(root, "moli-renderer-v8/src/context_bootstrap/assets/prototype_bindings.rs");
let proto = fs.readFileSync(protoPath, "utf8");
if (!proto.includes("bulk_surface::install_bulk_surface_bindings")) proto = proto.replace("super::stub_surface::install_stub_surface_bindings(scope, template, spec);\n", "super::stub_surface::install_stub_surface_bindings(scope, template, spec);\n    crate::context_bootstrap::bulk_surface::install_bulk_surface_bindings(scope, template, spec.interface.name());\n");
fs.writeFileSync(protoPath, proto);
const ctxPath = path.join(root, "moli-renderer-v8/src/context_bootstrap.rs");
let ctx = fs.readFileSync(ctxPath, "utf8");
if (!ctx.includes("mod bulk_surface;")) ctx = ctx.replace("mod assets;\n", "mod assets;\nmod bulk_surface;\n");
fs.writeFileSync(ctxPath, ctx);
