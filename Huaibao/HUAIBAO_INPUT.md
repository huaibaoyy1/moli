# Huaibao 输入与轨迹

入口索引：[总手册](HUAIBAO_CONTROLS.md)；启动、fixture与示例运行方式：[公共启动器](HUAIBAO_QUICKSTART.md)。本文依据当前dev Core与`bindings/node/index.js`，不代表磁盘上的旧release已同步。

页面入口为`huaibao.input`，Node入口为`page.huaibao.input`。以下Node代码在公共启动器已导航到`/fixture`的`try`内运行，可直接使用`page/baseUrl/assert`；每个例都是独立完整表达式。页面例在同一fixture页面Console执行。没有创建标准事件或替换标准方法来模拟输入。

```text
generatePath[同步计算；不推进时间、不移动]
 -> 点数组 -> mouseMove[校验后进入Page原生推进事务]
mouseMoveTo[原生生成；不绕公开generatePath]
 -> 同一原生推进事务 -> 命中/hover/pointer/mouse状态 -> Promise结果
 -> finally恢复时钟[必须等事务完成；不能与另一次推进并行]
```

轨迹点是Page根视口坐标，不是元素局部坐标；跨iframe命中由原生路由处理。负坐标保留，不自动滚动、寻找元素、点击或按键。移动与到期timer共用Page逻辑时间，网络超时、GC和真实CPU耗时不随之加速。推进失败不回滚已发生的事件；调用方需要自行处理页面状态。

<a id="coordinate-click"></a>
## 可选的开发版CDP坐标示例

DLL及页面自动化优先使用下文的原生 `input.click/pointerDown/pointerUp`，无需CDP。本节只保留开发EXE协议调试例：通过CDP `Input.dispatchMouseEvent` 依次移动、按下、释放，需真实布局。[click.mjs](examples/input/click.mjs) 是独立的协议示例，不是DLL入口。

在仓库根的终端一启动服务：

```powershell
.\target\quick-dev\moli.exe serve --host 127.0.0.1 --port 9333 --layout
```

终端二运行自带的本地示例，无需填写网址或坐标：

```powershell
node Huaibao/examples/input/click.mjs
```

预期输出包含 `dispatched:true`、`passed:true`、`x:145`、`y:100` 和 `result:{probe:"native-click",trusted:true,closed:true}`。脚本自动创建本地HTTP页，在iframe的closed shadow内放置按钮，点击后检查内部监听结果。它会关闭自己创建的Context/Page和HTTP，保留终端一的Moli服务；用完在终端一按Ctrl+C退出。

实际使用时替换网址和主页面视口CSS坐标，例如：

```powershell
node Huaibao/examples/input/click.mjs https://example.com/ 500 300
```

此命令新建Page、等待页面load、在(500,300)点击一次，然后关闭该Page。输出 `dispatched:true` 仅代表输入命令完成，实际业务结果需要自己检查。服务端口变化时设置 `$env:MOLI_ENDPOINT='http://127.0.0.1:新端口'`。缺服务、未开启真实布局、参数错误或协议失败会非零退出；没有真实布局时不可用，勿用脚本dispatchEvent替代通过。

接入已有CDP Page时，复用 [完整脚本](examples/input/click.mjs) 导出的 `clickAt(send,x,y)`；`send` 必须绑定该Page的sessionId，例如 `(method,params)=>cdp.send(method,params,sessionId)`。它不是Node DLL的 `page.huaibao` 方法，也不能在页面Console里直接调用CDP发送函数。

坐标使用根视口CSS像素，不是屏幕坐标或文档滚动坐标，不乘devicePixelRatio。iframe内点击也传根视口坐标，原生层进入子frame并换算；closed模式不需要改成open。同源且没有缩放/旋转时，子元素中心可换算为 `frameRect.left + frame.clientLeft + childRect.left + childRect.width/2`，y同理；多层逐层换算。复杂变换或无法通过JS查询的closed/跨源内部节点，应使用已确定的根视口位置；当前没有自动穿透选择器或自动寻找点击点的接口。

<a id="element-input-position"></a>
## 元素输入的定位规则

`input.click`、`input.pointerDown` 与带目标的 `input.pointerUp` 共用以下规则：

1. 鼠标当前位置（上一次原生输入或轨迹的终点）命中目标或其后代、且没有被其它元素盖住时，原地操作：不滚动、不移动，不补 mousemove。
2. 否则把目标按最小距离滚入视口：已经完整可见就不滚；不在视口时只滚到刚好露出，不强制居中。随后取目标第一个可见矩形的中心（取整），验证该点命中目标，再移动过去（一次 mousemove）并操作。

