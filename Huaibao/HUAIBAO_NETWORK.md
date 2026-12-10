# Huaibao 请求接管

入口索引：[总手册](HUAIBAO_CONTROLS.md)；初始化、fixture与运行命令：[公共启动器](HUAIBAO_QUICKSTART.md)。本文依据当前dev Core；旧release磁盘产物不因文档更新而自动同步。

页面同步控制入口`huaibao.network`与Node的`page.huaibao.network`共用Rust请求broker。拦截发生在wreq发送前，包含重定向的当前hop；不依赖CDP，也不是Node中按URL替代Rust匹配。现有resources的block/local规则仍独立存在，不能假定被resources提前终结的请求一定进入接管队列。

所有Node例在公共启动器已导航到同源`/fixture`的`try`内使用`page/baseUrl/assert`；页面例使用相对`/api/echo`。每例可单独运行，不依赖上一例变量。`/api/echo`返回JSON`{method,url,body,cookie}`，`/api/slow`约50ms返回文本；不连接外网。

```text
enable[未启用且Page存活]
 -> URL匹配 -> 发送前排队[真实timeout开始]
 -> 一个消费者takeRequest / nextRequest / onRequest[三选一；快照只交付一次]
    -> pause[请求尚未发送] -> continue / abort / fulfill[完成权仅一次]
    -> capture[取走时Abort原请求] -> 快照供宿主读取[不得再决策]
 -> 超时 / disable / Page关闭[终止等待；不自动继续或回填]
 -> 原始fetch/goto成功或拒绝[与控制调用的返回值分开处理]
```

**capture与pause**：capture是“取到请求字节后终止原请求”，不是镜像流量或旁听响应；调用者自己持有快照，原fetch/goto会拒绝。pause让原请求等唯一决策，continue才真实发送，fulfill直接提供响应，abort直接失败。未匹配URL正常发送；不取capture快照也会占Pending直到超时/禁用。

**快照结构**：`{id,url,method,mode,headers,body}`。id为同Page正安全整数，不能拿其他Page的id决策；headers为`[[name,value],...]`，保留重复头与HTTP字节字符串，不是普通对象；body在页面为独立Uint8Array，Node为独立Buffer，二进制不经UTF-8强转。禁用/关Page不使已交付字节失效；宿主保留大Buffer仍占宿主内存。

HTTP 请求快照的 `headers` 包含原生协商确定的 `Accept-Encoding`。普通请求默认使用 `gzip, deflate, br, zstd`，也可以由宿主显式提供。存在 `Range` 时传输层使用 `identity`。开发版 CDP 以 `Network.requestWillBeSentExtraInfo.headers` 查看这类准备发出的请求头。

**单消费与并发**：同Page所有takeRequest/nextRequest/onRequest共享一个队列。多个nextRequest各拿不同请求，不是订阅广播；装handler时不要再手工poll。每个pause id只能成功决定一次，迟到、重复、过期、已关闭、capture的决策会失败；先校验fulfill响应再消费完成权，参数错误后仍需在期限内修正或abort。

**SDK队列死锁**：同Page普通`page.evaluate/goto`串行，不能先await一个等待pause决策的fetch/goto，也不能把决策放进另一次排队的page.evaluate。先创建pending操作并立即挂catch，再用`page.huaibao.network.nextRequest/continue/abort/fulfill`独立控制通道决策，最后await pending。页面内则先启动fetch，再用setTimeout让出owner并同步takeRequest。不同Page的普通命令可独立推进，但同Page暂停决策仍应使用上述独立control；见[Page并行手册](HUAIBAO_PAGE_CONCURRENCY.md)。禁止忙循环卡住owner。

**资源与时限**：每请求正文最多16MiB、头最多4096项/8MiB，wire最多32MiB；同Page最多128个Pending，总计费预算32MiB。超限报错，不自动放行。拦截与poll的timeout均是真实时间，不受`clock.freeze/advance`影响。disable会清队列并Abort所有Pending；停止handler不等于等待所有用户异步工作自然结束。

<a id="network-starttiming"></a>
## network.startTiming

无参数。默认关闭，启用后记录同 Page 的原生 HTTP 请求。每次调用开始新一轮，旧记录被替换，旧一轮尚未结束的请求不会进入新一轮。页面同步返回 `null`，Node 返回 `Promise<void>`。宿主可在 `page.goto()` 前开启以覆盖导航，页面只允许顶层 Window 开启，iframe 或 popup 尝试开启会抛 `TypeError`。已关闭的宿主 Page 会拒绝。采集独立于请求接管，关闭接管不结束计时采集，关闭 Page 会释放记录。

调用错误按既有控制通道返回。预期下一次查询显示 `enabled:true`，且只包含新一轮记录。

<!-- huaibao-example:network.startTiming:page -->
```js
await (async () => {
  const result = huaibao.network.startTiming();
  if (result !== null || !huaibao.network.getTimings().enabled) throw Error('未启用网络计时');
  return { enabled: true };
})();
```

<!-- huaibao-example:network.startTiming:node -->
```js
await (async () => {
  await page.huaibao.network.startTiming();
  const report = await page.huaibao.network.getTimings();
  if (!report.enabled) throw Error('未启用网络计时');
  return { enabled: true };
})();
```

<a id="network-gettimings"></a>
## network.getTimings

无参数。页面同步返回快照，Node 返回 `Promise<NetworkTimings>`。查询可以重复执行，返回的 JSON 对象和数组归调用方，不会清空或修改原生记录。宿主可读当前 Page 的全部采集条目；页面只能读取发起方和目标都与其 Realm 同源的记录。页面端的 `dropped` 为 `null`。宿主端以 `dropped` 表示本轮上限溢出时淘汰的最旧条数，最多保留 1024 条。默认返回 `enabled:false` 和空数组。已关闭或不可用的控制器按既有通道报错。

