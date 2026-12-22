#[test]
fn global_cache_storage_applies_query_options_and_preserves_deleted_live_handles() {
    let mut vm = new_storage_page_task_executor_test_vm("https://cache-query.test/app/");

    vm.eval(
        r#"
globalThis.__cacheQueryResult = "pending";
(async () => {
  await caches.delete("query-options");
  const cache = await caches.open("query-options");
  const base = "/resource";
  await cache.put(`${base}?page=1`, new Response("page-one"));
  await cache.put(`${base}?page=2`, new Response("page-two"));
  await cache.put(
    new Request(`${base}?mode=vary`, { headers: { "X-Mode": "alpha" } }),
    new Response("vary-alpha", { headers: { Vary: "X-Mode" } })
  );
  const ignoredSearch = await (await cache.match(`${base}?page=99`, {
    ignoreSearch: true
  })).text();
  const varyMiss = typeof await cache.match(
    new Request(`${base}?mode=vary`, { headers: { "X-Mode": "beta" } })
  );
  const varyIgnored = await (await cache.match(
    new Request(`${base}?mode=vary`, { headers: { "X-Mode": "beta" } }),
    { ignoreVary: true }
  )).text();
  const methodMiss = typeof await cache.match(
    new Request(`${base}?page=2`, { method: "POST" })
  );
  const methodIgnored = await (await cache.match(
    new Request(`${base}?page=2`, { method: "POST" }),
    { ignoreMethod: true }
  )).text();
  const deletedExact = await cache.delete(`${base}?page=1`);
  const keys = (await cache.keys()).map(request => new URL(request.url).search.slice(1));
  const allBodies = await Promise.all((await cache.matchAll()).map(response => response.text()));
  const storageMatch = await (await caches.match(`${base}?page=2`)).text();

  await caches.delete("live-handle");
  const live = await caches.open("live-handle");
  await live.put("/old", new Response("old-value"));
  const deletedName = await caches.delete("live-handle");
  const hasAfterDelete = await caches.has("live-handle");
  const oldValue = await (await live.match("/old")).text();
  await live.put("/detached", new Response("detached-value"));
  const detachedValue = await (await live.match("/detached")).text();
  const reopened = await caches.open("live-handle");

  return {
    ignoredSearch,
    varyMiss,
    varyIgnored,
    methodMiss,
    methodIgnored,
    deletedExact,
    keys,
    allBodies,
    storageMatch,
    deletedName,
    hasAfterDelete,
    oldValue,
    detachedValue,
    reopenedKeys: (await reopened.keys()).length
  };
})().then(
  value => { globalThis.__cacheQueryResult = JSON.stringify(value); },
  error => {
    globalThis.__cacheQueryResult =
      `error:${error && error.name}:${error && error.message}`;
  }
);
"scheduled"
        "#,
    )
    .expect("global CacheStorage query workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__cacheQueryResult)")
        .expect("global CacheStorage query result should be readable");

    assert_eq!(
        result,
        r#"{"ignoredSearch":"page-one","varyMiss":"undefined","varyIgnored":"vary-alpha","methodMiss":"undefined","methodIgnored":"page-two","deletedExact":true,"keys":["page=2","mode=vary"],"allBodies":["page-two","vary-alpha"],"storageMatch":"page-two","deletedName":true,"hasAfterDelete":false,"oldValue":"old-value","detachedValue":"detached-value","reopenedKeys":0}"#
    );
}

