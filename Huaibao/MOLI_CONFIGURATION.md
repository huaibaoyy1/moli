# Moli 配置使用手册

Browser/Page的并行、独立配置和关闭边界见[Page并行手册](HUAIBAO_PAGE_CONCURRENCY.md)。

本手册是当前用法的固定入口，涵盖原生库加载、Page创建、指纹和可选构建能力；不按任务日期追加更新流水。变更原因、旧新行为、迁移和验收记录见[Moli更新记录](../doc/references/MOLI_IMPROVEMENTS.md)。Huaibao运行控制见[Huaibao使用手册](HUAIBAO_CONTROLS.md)，其变更另记[Huaibao更新记录](../doc/references/HUAIBAO_UPDATES.md)。

当前Canvas和统一PageOptions需要含相应实现的新Core/EXE。已有quick限定行为证据见Canvas报告（内部历史记录：`doc/reports/CANVAS_BACKENDS_20261019.md`）和统一输入报告（内部历史记录：`doc/reports/PAGE_OPTIONS_UNIFIED_20261019.md`）；旧release产物不会因文档更新自动获得能力。状态与历史以更新记录、实际构建和证据为准。

## 配置放在哪里

| 层级 | 入口 | 作用与边界 |
| --- | --- | --- |
| 原生库加载 | Node `createBrowser({libraryPath})` | 选择Core DLL/so/dylib；不是PageOptions，不传给createConfiguredPage |
| 开发DLL CPU采样 | browser.huaibao.diagnostics.cpu.start()/stop() | 默认关闭，开发版宿主专用；release编译期移除，见 [性能诊断](HUAIBAO_DIAGNOSTICS.md) |
| Page创建 | DLL `browser.newPage(options)`；CDP helper `createConfiguredPage(cdp, options)` | 两者原样使用同一份JSON配置，无需删除mode或转换profile |
| 指纹内容 | PageOptions.fingerprint.file/profile | 按 cap 选择已有分区。完整消费点、语音数组和可运行文件见 [Page 指纹配置](PAGE_FINGERPRINT.md) |
| 运行控制 | Window的huaibao或Node的page.huaibao | 时钟、timer、输入、网络等扩展；见Huaibao使用手册，不是Page创建参数 |
| 深层DOM查询 | 页面 `huaibao.dom`；DLL通过 `page.evaluate()` 调用 | 无PageOptions开关、无需CDP，需包含实现的匹配产物；真实节点在页面Realm内使用，见 [原生DOM查询](HUAIBAO_DOM.md) |
| 逻辑时间跳读 | `huaibao.clock.shift(deltaMs)` / Node同名方法 | 丢到期Window timer、不执行回调，保留Worker/input；结束冻结，再显式advance业务周期，见 [时钟分册](HUAIBAO_CLOCK.md#clock-shift) |
| 元素原生点击/按下释放 | 页面 `huaibao.input`；Node同名方法传CSS | 嵌入Page默认按需真实布局，几何请求可能产生真实布局CPU/内存成本；CLI需`--layout`，见 [输入分册](HUAIBAO_INPUT.md#input-click) |
| WebIDL 调试与函数创建 | dev/release Window 和 iframe 的 `huaibao.webidl`，以及 DLL 宿主的 `page.huaibao.webidl.run()` | 接管、转发、重排和创建原生函数，Realm 和示例见 [WebIDL 手册](HUAIBAO_WEBIDL_DEBUG.md) |
| 原生调用日志 | `moli serve --trace 1 --trace_stack top` | 默认关闭，按进程启用。启动和日志输出见 [原生 WebIDL 调用日志](#dev原生webidl调用日志) |
| 构建可选能力 | 产品Cargo feature | 决定后端是否可用；运行时选择不能移除已链接代码 |
| CLI/CDP启动参数 | `build-windows.bat help`、dev CLI `--help`及[中文首页](../docs/README.zh-CN.md) | CLI/CDP/WebDriver是dev入口；DLL运行直接走原生，不要求CDP |

配置应是普通 JSON 数据，可选字段不用时省略。外层 PageOptions 和 fingerprint 封装按各自 schema 校验，未知字段、类型错误或来源冲突可导致创建失败。内层 `fingerprint.profile` 是开放对象，各原生 API 只读取已接入的字段。`browserContextId` 由 CDP helper 内部生成。

执行路径：

```text
Core/连接就绪 -> 读取PageOptions -> 原生校验/读取资产 -> 创建初始Realm -> 导航/运行 -> 关闭Page/Browser
                  [前置Core]       [前置配置]           [前置准备成功]
                    失败 -> 拒绝创建，修正配置后可重试；CDP清理本次Context
```

## PageOptions 参数

| 字段 | 合法输入、缺省行为 | 生效范围、错误和限制 |
| --- | --- | --- |
| baseDir | 路径字符串；省略/null取进程工作目录 | 指纹、套件、资源相对文件的共同基准。建议示例显式固定目录；与libraryPath相对路径的解释分开 |
| proxy | 代理字符串；省略/null不指定Page代理 | 与canvasBackend同级，每Page独立，不放入fingerprint |
| canvasBackend | profile / original / tiny-skia；省略/null为profile | 每Page固定；导航、iframe、Dedicated Worker继承。未知/未编入后端拒绝，详见下节 |
| audioRendering | boolean；省略为false，null/非布尔拒绝 | false保留接口及profile输出，缺值为零；true显式启用现有音频计算。Page/iframe继承，Dedicated Worker不暴露WebAudio，详见[配置输出模式](HUAIBAO_PROFILE_RENDERING.md) |
| rendering | {layout?,styles?,fonts?}，成员boolean、省略true；对象null/成员null/未知字段拒绝 | 独立关闭几何、样式匹配/继承和字体；创建/reset生效，主文档/iframe继承，Worker继承字体开关，见[完整合同与例子](HUAIBAO_RENDERING_OPTIONS.md) |
| emulation | 内置chrome_*字符串或{file: 路径}；省略/null默认chrome_154 | 只选TLS/H2，不随UA版本变化；未知内置名称、坏文件/字段拒绝。完整集合与文件格式见[传输套件](PAGE_EMULATION.md)、[外部文件](EXTERNAL_EMULATION.md) |
| userAgent | 可选非空字符串 | 顶层决定请求UA及Navigator，不从profile旧userAgent补齐；非法头字符拒绝 |
| acceptLanguage | 可选语言字符串；无覆盖时通常为en-US,en;q=0.9，有profile语言偏好时按原生规则形成基础身份 | 顶层显式值优先；禁止NUL/CR/LF；profile.language/languages仍按自身读取规则参与可见值 |
| country | 两字母国家/地区码；首尾空格会去除，按ASCII大写匹配；内部表覆盖用户提供的232个码 | 默认推导locale、IANA时区和Accept-Language；`us`、`Us`、`US`等价。每个Page独立生效，同一进程里不同Page可设不同国家；推导出的locale/时区作用范围见下两行 |
| locale | 可选BCP47语言标签，例如`ja-JP`、`zh-Hant-TW`；大小写会规范化，`en_US`这类非BCP47写法或非法标签使`newPage()`/`reset()`报错；省略时使用country映射 | 设为本Page省略locales时的默认locale：全部Intl服务（Collator、DateTimeFormat、DisplayNames、DurationFormat、ListFormat、NumberFormat、PluralRules、RelativeTimeFormat、Segmenter），`Date`/`Number`/`BigInt`/数组/Temporal的`toLocaleString`系列，`String`的`localeCompare`/`toLocaleUpperCase`/`toLocaleLowerCase`，以及`Date#toString`括号内时区名的语言；历法、数字系统、12/24小时制随之变化。页面显式传入且受支持的locale优先。可单独使用（不传country/timeZone也生效），不改变时区，也不改变`navigator.language`；有country时Accept-Language按此locale推导。优先级：显式locale > country默认 > 系统默认。iframe与Dedicated Worker继承，Page之间独立 |
| timeZone | 可选 IANA 时区字符串，省略时可由 `country` 推导 | `newPage()` 或 `reset()` 校验后应用于 Page 的 `Date`（本地时间、`toString` 括号内时区名）、Intl 默认时区、`Temporal.Now` 和 `document.lastModified`，iframe 与 Dedicated Worker 继承，Page 之间独立。显式传给 Intl/Temporal 的时区优先，开发协议的进程级时区覆盖是独立入口 |
| countryPolicy | `{locale,timeZone,acceptLanguage,navigatorLanguage}`布尔开关，默认`true,true,true,false` | 控制国家配置分别影响Intl/Date、时区、请求Accept-Language和Navigator语言；`navigatorLanguage`默认关闭，避免国家配置隐式改写`navigator.language/languages` |
| userAgentData | brands/mobile/platform必填，高熵字段可选 | 必须同时给非空userAgent；同一份输入供Navigator和Client Hints，实际发头受请求策略约束 |
| memory | {jsHeapSizeLimit: 正JS安全整数}，单位字节；省略/null保留原V8可见上限 | 只改performance.memory/console.memory可见上限，不扩大真实V8堆。memory对象内的null、0、负数、小数或超安全整数拒绝 |
| workerGlobalCount | 1..100000整数；省略/null关闭数量填充 | Worker原代码前五层own字符串键总数目标，低于原生基数时Worker启动报错；只补函数数量，不实现完整API。见[Worker数量配置](HUAIBAO_WORKERS.md) |
| workerBackends | 对象，`fileChecksum` 为 `js` 或 `native`，省略或 `{}` 选 JS；null/未知字段拒绝 | EXE CDP与DLL共用Rust提取和旧版SHA状态字计算。范围0..max(本轮同TARGET源码最大END,查表值)，忽略原起点；整数/小数计时值不参与计算。首次Worker收字符串/false消息，真实错误走error；宿主可订阅命中及未知宽度详情，见[完整合同](HUAIBAO_WORKERS.md#file-checksum-backends)和[宿主事件](HUAIBAO_WORKERS.md#native-file-checksum-callbacks)。Page创建时冻结配置，导航重置任务登记 |
| autoAdvanceClock | boolean；省略/false关闭，true在Page创建时启用自动虚拟时钟 | 在初始Document设置安装前生效；自动推进到已登记逻辑timer的下一个期限，保留原有task/microtask顺序。网络、宿主超时和CPU任务仍按真实调度，不会被伪造完成；已登记未完成子资源请求时不跨过网络边界 |
| fingerprint | name/cap及file/profile二选一；mode可选 | mode缺省full，支持emulation-only；读取/JSON/root/名称/cap/模式错误拒绝。见下节 |
| network | 可选对象，支持 `timeoutMs`、`maxRetries`、`rules`；省略或 `null` 沿用现有网络行为 | Node/DLL PageOptions，单个请求独立匹配和计时，字段、失败回调和示例见 [Page HTTP 策略](HUAIBAO_NETWORK.md#page-http-policy) |
| resources | local/localDir/allowUrls/blockUrls/blockTypes/cacheDir/reuseUrls；省略使用原资源策略 | [子字段、分支与完整用例](#resources-逐项配置与示例)，含互斥、缓存依赖及优先级 |

完整字段形状见[Node类型声明](../bindings/node/index.d.ts)、[原生PageOptions](../moli-embed/src/options.rs)；当前行为以实现和验收证据为准，不以源码旧注释推断默认版本。

## Canvas 后端选择

```js
const original = await browser.newPage({canvasBackend: 'original'});
const tiny = await browser.newPage({canvasBackend: 'tiny-skia'});
const configured = await browser.newPage(); // 默认profile；不分配画布像素后备。
```

上述代码假定browser已创建，返回三个独立Page，使用后分别close。上述选择均不返回额外控制器；没有公开的页面后端内部状态对象。

| 选择 | 行为 |
| --- | --- |
| profile | 只按指纹配置返回结果，缺值为typed空值；不绘制或编码，不分配画布像素后备 |
| original | 原有Canvas绘制路径；用于保留原实现和做对照 |
| tiny-skia | 用tiny-skia处理已支持的图形路径及线性渐变；必须编入canvas-tiny-skia |
| 省略/null | 与profile相同 |

统一DLL/CDP PageOptions默认profile，同一Page导航、iframe和Dedicated Worker继承。reset省略字段沿用上次配置，指定字段才替换；只能在创建/reset配置，不在运行中切换。基础Rust底层直接select(None)及未应用PageOptions的裸CLI仍走原生路径，不代表宿主默认。完整返回合同、查表键及可运行例子见[Canvas与音频配置输出](HUAIBAO_PROFILE_RENDERING.md)。

tiny-skia当前接管矩形、已有路径fill/stroke/strokeRect、圆弧/贝塞尔转换、描边和线性渐变；非线性渐变暂报NotSupportedError。文字、emoji、图片、清除、像素读写/编码和profile覆盖仍共用现有路径，未新增完整emoji字体或完整Canvas规范能力。命中固定像素profile时优先用配置，不能将其当成后端实绘证据；也不要求不同引擎与Chrome像素相同。页面截图后端不随此字段切换。

moli与moli-embed默认启用canvas-tiny-skia，Core/renderer由产品feature转发。运行时选original不缩小DLL。要在构建排除tiny，需关闭对应产品feature；DLL的专项构建示例为VS x64环境下`cargo build --locked -p moli-embed --profile quick-dev --no-default-features`，这也会改变其他默认能力，不能与默认产品图混同。日常仍用既有build-windows.bat入口，不在改配置时自动构建。

## 指纹模式与缓存

full：完整使用当前cap下已实现的profile分区。cap接受shape、perimeterx、kasada、datadome；不证明每个分区的所有字段已完整实现。file/profile必须且只能提供一个，name非空。

emulation-only：只采用语言/平台、hardwareConcurrency/maxTouchPoints及基础视口/屏幕/DPR，不带入deviceMemory、doNotTrack、Canvas/WebGL/音频覆盖。此模式hardwareConcurrency为正uint32、maxTouchPoints为0..16；给出innerWidth/innerHeight时按已实现基础几何规则校验。两模式均在Rust准备，不要求调用端改写JSON。

full模式的navigator.doNotTrack支持字符串或显式null，值为"1"时该Page的请求同时带`DNT: 1`，其他值和缺省都不发该头；maxTouchPoints支持非负u32（0有效）；字段缺失/类型不合时getter回退原始实现。WorkerNavigator共用已实现的hardwareConcurrency/deviceMemory及所属Page独立身份，不新增Window专属doNotTrack/maxTouchPoints。Shared/Service Worker不按最后连接的Page继承profile。

userAgent、userAgentData、memory.jsHeapSizeLimit从Page顶层传入，profile旧位置不再决定它们。navigator.deviceMemory是另一项指纹值，不等于JS堆上限或进程RSS。

file 路径相对 baseDir。文件资产采用 Rust 代际缓存。宿主调用 `await browser.refreshAssets()` 后，下一次 `newPage()` 或 `await page.reset()` 才读取新代际。重置参数按顶层字段覆盖，并重建 Page 会话，详见 [page.reset](HUAIBAO_CONTROLS.md#page-reset)。CLI 改文件后可重启或传最新内联 profile，现有 Realm 持有各自的创建快照。

## 同一份配置的完整示例

固定示例文件：[MOLI_PAGE_OPTIONS.json](examples/MOLI_PAGE_OPTIONS.json)。在项目根目录运行下列.mjs文件；baseDir为`.`，无代理，资源通过内联本地正文回填，目标不是一个需要真实访问的外站。示例显式tiny-skia，须使用编入该后端的新Core。

日常先用 [开发版 EXE 打开网址的配置示例](examples/README.md#开发版-exe-配置) 验证页面 JS。`moli fetch` 当前支持独立 CLI 参数，整份 `PageOptions` JSON 用于下列宿主入口。页面 JS 可直接交给后续 DLL 的 `page.evaluate()`，有对应 CLI 参数的设置在创建 DLL Page 时改传对应选项。其它分支及资源文件见 [示例总索引](examples/README.md)。

### DLL / Node

从仓库根运行 [Node 完整示例](examples/page-options/node.mjs)，第三个参数为可选的已有 Core 路径：

~~~powershell
node .\Huaibao\examples\page-options\node.mjs 'https://moli.fixture/config' .\Huaibao\examples\MOLI_PAGE_OPTIONS.json .\target\quick-dev\huaibao.dll
~~~

页面打开后执行 [公共页面探针](examples/page-options/probe.js)，应看到标题 Moli configuration，语言 zh-CN，堆可见上限 4395630592。

返回独立Page的Promise，配置、加载库、初始化和导航失败会拒绝；关闭释放Page/Browser。createBrowser可另传libraryPath，加载优先级为显式路径、MOLI_EMBED_LIBRARY、包内Core；dev包缺包内库时才按既有workspace回退。libraryPath不加入上述PageOptions。

### CDP helper

协议示例源码放在 [cdp.mjs](examples/page-options/cdp.mjs)。需要预先启动自己的开发版 Moli 服务，执行前将环境变量指向它。此命令只用于需要验证协议配置的场景：

~~~powershell
$env:MOLI_ENDPOINT = 'http://127.0.0.1:27617'
node .\Huaibao\examples\page-options\cdp.mjs
~~~

Runtime.evaluate示例先读取初始Realm已生效的身份；Page.navigate返回不代表DOM/所有异步采集结束，按业务另等所需条件。helper返回browserContextId/targetId/sessionId/send/close，失败清理自建Context。原始CDP顺序是创建Context、setHuaibaoPageOptions设置未来Page默认值、创建Target、attach、资源配置；不要将canvasBackend放入Target.createBrowserContext。CDP连接只用于此开发入口，DLL示例不需要启动服务。

### 修改最常用的字段

```js
options.proxy = 'http://127.0.0.1:7897';
options.canvasBackend = 'original';
options.fingerprint = {mode: 'full', name: '_main155', cap: 'shape', file: 'Huaibao/examples/page-fingerprint/profile.json'};
```

上述片段假定options已读取；它修改的是下一次创建的配置，不能使旧Page热切换。跨脚本复制时保留正确baseDir，或改成明确的绝对目录。更新模式和可用值时直接维护本手册及示例文件，不把旧变更流水追加在这里。

## 其他嵌套配置的子字段与分支

固定案例：[MOLI_NESTED_OPTIONS.json](examples/MOLI_NESTED_OPTIONS.json)，同样只把某项options传给创建入口。固定字段逐层说明如下；profile的任意指纹分区是动态数据边界，不把未声明的任意键写成必然生效。

### userAgentData 及其对象数组

给出userAgentData时，必须同时提供非空顶层userAgent。下表不是从profile取值，省略整个userAgentData时走已有独立身份规则。

| 字段 | 类型与必填 | 在已提供userAgentData对象内省略时 |
| --- | --- | --- |
| brands | 必填对象数组 | 不可省略；元素必须有string类型brand/version |
| mobile | 必填boolean | 不可省略 |
| platform | 必填string | 不可省略 |
| platformVersion | 可选string | 空字符串，不从profile补齐 |
| architecture | 可选string | 空字符串，不从profile补齐 |
| model | 可选string | 空字符串 |
| uaFullVersion | 可选string | 沿本次UA派生的基础完整版本 |
| fullVersionList | 可选对象数组 | 沿本次UA派生的基础列表，不自动拿brands替代；元素同样含brand/version字符串 |
| bitness | 可选string | 沿本次UA基础身份 |
| wow64 | 可选boolean | 沿本次UA基础身份 |
| formFactors | 可选string[] | 沿本次UA基础身份；元素不是对象 |

| brands[] / fullVersionList[] 元素字段 | 类型 | 含义与错误 |
| --- | --- | --- |
| brand | 必填string | 品牌名称；不能省略或改成数字 |
| version | 必填string | brands写主版本，fullVersionList写完整版本；不能省略或改成数字 |

brand/version是两个字符串字段：brands中的version通常写主版本，fullVersionList写完整版本，不给数字。不要省略元素子字段。下面最小合法例子与完整例子都在固定案例文件中；UA及UAData版本需调用者保持一致，传输emulation是另一独立配置。

```json
{"userAgent":"Mozilla/5.0 Chrome/156.0.0.0","userAgentData":{"brands":[{"brand":"Chromium","version":"156"}],"mobile":false,"platform":"Windows"}}
```

```json
{"userAgent":"Mozilla/5.0 Chrome/156.0.0.0","userAgentData":{"brands":[{"brand":"Chromium","version":"156"}],"mobile":false,"platform":"Windows","platformVersion":"15.0.0","architecture":"x86","model":"","uaFullVersion":"156.0.0.0","fullVersionList":[{"brand":"Chromium","version":"156.0.0.0"}],"bitness":"64","wow64":false,"formFactors":["Desktop"]}}
```

userAgentData对象本身的未知字段、缺必填字段、brand/version类型不对、UA为空或非法头字符会拒绝。品牌元素当前解析器只读取brand/version，额外键会被忽略，不会形成新能力；仍按这两个字段提供。数组元素不能只写一行“数组”代替说明。

### fingerprint 的外层字段、两来源和两模式

| 字段 | 类型、必填与缺省 | 分支/边界 |
| --- | --- | --- |
| name | 必填、非空string | 指纹身份名称 |
| cap | 必填string枚举：shape/perimeterx/kasada/datadome | 选择已有数据分支，不证明所有分区完整实现 |
| mode | 可选full/emulation-only，省略为full | 两种模式作用不同，见上方指纹模式章节；显式null/未知模式拒绝 |
| file | 文件路径string | 与profile严格二选一，相对baseDir |
| profile | JSON对象 | 与file严格二选一；根不能是数组、字符串或null |

文件来源、完整模式（仓内文件已存在，项目根运行）：

```json
{"baseDir":".","fingerprint":{"mode":"full","name":"manual-fixture","cap":"shape","file":"Huaibao/examples/page-options/fixtures/profile.json"}}
```

内联来源、基础模式（同时展示profile中对象、字符串数组和screen对象）：

```json
{"fingerprint":{"mode":"emulation-only","name":"basic-inline","cap":"shape","profile":{"navigator":{"language":"zh-CN","languages":["zh-CN","zh"],"platform":"Win32","hardwareConcurrency":8,"maxTouchPoints":0},"screen":{"innerWidth":800,"innerHeight":600,"width":1600,"height":900,"devicePixelRatio":1}}}}
```

同一来源也可显式改用另一合法mode，不需要改字段名；基础模式不会因为profile里残留Canvas/WebGL分区就加载它。profile内部各分区按实际已实现读取，不是任意递归JSON键都能配置环境；本例已说明navigator/screen的已用字段，其他分区应查对应实现/专项说明，不能据外层JSON解析成功推定生效。不要同时写file与profile，也不要把mode放进profile内部当外层开关。

可读分区、语音数组的内联与文件写法、空配置行为和例子都在 [Page 指纹配置与字段清单](PAGE_FINGERPRINT.md)。语音示例使用 `full`，因为 `emulation-only` 会裁掉语音分区。

### memory 单字段对象

```json
{"memory":{"jsHeapSizeLimit":4395630592}}
```

memory对象只接受jsHeapSizeLimit，单位字节，正JS安全整数。省略/null整个memory不覆盖上限；已给对象内省略jsHeapSizeLimit、给null/0/负数/小数/字符串或越界数值会拒绝，未知子字段也拒绝。它不接受navigator.deviceMemory，也不控制真实分配预算。

### emulation 的字符串与文件引用对象

```json
{"emulation":"chrome_154"}
```

```json
{"baseDir":".","emulation":{"file":"Huaibao/examples/page-options/transport-profile.example.json"}}
```

文件引用对象只允许一个必填、非空路径字段file，不接受把TLS/H2字段直接塞进这个引用对象。实际文件里的schemaVersion/base/tls/http2，以及TLS/H2子字段、合法值和逐项示例，按[外部文件格式](EXTERNAL_EMULATION.md#外部文件格式与默认值)、[TLS覆盖](EXTERNAL_EMULATION.md#tls覆盖)、[HTTP2覆盖](EXTERNAL_EMULATION.md#http2覆盖)继续逐层查阅；该分册是完整子schema入口，不以一句“配置对象”省略它。

## resources 逐项配置与示例

resources是PageOptions中的对象，不是独立函数。以下配置可原样用于DLL和CDP helper；省略或`{}`不额外配置资源规则。数组字段省略等同空数组，不传null；localDir/cacheDir省略或null不启用。字段按严格解析器校验，不能自行添加status、headers等未提供的字段。

完整案例：[MOLI_RESOURCE_OPTIONS.json](examples/MOLI_RESOURCE_OPTIONS.json)。文件含`cases`目录和说明，传给newPage/createConfiguredPage的是某项的`options`，不是整份案例目录。

### resources 子字段

| 字段 | 类型、缺省和依赖 | 实际作用 |
| --- | --- | --- |
| allowUrls | string[]；默认[]不额外设置白名单 | 非空时收窄联网子资源范围；不是整站导航白名单，不覆盖显式blockUrls或blockTypes |
| blockUrls | string[]；默认[] | 显式拒绝匹配URL，优先于本地覆盖、目录及自动缓存命中 |
| blockTypes | string[]；默认[] | 禁止对应类型的网络加载；本地/实际缓存命中仍按下文优先级判断 |
| local | 对象数组；默认[]，元素详见下一表 | 显式URL回填；后面的匹配规则优先，同pattern后项替换前项 |
| localDir | 路径字符串/null；默认不启用，目录须已存在 | 按URL最后文件名从只读目录取正文，不递归、不自动保存网络响应 |
| cacheDir | 路径字符串/null；默认不启用，可创建目录 | 持久化选择性资源缓存，读取resource-cache.json索引，与普通HTTP缓存、localDir不同 |
| reuseUrls | string[]；默认[]；非空时必须有cacheDir | 与缓存文件中的urls合并选择要保存/复用的URL；不自动放行首次联网或过期刷新 |

所有路径相对PageOptions.baseDir，绝对路径保持原意。URL规则匹配完整URL字符串，包含query，不是正则；`*`匹配任意长度，`?`匹配一个字节，反斜杠用于转义。`app.js*`可以覆盖无query和带query的URL；匹配字面问号时JSON写`"app.js\\?*"`，不要把未转义的`?`当成固定问号。

blockTypes接受：Script、Stylesheet、Image、Font、Audio、Video、Media、TextTrack、Fetch、EventSource、XHR、Ping、CSPViolationReport、Dictionary、Manifest、WebSocket。大小写按此拼写，其他值拒绝。Media同时约束Audio/Video，不代替TextTrack；具体请求类别由实际API标记，不根据文件扩展名猜测。自动URL缓存不包含WebSocket。

### resources.local[] 元素

| 字段 | 必填/类型/缺省 | 错误和使用注意 |
| --- | --- | --- |
| url | 必填、非空string，URL匹配规则 | 没匹配就继续其他加载策略，不是把所有请求改成该URL |
| body | string或0..255整数数组 | 与file只能选一项；字符串按UTF-8编码，数组是原始字节，不接受对象或Base64自动解码 |
| file | 文件路径string | 与body只能选一项；创建配置时读取，文件不存在/无权限导致配置失败，不静默联网 |
| contentType | 可选string；省略/null时file按扩展名推断、body默认application/octet-stream | 给出时必须非空且无控制字符；脚本/HTML建议显式声明MIME，不要依赖错误默认值 |

body/file省略或null视为没有选择该来源，必须且只能有一个有效来源。空字符串body与空字节数组是合法空正文；body对象、负数/小数/256字节、两来源同时给出或都没给出都会拒绝。省略contentType的两个默认分支见固定案例fileMimeDefault/bodyMimeDefault。local只回填200、Content-Type和Content-Length，HEAD不带正文；不能在条目加status/headers/method。需要动态状态/响应头时用[Huaibao网络回填](HUAIBAO_NETWORK.md#network-fulfill)。

#### 例一：文本正文

```json
{"resources":{"local":[{"url":"https://moli.fixture/app.js","body":"globalThis.fromLocal = true;","contentType":"application/javascript; charset=utf-8"}]}}
```

页面实际请求app.js时得到该脚本，命中后不发上游请求。返回JSON响应时，JS可用`body: JSON.stringify({ok:true})`先生成文本；静态JSON需按JSON语法转义字符串里的引号，不能把对象直接作为body。

#### 例二：字节数组

```json
{"resources":{"local":[{"url":"https://moli.fixture/data.bin","body":[0,255,16,32],"contentType":"application/octet-stream"}]}}
```

预期为4字节。若写body字符串`"AP8QIA=="`，会得到这8个文本字符的UTF-8字节，不会替你Base64解码。

#### 例三：读取文件

在项目根运行，文件使用仓内现有fixture：

```json
{"baseDir":".","resources":{"local":[{"url":"https://moli.fixture/page.html","file":"Huaibao/examples/page-options/fixtures/page.html","contentType":"text/html; charset=utf-8"}]}}
```

创建时加载并绑定正文；之后改文件不会直接改旧Page。DLL先refreshAssets再创建新Page才使用新资产代际；与cacheDir的网络URL缓存不是同一套刷新机制。

### 例四：按目录映射

```json
{"baseDir":".","resources":{"localDir":"Huaibao/examples/page-options/fixtures"}}
```

`https://a.example.test/assets/page.html?v=1`映射到该目录直接子文件page.html。忽略域名、上级路径和query；不同站点同名文件也会指向同一文件，需精确区分时改用local[].url/file。仅适用于HTTP(S)的GET/HEAD，不递归扫描，不允许路径穿越/逃出目录的符号链接。

目录不存在导致配置失败；URL文件名不在目录索引中或文件已不存在，按剩余缓存/网络策略处理，而不是自动404或无条件联网。其他权限/读取/安全校验错误会失败。目录真实命中才豁免allowUrls/blockTypes；blockUrls仍先拒绝。单文件超过8MiB或目录正文缓存累计超过32MiB不缓存正文，仍可读回；这不是网络响应的持久化目录。

### 例五：允许与阻断

```json
{"resources":{"allowUrls":["https://cdn.example.test/vendor/*","https://app.example.test/api/*"],"blockUrls":["*://*/analytics/*"],"blockTypes":["Image","Font","Media","Fetch","XHR"]}}
```

将示例域名替换成实际站点后使用。未匹配allowUrls的联网子资源被拒；主导航不因不在allowUrls中而自动被拒。名单中的Fetch仍可能因blockTypes被拒，allowUrls不是覆盖其他拒绝规则的“强制放行”。显式本地命中按下文例外处理。

### 例六：选择性网络缓存与复用

```json
{"baseDir":".","resources":{"cacheDir":"./.moli-resource-cache/resources-demo","reuseUrls":["https://cdn.example.test/vendor/*.js*"]}}
```

创建Page会创建缓存目录、entries目录和resource-cache.json。只配置cacheDir且索引urls为空，不会自动缓存所有URL；reuseUrls非空但没有cacheDir会拒绝。首次请求和过期/缺文件后的刷新仍必须通过allowUrls、blockTypes和网络策略；单纯列在reuseUrls不代表能联网。

当前只选择HTTP(S)、无请求体的GET子资源，排除主导航、请求NoStore、Range、Authorization和显式认证。仅完整成功、未取消、未重定向、同URL的200响应且不超大小上限才保存。需要读取正文到成功终态，提前取消/退出不能证明缓存已写好。

| 缓存索引字段 | 默认与含义 | 配置边界 |
| --- | --- | --- |
| version | 1 | 仅支持当前索引版本 |
| ttlMs | 600000，固定10分钟TTL | 0不产生可复用条目；不是自动照搬浏览器HTTP缓存新鲜度 |
| maxBodyBytes | 20971520，单正文20MiB | 必须大于0，超限旁路保存 |
| maxMemoryBytes | 134217728，内存正文128MiB | 不能小于maxBodyBytes；内存淘汰不等于删除磁盘条目 |
| urls | []，缓存自身的URL规则 | 与PageOptions.resources.reuseUrls合并 |
| entries | 自动维护的完整URL索引 | 内部状态，不是手工填入的PageOptions参数；不要覆盖已有索引 |

只有需要调整缓存默认值时，才在全新目录、首次打开前预置resource-cache.json，例如：

```json
{"version":1,"ttlMs":600000,"maxBodyBytes":20971520,"maxMemoryBytes":134217728,"urls":["https://cdn.example.test/vendor/*.js*"]}
```

这些字段写在缓存目录里的索引文件，不直接放进resources，否则公开解析器拒绝未知字段。活动缓存句柄不热读索引配置；调整后需重新打开或重启使用该目录的进程。缓存按完整URL含query区分，不按Page/Cookie/用户身份隔离；同进程同目录共享索引/内存，不应把需要按用户隔离的动态接口盲目加入reuseUrls。写入锁只保证本进程同目录协调，不承诺跨进程并发写锁。

fresh缓存正文真实命中可避开allowUrls/blockTypes的网络限制；blockUrls仍拒绝。索引有记录但正文丢失、过期或无效，会重新检查后续策略。refreshAssets用于本地资产代际，不是清除或刷新这套网络缓存的命令。

### 例七：组合与冲突优先级

完整组合保存在案例目录的`combined.options`，包括全部7个resources字段。规则处理须先满足URL、请求模式等原生安全校验；资源来源和阻断关系如下：

```text
请求[前置：Page配置安装]
 -> 命中blockUrls? 是 -> 拒绝[终点]
 -> 命中local[]? 是 -> 返回固定正文[终点，后匹配规则优先]
 -> localDir真实读到文件? 是 -> 返回目录正文[终点]
 -> 合格cacheDir/reuseUrls实际命中? 是 -> 返回缓存[终点]
 -> 未命中 -> blockTypes/allowUrls/离线等网络检查
              -> 拒绝[终点] 或允许发网络
              -> 合格完整响应按reuseUrls保存，下次新鲜命中可复用
```

| 配置冲突/缺省场景 | 预期 |
| --- | --- |
| blockUrls与local、目录或缓存同时命中 | 拒绝；本地正文不会执行 |
| blockTypes含Script，但local脚本实际命中 | 使用本地正文；不是联网Script被放行 |
| URL不在allowUrls，但目录真实命中 | 使用目录文件；缺文件不享受这个例外 |
| local[]两条不同规则都匹配同URL | 后一条优先；完全相同pattern也是后项替换 |
| 显式local与目录/自动缓存都可命中 | 显式local优先，不给该请求自动缓存网络响应 |
| 目录和URL缓存都可命中 | 目录真实命中优先；目录缺文件再看缓存 |
| 缓存过期/正文丢失，同时网络被禁止 | 拒绝，不伪造缓存命中 |

运行 [本地资源完整例](examples/page-options/resources.mjs)。默认选择 localFile，只读取配置引用的页面文件，预期输出 shared-options。需要演示组合规则时传 combined，该分支会使用案例中声明的缓存目录：

~~~powershell
node .\Huaibao\examples\page-options\resources.mjs localFile .\target\quick-dev\huaibao.dll
~~~

CDP连接和helper初始化沿用本页前面的完整CDP例子，同一份options直接传`await createConfiguredPage(cdp, options)`，无需另一套Fetch.requestPaused匹配脚本。固定正文不会必然进入Huaibao网络接管队列；动态响应使用其独立控制入口。

### 常见错误与确认方法

- body与file同时给出/都省略，body为对象，字节为256，contentType为空或包含控制字符：配置失败。
- local[].file或localDir不存在、缓存索引坏JSON/错误版本/尺寸上限：配置失败，修正后重新创建；不是静默忽略。
- URL后有query却只写固定不含query的规则：未必命中，按完整URL核对通配范围。
- 只看到配置命令成功、Network事件或创建Page成功：只能证明配置/流程已受理；确认命中应核实际响应/脚本结果，以及上游请求计数。新鲜缓存、本地回填与联网结果分别记，不把日志分支当真实命中证明。

以上预期按当前解析器和请求入口核对；本节编辑只做静态配置/示例检查，不等于重新执行了所有网络场景。实现入口：[解析器](../moli-core/src/runtime/resource_config.rs)、[目录](../moli-renderer-v8/src/network/local_directory.rs)、[缓存](../moli-renderer-v8/src/network/resource_cache.rs)、[请求来源分派](../moli-renderer-v8/src/network/request_client.rs)。

## Page初始化脚本 addInitScript

Node/DLL支持`await page.addInitScript(source, { target })`，`createConfiguredPage`返回的CDP helper支持`await page.addInitScript(source)`（没有target，范围固定为该Page的文档）。source只接收JS源码字符串，不是路径/函数/带闭包参数；成功返回undefined。脚本由原生初始化流程执行，不通过包装DOM方法或导航后evaluate模拟。

`target`决定在哪里执行，默认`page`：

| target | 登记时 | 之后 |
| --- | --- | --- |
| `page` | 当前主页面和已加载的iframe各执行一次 | 导航、新iframe，在页面脚本之前执行 |
| `worker` | 只检查语法 | Dedicated Worker（含blob、module、嵌套）和首次启动的Shared Worker，在Worker脚本之前执行 |
| `all` | 同`page` | 以上全部 |

- Worker里没有`window`和`document`。`all`共用一份脚本时用`self`，并先判断`typeof document`。
- Service Worker不执行。已经在运行的Dedicated/Shared Worker不补跑。
- `window.open()`弹窗不重复执行：弹窗与打开它的页面共用同一套内置原型和函数，对原型的hook（如`Navigator.prototype`、`HTMLCanvasElement.prototype`）在弹窗里直接有效；但脚本写在`window`上的自定义变量不会出现在弹窗的`window`上。
- `page.reset()`会清空全部登记，之后需重新登记。
- Worker里的脚本出错只写警告日志，Worker照常启动。

以下在`D:/moli`的Node入口运行，使用默认SDK已同步的新Core；测试随机数固定为0.125，正式使用替换源码。

```js
const {createBrowser} = require('./bindings/node');
(async () => {
    const browser = await createBrowser();
    try {
        const page = await browser.newPage({canvasBackend: 'original'});
        try {
            await page.addInitScript('(()=>{ Math.random = () => 0.125; })();');
            await page.goto('https://example.com/');
            console.log(await page.evaluate('Math.random()'));
        } finally { await page.close(); }
    } finally { await browser.close(); }
})().catch(error => { console.error(error); process.exitCode = 1; });
```

CDP沿本手册前面完整连接示例，使用**同一个源码字符串**：`const page = await createConfiguredPage(cdp, options); await page.addInitScript(source); await page.send('Page.navigate', {url});`，结束时close Page/连接。底层仍保留标准`Page.addScriptToEvaluateOnNewDocument`，但其默认不立即执行，不能混淆成该宿主方法的完整语义。

其他语言通过ABI2既有`moli_engine_submit`提交：

```json
{"op":"addInitScript","page":1,"script":"(()=>{ Math.random = () => 0.125; })();","target":"all"}
```

`target`可省略，默认`page`。

page使用newPage返回的句柄，成功回调JSON为null；等提交完成后再发goto。没有新增C导出符号或依赖CDP，仍按[头文件](../moli-embed/include/moli.h)的异步回调、缓冲区释放及同engine串行规则。未知/关闭页、非字符串、当前执行语法/运行错误拒绝；当前执行失败会移除本次未来注册，已发生的JS副作用不回滚。未来某文档的初始化异常由正常页面异常/日志报告，已完成的注册Promise不追溯拒绝。

“最早”是Realm基础API、owner和Window/Document就绪后、首个业务脚本前，不保证早于HTML下载/解析或DOM为空。新Core已验证普通空iframe及两层嵌套的首次同步Window读取、HTTP/srcdoc/嵌套JSURL、跨域和sandbox allow-scripts、主inline/defer/module及导航；初始化同步主体先于业务，Promise异步工作不保证先完成。源码应使用闭包避免配置自身新增全局键。

须在业务、goto和业务创建iframe之前await登记；已执行的页面脚本不能倒退：登记时已加载的iframe会补跑一次，但它自己的脚本已经先跑过。多个登记保持顺序，每个新Realm执行一次；注册后修改磁盘文件不会自动更新源码。CDP的`Page.addScriptToEvaluateOnNewDocument`登记的脚本不传给弹窗和Worker。没有`allow-scripts`的sandbox iframe不执行。脚本禁用策略不被绕过。当前DLL/EXE及边界见入口验收（内部历史记录：`doc/reports/PAGE_INIT_SCRIPTS_20261020.md`），旧release DLL不会因JS文件更新就获得此能力。

### 自定义初始化逻辑

初始化脚本由调用方提供；业务脚本构造器的参数不属于PageOptions。页面/iframe脚本登记与错误行为沿上节；Worker数量通过原生`workerGlobalCount`配置，WebIDL接管、创建和重排通过[WebIDL分册](HUAIBAO_WEBIDL_DEBUG.md)使用。

## Dev原生WebIDL调用日志

仅quick/dev版支持这套诊断，默认关闭；启动Moli服务时直接使用：

```powershell
moli serve --http-proxy http://127.0.0.1:7897 --port 9223 --trace 1 --trace_stack top
```

日志默认写入启动命令的当前工作目录，文件名为`moli-webidl-<启动时间戳>-001.log`；单个文件达到200000行后自动生成同一时间戳的`002`、`003`分片，不提供MAX或输出目录参数。`top`记录直接来源帧；`full`最多记录32帧。`off`使来源为空，当前常规 WebIDL 调用会被过滤。该功能不是PageOptions，不需要在Node/DLL配置对象中传字段。

开发版页面通过 `huaibao.webidl.webidlinstall` 接管后，trace 仍记录原操作名和原生 `callback` 名。入口对所有 Window URL 生效，非法 receiver 记为 `illegal_receiver`，同步异常记为 `threw`，返回 Promise 时这一行记录 `Promise{}`。当前没有单独的接管标记，也不在这一行展开 Promise 后续结果。可用 [带日志的完整示例](HUAIBAO_WEBIDL_DEBUG.md#同时查看原生-trace) 对照。

每行是tracing结构化文本，事件包括`seq`、`kind`、`operation`、`callback`、`receiver`、`args`、`source`、`status`、`result`。`source`包含脚本URL、函数名、行列号；匿名控制台调用标成`console://anonymous`，没有可定位脚本来源的内部启动调用过滤。`args`和`result`保留截断后的基础值，数组记录长度和前8项摘要，复杂对象只记录原生类型及少量安全字段（例如`MediaQueryList`的`media/matches`）；非法receiver和被页面`try/catch`捕获的WebIDL异常按单条call事件记录，异常具体类型仍查看现有V8异常诊断。Cookie、响应正文和未截断对象内容不会写入。

日志覆盖经过WebApi声明生成器安装的原生WebIDL方法、getter/setter、constructor、参数转换、非法receiver、Promise/异常相关原生路径；手工安装且未经过该生成器的callback需要单独接入。不覆盖`typeof`、`instanceof`、普通V8数据属性读写、纯JS函数调用或网络wire层；纯JS的`try { f() } catch {}`不会经过WebIDL边界，不能由该日志捕获。对照时先固定JS/seed/profile SHA，再按`seq + operation + Realm + source + task`关联Moli与浏览器日志；调用栈表示调用来源，不自动等于最终77槽生产根因。调用来源日志不能单独证明业务最终结果；固定输入后按Realm、source、操作与任务关联验证。

使用共用 `web_api_constructor!` 适配器的构造器记录为 `<接口>.constructor`，例如 `OffscreenCanvas.constructor`。`ReadableStream`、`DOMMatrix`、`MessageEvent` 等原生事件子类构造器和 `Event.isTrusted` 的手写入口也已接入。数值参数可见，字符串、数组和对象仅记录类型，避免触发网页 getter 或记录构造数据正文。其他手写入口仍以是否接入原生日志适配器为准。文件日志使用 INFO 级别，排查调用时使用默认日志级别或显式 `--log-level info`。

release构建通过编译期debug边界移除日志实现、栈采集、文件writer和环境读取；默认关闭也不改变页面API、属性描述符、函数引用、返回值或调度时序。

## 查阅与验证边界

- Huaibao方法、参数、返回与完整双端示例：[扩展使用手册](HUAIBAO_CONTROLS.md)。
- 网络传输套件结构：[外部套件分册](EXTERNAL_EMULATION.md)；类型：[index.d.ts](../bindings/node/index.d.ts)。
- 变更与迁移：[Moli更新记录](../doc/references/MOLI_IMPROVEMENTS.md)、[Huaibao更新记录](../doc/references/HUAIBAO_UPDATES.md)。
- 配置双入口/后端实际运行证据：总清单（内部历史记录：`doc/evidence/CANVAS_BACKENDS_20261019.json`），其中区分启用构建、较早的关闭构建、未验release和完整Canvas边界。

本页的固定示例在文档维护时做JSON、语法、字段覆盖及路径静态核对；既有行为证据不等于每次文档编辑都重新执行了示例。以更新记录中明确注明的验证类别为准。
