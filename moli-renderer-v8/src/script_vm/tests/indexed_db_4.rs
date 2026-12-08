#[tokio::test]
async fn indexed_db_get_all_options_rejects_detached_typed_array_query() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(
        "https://indexeddb-getall-detached-query.test/",
        &loader,
    );

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbDetachedQueryResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => open.result.createObjectStore("kv");
  open.onsuccess = () => {
    const store = open.result.transaction("kv").objectStore("kv");
    const array = new Uint8Array([1, 2, 3, 4]);
    const channel = new MessageChannel();
    channel.port1.postMessage("", [array.buffer]);
    let dictionaryError = "none";
    let directError = "none";
    try {
      store.getAll({ query: array });
    } catch (error) {
      dictionaryError = error && error.name;
    }
    try {
      store.getAll(array);
    } catch (error) {
      directError = error && error.name;
    }
    globalThis.__indexedDbDetachedQueryResult = `${dictionaryError}:${directError}:${array.byteLength}`;
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb detached query workflow should schedule");

    for _ in 0..8 {
        if vm
            .eval("String(globalThis.__indexedDbDetachedQueryResult !== 'pending')")
            .expect("indexeddb detached query state should evaluate")
            == "true"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("indexeddb detached query should advance");
    }

    let result = vm
        .eval("String(globalThis.__indexedDbDetachedQueryResult)")
        .expect("indexeddb detached query result should be readable");

    assert_eq!(result, "DataError:DataError:0");
}

