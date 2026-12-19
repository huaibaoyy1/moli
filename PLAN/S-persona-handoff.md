# S384 浏览器身份改造：总交接文档

> 状态：调研完成，**尚未开发**（20261219）。本文是接手入口，写给没有看过聊天记录的人。
> 标注：【事实】已实测或有源码依据；【推测】未证实；【观点】建议。

## 1. 目标与已定事项

用户要通过一个 Page 配置项切换浏览器身份，不写就保持现在的 Windows 版 Chrome 154。

**用户已定，不要再问或推翻：**

- 不引入 Gecko、SpiderMonkey 或 WebKit 引擎，只在 Moli（V8 + Rust）内改。
- `window.huaibao` 不隐藏，现有页面调用必须照常可用。
- 精度只做 JS 层，即 Math 与 `performance.now` 等时钟；排版、Canvas、SVG、音频的数值精度不做。
- 默认 Chrome 身份不能变慢、不能改变行为。

**【观点】推荐但用户未确认：** Math 按 Page 原生顶替，不改 V8（W1）；配置名 `browser`（§4）；先做 Firefox，再做 Safari。

**仍需用户决定或提供：**

1. 是否开始开发，以及先做哪个工作包。
2. Windows 与 Mac 真机采集（§6）。没有真机数据的项只能标“未验证”。
3. 是否从源码编 V8（W7）。不做的话，引擎报错会暴露 V8。

## 2. 四种身份的现状

| 身份 | 现在能不能用 | 最大缺口 |
| --- | --- | --- |
| Windows 版 Chrome 154 | 能，当前默认 | 无本次任务；时钟问题已由 S383 修复 |
| Mac 版 Chrome 154 | **大部分能，靠现有配置拼** | 需要真机数值；几处小改动见 W6 |
| Firefox 162 | 不能 | 网络、请求头、API 表面、Math、时钟、报错 |
| Safari 27 | 不能 | 同上，且 Math 必须有 Mac 数据 |

### 2.1 Mac 版 Chrome（引擎相同，只差平台数据）

【事实】用 `scripts/gc-bench/mac-chrome-check.cjs` 实测 S383 SDK，下列出口用公开配置即可一致变为 macOS：UA、`appVersion`、`navigator.platform`（`MacIntel`）、`userAgentData` 及高熵值、Worker 内的同名字段、`Sec-CH-UA*` 请求头、屏幕尺寸与 `colorDepth`。

【事实】仍有问题的出口：

| 项 | 现状 | 处理 |
| --- | --- | --- |
| `matchMedia('(color:10)')`、`(color-gamut: p3)` | 配了 `colorDepth: 30` 仍为 false，自相矛盾 | 改代码，W6 |
| `speechSynthesis.getVoices()` | 缺省是 3 个 Microsoft 语音 | 配 profile；W6 补 Mac 缺省 |
| 滚动条宽度 | 固定 15px；Mac 触控板用户通常为 0，接鼠标时为 15 | 加配置，W6 |
| 系统字体 `-apple-system` 等 | 落到宿主字体 | 需真机度量数据 |
| WebGL 渲染器、Canvas | 未配 profile 时为空 | 用现有 `fingerprint.profile`，需真机数据 |

【事实】TLS 不受平台影响：代码固定传 `wreq_util::Platform::Windows`，但同时关闭了模板请求头，该参数只影响模板的 UA/请求头。
【推测】Math 与 Windows 版一致：V8 主要函数返回正确舍入值，与平台无关（依据见 Firefox 计划书 §3.6）。

### 2.2 Firefox 162

对照数据、差异清单与依据见 [S-firefox-persona.md](S-firefox-persona.md)：§2 为 V8 内部项，§3.1 网络，§3.2 身份数据，§3.3 API 表面，§3.4 内建行为，§3.6 Math，§3.8 时钟。

### 2.3 Safari 27

【事实】Safari 当前正式版是 27.3（MDN 兼容数据 8.1.14），wreq-util 锁定版本的模板最高只到 26.4，网络层要靠真机数据覆盖字段。

