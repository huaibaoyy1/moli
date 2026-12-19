# Huaibao 使用手册

[独立布局、样式、字体开关](HUAIBAO_RENDERING_OPTIONS.md)：默认全开，可按Page分别关闭。

[Canvas与音频配置输出模式](HUAIBAO_PROFILE_RENDERING.md)：默认不绘制/计算，保留接口和配置结果。

Node的不同Page可独立推进，同Page操作保序，Browser关闭会取消全部Page；见[Page并行与生命周期](HUAIBAO_PAGE_CONCURRENCY.md)。

本文件是当前扩展调用的固定入口：方法、参数、返回值、错误、所属Realm及示例。更新、迁移、旧新差异和构建/测量历史统一放在[Huaibao更新记录](../doc/references/HUAIBAO_UPDATES.md)，不再在本手册追加日期流水。

Moli的库加载、PageOptions、canvasBackend、代理、指纹、内存、Worker数量及Worker 区间搜索后端配置见[Moli配置使用手册](MOLI_CONFIGURATION.md)，这些属于创建配置，不是新的huaibao方法；它们的变更记[Moli更新记录](../doc/references/MOLI_IMPROVEMENTS.md)。

逐方法分册列在下表；先读[公共启动与可执行示例](HUAIBAO_QUICKSTART.md)。Node类型见[index.d.ts](../bindings/node/index.d.ts)。页面huaibao和Node的page.huaibao是调用入口，核心逻辑在Rust/V8；标准dispatchEvent等标准入口保持自身语义。Node包装与Core须配套，旧release不会因更新手册自动支持新功能；已测产物与未验边界在独立更新记录及其报告中标注。

## 调用路径与依赖

```text
创建 Browser -> newPage（依赖 Browser）-> 加载文档（依赖 Page）
  +-> clock/timers/input（依赖当前 Realm；同 Page 共用时间线）
  |    freeze -> advance/mouseMove -> resume
  |              期限到达 -> callback -> 微任务 -> 下个期限
  +-> network.enable（可在 goto 前完成）
       Rust 本地/阻止规则 -> 命中时直接处理
                         -> 实际待发送 HTTP(S) -> broker
                              +-> pause -> continue/abort/fulfill -> 原页面完成
                              +-> capture -> 宿主收到快照 -> 原页面请求失败
关闭 Page（依赖已创建 Page；取消未决接管）-> Browser.close
```

Node 的 `page.huaibao.clock/timers/input` 经原生 `huaibaoControl` 调用该 Realm 安装 `huaibao` 时保存的原始方法，不读取页面上的 `window.huaibao`：页面替换、删除或修改它，只影响页面自己的调用，宿主调用的结果不变。页面内的 `huaibao.*` 用法不变。不同 Page 的控制可以独立运行；同一 Browser 的常规页面操作沿用 SDK 队列。网络通知与决策使用独立原生控制通道，因此 `evaluate` 正在等待 `fetch` 时，Node 仍能回填该请求。失败可修正参数后重试，已经执行的回调和已完成的请求不会回滚。

Page控制从Window/iframe或Node发起。普通Dedicated/Shared/Service Worker脚本不公开huaibao；Dedicated Worker参与Page原生时间线，本地timer由Window的huaibao.workers.controlTimers控制。其HTTP请求纳入所属Page的发送前接管；Shared/Service不提供单Page的Worker timer控制。

## 已实现入口逐方法索引

