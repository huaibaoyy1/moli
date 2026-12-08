# Huaibao 时钟方法手册

返回[总手册](HUAIBAO_CONTROLS.md)；完整Node启动与`page`/本地fixture见[公共启动手册](HUAIBAO_QUICKSTART.md)。每个Node块放进公共启动器的`try`内，或交给示例运行器执行。以下以当前dev Core为准，不代表旧release已同步。

页面入口是`huaibao.clock`；Node是`page.huaibao.clock`。页面`freeze/resume/state`同步，合法Node调用返回Promise；`advance/shift`两端均须`await`。Node参数先通过SDK有限JSON值校验，不支持undefined、循环对象、Symbol、BigInt、函数或自定义JSON序列化器；可选对象字段应省略而非赋undefined。该宿主校验可能在返回Promise前同步抛错，原生执行错误则通过Promise拒绝；统一放在`try { await ... } catch`中处理。页面原生参数转换不等于SDK可传值范围。

同Page的Window、iframe与受支持的专用Worker共享虚拟时间线，各Realm的`performance.timeOrigin`保留。不同Page独立。控制页面时钟不让网络、GC、宿主真实超时或CPU任务瞬间完成；暂停真实时间也不会自动取消请求。需要只暂停某个定时器时用[定时器方法](HUAIBAO_TIMERS.md)。