【事实】对照物是 Ubuntu 的 `libjavascriptcoregtk-bin` 2.52.6（Safari 的 JS 引擎，无 DOM），用 `scripts/gc-bench/jsc-oracle.cjs` 运行：

| 项 | Safari 引擎 | Moli |
| --- | --- | --- |
| 23 个常见报错文本 | 例：`null is not an object (evaluating 'null.x')`、`Can't find variable: x` | **23 个全部不同** |
| 语法错误 | 18 个片段中 8 个结果不同，其中 2 个是 `using` 语法不被支持 | — |
| 错误对象自有属性 | `message, line, column, sourceURL, stack` | `stack, message` |
| `Error.stackTraceLimit` | 100 | 10 |
| 调用栈格式 | `innerFn@url:38:42`，末尾有 `global code@…`、`eval code@` | `Error: s\n    at innerFn (…)` |
| 递归溢出 | `RangeError: Maximum call stack size exceeded.`（多一个句点） | 无句点 |
| 原生函数 `toString` | 多行格式；getter 保留 `get `；bound 函数带原名 | 单行 |
| 内建属性顺序 | 17 个对象全部不同 | — |
| 缺少的内建 | `Temporal`、`Symbol.dispose`、`DisposableStack`、`AsyncDisposableStack` | 有 |
| `Intl.supportedValuesOf` | collation 12、currency 305、numberingSystem 69、timeZone 445 | 10、159、78、418 |
| 数字格式化、Date 解析 | 与 Moli 一致 | — |

【事实】**Safari 的 Math 直接用操作系统数学库**：jsc 与 Moli 的逐函数差异数，和本机 glibc 与 Moli 的差异数逐项相同，只有 `pow` 例外（59 处，它有自己的实现）。所以 Linux 上的 jsc 数值不能当 Safari 用。
【推测】macOS 的数学库不开源，无法像 Firefox 那样直接编译源码复现。可选：在 Mac 上大量采样，反推算法；或只对常见检测输入给出准确值，并明确标注其余输入不准。两者都要先有真机数据，目前没有可靠方案。

【事实】wreq-util 锁定版本已有 `Safari26_4` 等模板，UA 固定为 macOS；Safari 的 TLS 与 HTTP/2 尚未与真机对照。Safari 的 API 表面只有由 MDN 数据推得的名单（§2.4），navigator、时钟步长、请求头均未采集。

### 2.4 API 差异完整清单

目录 `doc/references/persona-surface/`，由 `surface-probe.html` 与 `surface-diff.cjs` 生成，不要手改：

| 文件 | 内容 | 依据 |
| --- | --- | --- |
| `FIREFOX_API_DIFF.md` | Window 与 Worker 的逐接口差异：要补、要删、描述符不同、父接口不同、CSS 属性 | 真 Firefox 162 实测 |
| `firefox-surface.json` | Firefox 每个接口的全部成员，含**准确顺序**、描述符、方法 `length`、常量值 | 同上，安装表面时以此为数据源 |
| `SAFARI_API_DIFF.md` | 要补、要删的接口与成员 | MDN 兼容数据推得，**非真机**；同法预测 Firefox 时成员 98.9% 一致 |

Firefox 的工作量（Window）：新增接口 24 个、其他全局 21 个；去掉接口 269 个、其他全局 44 个；704 个共有接口中 202 个成员不同，要补 614 个成员、去掉 1520 个；368 个接口的原型顺序不同。Worker 另需处理 95 个新增、29 个多余的全局。

Mac 版 Chrome 的 API 表面【推测】与 Windows 版基本相同，尚未在 Mac 真机核对。

### 2.5 覆盖表：查了什么，没查什么