#[test]
fn navigator_storage_estimate_usage_tracks_current_origin_storage() {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock should be after epoch")
        .as_nanos();
    let page_url = format!("https://storage-estimate-{nonce}.test/");
    let mut vm = new_storage_page_task_executor_test_vm(&page_url);

    vm.eval(
        r#"
(() => {
  globalThis.__storageEstimateUsageResult = "pending";

  const openDb = () => new Promise((resolve, reject) => {
    const open = indexedDB.open("usage-db", 1);
    open.onerror = () => reject(open.error || new Error("open failed"));
    open.onupgradeneeded = () => {
      open.result.createObjectStore("kv");
    };
    open.onsuccess = () => resolve(open.result);
  });

  const waitForTransaction = (tx) => new Promise((resolve, reject) => {
    tx.oncomplete = resolve;
    tx.onabort = () => reject(tx.error || new Error("transaction aborted"));
    tx.onerror = () => reject(tx.error || new Error("transaction failed"));
  });

  navigator.storage.estimate()
    .then(async (before) => {
      localStorage.clear();
      sessionStorage.clear();
      localStorage.setItem("local", "abcd");
      sessionStorage.setItem("session", "xyz");
      const afterWebStorage = await navigator.storage.estimate();

      const db = await openDb();
      const afterEmptyIndexedDb = await navigator.storage.estimate();
      const tx = db.transaction("kv", "readwrite");
      tx.objectStore("kv").put("hello indexeddb", "record");
      await waitForTransaction(tx);
      const afterIndexedDb = await navigator.storage.estimate();
      db.close();

      const cache = await caches.open("estimate-cache");
      await cache.put("/resource", new Response("cache estimate bytes"));
      const afterCache = await navigator.storage.estimate();

      const root = await navigator.storage.getDirectory();
      const file = await root.getFileHandle("estimate.bin", { create: true });
      const writable = await file.createWritable();
      await writable.write("opfs estimate bytes");
      await writable.close();
      const afterOpfs = await navigator.storage.estimate();

      globalThis.__storageEstimateUsageResult = [
        before.usage,
        before.usageDetails && Object.keys(before.usageDetails).join(","),
        afterWebStorage.usage,
        afterWebStorage.usageDetails && Object.keys(afterWebStorage.usageDetails).join(","),
        afterEmptyIndexedDb.usage > afterWebStorage.usage,
        typeof afterEmptyIndexedDb.usageDetails.indexedDB,
        afterIndexedDb.usage > afterEmptyIndexedDb.usage,
        afterIndexedDb.usageDetails.indexedDB > (afterEmptyIndexedDb.usageDetails.indexedDB || 0),
        afterCache.usage > afterIndexedDb.usage,
        afterCache.usageDetails.caches > 0,
        afterOpfs.usage > afterCache.usage,
        afterOpfs.usageDetails.fileSystem > 0,
        Object.keys(afterOpfs.usageDetails).join(","),
        afterOpfs.quota
      ].join("|");
    })
    .catch((error) => {
      globalThis.__storageEstimateUsageResult = `error:${error && error.name}`;
    });

  return "scheduled";
})()
"#,
    )
    .expect("storage estimate usage workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__storageEstimateUsageResult)")
        .expect("storage estimate usage result should be readable");

    assert_eq!(
        result,
        "0||7||true|number|true|true|true|true|true|true|indexedDB,caches,fileSystem|10737418240"
    );

    let other_page_url = format!("https://storage-estimate-other-{nonce}.test/");
    let mut other_vm = new_storage_page_task_executor_test_vm(&other_page_url);
    other_vm
        .eval(
            r#"
globalThis.__storageEstimateOtherOriginResult = "pending";
navigator.storage.estimate().then((estimate) => {
  globalThis.__storageEstimateOtherOriginResult = String(estimate.usage);
});
"#,
        )
        .expect("other origin storage estimate should schedule");
    let other_result = other_vm
        .eval_after_selected_page_tasks("String(globalThis.__storageEstimateOtherOriginResult)")
        .expect("other origin storage estimate should be readable");
    assert_eq!(other_result, "0");
}

#[test]
fn default_bucket_quota_is_shared_by_cache_indexed_db_and_opfs() {
    let page_url = "https://default-aggregate-quota.test/";
    let mut vm = new_storage_page_task_executor_test_vm(page_url);
    let storage_key = moli_storage_key::MoliStorageKey::first_party_from_url(
        &Url::parse(page_url).unwrap(),
        None,
    )
    .serialized_storage_key();
    let reserved_for_other_backends = 1024 * 1024;
    let cache_usage =
        moli_storage_service::DEFAULT_ORIGIN_STORAGE_QUOTA_BYTES - reserved_for_other_backends;
    {
        let mut store = vm.storage_bucket_store.lock();
        let identity = store
            .open_bucket(
                &storage_key,
                moli_storage_service::IMPLICIT_DEFAULT_BUCKET_INTERNAL_NAME,
            )
            .expect("implicit default CacheStorage metadata should open");
        assert_eq!(
            store
                .put_cache_entry_for_identity(
                    &identity,
                    "fixture",
                    "/reserved",
                    moli_storage_service::StorageBucketCachedResponse {
                        response_type: "default".to_owned(),
                        url: format!("{page_url}reserved"),
                        redirected: false,
                        status: 200,
                        status_text: "OK".to_owned(),
                        headers: Vec::new(),
                        body: b"small materialized fixture".to_vec(),
                    },
                    cache_usage,
                    0,
                )
                .expect("default cache usage fixture should store"),
            moli_storage_service::StorageBucketCachePutOutcome::Stored
        );
    }

    vm.eval(
        r#"
globalThis.__defaultAggregateQuotaResult = "pending";
(async () => {
  const outcome = async promise => {
    try {
      await promise;
      return "resolved";
    } catch (error) {
      return error && error.name;
    }
  };
  const request = request => new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
  const root = await navigator.storage.getDirectory();
  const file = await root.getFileHandle("too-large.bin", { create: true });
  const writable = await file.createWritable();

  const open = indexedDB.open("aggregate-quota", 1);
  open.onupgradeneeded = () => open.result.createObjectStore("values");
  const db = await request(open);
  const cache = await caches.open("web");
  const before = await navigator.storage.estimate();

  const opfs = await outcome(writable.write(new Uint8Array(2 * 1024 * 1024)));
  const transaction = db.transaction("values", "readwrite");
  const indexedDbResult = await outcome(request(
    transaction.objectStore("values").put(new Uint8Array(2 * 1024 * 1024), "large")
  ));
  db.close();

  const cachesResult = await outcome(
    cache.put("/too-large", new Response(new Uint8Array(2 * 1024 * 1024)))
  );
  const after = await navigator.storage.estimate();
  return {
    quota: before.quota,
    cacheUsageReserved: before.usageDetails.caches > 1_000_000_000,
    opfs,
    indexedDB: indexedDbResult,
    caches: cachesResult,
    rejectedWritesDidNotGrowUsage: after.usage === before.usage,
    opfsUsageDidNotGrow:
      after.usageDetails.fileSystem === before.usageDetails.fileSystem
  };
})().then(
  value => { globalThis.__defaultAggregateQuotaResult = JSON.stringify(value); },
  error => {
    globalThis.__defaultAggregateQuotaResult =
      `error:${error && error.name}:${error && error.message}`;
  }
);
"scheduled"
        "#,
    )
    .expect("default aggregate quota probe should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__defaultAggregateQuotaResult)")
        .expect("default aggregate quota probe should settle");
    assert_eq!(
        result,
        r#"{"quota":10737418240,"cacheUsageReserved":true,"opfs":"QuotaExceededError","indexedDB":"QuotaExceededError","caches":"QuotaExceededError","rejectedWritesDidNotGrowUsage":true,"opfsUsageDidNotGrow":true}"#
    );
}

