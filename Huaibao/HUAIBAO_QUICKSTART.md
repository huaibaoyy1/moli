# Huaibao 示例启动与运行

[总索引](HUAIBAO_CONTROLS.md)包含每个方法的直接链接。本文件只负责一次性初始化、运行命令和结果阅读；方法正文各自包含参数、返回、错误、页面/Node示例与清理，不要求先执行上一个方法的例子。

## 版本与入口

默认用现有开发版 `target/quick-dev/moli.exe` 打开本地 HTTP 测试页。页面代码在 Moli 的实际 Realm 执行，可原样迁到支持同一 API 的 DLL `page.evaluate()`。仅 Node SDK 用例需要已配套的 addon 和 Core。完整入口见 [配置与示例索引](examples/README.md)。

| 场景 | 入口与执行环境 |
| --- | --- |
| 开发版 EXE 打开网址 | `moli.exe fetch <url> --eval-file <脚本>`；页面脚本使用 `huaibao.*` |
| 页面 WebIDL 接管 | [运行 WebIDL 完整示例](HUAIBAO_WEBIDL_DEBUG.md#直接运行完整示例)，适用 dev/release 的 Window 和 iframe |
| Node控制Page | `page.huaibao.*`；多数方法返回Promise，必须await |
| 原生点击/按下释放 | 页面input.click/pointerDown/pointerUp接受Element/CSS，Node同名方法接受CSS；不需要CDP，见[输入分册](HUAIBAO_INPUT.md#input-click) |
| 原生滚轮 | input.wheel在当前鼠标位置按时间派发trusted wheel并滚动，见[输入分册](HUAIBAO_INPUT.md#input-wheel) |
| 个人轨迹校准 | 录制自己的鼠标后用profile合成或用input.loadTraceLibrary回放，见[个人校准](HUAIBAO_INPUT.md#input-personal-profile) |
| Node创建/派发Event | `page.evaluate(...)`内调用`huaibao.events.*`；不把原生Event对象传回Node |
| 只生成JS曲线 | 独立`import {generatePath} from './scripts/ghost-cursor.mjs'`，只返回点列，不派发trusted事件 |

页面方法与Node不完全同名：Node有nextRequest/onRequest，页面有同步takeRequest；Node没有`page.huaibao.events`或`page.huaibao.network.takeRequest`。具体差异由各方法章节说明。
原生深层查询通过页面 `huaibao.dom.getShadowRoot/queryAll` 调用；DLL使用 `page.evaluate()` 在页面内消费真实节点后返回普通数据，Node没有 `page.huaibao.dom`。见 [深层DOM分册](HUAIBAO_DOM.md)。

Node合法调用通常返回Promise，但包装中的JSON参数校验可能在返回Promise前同步抛错；使用`try { await 方法(...) } catch (error) { ... }`同时覆盖同步参数错误与原生异步拒绝，不要只在调用结果后追加`.catch()`。onRequest本来就同步返回stop函数，其非函数handler错误也同步抛出。

## 推荐：直接运行手册里的完整例子

在 `D:\moli` 项目根执行。默认页面运行器需要 Node ≥22 和已存在的开发版 EXE：

```powershell
node .\scripts\huaibao-docs-check.mjs
node .\Huaibao\examples\run.mjs --list
node .\Huaibao\examples\run.mjs --case clock.freeze
node .\Huaibao\examples\run.mjs --case input.mouseMoveTo
node .\Huaibao\examples\run.mjs --case network.fulfill --mode page
node .\Huaibao\examples\run.mjs --all
```

`--mode page|node|both` 缺省 `page`。`--exe` 可指定开发版完整路径，缺省为 `target/quick-dev/moli.exe`。`--list` 只列已有示例，`--all` 运行选定模式的全部标记示例。需要保存完整返回值和失败日志时，用 `--output <JSON 路径>`。

运行器从七本详细手册直接提取标记代码。页面例各自用 EXE 打开 `/fixture`，网络用例复用同源的 `/api/echo` 与 `/api/slow`。测试服务使用 `127.0.0.1` 随机端口，单例 15 秒上限，结束关闭测试进程和服务。

Node 专用例等迁到 DLL 时单独运行。例如 `node .\Huaibao\examples\run.mjs --case flow.second-request --mode node`。该模式用已存在的 Node addon 和 `--library` 指定的 Core，缺省为 `target/quick-dev/huaibao.dll`。`--mode both` 分别运行 EXE 页面例与 SDK 例。

看到PASS表示该例成功运行并通过例内断言；详细返回值、真实HTTP记录及失败日志在输出JSON，不等于全Web平台或实时Chrome验收。FAIL保留错误并非零退出，不通过跳过错误来假通过。固定timer示例可能显示细小时间收敛误差；页面Clock时间不是宿主真实等待时间。

## 自己创建一个可运行的Node文件

从仓库根执行 `node Huaibao/examples/node-fixture.mjs`，源码见 [Node 启动与关闭完整示例](examples/node-fixture.mjs)。当前例运行 clock.state 并输出状态；可用同一文件中的 page、baseUrl 与 assert 调试其它 Node 方法。

迁移已通过 EXE 验证的页面脚本时，使用上面的 Browser/Page 初始化与关闭顺序。`await page.goto(url)` 后，读取原 `--eval-file` 文件的 UTF-8 内容，再 `await page.evaluate(source)`。`cli-config/check.js` 可以按 [CLI 参数与 DLL 配置对照](examples/README.md#开发版-exe-配置) 原样运行。页面脚本内直接使用 `huaibao.webidl`，DLL 宿主还可调用 [`page.huaibao.webidl.run()`](HUAIBAO_WEBIDL_DEBUG.md#webidl-host-run)。代理、UA、memory、fingerprint 和 resources 属于 `browser.newPage(options)`，见 [Moli 配置手册](MOLI_CONFIGURATION.md)。

## 页面Console示例的前置条件

详细手册中“页面”块都是完整`await (async()=>{...})()`表达式，可在Moli页面Console执行。事件例会创建自己的节点；网络例需要同源/api/echo测试服务，最方便的复现方式是运行器`--mode page`。在任意第三方网站直接粘贴网络例，相对URL属于该站且未必存在，不能以404或该站策略推断扩展失效。

| 容易混淆的操作 | 正确顺序 |
| --- | --- |
| freeze后使用普通setTimeout等待 | 改用await clock.advance；冻结期间普通timer等待不会自行消耗虚拟时间 |
| mouseMoveTo后马上resume | 先await mouseMoveTo，再resume；推进活动中resume会报错 |
| 暂停interval后推进4秒再恢复 | 保留剩余延迟；暂停期间不补跑，需继续advance到剩余期限 |
| 只拨时间且不执行Window timer | 先await clock.shift(deltaMs)，再await clock.advance(periodMs)执行一个业务周期；详见[shift](HUAIBAO_CLOCK.md#clock-shift) |
| pause拦截后await fetch再取请求 | 先发起并catch pending，再取请求/决策，最后await pending |
| handler里await另一次同Browser evaluate才能决策 | 用独立network控制通道先决策，避免普通队列排在pending后面 |
| capture后继续/回填 | capture交付时原请求已经终止；要回填必须pause并保持Page存活 |
| stop只移除handler | onRequest返回的stop还会disable并终止Pending，必须await |
| body直接填字符串 | Node使用Buffer/Uint8Array，页面使用Uint8Array；UTF-8文本先编码 |

跨Realm：timer列表/ID只属于调用的Realm；Page时钟/网络属于该Page，不影响其他Page。iframe与专用Worker的范围、共享Worker/ServiceWorker未覆盖项以各册边界为准，不能只拿到一个数字ID就在另一个Realm使用。

## 查看验收结果

示例验收和对应产物见 [Huaibao 更新记录](../doc/references/HUAIBAO_UPDATES.md)。页面脚本验证与 DLL SDK 验证各自记录结果。