`freeze/resume/advance/shift`要求Window/Page owner。S153起Worker不再公开huaibao，共享状态由Window `huaibao.clock.state()`读取；Worker仍使用标准Date/performance。控制其用户timer改用[Window宿主入口](HUAIBAO_WORKERS.md#workers-controltimers)，不在Worker注入替代对象。

推进会顺序执行到期任务与微任务，再继续到下一个期限；同期限沿原有调度次序，不承诺把不同Worker回调排成自定义全序。推进成功后仍冻结。任一时刻一个Page只能有一个推进事务，`mouseMove/mouseMoveTo`也使用它；先`await`完成，再`resume()`，不要用freeze当作取消推进的方法。

<a id="clock-freeze"></a>
## clock.freeze

**签名**：页面`huaibao.clock.freeze()`；Node`await page.huaibao.clock.freeze()`。

**参数**：无必需参数，没有倍率/超时选项。当前原生回调忽略多余实参。

**返回**：页面同步`{now, performanceNow, frozen:true}`，Node为解析到该对象的Promise。`now`是当前逻辑epoch毫秒数，`performanceNow`是调用Realm经精度收敛的相对毫秒数；不要要求`now`与随后`Date.now()`逐位相等，后者有整数展示。重复freeze保持冻结。

**作用域与顺序**：冻结同Page逻辑时间，不暂停正在执行的JS，不删除timer或网络。它没有“advance正在运行就拒绝”的检测；调用它不会完成、取消或解除那个事务。冻结后不要等待依赖未来页面timer的Promise而又不推进，否则没有到期机会。

**错误**：无Window owner或Page时钟不可用时同步抛`TypeError`；Node收到原生错误时Promise拒绝，SDK调用前校验也可能同步抛错，按本页开头统一捕获。方法不可构造。恢复前先等该Page已有推进Promise结束。

**页面**：例子只等待微任务，不等待被冻结的timer，最后恢复真实速率。

<!-- huaibao-example:clock.freeze:page -->
```js
await (async () => {
  const state = huaibao.clock.freeze();
  try {
    const before = [Date.now(), performance.now()];
    await Promise.resolve();
    const after = [Date.now(), performance.now()];
    return { frozen: state.frozen,
      dateStable: before[0] === after[0],
      performanceStable: before[1] === after[1] };
  } finally { huaibao.clock.resume(); }
})();
```

**Node**：两次读取跨宿主调用，但页面逻辑时间保持不变。

<!-- huaibao-example:clock.freeze:node -->
```js
await (async () => {
  const state = await page.huaibao.clock.freeze();
  try {
    const before = await page.evaluate('[Date.now(), performance.now()]');
    const after = await page.evaluate('[Date.now(), performance.now()]');
    return { frozen: state.frozen,
      dateStable: before[0] === after[0],
      performanceStable: before[1] === after[1] };
  } finally { await page.huaibao.clock.resume(); }
})();
```

**预期**：`{frozen:true,dateStable:true,performanceStable:true}`；`finally`恢复，未创建timer或留下页面全局变量。

<a id="clock-resume"></a>
## clock.resume

**签名**：页面`huaibao.clock.resume()`；Node`await page.huaibao.clock.resume()`。

**参数**：无参数，没有“补跑冻结期间真实时间”的选项，多余实参不使用。

**返回**：页面同步状态`{now, performanceNow, frozen:false}`；Node为该状态的Promise。已经运行时重复resume仍返回当前状态，不返回布尔值。

**作用域与顺序**：从当前虚拟时刻按真实速率继续，不把冻结期间过去的宿主秒数补进页面时间。必须先`await clock.advance()`或输入移动事务，再恢复；该Page已有活跃推进时会拒绝恢复。

**错误**：Page时钟/Window owner不可用、推进仍活跃时抛`TypeError`；不会偷偷取消推进。Node得到拒绝Promise，须捕获或交给外层`try/finally`处理。

**页面**：本例推进完成后才resume，并在finally再次确保恢复。

<!-- huaibao-example:clock.resume:page -->
```js
await (async () => {
  const before = huaibao.clock.freeze();
  try {
    await huaibao.clock.advance(25);
    const after = huaibao.clock.resume();
    return { beforeFrozen: before.frozen, afterFrozen: after.frozen };
  } finally { huaibao.clock.resume(); }
})();
```

**Node**：每个异步包装都显式await。

<!-- huaibao-example:clock.resume:node -->
```js
await (async () => {
  const before = await page.huaibao.clock.freeze();
  try {
    await page.huaibao.clock.advance(25);
    const after = await page.huaibao.clock.resume();
    return { beforeFrozen: before.frozen, afterFrozen: after.frozen };
  } finally { await page.huaibao.clock.resume(); }
})();
```

**预期**：`{beforeFrozen:true,afterFrozen:false}`；虚拟推进25ms，不需要真实等待25ms。不要移除advance前的`await`。

<a id="clock-state"></a>
## clock.state

**签名**：页面`huaibao.clock.state()`；Node`await page.huaibao.clock.state()`。

**参数**：无参数；不提供设置时刻、倍率或其他Realm ID的参数。

**返回**：页面同步新快照`{now:number, performanceNow:number, frozen:boolean}`；Node为快照Promise。`now`为逻辑epoch毫秒，`performanceNow`为调用Realm相对时钟读数。它是一次采样，不是实时绑定对象；之后时钟变化不会改旧快照。

**作用域与顺序**：只读，不冻结、不恢复、不推进。同Page各Realm共享推进量，但自己的origin不同，不能据此要求不同iframe的`performanceNow`相等。

**错误**：时钟未安装或owner关闭时抛`TypeError`，Node得到拒绝Promise；方法不可构造。没有副作用，无需清理时钟。

**页面**：只检查真实字段类型，不用当前日期或性能读数的固定常量。

<!-- huaibao-example:clock.state:page -->
```js
await (async () => {
  const state = huaibao.clock.state();
  return { frozen: state.frozen,
    epochFinite: Number.isFinite(state.now),
    performanceFinite: Number.isFinite(state.performanceNow) };
})();
```

**Node**：SDK异步返回相同字段。

<!-- huaibao-example:clock.state:node -->
```js
await (async () => {
  const state = await page.huaibao.clock.state();
  return { frozen: state.frozen,
    epochFinite: Number.isFinite(state.now),
    performanceFinite: Number.isFinite(state.performanceNow) };
})();
```

**预期**：两个`Finite`字段均`true`，新fixture通常`frozen:false`，实际冻结状态取决于调用前状态；无timer/监听/全局变量需清理。

<a id="clock-shift"></a>
## clock.shift

**参数**：页面 `await huaibao.clock.shift(deltaMs)`，Node `await page.huaibao.clock.shift(deltaMs)`。时长Number转换与advance相同，要求有限且0..86400000000ms，可为小数；默认/NaN/负数/Infinity拒绝，null转换0。建议直接传number。

**返回**：Promise解析为 `{now, performanceNow, dropped, frozen:true}`。now为Page逻辑epoch毫秒，performanceNow为调用Realm相对毫秒；结束保持冻结。dropped是跳过的到期任务次数：一个timeout算1，interval按到期轮次算，不是被删除的timer条数。

**作用域与顺序**：只处理同Page全部Window/iframe的setTimeout/setInterval到期任务；一次性timer删除，interval算术跳到第一个未来周期，ID继续有效，历史轮次不会被后续advance补跑。暂停timer剩余延迟保持，未来未到期timer保持原期限。Worker、input、真实内部任务、RAF/idle等不被丢弃，不唤醒或同步Worker，不调用任何被跳过的回调。Worker队列可能因此处于逻辑到期状态，后续advance按原调度处理它们。

原子部分在一次原生调用内同步完成后才结算Promise，开销取决于timer记录数而非跳过轮数；没有隐藏的advance或刷新。shift与advance/原生输入推进使用同一互斥约束：advance或input活跃时shift拒绝，shift原子部分活跃时advance不能开始。shift完成后立即advance是允许的。

**错误**：Number转换异常同步传播；时长、owner、事务冲突、期限/精确计数范围错误返回拒绝Promise。参数错误不拨动时间；内部计数校验先于修改，失败不半删除timer。shift不会加速网络、GC或实际CPU。页面回调已经开始执行时不会被中断，执行中的interval完成后按新时间重排。

**预期**：跳过9000ms的900次interval和一次timeout，零回调；再advance一个业务周期10ms只执行一次新的interval。这里周期由调用方明确给出，多个timer没有唯一可自动推断周期。

<!-- huaibao-example:clock.shift:page -->
```js
await (async()=>{
  huaibao.clock.freeze();let ticks=0,once=0;const interval=setInterval(()=>ticks++,10),timeout=setTimeout(()=>once++,5);
  try{const result=await huaibao.clock.shift(9000);if(result.dropped!==901||ticks!==0||once!==0)throw Error('shift replayed a callback');await huaibao.clock.advance(10);if(ticks!==1||once!==0)throw Error('shift history returned');return {...result,ticks,once}}finally{clearInterval(interval);clearTimeout(timeout);huaibao.clock.resume()}
})()
```

<!-- huaibao-example:clock.shift:node -->
```js
await (async()=>{
  await page.evaluate('huaibao.clock.freeze();globalThis.shiftTicks=0;globalThis.shiftId=setInterval(()=>shiftTicks++,10)');
  try{const result=await page.huaibao.clock.shift(9000);assert.equal(result.dropped,900);assert.equal(await page.evaluate('shiftTicks'),0);await page.huaibao.clock.advance(10);assert.equal(await page.evaluate('shiftTicks'),1);return result}finally{await page.evaluate('clearInterval(shiftId);delete globalThis.shiftId;delete globalThis.shiftTicks');await page.huaibao.clock.resume()}
})()
```

和原生按压配合：`await pointerDown(target); await clock.shift(8000); await clock.advance(periodMs); await pointerUp();`。shift期间保持原生按钮按下，advance这一个周期用于执行一次当前计算/刷新；总逻辑间隔为8000+periodMs，结束按需resume。不要把periodMs再次写成8000。

完整运行器为[run.mjs](examples/clock-shift/run.mjs)，共享[页面脚本](examples/clock-shift/probe.js)可由DLL evaluate执行。仓库根运行 `node Huaibao/examples/clock-shift/run.mjs`，需要Node ≥22及匹配开发EXE；自动本地服务、清理进程/Worker/定时器，成功passed=true。`--output <JSON路径>`保存原始结果，`MOLI_EXE`可改产物。默认语音及profile覆盖另见[指纹手册](PAGE_FINGERPRINT.md)。

Core嵌入性能例[embed.rs](examples/clock-shift/embed.rs)不生成DLL，在VS开发环境运行 `cargo run -p moli --example huaibao-clock-shift --profile quick-dev --features moli/protocol-server,moli/raster-pdf --locked`，宿主Instant测量两套1ms interval推进9秒；shift应跳过18000次，advance一个周期只执行2次。实际耗时依机器/任务而定，不硬编码“几十毫秒”门槛。

<a id="clock-advance"></a>
## clock.advance

**签名**：页面`await huaibao.clock.advance(deltaMs, options?)`；Node`await page.huaibao.clock.advance(deltaMs, options?)`。

**参数**：`deltaMs`原生先做Number转换，再要求有限且`0 <= deltaMs <= 86400000000`，可为小数；未传入变成NaN而失败，`null`会转成0，数字字符串也能转换。建议直接传number，Node类型声明为number且先有JSON值校验。

`options`缺省；传入时必须是V8可作为Object读取的值，`null`或primitive被拒绝，不承诺严格普通对象限制。已知属性会正常读取（包括继承/getter）；未知字段当前忽略，不是严格未知键拒绝。预算字段`maxTasks/timeoutMs`的值为`undefined`时保持缺省；其他值先Number转换，再要求1..10000000的有限整数。

| 已知参数 | 默认值 | 含义 |
| --- | ---: | --- |
| `maxTasks` | 10000 | 同Page推进的原生任务预算，包含到期timer/输入/参与者任务；不是单纯interval次数 |
| `timeoutMs` | 5000 | 宿主真实墙钟执行期限，独立于deltaMs；不是页面虚拟时长 |

**返回**：Promise解析到`{now, advancedMs, tasks, frozen:true}`。`advancedMs`为实际逻辑推进毫秒；`tasks`为本次消耗预算的任务数，不能简单等同监听器调用次数。开始推进会自动冻结，成功后仍冻结，调用者按需resume。

**作用域与顺序**：不sleep虚拟时长；缺省/false按虚拟期限执行到期任务及微任务，暂停的timer不补跑。100ms interval推进10000ms正常为100次，不是1000次。不要在同一Page尚有advance/mouseMove事务时再启动一个；网络/真实IO的响应不能靠推进“凭空完成”。

**错误**：页面Number转换、options或预算转换错误可同步抛；非法总时长、Page关闭/无owner或事务冲突等返回拒绝的Promise。Node另有返回Promise前的SDK同步JSON校验错误。执行中真实超时、任务预算耗尽或参与者失败也拒绝；已执行回调和副作用不回滚，未执行timer保留。异常后清理自己创建的timer，再在事务已结束时resume；不要在finally等待未终结的外部请求。

**页面**：10秒虚拟时间内运行100次interval和一次timeout，并自行清理。

<!-- huaibao-example:clock.advance:page -->
```js
await (async () => {
  huaibao.clock.freeze();
  let intervalId, timeoutId, intervals = 0, timeouts = 0;
  try {
    intervalId = setInterval(() => { intervals++; }, 100);
    timeoutId = setTimeout(() => { timeouts++; }, 250);
    const result = await huaibao.clock.advance(10000, { maxTasks: 2000, timeoutMs: 5000 });
    return { intervals, timeouts, advancedMs: result.advancedMs, frozen: result.frozen };
  } finally {
    if (intervalId !== undefined) clearInterval(intervalId);
    if (timeoutId !== undefined) clearTimeout(timeoutId);
    huaibao.clock.resume();
  }
})();
```

**Node**：计数保留在页面，宿主只拿最终JSON；finally删除本例全局变量。

<!-- huaibao-example:clock.advance:node -->
```js
await (async () => {
  await page.huaibao.clock.freeze();
  let ids = [];
  try {
    ids = await page.evaluate(`(() => {
      globalThis.manualClock = { intervals: 0, timeouts: 0 };
      return [setInterval(() => { manualClock.intervals++; }, 100),
        setTimeout(() => { manualClock.timeouts++; }, 250)];
    })()`);
    const result = await page.huaibao.clock.advance(10000, { maxTasks: 2000, timeoutMs: 5000 });
    const counts = await page.evaluate('({ intervals: manualClock.intervals, timeouts: manualClock.timeouts })');
    return { ...counts, advancedMs: result.advancedMs, frozen: result.frozen };
  } finally {
    for (const id of ids) await page.huaibao.timers.clear(id);
    await page.evaluate('delete globalThis.manualClock');
    await page.huaibao.clock.resume();
  }
})();
```

**预期**：`{intervals:100,timeouts:1,advancedMs:10000,frozen:true}`；返回后的finally已恢复真实速率。整个调用仍消耗执行回调所需CPU时间，并非无成本。

## Page创建时自动推进

`PageOptions.autoAdvanceClock`用于在创建Page时安装自动推进策略，不需要进入页面后再调用`clock.advance()`。Node/DLL的`browser.newPage({autoAdvanceClock:true})`和CDP helper的同名字段使用同一份配置；省略或传`false`保持原有真实时钟行为。

启用后，Page在完成当前任务后观察逻辑timer期限，自动把逻辑时钟推进到下一个期限，再交还原有Page调度器执行timer回调及其microtask。多个timer仍按期限和队列顺序执行。达到单批任务预算或真实截止后，让出调度器并从同一个逻辑时刻开始下一批，剩余timer保留。没有待推进的定时器时恢复真实速率。自动批次从正在走时的Page启动。手动冻结后仍可显式`advance()`，结束后按需`resume()`。已有推进事务时，另一推进请求会拒绝。

网络边界按两层处理：真实网络请求和宿主超时不因虚拟时间推进而完成；运行时已经登记的未完成子资源请求会阻止自动推进跨过该边界。网络响应回调仍由原有Networking task交付，因此定时器与网络回调的先后仍由各自的真实/逻辑就绪时间和Page任务仲裁决定；该选项不会把“有网络请求”改成全页暂停。

```js
const page = await browser.newPage({ autoAdvanceClock: true });
await page.goto('https://example.test/');
// 页面内3秒/5秒setTimeout会自动按原顺序推进，不需要手工等待或调用clock.advance。
```

实现入口：[PageOptions](../moli-browser-profile/src/page_options.rs)、[Page时钟调度](../moli-renderer-v8/src/runtime/page_vm/page_clock.rs)、[共享逻辑时钟](../moli-time/src/clock.rs)。

## 实现依据与验证范围

参数/快照：[huaibao/clock.rs](../moli-renderer-v8/src/context_bootstrap/huaibao/clock.rs)；预算/Promise/顺序：[advance.rs](../moli-renderer-v8/src/host/timers/advance.rs)；共享逻辑时钟：[clock.rs](../moli-time/src/clock.rs)；Node包装：[index.js](../bindings/node/index.js)。本轮完整标记示例的真实执行状态见手册阶段（内部历史记录：`PLAN/S-huaibao-manual.md`），不以文档存在替代验收。

更新：2026-10-31 S207新增Page创建时`autoAdvanceClock`；明确它不是倍率、保留task/microtask顺序、真实网络边界和鼠标/滚动链路不变。当前示例以dev quick构建和定向探针为准，不声明旧release或实时浏览器已验证。
