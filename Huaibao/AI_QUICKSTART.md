# 给 AI 的 Huaibao 使用入口

本页用于让没有本聊天上下文的 AI 在当前仓库选择、运行和修改示例。工作目录为仓库根；Windows 本机示例路径是 `D:\moli`，其他机器改成自己的仓库根。

## 先确定交付内容

这些是随完整 Moli 仓库交付的示例，`Huaibao/` 本身不是独立 SDK 或可复制即运行的发布包。

| 运行方式 | 需要的内容 | 入口 |
| --- | --- | --- |
| 开发 EXE 页面例，默认选择 | Node ≥22、已有且匹配当前实现的 `target/quick-dev/moli.exe`、`Huaibao/` 和 `scripts/` | [逐方法运行器](examples/run.mjs) |
| Node / DLL | 上述手册、`bindings/node/`、已构建的 Node addon 与匹配 Core DLL | [初始化、关闭及依赖](NODE_EMBED_USAGE.md)、[Node 完整文件](examples/node-fixture.mjs) |
| 发布包 | 发布包中的 JS 入口、Core 和配套资源；不沿用源码仓库路径假定 | [发布资源用法](RELEASE_RESOURCE_USAGE.md)、[完整例子](examples/page-options/node-release.mjs) |

仓库示例使用公开的`examples/page-options/create-page.cjs`；开发CDP/轨迹专项例还需要完整仓库中的scripts及开发EXE。SDK包附带同一套手册和示例源码；其运行文件是包根index.js与build目录，开发专项例不因此自动具备EXE依赖。

## 拿到SDK压缩包时

Node.js >=22，解压后在SDK根目录执行：

```sh
node Huaibao/examples/sdk-basic.cjs .
```

预期输出`Huaibao ready`且退出码0；此例用本地HTML正文和真实Page完成导航/DOM读取，不请求外站，关闭顺序为Page→Browser。若从源码仓库运行，最后一个参数改为已解压SDK绝对路径。Core与huaibao.node要匹配平台/架构并成套使用；加载失败保留原始错误。SDK的README、Huaibao/README.md及本页就是交给其他AI的入口，无需旧聊天。

SDK内各接口按dev/release和宿主/页面范围使用；Node调用page.huaibao提供的宿主方法，真实DOM/WebIDL对象在page.evaluate中的huaibao内使用。完整参数仍以当前分册和index.d.ts为准。

## 源码仓库的开发EXE路径

以下 PowerShell 命令在仓库根执行，使用已有 EXE，不构建 DLL。先确认 Node 版本和产物存在：

```powershell
node --version
Test-Path .\target\quick-dev\moli.exe
node .\scripts\huaibao-docs-check.mjs
node .\Huaibao\examples\run.mjs --list
node .\Huaibao\examples\run.mjs --case clock.state --mode page
```

预期 Node 主版本至少22、路径检查为 `True`、文档检查退出码0，最后输出 `PASS clock.state:page` 和 `passed: 1, failed: 0`。`--list` 列出页面与Node例的实际标记。产物不在默认位置时，在运行命令加 `--exe <开发EXE完整路径>`。缺少产物时按当前任务的构建约定处理，不自动切换到 DLL。

