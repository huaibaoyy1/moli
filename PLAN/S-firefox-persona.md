# S382 Firefox 身份（browser persona）调研与计划书

> 状态：调研完成，待用户决定开发范围（20261219）。Mac/Safari 后续再看，本文只做 Firefox。

## 0. 接手必读

- 用户要求（20261219）：通过一个配置项让 Page 表现为 Firefox；不移植/二开 Gecko 或 SpiderMonkey，只在 Moli（V8 + 自有 Rust 运行时）内部改；先整理“要改什么、能改到什么程度、哪些做不到”，再决定开发。
- 对照对象：Mozilla 官方 Firefox **162.0.1**（2026-12-08 发布的当前正式版；ESR 为 153.9）Linux aarch64 包，SHA512 已按官方 `SHA512SUMS` 校验。另附服务器无头 Chromium 130.0.6723.31 作参考。
- 被测 Moli：S381 arm64 release SDK（`libhuaibao.so` sha256 `134b1baa…8c53`），默认 Chrome 154 身份。
- 采集时间：2026-12-19；证据目录 `doc/evidence/firefox-oracle-20261219/`（本地，被忽略）。
- 复现脚本（已提交）：
  - `scripts/gc-bench/firefox-probe.html` + `firefox-oracle.cjs`：引擎/API 表面/请求头探针，`node scripts/gc-bench/firefox-oracle.cjs <firefox|chromium|moli> <输出> [firefox路径|SDK目录]`；
  - `firefox-math-probe.html`（`PROBE_HTML=firefox-math-probe.html`）：24 个数学函数 × 2004 个确定性输入；
  - `firefox-diff.cjs`：逐分区差异；`tls-hello-capture.cjs`：抓 TLS ClientHello。
- Firefox 以 `--headless` 直接打开页面，不挂 Marionette/BiDi，`navigator.webdriver` 与真实用户一致；临时 profile 关闭遥测与更新。

### 本次采集的局限（决定开发前必须知道）

1. 服务器是 Linux arm64，没有 GPU、没有 H.264 解码库：WebGL 为空、媒体解码能力、Canvas/音频数值、字体都**不代表 Windows 上的 Firefox**。【推测】Windows 版 Firefox 162 默认开启 WebGPU（Linux arm64 版此处没有 GPU 相关接口），全局接口集合也会不同。这些项必须在**真实 Windows Firefox** 上采集。
2. 只采集了明文 HTTP/1.1 请求头和 TLS ClientHello；HTTP/2 SETTINGS/WINDOW_UPDATE/优先级帧需要完成握手，未采集。
3. 探针覆盖面是“常见检测会看的点”，不是全部；开发时按阶段扩充探针。

## 1. 结论：理论上能做到什么

| 层 | 能否做到 | 说明 |
| --- | --- | --- |
| 网络层（TLS、HTTP/2、请求头） | 能 | wreq 自带 Firefox 模板，实测与 162 基本一致（§3.1） |
| 身份数据（UA、navigator、屏幕、媒体、Canvas/WebGL/音频数值） | 能 | 走现有指纹配置机制，补 Firefox 字段；数值须真机采集 |
| API 表面（全局接口、原型成员及顺序、Firefox 独有对象） | 能，工作量最大 | 需要第二套 WebIDL 表面数据，Firefox 独有接口要有真实行为 |
| JS 内建行为（`Function.prototype.toString`、Math、栈格式、内建属性顺序、计时精度、Intl 细节） | 大部分能 | 用 S380 那套“Rust 原生顶替”办法，不用 JS Proxy |
| V8 内部写死的行为 | **预编译 V8 下做不到** | 见 §2；其中多数在“改为自己从源码编 V8”后可改，时序类永远无法完全一致 |

【观点】做完 §3 全部可做项后，能通过“看特征、看接口、看数值”的常规检测；面对会专门做“引擎鉴别”的强检测（Shape、PerimeterX、Kasada、DataDome 一档），§2 的项会暴露“UA 是 Firefox、引擎是 V8”。这种自相矛盾比老实的 Chrome 更可疑。是否要走到“自编 V8”是本计划最大的决策点。

## 2. V8 内部做不到的清单（预编译 rusty_v8 归档）

Moli 链接的是上游预编译 V8 静态库，只有公开 API 和头文件，改不了 V8 内部代码。下列行为全部在 V8 内部决定：

