/**
 * 异步检查FileReader、IndexedDB和Observer实例归属及真实状态回调。
 * @returns {Promise<{failures: string[], samples: object}>} 检查失败项和可序列化运行样本。
 * @throws {Error} 探针需要浏览器标准FileReader、IndexedDB和DOM接口。
 * @注意 在浏览器或Moli Page.evaluate中执行；只创建并删除带唯一名称的临时IndexedDB数据库。
 */
(async () => {
  const failures = [];
  const samples = {};
  const check = (name, condition) => { if (!condition) failures.push(name); };
  /**
   * 查找属性首次出现的原型层。
   * @param {object} object 接收对象。
   * @param {string} name 属性名。
   * @returns {object|null} 原型深度、getter和setter标志。
   * @throws 不主动抛错。
   * @注意 不读取属性值或调用getter。
   */
  const find = (object, name) => {
    let owner = object;
    let depth = 0;
    while (owner) {
      const descriptor = Object.getOwnPropertyDescriptor(owner, name);
      if (descriptor) return { depth, getter: typeof descriptor.get === "function", setter: typeof descriptor.set === "function" };
      owner = Object.getPrototypeOf(owner);
      depth++;
    }
    return null;
  };
  const ownNone = (object, names) => names.every(name => !Object.prototype.hasOwnProperty.call(object, name));
  const getters = (object, names) => names.every(name => find(object, name)?.getter);
  const handlers = (object, names) => names.every(name => { const d = find(object, name); return d?.getter && d.setter; });

  // handler属性必须保持待验实例状态，因此用一次性监听器等待结束事件。
  const reader = new FileReader();
  const readerNames = ["readyState", "result", "error", "onloadstart", "onprogress", "onload", "onloadend", "onerror", "onabort"];
  const readerHandlers = ["loadstart", "progress", "load", "loadend", "error", "abort"];
  const readerPrototype = Object.getPrototypeOf(reader);
  const readerOrder = [];
  const readerSamples = { result: null, readyState: null, error: null, eventOrder: readerOrder };
  const readerCallbacks = Object.fromEntries(readerHandlers.map(type => [type, () => readerOrder.push(`handler:${type}`)]));
  for (const type of readerHandlers) reader[`on${type}`] = readerCallbacks[type];
  const readerHandlerRoundtrip = readerHandlers.every(type => reader[`on${type}`] === readerCallbacks[type]);
  for (const type of readerHandlers) reader.addEventListener(type, () => readerOrder.push(`listener:${type}`));
  const readerDone = new Promise(resolve => reader.addEventListener("loadend", resolve, { once: true }));
  const text = "storage-observer-local";
  reader.readAsText(new Blob([text], { type: "text/plain" }));
  await readerDone;
  readerSamples.result = reader.result;
  readerSamples.readyState = reader.readyState;
  readerSamples.error = reader.error;
  const firedReaderTypes = [...new Set(readerOrder.map(value => value.slice(value.indexOf(":") + 1)))];
  const readerHandlersFired = ["loadstart", "load", "loadend"].every(type => readerOrder.includes(`handler:${type}`));
  const readerListenersFired = ["loadstart", "load", "loadend"].every(type => readerOrder.includes(`listener:${type}`));
  check("file-reader-standard-members-not-own", ownNone(reader, readerNames));
  check("file-reader-members-are-prototype-accessors", getters(reader, readerNames));
  check("file-reader-handler-setter-roundtrip", readerHandlerRoundtrip);
  check("file-reader-property-handlers-fire", readerHandlersFired);
  check("file-reader-event-listeners-fire", readerListenersFired);
  check("file-reader-read-completes", reader.result === text && reader.readyState === FileReader.DONE && reader.error === null);
  let fileReaderIllegalReceiver = false;
  try { Object.getOwnPropertyDescriptor(readerPrototype, "result").get.call({}); } catch (error) { fileReaderIllegalReceiver = error instanceof TypeError; }
  check("file-reader-illegal-receiver-TypeError", fileReaderIllegalReceiver);
  samples.fileReader = { ownership: Object.fromEntries(readerNames.map(name => [name, find(reader, name)])), ownKeys: Object.keys(reader), firedTypes: firedReaderTypes, handlerAndListenerOrder: readerOrder, handlerRoundtrip: readerHandlerRoundtrip, illegalReceiverTypeError: fileReaderIllegalReceiver, ...readerSamples };

  const host = document.body || document.documentElement;
  const target = document.createElement("div");
  target.style.cssText = "position:fixed;left:8px;top:8px;width:32px;height:24px;overflow:hidden";
  host.appendChild(target);
  let mutationObserver;
  let resizeObserver;
  let intersectionObserver;
  let database;
  const databaseName = `__moli_storage_observer_${Date.now()}_${Math.random().toString(36).slice(2)}`;
  try {
    // 等open成功，确保versionchange事务已结束后再启动普通事务。
    let openRequest;
    const openOrder = [];
    const upgradePromise = new Promise((resolve, reject) => {
      openRequest = indexedDB.open(databaseName, 1);
      openRequest.addEventListener("upgradeneeded", () => openOrder.push("listener:upgradeneeded"));
      openRequest.onupgradeneeded = event => {
        openOrder.push("handler:upgradeneeded");
        const db = event.target.result;
        const tx = openRequest.transaction;
        const store = db.createObjectStore("records", { keyPath: "id" });
        store.createIndex("kind", "kind");
        store.put({ id: 1, kind: "seed", value: "one" });
        const dbNames = ["name", "version", "objectStoreNames", "onabort", "onclose", "onerror", "onversionchange"];
        const txNames = ["db", "mode", "error", "objectStoreNames", "onabort", "oncomplete", "onerror"];
        const storeNames = ["name", "keyPath", "indexNames", "transaction", "autoIncrement"];
        check("idb-open-request-members-not-own", ownNone(openRequest, ["result", "error", "source", "transaction", "readyState", "onsuccess", "onerror", "onblocked", "onupgradeneeded"]));
        check("idb-open-request-fields-are-prototype-accessors", getters(openRequest, ["result", "error", "source", "transaction", "readyState", "onsuccess", "onerror", "onblocked", "onupgradeneeded"]));
        check("idb-open-request-handlers-are-prototype-accessors", handlers(openRequest, ["onsuccess", "onerror", "onblocked", "onupgradeneeded"]));
        check("idb-upgrade-request-state", openRequest.result === db && openRequest.transaction === tx);
        check("idb-database-members-not-own", ownNone(db, dbNames));
        check("idb-database-fields-are-prototype-accessors", getters(db, dbNames));
        check("idb-database-handlers-are-prototype-accessors", handlers(db, ["onabort", "onclose", "onerror", "onversionchange"]));
        check("idb-database-values", db.name === databaseName && db.version === 1 && db.objectStoreNames.contains("records"));
        check("idb-transaction-members-not-own", ownNone(tx, txNames));
        check("idb-transaction-fields-are-prototype-accessors", getters(tx, txNames));
        check("idb-transaction-handlers-are-prototype-accessors", handlers(tx, ["onabort", "oncomplete", "onerror"]));
        check("idb-upgrade-transaction-values", tx.db === db && tx.mode === "versionchange" && tx.error === null && tx.objectStoreNames.contains("records"));
        check("idb-object-store-members-not-own", ownNone(store, storeNames) && !("db" in store));
        check("idb-object-store-fields-are-prototype-accessors", getters(store, storeNames));
        check("idb-object-store-values", store.name === "records" && store.keyPath === "id" && store.autoIncrement === false && store.transaction === tx && store.indexNames.contains("kind"));
        const index = store.index("kind");
        const indexNames = ["name", "objectStore", "keyPath", "multiEntry", "unique"];
        check("idb-index-members-not-own", ownNone(index, indexNames));
        check("idb-index-fields-are-prototype-accessors", getters(index, indexNames));
        check("idb-index-values", index.name === "kind" && index.objectStore === store && index.keyPath === "kind" && index.multiEntry === false && index.unique === false);
      };
      openRequest.onsuccess = event => {
        openOrder.push("handler:success");
        database = event.target.result;
        resolve();
      };
      openRequest.addEventListener("success", () => openOrder.push("listener:success"));
      openRequest.onerror = () => reject(openRequest.error || new Error("IDB open failed"));
    });
    await upgradePromise;
    database = openRequest.result;
    check("idb-open-request-ready-state-after-success", openRequest.readyState === "done");
    check("idb-open-handler-setter-roundtrip", typeof openRequest.onupgradeneeded === "function" && typeof openRequest.onsuccess === "function");

    const tx = database.transaction("records", "readwrite");
    const store = tx.objectStore("records");
    const txOrder = [];
    tx.addEventListener("complete", () => txOrder.push("listener:complete"));
    tx.oncomplete = () => txOrder.push("handler:complete");
    let putRequest;
    const putPromise = new Promise((resolve, reject) => {
      putRequest = store.put({ id: 2, kind: "probe", value: "two" });
      putRequest.addEventListener("success", () => txOrder.push("listener:request-success"));
      putRequest.onsuccess = () => { txOrder.push("handler:request-success"); resolve(putRequest.result); };
      putRequest.onerror = () => reject(putRequest.error || new Error("IDB put failed"));
    });
    const transactionDone = new Promise(resolve => tx.addEventListener("complete", resolve));
    const putKey = await putPromise;
    const requestNames = ["result", "error", "source", "transaction", "readyState", "onsuccess", "onerror"];
    check("idb-request-members-not-own", ownNone(putRequest, requestNames));
    check("idb-request-fields-are-prototype-accessors", getters(putRequest, requestNames));
    check("idb-request-handlers-are-prototype-accessors", handlers(putRequest, ["onsuccess", "onerror"]));
    check("idb-request-values", putKey === 2 && putRequest.result === 2 && putRequest.error === null && putRequest.source === store && putRequest.transaction === tx && putRequest.readyState === "done");
    check("idb-request-handler-setter-roundtrip", typeof putRequest.onsuccess === "function" && typeof putRequest.onerror === "function");
    await transactionDone;

    const readTx = database.transaction("records", "readonly");
    const readStore = readTx.objectStore("records");
    const index = readStore.index("kind");
    const range = IDBKeyRange.only("seed");
    const cursorNames = ["source", "direction", "key", "primaryKey", "request", "value"];
    const rangeNames = ["lower", "upper", "lowerOpen", "upperOpen"];
    check("idb-key-range-members-not-own", ownNone(range, rangeNames));
    check("idb-key-range-fields-are-prototype-accessors", getters(range, rangeNames));
    check("idb-key-range-values", range.lower === "seed" && range.upper === "seed" && range.lowerOpen === false && range.upperOpen === false);
    let cursorRequest;
    let cursor;
    const cursorPromise = new Promise((resolve, reject) => {
      cursorRequest = index.openCursor(range);
      cursorRequest.onsuccess = () => { cursor = cursorRequest.result; resolve(cursor); };
      cursorRequest.onerror = () => reject(cursorRequest.error || new Error("IDB cursor failed"));
    });
    await cursorPromise;
    check("idb-cursor-request-completed", cursor instanceof IDBCursorWithValue);
    if (cursor) {
      check("idb-cursor-members-not-own", ownNone(cursor, cursorNames));
      check("idb-cursor-fields-are-prototype-accessors", getters(cursor, cursorNames));
      check("idb-cursor-values", cursor.source === index && cursor.direction === "next" && cursor.key === "seed" && cursor.primaryKey === 1 && cursor.request === cursorRequest && cursor.value.id === 1);
    }
    await new Promise(resolve => readTx.oncomplete = resolve);
    samples.indexedDb = { databaseName, openOrder, transactionOrder: txOrder, request: { result: putRequest.result, error: putRequest.error, readyState: putRequest.readyState }, cursor: cursor ? { key: cursor.key, primaryKey: cursor.primaryKey, value: cursor.value, direction: cursor.direction } : null, keyRange: { lower: range.lower, upper: range.upper, lowerOpen: range.lowerOpen, upperOpen: range.upperOpen } };
  } catch (error) {
    failures.push(`indexeddb-operation-error:${error?.name || "Error"}:${error?.message || String(error)}`);
    samples.indexedDb = { databaseName, error: `${error?.name || "Error"}:${error?.message || String(error)}` };
  } finally {
    database?.close();
    try {
      const deletion = indexedDB.deleteDatabase(databaseName);
      await new Promise((resolve, reject) => { deletion.onsuccess = resolve; deletion.onerror = () => reject(deletion.error || new Error("IDB cleanup failed")); deletion.onblocked = () => reject(new Error("temporary IDB cleanup blocked")); });
      samples.indexedDbCleanup = "deleted";
    } catch (error) {
      failures.push(`indexeddb-cleanup-error:${error?.name || "Error"}:${error?.message || String(error)}`);
      samples.indexedDbCleanup = `${error?.name || "Error"}:${error?.message || String(error)}`;
    }
  }

  let mutationRecord;
  mutationObserver = new MutationObserver(records => { mutationRecord = records[0]; });
  const mutationPromise = new Promise(resolve => {
    mutationObserver = new MutationObserver(records => { mutationRecord = records[0]; resolve(); });
    mutationObserver.observe(target, { attributes: true, attributeOldValue: true });
    target.setAttribute("data-storage-observer", "changed");
  });
  await mutationPromise;
  mutationObserver.disconnect();
  const mutationNames = ["type", "target", "addedNodes", "removedNodes", "previousSibling", "nextSibling", "attributeName", "attributeNamespace", "oldValue"];
  check("mutation-record-created", !!mutationRecord);
  if (mutationRecord) {
    check("mutation-record-members-not-own", ownNone(mutationRecord, mutationNames));
    check("mutation-record-fields-are-prototype-accessors", getters(mutationRecord, mutationNames));
    check("mutation-record-values", mutationRecord.type === "attributes" && mutationRecord.target === target && mutationRecord.attributeName === "data-storage-observer" && mutationRecord.oldValue === null && mutationRecord.addedNodes.length === 0 && mutationRecord.removedNodes.length === 0);
    let mutationIllegalReceiver = false;
    try { Object.getOwnPropertyDescriptor(Object.getPrototypeOf(mutationRecord), "type").get.call({}); } catch (error) { mutationIllegalReceiver = error instanceof TypeError; }
    check("mutation-record-illegal-receiver-TypeError", mutationIllegalReceiver);
    samples.mutationRecord = { ownership: Object.fromEntries(mutationNames.map(name => [name, find(mutationRecord, name)])), ownKeys: Object.keys(mutationRecord), values: { type: mutationRecord.type, targetIsSame: mutationRecord.target === target, attributeName: mutationRecord.attributeName, oldValue: mutationRecord.oldValue } };
  }

  const resizePromise = new Promise(resolve => {
    resizeObserver = new ResizeObserver(entries => resolve(entries[0]));
    resizeObserver.observe(target);
  });
  const resizeEntry = await resizePromise;
  resizeObserver.disconnect();
  const resizeNames = ["target", "contentRect", "contentBoxSize", "borderBoxSize", "devicePixelContentBoxSize"];
  const sizeNames = ["inlineSize", "blockSize"];
  check("resize-entry-members-not-own", ownNone(resizeEntry, resizeNames));
  check("resize-entry-fields-are-prototype-accessors", getters(resizeEntry, resizeNames));
  check("resize-entry-state", resizeEntry.target === target && typeof resizeEntry.contentRect.width === "number" && resizeEntry.contentBoxSize.length > 0 && resizeEntry.borderBoxSize.length > 0 && resizeEntry.devicePixelContentBoxSize.length > 0);
  const size = resizeEntry.contentBoxSize[0];
  check("resize-size-members-not-own", ownNone(size, sizeNames));
  check("resize-size-fields-are-prototype-accessors", getters(size, sizeNames));
  check("resize-size-values", typeof size.inlineSize === "number" && typeof size.blockSize === "number");
  let resizeIllegalReceiver = false;
  try { Object.getOwnPropertyDescriptor(Object.getPrototypeOf(resizeEntry), "target").get.call({}); } catch (error) { resizeIllegalReceiver = error instanceof TypeError; }
  check("resize-entry-illegal-receiver-TypeError", resizeIllegalReceiver);
  samples.resize = { entry: { ownership: Object.fromEntries(resizeNames.map(name => [name, find(resizeEntry, name)])), ownKeys: Object.keys(resizeEntry), contentRect: { width: resizeEntry.contentRect.width, height: resizeEntry.contentRect.height }, sizes: { content: resizeEntry.contentBoxSize.map(item => ({ inlineSize: item.inlineSize, blockSize: item.blockSize })), border: resizeEntry.borderBoxSize.map(item => ({ inlineSize: item.inlineSize, blockSize: item.blockSize })), devicePixelContent: resizeEntry.devicePixelContentBoxSize.map(item => ({ inlineSize: item.inlineSize, blockSize: item.blockSize })) } }, sizeOwnership: Object.fromEntries(sizeNames.map(name => [name, find(size, name)])), sizeOwnKeys: Object.keys(size) };

  const intersectionPromise = new Promise(resolve => {
    intersectionObserver = new IntersectionObserver(entries => resolve(entries[0]), { threshold: 0 });
    intersectionObserver.observe(target);
  });
  const intersectionEntry = await intersectionPromise;
  intersectionObserver.disconnect();
  const intersectionNames = ["time", "rootBounds", "boundingClientRect", "intersectionRect", "isIntersecting", "intersectionRatio", "target", "isVisible"];
  check("intersection-entry-created", !!intersectionEntry);
  if (intersectionEntry) {
    check("intersection-entry-members-not-own", ownNone(intersectionEntry, intersectionNames));
    check("intersection-entry-fields-are-prototype-accessors", getters(intersectionEntry, intersectionNames));
    check("intersection-entry-state", intersectionEntry.target === target && typeof intersectionEntry.time === "number" && typeof intersectionEntry.boundingClientRect.width === "number" && typeof intersectionEntry.intersectionRect.width === "number");
    let intersectionIllegalReceiver = false;
    try { Object.getOwnPropertyDescriptor(Object.getPrototypeOf(intersectionEntry), "target").get.call({}); } catch (error) { intersectionIllegalReceiver = error instanceof TypeError; }
    check("intersection-entry-illegal-receiver-TypeError", intersectionIllegalReceiver);
    samples.intersection = { ownership: Object.fromEntries(intersectionNames.map(name => [name, find(intersectionEntry, name)])), ownKeys: Object.keys(intersectionEntry), time: intersectionEntry.time, isIntersecting: intersectionEntry.isIntersecting, intersectionRatio: intersectionEntry.intersectionRatio, targetIdentity: intersectionEntry.target === target, illegalReceiverTypeError: intersectionIllegalReceiver };
  }
  const intersectionObserverNames = ["root", "rootMargin", "scrollMargin", "thresholds", "delay", "trackVisibility"];
  check("intersection-observer-members-not-own", ownNone(intersectionObserver, intersectionObserverNames));
  check("intersection-observer-fields-are-prototype-accessors", getters(intersectionObserver, intersectionObserverNames));
  samples.intersectionObserver = { ownership: Object.fromEntries(intersectionObserverNames.map(name => [name, find(intersectionObserver, name)])), ownKeys: Object.keys(intersectionObserver), root: intersectionObserver.root, rootMargin: intersectionObserver.rootMargin, thresholds: intersectionObserver.thresholds };
  intersectionObserver.disconnect();
  mutationObserver.disconnect();
  resizeObserver.disconnect();
  target.remove();
  return { failures, samples };
})()