运行器自动创建随机端口的本地 HTTP 测试页，每个页面例启动独立 Moli EXE，传入原样页面代码，最后关闭自建进程和 HTTP 服务；无需外站网址或凭据。一个例子通过后，按需求选择 [方法索引](HUAIBAO_CONTROLS.md#已实现入口逐方法索引) 中的 `--case`，或运行全部标记页面例：

```powershell
node .\Huaibao\examples\run.mjs --all --mode page
```

当前为32个页面例。出现 `FAIL` 或非零退出码时，保留实际错误；不要删除断言、吞异常或把失败记为跳过通过。`--output <JSON路径>` 可保存详细返回值、HTTP记录、stderr和产物哈希，父目录需事先存在，运行器不会自动创建。

## 按问题选完整例子

| 需求 | 应读或应运行的例子 | 注意事项 |
| --- | --- | --- |
| 时钟、timer、事件、输入、网络、Worker timer控制 | [快速上手](HUAIBAO_QUICKSTART.md) → [逐方法索引](HUAIBAO_CONTROLS.md#已实现入口逐方法索引) → `run.mjs --case <标记>` | 标记代码是完整异步表达式；网络例需要运行器提供的同源 `/api/echo`、`/api/slow` |
| WebIDL 接管、撤销和 trace | [WebIDL 完整运行命令](HUAIBAO_WEBIDL_DEBUG.md#直接运行完整示例) | dev/release Window 和 iframe，trace 仅开发版。独立示例，不在 `run.mjs --all` 内 |
| 原生深层DOM查询及closed根 | [原生DOM分册](HUAIBAO_DOM.md)、[完整EXE回归](examples/dom/run.mjs) | 在page.evaluate内使用真实节点，再返回JSON；Node没有page.huaibao.dom |
| 原生点击/按下释放closed shadow或iframe元素 | [方法与DLL用法](HUAIBAO_INPUT.md#input-click)、[完整EXE回归](examples/input/pointer-run.mjs) | 页面接受真实Element或深层CSS，Node同名方法传CSS；无需CDP，必须使用包含实现的匹配产物 |
| 创建 Page、UA、内存、Canvas和嵌套选项 | [配置手册](MOLI_CONFIGURATION.md)、[示例索引](examples/README.md) | `MOLI_PAGE_OPTIONS.json` 是一份Page配置；CLI没有全部字段的直接参数 |
| 指纹文件与内联 profile | [指纹示例命令](PAGE_FINGERPRINT.md#运行示例)、[完整脚本](examples/page-fingerprint/probe.mjs) | 先启动手册指定的Moli服务；file与profile互斥，baseDir决定相对路径 |
| 本地资源与缓存策略 | [资源字段与例子](MOLI_CONFIGURATION.md#resources-逐项配置与示例)、[资源用例](examples/MOLI_RESOURCE_OPTIONS.json) | `cases` 是用例目录，传给 `newPage` 的是 `cases.<名称>.options`，不是整个目录对象；`requires`/`expected` 是说明 |
| 其他嵌套选项分支 | [嵌套用例](examples/MOLI_NESTED_OPTIONS.json)、[字段说明](MOLI_CONFIGURATION.md#其他嵌套配置的子字段与分支) | 同样先选择 `cases.<名称>.options`；含外部域名的例子按说明替换 |
| 原生 Worker 区间搜索 | [Worker 完整命令与参数](HUAIBAO_WORKERS.md#file-checksum-backends)、[CDP脚本](examples/worker-backends/cdp.mjs) | 创建Page时传 `workerBackends`，结果仍用标准 Worker 消息接收；独立于逐方法运行器 |

不要混用执行环境：页面里调用 `huaibao.*`；Node宿主里调用对应的 `page.huaibao.*`。Node没有 `page.huaibao.events`，需要在 `page.evaluate()` 里创建事件；页面 `network.takeRequest` 与 Node `nextRequest/onRequest` 的合同也不同，按对应章节使用。

初始化顺序是 Browser → Page配置 → 初始化脚本 → goto → evaluate；结束时先清理注册/暂停/未决请求，再关闭Page，最后关闭Browser。运行器已提供隔离与收尾；自己组合例子时沿用 [Node完整文件](examples/node-fixture.mjs) 的 `try/finally`，不要依赖另一个例子的变量或状态。

## “完整”的范围

文档检查器覆盖七本方法分册的32个原生方法及其页面/Node示例，共74个标记例（page32、node42），并核对23个字面量指纹读取点。这个数量不包括所有 WebIDL 调试、PageOptions、CLI、指纹和 Worker 后端专项例。

检查器能验证声明对照、示例语法与说明标签；不能证明全部嵌套参数组合、动态字段读取、所有错误分支、跨Realm或正式产物行为都已覆盖。某例在旧产物上曾通过，也不能证明当前DLL或release已包含新实现。当前接口看使用手册，已运行范围与产物看 [Huaibao更新记录](../doc/references/HUAIBAO_UPDATES.md) 和 [Moli更新记录](../doc/references/MOLI_IMPROVEMENTS.md) 链接的证据。

可以直接交给其他 AI 的任务说明：

```text
从仓库根的 Huaibao/AI_QUICKSTART.md 开始。先确认当前运行方式、Node版本和匹配产物，再从当前方法/配置手册选择完整例子。默认用已有开发EXE跑所需页面例；按本次任务的授权范围决定是否构建或使用DLL。保留参数校验、断言和清理顺序，不从历史更新条目复制已删除的API。交付时记录准确命令、退出码、实际结果和未验证范围；缺依赖就指出具体缺项，不编造通过结论。
```
