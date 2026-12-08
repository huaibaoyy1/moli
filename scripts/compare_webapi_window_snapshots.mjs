import fs from "node:fs";
import path from "node:path";

const projections = ["reflectOwnKeys", "ownPropertyNames", "ownPropertySymbols", "objectKeys", "forIn"];
const defaultAllowlistPath = path.resolve("doc/references/globalThis-custom-allowlist.json");

/**
 * 读取 JSON 快照或 allowlist。
 *
 * @param {string} filePath 文件路径。
 * @returns {*} 解析后的 JSON 值。
 * @throws {Error} 文件不存在、编码错误或 JSON 无效时抛出。
 */
function readJson(filePath) {
  return JSON.parse(fs.readFileSync(path.resolve(filePath), "utf8"));
}

/**
 * 取得 target 的有序 key token。
 *
 * @param {object} target 快照 target。
 * @param {string} projection 枚举投影名称。
 * @returns {string[]} 有序 key token。
 * @throws {Error} target 枚举结构缺失时抛出。
 */
function projectionKeys(target, projection) {
  return (target?.enumeration?.[projection]?.keys || []).map(item => item.token);
}

/**
 * 取得 target 的 descriptor 行。
 *
 * @param {object} target 快照 target。
 * @returns {object[]} descriptor 行。
 * @throws {Error} target descriptor 结构缺失时抛出。
 */
function descriptors(target) {
  return target?.enumeration?.descriptors?.descriptors || [];
}

/**
 * 比较两个数组的完整顺序。
 *
 * @param {string[]} expected 浏览器数组。
 * @param {string[]} actual Moli 数组。
 * @returns {{equal: boolean, expectedCount: number, actualCount: number, firstDifference: number, expectedContext: string[], actualContext: string[]}} 差异结果。
 * @throws {Error} 数组参数不是数组时抛出。
 */
function compareSequence(expected, actual) {
  let firstDifference = -1;
  const limit = Math.max(expected.length, actual.length);
  for (let index = 0; index < limit; index += 1) {
    if (expected[index] !== actual[index]) {
      firstDifference = index;
      break;
    }
  }
  return {
    equal: firstDifference === -1,
    expectedCount: expected.length,
    actualCount: actual.length,
    firstDifference,
    expectedContext: firstDifference < 0 ? [] : expected.slice(firstDifference, firstDifference + 5),
    actualContext: firstDifference < 0 ? [] : actual.slice(firstDifference, firstDifference + 5)
  };
}

/**
 * 判断 descriptor 是否完全相同。
 *
 * @param {object} expected 浏览器 descriptor。
 * @param {object} actual Moli descriptor。
 * @returns {boolean} 是否相同。
 * @throws {Error} descriptor 字段不可比较时抛出。
 */
function descriptorEqual(expected, actual) {
  return expected?.key?.token === actual?.key?.token &&
    ["enumerable", "configurable", "writable", "hasGetter", "hasSetter", "valueType", "functionLength"]
      .every(field => expected?.[field] === actual?.[field]);
}

/**
 * 按当前阶段门槛比较 Object.keys 顺序和接口原型链。
 *
 * @param {object} expected 浏览器 target。
 * @param {object} actual Moli target。
 * @returns {object} target 差异结果；非门槛投影只作为后续诊断保留。
 * @throws {Error} target 结构损坏时抛出。
 */
function compareStrictTarget(expected, actual) {
  if (!actual) return {label: expected.label, status: "MISSING"};
  const checks = {};
  for (const projection of projections) checks[projection] = compareSequence(projectionKeys(expected, projection), projectionKeys(actual, projection));
  checks.descriptors = compareSequence(
    descriptors(expected).map(item => JSON.stringify(item)),
    descriptors(actual).map(item => JSON.stringify(item))
  );
  checks.prototypeChain = compareSequence(expected.prototypeChain || [], actual.prototypeChain || []);
  const isInterfaceObject = expected.label.endsWith(".constructor") || expected.label.endsWith(".prototype");
  const passed = checks.objectKeys.equal && (!isInterfaceObject || checks.prototypeChain.equal);
  return {
    label: expected.label,
    status: passed ? "PASS" : "DIFF",
    acceptance: isInterfaceObject ? "Object.keys order and constructor/prototype chain" : "Object.keys order",
    checks,
    deferredChecks: [
      "reflectOwnKeys",
      "ownPropertyNames",
      "ownPropertySymbols",
      "forIn",
      "descriptors",
      ...(!isInterfaceObject ? ["prototypeChain"] : [])
    ]
  };
}

/**
 * 比较 globalThis 的浏览器共有键和 Moli 自定义键。
 *
 * @param {object} expected 浏览器 globalThis target。
 * @param {object} actual Moli globalThis target。
 * @param {string[]} allowlist Moli 自定义键 allowlist。
 * @returns {object} globalThis 专用差异结果。
 * @throws {Error} globalThis descriptor 缺失时抛出。
 */
