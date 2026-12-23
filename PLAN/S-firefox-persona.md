# S382 Firefox 身份（browser persona）调研与计划书

> 状态：调研完成，待用户决定开发范围（20261219）。本文只放 Firefox 的对照结论与依据；**接手先读 [S-persona-handoff.md](S-persona-handoff.md)**，工作包、文件落点、Mac 版 Chrome 与 Safari 都在那里。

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
| V8 内部写死的行为 | 直接用官方预编译库做不到；**换成自己改过的 V8 可以改大部分** | 见 §2；构建脚本已支持用 `RUSTY_V8_ARCHIVE` 指定静态库。时序类仍无法完全一致 |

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

### 2.1 链接自己改过的 V8：两种做法（20261219 更正）

1. **只替换目标文件**：官方静态库里 `ieee754.o`（Windows 为 `v8_libbase/ieee754.obj`）是独立目标文件，其他代码只通过 `v8::base::ieee754::*` 符号引用它。Linux arm64/x64、Windows x64 三份库都已确认有这个独立文件。编一个同名符号的替换文件放进库里即可，不用编整个 V8。只适合 Math 这类边界清楚的模块。【未验证】尚未实际替换、链接和运行。
2. **从源码编整个 V8**：fork `denoland/rusty_v8`，打补丁后产出三平台静态库，Moli 用 `RUSTY_V8_ARCHIVE` 链接。错误文本、语法错误、错误对象属性、递归错误类型要走这条路。官方 v152.2.0 发布时，我们需要的三个目标各用 7–15 分钟，但用的是大规格 runner 和编译缓存；【未验证】我们在免费 4 核 runner 上的冷编译耗时。之后每次升级 V8 都要重放补丁。

【事实】本仓库精简过的 `vendor/v8-152.2.0` 不含完整源码，不能直接设 `V8_FROM_SOURCE=1`。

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
| Math 函数 | 见 §3.6 | 见 §3.6 |
| 计时精度 | Firefox `performance.now()` 以 **1 毫秒**为步长，`timeOrigin` 为整数；Moli/Chromium 为 0.1 毫秒，`timeOrigin` 带小数 | 在 `moli-time` 的 Page 时钟按身份量化；同时核对 `event.timeStamp`、`Date.now()` |
| Canvas 文字度量 | Firefox `measureText` 宽度为 1/60 像素的整数倍（93.36666870117188），Chromium 为 93.365234375 | 按身份量化为 1/60；具体数值仍需真机数据 |
| 数字格式化、Date 解析与 toString | 本次 12 个数字格式与 15 个 `Date.parse` 输入三者一致 | 暂无需改；开发时扩大样本复核 |

### 3.6 Math 精度：根因与做法（20261219 复核，取代初稿的 FMA 推测）

`Math.cos(1e12)` 实测：Firefox 162、Chromium 130、Moli 都是 `0.7914463018528902`，Node 22 是 `0.7914463018528903`。差别来自各引擎用的数学库不同：

| 引擎 | 数学库 |
| --- | --- |
| Node 22（V8 12.4） | V8 旧 fdlibm，含 sin/cos |
| Chromium 130 | sin/cos 用 glibc 版，其余为 V8 旧 fdlibm |
| Moli（V8 15.2） | sin/cos/tan/exp/log/pow 等改用 LLVM libc；sinh/cosh/asinh/acosh/atanh 仍是 V8 公式，但底层调用 LLVM libc |
| Firefox 162 Linux | 自带 `modules/fdlibm`（FreeBSD 版）；pow 用系统数学库 |
| Firefox 162 **Windows** | 同上，但 **sin/cos/tan 也改用系统数学库**（偏好项 `use_fdlibm_for_sin_cos_tan` 在 Windows 默认为 false） |

