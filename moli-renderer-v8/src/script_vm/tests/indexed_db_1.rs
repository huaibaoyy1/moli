use super::*;
use moli_url::origin_ascii_serialization;

#[test]
fn indexed_db_first_use_ignores_public_constructor_overrides() {
    let fixture = include_str!("../../../tests/fixtures/indexeddb-first-use.js");
    for mode in ["number", "function", "getter", "delete"] {
        let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-first-use.test/");
        assert_eq!(
            vm.lazy_constructor_materialization_count_for_test("IDBFactory")
                .expect("initial IDBFactory materialization count"),
            0,
            "{mode}: IDBFactory must remain lazy before the probe"
        );
        assert_eq!(
            vm.eval(&format!("({fixture})({mode:?})"))
                .unwrap_or_else(|error| panic!("{mode}: first IndexedDB access failed: {error}")),
            "ok"
        );
        assert_eq!(
            vm.lazy_constructor_materialization_count_for_test("IDBFactory")
                .expect("final IDBFactory materialization count"),
            1,
            "{mode}: first IndexedDB access must materialize the intrinsic exactly once"
        );
    }
}

#[test]
fn indexed_db_runtime_state_is_created_on_first_use_without_window_slots() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-lazy-runtime.test/");

    let result = vm
        .eval(
            r#"
(() => {
  const slots = [
    "__moliWindowIndexedDB",
    "__moliIndexedDbTaskQueue",
    "__moliIndexedDbOpenDatabases",
    "__moliIndexedDbBlockedOpenQueue",
    "__moliIndexedDbReadwriteTransactionQueue"
  ];
  const before = slots.map((name) => Object.prototype.hasOwnProperty.call(window, name));
  const descriptor = Object.getOwnPropertyDescriptor(window, "indexedDB");
  const factory = indexedDB;
  const after = slots.map((name) => Object.prototype.hasOwnProperty.call(window, name));
  return JSON.stringify({
    before,
    after,
    descriptor: {
      present: !!descriptor,
      enumerable: !!descriptor?.enumerable,
      configurable: !!descriptor?.configurable,
      hasGetter: typeof descriptor?.get === "function"
    },
    constructors: [typeof IDBFactory, typeof IDBRequest, typeof IDBDatabase],
    factory: {
      type: typeof factory,
      open: typeof factory.open,
      branded: factory instanceof IDBFactory
    }
  });
})()
"#,
        )
        .expect("indexeddb runtime state probe should evaluate");

    assert_eq!(
        result,
        r#"{"before":[false,false,false,false,false],"after":[false,false,false,false,false],"descriptor":{"present":true,"enumerable":true,"configurable":true,"hasGetter":true},"constructors":["function","function","function"],"factory":{"type":"object","open":"function","branded":true}}"#
    );
}

#[test]
fn indexed_db_ignores_legacy_window_slot_names() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-legacy-slot-poison.test/");

    vm.eval(
        r#"
(() => {
  const poisonFactory = { open: () => { throw new Error("poisoned factory"); } };
  window.__moliWindowIndexedDB = poisonFactory;
  window.__moliIndexedDbTaskQueue = [{ __poisoned: "task" }];
  window.__moliIndexedDbOpenDatabases = [{ __poisoned: "open" }];
  window.__moliIndexedDbBlockedOpenQueue = [{ __poisoned: "blocked" }];
  window.__moliIndexedDbReadwriteTransactionQueue = [{ __poisoned: "readwrite" }];

  const factory = indexedDB;
  globalThis.__indexedDbLegacySlotResult = "pending";
  const open = factory.open("app", 1);
  open.onerror = () => {
    globalThis.__indexedDbLegacySlotResult = `open-error:${open.error && open.error.name}`;
  };
  open.onupgradeneeded = () => {
    open.result.createObjectStore("kv");
  };
  open.onsuccess = () => {
    globalThis.__indexedDbLegacySlotResult = JSON.stringify({
      ignoredFactory: factory !== poisonFactory,
      sameFactory: indexedDB === factory,
      brandedFactory: factory instanceof IDBFactory,
      brandedDatabase: open.result instanceof IDBDatabase,
      poisonedTaskSlotStillPageOwned: window.__moliIndexedDbTaskQueue?.[0]?.__poisoned === "task"
    });
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb legacy slot poison workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbLegacySlotResult)")
        .expect("indexeddb legacy slot poison result should be readable");

    assert_eq!(
        result,
        r#"{"ignoredFactory":true,"sameFactory":true,"brandedFactory":true,"brandedDatabase":true,"poisonedTaskSlotStillPageOwned":true}"#
    );
}

#[tokio::test]
async fn indexed_db_databases_returns_committed_name_version_snapshot() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(
        "https://indexeddb-databases-list.test/",
        &loader,
    );

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbDatabasesResult = "pending";
  function openDb(name, version) {
    return new Promise((resolve, reject) => {
      const request = indexedDB.open(name, version);
      request.onupgradeneeded = () => {};
      request.onerror = () => reject(request.error && request.error.name);
      request.onsuccess = () => {
        request.result.close();
        resolve();
      };
    });
  }
  Promise.resolve()
    .then(() => openDb("beta", 2))
    .then(() => openDb("alpha", 1))
    .then(() => {
      const setterHits = [];
      for (const key of ["name", "version"]) {
        Object.defineProperty(Object.prototype, key, {
          configurable: true,
          set(value) { setterHits.push(`${key}:${typeof value}`); }
        });
      }
      return indexedDB.databases().finally(() => {
        for (const key of ["name", "version"]) {
          delete Object.prototype[key];
        }
      }).then(databases => ({ databases, setterHits }));
    })
    .then(({ databases, setterHits }) => {
      const firstNameDescriptor = Object.getOwnPropertyDescriptor(databases[0], "name");
      const firstVersionDescriptor = Object.getOwnPropertyDescriptor(databases[0], "version");
      globalThis.__indexedDbDatabasesResult = JSON.stringify({
        promiseBrand: indexedDB.databases() instanceof Promise,
        entries: databases.map(database => `${database.name}:${database.version}`),
        objectKeys: databases.map(database => Object.keys(database).join(",")),
        firstNameDescriptor,
        firstVersionDescriptor,
        setterHits
      });
    }, error => {
      globalThis.__indexedDbDatabasesResult = `rejected:${error && error.name}`;
    });
  return "scheduled";
})()
"#,
    )
    .expect("indexedDB databases list workflow should schedule");

    for _ in 0..8 {
        if vm
            .eval("String(globalThis.__indexedDbDatabasesResult !== 'pending')")
            .expect("IndexedDB databases list state should evaluate")
            == "true"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("IndexedDB databases list should advance");
    }

    let result = vm
        .eval("String(globalThis.__indexedDbDatabasesResult)")
        .expect("indexedDB databases list result should be readable");

    assert_eq!(
        result,
        r#"{"promiseBrand":true,"entries":["alpha:1","beta:2"],"objectKeys":["name,version","name,version"],"firstNameDescriptor":{"value":"alpha","writable":true,"enumerable":true,"configurable":true},"firstVersionDescriptor":{"value":1,"writable":true,"enumerable":true,"configurable":true},"setterHits":[]}"#
    );
}