#[tokio::test]
async fn indexed_db_detached_realm_methods_keep_receiver_realm_state() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(
        "https://indexeddb-cross-realm-method.test/",
        &loader,
    );

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbCrossRealmMethodResult = "pending";

  const frame = document.createElement("iframe");
  (document.body || document.documentElement || document).appendChild(frame);
  const detachedStoreGet = frame.contentWindow.IDBObjectStore.prototype.get;
  const detachedIndexOpenCursor = frame.contentWindow.IDBIndex.prototype.openCursor;
  frame.remove();

  const open = indexedDB.open("app", 1);
  open.onerror = () => {
    globalThis.__indexedDbCrossRealmMethodResult = `open-error:${open.error && open.error.name}`;
  };
  open.onupgradeneeded = () => {
    const store = open.result.createObjectStore("records");
    store.createIndex("by-kind", "kind");
    store.put({ kind: "entry", value: 7 }, 1);
  };
  open.onsuccess = () => {
    const transaction = open.result.transaction("records");
    const store = transaction.objectStore("records");
    const index = store.index("by-kind");
    const getRequest = detachedStoreGet.call(store, 1);
    const cursorRequest = detachedIndexOpenCursor.call(index);
    const observed = {};

    const finish = () => {
      if (!("get" in observed) || !("cursor" in observed))
        return;
      globalThis.__indexedDbCrossRealmMethodResult = JSON.stringify({
        getRequestIsMain: getRequest instanceof IDBRequest,
        getSourceIsStore: getRequest.source === store,
        getTransactionIsTransaction: getRequest.transaction === transaction,
        getResultUsesMainObjectPrototype:
          Object.getPrototypeOf(observed.get) === Object.prototype,
        getResultPrototypeIsNull: Object.getPrototypeOf(observed.get) === null,
        getResultConstructorIsMain: observed.get.constructor === Object,
        getResultConstructorName: observed.get.constructor && observed.get.constructor.name,
        cursorRequestIsMain: cursorRequest instanceof IDBRequest,
        cursorSourceIsIndex: cursorRequest.source === index,
        cursorIsMain: observed.cursor instanceof IDBCursor,
        cursorRequestMatches: observed.cursor.request === cursorRequest,
        cursorSourceMatches: observed.cursor.source === index
      });
    };

    getRequest.onerror = () => {
      globalThis.__indexedDbCrossRealmMethodResult =
        `get-error:${getRequest.error && getRequest.error.name}`;
    };
    getRequest.onsuccess = () => {
      observed.get = getRequest.result;
      finish();
    };
    cursorRequest.onerror = () => {
      globalThis.__indexedDbCrossRealmMethodResult =
        `cursor-error:${cursorRequest.error && cursorRequest.error.name}`;
    };
    cursorRequest.onsuccess = () => {
      observed.cursor = cursorRequest.result;
      finish();
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("cross-realm IndexedDB method workflow should schedule");

    for _ in 0..32 {
        if vm
            .eval("String(globalThis.__indexedDbCrossRealmMethodResult !== 'pending')")
            .expect("cross-realm IndexedDB method state should evaluate")
            == "true"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("cross-realm IndexedDB method workflow should advance");
    }

    assert_eq!(
        vm.eval("String(globalThis.__indexedDbCrossRealmMethodResult)")
            .expect("cross-realm IndexedDB method result should evaluate"),
        r#"{"getRequestIsMain":true,"getSourceIsStore":true,"getTransactionIsTransaction":true,"getResultUsesMainObjectPrototype":true,"getResultPrototypeIsNull":false,"getResultConstructorIsMain":true,"getResultConstructorName":"Object","cursorRequestIsMain":true,"cursorSourceIsIndex":true,"cursorIsMain":true,"cursorRequestMatches":true,"cursorSourceMatches":true}"#
    );
}

#[test]
fn indexed_db_open_cursor_captures_query_during_webidl_call() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-cursor-query-conversion.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbCursorQueryConversionResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => {
    const store = open.result.createObjectStore("records");
    store.createIndex("byTag", "tag");
    store.put({name: "first", tag: ["alpha"]}, ["first"]);
    store.put({name: "second", tag: ["beta"]}, ["second"]);
  };
  open.onsuccess = () => {
    const blocker = open.result.transaction("records", "readwrite");
    blocker.objectStore("records");
    const tx = open.result.transaction("records", "readwrite");
    const store = tx.objectStore("records");
    const results = {};
    const finish = () => {
      if ("store" in results && "index" in results) {
        globalThis.__indexedDbCursorQueryConversionResult = JSON.stringify(results);
      }
    };

    const storeQuery = ["first"];
    const storeRequest = store.openCursor(storeQuery);
    storeQuery[0] = "second";
    storeRequest.onsuccess = () => {
      results.store = storeRequest.result && storeRequest.result.value.name;
      finish();
    };

    const indexQuery = ["alpha"];
    const indexRequest = store.index("byTag").openCursor(indexQuery);
    indexQuery[0] = "beta";
    indexRequest.onsuccess = () => {
      results.index = indexRequest.result && indexRequest.result.value.name;
      finish();
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb cursor query conversion workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbCursorQueryConversionResult)")
        .expect("indexeddb cursor query conversion result should be readable");

    assert_eq!(result, r#"{"store":"first","index":"first"}"#);
}

#[test]
fn indexed_db_object_store_cursors_can_iterate() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-store-cursor.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbStoreCursorResult = "pending";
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
      const seen = [];
      let cursorKeys = "";
      const req = store.openCursor();
      req.onsuccess = () => {
        const cursor = req.result;
        if (!cursor) {
          const keyReq = store.openKeyCursor(IDBKeyRange.lowerBound("b"));
          keyReq.onsuccess = () => {
            const keyCursor = keyReq.result;
            const keyCursorKeys = Object.keys(keyCursor).sort().join(",");
            globalThis.__indexedDbStoreCursorResult = [
              seen.join(","),
              cursorKeys,
              keyCursor.key,
              keyCursor.primaryKey,
              keyCursorKeys
            ].join("|");
          };
          return;
        }
        if (cursorKeys === "") {
          cursorKeys = Object.keys(cursor).sort().join(",");
        }
        seen.push(`${cursor.key}:${cursor.value}`);
        if (cursor.key === "a") {
          cursor.advance(2);
        } else {
          cursor.continue();
        }
      };
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb object store cursor workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbStoreCursorResult)")
        .expect("indexeddb object store cursor result should be readable");

    assert_eq!(
        result,
        "a:one,c:three|direction,key,primaryKey,request,source,value|b|b|direction,key,primaryKey,request,source"
    );
}

