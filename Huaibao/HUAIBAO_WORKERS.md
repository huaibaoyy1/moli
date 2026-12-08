# Huaibao Worker宿主控制

<a id="file-checksum-backends"></a>
## Worker 区间搜索后端

EXE 的开发 CDP 和 DLL `browser.newPage()` 共用 `workerBackends: { fileChecksum: 'native' }`。省略配置、传 `{}` 或显式 `'js'` 使用普通 JS Worker。`null`、非对象、未知任务名、未知后端会使创建配置失败。配置在 Page 创建时冻结，导航沿用后端选择，新文档重新建立去重表。

```js
const page = await browser.newPage({workerBackends: {fileChecksum: 'native'}});
await page.goto('http://127.0.0.1:8768');
await page.evaluate(`new Promise((resolve, reject) => {
  const worker = new Worker('/file-checksum-worker.js');
  worker.onmessage = event => { worker.terminate(); resolve(event.data); };
  worker.onerror = event => { worker.terminate(); reject(new Error(event.message)); };
})`);
```

此例依赖 Node SDK、匹配的 Core DLL 和同源 HTTP 服务；完整自动建站、创建 Page 及清理代码见 [DLL 示例](examples/worker-backends/dll.mjs)。示例候选输出为 `prefix1003`。从仓库根运行 `node Huaibao/examples/worker-backends/dll.mjs`，默认加载 `target/quick-dev/huaibao.dll`，可通过 `MOLI_EMBED_LIBRARY` 改路径。无其他需替换参数，脚本退出时关闭 Worker、Page、Engine 和 HTTP 服务。DLL 必须包含本轮接线，旧产物会拒绝配置。

### 提取条件及参数

仅已启用的顶层 Window 创建的经典 Dedicated Worker 可以接管，支持 Blob、data 及通过现有加载校验的同源网络文本脚本。iframe、嵌套 Worker、Shared/Service Worker 和 module Worker 不继承本配置。未匹配的普通脚本继续执行标准 Worker 路径。页面无需调用额外 Huaibao 方法。

Rust提取完整 `apply(null, [整数, 整数, 整数, "字符串", 整数, 整数, "字符串", 数字, "字符串"])` 形式，空白规则不变。数字第8项接受整数或小数，仅是原计时值，不参与计算或选择不同后端。其余字段依次为脚本起点、脚本END、ENDS、HEX_WIDTH、FIRST1、FIRST2、TEMP、计时值、TARGET。脚本起点忽略，原生start固定为0，END为脚本END与下表值的较大者。

| HEX_WIDTH | 最低END（包含端点） |
| --- | --- |
| `000` | 32768 |
| `0000` | 65536 |
| `00000` | 1048576 |
| `000000` | 16777216 |

FIRST1为0至15，FIRST2/ENDS和脚本END须可转为非负i64，TEMP为非空UTF-8，TARGET为64位十六进制SHA-256。已识别源超过4MiB或计算字段非法/溢出时走Worker异步error。HEX_WIDTH不在四档表时，丢弃计算、不创建后端执行资源、不向网页回传message/error、不占TARGET登记；已订阅的宿主onUnsupportedWidth会收到通知。候选与SHA直接采用旧`Huaibao/lib.rs`的字节拼接、标准padding、`sha2::compress256`和八个u32比较，命中后才构造返回字符串，不把候选字符串当十六进制字节解码。

### 去重、回传和生命周期

同一文档按解码后的TARGET去重，摘要字母大小写等价。当前JS任务及其微任务结束前，同TARGET且HEX_WIDTH/FIRST1/FIRST2/ENDS/TEMP相同的输入仅汇总最大END，然后提交一个全局0..END任务，由Rust重新分块，不沿用各JS Worker的起始分段。首次合法Worker独占接收权，后续匹配项不建立额外后端句柄、线程、isolate或独立计算。计算已提交后，同TARGET的新请求仍丢弃，不扩展或补跑；因此异步加载源在不同任务轮次到达时，调用方须在首个有效源中提供所需完整END。不同TARGET和Page独立。完成、未命中或取消的键保留至文档退役，导航建立新表。

命中候选通过原生 structured clone、Worker 消息 relay 和既有 Page owner 队列投递，页面从 `worker.onmessage` 或 `addEventListener('message', ...)` 的 `event.data` 得到候选字符串；合法范围搜索完仍未命中时，同一消息入口返回布尔值 `false`，不是字符串`"false"`。输入非法、计算异常及消息编码失败仍走 `worker.onerror`。第一个 Worker 终止时取消自己的计算，结果不转交重复 Worker。Page 关闭、文档退役后丢弃旧结果。有效首次任务保留页面 Worker 对象和轻量原生句柄，底层跳过 JS Worker 专用线程和 V8 isolate。未知范围及重复 TARGET 只保留 new 表达式产生的页面壳，不创建后端 WorkerHandle/线程/isolate/搜索任务，不登记新 Worker 目标。网络脚本需先加载文本，判定丢弃后退休加载占位。

