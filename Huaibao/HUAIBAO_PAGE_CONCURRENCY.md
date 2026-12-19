# Browser与Page的并行、顺序和关闭

返回[总手册](HUAIBAO_CONTROLS.md) · [原生库与配置](MOLI_CONFIGURATION.md) · [完整运行示例](examples/page-concurrency.mjs)。

## 调度范围

同一Browser的不同Page可以独立进行goto、evaluate、clock.advance、reset及普通宿主操作。A等待网络或Promise时，B的命令可以运行。同一个Page按提交顺序执行，后一个操作等待前一个最终Promise完成；不要让A的宿主evaluate等待另一个同Page宿主命令来唤醒，应改为页面内部异步逻辑或已有独立control通道。

```text
Browser（engine生命周期/全局操作）
 +-> Page A FIFO -> A renderer/isolate
 +-> Page B FIFO -> B renderer/isolate
 +-> 原生network/fileChecksum control（不借Page，不排普通FIFO）
```

Node按Page排队，Rust在同一engine owner的LocalSet给每Page独占有界FIFO任务；不把非Send的Page/V8对象移到任意宿主线程，不为每请求增加OS线程。各Page renderer/isolate仍独立；同源/跨源/嵌套iframe为所在Page isolate内的独立Context。此改动不共享Page堆，不改变Cookie、存储、时区、指纹或DOM隔离。

newPage仍需await才拿到句柄，SDK中多个newPage保序。refreshAssets完成后再创建/reset，才保证用新资产代际。Browser关闭是整个engine的生命周期操作，会关闭其所有Page。后台线程池、CPU核心及网络仍共享，并行不保证线性提速，CPU峰值也可能随执行重叠增加。

## 可直接运行的完整例子

工作目录为仓库根目录；需要Node22及匹配的Node-API插件和Core。开发构建入口为build-windows.bat quick all及build-node-windows.bat quick D:/node-22.20.0。运行：

```powershell
node Huaibao/examples/page-concurrency.mjs
```

示例只使用原生本地响应，不访问外网、不需CDP或私有指纹文件，不需替换参数。也可将第一个参数替换为完整Core库路径。预期passed=true，order末尾为0（等待600ms的任务），其余Page先结束。墙钟不是保证值。

每个任务只在自己的finally里await page.close()；外层await全部任务结束后，才在总finally里await browser.close()。Promise.allSettled必须等待并检查失败项；它本身不会把任务错误重新抛给调用者。

共享Browser时，不要在单个任务finally里调用browser.close()：最先完成的任务会关闭其他Page并取消它们的未完成操作。这种情况下出现Page operation cancelled because Page was closed，表示生命周期被取消，不表示投递到错误的Page。

## 错误、reset与独立控制

Page脚本错误仍返回reject，不破坏该Page后续FIFO，也不自动关闭其他Page。Page.close幂等，先取消自己的原生broker/等待，再等同Page排空和实际释放；它不关闭其他Page。reset与同Page操作保序，校验失败保留旧会话，替换释放失败沿原合同使该Page句柄失效；其他Page继续推进。

Browser.close禁止新提交，取消各Page等待并排空已提交操作，最后等待原生owner退出。取消前已经完成的结果仍可成功；尚未完成的操作可能reject，调用方应消费这些Promise，不能用catch吞掉所有业务错误。重复close复用同一关闭结果。

原生ABI仍是v2 JSON和一次完成回调：每engine入口队列32、每Page FIFO32；拒绝提交为非0且无回调，已接受但内部Page队列满时通过完成回调报错。不能假定一次突发固定有多少同步拒绝，取决于分发进度。超时按Page处理，见下节；任何一个Page超时都不会作废engine，也不影响同Browser其他Page。独立Browser可分开engine生命周期，但不是独立进程。

失败示例：创建Page后await browser.close()，再调用page.evaluate('1')会reject closed。跨Page并行不允许使用已关闭或reset中的Page；网络回填及fileChecksum订阅仍通过原独立control通道，不能改用同Page普通命令绕过这些边界。

<a id="page-timeout"></a>
## 超时与卡死的Page

每个Page操作有两层时限，均从原生接受该操作时起算（在Node侧同Page队列里排队的时间不计入）：

| 时限 | 默认 | 作用范围 | 到期结果 |
| --- | --- | --- | --- |
| 软超时 `ms` | 60000 毫秒 | `evaluate()` 与 `page.huaibao.clock/timers/input` 返回的Promise；`goto()` 文档已提交后等待complete的阶段 | 只拒绝本次调用，Page继续可用。错误为原生超时文本，如 `timed out waiting for runtime expression awaitPromise` |
| 硬截止 `ms + 5000` | 65000 毫秒 | 同步脚本卡死（如 `while(true){}`）；`goto()` 主文档响应迟迟不到、文档无法提交；其他软超时无法生效的情况 | 只关闭本Page：本次及其排队操作拒绝，错误以 `; Page closed` 结尾；之后该Page的调用按已关闭拒绝，`page.close()` 直接resolve。engine与同Browser其他Page不受影响 |

`page.setDefaultTimeout(ms)` 修改本Page之后提交的操作的 `ms`，只接受 `1..86400000` 的整数，非法值同步抛 `TypeError` 且原设置不变；已经提交的操作沿用提交时的值。`network.nextRequest(timeoutMs)` 等独立控制通道各自的 `timeoutMs` 不受影响；`newPage()` 创建本身使用默认值。

硬截止靠关闭Page终止其isolate，页面里未保存的状态随Page丢弃；需要继续工作时用同一Browser `newPage()` 重新创建。主文档只返回响应头、正文一直不到时，被关闭Page的原生释放要等到导航开始约30秒后网络层超时，期间同Browser其他Page照常工作，但 `browser.close()` 会等它释放完；主动 `page.close()` 同样如此，这是原有行为。设置的时限不改变页面内 `setTimeout`、虚拟时钟或网络请求自身的超时。

```js
// 从仓库根目录运行完整例：node Huaibao/examples/host-controls/timeout-node.mjs（需配套SDK与Core，预期输出 passed=true）
const page = await browser.newPage();
page.setDefaultTimeout(2000);
await page.evaluate('new Promise(() => {})').catch(error => console.log('软超时', error.message)); // 约2秒后拒绝，Page仍可用
await page.evaluate('while (true) {}').catch(error => console.log('硬截止', error.message));      // 约7秒后拒绝，以“; Page closed”结尾
await page.close(); // 已被关闭的Page直接resolve
```

## 构建及已验证边界

需要同时包含这套Page调度的Core和Node SDK；只有新SDK配旧Core仍会被旧Rust owner串行阻塞。实现不依赖debug或CDP，源码供dev/release共同使用；本次实际构建/运行为Windows quick-dev，旧release DLL尚未重编，不据手册认定旧产物已支持。EXE协议调度未改，本轮修复针对DLL ABI及Node宿主。

当前开发产物的定向测试见scripts/page-concurrency-regression.mjs与S343报告：跨Page Promise/HTTP屏障、同页FIFO、直接ABI、独立响应回调、时钟、关闭/reset及多Page批次。此为宿主调度合同，不是浏览器Web API或WPT合规声明。