查询错误沿控制通道传递。预期返回独立的 `entries` 数组，其中进行中的记录允许没有各阶段耗时。

| 字段 | 含义 |
| --- | --- |
| `id`, `url`, `method` | 本轮请求序号、去掉认证信息、查询串和 fragment 的 URL、方法。重定向各 hop 独立记录 |
| `source`, `state`, `status` | `network`、`local`、`cache` 或 `intercepted`；`pending`、`finished`、`failed` 或 `cancelled`；未收到响应时状态码为 `null` |
| `startMs`, `totalMs` | 本轮采集起点到登记的相对时间；登记到完成或失败的耗时，进行中 `totalMs` 为 `null` |
| `queueMs` | 传输队列登记到交给 wreq 的耗时，包含真正发送前的拦截等待 |
| `headersMs`, `bodyMs` | 交给 wreq 到响应头可用，以及从响应头可用到流结束或失败 |
| `bodyBytes` | 已完成的传输或回填交付的已解码字节，未完成或该路径不提供时为 `null` |

所有 `*Ms` 取真实单调时钟，页面 `clock.freeze()` 和 `advance()` 不改变它们。没有实际传输的本地、缓存、回填响应各自标记，传输分项为空。采集覆盖进入传输队列的 HTTP(S) hop、配置的本地回填与资源缓存命中。直接在上层完成的内存资源、策略拦截前失败、WebSocket 和内部 Worker 独立流量有各自的生命周期，本入口只记录关联到当前 Page HTTP 采集的请求。DNS、TCP、TLS 目前共计在等待响应头内。

<!-- huaibao-example:network.getTimings:page -->
```js
await (async () => {
  const result = huaibao.network.getTimings();
  if (!Array.isArray(result.entries)) throw Error('耗时快照不是数组');
  return result;
})();
```

<!-- huaibao-example:network.getTimings:node -->
```js
await (async () => {
  const result = await page.huaibao.network.getTimings();
  if (!Array.isArray(result.entries)) throw Error('耗时快照不是数组');
  return result;
})();
```

### 真实耗时验证与导出

在仓库根启动本地服务，依赖 Node.js 22。默认使用环回端口 8769 和 8770，传入空闲首端口可替换，后一个端口也必须空闲。

```powershell
node Huaibao/examples/network-timing/fixture.mjs 8769
```

第二终端运行开发 EXE。在冻结时钟下完成慢请求，预期 `passed:true`，`slow.headersMs`、`slow.bodyMs` 和 `slow.totalMs` 显示分段耗时。失败时脚本抛出具体断言。

```powershell
.\target\quick-dev\moli.exe fetch http://127.0.0.1:8769/ --http-no-proxy '*' --wait load --timeout 10000 --eval-file Huaibao/examples/network-timing/probe.js
```

用匹配的 Node addon 和 DLL 时，可以在导航前开启并导出 JSON。`MOLI_LIBRARY_PATH` 可指定匹配的库，默认加载 `target/quick-dev/huaibao.dll`。输出文件必须是新路径，避免覆盖其他记录。脚本读完关闭 Page 和 Browser，结束后在第一终端按 `Ctrl+C` 停止本地服务。

```powershell
node Huaibao/examples/network-timing/node.mjs http://127.0.0.1:8769/ .codex_artifacts/network-timings.json
```

<a id="network-onresponse"></a>
## network.onResponse

**参数**。`const stop = page.huaibao.network.onResponse(handler, { mainDocument, mode }?)` 安装当前 Page 的单个宿主订阅。`mode` 缺省 `'observe'`，此时 `mainDocument` 缺省 `false`，设置 `true` 仅观察顶层导航最终 HTTP 响应，跳过 iframe、子资源和重定向跳。订阅从安装生效起接收响应，已完成的历史响应不会重放。

**返回与错误**。`handler` 串行收到 `{ id, url, status, headers, text }`。`id` 是本订阅递增的安全整数。`url` 为实际响应 URL，`status` 为状态码，`headers` 为保留重复项的 `[name, value][]`，`text` 是完整的解压正文，按 UTF-8 解码并替换无效字节。正文上限 4 MiB，队列上限 32 条；超限终止订阅并报告 `network.lastError`，不会发出截断文本。示例只检查自动选择的最终顶层 HTML。

在 `'observe'` 模式，handler 可以返回 Promise。返回 `false` 自动解除订阅，已排队的后续回调也取消。外部可以重复调用 `await stop()`，当前已经进入的 handler 可正常结束。回调抛错时停止该订阅，保存到 `network.lastError`。有订阅的 `goto()` 会在导航前等注册就绪，返回前等导航结束时已发布且未取消的回调处理完。handler 内避免等待同订阅的下一次 `goto()`，把后续导航放在外层。页面照常流式加载，宿主根据正文决定下一步操作。

`mode: 'beforeParse'` 绑定下一次宿主 `goto()` 的最终 HTTP(S) HTML 文档，自动限于主文档。Rust 暂存正文和 HTTP Cookie，缓冲时绕过缓存及 Service Worker。响应体上限 4 MiB，等待决定上限 30 秒，从完整正文送入批准通道起算。同步或异步返回严格的 `true` 才继续使用原响应。其他返回值、异常、超时或 `stop()` 取消本次导航，`goto()` 拒绝，旧文档保留，暂存 Cookie 不提交。大正文、非 HTML 和下载拒绝进入批准流程。每次审查各注册一次，handler 只使用正文参数或独立宿主数据，避免在 handler 内等待串行的 `page.evaluate()`、`goto()` 或 `reset()`。