有效范围是`0..max(本轮同TARGET最大脚本END, HEX_WIDTH表值)`闭区间。脚本END262144、HEX_WIDTH为0000时最终上限262144，原脚本起点235935不采用。`false`只表示该范围搜索完未命中，调用方用`event.data === false`处理，不依赖onerror。分块沿用旧版均分及末块收余数，线程池由Rust Runtime租约管理；不迁入旧N-API/libuv、进程搜索闸门或ApiResponse包装。

从仓库根运行 `node Huaibao/examples/worker-backends/native-results.mjs --rounds=5`，依赖当前quick DLL与Node addon，无需替换参数。该[完整示例](examples/worker-backends/native-results.mjs)自建本地HTTP服务，只启用native，验证0起点、max与本轮全局END、整数/小数计时输入、字符串/false、TARGET单消息、真实error及0个新增Worker isolate。预期passed:true；旧DLL或类型错误断言失败，真实宿主超时报native result host timeout。finally依次关闭Page、Browser及HTTP服务。

<a id="native-file-checksum-callbacks"></a>
### 宿主命中与宽度通知

Node/DLL注册入口是`page.huaibao.workers.fileChecksum`，不是网页全局的回调API。事件由Rust独立控制通道交付，不同步等待Node函数，不依赖CDP。网页Worker仍只收候选字符串或false，不接收下面的详情对象。命中时先完成网页message事件同步派发，再发布宿主onFound；页面异步listener返回的Promise不被等待。

```js
const stopFound = page.huaibao.workers.fileChecksum.onFound(async info => {
  console.log(info.candidate, info.z, info.start, info.end);
});
const stopUnsupported = page.huaibao.workers.fileChecksum.onUnsupportedWidth(async info => {
  console.log(info.hexWidth, info.target);
  await page.close();
});
await page.goto('http://127.0.0.1:8768'); // 替换为自己的页面URL
// 不再监听时：await stopFound(); await stopUnsupported();
```

| 事件 | 详情对象字段 |
| --- | --- |
| onFound | target:string、hexWidth:string、candidate:string、z:number、start:number、end:number、candidatesSearched:number、durationMs:number |
| onUnsupportedWidth | target:string、hexWidth:string，均取自识别到的源码；例如0000000，不进入TARGET登记 |

durationMs为Rust搜索主体的真实耗时，不含宿主回调及网页消息派发；candidatesSearched为各块实际遍历总数。正常未命中不触发这两个事件，仍向网页发false。每种事件同一会话只允许一个handler；注册重复、非函数、关闭/reset中抛错。返回的异步stop幂等，只取消订阅，不停止计算或网页消息；handler返回false也停止该订阅。

订阅只交付安装后的事件，不补历史。普通导航保留订阅，退役文档的未交付事件丢弃；reset/close退休整个订阅，旧stop不能作用于新会话。已经进入的异步handler可以自行结束。handler抛错/拒绝只停止自身订阅，错误存入`lastError`，不触发网页Worker的error。每订阅最多积压256条且字符串存储总量不超过16MiB，超限通过lastError明确报告并停止订阅，计算不受影响。

回调内可await page.close；关闭会独立取消仍在等待的Page操作，因此被关闭的evaluate/goto可能拒绝，调用方应处理该拒绝，不应等待它完成后才调用close。

完整自动建站、原消息/详情排序、同TARGET汇总、未知宽度不登记、回调关闭挂起evaluate、取消/重置及错误隔离示例：从仓库根运行 `node Huaibao/examples/worker-backends/native-callbacks.mjs --rounds=3`。依赖quick DLL/Node addon，无需外部资源或替换值；预期passed:true，时序/消息/隔离断言失败或4秒真实超时退出非零。finally依次关闭Page、Browser及HTTP服务。正式DLL使用同一实现，但本次正式产物与跨平台运行另见验收记录，不用旧产物推断支持。

所有 Page 及 DLL Engine 复用同一个进程计算池，首次有效任务创建，默认最多 8 条线程。最后一个 Runtime 宿主关闭时拒收、取消并等待真实线程退出。DLL Engine 在 owner 线程持有租约，完成关闭后方可释放库。原生后台任务与页面虚拟时钟独立。计算完成后发送一次通知，Page owner 从现有的 Worker 消息队列取结果并派发。`await clock.advance()` 完成只表示时钟已推进，依赖计算结果的代码应等待 Worker 消息。

