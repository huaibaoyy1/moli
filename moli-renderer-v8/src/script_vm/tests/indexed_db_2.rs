#[test]
fn indexed_db_durable_handle_does_not_rebind_after_named_bucket_recreate() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://indexeddb-opfs-bucket-recreate.test/");

    vm.eval(
        r#"
globalThis.__indexedDbOpfsBucketRecreateResult = "pending";
(async () => {
  const request = request => new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
  const transaction = transaction => new Promise((resolve, reject) => {
    transaction.oncomplete = () => resolve();
    transaction.onabort = transaction.onerror = () => reject(transaction.error);
  });
  const open = indexedDB.open(`opfs-bucket-${Math.random()}`, 1);
  open.onupgradeneeded = () => open.result.createObjectStore("values");
  const db = await request(open);

  const oldBucket = await navigator.storageBuckets.open("durable-bucket");
  const oldRoot = await oldBucket.getDirectory();
  const oldFile = await oldRoot.getFileHandle("same-name.txt", { create: true });
  const oldWriter = await oldFile.createWritable();
  await oldWriter.write("old bytes");
  await oldWriter.close();

  const writeTx = db.transaction("values", "readwrite");
  const writeDone = transaction(writeTx);
  await request(writeTx.objectStore("values").put(oldFile, "old-handle"));
  await writeDone;

  await navigator.storageBuckets.delete("durable-bucket");
  const newBucket = await navigator.storageBuckets.open("durable-bucket");
  const newRoot = await newBucket.getDirectory();
  const newFile = await newRoot.getFileHandle("same-name.txt", { create: true });
  const newWriter = await newFile.createWritable();
  await newWriter.write("new bytes");
  await newWriter.close();

  const oldClone = await request(
    db.transaction("values").objectStore("values").get("old-handle")
  );
  const oldRead = await oldClone.getFile().then(
    file => `resolved:${file.size}`,
    error => `rejected:${error && error.name}`
  );
  globalThis.__indexedDbOpfsBucketRecreateResult = JSON.stringify({
    brand: oldClone instanceof FileSystemFileHandle,
    name: oldClone.name,
    distinctFromSource: oldClone !== oldFile,
    sameAsReplacement: await oldClone.isSameEntry(newFile),
    oldRead,
    newText: await (await newFile.getFile()).text()
  });
})().catch(error => {
  globalThis.__indexedDbOpfsBucketRecreateResult =
    `error:${error && error.name}:${error && error.message}`;
});
"#,
    )
    .expect("IndexedDB named-bucket durable handle workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbOpfsBucketRecreateResult)")
        .expect("IndexedDB named-bucket durable handle result should be readable");
    assert_eq!(
        result,
        r#"{"brand":true,"name":"same-name.txt","distinctFromSource":true,"sameAsReplacement":false,"oldRead":"rejected:NotFoundError","newText":"new bytes"}"#
    );
}

#[test]
fn indexed_db_opfs_handle_survives_profile_restart() {
    let page_url = "https://indexeddb-opfs-profile-restart.test/";
    let profile_root = indexed_db_test_root("opfs-handle-profile-restart");
    let bucket_metadata_path = profile_root.join("storage-buckets.json");
    let cache_storage_root = profile_root.join("cache-storage");
    let indexed_db_root = profile_root.join("indexed-db");
    let opfs_root = profile_root.join("opfs");
    std::fs::create_dir_all(&profile_root).expect("profile test root should be created");

    {
        let manager = crate::new_indexed_db_manager(Some(indexed_db_root.clone()))
            .expect("profile IndexedDB manager should initialize");
        let storage_service = moli_storage_service::StorageService::on_disk(&opfs_root)
            .expect("profile OPFS service should initialize");
        let bucket_store = crate::new_shared_json_storage_bucket_store_with_storage_service(
            &bucket_metadata_path,
            &cache_storage_root,
            &manager,
            storage_service,
        )
        .expect("profile bucket store should initialize");
        let mut vm = new_storage_page_task_executor_test_vm(page_url);
        vm.set_indexed_db_manager(Some(crate::downgrade_indexed_db_manager(&manager)));
        vm.set_storage_bucket_store(bucket_store);

        vm.eval(
            r#"
globalThis.__indexedDbOpfsProfileWrite = "pending";
(async () => {
  const request = request => new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
  const transaction = transaction => new Promise((resolve, reject) => {
    transaction.oncomplete = () => resolve();
    transaction.onabort = transaction.onerror = () => reject(transaction.error);
  });
  const bucket = await navigator.storageBuckets.open("profile-bucket");
  const root = await bucket.getDirectory();
  const file = await root.getFileHandle("profile.txt", { create: true });
  const writer = await file.createWritable();
  await writer.write("before restart");
  await writer.close();

  const open = indexedDB.open("durable-profile-db", 1);
  open.onupgradeneeded = () => open.result.createObjectStore("values");
  const db = await request(open);
  const writeTx = db.transaction("values", "readwrite");
  const writeDone = transaction(writeTx);
  await request(writeTx.objectStore("values").put(file, "handle"));
  await writeDone;
  db.close();
  globalThis.__indexedDbOpfsProfileWrite = "stored";
})().catch(error => {
  globalThis.__indexedDbOpfsProfileWrite =
    `error:${error && error.name}:${error && error.message}`;
});
"#,
        )
        .expect("profile OPFS handle write should schedule");
        assert_eq!(
            vm.eval_after_selected_page_tasks("String(globalThis.__indexedDbOpfsProfileWrite)")
                .expect("profile OPFS handle write should settle"),
            "stored"
        );
    }

    {
        let manager = crate::new_indexed_db_manager(Some(indexed_db_root.clone()))
            .expect("profile IndexedDB manager should reopen");
        let storage_service = moli_storage_service::StorageService::on_disk(&opfs_root)
            .expect("profile OPFS service should reopen");
        let bucket_store = crate::new_shared_json_storage_bucket_store_with_storage_service(
            &bucket_metadata_path,
            &cache_storage_root,
            &manager,
            storage_service,
        )
        .expect("profile bucket store should reopen");
        let mut vm = new_storage_page_task_executor_test_vm(page_url);
        vm.set_indexed_db_manager(Some(crate::downgrade_indexed_db_manager(&manager)));
        vm.set_storage_bucket_store(bucket_store);

        vm.eval(
            r#"
globalThis.__indexedDbOpfsProfileRead = "pending";
(async () => {
  const request = request => new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
  const db = await request(indexedDB.open("durable-profile-db"));
  const file = await request(
    db.transaction("values").objectStore("values").get("handle")
  );
  const bucket = await navigator.storageBuckets.open("profile-bucket");
  const root = await bucket.getDirectory();
  const before = await (await file.getFile()).text();
  const writer = await file.createWritable();
  await writer.write("after restart");
  await writer.close();
  const samePath = await root.getFileHandle("profile.txt");
  globalThis.__indexedDbOpfsProfileRead = JSON.stringify({
    brand: file instanceof FileSystemFileHandle,
    name: file.name,
    before,
    sameEntry: await file.isSameEntry(samePath),
    resolved: await root.resolve(file),
    after: await (await samePath.getFile()).text()
  });
  db.close();
})().catch(error => {
  globalThis.__indexedDbOpfsProfileRead =
    `error:${error && error.name}:${error && error.message}`;
});
"#,
        )
        .expect("profile OPFS handle read should schedule");
        assert_eq!(
            vm.eval_after_selected_page_tasks("String(globalThis.__indexedDbOpfsProfileRead)")
                .expect("profile OPFS handle read should settle"),
            r#"{"brand":true,"name":"profile.txt","before":"before restart","sameEntry":true,"resolved":["profile.txt"],"after":"after restart"}"#
        );
    }

    std::fs::remove_dir_all(&profile_root).expect("profile test root should be removed");
}