`page.goto(url)` 以浏览器身份导航，等同在地址栏输入网址：请求（含重定向的每一跳）不发 `Referer`，`Sec-Fetch-Site: none` 并带 `Sec-Fetch-User: ?1`，新文档的 `document.referrer` 为空。`{ referrerPolicy: 'no-referrer' }` 仍可传，与省略等价。两种 `onResponse` 模式都适用。

要模拟“从当前页面跳过去”，在页面里发起导航，例如 `await page.evaluate("location.href = '/next'")`，再等新页面加载。这时请求按当前文档的来源策略（含 `<meta name="referrer">`）发送 `Referer`：同源发完整 URL，跨源只发 origin；新文档的 `document.referrer` 与发出的 `Referer` 相同。

`goto()` 导航到与当前文档相同的 URL 时替换当前历史条目，`history.length` 不增长；页面脚本对同一 URL 执行 `location.assign()` 同样替换。每个 Page 的会话历史最多 50 条（与 Chrome 相同），超出时丢弃最老的条目，最早的页面无法再后退回去。`reset()` 会重建 Page，历史从头开始。

<!-- huaibao-example:network.onResponse:node -->

```js
await (async () => {
  let text;
  const stop = page.huaibao.network.onResponse(response => {
    text = response.text;
    return false;
  }, { mainDocument: true });
  try { await page.goto(url); } finally { await stop(); }
  if (text === undefined) throw Error('未收到主文档网络响应');
  return text;
})()
```

**预期**。示例返回最终顶层 HTML，未收到正文会抛错。`page` 与 `url` 由宿主提供。该能力仅在宿主 SDK 暴露。用本地完整例验证继续和关闭两个分支。 [宿主会话示例](examples/host-controls/node.mjs)

<a id="page-http-policy"></a>
## Page HTTP 请求策略

在 `browser.newPage({ network })` 配置。`page.reset()` 沿用最近配置，显式传 `network` 整项替换，传 `null` 关闭。省略 `network`、传 `null` 或用空配置时沿用现有超时和重试行为。该配置由 Node/DLL 宿主传给 Rust。

| 字段 | 类型与缺省 |
| --- | --- |
| `timeoutMs` | 可选整数，`1..4294967295`。单位毫秒，是每次尝试的上限。省略或 `null` 使用现有网络超时 |
| `maxRetries` | 可选整数，`0..4294967294`。指首次以外的额外尝试。无值时额外重试默认为 `0` |
| `rules` | 可选数组，省略为空。每项必须提供字符串 `urlPattern`，可提供 `timeoutMs` 和 `maxRetries` 覆盖。按顺序取第一条命中，未设置的字段（含 `null`）继承 Page 默认值 |

正则由 Rust 编译，非法正则、字段或值会拒绝创建。匹配原始 HTTP URL，包含查询参数。重试和重定向沿用已选规则，重定向消耗同一次尝试的剩余真实时间。计时包含网络连接、响应头和正文，排队与宿主拦截或发送暂停的等待独立。页面自己的取消可以更早结束请求。

GET/HEAD 在响应交给页面前遇到可重试的传输错误才发起下一次尝试。HTTP 状态码、主动取消、POST 等具有副作用的方法、已向页面交付的流，都不会触发重试。已经交付的正文若超时，按正文读取失败结束。该策略适用于到 Page HTTP 传输层的请求，纯内存缓存返回不发 HTTP，WebSocket 握手走独立通道。等待 `goto()` 或 `evaluate()` 的宿主命令仍受原有调用 watchdog 约束。

<a id="network-onrequestfailed"></a>
## network.onRequestFailed

**参数**。`const stop = page.huaibao.network.onRequestFailed(handler)` 注册单个宿主回调，可在导航前调用。`handler` 可以返回 Promise。宿主从独立网络控制通道拿到最终失败，页面关闭或重置后旧订阅失效。

**返回与错误**。每条最终传输失败最多交付一次，快照包含 `{ url, method, resourceType, attempts, retries, elapsedMs, stage, reason }`。`resourceType` 顶层为 `document`，子文档为 `iframe`，其他为网络层资源类型。`elapsedMs` 为实际总耗时，包含请求排队及多次尝试。`stage` 为 `dns`、`connect`、`tls`、`headers` 或 `body`。`reason` 为 `timeout`、`dns_error`、`connection_error`、`tls_error`、`transport_error` 或 `decode_error`。`stop()` 可重复调用，已进入的回调可以自然结束。处理器错误或 256 个待交付事件的队列溢出时，错误写入 `network.lastError`，订阅结束。单独出现 HTTP 状态码、页面取消或关闭，以及成功的重试，都不发最终失败通知。

<!-- huaibao-example:network.onRequestFailed:node -->

```js
await (async () => {
  let resolveFailure;
  const failure = new Promise(resolve => { resolveFailure = resolve; });
  const stop = page.huaibao.network.onRequestFailed(resolveFailure);
  try {
    const result = await page.goto(url).catch(error => ({ error: error.message }));
    const event = result.error ? await Promise.race([failure, new Promise(resolve => setTimeout(resolve, 1000, null))]) : null;
    return { result, event };
  } finally { await stop(); }
})()
```

**预期**。配套回环示例会让主文档超时两次，回调只收到一条最终失败并关闭 Page。运行 `node Huaibao/examples/host-controls/network-policy-node.mjs`，需要匹配版本的 DLL 和 Node SDK。 [完整可运行例](examples/host-controls/network-policy-node.mjs)