function compareGlobalThis(expected, actual, allowlist) {
  if (!actual) return {label: "globalThis", status: "MISSING"};
  const expectedKeys = new Set(projectionKeys(expected, "reflectOwnKeys"));
  const actualKeys = new Set(projectionKeys(actual, "reflectOwnKeys"));
  const missingKeys = [...expectedKeys].filter(key => !actualKeys.has(key));
  const extraKeys = [...actualKeys].filter(key => !expectedKeys.has(key));
  const unallowlistedExtras = extraKeys.filter(key => !allowlist.includes(key));
  const expectedDescriptors = new Map(descriptors(expected).map(item => [item.key.token, item]));
  const actualDescriptors = new Map(descriptors(actual).map(item => [item.key.token, item]));
  const descriptorDiffs = [];
  for (const [key, descriptor] of expectedDescriptors) {
    const actualDescriptor = actualDescriptors.get(key);
    if (!actualDescriptor) continue;
    if (!descriptorEqual(descriptor, actualDescriptor)) descriptorDiffs.push({key, expected: descriptor, actual: actualDescriptor});
  }
  const prototypeChain = compareSequence(expected.prototypeChain || [], actual.prototypeChain || []);
  const checks = {
    browserKeysPresent: {equal: missingKeys.length === 0, missingKeys},
    sharedDescriptors: {equal: descriptorDiffs.length === 0, diffs: descriptorDiffs},
    prototypeChain,
    extraKeys: {equal: unallowlistedExtras.length === 0, extraKeys, unallowlistedExtras},
    orderDiagnostic: {equal: true, orderExempt: true, expectedCount: expectedKeys.size, actualCount: actualKeys.size}
  };
  const passed = checks.browserKeysPresent.equal;
  return {
    label: "globalThis",
    status: passed ? "PASS" : "DIFF",
    acceptance: "browser keys present; globalThis order and custom-key policy are deferred",
    checks,
    deferredChecks: ["sharedDescriptors", "prototypeChain", "extraKeys"]
  };
}

/**
 * 比较两个 Window 快照并生成可持久化报告。
 *
 * @param {object} expected Codex 浏览器快照。
 * @param {object} actual Moli 快照。
 * @param {string[]} allowlist globalThis 自定义键 allowlist。
 * @returns {object} 全量差集报告。
 * @throws {Error} Window realm 缺失时抛出。
 */
function compareSnapshots(expected, actual, allowlist) {
  const expectedRealm = expected.realms?.find(realm => realm.name === "window");
  const actualRealm = actual.realms?.find(realm => realm.name === "window");
  if (!expectedRealm || !actualRealm) throw new Error("两份快照都必须包含 window realm");
  const actualByLabel = new Map(actualRealm.targets.map(target => [target.label, target]));
  const results = expectedRealm.targets.map(target => target.label === "globalThis"
    ? compareGlobalThis(target, actualByLabel.get(target.label), allowlist)
    : compareStrictTarget(target, actualByLabel.get(target.label)));
  const extraTargets = actualRealm.targets
    .map(target => target.label)
    .filter(label => !expectedRealm.targets.some(target => target.label === label));
  const counts = Object.fromEntries(["PASS", "DIFF", "MISSING"].map(status => [
    status,
    results.filter(result => result.status === status).length
  ]));
  const unallowlistedGlobalThis = results.find(result => result.label === "globalThis")
    ?.checks.extraKeys.unallowlistedExtras || [];
  return {
    schemaVersion: "webapi-window-compare/1",
    expected: {source: expected.target?.source, browser: expected.target?.browser, userAgent: expected.target?.userAgent},
    actual: {source: actual.target?.source, browser: actual.target?.browser, userAgent: actual.target?.userAgent},
    scope: {
      expectedTargets: expectedRealm.targets.length,
      actualTargets: actualRealm.targets.length,
      globalThisOrderExempt: true,
      globalThisAllowlist: allowlist
    },
    counts,
    extraTargets,
    globalThisCustomUnallowlisted: unallowlistedGlobalThis,
    acceptance: "Object.keys order and constructor/prototype chains; names/Symbols/descriptors/for-in/extra targets are deferred",
    ok: counts.DIFF === 0 && counts.MISSING === 0,
    deferred: {
      extraTargets,
      globalThisCustomUnallowlisted: unallowlistedGlobalThis,
      checks: ["reflectOwnKeys", "ownPropertyNames", "ownPropertySymbols", "descriptors", "forIn", "extraTargets", "globalThisCustomUnallowlisted"]
    },
    mismatches: results.filter(result => result.status !== "PASS")
  };
}

const expectedPath = process.argv[2];
const actualPath = process.argv[3];
const outputPath = process.argv[4];
if (!expectedPath || !actualPath || !outputPath) throw new Error("用法: node compare_webapi_window_snapshots.mjs EXPECTED.json ACTUAL.json OUTPUT.json [ALLOWLIST.json]");
const allowlistPath = process.argv[5] || defaultAllowlistPath;
const allowlist = fs.existsSync(allowlistPath) ? readJson(allowlistPath) : [];
if (!Array.isArray(allowlist)) throw new Error("globalThis allowlist 必须是 JSON 数组");
const report = compareSnapshots(readJson(expectedPath), readJson(actualPath), allowlist);
fs.mkdirSync(path.dirname(path.resolve(outputPath)), {recursive: true});
fs.writeFileSync(path.resolve(outputPath), `${JSON.stringify(report, null, 2)}\n`, "utf8");
console.log(JSON.stringify({ok: report.ok, counts: report.counts, extraTargets: report.extraTargets.length, globalThisCustomUnallowlisted: report.globalThisCustomUnallowlisted.length}, null, 2));