原生后端没有 Worker JS 执行上下文，workerGlobalCount、Worker 内部 JS evaluate 和 timer 控制只对实际 JS Worker 有意义。共享 Rayon 线程仍占用资源；省去每个匹配 Worker 的专用线程/isolate不等于进程 RSS 按固定比例下降。

### 可运行验证

开发 EXE 在终端一运行 `target/quick-dev/moli.exe serve --host 127.0.0.1 --port 9333`，终端二运行 `node Huaibao/examples/worker-backends/cdp.mjs`，端口变化时设置 `MOLI_ENDPOINT`。脚本自建本地 HTTP 服务，验证 JS 双消息、native 单消息、时钟推进与冻结时的结果回传、已完成去重、导航重置、跨 Page、网络脚本及终止。结束后在终端一正常停止服务。

DLL 运行 `node Huaibao/examples/worker-backends/dll.mjs`，需先构建匹配的 `build-windows.bat quick dll` 和 Node addon。预期 native 增加 0 个 isolate、JS 双 Worker 增加 2 个，并验证多 Engine 关闭隔离。配置错误示例为 `browser.newPage({workerBackends: {fileChecksum: 'other'}})`，预期 Promise 拒绝。完整结果和产物边界见 S233 证据（内部历史记录：`doc/evidence/S233_NATIVE_WORKER_20261129.md`）。

在同一开发 EXE 服务上运行 `node Huaibao/examples/worker-backends/wpt.mjs`，复用仓库原有 worker-basic 和 worker-postmessage-validation-basic 两个 WPT fixture 的原始断言与 harness，分别检查 js/native Page 配置。该脚本自建并关闭本地 fixture 服务与 Context，输出各 case 的子测试数。

## Page可选Worker启动计数（S161限定已验收）

`await browser.newPage({workerGlobalCount:403})`为所属Dedicated Worker设置原代码前五层自有字符串键数量；Rust输入`PageEnvironmentOptions.worker_global_count`，开发CDP公共示例辅助函数及Node SDK转发`workerGlobalCount`。参数为1到100000的整数，省略或null关闭。它不返回独立控制器，newPage仍返回Page；非法参数拒绝Page创建，目标低于原生基数时Worker启动报错。只添加`vvvN`普通JS函数，不删除现有API、不改反射函数。该模式仅保证启动计数，不实现同名Web API。

```js
const page = await browser.newPage({workerGlobalCount:403});
await page.goto('https://example.com');
const count = await page.evaluate(`new Promise((resolve,reject)=>{const url=URL.createObjectURL(new Blob(["postMessage((()=>{let n=0,o=globalThis;for(let i=0;i<5&&o!==null;i++,o=Object.getPrototypeOf(o))n+=Object.getOwnPropertyNames(o).length;return n})())"],{type:'application/javascript'}));const worker=new Worker(url);worker.onmessage=e=>{worker.terminate();URL.revokeObjectURL(url);resolve(e.data)};worker.onerror=e=>{worker.terminate();URL.revokeObjectURL(url);reject(Error(e.message))}})`);
// 预期count为403；Worker原代码后续新增全局会继续增加计数。
```

只对未来文档/创建者快照生效，支持iframe和嵌套Dedicated；Shared/Service不继承任意Page参数。目标数量必须按调用者实际脚本新增成员自行确定，示例数字不是通用默认值。Worker内部不公开huaibao，release原生路径不依赖CDP；三平台SDK基础烟测不代替此配置的专项行为覆盖。过程和验收见专项报告（内部历史记录：`doc/reports/WORKER_GLOBAL_COUNT_20261019.md`）。

返回[总手册](HUAIBAO_CONTROLS.md)。S153限定已验收：quick FINAL、8组控制边界（含超时迟到取消）、236断言/14组Worker及17组时钟通过；须使用20261019最终quick Core，旧Core不含本页方法。

普通Dedicated/Shared/Service Worker脚本不再公开`huaibao`，标准Worker API保留。Page时间线由Window的`huaibao.clock`控制，Worker通过原生共享时钟参与推进。Worker本地用户timer由其所属线程操作，宿主不访问原始V8指针或线程控制器。

<a id="workers-controltimers"></a>
## workers.controlTimers

**签名**：主页面`await huaibao.workers.controlTimers(worker, action, id?)`。Node在`page.evaluate(...)`里调用；没有新增`page.huaibao.workers`同名SDK容器。

**参数**：`worker`必须是当前Page拥有且仍有效的原生Dedicated Worker对象，可以来自同Page仍存活的iframe；伪造对象、另一Page对象和Shared/Service Worker对象不接受。`action`为`list`、`pause`、`resume`、`clear`、`pauseAll`、`resumeAll`或`clearAll`。单个操作要求`id`是1至4294967295的整数；list/批量操作不接受id。不能通过Worker脚本直接调用此入口。