- **现有 Chrome 身份没有发现问题**：V8 15.4（对应 Chrome 154）的 `ieee754.cc` 与我们链接的 15.2.124.1 完全相同。LLVM libc 的 13 个单参数函数和 atan2 在 2004 个输入上全部等于正确舍入的真值，所以这些结果不依赖平台。初稿猜测的 arm64 FMA 差异不成立：五个双曲函数按合并与不合并 FMA 各算一遍，都与 Moli 0 差异。【未验证】没有在真 Chrome 154 上跑过；15.4 的 LLVM libc 版本比 15.2 新。
- **版本注意**：V8 15.1 起才换成 LLVM libc，15.9 又改了 cosh 等函数。伪装的 Chrome 版本与所链接 V8 的数学库不同代时，精度会对不上。
- **Firefox 可以逐位一致**：把 Firefox 的 fdlibm 源码单独编译（pow 用 glibc），22 个函数 × 2004 个输入共 44088 个结果，与 Linux 版 Firefox 162 **0 差异**。该源码为 SunPro/FreeBSD 宽松许可。
- **剩下的缺口是 Windows 版的 sin/cos/tan/pow**：它们来自 Windows 系统库。必须先在真 Windows Firefox 上跑 `firefox-math-probe.html`，再决定怎么复现。
- **采用方案（20261219）**：不动 V8，只在选了 Firefox 的 Page 里用原生函数顶替有差异的 `Math` 成员，默认 Chrome 不安装、无开销。实施细节见交接文档工作包 W1；以下两条是备选的“替换 V8 目标文件”方案的取舍，仅供参考。
- **在 V8 层改的好处**：解释器、Maglev、TurboFan 和常量折叠走同一组函数，结果一致，也不用替换 JS 可见的 `Math` 函数对象。
- **待定的设计点**：这组函数是进程级的。若同一进程要同时开 Chrome 和 Firefox Page，需要按 isolate 选择；V8 后台编译线程也会做常量折叠，不能只靠线程局部变量切换。整个进程只用一种身份则没有这个问题。

> **范围（用户 20261219 决定）**：精度只做 JS 层，即 Math 与 `performance.now` 等时钟；§3.7 的排版、Canvas、SVG、音频等 DOM 数值不在范围内，仅留档。

### 3.7 精度差异总清单（20261219，`precision-probe.html` + `firefox-math-probe.html`）

对照：Firefox 162.0.1（Linux）、Moli S381、Chromium 130、Node 22.20（V8 12.4）。Chromium 130 偏旧，下表“现有 Chrome 身份”一栏需在真 Chrome 154 上复核后再改。

**Math（每函数 2004 个输入，数字为结果不同的个数）**

| 函数 | Moli 与 Node | Moli 与 Firefox | Firefox 与 Node |
| --- | --- | --- | --- |
| sin / cos / tan | 62 / 53 / 62 | 56 / 38 / 64 | 26 / 25 / 14 |
| asin / acos / atan / atan2 | 19 / 27 / 43 / 240 | 22 / 28 / 44 / 240 | 5 / 1 / 1 / 0 |
| sinh / cosh / tanh | 91 / 69 / 24 | 91 / 69 / 24 | 2 / 0 / 0 |
| asinh / acosh / atanh | 57 / 10 / 27 | 57 / 10 / 27 | 0 / 0 / 0 |
| exp / expm1 | 94 / 77 | 95 / 77 | 1 / 0 |
| log / log1p / log10 / log2 | 31 / 48 / 57 / 5 | 31 / 48 / 2 / 5 | 0 / 0 / 55 / 0 |
| cbrt / pow / hypot | 148 / 133 / 0 | 148 / 0 / 394 | 0 / 133 / 394 |
| sqrt / fround | 0 / 0 | 0 / 0 | 0 / 0 |

**Math 以外的 JS 数值**

| 项 | 差异 |
| --- | --- |
| `**` 运算符 | 与 `Math.pow` 同源：`Math.PI ** -100` 在 Firefox/Moli 为 `…0206e-50`，Node/Chromium 130 为 `…0204e-50`；`10 ** -5` 在后两者为 `0.000009999999999999999` |
| `toString(36)` 小数部分 | Firefox 与 Moli/Node/Chromium 不同；2、3、7、16 进制一致 |
| `Math.hypot` 三参数 | Firefox 与其余三者不同 |
| `NaN` 位模式 | `Math.log(-1)` 在 Node/Chromium 130 为 `7ffc…`，Firefox/Moli 为 `7ff8…` |
| `Math.random` 有效位数 | Firefox/Moli 53 位，Node/Chromium 130 为 52 位 |
| 一致项 | 十进制 `toString`、`toFixed`、`toPrecision`、`toExponential`、`toLocaleString`、长小数解析、`%`、Date 极值与解析；Moli 在优化编译前后结果不变 |

**DOM 数值（Firefox 与 Moli）**