#[test]
fn indexed_db_transaction_mode_webidl_enum_surface() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-transaction-mode.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbTransactionModeResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onerror = () => {
    globalThis.__indexedDbTransactionModeResult = `open-error:${open.error && open.error.name}`;
  };
  open.onupgradeneeded = () => {
    open.result.createObjectStore("kv");
  };
  open.onsuccess = () => {
    const db = open.result;
    const values = [
      `default:${db.transaction("kv").mode}`,
      `readonly:${db.transaction("kv", "readonly").mode}`,
      `readwrite:${db.transaction("kv", "readwrite").mode}`,
    ];
    for (const mode of ["versionchange", "bogus"]) {
      try {
        db.transaction("kv", mode);
        values.push(`${mode}:accepted`);
      } catch (error) {
        values.push(`${mode}:${error.name}`);
      }
    }
    globalThis.__indexedDbTransactionModeResult = values.join("|");
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb transaction mode workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbTransactionModeResult)")
        .expect("indexeddb transaction mode result should be readable");

    assert_eq!(
        result,
        "default:readonly|readonly:readonly|readwrite:readwrite|versionchange:TypeError|bogus:TypeError"
    );
}

#[test]
fn indexed_db_onsuccess_throw_does_not_stop_success_listeners() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-success-handler-throw.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbDispatchOrder = [];
  globalThis.__indexedDbDispatchResult = "pending";
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => {
    open.result.createObjectStore("kv");
  };
  open.onsuccess = () => {
    globalThis.__indexedDbDispatchOrder.push("onsuccess-before-throw");
    throw new Error("open onsuccess boom");
  };
  open.addEventListener("success", () => {
    globalThis.__indexedDbDispatchOrder.push("success-listener-after-on");
    globalThis.__indexedDbDispatchResult = String(
      open.result.objectStoreNames.contains("kv")
    );
  });
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb success handler throw workflow should schedule");

    let order = vm
        .eval_after_selected_page_tasks("JSON.stringify(globalThis.__indexedDbDispatchOrder)")
        .expect("indexeddb dispatch order should be readable");
    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbDispatchResult)")
        .expect("indexeddb dispatch result should be readable");

    assert_eq!(
        order,
        r#"["onsuccess-before-throw","success-listener-after-on"]"#
    );
    assert_eq!(result, "true");
}

#[test]
fn indexed_db_listener_added_during_handler_does_not_receive_current_event() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-event-snapshot.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbEventSnapshot = [];
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => {
    globalThis.__indexedDbEventSnapshot.push("handler");
    open.addEventListener("upgradeneeded", () => {
      globalThis.__indexedDbEventSnapshot.push("late-upgrade-listener");
    });
    open.addEventListener("success", () => {
      globalThis.__indexedDbEventSnapshot.push("success-listener");
    });
    open.result.createObjectStore("kv");
  };
  open.onsuccess = () => {
    globalThis.__indexedDbEventSnapshot.push("success-handler");
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb event snapshot workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("JSON.stringify(globalThis.__indexedDbEventSnapshot)")
        .expect("indexeddb event snapshot result should be readable");

    assert_eq!(
        result,
        r#"["handler","success-handler","success-listener"]"#
    );
}