| 方面 | Firefox | Safari | Mac 版 Chrome |
| --- | --- | --- | --- |
| API 名单（接口、成员） | 全量实测（Linux 版） | 由 MDN 推得 | 未在真机核对 |
| 成员顺序、描述符、Worker 表面 | 实测 | **没有** | 未在真机核对 |
| API 的**行为**（返回值、事件顺序、抛错） | 只查了探针覆盖的常见项 | **没有** | 未查 |
| JS 引擎（报错、栈、toString、内建顺序、Intl 数量） | 实测 | 实测（jsc） | 与现有身份相同 |
| Math | 实测（Linux 版），Windows 缺 4 个函数 | 只知来源，**没有数值** | 【推测】与现有相同 |
| 时钟 | 步长已测，抖动未测 | **没有** | 与现有相同 |
| TLS | 实测 | **没有**（只有模板） | 与现有相同 |
| HTTP/2 帧 | **没有**（只有模板） | **没有** | 与现有相同 |
| HTTP 请求头 | 五类请求实测；预检、表单、WebSocket、Worker 请求未测 | **没有** | 已实测 |
| navigator、screen、window 取值 | 实测（Linux 版） | **没有** | 已能配置，缺真机值 |
| CSS | 属性名实测，`supports` 只测 28 项 | **没有** | 未查 |
| Canvas、WebGL、音频、字体、媒体解码 | **没有可用数据**（服务器无 GPU） | **没有** | **没有** |
| SharedWorker、ServiceWorker 表面 | **没有** | **没有** | 未查 |
| WebAssembly、WebRTC SDP | **没有** | **没有** | 未查 |

标“没有”的项，开工前必须先采集，不能按经验填。

### 2.6 现有 Chrome 身份的缺陷（对照时发现，未修）

这些与 Firefox/Safari 无关，但影响当前产品，建议最先修：

1. **WebGL 常量大面积为 0**【事实】：`WebGLRenderingContext` 的 298 个常量有 251 个错写成 0，`WebGL2RenderingContext` 的 559 个有 453 个错写成 0，例如 `LINES` 应为 1、`STENCIL_BUFFER_BIT` 应为 1024；少数常量本来就是 0，不要误改。对照值来自 Chromium 130，与 Firefox 162 没有冲突。源码里直接写成 `value = 0u32`（`context_bootstrap/media_file_template/webgl/webgl_{1_0,1_1,2_0,2_1}.rs`）。正确值取 `firefox-surface.json` 或 Khronos 规范。
2. **Dedicated Worker 缺全局**【事实】：Chromium 130 的 Worker 有 313 个全局，Moli 有 214 个，缺 128 个，如 `URLPattern`、`PerformanceObserver`、`DOMMatrix`、`MediaSource`、`VideoDecoder`、`GPU*`、`USB*`，逐个用 `in self` 复核均取不到。名单见 `doc/references/persona-surface/CHROME_WORKER_GAPS.md`。
3. 少量方法 `length` 与描述符和 Chromium 130 不同，如 `Document.importNode`（2 对 1）、`XPathResult` 成员不可枚举；改前须在真 Chrome 154 上复核。
4. `IntersectionObserverEntry.time` 返回 epoch 时间，见 `PLAN/DEBT.md`。

## 3. 工作包

每个工作包单独提交、单独验收。“依赖”未满足时不要开工。

### W0 配置项与身份类型（所有身份的前置）

- 内容：新增 `browser` 配置，把它传到网络层、renderer 的所有 Realm 和 Worker。
- 文件：`moli-browser-profile/src/page_options.rs`（`PageEnvironmentOptions`）、`emulation.rs`（现为只支持 `chrome_*` 的 `ChromeEmulation` 封闭枚举）、`identity.rs`、`bindings/node/index.d.ts`、`Huaibao/MOLI_CONFIGURATION.md` 及示例。
- 规则：缺省为 Chrome；`browser` 与 `userAgent`、`emulation`、`userAgentData` 互相矛盾时创建即报错，不静默改写。
- 验收：不传时 `firefox-oracle.cjs moli` 的结果与改前逐字段相同。

### W1 Math（Firefox）

