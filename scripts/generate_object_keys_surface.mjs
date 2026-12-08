import fs from "node:fs";
import path from "node:path";

const root = path.resolve(import.meta.dirname, "..");
const expectedPath = path.resolve(process.argv[2]);
const reportPath = path.resolve(process.argv[3]);
const expected = JSON.parse(fs.readFileSync(expectedPath, "utf8"));
const report = JSON.parse(fs.readFileSync(reportPath, "utf8"));
const realm = expected.realms?.find(item => item.name === "window");
if (!realm) throw new Error("Codex 快照缺少 window realm");

/**
 * 把快照中的字符串 key 转成 surface_order 使用的 token。
 *
 * @param {object} key 快照 key。
 * @returns {string} 稳定字符串 token。
 * @throws {Error} key 不是字符串时抛出。
 */
function token(key) {
  if (!key?.token) throw new Error(`快照 key 缺少稳定 token: ${JSON.stringify(key)}`);
  return key.token;
}

const entries = [];
const globalTarget = realm.targets.find(item => item.label === "globalThis");
for (const target of realm.targets) {
  if (target.label === "globalThis") continue;
  const kind = target.label.endsWith(".constructor")
    ? "Constructor"
    : target.label.endsWith(".prototype")
      ? "Prototype"
      : ["document", "navigator", "location", "performance", "screen"].includes(target.label)
        ? "Object"
        : null;
  if (!kind) continue;
  const suffix = kind === "Constructor" ? ".constructor" : kind === "Prototype" ? ".prototype" : "";
  const name = suffix ? target.label.slice(0, -suffix.length) : target.label;
  entries.push({
    name,
    target: kind,
    keys: (target.enumeration?.objectKeys?.keys || []).map(token),
  });
}
const seen = new Set();
const uniqueEntries = entries.filter(entry => {
  const id = `${entry.name}:${entry.target}`;
  if (seen.has(id)) return false;
  seen.add(id);
  return true;
});
const constructorLengths = (globalTarget?.enumeration?.descriptors?.descriptors || [])
  .filter(item => item.key.type === "string" && item.valueType === "function" && Number.isInteger(item.functionLength))
  .map(item => `    ConstructorLength { name: ${JSON.stringify(item.key.value)}, length: ${item.functionLength} },`)
  .join("\n");

const dataDir = path.join(root, "moli-renderer-v8/src/context_bootstrap/surface_order");
fs.mkdirSync(dataDir, {recursive: true});
for (const file of fs.readdirSync(dataDir)) fs.unlinkSync(path.join(dataDir, file));
const chunkSize = 80;
const chunks = [];
for (let index = 0; index < uniqueEntries.length; index += chunkSize) chunks.push(uniqueEntries.slice(index, index + chunkSize));
for (let index = 0; index < chunks.length; index += 1) {
  const rows = chunks[index].map(entry =>
    `    OrderEntry { name: ${JSON.stringify(entry.name)}, target: SurfaceTarget::${entry.target}, keys: &[${entry.keys.map(JSON.stringify).join(", ")}] },`
  ).join("\n");
  fs.writeFileSync(
    path.join(dataDir, `data_${String(index).padStart(2, "0")}.rs`),
    `use super::{OrderEntry, SurfaceTarget};\n\npub(super) const ENTRIES: &[OrderEntry] = &[\n${rows}\n];\n`
  );
}

const modules = chunks.map((_, index) => `mod data_${String(index).padStart(2, "0")};`).join("\n");
const arrays = chunks.map((_, index) => `data_${String(index).padStart(2, "0")}::ENTRIES`).join(", ");
const surfaceOrderPath = path.join(root, "moli-renderer-v8/src/context_bootstrap/surface_order.rs");
const current = fs.readFileSync(surfaceOrderPath, "utf8");
const helperStart = current.indexOf("/// 根据 Codex");
if (helperStart < 0) throw new Error("surface_order.rs 缺少运行时 helper");
const helper = current.slice(helperStart);
const prefix = `use std::collections::HashMap;\n\nuse moli_webapi_declare::v8;\n\n${modules}\n\n#[derive(Clone, Copy, PartialEq, Eq)]\npub(super) enum SurfaceTarget {\n    Constructor,\n    Prototype,\n    Object,\n}\n\n#[derive(Clone, Copy)]\npub(super) struct OrderEntry {\n    pub(super) name: &'static str,\n    pub(super) target: SurfaceTarget,\n    pub(super) keys: &'static [&'static str],\n}\n\n#[derive(Clone, Copy)]\nstruct ConstructorLength {\n    name: &'static str,\n    length: i32,\n}\n\nconst ENTRIES: &[&[OrderEntry]] = &[${arrays}];\nconst CONSTRUCTOR_LENGTHS: &[ConstructorLength] = &[\n${constructorLengths}\n];\n\n`;
fs.writeFileSync(surfaceOrderPath, prefix + helper);
console.log(JSON.stringify({objectKeyEntries: uniqueEntries.length, chunks: chunks.length, constructorLengths: constructorLengths ? constructorLengths.split("\n").length : 0}, null, 2));