#[test]
fn indexed_db_throwing_success_listener_does_not_stop_later_success_listeners() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-success-listener-throw.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbListenerOrder = [];
  globalThis.__indexedDbListenerResult = "pending";
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => {
    open.result.createObjectStore("kv");
  };
  open.addEventListener("success", () => {
    globalThis.__indexedDbListenerOrder.push("listener-before-throw");
    throw new Error("open success listener boom");
  });
  open.addEventListener("success", () => {
    globalThis.__indexedDbListenerOrder.push("listener-after-throw");
    globalThis.__indexedDbListenerResult = String(
      open.result.objectStoreNames.contains("kv")
    );
  });
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb success listener throw workflow should schedule");

    let order = vm
        .eval_after_selected_page_tasks("JSON.stringify(globalThis.__indexedDbListenerOrder)")
        .expect("indexeddb listener order should be readable");
    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbListenerResult)")
        .expect("indexeddb listener result should be readable");

    assert_eq!(order, r#"["listener-before-throw","listener-after-throw"]"#);
    assert_eq!(result, "true");
}

#[test]
fn indexed_db_inline_auto_increment_injects_generated_key() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-inline-autoincrement.test/");

    vm.eval(
            r#"
(() => {
  globalThis.__indexedDbInlineAutoIncrementResult = "pending";
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => {
    open.result.createObjectStore("posts", { keyPath: "id", autoIncrement: true });
  };
  open.onsuccess = () => {
    const db = open.result;
    const tx = db.transaction("posts", "readwrite");
    const store = tx.objectStore("posts");
    const addReq = store.add({ title: "hello" });
    addReq.onerror = () => {
      globalThis.__indexedDbInlineAutoIncrementResult = `add-error:${addReq.error && addReq.error.name}`;
    };
    tx.oncomplete = () => {
      const readReq = db.transaction("posts").objectStore("posts").get(addReq.result);
      readReq.onerror = () => {
        globalThis.__indexedDbInlineAutoIncrementResult = `get-error:${readReq.error && readReq.error.name}`;
      };
      readReq.onsuccess = () => {
        globalThis.__indexedDbInlineAutoIncrementResult = [
          addReq.result,
          readReq.result.id,
          readReq.result.title
        ].join("|");
      };
    };
  };
  return "scheduled";
})()
"#,
        )
        .expect("indexeddb inline autoincrement workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbInlineAutoIncrementResult)")
        .expect("indexeddb inline autoincrement result should be readable");

    assert_eq!(result, "1|1|hello");
}

#[test]
fn indexed_db_nested_inline_auto_increment_injects_generated_key_path_suffix() {
    let mut vm = new_storage_page_task_executor_test_vm(
        "https://indexeddb-nested-inline-autoincrement.test/",
    );

    vm.eval(
            r#"
(() => {
  globalThis.__indexedDbNestedInlineAutoIncrementResult = "pending";
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => {
    open.result.createObjectStore("posts", { keyPath: "meta.id", autoIncrement: true });
  };
  open.onsuccess = () => {
    const db = open.result;
    const tx = db.transaction("posts", "readwrite");
    const store = tx.objectStore("posts");
    const addReq = store.add({ title: "hello" });
    addReq.onerror = () => {
      globalThis.__indexedDbNestedInlineAutoIncrementResult = `add-error:${addReq.error && addReq.error.name}`;
    };
    tx.oncomplete = () => {
      const readReq = db.transaction("posts").objectStore("posts").get(addReq.result);
      readReq.onerror = () => {
        globalThis.__indexedDbNestedInlineAutoIncrementResult = `get-error:${readReq.error && readReq.error.name}`;
      };
      readReq.onsuccess = () => {
        globalThis.__indexedDbNestedInlineAutoIncrementResult = [
          addReq.result,
          readReq.result.meta && readReq.result.meta.id,
          Object.prototype.hasOwnProperty.call(readReq.result, "meta"),
          Object.prototype.hasOwnProperty.call(readReq.result.meta || {}, "id"),
          readReq.result.title
        ].join("|");
      };
    };
  };
  return "scheduled";
})()
"#,
        )
        .expect("indexeddb nested inline autoincrement workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks(
            "String(globalThis.__indexedDbNestedInlineAutoIncrementResult)",
        )
        .expect("indexeddb nested inline autoincrement result should be readable");

    assert_eq!(result, "1|1|true|true|hello");
}

#[test]
fn indexed_db_put_function_throws_data_clone_error() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-dataclone.test/");

    let result = vm
        .eval(
            r#"
(() => {
  globalThis.__indexedDbCloneError = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => open.result.createObjectStore("kv");
  open.onsuccess = () => {
    try {
      open.result.transaction("kv", "readwrite").objectStore("kv").put(() => {}, "bad");
      globalThis.__indexedDbCloneError = "no-error";
    } catch (error) {
      globalThis.__indexedDbCloneError = error.name;
    }
  };
  return "scheduled";
})()
"#,
        )
        .expect("indexeddb dataclone workflow should schedule");

    assert_eq!(result, "scheduled");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbCloneError)")
        .expect("indexeddb dataclone result should be readable");

    assert_eq!(result, "DataCloneError");
}