- 依赖：W0。
- 内容：只在 Firefox Page 里顶替 21 个函数：`sin cos tan asin acos atan atan2 sinh cosh tanh asinh acosh atanh exp expm1 log log1p log10 log2 cbrt hypot`。其余成员已与 Firefox 一致，不要动。
- `pow` 与 `**` 不用换：`pow` 在 2004 个输入上与 Linux 版 Firefox 0 差异。
- 算法来源：Firefox 仓库 `modules/fdlibm/src`（SunPro/FreeBSD 宽松许可，保留文件头）。**直接编译原 C++ 源码，不要手工移植成 Rust**：已验证原源码编译后 44088 个结果 0 差异（pow 用 glibc）。必须加 `-ffp-contract=off`，否则 arm64 会合并 FMA。
- `hypot` 三个及以上参数不是 fdlibm，而是 `js/src/builtin/Math.cpp` 里的 `hypot_step` 循环，需照该算法写。
- 编译落点：参考 `vendor/v8-152.2.0/moli_build/bootstrap.rs` 的 `build_moli_v8_ext`，或单独 crate 用 `cc` 编译；新增构建输入须同步 `.github/scripts/check-core-inputs.mjs`。
- 安装点共四处，必须全部覆盖，且与时区/locale 是否配置无关（现有 `date_locale_runtime::install` 就在这些位置）：
  - 主文档 `moli-renderer-v8/src/script_vm/document_settings.rs`
  - 子 Realm/iframe `script_vm/post_parse.rs`（注意 `MainDefault` 分支不在此安装）
  - `window.open` `script_vm/related_page.rs`
  - Worker `worker/thread/bootstrap.rs`
- 替换方式：在原属性上改值，保持属性顺序与描述符（可写、可配置、不可枚举）；函数无 `prototype`、不可 `new`，`name`、`length` 不变。可参考 `context_bootstrap/date_locale_runtime/bindings.rs`，但 Math 成员不是构造器，不要套用 `replace_constructor_natively`。
- 参数转换要保持规范行为：缺参得 `NaN`，`Symbol`/`BigInt` 抛错，`valueOf` 的副作用与次数不变。
- 性能：V8 的快速 API 调用（vendored `src/fast_api.rs`）在本仓库尚未使用过，可用来降低开销。先测普通回调的耗时再决定。
- 验收：`PROBE_HTML=firefox-math-probe.html` 与 `js-precision-probe.html` 对 Firefox 0 差异；Window、iframe、Worker、`window.open` 各测一次；Chrome Page 的 `Math.sin` 仍是 V8 原函数；同进程两种 Page 并行互不影响；记录 Firefox Page 热循环的前后耗时。
- 已知缺口：Windows 版 Firefox 的 `sin/cos/tan/pow` 用系统库，须有真机数据才能定。

### W2 时钟（Firefox）

- 依赖：W0。
- 内容：`performance.now`、`Event.timeStamp`、`mark` 步长 1ms，`timeOrigin` 为整数。
- 文件：`moli-time/src/resolution.rs` 的 `TimeClamper::clamp` 精度目前只有 100/5µs 两档，由 `isolated: bool` 决定；调用方在 `context_bootstrap/shared/time.rs` 与 `worker/global_scope/performance.rs`。
- 注意：是否随机抖动、跨源隔离时的精度尚未采集，先补探针，不要照搬 Chrome 的收敛算法。
- 验收：`scripts/gc-bench/s383-accept.cjs` 在 Chrome 下仍 13/13；Firefox 另写对照。

### W3 网络与请求头（Firefox）

- 依赖：W0。可单独交付给只发 HTTP 的场景。
- TLS/HTTP2：`moli-fetch/src/wreq_transport/emulation.rs`。模板最高到 Firefox152，曲线要去掉 `ffdhe2048/3072`，其余与 162 实测一致。
- 请求头：顺序表在 `moli-fetch/src/wreq_transport.rs`（约 369 行）；各类 `Accept`、`Upgrade-Insecure-Requests`、`Sec-Fetch-Storage-Access` 在 `moli-fetch/src/blocking/mod.rs`（约 317、397、511 行）；Client Hints 在 `moli-fetch/src/client_hints.rs`。Firefox 的目标值见计划书 §3.1。
- Firefox 下关闭 Client Hints、`dnt`、`Sec-Fetch-Storage-Access`。
- 验收：`tls-hello-capture.cjs` 逐字段一致；五类请求（文档、脚本、图片、fetch、XHR）的头名、大小写、顺序、取值一致；HTTP/2 帧需先补采集工具。