| # | 行为 | 实测差异（Firefox 162 vs Moli） | 自编 V8 后 |
| --- | --- | --- | --- |
| 1 | 引擎抛出的错误文本 | 23 个常见错误中 **19 个文本不同**（相同的 4 个：`undefined is not a function`、`o.f is not a function`、`… is not a constructor`、`… is not defined`），如 `null.x`：`can't access property "x" of null` vs `Cannot read properties of null (reading 'x')`；JSON 解析、BigInt 混算、const 赋值、正则、循环 JSON 等全部不同 | 能改（V8 消息模板集中在一处，但条目上千，需逐条对照 SpiderMonkey 的 `js.msg`） |
| 2 | 语法错误文本 | 7 个语法探针文本全部不同，如 `illegal character U+0040` vs `Invalid or unexpected token` | 能改，同上 |
| 3 | 引擎抛出的错误对象的自有属性 | Firefox 错误对象自带 `fileName`、`lineNumber`、`columnNumber`，`stack` 是 `Error.prototype` 上的访问器；V8 把 `stack` 放在实例自身。脚本自己 `new Error()` 的可以靠原生顶替构造器补齐，**引擎内部抛出的（如 `null.x`）补不了** | 能改，中等深度 |
| 4 | 递归溢出的错误类型 | Firefox 抛 `InternalError: too much recursion`；V8 抛 `RangeError: Maximum call stack size exceeded`。`InternalError` 构造器可以补，但引擎抛出时用哪个类型由 V8 决定 | 能改 |
| 5 | 调用栈里函数名的推断规则 | 格式（`fn@url:行:列`）能用原生 `prepareStackTrace` 回调改；但 Firefox 对匿名函数的命名（如 `anon<`）、eval 帧写法（`line 46 > eval`）依赖解析器信息，只能近似 | 部分能改 |
| 6 | 字符串/数组/ArrayBuffer 的长度上限 | V8 字符串最长约 2^29，SpiderMonkey 约 2^30；超限时的错误类型和文本也不同 | 上限是编译期常量，改动面大，不建议 |
| 7 | 执行时序、JIT 与 GC 行为 | 不同引擎各操作的相对耗时、GC 停顿特征不同，可用计时侧信道区分 | **永远无法完全一致** |
| 8 | WebAssembly 支持集与验证错误文本 | 本次未采集；属于 V8 内部 | 部分能改 |
| 9 | Intl/ICU 的深层格式化数据 | V8 内置的 ICU 版本与 Firefox 不同；本次 6 个格式化样本输出一致，但支持值数量不同（§3.4）。数量可原生改，深层数据改不了 | 能换 ICU 数据，代价大 |

【事实】“自编 V8”指：CI 从 V8 源码编译（替换现在的预编译归档），三平台各需数小时编译时间和更大的 runner；之后每次跟随上游版本都要重编并重放补丁。

## 3. 可以做的改动清单，以及与现有二开内容的关系

“复用”一栏指现有模块或做法；“冲突/开关”指现有 Chrome 专属二开内容在 Firefox 身份下必须关闭或切换。

### 3.1 网络层