#[tokio::test]
async fn indexed_db_open_key_cursor_transaction_completes_after_iteration() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(
        "https://indexeddb-open-key-cursor-complete.test/",
        &loader,
    );

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbOpenKeyCursorComplete = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => {
    const store = open.result.createObjectStore("store");
    for (let i = 0; i < 10; ++i) {
      store.put(`value: ${i}`, i);
    }
  };
  open.onerror = () => {
    globalThis.__indexedDbOpenKeyCursorComplete = `open-error:${open.error && open.error.name}`;
  };
  open.onsuccess = () => {
    const db = open.result;
    const tx = db.transaction("store", "readonly");
    const store = tx.objectStore("store");
    const expected = "0,1,2,3,4,5,6,7,8,9";
    const actual = [];
    const request = store.openKeyCursor();
    request.onerror = () => {
      globalThis.__indexedDbOpenKeyCursorComplete = `request-error:${request.error && request.error.name}`;
    };
    request.onsuccess = () => {
      const cursor = request.result;
      if (!cursor)
        return;
      actual.push(cursor.key);
      cursor.continue();
    };
    tx.onabort = () => {
      globalThis.__indexedDbOpenKeyCursorComplete = `abort:${tx.error && tx.error.name}`;
    };
    tx.oncomplete = () => {
      globalThis.__indexedDbOpenKeyCursorComplete = `${actual.join(",")}|${expected}`;
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb openKeyCursor completion workflow should schedule");

    for _ in 0..32 {
        if vm
            .eval("String(globalThis.__indexedDbOpenKeyCursorComplete !== 'pending')")
            .expect("indexeddb openKeyCursor completion state should evaluate")
            == "true"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("indexeddb openKeyCursor completion should advance");
    }

    assert_eq!(
        vm.eval("String(globalThis.__indexedDbOpenKeyCursorComplete)")
            .expect("indexeddb openKeyCursor completion result should be readable"),
        "0,1,2,3,4,5,6,7,8,9|0,1,2,3,4,5,6,7,8,9"
    );
}

#[tokio::test]
async fn indexed_db_child_open_key_cursor_transaction_complete_keeps_child_sender() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(
        "https://indexeddb-child-open-key-cursor-complete.test/",
        &loader,
    );

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbChildOpenKeyCursorComplete = "pending";
  addEventListener("message", event => {
    globalThis.__indexedDbChildOpenKeyCursorComplete = JSON.stringify({
      data: event.data,
      sourceIsChild: event.source === frame.contentWindow
    });
  });
  const frame = document.createElement("iframe");
  frame.srcdoc = `
    <script>
    const open = indexedDB.open("app", 1);
    open.onupgradeneeded = () => {
      const store = open.result.createObjectStore("store");
      for (let i = 0; i < 10; ++i) {
        store.put("value: " + i, i);
      }
    };
    open.onsuccess = () => {
      const db = open.result;
      const tx = db.transaction("store", "readonly");
      const actual = [];
      const request = tx.objectStore("store").openKeyCursor();
      request.onsuccess = () => {
        const cursor = request.result;
        if (!cursor)
          return;
        actual.push(cursor.key);
        cursor.continue();
      };
      tx.oncomplete = () => {
        parent.postMessage({ kind: "complete", actual }, "*");
      };
    };
    </` + `script>`;
  (document.body || document.documentElement || document).appendChild(frame);
  globalThis.frame = frame;
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb child openKeyCursor completion workflow should schedule");

    advance_page_task_executor_until_eval_equals(
        &mut vm,
        &loader,
        "String(globalThis.__indexedDbChildOpenKeyCursorComplete !== 'pending')",
        "true",
        "child IndexedDB cursor completion should arrive through selected Page tasks",
    )
    .await;

    assert_eq!(
        vm.eval("String(globalThis.__indexedDbChildOpenKeyCursorComplete)")
            .expect("indexeddb child openKeyCursor completion result should be readable"),
        r#"{"data":{"kind":"complete","actual":[0,1,2,3,4,5,6,7,8,9]},"sourceIsChild":true}"#
    );
}

#[test]
fn indexed_db_cursor_advance_and_continue_update_surface_on_next_success() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-cursor-async-surface.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbCursorAsyncSurfaceResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => open.result.createObjectStore("kv");
  open.onsuccess = () => {
    const db = open.result;
    const writeTx = db.transaction("kv", "readwrite");
    const store = writeTx.objectStore("kv");
    store.put("data", 1);
    store.put("data2", 2);
    writeTx.oncomplete = () => {
      const req = db.transaction("kv").objectStore("kv").openCursor();
      const seen = [];
      let count = 0;
      req.onsuccess = () => {
        const cursor = req.result;
        if (!cursor) {
          seen.push(`done:${count}`);
          globalThis.__indexedDbCursorAsyncSurfaceResult = seen.join("|");
          return;
        }
        if (count === 0) {
          cursor.continue();
          seen.push(`continue:${cursor.key}:${cursor.value}`);
        } else if (count === 1) {
          cursor.advance(1);
          seen.push(`advance:${cursor.key}:${cursor.value}`);
        }
        count++;
      };
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb cursor async surface workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbCursorAsyncSurfaceResult)")
        .expect("indexeddb cursor async surface result should be readable");

    assert_eq!(result, "continue:1:data|advance:2:data2|done:2");
}