#[test]
fn indexed_db_uses_injected_storage_manager() {
    let page_url = "https://indexeddb-explicit-root.test/";
    let origin = "https://indexeddb-explicit-root.test";
    let root_a = indexed_db_test_root("explicit-a");
    let mut vm = new_storage_page_task_executor_test_vm(page_url);
    let manager_a = crate::new_indexed_db_manager(Some(root_a.clone()))
        .expect("page-local indexedDB manager should initialize");
    vm.set_indexed_db_manager(Some(crate::downgrade_indexed_db_manager(&manager_a)));

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbRootResult = "pending";
  const open = indexedDB.open("app", 1);
  open.onerror = () => {
    globalThis.__indexedDbRootResult = `open-error:${open.error && open.error.name}`;
  };
  open.onupgradeneeded = () => {
    open.result.createObjectStore("kv");
  };
  open.onsuccess = () => {
    open.result.close();
    globalThis.__indexedDbRootResult = "ok";
  };
  return "scheduled";
})()
"#,
    )
    .expect("indexeddb explicit-root workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__indexedDbRootResult)")
        .expect("indexeddb explicit-root result should be readable");

    assert_eq!(result, "ok");
    let storage_key = moli_storage_key::MoliStorageKey::first_party_from_url(
        &url::Url::parse(origin).expect("origin should parse"),
        None,
    )
    .serialized_storage_key();
    assert!(
        indexed_db_origin_file(&root_a, &storage_key).exists(),
        "page-local manager should receive the IndexedDB origin file"
    );

    let _ = std::fs::remove_dir_all(root_a);
}