<a id="network-enable"></a>
## network.enable

**参数**：页面`huaibao.network.enable(options={})`；Node`page.huaibao.network.enable(options={})`。options缺省对象，原生也接受null作为空配置；`mode`缺省`'pause'`，仅`'pause'|'capture'`；`urls`缺省`[]`表示全部，元素必须字符串，模式按完整URL匹配，`*`任意字节序列、`?`单字节、反斜杠转义；`timeoutMs`缺省30000，整数1..3600000。当前实现未对options未知JSON键统一拒绝，不应依赖额外键产生效果。

**返回**：页面同步`null`；Node `Promise<undefined>`，SDK await原控制成功后更新本地pump状态。开启后只影响该Page的后续匹配请求，不能回溯已发送请求。

**错误**：已开启时重复enable失败，改配置须先disable；非法mode/urls/timeout、Page已关闭或控制器不可用报错。页面抛TypeError，Node拒绝Promise，SDK JSON不能承载的值也拒绝。

**预期**：返回值分别null/undefined，state.enabled为true；finally禁用后不留下Pending。

**页面**：
<!-- huaibao-example:network.enable:page -->
```js
await (async () => {
  try {
    const result = huaibao.network.enable({ mode: 'pause', urls: ['*/api/echo*'], timeoutMs: 2000 });
    const state = huaibao.network.state();
    if (result !== null || !state.enabled) throw new Error('enable result mismatch');
    return { result, state };
  } finally { huaibao.network.disable(); }
})();
```

**Node**：
<!-- huaibao-example:network.enable:node -->
```js
await (async () => {
  const network = page.huaibao.network;
  try {
    const result = await network.enable({ mode: 'pause', urls: ['*/api/echo*'], timeoutMs: 2000 });
    assert.equal(result, undefined);
    return { resultIsUndefined: result === undefined, state: await network.state() };
  } finally { await network.disable(); }
})();
```

<a id="network-disable"></a>
## network.disable

**参数**：页面`huaibao.network.disable()`；Node`page.huaibao.network.disable()`，无参数。不关闭Page，之后可以重新enable。

**返回**：页面同步null；Node `Promise<null>`。清理未交付队列及全部Pending，以Abort唤醒原请求；重复disable安全。等待中的nextRequest会拒绝，已交付快照仍归宿主。SDK的disable保留已安装handler，重新enable会继续使用它；若需移除handler，应调用onRequest返回的stop。

**错误**：Page关闭/控制器缺失按控制通道报错；原fetch/goto被终止的拒绝不是disable自身失败，必须分别处理。

**预期**：state.enabled为false，已暂停fetch得到`rejected:true`，无需等真实请求超时。finally再次禁用安全。

**页面**：
<!-- huaibao-example:network.disable:page -->
```js
await (async () => {
  let pending;
  try {
    huaibao.network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 });
    pending = fetch('/api/echo?case=disable').then(() => ({ rejected: false }), error => ({ rejected: true, message: String(error) }));
    let request = null;
    for (let i = 0; i < 100 && !request; i++) { request = huaibao.network.takeRequest(); if (!request) await new Promise(resolve => setTimeout(resolve, 10)); }
    if (!request) throw new Error('request was not queued');
    const result = huaibao.network.disable();
    const outcome = await pending, state = huaibao.network.state();
    if (!outcome.rejected || state.enabled || result !== null) throw new Error('disable result mismatch');
    return { result, state, outcome };
  } finally { huaibao.network.disable(); }
})();
```

**Node**：
<!-- huaibao-example:network.disable:node -->
```js
await (async () => {
  const network = page.huaibao.network;
  try {
    await network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 });
    const pending = page.evaluate("fetch('/api/echo?case=disable').then(() => ({ rejected: false }), error => ({ rejected: true, message: String(error) }))").catch(error => ({ rejected: true, message: String(error) }));
    const request = await network.nextRequest(1000);
    const result = await network.disable();
    const outcome = await pending;
    assert.equal(outcome.rejected, true);
    return { id: request.id, result, state: await network.state(), outcome };
  } finally { await network.disable(); }
})();
```

<a id="network-state"></a>
## network.state

**参数**：页面`huaibao.network.state()`；Node`page.huaibao.network.state()`，无参数。

**返回**：页面同步`{enabled:boolean}`；Node `Promise<{enabled:boolean}>`，读取真实Rust状态，不是SDK的缓存。没有mode、队列长度、timeout或lastError字段。

**错误**：控制器不可用或Page关闭时报错；state不代替nextRequest，不交付快照、不终结请求。

**预期**：示例开启前false、开启后true，finally禁用。

**页面**：
<!-- huaibao-example:network.state:page -->
```js
await (async () => {
  const before = huaibao.network.state();
  try { huaibao.network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 }); const after = huaibao.network.state(); if (before.enabled || !after.enabled) throw new Error('state result mismatch'); return { before, after }; }
  finally { huaibao.network.disable(); }
})();
```

**Node**：
<!-- huaibao-example:network.state:node -->
```js
await (async () => {
  const network = page.huaibao.network, before = await network.state();
  try { await network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 }); return { before, after: await network.state() }; }
  finally { await network.disable(); }
})();
```

<a id="network-takerequest"></a>
## network.takeRequest

**参数**：页面`huaibao.network.takeRequest()`，无参数。**Node SDK没有`page.huaibao.network.takeRequest`**；下面Node例把页面轮询完整放在一次evaluate内。Node原生宿主等价等待方式见nextRequest。