### W4 JS 内建行为（Firefox）

- 依赖：W0。清单见计划书 §3.4：`Function.prototype.toString`、调用栈格式、`stackTraceLimit`、脚本创建的错误对象属性、`InternalError`、内建属性顺序、`Iterator.zip`、`Promise.allKeyed/allSettledKeyed`、`Intl`。
- 栈格式用原生 `set_prepare_stack_trace_callback`；`window_events/console.rs` 已临时占用它并会还原，两处要兼容。
- 验收：`firefox-diff.cjs` 的 `fnToString`、`stack`、`errorStatics`、`builtinOrder`、`features`、`intl` 分区只剩 §2 列出的 V8 内部项。

### W5 navigator 与 API 表面（Firefox，最大一块）

- 依赖：W0 和真机采集。
- 身份默认值：`moli-browser-profile/src/window_surface.rs`；`window.chrome` 安装：`context_bootstrap/chrome_runtime.rs`；全局表：`context_bootstrap/global_surface/global_surface_data_00.rs`、`_01.rs`。
- 内容：仅 Moli 有的 313 个全局属性按身份不安装，仅 Firefox 有的 45 个补真实行为，原型成员按 Firefox 顺序安装。名单、顺序与描述符用 `doc/references/persona-surface/firefox-surface.json`，行为按 Firefox 的 `dom/webidl` 与规范实现，不手抄名单。
- 验收：`globals`、`protoChains`、`navigator`、`windowProps` 分区 0 差异，Chrome 身份回归不变。

### W6 Mac 版 Chrome

- 依赖：可以不等 W0，现有配置已能表达大部分字段。
- 代码改动：`matchMedia` 的 `color`、`color-gamut` 与 `colorDepth` 一致；`moli-layout/src/scrollbar.rs` 的 `DEFAULT_SCROLLBAR_THICKNESS` 改为可配置；`speech_synthesis.rs` 的 Mac 缺省语音。
- 数据与文档：用真机数据做一份完整 profile 示例，写进 `Huaibao/examples/`。
- 验收：`mac-chrome-check.cjs` 加断言，和真机逐项对照。

### W7 从源码编 V8（可选）

- 用途：报错文本、语法错误、引擎抛出的错误对象属性、`InternalError`。只有它能解决这些。
- 做法：fork `denoland/rusty_v8`，产出三平台静态库，用 `RUSTY_V8_ARCHIVE` 链接。仓库里精简过的 `vendor/v8-152.2.0` 缺源码，不能直接 `V8_FROM_SOURCE=1`。
- 按身份切换报错文本需要让 V8 知道当前 isolate 的身份，这部分还没有设计。
- 即使完成，执行耗时、JIT 与 GC 特征仍与 Firefox/Safari 不同。

### W8 Safari

- 依赖：W0、W3–W5 的通用机制，以及 Mac 真机采集。开工前先补齐 §2.3 中未采集的项，再用真机的 `surface-probe.html` 结果替换 `SAFARI_API_DIFF.md`。

**【观点】推荐顺序**：先修 §2.6 的 1、2 → W0 → W1、W2 → W3 → W4 → W5；W6 可随时插入；W7、W8 最后。W1 单独完成时 UA 仍是 Chrome，反而自相矛盾，所以 `browser: 'firefox'` 在 W5 完成前须在文档标为“未完成”。

## 4. 配置设计（建议，未实现）

```js
await browser.newPage({ browser: 'firefox' }); // 缺省 'chrome'；将来可加 'safari'
```

