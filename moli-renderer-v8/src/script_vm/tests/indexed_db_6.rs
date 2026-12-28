/// 升级事务取消后，库版本、仓库与索引名单同步恢复，新建的对象算已删除；期望结果来自 Chrome 156。
#[test]
fn aborted_upgrade_restores_schema_and_pending_requests_throw() {
    let mut vm = new_storage_page_task_executor_test_vm("https://idb-upgrade-abort.test/");
    vm.eval(
        r#"
        globalThis.out = [];
        (async () => {
            const read = run => { try { return String(run()); } catch (error) { return error.name + ': ' + error.message; } };
            const names = list => '[' + [...list].join() + ']';
            const open = (version, upgrade) => new Promise((resolve, reject) => {
                const request = indexedDB.open('rollback', version);
                if (version === 3) out.push(read(() => request.result), read(() => request.error));
                request.onupgradeneeded = () => upgrade(request.result, request.transaction, request);
                request.onsuccess = () => resolve(request.result);
                request.onerror = () => reject(request.error);
            });
            const first = await open(3, db => { const store = db.createObjectStore('a', { keyPath: 'k' }); store.createIndex('i', 'v'); store.createIndex('i2', 'v'); db.createObjectStore('b'); });
            first.close();
            let show;
            await open(7, (db, tx, request) => {
                const a = tx.objectStore('a'), i = a.index('i'), i2 = a.index('i2'), b = tx.objectStore('b'), c = db.createObjectStore('c'), ci = c.createIndex('ci', 'x'), added = a.createIndex('new', 'z');
                a.name = 'a1'; i.name = 'i1'; added.name = 'new1'; a.deleteIndex('i2'); db.deleteObjectStore('b'); c.name = 'c1'; ci.name = 'ci1';
                show = () => [db.version, names(db.objectStoreNames), names(tx.objectStoreNames), a.name, names(a.indexNames), i.name, i2.name, b.name, c.name, names(c.indexNames), ci.name, added.name].join(' ');
                out.push(request.readyState, show());
                tx.abort();
                out.push(show(), read(() => c.get(1)), read(() => b.get(1)), read(() => i2.get(1)), read(() => added.get(1)));
            }).catch(error => out.push(error.name));
            out.push(show());
        })().then(() => out.push('完'), error => out.push('失败 ' + error));
        "#,
    )
    .expect("升级回滚脚本应可执行");
    let restored = "3 [a,b] [a,b] a [i,i2] i i2 b c1 [] ci1 new1";
    let pending = |name: &str| format!("InvalidStateError: Failed to read the '{name}' property from 'IDBRequest': The request has not finished.");
    let expected = [
        pending("result"),
        pending("error"),
        "done".to_owned(),
        "7 [a1,c1] [a1,c1] a1 [i1,new1] i1 i2 b c1 [ci1] ci1 new1".to_owned(),
        restored.to_owned(),
        "InvalidStateError: Failed to execute 'get' on 'IDBObjectStore': The object store has been deleted.".to_owned(),
        "TransactionInactiveError: Failed to execute 'get' on 'IDBObjectStore': The transaction has finished.".to_owned(),
        "TransactionInactiveError: Failed to execute 'get' on 'IDBIndex': The transaction has finished.".to_owned(),
        "InvalidStateError: Failed to execute 'get' on 'IDBIndex': The index or its object store has been deleted.".to_owned(),
        "AbortError".to_owned(),
        restored.to_owned(),
        "完".to_owned(),
    ];
    assert_eq!(vm.eval_after_selected_page_tasks("out.join('\\n')").expect("结果应可读取"), expected.join("\n"));
}

/// 读写事务交叉时已提交的写入不丢；`close()` 后的升级等旧连接的事务结束；期望结果来自 Chrome 156。
#[test]
fn overlapping_transactions_keep_writes_and_close_waits_for_them() {
    let mut vm = new_storage_page_task_executor_test_vm("https://idb-overlap.test/");
    vm.eval(
        r#"
        globalThis.out = [];
        (async () => {
            const value = request => new Promise((resolve, reject) => { request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
            const done = tx => new Promise(resolve => { tx.oncomplete = resolve; });
            const open = (version, upgrade) => new Promise((resolve, reject) => {
                const request = indexedDB.open('overlap', version);
                request.onupgradeneeded = () => upgrade(request.result, request.transaction);
                request.onsuccess = () => resolve(request.result);
                request.onerror = () => reject(request.error);
            });
            const db = await open(1, db => { db.createObjectStore('a'); db.createObjectStore('b'); });
            const read = db.transaction('a'), write = db.transaction('b', 'readwrite');
            let turns = 0;
            const spin = () => { if (turns++ < 12) read.objectStore('a').get(1).onsuccess = spin; };
            spin();
            write.objectStore('b').put('新', 1);
            await Promise.all([done(read), done(write)]);
            out.push(await value(db.transaction('b').objectStore('b').get(1)));

            const last = db.transaction('a', 'readwrite'), store = last.objectStore('a');
            last.oncomplete = () => out.push('写完');
            let count = 0;
            const fill = () => { if (count++ < 6) store.put(count, count).onsuccess = fill; };
            fill();
            db.close();
            const next = await open(2, (db, tx) => { out.push('升级'); tx.objectStore('a').name = 'z'; });
            out.push([...next.objectStoreNames].join(), await value(next.transaction('z').objectStore('z').count()));
        })().then(() => out.push('完'), error => out.push('失败 ' + error));
        "#,
    )
    .expect("事务交叉脚本应可执行");
    assert_eq!(vm.eval_after_selected_page_tasks("out.join('|')").expect("结果应可读取"), "新|写完|升级|b,z|6|完");
}