想要拟人的点击，先用 [input.mouseMoveTo](#input-mousemoveto) 沿轨迹把鼠标移到元素内某点，再调用点击或按下，就会按规则 1 原地操作。规则 2 的滚动由原生滚动完成，不产生 wheel 事件，也不会移动鼠标。CDP 的元素点击不使用这套规则。

<a id="input-click"></a>
## input.click

**参数**：页面 `await huaibao.input.click(target)`，target为同Page的真实Element或原始CSS字符串；字符串按 `huaibao.dom.queryAll` 的范围和顺序取首个元素，包含open/closed shadow、已加载同源/跨源iframe及嵌套。Node `await page.huaibao.input.click(selector)` 只传字符串，真实Element在page.evaluate内使用。只接收一个目标，不接收坐标对象或额外options。

**返回**：Promise输入快照 `{now,advancedMs,tasks,frozen}`。原生先按[元素定位规则](#element-input-position)确定点击点，再完成按下与抬起（需要移动时先补一次mousemove），由既有引擎生成pointer及兼容mouse事件、click、capture和默认动作。事件isTrusted=true，不调用公开HTMLElement.click或JS dispatchEvent。当前是鼠标左键单击，非触摸/笔、右键或双击接口。

离散动作结束恢复调用前的时钟运行/冻结状态，`frozen`反映实际结束状态；不会因为点击而意外冻结原本运行的页面。已经冻结时仍保持冻结。`tasks`是调度任务数，不是事件数；必须await操作后再发起下一次推进或输入。
Promise完成只表示输入阶段结束；取消事件、禁用控件和命中变化仍可能影响click与默认动作，业务结果需要另外检查。

**错误**：缺省/非法目标、无匹配或跨Page对象同步TypeError，非法CSS沿用SyntaxError；关闭/退役owner、无真实布局、目标离树、无可点击矩形、遮挡、并发推进、已有按压或真实5秒预算失败拒绝Promise。已发生的事件不回滚，不自动重试。失败或文档变化后的剩余阶段不会补发到后继文档。新嵌入Page默认使用按需真实布局；开发CLI需`--layout`。按需布局会在几何/输入请求时计算真实布局，不是Mock坐标估算。

**预期**：完整例收到一次trusted click。结束移除自建按钮；原始标准HTMLElement.click行为保持不变。

<!-- huaibao-example:input.click:page -->
```js
await (async()=>{
  const button=document.createElement('button');button.style.cssText='position:fixed;left:20px;top:20px;width:100px;height:40px;z-index:2147483647';document.body.appendChild(button);
  let count=0,trusted=false;button.onclick=event=>{count++;trusted=event.isTrusted};
  try{const result=await huaibao.input.click(button);if(count!==1||!trusted)throw Error('native click failed');return {count,trusted,frozen:result.frozen}}finally{button.remove()}
})()
```

<!-- huaibao-example:input.click:node -->
```js
await (async()=>{
  await page.evaluate(`(()=>{const button=document.createElement('button');button.id='native-click-demo';button.style.cssText='position:fixed;left:20px;top:20px;width:100px;height:40px;z-index:2147483647';button.onclick=event=>globalThis.nativeClickTrusted=event.isTrusted;document.body.appendChild(button)})()`);
  try{await page.huaibao.input.click('#native-click-demo');const trusted=await page.evaluate('nativeClickTrusted');assert.equal(trusted,true);return trusted}finally{await page.evaluate("document.getElementById('native-click-demo')?.remove();delete globalThis.nativeClickTrusted")}
})()
```

<a id="input-pointerdown"></a>
## input.pointerDown

**参数**：页面 `await huaibao.input.pointerDown(target)`，Element/CSS规则与click相同；Node `await page.huaibao.input.pointerDown(selector)`。当前仅鼠标左键，无其他参数。

**返回**：Promise输入快照，按[元素定位规则](#element-input-position)确定按下点后按下（需要移动时先补一次mousemove），生成pointerdown及兼容mousedown；不自动释放。按压状态属于Page的原生鼠标，期间的mouseMove/mouseMoveTo保留buttons=1，支持后续移动/capture。结束后保持调用前时钟状态；运行状态下可正常等待timer，再调用pointerUp。

**错误**：参数/选择器和几何错误同click；已有按钮按下或并发推进拒绝，既有按压不因重复pointerDown而被清除。输入已开始后发生失效/异常时清理按压及捕获状态，不回滚已经交付的事件。必须await，不并行提交多个动作。

**预期**：按下后收到pointerdown而无click，释放后收到pointerup和click；结束清理节点。

<!-- huaibao-example:input.pointerDown:page -->
```js
await (async()=>{
  const button=document.createElement('button');button.style.cssText='position:fixed;left:20px;top:20px;width:100px;height:40px;z-index:2147483647';document.body.appendChild(button);const seen=[];
  for(const type of ['pointerdown','pointerup','click'])button.addEventListener(type,event=>seen.push([type,event.isTrusted]));
  try{await huaibao.input.pointerDown(button);if(seen.some(row=>row[0]==='click'))throw Error('released too early');await huaibao.input.pointerUp();if(seen.map(row=>row[0]).join(',')!=='pointerdown,pointerup,click'||seen.some(row=>!row[1]))throw Error('native press failed');return seen}finally{button.remove()}
})()
```

<!-- huaibao-example:input.pointerDown:node -->
```js
await (async()=>{
  await page.evaluate(`(()=>{const button=document.createElement('button');button.id='native-down-demo';button.style.cssText='position:fixed;left:20px;top:20px;width:100px;height:40px;z-index:2147483647';globalThis.nativeDown=[];for(const type of ['pointerdown','pointerup','click'])button.addEventListener(type,event=>nativeDown.push([type,event.isTrusted]));document.body.appendChild(button)})()`);
  try{await page.huaibao.input.pointerDown('#native-down-demo');await page.huaibao.input.pointerUp();const seen=await page.evaluate('nativeDown');assert.deepEqual(seen,[['pointerdown',true],['pointerup',true],['click',true]]);return seen}finally{await page.evaluate("document.getElementById('native-down-demo')?.remove();delete globalThis.nativeDown")}
})()
```

<a id="input-pointerup"></a>
## input.pointerUp

**参数**：页面 `await huaibao.input.pointerUp(target?)`；省略/undefined在当前根视口鼠标位置释放，不重新查询原按下元素。提供Element/CSS时按[元素定位规则](#element-input-position)确定释放点，需要时在保持按压状态下先移动过去，再释放；Node `await page.huaibao.input.pointerUp(selector?)`。null不表示省略，多个参数拒绝。

**返回**：Promise输入快照，生成pointerup及兼容mouseup，符合既有按下/释放规则时产生click。实际接收者仍服从命中、pointer capture和frame按压路由，不通过强制dispatch到指定节点伪造结果。原时钟运行/冻结状态保持；mouseMove原有结束冻结合同不变，使用轨迹移动后可按需clock.resume。

**错误**：没有原生pointerDown记录或左键未按下拒绝；按下所属文档导航/退役后清理状态并拒绝，不向后继文档补发up/click。目标参数错误同步抛错；真实释放过程的失效/几何错误拒绝并清理原生按钮/capture。原元素已移除但文档仍活着时，可省略目标按当前位置释放。已发生事件不回滚，不自动重试。

**预期**：在按钮上按下并在当前位置释放，收到一次trusted pointerup；本例结束移除节点。

<!-- huaibao-example:input.pointerUp:page -->
```js
await (async()=>{
  const button=document.createElement('button');button.style.cssText='position:fixed;left:20px;top:20px;width:100px;height:40px;z-index:2147483647';document.body.appendChild(button);let released=false;
  button.onpointerup=event=>released=event.isTrusted;
  try{await huaibao.input.pointerDown(button);const result=await huaibao.input.pointerUp();if(!released)throw Error('pointerup missing');return {released,frozen:result.frozen}}finally{button.remove()}
})()
```

<!-- huaibao-example:input.pointerUp:node -->
```js
await (async()=>{
  await page.evaluate(`(()=>{const button=document.createElement('button');button.id='native-up-demo';button.style.cssText='position:fixed;left:20px;top:20px;width:100px;height:40px;z-index:2147483647';button.onpointerup=event=>globalThis.nativeUp=event.isTrusted;document.body.appendChild(button)})()`);
  try{await page.huaibao.input.pointerDown('#native-up-demo');await page.huaibao.input.pointerUp('#native-up-demo');const released=await page.evaluate('nativeUp');assert.equal(released,true);return released}finally{await page.evaluate("document.getElementById('native-up-demo')?.remove();delete globalThis.nativeUp")}
})()
```

完整原生输入回归为 [pointer-run.mjs](examples/input/pointer-run.mjs)，共用 [页面脚本](examples/input/pointer-probe.js) 可由DLL page.evaluate执行。仓库根运行 `node Huaibao/examples/input/pointer-run.mjs`；需Node ≥22和包含本实现的开发EXE，无需CDP。脚本自建本地HTTP及跨源frame，执行后关闭自己的进程和服务，预期passed=true；`--output <JSON路径>`保存实际日志，`MOLI_EXE`可改EXE路径。新DLL与Node包装需配套，本轮按用户要求只构建EXE，旧DLL没有新入口。

<a id="input-mousemove"></a>
## input.mouseMove

**参数**：页面`huaibao.input.mouseMove(points)`；Node`page.huaibao.input.mouseMove(points)`。`points`是1..10000项数组，每项是普通对象（自身Realm的`Object.prototype`或null原型），必填有限数值`x/y/timeOffsetMs`，不接收未知字段（含不可枚举/Symbol键）；`timeOffsetMs`为相对此次调用开始的毫秒，首项可以大于0，整体非负且单调不减，相同时间按数组顺序执行。可选`screenX/screenY`必须成对且有限，缺省沿原生输入坐标规则派生。末偏移不超过86400000000ms。没有额外options参数。

**返回**：页面返回`Promise<{now,advancedMs,tasks,frozen}>`；Node返回解析相同对象的Promise。`now`为推进后的epoch毫秒，`advancedMs`是实际推进量，`tasks`含输入步骤和期间调度任务，不能当鼠标事件数；成功`frozen:true`。默认最多10000任务、真实超时5000ms，无自定义预算入口。

**错误**：数组/点字段/有限值/屏幕坐标配对/次序错误同步抛`TypeError`；期限、Page owner、已有推进事务错误表现为拒绝的Promise；调度任务预算、真实超时或输入执行失败拒绝，保留已执行影响。Node还受JSON参数校验及Page关闭约束，使用`await`统一捕获。

**预期**：页面例返回原生`mousemove`快照及推进结果；`isTrusted:true`，末输入坐标为`80,50`，推进至少覆盖40ms。Node例返回相同推进结构。`finally`移除监听并恢复真实速率；如果业务原先已冻结，应按原先状态决定是否恢复。

**页面**：
<!-- huaibao-example:input.mouseMove:page -->
```js
await (async () => {
  const events = [];
  const handler = event => events.push({ x: event.clientX, y: event.clientY, trusted: event.isTrusted });
  document.addEventListener('mousemove', handler);
  try {
    const result = await huaibao.input.mouseMove([{ x: 20, y: 20, timeOffsetMs: 0 }, { x: 50, y: 35, timeOffsetMs: 20 }, { x: 80, y: 50, timeOffsetMs: 40 }]);
    if (!events.length || events.at(-1).x !== 80 || events.at(-1).y !== 50 || events.some(event => !event.trusted)) throw new Error('native mouseMove result mismatch');
    return { result, events };
  } finally { document.removeEventListener('mousemove', handler); huaibao.clock.resume(); }
})();
```

**Node**：
<!-- huaibao-example:input.mouseMove:node -->
```js
await (async () => {
  try {
    const result = await page.huaibao.input.mouseMove([{ x: 20, y: 20, timeOffsetMs: 0, screenX: 120, screenY: 120 }, { x: 80, y: 50, timeOffsetMs: 40, screenX: 180, screenY: 150 }]);
    assert.equal(result.frozen, true);
    return { result };
  } finally { await page.huaibao.clock.resume(); }
})();
```

<a id="input-generatepath"></a>
## input.generatePath

**参数**：页面`huaibao.input.generatePath(from,to,options={})`；Node`page.huaibao.input.generatePath(from,to,options={})`。端点必须是普通对象（自身Realm的`Object.prototype`或null原型），仅含自身`x/y`，值为primitive有限number。options仅允许下表自有键，包含不可枚举/Symbol在内的未知键拒绝；已知可选键undefined视为缺省，显式null拒绝，不接受字符串或Number包装对象。

| 字段 | 默认与范围 |
| --- | --- |
| seed | 缺省从安全随机源取一次uint32，之后仅用局部LCG；显式整数0..4294967295可复现 |
| spreadOverride | 控制点法向最大偏移（像素）；缺省`min(120,max(2,端点距离×0.25))`；非负有限数，0为直线（仍有亚像素抖动） |
| moveSpeed | 平均速度px/ms，正有限数；总时长=弧长/moveSpeed，过冲修正段按一半速度；缺省按Fitts定律计算 |
| durationMs | 缺省使用自然时长；显式有限0..86400000000作为总时长，帧距仍约16.7ms（超过9000帧时按比例放大），末点时间精确等于它 |
| targetWidth | Fitts公式中的目标宽度W（px），有限(0,10000]；缺省取`profile.fitts.defaultWidth`，没有profile时32。只影响profile合成和回放的时长缩放，不影响缺省算法 |
| profile | 个人鼠标参数对象（schemaVersion 1，结构见下方[个人校准](#input-personal-profile)）；给出后按profile合成。与spreadOverride互斥，可与moveSpeed/durationMs/targetWidth同用 |
| replay | `{library, fallback?}`：library为[`input.loadTraceLibrary`](#input-loadtracelibrary)返回的id，fallback为`'synthetic'`（缺省）或`'error'`；从库中挑相近的真人轨迹变换后输出。与spreadOverride、moveSpeed互斥，可与profile/durationMs/targetWidth同用 |

**返回**：页面同步返回新的`{x,y,timeOffsetMs}[]`，Node包装为Promise解析同数组。2..约9600点，首末端点坐标精确保留、负坐标不钳制，时间单调不减；不移动鼠标、不派发事件、不推进时钟。零距离也先校验参数，再返回两项相同坐标，时间0和`durationMs??0`，不取随机；`durationMs:0`返回首末两点、时间都为0。

**轨迹特征**（模拟真人移动，可用固定seed复现）：
- 时长：缺省按Fitts定律`A+B·log2(弧长/32+1)`毫秒，A∈[90,130)、B∈[130,170)每条随机；约50px≈0.3s、300px≈0.6–0.9s、900px≈0.8–1.2s。
- 速度：沿弧长按最小加加速度钟形曲线，起步和到达都很慢，峰值在约30–50%处。
- 采样：约16.7ms一帧（Chrome按帧合并pointermove），帧距带±6%抖动；中间点为整数像素，位置不变的帧省略，因此起止阶段间隔可能是2–3帧。
- 路径：两个随机控制点在同侧并沿运动方向排序，叠加不超过±0.6px的法向抖动（两端为0）。
- 过冲：端点距离≥200px时约35%概率越过终点3–8%（最多40px，略有侧偏），再用一段约0.2–0.3s的修正移动回到终点。

**错误**：非法形状、缺坐标、null、未知字段、非有限数、seed/期限范围、几何中间溢出、点数或自然时长超限均`TypeError`；原生getter异常按原异常传播。显式短duration不能掩盖自然时间超过86400000000。Node JSON载体不能传undefined属性/特殊对象，应省略可选字段。透明Proxy不纳入原生/独立JS等价保证。

**预期**：固定seed两次结果一致，首尾为输入坐标，末时间300；该例不需清理输入或时钟，因为只计算数据。种子先经murmur3 fmix32打散再驱动局部LCG，路径形状沿用ghost-cursor的随机贝塞尔思路，总复杂度O(64+帧数)；不保证与上游Math.random/Bezier-js逐点一致。原生与独立JS逐步实现同一算法（含随机数抽取顺序），固定seed按1e-8容差比较。

**页面**：
<!-- huaibao-example:input.generatePath:page -->
```js
await (async () => {
  const from = { x: -10, y: 20 }, to = { x: 100, y: 80 }, options = { seed: 42, durationMs: 300 };
  const points = huaibao.input.generatePath(from, to, options);
  const again = huaibao.input.generatePath(from, to, options);
  const deterministic = JSON.stringify(points) === JSON.stringify(again);
  if (!deterministic || points.at(-1).timeOffsetMs !== 300 || points[0].x !== -10 || points.at(-1).x !== 100) throw new Error('generated path result mismatch');
  return { count: points.length, first: points[0], last: points.at(-1), deterministic };
})();
```

**Node**：
<!-- huaibao-example:input.generatePath:node -->
```js
await (async () => {
  const from = { x: -10, y: 20 }, to = { x: 100, y: 80 }, options = { seed: 42, durationMs: 300 };
  const points = await page.huaibao.input.generatePath(from, to, options);
  const again = await page.huaibao.input.generatePath(from, to, options);
  assert.deepEqual(points, again);
  assert.equal(points.at(-1).timeOffsetMs, 300);
  return { count: points.length, first: points[0], last: points.at(-1), deterministic: true };
})();
```

<a id="input-personal-profile"></a>
### 个人校准：profile 与 replay

缺省算法的参数是人群范围，不是某个人的习惯。要贴近你自己的鼠标，先录制再二选一或组合使用：

1. **录制**：在日常浏览器里直接双击打开[`scripts/mouse-calibration/recorder.html`](../scripts/mouse-calibration/recorder.html)（`file://`是安全上下文；也可在项目根运行`python -m http.server 8080 --bind 127.0.0.1`后访问`http://127.0.0.1:8080/scripts/mouse-calibration/recorder.html`），窗口最大化、缩放100%。三种模式可交替，按Esc或“停止”随时结束，录多少都行：
   - **录制点击轨迹**：灰色起点与浅蓝色目标同时出现，看清目标后点起点，再点目标（变实心）。距离40–1300px按对数均匀随机、方向0–360°连续随机，宽度12/24/48/96px。
   - **录制滚轮**：用滚轮把红条滚进虚线框再点它。
   - **自由操作**（推荐为主）：模拟网站（导航、可滚动侧栏、表单、下拉框、商品卡片、翻页），底部提示当前要点的元素（橙色实线框）与下一个（虚线框）；需要时自己滚动查找。整段连续记录：每步拆成“前置动作（点完先挪开鼠标、移到滚动区、滚动）+ 最后的瞄准移动”，瞄准移动作为真实网页样本参与拟合与建库，前置动作与停顿写进session。
   下载的`rec-*.json`放到被git忽略的`doc/evidence/mouse-calibration/`。录制内容是你本人的行为数据，不要提交或分享。建议自由操作累计500步以上（约每100步得到55–60条瞄准移动，3–4分钟），覆盖表稀的方向再少量用点击模式补；滚轮参数目前只从“录制滚轮”学，录20次以上。
2. **方案A（拟合profile与session）**：`node scripts/mouse-calibration/fit.mjs --out doc/evidence/mouse-calibration/profile.json doc/evidence/mouse-calibration/rec-*.json`，同目录另写`session.json`（动作之间的节奏，可用`--session-out`改路径）。任一参数有效样本少于30条时用缺省值，`source.fallbacks`列出这些字段；不录也可以直接用`fit.mjs`导出的`DEFAULT_PROFILE`/`DEFAULT_SESSION`。“找目标”试次（起步80ms后方向偏离目标60°以上，或过冲超过移动距离）不参与拟合，数量见`source.searchExcluded`。生成帧距按目标环境给`--frame-ms`（缺省60Hz≈16.67ms，应与Moli页面声明的刷新率一致），录制环境测到的帧距只写入`source.recordedFrameMs`。
3. **方案B（回放）**：`node scripts/mouse-calibration/build-library.mjs --out doc/evidence/mouse-calibration/library.json doc/evidence/mouse-calibration/rec-*.json`，再把库对象交给`input.loadTraceLibrary`。打印的覆盖表中标`*`的“距离×方向”格少于3条，这些移动多半会兜底合成，可针对性多录。建库按`--frame-ms`（缺省60Hz，应与Moli页面声明的刷新率一致）重采样：每帧取该帧之前最新的原始采样，录制环境的144Hz等派发节奏不进入库；帧距写入`library.source.frameMs`。回放不能按编号指定某一条：给起止点后从距离±25%、方向±30°内最相近的至多8条中按seed选一条再缩放。要原样播放某一条，把该条`points`的`[t,x,y]`平移到当前鼠标位置后交给`input.mouseMove`（`{x,y,timeOffsetMs}`，x/y为起点加偏移）；要“只从这一条里选但按新起止点缩放”，用只含它的库注册后回放。已知限制：原生回放把时间整体再缩放0.8–1.25倍，帧间隔随之伸缩（60Hz库实测页面pointermove间隔中位16.7ms、10%–90%分位15–18.9ms），不严格落在帧距上。
4. **点击时序与滚轮**：[`scripts/mouse-calibration/human.mjs`](../scripts/mouse-calibration/human.mjs)的`sampleClick(profile, rect, {seed})`给出落点、到达后停顿`dwellMs`和按住时长`pressMs`；`wheelSteps(profile, totalDeltaY, {seed})`按你的滚动节奏（每格量、段内间隔、段间停顿、偶尔回滚）返回可直接传给`input.wheel`的步骤。两者是纯JS，不派发事件。
5. **串联执行**：同文件的`perform(page, actions, options)`（Node SDK宿主用，见下例）把“点某元素/滚动/停顿/移动”串成连贯操作：停顿（按session带静止漂移）→目标在可视区时按`session.preMove`概率先往拟合出的方向挪开一段再瞄准；不在时先停一下、鼠标移进该容器、按`wheelSteps`滚动、再停一下→移动（profile合成或`replay`回放，长距离按session偶尔中途停一下）→到达后停顿→`pointerDown`→按住→`pointerUp`。它只调用已有原生入口，全程走Page虚拟时钟，不真实等待；不是`huaibao`的新方法，也不注入页面脚本模拟事件。推荐同时传`replay`（`fallback:'synthetic'`）、profile与session：判别评估（见第7步）中回放最接近真实轨迹，个人profile合成次之，缺省算法最易区分。
6. **自检**：`node scripts/mouse-calibration/pipeline-test.mjs`用合成录制跑完“拟合→生成→建库→回放→滚轮→自由操作节奏”全流程，不需要Moli、不写文件。
7. **判别评估**：`node scripts/mouse-calibration/discriminate.mjs --profile doc/evidence/mouse-calibration/profile.json doc/evidence/mouse-calibration/rec-*.json`用简单分类器（逻辑回归、AdaBoost，成对5折交叉验证）区分真实移动与“缺省算法/个人profile/回放（留出：每条只从不含自己的库里回放）”生成的同起终点轨迹，打印AUC（0.5=分不出，1=完全分得出）与主要区分特征，另有去掉事件时间节奏的“仅形状”一轮。只输出统计数字、不写文件；是简单分类器的下限检验，不代表任何真实检测系统。

**perform例**（Node SDK，工作目录为仓库根；`<SDK目录>`替换为解压后的Node SDK目录，`profile.json`/`session.json`可省略而用缺省值）：

```js
// 保存为仓库根下的 perform-demo.mjs，运行：node perform-demo.mjs <SDK目录>
import { createRequire } from 'node:module';
import { resolve } from 'node:path';
import { perform } from './scripts/mouse-calibration/human.mjs';
const { createBrowser } = createRequire(import.meta.url)(resolve(process.argv[2]));
const html = `<!doctype html><body style="margin:0"><button id="a" style="position:absolute;left:100px;top:100px">上</button><div style="height:3000px"></div>
<button id="b" style="position:absolute;left:600px;top:2400px">下</button><script>window.hits=[];for(const id of['a','b'])document.getElementById(id).onclick=e=>hits.push([id,e.isTrusted])</script></body>`;
const browser = await createBrowser();
try {
  const page = await browser.newPage({ resources: { local: [{ url: 'https://demo.test/', contentType: 'text/html', body: html }] } });
  await page.goto('https://demo.test/');
  // 连续调用时把上一次返回的 position 作为下一次的 from；options.profile/session/replay 可换成自己拟合的结果。
  const result = await perform(page, [{ click: '#a' }, { wait: 300 }, { click: '#b' }, { scroll: -500 }, { move: { x: 300, y: 300 } }], { seed: 42, from: { x: 10, y: 10 } });
  console.log(await page.evaluate('JSON.stringify(hits)'), result.position, Math.round(result.virtualMs));
  await page.close();
} finally { await browser.close(); }
```

预期：输出`[["a",true],["b",true]]`、`{ x: 300, y: 300 }`和十秒左右的虚拟时间合计，真实耗时远小于它（第二个按钮在折叠线以下，perform先滚动再点击）。选择器找不到元素时Promise拒绝（`perform: no element matches ...`），已派发的事件不回滚；结束（含失败）后自动`clock.resume()`，传`resume:false`保持冻结。已知限制：Moli当前在页面存在内容溢出的`overflow:auto`容器时，其后的绝对定位元素的子元素矩形为0×0（例如下拉菜单选项），对这类目标`pointerDown`会报`NoClickableRect`，见[执行计划S368](../PLAN/EXECUTION_PLAN.md)。

**profile结构**（未知字段、缺必填段、越界一律TypeError；完整注释见`bindings/node/index.d.ts`的`MouseProfile`）：

| 字段 | 类型与范围 | 作用 |
| --- | --- | --- |
| schemaVersion | 固定1 | 格式版本 |
| fitts | `{a 0..10000, b (0,10000], residualSd 0..2, defaultWidth (0,10000]}` | 时长`(a+b·log2(弧长/W+1))·exp(residualSd·N)`；给moveSpeed时改为弧长/moveSpeed |
| velocityShape | 21个0..1e6的数，首尾为0、至少一个为正 | 主运动的速度曲线（等分21点，峰值位置决定加减速比例） |
| primaryReach | `{mean 0.5..1.2, sd 0..0.5}` | 不过冲时主运动走到全程的比例（运行时夹到0.6..1），不足部分由修正补完 |
| submovement | `{probability, maxCount 整数0..3, durationMs}` | 修正子运动：按距离的概率表、最多次数、每次时长（对数正态） |
| overshoot | `{probability, ratio{mean 0..1, sd 0..1}, maxPx 0..10000}` | 过冲概率表、幅度比例与像素上限；过冲后至少一次修正 |
| curvature | `{bins: 恰好8项{leftProbability 0..1, ratio{mean 0..1, sd 0..1}}}` | 按方向（0°向右、顺时针，每45°一档）的弯曲侧与侧偏比例 |
| tremor | `{frequencyHz 0..50, amplitudePx 0..10}` | 法向低频手抖，两端衰减为0；幅度0关闭 |
| sampling | `{frameMs 1..1000, jitterRatio 0..0.5}` | 帧距与帧距抖动（fit.mjs按`--frame-ms`设帧距，不照搬录制环境） |
| click | 可省略或null：`{dwellMs, pressMs, landing{sdRatio 0..2}}` | 只校验，轨迹不用；供`sampleClick` |
| wheel | 可省略或null：`{notchDelta 0.001..10000, intervalMs, burstNotches, pauseMs, reverseProbability 0..1}` | 只校验，轨迹不用；供`wheelSteps` |
| source | 任意JSON | 拟合元数据，不校验 |

概率表格式为`[[距离px, 概率0..1], ...]`，1..32项、距离严格递增，区间内线性插值、两端取端点值。对数正态为`{mu -10..15, sigma 0..3}`，样本`exp(mu+sigma·N(0,1))`，例如`mu: Math.log(180)`表示中位数180ms。

**生成优先级**：给了replay且库里有相近轨迹（距离±25%、方向±30°以内，取最相近的至多8条再按seed随机选一条）时回放；没有相近轨迹时`fallback:'synthetic'`退回profile或缺省算法，结果与不带replay完全相同（选样前不消耗随机数），`fallback:'error'`抛TypeError；否则给了profile按profile合成；都没有用缺省算法。回放沿弦方向按距离等比缩放、侧向再乘0.9..1.1，时间按Fitts比例缩放（夹到0.8..1.25倍，再乘0.95..1.05），给durationMs时整体缩放到该时长。

**时间**：profile合成与回放得到的点列和缺省轨迹一样交给`mouseMove`/`mouseMoveTo`的Page虚拟时钟推进；录制时2秒完成的轨迹回放时同样是2秒逻辑时间，但真实耗时只是事件派发与timer执行的CPU时间，不会真实等待2秒。

**profile例**（页面，用最小手写profile，不依赖录制）：
<!-- huaibao-example:input.generatePath.profile:page -->
```js
await (async () => {
  const shape = Array.from({ length: 21 }, (_, k) => { const t = k / 20; return 16 * t * t * (1 - t) * (1 - t); });
  const profile = {
    schemaVersion: 1, fitts: { a: 110, b: 150, residualSd: 0.12, defaultWidth: 32 }, velocityShape: shape, primaryReach: { mean: 0.97, sd: 0.03 },
    submovement: { probability: [[100, 0.15], [1000, 0.5]], maxCount: 2, durationMs: { mu: Math.log(180), sigma: 0.3 } },
    overshoot: { probability: [[150, 0], [1000, 0.4]], ratio: { mean: 0.05, sd: 0.02 }, maxPx: 40 },
    curvature: { bins: Array.from({ length: 8 }, () => ({ leftProbability: 0.5, ratio: { mean: 0.06, sd: 0.03 } })) },
    tremor: { frequencyHz: 10, amplitudePx: 0.4 }, sampling: { frameMs: 1000 / 60, jitterRatio: 0.06 },
  };
  const from = { x: 100, y: 100 }, to = { x: 700, y: 400 };
  const points = huaibao.input.generatePath(from, to, { seed: 3, profile, targetWidth: 24 });
  const again = huaibao.input.generatePath(from, to, { seed: 3, profile, targetWidth: 24 });
  let rejected = false;
  try { huaibao.input.generatePath(from, to, { profile: { ...profile, extra: 1 } }); } catch (error) { rejected = error instanceof TypeError; }
  if (JSON.stringify(points) !== JSON.stringify(again) || points.at(-1).x !== 700 || points.at(-1).y !== 400 || !rejected) throw new Error('profile path mismatch');
  return { count: points.length, durationMs: points.at(-1).timeOffsetMs, rejected };
})();
```

预期：固定seed两次相同、末点为`(700,400)`、带未知字段的profile抛TypeError；只计算数据，无需清理。

独立Node/浏览器ESM也可导入[`scripts/ghost-cursor.mjs`](../scripts/ghost-cursor.mjs)的命名`generatePath`（同样支持profile/targetWidth/replay，回放库用同文件导出的`loadTraceLibrary`注册，注册表与原生互相独立），同参数且同步；它无Node/DOM导入、不安装全局属性。未给seed且非零距离时需要平台`crypto.getRandomValues`，缺源抛错；显式seed可在无宿主VM使用。手动预览见[`ghost-cursor-demo.html`](examples/input/ghost-cursor-demo.html)，通过HTTP服务打开；不属于Node SDK或页面`huaibao`新增方法。

<a id="input-mousemoveto"></a>
## input.mouseMoveTo

**参数**：页面`huaibao.input.mouseMoveTo(from,to,options={})`；Node`page.huaibao.input.mouseMoveTo(from,to,options={})`。from/to与seed/spreadOverride/moveSpeed/durationMs/targetWidth/profile/replay的允许字段、默认、范围、零距离及数值预算与`input.generatePath`相同；没有目标元素、点击、滚动或任意额外选项。

**返回**：页面`Promise<{now,advancedMs,tasks,frozen}>`；Node也是Promise。Rust内部生成数值轨迹后直接走`mouseMove`原生步进，不调用公开JS生成器，不返回点数组。成功后时钟处于冻结态；任务/真实超时预算同`mouseMove`。

**错误**：生成参数错误同步抛TypeError；调度错误、事务冲突、期限/预算和执行失败按`mouseMove`的Promise合同传播；Node JSON/关闭错误拒绝。不要在同Page上并发`clock.advance`、`mouseMove`或`mouseMoveTo`；先await结束再开始下一次，失败的已派发事件不回滚。

**预期**：原生按固定轨迹移动到`120,80`，结果`frozen:true`且覆盖80ms；页面例返回监听到的末坐标与trusted状态，finally清理监听和时钟。Node例先生成相同seed的预览只为展示点数，实际移动仍由Rust独立生成；不把JS点数组回传代替原生入口。

**页面**：
<!-- huaibao-example:input.mouseMoveTo:page -->
```js
await (async () => {
  let last = null;
  const handler = event => { last = { x: event.clientX, y: event.clientY, trusted: event.isTrusted }; };
  document.addEventListener('mousemove', handler);
  try {
    const result = await huaibao.input.mouseMoveTo({ x: 20, y: 20 }, { x: 120, y: 80 }, { seed: 7, spreadOverride: 0, durationMs: 80 });
    if (!last || last.x !== 120 || last.y !== 80 || !last.trusted) throw new Error('native mouseMoveTo result mismatch');
    return { result, last };
  } finally { document.removeEventListener('mousemove', handler); huaibao.clock.resume(); }
})();
```

**Node**：
<!-- huaibao-example:input.mouseMoveTo:node -->
```js
await (async () => {
  const from = { x: 20, y: 20 }, to = { x: 120, y: 80 }, options = { seed: 7, spreadOverride: 0, durationMs: 80 };
  try {
    const preview = await page.huaibao.input.generatePath(from, to, options);
    const result = await page.huaibao.input.mouseMoveTo(from, to, options);
    assert.equal(result.frozen, true);
    return { count: preview.length, end: preview.at(-1), result };
  } finally { await page.huaibao.clock.resume(); }
})();
```

<a id="input-wheel"></a>
## input.wheel

**参数**：页面`huaibao.input.wheel(steps)`；Node`page.huaibao.input.wheel(steps)`。`steps`是1..10000项数组，每项为普通对象`{deltaX?,deltaY?,timeOffsetMs}`（自身Realm的`Object.prototype`或null原型）：`deltaX/deltaY`是CSS像素（对应WheelEvent的`deltaMode=0`），正值向右/向下，省略为0；`timeOffsetMs`必填，含义、非负单调与上限同`mouseMove`。不接收未知字段或额外options参数。

**行为**：每一步在原生鼠标当前所在位置派发一次滚轮，位置是上一次原生鼠标输入（mouseMove/mouseMoveTo/click/pointerDown/pointerUp）的终点，从未输入过时为根视口`(0,0)`；不移动鼠标，buttons沿用当前按压状态。引擎把trusted `WheelEvent`发给该点命中的元素（含iframe内），没被`preventDefault`时执行默认滚动：从命中元素向外找第一个还能沿该方向滚动的容器，最后到视口，并派生`scroll`事件。滚动是瞬时完成的，没有Chrome那种平滑动画；也不派发旧式`mousewheel`事件。真实鼠标滚一格在Windows Chrome中通常是`deltaY:100`，两格间隔几十到上百毫秒。

**返回**：页面`Promise<{now,advancedMs,tasks,frozen}>`，Node是解析相同对象的Promise；时钟推进、任务预算、真实超时和完成后保持冻结的合同同`mouseMove`。

**错误**：不是数组、项数越界、缺`timeOffsetMs`、未知字段、非有限数或偏移倒序同步抛`TypeError`；Page owner、已有推进事务、期限和执行失败拒绝Promise，已派发的滚轮与已发生的滚动不回滚。关闭真实布局时命中失败拒绝。不要与`clock.advance`/`mouseMove`/`mouseMoveTo`并发。

**预期**：鼠标先移到`(100,100)`，再在0/80/150ms各滚一格`deltaY:100`；页面收到3次`isTrusted:true`、`deltaMode:0`的wheel，`scrollY`增加300。finally移除监听、滚回顶部、删除临时撑高元素并恢复时钟。

**页面**：
<!-- huaibao-example:input.wheel:page -->
```js
await (async () => {
  const spacer = document.createElement('div');
  spacer.style.cssText = 'height:5000px';
  document.body.appendChild(spacer);
  const events = [];
  const handler = event => events.push({ deltaY: event.deltaY, deltaMode: event.deltaMode, trusted: event.isTrusted });
  addEventListener('wheel', handler);
  try {
    await huaibao.input.mouseMove([{ x: 100, y: 100, timeOffsetMs: 0 }]);
    const before = scrollY;
    const result = await huaibao.input.wheel([{ deltaY: 100, timeOffsetMs: 0 }, { deltaY: 100, timeOffsetMs: 80 }, { deltaY: 100, timeOffsetMs: 150 }]);
    const scrolled = scrollY - before;
    if (events.length !== 3 || events.some(event => !event.trusted || event.deltaY !== 100 || event.deltaMode !== 0) || scrolled !== 300) throw new Error('native wheel result mismatch');
    return { result, events, scrolled };
  } finally { removeEventListener('wheel', handler); scrollTo(0, 0); spacer.remove(); huaibao.clock.resume(); }
})();
```

**Node**：
<!-- huaibao-example:input.wheel:node -->
```js
await (async () => {
  await page.evaluate(`(()=>{const spacer=document.createElement('div');spacer.id='native-wheel-demo';spacer.style.cssText='height:5000px';document.body.appendChild(spacer);globalThis.nativeWheel=[];addEventListener('wheel',globalThis.nativeWheelHandler=event=>nativeWheel.push([event.deltaY,event.isTrusted]));return 1})()`);
  try {
    await page.huaibao.input.mouseMove([{ x: 100, y: 100, timeOffsetMs: 0 }]);
    const before = await page.evaluate('scrollY');
    const result = await page.huaibao.input.wheel([{ deltaY: 100, timeOffsetMs: 0 }, { deltaY: 100, timeOffsetMs: 80 }, { deltaY: 100, timeOffsetMs: 150 }]);
    const scrolled = (await page.evaluate('scrollY')) - before;
    const events = JSON.parse(await page.evaluate('JSON.stringify(nativeWheel)'));
    assert.deepEqual(events, [[100, true], [100, true], [100, true]]);
    assert.equal(scrolled, 300);
    return { result, scrolled };
  } finally {
    await page.evaluate("removeEventListener('wheel',globalThis.nativeWheelHandler);scrollTo(0,0);document.getElementById('native-wheel-demo')?.remove();delete globalThis.nativeWheel;delete globalThis.nativeWheelHandler;1");
    await page.huaibao.clock.resume();
  }
})();
```

<a id="input-loadtracelibrary"></a>
## input.loadTraceLibrary

**参数**：页面`huaibao.input.loadTraceLibrary(library)`；Node`page.huaibao.input.loadTraceLibrary(library)`。library是普通对象`{schemaVersion:1, traces, source?}`（Node传对象本身，不传文件路径；文件先`JSON.parse`）。traces为1..10000条，每条`{points, id?, w?, mt?}`：points为2..10000个`[t,x,y]`（毫秒、像素，相对运动起点），首点必须是`[0,0,0]`，t单调不减，末点为点击位置且距起点≥1px；整个库总点数≤2000000。id/w/mt/source是元数据，不参与计算。库通常由`scripts/mouse-calibration/build-library.mjs`生成，也可手写。

**返回**：页面同步返回库id字符串`trace-library-<序号>`；Node为解析同字符串的Promise。id交给`generatePath`/`mouseMoveTo`的`replay.library`使用。

**作用域**：注册表是Core进程级的：同一进程内所有Page共用，在一个Page加载后其它Page也能用同一id；最多保留8个库，超出淘汰最久未使用的（被`replay`引用一次即刷新）。进程退出后丢失，需要重新加载。不派发事件、不推进时钟、不读写文件。

**错误**：不是普通对象、未知字段（各层）、schemaVersion不是1、条数/点数越界、点不是3个有限数、首点不是原点、时间倒退、终点距离<1px均同步抛TypeError；Node为Promise拒绝。replay引用未知或已淘汰的id、fallback不是`'synthetic'`/`'error'`时由generatePath/mouseMoveTo抛TypeError。

**预期**：两条约250px、200px向右的轨迹注册后，`(20,30)→(250,40)`回放：首末点精确、时间单调、固定seed可复现；`(20,30)→(20,330)`向下300px没有相近轨迹，`fallback:'error'`抛TypeError，缺省兜底结果与不带replay相同。只计算数据，无需清理；库留在注册表中直到被淘汰。

**页面**：
<!-- huaibao-example:input.loadTraceLibrary:page -->
```js
await (async () => {
  const library = huaibao.input.loadTraceLibrary({ schemaVersion: 1, traces: [{ points: [[0, 0, 0], [16, 20, -2], [33, 70, -6], [50, 150, -8], [66, 210, -5], [83, 240, -1], [100, 250, 0]] }, { points: [[0, 0, 0], [17, 10, 3], [34, 60, 9], [51, 120, 10], [68, 170, 6], [85, 195, 2], [110, 200, 0]] }] });
  const from = { x: 20, y: 30 }, to = { x: 250, y: 40 };
  const points = huaibao.input.generatePath(from, to, { seed: 5, replay: { library } });
  const again = huaibao.input.generatePath(from, to, { seed: 5, replay: { library } });
  const down = { x: 20, y: 330 };
  const fallback = JSON.stringify(huaibao.input.generatePath(from, down, { seed: 5, replay: { library } })) === JSON.stringify(huaibao.input.generatePath(from, down, { seed: 5 }));
  let strict = false;
  try { huaibao.input.generatePath(from, down, { seed: 5, replay: { library, fallback: 'error' } }); } catch (error) { strict = error instanceof TypeError; }
  if (!/^trace-library-\d+$/.test(library) || JSON.stringify(points) !== JSON.stringify(again) || points.at(-1).x !== 250 || !fallback || !strict) throw new Error('trace library replay mismatch');
  return { library, count: points.length, durationMs: points.at(-1).timeOffsetMs, fallback, strict };
})();
```

**Node**：
<!-- huaibao-example:input.loadTraceLibrary:node -->
```js
await (async () => {
  const library = await page.huaibao.input.loadTraceLibrary({ schemaVersion: 1, traces: [{ points: [[0, 0, 0], [16, 20, -2], [33, 70, -6], [50, 150, -8], [66, 210, -5], [83, 240, -1], [100, 250, 0]] }, { points: [[0, 0, 0], [17, 10, 3], [34, 60, 9], [51, 120, 10], [68, 170, 6], [85, 195, 2], [110, 200, 0]] }] });
  assert.match(library, /^trace-library-\d+$/);
  const from = { x: 20, y: 30 }, to = { x: 250, y: 40 };
  const points = await page.huaibao.input.generatePath(from, to, { seed: 5, replay: { library } });
  assert.deepEqual(points, await page.huaibao.input.generatePath(from, to, { seed: 5, replay: { library } }));
  assert.deepEqual([points[0].x, points[0].y, points.at(-1).x, points.at(-1).y], [20, 30, 250, 40]);
  await assert.rejects(page.huaibao.input.generatePath(from, { x: 20, y: 330 }, { seed: 5, replay: { library, fallback: 'error' } }));
  try {
    const result = await page.huaibao.input.mouseMoveTo(from, to, { seed: 5, replay: { library } });
    assert.equal(result.frozen, true);
    return { library, count: points.length, result };
  } finally { await page.huaibao.clock.resume(); }
})();
```

源码依据：[`input.rs`](../moli-renderer-v8/src/context_bootstrap/huaibao/input.rs)、[`ghost.rs`](../moli-renderer-v8/src/context_bootstrap/huaibao/input/ghost.rs)（[`profile.rs`](../moli-renderer-v8/src/context_bootstrap/huaibao/input/ghost/profile.rs)、[`replay.rs`](../moli-renderer-v8/src/context_bootstrap/huaibao/input/ghost/replay.rs)）、[`advance.rs`](../moli-renderer-v8/src/host/timers/advance.rs)、[`Node SDK`](../bindings/node/index.js)。本册只说明现有实现；完整绘制/重绘、SVG输入与真实浏览器oracle不由这些示例证明。