**返回**：页面同步返回独占请求快照或null（队列当前为空）；body为Uint8Array。capture在此交付瞬间终止原请求；pause只交快照、仍需决定。不返回Promise，不等待下一个请求。

**错误**：未enable、已disable/关闭时抛TypeError。多消费者竞争时null不等于网络空闲；不能用同步while反复调用而不让出调度。capture已交付id不能abort/continue/fulfill。

**预期**：capture模式拿到POST正文`capture-data`；原fetch拒绝，快照字节在disable后仍可读取。Node例把body在页面内转成JSON字节数组/文本，不声称evaluate能直接跨V8传Uint8Array身份。

**页面**：
<!-- huaibao-example:network.takeRequest:page -->
```js
await (async () => {
  try {
    huaibao.network.enable({ mode: 'capture', urls: ['*/api/echo*'], timeoutMs: 2000 });
    const pending = fetch('/api/echo?case=capture', { method: 'POST', body: 'capture-data' }).then(() => ({ rejected: false }), error => ({ rejected: true, message: String(error) }));
    let request = null;
    for (let i = 0; i < 100 && !request; i++) { request = huaibao.network.takeRequest(); if (!request) await new Promise(resolve => setTimeout(resolve, 10)); }
    if (!request) throw new Error('request was not queued');
    huaibao.network.disable();
    const outcome = await pending, body = new TextDecoder().decode(request.body);
    if (!outcome.rejected || request.mode !== 'capture' || body !== 'capture-data') throw new Error('capture result mismatch');
    return { mode: request.mode, body, bytes: Array.from(request.body), outcome };
  } finally { huaibao.network.disable(); }
})();
```

**Node**（调用页面同名方法，并非伪造SDK方法）：
<!-- huaibao-example:network.takeRequest:node -->
```js
await (async () => {
  return await page.evaluate(`(async () => {
    try {
      huaibao.network.enable({ mode: 'capture', urls: ['*/api/echo*'], timeoutMs: 2000 });
      const pending = fetch('/api/echo?case=capture-node', { method: 'POST', body: 'capture-data' }).then(() => ({ rejected: false }), error => ({ rejected: true, message: String(error) }));
      let request = null;
      for (let i = 0; i < 100 && !request; i++) { request = huaibao.network.takeRequest(); if (!request) await new Promise(resolve => setTimeout(resolve, 10)); }
      if (!request) throw new Error('request was not queued');
      huaibao.network.disable();
      const outcome = await pending, body = new TextDecoder().decode(request.body);
      if (!outcome.rejected || request.mode !== 'capture' || body !== 'capture-data') throw new Error('capture result mismatch');
      return { mode: request.mode, body, bytes: Array.from(request.body), outcome };
    } finally { huaibao.network.disable(); }
  })()`);
})();
```

<a id="network-continue"></a>
## network.continue

**参数**：页面`huaibao.network.continue(id)`；Node`page.huaibao.network.continue(id)`。id必填同Page请求正安全整数1..9007199254740991；仅pause且未终结的请求。没有headers/body/url修改参数，发送原请求。

**返回**：页面同步null；Node `Promise<null>`。表示决定已交broker，不代表HTTP已成功；原fetch/goto仍需独立await，真实网络错误照常拒绝。

**错误**：id非法、跨Page、capture、超时/关闭/重复决定时报错；页面TypeError，Node拒绝Promise。不能使用已continue的id再fulfill。

**预期**：请求真实到达本地echo，JSON.method为GET，URL包含case=continue。两端都先启动fetch，再交决定，最后await响应。

**页面**：
<!-- huaibao-example:network.continue:page -->
```js
await (async () => {
  try {
    huaibao.network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 });
    const pending = fetch('/api/echo?case=continue').then(response => response.json()).catch(error => ({ error: String(error) }));
    let request = null;
    for (let i = 0; i < 100 && !request; i++) { request = huaibao.network.takeRequest(); if (!request) await new Promise(resolve => setTimeout(resolve, 10)); }
    if (!request) throw new Error('request was not queued');
    const result = huaibao.network.continue(request.id);
    const response = await pending;
    if (response.method !== 'GET') throw new Error('continue result mismatch: ' + JSON.stringify(response));
    return { result, response };
  } finally { huaibao.network.disable(); }
})();
```

**Node**：
<!-- huaibao-example:network.continue:node -->
```js
await (async () => {
  const network = page.huaibao.network;
  try {
    await network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 });
    const pending = page.evaluate("fetch('/api/echo?case=continue').then(response => response.json())").catch(error => ({ error: String(error) }));
    const request = await network.nextRequest(1000);
    const result = await network.continue(request.id);
    const response = await pending;
    assert.equal(response.method, 'GET');
    return { result, response };
  } finally { await network.disable(); }
})();
```

<a id="network-abort"></a>
## network.abort

**参数**：页面`huaibao.network.abort(id)`；Node`page.huaibao.network.abort(id)`。id规则同continue，仅pause的待决定请求；不接受响应正文或取消原因。

**返回**：页面同步null；Node `Promise<null>`，终结原请求，不提供HTTP响应。因此fetch拒绝而非返回一个`status:0`响应；主导航`page.goto`也会拒绝。

**错误**：非法/过期/重复/capture/跨Page id时报错。控制成功与原操作失败是两件事；必须给pending及早挂catch，避免未处理拒绝。

**预期**：页面fetch和Node导航分别返回`rejected:true`；错误消息依请求层路径而异，不写死字符串。导航被abort后不假设页面已导航成功。