#[test]
fn indexed_db_put_rejects_performance_entries_without_rejecting_plain_objects() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-performance-clone.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbPerformanceClone = "pending";
  const open = indexedDB.open(`app-${Math.random()}`, 1);
  open.onupgradeneeded = () => {
    const store = open.result.createObjectStore("entries");
    let key = 0;
    const probe = value => {
      try {
        store.put(value, ++key);
        return "ok";
      } catch (error) {
        return error && error.name;
      }
    };
    const navigation = performance.getEntriesByType("navigation")[0];
    const mark = performance.mark("stored-mark");
    const measure = performance.measure("stored-measure");
    const constructed = new PerformanceMark("stored-constructor");
    const inherited = Object.create(mark);
    inherited.value = 7;
    const fake = Object.create(PerformanceEntry.prototype);
    fake.value = 8;

    globalThis.__indexedDbPerformanceClone = JSON.stringify({
      navigation: probe(navigation),
      mark: probe(mark),
      measure: probe(measure),
      constructed: probe(constructed),
      nested: probe({ entry: mark }),
      plain: probe(mark.toJSON()),
      inherited: probe(inherited),
      fake: probe(fake),
      forged: probe({ __moliWebApiType: true })
    });
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb PerformanceEntry clone workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbPerformanceClone)")
        .expect("indexeddb PerformanceEntry clone result should be readable");

    assert_eq!(
        result,
        r#"{"navigation":"DataCloneError","mark":"DataCloneError","measure":"DataCloneError","constructed":"DataCloneError","nested":"DataCloneError","plain":"ok","inherited":"ok","fake":"ok","forged":"ok"}"#
    );
}

#[test]
fn indexed_db_rejects_shared_buffers_at_any_depth() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-shared-buffer.test/");
    vm.enable_shared_buffers_for_test().expect("SAB consumer fixture should initialize");
    vm.eval(
        r#"
      globalThis.sharedStored = 'pending';
      const open = indexedDB.open('shared-buffers', 1);
      open.onupgradeneeded = () => {
        const store = open.result.createObjectStore('values');
        const shared = new SharedArrayBuffer(8);
        sharedStored = [shared, {nested: shared}].map((value, key) => {
          try { store.put(value, key); return 'accepted'; }
          catch (error) { return error.name; }
        }).join('|');
      };
    "#,
    )
    .expect("schedule SharedArrayBuffer storage checks");
    assert_eq!(
        vm.eval_after_selected_page_tasks("sharedStored").unwrap(),
        "DataCloneError|DataCloneError"
    );
}

#[test]
fn indexed_db_put_webassembly_module_throws_data_clone_error_for_storage() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-wasm-dataclone.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbWasmCloneError = "pending";
  const dbName = `app-${Math.random()}`;
  const createModule = () => new WebAssembly.Module(
    new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0])
  );
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => {
    const store = open.result.createObjectStore("store", { keyPath: "key" });

    let before = false;
    let after = false;
    const probe = (value) => {
      try {
        store.put(value);
        return "ok";
      } catch (error) {
        return error && error.name;
      }
    };

    globalThis.__indexedDbWasmCloneError = [
      probe({ key: 1, property: createModule() }),
      probe({
        key: 2,
        property: [
          { get x() { before = true; return 1; } },
          createModule(),
          { get x() { after = true; return 2; } }
        ]
      }),
      before,
      after
    ].join("|");
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb wasm dataclone workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbWasmCloneError)")
        .expect("indexeddb wasm dataclone result should be readable");

    assert_eq!(result, "DataCloneError|DataCloneError|true|false");
}

#[test]
fn indexed_db_inline_key_store_rejects_explicit_key_argument() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-inline-key-arg-error.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbInlineKeyArgError = "pending";
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => open.result.createObjectStore("posts", { keyPath: "id" });
  open.onsuccess = () => {
    try {
      open.result.transaction("posts", "readwrite").objectStore("posts").put({ id: "a" }, "a");
      globalThis.__indexedDbInlineKeyArgError = "no-error";
    } catch (error) {
      globalThis.__indexedDbInlineKeyArgError = error.name;
    }
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb inline key argument workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbInlineKeyArgError)")
        .expect("indexeddb inline key argument result should be readable");

    assert_eq!(result, "DataError");
}

