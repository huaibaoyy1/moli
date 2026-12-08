# Huaibao 定时器方法手册

返回[总手册](HUAIBAO_CONTROLS.md)；完整Node启动、`page`及本地fixture见[公共启动手册](HUAIBAO_QUICKSTART.md)。Node块放在公共启动器的`try`内或由示例运行器执行。每例使用新Page，自己创建、清理timer和测试变量；不要依赖前一例的ID。

页面入口`huaibao.timers`全部同步；合法Node `page.huaibao.timers`调用返回Promise，须await。SDK对非法JSON入参的校验可能在返回Promise前同步抛错；已送入原生的错误通过Promise拒绝，统一用`try { await ... } catch`处理。控制对象是当前调用Window Realm的用户`setTimeout/setInterval`记录，不包括内部生命周期任务，也不会自动扫描其他iframe/Worker的timer。S153起Worker脚本不公开huaibao；其自身控制器经[Window宿主入口](HUAIBAO_WORKERS.md#workers-controltimers)选择精确Worker后操作，不能把同一数字ID当成跨Realm权限。

Page虚拟时钟共享与timer控制作用域不同：`clock.advance()`推进同Page各参与者的时间；`timers.pauseAll()`只暂停当前Realm。暂停保留“还剩多久”，暂停期间不补跑；恢复后先等剩余延迟，之后interval按周期继续。100ms interval剩30ms时暂停4秒，恢复后再过30ms执行第一次，而不是补40次。

清除/暂停不抢占已经在执行的JS函数。回调内部对自己操作时控制其后续轮次，不能倒销本次副作用。回调异常和重入仍按原调度机制处理。

单ID方法原生先做Number转换，再要求有限整数`1..4294967295`，没有默认ID。数字字符串可转换，建议直接使用注册返回的数值；`null/false`变0而被拒绝，`true`变1但可能误操作ID1，不应这样调用。Node还先经过SDK有限JSON值校验，不接收undefined、循环、Symbol、BigInt或自定义转换对象。所有方法不可构造。

批量方法会影响当前Realm的全部用户timer。下列“返回2”的预期以独立fixture中只有例子创建的两项为前提；业务页面有其他timer时数量会增加。示例通过[clock](HUAIBAO_CLOCK.md)冻结和推进确定时序，不真实sleep等待。

<a id="timers-list"></a>
## timers.list

**签名**：页面`huaibao.timers.list()`；Node`await page.huaibao.timers.list()`。

**参数**：无参数，没有跨Realm/按类型过滤参数，多余实参不使用。

**返回**：页面同步数组，Node为数组Promise；每项`{id:number, interval:boolean, paused:boolean, remainingMs:number}`，按ID升序。`interval=false`表示一次性timeout；暂停项的remainingMs保持剩余延迟。快照不携带callback，不是可修改的内部记录；修改数组不会控制timer。运行中回调可出现在快照中，不能据此认为可中止它。

**作用域与顺序**：只读取当前Realm用户timer；同一个ID失效后应重新读取，不靠旧快照猜测活性。它不暂停timer，真实运行时remainingMs可能在两次调用间下降。

**错误**：timer owner/Realm不可用时抛`TypeError`；Node为拒绝Promise。空数组是正常结果。

**页面**：先冻结保证两项不会在检查前到期，finally分别清除。

<!-- huaibao-example:timers.list:page -->
```js
await (async () => {
  huaibao.clock.freeze();
  const ids = [];
  try {
    ids.push(setTimeout(() => {}, 200), setInterval(() => {}, 100));
    const rows = huaibao.timers.list().filter(timer => ids.includes(timer.id));
    return { count: rows.length, bothRunning: rows.every(timer => !timer.paused),
      hasTimeout: rows.some(timer => !timer.interval),
      hasInterval: rows.some(timer => timer.interval),
      allRemainingPositive: rows.every(timer => timer.remainingMs > 0) };
  } finally {
    for (const id of ids) huaibao.timers.clear(id);
    huaibao.clock.resume();
  }
})();
```

**Node**：注册仍在页面进行，列表通过SDK返回JSON。

<!-- huaibao-example:timers.list:node -->
```js
await (async () => {
  await page.huaibao.clock.freeze();
  let ids = [];
  try {
    ids = await page.evaluate('[setTimeout(() => {}, 200), setInterval(() => {}, 100)]');
    const rows = (await page.huaibao.timers.list()).filter(timer => ids.includes(timer.id));
    return { count: rows.length, bothRunning: rows.every(timer => !timer.paused),
      hasTimeout: rows.some(timer => !timer.interval),
      hasInterval: rows.some(timer => timer.interval),
      allRemainingPositive: rows.every(timer => timer.remainingMs > 0) };
  } finally {
    for (const id of ids) await page.huaibao.timers.clear(id);
    await page.huaibao.clock.resume();
  }
})();
```

**预期**：`count:2`，其余四字段均`true`；清理只针对本例ID，不对其他Realm产生影响。

<a id="timers-pause"></a>
## timers.pause

**签名**：页面`huaibao.timers.pause(id)`；Node`await page.huaibao.timers.pause(id)`。

**参数**：必需timer ID，按上方Number转换后验证为1..4294967295整数。支持timeout和interval；不是回调函数、选择器或全局线程ID。

**返回**：页面同步布尔值，Node为布尔Promise；从活动变暂停返回`true`，已暂停、已清除、已结束或不属于当前Realm的有效数字ID返回`false`。

**作用域与顺序**：暂停时保存到下次执行的剩余延迟，不重置为完整周期，也不丢失callback。已在执行的回调不被抢占，暂停影响之后调度；暂停期间推进页面时间不会让它补跑。

**错误**：非法数字/范围/转换失败，owner或Realm不可用时抛错，通常`TypeError`；“找不到有效ID”是`false`，不是异常。要恢复用`timers.resume(id)`，不要误用`clock.resume()`来恢复该timer。

**页面**：300ms周期已过100ms，暂停后推进4秒仍不执行，剩余约200ms。

<!-- huaibao-example:timers.pause:page -->
```js
await (async () => {
  huaibao.clock.freeze();
  let id, calls = 0;
  try {
    id = setInterval(() => { calls++; }, 300);
    await huaibao.clock.advance(100);
    const changed = huaibao.timers.pause(id);
    const repeated = huaibao.timers.pause(id);
    await huaibao.clock.advance(4000);
    const timer = huaibao.timers.list().find(timer => timer.id === id);
    return { changed, repeated, calls, paused: timer.paused, remainingMs: timer.remainingMs };
  } finally {
    if (id !== undefined) huaibao.timers.clear(id);
    huaibao.clock.resume();
  }
})();
```

**Node**：页面计数最后删除；暂停和推进操作都await。

<!-- huaibao-example:timers.pause:node -->
```js
await (async () => {
  await page.huaibao.clock.freeze();
  let id;
  try {
    id = await page.evaluate('(() => { globalThis.manualTimerCalls = 0; return setInterval(() => { manualTimerCalls++; }, 300); })()');
    await page.huaibao.clock.advance(100);
    const changed = await page.huaibao.timers.pause(id);
    const repeated = await page.huaibao.timers.pause(id);
    await page.huaibao.clock.advance(4000);
    const timer = (await page.huaibao.timers.list()).find(timer => timer.id === id);
    return { changed, repeated, calls: await page.evaluate('manualTimerCalls'),
      paused: timer.paused, remainingMs: timer.remainingMs };
  } finally {
    if (id !== undefined) await page.huaibao.timers.clear(id);
    await page.evaluate('delete globalThis.manualTimerCalls');
    await page.huaibao.clock.resume();
  }
})();
```

**预期**：`changed:true,repeated:false,calls:0,paused:true,remainingMs`约200。finally清除该timer，而不是让暂停项一直保存。

<a id="timers-resume"></a>
## timers.resume

**签名**：页面`huaibao.timers.resume(id)`；Node`await page.huaibao.timers.resume(id)`。

**参数**：必需timer ID，先Number转换，再验证有限正uint32整数；应是当前Realm仍暂停的项。

**返回**：页面同步布尔值，Node为布尔Promise；暂停变活动返回`true`，已活动/已清除/已结束/不属于当前Realm返回`false`。它不恢复整个Page时钟。

**作用域与顺序**：从恢复的逻辑时刻再等保存的剩余延迟，之后interval按原周期继续，暂停期间不catch up。剩余为0时代表已到期，可在后续调度机会执行，不是函数内强行重入callback。

**错误**：ID转换或范围无效、owner/Realm不可用时抛错；有效但未暂停返回`false`。清除后不能用此方法找回callback。

**页面**：100ms周期剩30ms时暂停4秒，恢复后29ms仍0次，再1ms才到期。

<!-- huaibao-example:timers.resume:page -->
```js
await (async () => {
  huaibao.clock.freeze();
  let id, calls = 0;
  try {
    id = setInterval(() => { calls++; }, 100);
    await huaibao.clock.advance(70);
    huaibao.timers.pause(id);
    await huaibao.clock.advance(4000);
    const changed = huaibao.timers.resume(id);
    const repeated = huaibao.timers.resume(id);
    await huaibao.clock.advance(29);
    const beforeDue = calls;
    await huaibao.clock.advance(1);
    return { changed, repeated, beforeDue, afterDue: calls };
  } finally {
    if (id !== undefined) huaibao.timers.clear(id);
    huaibao.clock.resume();
  }
})();
```

**Node**：宿主操作的是同一Page的timer ID，实例callback仍留在页面。

<!-- huaibao-example:timers.resume:node -->
```js
await (async () => {
  await page.huaibao.clock.freeze();
  let id;
  try {
    id = await page.evaluate('(() => { globalThis.manualTimerCalls = 0; return setInterval(() => { manualTimerCalls++; }, 100); })()');
    await page.huaibao.clock.advance(70);
    await page.huaibao.timers.pause(id);
    await page.huaibao.clock.advance(4000);
    const changed = await page.huaibao.timers.resume(id);
    const repeated = await page.huaibao.timers.resume(id);
    await page.huaibao.clock.advance(29);
    const beforeDue = await page.evaluate('manualTimerCalls');
    await page.huaibao.clock.advance(1);
    return { changed, repeated, beforeDue, afterDue: await page.evaluate('manualTimerCalls') };
  } finally {
    if (id !== undefined) await page.huaibao.timers.clear(id);
    await page.evaluate('delete globalThis.manualTimerCalls');
    await page.huaibao.clock.resume();
  }
})();
```

**预期**：`{changed:true,repeated:false,beforeDue:0,afterDue:1}`；没有补跑暂停的4秒，finally清理并恢复Page时钟。

<a id="timers-clear"></a>
## timers.clear

**签名**：页面`huaibao.timers.clear(id)`；Node`await page.huaibao.timers.clear(id)`。

**参数**：必需timer ID，Number转换后要求有限整数1..4294967295；同一方法可清除timeout和interval，也可清除已暂停项。

**返回**：页面同步布尔值，Node为布尔Promise；取消现有项返回`true`，再次清除/已结束/其他Realm有效ID返回`false`。

**作用域与顺序**：永久移除记录并释放待执行payload；无法resume。回调已在执行时，不抢占本次JS，仅阻止后续轮次或重新排入；不回滚副作用。

**错误**：非法ID或owner/Realm不可用会抛错；不存在的合法ID正常返回`false`。清除后若仍需任务，重新调用setTimeout/setInterval取得新ID。

**页面**：清除一次性timer，再推进过原期限也不执行。

<!-- huaibao-example:timers.clear:page -->
```js
await (async () => {
  huaibao.clock.freeze();
  let id, calls = 0;
  try {
    id = setTimeout(() => { calls++; }, 100);
    const changed = huaibao.timers.clear(id);
    const repeated = huaibao.timers.clear(id);
    await huaibao.clock.advance(200);
    return { changed, repeated, calls };
  } finally {
    if (id !== undefined) huaibao.timers.clear(id);
    huaibao.clock.resume();
  }
})();
```

**Node**：清理返回false可以正常忽略，不当作失败重试。

<!-- huaibao-example:timers.clear:node -->
```js
await (async () => {
  await page.huaibao.clock.freeze();
  let id;
  try {
    id = await page.evaluate('(() => { globalThis.manualTimerCalls = 0; return setTimeout(() => { manualTimerCalls++; }, 100); })()');
    const changed = await page.huaibao.timers.clear(id);
    const repeated = await page.huaibao.timers.clear(id);
    await page.huaibao.clock.advance(200);
    return { changed, repeated, calls: await page.evaluate('manualTimerCalls') };
  } finally {
    if (id !== undefined) await page.huaibao.timers.clear(id);
    await page.evaluate('delete globalThis.manualTimerCalls');
    await page.huaibao.clock.resume();
  }
})();
```

**预期**：`{changed:true,repeated:false,calls:0}`；最后没有timer或计数全局变量残留。

<a id="timers-pauseall"></a>
## timers.pauseAll

**签名**：页面`huaibao.timers.pauseAll()`；Node`await page.huaibao.timers.pauseAll()`。

**参数**：无参数，当前实现忽略多余实参；不能传iframe ID来扩展作用域。

**返回**：页面同步非负数量，Node为数量Promise；只统计本次成功从活动变暂停的项，已经暂停项不重复计数。

**作用域与顺序**：批量保存当前Realm每个用户timer的剩余延迟，不影响其他Realm或内部调度；不是全Page暂停按钮。业务页面使用前确认是否允许暂停它的全部用户timer。

**错误**：owner/Realm不可用时抛`TypeError`，Node拒绝；没有可暂停项时返回0。暂停不会取消正在运行的JS。

**页面**：独立fixture创建两项后全部暂停，finally只清本例ID。

<!-- huaibao-example:timers.pauseAll:page -->
```js
await (async () => {
  huaibao.clock.freeze();
  const ids = []; let calls = 0;
  try {
    ids.push(setTimeout(() => { calls++; }, 100), setInterval(() => { calls++; }, 100));
    const changed = huaibao.timers.pauseAll();
    const repeated = huaibao.timers.pauseAll();
    await huaibao.clock.advance(500);
    return { changed, repeated, calls };
  } finally {
    for (const id of ids) huaibao.timers.clear(id);
    huaibao.clock.resume();
  }
})();
```

**Node**：批量控制仍在页面原生timer层执行，不是Node的setInterval。

<!-- huaibao-example:timers.pauseAll:node -->
```js
await (async () => {
  await page.huaibao.clock.freeze();
  let ids = [];
  try {
    ids = await page.evaluate('(() => { globalThis.manualTimerCalls = 0; return [setTimeout(() => { manualTimerCalls++; }, 100), setInterval(() => { manualTimerCalls++; }, 100)]; })()');
    const changed = await page.huaibao.timers.pauseAll();
    const repeated = await page.huaibao.timers.pauseAll();
    await page.huaibao.clock.advance(500);
    return { changed, repeated, calls: await page.evaluate('manualTimerCalls') };
  } finally {
    for (const id of ids) await page.huaibao.timers.clear(id);
    await page.evaluate('delete globalThis.manualTimerCalls');
    await page.huaibao.clock.resume();
  }
})();
```

**预期**：独立fixture为`{changed:2,repeated:0,calls:0}`；暂停项已清，Page时钟恢复。

<a id="timers-resumeall"></a>
## timers.resumeAll

**签名**：页面`huaibao.timers.resumeAll()`；Node`await page.huaibao.timers.resumeAll()`。

**参数**：无参数，没有补跑/重置周期选项，多余实参不使用。

**返回**：页面同步数量，Node为数量Promise；只统计本次暂停变活动的项。已经活动、已取消或其他Realm项不计数，空操作返回0。

**作用域与顺序**：每项恢复自己的剩余延迟，不按暂停真实时长补跑。时钟本身若仍冻结，恢复timer后需advance或clock.resume才会有未来到期机会。

**错误**：owner/Realm不可用时抛错，Node拒绝；没有暂停项时返回0不是异常。不能恢复clearAll已经移除的任务。

**页面**：两项暂停500ms后恢复，再推进保存的100ms，各执行一次。

<!-- huaibao-example:timers.resumeAll:page -->
```js
await (async () => {
  huaibao.clock.freeze();
  const ids = []; let calls = 0;
  try {
    ids.push(setTimeout(() => { calls++; }, 100), setInterval(() => { calls++; }, 100));
    huaibao.timers.pauseAll();
    await huaibao.clock.advance(500);
    const changed = huaibao.timers.resumeAll();
    const repeated = huaibao.timers.resumeAll();
    await huaibao.clock.advance(100);
    return { changed, repeated, calls };
  } finally {
    for (const id of ids) huaibao.timers.clear(id);
    huaibao.clock.resume();
  }
})();
```

**Node**：不会先resume页面时钟，从而避免宿主往返引入额外次数。

<!-- huaibao-example:timers.resumeAll:node -->
```js
await (async () => {
  await page.huaibao.clock.freeze();
  let ids = [];
  try {
    ids = await page.evaluate('(() => { globalThis.manualTimerCalls = 0; return [setTimeout(() => { manualTimerCalls++; }, 100), setInterval(() => { manualTimerCalls++; }, 100)]; })()');
    await page.huaibao.timers.pauseAll();
    await page.huaibao.clock.advance(500);
    const changed = await page.huaibao.timers.resumeAll();
    const repeated = await page.huaibao.timers.resumeAll();
    await page.huaibao.clock.advance(100);
    return { changed, repeated, calls: await page.evaluate('manualTimerCalls') };
  } finally {
    for (const id of ids) await page.huaibao.timers.clear(id);
    await page.evaluate('delete globalThis.manualTimerCalls');
    await page.huaibao.clock.resume();
  }
})();
```

**预期**：独立fixture为`{changed:2,repeated:0,calls:2}`，不是暂停500ms的5轮补跑；finally清除尚存interval并恢复Page时钟。

<a id="timers-clearall"></a>
## timers.clearAll

**签名**：页面`huaibao.timers.clearAll()`；Node`await page.huaibao.timers.clearAll()`。

**参数**：无参数，不接受保留名单；多余实参不使用。业务页面调用会删除当前Realm的所有用户timer，不仅是本例创建的项。

**返回**：页面同步清除数量，Node为数量Promise；同时清除活动及暂停项，重复调用没有记录则返回0。

**作用域与顺序**：释放当前Realm用户timer待执行记录；不触及内部生命周期、其他Realm，也不清Promise微任务或网络。已执行副作用不撤销、正在运行JS不抢占；之后调用resumeAll不能恢复被清除的任务。

**错误**：owner/Realm不可用时抛`TypeError`，Node拒绝；没有timer返回0不是失败。若需重新运行，重新注册并获取新ID。

**页面**：仅在独立fixture运行本例；清除活动与暂停的两项。

<!-- huaibao-example:timers.clearAll:page -->
```js
await (async () => {
  huaibao.clock.freeze();
  const ids = []; let calls = 0;
  try {
    ids.push(setTimeout(() => { calls++; }, 100), setInterval(() => { calls++; }, 100));
    huaibao.timers.pause(ids[0]);
    const changed = huaibao.timers.clearAll();
    const repeated = huaibao.timers.clearAll();
    await huaibao.clock.advance(500);
    return { changed, repeated, calls };
  } finally {
    for (const id of ids) huaibao.timers.clear(id);
    huaibao.clock.resume();
  }
})();
```

**Node**：全部清除后再次按旧ID清理返回false是正常结果。

<!-- huaibao-example:timers.clearAll:node -->
```js
await (async () => {
  await page.huaibao.clock.freeze();
  let ids = [];
  try {
    ids = await page.evaluate('(() => { globalThis.manualTimerCalls = 0; return [setTimeout(() => { manualTimerCalls++; }, 100), setInterval(() => { manualTimerCalls++; }, 100)]; })()');
    await page.huaibao.timers.pause(ids[0]);
    const changed = await page.huaibao.timers.clearAll();
    const repeated = await page.huaibao.timers.clearAll();
    await page.huaibao.clock.advance(500);
    return { changed, repeated, calls: await page.evaluate('manualTimerCalls') };
  } finally {
    for (const id of ids) await page.huaibao.timers.clear(id);
    await page.evaluate('delete globalThis.manualTimerCalls');
    await page.huaibao.clock.resume();
  }
})();
```

**预期**：独立fixture为`{changed:2,repeated:0,calls:0}`。两项都已永久清除，finally删除计数变量并恢复Page时间。

## 实现依据与验证范围

入口/ID转换/快照：[huaibao/timers.rs](../moli-renderer-v8/src/context_bootstrap/huaibao/timers.rs)；当前Realm过滤/批量计数：[control.rs](../moli-renderer-v8/src/host/timers/control.rs)；剩余延迟/重复操作/回调运行中语义：[timers.rs](../moli-time/src/timers.rs)；Node异步包装：[index.js](../bindings/node/index.js)。完整标记示例的实际结果见手册阶段（内部历史记录：`PLAN/S-huaibao-manual.md`），文档不替代验收。

更新：2026-10-17 S137按七方法逐项写完整页面/Node独立例、参数转换、布尔与数量返回、保留剩余延迟及finally清理。当前dev为准；未运行的release、其他语言绑定或完整浏览器对照不据此宣称通过。