**页面**：
<!-- huaibao-example:network.abort:page -->
```js
await (async () => {
  try {
    huaibao.network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 });
    const pending = fetch('/api/echo?case=abort').then(() => ({ rejected: false }), error => ({ rejected: true, message: String(error) }));
    let request = null;
    for (let i = 0; i < 100 && !request; i++) { request = huaibao.network.takeRequest(); if (!request) await new Promise(resolve => setTimeout(resolve, 10)); }
    if (!request) throw new Error('request was not queued');
    const result = huaibao.network.abort(request.id);
    const outcome = await pending;
    if (!outcome.rejected) throw new Error('abort did not reject original fetch');
    return { result, outcome };
  } finally { huaibao.network.disable(); }
})();
```

**Node**：
<!-- huaibao-example:network.abort:node -->
```js
await (async () => {
  const network = page.huaibao.network;
  try {
    await network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 });
    const pending = page.goto(baseUrl + '/api/echo?case=abort-navigation').then(() => ({ rejected: false }), error => ({ rejected: true, message: String(error) }));
    const request = await network.nextRequest(1000);
    const result = await network.abort(request.id);
    const outcome = await pending;
    assert.equal(outcome.rejected, true);
    return { result, outcome };
  } finally { await network.disable(); }
})();
```

<a id="network-fulfill"></a>
## network.fulfill

**参数**：页面`huaibao.network.fulfill(id,response)`；Node`page.huaibao.network.fulfill(id,response)`。id同continue，仅pause。response必填，`status`为整数100..599且无默认；`headers`缺省`[]`，是重复头字符串对数组，头名须合法HTTP token，值是0..255字节字符串且不能含非法控制字符；`body`页面仅Uint8Array、Node仅Buffer或Uint8Array，缺省空字节，最多16MiB，字符串/ArrayBuffer/数字数组不是正文。Node的null body按SDK的`??`视为空；页面显式null body拒绝。Node拒绝额外response字段；页面入口只提取status/headers/body，不承诺未知字段报错。用户不应手动提供内部bodyBase64。

**返回**：页面同步null；Node `Promise<null>`。交付完整响应、跳过原始远端发送；不是在已发请求上改响应头，也不是HTTP分块流。原fetch读取正文仍是异步操作。

**错误**：响应字段/状态/字节/头校验失败不消费完成权，可修正后重试；id过期/重复/capture/关闭失败。页面TypeError；Node body类型TypeError、>16MiB RangeError、其他原生/JSON错误拒绝Promise。不要用TextDecoder处理任意二进制来“修复”编码。

**预期**：请求被替换为201文本`local response`。编码由TextEncoder/Buffer显式完成；Content-Type与实际正文一致。避免回填错误Content-Length/Transfer-Encoding，若自设长度必须与字节数匹配。

**页面**：
<!-- huaibao-example:network.fulfill:page -->
```js
await (async () => {
  try {
    huaibao.network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 });
    const pending = fetch('/api/echo?case=fulfill').then(async response => ({ status: response.status, text: await response.text() })).catch(error => ({ error: String(error) }));
    let request = null;
    for (let i = 0; i < 100 && !request; i++) { request = huaibao.network.takeRequest(); if (!request) await new Promise(resolve => setTimeout(resolve, 10)); }
    if (!request) throw new Error('request was not queued');
    const result = huaibao.network.fulfill(request.id, { status: 201, headers: [['content-type', 'text/plain; charset=utf-8']], body: new TextEncoder().encode('local response') });
    const response = await pending;
    if (response.status !== 201 || response.text !== 'local response') throw new Error('fulfill result mismatch: ' + JSON.stringify(response));
    return { result, response };
  } finally { huaibao.network.disable(); }
})();
```

**Node**：
<!-- huaibao-example:network.fulfill:node -->
```js
await (async () => {
  const network = page.huaibao.network;
  try {
    await network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 });
    const pending = page.evaluate("fetch('/api/echo?case=fulfill').then(async response => ({ status: response.status, text: await response.text() }))").catch(error => ({ error: String(error) }));
    const request = await network.nextRequest(1000);
    const result = await network.fulfill(request.id, { status: 201, headers: [['content-type', 'text/plain; charset=utf-8']], body: Buffer.from('local response') });
    const response = await pending;
    assert.equal(response.status, 201);
    assert.equal(response.text, 'local response');
    return { result, response };
  } finally { await network.disable(); }
})();
```

<a id="network-nextrequest"></a>
## network.nextRequest

**参数**：仅Node `page.huaibao.network.nextRequest(timeoutMs=30000)`；显式真实等待整数1..3600000ms。页面没有此同名方法，页面使用同步takeRequest。此poll超时与enable的请求决策超时独立：poll超时不替已取走的pause请求决定。

**返回**：Promise解析一个独占快照，body为Buffer，并附request.continue/abort/fulfill函数；队列空时等待而非返回null。使用独立控制通道，不排在等待fetch的evaluate后。

**错误**：未enable、disable/close、真实poll超时或参数非法时拒绝；poll超时可按业务重试，但不可自动放行请求。捕获capture后原请求拒绝，且快照附带的方法也不能使其复活。

**预期**：捕获POST的二进制字节`[0,255,1]`，Buffer独立；capture使原fetch拒绝。页面无同名入口，以下只给Node例。

**Node**：
<!-- huaibao-example:network.nextRequest:node -->
```js
await (async () => {
  const network = page.huaibao.network;
  try {
    await network.enable({ mode: 'capture', urls: ['*/api/echo*'], timeoutMs: 2000 });
    const pending = page.evaluate("fetch('/api/echo?case=next', { method: 'POST', body: new Uint8Array([0,255,1]) }).then(() => ({ rejected: false }), error => ({ rejected: true, message: String(error) }))").catch(error => ({ rejected: true, message: String(error) }));
    const request = await network.nextRequest(1000);
    const outcome = await pending;
    assert.equal(Buffer.isBuffer(request.body), true);
    assert.equal(outcome.rejected, true);
    return { mode: request.mode, method: request.method, bytes: Array.from(request.body), outcome };
  } finally { await network.disable(); }
})();
```