| 项 | 实测 | 做法 | 复用 / 冲突 |
| --- | --- | --- | --- |
| TLS ClientHello | Firefox 162：15 个套件、无 GREASE、扩展固定顺序（SNI, EMS, reneg, groups, ec_point, ticket, ALPN, status_request, delegated_credentials, SCT, key_share, versions, sigalgs, psk_modes, record_size_limit, compress_cert, ECH），groups `X25519MLKEM768, X25519, P-256, P-384, P-521`，证书压缩 zlib/brotli/zstd | 用 wreq-util 的 Firefox 模板。实测套件、签名算法、扩展顺序、key_share 与模板 `CIPHER_LIST_2`/`SIGALGS_LIST`/`EXTENSION_PERMUTATION_INDICES`/`KEY_SHARES_2` 完全一致；唯一差异是模板曲线多了 `ffdhe2048/3072`，用现有 `curves_list` 覆盖即可 | 复用 `moli-fetch/src/wreq_transport/emulation.rs` 的覆盖机制；`ChromeEmulation` 枚举要扩成“浏览器 + 版本”。wreq-util 上游最新仍只到 Firefox152（Chrome 已到 157），162 靠覆盖字段对齐 |
| HTTP/2 帧 | 未采集 | 先用模板，开发时补抓（本地 TLS 服务器 + 受信证书） | 同上 |
| 请求头 | Firefox：名称首字母大写；顺序 `Host, User-Agent, Accept, Accept-Language, Accept-Encoding, Connection, [Referer], Upgrade-Insecure-Requests, Sec-Fetch-Dest, Sec-Fetch-Mode, Sec-Fetch-Site, Sec-Fetch-User, Priority`；**没有** `sec-ch-ua*`、`dnt`、`Sec-Fetch-Storage-Access`；文档 `Accept: text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8`；图片 `image/avif,image/jxl,image/webp,image/png,image/svg+xml,image/*;q=0.8,*/*;q=0.5`、`Priority: u=5, i`；脚本/fetch/XHR 不带 `Priority` | 新增 Firefox 请求头策略：每种请求目的的 Accept、Priority、顺序、大小写 | 现有请求头由 Moli 自己构造（wreq `headers(false)`）。冲突：`moli-fetch/src/client_hints.rs` 的 Client Hints、`Sec-Fetch-Storage-Access`、`dnt` 在 Firefox 身份下全部关闭 |

### 3.2 身份数据（走现有指纹配置）

| 项 | Firefox 162 实测 | Moli 现值 | 做法 |
| --- | --- | --- | --- |
| UA / appVersion | `Mozilla/5.0 (… rv:162.0) Gecko/20100101 Firefox/162.0`；appVersion `5.0 (X11)`（Windows 为 `5.0 (Windows)`） | Chrome 154 | 预设表 |
| navigator 字段 | `productSub` 20100101、`vendor` 空、`oscpu` 存在、`buildID` 固定 `20181001000000`、`doNotTrack` `"unspecified"`、`globalPrivacyControl` false；**没有** `deviceMemory`、`userAgentData`、`connection` | `productSub` 20030107、`vendor` Google Inc.、有 userAgentData/connection/deviceMemory | 扩展 `moli-browser-profile` 的 navigator 默认值与字段；Chrome 专属字段按身份不安装 |
| window 对象 | `InstallTrigger`、`mozInnerScreenX/Y` 存在；无 `window.chrome`、无 `performance.memory`；`webkit*` 只有 5 个（Moli 16 个） | 反之 | 按身份安装/不安装；Firefox 独有对象要有真实行为 |
| 屏幕/视口 | 由真机决定 | 配置项已有 | 沿用 `fingerprint.profile.screen` |
| Canvas / WebGL / 音频 | 本机 Firefox 无 WebGL；Canvas、音频数值与 Windows 不同 | 默认 profile 模式返回 0 | 沿用 `canvas.*`、`audio.*` 配置；数值必须来自真实 Windows Firefox |
| 媒体 | `canPlayType`、`MediaSource.isTypeSupported` 与平台解码库有关；Linux 结果不可用 | `video.canPlay` 已可配 | 增加 MSE 的配置读取点；数值真机采集 |

### 3.3 API 表面（最大一块）

- **全局属性**：Firefox 993 个，Moli 1261 个。仅 Firefox 有的 45 个（如 `CSSMozDocumentRule`、`PaintRequest`、`TimeEvent`、`MouseScrollEvent`、`KeyEvent`、`ondragexit`、`onmozfullscreenchange`）；仅 Moli 有的 313 个，包括 WebXR 50 个、WebUSB/HID/Serial/WebGPU 等 65 个、Chrome 新 API 44 个、`webkit*` 11 个、传感器 8 个。全局顺序一致率为 0。
- **原型成员顺序**：规律完全不同。Firefox 是方法在前、属性在后（如 `Navigator` 以 `javaEnabled, getGamepads, …` 开头），Chrome 是属性在前。
- **做法**：
  - Firefox 的 WebIDL 源文件是公开的（mozilla-central `dom/webidl`），可以生成第二套表面数据：哪些接口存在、成员及顺序、描述符；
  - 现有 WebIDL 声明与安装器按身份选表；
  - Firefox 独有接口逐个实现真实行为，不能只是空壳。
