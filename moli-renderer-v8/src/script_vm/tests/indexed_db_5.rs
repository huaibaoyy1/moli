#[test]
fn indexed_db_delete_database_queues_while_initial_upgrade_connection_is_open() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-delete-upgrade-queue.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbDeleteUpgradeQueueResult = "pending";
  const dbName = `app-${Math.random()}`;
  const saw = [];
  const maybeFinish = () => {
    if (saw.length === 2) {
      globalThis.__indexedDbDeleteUpgradeQueueResult = saw.join("|");
    }
  };
  const open = indexedDB.open(dbName, 1);
  open.onerror = () => {
    globalThis.__indexedDbDeleteUpgradeQueueResult = `open-error:${open.error && open.error.name}`;
  };
  open.onupgradeneeded = () => {
    const firstDelete = indexedDB.deleteDatabase(open.result.name);
    firstDelete.onerror = () => {
      globalThis.__indexedDbDeleteUpgradeQueueResult = `delete1-error:${firstDelete.error && firstDelete.error.name}`;
    };
    firstDelete.onsuccess = () => {
      saw.push("delete1");
      maybeFinish();
    };
  };
  open.onsuccess = () => {
    const secondDelete = indexedDB.deleteDatabase(open.result.name);
    secondDelete.onerror = () => {
      globalThis.__indexedDbDeleteUpgradeQueueResult = `delete2-error:${secondDelete.error && secondDelete.error.name}`;
    };
    secondDelete.onsuccess = () => {
      saw.push("delete2");
      maybeFinish();
    };
    open.result.close();
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb delete upgrade queue workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbDeleteUpgradeQueueResult)")
        .expect("indexeddb delete upgrade queue result should be readable");

    assert_eq!(result, "delete1|delete2");
}

#[test]
fn indexed_db_concurrent_readwrite_transactions_are_serialized() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-readwrite-queue.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbReadwriteQueueResult = "pending";
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => open.result.createObjectStore("kv");
  open.onsuccess = () => {
    const db = open.result;
    const completed = [];
    const tx1 = db.transaction("kv", "readwrite");
    tx1.objectStore("kv").put("one", "a");
    tx1.oncomplete = () => {
      completed.push("tx1");
    };
    const tx2 = db.transaction("kv", "readwrite");
    tx2.objectStore("kv").put("two", "b");
    tx2.oncomplete = () => {
      completed.push("tx2");
      const read = db.transaction("kv");
      const store = read.objectStore("kv");
      const getA = store.get("a");
      getA.onsuccess = () => {
        const getB = store.get("b");
        getB.onsuccess = () => {
          globalThis.__indexedDbReadwriteQueueResult = [
            completed.join(","),
            getA.result,
            getB.result
          ].join("|");
        };
      };
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb readwrite queue workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbReadwriteQueueResult)")
        .expect("indexeddb readwrite queue result should be readable");

    assert_eq!(result, "tx1,tx2|one|two");
}

#[test]
fn indexed_db_queued_readwrite_requests_preserve_write_then_read_order() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-readwrite-queued-reads.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbQueuedReadResult = "pending";
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => open.result.createObjectStore("kv");
  open.onsuccess = () => {
    const db = open.result;
    const tx1 = db.transaction("kv", "readwrite");
    tx1.objectStore("kv").put("one", "a");

    const tx2 = db.transaction("kv", "readwrite");
    const store = tx2.objectStore("kv");
    store.put("two", "b");
    const getReq = store.get("b");
    const countReq = store.count();
    const cursorSeen = [];
    const cursorReq = store.openCursor();
    let getValue = "missing";
    let countValue = "missing";
    let cursorValue = "missing";

    getReq.onsuccess = () => {
      getValue = String(getReq.result);
    };
    countReq.onsuccess = () => {
      countValue = String(countReq.result);
    };
    cursorReq.onsuccess = () => {
      const cursor = cursorReq.result;
      if (!cursor) {
        cursorValue = cursorSeen.join(",");
        return;
      }
      cursorSeen.push(`${cursor.key}:${cursor.value}`);
      cursor.continue();
    };
    tx2.oncomplete = () => {
      globalThis.__indexedDbQueuedReadResult = [
        getValue,
        countValue,
        cursorValue
      ].join("|");
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb queued readwrite read workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbQueuedReadResult)")
        .expect("indexeddb queued readwrite read result should be readable");

    assert_eq!(result, "two|2|a:one,b:two");
}