<a id="network-onrequest"></a>
## network.onRequest

**参数**：仅Node `page.huaibao.network.onRequest(handler)`；handler必须函数，接收独占request，允许返回值或Promise；处理器可在enable前安装，pump在启用后启动。一个Network只保存一个当前handler，后装覆盖，不是多订阅列表；已交付的handler调用不被撤回。

**返回**：**同步返回函数`stop()`**，不是Promise/注销对象。调用stop移除handler并disable，`stop()`本身返回`Promise<null>`，应await；不是`network.stop()`。stop作用于当前Network，若替换handler后再调用旧stop，也会移除当前handler，不是按订阅id解绑。`network.lastError`初值null，记录pump或handler的异步错误，成功/重启不会自动清空历史值。

**错误**：非函数同步TypeError；handler同步抛错/Promise拒绝会记录lastError并禁用，Abort全部Pending；控制pump异常也保存lastError并尝试disable，内部清理失败不会再抛未处理拒绝。handler错误不从onRequest调用栈同步抛出。普通nextRequest等待超时在pump中续等，不会因这一超时本身禁用。页面没有onRequest，同步轮询需自行协调。

**并发与注意**：pump仅一个poll，但不await每个handler完成就交付下一请求，因此多个handler可并发。共享计数/文件写入需自行协调，每个id只决定一次，不能混用手工nextRequest/takeRequest。handler返回undefined不会自动continue；必须显式决定，否则原请求真实超时。handler不要await同Browser的page.evaluate/goto来决定当前请求，那会被原evaluate阻塞；可直接调用request决策方法。stop禁用网络但不会取消用户已运行的外部异步任务，后续决策可能因id已终结而拒绝，业务需捕获。

**预期**：本例两个请求都由handler独立fulfill；finally await stop，lastError应仍null。生产诊断可在失败时检查`lastError?.message`与`await network.state()`，不能只看onRequest返回成功。

**Node**：
<!-- huaibao-example:network.onRequest:node -->
```js
await (async () => {
  const network = page.huaibao.network, seen = [];
  const stop = network.onRequest(async request => {
    seen.push(request.url);
    await request.fulfill({ status: 200, headers: [['content-type', 'text/plain']], body: Buffer.from('handled') });
  });
  try {
    await network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 });
    const pending = page.evaluate("Promise.all([fetch('/api/echo?case=handler-a').then(r => r.text()), fetch('/api/echo?case=handler-b').then(r => r.text())])").catch(error => ({ error: String(error) }));
    const responses = await pending;
    assert.deepEqual(responses, ['handled', 'handled']);
    return { responses, handled: seen.length, lastError: network.lastError ? String(network.lastError) : null };
  } finally { await stop(); }
})();
```

<a id="request-continue"></a>
## request.continue

**参数**：仅Node `request.continue()`，无参数；request来自同Page的nextRequest或onRequest，闭包绑定该id，等价`network.continue(request.id)`，不是页面快照方法。

**返回**：`Promise<null>`，批准原请求发送；仍须await原fetch/goto读取真实响应。

**错误**：capture/过期/重复/关闭等与network.continue相同；仅去掉传id步骤，不增加修改请求能力。

**预期**：本地echo实际返回GET，finally禁用。页面没有该别名。

**Node**：
<!-- huaibao-example:request.continue:node -->
```js
await (async () => {
  const network = page.huaibao.network;
  try {
    await network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 });
    const pending = page.evaluate("fetch('/api/echo?case=alias-continue').then(r => r.json())").catch(error => ({ error: String(error) }));
    const request = await network.nextRequest(1000);
    const result = await request.continue();
    const response = await pending;
    assert.equal(response.method, 'GET');
    return { result, response };
  } finally { await network.disable(); }
})();
```

<a id="request-abort"></a>
## request.abort

**参数**：仅Node `request.abort()`，无参数；绑定快照id，等价network.abort(id)，仅pause请求可用。页面快照没有该方法。

**返回**：`Promise<null>`，原fetch/goto随后拒绝，不返回伪造HTTP响应。

**错误**：非法状态/重复/超时/关闭按network.abort拒绝；原操作的拒绝需自己捕获，不能只await此方法。

**预期**：原fetch得到rejected:true；finally关闭接管。

**Node**：
<!-- huaibao-example:request.abort:node -->
```js
await (async () => {
  const network = page.huaibao.network;
  try {
    await network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 });
    const pending = page.evaluate("fetch('/api/echo?case=alias-abort').then(() => ({ rejected: false }), error => ({ rejected: true, message: String(error) }))").catch(error => ({ rejected: true, message: String(error) }));
    const request = await network.nextRequest(1000);
    const result = await request.abort();
    const outcome = await pending;
    assert.equal(outcome.rejected, true);
    return { result, outcome };
  } finally { await network.disable(); }
})();
```

<a id="request-fulfill"></a>
## request.fulfill

**参数**：仅Node `request.fulfill(response)`，绑定id，等价network.fulfill(id,response)。status必填整数100..599，headers缺省[]，body缺省空Buffer/Uint8Array且不超过16MiB；其余字节、头、未知字段校验按network.fulfill。页面快照没有该方法。

**返回**：`Promise<null>`，交完整替代响应，不经过原站请求；原fetch读取响应另await。