#[tokio::test]
async fn indexed_db_transaction_stays_active_through_creation_task_microtasks() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(
        "https://indexeddb-creation-microtasks-active.test/",
        &loader,
    );

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbCreationMicrotasksResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => {
    open.result.createObjectStore("kv").put("value", 1);
  };
  open.onsuccess = () => {
    const tx = open.result.transaction("kv");
    const store = tx.objectStore("kv");
    queueMicrotask(() => {
      queueMicrotask(() => {
        try {
          const request = store.get(1);
          request.onsuccess = () => {
            globalThis.__indexedDbCreationMicrotasksResult = `success:${request.result}`;
          };
          request.onerror = () => {
            globalThis.__indexedDbCreationMicrotasksResult = `request-error:${request.error && request.error.name}`;
          };
        } catch (error) {
          globalThis.__indexedDbCreationMicrotasksResult = `throw:${error && error.name}`;
        }
      });
    });
  };
  return "scheduled";
})()
"#,
    )
    .expect("IndexedDB creation-task microtask workflow should schedule");

    for _ in 0..8 {
        if vm
            .eval("String(globalThis.__indexedDbCreationMicrotasksResult !== 'pending')")
            .expect("IndexedDB creation-task microtask state should evaluate")
            == "true"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("IndexedDB creation-task microtask workflow should advance");
    }

    let result = vm
        .eval("String(globalThis.__indexedDbCreationMicrotasksResult)")
        .expect("IndexedDB creation-task microtask result should be readable");

    assert_eq!(result, "success:value");
}

#[tokio::test]
async fn indexed_db_object_store_open_key_cursor_rejects_after_transaction_inactive_task() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(
        "https://indexeddb-open-key-cursor-inactive.test/",
        &loader,
    );

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbInactiveOpenKeyCursorResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => {
    const store = open.result.createObjectStore("kv");
    store.put("data", 1);
  };
  open.onsuccess = () => {
    const tx = open.result.transaction("kv");
    const store = tx.objectStore("kv");
    setTimeout(() => {
      try {
        store.openKeyCursor();
        globalThis.__indexedDbInactiveOpenKeyCursorResult = "no throw";
      } catch (error) {
        globalThis.__indexedDbInactiveOpenKeyCursorResult = error && error.name;
      }
    }, 0);
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb inactive openKeyCursor workflow should schedule");

    for _ in 0..8 {
        if vm
            .eval("String(globalThis.__indexedDbInactiveOpenKeyCursorResult !== 'pending')")
            .expect("indexeddb inactive openKeyCursor state should evaluate")
            == "true"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("indexeddb inactive openKeyCursor should advance");
    }

    let result = vm
        .eval("String(globalThis.__indexedDbInactiveOpenKeyCursorResult)")
        .expect("indexeddb inactive openKeyCursor result should be readable");

    assert_eq!(result, "TransactionInactiveError");
}

#[test]
fn indexed_db_cursor_advance_conversion_matches_wpt() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-advance-conversion.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbAdvanceConversionResult = "pending";
  const open = indexedDB.open("app", 1);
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
      const outputs = [];
      const cases = [
        ["missing", (cursor) => cursor.advance()],
        ["undefined", (cursor) => cursor.advance(undefined)],
        ["null", (cursor) => cursor.advance(null)],
        ["NaN", (cursor) => cursor.advance(NaN)],
        ["fraction", (cursor) => cursor.advance(1.9)],
        ["string", (cursor) => cursor.advance("2")],
        ["negative", (cursor) => cursor.advance(-1)],
        ["zero", (cursor) => cursor.advance(0)],
        ["symbol", (cursor) => cursor.advance(Symbol())],
      ];

      function runCase(index) {
        if (index >= cases.length) {
          runExhaustedCase();
          return;
        }
        const [label, run] = cases[index];
        const req = db.transaction("kv", "readonly").objectStore("kv").openCursor();
        req.onsuccess = () => {
          const cursor = req.result;
          req.onsuccess = null;
          try {
            run(cursor);
            outputs.push(`${label}:ok`);
          } catch (error) {
            outputs.push(`${label}:${error.name}`);
          }
          runCase(index + 1);
        };
      }

      function runExhaustedCase() {
        const req = db.transaction("kv", "readonly").objectStore("kv").openCursor();
        let heldCursor = null;
        req.onsuccess = () => {
          if (req.result) {
            heldCursor = req.result;
            heldCursor.continue();
            return;
          }
          try {
            heldCursor.advance(1);
            outputs.push("exhausted:ok");
          } catch (error) {
            outputs.push(`exhausted:${error.name}`);
          }
          globalThis.__indexedDbAdvanceConversionResult = outputs.join("|");
        };
      }

      runCase(0);
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb advance conversion workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbAdvanceConversionResult)")
        .expect("indexeddb advance conversion result should be readable");

    assert_eq!(
        result,
        "missing:TypeError|undefined:TypeError|null:TypeError|NaN:TypeError|fraction:ok|string:ok|negative:TypeError|zero:TypeError|symbol:TypeError|exhausted:InvalidStateError"
    );
}

