// IDBObjectStore.name / IDBIndex.name 的写入：版本升级事务内改名、冲突、事务外报错、回滚。
self.TESTS = (() => {
  const err = f => { try { const v = f(); return v === undefined ? 'ok' : String(v); } catch (e) { return `${e.name}: ${e.message}`; } };
  const open = (n, v, up) => new Promise((r, j) => { const q = indexedDB.open(n, v); q.onupgradeneeded = e => up?.(q.result, q.transaction, e); q.onsuccess = () => r(q.result); q.onerror = () => { q.error ? j(q.error) : j(new Error('?')); }; });
  const names = s => [...s].join();
  return [
    ['描述符', () => [IDBObjectStore, IDBIndex].map(C => { const d = Object.getOwnPropertyDescriptor(C.prototype, 'name'); return [d.get?.name, d.set?.name, d.set?.length, d.enumerable, d.configurable, err(() => d.set.call({}, 'x')), err(() => d.set.call(C.prototype, 'x'))].join(); })],
    ['改名流程', async () => {
      const out = []; indexedDB.deleteDatabase('rn');
      let db = await open('rn', 1, (d, tx) => {
        const s = d.createObjectStore('a', { keyPath: 'k' }), i = s.createIndex('i', 'v'); d.createObjectStore('b'); s.createIndex('j', 'w'); s.put({ k: 1, v: 2 });
        s.name = 'c'; out.push(s.name, names(d.objectStoreNames), names(tx.objectStoreNames), tx.objectStore('c') === s, err(() => tx.objectStore('a')));
        out.push(err(() => { s.name = 'b'; }), s.name, err(() => { s.name = 'c'; }));
        i.name = 'n'; out.push(i.name, names(s.indexNames), s.index('n') === i, err(() => s.index('i')), err(() => { i.name = 'j'; }), i.name);
        s.name = 5; out.push(s.name, typeof s.name); s.name = null; out.push(s.name); s.name = 'c'; out.push(err(() => { s.name = Symbol(); })); out.push(err(() => { s.name = { toString() { throw new RangeError('t'); } }; }));
        const x = d.createObjectStore('del'); d.deleteObjectStore('del'); out.push(err(() => { x.name = 'q'; }), x.name); s.createIndex('di', 'z'); const di = s.index('di'); s.deleteIndex('di'); out.push(err(() => { di.name = 'q'; }), di.name);
      });
      out.push(names(db.objectStoreNames)); const t = db.transaction('c'), s = t.objectStore('c'); out.push(err(() => { s.name = 'z'; }), err(() => { s.index('n').name = 'z'; }), names(s.indexNames));
      out.push(await new Promise(r => { const q = s.index('n').get(2); q.onsuccess = () => r(JSON.stringify(q.result)); })); await new Promise(r => setTimeout(r, 20)); out.push(err(() => { s.name = 'z'; })); db.close();
      let hold; try { await open('rn', 2, (d, tx) => { hold = tx.objectStore('c'); const i = hold.index('n'); hold.name = 'zz'; i.name = 'ii'; out.push(names(d.objectStoreNames)); tx.abort(); out.push(hold.name, i.name, names(d.objectStoreNames), names(hold.indexNames)); tx.onabort = () => out.push('abort', hold.name, i.name); }); } catch (e) { out.push(e.name); }
      db = await open('rn'); out.push(db.version, names(db.objectStoreNames), names(db.transaction('c').objectStore('c').indexNames)); db.close();
      db = await open('rn', 3, (d, tx) => { const s = tx.objectStore('c'); s.name = 'final'; tx.oncomplete = () => out.push('done', err(() => { s.name = 'x'; })); }); out.push(names(db.objectStoreNames)); db.close(); db = await open('rn'); out.push(names(db.objectStoreNames), names(db.transaction('final').objectStore('final').indexNames)); db.close(); indexedDB.deleteDatabase('rn'); return out;
    }],
  ];
})();
