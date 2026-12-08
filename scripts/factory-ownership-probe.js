(() => {
  const failures = [];
  const samples = [];
  const unsupported = [];
  const descriptor = (object, key) => {
    for (let owner = object, depth = 0; owner; owner = Object.getPrototypeOf(owner), depth++) {
      const value = Object.getOwnPropertyDescriptor(owner, key);
      if (value) return { owner, depth, descriptor: value };
    }
    return null;
  };
  const inspect = (name, object, keys) => {
    const own = Reflect.ownKeys(object).map(String);
    for (const key of keys) {
      const found = descriptor(object, key);
      const d = found?.descriptor;
      const row = {
        name,
        key,
        own,
        depth: found?.depth ?? null,
        owner: found?.owner?.[Symbol.toStringTag] || found?.owner?.constructor?.name || null,
        accessor: !!d && (typeof d.get === "function" || typeof d.set === "function"),
        getter: typeof d?.get === "function",
        setter: typeof d?.set === "function",
        method: typeof d?.value === "function",
        enumerable: d?.enumerable ?? null,
        configurable: d?.configurable ?? null,
        writable: d && Object.prototype.hasOwnProperty.call(d, "writable") ? d.writable : null,
      };
      samples.push(row);
      if (own.includes(key)) failures.push({ name: `${name}.${key}:own-shadow`, detail: own.join(",") });
      if (!d) failures.push({ name: `${name}.${key}:missing`, detail: "no descriptor on instance/prototype chain" });
    }
    const prototype = Object.getPrototypeOf(object);
    samples.push({ name, tag: Object.prototype.toString.call(object), own, prototypeKeys: prototype ? Reflect.ownKeys(prototype).map(String) : [] });
  };
  samples.push({
    name: "globalConstructors",
    DeprecatedStorageQuota: typeof globalThis.DeprecatedStorageQuota,
    DeprecatedStorageInfo: typeof globalThis.DeprecatedStorageInfo,
  });
  const quotaApis = [
    ["webkitTemporaryStorage", navigator.webkitTemporaryStorage, ["queryUsageAndQuota", "requestQuota"]],
    ["webkitPersistentStorage", navigator.webkitPersistentStorage, ["queryUsageAndQuota", "requestQuota"]],
    ["webkitStorageInfo", window.webkitStorageInfo, ["TEMPORARY", "PERSISTENT", "queryUsageAndQuota", "requestQuota"]],
  ];
  for (const [name, object, keys] of quotaApis) {
    if (!object) { unsupported.push({ name, reason: "API unavailable in this Realm" }); continue; }
    inspect(name, object, keys);
  }
  if (typeof DataTransfer !== "function" || typeof File !== "function") {
    unsupported.push({ name: "FileSystem", reason: "DataTransfer or File factory unavailable" });
  } else {
    try {
      const transfer = new DataTransfer();
      transfer.items.add(new File(["ownership-probe"], "ownership-probe.txt", { type: "text/plain" }));
      const entry = transfer.items[0]?.webkitGetAsEntry();
      const filesystem = entry?.filesystem;
      if (!filesystem) unsupported.push({ name: "FileSystem", reason: "synthetic DataTransferItem returned no filesystem path" });
      else inspect("FileSystem", filesystem, ["name", "root"]);
    } catch (error) {
      unsupported.push({ name: "FileSystem", reason: `${error?.name || "Error"}: ${error?.message || error}` });
    }
  }
  return { failures, samples, unsupported };
})()