#[test]
fn indexed_db_inline_key_path_missing_key_throws_data_error() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-inline-missing-key-error.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbInlineMissingKeyError = "pending";
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => open.result.createObjectStore("inline", { keyPath: "id" });
  open.onsuccess = () => {
    try {
      open.result.transaction("inline", "readwrite").objectStore("inline").add({ value: 1 });
    } catch (error) {
      globalThis.__indexedDbInlineMissingKeyError = error.name;
    }
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb inline missing key workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbInlineMissingKeyError)")
        .expect("indexeddb inline missing key result should be readable");

    assert_eq!(result, "DataError");
}

#[test]
fn indexed_db_out_of_line_store_missing_key_throws_data_error() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-outline-missing-key-error.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbOutOfLineMissingKeyError = "pending";
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => open.result.createObjectStore("outline");
  open.onsuccess = () => {
    try {
      open.result.transaction("outline", "readwrite").objectStore("outline").add({ value: 1 });
    } catch (error) {
      globalThis.__indexedDbOutOfLineMissingKeyError = error.name;
    }
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb out-of-line missing key workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbOutOfLineMissingKeyError)")
        .expect("indexeddb out-of-line missing key result should be readable");

    assert_eq!(result, "DataError");
}

#[test]
fn indexed_db_rejects_out_of_range_integer_keys() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-out-of-range-key.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbOutOfRangeKeyError = "pending";
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => open.result.createObjectStore("outline");
  open.onsuccess = () => {
    try {
      open.result
        .transaction("outline", "readwrite")
        .objectStore("outline")
        .put({ value: 1 }, Number.MAX_SAFE_INTEGER + 1);
      globalThis.__indexedDbOutOfRangeKeyError = "no-error";
    } catch (error) {
      globalThis.__indexedDbOutOfRangeKeyError = error.name;
    }
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb out-of-range key workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbOutOfRangeKeyError)")
        .expect("indexeddb out-of-range key result should be readable");

    assert_eq!(result, "TypeError");
}

#[test]
fn indexed_db_explicit_integer_key_advances_auto_increment_generator() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-autoincrement-generator.test/");

    vm.eval(
            r#"
(() => {
  globalThis.__indexedDbAutoIncrementGeneratorResult = "pending";
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => open.result.createObjectStore("kv", { autoIncrement: true });
  open.onsuccess = () => {
    const db = open.result;
    const tx = db.transaction("kv", "readwrite");
    const store = tx.objectStore("kv");
    const putReq = store.put("five", 5);
    putReq.onerror = () => {
      globalThis.__indexedDbAutoIncrementGeneratorResult = `put-error:${putReq.error && putReq.error.name}`;
    };
    putReq.onsuccess = () => {
      const addReq = store.add("six");
      addReq.onerror = () => {
        globalThis.__indexedDbAutoIncrementGeneratorResult = `add-error:${addReq.error && addReq.error.name}`;
      };
      addReq.onsuccess = () => {
        tx.oncomplete = () => {
          globalThis.__indexedDbAutoIncrementGeneratorResult = `${putReq.result}|${addReq.result}`;
        };
      };
    };
  };
  return "scheduled";
})()
"#,
        )
        .expect("indexeddb auto increment generator workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks(
            "String(globalThis.__indexedDbAutoIncrementGeneratorResult)",
        )
        .expect("indexeddb auto increment generator result should be readable");

    assert_eq!(result, "5|6");
}

#[test]
fn indexed_db_object_store_index_metadata_is_available() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-index-metadata.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbIndexResult = "pending";
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onerror = () => {
    globalThis.__indexedDbIndexResult = `open-error:${open.error && open.error.name}`;
  };
  open.onupgradeneeded = () => {
    const store = open.result.createObjectStore("kv", { keyPath: "id" });
    const created = store.createIndex("by-id", "id", { unique: true });
    const viaLookup = store.index("by-id");
    store.deleteIndex("by-id");
    store.createIndex("by-id", "id", { unique: true });
    globalThis.__indexedDbIndexResult = [
      Object.keys(store).sort().join(","),
      Object.hasOwn(store, "db"),
      Object.hasOwn(store, "transaction"),
      store.autoIncrement,
      Object.keys(created).sort().join(","),
      Object.hasOwn(created, "objectStore"),
      store.indexNames.contains("by-id"),
      created.name,
      created.keyPath,
      created.unique,
      created.multiEntry,
      viaLookup.name,
      viaLookup.objectStore.name
    ].join("|");
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb index workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbIndexResult)")
        .expect("indexeddb index metadata result should be readable");

    assert_eq!(
        result,
        "autoIncrement,db,indexNames,keyPath,name,transaction|true|true|false|keyPath,multiEntry,name,objectStore,unique|true|true|by-id|id|true|false|by-id|kv"
    );
}

