# Moli 更新与维护记录

## 2027-01-02 / S399 iframe 限制与权限对齐 Chrome（arm64 SDK 已验收）

**变化**

- `sandbox`、`allow`、`csp`、`referrerpolicy` 与响应头里的策略，在 iframe 里真正生效：该拦的表单、弹窗、跳转、脚本、请求都会拦，报错与 Chrome 一致。
- `srcdoc`、`about:blank`、`blob:`、`data:`、`javascript:` 框架正确继承策略、来源与 `Referer`。
- 修掉两类卡死（载入期间点锚点、跳 `mailto:`）和一处进程崩溃（Trusted Types 加 `document.domain`）。
- 跨源 iframe 的 `contentDocument` 不再能读到对方内容；`iframe instanceof Node` 等判断恢复正常。
- `document.domain` 与 `originAgentCluster` 按 Chrome 的规则生效。
- `eval`、`Function` 被拦时的报错文字与 Chrome 一致；`default` 策略自己抛的错误不再漏给网页。
- `contentWindow.chrome.app` 在新页面载入时才出现；`setTimeout('')` 返回 0，不建定时器。

**对现有脚本的影响**

- 以前能在沙箱、CSP、`X-Frame-Options` 限制下跑通的页面脚本，现在会和 Chrome 一样被拦。
- 网页脚本跨源读 `contentDocument` 会得到 `null`；`huaibao.dom` 的跨 iframe 接口不受影响。

**剩余差异与回归脚本**：见 [IFRAME_PERMISSIONS_DIFF.md](IFRAME_PERMISSIONS_DIFF.md)。

## 2027-01-02 / S399 深层选择器提速（arm64 SDK 已验收）

**变化**：`huaibao.dom.queryAll` 以及接收选择器的原生输入（`input.click` 等）更快，结果、顺序与报错不变。

| 页面 | 选择器 | 优化前 | 优化后 | Chrome |
| --- | --- | ---: | ---: | ---: |
| 小页面 | `.target` | 120 | 50 | 200 |
| 小页面 | `#only` | 110 | 20 | 200 |
| 小页面 | `button.btn` | 190 | 70 | 200 |
| 小页面 | `*` | 740 | 190 | 300 |
| 普通站点 | `.target` | 1450 | 650 | 2100 |
| 普通站点 | `#only` | 1330 | 220 | 2000 |
| 普通站点 | `button.btn` | 2900 | 970 | 2100 |
| 普通站点 | `*` | 13140 | 2420 | 2300 |
| 大主文档 | `.target` | 4190 | 1550 | 24900 |
| 大主文档 | `#only` | 3980 | 10 | 24800 |
| 大主文档 | `button.btn` | 7470 | 2970 | 23200 |
| 大主文档 | `*` | 26020 | 10050 | 14000 |
| 很多 iframe | `.target` | 3060 | 1370 | 5000 |
| 很多 iframe | `#only` | 2510 | 120 | 4800 |
| 很多 iframe | `button.btn` | 7350 | 2230 | 4900 |
| 很多 iframe | `*` | 43580 | 6270 | 5300 |
| 深嵌套 | `.target` | 960 | 370 | 2200 |
| 深嵌套 | `#only` | 860 | 10 | 2200 |
| 深嵌套 | `button.btn` | 2250 | 660 | 2300 |
| 深嵌套 | `*` | 13550 | 2000 | 2400 |
| 大量 shadow | `.target` | 6870 | 2790 | 15800 |
| 大量 shadow | `#only` | 5990 | 1880 | 14600 |
| 大量 shadow | `button.btn` | 8450 | 3320 | 13900 |
| 大量 shadow | `*` | 17470 | 7440 | 14400 |
| 混合重型 | `.target` | 22250 | 8730 | 51100 |
| 混合重型 | `#only` | 18730 | 1600 | 49500 |
| 混合重型 | `button.btn` | 47920 | 15930 | 49000 |
| 混合重型 | `*` | 235210 | 40450 | 35500 |

单位微秒，取中位数；“Chrome”列是在真 Chrome 里用网页脚本手写递归查同样的内容，它进不了跨源框架。

**做法**

- 选择器只解析一次，不再每棵树解析一遍。
- iframe 与 ShadowRoot 从现成的登记表反查，不再逐个节点扫描整页。
- 跨 iframe 的结果按文档成批包装，不再每个元素重新进入一次目标窗口。
- 以 `#id` 结尾的选择器直接查索引；标准的 `querySelector(All)` 在文档和 ShadowRoot 上同样受益。
- 原生输入只需要第一个匹配，找到即停。

**对现有脚本的影响**：无。公开接口没有变化。

**使用建议**：能写 `#id` 就写 `#id`；`'*'` 的耗时主要花在为每个元素创建 JS 对象上，命中越多越慢。

**回归脚本**：`doc/evidence/s399/full/selector-same.cjs`（随机页面新旧结果比对）、`selector-bench.cjs`（耗时）。

## 2027-01-02 / S398 WebSocket 指纹对齐 Chrome，移除 curl（arm64 SDK 已验收）

**变化**

- 页面和 Worker 的 `wss://` 与 Chrome 156 的 TLS 指纹一致，跟随 `emulation` 选择的套件。以前由 curl 发出，和 Chrome 完全不同。
- 握手头的顺序、大小写与 Chrome 一致，补上 `Pragma`、`Cache-Control`、`Accept-Encoding`、`Accept-Language`。
- 用调试协议中途覆盖 UA 后，页面里的 WebSocket 也改用覆盖值（按代码核对，未实测）。
- 移除 curl 及其依赖，arm64 库小约 1.5 MB。

**对现有脚本的影响**

- 公开配置、API 与 ABI 没有变化。
- WebSocket 的客户端证书只接受与网页请求相同的格式：PEM 证书加 PKCS#8 私钥，或 PKCS#12。合并成一个文件的 PEM、DER 和加密的 PEM 私钥不再可用；网页请求本来就不支持这些格式。
- 调试协议里 WebSocket 握手请求头的名字改为真实大小写。

**已知差异**：不声明 `permessage-deflate`，见 [DEBT.md](../../PLAN/DEBT.md)。

**回归脚本**：`node scripts/websocket-regression.cjs <SDK目录> [<CA> <证书> <私钥>]`。

**验收**：见 [EXECUTION_PLAN.md](../../PLAN/EXECUTION_PLAN.md) 的 S398。

## 2026-12-29 / S397 开发版完整日志、与 Chrome 比对和还原（arm64 SDK 与 Windows 开发版已验收）

**修复（影响正式包）**

- 网页没有捕获 `DOMException` 时，`window.onerror` 和 `error` 事件的文字把名字和正文写反了，例如 `Uncaught Failed to execute …: SyntaxError`。现在与 Chrome 一致：`Uncaught SyntaxError: Failed to execute …`。由 S395 引入，`sdk-0.1.2` 受影响，更早的版本没有。

**开发版日志**

- Windows 开发版也支持函数进出和逐步日志，以前只有 Linux arm64 有。
- 网页能调到的原生函数都有记录：没走统一绑定入口的由 V8 绑定层补记。试探 9171 个接口成员，漏记从 549 个降到 0。
- 新增字段 `access`、`internal`，新增记录 `settled`、`data`；`DOMException` 类报错以前文字为空，现在完整。
- 参数完整记录（上限 1 MB）；返回值超过 4096 字或字节只记长度和指纹。