#[test]
fn indexed_db_queued_readwrite_index_requests_run_after_transaction_starts() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-readwrite-queued-index.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbQueuedIndexResult = "pending";
  const dbName = `app-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => {
    const store = open.result.createObjectStore("posts", { keyPath: "id" });
    store.createIndex("by-tag", "tag");
  };
  open.onsuccess = () => {
    const db = open.result;
    const tx1 = db.transaction("posts", "readwrite");
    tx1.objectStore("posts").put({ id: "a", tag: "news", value: 1 });

    const tx2 = db.transaction("posts", "readwrite");
    const store = tx2.objectStore("posts");
    store.put({ id: "b", tag: "news", value: 2 });
    const index = store.index("by-tag");
    const getReq = index.get("news");
    const allReq = index.getAll(IDBKeyRange.only("news"));
    const countReq = index.count("news");
    const cursorSeen = [];
    const cursorReq = index.openCursor(IDBKeyRange.only("news"));
    let getValue = "missing";
    let allValue = "missing";
    let countValue = "missing";
    let cursorValue = "missing";

    getReq.onsuccess = () => {
      getValue = getReq.result && getReq.result.id;
    };
    allReq.onsuccess = () => {
      allValue = allReq.result.map((item) => item.id).join(",");
    };
    countReq.onsuccess = () => {
      countValue = String(countReq.result);
    };
    cursorReq.onsuccess = () => {
      const cursor = cursorReq.result;
      if (!cursor) {
        cursorValue = cursorSeen.join(",");
        return;
      }
      cursorSeen.push(`${cursor.key}:${cursor.primaryKey}`);
      cursor.continue();
    };
    tx2.oncomplete = () => {
      globalThis.__indexedDbQueuedIndexResult = [
        getValue,
        allValue,
        countValue,
        cursorValue
      ].join("|");
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb queued readwrite index workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbQueuedIndexResult)")
        .expect("indexeddb queued readwrite index result should be readable");

    assert_eq!(result, "a|a,b|2|news:a,news:b");
}

#[test]
fn indexed_db_cursor_update_rejects_keypath_key_change() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-cursor-keypath-error.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbCursorKeyPathError = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => open.result.createObjectStore("posts", { keyPath: "id" });
  open.onsuccess = () => {
    const db = open.result;
    const tx = db.transaction("posts", "readwrite");
    tx.objectStore("posts").put({ id: "a", value: 1 });
    tx.oncomplete = () => {
      const cursorReq = db.transaction("posts", "readwrite").objectStore("posts").openCursor();
      cursorReq.onsuccess = () => {
        try {
          cursorReq.result.update({ id: "b", value: 2 });
          globalThis.__indexedDbCursorKeyPathError = "no-error";
        } catch (error) {
          globalThis.__indexedDbCursorKeyPathError = error.name;
        }
      };
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb cursor keypath error workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbCursorKeyPathError)")
        .expect("indexeddb cursor keypath error result should be readable");

    assert_eq!(result, "DataError");
}

#[test]
fn indexed_db_exhausted_cursor_throws_invalid_state() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-cursor-exhausted.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbCursorExhaustedError = "pending";
  const open = indexedDB.open("app", 1);
  open.onupgradeneeded = () => open.result.createObjectStore("kv");
  open.onsuccess = () => {
    const db = open.result;
    const tx = db.transaction("kv", "readwrite");
    tx.objectStore("kv").put("one", "a");
    tx.oncomplete = () => {
      const req = db.transaction("kv").objectStore("kv").openCursor();
      let cursorRef;
      req.onsuccess = () => {
        if (req.result) {
          cursorRef = req.result;
          req.result.continue();
          req.onsuccess = () => {
            try {
              cursorRef.continue();
              globalThis.__indexedDbCursorExhaustedError = "no-error";
            } catch (error) {
              globalThis.__indexedDbCursorExhaustedError = error.name;
            }
          };
        }
      };
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb exhausted cursor workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbCursorExhaustedError)")
        .expect("indexeddb exhausted cursor result should be readable");

    assert_eq!(result, "InvalidStateError");
}

async fn spawn_indexed_db_databases_child_server() -> (String, tokio::task::JoinHandle<String>) {
    let listener = tokio::net::TcpListener::bind("[::1]:0")
        .await
        .expect("bind IndexedDB databases child server");
    let addr = listener
        .local_addr()
        .expect("IndexedDB databases child server addr");
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener
            .accept()
            .await
            .expect("accept IndexedDB databases child request");
        let request = read_indexed_db_databases_child_request_head(&mut stream)
            .await
            .expect("read IndexedDB databases child request");
        let status = if request.starts_with("GET /indexeddb-databases-child.html ") {
            "200 OK"
        } else {
            "404 Not Found"
        };
        let body = r#"<!doctype html>
<meta charset="utf-8">
<script>
addEventListener("message", async event => {
  let response;
  try {
    if (event.data && event.data.action === "delete") {
      await new Promise((resolve, reject) => {
        const request = indexedDB.deleteDatabase(event.data.name);
        request.onsuccess = resolve;
        request.onerror = reject;
      });
      response = { ok: true, deleted: true };
    } else {
      const infos = await indexedDB.databases();
      response = { ok: true, names: infos.map(info => info.name) };
    }
  } catch (error) {
    response = { ok: false, error: error && error.name };
  }
  event.source.postMessage(JSON.stringify(response), event.origin);
  window.close();
});
if (window.opener !== null) {
  window.opener.postMessage("ready", "*");
}
</script>
"#;
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        use tokio::io::AsyncWriteExt;
        stream
            .write_all(response.as_bytes())
            .await
            .expect("write IndexedDB databases child response");
        request
    });
    (
        format!("http://{addr}/indexeddb-databases-child.html"),
        server,
    )
}

async fn spawn_indexed_db_origin_isolation_child_server()
-> (String, tokio::task::JoinHandle<String>) {
    let listener = tokio::net::TcpListener::bind("[::1]:0")
        .await
        .expect("bind IndexedDB origin isolation child server");
    let addr = listener
        .local_addr()
        .expect("IndexedDB origin isolation child server addr");
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener
            .accept()
            .await
            .expect("accept IndexedDB origin isolation child request");
        let request = read_indexed_db_databases_child_request_head(&mut stream)
            .await
            .expect("read IndexedDB origin isolation child request");
        let status = if request.starts_with("GET /indexeddb-origin-isolation-child.html ") {
            "200 OK"
        } else {
            "404 Not Found"
        };
        let body = r#"<!doctype html>
<meta charset="utf-8">
<script>
function keep_alive(tx, store_name) {
  let keepSpinning = true;
  function spin() {
    if (!keepSpinning)
      return;
    tx.objectStore(store_name).get(0).onsuccess = spin;
  }
  spin();
  return () => { keepSpinning = false; };
}
const request = indexedDB.open("shared-origin-lock-db", 1);
request.onupgradeneeded = () => {
  request.result.createObjectStore("s");
};
request.onerror = () => {
  parent.postMessage({ kind: "child-error", error: request.error && request.error.name }, "*");
};
request.onsuccess = () => {
  const tx = request.result.transaction("s", "readonly");
  keep_alive(tx, "s");
  parent.postMessage({ kind: "child-ready" }, "*");
};
</script>
"#;
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        use tokio::io::AsyncWriteExt;
        stream
            .write_all(response.as_bytes())
            .await
            .expect("write IndexedDB origin isolation child response");
        request
    });
    (
        format!("http://{addr}/indexeddb-origin-isolation-child.html"),
        server,
    )
}

async fn read_indexed_db_databases_child_request_head(
    stream: &mut tokio::net::TcpStream,
) -> std::io::Result<String> {
    use tokio::io::AsyncReadExt;

    let mut buffer = Vec::new();
    let mut chunk = [0; 512];
    loop {
        let read = stream.read(&mut chunk).await?;
        if read == 0 {
            break;
        }
        buffer.extend_from_slice(&chunk[..read]);
        if buffer.windows(4).any(|window| window == b"\r\n\r\n") {
            break;
        }
    }
    Ok(String::from_utf8_lossy(&buffer).into_owned())
}

#[test]
fn indexed_db_put_rejects_non_serializable_platform_objects() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-platform-object-dataclone.test/");

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbPlatformCloneErrors = "pending";
  const dbName = `platform-object-${Math.random()}`;
  const open = indexedDB.open(dbName, 1);
  open.onupgradeneeded = () => open.result.createObjectStore("values");
  open.onsuccess = () => {
    const store = open.result.transaction("values", "readwrite").objectStore("values");
    const probe = (value, key) => {
      try {
        store.put(value, key);
        return "ok";
      } catch (error) {
        return error && error.name;
      }
    };
    globalThis.__indexedDbPlatformCloneErrors = [
      probe(new Event("event"), "event"),
      probe(new MessageChannel(), "channel"),
      probe(new Response(), "response")
    ].join("|");
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb platform object dataclone workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbPlatformCloneErrors)")
        .expect("indexeddb platform object dataclone result should be readable");

    assert_eq!(result, "DataCloneError|DataCloneError|DataCloneError");
}

#[test]
fn indexed_db_key_path_reads_iterator_once() {
    let mut vm = new_storage_page_task_executor_test_vm("https://key-path-iterator.test/");
    vm.eval(
        r#"
      globalThis.keyPathResult = 'pending';
      const open = indexedDB.open('key-path-iterator', 1);
      open.onupgradeneeded = () => {
        try {
          let reads = 0;
          const keyPath = {
            get [Symbol.iterator]() {
              if (++reads > 1) throw new Error('iterator read twice');
              return function* () { yield 'id'; };
            }
          };
          const store = open.result.createObjectStore('values', {keyPath});
          if (reads !== 1 || String(store.keyPath) !== 'id') throw new Error('store key path');
          reads = 0;
          const index = store.createIndex('by-id', keyPath);
          if (reads !== 1 || String(index.keyPath) !== 'id') throw new Error('index key path');
          const sentinel = {};
          const throwing = {get [Symbol.iterator]() { throw sentinel; }};
          try { store.createIndex('throws', throwing); throw new Error('missing exception'); }
          catch (error) { if (error !== sentinel) throw error; }
          globalThis.keyPathResult = 'pass';
        } catch (error) { globalThis.keyPathResult = String(error); }
      };
    "#,
    )
    .unwrap();
    assert_eq!(
        vm.eval_after_selected_page_tasks("keyPathResult").unwrap(),
        "pass"
    );
}

#[test]
fn indexed_db_roundtrips_image_data_with_graph_identity() {
    let mut vm = new_storage_page_task_executor_test_vm("https://indexeddb-image-data.test/");
    vm.eval(
        r#"
(() => {
  globalThis.imageDataStorageResult = 'pending';
  const open = indexedDB.open(`image-data-${Math.random()}`, 1);
  const fail = event => { imageDataStorageResult = 'error:' + event.target.error?.name; };
  open.onerror = fail;
  open.onupgradeneeded = () => open.result.createObjectStore('values');
  open.onsuccess = () => {
    const image = new ImageData(new Uint8ClampedArray([1,2,3,4,5,6,7,8]), 2, 1,
                               {colorSpace: 'display-p3'});
    image.expando = 'do not serialize';
    const write = open.result.transaction('values', 'readwrite');
    write.onerror = fail;
    write.objectStore('values').put({image, alias: image}, 'value');
    image.data[0] = 99;
    write.oncomplete = () => {
      const read = open.result.transaction('values').objectStore('values').get('value');
      read.onerror = fail;
      read.onsuccess = () => {
        const row = read.result;
        imageDataStorageResult = JSON.stringify([
          Object.getPrototypeOf(row.image) === ImageData.prototype,
          row.image !== image, row.image === row.alias,
          row.image.width, row.image.height, row.image.colorSpace,
          Array.from(row.image.data), row.image.data !== image.data,
          row.image.expando === undefined
        ]);
        open.result.close();
      };
    };
  };
})()
"#,
    )
    .expect("ImageData storage should schedule");
    let result = vm
        .eval_after_selected_page_tasks("String(imageDataStorageResult)")
        .expect("ImageData storage result should be readable");
    assert_eq!(
        result,
        r#"[true,true,true,2,1,"display-p3",[1,2,3,4,5,6,7,8],true,true]"#
    );
}

#[test]
fn indexed_db_versionchange_waits_for_connection_microtasks_before_blocked() {
    for operation in ["upgrade", "delete"] {
        let mut vm =
            new_storage_page_task_executor_test_vm("https://indexeddb-notification-tasks.test/");
        vm.eval(&format!("globalThis.operation = {operation:?};"))
            .expect("connection operation should be set");
        vm.eval(r#"
globalThis.notificationEvents = [];
const first = indexedDB.open(`notifications-${operation}`, 1);
first.onupgradeneeded = () => first.result.createObjectStore('records');
first.onsuccess = () => {
  const db1 = first.result;
  const second = indexedDB.open(db1.name);
  second.onsuccess = () => {
    const db2 = second.result;
    const request = operation === 'upgrade' ? indexedDB.open(db1.name, 2) : indexedDB.deleteDatabase(db1.name);
    db1.onversionchange = event => {
      notificationEvents.push(`first:${event.oldVersion}:${event.newVersion}`);
      Promise.resolve().then(() => {
        notificationEvents.push('first-microtask');
        request.onblocked = () => {
          notificationEvents.push('blocked');
          db1.close();
          db2.close();
        };
      });
    };
    db2.onversionchange = () => {
      notificationEvents.push('second');
      queueMicrotask(() => notificationEvents.push('second-microtask'));
    };
    request.onupgradeneeded = () => notificationEvents.push('upgrade');
    request.onerror = () => notificationEvents.push(`error:${request.error.name}`);
    request.onsuccess = () => {
      notificationEvents.push('success');
      if (operation === 'upgrade') request.result.close();
    };
  };
};
"#).expect("connection notifications should be scheduled");
        let result = vm
            .eval_after_selected_page_tasks("JSON.stringify(notificationEvents)")
            .expect("connection notification tasks should finish");
        let expected = if operation == "upgrade" {
            r#"["first:1:2","first-microtask","second","second-microtask","blocked","upgrade","success"]"#
        } else {
            r#"["first:1:null","first-microtask","second","second-microtask","blocked","success"]"#
        };
        assert_eq!(result, expected, "{operation} notification order");
    }
}

#[test]
fn indexed_db_versionchange_skips_connections_closed_by_an_earlier_microtask() {
    for operation in ["upgrade", "delete"] {
        let mut vm =
            new_storage_page_task_executor_test_vm("https://indexeddb-notification-close.test/");
        vm.eval(&format!("globalThis.operation = {operation:?};"))
            .expect("connection operation should be set");
        vm.eval(r#"
globalThis.notificationEvents = [];
const first = indexedDB.open(`notifications-close-${operation}`, 1);
first.onupgradeneeded = () => first.result.createObjectStore('records');
first.onsuccess = () => {
  const db1 = first.result;
  const second = indexedDB.open(db1.name);
  second.onsuccess = () => {
    const db2 = second.result;
    db1.onversionchange = () => {
      notificationEvents.push('first');
      Promise.resolve().then(() => {
        notificationEvents.push('close-microtask');
        db1.close();
        db2.close();
      });
    };
    db2.onversionchange = () => notificationEvents.push('unexpected-second');
    const request = operation === 'upgrade' ? indexedDB.open(db1.name, 2) : indexedDB.deleteDatabase(db1.name);
    request.onblocked = () => notificationEvents.push('unexpected-blocked');
    request.onupgradeneeded = () => notificationEvents.push('upgrade');
    request.onerror = () => notificationEvents.push(`error:${request.error.name}`);
    request.onsuccess = () => {
      notificationEvents.push('success');
      if (operation === 'upgrade') request.result.close();
    };
  };
};
"#).expect("closing notification should be scheduled");
        let result = vm
            .eval_after_selected_page_tasks("JSON.stringify(notificationEvents)")
            .expect("closing notification tasks should finish");
        let expected = if operation == "upgrade" {
            r#"["first","close-microtask","upgrade","success"]"#
        } else {
            r#"["first","close-microtask","success"]"#
        };
        assert_eq!(result, expected, "{operation} must skip closed connections");
    }
}