#[test]
fn indexed_db_unique_index_rejects_duplicate_values() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-unique-index.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbUniqueConstraintResult = "pending";
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => {
    const store = open.result.createObjectStore("posts", { keyPath: "id" });
    store.createIndex("by-slug", "slug", { unique: true });
  };
  open.onsuccess = () => {
    const db = open.result;
    const tx = db.transaction("posts", "readwrite");
    const store = tx.objectStore("posts");
    store.put({ id: "a", slug: "dup" });
    const second = store.put({ id: "b", slug: "dup" });
    second.onerror = () => {
      globalThis.__indexedDbUniqueConstraintResult = second.error && second.error.name;
    };
    tx.oncomplete = () => {
      if (globalThis.__indexedDbUniqueConstraintResult === "pending") {
        globalThis.__indexedDbUniqueConstraintResult = "complete-without-error";
      }
    };
    tx.onerror = () => {
      if (globalThis.__indexedDbUniqueConstraintResult === "pending") {
        globalThis.__indexedDbUniqueConstraintResult = `tx-error:${tx.error && tx.error.name}`;
      }
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("unique index workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbUniqueConstraintResult)")
        .expect("unique index result should be readable");

    assert_eq!(result, "ConstraintError");
}

#[test]
fn indexed_db_index_queries_and_key_ranges_work() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-index-query.test/");

    vm.eval(
            r#"
(() => {
  globalThis.__indexedDbIndexQueryResult = "pending";
    const open = indexedDB.open("app", 1);
    open.onerror = () => {
      globalThis.__indexedDbIndexQueryResult = `open-error:${open.error && open.error.name}`;
    };
  open.onupgradeneeded = () => {
    const store = open.result.createObjectStore("posts", { keyPath: "id" });
    store.createIndex("by-tag", "tag");
  };
  open.onsuccess = () => {
    const db = open.result;
    const tx = db.transaction("posts", "readwrite");
    const store = tx.objectStore("posts");
    store.put({ id: "a", tag: "news", score: 1 });
    store.put({ id: "b", tag: "tech", score: 2 });
    store.put({ id: "c", tag: "news", score: 3 });
    tx.oncomplete = () => {
      try {
        const readTx = db.transaction("posts");
        readTx.onerror = () => {
          globalThis.__indexedDbIndexQueryResult = `readtx-error:${readTx.error && readTx.error.name}`;
        };
        const index = readTx.objectStore("posts").index("by-tag");
        const range = IDBKeyRange.only("news");
        const allReq = index.getAll(range);
        allReq.onerror = () => {
          globalThis.__indexedDbIndexQueryResult = `getall-error:${allReq.error && allReq.error.name}`;
        };
        allReq.onsuccess = () => {
          const getReq = index.get("news");
          getReq.onerror = () => {
            globalThis.__indexedDbIndexQueryResult = `get-error:${getReq.error && getReq.error.name}`;
          };
          getReq.onsuccess = () => {
            const keyReq = index.getKey(range);
            keyReq.onerror = () => {
              globalThis.__indexedDbIndexQueryResult = `getkey-error:${keyReq.error && keyReq.error.name}`;
            };
            keyReq.onsuccess = () => {
              const keysReq = index.getAllKeys(range);
              keysReq.onerror = () => {
                globalThis.__indexedDbIndexQueryResult = `getallkeys-error:${keysReq.error && keysReq.error.name}`;
              };
              keysReq.onsuccess = () => {
                const countReq = index.count(range);
                countReq.onerror = () => {
                  globalThis.__indexedDbIndexQueryResult = `count-error:${countReq.error && countReq.error.name}`;
                };
                countReq.onsuccess = () => {
                  globalThis.__indexedDbIndexQueryResult = [
                    Object.keys(range).sort().join(","),
                    range.includes("news"),
                    range.lower,
                    range.upper,
                    range.lowerOpen,
                    range.upperOpen,
                    getReq.result.id,
                    keyReq.result,
                    allReq.result.map((item) => item.id).join(","),
                    keysReq.result.join(","),
                    countReq.result
                  ].join("|");
                };
              };
            };
          };
        };
      } catch (error) {
        globalThis.__indexedDbIndexQueryResult = `sync-error:${error && error.name}`;
      }
    };
  };
  return "scheduled";
})()
"#,
        )
        .expect("indexeddb index query workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbIndexQueryResult)")
        .expect("indexeddb index query result should be readable");

    assert_eq!(
        result,
        "lower,lowerOpen,upper,upperOpen|true|news|news|false|false|a|a|a,c|a,c|2"
    );
}