- **复用**：`moli-webapi-declare` 的声明/生成器、`context_bootstrap/global_surface/global_surface_data_*.rs` 的全局表、现有原型顺序与描述符校验工具。
- **冲突**：AGENTS 的“原型顺序、描述符、receiver 合同”和上游同步规则（`REJECT-LOCAL-CONTRACT`）目前只针对 Chrome 一套。两套表面以后都要维护，每次上游同步和每个 Firefox 版本（4 周一版）都多一份核对。

### 3.4 JS 内建行为（Rust 原生顶替，不用 JS Proxy）

| 项 | 实测差异 | 做法 | 复用 |
| --- | --- | --- | --- |
| `Function.prototype.toString` 原生函数格式 | Firefox：`function max() {\n    [native code]\n}`，getter 不带 `get ` 前缀（`function title()`）；Moli：单行、带 `get ` | 原生顶替 `Function.prototype.toString`，按身份格式化原生函数，用户函数原样 | S380 的 `replace_constructor_natively` 做法 |
| 调用栈格式 | Firefox：`innerFn@url:44:33`，首行不带 `Error: msg`；Moli：`Error: s\n    at innerFn (url:44:33)` | 用原生 `set_prepare_stack_trace_callback` 按 CallSite 生成 Firefox 格式（console 已用同一回调） | `window_events/console.rs` |
| `Error.stackTraceLimit` | Firefox 128，Moli 10 | 默认值改为 128，并确认对栈长度的实际作用 | — |
| 错误对象属性（仅限脚本自己创建的） | 见 §2 #3 | 原生顶替 Error 系列构造器，补 `fileName/lineNumber/columnNumber`，`stack` 改为原型访问器 | S380 做法；引擎抛出的错误做不到 |
| `InternalError` 构造器 | Firefox 有，Moli 无 | 原生补齐 | — |
| 递归深度 | Firefox 29418，Moli 10317（Chromium 9185） | 【推测】调 V8 栈大小参数加 renderer 线程栈，近似对齐；错误类型见 §2 #4 | — |
| 内建对象属性顺序 | `Array.prototype`、`Object`、`Math`、`String.prototype` 等 17 个对象的属性顺序一致率 0–0.69 | Realm 启动时按 Firefox 顺序原生重排；有启动开销（每个 Realm 数千次属性重定义，需实测） | 现有原型重排工具 |
| 新内建 API | Firefox 有 `Iterator.zip`、`Promise.allKeyed/allSettledKeyed`，Moli 没有；Moli 有 `Intl.v8BreakIterator`，Firefox 没有 | 原生实现缺的、删掉多的 | — |
| Intl | `supportedValuesOf` 数量：calendar 16/18、collation 11/10、currency 307/159、timeZone 445/418；本次格式化样本一致 | 原生顶替 `supportedValuesOf` 返回 Firefox 列表；深层格式化见 §2 #9 | S380 Intl 原生顶替 |
| CSS | 计算样式属性 393/399 个，Firefox 有 `-moz-*`；`CSS.supports('-moz-appearance','none')` Firefox true、Moli false；`reading-flow` 反之 | Moli 用的 Stylo（本身就是 Firefox 的样式引擎）是 servo 模式，不含 Gecko 专属属性。做法：`CSS.supports` 与计算样式属性列表按身份查表；`-moz-*` 的真实渲染效果做不到 | `moli-layout` |

### 3.5 精度专项

| 项 | 实测 | 做法与代价 |
| --- | --- | --- |
| Math 函数 | 2004 个输入/函数：Firefox 与 Chromium 130 在 17 个函数上 **0 差异**（同为 fdlibm），只在 sin、cos、log10、pow、hypot 上不同；**Moli 与两者在 22 个函数上都有最后一位差异**（tan 64、cbrt 148、atan2 240、hypot 394 处，相对误差约 2e-16）；sqrt、fround 三者一致 | 用 Rust 原生实现与 SpiderMonkey 一致的算法（fdlibm 端口 + SpiderMonkey 自己的 pow/hypot/sin/cos），顶替 Math 对应函数。代价：失去 TurboFan 内联，热循环中 Math 调用会变慢（需实测）。SpiderMonkey 源码为 MPL-2.0，移植时要按文件级许可处理 |
| ⚠️ 现有 Chrome 身份的风险 | 【推测】Moli 与 Chromium 130 的差异来自预编译 V8 在 arm64 上启用了 FMA 合并（差异都在最后一位）；Windows x64 可能没有此问题 | 需用真 Chrome 154（最好 x64）对照确认，**与 Firefox 计划无关，但影响现有产品** |
| 计时精度 | Firefox `performance.now()` 以 **1 毫秒**为步长，`timeOrigin` 为整数；Moli/Chromium 为 0.1 毫秒，`timeOrigin` 带小数 | 在 `moli-time` 的 Page 时钟按身份量化；同时核对 `event.timeStamp`、`Date.now()` |
| Canvas 文字度量 | Firefox `measureText` 宽度为 1/60 像素的整数倍（93.36666870117188），Chromium 为 93.365234375 | 按身份量化为 1/60；具体数值仍需真机数据 |
| 数字格式化、Date 解析与 toString | 本次 12 个数字格式与 15 个 `Date.parse` 输入三者一致 | 暂无需改；开发时扩大样本复核 |