#[tokio::test]
async fn indexed_db_databases_in_cross_origin_child_excludes_top_origin_names() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let (child_url, child_server) = spawn_indexed_db_databases_child_server().await;
    let child_origin = Url::parse(&child_url)
        .expect("child url should parse")
        .origin()
        .ascii_serialization();
    let child_port = Url::parse(&child_url)
        .expect("child url should parse")
        .port()
        .expect("child url should include port");
    let top_port = if child_port == u16::MAX {
        child_port - 1
    } else {
        child_port + 1
    };
    let top_url = format!("http://[::1]:{top_port}/parent.html");
    let root = indexed_db_test_root("databases-cross-origin-child");
    let manager = crate::new_indexed_db_manager(Some(root.clone()))
        .expect("page-local indexedDB manager should initialize");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(&top_url, &loader);
    vm.set_indexed_db_manager(Some(crate::downgrade_indexed_db_manager(&manager)));

    let db_name = "top-origin-db";
    let db_name_literal = serde_json::to_string(db_name).expect("db name should serialize");
    let setup = vm
        .eval(&format!(
            r#"
(() => {{
  globalThis.__topDatabaseReady = "pending";
  const request = indexedDB.open({db_name_literal}, 1);
  request.onupgradeneeded = () => {{
    request.result.createObjectStore("store");
  }};
  request.onerror = () => {{
    globalThis.__topDatabaseReady = `error:${{request.error && request.error.name}}`;
  }};
  request.onsuccess = () => {{
    request.result.close();
    globalThis.__topDatabaseReady = "ok";
  }};
  return "scheduled";
}})()
"#
        ))
        .expect("top origin database setup should evaluate");
    assert_eq!(setup, "scheduled");
    for _ in 0..8 {
        if vm
            .eval("String(globalThis.__topDatabaseReady)")
            .expect("top database state should evaluate")
            == "ok"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("top database open should advance");
    }
    assert_eq!(
        vm.eval("String(globalThis.__topDatabaseReady)")
            .expect("top database final state should evaluate"),
        "ok"
    );

    let child_url_literal = serde_json::to_string(&child_url).expect("child url should serialize");
    let setup = vm
        .eval(&format!(
            r#"
(() => {{
  globalThis.__childDatabaseNames = "pending";
  globalThis.__indexedDbDatabasesChildLoaded = false;
  addEventListener("message", event => {{
    globalThis.__childDatabaseNames = JSON.stringify({{
      origin: event.origin,
      data: JSON.parse(String(event.data))
    }});
  }});
  const frame = document.createElement("iframe");
  frame.src = {child_url_literal};
  frame.onload = () => {{
    globalThis.__indexedDbDatabasesChildLoaded = true;
  }};
  (document.body || document.documentElement || document).appendChild(frame);
  globalThis.__indexedDbDatabasesChildFrame = frame;
  return "queued";
}})()
"#
        ))
        .expect("cross-origin child setup should evaluate");
    assert_eq!(setup, "queued");

    advance_page_task_executor_until_eval_equals(
        &mut vm,
        &loader,
        "String(globalThis.__indexedDbDatabasesChildLoaded)",
        "true",
        "cross-origin IndexedDB child should reach its load event",
    )
    .await;
    let request = child_server
        .await
        .expect("child server task should finish serving helper");
    assert!(
        request.starts_with("GET /indexeddb-databases-child.html "),
        "unexpected child request: {request:?}"
    );

    let child_origin_literal =
        serde_json::to_string(&child_origin).expect("child origin should serialize");
    vm.eval(&format!(
        "__indexedDbDatabasesChildFrame.contentWindow.postMessage({{action: 'delete', name: {db_name_literal}}}, {child_origin_literal})"
    ))
    .expect("delete message to cross-origin child should evaluate");
    for _ in 0..8 {
        if vm
            .eval("String(globalThis.__childDatabaseNames !== 'pending')")
            .expect("child delete response state should evaluate")
            == "true"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("child delete response should advance");
    }
    let result = vm
        .eval("String(globalThis.__childDatabaseNames)")
        .expect("child delete response should evaluate");
    assert_eq!(
        result,
        format!(r#"{{"origin":{child_origin_literal},"data":{{"ok":true,"deleted":true}}}}"#),
        "cross-origin child deleteDatabase continuation must report the child sender origin"
    );

    vm.eval(&format!(
        "globalThis.__childDatabaseNames = 'pending'; __indexedDbDatabasesChildFrame.contentWindow.postMessage({{action: 'get'}}, {child_origin_literal})"
    ))
    .expect("message to cross-origin child should evaluate");
    for _ in 0..8 {
        if vm
            .eval("String(globalThis.__childDatabaseNames !== 'pending')")
            .expect("child database response state should evaluate")
            == "true"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("child database response should advance");
    }

    let result = vm
        .eval("String(globalThis.__childDatabaseNames)")
        .expect("child database names should evaluate");
    assert_ne!(result, "pending", "child did not post database names");
    assert_eq!(
        result,
        format!(r#"{{"origin":{child_origin_literal},"data":{{"ok":true,"names":[]}}}}"#),
        "cross-origin child databases() must not include top-origin databases and must report the child sender origin"
    );

    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn indexed_db_top_factory_ignores_stale_active_child_scope() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let (child_url, child_server) = spawn_indexed_db_origin_isolation_child_server().await;
    let child_port = Url::parse(&child_url)
        .expect("child url should parse")
        .port()
        .expect("child url should include port");
    let top_port = if child_port == u16::MAX {
        child_port - 1
    } else {
        child_port + 1
    };
    let top_url = format!("http://[::1]:{top_port}/parent.html");
    let root = indexed_db_test_root("top-factory-stale-active-child");
    let manager = crate::new_indexed_db_manager(Some(root.clone()))
        .expect("page-local indexedDB manager should initialize");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(&top_url, &loader);
    vm.set_indexed_db_manager(Some(crate::downgrade_indexed_db_manager(&manager)));

    let child_url_literal = serde_json::to_string(&child_url).expect("child url should serialize");
    let setup = vm
        .eval(&format!(
            r#"
(() => {{
  globalThis.__indexedDbOriginIsolationResult = "pending";
  globalThis.__indexedDbOriginIsolationChildLoaded = false;
  const openTopDatabase = name => new Promise((resolve, reject) => {{
    const deleteRequest = indexedDB.deleteDatabase(name);
    deleteRequest.onblocked = () => reject(new Error("blocked-delete"));
    deleteRequest.onerror = () => reject(deleteRequest.error || new Error("delete-error"));
    deleteRequest.onsuccess = () => {{
      const openRequest = indexedDB.open(name, 1);
      openRequest.onblocked = () => reject(new Error("blocked-open"));
      openRequest.onerror = () => reject(openRequest.error || new Error("open-error"));
      openRequest.onupgradeneeded = () => {{
        openRequest.result.createObjectStore("s");
      }};
      openRequest.onsuccess = () => {{
        openRequest.result.close();
        resolve("ok");
      }};
    }};
  }});
  addEventListener("message", async event => {{
    if (!event.data || event.data.kind !== "child-ready") {{
      return;
    }}
    try {{
      globalThis.__indexedDbOriginIsolationResult = await openTopDatabase("shared-origin-lock-db");
    }} catch (error) {{
      globalThis.__indexedDbOriginIsolationResult = `error:${{error && error.message}}`;
    }}
  }});
  const frame = document.createElement("iframe");
  frame.src = {child_url_literal};
  frame.onload = () => {{
    globalThis.__indexedDbOriginIsolationChildLoaded = true;
  }};
  (document.body || document.documentElement || document).appendChild(frame);
  return "queued";
}})()
"#
        ))
        .expect("origin isolation regression setup should evaluate");
    assert_eq!(setup, "queued");

    advance_page_task_executor_until_eval_equals(
        &mut vm,
        &loader,
        "String(globalThis.__indexedDbOriginIsolationChildLoaded)",
        "true",
        "origin-isolation child should reach load through selected Page tasks",
    )
    .await;
    advance_page_task_executor_until_eval_equals(
        &mut vm,
        &loader,
        "String(globalThis.__indexedDbOriginIsolationResult !== 'pending')",
        "true",
        "origin isolation workflow should complete through selected Page tasks",
    )
    .await;
    let request = child_server
        .await
        .expect("child server task should finish serving helper");
    assert!(
        request.starts_with("GET /indexeddb-origin-isolation-child.html "),
        "unexpected child request: {request:?}"
    );

    assert_eq!(
        vm.eval("String(globalThis.__indexedDbOriginIsolationResult)")
            .expect("origin isolation final result should evaluate"),
        "ok",
        "top window IndexedDB operations must stay on the top origin even when child IDB tasks leave an active child scope pending"
    );

    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn indexed_db_blocked_upgrade_result_database_keeps_opener_owner() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let root = indexed_db_test_root("blocked-upgrade-result-owner");
    let manager = crate::new_indexed_db_manager(Some(root.clone()))
        .expect("page-local indexedDB manager should initialize");
    let mut vm = new_broadcast_channel_page_test_vm_with_loader(
        "https://indexeddb-blocked-upgrade-owner.test/",
        &loader,
    );
    vm.set_indexed_db_manager(Some(crate::downgrade_indexed_db_manager(&manager)));

    vm.eval(
        r#"
(() => {
  globalThis.__blockedUpgradeOwnerTopReady = "pending";
  globalThis.__blockedUpgradeOwnerTopVersionChange = "pending";
  globalThis.__blockedUpgradeOwnerTopVersionChangeBc = [];
  const topVersionChangeChannel = new BroadcastChannel("blocked-upgrade-top-versionchange-owner");
  topVersionChangeChannel.onmessage = event => {
    globalThis.__blockedUpgradeOwnerTopVersionChangeBc.push(`${event.data}:${event.origin}`);
  };
  const request = indexedDB.open("blocked-upgrade-owner-db", 1);
  request.onerror = () => {
    globalThis.__blockedUpgradeOwnerTopReady = `error:${request.error && request.error.name}`;
  };
  request.onupgradeneeded = () => {
    request.result.createObjectStore("s");
  };
  request.onsuccess = () => {
    globalThis.__blockedUpgradeOwnerTopDb = request.result;
    globalThis.__blockedUpgradeOwnerTopDb.onversionchange = () => {
      Promise.resolve().then(() => {
        const sender = new BroadcastChannel("blocked-upgrade-top-versionchange-owner");
        sender.postMessage("top-versionchange");
        globalThis.__blockedUpgradeOwnerTopVersionChange = "closed";
        globalThis.__blockedUpgradeOwnerTopDb.close();
      });
    };
    globalThis.__blockedUpgradeOwnerTopReady = "ok";
  };
  return "scheduled";
})()
"#,
    )
    .expect("blocked-upgrade owner top setup should schedule");
    for _ in 0..16 {
        if vm
            .eval("String(globalThis.__blockedUpgradeOwnerTopReady)")
            .expect("top blocked-upgrade owner state should evaluate")
            == "ok"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("top blocked-upgrade owner setup should advance");
    }
    assert_eq!(
        vm.eval("String(globalThis.__blockedUpgradeOwnerTopReady)")
            .expect("top blocked-upgrade owner final state should evaluate"),
        "ok"
    );

    vm.eval(
        r#"
(() => {
  globalThis.__blockedUpgradeOwnerMessages = [];
  addEventListener("message", event => {
    globalThis.__blockedUpgradeOwnerMessages.push({
      kind: event.data && event.data.kind,
      sourceIsChild: event.source === globalThis.__blockedUpgradeOwnerFrame.contentWindow
    });
  });
  const frame = document.createElement("iframe");
  globalThis.__blockedUpgradeOwnerFrame = frame;
  frame.srcdoc = `<!doctype html><meta charset="utf-8"><script>
let childDb = null;
addEventListener("message", event => {
  if (!event.data || event.data.action !== "open-v2")
    return;
  const request = indexedDB.open("blocked-upgrade-owner-db", 2);
  request.onblocked = () => {
    parent.postMessage({ kind: "child-open-v2-blocked" }, "*");
  };
  request.onerror = () => {
    parent.postMessage({ kind: "child-open-v2-error", error: request.error && request.error.name }, "*");
  };
  request.onupgradeneeded = () => {
    if (!request.result.objectStoreNames.contains("s"))
      request.result.createObjectStore("s");
  };
  request.onsuccess = () => {
    childDb = request.result;
    childDb.onversionchange = () => {
      parent.postMessage({ kind: "child-db-versionchange" }, "*");
      childDb.close();
    };
    parent.postMessage({ kind: "child-open-v2-success" }, "*");
  };
});
parent.postMessage({ kind: "child-ready" }, "*");
</` + `script>`;
  (document.body || document.documentElement || document).appendChild(frame);
  return "queued";
})()
"#,
    )
    .expect("blocked-upgrade owner child setup should schedule");

    for _ in 0..8 {
        if vm
            .eval(
                "String(globalThis.__blockedUpgradeOwnerMessages.some(message => message.kind === 'child-ready'))",
            )
            .expect("child-ready state should evaluate")
            == "true"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("blocked-upgrade owner child setup should advance");
    }

    vm.eval(
        r#"
globalThis.__blockedUpgradeOwnerFrame.contentWindow.postMessage({ action: "open-v2" }, "*");
"#,
    )
    .expect("child blocked-upgrade open should post");
    for _ in 0..24 {
        if vm
            .eval(
                "String(globalThis.__blockedUpgradeOwnerMessages.some(message => message.kind === 'child-open-v2-success'))",
            )
            .expect("child open-v2 state should evaluate")
            == "true"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("child open-v2 should advance");
    }
    assert_eq!(
        vm.eval("String(globalThis.__blockedUpgradeOwnerTopVersionChange)")
            .expect("top versionchange state should evaluate"),
        "closed",
        "child upgrade should have unblocked by closing the top connection"
    );
    advance_page_task_executor_until_eval_equals(
        &mut vm,
        &loader,
        "String(globalThis.__blockedUpgradeOwnerTopVersionChangeBc.length > 0)",
        "true",
        "top versionchange BroadcastChannel delivery should advance",
    )
    .await;
    assert_eq!(
        vm.eval("JSON.stringify(globalThis.__blockedUpgradeOwnerTopVersionChangeBc)",)
            .expect("top versionchange BroadcastChannel messages should evaluate"),
        r#"["top-versionchange:https://indexeddb-blocked-upgrade-owner.test"]"#,
        "top-owned versionchange handler must not inherit the child opener owner"
    );

    vm.eval(
        r#"
(() => {
  globalThis.__blockedUpgradeOwnerTopV3 = "pending";
  const request = indexedDB.open("blocked-upgrade-owner-db", 3);
  request.onblocked = () => {
    globalThis.__blockedUpgradeOwnerTopV3 = "blocked";
  };
  request.onerror = () => {
    globalThis.__blockedUpgradeOwnerTopV3 = `error:${request.error && request.error.name}`;
  };
  request.onupgradeneeded = () => {};
  request.onsuccess = () => {
    request.result.close();
    globalThis.__blockedUpgradeOwnerTopV3 = "ok";
  };
  return "scheduled";
})()
"#,
    )
    .expect("top v3 open should schedule");
    for _ in 0..24 {
        if vm
            .eval(
                "String(globalThis.__blockedUpgradeOwnerTopV3 !== 'pending' && globalThis.__blockedUpgradeOwnerMessages.some(message => message.kind === 'child-db-versionchange'))",
            )
            .expect("top v3 and child versionchange state should evaluate")
            == "true"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("top v3 open should advance");
    }

    assert_eq!(
        vm.eval("String(globalThis.__blockedUpgradeOwnerTopV3)")
            .expect("top v3 final state should evaluate"),
        "ok"
    );
    let result = vm
        .eval(
            r#"
JSON.stringify({
  childReady: globalThis.__blockedUpgradeOwnerMessages.some(
    message => message.kind === "child-ready" && message.sourceIsChild
  ),
  childOpen: globalThis.__blockedUpgradeOwnerMessages.some(
    message => message.kind === "child-open-v2-success" && message.sourceIsChild
  ),
  childVersionChange: globalThis.__blockedUpgradeOwnerMessages.some(
    message => message.kind === "child-db-versionchange" && message.sourceIsChild
  ),
  messages: globalThis.__blockedUpgradeOwnerMessages
})
"#,
        )
        .expect("blocked-upgrade owner messages should evaluate");
    assert_eq!(
        result,
        r#"{"childReady":true,"childOpen":true,"childVersionChange":true,"messages":[{"kind":"child-ready","sourceIsChild":true},{"kind":"child-open-v2-success","sourceIsChild":true},{"kind":"child-db-versionchange","sourceIsChild":true}]}"#,
        "database produced by a blocked child opener must keep the child owner for later database events"
    );

    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn indexed_db_continuations_preserve_lightweight_popup_sender() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let root = indexed_db_test_root("databases-lightweight-popup");
    let manager = crate::new_indexed_db_manager(Some(root.clone()))
        .expect("page-local indexedDB manager should initialize");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(
        "https://indexeddb-popup-databases-message.test/",
        &loader,
    );
    vm.set_indexed_db_manager(Some(crate::downgrade_indexed_db_manager(&manager)));

    let setup = vm
        .eval(
            r#"
(() => {
  globalThis.__popupIndexedDbMessages = [];
  onmessage = event => {
    globalThis.__popupIndexedDbMessages.push(JSON.stringify({
      origin: event.origin,
      sourceIsPopup: event.source === globalThis.__indexedDbPopup,
      data: JSON.parse(String(event.data))
    }));
  };
  const popup = open("about:blank#idb-popup");
  globalThis.__indexedDbPopup = popup;
  popup.onmessage = async event => {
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
  };
  popup.postMessage({ action: "delete", name: "popup-owner-db" }, "*");
  return "scheduled";
})()
"#,
        )
        .expect("popup IndexedDB owner workflow should schedule");
    assert_eq!(setup, "scheduled");

    for _ in 0..8 {
        if vm
            .eval("String(globalThis.__popupIndexedDbMessages.length)")
            .expect("popup delete response length should evaluate")
            == "1"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("wait driver should drain popup delete response");
    }
    assert_eq!(
        vm.eval("String(globalThis.__popupIndexedDbMessages[0])")
            .expect("popup delete response should evaluate"),
        r#"{"origin":"https://indexeddb-popup-databases-message.test","sourceIsPopup":true,"data":{"ok":true,"deleted":true}}"#
    );

    vm.eval(
        r#"
globalThis.__popupIndexedDbMessages = [];
globalThis.__indexedDbPopup.postMessage({ action: "get" }, "*");
"#,
    )
    .expect("popup databases message should evaluate");
    for _ in 0..8 {
        if vm
            .eval("String(globalThis.__popupIndexedDbMessages.length)")
            .expect("popup databases response length should evaluate")
            == "1"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("wait driver should drain popup databases response");
    }
    assert_eq!(
        vm.eval("String(globalThis.__popupIndexedDbMessages[0])")
            .expect("popup databases response should evaluate"),
        r#"{"origin":"https://indexeddb-popup-databases-message.test","sourceIsPopup":true,"data":{"ok":true,"names":[]}}"#
    );

    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn indexed_db_continuation_broadcast_channel_stays_in_lightweight_popup_owner() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let root = indexed_db_test_root("databases-popup-broadcast-channel-owner");
    let manager = crate::new_indexed_db_manager(Some(root.clone()))
        .expect("page-local indexedDB manager should initialize");
    let mut vm = new_broadcast_channel_page_test_vm_with_loader(
        "https://indexeddb-popup-broadcast-channel-owner.test/",
        &loader,
    );
    vm.set_indexed_db_manager(Some(crate::downgrade_indexed_db_manager(&manager)));

    let setup = vm
        .eval(
            r#"
(() => {
  globalThis.__popupIndexedDbBroadcastChannelMessages = [];
  const topChannel = new BroadcastChannel("indexeddb-popup-continuation-owner");
  topChannel.onmessage = event => {
    __popupIndexedDbBroadcastChannelMessages.push("top-bc:" + event.data + ":" + event.origin);
  };
  onmessage = event => {
    __popupIndexedDbBroadcastChannelMessages.push("window:" + event.data + ":" + event.origin);
  };

  const popup = open("https://indexeddb-popup-broadcast-channel-child.test/page.html");
  popup.onmessage = async event => {
    if (event.data !== "probe") {
      return;
    }
    try {
      await indexedDB.databases();
      const popupChannel = new BroadcastChannel("indexeddb-popup-continuation-owner");
      popupChannel.postMessage("from-popup-idb-continuation");
      event.source.postMessage("done", event.origin);
    } catch (error) {
      event.source.postMessage("error:" + (error && error.name), event.origin);
    }
  };
  popup.postMessage("probe", "*");
  return "scheduled";
})()
"#,
        )
        .expect("popup IndexedDB BroadcastChannel owner workflow should schedule");
    assert_eq!(setup, "scheduled");

    for _ in 0..16 {
        if vm
            .eval(
                r#"String(globalThis.__popupIndexedDbBroadcastChannelMessages.some(
  message => message.startsWith("window:")
))"#,
            )
            .expect("popup IndexedDB BroadcastChannel completion should evaluate")
            == "true"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("Page task executor should advance popup IndexedDB BroadcastChannel workflow");
    }

    vm.apply_pending_broadcast_channel_delivery_tasks(&loader, 4)
        .await
        .expect("any admitted BroadcastChannel executor tasks should apply");

    assert_eq!(
        vm.eval("JSON.stringify(globalThis.__popupIndexedDbBroadcastChannelMessages)")
            .expect("popup IndexedDB BroadcastChannel messages should evaluate"),
        r#"["window:done:https://indexeddb-popup-broadcast-channel-child.test"]"#
    );

    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn message_port_handler_indexed_db_uses_lightweight_popup_owner() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let root = indexed_db_test_root("message-port-popup-owner");
    let manager = crate::new_indexed_db_manager(Some(root.clone()))
        .expect("page-local indexedDB manager should initialize");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(
        "https://message-port-popup-idb-owner.test/",
        &loader,
    );
    vm.set_indexed_db_manager(Some(crate::downgrade_indexed_db_manager(&manager)));

    let setup = vm
        .eval(
            r#"
(() => {
  globalThis.__messagePortPopupIndexedDbMessages = [];
  const openDb = name => new Promise((resolve, reject) => {
    const deleteRequest = indexedDB.deleteDatabase(name);
    deleteRequest.onblocked = () => reject(new Error("blocked-delete"));
    deleteRequest.onerror = () => reject(deleteRequest.error || new Error("delete-error"));
    deleteRequest.onsuccess = () => {
      const openRequest = indexedDB.open(name, 1);
      openRequest.onblocked = () => reject(new Error("blocked-open"));
      openRequest.onerror = () => reject(openRequest.error || new Error("open-error"));
      openRequest.onupgradeneeded = () => {
        openRequest.result.createObjectStore("s");
      };
      openRequest.onsuccess = () => {
        openRequest.result.close();
        resolve();
      };
    };
  });

  const popup = open("https://message-port-popup-idb-child.test/page.html");
  globalThis.__messagePortPopupIndexedDb = popup;
  onmessage = event => {
    globalThis.__messagePortPopupIndexedDbMessages.push(JSON.stringify({
      origin: event.origin,
      sourceIsPopup: event.source === popup,
      data: event.data
    }));
  };
  popup.onmessage = event => {
    if (event.data !== "setup") {
      return;
    }
    const channel = new MessageChannel();
    channel.port2.onmessage = async () => {
      const popupIndexedDB = indexedDB;
      let response;
      try {
        const databases = await popupIndexedDB.databases();
        response = {
          ok: true,
          names: databases.map(database => database.name).sort()
        };
      } catch (error) {
        response = {
          ok: false,
          error: error && error.name
        };
      }
      event.source.postMessage(response, event.origin);
    };
    channel.port1.postMessage("probe");
  };
  openDb("top-owner-db")
    .then(() => popup.postMessage("setup", "*"))
    .catch(error => {
      __messagePortPopupIndexedDbMessages.push("setup-error:" + (error && error.name));
    });
  return "scheduled";
})()
"#,
        )
        .expect("popup MessagePort IndexedDB owner workflow should schedule");
    assert_eq!(setup, "scheduled");

    for _ in 0..16 {
        if vm
            .eval("String(globalThis.__messagePortPopupIndexedDbMessages.length)")
            .expect("popup MessagePort IndexedDB response length should evaluate")
            == "1"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("popup MessagePort IndexedDB workflow should advance");
    }

    assert_eq!(
        vm.eval("String(globalThis.__messagePortPopupIndexedDbMessages[0])")
            .expect("popup MessagePort IndexedDB response should evaluate"),
        r#"{"origin":"https://message-port-popup-idb-child.test","sourceIsPopup":true,"data":{"ok":true,"names":[]}}"#
    );

    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn indexed_db_same_origin_popup_databases_share_top_level_owner() {
    let (popup_url, server) = spawn_indexed_db_databases_child_server().await;
    let popup_url = Url::parse(&popup_url).expect("popup URL should parse");
    let top_url = popup_url
        .join("/indexeddb-popup-parent.html")
        .expect("top URL should parse");
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let root = indexed_db_test_root("same-origin-popup-databases");
    let manager = crate::new_indexed_db_manager(Some(root.clone()))
        .expect("page-local indexedDB manager should initialize");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(top_url.as_str(), &loader);
    vm.set_indexed_db_manager(Some(crate::downgrade_indexed_db_manager(&manager)));

    vm.eval(
        r#"
(() => {
  globalThis.__indexedDbSameOriginDatabaseReady = "pending";
  const deleteRequest = indexedDB.deleteDatabase("shared-popup-owner-db");
  deleteRequest.onerror = () => {
    globalThis.__indexedDbSameOriginDatabaseReady = `delete-error:${deleteRequest.error && deleteRequest.error.name}`;
  };
  deleteRequest.onsuccess = () => {
    const openRequest = indexedDB.open("shared-popup-owner-db", 1);
    openRequest.onerror = () => {
      globalThis.__indexedDbSameOriginDatabaseReady = `open-error:${openRequest.error && openRequest.error.name}`;
    };
    openRequest.onupgradeneeded = () => {
      openRequest.result.createObjectStore("s");
    };
    openRequest.onsuccess = () => {
      openRequest.result.close();
      globalThis.__indexedDbSameOriginDatabaseReady = "ready";
    };
  };
  return "scheduled";
})()
"#,
    )
    .expect("same-origin popup IndexedDB setup should schedule");
    for _ in 0..16 {
        if vm
            .eval("String(globalThis.__indexedDbSameOriginDatabaseReady)")
            .expect("same-origin popup database setup state should evaluate")
            == "ready"
        {
            break;
        }
        wait_for_one_selected_page_task_executor_test_turn(&mut vm, &loader)
            .await
            .expect("same-origin popup database setup should advance");
    }
    assert_eq!(
        vm.eval("String(globalThis.__indexedDbSameOriginDatabaseReady)")
            .expect("same-origin popup database setup result should evaluate"),
        "ready"
    );

    let popup_url_literal =
        serde_json::to_string(popup_url.as_str()).expect("popup URL should serialize");
    let setup = vm
        .eval(&format!(
            r#"
(() => {{
  globalThis.__indexedDbSameOriginPopupResult = "pending";
  let resolvePopupReady;
  const popupReady = new Promise(resolve => {{ resolvePopupReady = resolve; }});
  onmessage = event => {{
    if (event.data === "ready") {{
      resolvePopupReady();
      return;
    }}
    globalThis.__indexedDbSameOriginPopupResult = JSON.stringify({{
      origin: event.origin,
      sourceIsPopup: event.source === globalThis.__indexedDbSameOriginPopup,
      popupClosed: globalThis.__indexedDbSameOriginPopup.closed,
      data: JSON.parse(String(event.data))
    }});
  }};
  const popup = open({popup_url_literal}, "_blank");
  globalThis.__indexedDbSameOriginPopup = popup;
  popupReady.then(() => {{
    popup.postMessage({{ action: "get" }}, "*");
  }});
  return "scheduled";
}})()
"#
        ))
        .expect("same-origin popup IndexedDB workflow should schedule");
    assert_eq!(setup, "scheduled");

    advance_page_task_executor_until_eval_equals(
        &mut vm,
        &loader,
        "String(globalThis.__indexedDbSameOriginPopupResult !== 'pending')",
        "true",
        "same-origin popup IndexedDB workflow should complete through selected Page tasks",
    )
    .await;
    let request = server
        .await
        .expect("popup server should finish serving helper");
    assert!(
        request.starts_with("GET /indexeddb-databases-child.html "),
        "unexpected popup request: {request:?}"
    );

    let expected_origin =
        serde_json::to_string(&origin_ascii_serialization(&top_url)).expect("origin should encode");
    assert_eq!(
        vm.eval("String(globalThis.__indexedDbSameOriginPopupResult)")
            .expect("same-origin popup databases result should evaluate"),
        format!(
            r#"{{"origin":{expected_origin},"sourceIsPopup":true,"popupClosed":true,"data":{{"ok":true,"names":["shared-popup-owner-db"]}}}}"#
        )
    );

    let _ = std::fs::remove_dir_all(root);
}