平台（Windows/Mac）不放进 `browser`，由现有的 `userAgent`、`userAgentData`、`fingerprint` 决定。Safari 只有 Apple 平台。

## 5. 环境与复现

- 分支 `claude/webidl-template-leak`；服务器没有 Rust 工具链，改 Rust 后用 `gh workflow run build-core.yml --repo huaibaoyy1/moli --ref <分支>` 编译，下载 `huaibao-node-linux-arm64` 验收。逐任务盯，任一失败立即处理。
- 只依赖标准库的文件（如 `moli-time/src/resolution.rs`）可在临时目录装 Rust，用 `rustc --edition 2024 --test` 单独跑单测。
- Firefox：从 Mozilla 官方下载 162.0.1 Linux aarch64 包并核对 SHA512，解压即用。
- jsc：`apt-get download libjavascriptcoregtk-bin libjavascriptcoregtk-6.0-1`，`dpkg -x` 解到临时目录，设 `LD_LIBRARY_PATH`，不安装到系统。

```bash
node scripts/gc-bench/firefox-oracle.cjs firefox ff.json <firefox路径>
node scripts/gc-bench/firefox-oracle.cjs moli moli.json <SDK目录>
node scripts/gc-bench/firefox-diff.cjs ff.json moli.json
PROBE_HTML=firefox-math-probe.html node scripts/gc-bench/firefox-oracle.cjs firefox math-ff.json <firefox路径>
PROBE_HTML=js-precision-probe.html node scripts/gc-bench/firefox-oracle.cjs moli js-moli.json <SDK目录>
PROBE_HTML=surface-probe.html node scripts/gc-bench/firefox-oracle.cjs firefox surf-ff.json <firefox路径>
PROBE_HTML=surface-probe.html node scripts/gc-bench/firefox-oracle.cjs moli surf-moli.json <SDK目录>
node scripts/gc-bench/surface-diff.cjs surf-ff.json surf-moli.json <BCD的data.json> doc/references/persona-surface
node scripts/gc-bench/tls-hello-capture.cjs firefox tls-ff.json <firefox路径>
LD_LIBRARY_PATH=<库目录> node scripts/gc-bench/jsc-oracle.cjs <jsc> <输出目录>
node scripts/gc-bench/mac-chrome-check.cjs <SDK目录>
node scripts/gc-bench/s383-accept.cjs <SDK目录>
```

BCD 用 `npm pack @mdn/browser-compat-data` 取得，解压后用其中的 `data.json`。

其余原始采集结果在本机 `doc/evidence/firefox-oracle-20261219/`，不入库；换机器需用上面的命令重采。

**回归基线**：每个工作包完成后，Chrome 身份须通过 `scripts/gc-bench/` 下 `s373/s376/s378/s381/s383-accept.cjs`、`s380-isolation-check.cjs`、`s380-temporal-check.cjs`、`scripts/huaibao-clock-regression.mjs`、`scripts/worker-clock-barrier-regression.cjs`、`scripts/huaibao-input-regression.cjs`。两个时钟脚本要先把 SDK 的 `build/` 放到 `bindings/node/build`，`huaibao-clock-regression.mjs` 还需把动态库放到 `target/quick-dev/`，跑完删除。

## 6. 真机采集清单

| 机器 | 要采什么 | 给谁用 |
| --- | --- | --- |
| Windows + Firefox 162 | 四个探针页（`firefox-probe`、`firefox-math-probe`、`js-precision-probe`、`surface-probe`）、Canvas/WebGL/音频/字体 | W1 的四个函数、W5 |
| Mac + Chrome 154 | 同上，外加 `matchMedia`、语音列表、滚动条 | W6 |
| Mac + Safari 27 | 同上，外加 TLS、HTTP/2、请求头 | W8 |
| Windows + Chrome 154 | `js-precision-probe` | 复核现有默认身份 |

【未完成】目前的采集脚本会自己启动本机浏览器，没有给真机用户用的入口。真机采集前要先做一个只监听、不启动浏览器的模式，并说明如何导出结果。
