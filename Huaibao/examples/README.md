# 配置与可运行示例

下载SDK后先在包根运行`node Huaibao/examples/sdk-basic.cjs .`，预期`Huaibao ready`。这是独立Node/DLL例，不需EXE或外站；其他标注开发EXE的例子需源码仓库和对应产物。

单Browser多Page的完整DLL示例：[page-concurrency.mjs](page-concurrency.mjs)，从根目录运行 `node Huaibao/examples/page-concurrency.mjs`；依赖开发Core/Node包，无需外网或替换参数，预期passed=true；参数、失败与关闭顺序见[并行手册](../HUAIBAO_PAGE_CONCURRENCY.md)。

其他 AI 首次接入先读 [AI 使用入口](../AI_QUICKSTART.md)。下方逐方法运行器当前覆盖30个页面例和38个Node例，`--all` 只运行选定模式的标记例；WebIDL、指纹、PageOptions和Worker后端等专项入口按各行单独运行。完整仓库和匹配产物是运行前提，不能只复制本目录。

从 `D:\moli` 项目根运行。日常先用已有的 `target\quick-dev\moli.exe` 打开一个网址，跑对应的页面 JS。验证完成后，支持相同页面 API 的 DLL 可在 `page.goto(url)` 后用 `page.evaluate(原脚本)` 执行。会修改状态的示例在结束时关闭页面或撤销注册。