#[tokio::test]
async fn indexed_db_child_reply_does_not_leak_child_scope_to_top_continuation() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let root = indexed_db_test_root("child-reply-top-continuation");
    let manager = crate::new_indexed_db_manager(Some(root.clone()))
        .expect("page-local indexedDB manager should initialize");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(
        "https://indexeddb-child-reply-continuation.test/",
        &loader,
    );
    vm.set_indexed_db_manager(Some(crate::downgrade_indexed_db_manager(&manager)));

    let setup = vm
        .eval(
            r#"
(() => {
  globalThis.__childReplyScopeResult = "pending";
  function helperHtml(kind) {
    return `
      <!doctype html>
      <script>
        parent.postMessage({ kind: "ready", helper: ${JSON.stringify(kind)} }, "*");
        addEventListener("message", async event => {
          if (${JSON.stringify(kind)} === "first") {
            await indexedDB.databases();
            event.source.postMessage({ kind: "first-done" }, "*");
            return;
          }
          parent.postMessage({
            kind: "second-done",
            sourceIsNull: event.source === null,
            sourceIsTop: event.source === top
          }, "*");
        });
      <\/script>`;
  }
  async function appendHelper(kind) {
    const ready = new Promise(resolve => {
      const listener = event => {
        if (event.data && event.data.kind === "ready" && event.data.helper === kind) {
          removeEventListener("message", listener);
          resolve();
        }
      };
      addEventListener("message", listener);
    });
    const frame = document.createElement("iframe");
    frame.srcdoc = helperHtml(kind);
    (document.body || document.documentElement || document).appendChild(frame);
    await ready;
    return frame;
  }
  async function roundTrip(frame, payload) {
    const message = new Promise(resolve => {
      addEventListener("message", event => resolve(event.data), { once: true });
    });
    frame.contentWindow.postMessage(payload, "*");
    return await message;
  }
  (async () => {
    const first = await appendHelper("first");
    const firstReply = await roundTrip(first, { step: 1 });
    first.remove();

    const second = await appendHelper("second");
    const secondReply = await roundTrip(second, { step: 2 });
    __childReplyScopeResult = JSON.stringify({ firstReply, secondReply });
  })().catch(error => {
    __childReplyScopeResult = `error:${error && error.name}:${error && error.message}`;
  });
  return "scheduled";
})()
"#,
        )
        .expect("child reply continuation setup should evaluate");
    assert_eq!(setup, "scheduled");

    advance_page_task_executor_until_eval_equals(
        &mut vm,
        &loader,
        "String(globalThis.__childReplyScopeResult !== 'pending')",
        "true",
        "child IndexedDB reply continuation",
    )
    .await;

    let result = vm
        .eval("String(globalThis.__childReplyScopeResult)")
        .expect("child reply continuation result should evaluate");
    assert_eq!(
        result,
        r#"{"firstReply":{"kind":"first-done"},"secondReply":{"kind":"second-done","sourceIsNull":false,"sourceIsTop":true}}"#
    );

    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn global_cache_storage_normalizes_request_info_urls() {
    let mut vm =
        new_storage_page_task_executor_test_vm("https://cache-request-info.test/app/index.html");

    vm.eval(
        r#"
globalThis.__cacheRequestInfoResult = "pending";
(async () => {
  await caches.delete("request-info");
  const cache = await caches.open("request-info");

  await cache.put(new Request("/root.txt"), new Response("request-key"));
  const requestPutStringMatch = await (await cache.match("/root.txt")).text();

  await cache.put("relative.txt", new Response("string-key"));
  const stringPutRequestMatch =
    await (await cache.match(new Request("relative.txt"))).text();

  await caches.delete("fragment-info");
  const fragmentCache = await caches.open("fragment-info");
  await fragmentCache.put(
    "/app/fragment.txt#put-fragment",
    new Response("fragment-key")
  );
  const fragmentKeys = await fragmentCache.keys();
  const fragmentMatch = await (
    await fragmentCache.match("/app/fragment.txt#match-fragment")
  ).text();
  const fragmentDeleted = await fragmentCache.delete(
    new Request("/app/fragment.txt#delete-fragment")
  );
  const fragmentDeleteMissing = await fragmentCache.delete(
    "/app/fragment.txt#missing-fragment"
  );

  return {
    requestPutStringMatch,
    stringPutRequestMatch,
    missing: typeof await cache.match("/missing.txt"),
    keysLength: fragmentCache.keys.length,
    deleteLength: fragmentCache.delete.length,
    fragmentKeyIsRequest: fragmentKeys[0] instanceof Request,
    fragmentKeys: fragmentKeys.map(request => request.url),
    fragmentMatch,
    fragmentDeleted,
    fragmentDeleteMissing,
    fragmentKeysAfterDelete: (await fragmentCache.keys()).length
  };
})().then(
  value => { globalThis.__cacheRequestInfoResult = JSON.stringify(value); },
  error => {
    globalThis.__cacheRequestInfoResult =
      `error:${error && error.name}:${error && error.message}`;
  }
);
"scheduled"
        "#,
    )
    .expect("global CacheStorage RequestInfo workflow should schedule");

    let result = vm
        .eval_after_selected_page_tasks("String(globalThis.__cacheRequestInfoResult)")
        .expect("global CacheStorage RequestInfo result should be readable");

    assert_eq!(
        result,
        r#"{"requestPutStringMatch":"request-key","stringPutRequestMatch":"string-key","missing":"undefined","keysLength":0,"deleteLength":1,"fragmentKeyIsRequest":true,"fragmentKeys":["https://cache-request-info.test/app/fragment.txt#put-fragment"],"fragmentMatch":"fragment-key","fragmentDeleted":true,"fragmentDeleteMissing":false,"fragmentKeysAfterDelete":0}"#
    );
}