| 入口 | 页面 Realm | Node |
| --- | --- | --- |
| [开发DLL CPU采样](HUAIBAO_DIAGNOSTICS.md) | 无页面入口 | browser.huaibao.diagnostics.cpu.start()/stop()，仅开发版 |
| [dom.getShadowRoot](HUAIBAO_DOM.md#dom-getshadowroot) | 同步返回真实open/closed ShadowRoot或null | page.evaluate内消费，再返回普通数据 |
| [dom.queryAll](HUAIBAO_DOM.md#dom-queryall) | 同步静态Element数组，跨shadow/iframe | page.evaluate内消费，无SDK同名容器 |
| [events.create](HUAIBAO_EVENTS.md#events-create) | 同步返回原生Event | page.evaluate内调用，返回普通快照 |
| [WebIDL 接管、重排及原生函数创建](HUAIBAO_WEBIDL_DEBUG.md) · [可运行示例](examples/webidl-debug/index.html) | dev/release Window 和 iframe 的 `huaibao.webidl`，以及 DLL 宿主的 `page.huaibao.webidl.run()` | 注册和撤销接管、调用原实现、重排成员、创建 V8 函数 |
| [webidl.run](HUAIBAO_WEBIDL_DEBUG.md#webidl-host-run) | 宿主专用 | dev/release DLL 当前主 Window 的原生接管和重排控制 |
| [events.dispatch](HUAIBAO_EVENTS.md#events-dispatch) | 同步返回是否未取消 | page.evaluate内调用，无SDK同名容器 |
| [clock.freeze](HUAIBAO_CLOCK.md#clock-freeze) | 同步返回时钟快照 | Promise快照 |
| [clock.resume](HUAIBAO_CLOCK.md#clock-resume) | 同步恢复，推进活动中报错 | Promise快照 |
| [clock.state](HUAIBAO_CLOCK.md#clock-state) | 同步读取快照 | Promise快照 |
| [clock.advance](HUAIBAO_CLOCK.md#clock-advance) | Promise推进结果 | Promise推进结果 |
| [clock.shift](HUAIBAO_CLOCK.md#clock-shift) | Promise逻辑跳读，丢到期Window timer，不执行 | 同名Promise，随后显式advance一个业务周期 |
| [timers.list](HUAIBAO_TIMERS.md#timers-list) | 同步当前Realm列表 | Promise列表 |
| [workers.controlTimers](HUAIBAO_WORKERS.md#workers-controltimers) | Window控制所属Dedicated Worker，返回Promise | page.evaluate内调用，无SDK同名容器 |
| [workers.fileChecksum.onFound / onUnsupportedWidth](HUAIBAO_WORKERS.md#native-file-checksum-callbacks) | Page宿主订阅原生搜索详情，返回异步stop | Node/DLL独立控制通道；网页Worker消息格式保持字符串/false |
| [timers.pause](HUAIBAO_TIMERS.md#timers-pause) | 同步是否改变状态 | Promise布尔值 |
| [timers.resume](HUAIBAO_TIMERS.md#timers-resume) | 同步是否改变状态 | Promise布尔值 |
| [timers.clear](HUAIBAO_TIMERS.md#timers-clear) | 同步是否清除 | Promise布尔值 |
| [timers.pauseAll](HUAIBAO_TIMERS.md#timers-pauseall) | 同步改变数量 | Promise数量 |
| [timers.resumeAll](HUAIBAO_TIMERS.md#timers-resumeall) | 同步改变数量 | Promise数量 |
| [timers.clearAll](HUAIBAO_TIMERS.md#timers-clearall) | 同步清除数量 | Promise数量 |
| [input.mouseMove](HUAIBAO_INPUT.md#input-mousemove) | 显式点列，Promise | 同名Promise |
| [input.generatePath](HUAIBAO_INPUT.md#input-generatepath) | 同步纯生成点列 | Promise点列 |
| [input.mouseMoveTo](HUAIBAO_INPUT.md#input-mousemoveto) | 内部生成/执行，Promise | 同名Promise |
| [input.click](HUAIBAO_INPUT.md#input-click) | Element/CSS，原生左键单击Promise | CSS字符串，同名Promise |
| [input.pointerDown](HUAIBAO_INPUT.md#input-pointerdown) | Element/CSS，原生按下Promise | CSS字符串，同名Promise |
| [input.pointerUp](HUAIBAO_INPUT.md#input-pointerup) | 可选Element/CSS，原生释放Promise | 可选CSS字符串，同名Promise |
| [input.wheel](HUAIBAO_INPUT.md#input-wheel) | 当前鼠标位置的滚轮点列，Promise | 同名Promise |
| [input.loadTraceLibrary](HUAIBAO_INPUT.md#input-loadtracelibrary) | 同步注册回放库，返回id | Promise id |
| [network.enable](HUAIBAO_NETWORK.md#network-enable) | 同步null | Promise，成功undefined |
| [network.disable](HUAIBAO_NETWORK.md#network-disable) | 同步null | Promise null |
| [network.state](HUAIBAO_NETWORK.md#network-state) | 同步enabled快照 | Promise快照 |
| [network.takeRequest](HUAIBAO_NETWORK.md#network-takerequest) | 同步取一条或null | 无SDK同名，用下列消费方式 |
| [network.continue](HUAIBAO_NETWORK.md#network-continue) | 同步决策null | Promise null |
| [network.abort](HUAIBAO_NETWORK.md#network-abort) | 同步决策null | Promise null |
| [network.fulfill](HUAIBAO_NETWORK.md#network-fulfill) | 同步回填null | Promise null |
| [network.nextRequest](HUAIBAO_NETWORK.md#network-nextrequest) | 无同名方法 | Promise请求，真实超时拒绝 |
| [network.startTiming](HUAIBAO_NETWORK.md#network-starttiming) / [network.getTimings](HUAIBAO_NETWORK.md#network-gettimings) | 顶层开启 / 同源同步快照 | Page 独立控制通道，异步开启与全量快照 |
| [network.onResponse](HUAIBAO_NETWORK.md#network-onresponse) | — | 完整响应正文，支持只观察顶层文档 |
| [network.onRequestFailed](HUAIBAO_NETWORK.md#network-onrequestfailed) | — | 按 Page 策略交付原生 HTTP 最终失败 |
| [cookies / pause / resume / dom](#host-session-controls) | — | 当前 Page 的宿主会话操作 |
| [page.reset](#page-reset) | — | 保留 Page 句柄，替换宿主会话 |
| [network.onRequest](HUAIBAO_NETWORK.md#network-onrequest) | 无同名方法 | 同步返回stop函数，stop需await |
| [request.continue](HUAIBAO_NETWORK.md#request-continue) | 快照无该方法 | 请求对象绑定id的Promise决策 |
| [request.abort](HUAIBAO_NETWORK.md#request-abort) | 快照无该方法 | 请求对象绑定id的Promise决策 |
| [request.fulfill](HUAIBAO_NETWORK.md#request-fulfill) | 快照无该方法 | 请求对象绑定id的Promise回填 |

本表不把计划中尚未实现的能力列为可用入口，也不新增标准 API 的替代版本。Node 类型声明见 [index.d.ts](../bindings/node/index.d.ts)。

网络册另有[lastError诊断](HUAIBAO_NETWORK.md#network-lasterror)、[stop取消订阅](HUAIBAO_NETWORK.md#network-unsubscribe)和[相同URL第二次请求接管](HUAIBAO_NETWORK.md#flow-second-request)完整案例；输入册区分单个trusted事件和真实输入流程。下方保留当前流程总览，具体方法以以上分册为准。

## 自定义 trusted 事件

页面调用；目标必须已经存在：

```js
const target = document.querySelector('#target');
const event = huaibao.events.create('MouseEvent', 'mousemove', {
  clientX: 120, clientY: 80, view: window, bubbles: true
});
const accepted = huaibao.events.dispatch(target, event);
console.log(accepted, event.isTrusted); // 未取消时为 true；扩展事件为 trusted。
```

`create(interfaceName, type, init)` 返回当前 Realm 的原生 Event，初始化字典按对应接口解析；使用 Realm 内部构造器，不受页面重写同名全局变量影响。非法接口、缺少必要参数或非法字典会抛错，底层构造异常原样传播。`dispatch(target, event)` 返回布尔值，表示可取消事件是否未被取消；非法目标、伪造 Event 或重入派发会抛错。

`isTrusted` 是实例自有、可枚举、不可配置且无 setter 的 getter；其他标准载荷按接口原型读取内部状态。扩展不修改普通 `new Event/MouseEvent` 和标准 `dispatchEvent()`，普通脚本事件经标准入口派发仍为 false。事件传播不自动授予用户激活，也不推导轨迹和命中目标。Node 示例、描述符和 Realm 限制见 [事件扩展详情](HUAIBAO_EVENTS.md)。

## 时间与定时器

页面调用：

```js
huaibao.clock.freeze();
const id = setInterval(() => console.log(Date.now()), 100);
await huaibao.clock.advance(70);
huaibao.timers.pause(id);
await huaibao.clock.advance(4000);
huaibao.timers.resume(id);
await huaibao.clock.advance(30); // 第一次回调；暂停期间不补跑。
huaibao.timers.clear(id);
huaibao.clock.resume();
```

- `clock.freeze()` / `resume()` / `state()` 返回 `{now, performanceNow, frozen}`。推进后保持冻结，`resume()` 从当前逻辑时间恢复正常速率。
- `await clock.advance(ms, {maxTasks: 10000, timeoutMs: 5000})` 按期限执行任务与微任务，返回 `{now, advancedMs, tasks, frozen}`。预算超限拒绝 Promise，保留尚未执行的 timer；已经执行的任务不回滚。`timeoutMs` 使用真实时间。
- `timers.list()` 返回当前 Realm 的 `{id, remainingMs, interval, paused}[]`。
- `pause(id)` / `resume(id)` / `clear(id)` 返回是否找到并改变目标；`pauseAll()` / `resumeAll()` / `clearAll()` 返回数量。目标为当前 Realm 的 `setTimeout` / `setInterval`，不批量清除内部网络超时或 rAF。
- 100ms 的 interval 推进 10 秒执行 100 次。暂停保留剩余延迟，与周期是 100ms、300ms 或 10 秒无关。

`advance.ms` 必须是 0–86400000000 范围的有限数；`maxTasks/timeoutMs` 为 1–10000000 的整数。页面侧非法参数可同步抛错；owner 不可用、正在推进等状态错误或执行预算超限会使 Promise 拒绝。推进期间不能 `resume()`；专用 Worker 调用全 Page 模式修改会报错。Node 包装把相同错误交付为 Promise 拒绝。

Node 示例，假定 `page` 已创建；以 `evaluate` 安装的 timer ID 仍属于该 Page 的主 Realm：

```js
await page.huaibao.clock.freeze();
const id = await page.evaluate('setInterval(() => console.log(Date.now()), 100)');
await page.huaibao.clock.advance(70);
await page.huaibao.timers.pause(id);
await page.huaibao.clock.advance(4000);
await page.huaibao.timers.resume(id);
await page.huaibao.clock.advance(30);
await page.huaibao.timers.clear(id);
await page.huaibao.clock.resume();
```

Page、iframe、专用 Worker 共用推进时间线；各 Realm 保留自己的 `performance.timeOrigin`。`freeze/resume/advance` 统一从 Window/iframe 发起，专用 Worker 跟随执行；Worker 可以读 `clock.state()` 和控制自己的 timer，但直接修改全 Page 时钟会拒绝。这样所有模式变更在 Page owner 的任务边界刷新期限索引，不引入跨线程直接改索引的竞态。共享 Worker 和 Service Worker 不自动纳入。其他 Page、网络超时、GC 与宿主时间不随推进改变。

## 快速鼠标轨迹

```js
await page.huaibao.input.mouseMove(Array.from({length: 300}, (_, i) => ({
  x: 20 + i,
  y: 30 + i,
  timeOffsetMs: i * 5000 / 299,
  screenX: 120 + i,
  screenY: 230 + i,
})));
```

`x/y` 是 Page 根视口 CSS 坐标；`timeOffsetMs` 是相对本次操作起点的非递减时间，末点决定推进总时长。支持 1–10000 点。`screenX/screenY` 可同时提供，用于重放记录的屏幕坐标；缺省采用运行时虚拟窗口位置，不猜操作系统工具栏高度，不乘 DPR。

该示例快速执行 300 点，页面看到 5 秒经过；中途到期 timer 按虚拟时间顺序执行，不真实等待 5 秒。输入复用现有原生命中、hover、pointer 和事件派发路径，事件 `isTrusted` 为 `true`。未开启 layout 时沿用当前 Mock 几何命中能力，不会因此自动获得完整浏览器布局。

轨迹按你传入的点逐点命中元素。进入/离开元素时走原生 `over/out`、`enter/leave` 边界与相容鼠标/指针事件，再处理移动与正常捕获/冒泡；不是仅给document发一个mousemove。`mouseenter/leave`本身不冒泡，观察时可用捕获监听。只传起点和终点不会自动插出中间路径，也不保证命中两点之间所有元素；需要沿途交互就传完整采样轨迹。运行时不会仅因移动自动生成down/up/click或主动改变焦点，页面监听器仍可执行自己的操作。

S134补充真实跨三个元素的Huaibao轨迹回归，验证每点目标、边界先于新目标移动、trusted/view及纯移动不产生点击；整合状态与原始证据见S134报告（内部历史记录：`doc/reports/INPUT_EVENTS_20261016.md`）。移动本身不要求输出画面，几何输入代际不变时复用现树；DOM/CSS/滚动等实际输入改变后才按需更新几何。

返回值沿用 `clock.advance` 的 `{now, advancedMs, tasks, frozen}`，完成后保持冻结，需要恢复正常时间速率时调用 `clock.resume()`。坐标必须是有限数，偏移非负，未知点字段、倒序偏移、只传一项 screen 坐标或超过点数限制会抛错；任务执行/预算失败则拒绝 Promise，已派发的事件不会撤回。页面内使用相同参数调用 `await huaibao.input.mouseMove(points)`。

任意 trusted 事件仍使用已有扩展：`huaibao.events.create('MouseEvent', 'mousemove', init)` 与 `huaibao.events.dispatch(target, event)`。普通 `new MouseEvent()` / `target.dispatchEvent()` 的语义不改变。自建单个事件不等于运行完整鼠标输入流程。

S134已限定验收原生字段/输入合同，范围内WPT112/113及剩余送键时序、实时oracle边界见专项报告。连续移动按实际 `screenX/screenY` 差值计算 `movementX/Y`，不能在记录的屏幕原点改变时仍仅按client差值。例如：

```js
await page.huaibao.input.mouseMove([
  { x: 100, y: 200, screenX: 500, screenY: 600, timeOffsetMs: 0 },
  { x: 101, y: 200, screenX: 503, screenY: 602, timeOffsetMs: 1 },
]);
// 第二个mousemove的movement为[3, 2]，而不是client差值[1, 0]。
```

参数、返回Promise及错误规则沿上文，不新增方法；此例需落在当前可命中的元素内。旧版反例与新实现验收状态见S134报告（内部历史记录：`doc/reports/INPUT_EVENTS_20261016.md`）。

## 原生生成轨迹与直接移动

`huaibao.input.generatePath(from, to, options?)` 在Rust中同步生成普通点数组，不派发事件、不推进时间。`huaibao.input.mouseMoveTo(from, to, options?)` 在Rust中生成后直接进入既有原生输入/时钟步进，返回与mouseMove相同的Promise结果。Node同名方法均返回Promise，参数经既有ABI传入Core；不在包装中执行生成器、不依赖CDP。 参数和实际使用边界见下文及[输入分册](HUAIBAO_INPUT.md)。

```js
// 页面内：生成数据与实际移动各自独立。
const points = huaibao.input.generatePath({x:20,y:30}, {x:280,y:180}, {seed:17,durationMs:1200});
console.log(points);
await huaibao.input.mouseMoveTo({x:20,y:30}, {x:280,y:180}, {seed:17,durationMs:1200});
huaibao.clock.resume();
```

```js
// Node：只传端点/参数，整个生成与执行都在Rust。
const points = await page.huaibao.input.generatePath({x:20,y:30}, {x:280,y:180}, {seed:17});
const result = await page.huaibao.input.mouseMoveTo({x:20,y:30}, {x:280,y:180}, {seed:17,durationMs:1200});
await page.huaibao.clock.resume();
```

必须先await mouseMove/mouseMoveTo再resume。`const result=huaibao.input.mouseMoveTo(...)`得到的是Promise，紧接resume会因推进事务仍活动而抛TypeError；这是保留的保护，不应移除。页面Console应写`const result=await huaibao.input.mouseMoveTo(...)`，完成后再`huaibao.clock.resume()`。

生成器返回的x/y是曲线f64数学值；普通MouseEvent的screen/client/page/x/y按Chromium原生getter向下取整，offset独立round；PointerEvent常规移动保留小数，click/auxclick/contextmenu走整数分支，movementX/Y则两类都按long整数。不能将生成器点列/所有事件/时间统一取整或仅格式化预览。`Date.now()`本来为整数毫秒，截图末尾打印它不等于event.timeStamp；高精度时间沿原有100/5µs策略及浮点表示保持。

from/to为仅含有限数值x/y的普通对象，坐标单位为根视口CSS像素，保留负值。options可省略，支持下表；显式null、未知own键（包括不可枚举/Symbol）、错误数值及结果超限抛TypeError，Node交付为Promise拒绝。页面/独立JS中已知可选字段undefined视为省略；Node包装沿既有JSON边界，不接收对象属性undefined，应直接省略键。透明Proxy不作两语言等价保证。同步生成返回至少2点、至多10000点的`{x,y,timeOffsetMs}[]`，首点偏移0、时间非递减、端点精确、中间点为整数像素且相邻不重复；零距离为两点同坐标。轨迹特征见[输入分册](HUAIBAO_INPUT.md#input-generatepath)。生成不含screen字段，执行时采用已有虚拟窗口映射。

| 参数 | 含义/缺省 | 拒绝条件 |
| --- | --- | --- |
| seed | uint32固定种子；缺省从平台随机源取一次、本次生成独立使用 | 非整数、负数、超过4294967295 |
| spreadOverride | 控制点法向最大偏移（像素），0为直线；缺省`min(120,max(2,距离×0.25))` | 负值或非有限 |
| moveSpeed | 平均速度px/ms，总时长=弧长/moveSpeed（有过冲时修正段按一半速度）；缺省按Fitts定律随距离计算 | 非正、非有限；自然时长超86400000000ms |
| durationMs | 总虚拟时长，帧距仍约16.7ms、点数随之变化；缺省用自动计算的时长 | 非有限、超0..86400000000 |
| targetWidth | Fitts的目标宽度W（px）；缺省profile.fitts.defaultWidth或32；只影响profile与回放时长 | 非有限、≤0、>10000 |
| profile | 个人鼠标参数，见[个人校准](HUAIBAO_INPUT.md#input-personal-profile) | null、结构/范围错误、与spreadOverride同用 |
| replay | `{library, fallback?}`回放真人轨迹，见[loadTraceLibrary](HUAIBAO_INPUT.md#input-loadtracelibrary) | null、未知库id、fallback非法、与spreadOverride/moveSpeed同用 |

mouseMoveTo与mouseMove一样完成后保持冻结，恢复真实速率需resume；中途到期timer按时间执行，回调/预算失败Promise拒绝，已派发事件不撤回。from是显式起点，不自动读取当前鼠标位置；曲线不避障或自动限制在视口内。仅移动，不自动点击、拖拽、查找元素或滚动。命中精度仍取决于当前几何能力，生成器不引入画面输出。路径形状沿用ghost-cursor的随机贝塞尔思路，时长、速度曲线、帧采样与过冲为本地实现；不是上游完整GhostCursor控制器，也不承诺同上游随机轨迹逐点相同。[上游许可](../doc/references/GHOST_CURSOR_LICENSE.txt)随衍生部分分发保留。

独立单文件[`scripts/ghost-cursor.mjs`](../scripts/ghost-cursor.mjs)使用同参数的命名导出generatePath，可由Node或浏览器ESM导入，不依赖Node/DOM/Puppeteer，也不派发事件。缺省随机需要crypto.getRandomValues；缺少时传seed即可。Node测试：

```js
import {generatePath} from './scripts/ghost-cursor.mjs';
const points = generatePath({x:20,y:30}, {x:280,y:180}, {seed:17,durationMs:1200});
await page.huaibao.input.mouseMove(points);
await page.huaibao.clock.resume();
```

普通浏览器仅导入纯生成器/预览，不具备Moli的huaibao原生入口。项目根启动`python -m http.server 8080 --bind 127.0.0.1`后手动打开`http://127.0.0.1:8080/Huaibao/examples/input/ghost-cursor-demo.html`可预览；Node运行`node scripts/ghost-cursor.test.mjs`自检。预览只绘制生成点，不模拟trusted事件。human_mouse与HumanMoveMouse待定，本轮不安装其依赖或模型。

## Node 接管并回填

开发包使用 `require('./bindings/node')`；发布包使用 `require('./bindings/node/release')`。以下代码保存为仓库根目录的 `.mjs` 后运行：

```js
import {createRequire} from 'node:module';
const require = createRequire(import.meta.url);
const {createBrowser} = require('./bindings/node');
const browser = await createBrowser({libraryPath: require('node:path').resolve('target/quick-dev/huaibao.dll')});
const page = await browser.newPage();
await page.huaibao.network.enable({mode: 'pause', urls: ['https://example.com/api/*'], timeoutMs: 30000});
const stop = page.huaibao.network.onRequest(async request => {
  console.log(request.url, request.method, request.headers, request.body);
  await request.fulfill({status: 200, headers: [['content-type', 'application/json']], body: Buffer.from('{"ok":true}')});
});
try {
  await page.goto('https://example.com/');
  await page.evaluate("fetch('/api/test').then(r => r.json())");
} finally {
  await stop();
  await page.close();
  await browser.close();
}
```

快照包含 `id/url/method/headers/body/mode`。`headers` 是二元组数组，保留重复项；Node `body` 是独立拥有的 Buffer，页面 `takeRequest()` 的 body 是 Uint8Array。不要把 headers 转成普通对象后丢掉重复项。

`network.enable({mode, urls, timeoutMs})` 的默认值为 `mode:'pause'`、`urls:[]`（全部匹配）、`timeoutMs:30000`。URL 模式由 Rust 资源策略匹配器处理，例如 `https://example.com/api/*`；不是 JavaScript 正则表达式。等待决策的真实超时必须是 1–3600000ms 的整数；已开启时再次 enable 会失败，应先 disable。`disable()` 取消全部未决请求，返回空；`state()` 返回 `{enabled}`。

`nextRequest(timeoutMs = 30000)` 的参数也是 1–3600000ms 的真实等待上限；它只控制宿主等快照的时间，与 enable 配置的请求决策期限分别生效。超时、关闭或接管被禁用时 Promise 拒绝，不返回空快照。一次接管会话只选一个消费者，避免 `onRequest` 与手动 `nextRequest` 竞争取走请求。

决策二选一使用：安装 `onRequest(handler)` 持续接收，或手动 `await nextRequest(timeoutMs)` 取一条。页面侧是同步 `huaibao.network.takeRequest()`，无请求返回 `null`。一个 ID 只能成功完成一次：

- `request.continue()`：由原生网络层正常发送。
- `request.abort()`：终止原请求。
- `request.fulfill({status, headers, body})`：不发送该次请求，回填完整响应，使页面继续。

Node 三种决策均返回 Promise，await 完成即表示原生已接收决策；页面侧为 `huaibao.network.continue(id)`、`abort(id)`、`fulfill(id, response)`，成功返回 `null`。`status` 必须是 100–599 的整数，headers 默认空数组、每项为合法 HTTP 头的字符串二元组，body 默认空字节；Node 接受 Uint8Array/Buffer，页面接受 Uint8Array。非法参数、失效 ID、超时后的迟到决策或重复完成均报错。ID 为正安全整数，不自行复用。

`fulfill.body` 接受**已解码的应用正文字节**，不接受 gzip/br 压缩 wire 包或流。若宿主 HTTP 客户端已自动解压，应直接传其输出正文；响应头可保留原始 Content-Encoding/Content-Length，原生回填沿已解码正文管线处理。

`mode: 'capture'` 用于“只拿请求后关闭”：快照交付给宿主时原页面请求终止；可关闭 Page/Browser，宿主保留的 Buffer 仍可用。宿主随后自行发送与页面解耦，不能再用该 ID 回填已关闭的 Page。需要异步处理后回填时用 `pause` 并保持 Page 存活。

只取请求后关闭的 Node 片段，假定当前 Page 的脚本随后会发出匹配请求：

```js
await page.huaibao.network.enable({mode: 'capture', urls: ['https://example.com/api/*']});
const request = await page.huaibao.network.nextRequest(30000);
await page.close();
console.log(request.url, request.method, request.headers, request.body);
// 这里可把独占请求字节交给宿主自己的发送逻辑；不能再对该 ID 回填。
```

页面侧没有等待通知 API；在已有原生调度把请求排入队列后取出并决策：

```js
const request = huaibao.network.takeRequest();
if (request !== null) {
  huaibao.network.fulfill(request.id, {
    status: 200, headers: [['content-type', 'text/plain']],
    body: new Uint8Array([111, 107])
  });
}
```

该片段用于已开启的 pause 会话；不能在等待同一请求的 fetch Promise 之后才取请求。需要持续接收、宿主异步处理再回填时，优先使用上述 Node 独立通知通道。专用 Worker 的请求被所属 Page 接管，Worker 不直接配置网络控制。

Node handler 可以并行执行。handler 抛错会保存到 `page.huaibao.network.lastError` 并禁用接管、取消未决请求；不会默默替用户回填。关闭 Page、禁用接管或到期同样取消未决请求。不要在 handler 中等待同 Browser 的普通 `evaluate/goto` 队列来完成正在等待的请求；先决策该请求。

既有本地文件/目录与阻止规则优先，命中后不会进入待发送接管。HTTP 重定向每一跳都会重新进入发送前判断。接管不包含 WebSocket、代理 CONNECT 或传输层自动生成的 HTTP/2 伪头。

当前上限为 128 条未决请求、聚合 32MiB、单正文 16MiB、headers 8MiB/4096 项，以及 ABI JSON 32MiB。超限拒绝，不能当作无限缓存使用。以上预算同时覆盖 capture 排队期间持有的快照。

## console 与堆统计

console 按浏览器真实成员创建顺序安装；DevTools 展开时的字母排序不是 `Object.keys(console)` 的顺序。Window 与 Worker 共用一份方法声明；Window 暴露 `console.memory`，Worker 不暴露。

`console.memory` 和 `performance.memory` 共用当前 isolate 的真实统计来源，每次返回独立 MemoryInfo 快照。按 Chromium 精细模式使用 50ms 真实时间缓存：

| 字段 | 来源 | 变化规律 |
| --- | --- | --- |
| `jsHeapSizeLimit` | `newPage({memory:{jsHeapSizeLimit}})` 指定值；缺省为 V8 heap size limit | 当前 Realm 的稳定可见上限 |
| `totalJSHeapSize` | V8 physical heap + external memory | 随堆容量和外部内存变化 |
| `usedJSHeapSize` | V8 used heap + external memory | 随分配和 GC 变化 |

两入口相邻读取通常共享同一缓存样本，不承诺任意两次跨采样边界的数值原子相等。不会按读取次数、虚拟时间或随机数造增长，也不自动触发 GC。这里统计 JS 堆及对应 external memory，不等于 Node 进程 RSS、Rust 所有分配或整台机器内存。

浏览器可见堆上限与proxy同级独立传入，不放在指纹JSON中；profile旧位置不生效。当前完整参数、模式、文件缓存及CDP/DLL同配置示例见[Moli配置使用手册](MOLI_CONFIGURATION.md)。

```json
{"memory":{"jsHeapSizeLimit":4395630592}}
```

Node 完整 Page 配置片段，`browser` 为已创建的 Browser；UA、UAData 和堆上限均独立于 profile：

```js
const page = await browser.newPage({
  proxy: 'http://127.0.0.1:7897',
  userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/155.0.0.0 Safari/537.36',
  userAgentData: {
    brands: [{brand: 'Chromium', version: '155'}], mobile: false, platform: 'Windows',
    uaFullVersion: '155.0.0.0', fullVersionList: [{brand: 'Chromium', version: '155.0.0.0'}],
    platformVersion: '15.0.0', architecture: 'x86', model: '', bitness: '64', wow64: false, formFactors: ['Desktop'],
  },
  memory: {jsHeapSizeLimit: 4395630592},
  fingerprint: {name: 'desktop', cap: 'shape', profile: {navigator: {deviceMemory: 16}}},
  resources: {blockTypes: ['Image', 'Font']},
});
console.log(await page.evaluate('({ua:navigator.userAgent,limit:performance.memory.jsHeapSizeLimit,deviceMemory:navigator.deviceMemory})'));
await page.close();
```

`newPage` 返回 `Promise<Page>`，无效配置拒绝。memory 上限必须是正 JS 安全整数字节，字符串、null、小数、0、负数或越界值在创建 Page 前报错；不提供时保留本 V8 的真实值。该值只改变两处 MemoryInfo 快照中的可见上限，不改变实际 V8 堆容量、GC 或分配预算；used/total 仍用真实采样，不按该上限伪造比例。不同 Page 独立，iframe 继承所属 Page 的配置；`navigator.deviceMemory` 仍由 profile 配置，不是此处堆上限。

UAData 至少包含 `brands/mobile/platform`，其余上述高熵字段可选，并须配非空 userAgent；非法字段类型或 HTTP 头注入内容令创建拒绝。相同 UAData 输入生成原生 JS 结果与整组 Client Hints，不提供独立 raw sec-ch-ua 第二来源。旧 profile 的 UA/UAData 不生效，也不自动补齐高熵字段；当前默认wreq Chrome154 TLS/H2套件不会随 UA 版本改变。完整输入类型和文件用法见 [Node 手册](../bindings/node/README.md)。

长驻进程修改指纹文件后，先 `await browser.refreshAssets()` 再创建新Page；既有Page保留绑定的profile。

刷新指纹不会改这三个独立输入；需要另一份 UA/UAData/堆上限时，直接用新顶层参数创建 Page。Node 只经既有 JSON ABI 调用 Rust，不注入 JS shim，也不需要为输入字段重新编译 NAPI。

Chromium 统计口径参考：[memory_info.cc](https://raw.githubusercontent.com/chromium/chromium/main/third_party/blink/renderer/core/timing/memory_info.cc)。 本页不提供额外时区配置或used/total的固定基线、随机模拟。

## 时间戳精度与推进

原生`performance.now()`、事件`timeStamp`、`huaibao.clock.state().performanceNow`使用同一单调坐标；普通页面100µs、真实跨源隔离页面5µs，根据内部策略自动选择。原点与当前时刻分别收敛再作double减法，浮点尾数不是额外有效精度，不要求固定显示一位小数。单调坐标从“开机时刻”算起，开机时长由每个宿主进程在2小时到7天内随机取一次，同进程的所有Page共用，尾数大小因此与真实Chrome相当（如`19.200000002980232`）。`performance.timeOrigin`按同样精度收敛（普通页面为0.1ms）；`performance.timing`、`chrome.csi()`为整毫秒，`chrome.loadTimes()`为整毫秒换算的秒。`Date`仍返回其原有毫秒语义，网络/GC/宿主超时仍使用真实时间。

```javascript
huaibao.clock.freeze();
let count = 0;
const id = setInterval(() => count++, 100);
const before = performance.now();
await huaibao.clock.advance(10000);
clearInterval(id);
console.log(count); // 100：按虚拟期限执行，不真实等待10秒
console.log(performance.now() - before); // 约10000，可能有收敛及浮点减法误差
console.log(huaibao.clock.state().performanceNow); // 与当前performance.now同一时间轴
huaibao.clock.resume();
```

参数、Promise返回、maxTasks/timeoutMs错误及暂停保留剩余延迟合同沿上文；计时精度不等于每次读数的显示小数位。

## 更新记录入口

变更时间、原实现问题、修改原因、影响/迁移、构建与行为证据，请查看[Huaibao更新记录](../doc/references/HUAIBAO_UPDATES.md)。Page创建配置的变更请查看[Moli更新记录](../doc/references/MOLI_IMPROVEMENTS.md)。本手册和分册只维护当前用法；计划和阻塞状态见[执行计划](../PLAN/EXECUTION_PLAN.md)。

<a id="host-session-controls"></a>
## 宿主会话操作

`await page.huaibao.cookies({ domain }?)` 读取当前 Page 独立 Cookie 存储里的全部有效 Cookie，包含正常存储的第三方域和 `HttpOnly` 条目。`domain` 可省略或传 `null`，返回全量。过滤输入为域名或 IP，忽略开头的点，规范化后与存储域精确匹配。无匹配返回空数组，非法域名及关闭的 Page 拒绝。每项包含 `name`、`value`、`domain`、`path`、`expires`、`httpOnly`、`secure`、`sameSite`。`expires` 是 Unix 秒，会话 Cookie 为 `null`。`sameSite` 为 `Strict`、`Lax`、`None` 或 `null`（未显式设置）。

`await page.huaibao.setCookie('a=1; b=2')` 向当前 Page 的原生 Cookie jar 批量写入，返回本次解析的键值对数量。空白页先暂存，等第一次 HTTP(S) `goto()` 前按目标主机写入，所以首个请求就可带上 Cookie。已有 HTTP(S) 文档时立即按当前主机写入。每条是普通、当前主机专用、`Path=/` 的会话 Cookie。语法里的分号分隔 Cookie，值里的第一个 `=` 之后都属于值。格式不合法或任何一条被原生仓库拒绝时整批不写入；空白页的目标域策略错误在 `goto()` 时报出。`cookies()` 返回当前 jar 中已经适用的记录，空白页尚未绑定的条目在首次导航后才能读回。清理 Page 会清除旧 jar 和未绑定的 Cookie。 [本地回环示例](examples/host-controls/cookie-timezone-node.mjs)

`await page.huaibao.pause()` 和 `await page.huaibao.resume()` 无参数，幂等返回 `{paused:true}` 和 `{paused:false}`。命令在宿主的普通 Page 队列中等待之前操作完成，再进入 renderer 的任务边界。暂停保留任务，关闭新 HTTP 发送，停止页面和所属 Dedicated Worker 的定时器和事件交付。已发出的 HTTP 可以完成传输，页面收到结果的时点延后到恢复后。恢复保留暂停前的时钟速率及剩余定时器时间。已有虚拟时钟事务或 Worker 无法及时到达任务边界时，暂停报错并恢复原状态。

`await page.huaibao.dom()` 在暂停期间直接读取主文档 HTML，返回字符串。Cookie 读回、DOM 读回和关闭都可用。`goto()`、`evaluate()`、`addInitScript()` 暂停期间拒绝。已发出的 HTTP 更新 Cookie 存储的时刻由原请求决定。共享或后台 Worker 有独立的执行生命周期。

完整例从仓库根目录运行，须配有对应版本 Node SDK 和 DLL。示例自己启动本地 HTTP 服务器，结束时关闭 Page、Browser 和服务器。 [宿主会话示例](examples/host-controls/node.mjs)

<a id="page-reset"></a>
## page.reset

`await page.reset(options?)` 仍使用同一个宿主 `page` 对象。Rust 先准备新的空白会话，再释放旧文档和 Page 自有任务、网络控制、Cookie、站点存储、缓存分区及初始化脚本。调用成功后旧拦截句柄和订阅失效，新的 `page.huaibao.network` 对应干净网络控制器。正在执行的 Node 回调由调用方自然结束；用户显式配置的外部资源文件和共享磁盘缓存按对应资源配置加载。

`options` 为 `newPage()` 字段的顶层补丁。省略、`{}` 或未提供的字段沿用最近成功的配置；传入 `fingerprint` 时整份替换，`resources` 同样整项替换。`baseDir` 显式传入时按 SDK 的创建规则解析。`timeZone` 可以随重置更新，非法值保留旧会话。重置是组合清理/创建命令，耗时需要和实际 DLL 的 `close()` 加 `newPage()` 对照。

等待 `reset()` 后再执行普通 Page 操作。第二次并发重置或在重置期间提交的普通 Page 操作拒绝。重置进入普通队列，已提交的工作会先结算。若 `onResponse` 正在等待解析前决定，先返回拒绝或调用该订阅的 `stop()`，再在 `goto()` 外层调用 `reset()`。 [重置与正文批准完整例](examples/host-controls/reset-node.mjs)

对于直接提交 ABI JSON 的宿主，`{op:'resetPage',page,options}` 成功返回 `{session}`。初始网络控制的会话代号为 0，重置后的 `huaibaoNetwork` 控制命令必须携带返回的 `session`。SDK 已处理代号传递和旧回调解绑。批准通道中的 `startApproval`、`nextApproval`、`decideApproval`、`stopApproval` 与 `goto` 的 `approval` 字段绑定同一安全整数。批准代号在同一会话中递增，`decideApproval.accepted` 只有布尔 true 才放行。