#[test]
fn indexed_db_object_store_key_ranges_work() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-store-range.test/");

    vm.eval(
            r#"
(() => {
  globalThis.__indexedDbStoreRangeResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onerror = () => {
    globalThis.__indexedDbStoreRangeResult = `open-error:${open.error && open.error.name}`;
  };
  open.onupgradeneeded = () => {
    open.result.createObjectStore("kv");
  };
  open.onsuccess = () => {
    const db = open.result;
    const writeTx = db.transaction("kv", "readwrite");
    const store = writeTx.objectStore("kv");
    store.put("one", "a");
    store.put("two", "b");
    store.put("three", "c");
    writeTx.oncomplete = () => {
      const range = IDBKeyRange.bound("a", "b");
      const readTx = db.transaction("kv");
      const readStore = readTx.objectStore("kv");
      const getReq = readStore.get(range);
      getReq.onerror = () => {
        globalThis.__indexedDbStoreRangeResult = `get-error:${getReq.error && getReq.error.name}`;
      };
      getReq.onsuccess = () => {
        const keyReq = readStore.getKey(range);
        keyReq.onerror = () => {
          globalThis.__indexedDbStoreRangeResult = `getkey-error:${keyReq.error && keyReq.error.name}`;
        };
        keyReq.onsuccess = () => {
          const allReq = readStore.getAll(IDBKeyRange.lowerBound("b"), 2);
          allReq.onerror = () => {
            globalThis.__indexedDbStoreRangeResult = `getall-error:${allReq.error && allReq.error.name}`;
          };
          allReq.onsuccess = () => {
            const keysReq = readStore.getAllKeys(range, 2);
            keysReq.onerror = () => {
              globalThis.__indexedDbStoreRangeResult = `getallkeys-error:${keysReq.error && keysReq.error.name}`;
            };
            keysReq.onsuccess = () => {
              const countReq = readStore.count(IDBKeyRange.upperBound("b"));
              countReq.onerror = () => {
                globalThis.__indexedDbStoreRangeResult = `count-error:${countReq.error && countReq.error.name}`;
              };
              countReq.onsuccess = () => {
                globalThis.__indexedDbStoreRangeResult = [
                  getReq.result,
                  keyReq.result,
                  allReq.result.join(","),
                  keysReq.result.join(","),
                  countReq.result
                ].join("|");
              };
            };
          };
        };
      };
    };
  };
  return "scheduled";
})()
"#,
        )
        .expect("indexeddb object store range workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbStoreRangeResult)")
        .expect("indexeddb object store range result should be readable");

    assert_eq!(result, "one|a|two,three|a,b|2");
}

#[test]
fn indexed_db_object_store_range_count_zero_and_open_bounds_work() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-store-range-open.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbStoreRangeOpenResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => open.result.createObjectStore("kv");
  open.onsuccess = () => {
    const db = open.result;
    const writeTx = db.transaction("kv", "readwrite");
    const store = writeTx.objectStore("kv");
    store.put("one", "a");
    store.put("two", "b");
    store.put("three", "c");
    writeTx.oncomplete = () => {
      const tx = db.transaction("kv");
      const store = tx.objectStore("kv");
      const range = IDBKeyRange.bound("a", "c", true, true);
      const getAll = store.getAll(range, 0);
      getAll.onsuccess = () => {
        const keys = store.getAllKeys(range);
        keys.onsuccess = () => {
          const count = store.count(range);
          count.onsuccess = () => {
            globalThis.__indexedDbStoreRangeOpenResult = [
              range.includes("a"),
              range.includes("b"),
              range.includes("c"),
              getAll.result.length,
              keys.result.join(","),
              count.result
            ].join("|");
          };
        };
      };
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb object store open range workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbStoreRangeOpenResult)")
        .expect("indexeddb object store open range result should be readable");

    assert_eq!(result, "false|true|false|0|b|1");
}

#[test]
fn indexed_db_get_all_boxed_primitives_are_options_and_dates_are_keys() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-getall-wrapper-query.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbGetAllWrapperQueryResult = "pending";
  const open = indexedDB.open(`app-${Math.random()}`, 1);
  open.onupgradeneeded = () => open.result.createObjectStore("kv");
  open.onsuccess = () => {
    const db = open.result;
    const writeTx = db.transaction("kv", "readwrite");
    const store = writeTx.objectStore("kv");
    store.put("five", 5);
    store.put("string", "x");
    store.put("date", new Date(1000));
    writeTx.oncomplete = () => {
      const readStore = db.transaction("kv").objectStore("kv");
      const numberOptions = Object.assign(new Number(5), {query: "x"});
      const numberReq = readStore.getAll(numberOptions);
      numberReq.onsuccess = () => {
        const stringOptions = Object.assign(new String("x"), {query: 5});
        const stringReq = readStore.getAllKeys(stringOptions);
        stringReq.onsuccess = () => {
          const dateReq = readStore.getAll(new Date(1000));
          dateReq.onsuccess = () => {
            globalThis.__indexedDbGetAllWrapperQueryResult = [
              numberReq.result.join(","),
              stringReq.result.join(","),
              dateReq.result.join(",")
            ].join("|");
          };
        };
      };
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb wrapper query workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbGetAllWrapperQueryResult)")
        .expect("indexeddb wrapper query result should be readable");

    assert_eq!(result, "string|5|date");
}