## 4. 配置设计（建议）

- 新增 PageOptions 顶层字段 `browser`：`"chrome"`（默认）| `"firefox"`。决定网络模板、请求头策略、API 表面、内建行为与精度规则的**默认值**。
- 已有字段（`userAgent`、`fingerprint.profile.*`）仍可逐项覆盖。不允许“`browser: firefox` 加 Chrome UA”这类自相矛盾的组合，创建时报错。
- 每个 Page 独立；子 Realm 与 Worker 继承所属 Page。省略时与现在完全一致，不影响现有调用方。
- 版本：先只做 Firefox 162（当前正式版）。每个 Firefox 新版本需重新采集并更新数据表，维护周期 4 周。

## 5. 阶段划分（待决定）

```text
S382.0 真机数据采集（Windows Firefox 162，用户协助）
   |
S382.1 配置项 + 网络层 + 请求头 ----------------------> 可单独交付（纯 HTTP 场景即可用）
   |
S382.2 身份数据与简单表面（navigator/window 字段、chrome/userAgentData 关闭、计时精度）
   |
S382.3 JS 内建行为与精度（toString、栈格式、Error、Math、内建顺序、Intl、新 API）
   |
S382.4 WebIDL 第二套表面（全局与原型成员、Firefox 独有接口、CSS 表）——最大一块
   |
S382.5（可选）自编 V8：错误文本、语法错误文本、错误对象属性、InternalError
```

| 阶段 | 依赖 | 主要文件/模块 | 工作量（相对） | 验收 |
| --- | --- | --- | --- | --- |
| S382.0 | 用户提供 Windows Firefox | 采集页（复用 `firefox-probe.html`） | 小 | 采集 JSON 入 `doc/evidence` |
| S382.1 | — | `moli-fetch`（emulation、client_hints、请求头）、`moli-browser-profile`、`bindings/node/index.d.ts`、手册 | 小–中 | `tls-hello-capture` 与真 Firefox 逐字段一致；请求头逐目的一致；补抓 HTTP/2 |
| S382.2 | S382.0 | `moli-browser-profile`、`context_bootstrap` navigator/window、`moli-time` | 中 | `firefox-oracle` 对应分区 0 差异 |
| S382.3 | S382.1 | `context_bootstrap`（参照 S380 原生顶替）、`execution` 栈回调 | 中–大 | 数学扫描 0 差异、toString/栈格式一致、性能前后实测 |
| S382.4 | S382.0 | `moli-webapi-declare`、`global_surface`、各接口实现 | 大 | 全局与各原型成员集合及顺序一致；Chrome 身份回归不变 |
| S382.5 | 用户决定 | `vendor/v8-152.2.0` 构建链、CI | 很大 | §2 #1–#4 一致 |

每阶段沿用现有门槛：CI 三平台构建、arm64 实测、Chrome 身份全量回归（确保默认行为不变）、性能/CPU/内存前后对比、文档与更新记录同步。

## 6. 待用户决定

1. 目标强度：只求“常规检测看不出”（做到 S382.4），还是要面对强检测（必须 S382.5 自编 V8，且 §2 #7 仍无法消除）？
2. 是否能提供一台 Windows（最好也有 Mac）运行真实 Firefox 162，用于 S382.0 采集？
3. 先单独交付 S382.1（纯 HTTP 场景）吗？
4. 是否先核实 §3.5 的“arm64 上 Math 与真 Chrome 不一致”的风险（与本计划无关，但影响现有产品）？