**返回**：Promise。`list`得到按id排序的`[{id, interval, paused, remainingMs}]`；单个操作得到是否改变状态的布尔值，已清除id返回false；批量操作得到改变数量。只操作所选Worker的用户timer，不包括网络/GC/生命周期/宿主内部任务，也不改变Window或其他Worker timer。pause/resume保留剩余延迟；clear后不能恢复。

**错误**：非法参数同步抛TypeError；加载中、已终止、owner失效、通道关闭或真实5秒预算超时会拒绝Promise。调用方统一使用`try { await ... } catch`。方法不可构造。Worker终止时控制接收端关闭，不无限等待；超时后尚未执行的请求被丢弃，已经开始执行的操作不回滚；Page关闭后不再执行已退役owner回调。

**能力边界**：控制在Worker owner线程执行，Window Promise在调用Realm结算，无跨线程V8句柄。宿主当前使用既有原生内部真实任务最多每1ms检查一次oneshot结果，不阻塞Window，不依赖虚拟时间或用户setTimeout；高频批量控制需要以后改为独立完成任务源，当前无性能倍数承诺。Shared/Service Worker不因连接某Page而获得单Page控制权；本方法不提供这两类对象的全局timer控制。未提供任意Worker代码执行或事件伪造入口。

**预期**：下列例子得到`{before:1, paused:true, pausedFlag:true, cleared:1, left:0, workerType:'undefined'}`。标准setInterval返回的id可通过普通postMessage交给宿主，不是内部指针。

<!-- huaibao-example:workers.controlTimers:page -->
```js
await (async () => {
  const url = URL.createObjectURL(new Blob(["const id=setInterval(()=>{},100);postMessage({id,type:typeof huaibao});"], {type: 'application/javascript'}));
  const worker = new Worker(url);
  try {
    const ready = await new Promise(resolve => worker.onmessage = event => resolve(event.data));
    const before = await huaibao.workers.controlTimers(worker, 'list');
    const paused = await huaibao.workers.controlTimers(worker, 'pause', ready.id);
    const list = await huaibao.workers.controlTimers(worker, 'list');
    const cleared = await huaibao.workers.controlTimers(worker, 'clearAll');
    return {before: before.length, paused, pausedFlag: list[0].paused, cleared, left: (await huaibao.workers.controlTimers(worker, 'list')).length, workerType: ready.type};
  } finally { worker.terminate(); URL.revokeObjectURL(url); }
})()
```

<!-- huaibao-example:workers.controlTimers:node -->
```js
await (async () => {
  return await page.evaluate(`(async()=>{
    const url=URL.createObjectURL(new Blob(["const id=setInterval(()=>{},100);postMessage({id,type:typeof huaibao});"],{type:'application/javascript'}));
    const worker=new Worker(url);
    try {
      const ready=await new Promise(resolve=>worker.onmessage=event=>resolve(event.data));
      const before=await huaibao.workers.controlTimers(worker,'list');
      const paused=await huaibao.workers.controlTimers(worker,'pause',ready.id);
      const list=await huaibao.workers.controlTimers(worker,'list');
      const cleared=await huaibao.workers.controlTimers(worker,'clearAll');
      return {before:before.length,paused,pausedFlag:list[0].paused,cleared,left:(await huaibao.workers.controlTimers(worker,'list')).length,workerType:ready.type};
    } finally {worker.terminate();URL.revokeObjectURL(url);}
  })()`);
})()
```

## 从旧Worker调用迁移

旧Worker中的`huaibao.timers.pause(id)`改为Worker通过postMessage交出标准timer id，再由Window调用`await huaibao.workers.controlTimers(worker,'pause',id)`。resume/clear及批量同理。读取共享Page时钟状态使用Window `huaibao.clock.state()`；Worker仍可使用标准Date/performance读取自己的时间，不获得冻结/恢复Page时钟权限。

20261019更新：用户明确要求收回Worker公开扩展，新增此宿主入口、原生消息及真实预算收尾；实际验证见执行进度（内部历史记录：`PLAN/S-worker-controls.md`），主页面其他Huaibao方法不迁出原位置。


S161最终限定已验收100%：56定向/236Worker/58表面/8控制均通过，原样399双轮72的151字节逐字节等于用户Chrome日志，相对关闭配置只改变72，双轮77项无变化；当前moli-st.js已显式传399。数量兼容不等于完整标准接口实现；popup及实时Codex oracle限制、release未构建均保留。见最终报告（内部历史记录：`doc/reports/WORKER_GLOBAL_COUNT_20261019.md`）。