**错误**：响应校验失败不消费完成权；capture/过期/重复/关闭拒绝，类型和大小错误按network.fulfill，不自动改用continue。

**预期**：原fetch得到202与文本alias response；finally禁用。

**Node**：
<!-- huaibao-example:request.fulfill:node -->
```js
await (async () => {
  const network = page.huaibao.network;
  try {
    await network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 });
    const pending = page.evaluate("fetch('/api/echo?case=alias-fulfill').then(async r => ({ status: r.status, text: await r.text() }))").catch(error => ({ error: String(error) }));
    const request = await network.nextRequest(1000);
    const result = await request.fulfill({ status: 202, headers: [['content-type', 'text/plain']], body: new Uint8Array(Buffer.from('alias response')) });
    const response = await pending;
    assert.equal(response.status, 202);
    assert.equal(response.text, 'alias response');
    return { result, response };
  } finally { await network.disable(); }
})();
```

## 诊断与连续请求流程

以下是辅助流程案例，不是新增的页面或SDK方法。

<a id="network-lasterror"></a>
### handler失败与lastError

**参数**：安装一个主动抛错的handler，再发匹配请求；不需要自行决定该id。**返回**：onRequest仍同步返回stop，错误从lastError读取。**错误**：示例故意制造`intentional handler failure`，原fetch拒绝属于预期；如果未禁用或无lastError则断言失败。**预期**：outcome.rejected=true、state.enabled=false、lastError含该消息，finally await stop。页面无lastError入口；这是Node SDK诊断属性，不是network.state的字段。

**Node**：
<!-- huaibao-example:network.lastError:node -->
```js
await (async () => {
  const network = page.huaibao.network;
  const stop = network.onRequest(async request => { throw new Error('intentional handler failure'); });
  try {
    await network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 });
    const pending = page.evaluate("fetch('/api/echo?case=handler-error').then(() => ({ rejected: false }), error => ({ rejected: true, message: String(error) }))").catch(error => ({ rejected: true, message: String(error) }));
    const outcome = await pending, state = await network.state();
    const lastError = network.lastError ? String(network.lastError) : null;
    assert.equal(outcome.rejected, true);
    assert.equal(state.enabled, false);
    assert.match(lastError, /intentional handler failure/);
    return { outcome, state, lastError };
  } finally { await stop(); }
})();
```

<a id="network-unsubscribe"></a>
### stop解除与待决定请求清理

**参数**：handler暂不决定当前请求，等待宿主stop；stop无参数。**返回**：stop的Promise解析null，网络禁用。**错误**：stop之后该id已终结，再决策将拒绝；已开始的handler外部异步工作并不会被强制取消。**预期**：即使handler未回填，stop也终止原fetch并返回rejected:true；finally重复stop安全。页面没有这个stop函数，使用disable。

**Node**：
<!-- huaibao-example:network.unsubscribe:node -->
```js
await (async () => {
  const network = page.huaibao.network;
  let delivered;
  const received = new Promise(resolve => { delivered = resolve; });
  const stop = network.onRequest(request => { delivered(request.id); });
  try {
    await network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 });
    const pending = page.evaluate("fetch('/api/echo?case=unsubscribe').then(() => ({ rejected: false }), error => ({ rejected: true, message: String(error) }))").catch(error => ({ rejected: true, message: String(error) }));
    const id = await received;
    const result = await stop(), outcome = await pending;
    assert.equal(outcome.rejected, true);
    return { id, result, outcome, state: await network.state() };
  } finally { await stop(); }
})();
```

<a id="flow-second-request"></a>
### 同一URL第二次请求仍需独立决策

**参数**：同一个URL先continue、再abort，两个请求各消费一次。**返回**：第一响应echo JSON，第二请求拒绝；两个id不同。**错误**：不能复用第一id处理第二次请求，也不能以第一次continue当持久白名单。**预期**：first.method=GET、second.rejected=true、differentIds=true，finally禁用。页面可以按相同顺序使用takeRequest；下面用Node独立控制通道展示完整流程。

**Node**：
<!-- huaibao-example:flow.second-request:node -->
```js
await (async () => {
  const network = page.huaibao.network;
  try {
    await network.enable({ urls: ['*/api/echo*'], timeoutMs: 2000 });
    const source = "fetch('/api/echo?case=same-url').then(r => r.json())";
    const firstPending = page.evaluate(source).catch(error => ({ error: String(error) }));
    const firstRequest = await network.nextRequest(1000);
    await firstRequest.continue();
    const first = await firstPending;
    const secondPending = page.evaluate(source).then(value => ({ rejected: false, value }), error => ({ rejected: true, message: String(error) }));
    const secondRequest = await network.nextRequest(1000);
    await secondRequest.abort();
    const second = await secondPending;
    assert.equal(first.method, 'GET');
    assert.equal(second.rejected, true);
    assert.notEqual(firstRequest.id, secondRequest.id);
    return { first, second, differentIds: firstRequest.id !== secondRequest.id };
  } finally { await network.disable(); }
})();
```

源码依据：[`原生页面入口`](../moli-renderer-v8/src/context_bootstrap/huaibao/network.rs)、[`JSON控制与响应校验`](../moli-renderer-v8/src/network/interception.rs)、[`发送前broker`](../moli-fetch/src/interception.rs)、[`URL模式`](../moli-fetch/src/url_pattern.rs)、[`Node独立通道与pump`](../bindings/node/index.js)、[`宿主控制分发`](../moli-embed/src/control.rs)。示例实际运行结果由公共runner证据记录；静态说明不能替代真实请求行为或浏览器oracle验收。