#[tokio::test]
async fn indexed_db_databases_resolves_from_child_message_handler() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(
        "https://indexeddb-child-databases-message.test/",
        &loader,
    );

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbChildDatabasesMessages = [];
  globalThis.__indexedDbChildDatabasesReady = false;
  const frame = document.createElement("iframe");
  frame.srcdoc = `
    <script>
      window.onmessage = () => {
        indexedDB.databases().then(
          () => parent.postMessage({ result: "resolved" }, "*"),
          error => parent.postMessage({ result: error && error.name }, "*")
        );
      };
      parent.postMessage({ kind: "ready" }, "*");
    </` + `script>`;
  window.onmessage = event => {
    if (event.data && event.data.kind === "ready") {
      globalThis.__indexedDbChildDatabasesReady = true;
      return;
    }
    globalThis.__indexedDbChildDatabasesMessages.push({
      data: event.data,
      sourceIsChild: event.source === frame.contentWindow
    });
  };
  (document.body || document.documentElement || document).appendChild(frame);
  globalThis.__indexedDbChildDatabasesFrame = frame;
  return "ready";
})()
"#,
    )
    .expect("child databases message setup should evaluate");
    advance_page_task_executor_until_eval_equals(
        &mut vm,
        &loader,
        "String(globalThis.__indexedDbChildDatabasesReady)",
        "true",
        "srcdoc IndexedDB child should publish its ready fact",
    )
    .await;
    vm.eval("__indexedDbChildDatabasesFrame.contentWindow.postMessage({}, '*')")
        .expect("child databases message should evaluate");

    advance_page_task_executor_until_eval_equals(
        &mut vm,
        &loader,
        "String(globalThis.__indexedDbChildDatabasesMessages.length)",
        "1",
        "child IndexedDB databases response should arrive",
    )
    .await;

    let result = vm
        .eval("JSON.stringify(globalThis.__indexedDbChildDatabasesMessages)")
        .expect("child databases message result should evaluate");
    assert_eq!(
        result,
        r#"[{"data":{"result":"resolved"},"sourceIsChild":true}]"#
    );
}