**新工具**：`chrome-trace.cjs` 采集 Chrome 日志，`trace-diff.mjs` 比较，`trace-replay.mjs` 还原成 JS，`chrome-diff/replay.cjs` 在两边运行，`trace-coverage.mjs` 查漏记。用法见[对照手册](CHROME_DIFF_HANDBOOK.md#和-chrome-的日志直接比)。

**影响**：日志代码只编进开发版，正式 DLL 与 Node 包不含。公开配置、API 与 ABI 没有变化。

**验收**：见 [EXECUTION_PLAN.md](../../PLAN/EXECUTION_PLAN.md) 的 S397。

**发布**：`sdk-0.1.3`。Windows 开发版此前已先换进 `sdk-0.1.2`。

**未验证**：linux-x64 与 Windows 的 SDK 只过冒烟测试；Windows 开发版只跑过三档日志检查，没有跑接口完整性与大日志。

## 2026-12-28 / S395～S396 清除内部残留、标准接口改用 Rust、WebRTC 应答方（arm64 SDK 已验收）

**网页察觉不到引擎内部动作**

- 页面抛错或 Promise 被拒绝且没有处理时，不再读取错误的 `stack`、`name`、`message`，也不再调用网页的 `Error.prepareStackTrace`。以前会读，反调试脚本能据此识别。
- `console.log` 等方法按 Chrome 的规则转换参数：错误、函数、日期、正则调用 `toString`，普通对象只读 `Symbol.toStringTag`，代理对象不碰。
- 解析 HTML/XML、读画布尺寸、流排队、取消请求、注册自定义元素、按需安装接口时，不再经过网页可以改写的成员。
- 去掉残留的内部名字：弹窗包装变量、推送地址、自造的报错文字，以及 Chrome 没有的成员。

**标准接口改用 Rust**

- `AudioWorklet`、`URLPattern`、`Observable`、正文读取、字符串定时器等不再内嵌 JS。`huaibao` 与 `workerGlobalCount` 是自有扩展，保持不变。

**会影响结果的缺陷**

- IndexedDB：两个事务交叉时，后结束的事务会用旧数据盖掉已经提交的写入；`close()` 不等未完成的事务，紧接着升级版本会丢数据。两处都已修正。升级取消时，版本、仓库与索引名单会恢复。
- 事件处理函数统一按登记先后执行；`<body>` 上的窗口事件对窗口生效。

**补齐的能力**

- WebRTC 应答方：两个本地连接可以走完协商、接通和数据通道收发。全部由引擎模拟，不访问网卡，不发出网络请求。
- 位图与离屏画布可以在线程间转移；`ImageData` 支持 `float16`；补齐 `VideoFrame`、`AudioData`、编解码器状态、媒体密钥、录制、支付与投屏接口的参数检查和状态变化。
- 对话框的开关事件与 `requestClose`、`parseHTML`、ARIA 元素引用、元素级视图过渡、动画范围、键范围查询。
- 报错文字、参数检查次序、选项字典的读取次序按 Chrome 156 对齐。

**对现有脚本的影响**

- 公开配置、API 与 ABI 没有变化，使用手册无需改动。
- 宿主执行的脚本抛错时仍附带堆栈；网页设置过 `Error.prepareStackTrace` 时不附带。网页自身异常的日志只有消息与位置，没有堆栈。
- 开发版 exe 默认也不再提供 WebMCP 接口，与 Chrome 一致。

**性能**：与 2026-12-27 的包交替运行，取中位数。DOM 与事件微基准最多慢 2%，画布 `fillRect` 快约一半。

**已知差异**：编解码器不产生编码结果，见 [DEBT.md](../../PLAN/DEBT.md)。

**验收**：见 [EXECUTION_PLAN.md](../../PLAN/EXECUTION_PLAN.md) 的 S396。

**发布**：`sdk-0.1.2`。

**未验证**：linux-x64 与 Windows 只过冒烟测试；音频归属脚本未跑；Windows 开发版未经运行验证。

## 2026-12-27 / S394 剔除内部属性、补齐 Trusted Types、开发版日志（arm64 SDK 已验收）

- 网页不再能看到 Moli 的内部属性。以前画布用过 `getContext`、脚本插入页面、元素设过 `onclick` 之后，元素上会留下 `__moli…` 属性；现在全部存在网页看不到的地方。`window.huaibao` 不变。
- 对象自己身上不再有 Chrome 没有的属性：iframe 文档的 `write`、`open`、`close`，`new DOMException()` 的 `stack`，脱离文档的节点的类型标签，IndexedDB 原型上的事件方法，Worker 里只属于窗口的成员。脱离文档的文本、注释、片段、影子根改用标准原型。
- `document.adoptedStyleSheets` 与影子根的同名属性改成和 Chrome 一样的可观察数组：始终是同一个对象，整体赋值只替换内容，可以赋任意可迭代对象。
- 要求 Trusted Types 的页面，属性写入、`document.write`、`iframe.srcdoc`、`embed.src`、`object.data`、SVG 脚本地址等入口现在都会检查；`createPolicy` 的重名、禁用名、报错文字与 Chrome 一致。
- 实现 `Element.setHTML`、`ShadowRoot.setHTML`，配置名改为 `replaceWithChildrenElements`。
- 事件：`onclick` 等处理函数与 `addEventListener` 按登记先后执行；不再调用 Chrome 不认识的 `on…` 属性；`<body onresize>` 这类写法对窗口生效。引擎不再读取网页能看到的 `onload`、`document.body`、`URLSearchParams`。
- 没有颜色表的占位 GIF（常见的 1×1 透明图）算加载成功，以前误报 `error`。
- 对现有脚本的影响：
  - 公开配置、API 与 ABI 没有变化。
  - `onclick` 不再总是第一个执行；依赖旧顺序的脚本需要调整。
  - 网页自己 `new` 出来的 `DOMException` 没有 `stack`，与 Chrome 相同；引擎抛出的仍有。
  - 赋给 `adoptedStyleSheets` 的数组不再被直接采用，之后改原数组不影响页面，要改 `document.adoptedStyleSheets` 本身。
- 开发版 exe 可以记录 JS 每一步的取值，用法见[对照手册](CHROME_DIFF_HANDBOOK.md)。正式 DLL 不含这些代码。
- 性能（与上一版交替运行取中位数）：打开网页、新建页面、启动 Worker、内存都在波动范围内；`script.src`、`onclick`、`srcdoc` 三类属性每次写入多 1～2 微秒，是新增的安全检查。
- 已知差异：见 [DEBT.md](../../PLAN/DEBT.md)。
- 未验证：linux-x64 与 Windows 未编译。

## 2026-12-27 / S393 升级 V8 158 与 Temporal 精度（arm64 SDK 已验收）

- 新行为：
  - JS 引擎由 V8 15.2 升到 15.8.62.23。
  - `Temporal.Now` 不再给出未取整的纳秒：普通页面按 100 微秒、跨源隔离页面按 5 微秒取整，页面与 Worker 相同；`Date` 与 Chrome 一样按 5 微秒档取整后再截到毫秒。
- 对现有脚本的影响：公开配置、API 与 ABI 没有变化。大小可变的 `ArrayBuffer` 行为不变。
- 验收：见 [EXECUTION_PLAN.md](../../PLAN/EXECUTION_PLAN.md) 的 S393。
- 性能（与升级前的 S392 包交替运行，取中位数）：
  - 纯 JS 计算、JSON、正则、排序持平（±4% 以内）；首次启动 40.1 → 37.7 ms，新建页面 10.2 → 9.9 ms，20 个网页内存 335 → 341 MB，均在波动范围内或接近。
  - 原生接口单次略慢：`firstChild` 0.70 → 0.85 µs，`createElement` 7.4 → 7.8 µs，`document.all.length` 5.9 → 7.2 µs，`dispatchEvent` 54.7 → 57.7 µs；`id`、`getAttribute`、`getElementById` 持平。
  - 4000 节点网页打开 104.4 → 107.5 ms（慢约 3%），小网页持平。
- 已知差异：两条报错文字与 Chrome 156 不同、不支持 `import text`，见 [DEBT.md](../../PLAN/DEBT.md)。
- 未验证：linux-x64 与 Windows 未编译。

## 2026-12-27 / S392 移植上游 8 处兼容性修复（arm64 SDK 已验收）

- 新行为：
  - `document.all` 是实时集合，每次返回同一对象，不再每次重扫整个文档。
  - 赋值 `location` 后、新文档提交前，`location` 仍是当前文档的地址；期间用 `pushState` 等新增的历史条目会保留。
  - `new Worker` 遵守文档的 `worker-src` 及回退指令，被拒绝时异步派发 `error`；策略含 `'strict-dynamic'` 时放行。
  - `PerformanceObserver.supportedEntryTypes` 每次返回同一个冻结数组；`atob` 拒绝不完整的填充。
  - 视频、音频首个请求带 `Range: bytes=0-`，`Accept-Encoding` 为 `identity`；样式表声明的字体以样式表地址为 `Referer`。
  - Linux 上描述符编号超过 1024 时，libcurl 建立的连接不再失败。
- 对现有脚本的影响：在 `page.evaluate` 里直接赋值 `location` 仍不会发出请求（见 [DEBT.md](../../PLAN/DEBT.md)）；此前读地址会得到新地址，现在得到原地址。不要靠地址变化判断跳转成功，请用 `goto` 或在 `setTimeout` 里赋值。
- 使用手册：公开配置、API 与 ABI 没有变化。
- 验收与性能：见 [EXECUTION_PLAN.md](../../PLAN/EXECUTION_PLAN.md) 的 S392。
- 未验证：linux-x64 与 Windows 未编译。

## 2026-12-22 / S388 第二批 Chrome 154 差异、`addInitScript` 范围与单元测试

- 问题与原因：第二份差异清单（[S388-missing-batch2-triage.md](../../PLAN/S388-missing-batch2-triage.md)）的甲类各项，以及跑通 renderer 单元测试后新发现的偏差。单测此前没有执行过，上游测试的不少期望值也不是 Chrome 154 的行为。
- 新行为：
  - `page.addInitScript(source, { target })`：`page`（默认）覆盖当前页面、已加载的 iframe 与之后的导航；`worker` 覆盖 Dedicated Worker 与首次启动的 Shared Worker；`all` 两者都执行。
  - `performance.now()`：裸 `performance` 读取与调用不再走原型链查找，单次开销明显下降；对比脚本为 `scripts/gc-bench/now-compare.cjs`。
  - `fetch()`、`Request`、`import()`、`serviceWorker.register()`、`WebSocket` 等的参数校验、错误类型与文案同 Chrome；含空格的主机名编码为 `%20`。
  - 普通 `http://` 页面与 Worker 不再露出只属于安全上下文的接口与成员。
  - `ResizeObserver`、`IntersectionObserver` 改为下一帧投递并读取最新布局，布局很慢的大页面按耗时自动拉开检查间隔；以前可见元素可能报不相交，首次尺寸可能是 0×0。
  - `navigator.locks` 真正执行回调；此前返回 `undefined` 的占位方法改为返回 Promise。
  - Worker 内请求不再带 `sec-ch-ua*`；模块、预取与 Service Worker 脚本的请求头同 Chrome。
  - `iframe.sandbox`、`link.sizes`、`output.htmlFor` 等改为 `DOMTokenList`；`-webkit-` 前缀样式名归并到标准名。
  - 新增配置 `mediaDevices.devices`。
- 修复的缺陷：
  - Worker 中 `TextDecoderStream` 与 `textStream()` 读不出内容；`multipart` 边界带宿主标记；WebAssembly 露出提案接口。
  - Service Worker 的 `fetch` 事件不能取消；跨源 iframe 中的 `opener` 错误；着色器删除后立即失效。
  - iframe 有 `srcdoc` 时修改 `src` 会错误导航；导航后旧框架的 `navigator` 等取值器与 `fetch()`、`sendBeacon()` 会抛 V8 的 `no access`。
  - Worker 内动态 `import()` 失败且没有其他任务时，不派发 `unhandledrejection`。
- 影响范围与迁移（以下行为变化可能影响现有脚本）：
  - `fetch()` 的非法参数由放行改为拒绝；依赖旧报错文字的判断需要调整。
  - 不再存在：`webkitStorageInfo`、`webkitAudioContext`、`clearImmediate`、`ontouch*`、`navigator.getAutoplayPolicy`、Worker 的 `navigator.serviceWorker`、`MessagePort.onclose` 与端口 `close` 事件、Worker 实例的 `onmessageerror`、`DocumentFragment` 与 `ShadowRoot` 的 `getElementsBy*`。
  - `navigator.connection` 的 `type`、`downlinkMax` 只在配置后出现。
  - `new Request(request, { body })` 会把 `request` 标为已使用；克隆已读正文的文案改变。
  - 跨源的 `new Worker()`、`new SharedWorker()` 同步抛 `SecurityError`；空白框架注册 Service Worker 得到 `InvalidStateError`。
  - iframe 需先移除 `srcdoc`，修改 `src` 才会导航。
  - `encodingInfo()` 不再接受 `type: "record"`；`img.loading`、`iframe.loading` 缺省值为 `auto`。
  - `import source` 与 `import.source()` 在 Chrome 154 中是语法错误，正式构建已关闭。
  - `window.huaibao` 与 `window` 的名字顺序没有改动。
- 使用章节：[MOLI_CONFIGURATION.md](../../Huaibao/MOLI_CONFIGURATION.md) 的 `addInitScript`、[PAGE_FINGERPRINT.md](../../Huaibao/PAGE_FINGERPRINT.md) 的 `connection` 与 `mediaDevices`。
- 提交与构建：776de78a18 至 e75a978206；arm64 包为 Actions 51178576912。
- 验收：
  - renderer 单元测试 9049 条全部通过（Actions 51178582444，首轮 1 条偶发失败、单独重跑通过）；第一轮为 559 条失败。
  - 与 Chrome 154 实测对照的 101 个探针：12633 项一致，389 项不同；不同项为随机值、时间、环境差异与已记录的负债，与上一版相比没有退步。
  - 10 组回归脚本全部通过；在 Worker 内乱调全部接口 17282 次没有崩溃；普通 `http://` 页面的暴露面与 Chrome 一致。
  - `addInitScript`：`target: "all"` 时 iframe、普通/模块/嵌套 Worker 与 SharedWorker 都早于自身脚本执行；弹窗不注入。
  - 性能（arm64，每次）：`performance.now()` 约 1.6–1.8 微秒，缓存对象后的 `p.now()` 约 0.59 微秒；此前约 2.25 微秒。建页加关闭约 12 毫秒，Worker 启动约 5.3 毫秒，与上一版持平。
- 未验证与已知限制：
  - Windows 与 linux-x64 未编译本批提交，`performance.now()` 在 Windows 上的开销未测。
  - 画布、字体度量的默认值与 `requestAdapter` 配置未做；懒加载图片不会加载。剩余差异见 [DEBT.md](../../PLAN/DEBT.md) 的 S388 各条。

## 2026-12-22 / S387 补齐差异清单：报错、WebGL、画布、SVG、计时与默认值（arm64 SDK 已验收）

- 问题与原因：对照 Google Chrome 154.0.8037.92 正式版逐项核对用户提供的差异清单（[S386-missing-triage.md](../../PLAN/S386-missing-triage.md)），确认存在以下偏差：
  - 报错缺少 `Failed to execute 'x' on 'Y':` 一类前缀，缺参时不抛错或抛错方式不同。
  - WebGL 不记录状态，`getError()`、着色器编译结果、`getContextAttributes()` 与参数查询失真。
  - 画布颜色、字体、合成参数不按 CSS 规则规范化；SVG 反射属性大多返回 null 或互相覆盖。
  - 主文档的导航计时没有协议、状态码和正文大小；窗口坐标默认为 0。
- 新行为：
  - 报错：DOM、WebIDL、画布、Storage、URL 等接口的文案、错误类型、`stack` 首行与 `message` 可枚举性同 Chrome；返回 Promise 的方法缺参时返回拒绝。
  - WebGL：记录程序、缓冲、纹理、帧缓冲、清屏颜色等状态。不做真实渲染：绘制结果由 `canvas.dataurl`、`canvas.webglData`、`canvas.webgl2Data` 等配置返回；未配置时 `readPixels` 按当前清屏颜色返回。
  - 画布与字体：颜色、`font`、`filter` 等属性规范化；系统颜色、`FontFace` 本机字体判断、SVG 文字度量按 Chrome 规则回答。
  - SVG：反射属性返回对应的 `SVGAnimated*` 对象并双向同步 attribute；`className` 返回 `SVGAnimatedString`。
  - 计时：导航条目带协议、状态码、内容类型、编码与正文大小；`navigationId`、`confidence`、`activationStart` 等成员有值，`toJSON()` 的成员和顺序同 Chrome。
  - WebRTC、音频、定时器、Worker 与 Window 补齐缺失成员；函数 `length`、迭代器身份与 Chrome 一致。
  - 新增可配置项：`fonts.installed`、`media.types`、`permissions`、`storage.quota`、`keyboard.layout`、`mediaDevices.supportedConstraints`、`document.pictureInPictureEnabled`、`navigator.cpuPerformance`、`screen.screenX/screenY`、`canvas.webglData`。省略时使用 Chrome 154 的默认值。
- 影响范围与迁移：无接口删除。依赖旧报错文案、旧的 `null` 返回值或窗口坐标为 0 的脚本需要调整；需要 0 坐标时配置 `screen.screenX`、`screen.screenY`。
- 使用章节：[PAGE_FINGERPRINT.md](../../Huaibao/PAGE_FINGERPRINT.md)、[GITHUB_BUILD.md](../../Huaibao/GITHUB_BUILD.md)。
- 提交与构建：74f09217e9 至 5f2f7f6b6e；最终 arm64 包为 Actions 50983228616。
- 验收（arm64 release SDK，`libhuaibao.so` sha256 063cb765…e3da，2026-12-22）：
  - `scripts/gc-bench/missing-probe/` 与真 Chrome 154 对比，一致项/总项：报错 501/512、WebGL 849/1036、2D 画布与字体 206/219、SVG 反射 425/435、构造函数 888/982、缺参调用 803/893、系统颜色 84/84。WebGL 的差异主要来自显卡参数和着色器语法检查。
  - 函数 `length` 与 `name` 共 10177 项，7 项不同；主文档导航条目的成员、类型与 `toJSON()` 顺序全部一致。
  - 回归：时钟 17/17、Worker 时钟屏障、Temporal、隔离、s373、s376、s378、s381、s385 与输入全部通过。请求头完全一致的数量与 S385 相同（HTTP/2 74/91，HTTP/1.1 75/91，在 4c9ae8a446 的包上测得，之后未改请求头）。
  - 性能：新建 Page 10.6 毫秒、`goto` 11.3 毫秒、iframe Realm 7.0 毫秒，与 S385 持平。
  - 单测：`moli-time` 37/37、`moli-webapi-declare-derive` 61/61。
- 未验证与已知限制：
  - Windows 与 linux-x64 未编译本批提交。renderer 内的 Rust 测试只做了类型检查，没有执行。
  - 默认值取自 Linux 版 Chrome 154。系统颜色、`caption`/`menu` 系统字体与媒体编解码在 Windows 版上可能不同，未核对。
  - 压缩过的主文档，`contentEncoding` 为空，`encodedBodySize` 按解码后大小计算。
  - 着色器只识别必然出错的源码；`measureText()` 未配置时仍返回 0。
  - 其余简化实现、未实现的构造函数与剩余文案差异见 [PLAN/DEBT.md](../../PLAN/DEBT.md) 的 S387 各条。
- 构建流程：全平台构建时额外产出 `huaibao-dev-win32-x64`，含同一提交的 `moli.exe` 与 `huaibao.dll`；手动触发默认的 arm64 构建不产出。

## 2026-12-19 / S385 修默认 Chrome 身份 C1–C6 与 SameSite Cookie 漏发（arm64 SDK 已验收）

- 问题与原因：
  - 主框架页内导航沿用旧文档（SDK 页面为 `about:blank`）的站点上下文，同站的脚本、图片、iframe、fetch、表单都被当成跨站：`SameSite=Lax/Strict` Cookie 全部漏发，并误发 `Sec-Fetch-Storage-Access: active`。
  - WebGL1 有 251 个、WebGL2 有 453 个常量错写成 0。
  - 每个请求都带 `DNT: 1`，与 `navigator.doNotTrack === null` 矛盾；`Priority` 固定为 `u=1, i`；请求头顺序与 Chrome 不同；HTTP/1.1 头名全小写、`Host` 在最后、没有 `Connection`。
  - `importScripts` 一律拒绝跨源脚本；Chrome 以 `no-cors` 加载，只屏蔽报错。
- 新行为（对照 Google Chrome 154.0.8037.92 正式版实测）：
  - 顶层导航及新文档以自身 URL 为第一方；子框架仍保留顶层上下文。
  - `DNT: 1` 只在 `fingerprint.profile.navigator.doNotTrack` 为 `"1"` 时发送。
  - `Priority` 按资源类型取值，文档内前 5 张非小图为 `u=2, i`；HTTP/1.1 不发该头。
  - 导航、子资源、媒体、EventSource、Worker 主脚本、CORS 预检各用一张实测顺序表；HTTP/1.1 头名大小写同 Chrome，页面自定义头保留原大小写，JS 读取仍为小写。
  - POST 导航带 `Cache-Control: max-age=0`；样式与 CSS/JSON 模块的 `Accept` 同 Chrome；标签发出的同源 CORS 请求带 `Origin`；预检与 Worker 主脚本不带 `sec-ch-ua*`。
  - `importScripts` 可加载跨源脚本，其编译和运行错误统一为 `NetworkError`。不带 `crossorigin` 的脚本预加载改为 `no-cors`。
- 影响范围与迁移：无配置项和接口变化。依赖旧请求头的服务端规则（例如要求 `DNT`）需要调整；同站请求会带上以前漏掉的 Cookie。
- 使用章节：[EXTERNAL_EMULATION.md](../../Huaibao/EXTERNAL_EMULATION.md)、[PAGE_FINGERPRINT.md](../../Huaibao/PAGE_FINGERPRINT.md)、[MOLI_CONFIGURATION.md](../../Huaibao/MOLI_CONFIGURATION.md)。
- 提交与构建：12047de0c7、dfcb748fa9、98ec13dbd3、ce9b4e87b7；最终 arm64 包为 Actions 50515065950。dfcb748fa9 三平台编译通过（50509591739），之后两次提交只编译了 arm64。
- 验收（arm64 release SDK，`libhuaibao.so` sha256 031b06e8…e366，2026-12-19）：
  - `scripts/gc-bench/s385-accept.cjs` 30/30；首版 24 项在旧 SDK 上失败 20 项。
  - `h2-headers-capture.cjs` + `headers-diff.cjs`：与 Chrome 完全一致的请求，HTTP/2 由 0/91 到 74/91，HTTP/1.1 由 0/91 到 75/91。
  - 回归：s373、s376、s378、s381、s383、时钟 17/17、Worker 时钟屏障、隔离、Temporal、输入全部通过。
  - 性能：新建 Page 约 10ms、`goto` 约 11ms、iframe Realm 约 7ms，与 S383 持平。
  - 单测：`moli-browser-profile` 48/48；`moli-fetch` 373 通过、16 失败，失败项在改动前已存在（见 PLAN/DEBT.md）。
- 未验证与已知限制：
  - Windows 与 linux-x64 未运行。renderer 内的 Rust 测试只做了类型检查，没有执行。
  - 剩余请求头差异见 `PLAN/S-persona-handoff.md` §2.6。带 `crossorigin` 的图片不经预加载扫描，前 5 张的提升名额顺序可能与 Chrome 差一位；脚本重复设置同名头时 Moli 分两行发送，Chrome 合并为一行。
- 构建流程：手动触发默认只编译 linux-arm64 并用满 4 核，`-f platforms=all` 编译三平台。两次实测整体 16.5 与 17.0 分钟，此前为 14–14.5 或 20–21 分钟。

## 2026-12-19 / S383 修 `timeOrigin` 未取整与 `performance.now()` 尾差（arm64 SDK 已验收）

- 问题与原因：
  - `performance.timeOrigin` 直接返回原始 epoch，露出 4 位小数（如 `…716.8843`）；Chrome 取整到 0.1ms。`chrome.csi()`、`chrome.loadTimes()` 和样式表资源的 `startTime` 也带出同一个未取整的值。
  - 单调零点取自进程启动时刻，`performance.now()`、`Event.timeStamp` 的 double 尾差只有 1e-14，等同于电脑刚开机；Chrome 的零点是系统开机，尾差随开机时长变大。
- 新行为（依据 Chrome 154.0.8037.154 源码 `performance.cc`、`performance_timing.cc`、`loadtimes_bindings.cc`）：
  - 创建 `Performance` 时按隔离能力收敛 `timeOrigin`（0.1ms，跨源隔离 5µs），Window、iframe、Worker 一致；`performance.timing` 随之取自收敛后的值。
  - `csi().startE/onloadT` 为整毫秒，`loadTimes()` 各时间为整毫秒换算的秒。
  - 带网络起点的资源条目改用与 `now()` 相同的换算，不再露出微秒小数。
  - 单调坐标加上开机时长偏移：每进程随机一次，2 小时到 7 天，对数均匀。不读取宿主真实时长，因为服务器常连续运行数月。
- 影响范围与迁移：公开类型、调用方式和步长都不变；依赖 `timeOrigin` 4 位小数的脚本会得到 1 位小数。无配置项。
- 提交与构建：0203b0bf75，Actions 50495883374。
- 验收（arm64 release SDK，`libhuaibao.so` sha256 7081418b…4ec，2026-12-19）：
  - `scripts/gc-bench/s383-accept.cjs` 13/13，连跑 5 个进程均通过（旧 SDK 失败 7 项）；各进程 `now()` 尾差 1.5e-9 到 4.8e-8，典型值 `23.100000023841858`。
  - 回归：时钟 17/17、Worker 时钟屏障、`s380-temporal`/`s380-isolation`、`s381-accept` 11/11、`s378-accept`、`s376-accept`、`s373-accept` 13/13、输入回归均通过。
  - 性能：100 万次 `performance.now()` 新旧中位 2229–2401 对 2325–2438 毫秒，持平。
- 未验证与已知限制：
  - Windows/x64 只构建未运行；没有在真 Chrome 154 上对照，依据为其源码。renderer 内的 Rust 测试已随行为更新，但未执行。
  - `IntersectionObserverEntry.time` 返回 epoch 毫秒，Chrome 返回相对 `timeOrigin` 的时间；本次未改，已记入 PLAN/DEBT.md。
- 使用章节：[HUAIBAO_CONTROLS.md 时间戳精度与推进](../../Huaibao/HUAIBAO_CONTROLS.md#时间戳精度与推进)。

## 2026-12-19 / S381 超时只关闭出事的 Page、修退出段错误（arm64 SDK 已验收）

- 问题与原因：
  - 任一 Page 操作超过 60 秒（写死，不可配置），moli-embed 就作废整个 engine：同 Browser 的其他 Page 全部不能用，`browser.close()` 也失败。
  - Promise 等待在 renderer 里另有写死的 30 秒上限，`goto` 等待 complete 也写死 30 秒，与 60 秒不一致。
  - engine 作废后立刻 `process.exit` 会段错误（旧 SDK 3/3 复现）。gdb 栈：`render_runtime` 线程释放 isolate 时调用 `v8__Platform__UnwrapClockPlatform`，查的 `wrappers` 静态表已被 `exit()` 的静态析构销毁。
- 新行为：
  - 超时按 Page 处理。软超时（默认 60 秒）作用于 `evaluate`/宿主控制返回的 Promise 和 `goto` 文档提交后的 complete 等待，到期只拒绝本次调用；硬截止为软超时 + 5 秒，renderer 被同步脚本卡住或主文档迟迟不到时只关闭本 Page，错误以 `; Page closed` 结尾。engine 与其他 Page 不受影响。
  - Page 通道请求可带 `timeoutMs`（1..86400000 整数毫秒，非法值在提交时拒绝）；控制通道的同名业务字段不受影响。
  - `platform_ext.cc` 的 `wrappers` 表与互斥量改为永不析构（NoDestructor 做法），退出期间其他线程仍可安全查表。
- 影响范围与迁移：默认值下，Promise 等待从 30 秒变为 60 秒，`goto` 加载等待从 30 秒变为 60 秒；原来“一页超时拖垮整个 Browser”的情况变为只关闭该页。ABI 仍为 v2。
- 使用章节：[HUAIBAO_PAGE_CONCURRENCY.md 超时与卡死的Page](../../Huaibao/HUAIBAO_PAGE_CONCURRENCY.md#page-timeout)；Node 侧变化见 [HUAIBAO_UPDATES S381](HUAIBAO_UPDATES.md)。
- 提交与构建：39ac4fc38c、e85b96df3e，Actions 50448943318 三平台构建通过。
- 验收（arm64 release SDK，`libhuaibao.so` sha256 134b1baa…8c53，2026-12-19）：
  - `scripts/gc-bench/s381-accept.cjs` 11/11：超时 45 秒时 35 秒的 Promise 能等到；4 个 Page 中一个卡死期间，其余 3 个 5 秒内完成 13472 轮调用、最坏延迟 10ms，卡死页 6 秒后以 `; Page closed` 拒绝，`close()` 直接成功。
  - 示例 `timeout-node.mjs`：软超时 2002ms、硬截止 7002ms，passed=true。
  - 段错误：原复现脚本 0/3（旧 SDK 3/3）；硬截止关闭后 0–40ms 内 `process.exit` 并行 26 次，0 次段错误。
  - 回归：`s378-accept` 18/18、`s376-accept` 17/17、`s373-accept` 13/13、`s380-isolation`/`s380-temporal` 全部通过、`huaibao-input-regression` 通过、时钟回归 17/17、Worker 时钟屏障通过、host-controls 4 个 Node 示例 passed。
  - 性能与资源（4 核，新旧 SDK 同条件，`s380-concurrency-bench` 8 页）：每核吞吐持平（22535 对 22090 次/秒）；内存峰值 1128 对 1494 MB；200 轮开关 Page 后内存平台期增长 15 对 13 MB，无泄漏；串值 0。单次调用延迟 150–210 微秒，新旧无可区分差异。
- 已知限制：
  - 主文档只返回响应头、正文一直不到时，被关闭 Page 的原生释放要等到导航开始约 30 秒后网络层超时；期间其他 Page 最坏延迟 12ms 不受影响，但 `browser.close()` 会等它。旧 SDK 主动 `page.close()` 同样如此，已记入 PLAN/DEBT.md。
  - `page-concurrency-regression.mjs` 依赖 dev 专有的 `runtimeStats`，本次只有 release 产物，未运行。
  - Windows/x64 只构建未运行。

## 2026-12-19 / S380 country/locale/时区按 Page 独立生效，Rust 原生实现（arm64 SDK 已验收）

- 问题与原因：
  - Huaibao 集成时只把时区接进了 Date/Intl。country 推导出的 locale 没有任何生产代码消费，`Intl`、`toLocaleString` 等一律是 en-US。
  - 时区的包装用 JS Proxy 顶替了 `Date` 和 `Intl.DateTimeFormat`。设置时区后，`Function.prototype.toString.call(Date)` 返回 `"function () { [native code] }"`，函数名丢失，可被检测。
  - 有时区覆盖时，`Date#toString`/`toTimeString`/`Date()` 不带括号内的时区名。
  - `Temporal.Now` 与 `document.lastModified` 用的是进程默认时区（UTC）。
  - 只传 `locale`（不传 country/timeZone）时整项被忽略。
- 新行为：
  - Date 与全部 Intl 构造器由 Rust 注册的原生函数顶替，没有 Proxy。name、length、`prototype` 描述符、静态属性顺序、子类化、调用栈都与原生一致。
  - 本 Page 的 locale 作为省略 locales 时的默认值，覆盖：
    - 全部 Intl 服务；
    - Date、Number、BigInt、数组、Temporal 的 `toLocaleString` 系列；
    - String 的 `localeCompare`、`toLocaleUpperCase`、`toLocaleLowerCase`。
  - 页面显式传入、且受支持的 locale 优先。
  - 时区名由 ICU `ucal_getTimeZoneDisplayName` 生成，与 V8 原生同源。
  - `Temporal.Now`、`document.lastModified` 按 Page 时区。
  - 子 Realm 与 Dedicated Worker 经 PageClock 继承。
  - 同一进程中每个 Page 各自独立。
  - 非法 locale（如 `en_US`）使 `newPage`/`reset` 报错，大小写自动规范化。
  - 性能：页面省略 locales 时传标签字符串，命中 V8 的格式器缓存；`Date#toLocale*` 无参调用复用本 Realm 缓存的原生格式器。
- 影响范围与迁移：
  - 原来设了 country 的 Page，日期、数字格式和排序会变成对应国家的样式，这正是手册承诺的行为，此前未生效。
  - 公开配置字段与默认值不变。
  - `navigator.language`、界面文案、字体、语音、键盘不在本次范围。
- 使用章节：[MOLI_CONFIGURATION.md](../../Huaibao/MOLI_CONFIGURATION.md) 的 country、locale、timeZone 三行；`bindings/node/index.d.ts` 的 `locale`、`timeZone` 注释。
- 提交与构建：d552802ee0、b7050f485e、002c4b1014，Actions 50432117833，三平台构建通过。
- 验收（arm64 SDK；对照为服务器无头 Chromium 130.0.6723.31，2026-12-19 采集）：
  - `s380-tamper-probe`：与 Chromium 相同 87/91 项。剩余 4 项为版本差异：
    - V8 15.2 的 locale 报错文本；
    - `toTemporalInstant`；
    - `Date()` 两次采集的时刻不同。
  - `country-date-probe`：15 个用例 × 主文档/iframe/Worker，一、二两组全部正确。剩余差异：
    - SA 历法、IN 长格式、TR 时区名：用未包装的原生 V8 15.2 显式传 locale 复现，属 ICU 数据版本差异；
    - TR 的大小写：V8 源码确认默认 locale 为 tr 时走慢路径，返回 `İ`；Chromium 对照返回 `I`，属 Playwright 事后模拟 locale 的局限；
    - iframe 的 `lastModified` 只差采集秒数；
    - navigator 语言与 Accept-Language 属驱动差异。
  - `s380-temporal-check` 120/120；`s380-isolation-check` 全部通过。后者包括：同进程 JP、DE、不设国家三个 Page 并发三轮；reset 不串值；非法 locale 被拒绝。
  - 回归：`s378-accept` 18/18、`s376-accept` 17/17、`s373-accept` 13/13、`huaibao-input-regression` 10/10、时钟回归 17/17、Worker 时钟屏障、缓存探针、`s379-probe` 144/153、`chromium-oracle` 71/87，均与 S379 相同。
  - 单线程性能（JP，单次）：
    - `date.toLocaleString()` 3.1 微秒，原生 2.2；
    - `toLocaleString` 数字 25–30 微秒，原生 22；
    - `localeCompare` 1.5 微秒；
    - `new Intl.NumberFormat()` 20 微秒，原生 9；
    - `new Date(y,m,d)` 3.7 微秒，旧版 2.5。
  - 并发（4 核，`s380-concurrency-bench`）：
    - 吞吐：8 页设国家每秒 51676 次（不设国家 59273），16 页每秒 44701 次（不设国家 59186）；
    - CPU 2.5–2.7 核，内存峰值 1.0–1.4 GB，与旧版同一量级；
    - 串值 0；
    - 200 轮开关 Page，内存在 230 MB 左右进入平台期，与旧版一致（234 MB），无泄漏。
- 已知限制：
  - 以 Proxy 作 `new.target` 构造时，`prototype` 被多读一次。
  - 显式以 `window` 为接收者调用 String 的 locale 方法会抛 TypeError。
  - Windows/x64 只构建未运行。
  - Chromium 130 比 Moli 模拟的 Chrome 旧约 20 个大版本，Temporal 无法对照（只做自洽检查）。

## 2026-12-17 / S379 按 Chromium 对照修可检测差异（arm64 SDK 已验收）

- 来源：首次浏览器对照（见下一节）。用户 2026-12-17 回复“先做这批吧”。
- 依据：服务器无头 Chromium 130 实测，探针为 `scripts/gc-bench/s379-probe.cjs`、`s379-named-edge.cjs`、`s379-create-event.cjs`，比对工具为 `oracle-diff.py`。
- 已改（每项第一行为改动前 Moli 的实测）：
  1. `location.hash`
     - 旧：`/p#abc` 清空后为 `/p`；原 URL 无 fragment 时设为 `#`，会导航并触发 hashchange/popstate。
     - 新：用 URL 解析器设置 fragment（含百分号编码）。清空后保留 `/p#`；原本无 fragment 时，设为 `#` 或空串都不导航。后者跟随 Chromium，规范为严格比较。
  2. `document.createEvent`
     - 旧：`WheelEvent`、`ErrorEvent`、`PopStateEvent`、`PageTransitionEvent`、`AnimationEvent`、`TransitionEvent`、`CloseEvent`、`TrackEvent`、`IDBVersionChangeEvent`、`WebGLContextEvent` 抛 NotSupportedError；`BeforeUnloadEvent`、`DragEvent`、`HashChangeEvent` 返回普通 Event；`SubmitEvent` 可以创建。
     - 新：接口表按 Chromium 实测支持表重写。`SubmitEvent`、`DeviceMotionEvent`、`DeviceOrientationEvent` 抛 NotSupportedError。
     - `BeforeUnloadEvent` 不可构造，改为原生创建；`returnValue` 从空占位改为真实的 DOMString 存取。Moli 不派发 beforeunload，不据此拦截导航。
     - 本地测试 `forms.rs` 与 WPT fixture `form-submit-event-basic.html` 原先断言 `createEvent('SubmitEvent')` 成功，与 DOM 规范和 Chromium 都不符，已改为断言 NotSupportedError。
  3. `getClientRects()`（Element 与 Range）
     - 旧：返回普通数组，`Object.prototype.toString` 为 `[object Array]`，自有键含 `length`，索引可写、可删。
     - 新：返回真正的 `DOMRectList`。
       - 索引由拦截器提供：只读、configurable、`delete` 返回 false、严格模式赋值抛 TypeError。
       - `item()` 越界返回 null，缺参数按 WebIDL 抛 TypeError。
     - 本地测试 `misc.rs`、`detached_document_and_element_surfaces.rs` 原先断言 `Array.isArray` 为 true，已改。
  4. `document.<name>` 命名属性（HTMLDocument，`[LegacyOverrideBuiltIns]`）
     - 旧：完全没有。
     - 新：按 name 暴露 `embed`、`form`、`iframe`、`img`、`object`；`object` 和带 name 的 `img` 另按 id 暴露。
       - 唯一命中是 iframe 时返回其 WindowProxy；多个命中时返回实时 HTMLCollection。
       - 遮住原型上的内置成员和实例上的 expando，`location` 例外。
       - 只有主文档和 iframe 文档有命名属性；`createHTMLDocument()` 和 `new Document()` 创建的文档没有。
       - 命名属性名出现在 `Object.keys`/`getOwnPropertyNames` 里。
     - 实现：
       - DOM 侧新增按文档限定的索引查询，取值走 id/name 索引；只有枚举时才遍历整棵树。
       - `shortcut`：未实现规范中 object/embed 的 “exposed” 嵌套过滤。
     - 已知副作用：Moli 有两处 native 代码通过 JS 属性读取 `document.defaultView`（element.rs、lifecycle.rs）。页面里如果有名为 `defaultView` 的表单，这两处也会读到表单；Chromium 的 C++ 内部不受影响。真实页面几乎不会这样命名。
- 撤出：无 Location 的 3xx（DEBT 已补记）。window fetch 主路径拿不到重定向模式，改动面约 40 处，或者要碰缓存元数据，不值得。
- 改正：`SVGTransform.setMatrix.length` 改回 1（上一节已记录），随本批一起编译。
- 使用手册无需改动：只把标准 API 行为对齐 Chromium，不涉及公开配置和 huaibao 方法。
- 首版构建后补修两处，提交 d0d52db2c2：
  - `DOMRectList.prototype[Symbol.iterator]` 原是占位回调，展开语法会抛 TypeError，改为 `Array.prototype.values`（与 Chromium 一致）。
  - `createEvent` 恢复 `DeviceMotionEvent`、`DeviceOrientationEvent`。首次全表对照在 about:blank 上做，这两个只在安全上下文暴露的接口被误判为不支持。
- 验收：Actions 50086262394，三平台构建通过。在 arm64 SDK 上：
  - `s379-probe` 与 Chromium 相同 144 项，剩余 9 项都不是 Moli 问题：
    - 2 项是撤出的 302；
    - 6 项是驱动差异：Playwright 新页面先停在 about:blank，`history.length` 多 1；
    - 1 项是两种驱动对节点的序列化方式不同。
  - `s379-named-edge` 15/15 一致；`s379-create-event` 全表一致。
  - `chromium-oracle` 由 61 项一致提升到 71 项，剩余为已知项：statusText、302、SVG 文本、FontFace、fetch 资源计时，另有 Chromium 自身崩溃项和耗时数字。
  - 回归：`s378-accept` 18/18、`s376-accept` 17/17、`s373-accept` 13/13、`huaibao-input-regression` 10/10、`huaibao-clock-regression` 17/17、Worker 时钟屏障通过、缓存命中探针一致。
- 性能代价：`s379-doc-access-bench` 新旧 SDK 交替各 3 次。每次读取 `document.xxx` 多约 1.0–1.5 微秒；以 10 万次计，`createElement` 从 204–249 ms 升到 333–409 ms。
- 顺带发现（未处理）：
  - 旧 SDK 读一次 `document.body` 约 3.8 微秒、`document.title` 约 14 微秒，明显慢于 Chrome。
  - 页面脚本长时间运行导致引擎作废后，`browser.close()` 会段错误。
- 未验证：
  - Windows/x64 只编译不运行。
  - Chromium 130 与 Moli 模拟的 Chrome 150 前后相差约 20 个大版本。

## 2026-12-17 / 首次浏览器对照（服务器无头 Chromium 130）

- 背景：`AGENTS.md` 的浏览器验收规则是为 Codex 写的。用户确认 Claude 改用服务器上的无头 Chromium 作 oracle，这条约定写在仓库 `CLAUDE.md` 的“Claude Code 补充约定”。
- 工具：`scripts/gc-bench/chromium-oracle.cjs`。同一套探针分别跑 Chromium 和 Moli SDK，共 87 个叶子值；结果 JSON 存在本地 `doc/evidence/browser-oracle-20261217/`（被忽略）。
- 对照对象：headless Chromium 130.0.6723.31，2026-12-17 采集；被测为 S378 的 arm64 SDK（Actions 50030136625）。61 项一致。
- 已确认与 Chromium 一致的 S376/S378 改动：
  - S378：19 处方法 length、Streams 不调用页面 `catch`、onerror 严格 true、iframe 初始文档 quirks 且无 doctype、三种 Worker 主脚本的 Fetch Metadata、WorkerNavigator 无 vendor 等属性、HTTP/2 `statusText` 为空串、XHR 流式中断收尾。
  - S376：Blob 构造顺序与分离检测、Streams 不受 `Array.prototype` 污染、`pattern` 不受 `RegExp.prototype.exec` 劫持、XMLSerializer 参数、媒体属性命名空间。
- 更正 1 项：`SVGTransform.setMatrix.length`，Chromium 为 1，S378 照上游改成了 0，已改回。
- 无法对照：B10（`Object.prototype.get` 污染后读 HTMLCollection 索引描述符）在 Chromium 130 中渲染进程崩溃，属于 Chromium 自身缺陷。Moli 按规范返回数据描述符。
- 新发现的差异（`getClientRects`、`createEvent`、`document` 命名属性、`location.hash` 已在 S379 修复；其余未修）：
  - `getClientRects()` 返回普通数组。`Object.prototype.toString` 得到 `[object Array]`，Chromium 为 `[object DOMRectList]`。
  - `document.createEvent` 中，`BeforeUnloadEvent`、`DragEvent`、`HashChangeEvent` 返回普通 `Event`；`SubmitEvent` 本地支持，Chromium 抛 `NotSupportedError`。
  - `document.<name>` 命名属性不可用：`document.probeForm` 本地为 undefined，Chromium 返回该表单。
  - SVG `getComputedTextLength`、`getSubStringLength`、文本 `getBBox` 恒为 0。
  - `new FontFace()` 刚构造时 status 为 loaded，Chromium 为 unloaded；`local()` 不存在的字体也能 load 成功，Chromium 为 NetworkError。
  - fetch 不产生资源计时条目（F8）。
  - 清空 `location.hash` 后 URL 末尾 `#` 被去掉，Chromium 保留 `/p#`。
  - 无 Location 的 302：error 模式抛 TypeError，follow 模式返回 opaqueredirect；Chromium 两种都返回 `basic:302`。已在 DEBT 中，此次确认。
  - HTTP/1 自定义 reason：Chromium 为 "Fine"，本地为 "OK"。已在 DEBT 中，此次确认。
- 使用手册无需改动：只新增验证工具和证据。

## 2026-12-17 / S378 上游未接提交第一批：反检测差异与稳定性（arm64 SDK 已验收）

来源：S377 盘点（本地报告 `doc/reports/UPSTREAM_UNPORTED_AUDIT_20261217.md`）。用户 2026-12-17 按“对反检测用途有用”的取舍，选定第一批。

验收脚本 `scripts/gc-bench/s378-accept.cjs`。修复前的 S376 SDK 跑完了前 15 项，只通过 3 项（都是回归项），随后在深层 DOM 测试处段错误退出。下列“旧行为”都是这次实测的结果。

1. 方法 `length`（上游 `63473feb30` 及上游后续数值）
   - 旧：IndexedDB 的 `put`/`add` 为 2，`count`/`getAll`/`openCursor` 为 1–2，`createIndex` 为 3，`transaction`/`createObjectStore` 为 2，`IDBCursor.continue` 为 1。
   - 同类问题一并修正：`DOMTokenList.add`/`remove`、2D 与 Offscreen 的 `fill` 改为 0，`XPathResult.snapshotItem` 改为 1。
   - 更正：`SVGTransform.setMatrix` 一度按上游改为 0（SVG2 写法），Chromium 130 对照实测为 1，已改回 1（随下次构建生效）。
   - 新：按 WebIDL 只计必填参数，共 23 处声明。
   - `Element.animate` 本地是 1，正确，上游的 0 不跟。
2. Streams 内部拒绝（上游 `8b08758bd1`）
   - 旧：原生流操作会读取页面的 `Promise.prototype.catch`，页面 getter 抛出的异常直接冒到页面。
   - 新：改用 V8 `mark_as_handled`。
   - 配套修改：Window 与 Worker 宿主在派发 `unhandledrejection` 前跳过已有处理器的 promise。否则在拒绝之后才标记的内部 promise（例如 `releaseLock` 后新建的已拒绝 `closed`）会被误派发。上游照搬会有这个回归。
3. `window.onerror` 只在返回严格的 `true` 时才取消事件（上游 `e577ded2d9`）。旧：返回 1 或 "x" 也会取消。
4. 内部描述符记录改用 null 原型（上游 `d9928760ed`）。旧：污染 `Object.prototype.get` 后，`Object.getOwnPropertyDescriptor(集合, 0)` 抛出 TypeError。
5. iframe 初始 about:blank 文档和轻量空白弹窗不再带 doctype，采用 quirks 模式（上游 `815554cedf`、`06aae76199`）。旧：`compatMode` 为 `CSS1Compat`，doctype 不为 null。
6. Worker 主脚本请求的 Fetch Metadata（上游 `59b0aa9754`）
   - 旧：专用 Worker 发出 `Sec-Fetch-Dest: script`、`Mode: cors`；嵌套 Worker 和 SharedWorker 完全不带 `Sec-Fetch-*`、`Accept` 和客户端提示头。
   - 新：dest 分别为 `worker`/`sharedworker`，mode 为 `same-origin`；嵌套 Worker 的凭据模式按脚本类型设置。
   - 本地网络策略和拦截仍把它们归类为 Script 资源。
7. Worker 中的 `navigator` 不再暴露 `vendor`、`vendorSub`、`productSub`（上游 `d8073b72a2`；规范为 `[Exposed=Window]`）。Window 上不变。
8. `statusText`（上游 `cfc97efe51` 的最小版）
   - 旧：实际协商到 HTTP/2 时，fetch 和 XHR 的 `statusText` 都是 "OK"，Chrome 是空串。
   - 新：协商到 HTTP/2 或 HTTP/3 时返回空串。
   - 未做（见 DEBT）：HTTP/1 服务器自定义的 reason 仍用标准短语；H2 响应从缓存读出时，也回落到标准短语。
9. 动画扫描不再为每个元素序列化并重新解析整份样式表（上游 `458f3c9951`，原样套用）。旧：4000 条规则加 200 个动画元素，耗时约 10 秒。
10. 布局构建递归深度上限 256（对应上游 `87f875c8f7`、`3897c904bd` 的布局部分）
    - 旧：深层嵌套 DOM 让进程段错误退出，同进程的所有 Page 一起丢失。
    - 新：超过上限的子树不生成布局盒，效果等同 `display:none`，几何为 0，不抛异常。
    - 与上游的差别：上游返回 `DepthLimitExceeded`，并把渲染线程栈加到 16 MiB。本地保持 8 MiB，所以上限更保守。
11. 已移除 iframe 的 contentWindow/contentDocument 身份缓存改为弱引用，GC 后清理死条目（上游 `3239d00706`、`622beac089`）。旧：移除 30 个各占 32 MB 的 iframe 后，进程内存增长 982 MB，回收不掉。
12. XHR 流式响应体中途失败时走请求错误步骤（上游 `645af59622`）。旧：停在 readyState 3，3 秒内没有任何事件。
- 撤下：`location.hash` 清空导致整页导航（G3 B19）。实测本地不存在：该问题是上游 `536fa76aee` 引入的回归，本地停在它之前。另有一处细节差异待 oracle 确认：清空 hash 后本地 URL 末尾没有 `#`，规范应保留。
- 使用手册无需改动：不改公开配置和 huaibao 方法，只把标准 API 行为对齐 Chromium。
- 验收：Actions 50030136625（提交 5231e7851a），三平台构建通过。在 arm64 SDK 上：
  - `s378-accept` 18/18：
    - 动画扫描 9,951 ms → 62 ms。
    - 移除 iframe 后进程内存增长 982 MB → -3 MB。
    - 5000 层、20000 层嵌套不崩溃（宽度 0）。
    - HTTP/2（本机自签证书，`SSL_CERT_FILE`）的 fetch 和 XHR `statusText` 均为 ""。
  - 深度边界探针：混合 block/flex、带 padding 的 254 层在 8 MiB 栈下正常布局（宽 41.4），260 层被截断（宽 0）。
  - 回归：`s376-accept` 17/17、`s373-accept` 13/13、`huaibao-input-regression` 10/10、`huaibao-clock-regression` 17/17、`worker-clock-barrier` 2 轮通过、缓存命中探针一致、`location.hash` 探针与修复前一致。
- 未验证：
  - Windows/x64 只构建未运行。
  - Codex 浏览器 oracle 不可用。WorkerNavigator 与 statusText 以规范和上游说明为准。
  - 上游附带的 Rust 测试未运行。

## 2026-12-17 / S376 修复 Codex 上游移植审查发现的 6 项问题（arm64 SDK 已验收）

来源是 S375 审查报告（`doc/reports/UPSTREAM_PORT_REVIEW_20261217.md`，仅本地）的第 1–6 项，用户 2026-12-17 选定“先修 1-6”。验收脚本 `scripts/gc-bench/s376-accept.cjs`（17 项）；修复前的 S373 SDK 只通过 6/17，失败项与下列问题一一对应。

1. Blob/File 构造（上游 `785d6da551` 及前置 `38d1425b89`）
   - 旧行为（实测）：
     - `new Blob([ab, {toString(){改 ab; return 'S'}}])` 得到 `AS`，应为 `BS`。
     - 后续参数转移了 buffer，仍带着旧字节（`CDS`，应为 `S`）。
     - 可变长 ArrayBuffer 被接受。
     - `File` 的 `lastModified: NaN/Infinity` 得到当前时间（应为 0），`2**64+8192` 不回绕（应为 8192）。
   - 新行为：
     - 新增 `moli_webidl::NonSharedBufferSource`：转换时只保存引用；拒绝 SharedArrayBuffer、共享内存视图和可变长 buffer；在 `into_bytes` 时才复制。
     - `lastModified` 改按 WebIDL `long long` 转换（用 `unsigned_long_long` 再按补码解释）。
   - 已知捷径：已转移的可变长 buffer 会被当作空 buffer 接受，详见代码中的 `shortcut` 注释。
2. 流错误值不受 `Array.prototype` 下标访问器影响（上游 `650a15fa7e`；S194 曾记为已接，实际没接）
   - 旧行为（实测）：页面在 `Array.prototype[0]` 上定义访问器后，`ReadableStream` 的错误原因变成 `'hijacked'`，`tee()` 返回的数组没有自有元素。
   - 新行为：`error_stream`、`tee()` 返回值、tee 组合取消原因、PipeOwner 的关闭原因与中止登记，都改为 `Array::new_with_elements` 直接建立自有元素。
   - PipeOwner 原来在 `set_index` 后接 `.expect`，页面定义一个会抛错的 setter 就可能让进程 panic【推测，未实测】，这次一并消除。
3. 表单 pattern 隔离匹配（上游 `3946a7aa59` + V8 绑定 `a0617d37b5`）
   - 旧行为（实测）：
     - 页面改写 `RegExp.prototype.exec = () => null` 后，`checkValidity()` 的结果被左右。
     - `pattern='(a+)+$'` 配合 30 个 `a` 加 `!`，读取 `validity` 卡住页面 **12 秒**。
   - 新行为：
     - 新增 `moli_v8_util::NativeRegExp`，在不含页面对象的独立 Context 中编译和执行，回溯上限 1,000,000（与 Blink 相同），达到上限按不匹配处理。
     - vendor V8 新增 `RegExp::new_with_backtrack_limit` 与 `src/regexp_ext.cc`，构建会自动编译 `*_ext.cc`。
     - 去掉 S220 在页面全局对象上的 Realm 正则缓存（缓存里存的是页面 Realm 的对象，与隔离匹配冲突；上游最终方案同样去掉了缓存）。
     - `pattern` 属性改按空命名空间读取。
4. `redirect:'error'` 遇到无 Location 的 3xx（上游 `c053c08137` 的 error 部分）
   - 旧行为（实测）：交付 `opaqueredirect:0`。
   - 新行为：error 模式只看 301/302/303/307/308 状态码，直接按网络错误处理（`TypeError`）。
   - 未修（单独记 DEBT）：follow 模式下无 Location 的 302 也被过滤成 `opaqueredirect:0`（实测），规范应为 `basic:302`。
5. `XMLSerializer.serializeToString` 参数校验（上游 `0a5568eb3e`）
   - 旧行为（实测）：不传参数或传 `{}` 时返回空串。
   - 新行为：参数必填且必须是 Node，否则抛 WebIDL `TypeError`。
6. 媒体反射 getter（上游 `3b8ab487fa` 的读取部分）
   - 旧行为（实测）：`setAttributeNS('urn:x','controls','')` 后 `v.controls` 为 true，`crossOrigin` 为 `"use-credentials"`。
   - 新行为：`crossOrigin`、`loading`、`preload`、`playsInline` 和布尔属性（autoplay、controls、muted、loop）只读空命名空间属性；setter 比较旧值时也改为空命名空间读取。
- 使用手册无需改动：不改公开配置和 huaibao 方法，只把标准 API 行为对齐规范和 Chromium。
- 验收：Actions 50002449093（提交 414b12315e，S374 与 S376 合并编译，三平台通过），在 arm64 SDK 上：
  - `s376-accept` 17/17：
    - 改写 buffer 后读到 `BS`，转移后得到 `S`。
    - 可变长 buffer 抛 TypeError。
    - `lastModified` 为 0/0/8192。
    - 流错误原因保持 `'orig'`。
    - `(a+)+$` 校验耗时 8ms（修前 12 秒）。
    - `redirect:'error'` 抛 TypeError。
    - XMLSerializer 非 Node 参数抛 TypeError。
    - 外来命名空间属性不参与媒体反射。
  - 回归：`s373-accept` 13/13、`huaibao-input-regression` 10/10、`huaibao-clock-regression` 17/17、`worker-clock-barrier` 2 轮通过。
  - 第 6 项初版测试误在同一元素上先 `setAttributeNS` 再 `setAttribute`。按 DOM 规范，后者改写的是已有的同限定名外来属性，所以读不到空命名空间属性，已改为新元素断言。
- 未验证：
  - Windows/x64 只构建未运行。
  - 本机页面没有 SharedArrayBuffer，共享内存分支只能靠代码审查。
  - Codex 浏览器 oracle 不可用。
  - 上游附带的 `moli-v8-test-util/tests/regexp_bindings.rs` 与 `moli-webapi-declare/tests/brand.rs` 未运行。

## 2026-12-17 / S374 上游小优化：receiver 检查免哈希、缓存命中减拷贝与大块读取（arm64 SDK 已验收）

来源是 S372 报告的 B2、B3、C1、C6，用户 2026-12-17 选定“先做 B2 B3 C1 C6”。

- B2 receiver 检查不再哈希（上游 `a6e0fb0c8e`，直接套用并附带上游单测 `moli-webapi-declare/tests/brand.rs`）
  - 旧行为：每次原生方法或属性调用，在 `implements_interface` 里先按接口名查一次 FNV 哈希表，再沿继承链比较编号。
  - 新行为：沿接收者自身的继承链直接比较接口名（链通常只有几层）。哈希表只在注册和初始化时使用。
  - 判定结果与错误文本不变。
- B3 集合 length 复用生成器校验（上游 `3cb1ffea5c`）：不做。
  - 上游省掉的是“生成器校验一次、callback 再校验一次”里的重复。
  - 本地生成器只在声明了 `receiver` 时才校验，集合 length 的 callback 本来就是唯一一次品牌查询。
  - 本地已有静态 NodeList 长度复用（`static_collection_length_from_internal_field`）。
  - 照搬会去掉 receiver 校验，导致 NodeList 的 getter 对 HTMLCollection 返回长度，而不是抛 `Illegal invocation`。
- C1 内存缓存命中的子资源正文直接移入响应流（上游 `51bc69048d`）
  - `streaming_raw_response_from_cached_subresource` 改为按值拆出头部和已物化的正文，少一次整块正文复制。
  - 正文意外不是物化状态时返回错误，不 panic。
- C6 缓存命中的原始响应体每次读 64KiB（上游 `0bb1411f6d`，本地适配）
  - 本地缓存读取在独立线程同步读、写入无界 channel，与上游有界队列的结构不同，所以只把读块由 16KiB 提到 64KiB，`send` 次数和分块分配降到 1/4。
  - HTML 流仍按 16KiB 分块。
  - 逐个起线程、无背压的问题记入 `PLAN/DEBT.md`。
- 使用手册无需改动：不改公开 API、配置和页面行为。
- 验收：与 S376 合并编译（Actions 50002449093）。
  - B2：receiver 回归在 `s376-accept` 中，非法 receiver 仍抛 `Illegal invocation`，继承链上的合法调用正常。
  - C1/C6：缓存命中探针显示，200KB 可缓存资源连续两次 fetch 加一次 XHR 均完整（204,800 字节），服务器只收到 1 次请求，与修改前一致。
- 未验证：性能收益未单独测量；上游单测 `moli-webapi-declare/tests/brand.rs` 未运行。

## 2026-12-17 / S373 上游第一批：user activation、定时器嵌套与节拍、上下文构造器、fetch 队列公平（arm64 SDK 已验收）

来源是 S372 上游盘点报告（`doc/reports/UPSTREAM_SYNC_20261216.md`，仅本地，未入库）的 A1、A2、A3、B1，用户 2026-12-16 选定“做第一批，A1 用最小版”。

- A1 `navigator.userActivation`（最小版，参考上游 `66f05cde89`/`19bafcc899`）
  - 旧行为：`isActive`/`hasBeenActive` 只在 CDP `userGesture` 求值期间为 true，原生点击后仍恒为 false，页面可检测。
  - 新行为：原生输入派发入口在派发事件前记录激活，包括 `huaibao.input` 与 CDP `Input.*`，二者都走 `dispatch_mouse_event_*`/`dispatch_key_event`/`dispatch_touch_event_at_point`。
    - 触发的事件为 mousedown、touchend、非修饰键且非 Escape 的 keydown。
    - `hasBeenActive` 置位后不再清除；`isActive` 维持 5 秒，按真实单调时钟计算，与上游一致，不随虚拟时钟冻结或推进。
    - 脚本 `dispatchEvent()`/`click()` 不会激活。
  - 未做（最小版范围）：
    - 消费，即 `window.open`、全屏、剪贴板等门控 API 在激活后消费它；这些 API 仍只认 CDP `userGesture`。
    - 父子 frame 之间的激活传播。
    - 按 Window 分别记录：目前同一 `JsContextHost` 共用一份状态。
- A2 HTML 定时器嵌套与 setInterval 节拍（上游 `f9cef34b27`/`a681343163`/`36102da772`）
  - 旧行为：`setTimeout(fn,0)` 嵌套 100 层只需约 9ms，Chromium 约 380ms；setInterval 每次以“回调结束时刻 + 周期”排下一次，回调耗时 3ms 的 `setInterval(10)` 20 次漂移到约 265ms。
  - 新行为：新增 `moli-renderer-v8/src/html_timer.rs`。
    - 嵌套层级大于 5 时，延迟至少 4ms，setInterval 的每次重复同样计入层级；微任务中调度的定时器从第 0 层开始。
    - 页面 setInterval 的下一次期限按原节拍对齐，并保留 Blink 的 5% 提前量。
    - Window 侧（`host/timers.rs`）与 Worker 侧（`worker/global_scope/timers.rs`、`worker/thread/timers.rs`）都已接入；内部重复任务保持原调度方式。
    - 期限用页面逻辑时钟 `self.now()`，`huaibao.clock` 冻结与推进照常生效。
    - `moli-time` 新增 `ReadyTimer::deadline` 与 `TimerScheduler::reschedule_running_at`。
  - 影响：密集使用 `setTimeout(0)` 递归的页面，在真实时间和虚拟时间下都会变慢到与 Chromium 相同的节奏，`huaibao.clock` 推进同样多的回调需要更长的虚拟时间。
- A3 Canvas/WebGL 上下文接口不可构造（上游 `1e3a5f0e86`）
  - 旧行为：
    - `new CanvasRenderingContext2D()`、`OffscreenCanvasRenderingContext2D`、`WebGLRenderingContext`、`WEBGL_debug_renderer_info`、`WEBGL_lose_context` 都能构造成功。
    - 不带 `new` 调用时报出泄露内部信息的 `cannot change Window identity`。
    - `WEBGL_debug_renderer_info()` 不带 `new` 调用会触发 panic，导致整个进程崩溃。
  - 新行为：五个接口一律抛 `TypeError: Illegal constructor`。`getContext()`/`getExtension()` 返回的实例改为由原生代码按原型和品牌直接创建，原型、方法、常量（`UNMASKED_VENDOR_WEBGL` 等）不变。
- B1 fetch 运行时队列公平（思路来自上游 `eddaf627ad`/`e9178fef09`，适配 wreq）：`moli-fetch/src/runtime.rs` 每轮最多处理 64 个命令和 64 个完成事件，然后回到 `select!`，避免一侧积压饿死另一侧。页面行为不变。
- 使用手册无需改动：不改公开配置、huaibao 方法和返回值，只把标准 API 行为对齐 Chromium。
- 验收：
  - 验收脚本为 `scripts/gc-bench/s373-accept.cjs`，共 13 项断言。
  - 旧 SDK（S371 方案 A 构建）上，直接运行会在 `WEBGL_debug_renderer_info()` 处使进程崩溃；跳过该调用后通过 5/13，失败的 8 项正是本批要改的行为。
  - 新版：Actions 49941831279（提交 e8f5a9ce25，三平台构建通过）arm64 SDK 实测 13/13。
    - 嵌套 100 层 setTimeout(0) 400ms、setInterval(0) 100 次 388ms。
    - setInterval(10) 回调 3ms 时 20 次 203ms。
    - Worker 嵌套 484ms。
    - 点击后 isActive/hasBeenActive 为 true，5.3 秒后瞬时激活过期、sticky 保留。
    - 五个接口 new 与直接调用都抛 `TypeError: Illegal constructor`，工厂实例正常。
  - 回归（同一 SDK）：
    - `scripts/huaibao-input-regression.cjs`：10/10。
    - `scripts/huaibao-clock-regression.mjs`（改为加载该 SDK）：17/17。
    - `scripts/worker-clock-barrier-regression.cjs`：2 轮通过。
    - 鼠标校准 pipeline-test 67/67、ghost-cursor 9/9（纯 JS）。
- 未验证：
  - Windows/x64 SDK 只构建未运行。
  - 完整 renderer/WPT 未跑。
  - Codex 浏览器 oracle 不可用（阻塞），“应为”值取自 HTML 规范、上游测试与 Chromium 已知行为。
  - 真实站点未测。

## 2026-12-10 / S371 空闲 Page 内存压力维护周期 1 秒改 3 秒（3 秒版 arm64 已实测）

- 问题：并发打开多个 Page 后即使完全空闲，进程 CPU 也随每页 JS 堆大小成倍上涨。arm64 SDK（Actions 48474432295）实测：10 个各持约 65MB 堆的空闲 Page 持续约 225% 单核，20 个约 338%；耗时集中在 isolate 线程（`render_runtime`）和 V8 GC 辅助线程。用户最初怀疑是事件循环短超时轮询，复核后排除：Page owner、Worker、curl 网络循环、拦截队列、Core↔Node 回调均为事件驱动，S320 已去掉结果轮询，只剩 CDP 等待类命令的 100ms 挂起检查（Node SDK 不用）。
- 根因：上游代码中每个 Page 的 owner 维护任务每 1 秒调用一次 `notify_renderer_document_isolate_memory_pressure`，未达阈值时无条件发 `MemoryPressureLevel::Moderate`。V8（`src/heap/heap.cc` 的 `MemoryPressureNotification`/`CheckMemoryPressure`）每次从无切到 moderate 都会启动一轮 `kReduceMemoryFootprint` 整堆增量标记，处理后又把级别重置为无，所以等于每秒整堆回收一次。
- 当前改动：保留上游 moderate/critical 逻辑不变，只把 `moli-renderer-v8/src/runtime/owner_maintenance.rs` 的 `ACTIVE_PAGE_MODERATE_MEMORY_PRESSURE_PERIOD` 从 1 秒改为 3 秒。【推测】空闲大堆 CPU 约降到原来的 1/3，释放后内存回落最慢约 3 秒；待编译实测。
- 已撤回的方案 A（提交 2d7de8c5，已由后续提交撤回）：去掉 moderate 分支，只在堆达上限 1/3 时发 critical。用户 2026-12-10 试用后认为“不太行”，决定退回原逻辑并放宽周期。方案 A 的实测保留如下供参考（arm64，同机同脚本 `scripts/gc-bench/`，改前 Actions 48474432295 / 提交 51cea5d3，方案 A Actions 48522305971 / 提交 2d7de8c5）：

  | 场景 | 改前（1 秒） | 方案 A（已撤回） |
  | --- | --- | --- |
  | 20 页小堆空闲 CPU | 8.0% | 0.2% |
  | 10 页各持约 65MB 堆空闲 CPU（3 窗口） | 225% | 0.1% |
  | 上一场景释放成垃圾后 RSS | 2s 内回落到约 233MB | 10–20s 间回落，60s 时 211MB |
  | 10 页持续制造垃圾 10s | CPU 13.4%，RSS 峰值 266MB | CPU 9.2%，RSS 峰值 238MB |
  | 20 页小堆打开后 RSS（3s / 45s） | 197 / 197MB | 246 / 198MB（每页已提交堆 4.5→1.5MB） |
  | 单页活对象超阈值（578MB，阈值 471MB） | 空闲 CPU 149%，页面可响应 | 空闲 CPU 145%，页面可响应（critical 保护仍在） |

- 方案 A 的代价：新开页面和刚释放的垃圾要等 V8 内存缩减器（实测约 10–30 秒）才归还，期间每页多占几 MB 已提交堆。
- 3 秒版实测：随 S373 构建一起编译（Actions 49941831279，提交 e8f5a9ce25），arm64 用 `scripts/gc-bench/gc-compare.cjs` 测得：
  - 20 页小堆空闲 CPU 3.0%（改前 8.0%）。
  - 10 页各约 65MB 堆空闲 CPU 三个窗口 102/59/76%（改前 225%）。
  - 释放后 10 秒内 RSS 回落到 225MB（改前 2 秒内）。
  - 10 页持续制造垃圾 10s 时 CPU 10.1%、RSS 峰值 266MB（改前 13.4%、266MB）。
- 使用手册无需改动：不改公开 API、配置和返回值。未验证：超阈值保护（`gc-critical.cjs`）未在 3 秒版复测；真实站点长时间运行的内存曲线未测；Codex 浏览器 oracle 不适用（纯内部 GC 节奏）。上游同步时必须保留本补丁，见 [UPSTREAM_SYNC 本地合同](UPSTREAM_SYNC.md#必须守住的本地合同)。

## 2026-12-10 / S366 `scrollIntoView` 的 `nearest` 对完全不可见元素误居中（开发版已验收）

- 问题（arm64 SDK，Actions 运行 48469815425 的产物实测）：`huaibao.input.click('#far')` 点击视口下方 1460px 外的按钮，`scrollY` 变为 1980，正好把按钮中心滚到视口中央，而不是 S357 设计的“只滚到刚好露出”（期望 1460）。
- 根因：`scroll_into_view.rs` 的 `aligned_scroll_position` 把 `ScrollIntoViewAlignment::Nearest` 交给 `scroll_axis_to_expose`；该函数实现的是 `scrollIntoViewIfNeeded` 的语义（完全不可见时居中，单测名即 `center_if_needed_...`）。CSSOM 的 `nearest`（Chromium ToEdgeIfNeeded）应对齐最近的一条边，不居中。
- 改动：新增 `scroll_axis_to_nearest_edge` 按规范实现 `nearest`（完整可见或覆盖视口时不动；起边在外且元素不大于视口、或终边在外且元素大于视口 → 起边对齐；否则终边对齐）；`Nearest` 改用它；`scrollIntoViewIfNeeded`（`center_if_fully_hidden`）继续用原居中逻辑，二者不再共用。补单测 `nearest_aligns_to_the_closest_edge_without_centering`。
- 影响范围：标准 `element.scrollIntoView({block:'nearest'})`、默认 `inline:'nearest'` 的横向滚动、huaibao 原生指针输入（click/pointerDown/pointerUp）的最小滚动。原先对完全不可见元素会居中，现在与规范和 Chrome 一致滚到最近边；部分可见且大于视口的元素按规范对齐另一条边。`scrollIntoViewIfNeeded()` 行为不变。使用手册无需改动（S357 手册已按“最小距离”描述）。
- 验证：无相关既有测试或 WPT fixture 依赖“nearest 居中”（已 grep）；Actions 运行 48474432295 产物上 `scripts/huaibao-input-regression.cjs` 的“视口外元素只滚最小距离”通过（`scrollY = 2540 - innerHeight`），回归 10/10。新单测 `nearest_aligns_to_the_closest_edge_without_centering` 未实际运行（CI 不跑 `cargo test`，本机无 cargo）；标准 `scrollIntoView({block:'nearest'})` 未单独做页面测试。未验证：Codex 浏览器 oracle 阻塞，未与 Chrome 实测对照。关联 [HUAIBAO_UPDATES S366](HUAIBAO_UPDATES.md)。

## 2026-12-10 / S356 导航来源一致性：document.referrer、发起文档来源策略、宿主导航（进行中，未编译）

- 实测（arm64 SDK `sdk-arm64-leakfix`，本地HTTP回显请求头；官方对照为 v1.1.31 `moli serve` CDP）：
  - 主框架跟随导航（`location.assign`/`location.href`、点击链接、旧默认 `goto`）发出 `Referer` 后，新文档 `document.referrer` 始终为空；官方 v1.1.31 的 `location.assign` 同样为空，属官方既有问题。
  - 跟随导航请求不带发起文档的来源策略，`<meta name="referrer">` 与响应头 `Referrer-Policy` 对脚本导航不生效，一律按默认 `strict-origin-when-cross-origin`。
  - 宿主 goto 的问题与新行为见 [HUAIBAO_UPDATES S356](HUAIBAO_UPDATES.md)。
- 根因：`followed_location_navigation_env()` 用 `DocumentPolicyContainer::default()` 建新文档策略容器，`document_referrer` 天然为空，CDP 侧 `main_document_commit.document_referrer` 只在弹窗等带 initiator 的辅助导航时填写；`build_followed_location_navigation_request` 只设 initiator URL/origin，未传策略。
- 改动：
  - `moli-fetch` `Request` 新增 `navigation_referrer_policy`（`with_navigation_referrer_policy`），仅在没有子资源元数据时作为计算 `Referer` 的策略，避免为导航挂子资源元数据改变加载优先级；重定向每跳按同一策略重算。
  - 渲染层跟随导航：脚本发起时在导航开始冻结主文档来源策略（`ScriptVm::main_document_referrer_policy`，先 meta 后响应头）并传入请求；加载完成后用 `moli_fetch::referrer_value(发起URL, 最终URL, 策略)` 计算新文档 `document.referrer` 写入策略容器，与最后一跳 `Referer` 同一规则。宿主发起时请求不带 initiator、origin 为不透明值（与 `moli-core` 导航引擎的浏览器发起请求一致），`document.referrer` 为空。
  - 待处理导航字段 `no_referrer` 更名为 `browser_initiated`，只由 `record_host_navigation` 置位。
- 新增单测：`moli-fetch`（导航策略 no-referrer/origin/默认与浏览器发起请求头）、`followed_navigation/tests.rs`（宿主请求头、document.referrer 计算规则）。
- 已知未覆盖：点击链接等有用户激活的导航仍不发 `Sec-Fetch-User: ?1`（fetch 层只对无 initiator 的导航发送）；`page.huaibao.input.click` 点击会跳转的链接时 Promise 以 `evaluation ... is no longer pending` 拒绝。两项待另行处理。iframe/弹窗导航的 referrer 走各自路径，本次未改。
- 使用手册：`HUAIBAO_NETWORK.md` 的 `goto` 段已改为当前行为。未验证：未编译、单测未运行、Codex 浏览器 oracle 阻塞。

## 2026-12-09 / S355 同一Page连续导航内存泄漏：WebIDL调试模板改为弱引用（进行中，未编译）

- 问题：同一Page反复`goto`时内存线性增长。arm64 SDK实测每次导航残留约47KB RSS、约11KB JS堆，10500次后RSS 620MB、JS堆122MB且不收敛；PR #1前的旧SDK同样泄漏；本地资源/真实HTTP、`location.assign`/`HostNavigate`两条路径都漏。官方v1.1.31 `moli serve`同场景3000次内持平（约83–102MB）。现有“每次新建Page”的用法不受影响，但Page复用/轻量回收会直接撞上。
- 原因（推测，待编译后实测确认）：二开独有的`moli-webapi-declare/src/debug.rs`为`configure_webidl`反查目标，把每个新建FunctionTemplate用强引用`v8::Global`追加进isolate级`Templates`表，从不去重或删除；派生宏对所有非静态成员都登记且release同样生效；每次导航的新文档都会重建一批模板，旧文档的模板因此永久滞留，`find_target`也随之越来越慢。
- 改动：`Templates`改存`v8::Weak<FunctionTemplate>`；`remember_template`登记前清掉同名下已回收条目；`find_target`跳过已回收条目。存活函数经SharedFunctionInfo强引用模板，反查与接管语义不变。为创建弱句柄，`__private`的`build_function_template_member`与三个模板安装器的scope由`&v8::PinScope`改为`&mut v8::PinScope`；调用方仅派生宏生成代码，其所在函数本就持有`&mut`，派生宏与业务代码无需改动。新增两个单元测试：64轮上下文回收后条目有上限；存活函数在完整GC后仍可反查。
- 使用手册无需改动：无公开API、配置或ABI变化。
- 实测（2026-12-09，Actions 48419649667 linux-arm64，Core SHA256 `3eae0e0d…`，本机4核arm64）：
  - WebIDL接管：第1次与第300次导航后，主文档与iframe注册、调用原实现、撤销、非法目标报错共12项全部通过（与修复前一致）。行为回归43项全部通过。
  - 同一Page连续导航（本地资源页面）：JS堆12000次内在1.6–11MB间波动，不再增长（修复前10500次涨到122MB）；RSS 10500次316MB（修复前620MB），12000次338MB；速度约快一倍（修复前越跑越慢）。本机HTTP页面3000次：RSS 220MB（修复前343MB），JS堆8.4MB（修复前41MB）。
  - 残留：6000次后RSS仍按约13KB/次增长；`MALLOC_ARENA_MAX=1`下走势相同（7500次均为276MB），基本排除多arena碎片。
  - 残留定位（bpftrace仅挂测试进程，预热1000次后追踪500次）：未释放分配16347个、2.23MB，主要是会话历史——新文档经`commit_navigation_history_for_document`持有完整`JointSessionHistory`克隆（1501个节点＝历史条数），以及Window侧`moli_history`条目与Navigation API条目（每条历史各约2个）。会话历史无上限（同一URL导航200次后`history.length=201`），每个新文档又持有全量副本，内存与每次导航工作量随历史长度线性增长。官方v1.1.31同样无上限，但单次开销更小；`moli-session-history`二开未改过。轻量回收会清空历史、关闭再新建会随Page销毁，两种用法均不受影响。
- 残留修复（用户2026-12-09确认，未编译）：
  - 会话历史上限`moli_session_history::MAX_SESSION_HISTORY_ENTRIES=50`（与Chrome `kMaxSessionHistoryEntries`一致），四处同一上限：`JointSessionHistory::push`超限丢最老步骤（新revision使旧遍历计划失效），`new(position)`把CDP给出的超长位置裁成包含当前步骤的最新窗口；`WindowHistory::push`同步丢最老条目，剩余条目存储的Navigation初始index前移，丢弃条目并入返回值沿用现有dispose派发；`cross_document_navigation_seed`的Push分支裁剪种子并重排`history_index`/`index`；`moli-protocol` CDP历史`push_entry`同样只留50条，使`Page.getNavigationHistory`与`history.length`一致。
  - 同URL替换：`location_navigation.rs`中assign的目标URL等于当前文档URL、且发起方与目标文档同源时按HTML navigate规则改为replace（Chrome同样如此）。同Realm发起视为同源（宿主默认`goto`即此路径）；跨宿主发起比较发起方origin，目标为不透明origin时不替换；同宿主跨frame发起暂保持push（代码内已注shortcut）。`HostNavigate`路径原本就按同URL替换。
  - 页面可见变化：同URL反复`goto`时`history.length`保持不变；不同URL连续导航时`history.length`与`navigation.entries().length`最大50，最早的条目不能再后退。使用手册[HUAIBAO_NETWORK.md](../../Huaibao/HUAIBAO_NETWORK.md)的`goto`段已补当前行为。
  - 新增单测：`moli-session-history`（超限丢最老、满员后退再导航截断前进分支、裁剪使旧计划失效、超长位置裁剪四种情形）、`moli-history`（Window视图裁剪与index前移）、`moli-page-types`（种子满员Push/后退后Push/Replace）、`moli-protocol`（CDP列表上限）。
- 同时发现（未改动，待用户决定）：默认`goto`（无`referrerPolicy`）实为在当前文档执行`location.assign`，会按来源策略发送`Referer`（同源发上一页完整URL、跨源发origin），与Chrome地址栏输入不发`Referer`不同；且新文档`document.referrer`为空，与已发出的`Referer`头不一致。实测：arm64 SDK `sdk-arm64-leakfix`、本地HTTP回显，`no-referrer`参数有效。
- 未验证：本机无Rust工具链，上述单测与`cargo test -p moli-webapi-declare`均未运行；未编译，未做同一Page 12000次导航的RSS收敛复测、`history.back()`黑盒、iframe历史与WPT history/navigation回归。

## 2026-12-09 / S354 原生调用热路径与TextEncoder优化（待用户Windows验证，未编译）

- 依据：arm64 SDK与官方v1.1.31同页同脚本对照及perf采样。原生调用每次0.5–19µs的固定开销主要来自官方架构；`nodeType`内26%花在二开新增的Attr检查，`performance.now`内37%花在按字符串读私有值（其中约15%为键名内部化与`Private::for_api`），`page_context_is_disconnected`占4–15%，WebIDL接管检查占1–5%。
- 改动：`moli_v8_util::private_key`按isolate缓存`Global<Private>`（上限4096，FNV哈希），1965处字符串私有值读写同时受益；`attr_property_value`对带internal field的Node包装直接返回None；`context_host_ptr_from_global_bridge`由5次Context slot查找合并为1次，并删除从未设置的`DisconnectedPageContext`；品牌注册表名字表改用FNV；`debug::dispatch`在进程内无任何接管时首行返回；`TextEncoder.encode`对缺省/字符串输入直接按`kReplaceInvalidUtf8`写入V8分配的ArrayBuffer，其他输入仍走原WebIDL转换。
- 合同：返回值、异常文本、receiver检查、ToString副作用、孤立代理项U+FFFD替换及接管语义保持不变；`textencoder-basic`新增缺省输入、孤立代理项、非字符串/Symbol/toString异常与receiver断言。
- 未做：跨源子窗口外形与脱离节点方法改为首次访问再安装（涉及WindowProxy跨源访问链，需配套回归另行实施）；按模板缓存访问器函数会改变各窗口函数身份，不采用；`remember_template`无法事后从Function取回模板，保留建表。
- 使用手册无需改动：无公开配置、API或ABI变化。未验证：未编译、未运行任何测试与性能对照，由用户在Windows执行quick构建、定向单测/WPT与30并发对照。

## 2026-12-09 / S353 WebSocket curl运行时按需启动（待用户Windows验证，未编译）

- 问题：每个Page的FetchClient创建时都立即启动`lm-net-multi`线程与curl Multi，该线程只服务WebSocket且空闲时每50ms唤醒；多数Page从不打开WebSocket，30页即30条常驻线程。
- 改动：`moli-curl/src/runtime.rs`新增`LazyOwner`，`CurlMultiRuntime::new`只校验配置；首个通过关闭检查、地址策略与会话名额的`connect()`才启动线程和Multi，并发首连只建一个；`shutdown`幂等，未启动时只标记关闭，之后connect仍报`curl WebSocket runtime is closed`。HTTP（wreq）链路、WebSocket协议行为、错误文本与校验顺序不变；首个WebSocket多一次建线程的短暂等待。
- 使用手册无需改动：无公开配置、API或ABI变化。未验证：本机无Rust工具链，尚未`cargo check`/`cargo test -p moli-curl`，未构建quick/release，未做30并发线程数与内存对照，也未跑WebSocket WPT。

## 2026-12-09 / S352 公开手册与SDK同源文档（已验收）

- 现有Huaibao主手册/分册、必要示例和AI入口按PUBLIC_FILES.json精确公开，保留旧二进制/业务数据/临时采集忽略。SDK文档复用同一份源，不另维护API简版；发布包带独立本地HTML上手例、类型声明和C ABI头文件。
- 修正本机profile路径、私有CDP辅助依赖、过时计数/并发描述及撤回接口锚点；内部历史报告不公开，手册保留说明，原本机段落移入本地历史资料。正常SDK构建同步装配文档；手册-only补包读取已成功的三平台库，原生源码和库摘要保持不变，不重编Core。
- 源码/SDK链接锚点、32原生方法/74标记例/23字段、包装器与文档模块自检、包内独立Node例通过；远端最终验收结果见后项。使用章节见Huaibao/AI_QUICKSTART.md和GITHUB_BUILD.md；未修改运行API。
- 最终手册提交7431d96a3已公开；仅补文档的Actions 48161768656实际success，三个SDK各带103个文档/示例文件及元信息，Core/addon装配前后SHA256完全一致，compiled=false。沿用原生构建48150361083/7045d484f，不重新编译。源码138输入跟踪、49 JS/全部JSON、源与SDK链接/锚点以及真实Win包本地HTML例均通过；复杂站点/全量WPT未外推。

## 2026-12-09 / S351 GitHub产物保留及Linux运行定位（已验收）

- 后续工作流改为Core/addon编译成功即上传SDK（7天），然后运行最小烟测；运行失败不再丢失已编译包，也不隐藏失败。Linux故障GDB/ELF日志另留1天；没有修改页面API或ABI。构建指南同步说明：包存在不等于运行已验收，当前运行中的旧流程不会因提交自动换步骤。
- 48137058017的Linux x64包已保留，newPage时ClockPlatform::GetForegroundTaskRunner崩溃，deepbind对照仍139；根因和修复待后续检查，ARM64仍在执行。本地YAML顺序/三平台/六文件、20输入及烟测成功/失败关闭自检通过，新上传顺序尚未远端执行。页面使用手册无需改动，构建用法见Huaibao/GITHUB_BUILD.md。
- 后续定位：x64现成包入口寄存器证明G++桥接把V8/libc++ ABI2的智能指针寄存器返回误作隐藏返回地址；ARM64也在智能指针任务接口崩溃。统一12个Moli桥接的固定头文件/配置及Clang编译，增加ABI守卫并取消宿主stdc++自动链接；未更改C ABI2或Node加载器。超长build.rs无损分成moli_build下4分册及小入口，原GN路径保留；下载源码提交及SHA256固定，解包成功后才记完成标记，失败可重试。新增编译输入已加入27项检查，构建指南同步。
- 12桥接正例/g++拒绝、Windows v8局部check、拆分前后完整对比及CI静态检查通过；Linux完整Core/SDK修复后的运行尚待远端。移除被否定的临时deepbind试验，仅保留CI失败GDB/ELF，产品不增加常驻诊断。页面使用手册无需改动，编译用法已更新构建指南；普通release证据不外推ASAN/自定义归档/其他平台。
- 构建退步已明确：8e85候选ARM64因新Google头文件下载失败，在V8 build-script终止，尚未进入烟测；已改为固定源码包（约1.8MB）及官方许可证随仓库交付，取消该在线依赖，维持提取前规范路径/正文摘要及危险条目拒绝。源码检查增至32输入；本机内容校验和局部check通过，真实三平台最终结果仍待CI，不标记已修复。
- 最终7045d484f/Actions 48150361083三平台完整编译、SDK加载/Browser/Page/evaluate42/关闭/进程退出及上传全部success；Linux C++ ABI与构建源站退步均已复验。Windows包另以本地HTML独立脚本成功运行。未外推全部WPT、真实站点、ASAN、自定义归档和非矩阵平台。

## 2026-12-09 / S349 Node成员注释及GitHub源码输入（本地已验收）

- index.d.ts全部299声明/成员位置补齐中文JSDoc，53方法参数/返回/错误及嵌套字段默认/范围/作用域齐全；修正默认套件154、Canvas profile、reset脚本/旧会话等说明。纯注释前后及quick/release声明AST相同，未改公开签名或运行逻辑；正式类型副本已生成，未重编Core/addon。当前类型用法见Node声明和Huaibao固定手册，未新增方法。
- AGENTS新增后续注释维护和源码提交规则；gitignore移除末尾/bindings覆盖与旧文件白名单，放行Node源码/新模块，仍忽略build/release、二进制和站点数据。新GitHub输入检查在编译前执行，18关键输入缺失/忽略/未索引提前报错，保留三平台DLL/so+node矩阵、不恢复官方EXE。
- AST/成员文档覆盖、quick/release包装自检、25条ignore正反例、缺模块/缺目录故障及YAML结构通过。本地15关键输入尚未进索引；没有代git add/commit/push，未触发远端Actions。步骤见[GitHub指南](../../Huaibao/GITHUB_BUILD.md)，证据见S349 JSON（内部历史记录：`doc/evidence/S349_NODE_DOCS_GITHUB_20261209.json`）。


## 2026-12-09 / S348 独立布局、样式、字体开关（开发版已验收）

- 新增rendering.layout/styles/fonts独立Page开关，默认true保留宿主策略；原生零几何、无级联样式、无字体整形/请求及SVG字体扫描关闭已接通。简化样式盒值加有界缓存，避免关闭后重复解析拖慢。
- 最终三轮各100项、旧56项/14项定向WPT、双后端、SVG5断言、EXE与Codex IAB CSS样例通过；layout/fonts关闭但保留styles时order仍0/0/83。小样例120次读写全开约95–109ms，推荐组合约3.8–4.1ms，几何按关闭合同为零；不外推真实站点并发收益。release及全量未验。[使用说明](../../Huaibao/HUAIBAO_RENDERING_OPTIONS.md) · 报告（内部历史记录：`doc/reports/RENDERING_OPTIONS_20261209.md`） · 证据（内部历史记录：`doc/evidence/S348_RENDERING_OPTIONS_20261209.json`）。


## 2026-12-08 / S347 配置输出与默认停计算（开发版已验收）

- 统一DLL/CDP PageOptions默认canvasBackend:profile、audioRendering:false，跳过画布后备/绘制和音频计算，保留配置与typed空值；显式后端/true可恢复现有计算。width上下文重置、iframe/Worker继承及Blob异步保持；不涉及布局/CSS/字体裁剪。
- 三轮各56项、14项定向WPT及双后端回归通过；开发EXE/DLL构建成功，Codex IAB接口形状对照完成；release/真实并发降幅未验证。[当前用法](../../Huaibao/HUAIBAO_PROFILE_RENDERING.md) · 报告（内部历史记录：`doc/reports/PROFILE_RENDERING_20261208.md`） · 证据（内部历史记录：`doc/evidence/S347_PROFILE_RENDERING_20261208.json`）。


## 2026-12-08 / S344 等长600KB脚本、旧VM与独立堆对照（诊断）

- 生成608365字节、6011对象/方法的普通脚本并与当前真实脚本对照。辅助Moli EXE GC后整Page堆约5.1/13.1MiB；同Page普通冷/热约59/5ms、真实约348/276–286ms，缓存不能省掉真实解码/初始化工作。
- 旧VM五Context的GC后总堆约58.3MiB（含公共约31MiB），Moli五独立Page合计65.6MiB；共享元数据/堆空间有复用，不能拿VM增量27.4直接和Moli总量作倍数。直接开发DLL四组补测复现真实脚本Script阶段约35–50MiB private增长，普通约11–13MiB；进程增量不是live JS对象。报告（内部历史记录：`doc/reports/SCRIPT_MEMORY_COMPARE_20261208.md`） · 证据（内部历史记录：`doc/evidence/S344_SCRIPT_MEMORY_COMPARE_20261208.json`）。
- 固定主包为空并按旧VM既有初始化回调核阶段，保留无效先例；API/引擎版本及执行范围差异明确，原生残余未逐项分账。使用手册无需改动：无产品代码、构建或缓存策略变更；自建服务已停，不声明30并发资源优化或正式DLL精确分账。

## 2026-12-08 / S343 跨Page原生调度（Windows开发版已验收）

- DLL原先整engine等待一个Page操作最终完成，其他Page阻塞；现在单owner LocalSet按Page独占有界FIFO，不同Page独立推进，同Page保序。原生control、关闭/reset、一次完成权及60秒engine失效策略保留，无共享isolate/标准API裁剪。
- 三轮各34项、直接ABI/HTTP屏障/过载与关闭/环境退出通过，最终isolate归零；旧809–814ms排队的B现在约1.05–1.66ms，30个100ms等待批约106–109ms。仅证明排队延迟改善，用户早期资源下降反馈受共享Browser提前关闭影响，不认定CPU/内存降幅。报告（内部历史记录：`doc/reports/PAGE_CONCURRENCY_20261208.md`） · 证据（内部历史记录：`doc/evidence/S343_PAGE_CONCURRENCY_20261208.json`）。
- quick EXE/DLL构建通过，新Core同步默认Node包；.node被占用未重链接，NAPI/ABI未改且复用插件组合已测。release未重编，旧正式Core不因SDK更新获得并行。公开跨Page顺序按用户授权改变，旧代码若依赖跨Page先后须显式await；当前[并行手册](../../Huaibao/HUAIBAO_PAGE_CONCURRENCY.md)及示例已更新。

## 2026-12-08 / S341 最新第一个JS的CPU/内存定位（诊断已完成，非性能修复）

- 按用户最新clean入口：release/Walmart、第二个JS清空、ready前提前return，区别旧TI预热。直接开发DLL三轮CPU与同输入辅助EXE三轮分配/两轮堆图一致命中Hs/On/Hv等字符串解码、缓存与GC；单页累计估算分配276.8–281.9MiB，GC后约13.16MiB。分配累计不是驻留，辅助构建不冒充release精确分账。
- 普通release30路两轮原样/仅第一个JS置空的定位对照显示明显增量；同输入5路十轮收尾内存未单调上涨。当前缺主包后ready约15秒失败、并发结果未await等边界明确单列，不称完整业务成功或绝无泄漏。报告（内部历史记录：`doc/reports/CLEAN_CPU_MEMORY_20261208.md`） · 证据（内部历史记录：`doc/evidence/S341_CLEAN_CPU_MEMORY_20261208.json`）。
- 使用手册无需改动：无产品源码/公开API修改，无构建；用户文件和交付产物未改，辅助服务已停止，不留产品插桩。尚未进行Chrome性能横比或完整后续交互，也未完成各原生内存逐字节分账。

## 2026-12-08 / S339 CSS复制削减及S340 EXE/DLL峰值核对（开发版限定）

- CSS原生分项确认font-family约486次/页且值无重复；不加解析缓存。单属性去重快路径整体收益未证已回退，只保留native entries所有权转移替代深复制。5/30并发未证明稳定CPU或内存改善，不称为峰值已修复。CSS报告（内部历史记录：`doc/reports/CSS_WRITE_COST_20261208.md`） · 机器证据（内部历史记录：`doc/evidence/S339_CSS_WRITE_20261208.json`）。
- 同HTML/JS原生本地回放，EXE+Node及DLL30并发正反序各两轮：1秒峰值EXE89.9–90.4%、DLL87.8–92.6%。V8与独立原生栈支持字符串处理/分配/GC主要负载，保留iframe/绑定/CSS原生成本边界；30页冻结未销毁空闲周期率下降约三个数量级，不支持持续空转是主因。不把EXE诊断外推为release全部CPU分账。峰值报告与范围（内部历史记录：`doc/reports/EXE_DLL_CPU_20261208.md`） · 机器证据（内部历史记录：`doc/evidence/S340_EXE_DLL_CPU_20261208.json`）。
- 开发EXE/DLL/Node构建与CSS19项、直接WPT fixture5项、iframe21组通过，Codex IAB Chrome158另列证据；临时插桩恢复，release未替换。使用手册无需改动：无公开用法变化。CSS命名赋值吞转换异常为既有负债，单列PLAN/DEBT.md；未验证release收益、全业务交互、完整renderer/WPT及Linux/ARM64。

## 2026-12-08 / S338 子文档方法重复初始化修复（开发版已验收）

- 旧实现每次读取子Document都会重装open/write/writeln/close，改变函数身份并覆盖页面改写。现在同一Document/owner只成功安装一次；保留页面覆写/删除，换文档仍初始化，安装失败不留成功标记。刷新、同源、连接与ready work沿原路径执行，原型/描述符/构造等既有合同不改。
- 扫描缓存试验未证整体CPU收益，已撤回；最终只保留document.rs的初始化修复与回归。3001次稳定读取中位110.082→103.488ms（-5.99%），不能代替30并发CPU改善；随机native搜索量不同，整体收益仍未证实。
- 开发EXE/DLL/Node已构建；21组回归、iframe就绪序列、诊断15项、默认Node加载及交付DLL30并发60页通过。使用手册无需改动：无新增公开入口或配置；覆写/删除不再因读取恢复为旧原生方法。release、完整renderer/WPT、Linux/ARM64未验证。报告（内部历史记录：`doc/reports/STABLE_CHILD_DOCUMENT_20261208.md`） · 证据（内部历史记录：`doc/evidence/S338_STABLE_CHILD_DOCUMENT_20261208.json`）。


## 2026-12-08 / S336 简化auditor后的具体Web API成本（诊断）

- 在用户30字节auditor输入下重新测量，旧J/X/P/Y热点消失，剩余脚本与GC/编译仍有负载；另用同配置空白页和不加载DLL的宿主刷新对照，避免把所有成本归到单个脚本。明确文件资产代际缓存与原脚本自动刷新覆盖的实验前提。
- 临时Rust原生计量覆盖共享WebIDL入口及CSS命名属性，按调用次数/周期区分嵌套API和显式同步JS回调。30并发关/开/开/关共240页，计量开启120页：contentDocument、CSS动态setter占已覆盖API自身周期约19.61%/16.98%；不是整个进程CPU份额。对异步完成、隐式JS重入、间接GC和未覆盖路径保留限制。详细数据见报告（内部历史记录：`doc/reports/DLL_CPU30_SIMPLE_20261208.md`）。
- 临时源码已按字节恢复并删除计量模块，普通开发EXE/DLL/Node恢复构建与最终回归状态见阶段及主汇总；正式release未替换。使用手册无需改动：没有新增公开诊断API/配置或产品优化，不把本轮热点定位写成CPU问题已修复。

## 2026-12-08 / S335 15并发与3×5等量CPU定位（分析，不含调度优化）

- 直接DLL普通release、开发V8与匹配原生符号多轮采样；等量180页对照确认3×5合计峰值也升高，周期接近1×15，未证明单Node特有指数增长。主峰关联页面脚本、V8字符串/GC/编译，同时保留已确认的Moli iframe/样式/状态同步成本，不能把线程角色占比当纯JS或API CPU百分比。
- 周期计数、CPU时间、墙钟口径分开，GC原因用额外CDB诊断核对，不混入性能基线。临时符号配置和普通产物已按字节恢复；开发15项/release6项通过，无新增产品代码或配置。使用手册无需改动，已有开发CPU诊断与release剔除合同保持。详细数据、未验证项及后续单Node方向见报告（内部历史记录：`doc/reports/DLL_CPU15_20261208.md`）。

## 2026-12-08 / S334 同次iframe刷新去重试验（已回退）

- 在不跳过初始化后文档刷新、同源检查和ready work的前提下，尝试复用同次getter内刷新；局部3001次读取中位数114.943→101.330ms（-11.84%）。旧/新各60页、5并发交叉实测：预热P50 740.5→714.5ms，但每5页CPU均值1184.833→1264.333ms，分组方向不一致，未证明整体CPU收益。按试验约定恢复生产代码，不保留该快路径或任何计量。
- 旧/新104组定向断言、iframe就绪序列及Codex IAB Chrome158关键行为对照通过；恢复后开发EXE/DLL/Node构建和回归另见试验报告（内部历史记录：`doc/reports/IFRAME_REFRESH_20261208.md`）及其证据。使用手册无需改动：公开合同未改，release从未替换；未验证release、30并发、完整WPT或Linux/ARM64。

## 2026-12-08 / S332 回调trace关闭前置补齐（Windows已验收）

- 补齐CallbackInvoker第三条路径的开关前置：旧实现关闭日志时仍先整理参数类型和采集栈，前两条路径已在S330修正；现在三条均先检查开关，关闭时不做诊断准备。保持trace开启格式、正常回调、异常和退役处理；不删除开发诊断功能。
- 此缺陷主要影响开发默认关闭场景，不当作正式DLL30并发90% CPU的根因；本轮DLL采样与新开发CPU入口另见[Huaibao更新](HUAIBAO_UPDATES.md)和直接DLL报告（内部历史记录：`doc/reports/DLL_CPU_20261207.md`）。
- 使用手册无需改动：默认关闭的原合同不变。最终开发/正式DLL及Node、开发EXE已构建；开发45项、release6项、包装器和文档检查通过。独立旧/新/新/旧各100,100回调对照，开发版墙钟均值-13.67%，正式约1%差异不认定收益；不宣称完整业务CPU下降。单行diff（内部历史记录：`doc/evidence/S332_TRACE_GUARD_20261208.patch`） · 报告与限制（内部历史记录：`doc/reports/DLL_CPU_20261207.md`）。

## 2026-12-07 / S330 开发DLL并发内存与关闭trace开销（Windows开发版限定验收）

- 修复通用WebIDL派生入口在trace关闭时仍采集栈、参数/结果摘要的问题，回调辅助入口也前置开关。含getter数组在Canvas.setLineDash中由额外读2次恢复为原生转换只读1次，独立回归覆盖不读取回传对象属性及不得触发摘要getter异常。该代码由开发DLL和EXE共用，与DLL是否提供CLI trace入口无关；不把开发版结果套给release。已开启trace的既有格式保留，深摘要风险登记DEBT。
- Window isolate年轻代改为8MiB以减少多个Page共进程的临时对象高水位，存活对象仍可晋升，老年代策略及显式页面可见堆上限不变。没有丢定时器/Worker/input或跳过页面脚本。试验过的共享回收策略未降低启动峰值，已回退；临时诊断接口/计量也已从源码移除。
- 对用户moli-dll-fast的导航至预热段，用固定相同Canvas后端作旧/新反向重复，原/新各66任务：peak commit1255–1259→892–900MiB，均值下降28.70%；每批平均CPU1893→1927ms（约+1.8%，有波动），预热P50/P95为699/949→688/943ms。各轮业务isolate归零，关闭后private约100–120MiB波动；不宣称完全无泄漏或全部原生API已逐字节归因。
- 实际Page含7–9子frame，另有iframe脚本auditor.js的VM分配热点，不能只按主文档两个文件的字节估算峰值。没有修改用户JS/资源规则，没有以禁用该脚本作优化。最终普通quick EXE/DLL/Node构建及定向unit/API/时钟/异步/Worker/WPT通过；release、Linux/ARM64、完整回归和浏览器oracle未执行。报告与边界（内部历史记录：`doc/reports/POOL_MEMORY_20261207.md`） · 机器证据（内部历史记录：`doc/evidence/S330_POOL_MEMORY_20261207.json`）。使用手册无需改动：接口和配置格式保持一致。

## 2026-12-07 / S329 恢复旧SHA核心与原生选择修复（Windows开发版已验收）

- 从`Huaibao/lib.rs`迁入候选Vec复用、旧十六进制拼接、标准padding、`sha2::compress256`及8个u32直接比较，目标只解码一次；不迁入旧N-API、libuv、外部结果包装或串行门。复用进程Rayon池，命中原子取消、文档退休及owner归属沿用共享运行时。
- 修正第8个数字只有小数才识别native的缺口：整数输入此前会创建普通JS Worker。恢复用户最终max(源码END, 查表值)规则及0起点，任务末尾汇总同轮重复范围，一次提交由Rust切分。[配置与范围](../../Huaibao/HUAIBAO_WORKERS.md#file-checksum-backends)。候选命中仍返回字符串，合法未命中false，真实错误error；未知宽度不执行。
- 原生通知在页面消息派发后进入独立宿主控制通道；事件队列限256条/16MiB，溢出只停止订阅并明确报告。Page关闭能中断当前异步等待，避免回调关闭请求排在永不完成的evaluate之后；reset隔离旧会话和旧stop。
- 16项Rust及1项文档测试通过，包含用户完整262144示例及独立SHA摘要对照。Windows开发EXE/DLL/Node已构建；140项native、78项回调/生命周期、62项宿主异步及17项时钟回归通过。旧node-embed综合回归因仓库外指纹文件缺失未完成，不计通过；详情与最终场景重复实测见S329阶段（内部历史记录：`PLAN/S-native-checksum-complete.md`）。本轮公开配置/通知有变化，使用手册、SDK类型、打包清单及示例已同步；release、Linux/ARM64未构建。

## 2026-12-07 / S325 未命中后的主线程分批计算（限定验收，S327继续）

- 8轮逐任务采样中7轮慢例均为初次同步调用加71个零延时timeout，主线程SHA相关计算累计约5.44–5.59秒，Worker错误派发约5ms。Rust正常未命中被转换成error后触发页面后备分支。逐任务拆分与CPU证据（内部历史记录：`doc/reports/WORKER_TIMER_BREAKDOWN_20261207.md`）
- 用户已授权正常未命中改为message(false)，并最终确认只使用固定查表上限：从0到表值，再由Rayon切块；不使用脚本END/max或重复Worker扩大区间，允许合法未命中。合并其他Worker范围的实验已撤回。手册、配置表和仅native示例已同步；临时插桩及原始日志已移除，开发EXE/DLL/Node已构建，100项native、17项时钟、EXE9项和14项Rust/1项文档测试通过。20轮首段任务均26、无5秒样本，但2次2.7/3.7秒仍在S327调查；已复现整数计时值会漏掉native识别，等待匹配格式变更确认。

## 2026-12-07 / S324 多轮诊断与临时日志撤回

- 多轮采样区分计算入队、Worker同步等待和timer执行；慢例约5.4秒位于timer任务，不能继续称为已确认的固定5秒消息等待。现场问题未修复验收，缺少逐任务身份和线程栈；此前页面用途归因未经确认，已撤回。结论与范围（内部历史记录：`doc/reports/DLL_FAST_TIMING_20261207.md`）
- 按用户要求移除本轮临时阶段logger、计时编号、结果时间戳、脚本诊断环境设置及对应文档。保留S322通用非阻塞确认与本地回归。使用手册无需改动，公开接口和预算合同不变；清理后开发双产物及Node重新构建、重复验证结果在阶段记录（内部历史记录：`PLAN/S-clock-runtime-profile.md`）维护。

## 2026-12-07 / S322 Worker 时钟确认的非阻塞等待

- 将显式和自动推进中的 Worker 确认等待改为可唤醒 Future，等待期间 Page owner 可处理当前时刻的 Worker 消息及网络完成。确认或真实截止到达后由原 owner 恢复推进。Page 回调执行后重新确认 Worker 工作，避免回调中新建定时器被漏过。
- 本地原先互相等待至超时的场景降至约6ms，串联原生结果约7ms。35项单测、1项集成测试、17项时钟回归、普通Worker定向WPT14项及输入示例2项通过。Windows开发EXE、DLL和Node addon已重新构建。使用手册无需改动，方法、配置和预算参数沿用当前入口。未构建release，现场5932ms完整归因仍在S321。 执行与验证（内部历史记录：`PLAN/S-worker-clock-barrier.md`）

## 2026-12-07 / S320 原生后台 Worker 完成通知

- 结果等待改为后台一次性完成通知，取消 Page owner 的真实时间轮询。结果作为普通 Rust 数据进入 Worker 消息路径，Page owner 执行原生编码和派发。Worker 终止、文档退役时取消等待和计算。计算、去重和输入调度沿用现有合同。 [使用说明](../../Huaibao/HUAIBAO_WORKERS.md#去重回传和生命周期) · 验证记录（内部历史记录：`PLAN/S-native-worker-completion.md`）

## 2026-12-07 / S318 开发版原生输入超时诊断

- 开发版分段日志用于确认现场超时发生在输入执行之前。用户确认诊断结束后，S319 移除了对应日志和开发配置。输入顺序、事务预算及错误文本沿用既有合同。 S318 历史记录（内部历史记录：`PLAN/S-pointer-timeout-diagnostics.md`）

## 2026-12-07 / S317 布局以外的运行时开销与开发构建

- Page 配置从借用的 JSON 反序列化，初始化脚本列表共享不可变源码；减少重复复制并保留会话隔离、新 Realm 执行及 reset 的事务顺序。
- WebIDL 的私有注册表按需创建。模板按函数名缩小候选范围，再核对真实函数身份。未被接管的成员跳过 V8 Map 及键构造，公开入口和 Realm、receiver 校验沿用现有合同。
- 本地响应复用已有的正文缓冲，流式采集将首段正文用作输出缓冲。响应观察复用可直接解码的字节并缩短锁内操作；解析前批准复用已暂存的 Cookie 状态。计时快照把字符串复制和耗时换算移出锁。命令队列仍保持原顺序。
- 时钟唤醒复用 V8 函数模板，原生后台结果待定时复用任务表记录。开发构建固定使用 `build-windows.bat quick all`，同次生成 EXE 与 DLL。 [构建用法](../../Huaibao/RELEASE_RESOURCE_USAGE.md) · 验证记录（内部历史记录：`PLAN/S-runtime-performance.md`）

## 2026-12-07 / S315 原生后台 Worker 与虚拟时钟解耦

- 移除原生后台任务的虚拟时钟同步登记，让 Page owner 能继续处理真实时间结果轮询。原生消息沿用既有 Page 消息源，JS Worker 继续保留时钟同步和消息计数。调用方式保持一致。 [Worker 回传与时钟](../../Huaibao/HUAIBAO_WORKERS.md#去重回传和生命周期) · 验证记录（内部历史记录：`PLAN/S-native-worker-clock.md`）

## 2026-12-06 / S313 Huaibao 交付产物命名

- Core 动态库统一为 `huaibao.dll`、`libhuaibao.so`、`libhuaibao.dylib`。Node 原生模块为 `huaibao.node`，包元数据为 `@huaibao/node`。本地和 GitHub 分发使用同一命名。SDK 默认路径已迁移，显式库路径需改用新文件名。C ABI 和 JS 方法签名保持原合同。 [三平台构建及加载](../../Huaibao/RELEASE_RESOURCE_USAGE.md#github-actions-三平台构建)
- GitHub 上传 `huaibao-node-win32-x64`、`huaibao-node-linux-x64`、`huaibao-node-linux-arm64`，每份包上传一个 Core、一个 addon、JS 入口、类型声明和包元数据。本地 Core-only 归档也使用 `huaibao-` 前缀。15 项归档回归、actionlint 与 Windows Node 包默认加载通过。验证复用已有 release DLL，GitHub 三平台尚未运行。 S313 验证记录（内部历史记录：`PLAN/S-huaibao-artifact-names.md`）

## 2026-12-06 / S312 GitHub 构建仅保留三平台 Core 与 Node

- 将旧官方 CI、发布、macOS TLS、PR 取消和三个依赖旧 CI 的报告工作流原样归档到 `.github/disabled-workflows`。GitHub Actions 活动目录只保留 S309 的 Core 与 Node SDK 工作流。
- 活动矩阵为 Windows x64、Linux x64 和 Linux arm64。Windows 使用 release DLL，Linux 使用 release `.so`，每个平台上传匹配的 `moli.node` 和 Node 包装。 [用法](../../Huaibao/RELEASE_RESOURCE_USAGE.md#github-actions-三平台构建) · 验证记录（内部历史记录：`PLAN/S-github-core-only.md`）

## 2026-12-06 / S311 首批上游运行时修复

- Shadow DOM 的分配反查、槽名索引和 `assignedNodes()` 统一读取空命名空间的 `slot/name`。命名空间接口触发的普通槽变更继续走本地槽分配快照和 `slotchange`。
- CSSOM 用空命名空间的 `style` 读取、写入和计算样式。普通限定名属性 API 仍能读写它实际匹配的外来同名属性，CSP 和 MutationObserver 使用该属性真实的命名空间。
- Worker 的 MessagePort 改为每条消息一个交付回合并执行微任务检查点；唤醒受当前端口附件与入队上界约束，延迟 `start()` 恢复已选任务，保留现有回调中关闭时的积压交付。Window 沿用已有 Page 仲裁。
- 使用手册无需改动，修复走已有 Web API。 实施和验证记录（内部历史记录：`PLAN/S-upstream-first-runtime-20261206.md`）

## 2026-12-06 / S309 GitHub 三平台 Core 与 Node SDK

- GitHub 推送主分支自动构建 Windows x64、Linux x64、Linux arm64 的 release Core 与对应 Node addon，按平台上传完整 SDK 包。构建采用仓库锁定的 Rust、Node 22.20.0 和已校验的 Node 头文件与导入库。
- Node 构建所需源码进入 Git 可见范围。发布包、调试包和本地测试文件继续由忽略规则处理。现有手动发布工作流独立使用。 [下载与加载说明](../../Huaibao/RELEASE_RESOURCE_USAGE.md#github-actions-三平台构建)
- 工作流 lint、Git 忽略边界、Node 包生成自检通过。Windows 本地新编 addon 配合已有 release Core 实际创建 Page 并执行脚本；GitHub 上三平台完整构建待首次运行。 本地验证证据（内部历史记录：`doc/evidence/S309_GITHUB_CORE_NODE_20261206.json`）

## 2026-12-03 / S296 手写 WebIDL 入口 trace

- `ReadableStream`、`DOMMatrix`、事件子类构造器和 `Event.isTrusted` 接入原生诊断。保持原回调的对象初始化和错误处理。
- 开发 EXE 在 Window 和 Blob Worker 验证调用日志、关闭日志时的行为和原生属性描述符。使用命令不变，DLL 本轮未重编。 实测记录（内部历史记录：`PLAN/S-manual-webidl-trace.md`）

## 2026-12-03 / S295 原生构造器 trace

- 共用 WebIDL 构造适配器记录 `<接口>.constructor`、返回或异常状态与来源。构造参数只读取基础值或类型，保持参数转换时序。
- 开发 EXE 的 Window 和 Blob Worker 验证 `OffscreenCanvas`、`URL`、`TextEncoder` 构造记录。手工绑定及其他已知缺口见 S295，DLL 未构建。 [日志手册](../../Huaibao/MOLI_CONFIGURATION.md#dev原生webidl调用日志) · 实测记录（内部历史记录：`PLAN/S-offscreen-canvas-trace.md`）

## 2026-12-02 / S293 开发 Worker 递归栈溢出

- 开发 Worker 与主渲染线程共用 8 MiB 原生栈上限，为 V8 的 4 MiB 栈预算保留异常处理空间。递归在 V8 中抛出可捕获的 `RangeError`。
- 开发 EXE 通过主 Window、经典和模块 Blob Worker 的重复捕获与后续任务回归。使用手册无需改动，DLL 本轮未重编。 实测记录（内部历史记录：`PLAN/S-js-stack-recovery.md`）

## 2026-12-02 / S290 iframe 解析期就绪状态

- 子文档在导航提交前设置 `loading`。解析结束和载入完成依照已有生命周期进入 `interactive`、`complete`。
- 开发 EXE 构建通过，HTTP iframe 与 `srcdoc` 的同步脚本、`defer`、DOMContentLoaded、load 及节点追加回归均通过。使用手册无需改动，调用方式沿用现有接口。Codex 浏览器连接超时。 验证记录（内部历史记录：`PLAN/S-iframe-ready-state.md`）

## 2026-12-02 / S283 自动时钟任务预算与 Window 调度

- 自动推进达到批次预算时让出执行，从原逻辑时刻续跑到期任务。Window 定时器直接交回 Page 仲裁，省去常规期限切换的 V8 空回调。显式推进使用独立事务类型，手动冻结阻止新自动批次启动。既有 PageOptions 用法可继续使用。 [时钟分册](../../Huaibao/HUAIBAO_CLOCK.md)
- `quick all` 的 EXE 与 DLL 均通过 10,010 个回调跨批、微任务顺序、Worker、真实网络与显式时钟回归。DLL 实测 8,000 个错开期限回调的中位耗时从 913 ms 降为 583 ms，链式回调从 954 ms 降为 530 ms。 双产物与样本证据（内部历史记录：`doc/evidence/S283_AUTO_CLOCK_20261202.json`）

## 2026-12-02 / S281 宿主独立时区

- 恢复逐 Page 的时间读取。`newPage({ timeZone })` 及 `reset({ timeZone })` 配置在作者脚本前安装，支持国家时区、同页 iframe 和 Dedicated Worker。原生 `Intl` 接收显式时区，计算 `Date` 的本地字段时使用独立时区数据，未修改进程默认 ICU 时区。 [配置](../../Huaibao/MOLI_CONFIGURATION.md#pageoptions-参数)
- 双开发产物构建通过，DLL 验证纽约冬/夏、东京和柏林、非法时区与另一个 Page 同进程隔离。 运行证据（内部历史记录：`doc/evidence/S281_EMBED_SURFACES_20261202.json`）

## 2026-12-02 / S280 Page HTTP 超时与重试

- Node/DLL 的 `network` 选项提供当前 Page 的逐请求配置。每次尝试拥有自己的真实时间预算，重定向共用本次上限，命中过规则的请求由 Rust 统一控制重试次数。沿用现有的请求与响应交付结构，宿主订阅只处理最终失败。 [网络配置](../../Huaibao/HUAIBAO_NETWORK.md#page-http-policy)

## 2026-12-02 / S276 下轮会话配置和主文档提交

- 重置以最近成功的 PageOptions 为基础按顶层字段覆盖，重新创建隔离会话后保留宿主句柄；文件资产继续使用既有缓存代际。宿主导航新增 `no-referrer` 和在渲染前的一次正文批准。 [Huaibao 更新记录](HUAIBAO_UPDATES.md#2026-12-02--s276-page-重置和解析前正文批准)
- 开发 EXE、真实回环和嵌入宿主类型检查通过。旧 DLL 保持原产物。独立时区仍缺所用 V8 的原生支持。 证据（内部历史记录：`doc/evidence/S276_RESET_AND_APPROVAL_20261202.json`）

## 2026-12-01 / S270 Window 内部入口迁移

- 移除开发版写到 Window 的两处内部函数及临时节点引用表。CDP 通过所属 Inspector 会话原生包装节点，由原生 DOM 更新样式正文。BiDi 在结果所属 Inspector 会话校验实际窗口对象，保留顶层和子窗口的协议值。业务使用手册无需改动。
- 静态全局暴露扫描为 0。开发 EXE 的 Window、同源 iframe、隔离 Realm 与 Dedicated Worker 反射，以及 CDP 和 BiDi 定向运行对照通过。DLL 未构建。 运行证据（内部历史记录：`doc/evidence/S270_WINDOW_GLOBALS_20261201.json`）

## 2026-12-01 / S268 Accept-Encoding 链路统一

- 普通请求默认发送 `gzip, deflate, br, zstd`，宿主可为普通请求提供显式值；含 `Range` 的传输沿 wreq 规则使用 `identity`。线上请求、CDP ExtraInfo、接管快照和 Vary 统一取准备后的头值。
- 本地 HTTP 与 HTTPS 的 gzip、deflate、br、zstd 均能解析，Range 和 Vary 定向 7+13 项通过。早期 requestWillBeSent 保留传输前视图，实际发出值看 requestWillBeSentExtraInfo。用户现场未重放。验证记录（内部历史记录：`doc/evidence/S268_ACCEPT_ENCODING_20261201.json`）

## 2026-12-01 / S264 减少 advance 定时器调度成本

- 合并一次定时器选择所需的时钟、冻结和预算读取，普通就绪查询复用已绑定的 PageClock。显式推进在 Rust 中同步 Worker，空参与者立即返回，错误仍在原调用 Realm 交付。使用手册无需改动。
- 五组交替对照中，2000 个 4ms 链式定时器的中位数 68.55→65.66ms，同期限定时器 53.28→52.83ms。19 个 EXE 时钟用例、33 个时钟包测试、12 个 shift 用例及 19 个输入用例通过。现场未复测。验证记录（内部历史记录：`doc/evidence/S264_CLOCK_DISPATCH_20261201.json`）

## 2026-12-01 / S262 时钟推进的布局耗时采样

- 在既有开发版诊断开关下，以一次推进为窗口输出构树及模板校验、数值布局、行内准备和文档边界耗时。递归子布局从父嵌入时间扣除并计入相应阶段。日志只留本地，工具输出汇总数字。采集说明（内部历史记录：`Huaibao/examples/layout-profile/README.md`）
- 独立诊断 EXE 已验证原样参考页和双层异源 iframe。本地 8 秒推进 400 tick / 899 个任务，未启用诊断的交替墙钟中位约 657ms。现场完整页面待测。验证记录（内部历史记录：`doc/evidence/S262_LAYOUT_PROFILE_20261201.json`）

## 2026-12-01 / S261 布局树构造与嵌套文档复用

- 已验证单次内联写入仅改变普通块叶子宽度时复用已有盒树构造，当前选区、行布局与数值仍重新计算。静态嵌套 iframe 在整组子文档输入等价且外层使用视口相同时复用，屏幕截图和打印走完整路径。使用手册无需改动。
- 独立混合结构 300 轮几何读写 119.9 → 79.7ms，所有读数相同；参考页原样 8 秒 790.3 → 672.9ms，逐次 400 条读数及截图对照一致。DOM 失效 1 项、布局 140 项和输入 7 项通过。现场完整页面未实测。验证记录（内部历史记录：`doc/evidence/S261_BOX_TREE_REUSE_20261201.json`）

## 2026-12-01 / S260 主文档简单文本字形复用

- 复用同一字体集合中、完整文本与单一解析样式都相同的未换行字形结果。每轮仍按实际可用宽度换行并按当前源映射生成几何。每份文档限定条目数量和单段文本长度。拆分超限的行内模块，保持原作用域。使用手册无需改动。
- 原样 8 秒推进 877.6 → 788.4ms，5 组交替对照 4 组更快。独立 profile 行内准备 158.5 → 91.2ms，主文档布局次数一致。400 条逐次几何及截图一致，布局包与输入回归通过。现场页面未实测。验证记录（内部历史记录：`doc/evidence/S260_INLINE_SHAPING_20261201.json`）

## 2026-12-01 / S259 复用静态叶子 iframe 几何

- 同步几何查询需要重算主文档时，先计算嵌入节点的实际内容区尺寸，再匹配子文档、DOM 和样式代际、视口、滚动策略及全局输入。符合条件的叶子复制上一棵冻结树中的几何；截图与打印仍计算完整布局。使用手册无需改动。
- 同页 8 秒推进配对中位数 1359.7 → 1020.1ms。最终重建的默认开发 EXE 单独复跑中位 866.2ms，400 tick、899 个任务、终态 100% 和 231px。嵌套、改样式、调整尺寸、媒体环境、导航和截图前后一致，开发版输入几何 7/7。现场完整页面尚未实测。验收记录（内部历史记录：`doc/evidence/S259_STATIC_FRAME_GEOMETRY_20261201.json`）

## 2026-11-30 / S256 恢复 20:37 构建

- 用户补充确认可用版本为 20:37:43 写入的 S254 EXE。恢复原始二进制及备份中的 9 个源码和 1 个测试。使用手册无需改动。
- SHA 与原构建记录相同，嵌套几何回归通过。见恢复记录（内部历史记录：`doc/evidence/S256_RESTORE_20261130.json`）。

- 按用户指令从恢复后的源码重编开发 EXE，退出码 0，嵌套几何和 19 项原生输入通过。重编版与原始二进制哈希不同。见本轮构建日志（内部历史记录：`doc/evidence/S256_REBUILD_20261130.json`）。

## 2026-11-30 / S255 回退 S254 局部布局

- 用户报告 S254 在实际使用中出现问题，按要求恢复到 S253 的完整几何刷新路径。
- 源码与回退前快照一致，首次恢复已验收的 S253 产物。用户补充要求后，从恢复后的源码重新编译开发 EXE，新产物哈希、嵌套几何和 19 项输入回归通过。使用手册无需改动。见回退证据（内部历史记录：`doc/evidence/S255_ROLLBACK_20261130.json`）。

## 2026-11-30 / S254 嵌套 iframe 局部布局（S256 已恢复）

- 以 Blink 的文档布局边界为参照。叶子 iframe 是唯一受影响文档且父视口有效时，更新其已完成几何成员。父级、文档身份或全局约束变化时走完整路径。
- 同负载 3.33ms 场景推进 10 秒从 59.46 秒降到 18.46 秒，累计宽度、最终几何、3333 次 tick 和 624 次 RAF 一致。7 组几何与旧版及 Codex IAB 一致，输入和时钟回归通过。
- 使用手册无需改动。变化文档内部仍做完整布局。DLL、release、全量 WPT 未验。见实现与验收证据（内部历史记录：`doc/reports/S254_FRAME_LAYOUT_REFRESH_20261130.md`）。

## 2026-11-30 / S253 同值CSSOM写入的几何失效修正（本批已验收，整体布局优化继续）

- 预解析属性写入无条件删除再追加声明，使同值top/left/custom写入也改变顺序、触发MutationObserver和几何刷新；现先用Stylo typed更新判断，无变化且无side-entry/URL基准副作用时短路，真实值/重要级/logical顺序变化仍走现有处理。
- 原生API绑定/receiver/配置和时钟用法不变，使用手册无需改动。本批不加缓存或合并任务；新回归直接包含生产函数，避免重编renderer测试图。
- quick EXE、3项harness、Codex IAB同值Oracle及原生probe、19输入/12shift/30页面例通过。定向WPT fixture新增断言旧FAIL→新PASS，但整体仍保留既有CSSStyleProperties品牌期待失败；未运行Cargo WPT harness/完整renderer/WPT、DLL/release。
- 匹配复杂负载200ms profile刷新144→79，宿主1740.9→1028.1ms；10秒3333tick/624RAF保持、checksum相同，82.9→59.5秒。该结果仍未达到整体速度目标，后续继续文档级几何刷新优化。详见S253证据（内部历史记录：`doc/reports/S253_GEOMETRY_REFRESH_20261130.md`）。

## 2026-11-30 / S249 撤回S247布局优化（开发EXE及定向回归已验收）

- 用户报告实际运行出现问题并明确要求回退；撤回持久工作树/测量缓存、布局样式批量读取、固定叶子缓存键及资源代际拆分，恢复该批次前的完整布局路径和文件组织。
- 该批次之前的唯一几何快照缓存、字体/原生输入和其他二开保留，未整目录恢复HEAD。布局用法不变，使用手册无需新增配置；S247专项示例已从当前索引移除。
- 开发EXE构建退出0，31+1时间/138布局单元、7页面/12shift/19输入/30页面例通过；只构建开发EXE；DLL/release、全量WPT及用户现场复现未验证。以S249回退证据（内部历史记录：`doc/evidence/S249_LAYOUT_CLOCK_ROLLBACK_20261130.md`）记录最终构建与原功能回归，旧S247性能报告仅作历史。

## 2026-11-30 / S247 原生尺寸布局复用（已按用户要求撤回）

用户报告实际运行出现问题，2026-11-30明确要求全部回退。本节原实现、性能数字和通过项仅作历史记录，不能表示当前支持；当前源码/手册/示例正在恢复到该批次之前，见S249回退记录（内部历史记录：`PLAN/S-layout-clock-rollback.md`）。撤回前源码及示例保存在快照（内部历史记录：`doc/evidence/S249_ROLLBACK_BEFORE_20261130.zip`）。


- Document/子frame服务保留最新原生工作树、Taffy与IFC测量，尺寸变化按依赖清缓存，结构/文本/字体/其他样式仍完整更新；只发布完成的FrozenLayoutTree。Stylo批量观察复用规则上下文并保留逐节点owner/CSP/lazy校验，不持有跨观察DOM/V8借用，不注入页面hook。
- 修正固定尺寸独立文本叶子的缓存键，百分比/自动约束等保留完整依赖；精确比较原生覆盖字段，避免只看computed指针。拆分超限源码保持模块和绑定语义；geometry与paint资源代际分离，保留HTML图像intrinsic失效与原绘制竞态Token。
- 同探针/HTML SHA、checksum和变化次数，三次中位数：自身width1555.1→432.1ms，父class1590.9→449.1ms，113次父宽变化1621.4→593.4ms；不是原页面，也未宣称全部低于200ms或全量CSS增量。
- 最终quick EXE、146布局单元、14页面差分、19输入、12shift及30页面例通过；Codex IAB固定flex/grid/百分比对照通过，字体绝对度量未对齐。本次未构建DLL/release、完整WPT或renderer重型测试。布局公开用法不变，使用手册无需新增配置；专项例在[总索引](../../Huaibao/examples/README.md)。详见S247证据（内部历史记录：`doc/evidence/S247_LAYOUT_REUSE_20261130.md`）。
- 长延时UI终点回调模式是另一个显式语义选择，其2ms级收益来自减少回调，不能算作上述同工作量布局收益；见[Huaibao记录](HUAIBAO_UPDATES.md)。

## 2026-11-30 / S245 缺省中文语音列表（开发EXE已验收）

- 未提供 `fingerprint.profile.speechSynthesis.voices` 时，getVoices默认按Huihui、Kangkang、Yaoyao返回三个指定Microsoft中文voice，均zh-CN/localService=true，只有Huihui为default。显式数组覆盖，显式[]保持空；缺省、null/非数组及emulation-only使用默认值。字段路径及完整对象见[指纹手册](../../Huaibao/PAGE_FINGERPRINT.md#speechsynthesisvoices)。
- 修正语音工厂原先普通对象加自有字段的历史实现，改用所属Realm原生SpeechSynthesisVoice实例及现有原型getter/私有槽；保持非法receiver及不可构造语义。每次返回新Array，成员缓存复用，调用方修改数组不污染缓存；不增加实际音频播放能力。
- 配置probe七个分支、最终EXE的品牌/原型/合法非法getter及shift共12项、30页面例和Core嵌入验证通过；DLL/release及独立浏览器oracle未验。同步[Huaibao新增shift记录](HUAIBAO_UPDATES.md)，详见S245证据（内部历史记录：`doc/evidence/S245_SHIFT_VOICES_20261130.md`）。

## 2026-11-29 / S242 嵌入Page默认真实按需布局

- EmbeddedPage::new原先沿用BrowserConfig默认Mock，导致即使编入原生元素输入也因无真实几何而拒绝。嵌入入口现明确使用LayoutPolicy::OnDemand，所有后续导航沿用该renderer配置；BrowserConfig全局默认和CLI默认不变，不新增PageOptions字段或兼容分支。
- DLL/其他嵌入调用方无需改参数，查询几何/输入时会按需计算真实布局，CPU/内存成本与旧Mock估算不同；没有性能倍数声明。当前用法同步到[配置手册](../../Huaibao/MOLI_CONFIGURATION.md)与[输入分册](../../Huaibao/HUAIBAO_INPUT.md#input-click)。
- 直接通过与DLL owner相同的Core EmbeddedPage执行Rust EXE例，默认about:blank的closed元素查询、pointerdown/up/click与时钟保持通过；最终quick EXE与19输入场景/29页面例通过。未生成DLL，不能把Core API例当DLL ABI验证；方法更新另见[Huaibao记录](HUAIBAO_UPDATES.md)。证据见S242（内部历史记录：`doc/evidence/S242_NATIVE_POINTER_20261129.md`）。

## 2026-11-29 / S237 中日文分词模型接入（EXE 定向已验收）

- S235仅定位，没有修改依赖；本轮实际在共享moli-layout的Parley依赖启用complex-scripts，使用其已有词典分段器，修正中文文本布局时缺模型的配置原因。无需页面参数，不通过关闭日志掩盖问题。
- quick EXE构建exit0，同一用户鼠标测试DOM脚本及中日泰文本布局回归通过，模型警告20→0，方块与文本几何结果相同；新版默认moli.exe已生成。使用手册无需改动，公开API与配置不变。本轮不构建DLL，完整WPT、全部站点与浏览器oracle未验，详见S237证据（内部历史记录：`doc/evidence/S237_ICU_FIX_20261129.md`）。

## 2026-11-29 / S234 Worker 日志及静默丢弃（EXE 定向已验收）

- DedicatedWorker 只执行一次，原生快照和 V8 Inspector 双发布导致日志重复。Runtime/Console 协议事件现统一由原始 Inspector 发布，保留真实 scriptId、可检查对象及有意重复的相同值日志，宿主快照继续记录。
- native 模式识别出 apply 参数后，未知 HEX_WIDTH 直接 Discard；重复 TARGET 同样跳过后端创建。两者均不创建 WorkerHandle/目标/线程/isolate/搜索，不发消息或错误，不回退 JS。new 表达式返回壳保留标准原型，网络文本加载后丢弃则退休加载占位。丢弃不占用 TARGET，后续合法同目标可提交。
- END 现有四档表及 max 判断保持，新增超过下限的 z=40000 实际命中。修复初始空白页丢失配置，初始 HTML 通道直接传完整冻结 DocumentSettings。默认 quick EXE 已更新，最终 quick exe exit0，14+1 底层、新增三组运行探针及既有 Worker 例/WPT fixture 通过。按用户后续要求，本轮最终新增规则只构建验证 EXE，DLL 不含最终规则，release 未构建。见 S234 证据（内部历史记录：`doc/evidence/S234_WORKER_WEBIDL_20261129.md`）和[Worker 当前用法](../../Huaibao/HUAIBAO_WORKERS.md#file-checksum-backends)。

## 2026-11-29 / S233 Worker 区间搜索接入（开发 EXE/DLL 已验收）

- S231 固定文本匹配与单次文件摘要入口替换为指定正则提取搜索参数。native 创建经典 Dedicated Worker 时直接取得轻量原生句柄，同文档按解码 TARGET 登记首次任务，重复提交静默忽略；命中候选通过现有 structured clone、Worker relay 和 Page owner 消息队列返回字符串。
- 匹配后跳过 JS Worker 专用线程及 V8 isolate，保留页面 Worker 对象供 onmessage/addEventListener 使用。DLL PageOptions 接收同一 workerBackends，Engine 持有共享 Runtime 租约，最后宿主退出时取消并 join 计算线程。首次 Worker 取消不转交重复 Worker，终态 TARGET 保留到文档退役。
- 最终开发 EXE/DLL 构建及完整 CDP/Node SDK 例通过，native 两 Worker 增加 0 个 isolate、JS 增加 2 个；覆盖活动任务关闭/导航、多 Engine、不同 TARGET 和自动时钟。底层 13 条及文档例、14 个定向 WPT fixture 子测试、文档检查均通过，Codex Chrome158 标准消息对照已采集。使用章节、示例、类型与 quick 转发已同步。正式 release、RSS/吞吐和完整 WPT 未验。见 实际证据（内部历史记录：`doc/evidence/S233_NATIVE_WORKER_20261129.md`）、[Huaibao 迁移](HUAIBAO_UPDATES.md)及[当前用法](../../Huaibao/HUAIBAO_WORKERS.md#file-checksum-backends)。

## 2026-11-29 / S232 底层区间搜索（Rust 包级已验收）

- moli-file-checksum 新增独立 `search(SearchParams, &AtomicBool)`，参数与候选拼接沿用 Huaibao/lib.rs，start 默认 0。闭区间自动分块到同一 Runtime 复用的 Rayon 池，命中原子通知其余块停止，外部取消及 Runtime 关闭协作退出，停机 join 原生线程。默认搜索线程数为可用并行数与 8 的较小者。
- 普通 Rust 模块供 EXE 与后续正式 DLL 共用，包级 quick/release check 及 13 项单元、1 项可运行文档示例通过。DLL ABI/SDK、Page 参数提取和桥接仍待后续接线，EXE/DLL 未重新构建。使用手册无需改动，因为本阶段只有底层计算入口变化。验证范围及产物哈希见 S232 证据（内部历史记录：`doc/evidence/S232_RANGE_SEARCH_20261129.md`）。

## 2026-11-29 / S231 Page 自有文件校验后端（开发 EXE 验收）

- 原入口为自有 JS Worker。开发 EXE 的 CDP Page 新增 `workerBackends.fileChecksum`。省略走 JS，选择 `native` 并匹配固定脚本后送进 Moli 进程共享的 SHA-256 池。选择随 Page 创建冻结。自有应用需接入统一文件校验入口。 [配置手册](../../Huaibao/MOLI_CONFIGURATION.md) · [Huaibao 扩展更新](HUAIBAO_UPDATES.md)
- Rust 池定向测试 4 项通过。手册检查通过。最终开发 EXE 构建和本地双页运行通过。DLL、资源收益与浏览器 oracle 尚无本轮验证。 验收证据（内部历史记录：`doc/evidence/S231_FILE_CHECKSUM_20261129.md`）

## 2026-11-29 / S228 指纹字段复核与维护检查

- 复核现有分区的原生读取点，补齐基础视口的成对输入及零值规则、连接缺省和单位、WebGL 数字索引对象、音频采样覆盖范围和 Worker 边界。新增字段仍走现有 `PageOptions.fingerprint` 合同，本次更新范围为手册、示例和检查脚本。
- 现有文档检查增加可识别的字面量配置读取和示例一致性检查。23 项字面量读取与手册匹配，移除语音或 Canvas 条目的两个反例均被拦截。复用开发版 EXE 的本地示例 5 项通过，新增视口与 WebGL 两种 JSON 形状断言。变量键及 Realm 边界仍需评审与运行用例。 [当前指纹手册](../../Huaibao/PAGE_FINGERPRINT.md) · S228 验证记录（内部历史记录：`PLAN/S-fingerprint-coverage.md`）

## 2026-11-29 / S227 Page 指纹字段维护

- 前期接入的语音列表、资源计时可见记录，以及部分 Window/Screen 和连接字段均整理到当前指纹字段清单。早期连接输入中的 `saveData` 没有对应 profile 消费点。CSS 支持、系统色、CookieStore 表面和真实导航时序属于运行时实现或网络数据，JS 堆上限属于 PageOptions 顶层。
- 修正语音示例误用 `emulation-only` 的问题，补充 `fingerprint.file` 与 `fingerprint.profile` 的完整例子和内层字段登记规则。复用现有开发版 EXE 完成五项本地示例检查。本次为手册与示例更新，未重建 EXE 或执行 DLL、浏览器 oracle。 [当前字段清单](../../Huaibao/PAGE_FINGERPRINT.md) · 验证记录（内部历史记录：`PLAN/S-fingerprint-configuration.md`）

## 2026-11-28 / S222 DOM 反射属性按空命名空间写入（开发版限定验收）

- 旧共享反射实现会把同名外来命名空间属性当作内容属性。现在共享字符串、布尔及 nullable 反射按空命名空间读取、写入或移除，并复用原属性变更和反应时序。普通 `setAttribute()`、`removeAttribute()`、`toggleAttribute()` 仍按限定名操作。使用手册无需改动。
- 最终开发版 `quick exe` 成功，旧版定向 7/20，新版及 Codex Chrome 158 各 20/20。八个本地 WPT 移植 fixture 在开发版上实际执行 78/78，覆盖 DOMTokenList、Canvas2D、OffscreenCanvas 和 MutationObserver。全量 WPT、官方产物及 DLL 构建未执行。 证据（内部历史记录：`doc/evidence/S222_DEV_EXE_20261128.json`）

## 2026-11-28 / S221 Shadow DOM 与内容属性反射（开发版限定验收）

- Shadow DOM 统一可分配节点类型，注释不会进入 slot 展开，也不会因插到宿主下触发 `slotchange`。CDATA 按 Text 处理。移除 Shadow Root 内联样式表时，使旧作用域的宿主及子树失效。
- DOMTokenList、Canvas/OffscreenCanvas 尺寸、img/iframe `loading` 和 track `kind` 读取空命名空间的内容属性。现有原型和调用方式保持，使用手册无需改动。Codex Chrome 158 在缺省 `loading` 时返回 `auto`，本批保留 Moli 与目标补丁的 `eager`。
- `build-windows.bat quick exe` 最终 exit 0。定向 CLI 18/18，四个已移植 WPT fixture 在开发版 EXE 上 37/37，Codex 浏览器同源脚本独立采集。全量 WPT、release 和 DLL 构建未执行。共享反射 setter 的同名属性写入缺口已复现并登记。 验收证据（内部历史记录：`doc/evidence/S221_DEV_EXE_20261128.json`） · [技术负债](../../PLAN/DEBT.md)

## 2026-11-28 / S220 文件读取、MessagePort 与表单 pattern（开发版限定验收）

Blob 三种 Promise 读取及 FileReader phase 通过现有 Page/Worker 原生任务调度。MessagePort 用一次锁操作选择事件，在锁外回收被取消或未交付消息的嵌套附件。WebIDL 生成器补齐非法 receiver 的 Promise 拒绝交付。表单 `pattern` 使用 Realm 私有的有界缓存。现有入口和配置沿用，使用手册无需改动。

最终 `quick exe` exit 0，两组包级 Rust 测试共 12 条，读取、端口、表单和双向流 CLI 回归通过。表单重复校验样本中位 59.45 → 55.80 ms。`Blob.stream` 分块、关闭端口转移身份以及完整 WPT 和浏览器对照仍待后续。 阶段记录（内部历史记录：`PLAN/S-upstream-runtime-resources.md`） · 本地证据（内部历史记录：`doc/evidence/S220_DEV_EXE_20261128.json`）

## 2026-11-28 / S219 上游运行时后续适配（开发版限定验收）

本轮接入布局投影、恒等滤镜、Worker 模块图与终止错误处理、Custom Elements 遍历、XMLSerializer 输出缓冲区、原始字体字节共享、可转移流双向反馈和 Fetch 手动重定向。使用手册无需改动，现有入口即可使用。`build-windows.bat quick exe` 成功，28 条包级定向测试和 CLI 定向探针通过。布局样例的几何和截图与基线一致，性能限定在本地同源样本。完整 WPT 和浏览器 oracle 尚未验证。 S219 阶段记录（内部历史记录：`PLAN/S-upstream-runtime-followup.md`） · 开发版行为与性能证据（内部历史记录：`doc/evidence/S219_DEV_EXE_20261128.json`）

## 2026-11-28 / S218 官方运行时首批优化（开发版限定验收）

迁移 V8 私有槽键内部化、静态集合长度复用、Shadow DOM 根查询快速返回、声明式 Shadow DOM 元数据减量、内联样式解析和序列化复用。对表格 `786eecbe3` 采用本地语义适配，保留既有布局准备入口，只清理部件的实际旧父节点。补 WOFF1 解码前目录长度检查、`selectionchange` 嵌套 Shadow 边界、Worker 私有模块求值 Promise 和可转移 ReadableStream 失败清理。

现有调用方式无需迁移。使用手册无需改动，因为本轮只修正既有运行时行为并减少重复工作。`build-windows.bat quick exe` exit 0，字体定向 22 条和布局 `table` 筛选 62 条通过。开发版 CLI 覆盖集合、CSSOM、Shadow DOM、Worker、可转移流、CSS 字体注册和表格几何。现有 FontFace URL 加载占位已登记，真实 CSS 字体解码验证通过。Codex 浏览器对照受 URL 策略阻塞，同源前后性能尚未验证。 S218 阶段记录（内部历史记录：`PLAN/S-upstream-runtime-implementation.md`） · 构建证据（内部历史记录：`doc/evidence/S218_DEV_EXE_BUILD_20261128.json`）

## 2026-10-27 / S183：SVG setStdDeviation上游实现迁移（进行中）

按官方`41a643091e`将`SVGFEGaussianBlurElement`和`SVGFEDropShadowElement`现有原型方法从通用空callback迁移到本地SVG拆分实现；保留原型顺序、描述符、方法归属和`Illegal invocation`错误合同。已补SVG tag到interface映射、native wrapper descriptor、`stdDeviation`属性写回、`stdDeviationX/Y` animated-number对象缓存及setter/属性写入后的baseVal/animVal同步。quick构建和Moli真实CDP探针通过，Codex浏览器oracle证明数值、对象身份和单值复用通过；Moli按官方实现写回属性，Codex浏览器不写回属性，差异已单独记录。[证据](../evidence/SVG_SET_STD_DEVIATION_20261028.json)；完整cargo test仍被现有测试基线阻塞。使用手册无需改动；阶段状态见S183阶段记录（内部历史记录：`PLAN/S-svg-set-std-deviation.md`）。

## 2026-10-20 / S180：Dev原生WebIDL调用日志（已验收）

用户要求用dev版命令行采集Moli与浏览器差异，并保留调用来源。新增方向：`moli serve --trace 1 --trace_stack top`启用原生WebIDL观测，日志落在服务当前工作目录，按启动时间戳命名，单文件200000行自动分片；`full`最多32帧，`off`只保留调用事件。日志不通过页面JS hook，不改变WebIDL描述符、函数引用、返回值或调度，release按debug编译边界移除。

已在quick-dev接入原生WebIDL统一生成入口，覆盖声明生成的method/getter/setter/constructor、截断参数值、数组前8项摘要、有限对象结果摘要、method/getter/setter非法receiver和被页面捕获的WebIDL异常；同步非法receiver会在记录后继续原样抛出。无脚本来源的内部启动调用过滤，日志为当前目录的无ANSI纯文本并按时间戳自动200000行分片。纯V8 `typeof`/`instanceof`、普通数据属性、纯JS函数及其捕获异常和网络wire不由该日志代替；手工安装且未经过WebApi声明生成器的callback仍需单独接入。完整方法、字段、浏览器对照口径见[配置手册](../../Huaibao/MOLI_CONFIGURATION.md#dev原生webidl调用日志)、阶段报告（内部历史记录：`doc/reports/WEBIDL_GLOBAL_TRACE_20261020.md`）和阶段计划（内部历史记录：`PLAN/S-webidl-global-trace.md`）。quick构建与fixture回归证据见机器证据（内部历史记录：`doc/evidence/WEBIDL_GLOBAL_TRACE_20261020.json`）；release未构建，能力边界以编译条件为准。

本文件是Moli独立更新记录：记录改动原因、旧新行为、影响/迁移、验证和未验边界。当前配置与示例请读[Moli配置使用手册](../../Huaibao/MOLI_CONFIGURATION.md)；Huaibao方法变更独立记[Huaibao更新记录](HUAIBAO_UPDATES.md)，其当前用法见[使用手册](../../Huaibao/HUAIBAO_CONTROLS.md)。

## 2026-10-20 / S178-S179：DLL前置脚本及四槽数量兼容（限定已验收）

问题：DLL没有持久初始化注册，普通空iframe首次同步Window访问早于延迟预加载；20/43/59/61仍与用户Chrome日志不同。原生新增ABI2 addInitScript命令与Core方法，Node/CDP helper同名入口，当前主世界执行并保留未来文档登记；子Realm基础状态就绪后同步预加载、V8私有标记抑制重复，保留owner/权限/任务检查点。源码错误移除本次未来注册，已执行副作用保留；不改Worker。

Starbucks新增独立page-init.cjs/配置/固定名单，通过同一入口重排Math原描述符/原生引用并调整真实Window属性；main/iframe分目标，0/省略不干预。不改Object反射或Fn.toString，不要求重编Rust来修改该JS配置。曾删WebAssembly使77汇总缺失，拒收后排除它及无需删的CSS，生产池38函数/11数据。当前Math/计数目标已使DLL双轮、CDP及默认SDK原样20/43/59/61 SHA匹配，其他稳定槽无新增变化；仍剩17/55/74，不代表完整标准API或业务交易通过。

quick exit0/11m36s，新DLL已同步默认SDK。八组入口回归覆盖主inline/defer/module/导航、同步嵌套、srcdoc/JSURL/HTTP/跨域/sandbox、异常/重入/退休owner/Page隔离与Worker排除；19项JS自检通过。当前Codex155只采Math/跨Realm原生引用，77目标是用户历史Chrome日志，未称重新跑整站oracle。使用与直接DLL JSON见[当前手册](../../Huaibao/MOLI_CONFIGURATION.md#page初始化脚本-addinitscript)，证据见入口报告（内部历史记录：`doc/reports/PAGE_INIT_SCRIPTS_20261020.md`）及兼容报告（内部历史记录：`doc/reports/PAGE_INIT_COMPAT_20261020.md`）。本轮未构建release/整套Cargo/WPT/性能基准；原有PageOptions和Huaibao接口未变，无需改其参数或更新Huaibao手册。

## 2026-10-20 / S177：固定Window裁减候选与已有前置脚本核查（限定核查，未生产接线）

用户选择按固定名单删除不常用成员，Window不足时复用真实原生atob引用，保持Worker/Rust不动。本轮在既有DLL一次性隔离页筛出38函数/13数据候选，均存在且可配置；旧996/978/18演示通过，真实删除7项数据并添加14个native引用，反射/toString未hook。候选名单只确认可删除，不表示业务无依赖。既有CDP文档启动注册实测覆盖主首脚本、HTTP子首脚本、嵌套JSURL回调；普通空iframe同步首次读取未生效，稍后生效，不能承诺全时机覆盖。

没有修改生产代码、公开PageOptions、Worker、DLL/EXE，也未构建；61源码SHA保持。[当前手册](../../Huaibao/MOLI_CONFIGURATION.md#page初始化脚本-addinitscript)补的是已有CDP命令接法及DLL无注册入口的边界，不新增假API。固定名单/能力损失及失败夹具更正见报告（内部历史记录：`doc/reports/WINDOW_COUNT_CANDIDATES_20261020.md`）、证据（内部历史记录：`doc/evidence/WINDOW_COUNT_CANDIDATES_20261020.json`）。20/43/59/61未因隔离演示变成原样通过；Starbucks seed、Codex oracle、release和所有iframe类型本轮未验。Huaibao入口未变，使用/更新文件无需改动。

## 2026-10-19 / S175：嵌套配置逐层示例（已验收：文档静态）

问题：S174只核顶层11参数与JSON语法，resources七子项、local对象数组/多正文类型等缺少独立例子。改动：AGENTS增加按解析器递归展开对象、数组元素、联合/互斥和条件依赖的规则与验收门槛；[当前配置手册](../../Huaibao/MOLI_CONFIGURATION.md#resources-逐项配置与示例)增加资源子字段、来源/目录/缓存、优先级/冲突和完整创建代码，[资源案例](../../Huaibao/examples/MOLI_RESOURCE_OPTIONS.json)含13项。其他固定嵌套userAgentData/brands/fullVersionList、fingerprint、memory、emulation补逐层说明与[7项案例](../../Huaibao/examples/MOLI_NESTED_OPTIONS.json)，开放profile与文件内部传输schema明确动态边界/完整分册入口。

影响：只完善规则、说明和例子；没有修改资源策略/运行时，也未增加第二套JS拦截。所有网络结果表述是按当前源码核对的预期；静态验收通过：7个实际schema、20项分支案例、19代码块、7路径依赖、170本地路径/11锚点；Huaibao24方法56例静态保持，61源码无变化。证据（内部历史记录：`doc/evidence/MOLI_NESTED_CONFIGURATION_DOCS_20261019.json`）明确本轮未构建/运行示例或网络场景。后续嵌套字段变更必须同次同步当前手册及对应更新记录，不能用一份大JSON代替逐项分支说明。

## 2026-10-19 / S174：固定使用手册与独立更新记录（已验收：文档静态）

问题：Page配置散落在Node README及日期报告，Huaibao总手册混有使用和更新历史。改动：新增MOLI_CONFIGURATION与固定示例JSON，明确Moli/Huaibao各自一份当前手册、一份独立更新记录；AGENTS加入同次维护字段/默认值/作用域/错误/例子及变更记录的规则，README和旧报告指向固定入口。canvasBackend的两值/缺省随机、Page继承、可拆卸feature及边界已补；CDP/DLL同一份options用法集中展示。下面迁入旧总手册中属于Moli的配置历史，按当时状态保留。

影响与迁移：运行时、ABI、DLL和用户profile不变；读当前用法改看固定手册，查原因/旧状态看独立更新文件，既有日期报告仍是证据。静态核对已完成：11参数字段、固定JSON、18代码块、255路径/37锚点及既有14示例保留通过；Huaibao24方法/56分册示例覆盖无缺项。未构建或启动浏览器，先前S172/S173实测不作为本轮重测；证据见文档拆分验收（内部历史记录：`doc/evidence/MOLI_CONFIGURATION_DOCS_20261019.json`）。Huaibao拆分详情见[其更新记录](HUAIBAO_UPDATES.md)。

## 2026-10-19 / S173：统一PageOptions输入（已验收）

问题是同一份CDP配置复制到DLL会被fingerprint.mode拒绝且相对路径基准不同。新增共享PageFingerprintOptions，原生完成资产读取、模式投影及基础ViewportSurface，删除helper的重复文件缓存/投影/仿真命令；示例显式baseDir，完整选项可复用。小单元1passed；quick首次内存不足，重试exit0/17m51s。新开发SDK下同对象5正例/8负例、视口/Worker/资源与无遗留通过；默认包Core已同步，不修改release或用户profile。见统一配置报告（内部历史记录：`doc/reports/PAGE_OPTIONS_UNIFIED_20261019.md`）。

## 2026-10-19 / S172：可拆卸Canvas图形后端（已验收）

问题为Page不能选择后端，现Canvas图形/文字/图片分路且路径入口与截图共享。新增独立可选tiny适配、Page显式/缺省原生随机及子Realm/Worker继承；原算法/截图入口保留。启用版quick E exit0/4m58s，Native及CLI创建/导航/隔离、原样17和已有Worker/CSS/Anchor回归通过；原样只17及允许的55波动，非19项全部对齐。初始空页漏参已补，Target保存选择；runtime_load按行数规则机械拆分并留重组SHA。关闭feature真实构建27m29s及运行通过，采集在统一输入前；最终默认SDK/Core/CLI及popup修正复测通过，总清单锁定61文件SHA。最终关闭组合、release/内存峰值未重验。详见实施报告（内部历史记录：`doc/reports/CANVAS_BACKENDS_20261019.md`）与PLAN/S-canvas-backends.md。

## 2026-10-19 / S158-S160：BarProp与Worker Navigator配置

S158来源及S159/S160分项限定已验收。S158将5闭合到toolbar/locationbar.visible缺失，72闭合到HC4/20和递归总数244/403；完整差集逐项原生来源已有证据，非同源猜测。S159补六个标准Window BarProp的原生对象/品牌/缓存/Realm、动态visible、Replaceable及Illegal构造，并修同步popup初始scope重复借isolate、profile/memory漏传；8组Codex同探针及popup隔离SAB正例通过，5原样双轮301字节SHA等Chrome。S160复用Window现有数字profile读取到Worker，76断言验证16类创建组合与快照/身份优先级，原样两端20/16一致。236 Worker/58表面及原样1/24/25/30/40/62/76保持通过。

影响原生Window安装/BarProp/auxiliary owner初始环境、共享Navigator背板；无JS hook或新Huaibao方法。72仍差143/144计数字节，完整接口未补；74/17/55后置，跨Page popup子iframe代理SOP旧限制单列，release/全Cargo/真实站点未验。详见来源（内部历史记录：`doc/reports/STARBUCKS_72_5_PROVENANCE_20261019.md`）、BarProp（内部历史记录：`doc/reports/BAR_PROP_REPAIR_20261019.md`）、Worker配置（内部历史记录：`doc/reports/WORKER_NAVIGATOR_PROFILE_20261019.md`）。

## 2026-10-19 / S157：40与1原生修复

**S157限定已验收。** 40在原生frame出生记录chrome.app资格，按LocalWindow保留/替换提交，避免读可变src或只按Document更换判断；保留chrome.loadTimes/csi及正确全局描述符。1在实际Anchor Composite声明补hrefTranslate DOMString反射，完整375成员以用户Chrome为目标；当前Codex缺此运行时特性，374成员及通用反射合同另验。超限resource_elements先原文分片，未改74调度或seed。最终quick exit0/4m28，17路径/375完整成员/58回归及原样C-D双轮1/40 SHA匹配；轮间仅55，相对S154稳定槽仅1/40变化。当前Codex未暴露hrefTranslate，历史启用特性的目标日志与实时共同合同分别记录，release/全Cargo/真实外站未验。详见报告（内部历史记录：`doc/reports/STARBUCKS_ANCHOR_CHROME_APP_20261019.md`）和阶段（内部历史记录：`PLAN/S-anchor-chrome-app.md`）。

## 2026-10-19 / S155：iframe差异来源只读核查

**分析限定已验收，产品未修改。** 新Codex155.0.8059.80同路径确认40第三路app应按出生方式区分：出生前src即JS URL的子Window无app，普通及后导航保留。74是一a成员枚举，12a href另绑62且7字节等Chrome。74当前缺失直接发生在window.xi由通往124321的wrapper被128873的wrapper覆盖后，实际未进入74；唯一名/真实Realm回放恢复9字节证明交付链影响，不能据此认定Moli时序无错或旧载荷已对齐。报告及证据（内部历史记录：`doc/reports/STARBUCKS_IFRAME_PATH_20261019.md`），后续需原样同条件调度对照。本阶段未构建/修原生/profile/seed。

## 2026-10-19 / S153-S154：Worker控制迁移与浏览器表面

S153限定已验收：普通Worker不公开huaibao，Window以原生workers.controlTimers控制自己拥有的Dedicated Worker；纯Rust消息+原生Promise、owner失效/终止/5秒预算及迟到取消有回归。最终quick exit0/3m41；8控制组、236断言/14Worker、17时钟、原样30字段/SHA均通过，详见Worker报告（内部历史记录：`doc/reports/STARBUCKS_WORKER_REPAIR_20261019.md`）与[接口手册](../../Huaibao/HUAIBAO_WORKERS.md)。72全量成员仍未闭合。

S154限定已验收：SAB使用V8 per-context/原生策略提交钩子，覆盖Window/iframe/Worker正反隔离和导航防残留；CSS实际成员迁到实例原生命名属性，复用真实样式读写/工厂，cssFloat由声明器保留不可构造；Navigator两字段按receiver Realm profile优先、缺失原始回退，0/null有效。最终quick exit0/4m36；58定向、236 Worker、8控制、17时钟、82既有profile通过，原样两轮24/25/30/76 SHA等Chrome且仅55波动。专项报告（内部历史记录：`doc/reports/STARBUCKS_PROFILE_SURFACE_20261019.md`）与清单（内部历史记录：`doc/evidence/PROFILE_SURFACE_VALIDATION_20261019.json`）锁定证据。旧SAB消费者夹具已迁并拆超限测试，仅23文件静态解析、未跑整套Cargo；release及真实业务未验收，72全量缺口仍保留。

## 2026-10-19 / S152：Starbucks Worker配置、WebGL与成员归属

**状态：进行中；已取得新Codex oracle和193项初版SUT断言，最终原生工厂/receiver Realm版本待构建回归。** 用户授权先修Worker。根因为独立Worker未交付Page已选profile、精度忽略参数，后续原样日志只剩maxAnisotropy null，追到扩展对象缺枚举常量。新增Dedicated/嵌套创建快照与异步加载保存，复用Arc/Realm slot；补整数精度、GL多类型错误标志、各向异性扩展原型/实例缓存，并按Chrome核实的接口receiver和对象创建Realm修原生回调。72仅修三操作/close归属及常量，仍有接口缺口，不凑总数。

影响：Worker本地/网络/module/嵌套创建及共享WebGL回调；Shared/Service不随连接Page继承profile。未新增公开Huaibao方法或配置字段，不需要改变扩展合同。详见报告（内部历史记录：`doc/reports/STARBUCKS_WORKER_REPAIR_20261019.md`）、进度（内部历史记录：`PLAN/S-starbucks-worker.md`）、新Codex Worker证据（内部历史记录：`doc/evidence/WORKER_CODEX_ORACLE_RECEIVER_20261019.json`）与跨Realm oracle（内部历史记录：`doc/evidence/WORKER_WEBGL_CROSS_REALM_ORACLE_20261019.json`）。初版构建通过不能替代最终改动，S153最终原JS30字段/SHA已验收（证据见报告末轮补记）；其他分项未实施，17/55仍暂缓。

本文件记录 Moli 修复、维护和性能改进；每次维护在同次改动中更新本文件，说明问题、根因、实际改动、影响范围、验证及未验证项。Huaibao 新增和变更的使用方法、参数与示例统一见 [Huaibao 扩展手册](../../Huaibao/HUAIBAO_CONTROLS.md)；同时影响两类内容时，两份文档都要同步。

## 2026-10-18 / S151：Starbucks日志采集与修复规划

**S151-I：按用户取舍修订，仍未实施。** 当前方案（内部历史记录：`doc/reports/STARBUCKS_REPAIR_PLAN.md`）取代H的“20必须原生/JS对齐0项”选型：20参考旧shapes_starbucks按完整描述符重建Math，不改Rust；17自绘制和55时间队列暂缓；24先核CSS属性表数量，不能混同style.length getter；43先迁移两个已确认内部入口并停止global安装，不保证消除全部31项差。只读参考外部envCode/旧站点实现，记录SHA和行号，借用WebGL整数/浮点精度分类而非搬JS回调。实际更改仅八份MD，暂无产品影响或新行为验收；原H保留为历史记录，S15195%与G阻塞状态不变。

**S151-H：19项实施方案核对，尚未实施。** 修补方案（内部历史记录：`doc/reports/STARBUCKS_REPAIR_PLAN.md`）逐项列出配置/原生Rust/测试脱敏JS及文件候选：3/57优先补本fixture数据，30补Worker的Arc profile交付和精度参数消费，1/24/25/76/61等按原生声明/隔离/真实实现修；5/55及其他部分项仍保留证据门槛。页面标准API JS hook计划0项；74改脱敏生成条件须重建同条件基线，不能将诊断VM替换交付为运行时修复。记录5×5场景碰撞、SAB Rust绑定待核、Highlight内嵌JS、真实ICE后端成本和共享配置影响；只改七份MD，不改Rust/脚本/profile/原seed，不构建或运行浏览器。S151仍95%，G的Codex oracle仍阻塞；方案文档检查不能替代行为验收。

**S151-G：静态历史关联已核，新Codex oracle阻塞。** 用户说明普通与Location.href iframe有暴露区别，未确认74归属；回查11-11 southwest_1chrome.txt第29行，旧9标注同形JavaScript URL缺chrome.app。现有原事件用子Window/对象/第三observable/向量引用将该读取关联当前40，详见专项报告（内部历史记录：`doc/reports/STARBUCKS_IFRAME_ORACLE_20261019.md`）和关联证据（内部历史记录：`doc/evidence/STARBUCKS_IFRAME_HISTORICAL_LINK_20261019.json`）。创建/导航谱系已补入长期方法；不将app缺失等同整个chrome缺失，不沿用旧编号，不把74回调实验当作所有Realm差异的解释。Codex仅页签元数据可读，页面执行多次超时，阻塞记录（内部历史记录：`doc/evidence/STARBUCKS_IFRAME_ORACLE_ATTEMPT_20261019.json`）没有版本或探针结果。仅文档/历史证据核查，无运行时/指纹改动、新SUT或新oracle行为验收。

**S151-F方法持久化：方法文档与交接入口已验收。** 用户要求新对话能够继续并在调查中持续更新。新增JS日志追踪与交接方法（内部历史记录：`doc/references/JS_LOG_PROVENANCE.md`），根AGENTS建立强制阅读入口，当前台账与域进度互链；记录版本/SHA、实际写入链、异步身份、三类确认状态、观察效应门槛及已验证/待验证的效率方法。解决方法分散在聊天与历史进度、容易误用旧编号或已撤回假设的问题；影响仅项目文档，不增加后台任务或新版自动适配能力，不改运行时。27个相对链接、根入口、seed SHA/工具门槛、阶段字段、七份MD体积/空白和父S151仍95%检查通过，git diff --check exit0；未运行浏览器或业务测试，不把文档验收当作新JS自动适配/运行时行为验收。

**20261019续查：19项来源已补齐，根因/补法部分项仍未闭合，整体阶段未验收。** 逐槽确认台账（内部历史记录：`doc/reports/STARBUCKS_DIFFERENCE_STATUS.md`）分别记录来源/根因/补法；来源19项均已确认。E阶段补证：5为Screen/Navigator/Window确切字段；43为Window字符串自有键数量；56为WebRTC ICE（同一EXE实测onicecandidate写入后仍undefined）；74为子Realm Anchor枚举哈希。脱敏random固定.5导致4次父Window回调名xi碰撞，仅改私有回调名唯一便只补出74（其他稳定槽不变），新载荷尚未匹配Chrome；不能据此改标准API或伪造ICE。详见E证据（内部历史记录：`doc/evidence/STARBUCKS_VM_E_FINDINGS_20261019.json`）。新增独立VM辅助脚本与证据摘要（内部历史记录：`doc/evidence/STARBUCKS_VM_FINDINGS_20261019.json`）：24仅替换CSS输入即精确匹配Chrome且5不变；40确认为五条对象路径成员名哈希/chrome.app；55为XHR完成信息；59/61为native函数计数，61严格成员C977/M997（22多/2少）；72确认为Worker而非HTMLAnchor。原始seed与10月14日历史样本SHA相同，其他旧JS注释仍只作线索。插桩只改变非目标源码自检65与波动55；目标SHA门槛通过。未改Rust/V8、原始seed或指纹，未构建/重采oracle/宣称业务通过。

**后续用户纠正后的状态：生产链深化进行中，不能沿用先前邻近窗口标签作根因。** 赋值链报告（内部历史记录：`doc/reports/STARBUCKS_ASSIGNMENT_TRACE_20261018.md`）和新证据（内部历史记录：`doc/evidence/STARBUCKS_ASSIGNMENT_TRACE_20261018.json`）确认17为261112字节Canvas RGBA输入（41837字节与Chrome不同，当前shape表无对应大矩形）、3的40点中38点配置已吻合/两个键缺失、30为Worker WebGL默认值且Worker创建链未交付profile。两侧WebGL原型串6744字符/442项完全相同；不把参数差异混为此段原型顺序问题。

- 25/76共同指向非隔离页面SAB暴露；57的配置allowedFeatures本身比Chrome多unload；HTMLAnchor成员链缺hrefTranslate；Math顺序、CSS生成串及反射成员数量都有新具体输入。原基线56/74无写回；E阶段已区分RTC handler/ICE能力缺口与脱敏iframe回调碰撞；59/61生产标量已补来源，成员/计数域状态以新台账为准。先分配置数据覆盖、Worker交付与声明形状再实施；未改运行时、指纹文件或fixture，未构建/重采oracle。

**前轮限定状态：接线和采集已验收；追加的完整来源调查/规划尚未验收，运行时修复未实施。** 原测试依赖缺失的puppeteer-core、混用ESM/CommonJS、引用不存在的子目录profile；仅修复测试接线，复用已有轻量Cdp及原生Page/资源配置，不改Rust/V8或构建产物。

- 逐槽报告与后续P0-P5规划（内部历史记录：`doc/reports/STARBUCKS_LOG_AUDIT_20261018.md`）、比较证据（内部历史记录：`doc/evidence/STARBUCKS_LOG_DIFF_20261018.json`）：精确复现截图19槽，58项导出值相同。5份独立汇总除55外76项类型/引用/载荷哈希均相同；55长度65/70/71，单列语义及时间线。
- 完整导出254411/1390435两类日志约335.53MiB，其余轮次只导77项摘要；56/74原生为空对象、payload undefined，原WeakSet导出器的Circular表示重复引用。两个脚本语法及helper10断言、实际Moli采样通过，自有服务清理。
- 原服务9223复测中断，原因未定；自有9237补三轮exit0。Chrome为用户历史日志，未采当前Codex oracle、未验真实业务或余额接口；内部host函数暴露、WebGL profile消费、Math/CSS枚举等为已发现线索，不能宣称19项根因或运行时修复完成。

## 2026-10-18 / S150：外部fingerprint配置转交

**状态：外部适配、当前Moli fixture与文档限定范围已验收。** 用户moli-once.js传入mode=full/name/cap/file，但原createConfiguredPage未接收/转交fingerprint；池版也遗漏。现有CDP只接受name/cap/profile，不能直接发送file/mode。

- 两入口改用同目录moli-page.cjs：file异步加载并转原生profile；支持inline、full/emulation-only，错误明确拒绝。单文件版本缓存合并20个并发读取为1次，元数据变化后重读、失败可修正重试；不注入页面JS，不修改Rust/DLL。
- 用户原_main155.json在独立Moli真实读到hc20/dm16/zh-CN/screen1920x1080，顶层UA仍优先；inline另一Page及partial模式独立；非法profile拒绝后owner仍运行。证据7组指纹回归（内部历史记录：`doc/evidence/FINGERPRINT_FORWARDING_20261018.json`），资源7组（内部历史记录：`doc/evidence/EXTERNAL_RESOURCE_POLICY_POOL_20261018.json`）。
- 池7组回归（内部历史记录：`doc/evidence/BROWSER_POOL_FINGERPRINT_20261018.json`）通过；四脚本语法、三外部源SHA、文档链接/diff核对通过，未重新构建或替换Core。
- 复制外部入口时必须同时保留moli-page.cjs；已运行的后台加载了旧helper，需stop/start。单次版原有fingerprint配置已保留，池版未配置默认fingerprint，需在PAGE_OPTIONS或pool.run选项提供。
- UA/UAData/堆上限按顶层配置，TLS套件按emulation；profile中的旧身份字段不能覆盖这些。未逐项比较全部Canvas/WebGL字段，未验release产物或Starbucks完整业务。

## 2026-10-18 / S148：dev池导航并发与DLL owner队列区分

**状态：dev网络/导航并发及文档限定范围已验收。** DLL单engine普通命令串行不能套用到dev/CDP；当前moli.js的_pump不await前任务完成，CDP pending wait通过spawn_local交付完成。

- 不修改产品实现，直接用当前真实BrowserPool与独立Moli创建50任务；本地HTTP fixture必须先收到全部50个请求头才响应任何请求，以排除整页串行等待。
- 原始证据（内部历史记录：`doc/evidence/DEV_CONCURRENCY_20261018.json`）：headersBeforeFirstResponse=50、maximumConcurrentHttp=50、succeeded=50、passed=true；本地任务批次1312ms，不是外站性能保证。
- 结论限于50路网络/导航确实重叠；初始会话预热顺序创建、协议调度和CPU执行仍有各自调度规则。“50并发槽”不是50 OS线程，不证明50页面JS同时占50核。
- 证据记录采集时间、真实源码和EXE SHA、逐请求时间、最终状态及Moli版本；自建服务已关闭，用户9223/9334未操作；未编译、未改DLL、未做CPU/长期吞吐测试或浏览器oracle对照。

## 2026-10-18 / S147：跨次运行复用的常驻会话池

**状态：常驻池、独立Moli fixture及文档限定范围已验收。** 外部moli.js原来每任务重新connect，Array.from回调未return任务Promise；早期进程内池CLI结束即close，也不满足用户“下次独立运行仍复用”的要求。

- 最终结构：一个Moli服务、一个共享Browser/CDP连接、默认50个预热的独立Context/Page槽；后台Node拥有池，客户端运行结束只退出客户端。1个Browser连接+50会话不能称为50个Browser。
- 隔离：固定slotId保留，任务后关闭整个Context/Page再补空白会话，因此TID/Context ID递增；TID编号不是同时存活实例数。不会按任务关闭共享Browser。原生资源配置保持Rust入口，用户allow/local/代理/profile开关保留，title结果await后交付。
- 操作：node moli.js普通运行；status查看；20调整并执行20任务；start 50仅预热；stop显式清理池但不结束Moli。跨进程仅提交URL/完整PageOptions，不远程eval任意Node函数；绑定回环地址、Bearer认证及1MiB JSON限制。
- 证据：常驻池最终7组（内部历史记录：`doc/evidence/BROWSER_POOL_20261018.json`）、资源回归7组（内部历史记录：`doc/evidence/EXTERNAL_RESOURCE_POLICY_POOL_20261018.json`）、用户池只读状态（内部历史记录：`doc/evidence/BROWSER_POOL_LIVE_STATUS_20261018.json`）、完整运行与接口（内部历史记录：`doc/reports/BROWSER_POOL_20261018.md`）。两个独立任务客户端复用同后台PID与槽ID；Cookie/localStorage为空；真实50原生会话驻留、3->50->2扩缩容；非法访问/配置拒绝；stop后Moli仍200且只保留原default目标。
- 边界：当前50空白会话预热已实测，未做50真实站点业务并发CPU/RSS长稳态；不把预热当性能保证。未修同服务多Browser连接卡住的原生根因；未改Core、编译或替换release。修改后台业务函数后需stop/start，数据选项随任务传递。

## 2026-10-18 / S146：外部Puppeteer脚本使用原生资源策略

**状态：外部脚本与独立Moli fixture限定范围已验收。** 用户的外部moli.js把blockUrls/blockTypes/local在Fetch.requestPaused中重复实现，未调用现有原生入口，覆盖面依赖暂停路径和会话；仅看到Network条目或分支日志不能证明联网/回填成功。不能把“打开第二CDP前端”直接认定为换了Page。

- 修改范围：外部moli.js删去JS匹配、读盘、终态去重及Fetch命令，改为Network.enable后调用Network.setPageResourceOptions({resources,baseDir:__dirname})；Rust校验/读文件/执行规则。保留其blockTypes与local注释开关；基础脚本与query脚本样例使用各自文件，避免同一通配规则覆盖不同正文。
- 生命周期：保持原连接/Context/Page供第二前端连接；Ctrl+C清理自建Context并断开，导航超时明确告警但保留现场，服务断连失败退出，不关闭外部Moli服务。规则限定Page，原owner Network会话须保持启用；不是跨Page或owner断连后永久生效的全局设置。
- 验证：node scripts/external-resource-policy-regression.cjs退出0、10组；基线app-assets/style/local实际GET为1/1/2，安装后首次导航、第二前端启用/禁用Network及断连后三次刷新，只有/page共4次GET，资源均0，两个不同中文本地正文分别正确执行；配置失败清理与owner继续evaluate42通过。信号/超时/断连清理另用生产run函数mock验证。
- 证据：原始JSON及产物SHA（内部历史记录：`doc/evidence/EXTERNAL_RESOURCE_POLICY_20261018.json`）、S146进度（内部历史记录：`PLAN/S-external-resource-policy.md`）。独立被测Moli EXE，未启动本机Chrome；本轮不编译或替换DLL。
- 未验：Starbucks完整业务、原DevTools界面人工刷新及原始进程崩溃根因、release/其他平台；以上fixture结果不代表这些项目通过。Network显示blocked条目并不等于访问上游，需看失败原因或服务器计数。

阶段状态以 [EXECUTION_PLAN.md](../../PLAN/EXECUTION_PLAN.md) 为准。这里从已有证据的 S125/S126 开始整理，不补造更早的维护历史；历史构建哈希、原始日志和浏览器样本保留在各专项报告。已验收只代表列出的范围，不表示整个 Web 平台或全部真实站点一致。

## 2026-10-17 / S141：默认wreq传输套件切换到Chrome154

**状态：dev quick构建成功；live CDP验收待使用新服务进程完成。** `Chrome154` 已在浏览器套件枚举、wreq profile映射和外部套件schema中可用；本次将隐式wreq和默认CDP/HTTP身份从 `Chrome145` 切换为 `Chrome154`。显式 `chrome_145` 及用户显式UA/UAData/emulation仍保留。你提供的Puppeteer脚本只把这些值放进options对象，没有发送CDP命令；已补上 `Emulation.setHuaibaoPageOptions`。默认断言和当前手册同步更新。发布包未重编/替换；须用新quick-dev进程重启后才能做live CDP复核，不宣称现场Chrome对齐。

## 2026-10-17 / S142：根目录cdp.mjs加载browser-profile套件

**状态：脚本与profile结构已验收。** 根目录`browser-profile.json`确认是Moli schemaVersion 1、base `chrome_154` 的TLS/HTTP2传输套件；`cdp.mjs`现在创建专属BrowserContext，并在页面创建后真实发送`Emulation.setHuaibaoPageOptions`，传入该文件绝对路径、154 UA/UAData和内存配置。换套件只需替换`browser-profile.json`或修改脚本顶部`TRANSPORT_PROFILE`；已有Page不热切换，必须用新Page。当前9223用户quick-dev进程未被脚本强制重启，使用前需要用户自行重启到最新EXE/DLL。

本次同步增加`acceptLanguage`，当前`cdp.mjs`默认传入`zh-CN,zh;q=0.9`；旧DLL不支持该字段，必须使用本轮重新编译的dev/release DLL。该字段同时更新网络Accept-Language和Navigator语言快照，不改变TLS套件。

## 2026-10-17 / S140：受校验外部套件及Chrome154

**状态：当前dev原生合同已限定验收，默认SDK已同步。** 发布版wreq-util0.2.0仅到149，不能只改版本字符串获得154。固定util5715529/wreqcd76bcd/三TLS609f955，启用Windows native符号隔离与154真实签名GREASE/MLDSA/Trust Anchor。默认根证书改为Chromium Root Store，显式CA入口及证书验证保留。Page独立emulation支持严格外部文件，Rust按资产代际限长读取、校验13TLS/9H2字段并冻结，常规Client按完整内容隔离并限64组FIFO；UA保持独立，Node/dev仅传参，协议文件准备在actor外完成。

真实验收暴露并修复两处：Windows重复SSL符号，采用最小兼容上游prefix修复；纯TLS1.3列表触发legacy parser错误及旧expect abort，改为受限内部解析适配并验证线上无额外cipher，Client统一按需创建、错误沿请求Result返回。三轮quick原始日志及首崩溃不覆盖，最终增量quick1m23成功。当前Core20/20（46实际HTTP、13源及73文件负例）、dev7组/74断言、旧配置83/Node75/网络20全部通过，peet内置154/外部154两次h2成功；证书验证失败后Page仍可evaluate42并正常退出。默认SDK/Core SHA58fd8d86…相同。完整例子、参数和边界见[手册](../../Huaibao/EXTERNAL_EMULATION.md)，原始证据与失败/未验项见报告（内部历史记录：`doc/reports/EXTERNAL_EMULATION_20261017.md`）。未跑Rust unit、实时Chrome、release、64组真实淘汰/会话恢复及长时性能；CA探针是实际握手拒绝，不冒称强制client-build错误注入。旧identity/host-resolve构造边界不扩大，本轮不清缓存或替换release。

## 2026-10-17 / S138：Page原生Chrome传输套件选择

**状态：当前dev Page选择合同已验收。** 旧请求层固定Chrome145，依赖实际有40种最高148，用户无法按Page选择。新增独立顶层emulation，通过现有原生身份快照/Request传到真实wreq；同transport按套件分池，不根据UA推断、不覆盖用户请求头，工厂/重定向保留选择。Node及dev quick共同传参，release核心无CDP依赖。本次沿用户明确选择将项目Rust pin同步1.99.1，wreq依赖仍锁原版本；旧缓存随后按S139清理。

quick Rust1.99.1成功11m01s、真实ClientHello18/18（40接受/17拒绝）、旧Node75/配置83/网络20组通过；dev两个Context原子拒绝通过。Moli实际请求peet100/145均h2，JA4与H2 SETTINGS不同，原始数据独立留证；默认dev Core已同步。iframe例仅验TLS请求继承，故意alert后timeout不算加载成功；会话恢复/完整H2兼容与现场Chrome未验。原始失败和完整限制见报告（内部历史记录：`doc/reports/PAGE_EMULATION_20261017.md`）。后续外部配置只能覆盖后端已有能力，cyCronet152也需要Chromium/BoringSSL补丁，暂不切换网络栈；完整接口/升级说明见[手册](../../Huaibao/PAGE_EMULATION.md)。

## 2026-10-17 / S139：旧Rust缓存与release清理

**状态：已证明归属清单及全部release生成目录已验收。** 用户要求Rust1.99.1构建完成后清旧缓存，因新旧编译器在同一quick-dev目录并存，不能按随机hash/日期或cargo clean整体删。用真实fingerprint数字和增量RSIC头识别1.96.1/1.99.1，再保护新图依赖、校验绝对路径/reparse与无构建进程，按具体清单用PowerShell原生删除。

删除14,028目标、97,826文件，失败/清单残留0；逻辑102.913GB，实际D盘增加90.706GB（84.48GiB），不混同磁盘量与RSS。target/release和bindings/node/release已删除，新790指纹/3132保护路径与EXE/DLL SHA完整，dev C++Node绑定、源码、Rust安装和Cargo registry保留。55项/36文件约467MiB无法证明归属的PDB/对象/诊断元数据保留并列清单，不宣称它们已删。阶段（内部历史记录：`PLAN/S-old-rust-cache.md`）、原始结果（内部历史记录：`doc/evidence/RUST_CACHE_CLEANUP_20261017_RESULT.json`）可复核。

清理完成后，另一个用户cmd在本地05:14:01新启动release构建，target/release已重新生成；这批1.99.1新数据未再删除或测试。Root复核区分“清理结束时不存在”与“后续重建”，不把新目录再当旧缓存清除。

## 2026-10-17 / S137：Huaibao逐方法手册与可执行示例

**状态：文档与当前dev本地示例已验收。** 用户指出原手册只给分组片段、不够逐方法使用，根因是组合流程替代了逐项说明，且缺少从实际源码入口核覆盖的检查。现按实际23个原生方法、2个Node独有消费入口及3个请求决策别名拆分五册，逐项给参数默认/同步异步返回/错误/预期/双端完整例子；公共启动器与总索引独立，纠正旧dev/release同步表述。

新增覆盖器直接核Rust/SDK入口，新例子运行器直接提取手册标记代码，用现有dev Core和本地fixture隔离运行。静态23方法/54例/0缺失、真实54/54通过并逐项核对返回值；公共启动程序exit0，106个相对链接与31个锚点通过，修正3个辅助案例缺少锚点。影响范围仅文档和两个示例工具，不编译、不改Rust/SDK、不访问外部网站。证据与版本限制见报告（内部历史记录：`doc/reports/HUAIBAO_MANUAL_20261017.md`）、[总手册](../../Huaibao/HUAIBAO_CONTROLS.md)。示例通过不等于完整WebAPI/实时浏览器/release验收。

## 2026-10-17 / S136：MouseEvent小数外露的根因修复

**状态：原生与Moli限定合同已验收；实时oracle阻塞。** 用户提供生成后实际mousemove长小数、普通输入两端整数的截图。此前只看IDL double/允许fractional就解释为设备采样缺失，漏核具体Chromium getter；源头是Moli把raw backing直接公开，S135派发探针还把f32原值当正确公开口径。

修共享原生screen/client/page/x/y的Mouse floor，Pointer常规raw及click/auxclick/contextmenu整数分支；offset按品牌独立round/raw，page/offset保留先raw计算后投影。几何/命中/ghost数学数据不改，不用JS取整/格式化掩盖，不改变原型/receiver/标准派发。另补必须await移动Promise后resume的说明，时钟事务保护及Date/high-res语义不改。证据/旧失败与实时oracle/release边界见专项报告（内部历史记录：`doc/reports/MOUSE_COORDINATES_20261017.md`）、计划（内部历史记录：`PLAN/S-mouse-coordinate.md`）。

实际旧12类4PASS/8FAIL，新14/14；同族movement long遗漏追加专用ToInt32，Pointer一律保留小数的错误也避免。quick两轮均成功（3m32/3m23），ghost11/事件16/几何7/Node75/clock17/time36全过；原样WPT28文件115子测仍112PASS/1plain-aFAIL/2延期SVG TIMEOUT，无新增失败。默认devCore已同步并smoke；release/AppLocal未改。未扩offset派发后缓存/完整绘制，官方源码/用户截图不等于实时Codex oracle。

## 2026-10-17 / S135：ghost-cursor式原生和独立JS轨迹

**状态：原生与独立JS限定合同已验收；实时浏览器oracle/预览仍阻塞。** 原input只能执行传入点列，用户要求Rust内部生成，同时有Node/浏览器可用的独立JS文件。新增huaibao.input.generatePath/mouseMoveTo，前者纯生成，后者直接复用Rust输入/时钟队列；Node包装只传端点/参数。独立ESM只返回点列，不改标准Web API或派发事件。固定seed与精确端点、单调时间/预算跨语言合同已验证；上游嵌套积分改固定12点以保持O(N)，零距离和负坐标有边界修正。上游许可原文保留，无新增依赖，不引入Puppeteer/Python/模型。

两原生源码、独立JS/自检/demo、SDK与集成回归按文件并行；旧S134基线保留。quick重试5m34s、两Node环境Core各11/11（12向量4130点最大误差约5.69e-14）、独立JS标准Node12/12及旧16事件/7几何/Node75/clock17/time36/300+300+50全过，默认dev包已同步。PATH Node VM缺失的3项单列SKIP，首编译和自检错误前提保留。参数/返回/错误见[扩展手册](../../Huaibao/HUAIBAO_CONTROLS.md)，来源/证据及限制见报告（内部历史记录：`doc/reports/GHOST_PATH_20261017.md`）。human_mouse与HumanMoveMouse待定；release/其他平台/真实浏览器未验，不以Moli/Node通过替代实时oracle。

## 2026-10-16 / S134：click、mousemove与键盘原生事件

**状态：2026-10-17原生与Moli限定合同已验收；完整WPT和实时oracle尚未验收。** 用户两图均左Moli右浏览器，要求click、mousemove及键盘实际测试。旧共享工厂click类型错误，普通输入view/来源/位移/滚动坐标缺失；iframe还有事件创建Realm、尺寸和按下Document释放路由问题。现共享Rust/V8工厂、私有状态和命中链修复，标准构造/dispatchEvent保持untrusted，不以JS shim或改原型掩盖。

旧“首几何树永久复用”也会漏新增/导航iframe和DOM/CSS变化；现按实际输入代际变脏才重建唯一树，无paint capture。clean20次移动真实布局计数2→2，未补完整重绘。第四quick4m36s、事件16/16、几何7/7、Node75、clock17、time36、ancestor9及300mouse+300pointer+50timer通过，Node默认dev包已同步并HTTP实测。原样28文件115子测112PASS/1FAIL/2SVG TIMEOUT；用户明确范围HTML/iframe为112/113，唯一plain-a送键命令时序仍FAIL，不能称全过。SVG按用户要求后续，原始失败保留。39文件无租约交集、最大有效1422行；报告与限制（内部历史记录：`doc/reports/INPUT_EVENTS_20261016.md`）、阶段（内部历史记录：`PLAN/S-input-events.md`）。Codex实时oracle、动态父frame变换与release/其他平台/长时性能未验；本轮不重编release，不替换AppLocal EXE。

## 2026-10-16 / S133：Location.ancestorOrigins类型和多级祖先

**状态：原生与Moli限定合同已验收；实时浏览器oracle阻塞。** 用户截图中Moli返回Array，顶层及iframe均为空；源码AncestorOrigins分支直接创建空Array，没有读取原生Document祖先。

修复使用现有原生DOMStringList工厂与品牌，维护父→顶层真实origin、about:blank继承及opaque序列化；按Document出生与导航开始快照处理referrerpolicy，保持SOP、合法/非法receiver与旧Location失活行为，CSP真实ancestor校验不改。原生实现与WPT专项工具不同文件并行。

旧Core独立9类全失败；同冻结归档/runner/本地fixture代理原样WPT从37FAIL到37PASS，5harness正常、0超时/NOTRUN/infra。首轮36/37揭出更深根因：后代iframe没有继承父Document已提交sandbox；现共享policy与registry统一合并限制，后代自身origin也实测opaque，未在getter给列表补null。

最终quick3m38s、Core9/9、WPT所选五文件37/37、Node75、clock17及time36均exit0，dev默认包已同步并实测。19源码与工具/资料共24文件无域交集、最大有效1229行；原型/类型/合法非法receiver、跨Realm、旧引用、导航快照及IDB品牌均覆盖。完整报告及限制（内部历史记录：`doc/reports/ANCESTOR_ORIGINS_20261016.md`）、S133（内部历史记录：`PLAN/S-ancestor-origins.md`）保留失败与最终证据。4个Rust unit仅源码未运行；实时Codex浏览器oracle、release、非Windows、长时及并发性能未测，未宣称全量WPT或全面浏览器对齐。本轮不新增huaibao接口、不改用户AppLocal安装EXE、不重编release。

## 2026-10-16 / S131：独立 Page UA、UAData 与堆上限配置

**状态：新quick与限定配置合同已验收；本轮不重编release。**

- 问题与根因：UA、UAData 及 performance/console.memory 可见堆上限原先由指纹 profile 决定，与每 Page 独立环境输入混在一起；只改 Node 参数而保留原生 profile 读者，会形成多个决定来源。用户明确要求三者与 proxy 同级。
- 改进目标：`newPage({proxy,userAgent,userAgentData,memory,resources,fingerprint})` 统一由 Rust 校验；UA/Client Hints 与原生 NavigatorUAData 共用独立输入，MemoryInfo 从所属 Realm 配置读取。旧 profile 的三类字段不再读取，不自动提取或兜底；navigator.deviceMemory、语言、Canvas/WebGL 等 profile 能力保留。
- 调用方迁移：Node 沿既有 JSON ABI 透传，更新类型和示例；并发 importer 从 quick 根传这三个字段。既有真实 Core fixtures 改为顶层配置并保留冲突 profile，证明独立归属；console 新结果使用独立 PAGE_OPTIONS 文件名，避免覆盖 S126 历史样本。没有为几个字段重编 NAPI、没有直接改生成 release 包。
- 参数与使用：UAData 至少 brands/mobile/platform，须配非空 UA，高熵字段可选；memory.jsHeapSizeLimit 为正安全整数字节。完整示例、返回和拒绝条件见 [Node 手册](../../bindings/node/README.md) 与 [Huaibao 手册](../../Huaibao/HUAIBAO_CONTROLS.md)。memory 仅浏览器可见限制，used/total 真实，不放大 V8 实际堆；默认wreq Chrome154 TLS/H2 不随 UA 自动变化。
- 验证：quick4m05s+协议增量1m04s；Core/dev115、Node75、资产21、profile82、资源14组、导航12组及console-memory通过，已同步dev默认包。HTTP UA/低熵CH、JS高熵读取、跨Realm、冲突profile与动态memory均有真实样本；51文件无域租约交集、最大有效1410。完整报告（内部历史记录：`doc/reports/PAGE_OPTIONS_20261016.md`）。
- 未验证及限制：release DLL保持旧SHA、未接受新字段；未重跑50并发RSS/CPU、非Windows或本轮真实站点人工界面。完整Response审计仍17/19，既有async/module缺口如实保留，不计入本范围完成。高熵请求头全部站点协商与浏览器全面对齐未宣称通过。
- 进度：S131 主计划（内部历史记录：`PLAN/S-page-options.md`）、SDK 域记录（内部历史记录：`PLAN/S-page-options-sdk.md`）。S130 async/module DevTools 缺口仍为独立未开始范围，本轮不混入修复结论。

## 2026-10-16 / S132：performance.now单调原点与精度

**状态：原生及Moli合同已验收，Codex浏览器实时对照阻塞，S132整体90%。**

- 根因：原Window/Worker先做Unix epoch浮点相减，再floor到0.1ms，丢失部分精度且隔离页面仍无5µs路径。长尾不是更多有效计时位数，不能靠随机补数修复。
- 改动：按[Chromium算法](https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/core/timing/time_clamper.cc)记录Realm真实单调µs出生原点，当前时刻与原点分别固定桶阈值收敛后转double相减；100/5µs由原生隔离策略决定。私有BigInt与capability缓存保持标准原型/构造/receiver/公开own键；统一事件、clock.state、marks及rAF读者。IdleDeadline先求duration再收敛，避免预算扩大。
- 推进与验证：没有改TimerScheduler、PageClock调度State/暂停/预算/Worker屏障。quick4m23s；时间36、clock17、Node75、配置115、输入300 mouse/300 pointer/50 timer通过，窄Rust五轮各12/12。Date推进10000ms、100ms interval100次；可见performance差10000.005ms是5µs桶误差。事件与同刻now误差0，dev默认包已同步。
- 维护证据与限制：完整报告（内部历史记录：`doc/reports/PERFORMANCE_CLOCK_20261016.md`）保留旧反例、类型修正及测试边界纠正、原始结果和哈希。新Codex浏览器样本不可采集，相关子项阻塞；release/非Windows、长时及并发CPU/RSS未测，不能宣称全面浏览器对齐或性能收益。补充验证exe/pdb的精确清理被自动审批拒绝，约4MB临时文件保留，旧历史资产未清。

## 2026-10-16 / S129：DevTools导航等待环与Normal/Defer响应续传

**状态：S129限定范围已验收；完整Script模式尚未完成。** 用户已在首轮修复EXE的原bundled DevTools确认“页面已加载，Network有请求”。最终整合EXE的Normal/Defer、正文及关闭回归通过；async/module暂停缺口明确登记S130未开始（内部历史记录：`PLAN/S-script-fetch-gate.md`），未过滤失败用例。

- 问题与根因：代理有流量，主响应及189337字节正文已收到，但Response规则最终未命中的主文档在共享actor等待renderer Stage，经典脚本又需要同actor交付Fetch暂停，形成等待环。真实前端启用Fetch.enable；其具体参数未录取，精确URL组合来自独立可复现fixture。
- 修复：未匹配Response暂停的主文档复用既有streaming-response后台任务、DocumentCommit与唯一claim。CDP无请求改写的continueRequest也释放现Response暂停。Normal/Defer保存真实响应后交原native continuation，原Document弱journal避免引用环；响应回填省略body复用原正文，不额外复制大正文或在actor读盘。标准JS原型与huaibao公开接口不变。
- 维护：超限fetch_support、Fetch state及owner按职责拆分，入口约30行；修复机械拆分的cfg属性/原父模块可见性，100项属性核对，清除本轮新增导入和死helper警告。37个实际源码/脚本文件最大保守有效行1165，没有跨子域文件重叠。
- 验证：最终quick exit0，3分20秒；导航12、Request资源14组、Node SDK75及默认dev包调用通过。**默认完整Response审计exit1，19例17过2失败**：保留async/module失败，不能称全部Script支持。Normal/Defer的暂停/继续/回填/取消、原字节、取流限制、重定向、Request→Response、关闭与替换均实际运行。
- release：本次CDP actor不在发布DLL调用链，独立broker control队列在导航等待期间仍消费操作。现有release DLL网络20类全部通过，SHA804a2ee...保持；未重编release，不能当作最终新源码的发布验收。资源屏蔽/local与huaibao请求接管仍是Rust层，和DevTools的CDP响应暂停分开。
- 产物：最终EXE SHA f954f782...，dev Core与包装副本SHA955956e4...相同；9223正常服务PID30292，代理127.0.0.1:7897，不开trace，避免重复启动占端口。最终索引（内部历史记录：`doc/evidence/DEVTOOLS_FETCH_20261016_FINAL.json`）记录所有命令/产物SHA/回归及未验收项，报告（内部历史记录：`doc/reports/DEVTOOLS_FETCH_20261016.md`）保留修前/中间/最终证据及S129进度（内部历史记录：`PLAN/S-devtools-frontend.md`）。
- 边界：4个native窄断言未单独运行；未重开renderer单元测试图，旧14个incremental目录未增删。未做最终整合包原界面重复人工验收、headers-only脚本流式时序、全部认证缓冲路径或其他平台；Codex拒绝devtools协议，未绕过或连接本机Chrome，不宣称浏览器oracle全对齐。首轮人工前端证据与最终后端回归分别记录。

## 2026-10-16 / S128：构建缓存积累与无效失效修复

**状态：无效环境监听修复及21项合同已验收；未删除旧缓存、未验证修后全工程全部Fresh。**

- 实测：`target/quick-dev/incremental/moli_renderer_v8-*`共14目录，逻辑33.383GiB，文件ID去重29.684GiB；后者仍不是NTFS簇/压缩后的精确物理分配。6个`working`会话逻辑6.499GiB，含硬链接，不能把它当作必能释放的空间。S127独立测试新生成两目录共2.554GiB。
- 原因：既有不同profile/features/上游依赖构建图，也有真实无效失效。保护检查记录539个Fresh后，因`PROFILE changed`及`VCINSTALLDIR changed`触发重编，已终止本次进程树。BAT占用Cargo定义的PROFILE；四个guard又错误监听Cargo提供变量。`rerun-if-env-changed`观察调用者环境，[官方说明](https://doc.rust-lang.org/cargo/reference/build-scripts.html#rerun-if-env-changed)明确不适用于Cargo给build.rs设置的变量。
- 修复：BAT内部变量改为MOLI_BUILD_PROFILE；CLI、embed、page-types、renderer四guard只监听实际输入文件，不再监听PROFILE/CARGO_CFG/CARGO_FEATURE。release所有断言、exports.def监听及MSVC导出限制保持。VS编译环境变化的第三方native检查保留，后续完整测试沿用同一VS环境。
- 验证：既有`build-profile.test.mjs`增加直接include生产guard的无依赖Cargo fixture。修前4组因外部PROFILE变化错误重编而失败；修后21项全部通过，验证第二次缓存fresh=true、真正release/feature变化仍重新检查并拒绝开发能力，原发布目录和导出合同也通过。没有为验证几行脚本重编完整renderer。
- 成本约束：小验证优先复用Core/EXE或真实模块harness，禁止随意增加重型测试构建图；[Cargo测试强制unwind](https://doc.rust-lang.org/cargo/reference/profiles.html#panic)，即使profile名称相同也不能共用生产abort产物。保留日常增量，不改产品panic策略，不把不同配置的缓存强行合并。
- 证据：缓存盘点与修复索引（内部历史记录：`doc/evidence/BUILD_CACHE_20261016.json`）、保护检查（内部历史记录：`doc/evidence/BUILD_CACHE_20261016_WARM.json`）、21项合同（内部历史记录：`doc/evidence/BUILD_CACHE_20261016_GUARDS.log`）。现有dev/release EXE/Core哈希与S127一致，本轮没有更新运行库。
- 边界：修后全工程连续构建的全部Fresh未验证；修改build.rs后的首次正式构建会有必要失效，不能承诺所有旧配置变成一套缓存。旧大目录未清理，本次不宣称已回收空间；清理应另按明确路径清单和当前构建核对，不能自动cargo clean。

## 2026-10-16 / S127：长期文档与 dev EXE 导航诊断

**状态：已验收，范围为下列导航生命周期修复与长期文档；边界见本条末尾。**

- 需求：建立扩展和维护两份长期文档，要求每次同步；用户报告 dev EXE 经代理访问 Starbucks/TI 都停在空文档，DevTools 无请求条目，代理却看到流量。
- 当前事实：同 EXE、同代理直接 Page 连接可加载两站；本地慢响应在导航早回后断开再连，稳定复现 Runtime.enable 超时，TI 真实代理也复现15秒超时。响应已到，但导航仍持有被撤销的调试 Session owner，导致存活 Target 的提交失去目标归属。原截图的全部前端命令序列没有录包，不能声称所有空白现象只有这一个原因。
- 文档改动：复用 Huaibao 总手册，补完整入口索引、示例、参数/返回/错误与更新记录；纠正事件专项中把 S126 已实现能力仍写成待实现的旧表述；项目规则要求扩展和维护在同次改动中更新对应手册。
- 源码改进：只有已获准的导航冻结精确 Context/Target，原附加存活时使用其设置，撤销后继续定位同一目标；普通命令仍拒绝失效会话，保留取消、替换及关闭校验。同步导航等待关联；超限导航文件按职责拆为四个片段，未扩大内部可见性。此改动在 dev 协议实现中，不恢复 release 的 CDP，也不改变标准 JS API。
- 验证：`build-windows.bat quick` 成功（3分08秒）；新 EXE 的初始化顺序、断连重连、第二前端、替换/关闭后旧响应窗口及流式正文未结束时的目标查询，共12组通过。经原代理的 Starbucks/TI 重连后分别有24/37个script、21/11个body子元素，观察到27/42条后续资源响应，避免把doctype和空html当成正常内容；Node标准回归75/0、资源暂停/续传14组通过。开发Node包的Core副本已同步；最终证据索引（内部历史记录：`doc/evidence/DEV_NAVIGATION_20261016_FINAL.json`）记录命令、哈希和独立单元状态，修前失败样本另外保留。
- 边界：没有原截图前端的完整命令录包；只验本次可复现根因。Starbucks本轮样本为interactive、title仍为空，不能当作完整业务脚本/交互通过。Codex Chrome/155已对照正常文档提交，工具不支持精确调试附加/撤销对照。未重编release、未跑其他平台，不新增画面输出；单独不启用devtools的协议单元组合有既有feature不一致错误，最终测试按dev实际feature运行。
- 所有权单元9/0（含新增4项），默认dev包创建/执行/关闭也通过。单元命令为 `cargo test --locked -p moli-protocol --profile quick-dev --features moli-core/devtools-protocol --lib command_owner_scope::tests`；曾因C盘仅0.10GiB发生LNK1108，把本次进程TEMP/TMP指向D盘构建目录后通过，未清理其他文件。新dev EXE和Core哈希均在证据索引；本轮测试进程已结束，9223空闲，可按原命令重新启动。
- 证据与边界：S127 主进度（内部历史记录：`PLAN/S-dev-navigation.md`）、文档域进度（内部历史记录：`PLAN/S-maintenance-docs.md`）。本条不把文档整理当成导航修复成功，也不重复运行已验收构建。

## 2026-10-16 / S126：原生控制、异步交付与 console/memory

**状态：已验收；真实站点导航和完整非标准几何不在本轮已验收范围内。**

| 问题 / 根因 | 改进及影响 |
| --- | --- |
| 新原生平台锁在本机新版 MSVC 头与旧宿主运行库组合下崩溃 | Windows 时钟平台注册使用系统 SRWLOCK；保留非 Windows 同步路径。最小真实 Page 创建/执行/关闭通过，不把编译成功当运行证明 |
| 同一期限多次取当前时间，重算出现 100ns 索引漂移 | 同锁内按固定逻辑/真实锚点换算期限，保留一致性断言；仅逻辑页面时间参与推进，网络超时/GC/watchdog 继续真实时间 |
| iframe 出生/导航写者仍取旧真实时间；Worker 执行确认先于父 relay 发布 | 新 Realm 从所属 Page 时钟写入起点；跟踪 Worker 派生消息交付，等待时归还 owner，避免提前推进与阻塞同一 runtime |
| 时钟推进任务的微任务仍可能使用原固定 8 秒预算 | 按剩余真实预算限制 checkpoint；超限保留尚未执行任务，验证后续执行可以恢复，不回滚已产生的副作用 |
| 请求通知的旧 Future 首次 poll 才绑定代际，可能跨 disable/enable | 创建 owned Future 时同步绑定会话代际；独立纯 Rust 网络控制通道交付快照与完成权，避免等待占据普通 evaluate 队列 |
| 独立取消通道若直接提前销毁 Page，会抢在已调用但未提交的 evaluate 前面 | 先取消未决 broker，再按 SDK 原队列销毁 Page/engine；关闭后已交付宿主的独占字节仍可使用 |
| Page 任务已完成但 parked RuntimeAwait 没重新观察 Promise | 在真实同 Page 任务完成后重排原观察器；排除自唤醒，不用周期轮询掩盖漏唤醒 |
| console 成员、Task 行为与浏览器不一致；memory 为固定值 | Window/Worker 共用方法声明，按 oracle 的真实创建顺序与描述符安装；无 Inspector 的 release 使用原生 Task。MemoryInfo 共用 50ms 真实统计缓存，profile 可配置可见堆上限，used/total 保持真实 |
| 子 Window 未继承指纹；包内 Core 可能与新包装不配套 | Window bootstrap 前继承所属 Page 的不可变 profile；dev/release 分别同步对应 DLL 并核哈希，默认包加载实测 |

新增时钟、timer、输入及网络能力全部由 Rust/V8 与网络发送层实现；页面/语言包装只调用和交付结果。标准构造器、原型、fetch/XHR 和 dispatchEvent 入口不通过脚本覆盖。调用示例与限制见 [扩展手册](../../Huaibao/HUAIBAO_CONTROLS.md)。

验证：quick/release 完整构建成功；两版 clock 各 17/17，网络各 20 类；Node 标准各75/0，异步 quick62/0、release54/0（差8项 dev 诊断）；两版124标准对象及11合同零失败。输入本地样本均为300 mouse+300 pointer、50 timer、虚拟5秒；它只说明该 fixture 的行为，不推导多 Page 性能。Rust clock21/0、broker6/0、profile2/0；release 真实 ABI 边界4/0。

证据：S126 报告（内部历史记录：`doc/reports/HUAIBAO_CONTROLS_20261016.md`）、最终验收索引（内部历史记录：`doc/evidence/HUAIBAO_CONTROLS_20261016_FINAL.json`）。报告记录实际 Core 哈希、命令、Codex Chrome/155 oracle、失败过程和最终结果。

限制：未重跑50并发 RSS/CPU，未做非 Windows 构建；网络不含 WebSocket/CONNECT，回填为完整已解码应用正文。MemoryInfo 不等于进程 RSS，profile 上限不改变真实 V8 分配上限。不新增每 Page 时区、不声称全部鼠标字段或 Mock 几何与 Chrome 相同，保留基线 warnings。

## 2026-10-15 / S125：原型归属、工厂对象及合法调用

**状态：核心实现与两版运行已验收；完整 Popup 浏览器导航 oracle 独立阻塞，S125 整体未全部验收。**

- 问题与根因：原型安装和实例包装使用不完整的两套归属声明；部分工厂把标准成员复制成实例属性，或只设 Object 原型而缺失接口身份，导致多余 own 属性及合法 receiver 被误拒绝。
- 改进：统一原型与实例声明，状态迁私有 backing/slots，同步生产 reader、writer 和异步事件创建路径。修复实际确认的 Event、PerformanceTiming、Canvas、Audio、Navigation/SVG/Attr、Storage/Observer、Worker/SW、集合及 detached 工厂；Popup 补 Window 身份和原生事件。
- 语义保护：保留规范 own 属性，如 Event.isTrusted、ImageData.data、Global 字段和合法数字索引；没有过滤 Object.keys、改不可枚举或事后删属性。保留合法实例/工厂、非法 receiver、跨 Realm 及派生构造语义；trusted 事件另挂 huaibao，不改标准 dispatchEvent。
- 验证：两版均盘点124项，117项可创建、7项旧有不可用/构造异常单列，无新增不可用工厂；11合同零失败，Node各73/0。两端都有样本的29类旧对象共166个多余 own 字段降至0；不把 oracle 不可用样本当空对象比较。
- 证据：S125 报告（内部历史记录：`doc/reports/API_OWNERSHIP_20261015.md`）、S125 进度（内部历史记录：`PLAN/S-api-ownership.md`）。20261016旧 runner 曾覆盖旧日期的 quick 滚动 JSON，报告已注明，不能把更新后的样本作为旧哈希原始证据。
- 限制：Moli Popup 自身合同通过不能替代 Codex IAB 完整 popup 双端导航对照；7项旧有不可用路径、硬件/外部服务和未触达 API 不计为已验证。没有宣称全平台行为完全一致。

## 后续维护条目格式

每次记录日期和阶段、状态、问题/根因、实际改动与调用方影响、可复现验证及证据链接、未验证项和用户必须知道的限制。进行中的问题先如实记录，验收后再更新结果；同一问题补充原条目，避免重复堆叠“已修改”记录。性能改进必须带同条件测量，未实测时只记实现机制，不承诺节省多少内存或 CPU。

## 2026-10-18 / S144：Chrome原始TLS扩展顺序固定化

**状态：未完成。原配置启用随机排列；关闭开关并配置顺序前缀后，当前依赖实现仍会随机排列未列出扩展。**

- 问题：根目录配置原先设置`permuteExtensions=true`，会随机排列扩展；改成false并增加Chrome顺序后仍观察到随机变化。
- 根因：当前Moli依赖实现把`extensionPermutation`视为固定前缀，未列出的扩展后缀仍会随机排列，即使`permuteExtensions=false`。
- 改动：已关闭开关并保留截图前缀`45,65281,65037,0,43,5,11,10,18,16,27,51764,23,13,35,51,17613`。此前错误说未列出项只追加，现已纠正；完整固定需修复底层后缀策略。
- 影响：当前配置不能保证完整顺序固定；底层修复后须新建Page并新建连接。
- 验证：JSON断言、`node --check cdp.mjs`通过；quick构建exit0；Rust映射测试1 passed/0 failed；quick-page自检8/8；tls-capture自检passed。构建输出中的`extensions.cc`确认后缀会洗牌。
- 未验证项：底层完整保序修复、真实TLS抓包与release DLL均未验收。

## 2026-10-18 / S145：HTTP普通请求头按请求上下文保序

**状态：导航与同源Fetch的Moli HTTP/2 wire顺序已实测符合两张Chrome截图的共同字段顺序；Chrome POST顺序和浏览器oracle未验。**

- 问题：相同URL的导航请求与控制台Fetch在Chrome中的Accept、Sec-Fetch元数据及普通头顺序不同；Moli wire列表与Chrome不一致。
- 根因：Moli语义层先生成有序`RequestHeaders`，传输层再转换为`http::HeaderMap`；该map的迭代顺序不保证插入顺序。`pseudoHeaderOrder`只控制伪头，无法补救普通头顺序。现场探针还发现根profile的TLS1.3 cipherList与`preserveTls13CipherList=false`冲突，会被严格校验拒绝。
- 改动：传输层使用wreq `OrigHeaderMap`保留普通头wire顺序，为顶层导航与浏览器子资源分别选择Chrome观测顺序；将`browser-profile.json`的`preserveTls13CipherList`设为true以允许其TLS1.3 cipherList生效；导航/子资源按缓存禁用和请求上下文生成DNT、Pragma、Cache-Control、Priority，不把Referer无条件加入顶层导航。
- 影响：仅改变实际存在普通头的编码顺序；TLS、伪头、请求类型、Accept、Fetch Metadata、CORS、Referer及正文语义独立。
- 验证：定向Rust顺序测试1 passed/0 failed；缓存禁用条件头测试1 passed/0 failed；最终`build-windows.bat quick` exit0。新dev Moli加载修正后的`browser-profile.json`并在CDP `Network.setCacheDisabled(true)`条件下实测导航20头、Fetch19头：导航有Pragma/Cache-Control/DNT/Priority且无Referer，Fetch有DNT/Priority和当前页面Referer。完整证据见缓存禁用现场抓包（内部历史记录：`doc/evidence/HTTP_HEADER_ORDER_20261018_CACHE_DISABLED.json`）。
- 未验证项：Moli使用chrome_154而截图为Chrome 155；Accept-Encoding值排列仍不同；Chrome POST同条件顺序和Codex Chrome实时oracle未验证。


## 2026-10-19 / S161：Page可选Dedicated Worker启动计数

状态限定已验收100%。用户明确只需当前72数量对齐，新增workerGlobalCount从PageOptions经DocumentSettings和Realm私有快照传到Worker，在原生安装后同步运行固定JS填充vvvN。未传不变，不删除原生API，低目标启动失败，最多十万。当前403采样包含脚本新增4项，应传399。影响Node/Rust/开发CDP、iframe/popup、Blob/HTTP/module/嵌套Dedicated；Shared/Service不继承。首次quick的E0275保留，crate推导上限256后重试；行为/原样72已验；按用户要求未构建release。见报告（内部历史记录：`doc/reports/WORKER_GLOBAL_COUNT_20261019.md`）。


S161最终限定已验收100%：56定向/236Worker/58表面/8控制均通过，原样399双轮72的151字节逐字节等于用户Chrome日志，相对关闭配置只改变72，双轮77项无变化；当前moli-st.js已显式传399。数量兼容不等于完整标准接口实现；popup及实时Codex oracle限制、release未构建均保留。见最终报告（内部历史记录：`doc/reports/WORKER_GLOBAL_COUNT_20261019.md`）。

## 2026-11-03 / S211：国家环境配置接线（进行中）

**状态：国家映射和Page快照接线已完成，原生Date/Intl消费仍未验收。**

- 改动：`PageOptions.country`覆盖用户附件中的232个国家/地区码；国家码去空格并按ASCII大写匹配。`locale`、`timeZone`按字段独立覆盖国家默认值，`countryPolicy`分别控制locale、时区、Accept-Language和Navigator语言，默认不改`navigator.language/languages`。
- 影响：请求身份使用网络Accept-Language覆盖而不隐式改Navigator语言；Page导航的DocumentSettings已经携带PageEnvironmentSnapshot，后续iframe/popup/Worker可沿同一快照继承。
- 验证：`cargo check --locked -p moli-browser-profile -p moli-page-types -p moli-embed --profile quick-dev` exit0；新增国家大小写、全表代表码和显式覆盖回归通过。完整browser-profile测试仍有3个既有Client Hint品牌顺序失败，与本改动无关。
- 未验证项：当前V8/ICU公开接口仍是进程级默认，尚未完成每个Page/Isolate独立的Date/Intl原生消费；因此不能把本阶段标记为完整国家时区运行时支持。

## 2026-10-19 / S162：56/74根因调查

状态：分析进行中，56来源/阻断点限定已验收，74独立域并行追查，未改产品或构建。56实际由ICE候选结束candidate:null触发，onicecandidate setter不保存且setLocalDescription不发候选事件；旧注释提到的timer附加参数在当前原生已正确。私有null正例只变56且SHA等Chrome，真实PC.close负例无变化；不扩大为完整DTLS/音视频后端前置，也不以无条件null冒充完成。74唯一名当前已恢复完整Chrome SHA，原样交付仍待修。见分析报告（内部历史记录：`doc/reports/STARBUCKS_56_74_CAUSES_20261019.md`）。影响范围限诊断工具/文档；实时Codex oracle阻塞，生产修复与release均未验证。

S162最终分析限定已验收100%：56原生null正例/PC.close负例与77项门槛闭合；74三轮12例48回调及重复任务路径闭合，完整内容SHA已对齐。拟修Rust handler/收集终态及JSURL选中导航内执行；未实施，未通过当前oracle/站点/release。并行域报告与联合报告（内部历史记录：`doc/reports/STARBUCKS_56_74_CAUSES_20261019.md`）已同步；当前代码/证据清单见STARBUCKS_56_74_VALIDATION_20261019.json。

S162基于用户补充的当前建议：真实回调名各次唯一，固定随机数仅为脱敏一致性；74调度修补后置，未来夹具建议固定但各次唯一的私有标识，当前未实施。已证任务交付差异，不等同标准违规或真实唯一名场景失败；Chromium155精确tag源码已找到，当前新oracle仍阻塞。详见优先级与源码核对（内部历史记录：`doc/reports/STARBUCKS_74_CHROMIUM_20261019.md`）。56原生handler/候选结束缺口不受此决策影响。

S163进行中：用户明确要求56保留事件/候选结构、全部数据合成且禁止真实候选源。已写原生UUID.local host候选 -> null生命周期及私有handler/同解析器字段派生，非JS hook、不访问网卡/IP或UDP/STUN。该显式授权更新S162关于候选来源的方案边界；构建和行为验收尚未完成，74后置。详见隐私候选修复报告（内部历史记录：`doc/reports/WEBRTC_GATHERING_20261019.md`）。

S163隐私候选模式限定已验收：首轮LLVM OOM保留，重试quick exit0/12m05s；45原生边界及未插桩原样双轮56全SHA等Chrome，无新增稳定槽变化。全部由Rust私有实例/事件/原生任务实现，无真实地址或候选网络源、无页面JS hook。完整SDP/ICE restart/真实传输、新Codex及release未验；多核/jobs只读诊断不改配置。见报告（内部历史记录：`doc/reports/WEBRTC_GATHERING_20261019.md`）。

## 2026-10-28 / S183-S197：官方上游内部实现批次

**状态：已验收（限定已迁移合同）；部分官方候选明确 DEFER。使用手册无需改动。**

- 问题与原因：官方 v1.1.19 相对本地 v1.1.15 的实现、生命周期和缓存修复需要按当前拆分结构接入；原型顺序、描述符、非法 receiver、错误文本和本地 profile 不能跟随官方安装表面改变。
- 改动：迁移 SVG `setStdDeviation`、Cookie Unicode 日期、`navigator.languages` 冻结、Blob slice/text/constructor 输入转换、Fetch resolver/abort root、Worker Fetch abort reason、MessagePort transfer 顺序、child surface/cache 回收、ReadableStream body 错误读取，以及 layout 的连续样式段、visual cluster 累积、numeric cache 和 pass-local scratch 优化。
- 影响：上述改动均落在现有本地绑定/内部 owner/Realm 结构；没有重排原型或把标准接口迁移到 `huaibao`。网络 Bytes/timing、部分取消/redirect、layout 跨 crate anonymous-style/Parley positioned clusters/cost probe因依赖闭包或合同漂移保留 DEFER。
- 验证：renderer check、layout check、quick构建 exit0；Cookie store 158、Cookie jar 170、File API 34、layout 291条定向测试通过；Moli CDP与Codex浏览器oracle覆盖冻结、Blob、SVG、MessagePort、abort和布局探针。见统一验收报告（内部历史记录：`doc/reports/UPSTREAM_UNIFIED_VALIDATION_20261028.md`）与机器证据（内部历史记录：`doc/evidence/UPSTREAM_UNIFIED_VALIDATION_20261028.json`）。
- 未验证项：完整 renderer 测试、release、真实外部站点、Worker/iframe全量生命周期fixture；Moli profile与Codex locale/字体差异以及SVG属性写回差异已单独记录。

## 2026-10-28 / S198：SVG滤镜标量属性

**状态：已完成实现，限定运行时验收通过。使用手册无需改动。**

- 问题与原因：`feOffset`、`feComposite`、`feConvolveMatrix`及部分lighting/turbulence接口仍由bulk getter返回空值；其中部分接口只有bulk constructor，没有进入native bridge descriptor，导致自定义SVG prototype安装链未生效。
- 改动：新增按`接口名::attribute`绑定的`SVGAnimatedNumber` getter，复用attribute同步和对象身份缓存；补齐`feComposite`、`feConvolveMatrix`、`feOffset`、specular lighting、spot light、turbulence的DOM接口映射和bridge descriptor；保留原型顺序和现有绑定位置。
- 验证：renderer check exit0；moli-dom接口映射测试1 passed；quick构建exit0；Moli CDP与Codex浏览器验证数值、attribute变更、对象身份和非法receiver。见报告（内部历史记录：`doc/reports/SVG_FILTER_NUMERIC_20261028.md`）和证据（内部历史记录：`doc/evidence/SVG_FILTER_NUMERIC_20261028.json`）。
- 未验证项：renderer专用Rust测试目标未运行；SVG列表、枚举、颜色、`preserveAspectRatio`、子节点集合和通用几何接口仍待后续批次。

## 2026-10-28 / S199：renderer测试按域编译

**状态：第二阶段实现完成，默认与完整显式特性类型检查已通过；完整测试运行待统一验收。使用手册无需改动。**

- 问题与原因：`moli-renderer-v8`把ScriptVm、DOM、Worker、网络和页面生命周期测试直接挂在生产crate的测试编译图中，默认`cargo test`会扫描大量私有测试树和辅助接口。
- 改动：保留生产模块、原型安装和测试辅助类型不变，新增`renderer-heavy-tests`总开关以及网络、生命周期、事件三个域开关；重型测试入口在对应特性开启时注册，默认测试不再注册这些测试根。修正一处显式测试中遗留的`page_default_runtime`字段名，改用当前`page_default_context`。
- 影响：默认测试只保留轻量测试入口；需要完整回归时使用`--features "devtools-protocol renderer-heavy-tests"`，需要定向编译时启用对应域特性。不会改变页面API、原型顺序、描述符、构造器注册或运行时行为。
- 验证：生产`cargo check` exit0；默认`cargo check --tests --profile quick-dev --features devtools-protocol` exit0，用时约3分24秒；显式完整测试特性`cargo check --tests --profile quick-dev --features "devtools-protocol renderer-heavy-tests"` exit0，用时约4分06秒。见报告（内部历史记录：`doc/reports/RENDERER_TEST_GRAPH_20261028.md`）和测试拆分进度（内部历史记录：`PLAN/S-renderer-test-graph.md`）。
- 未验证项：完整`cargo test`运行、独立测试包迁移、517条测试辅助未使用警告清理；这些需在不暴露生产私有状态且不触碰原型安装路径的前提下另批处理。

## 2026-10-31 / S207：Page创建时自动推进虚拟时钟

**状态：实现与quick行为探针已通过，网络并发语义按原有任务仲裁保留；完整renderer/WPT和真实Starbucks带该选项的验收未执行。使用手册已更新。**

- 问题与原因：页面中的3秒/5秒`setTimeout`会让探针和页面初始化无谓等待；进入页面后再手工`clock.advance()`无法覆盖首个Document脚本的创建时机。
- 改动：新增`PageOptions.autoAdvanceClock`，从Page创建快照贯通到Document原生设置；自动模式在selected Page task边界推进到下一个逻辑timer期限，复用现有Page/Worker参与者同步和任务预算，不替换标准timer、鼠标或滚动实现。
- 网络边界：虚拟时钟不完成真实网络、宿主超时或CPU任务；已登记的未完成子资源请求阻止自动推进跨过该边界。网络回调仍走原有Networking task，定时器与网络回调不强制改成“网络期间全页停表”。
- 验证：`cargo check --locked -p moli-renderer-v8 --profile quick-dev --features devtools-protocol` exit0；`build-windows.bat quick exe` exit0；Moli quick探针在Page创建时传`autoAdvanceClock:true`后，3秒/5秒timer按`a@3000,b@5000`顺序执行并在约800ms Node等待内完成，初始实现完成时逻辑时钟约5000ms；S208随后修复自动事务结束后的冻结收尾。网络并发探针确认真实500ms响应仍由网络任务交付，100ms timer先于该响应执行，符合原有独立任务期限语义。
- 未验证项：完整renderer测试、WPT、release、真实Starbucks页面使用该新字段、所有Worker/iframe网络生命周期；滚动卡顿的layout根因仍由S204-S206记录，未因时钟选项修复。

## 2026-10-31 / S208：自动时钟收尾恢复真实墙钟

**状态：已完成限定修复。使用手册无需改动；e-food Cloudflare XHR流问题另记S209，未把网络缺陷混入时钟修复。**

- 问题与原因：自动推进结束或遇到已登记网络等待时调用`end_advance()`后，Page仍保持冻结，后续网站读取`Date.now()`/`performance.now()`可能永久不前进。
- 改动：自动推进事务结束、网络等待和参与者同步错误路径统一结束事务后恢复PageClock真实速率；不改标准timer、鼠标、滚动或网络响应顺序。
- 验证：quick renderer check、quick exe构建和自动timer后连续时间读取探针通过；探针显示`frozen:false`且后续`performance.now`继续增长。见兼容性报告（内部历史记录：`doc/reports/PAGE_AUTO_CLOCK_COMPAT_20261031.md`）和机器证据（内部历史记录：`doc/evidence/PAGE_AUTO_CLOCK_COMPAT_20261031.json`）。
- 未验证项：完整renderer/WPT、release和真实网站兼容矩阵。

## 2026-10-28 / S200-S202：renderer测试与纯逻辑边界

**状态：S200实现和显式重型测试类型检查已完成；S201/S202边界核对已完成。使用手册无需改动。**

- 问题与原因：renderer测试树仍直接承载无状态HTTP夹具；新增API、网络和文件能力需要明确哪些纯逻辑已经属于独立crate，避免为同一职责重复建层。
- 改动：新增`moli-renderer-v8-test-support`，迁移`CapturedHttpRequest`和`StaticHttpServer`，renderer只保留`ResourceRequestClient`测试适配；确认`moli-webapi-declare`/`moli-webidl`、`moli-svg`、`moli-file-api`、`moli-fetch`、`moli-message-port`、`moli-webmcp`分别承担现有纯逻辑，不移动原型安装、Realm、native bridge或owner body生命周期。
- 影响：测试夹具不再依赖renderer私有实现；以后新增API和网络/文件能力应优先复用这些独立crate，标准方法的绑定位置、描述符、receiver和错误合同继续由renderer控制。
- 验证：`cargo check -p moli-renderer-v8-test-support --profile quick-dev` exit0约6秒；renderer默认测试类型检查 exit0约2分14秒；显式重型测试类型检查 exit0约3分43秒；`git diff --check` exit0。静态边界报告见RENDERER_BOUNDARY_20261028（内部历史记录：`doc/reports/RENDERER_BOUNDARY_20261028.md`）。
- 未验证项：未声称生产Dev/Release编译已有实测提速；网络body/Promise/Realm生命周期仍在renderer中，不能按纯逻辑迁移处理。

S168用户自行补指纹数据，助手未改代码/profile或构建：两个emoji精确键与5×5纯黑通用键经现有原生消费，4轮原样核验，最终0的90字节及3的215字节完整SHA等Chrome，双轮77项全同。限定配置采样已验收；原生emoji绘制仍缺，不扩大为绘制引擎一致。当前剩余7/继续4，见配置验证（内部历史记录：`doc/reports/CANVAS_PROFILE_REVIEW_20261019.md`）。

## 从旧Huaibao总手册迁入的Moli配置历史

以下是对应阶段当时的状态，不能用其中“未修/待验证”覆盖后续验收。当前用法统一读[Moli配置使用手册](../../Huaibao/MOLI_CONFIGURATION.md)。

| 日期 / 阶段 | 当时变更与状态 | 当前入口及历史证据 |
| --- | --- | --- |
| 2026-10-17 / S140 | 受校验外部传输套件与Chrome154；13TLS/9H2字段由Rust准备，Node/dev仅传参；当前dev已限定验收 | [外部套件手册](../../Huaibao/EXTERNAL_EMULATION.md)、报告（内部历史记录：`doc/reports/EXTERNAL_EMULATION_20261017.md`）；固定Git与Chromium roots，20组原生、dev7组、旧回归及peet两次h2通过；不宣称完整Chrome155，不自动替换release |
| 2026-10-17 / S138、S139 | Page顶层emulation新增，不增加huaibao方法；dev选择合同已验收，项目Rust1.99.1，旧缓存/release按用户要求清理 | [Page套件手册](../../Huaibao/PAGE_EMULATION.md)与报告（内部历史记录：`doc/reports/PAGE_EMULATION_20261017.md`）：18握手、40接受/17拒绝、实际peet两次h2与旧回归通过；自定义文件配置尚属后续方案，不宣称155/完整Chrome/会话恢复已验收 |
| 2026-10-16 / S131 | UA、UAData、MemoryInfo可见堆上限迁为Page顶层，新quick限定合同已验收；不新增huaibao方法 | [console/堆统计配置](../../Huaibao/HUAIBAO_CONTROLS.md#console-与堆统计)与[Node手册](../../bindings/node/README.md)；115项及相关回归报告（内部历史记录：`doc/reports/PAGE_OPTIONS_20261016.md`）。旧profile位置不再作为当前用法；release未重编 |

### 20261019 Navigator两字段（S154限定验收）

原生profile分区`navigator.doNotTrack`接受字符串或显式null，`navigator.maxTouchPoints`接受u32范围非负整数（0有效）。getter按合法receiver的创建Realm读取；缺字段或字段类型不合时回到原有行为，doNotTrack默认null，maxTouchPoints保留宿主触摸模拟/原始值。不会给WorkerNavigator新增这两个Window字段，也不改变身份配置UA/UAData的独立入口。

Node配置示例：`await browser.newPage({fingerprint:{name:'desktop',cap:'shape',profile:{navigator:{doNotTrack:'1',maxTouchPoints:3}}}})`；随后`await page.evaluate('({dnt:navigator.doNotTrack,touch:navigator.maxTouchPoints})')`返回对象。创建Page的参数校验错误由newPage拒绝，原生getter字段缺失走回退；使用当前已构建Core，不据此声称旧release支持。S154最终quick及58条定向已通过，构建/行为结果见专项报告（内部历史记录：`doc/reports/STARBUCKS_PROFILE_SURFACE_20261019.md`）。

### 20261019：Worker共有Navigator字段的profile消费

S160限定验证通过：既有fingerprint.navigator.hardwareConcurrency/deviceMemory在Dedicated Worker、HTTP/module/嵌套创建中与创建Window按同规则读取；缺失或非法值保留原始回退。Page顶层UA/UAData/acceptLanguage保持既有独立优先级，不给Worker新增doNotTrack/maxTouchPoints，Shared/Service不继承最后连接Page的profile。没有新增huaibao方法或参数。完整参数、Node示例、返回/错误、快照及76项证据见当时的WorkerNavigator报告（内部历史记录：`doc/reports/WORKER_NAVIGATOR_PROFILE_20261019.md`）。同步初始popup继承profile/memory并沿原生scope安装；72计数接口缺口未修，不称72通过。


20261019/S161限定已验收：新增PageOptions.workerGlobalCount可选数量兼容参数，详细参数、错误、示例和边界见[Worker启动计数](../../Huaibao/HUAIBAO_WORKERS.md)。Worker不新增公开扩展对象；56项及原样双轮行为已限定验收，不代表完整标准API实现。


S161最终限定已验收100%：56定向/236Worker/58表面/8控制均通过，原样399双轮72的151字节逐字节等于用户Chrome日志，相对关闭配置只改变72，双轮77项无变化；当前moli-st.js已显式传399。数量兼容不等于完整标准接口实现；popup及实时Codex oracle限制、release未构建均保留。见最终报告（内部历史记录：`doc/reports/WORKER_GLOBAL_COUNT_20261019.md`）。
## 2026-11-08 / S212：PerimeterX 第二包环境投影

**状态：已完成可复现的语音与 CSS 分支修复；同轮动态字段和真实生产验收仍未完成。**

- `profile.speechSynthesis.voices` 现在可投影 22 条语音快照，原生 `getVoices()` 返回对象包含 `voiceURI/name/lang/localService/default`。
- 修正 `CSS.supports("-moz-appearance: none")` 的 Chromium 行为，避免 PX 的 Firefox/反调试分支误触发。
- quick-dev 构建和本机 CDP 重放通过；QAN voiceURI hash 对齐，EFMg/P2AP 字段消失。
- 使用手册已补充 `speechSynthesis.voices` 结构与示例；Server-Timing、Q3wz、cookie/session 和动态 nonce 不据单轮样本固定。

## 2026-11-08 / S212：新一轮 Chrome/Moli 同轮对照与 Server-Timing

**状态：Server-Timing 与 console 相关探针已完成对齐；动态混淆字段仍保留差异。**

- 新 Chrome CDP profile 与 Moli 各抓取一轮，首包 19 字段一致，第二包字段数均为 237。
- `main.min.js` 响应头 `Server-Timing: timings;desc=...` 已投影到 `PerformanceResourceTiming.serverTiming`，`cg0CSDdgA3s=` 逐字一致。
- `console.context()` 类型/返回对象、Error getter 读取次数、CSS.supports 的 Gecko 属性门控和 window own-key 探针均已复测对齐。
- 新一轮剩余 1 个动态键缺失、1 个动态键额外以及动态 cookie/nonce/timing；不写固定值。

## 2026-11-08 / S212：新 Chrome profile 的连接、内存、触摸与 CookieStore 对齐

- 使用全新 Chrome CDP 探针确认 `maxTouchPoints=10`、`any-pointer: coarse=true`、`ontouchstart in window=false`、`rtt=300`、`downlink=1.35`、`jsHeapSizeLimit=4395630592`。
- Moli profile/原生 surface 已同步：Connection、Page memory、CookieStore、Window touch event surface 均对齐。
- 最新第二包字段数 237 对 237，共享变化降至 28；剩余一缺一额为动态混淆键，未硬编码。

## 2026-11-08 / S212：ActiveText 系统色对齐

- AST 映射确认 `P2APJXoNDR4=` 来自 PX `Ar()`：隐藏元素设置 `backgroundColor = "ActiveText"` 后读取 computed style。
- Moli 原生系统色映射为红色，Chrome 返回 `rgb(0,102,204)`；已修正 `moli-css-parse` 的 `SystemColor::Activetext`。
- 最新 quick-dev 重放后该字段对齐；第二包仍为237对237，仅保留动态混淆键差异。

## 2026-11-08 / S213：Kasada child owner 异步边界

状态：进行中。源码一致 quick-dev 构建通过；主站真实入口已能加载 Kasada iframe，但修复批次后仍有 `KASADA_BIND_NON_FUNCTION`，没有 `/tl` 和 `reload:true`。已确认 child script job 有 `FrameRealmId + child_handle`，但异步 Promise/microtask 回调的 callback identity 仍可能被解析为 Top。直接 `/fp` 的 `x-kpsdk-cr:true` 只作诊断对照，不能替代主站验收。