| 项 | Firefox | Moli | 现有 Chrome 身份（对比 Chromium 130） |
| --- | --- | --- | --- |
| 排版长度单位 | 1/60 px（`14.2833px`） | 1/64 px（`14.2812px`） | 单位一致，但部分取整不同：`calc(1px * sin(1))` 为 `0.84375px`，应为 `0.828125px`；带 0.7px 边框的 33.333% 宽为 `259px`，应为 `258.984px` |
| `line-height` 计算值 | `18.3167px` | `18.3238px` | **不一致**，Chromium `18.3169px` |
| `transform` 计算值文本 | 6 位有效数字 | 完整 double | **不一致**，Chromium 也是 6 位 |
| 旋转后的 `getBoundingClientRect` | float32 | float32 | **不一致**（含上面的排版误差） |
| `canvas.lineWidth = 0.1` 回读 | `0.10000000149011612` | `0.1` | **不一致**，Chromium 同 Firefox |
| `canvas.globalAlpha = 0.1` 回读 | `0.10000000149011612` | `0.1` | 一致 |
| `canvas.font` 回读 | `13.3667px` | `13.37px` | 一致 |
| `AudioParam.value = 0.1` 回读 | `0.10000000149011612` | `0.1` | **不一致**，Chromium 同 Firefox |
| `BiquadFilter.gain.maxValue` | `3.4028234663852886e+38` | `1541.273681640625` | 一致 |
| `getFrequencyResponse` | 有结果 | 抛 `NotSupportedError` | **不一致**，Chromium 有结果 |
| SVG 路径长度/取点/`getBBox` | float32 | double | **不一致**，三者算法各不相同 |
| `DOMMatrix` | 一致 | 一致 | Chromium 130 在第 8 位起不同，是否为旧版行为待核实 |
| `performance.now`/`Event.timeStamp`/`mark` | 1 ms | 0.1 ms | 一致 |
| `performance.timeOrigin` | 整数 | 带小数 | 一致 |

CSS 颜色换算、`DOMMatrix` 文本与求逆、`input` 数值三者一致。`measureText` 在 Moli 未配置 Canvas 指纹时返回 0，不计入精度差异。

**未覆盖**：Canvas 像素、WebGL 着色器精度与像素、音频渲染结果、WebAssembly（含 relaxed SIMD）、CSS 动画插值、Windows 与 macOS 平台差异。

### 3.8 Math 与时钟补测（20261219，`js-precision-probe.html`）

- **Math 覆盖**：37 个函数中除 `random` 外都已逐值比较，8 个常量四个引擎全部一致。`abs/ceil/floor/round/trunc/sign/clz32/fround/sqrt/min/max/imul` 在 2019 个输入上四个引擎全部一致；`f16round/sumPrecise` Moli 与 Firefox 一致，Node 22 没有这两个函数；三参数 `hypot` 与 Firefox 有 147 个不同。
- **`Math.random`** 是随机值，只比较了有效位数（Moli/Firefox 53 位，Node 22/Chromium 130 为 52 位）。
- **38 个常见指纹输入**：Moli 与 Node、Chromium 130、Firefox 各有 6 个不同。

| 时钟 | Node 22 | Chromium 130 | Moli | Firefox 162 |
| --- | --- | --- | --- | --- |
| `performance.now()` 步长 | 纳秒级，无取整 | 0.1 ms | 0.1 ms | 1 ms |
| 典型值 | `30.477694` | `19.200000762939453` | `4.600000000000001` | `408` |
| `timeOrigin` | `…654.628` | `…526.2`（取整到 0.1） | `…716.8843`（**未取整**） | 整数 |

**现有 Chrome 身份的两处时钟差异（已由 S383 修复并在 arm64 验收，上表 Moli 列为修复前的值）**：

1. `timeOrigin` 没有取整到 0.1 ms。Chromium 对它调用 `ClampTimeResolution`。
2. `performance.now()` 与 `Event.timeStamp` 的浮点尾差量级不对。Chromium 用“开机以来的毫秒数”两个大数相减，尾差随开机时长变大（本机约 1e-6）；Moli 的单调零点是进程启动时刻（`moli-time/src/resolution.rs` 的 `ZERO`），尾差只有 1e-14，相当于机器刚开机。修法是给零点加一个合理的开机时长偏移，并让 Page 之间保持一致。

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
S382.5（可选）从源码编 V8：错误文本、语法错误文本、错误对象属性、InternalError（Math 不依赖本阶段，见交接文档 W1）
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

1. 目标强度：只求“常规检测看不出”（做到 S382.4），还是要面对强检测（还要做 S382.5 从源码编 V8，且 §2 #7 仍无法消除）？
2. 是否能提供一台 Windows（最好也有 Mac）运行真实 Firefox 162，用于 S382.0 采集？
3. 先单独交付 S382.1（纯 HTTP 场景）吗？
4. 已不需要决定：Math 采用按 Page 安装的原生顶替，同一进程可混用 Chrome 与 Firefox。