#[test]
fn indexed_db_internal_slots_are_not_object_own_properties() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-private-slots.test/");

    vm.eval(
        r#"
(() => {
  const hiddenPrefixes = ["__moliIndexedDb", "moli.IndexedDb"];
  const leaks = {};
  function remember(name, value) {
    if (value === null || (typeof value !== "object" && typeof value !== "function")) {
      return value;
    }
    const own = Reflect.ownKeys(value)
      .map((key) => String(key))
      .filter((key) => hiddenPrefixes.some((prefix) => key.startsWith(prefix)));
    if (own.length) {
      leaks[name] = own;
    }
    return value;
  }

  globalThis.__indexedDbPrivateSlotVisibilityResult = "pending";
  const open = remember("openRequest", remember("factory", indexedDB).open("app", 1));
  open.onerror = () => {
    globalThis.__indexedDbPrivateSlotVisibilityResult = `open-error:${open.error && open.error.name}`;
  };
  open.onupgradeneeded = () => {
    const db = remember("upgradeDatabase", open.result);
    const tx = remember("upgradeTransaction", open.transaction);
    const store = remember("upgradeObjectStore", db.createObjectStore("posts"));
    remember("upgradeIndex", store.createIndex("by-tag", "tag"));
    remember("upgradeTransactionAfterStore", tx);
  };
  open.onsuccess = () => {
    remember("openRequestDone", open);
    const db = remember("database", open.result);
    const writeTx = remember("writeTransaction", db.transaction("posts", "readwrite"));
    const writeStore = remember("writeObjectStore", writeTx.objectStore("posts"));
    const putReq = remember("putRequest", writeStore.put({ tag: "news", value: "one" }, "a"));
    putReq.onsuccess = () => remember("putRequestDone", putReq);
    writeTx.oncomplete = () => {
      remember("writeTransactionDone", writeTx);
      const readTx = remember("readTransaction", db.transaction("posts"));
      const readStore = remember("readObjectStore", readTx.objectStore("posts"));
      const index = remember("readIndex", readStore.index("by-tag"));
      const range = remember("keyRange", IDBKeyRange.only("news"));
      const cursorReq = remember("cursorRequest", index.openCursor(range));
      cursorReq.onsuccess = () => {
        remember("cursorRequestDone", cursorReq);
        const cursor = remember("cursor", cursorReq.result);
        if (!cursor) {
          globalThis.__indexedDbPrivateSlotVisibilityResult = "missing-cursor";
          return;
        }
        const leakKeys = Object.keys(leaks).sort();
        globalThis.__indexedDbPrivateSlotVisibilityResult = leakKeys.length
          ? `leaks:${JSON.stringify(leaks)}`
          : `ok:${cursor.key}:${cursor.primaryKey}:${cursor.value.value}`;
      };
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb private slot visibility workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbPrivateSlotVisibilityResult)")
        .expect("indexeddb private slot visibility result should be readable");

    assert_eq!(result, "ok:news:a:one");
}

#[test]
fn indexed_db_request_declared_properties_preserve_own_enumerable_surface() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-request-enumerable.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbRequestEnumerableResult = "pending";
  const open = indexedDB.open(`app-${Math.random()}`, 1);
  const openKeys = Object.keys(open).sort();
  const openSourceIsNull = open.source === null;
  const openTransactionIsNull = open.transaction === null;
  const openHandlers = [
    Object.hasOwn(open, "onupgradeneeded"),
    Object.hasOwn(open, "onblocked")
  ];
  open.onupgradeneeded = () => open.result.createObjectStore("kv");
  open.onsuccess = () => {
    const db = open.result;
    const databaseKeys = Object.keys(db).sort();
    const databaseHandlers = [
      Object.hasOwn(db, "onabort"),
      Object.hasOwn(db, "onclose"),
      Object.hasOwn(db, "onerror"),
      Object.hasOwn(db, "onversionchange")
    ];
    const tx = db.transaction("kv");
    const transactionKeys = Object.keys(tx).sort();
    const transactionHandlers = [
      Object.hasOwn(tx, "onabort"),
      Object.hasOwn(tx, "oncomplete"),
      Object.hasOwn(tx, "onerror")
    ];
    const request = tx.objectStore("kv").get("missing");
    globalThis.__indexedDbRequestEnumerableResult = JSON.stringify({
      openKeys,
      openHandlers,
      databaseKeys,
      databaseHandlers,
      databaseVersion: db.version,
      databaseStores: db.objectStoreNames.contains("kv"),
      transactionKeys,
      transactionHandlers,
      transactionMode: tx.mode,
      transactionStores: tx.objectStoreNames.contains("kv"),
      requestKeys: Object.keys(request).sort(),
      requestHandlers: [
        Object.hasOwn(request, "onupgradeneeded"),
        Object.hasOwn(request, "onblocked")
      ],
      openSourceIsNull,
      openTransactionIsNull,
      initialReadyState: request.readyState
    });
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb request enumerable workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbRequestEnumerableResult)")
        .expect("indexeddb request enumerable result should be readable");

    assert_eq!(
        result,
        r#"{"openKeys":["error","onblocked","onerror","onsuccess","onupgradeneeded","readyState","result","source","transaction"],"openHandlers":[true,true],"databaseKeys":["name","objectStoreNames","onabort","onclose","onerror","onversionchange","version"],"databaseHandlers":[true,true,true,true],"databaseVersion":1,"databaseStores":true,"transactionKeys":["db","error","mode","objectStoreNames","onabort","oncomplete","onerror"],"transactionHandlers":[true,true,true],"transactionMode":"readonly","transactionStores":true,"requestKeys":["error","onerror","onsuccess","readyState","result","source","transaction"],"requestHandlers":[false,false],"openSourceIsNull":true,"openTransactionIsNull":true,"initialReadyState":"pending"}"#
    );
}

#[test]
fn indexed_db_dom_string_list_methods_are_declared() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-dom-string-list-declared.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbDomStringListResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => {
    open.result.createObjectStore("kv");
  };
  open.onsuccess = () => {
    const list = open.result.objectStoreNames;
    const prototype = Reflect.getPrototypeOf(list);
    const contains = Object.getOwnPropertyDescriptor(prototype, "contains");
    const item = Object.getOwnPropertyDescriptor(prototype, "item");
    const length = Object.getOwnPropertyDescriptor(prototype, "length");
    const index = Object.getOwnPropertyDescriptor(list, "0");
    const ArrayConstructor = Array;
    const originalValues = ArrayConstructor.prototype.values;
    const originalGetPrototypeOf = Object.getPrototypeOf;
    const poisoned = () => {
      throw new Error("public Array prototype was observed");
    };
    ArrayConstructor.prototype.values = poisoned;
    Object.getPrototypeOf = poisoned;
    globalThis.Array = undefined;
    try {
      list[0] = "changed";
      const deleted = delete list[0];
      let constructorError = "none";
      try {
        new DOMStringList();
      } catch (error) {
        constructorError = error && error.name;
      }
      globalThis.__indexedDbDomStringListResult = JSON.stringify({
        isArray: ArrayConstructor.isArray(list),
        brand: list instanceof DOMStringList,
        prototypeParent: Reflect.getPrototypeOf(prototype) === Object.prototype,
        ownNames: Object.getOwnPropertyNames(list).sort(),
        keys: Object.keys(list).sort(),
        indexDescriptor: [
          index.enumerable,
          index.writable,
          index.configurable,
          index.value
        ],
        mutationBlocked: list[0] === "kv" && deleted === false,
        prototypeDescriptors: [
          contains.enumerable,
          contains.writable,
          contains.configurable,
          contains.value.name,
          contains.value.length,
          item.enumerable,
          item.writable,
          item.configurable,
          item.value.name,
          item.value.length,
          length.enumerable,
          typeof length.get
        ],
        iteratorIntrinsic:
          prototype[Symbol.iterator] === originalValues &&
          [...list].join(",") === "kv",
        constructorError,
        containsKv: list.contains("kv"),
        containsMissing: list.contains("missing"),
        item0: list.item(0),
        item1Null: list.item(1) === null
      });
    } finally {
      ArrayConstructor.prototype.values = originalValues;
      Object.getPrototypeOf = originalGetPrototypeOf;
      globalThis.Array = ArrayConstructor;
    }
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb DOMStringList declaration workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbDomStringListResult)")
        .expect("indexeddb DOMStringList declaration result should be readable");

    assert_eq!(
        result,
        r#"{"isArray":false,"brand":true,"prototypeParent":true,"ownNames":["0"],"keys":["0"],"indexDescriptor":[true,false,true,"kv"],"mutationBlocked":true,"prototypeDescriptors":[true,true,true,"contains",1,true,true,true,"item",1,true,"function"],"iteratorIntrinsic":true,"constructorError":"TypeError","containsKv":true,"containsMissing":false,"item0":"kv","item1Null":true}"#
    );
}

#[test]
fn indexed_db_ignores_legacy_object_slot_names() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-legacy-object-slot-poison.test/");

    vm.eval(
        r#"
(() => {
  const legacySlots = [
    "__moliIndexedDbEventListeners",
    "__moliIndexedDbPendingResult",
    "__moliIndexedDbPendingError",
    "__moliIndexedDbRequestBlockedDispatched",
    "__moliIndexedDbDatabaseHandle",
    "__moliIndexedDbDatabaseMetadata",
    "__moliIndexedDbDatabaseUpgradeTransaction",
    "__moliIndexedDbDatabaseKey",
    "__moliIndexedDbDatabaseClosed",
    "__moliIndexedDbTransactionHandle",
    "__moliIndexedDbTransactionActive",
    "__moliIndexedDbTransactionFinished",
    "__moliIndexedDbTransactionAborted",
    "__moliIndexedDbTransactionStarted",
    "__moliIndexedDbTransactionStartScheduled",
    "__moliIndexedDbTransactionDbKey",
    "__moliIndexedDbTransactionOperationQueue",
    "__moliIndexedDbTransactionPending",
    "__moliIndexedDbTransactionCommitScheduled",
    "__moliIndexedDbTransactionAbortDispatched",
    "__moliIndexedDbObjectStoreName",
    "__moliIndexedDbObjectStoreMetadata",
    "__moliIndexedDbIndexMarker",
    "__moliIndexedDbKeyRangeMarker",
    "__moliIndexedDbCursorRequest",
    "__moliIndexedDbCursorEntries",
    "__moliIndexedDbCursorPosition",
    "__moliIndexedDbCursorKeyOnly",
    "__moliIndexedDbTaskKind"
  ];
  function poison(value) {
    if (value === null || (typeof value !== "object" && typeof value !== "function")) {
      return value;
    }
    for (const slot of legacySlots) {
      value[slot] = { poisoned: slot };
    }
    return value;
  }

  globalThis.__indexedDbLegacyObjectSlotResult = "pending";
  const open = poison(poison(indexedDB).open("app", 1));
  open.onerror = () => {
    globalThis.__indexedDbLegacyObjectSlotResult = `open-error:${open.error && open.error.name}`;
  };
  open.onupgradeneeded = () => {
    const db = poison(open.result);
    poison(open.transaction);
    const store = poison(db.createObjectStore("posts"));
    poison(store.createIndex("by-tag", "tag"));
  };
  open.onsuccess = () => {
    poison(open);
    const db = poison(open.result);
    const tx = poison(db.transaction("posts", "readwrite"));
    const store = poison(tx.objectStore("posts"));
    const putReq = poison(store.put({ tag: "news", value: "one" }, "a"));
    putReq.onerror = () => {
      globalThis.__indexedDbLegacyObjectSlotResult = `put-error:${putReq.error && putReq.error.name}`;
    };
    tx.onerror = () => {
      globalThis.__indexedDbLegacyObjectSlotResult = `write-error:${tx.error && tx.error.name}`;
    };
    tx.oncomplete = () => {
      const readTx = poison(db.transaction("posts"));
      const readStore = poison(readTx.objectStore("posts"));
      const index = poison(readStore.index("by-tag"));
      const range = poison(IDBKeyRange.only("news"));
      const cursorReq = poison(index.openCursor(range));
      cursorReq.onerror = () => {
        globalThis.__indexedDbLegacyObjectSlotResult = `cursor-error:${cursorReq.error && cursorReq.error.name}`;
      };
      cursorReq.onsuccess = () => {
        poison(cursorReq);
        const cursor = poison(cursorReq.result);
        globalThis.__indexedDbLegacyObjectSlotResult = cursor
          ? `ok:${cursor.key}:${cursor.primaryKey}:${cursor.value.value}`
          : "missing-cursor";
      };
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb legacy object slot poison workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbLegacyObjectSlotResult)")
        .expect("indexeddb legacy object slot poison result should be readable");

    assert_eq!(result, "ok:news:a:one");
}

#[test]
fn indexed_db_runtime_owner_ignores_object_prototype_pollution() {
    let mut vm = new_storage_page_task_executor_test_vm(
        "https://indexeddb-runtime-prototype-pollution.test/",
    );

    vm.eval(
        r#"
(() => {
  const poisonFactory = {
    open() {
      throw new Error("poisoned inherited factory");
    }
  };
  const pollutedKeys = [
    "factory",
    "factoryInitialized",
    "taskQueue",
    "openDatabases",
    "blockedOpenQueue",
    "readwriteTransactionQueue",
    "moli.IndexedDb.runtime.factory",
    "moli.IndexedDb.runtime.factoryInitialized",
    "moli.IndexedDb.runtime.taskQueue",
    "moli.IndexedDb.runtime.openDatabases",
    "moli.IndexedDb.runtime.blockedOpenQueue",
    "moli.IndexedDb.runtime.readwriteTransactionQueue"
  ];
  function cleanup() {
    for (const key of pollutedKeys) {
      delete Object.prototype[key];
    }
  }

  Object.prototype.factory = poisonFactory;
  Object.prototype.factoryInitialized = true;
  Object.prototype.taskQueue = [{ poisoned: "task" }];
  Object.prototype.openDatabases = [{ poisoned: "open" }];
  Object.prototype.blockedOpenQueue = [{ poisoned: "blocked" }];
  Object.prototype.readwriteTransactionQueue = [{ poisoned: "readwrite" }];
  Object.prototype["moli.IndexedDb.runtime.factory"] = poisonFactory;
  Object.prototype["moli.IndexedDb.runtime.factoryInitialized"] = true;
  Object.prototype["moli.IndexedDb.runtime.taskQueue"] = [{ poisoned: "private-task" }];
  Object.prototype["moli.IndexedDb.runtime.openDatabases"] = [{ poisoned: "private-open" }];
  Object.prototype["moli.IndexedDb.runtime.blockedOpenQueue"] = [{ poisoned: "private-blocked" }];
  Object.prototype["moli.IndexedDb.runtime.readwriteTransactionQueue"] = [{ poisoned: "private-readwrite" }];

  globalThis.__indexedDbRuntimePrototypePollutionResult = "pending";
  try {
    const factory = indexedDB;
    const openType = typeof factory.open;
    if (openType !== "function") {
      cleanup();
      globalThis.__indexedDbRuntimePrototypePollutionResult = `bad-factory:${openType}`;
      return "scheduled";
    }
    const open = factory.open("app", 1);
    open.onerror = () => {
      const name = open.error && open.error.name;
      cleanup();
      globalThis.__indexedDbRuntimePrototypePollutionResult = `open-error:${name}`;
    };
    open.onupgradeneeded = () => {
      open.result.createObjectStore("kv");
    };
    open.onsuccess = () => {
      const result = {
        ignoredFactory: factory !== poisonFactory,
        sameFactory: indexedDB === factory,
        brandedFactory: factory instanceof IDBFactory,
        brandedDatabase: open.result instanceof IDBDatabase,
        inheritedTaskQueueStillPoisoned: Object.prototype.taskQueue?.[0]?.poisoned === "task"
      };
      cleanup();
      globalThis.__indexedDbRuntimePrototypePollutionResult = JSON.stringify(result);
    };
  } catch (error) {
    cleanup();
    globalThis.__indexedDbRuntimePrototypePollutionResult = `throw:${error && error.message}`;
  }
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb runtime prototype pollution workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks(
            "String(globalThis.__indexedDbRuntimePrototypePollutionResult)",
        )
        .expect("indexeddb runtime prototype pollution result should be readable");

    assert_eq!(
        result,
        r#"{"ignoredFactory":true,"sameFactory":true,"brandedFactory":true,"brandedDatabase":true,"inheritedTaskQueueStillPoisoned":true}"#
    );
}

#[test]
fn indexed_db_dispatch_event_rejects_fake_receiver_without_host_panic() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-dispatch-fake-receiver.test/");

    let result = vm
        .eval(
            r#"
(() => {
  try {
    IDBRequest.prototype.dispatchEvent.call({}, new Event("success"));
    return "no-throw";
  } catch (error) {
    return `${error && error.name}:${error instanceof TypeError}`;
  }
})()
"#,
        )
        .expect("fake IDB dispatchEvent receiver probe should evaluate");

    assert_eq!(result, "TypeError:true");
}

#[test]
fn indexed_db_internal_dictionaries_ignore_object_prototype_pollution() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-internal-dict-pollution.test/");

    vm.eval(
        r#"
(() => {
  let inheritedSuccessCalled = false;
  const pollutedKeys = ["success", "posts", "by-tag", "indexes", "indexNames"];
  function cleanup() {
    for (const key of pollutedKeys) {
      delete Object.prototype[key];
    }
  }

  Object.prototype.success = [() => {
    inheritedSuccessCalled = true;
  }];
  Object.prototype.posts = { name: "poisoned-store", indexNames: [] };
  Object.prototype["by-tag"] = {
    name: "poisoned-index",
    keyPath: "wrong",
    unique: true,
    multiEntry: false
  };
  Object.prototype.indexes = { "by-tag": Object.prototype["by-tag"] };
  Object.prototype.indexNames = ["by-tag"];

  globalThis.__indexedDbInternalDictionaryPollutionResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onerror = () => {
    const name = open.error && open.error.name;
    cleanup();
    globalThis.__indexedDbInternalDictionaryPollutionResult = `open-error:${name}`;
  };
  open.onupgradeneeded = () => {
    const store = open.result.createObjectStore("posts");
    store.createIndex("by-tag", "tag");
  };
  open.onsuccess = () => {
    const db = open.result;
    const writeTx = db.transaction("posts", "readwrite");
    const writeStore = writeTx.objectStore("posts");
    const putReq = writeStore.put({ tag: "news", value: "one" }, "a");
    putReq.onerror = () => {
      const name = putReq.error && putReq.error.name;
      cleanup();
      globalThis.__indexedDbInternalDictionaryPollutionResult = `put-error:${name}`;
    };
    writeTx.onerror = () => {
      const name = writeTx.error && writeTx.error.name;
      cleanup();
      globalThis.__indexedDbInternalDictionaryPollutionResult = `write-error:${name}`;
    };
    writeTx.oncomplete = () => {
      const readTx = db.transaction("posts");
      const readStore = readTx.objectStore("posts");
      const index = readStore.index("by-tag");
      const cursorReq = index.openCursor(IDBKeyRange.only("news"));
      cursorReq.onerror = () => {
        const name = cursorReq.error && cursorReq.error.name;
        cleanup();
        globalThis.__indexedDbInternalDictionaryPollutionResult = `cursor-error:${name}`;
      };
      cursorReq.onsuccess = () => {
        const cursor = cursorReq.result;
        const result = cursor
          ? {
              inheritedSuccessCalled,
              key: cursor.key,
              primaryKey: cursor.primaryKey,
              value: cursor.value.value
            }
          : { inheritedSuccessCalled, missingCursor: true };
        cleanup();
        globalThis.__indexedDbInternalDictionaryPollutionResult = JSON.stringify(result);
      };
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb internal dictionary pollution workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks(
            "String(globalThis.__indexedDbInternalDictionaryPollutionResult)",
        )
        .expect("indexeddb internal dictionary pollution result should be readable");

    assert_eq!(
        result,
        r#"{"inheritedSuccessCalled":false,"key":"news","primaryKey":"a","value":"one"}"#
    );
}

#[test]
fn storage_runtime_containers_are_created_on_first_use() {
    let mut vm = new_storage_page_task_executor_test_vm("https://storage-lazy-runtime.test/");

    let result = vm
        .eval(
            r#"
(() => {
  const slots = [
    "__moliWindowLocalStorage",
    "__moliWindowSessionStorage"
  ];
  const before = slots.map((name) => Object.prototype.hasOwnProperty.call(window, name));
  const localDescriptor = Object.getOwnPropertyDescriptor(window, "localStorage");
  const sessionDescriptor = Object.getOwnPropertyDescriptor(window, "sessionStorage");
  const local = localStorage;
  const afterLocal = slots.map((name) => Object.prototype.hasOwnProperty.call(window, name));
  const session = sessionStorage;
  const afterSession = slots.map((name) => Object.prototype.hasOwnProperty.call(window, name));
  local.setItem("k", "v");
  session.setItem("s", "w");
  return JSON.stringify({
    before,
    afterLocal,
    afterSession,
    descriptors: [
      !!localDescriptor,
      typeof localDescriptor?.get,
      !!sessionDescriptor,
      typeof sessionDescriptor?.get
    ],
    constructorType: typeof Storage,
    instances: [local instanceof Storage, session instanceof Storage],
    methods: [typeof local.getItem, typeof session.getItem],
    values: [local.getItem("k"), session.getItem("s")]
  });
})()
"#,
        )
        .expect("storage runtime state probe should evaluate");

    assert_eq!(
        result,
        r#"{"before":[false,false],"afterLocal":[false,false],"afterSession":[false,false],"descriptors":[true,"function",true,"function"],"constructorType":"function","instances":[true,true],"methods":["function","function"],"values":["v","w"]}"#
    );
}

#[test]
fn indexed_db_can_roundtrip_a_record() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-roundtrip.test/");

    vm.eval(
            r#"
(() => {
  globalThis.__indexedDbResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onerror = () => {
    globalThis.__indexedDbResult = `open-error:${open.error && open.error.name}`;
  };
  open.onupgradeneeded = () => {
    open.result.createObjectStore("kv");
  };
  open.onsuccess = () => {
    const db = open.result;
    const writeTx = db.transaction("kv", "readwrite");
    const writeStore = writeTx.objectStore("kv");
    const putReq = writeStore.put({ value: 42 }, "answer");
    putReq.onerror = () => {
      globalThis.__indexedDbResult = `put-error:${putReq.error && putReq.error.name}`;
    };
    writeTx.onerror = () => {
      globalThis.__indexedDbResult = `write-error:${writeTx.error && writeTx.error.name}`;
    };
    writeTx.oncomplete = () => {
      const readTx = db.transaction("kv");
      const store = readTx.objectStore("kv");
      const getReq = store.get("answer");
      getReq.onerror = () => {
        globalThis.__indexedDbResult = `get-error:${getReq.error && getReq.error.name}`;
      };
      getReq.onsuccess = () => {
        const keyReq = store.getKey("answer");
        keyReq.onerror = () => {
          globalThis.__indexedDbResult = `getkey-error:${keyReq.error && keyReq.error.name}`;
        };
        keyReq.onsuccess = () => {
          const keysReq = store.getAllKeys();
          keysReq.onerror = () => {
            globalThis.__indexedDbResult = `getallkeys-error:${keysReq.error && keysReq.error.name}`;
          };
          keysReq.onsuccess = () => {
            globalThis.__indexedDbResult = `${getReq.result.value}|${keyReq.result}|${keysReq.result.join(",")}|${db.objectStoreNames.contains("kv")}`;
          };
        };
      };
    };
  };
  return "scheduled";
})()
"#,
        )
        .expect("indexeddb workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbResult)")
        .expect("indexeddb result should be readable");

    assert_eq!(result, "42|answer|answer|true");
}

#[tokio::test]
async fn indexed_db_can_roundtrip_crypto_key_internal_slots() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let mut vm =
        new_page_task_executor_test_vm_with_loader("https://indexeddb-cryptokey.test/", &loader);

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbCryptoKeyResult = "pending";
  const dbName = `cryptokey-${Math.random()}`;
  const rejectName = promise => promise.then(
    () => "resolved",
    error => error.name
  );
  const open = indexedDB.open(dbName, 1);
  open.onerror = () => {
    globalThis.__indexedDbCryptoKeyResult = `open-error:${open.error && open.error.name}`;
  };
  open.onupgradeneeded = () => {
    open.result.createObjectStore("kv");
  };
  open.onsuccess = () => {
    const db = open.result;
    Promise.resolve().then(async () => {
      const hmacKey = await crypto.subtle.importKey(
        "raw",
        new Uint8Array([0x30, 0x11, 0x22, 0x33]),
        { name: "HMAC", hash: "SHA-256" },
        false,
        ["sign", "verify"]
      );
      hmacKey.extraProperty = "hi";
      const x25519PrivatePkcs8 = new Uint8Array([
        48, 46, 2, 1, 0, 48, 5, 6, 3, 43, 101, 110, 4, 34, 4, 32,
        200, 131, 142, 118, 208, 87, 223, 183, 216, 201, 90, 105,
        225, 56, 22, 10, 221, 99, 115, 253, 113, 164, 210, 118,
        187, 86, 227, 168, 27, 100, 255, 97
      ]);
      const x25519PublicSpki = new Uint8Array([
        48, 42, 48, 5, 6, 3, 43, 101, 110, 3, 33, 0, 28, 242,
        177, 230, 2, 46, 197, 55, 55, 30, 215, 245, 62, 84, 250,
        17, 84, 216, 62, 152, 235, 100, 234, 81, 250, 229, 179,
        48, 124, 254, 151, 6
      ]);
      const expectedX25519Bits = new Uint8Array([
        39, 104, 64, 157, 250, 185, 158, 194, 59, 140, 137, 185,
        63, 245, 136, 2, 149, 247, 97, 118, 8, 143, 137, 228,
        61, 254, 190, 126, 161, 149, 0, 8
      ]);
      const sameBytes = (left, right) => {
        const a = new Uint8Array(left);
        return a.length === right.length && a.every((value, index) => value === right[index]);
      };
      const x25519Private = await crypto.subtle.importKey(
        "pkcs8",
        x25519PrivatePkcs8,
        "X25519",
        false,
        ["deriveBits"]
      );
      const x25519Public = await crypto.subtle.importKey(
        "spki",
        x25519PublicSpki,
        "X25519",
        true,
        []
      );
      x25519Private.extraProperty = "hi";
      const writeTx = db.transaction("kv", "readwrite");
      writeTx.onerror = () => {
        globalThis.__indexedDbCryptoKeyResult = `write-error:${writeTx.error && writeTx.error.name}`;
      };
      const writeStore = writeTx.objectStore("kv");
      writeStore.put(hmacKey, "hmac");
      writeStore.put(x25519Private, "x25519-private");
      writeTx.oncomplete = () => {
        const readStore = db.transaction("kv").objectStore("kv");
        const hmacReq = readStore.get("hmac");
        hmacReq.onerror = () => {
          globalThis.__indexedDbCryptoKeyResult = `get-error:${hmacReq.error && hmacReq.error.name}`;
        };
        hmacReq.onsuccess = () => {
          const x25519Req = readStore.get("x25519-private");
          x25519Req.onerror = () => {
            globalThis.__indexedDbCryptoKeyResult = `get-error:${x25519Req.error && x25519Req.error.name}`;
          };
          x25519Req.onsuccess = () => {
            Promise.resolve().then(async () => {
              const hmacClone = hmacReq.result;
              const x25519Clone = x25519Req.result;
              const data = new TextEncoder().encode("indexeddb key clone");
              const signature = await crypto.subtle.sign("HMAC", hmacKey, data);
              const verified = await crypto.subtle.verify("HMAC", hmacClone, signature, data);
              const hmacExportName = await rejectName(crypto.subtle.exportKey("raw", hmacClone));
              const derived = await crypto.subtle.deriveBits(
                { name: "X25519", public: x25519Public },
                x25519Clone,
                256
              );
              const x25519ExportName = await rejectName(
                crypto.subtle.exportKey("pkcs8", x25519Clone)
              );
              globalThis.__indexedDbCryptoKeyResult = [
                String(hmacClone instanceof CryptoKey),
                String(hmacClone !== hmacKey),
                String(hmacClone.extraProperty),
                [hmacClone.type, hmacClone.extractable, hmacClone.algorithm.name, hmacClone.algorithm.hash.name, hmacClone.algorithm.length].join(":"),
                hmacClone.usages.join(","),
                String(verified),
                hmacExportName,
                String(x25519Clone instanceof CryptoKey),
                String(x25519Clone !== x25519Private),
                String(x25519Clone.extraProperty),
                [x25519Clone.type, x25519Clone.extractable, x25519Clone.algorithm.name].join(":"),
                x25519Clone.usages.join(","),
                String(sameBytes(derived, expectedX25519Bits)),
                x25519ExportName
              ].join("|");
            }).catch(error => {
              globalThis.__indexedDbCryptoKeyResult = `verify-error:${error.name}`;
            });
          };
        };
      };
    }).catch(error => {
      globalThis.__indexedDbCryptoKeyResult = `import-error:${error.name}`;
    });
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb CryptoKey workflow should schedule");

    for _ in 0..64 {
        while vm
            .run_one_webcrypto_task_executor_turn(&loader)
            .await
            .expect("WebCrypto production task should apply")
        {}
        if vm
            .eval("String(globalThis.__indexedDbCryptoKeyResult !== 'pending')")
            .expect("indexeddb CryptoKey state should evaluate")
            == "true"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("indexeddb CryptoKey workflow should advance");
        if vm
            .eval("String(globalThis.__indexedDbCryptoKeyResult !== 'pending')")
            .expect("indexeddb CryptoKey state should evaluate after one task")
            == "true"
        {
            break;
        }
        // Re-enter the loop before waiting: the task-end checkpoint above may
        // already have made WebCrypto runnable while its coalesced owner wake
        // was consumed by the selected Page turn. The production dispatcher
        // always checks stable sources before blocking; this fixture must do
        // the same instead of treating another wake as required progress.
    }

    let result = vm
        .eval("String(globalThis.__indexedDbCryptoKeyResult)")
        .expect("indexeddb CryptoKey result should be readable");

    assert_eq!(
        result,
        "true|true|undefined|secret:false:HMAC:SHA-256:32|sign,verify|true|InvalidAccessError|true|true|undefined|private:false:X25519|deriveBits|true|InvalidAccessError"
    );
}

#[test]
fn indexed_db_roundtrips_blob_file_and_array_buffer_values() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-blob-value.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbBlobResult = "pending";
  const dbName = `blob-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onerror = () => {
    globalThis.__indexedDbBlobResult = `open-error:${open.error && open.error.name}`;
  };
  open.onupgradeneeded = () => {
    open.result.createObjectStore("values", { keyPath: "id" });
  };
  open.onsuccess = () => {
    const db = open.result;
    const blob = new Blob(["HELLO_IDB"], { type: "text/plain" });
    const file = new File(["FILE_IDB"], "note.txt", {
      type: "text/custom",
      lastModified: 123
    });
    const writeTx = db.transaction("values", "readwrite");
    writeTx.onerror = () => {
      globalThis.__indexedDbBlobResult = `write-error:${writeTx.error && writeTx.error.name}`;
    };
    writeTx.objectStore("values").put({
      id: 1,
      blob,
      file,
      buffer: new Uint8Array([1, 2, 3, 4, 5]).buffer
    });
    writeTx.oncomplete = () => {
      const get = db.transaction("values").objectStore("values").get(1);
      get.onerror = () => {
        globalThis.__indexedDbBlobResult = `get-error:${get.error && get.error.name}`;
      };
      get.onsuccess = () => {
        const row = get.result;
        Promise.all([row.blob.text(), row.file.text()]).then(([blobText, fileText]) => {
          const view = new Uint8Array(row.buffer);
          globalThis.__indexedDbBlobResult = [
            row.blob instanceof Blob,
            row.blob !== blob,
            row.blob.type,
            row.blob.size,
            blobText,
            row.file instanceof File,
            row.file instanceof Blob,
            row.file !== file,
            row.file.name,
            row.file.type,
            row.file.lastModified,
            fileText,
            view.byteLength,
            view[0]
          ].join("|");
        }, error => {
          globalThis.__indexedDbBlobResult = `blob-error:${error && error.name}`;
        });
      };
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb Blob/File workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbBlobResult)")
        .expect("indexeddb Blob/File result should be readable");

    assert_eq!(
        result,
        "true|true|text/plain|9|HELLO_IDB|true|true|true|note.txt|text/custom|123|FILE_IDB|5|1"
    );
}

#[test]
fn indexed_db_roundtrips_opfs_handles_with_durable_external_objects() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-opfs-handle.test/");

    vm.eval(
        r#"
globalThis.__indexedDbOpfsHandleResult = "pending";
(async () => {
  const root = await navigator.storage.getDirectory();
  const directory = await root.getDirectoryHandle("durable-dir", { create: true });
  const file = await directory.getFileHandle("durable.txt", { create: true });
  const writer = await file.createWritable();
  await writer.write("durable bytes");
  await writer.close();

  const open = indexedDB.open(`opfs-${Math.random()}`, 1);
  open.onerror = () => {
    globalThis.__indexedDbOpfsHandleResult =
      `open-error:${open.error && open.error.name}`;
  };
  open.onupgradeneeded = () => open.result.createObjectStore("values");
  open.onsuccess = () => {
    const db = open.result;
    const writeTx = db.transaction("values", "readwrite");
    const source = { root, directory, handles: [file, file], blob: new Blob(["blob bytes"]) };
    const put = writeTx.objectStore("values").put(source, "key");
    put.onerror = () => {
      globalThis.__indexedDbOpfsHandleResult =
        `put-error:${put.error && put.error.name}`;
    };
    writeTx.oncomplete = () => {
      const get = db.transaction("values").objectStore("values").get("key");
      get.onerror = () => {
        globalThis.__indexedDbOpfsHandleResult =
          `get-error:${get.error && get.error.name}`;
      };
      get.onsuccess = () => {
        Promise.resolve().then(async () => {
          const clone = get.result;
          const clonedFile = clone.handles[0];
          globalThis.__indexedDbOpfsHandleResult = JSON.stringify({
            rootBrand: clone.root instanceof FileSystemDirectoryHandle,
            directoryBrand: clone.directory instanceof FileSystemDirectoryHandle,
            fileBrand: clonedFile instanceof FileSystemFileHandle,
            distinctFromSource: clonedFile !== file,
            sharedReference: clone.handles[0] === clone.handles[1],
            sameEntry: await clonedFile.isSameEntry(file),
            resolved: await clone.root.resolve(clonedFile),
            text: await (await clonedFile.getFile()).text(),
            blobText: await clone.blob.text()
          });
        }).catch(error => {
          globalThis.__indexedDbOpfsHandleResult =
            `read-error:${error && error.name}:${error && error.message}`;
        });
      };
    };
  };
})().catch(error => {
  globalThis.__indexedDbOpfsHandleResult =
    `setup-error:${error && error.name}:${error && error.message}`;
});
"#,
    )
    .expect("IndexedDB OPFS handle workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbOpfsHandleResult)")
        .expect("IndexedDB OPFS handle result should be readable");
    assert_eq!(
        result,
        r#"{"rootBrand":true,"directoryBrand":true,"fileBrand":true,"distinctFromSource":true,"sharedReference":true,"sameEntry":true,"resolved":["durable-dir","durable.txt"],"text":"durable bytes","blobText":"blob bytes"}"#
    );
}