| 场景 | 完整例子 | 运行入口与预期 |
| --- | --- | --- |
| 开发DLL CPU采样 | [完整Node示例](diagnostics/cpu.mjs) · [参数与作用域](../HUAIBAO_DIAGNOSTICS.md) | 仓库根运行 node Huaibao/examples/diagnostics/cpu.mjs；需开发DLL及Node addon，输出采样JSON路径、份数和dataLoss，finally停止并关闭；release包不提供该入口 |
| 第二份trace采集整改版 | 独立 JS（内部历史记录：`Huaibao/examples/webidl-log-1796245496357/operations.js`） · 输入复核与缺口（内部历史记录：`doc/reports/TRACE_COLLECTOR_REAUDIT_20261203.md`） | collect函数显式汇总result；当前部分还原，已知参数按原trace，WebGL2补充参数按用户原函数。13函数仍有全部或阶段输入缺口，返回missing-original-input，restoration.complete=false；不以模拟场景代替。控制台运行后对象/文本仍为globalThis.moliWebidlResult/globalThis.moliWebidlJson |
| 第一份trace采集（未重新复核） | 独立 JS（内部历史记录：`Huaibao/examples/webidl-log-1796242050288/operations.js`） | 原trace当前缺失，已撤下已知自拟场景；待恢复项返回original-trace-required，restoration.complete=false；按用户当前指示不继续处理，不再宣称完整还原 |
| 高频推进与复杂嵌套布局 | 完整说明（内部历史记录：`Huaibao/examples/repro-frame-complex/README.md`） · 运行器（内部历史记录：`Huaibao/examples/repro-frame-complex/run.mjs`） · 应用脚本（内部历史记录：`Huaibao/examples/repro-frame-complex/app.js`） · 页面探针（内部历史记录：`Huaibao/examples/repro-frame-complex/probe.js`） | `node Huaibao/examples/repro-frame-complex/run.mjs --output doc/evidence/complex-advance.json`；原生EXE测试3.33/6.66ms推进10秒，默认30卡片、closed shadow、两层iframe和旁支frame，输出真实耗时/回调计数/320px终态；`--cards 24`为120卡片压力例，可能触发预算超时；不构建DLL |
| 默认三条中文voice与逻辑时间跳读 | [完整运行器](clock-shift/run.mjs) · [公共页面探针](clock-shift/probe.js) · [Core性能例](clock-shift/embed.rs) · [shift用法](../HUAIBAO_CLOCK.md#clock-shift) | `node Huaibao/examples/clock-shift/run.mjs` 自建本地页；skip后显式advance一个周期，不自动执行被跳过回调 |
| closed ShadowRoot与跨shadow/iframe深层查询 | [共用页面探针](dom/probe.js) · [EXE完整运行器](dom/run.mjs) · [方法及DLL用法](../HUAIBAO_DOM.md) | `node Huaibao/examples/dom/run.mjs`，自建本地fixture，验证原生对象、Realm、查询边界和frame生命周期 |
| 时钟、定时器、事件、输入、网络、Worker 控制 | [运行脚本](run.mjs) · [逐方法示例源码](../HUAIBAO_CONTROLS.md#已实现入口逐方法索引) · [启动命令](../HUAIBAO_QUICKSTART.md#推荐直接运行手册里的完整例子) | `node Huaibao/examples/run.mjs --all` 用开发版 EXE 打开同源测试页，执行手册里的每个页面例 |
| WebIDL 接管、原实现转发和 trace | [示例页](webidl-debug/index.html) · [完整 JS](webidl-debug/probe.js) · [启动及日志命令](../HUAIBAO_WEBIDL_DEBUG.md) | dev/release 的 Window 可用，示例成功输出 `passed: true`。开发版可使用 `serve --trace 1 --trace_stack top` 查看原生日志 |
| CLI 启动、初始脚本与页面执行 | [示例页](cli-config/index.html) · [加载前脚本](cli-config/document-start.js) · [验收 JS](cli-config/check.js) | 按下方命令运行，页面读取到原生 CLI 设置及提前执行的脚本值 |
| 完整 PageOptions、Canvas、UA、内存、指纹、传输套件 | [一份完整配置](MOLI_PAGE_OPTIONS.json) · [嵌套分支](MOLI_NESTED_OPTIONS.json) · [Node 启动脚本](page-options/node.mjs) · [共用页面 JS](page-options/probe.js) | 完整 PageOptions 由对应宿主入口消费。用法与预期见 [参数与宿主示例](../MOLI_CONFIGURATION.md#同一份配置的完整示例) |
| 指纹 JSON 与语音数组 | [创建参数](page-fingerprint/options.json) · [合成数据](page-fingerprint/profile.json) · [本地测试脚本](page-fingerprint/probe.mjs) · [字段与运行命令](../PAGE_FINGERPRINT.md#运行示例) | 开发版 EXE 打开回环测试页，验证文件和内联等价、缺省回退、基础模式和互斥校验 |
| 本地资源、目录匹配、缓存和组合规则 | [资源用例](MOLI_RESOURCE_OPTIONS.json) · [运行脚本](page-options/resources.mjs) · [测试页](page-options/fixtures/page.html) · [Rust 宿主示例](page-options/native_resource_options.rs) · [配套本地文件](../resource-options-example/options.json) | 按 `requires` 准备文件或测试源，预期见 `expected` 及 [资源配置手册](../MOLI_CONFIGURATION.md#resources-逐项配置与示例) |
| 代理、开发版单次请求和外部传输套件 | [快速 Page](../QUICK_PAGE_EXAMPLE.md) · [可选协议脚本](page-options/cdp.mjs) · [quick 脚本](page-options/quick.mjs) · [本地 quick JSON](page-options/quick-local.json) · [外部套件 JSON](page-options/transport-profile.example.json) | 从本地回环页开始，代理和外部服务据实际环境填写。参数见 [文件格式](../EXTERNAL_EMULATION.md) |
| 输入轨迹预览 | [预览页](input/ghost-cursor-demo.html) · [输入与轨迹手册](../HUAIBAO_INPUT.md) | 用仓库根的本地 HTTP 服务打开预览页，绘制生成的轨迹点 |
| 原生元素点击及按下释放 | [完整运行器](input/pointer-run.mjs) · [共用页面探针](input/pointer-probe.js) · [DLL/页面用法](../HUAIBAO_INPUT.md#input-click) | `node Huaibao/examples/input/pointer-run.mjs`，自动本地服务，无需CDP；覆盖Element/CSS、shadow/frame、状态与时钟 |
| 原生嵌入路径验证（不生成DLL） | [Rust完整例](input/embed.rs) | VS开发环境中运行 `cargo run -p moli --example huaibao-native-input --profile quick-dev --features "moli/protocol-server,moli/raster-pdf" --locked`，直接通过EmbeddedPage验证默认布局/closed元素输入，预期passed=true；不等于DLL ABI验收 |
| 开发 EXE 原生坐标点击、iframe和closed shadow | [完整运行脚本](input/click.mjs) · [启动命令及坐标说明](../HUAIBAO_INPUT.md#coordinate-click) | 启动 `moli.exe serve --layout` 后运行 `node Huaibao/examples/input/click.mjs`，自动点击本地iframe的closed按钮并输出 `passed:true`；也可传URL/x/y |
| 布局推进性能诊断 | 单次推进采集（内部历史记录：`Huaibao/examples/layout-profile/README.md`） | 使用专用开发版进程输出构树、数值布局、文本和 frame 边界耗时 |
| 原生网络耗时与导出 | [运行命令](../HUAIBAO_NETWORK.md#真实耗时验证与导出) · [EXE 探针](network-timing/probe.js) · [Node 导出](network-timing/node.mjs) | 本地慢响应拆分排队、响应头、正文和总耗时 |
| 首页正文判断、Cookie 和页面暂停 | [Node 完整例](host-controls/node.mjs) · [宿主手册](../HUAIBAO_CONTROLS.md#host-session-controls) · [原生嵌入回归](host-controls/embed.rs) | 从根目录运行 `node Huaibao/examples/host-controls/node.mjs`，加 `--reject-home` 验证销毁分支。Node 需要配套 DLL，原生嵌入回归无需 DLL |
| 解析前拒绝与同句柄重置 | [Node 完整例](host-controls/reset-node.mjs) · [接口](../HUAIBAO_CONTROLS.md#page-reset) | 从根目录运行 `node Huaibao/examples/host-controls/reset-node.mjs`，需要支持新接口的对应 DLL。回环夹具自动清理，预期输出 passed=true |
| 单请求超时、规则和最终失败 | [Node 完整例](host-controls/network-policy-node.mjs) · [逐字段说明](../HUAIBAO_NETWORK.md#page-http-policy) | 从根目录运行 `node Huaibao/examples/host-controls/network-policy-node.mjs`，匹配 DLL 所用的本地夹具预期输出 passed=true |
| 原生 Cookie 写入与逐 Page 时区 | [Node 回环例](host-controls/cookie-timezone-node.mjs) · [Cookie 合同](../HUAIBAO_CONTROLS.md#host-session-controls) | 通过配套开发 DLL 验证首请求、iframe、Worker 与两页时区隔离 |
| Page 超时与宿主控制防劫持 | [Node 完整例](host-controls/timeout-node.mjs) · [超时说明](../HUAIBAO_PAGE_CONCURRENCY.md#page-timeout) | 从根目录运行 `node Huaibao/examples/host-controls/timeout-node.mjs`，需要配套 SDK 与 Core；约 15 秒，预期输出 passed=true |
| WebIDL 原型重排与增删替换 | [开发 EXE 脚本](webidl-debug/reorder.js) · [入口说明](../HUAIBAO_WEBIDL_DEBUG.md#webidlreorderprototype-orderedmembers) | 验证真实自有顺序、描述符与原生函数外观 |
| WebIDL 原生函数创建 | [开发 EXE 脚本](webidl-debug/create-function.js) · [参数及运行命令](../HUAIBAO_WEBIDL_DEBUG.md#createfunctionoptions-callback) | 验证 V8 原生文本、函数名和长度、直接调用与构造语义 |
| DLL 页面及宿主调用 WebIDL | [Node 示例](webidl-debug/host-node.mjs) · [参数及运行命令](../HUAIBAO_WEBIDL_DEBUG.md#webidl-host-run) | dev/release DLL 的 `page.evaluate()` 页面接管、iframe、原实现、重排、函数创建及宿主配置 |
| Node SDK 专用方法与资源释放 | [Node 启停完整示例](node-fixture.mjs) · [发布包 Page 示例](page-options/node-release.mjs) · [Node 专用方法](../HUAIBAO_NETWORK.md#network-nextrequest) | 后续换 DLL 时查这里。直接运行需要对应 Node addon 和 Core，配置见 [Node 嵌入手册](../NODE_EMBED_USAGE.md) |

## Page 入参和共用脚本

从仓库根运行。先在终端一启动 Page 测试页，端口占用时同时修改下面两条命令。用完按 `Ctrl+C` 停止 HTTP 服务。

```powershell
python -m http.server 8768 --bind 127.0.0.1 --directory Huaibao/examples/page-options/fixtures
```

在终端二用开发版 EXE 打开测试页，预期返回 `title: "Page options fixture"` 和 `ready: "complete"`：

```powershell
.\target\quick-dev\moli.exe fetch http://127.0.0.1:8768/page.html --http-no-proxy '*' --wait load --eval-file Huaibao/examples/page-options/probe.js
```

后续需要验证整份 [PageOptions](MOLI_PAGE_OPTIONS.json) 时，用 [Node 启动脚本](page-options/node.mjs) 将 JSON 传给 `newPage()`。示例中的 URL 由配置内的本地资源提供，求值沿用同一个 `probe.js`。预期标题 `Moli configuration`、语言 `zh-CN`、堆上限 `4395630592`。需要已有匹配的 Node addon 和 Core：

```powershell
node Huaibao/examples/page-options/node.mjs 'https://moli.fixture/config' Huaibao/examples/MOLI_PAGE_OPTIONS.json target/quick-dev/huaibao.dll
```

## 开发版 EXE 配置

终端一启动本地 HTTP。依赖 Python 3，工作目录为仓库根。若端口被占用，两条命令同时换成空闲端口。

```powershell
python -m http.server 8766 --bind 127.0.0.1 --directory Huaibao/examples/cli-config
```

终端二用开发版打开网址并执行检查脚本：

```powershell
.\target\quick-dev\moli.exe fetch http://127.0.0.1:8766/ --http-no-proxy '*' --user-agent 'Moli-Local-Example/1.0' --document-start-script-file Huaibao/examples/cli-config/document-start.js --wait load --timeout 10000 --eval-file Huaibao/examples/cli-config/check.js
```

预期输出 `{"passed":true,"startup":"document-start","userAgent":"Moli-Local-Example/1.0"}`。省略 `--document-start-script-file` 会触发检查错误。执行完 `fetch` 自动退出，随后在终端一按 `Ctrl+C` 停止测试服务。

迁到 DLL 时，`--user-agent` 对应创建 Page 时的 `userAgent`，`--document-start-script-file` 对应先读取脚本内容、在 `goto()` 前 `await page.addInitScript(source)`。`check.js` 保存的是求值表达式，可把文件内容直接传给 `page.evaluate()`。`--wait` 与 `--timeout` 是 CLI 就绪控制，DLL 侧等待 `await page.goto(url)` 并按业务条件确认页面状态。 [Page 初始化脚本](../MOLI_CONFIGURATION.md#page初始化脚本-addinitscript)

- Worker 区间搜索的 [CDP 示例](worker-backends/cdp.mjs) · [DLL 示例](worker-backends/dll.mjs) · [仅native结果合同](worker-backends/native-results.mjs) · [宿主通知及关闭/重置](worker-backends/native-callbacks.mjs) · [共用页面脚本](worker-backends/checksum-page.js) · [Worker 源码](worker-backends/file-checksum-worker.js) · [本地服务与断言](worker-backends/fixture.mjs) · [定向WPT](worker-backends/wpt.mjs)，验证整数计时值、同轮TARGET全局END、字符串/false、详情通知、真正异常、导航/Engine隔离及isolate数量。运行依赖、失败及清理见[Worker分册](../HUAIBAO_WORKERS.md#file-checksum-backends)。

Canvas/音频默认无计算：[说明](../HUAIBAO_PROFILE_RENDERING.md)、[DLL完整运行器](profile-rendering/node.mjs)、[公共页面探针](profile-rendering/probe.js)。仓库根执行`node Huaibao/examples/profile-rendering/node.mjs`，需要当前quick DLL及Node SDK；输出空Canvas、零音频。finally关闭Page后关闭Browser，失败退出非零；可用第一个参数替换Core库绝对路径。

独立关闭布局、样式、字体：[完整手册](../HUAIBAO_RENDERING_OPTIONS.md) · [DLL运行器](rendering-options/node.mjs) · [共用页面探针](rendering-options/probe.js)。仓库根运行`node Huaibao/examples/rendering-options/node.mjs`，预期order=[0,0,83]且几何为零；依赖当前DLL/Node SDK，失败非零，按Page后Browser关闭。