#[test]
fn indexed_db_index_cursors_can_iterate() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-index-cursor.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbIndexCursorResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => {
    const store = open.result.createObjectStore("posts", { keyPath: "id" });
    store.createIndex("by-tag", "tag");
  };
  open.onsuccess = () => {
    const db = open.result;
    const writeTx = db.transaction("posts", "readwrite");
    const store = writeTx.objectStore("posts");
    store.put({ id: "a", tag: "news", value: 1 });
    store.put({ id: "b", tag: "news", value: 2 });
    store.put({ id: "c", tag: "tech", value: 3 });
    writeTx.oncomplete = () => {
      const index = db.transaction("posts").objectStore("posts").index("by-tag");
      const seen = [];
      const req = index.openCursor(IDBKeyRange.only("news"));
      req.onsuccess = () => {
        const cursor = req.result;
        if (!cursor) {
          const keyReq = index.openKeyCursor(IDBKeyRange.only("news"));
          keyReq.onsuccess = () => {
            const keyCursor = keyReq.result;
            globalThis.__indexedDbIndexCursorResult = [
              seen.join(","),
              keyCursor.key,
              keyCursor.primaryKey
            ].join("|");
          };
          return;
        }
        seen.push(`${cursor.key}:${cursor.primaryKey}:${cursor.value.value}`);
        cursor.continue();
      };
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb index cursor workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbIndexCursorResult)")
        .expect("indexeddb index cursor result should be readable");

    assert_eq!(result, "news:a:1,news:b:2|news|a");
}

#[test]
fn indexed_db_index_cursor_continue_primary_key_and_unique_direction_work() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-index-cursor-primary.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbIndexCursorPrimaryResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => {
    const store = open.result.createObjectStore("posts", { keyPath: "id" });
    store.createIndex("by-tag", "tag");
  };
  open.onsuccess = () => {
    const db = open.result;
    const writeTx = db.transaction("posts", "readwrite");
    const store = writeTx.objectStore("posts");
    store.put({ id: "a", tag: "news", value: 1 });
    store.put({ id: "b", tag: "news", value: 2 });
    store.put({ id: "c", tag: "tech", value: 3 });
    writeTx.oncomplete = () => {
      const index = db.transaction("posts").objectStore("posts").index("by-tag");
      const req = index.openCursor();
      req.onsuccess = () => {
        const cursor = req.result;
        if (!cursor) return;
        cursor.continuePrimaryKey("news", "b");
        req.onsuccess = () => {
          const cursor2 = req.result;
          const uniqueReq = index.openKeyCursor(undefined, "nextunique");
          uniqueReq.onsuccess = () => {
            const uniqueCursor = uniqueReq.result;
            globalThis.__indexedDbIndexCursorPrimaryResult = [
              cursor2 && cursor2.key,
              cursor2 && cursor2.primaryKey,
              uniqueCursor && uniqueCursor.key,
              uniqueCursor && uniqueCursor.primaryKey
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
    .expect("indexeddb index cursor continuePrimaryKey workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbIndexCursorPrimaryResult)")
        .expect("indexeddb index cursor continuePrimaryKey result should be readable");

    assert_eq!(result, "news|b|news|a");
}

#[test]
fn indexed_db_object_store_cursor_update_and_delete_work() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-store-cursor-write.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbStoreCursorWriteResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => open.result.createObjectStore("kv");
  open.onsuccess = () => {
    const db = open.result;
    const writeTx = db.transaction("kv", "readwrite");
    const store = writeTx.objectStore("kv");
    store.put({ value: "one" }, "a");
    store.put({ value: "two" }, "b");
    writeTx.oncomplete = () => {
      const tx = db.transaction("kv", "readwrite");
      const store = tx.objectStore("kv");
      const req = store.openCursor();
      req.onsuccess = () => {
        const cursor = req.result;
        if (!cursor) return;
        const updateReq = cursor.update({ value: "ONE" });
        updateReq.onsuccess = () => {
          cursor.continue();
          req.onsuccess = () => {
            const cursor2 = req.result;
            const deleteReq = cursor2.delete();
            deleteReq.onsuccess = () => {
              tx.oncomplete = () => {
                const readTx = db.transaction("kv");
                const readStore = readTx.objectStore("kv");
                const getA = readStore.get("a");
                getA.onsuccess = () => {
                  const getB = readStore.get("b");
                  getB.onsuccess = () => {
                    globalThis.__indexedDbStoreCursorWriteResult = [
                      getA.result.value,
                      String(getB.result)
                    ].join("|");
                  };
                };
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
    .expect("indexeddb object store cursor write workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbStoreCursorWriteResult)")
        .expect("indexeddb object store cursor write result should be readable");

    assert_eq!(result, "ONE|undefined");
}

#[test]
fn indexed_db_index_cursor_update_and_delete_work() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-index-cursor-write.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbIndexCursorWriteResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => {
    const store = open.result.createObjectStore("posts", { keyPath: "id" });
    store.createIndex("by-tag", "tag");
  };
  open.onsuccess = () => {
    const db = open.result;
    const writeTx = db.transaction("posts", "readwrite");
    const store = writeTx.objectStore("posts");
    store.put({ id: "a", tag: "news", value: 1 });
    store.put({ id: "b", tag: "news", value: 2 });
    writeTx.oncomplete = () => {
      const tx = db.transaction("posts", "readwrite");
      const index = tx.objectStore("posts").index("by-tag");
      const req = index.openCursor(IDBKeyRange.only("news"));
      req.onsuccess = () => {
        const cursor = req.result;
        if (!cursor) return;
        const updateReq = cursor.update({ id: "a", tag: "news", value: 10 });
        updateReq.onsuccess = () => {
          cursor.continue();
          req.onsuccess = () => {
            const cursor2 = req.result;
            const deleteReq = cursor2.delete();
            deleteReq.onsuccess = () => {
              tx.oncomplete = () => {
                const readStore = db.transaction("posts").objectStore("posts");
                const getA = readStore.get("a");
                getA.onsuccess = () => {
                  const getB = readStore.get("b");
                  getB.onsuccess = () => {
                    globalThis.__indexedDbIndexCursorWriteResult = [
                      getA.result.value,
                      String(getB.result)
                    ].join("|");
                  };
                };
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
    .expect("indexeddb index cursor write workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbIndexCursorWriteResult)")
        .expect("indexeddb index cursor write result should be readable");

    assert_eq!(result, "10|undefined");
}

#[test]
fn indexed_db_cursors_support_prev_directions() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-cursor-prev.test/");

    vm.eval(
            r#"
(() => {
  globalThis.__indexedDbCursorPrevResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => {
    const store = open.result.createObjectStore("posts", { keyPath: "id" });
    store.createIndex("by-tag", "tag");
  };
  open.onsuccess = () => {
    const db = open.result;
    const writeTx = db.transaction("posts", "readwrite");
    const store = writeTx.objectStore("posts");
    store.put({ id: "a", tag: "news" });
    store.put({ id: "b", tag: "news" });
    store.put({ id: "c", tag: "tech" });
    writeTx.oncomplete = () => {
      const storeReq = db.transaction("posts").objectStore("posts").openKeyCursor(null, "prev");
      const seenStore = [];
      storeReq.onsuccess = () => {
        const cursor = storeReq.result;
        if (!cursor) {
          const indexReq = db.transaction("posts").objectStore("posts").index("by-tag").openKeyCursor(undefined, "prevunique");
          const seenIndex = [];
          indexReq.onsuccess = () => {
            const indexCursor = indexReq.result;
            if (!indexCursor) {
              globalThis.__indexedDbCursorPrevResult = [
                seenStore.join(","),
                seenIndex.join(",")
              ].join("|");
              return;
            }
            seenIndex.push(`${indexCursor.key}:${indexCursor.primaryKey}`);
            indexCursor.continue();
          };
          return;
        }
        seenStore.push(cursor.primaryKey);
        cursor.continue();
      };
    };
  };
  return "scheduled";
})()
"#,
        )
        .expect("indexeddb cursor prev workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbCursorPrevResult)")
        .expect("indexeddb cursor prev result should be readable");

    assert_eq!(result, "c,b,a|tech:c,news:b");
}

#[test]
fn indexed_db_cursor_continue_validates_target_position() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-cursor-continue-error.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbCursorContinueError = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => open.result.createObjectStore("kv");
  open.onsuccess = () => {
    const db = open.result;
    const tx = db.transaction("kv", "readwrite");
    tx.objectStore("kv").put("one", "a");
    tx.oncomplete = () => {
      const req = db.transaction("kv").objectStore("kv").openCursor();
      req.onsuccess = () => {
        try {
          req.result.continue("a");
          globalThis.__indexedDbCursorContinueError = "no-error";
        } catch (error) {
          globalThis.__indexedDbCursorContinueError = error.name;
        }
      };
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb cursor continue error workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbCursorContinueError)")
        .expect("indexeddb cursor continue error result should be readable");

    assert_eq!(result, "DataError");
}

#[test]
fn indexed_db_cursor_continue_primary_key_validates_target_position() {
    let mut vm = new_storage_page_task_executor_test_vm(
        "https://indexeddb-cursor-continue-primary-error.test/",
    );

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbCursorContinuePrimaryError = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => {
    const store = open.result.createObjectStore("posts", { keyPath: "id" });
    store.createIndex("by-tag", "tag");
  };
  open.onsuccess = () => {
    const db = open.result;
    const tx = db.transaction("posts", "readwrite");
    const store = tx.objectStore("posts");
    store.put({ id: "a", tag: "news" });
    store.put({ id: "b", tag: "news" });
    tx.oncomplete = () => {
      const req = db.transaction("posts").objectStore("posts").index("by-tag").openCursor();
      req.onsuccess = () => {
        try {
          req.result.continuePrimaryKey("news", "a");
          globalThis.__indexedDbCursorContinuePrimaryError = "no-error";
        } catch (error) {
          globalThis.__indexedDbCursorContinuePrimaryError = error.name;
        }
      };
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb cursor continuePrimaryKey error workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbCursorContinuePrimaryError)")
        .expect("indexeddb cursor continuePrimaryKey error result should be readable");

    assert_eq!(result, "DataError");
}

#[test]
fn indexed_db_cursor_update_and_delete_fail_in_readonly_transactions() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-cursor-readonly-error.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbCursorReadonlyError = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => open.result.createObjectStore("kv");
  open.onsuccess = () => {
    const db = open.result;
    const tx = db.transaction("kv", "readwrite");
    tx.objectStore("kv").put({ value: 1 }, "a");
    tx.oncomplete = () => {
      const req = db.transaction("kv").objectStore("kv").openCursor();
      req.onsuccess = () => {
        const cursor = req.result;
        const updateReq = cursor.update({ value: 2 });
        updateReq.onerror = () => {
          const deleteReq = cursor.delete();
          deleteReq.onerror = () => {
            globalThis.__indexedDbCursorReadonlyError = [
              updateReq.error && updateReq.error.name,
              deleteReq.error && deleteReq.error.name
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
    .expect("indexeddb cursor readonly error workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbCursorReadonlyError)")
        .expect("indexeddb cursor readonly error result should be readable");

    assert_eq!(result, "ReadOnlyError|ReadOnlyError");
}

#[test]
fn indexed_db_abort_converts_pending_request_into_abort_error_and_rolls_back() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-transaction-abort.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbAbortResult = "pending";
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => open.result.createObjectStore("kv");
  open.onsuccess = () => {
    const db = open.result;
    const tx = db.transaction("kv", "readwrite");
    const store = tx.objectStore("kv");
    const putReq = store.put("one", "a");
    let requestError = "pending";
    putReq.onerror = () => {
      requestError = putReq.error && putReq.error.name;
    };
    tx.onabort = () => {
      const readReq = db.transaction("kv").objectStore("kv").get("a");
      readReq.onsuccess = () => {
        globalThis.__indexedDbAbortResult = [
          requestError,
          tx.error && tx.error.name,
          String(readReq.result)
        ].join("|");
      };
    };
    tx.abort();
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb abort workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbAbortResult)")
        .expect("indexeddb abort result should be readable");

    assert_eq!(result, "AbortError|AbortError|undefined");
}

#[test]
fn indexed_db_aborted_upgrade_request_errors_with_abort_error() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-upgrade-abort.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbUpgradeAbortResult = "pending";
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => {
    open.result.createObjectStore("kv");
    open.transaction.abort();
  };
  open.onerror = () => {
    globalThis.__indexedDbUpgradeAbortResult = open.error && open.error.name;
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb upgrade abort workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbUpgradeAbortResult)")
        .expect("indexeddb upgrade abort result should be readable");

    assert_eq!(result, "AbortError");
}

#[test]
fn indexed_db_aborted_upgrade_closes_provisional_connection_before_reopen_and_delete() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-upgrade-abort-close.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbUpgradeAbortCloseResult = "pending";
  const dbName = `app-${Math.random()}`;
  const initial = indexedDB.open(dbName, 1);
  initial.onupgradeneeded = () => initial.result.createObjectStore("records");
  initial.onsuccess = () => {
    initial.result.close();
    const upgrade = indexedDB.open(dbName, 2);
    upgrade.onupgradeneeded = () => {
      upgrade.result.createObjectStore("transient");
      upgrade.transaction.abort();
    };
    upgrade.onerror = () => {
      const errorName = upgrade.error && upgrade.error.name;
      const reopen = indexedDB.open(dbName);
      reopen.onsuccess = () => {
        const database = reopen.result;
        const snapshot = `${errorName}|${database.version}|${Array.from(database.objectStoreNames).join(",")}`;
        database.close();
        const deletion = indexedDB.deleteDatabase(dbName);
        deletion.onblocked = () => {
          globalThis.__indexedDbUpgradeAbortCloseResult = `${snapshot}|blocked`;
        };
        deletion.onsuccess = () => {
          globalThis.__indexedDbUpgradeAbortCloseResult = `${snapshot}|deleted`;
        };
      };
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb aborted upgrade cleanup workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbUpgradeAbortCloseResult)")
        .expect("indexeddb aborted upgrade cleanup result should be readable");

    assert_eq!(result, "AbortError|1|records|deleted");
}

#[test]
fn indexed_db_upgrade_open_dispatches_versionchange_and_blocked_until_close() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-open-blocked.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbBlockedOpenResult = "pending";
  const dbName = `app-${Math.random()}`;
  const first = indexedDB.open(dbName, 1);
  first.onupgradeneeded = () => first.result.createObjectStore("v1");
  first.onsuccess = () => {
    const db1 = first.result;
    let versionChange = "none";
    let blocked = false;
    db1.onversionchange = (event) => {
      versionChange = `${event.oldVersion}|${event.newVersion}`;
    };
    const second = indexedDB.open(dbName, 2);
    second.onblocked = () => {
      blocked = true;
      db1.close();
    };
    second.onupgradeneeded = () => {
      second.result.createObjectStore("v2");
    };
    second.onerror = () => {
      globalThis.__indexedDbBlockedOpenResult = `error:${second.error && second.error.name}`;
    };
    second.onsuccess = () => {
      globalThis.__indexedDbBlockedOpenResult = [
        versionChange,
        String(blocked),
        second.result.version,
        second.result.objectStoreNames.contains("v2")
      ].join("|");
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb blocked open workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbBlockedOpenResult)")
        .expect("indexeddb blocked open result should be readable");

    assert_eq!(result, "1|2|true|2|true");
}

#[test]
fn indexed_db_delete_database_dispatches_versionchange_and_blocked_until_close() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-delete-blocked.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbDeleteBlockedResult = "pending";
  const dbName = `app-${Math.random()}`;
  const first = indexedDB.open(dbName, 1);
  first.onupgradeneeded = () => first.result.createObjectStore("v1");
  first.onsuccess = () => {
    const db1 = first.result;
    let versionChange = "none";
    let blocked = false;
    db1.onversionchange = (event) => {
      versionChange = `${event.oldVersion}|${String(event.newVersion)}`;
    };
    const del = indexedDB.deleteDatabase(dbName);
    del.onblocked = () => {
      blocked = true;
      db1.close();
    };
    del.onerror = () => {
      globalThis.__indexedDbDeleteBlockedResult = `delete-error:${del.error && del.error.name}`;
    };
    del.onsuccess = () => {
      let recreated = "none";
      const reopen = indexedDB.open(dbName, 1);
      reopen.onupgradeneeded = (event) => {
        recreated = `${event.oldVersion}|${event.newVersion}`;
        reopen.result.createObjectStore("fresh");
      };
      reopen.onsuccess = () => {
        globalThis.__indexedDbDeleteBlockedResult = [
          versionChange,
          String(blocked),
          recreated,
          reopen.result.objectStoreNames.contains("fresh")
        ].join("|");
      };
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb delete blocked workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbDeleteBlockedResult)")
        .expect("indexeddb delete blocked result should be readable");

    assert_eq!(result, "1|null|true|0|1|true");
}

